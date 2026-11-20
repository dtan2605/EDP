//! Công cụ duyệt chủ đề (spec GĐ2b mục 3.8): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → `auto_edit` cho từng chủ đề trên ẢNH ĐẦY ĐỦ → thu nhỏ trong không gian tuyến tính
//! (`edp_export::resize_linear`) → render GPU (đích sRGB) → PNG 8-bit. Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example theme_review -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> [--names nef,arw,cr2,cr3,r6,white] [--long-edge 1280] [--skin-model models/selfie_multiclass_256x256.onnx]
//! Có `--skin-model` (GĐ2d): nạp model một lần và dùng `auto_edit_with_skin` (EV chuẩn hóa của từng chủ đề) nên luật `protect-skin` chạy; không có thì `skin_fraction` vắng như GĐ2c.
//! Với mỗi ảnh `<tên>` ghi vào `<thư mục đích>/<tên>/`: `baseline.png` (chỉ chuẩn hóa phơi sáng của GĐ2a, Recipe trung tính), `<id chủ đề>.png`, `<id chủ đề>.recipe.json`,
//! và bảng ghép `contact_<tên>.png` (lưới 3 cột × 2 hàng, mỗi ô cạnh dài bằng nửa `--long-edge`; thứ tự: baseline, studio-pro, dreamy-muse / neutral-muse, elegant, warm-film).
//! `<thư mục đích>/report.json`: EV, số liệu ảnh, quy tắc nào chạy hay bị bỏ, trường bị kẹp, ghi chú từng chủ đề.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_mask::SkinModel;
use edp_theme::{auto_edit, auto_edit_with_skin, builtin_themes, RuleStatus};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn render(r: &mut Renderer, recipe: &Recipe, small: &ImageBuf, scale: f64) -> ImageBuf {
    pollster::block_on(r.render_with(recipe, None, small, RenderOpts { scale, output: OutputSpace::Srgb })).expect("render")
}

fn png(img: &ImageBuf) -> Vec<u8> {
    export(img, &ExportMeta::default(), &ExportOptions { format: Format::png(PngDepth::Eight), color_space: ColorSpace::Srgb }).expect("xuất PNG")
}

/// Ghép các ảnh (đã mã hóa sRGB) vào lưới 3 cột × 2 hàng; mỗi ô là hình vuông `cell`, ảnh đặt giữa ô, nền xám đậm.
fn sheet(tiles: &[ImageBuf], cell: u32) -> ImageBuf {
    let (cols, rows) = (3u32, 2u32);
    let mut out = ImageBuf::zeros(cols * cell, rows * cell);
    for y in 0..out.height {
        for x in 0..out.width {
            out.set_pixel(x, y, [0.12, 0.12, 0.12]);
        }
    }
    for (i, t) in tiles.iter().enumerate() {
        let (ox, oy) = ((i as u32 % cols) * cell + (cell - t.width) / 2, (i as u32 / cols) * cell + (cell - t.height) / 2);
        for y in 0..t.height {
            for x in 0..t.width {
                out.set_pixel(ox + x, oy + y, t.pixel(x, y));
            }
        }
    }
    out
}

fn status_json(s: &RuleStatus) -> serde_json::Value {
    match s {
        RuleStatus::Applied => json!("applied"),
        RuleStatus::NotMatched => json!("not_matched"),
        RuleStatus::Skipped(why) => json!({"skipped": why}),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6", "white"].iter().map(|s| s.to_string()).collect();
    let mut long_edge = 1280u32;
    let mut skin_model: Option<SkinModel> = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = args.next().expect("thiếu danh sách tên").split(',').map(|s| s.to_string()).collect(),
            "--long-edge" => long_edge = args.next().expect("thiếu số").parse().expect("--long-edge phải là số"),
            "--skin-model" => skin_model = Some(SkinModel::load(Path::new(&args.next().expect("thiếu đường dẫn model"))).expect("nạp model da")),
            other => panic!("tham số lạ: {other}"),
        }
    }
    let themes = builtin_themes().expect("đọc 5 chủ đề có sẵn");
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let mut report = serde_json::Map::new();
    for name in &names {
        let dst = out.join(name);
        std::fs::create_dir_all(&dst).unwrap();
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let long = img.width.max(img.height);
        let t = Instant::now();
        let base_ev = analyze(&img, &NormalizeParams::default()).expect("analyze").exposure_ev;
        let big = long_edge.min(long);
        let half = (long_edge / 2).min(long);
        let (big_img, half_img) = (resize_linear(&img, big).expect("resize"), resize_linear(&img, half).expect("resize"));
        let results: Vec<_> = themes
            .iter()
            .map(|th| {
                let r = match &skin_model {
                    Some(m) => auto_edit_with_skin(&img, th, |i, ev| m.estimate(i, ev).map(|e| e.skin_fraction).map_err(|e| e.to_string())),
                    None => auto_edit(&img, th),
                };
                (th, r.unwrap_or_else(|e| panic!("{name}/{}: {e}", th.id)))
            })
            .collect();
        let (iw, ih) = (img.width, img.height);
        drop(img);
        let baseline = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{base_ev}}}}}"#)).unwrap();
        let mut tiles = vec![render(&mut r, &baseline, &half_img, half as f64 / long as f64)];
        std::fs::write(dst.join("baseline.png"), png(&render(&mut r, &baseline, &big_img, big as f64 / long as f64))).unwrap();
        let mut per_theme = serde_json::Map::new();
        for (th, res) in &results {
            std::fs::write(dst.join(format!("{}.recipe.json", th.id)), serde_json::to_string_pretty(&res.recipe).unwrap()).unwrap();
            std::fs::write(dst.join(format!("{}.png", th.id)), png(&render(&mut r, &res.recipe, &big_img, big as f64 / long as f64))).unwrap();
            tiles.push(render(&mut r, &res.recipe, &half_img, half as f64 / long as f64));
            let a = &res.analysis;
            per_theme.insert(
                th.id.clone(),
                json!({
                    "exposure": res.recipe.base.exposure,
                    "rules": res.rules.iter().map(|o| json!({"id": o.id, "status": status_json(&o.status)})).collect::<Vec<_>>(),
                    "clamped": res.clamped.iter().map(|c| json!({"path": c.path, "before": c.before, "after": c.after})).collect::<Vec<_>>(),
                    "notes": res.notes,
                    "analysis": {"exposure_ev": a.exposure_ev, "limited_by": format!("{:?}", a.limited_by), "mean_luma": a.mean_luma, "luma_p05": a.luma_p05, "luma_p95": a.luma_p95,
                                 "clipped_highlights": a.clipped_highlights, "clipped_shadows": a.clipped_shadows, "mean_saturation": a.mean_saturation, "mean_hue_warmth": a.mean_hue_warmth, "skin_fraction": a.skin_fraction,
                                 "wb": {"applied": a.wb.applied, "clamped": a.wb.clamped, "reason": format!("{:?}", a.wb.reason), "kelvin": a.wb.kelvin, "tint": a.wb.tint, "raw_kelvin": a.wb.raw_kelvin,
                                        "raw_tint": a.wb.raw_tint, "cast_mired": a.wb.cast_mired, "neutral_count": a.wb.neutral_count, "neutral_fraction": a.wb.neutral_fraction}},
                }),
            );
        }
        std::fs::write(out.join(format!("contact_{name}.png")), png(&sheet(&tiles, half))).unwrap();
        println!("{name}: nguồn {iw}x{ih} → {}x{} (bảng ghép ô {half}); EV chuẩn hóa {base_ev:+.4}; {:.1} s", big_img.width, big_img.height, t.elapsed().as_secs_f64());
        for (th, res) in &results {
            let applied: Vec<&str> = res.rules.iter().filter(|o| o.status == RuleStatus::Applied).map(|o| o.id.as_str()).collect();
            let skipped = res.rules.iter().filter(|o| matches!(o.status, RuleStatus::Skipped(_))).count();
            println!("  {}: EV {:+.3}; quy tắc đã áp {:?}; bỏ qua {skipped}; trường bị kẹp {}", th.id, res.recipe.base.exposure, applied, res.clamped.len());
        }
        report.insert(name.clone(), json!({"width": iw, "height": ih, "baseline_ev": base_ev, "sheet_order": ["baseline", "studio-pro", "dreamy-muse", "neutral-muse", "elegant", "warm-film"], "themes": per_theme}));
    }
    std::fs::write(out.join("report.json"), serde_json::to_string_pretty(&serde_json::Value::Object(report)).unwrap()).unwrap();
    println!("đã ghi {}", out.join("report.json").display());
}
