//! Công cụ so sánh phơi sáng cũ và mới (spec GĐ2f mục 3.3): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → với MỖI chủ đề có sẵn, tính bản CŨ (`NormalizeParams` GĐ2a:
//! `max_abs_ev` 4,0 và `clip_limit` 0,05; chủ đề bỏ ba luật tông của GĐ2f) và bản MỚI (mặc định hiện tại, chủ đề như trong `themes/`) → thu nhỏ trong không gian tuyến tính
//! (`edp_export::resize_linear`) → render GPU (đích sRGB) → JPEG. Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example exposure_compare -- <thư mục có <tên>.f32 và <tên>.json> <thư mục đích> <tên1,tên2,...> [--long-edge 1000]
//! Ghi `<thư mục đích>/<tên>_<chủ đề>_cu.jpg` và `_moi.jpg`, và in một dòng số cho mỗi cặp: EV, ràng buộc, tỷ lệ chạm trần, độ sáng trung bình, p05, p95, tông cuối.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_theme::{apply_theme, builtin_themes, Theme};
use std::path::Path;

/// Các luật tông thêm ở GĐ2f (bản cũ không có).
const NEW_RULE_IDS: [&str; 3] = ["lift-deep-shadows", "tame-bright-areas", "tame-clipping"];

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("dùng: exposure_compare <thư mục .f32> <thư mục đích> <tên1,tên2,...> [--long-edge N]");
        std::process::exit(64);
    }
    let (dir, out) = (Path::new(&args[0]), Path::new(&args[1]));
    let names: Vec<&str> = args[2].split(',').collect();
    let mut long_edge = 1000u32;
    if let Some(i) = args.iter().position(|a| a == "--long-edge") {
        long_edge = args[i + 1].parse().expect("--long-edge phải là số");
    }
    std::fs::create_dir_all(out).unwrap();
    let themes = builtin_themes().expect("đọc 5 chủ đề có sẵn");
    let old_params = |t: &Theme| NormalizeParams { mid_gray_luma: t.normalize.targets.mid_gray_luma, max_abs_ev: 4.0, clip_limit: 0.05 };
    let new_params = |t: &Theme| NormalizeParams { mid_gray_luma: t.normalize.targets.mid_gray_luma, ..NormalizeParams::default() };
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    for name in names {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let long = img.width.max(img.height);
        let n = long_edge.min(long);
        let small = resize_linear(&img, n).expect("resize");
        let scale = n as f64 / long as f64;
        println!("{name}: {}x{}", img.width, img.height);
        for t in &themes {
            let mut old_theme = t.clone();
            old_theme.rules.retain(|r| !NEW_RULE_IDS.contains(&r.id.as_str()));
            for (tag, theme, params) in [("cu", &old_theme, old_params(t)), ("moi", t, new_params(t))] {
                let an = analyze(&img, &params).expect("analyze");
                let res = apply_theme(theme, &an).expect("apply_theme");
                let rendered = pollster::block_on(r.render_with(&res.recipe, None, &small, RenderOpts { scale, output: OutputSpace::Srgb })).expect("render");
                let jpg = export(&rendered, &ExportMeta::default(), &ExportOptions { format: Format::Jpeg { quality: 90, chroma: Chroma::C444, progressive: false }, color_space: ColorSpace::Srgb }).expect("xuất JPEG");
                std::fs::write(out.join(format!("{name}_{}_{tag}.jpg", t.id)), jpg).unwrap();
                println!(
                    "  {} {tag}: EV {:+.2} ({:?}), chạm trần {:.4}, mean_luma {:.3}, p05 {:.4}, p95 {:.3}; tone.shadows {:+.0}, highlights {:+.0}",
                    t.id, an.exposure_ev, an.limited_by, an.clipped_highlights, an.mean_luma, an.luma_p05, an.luma_p95, res.recipe.tone.shadows, res.recipe.tone.highlights
                );
            }
        }
    }
}
