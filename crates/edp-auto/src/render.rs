//! Chế độ `render` và `probe` của `edp-auto` (spec GĐ1d5d mục 4.1): xuất một ảnh từ một Recipe có sẵn (không phân tích, không áp chủ đề).
//! Tên tệp đầu ra cố định (`out.<đuôi>`, `out.cube`, `out.base.tif`, `report.json`) để nơi gọi tự đặt tên cuối. Chỉ native; cần GPU NVIDIA qua Vulkan.
use crate::cube::{clipped_fraction, cube_groups, cube_json, CubeInfo};
use crate::options::{check_combo, extension, format_name, parse_formats, parse_space, DEFAULT_JPEG_QUALITY, DEFAULT_WEBP_QUALITY};
use crate::session::{export_meta, read_f32_image, MODEL_FILE};
use edp_core::{HealMethod, ImageBuf, LayerMasks, Recipe};
use edp_engine::bake::{bake_lut, MAX_LUT_SIZE, MIN_LUT_SIZE};
use edp_engine::gpu::{AdapterSelector, Gpu};
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::{export, resize_linear, ColorSpace, ExportOptions, Format};
use edp_inpaint::{heal_image, LamaModel};
use edp_mask::SkinModel;
use edp_raw::{decode_isolated, DecodeOptions, HighlightMode, Limits};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const RENDER_USAGE: &str = "dùng: edp-auto render <ảnh RAW> --recipe <recipe.json> --out <thư mục> --format <jpeg|png8|png16|tiff16|webp> [tùy chọn]
  --space <tên>                srgb (mặc định), display-p3, adobergb, prophoto, rec2020
  --max-long-edge N            thu nhỏ cạnh dài về N (không phóng to)
  --mask-ev X                  EV chuẩn hóa dùng cho mô hình mặt nạ (mặc định: base.exposure của Recipe)
  --jpeg-quality N, --webp-quality N   1 đến 100 (mặc định 92 và 90)
  --cube [--cube-size N]       thêm out.cube và out.base.tif (N từ 2 đến 65, mặc định 33)
  --models <thư mục>           thư mục có selfie_multiclass_256x256.onnx (mặc định: models; chỉ cần khi Recipe có lớp vùng)
  --raw-cli <đường dẫn>        edp-raw-cli.exe (mặc định: biến EDP_RAW_CLI, rồi tệp cạnh edp-auto.exe)
  --highlight <chế độ>         clip, rebuild3 đến rebuild9 (mặc định rebuild7)
  --tile N, --timeout-s N, --max-memory-gb N, --tmp <thư mục>
đầu ra trong <thư mục>: out.<đuôi>, out.cube, out.base.tif, report.json (luôn ghi)
mã thoát: 0 đạt, 1 lỗi của ảnh (xem report.json), 2 lỗi môi trường (GPU, mô hình, edp-raw-cli), 64 sai tham số";

#[derive(Clone, Debug)]
pub struct RenderCli {
    pub raw: PathBuf,
    pub recipe: PathBuf,
    pub out: PathBuf,
    pub format: Format,
    pub space: ColorSpace,
    pub max_long_edge: Option<u32>,
    /// EV đưa vào mô hình mặt nạ; `None` thì dùng `recipe.base.exposure`.
    pub mask_ev: Option<f64>,
    pub cube: Option<usize>,
    pub models_dir: PathBuf,
    pub raw_cli: Option<PathBuf>,
    pub highlight: HighlightMode,
    pub tile: u32,
    pub timeout_s: u64,
    pub max_memory_gb: u64,
    pub tmp: Option<PathBuf>,
}

fn val(it: &mut std::slice::Iter<String>, name: &str) -> Result<String, String> {
    it.next().cloned().ok_or_else(|| format!("{name} thiếu giá trị"))
}

fn num<T: std::str::FromStr>(s: &str, name: &str) -> Result<T, String> {
    s.parse::<T>().map_err(|_| format!("{name} \"{s}\" không phải số hợp lệ"))
}

/// Phân tích tham số của `render` (không gồm `render`). Thuần: không I/O.
pub fn parse_render_args(args: &[String]) -> Result<RenderCli, String> {
    let (mut raw, mut recipe, mut out) = (None::<PathBuf>, None::<PathBuf>, None::<PathBuf>);
    let (mut format, mut space_s) = (None::<String>, "srgb".to_string());
    let (mut jq, mut wq) = (DEFAULT_JPEG_QUALITY as u32, DEFAULT_WEBP_QUALITY as u32);
    let (mut max_long_edge, mut cube, mut cube_size, mut mask_ev) = (None::<u32>, false, None::<usize>, None::<f64>);
    let (mut models, mut raw_cli, mut tmp) = (None::<PathBuf>, None::<PathBuf>, None::<PathBuf>);
    let mut highlight = HighlightMode::rebuild(7).expect("rebuild7 hợp lệ");
    let (mut tile, mut timeout_s, mut max_memory_gb) = (2048u32, 600u64, 12u64);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--recipe" => recipe = Some(PathBuf::from(val(&mut it, "--recipe")?)),
            "--out" => out = Some(PathBuf::from(val(&mut it, "--out")?)),
            "--format" => format = Some(val(&mut it, "--format")?),
            "--space" => space_s = val(&mut it, "--space")?,
            "--max-long-edge" => max_long_edge = Some(num(&val(&mut it, "--max-long-edge")?, "--max-long-edge")?),
            "--mask-ev" => mask_ev = Some(num(&val(&mut it, "--mask-ev")?, "--mask-ev")?),
            "--jpeg-quality" => jq = num(&val(&mut it, "--jpeg-quality")?, "--jpeg-quality")?,
            "--webp-quality" => wq = num(&val(&mut it, "--webp-quality")?, "--webp-quality")?,
            "--cube" => cube = true,
            "--cube-size" => cube_size = Some(num(&val(&mut it, "--cube-size")?, "--cube-size")?),
            "--models" => models = Some(PathBuf::from(val(&mut it, "--models")?)),
            "--raw-cli" => raw_cli = Some(PathBuf::from(val(&mut it, "--raw-cli")?)),
            "--highlight" => {
                let v = val(&mut it, "--highlight")?;
                highlight = v.parse::<HighlightMode>().map_err(|e| format!("--highlight \"{v}\": {e}"))?;
            }
            "--tile" => tile = num(&val(&mut it, "--tile")?, "--tile")?,
            "--timeout-s" => timeout_s = num(&val(&mut it, "--timeout-s")?, "--timeout-s")?,
            "--max-memory-gb" => max_memory_gb = num(&val(&mut it, "--max-memory-gb")?, "--max-memory-gb")?,
            "--tmp" => tmp = Some(PathBuf::from(val(&mut it, "--tmp")?)),
            s if s.starts_with("--") => return Err(format!("tùy chọn lạ: {s}")),
            _ => {
                if raw.is_some() {
                    return Err("chỉ nhận một ảnh RAW".to_string());
                }
                raw = Some(PathBuf::from(a));
            }
        }
    }
    let raw = raw.ok_or("thiếu ảnh RAW")?;
    let recipe = recipe.ok_or("thiếu --recipe")?;
    let out = out.ok_or("thiếu --out")?;
    let format_s = format.ok_or("thiếu --format")?;
    if format_s.contains(',') {
        return Err("--format chỉ nhận một định dạng".to_string());
    }
    if max_long_edge == Some(0) || tile == 0 || timeout_s == 0 || max_memory_gb == 0 {
        return Err("--max-long-edge, --tile, --timeout-s và --max-memory-gb phải lớn hơn 0".to_string());
    }
    if cube_size.is_some() && !cube {
        return Err("--cube-size cần --cube".to_string());
    }
    let cube = if cube {
        let n = cube_size.unwrap_or(33);
        if !(MIN_LUT_SIZE..=MAX_LUT_SIZE).contains(&n) {
            return Err(format!("--cube-size {n} ngoài khoảng {MIN_LUT_SIZE} đến {MAX_LUT_SIZE}"));
        }
        Some(n)
    } else {
        None
    };
    let formats = parse_formats(&format_s, jq, wq)?;
    let format = formats[0];
    let space = parse_space(&space_s)?;
    check_combo(&formats, space)?;
    Ok(RenderCli { raw, recipe, out, format, space, max_long_edge, mask_ev, cube, models_dir: models.unwrap_or_else(|| PathBuf::from("models")), raw_cli, highlight, tile, timeout_s, max_memory_gb, tmp })
}

/// Đường `edp-raw-cli.exe`: tham số, rồi biến `EDP_RAW_CLI`, rồi tệp cạnh chương trình đang chạy.
pub fn resolve_raw_cli(opt: &Option<PathBuf>) -> Result<PathBuf, String> {
    let p = match opt {
        Some(p) => p.clone(),
        None => match std::env::var_os("EDP_RAW_CLI") {
            Some(v) => PathBuf::from(v),
            None => std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("edp-raw-cli.exe"))).unwrap_or_else(|| PathBuf::from("edp-raw-cli.exe")),
        },
    };
    if p.is_file() {
        Ok(p)
    } else {
        Err(format!("không thấy edp-raw-cli tại {} (dùng --raw-cli hoặc biến EDP_RAW_CLI)", p.display()))
    }
}

struct RFail {
    code: String,
    detail: String,
    env: bool,
}

fn fail(code: &str, detail: impl ToString) -> RFail {
    RFail { code: code.to_string(), detail: detail.to_string(), env: false }
}

fn env_fail(code: &str, detail: impl ToString) -> RFail {
    RFail { code: code.to_string(), detail: detail.to_string(), env: true }
}

#[derive(Default)]
struct Rep {
    width: Option<u32>,
    height: Option<u32>,
    bytes: Option<u64>,
    layers: Vec<String>,
    effects: Vec<String>,
    masks_computed: bool,
    cube: Option<CubeInfo>,
    peak: Option<u64>,
    decode_s: f64,
    mask_s: f64,
    render_s: f64,
    export_s: f64,
    /// Thời gian xóa vật thể (GĐ1d15); `None` khi Recipe không có thao tác bật (report không đổi).
    heal_s: Option<f64>,
    /// Kích thước đầu ra sau cắt và xoay (GĐ1d22); `None` khi không áp hình học.
    geometry: Option<(u32, u32)>,
}

/// Tệp mô hình LaMa trong `--models` (GĐ1d15; cùng tên với `edp-api`).
const LAMA_FILE: &str = "lama_fp32.onnx";

/// Xóa vật thể trên ảnh nguyên độ phân giải (GĐ1d15), trước mặt nạ và render, cùng EV với mặt nạ. Không có thao tác bật: `None`, ảnh không đổi.
/// Thiếu mô hình LaMa (chỉ khi có thao tác `lama`) là lỗi môi trường (thoát mã 2).
fn apply_heal(image: &mut ImageBuf, recipe: &Recipe, ev: f64, models_dir: &Path) -> Result<Option<f64>, RFail> {
    if !recipe.has_heal() {
        return Ok(None);
    }
    let t = Instant::now();
    let model = if recipe.heal.iter().any(|o| o.is_active() && o.method == HealMethod::Lama) {
        let p = models_dir.join(LAMA_FILE);
        Some(LamaModel::load(&p).map_err(|e| env_fail("MODEL_UNAVAILABLE", format!("không nạp được mô hình xóa vật thể: {e}")))?)
    } else {
        None
    };
    heal_image(image, &recipe.heal, ev, model.as_ref()).map_err(|e| fail("EXPORT_INPAINT", e))?;
    Ok(Some(t.elapsed().as_secs_f64()))
}

/// Mã lỗi cho lỗi dạng chuỗi của engine: hết bộ nhớ GPU hoặc lỗi render chung.
fn render_code(msg: &str) -> &'static str {
    let m = msg.to_lowercase();
    if m.contains("out of memory") || m.contains("outofmemory") || m.contains("hết bộ nhớ") {
        "EXPORT_OOM"
    } else {
        "EXPORT_RENDER"
    }
}

/// Mặt nạ `skin`, `background`, `person` và `clothes` từ mặt nạ mềm của mô hình (cùng phép ánh xạ với `edp-theme::apply_subject`).
fn layer_masks(m: edp_core::SubjectMasks) -> LayerMasks {
    let mut v = LayerMasks::new();
    v.insert("background".to_string(), m.person.inverted());
    v.insert("skin".to_string(), m.skin);
    v.insert("person".to_string(), m.person);
    v.insert("clothes".to_string(), m.clothes);
    v
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), RFail> {
    std::fs::write(path, bytes).map_err(|e| fail("EXPORT_IO", format!("{}: {e}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())))
}

fn render_inner(cli: &RenderCli, rep: &mut Rep) -> Result<(), RFail> {
    std::fs::create_dir_all(&cli.out).map_err(|e| fail("EXPORT_IO", e))?;
    let text = std::fs::read_to_string(&cli.recipe).map_err(|e| fail("EXPORT_RECIPE_INVALID", format!("không đọc được Recipe: {e}")))?;
    let recipe = Recipe::from_json(&text).map_err(|e| fail("EXPORT_RECIPE_INVALID", e))?;
    rep.layers = recipe.layers.iter().map(|l| l.id.clone()).collect();
    rep.effects = recipe.effects.iter().map(|e| e.id.clone()).collect();
    let raw_cli = resolve_raw_cli(&cli.raw_cli).map_err(|m| env_fail("ENV_RAW_CLI", m))?;
    let mut renderer = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).map_err(|e| env_fail("GPU_UNAVAILABLE", format!("không khởi tạo được GPU NVIDIA qua Vulkan: {e}")))?;
    // mô hình mặt nạ chỉ cần khi có lớp bật thuộc loại AI (GĐ1d6c3b): Recipe chỉ có vùng tự vẽ không cần mô hình
    let skin = if recipe.needs_ai_masks() {
        let p = cli.models_dir.join(MODEL_FILE);
        Some(SkinModel::load(&p).map_err(|e| env_fail("MODEL_UNAVAILABLE", format!("không nạp được mô hình mặt nạ: {e}")))?)
    } else {
        None
    };
    let tmp = cli.tmp.clone().unwrap_or_else(|| cli.out.join(".edp-tmp"));
    std::fs::create_dir_all(&tmp).map_err(|e| fail("EXPORT_IO", e))?;

    // 1. giải mã trong tiến trình con có giới hạn
    let t = Instant::now();
    let limits = Limits { timeout: Duration::from_secs(cli.timeout_s), max_memory: Some(cli.max_memory_gb * 1024 * 1024 * 1024) };
    let iso = decode_isolated(&raw_cli, &cli.raw, &tmp, &DecodeOptions::default().with_highlight(cli.highlight), &limits).map_err(|e| fail(e.code().unwrap_or("EXPORT_IO"), e))?;
    rep.peak = Some(iso.peak_memory_bytes);
    let read = read_f32_image(&iso.f32_path, iso.info.width, iso.info.height);
    let _ = std::fs::remove_file(&iso.f32_path);
    let _ = std::fs::remove_file(&iso.json_path);
    let mut image = read.map_err(|d| fail("EXPORT_IO", d))?;
    let info = iso.info;
    rep.decode_s = t.elapsed().as_secs_f64();

    // 1b. xóa vật thể (GĐ1d15): trên ảnh nguyên độ phân giải, EV như mặt nạ
    rep.heal_s = apply_heal(&mut image, &recipe, cli.mask_ev.unwrap_or(recipe.base.exposure), &cli.models_dir)?;

    // 2. mặt nạ (chỉ khi Recipe có lớp vùng): EV đưa vào mô hình là base.exposure của Recipe (spec mục 6 điểm 3)
    let t = Instant::now();
    let masks = if !recipe.has_paint() {
        LayerMasks::new()
    } else {
        let base = match &skin {
            Some(m) => {
                let (_, sm) = m.estimate_masks(&image, cli.mask_ev.unwrap_or(recipe.base.exposure)).map_err(|e| fail("EXPORT_MASK", e))?;
                rep.masks_computed = true;
                layer_masks(sm)
            }
            None => LayerMasks::new(),
        };
        // mặt nạ cuối của lớp có chỉnh sửa (nét cọ, Expand, Feather, vùng tự vẽ) trên lưới theo kích thước ảnh gốc, cùng mã với Editor và xem trước máy chủ
        // cọ thông minh: ảnh dẫn đường dựng từ ảnh nguyên độ phân giải (trước khi thu nhỏ) trên lưới của ảnh gốc
        let guide = if edp_core::needs_guide(&recipe.layers) {
            let (gw, gh) = edp_core::mask_resolve::grid_size(image.width, image.height);
            Some(edp_core::Guide::from_image(&image, gw, gh))
        } else {
            None
        };
        let lm = edp_core::mask_resolve::resolve_layer_masks(&recipe, &base, guide.as_ref(), image.width, image.height).map_err(|e| fail("EXPORT_MASK", e))?;
        for l in recipe.layers.iter().filter(|l| l.enabled) {
            if !lm.contains_key(&l.mask_key()) {
                return Err(fail("EXPORT_MASK", format!("lớp {} cần mặt nạ \"{}\" mà chế độ render không tạo được", l.id, l.mask_key())));
            }
        }
        for e in recipe.effects.iter().filter(|e| e.is_active()) {
            if !lm.contains_key(&e.mask_key()) {
                return Err(fail("EXPORT_MASK", format!("hiệu ứng {} cần mặt nạ \"{}\" mà chế độ render không tạo được", e.id, e.mask_key())));
            }
        }
        lm
    };
    rep.mask_s = t.elapsed().as_secs_f64();

    // 3. thu nhỏ (nếu có) rồi render theo tile
    let long = image.width.max(image.height);
    let resized;
    let (src, scale) = match cli.max_long_edge {
        Some(n) if n < long => {
            resized = resize_linear(&image, n).map_err(|e| fail(e.code(), e))?;
            (&resized, n as f64 / long as f64)
        }
        _ => (&image, 1.0),
    };
    let t = Instant::now();
    let rendered = pollster::block_on(renderer.render_tiled_with_masks(&recipe, None, src, cli.tile, cli.tile, RenderOpts { scale, output: cli.space }, &masks)).map_err(|e| fail(render_code(&e), e))?;
    // cắt và xoay (GĐ1d22) sau render, trước mã hóa. Lúc áp, bản gốc và bản mới cùng nằm trong bộ nhớ (đỉnh gấp đôi, ghi nhận trong báo cáo)
    let geo = recipe.geometry.as_ref().filter(|g| !g.is_identity());
    let rendered = edp_core::geometry::apply_recipe_geometry(rendered, geo);
    rep.geometry = geo.map(|_| (rendered.width, rendered.height));
    rep.render_s = t.elapsed().as_secs_f64();

    // 4. xuất một định dạng
    let t = Instant::now();
    let meta = export_meta(&info);
    let bytes = export(&rendered, &meta, &ExportOptions { format: cli.format, color_space: cli.space }).map_err(|e| fail(e.code(), e))?;
    rep.width = Some(rendered.width);
    rep.height = Some(rendered.height);
    rep.bytes = Some(bytes.len() as u64);
    write(&cli.out.join(format!("out.{}", extension(&cli.format))), &bytes)?;
    drop(rendered);

    // 4b. .cube và ảnh nền (như `edp-auto --cube`; ảnh nền dùng cùng ảnh nguồn đã thu nhỏ)
    if let Some(size) = cli.cube {
        let base = pollster::block_on(renderer.render_tiled_with(&recipe.base_only(), None, src, cli.tile, cli.tile, RenderOpts { scale, output: ColorSpace::Srgb })).map_err(|e| fail("EXPORT_CUBE", e))?;
        // ảnh nền cùng khung cắt với ảnh xuất (GĐ1d22), để Affinity áp LUT lên đúng vùng
        let base = edp_core::geometry::apply_recipe_geometry(base, geo);
        let clipped = clipped_fraction(&base);
        let tif = export(&base, &meta, &ExportOptions { format: Format::tiff16(), color_space: ColorSpace::Srgb }).map_err(|e| fail(e.code(), e))?;
        drop(base);
        write(&cli.out.join("out.base.tif"), &tif)?;
        let lut = pollster::block_on(bake_lut(&mut renderer, &recipe.look_only(), None, size)).map_err(|e| fail("EXPORT_CUBE", e))?;
        let title = match &recipe.theme {
            Some(t) => format!("EDP {} v{}", t.id, t.version),
            None => "EDP".to_string(),
        };
        write(&cli.out.join("out.cube"), lut.to_cube_text(&title).as_bytes())?;
        let (in_base, baked, skipped) = cube_groups(&recipe);
        rep.cube = Some(CubeInfo { size, file: "out.cube".to_string(), base_file: "out.base.tif".to_string(), clipped_fraction: clipped, in_base, baked, skipped });
    }
    rep.export_s = t.elapsed().as_secs_f64();
    Ok(())
}

fn report_json(cli: &RenderCli, rep: &Rep, res: &Result<(), RFail>) -> Value {
    let mut timings = json!({"decode": rep.decode_s, "mask": rep.mask_s, "render": rep.render_s, "export": rep.export_s});
    if let Some(h) = rep.heal_s {
        timings["heal"] = json!(h);
    }
    let mut v = json!({
        "status": if res.is_ok() { "ok" } else { "failed" },
        "error": res.as_ref().err().map(|f| json!({"code": f.code, "detail": f.detail})),
        "format": format_name(&cli.format),
        "color_space": cli.space.name(),
        "width": rep.width,
        "height": rep.height,
        "bytes": rep.bytes,
        "layers": rep.layers,
        "effects": rep.effects,
        "masks_computed": rep.masks_computed,
        "cube": rep.cube.as_ref().map(cube_json),
        "peak_memory_bytes": rep.peak,
        "timings": timings,
    });
    // GĐ1d22: khóa `geometry` chỉ có khi đã áp cắt hoặc xoay
    if let Some((w, h)) = rep.geometry {
        v["geometry"] = json!({"output_width": w, "output_height": h, "applied": true});
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use edp_core::{HealOp, Stroke, StrokeMode};

    fn op(id: &str, method: HealMethod) -> HealOp {
        HealOp { id: id.into(), enabled: true, method, strokes: vec![Stroke { mode: StrokeMode::Add, radius: 400, hardness: 80.0, snap: 0.0, pts: vec![5000, 5000] }] }
    }

    fn recipe(ops: Vec<HealOp>) -> Recipe {
        let mut r = Recipe::from_json("{}").unwrap();
        r.heal = ops;
        r
    }

    fn heal_ok(r: Result<Option<f64>, RFail>) -> Option<f64> {
        r.unwrap_or_else(|e| panic!("{}", e.code))
    }

    /// Ảnh có kết cấu (không tuyến tính) để nội suy điều hòa đổi giá trị tâm.
    fn textured(w: u32, h: u32) -> ImageBuf {
        let mut img = ImageBuf::zeros(w, h);
        for y in 0..h {
            for x in 0..w {
                let v = 0.2 + 0.5 * (((x * 7919 + y * 104729) % 97) as f32 / 97.0);
                img.set_pixel(x, y, [v, v * 0.8, v * 0.6]);
            }
        }
        img
    }

    #[test]
    fn smooth_heal_changes_the_hole_and_keeps_the_rest_bit_for_bit() {
        let src = textured(160, 100);
        let mut img = src.clone();
        let got = heal_ok(apply_heal(&mut img, &recipe(vec![op("h1", HealMethod::Smooth)]), 0.0, Path::new("khong-co-models")));
        assert!(got.is_some());
        assert_eq!(img.pixel(0, 0), src.pixel(0, 0), "ngoài vùng tô không đổi từng bit");
        assert_ne!(img.pixel(80, 50), src.pixel(80, 50), "trong vùng tô có đổi");
    }

    #[test]
    fn no_active_heal_leaves_the_image_alone() {
        let src = textured(40, 30);
        let mut img = src.clone();
        assert_eq!(heal_ok(apply_heal(&mut img, &recipe(vec![]), 0.0, Path::new("x"))), None);
        let mut off = op("h1", HealMethod::Lama);
        off.enabled = false;
        assert_eq!(heal_ok(apply_heal(&mut img, &recipe(vec![off]), 0.0, Path::new("x"))), None);
        assert_eq!(img, src);
    }

    #[test]
    fn lama_without_model_is_an_environment_failure() {
        let mut img = textured(40, 30);
        let err = apply_heal(&mut img, &recipe(vec![op("h1", HealMethod::Lama)]), 0.0, Path::new("khong-co-models")).err().unwrap();
        assert_eq!(err.code, "MODEL_UNAVAILABLE");
        assert!(err.env, "thoát mã 2 như lỗi môi trường");
    }
}

/// Chạy `render`; luôn ghi `report.json`. Trả mã thoát: 0 đạt, 1 lỗi của ảnh, 2 lỗi môi trường.
pub fn run_render(cli: &RenderCli) -> i32 {
    let mut rep = Rep::default();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| render_inner(cli, &mut rep)));
    let res = match r {
        Ok(r) => r,
        Err(p) => {
            let msg = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_else(|| "panic không rõ".to_string());
            Err(fail("EXPORT_FAILED", msg))
        }
    };
    let _ = std::fs::create_dir_all(&cli.out);
    let _ = std::fs::write(cli.out.join("report.json"), serde_json::to_string_pretty(&report_json(cli, &rep, &res)).unwrap_or_default());
    match res {
        Ok(()) => 0,
        Err(f) if f.env => {
            eprintln!("lỗi môi trường: {} {}", f.code, f.detail);
            2
        }
        Err(f) => {
            eprintln!("lỗi: {} {}", f.code, f.detail);
            1
        }
    }
}

/// `probe`: khởi tạo GPU như `render` và in một dòng JSON. Thoát 0 nếu có GPU NVIDIA qua Vulkan, 2 nếu không.
pub fn run_probe() -> i32 {
    match pollster::block_on(Gpu::request(&AdapterSelector::nvidia_vulkan())) {
        Ok(g) => {
            println!("{}", json!({"ok": true, "adapter": g.summary.name, "backend": g.summary.backend}));
            0
        }
        Err(e) => {
            println!("{}", json!({"ok": false, "error": e.to_string()}));
            2
        }
    }
}
