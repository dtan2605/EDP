//! Công cụ so sánh lớp vùng tự động (spec GĐ2g mục 3.7): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → với MỖI chủ đề có sẵn, bản CŨ (GĐ2f: chủ đề không lớp vùng, có `skin_fraction`)
//! và bản MỚI (GĐ2g: `auto_edit_with_subject`, mặt nạ mềm da và người từ model) → thu nhỏ trong không gian tuyến tính (`edp_export::resize_linear`) → render GPU (đích sRGB) → JPEG.
//! Ghi thêm `<tên>_mask.jpg`: mặt nạ da (trái) và mặt nạ người (phải) đen trắng. Ảnh thật có thể chứa người: chỉ chủ dự án xem; công cụ này chỉ ghi tệp và in số.
//! Dùng: cargo run --release -p edp-engine --example subject_compare -- <thư mục có <tên>.f32 và <tên>.json> <thư mục đích> <tên1,tên2,...> <model .onnx> [--long-edge 1000]
//! Ghi `<thư mục đích>/<tên>_<chủ đề>_cu.jpg` và `_moi.jpg` (cùng cách đặt tên với `exposure_compare`, ghép bằng `tools/themes/compare_sheets.py`), `<tên>_mask.jpg`,
//! và in một dòng số cho mỗi chủ đề: EV, `person_fraction`, `skin_luma`, EV lớp da, nhiệt độ lớp da, EV lớp nền, lý do bỏ qua.
use edp_core::{ImageBuf, SubjectMasks};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_mask::SkinModel;
use edp_theme::{auto_edit_with_skin, auto_edit_with_subject, builtin_themes};
use std::path::Path;

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn jpeg(img: &ImageBuf) -> Vec<u8> {
    export(img, &ExportMeta::default(), &ExportOptions { format: Format::Jpeg { quality: 90, chroma: Chroma::C444, progressive: false }, color_space: ColorSpace::Srgb }).expect("xuất JPEG")
}

/// Hai mặt nạ đen trắng cạnh nhau (chiều cao `h`, tỷ lệ theo ảnh `w` x `h` của ảnh nhỏ).
fn mask_sheet(m: &SubjectMasks, w: u32, h: u32) -> ImageBuf {
    let (pw, ph) = (400u32, (400.0 * h as f64 / w as f64).round().max(1.0) as u32);
    let mut out = ImageBuf::zeros(pw * 2 + 8, ph);
    for y in 0..ph {
        for x in 0..pw * 2 + 8 {
            let (panel, px) = if x < pw { (&m.skin, x) } else if x >= pw + 8 { (&m.person, x - pw - 8) } else { continue };
            let v = panel.sample((px as f64 + 0.5) / pw as f64, (y as f64 + 0.5) / ph as f64) as f32;
            out.set_pixel(x, y, [v, v, v]);
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 4 {
        eprintln!("dùng: subject_compare <thư mục .f32> <thư mục đích> <tên1,tên2,...> <model .onnx> [--long-edge N]");
        std::process::exit(64);
    }
    let (dir, out) = (Path::new(&args[0]), Path::new(&args[1]));
    let names: Vec<&str> = args[2].split(',').collect();
    let model = SkinModel::load(Path::new(&args[3])).expect("nạp model da");
    let mut long_edge = 1000u32;
    if let Some(i) = args.iter().position(|a| a == "--long-edge") {
        long_edge = args[i + 1].parse().expect("--long-edge phải là số");
    }
    std::fs::create_dir_all(out).unwrap();
    let themes = builtin_themes().expect("đọc 5 chủ đề có sẵn");
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    for name in names {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let long = img.width.max(img.height);
        let n = long_edge.min(long);
        let small = resize_linear(&img, n).expect("resize");
        let scale = n as f64 / long as f64;
        println!("{name}: {}x{}", img.width, img.height);
        // chạy model một lần cho cả 5 chủ đề (EV chuẩn hóa như nhau: mid_gray_luma của 5 chủ đề cùng 0,18)
        let mut cache: Option<(f64, f64, SubjectMasks)> = None;
        for t in &themes {
            let mut estimate = |i: &ImageBuf, ev: f64| -> Result<(f64, SubjectMasks), String> {
                if cache.as_ref().is_none_or(|c| c.0 != ev) {
                    let (e, m) = model.estimate_masks(i, ev).map_err(|e| e.to_string())?;
                    cache = Some((ev, e.skin_fraction, m));
                }
                let c = cache.as_ref().unwrap();
                Ok((c.1, c.2.clone()))
            };
            let old = auto_edit_with_skin(&img, t, |i, ev| estimate(i, ev).map(|c| c.0)).expect("auto_edit_with_skin");
            let new = auto_edit_with_subject(&img, t, &mut estimate).expect("auto_edit_with_subject");
            for (tag, res) in [("cu", &old), ("moi", &new)] {
                let rendered = pollster::block_on(r.render_with_masks(&res.recipe, None, &small, RenderOpts { scale, output: edp_core::OutputSpace::Srgb }, &res.masks)).expect("render");
                std::fs::write(out.join(format!("{name}_{}_{tag}.jpg", t.id)), jpeg(&rendered)).unwrap();
            }
            let s = new.subject.as_ref();
            println!(
                "  {}: EV {:+.2} (offset {:+.2}); layers {:?}; person {}; skin_luma {}; skin_ev {}; skin_temp {}; bg_ev {}; wb {:?}; bỏ qua {:?}",
                t.id,
                new.analysis.exposure_ev,
                t.normalize.exposure_offset,
                new.recipe.layers.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(),
                s.map_or("-".into(), |s| format!("{:.4}", s.person_fraction)),
                s.and_then(|s| s.skin_luma).map_or("-".into(), |v| format!("{v:.4}")),
                s.and_then(|s| s.skin_ev).map_or("-".into(), |v| format!("{v:+.2}")),
                s.and_then(|s| s.skin_temp).map_or("-".into(), |v| format!("{v:+.1}")),
                s.and_then(|s| s.background_ev).map_or("-".into(), |v| format!("{v:+.2}")),
                new.recipe.base.wb.mode,
                s.map_or(Vec::new(), |s| s.skipped.clone()),
            );
        }
        if let Some((_, _, m)) = &cache {
            std::fs::write(out.join(format!("{name}_mask.jpg")), jpeg(&mask_sheet(m, small.width, small.height))).unwrap();
        }
    }
}
