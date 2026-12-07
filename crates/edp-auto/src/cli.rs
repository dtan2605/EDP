//! Phân tích dòng lệnh `edp-auto` (spec GĐ2e mục 3.5). Thuần: không GPU, không I/O ngoài `builtin_themes`.
use crate::options::{check_combo, parse_formats, parse_space, DEFAULT_JPEG_QUALITY, DEFAULT_WEBP_QUALITY};
use edp_engine::bake::{MAX_LUT_SIZE, MIN_LUT_SIZE};
use edp_export::{ColorSpace, Format};
use edp_raw::HighlightMode;
use edp_theme::{builtin_themes, Theme};
use std::path::PathBuf;

pub const USAGE: &str = "dùng: edp-auto <ảnh RAW hoặc thư mục>... --theme <id> --out <thư mục> [tùy chọn]
  --theme <id>                 chủ đề (bắt buộc); --list-themes in danh sách rồi thoát
  --format <danh sách>         jpeg, png8, png16, tiff16, webp ngăn bằng dấu phẩy (mặc định jpeg); đuôi tệp phải khác nhau
  --space <tên>                srgb (mặc định), display-p3, adobergb, prophoto, rec2020
  --jpeg-quality N             1 đến 100 (mặc định 92)
  --webp-quality N             1 đến 100 (mặc định 90)
  --preview-long-edge N        cạnh dài bản xem trước (mặc định 1280); --no-preview bỏ bản xem trước
  --with-baseline              thêm bản \"trước\" (chỉ chuẩn hóa phơi sáng)
  --cube                       thêm LUT .cube (phần look đã bake) và ảnh nền .base.tif (TIFF 16-bit sRGB: chỉ phơi sáng và cân bằng trắng) cho Affinity
  --cube-size N                kích thước LUT 2 đến 65 (mặc định 33; chỉ dùng với --cube)
  --no-skin                    không dùng model tỷ lệ da
  --no-layers                  có model da nhưng không thêm lớp vùng tự động (da, nền) theo chủ đề
  --no-adapt                   không chỉnh thích ứng theo `target` của chủ đề (GĐ1d17)
  --models <thư mục>           thư mục có selfie_multiclass_256x256.onnx (mặc định: models; chỉ định rõ mà nạp lỗi thì dừng)
  --raw-cli <đường dẫn>        edp-raw-cli.exe (mặc định: biến EDP_RAW_CLI, rồi tệp cạnh edp-auto.exe)
  --highlight <chế độ>         clip, rebuild3 đến rebuild9 (mặc định rebuild7)
  --tile N                     cạnh tile render (mặc định 2048)
  --timeout-s N                giới hạn thời gian giải mã (mặc định 600)
  --max-memory-gb N            giới hạn bộ nhớ giải mã (mặc định 12)
  --tmp <thư mục>              nơi đặt tệp .f32 tạm (mặc định <out>/.edp-tmp)
  --overwrite                  ghi đè đầu ra đã có (mặc định: bỏ qua ảnh đã có đầu ra)
mã thoát: 0 đạt, 1 có ảnh lỗi, 2 lỗi môi trường (GPU, model, edp-raw-cli), 64 sai tham số";

#[derive(Clone, Debug)]
pub struct Cli {
    pub inputs: Vec<PathBuf>,
    pub theme: String,
    pub out: PathBuf,
    pub formats: Vec<Format>,
    pub space: ColorSpace,
    pub preview_long_edge: Option<u32>,
    pub with_baseline: bool,
    pub use_skin: bool,
    /// `false` khi `--no-layers`: không thêm lớp vùng tự động (GĐ2g).
    pub use_layers: bool,
    /// `false` khi `--no-adapt`: không chỉnh thích ứng theo `target` của chủ đề (GĐ1d17).
    pub use_adapt: bool,
    /// `Some(kích thước LUT)` khi `--cube` (GĐ1d2); `None` là không xuất `.cube`.
    pub cube: Option<usize>,
    /// `None` khi `--no-skin`.
    pub models_dir: Option<PathBuf>,
    /// `true` khi người dùng truyền `--models` tường minh.
    pub models_required: bool,
    pub raw_cli: Option<PathBuf>,
    pub highlight: HighlightMode,
    pub tile: u32,
    pub timeout_s: u64,
    pub max_memory_gb: u64,
    pub tmp: Option<PathBuf>,
    pub overwrite: bool,
    pub list_themes: bool,
}

fn val(it: &mut std::slice::Iter<String>, name: &str) -> Result<String, String> {
    it.next().cloned().ok_or_else(|| format!("{name} thiếu giá trị"))
}

fn num<T: std::str::FromStr>(s: &str, name: &str) -> Result<T, String> {
    s.parse::<T>().map_err(|_| format!("{name} \"{s}\" không phải số hợp lệ"))
}

/// Phân tích tham số (không gồm tên chương trình). Lỗi là một dòng tiếng Việt; chương trình in kèm `USAGE` và thoát 64.
pub fn parse_args(args: &[String]) -> Result<Cli, String> {
    let (mut inputs, mut theme, mut out) = (Vec::<PathBuf>::new(), None::<String>, None::<PathBuf>);
    let (mut format_list, mut space_s) = ("jpeg".to_string(), "srgb".to_string());
    let (mut jq, mut wq) = (DEFAULT_JPEG_QUALITY as u32, DEFAULT_WEBP_QUALITY as u32);
    let (mut preview, mut no_preview) = (None::<u32>, false);
    let (mut with_baseline, mut no_skin, mut no_layers, mut overwrite, mut list_themes) = (false, false, false, false, false);
    let mut no_adapt = false;
    let (mut models, mut raw_cli, mut tmp) = (None::<PathBuf>, None::<PathBuf>, None::<PathBuf>);
    let (mut cube, mut cube_size) = (false, None::<usize>);
    let mut highlight = HighlightMode::rebuild(7).expect("rebuild7 hợp lệ");
    let (mut tile, mut timeout_s, mut max_memory_gb) = (2048u32, 600u64, 12u64);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--theme" => theme = Some(val(&mut it, "--theme")?),
            "--out" => out = Some(PathBuf::from(val(&mut it, "--out")?)),
            "--format" => format_list = val(&mut it, "--format")?,
            "--space" => space_s = val(&mut it, "--space")?,
            "--jpeg-quality" => jq = num(&val(&mut it, "--jpeg-quality")?, "--jpeg-quality")?,
            "--webp-quality" => wq = num(&val(&mut it, "--webp-quality")?, "--webp-quality")?,
            "--preview-long-edge" => preview = Some(num(&val(&mut it, "--preview-long-edge")?, "--preview-long-edge")?),
            "--no-preview" => no_preview = true,
            "--with-baseline" => with_baseline = true,
            "--no-skin" => no_skin = true,
            "--no-layers" => no_layers = true,
            "--no-adapt" => no_adapt = true,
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
            "--overwrite" => overwrite = true,
            "--list-themes" => list_themes = true,
            s if s.starts_with("--") => return Err(format!("tùy chọn lạ: {s}")),
            _ => inputs.push(PathBuf::from(a)),
        }
    }
    if list_themes {
        return Ok(Cli {
            inputs,
            theme: String::new(),
            out: PathBuf::new(),
            formats: Vec::new(),
            space: ColorSpace::Srgb,
            preview_long_edge: None,
            with_baseline,
            use_skin: false,
            use_layers: true,
            use_adapt: true,
            cube: None,
            models_dir: None,
            models_required: false,
            raw_cli,
            highlight,
            tile,
            timeout_s,
            max_memory_gb,
            tmp,
            overwrite,
            list_themes: true,
        });
    }
    let theme = theme.ok_or("thiếu --theme (dùng --list-themes để xem danh sách)")?;
    let out = out.ok_or("thiếu --out")?;
    if inputs.is_empty() {
        return Err("thiếu ảnh RAW hoặc thư mục đầu vào".to_string());
    }
    if no_preview && preview.is_some() {
        return Err("--no-preview và --preview-long-edge không dùng cùng nhau".to_string());
    }
    if no_skin && models.is_some() {
        return Err("--no-skin và --models không dùng cùng nhau".to_string());
    }
    let preview_long_edge = if no_preview { None } else { Some(preview.unwrap_or(1280)) };
    if preview_long_edge == Some(0) {
        return Err("--preview-long-edge phải lớn hơn 0".to_string());
    }
    if tile == 0 {
        return Err("--tile phải lớn hơn 0".to_string());
    }
    if timeout_s == 0 || max_memory_gb == 0 {
        return Err("--timeout-s và --max-memory-gb phải lớn hơn 0".to_string());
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
    let formats = parse_formats(&format_list, jq, wq)?;
    let space = parse_space(&space_s)?;
    check_combo(&formats, space)?;
    let (models_dir, models_required) = if no_skin { (None, false) } else { (Some(models.clone().unwrap_or_else(|| PathBuf::from("models"))), models.is_some()) };
    Ok(Cli {
        inputs,
        theme,
        out,
        formats,
        space,
        preview_long_edge,
        with_baseline,
        use_skin: !no_skin,
        use_layers: !no_layers,
        use_adapt: !no_adapt,
        cube,
        models_dir,
        models_required,
        raw_cli,
        highlight,
        tile,
        timeout_s,
        max_memory_gb,
        tmp,
        overwrite,
        list_themes: false,
    })
}

/// Chủ đề có sẵn theo id; lỗi liệt kê các id hợp lệ.
pub fn validate_theme(id: &str) -> Result<Theme, String> {
    let themes = builtin_themes().map_err(|e| format!("không đọc được chủ đề có sẵn: {e}"))?;
    let ids: Vec<String> = themes.iter().map(|t| t.id.clone()).collect();
    themes.into_iter().find(|t| t.id == id).ok_or_else(|| format!("không có chủ đề \"{id}\" (có: {})", ids.join(", ")))
}
