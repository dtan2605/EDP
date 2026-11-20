//! Gói ảnh duyệt cho chuẩn hóa phơi sáng tự động (spec GĐ2a mục 3.4 điểm 4). Mỗi ảnh một tệp PNG, một hàng 4 cột là CẢ khung ảnh thu nhỏ:
//! EV 0; tự động (L 2%, ±2); tự động (L 5%, ±2); tự động (L 5%, ±4). EV được tính trên ảnh đầy đủ bằng `edp_analyze::analyze`, ảnh thu nhỏ chỉ để xem.
//! Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example review_exposure -- <thư mục đích> <thư mục có nef/arw/cr2/cr3/r6/white .f32 và .json>
use edp_analyze::{analyze, Analysis, NormalizeParams};
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use std::path::{Path, PathBuf};

const NAMES: [&str; 6] = ["nef", "arw", "cr2", "cr3", "r6", "white"];
/// (nhãn cột, clip_limit, max_abs_ev); cột đầu (EV 0) không phân tích.
const SETS: [(&str, f64, f64); 3] = [("tự động L 2%, ±2 EV", 0.02, 2.0), ("tự động L 5%, ±2 EV", 0.05, 2.0), ("tự động L 5%, ±4 EV", 0.05, 4.0)];
const THUMB_W: u32 = 800;

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu tệp .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được tệp .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// Thu nhỏ theo hệ số nguyên bằng trung bình diện tích trong không gian tuyến tính (chiều rộng ra không quá `max_w`).
fn thumb(img: &ImageBuf, max_w: u32) -> ImageBuf {
    let f = img.width.div_ceil(max_w).max(1);
    let (w, h) = (img.width / f, img.height / f);
    let mut data = Vec::with_capacity((w * h * 3) as usize);
    let k = (f * f) as f64;
    for y in 0..h {
        for x in 0..w {
            let mut s = [0f64; 3];
            for dy in 0..f {
                for dx in 0..f {
                    let i = (((y * f + dy) * img.width + x * f + dx) * 3) as usize;
                    for c in 0..3 {
                        s[c] += img.data[i + c] as f64;
                    }
                }
            }
            data.extend(s.iter().map(|v| (v / k) as f32));
        }
    }
    ImageBuf::new(w, h, data).unwrap()
}

fn to_rgb8(img: &ImageBuf) -> Vec<u8> {
    img.data.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect()
}

fn write_png(path: &Path, w: u32, h: u32, rgb8: &[u8]) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut enc = png::Encoder::new(file, w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgb8).unwrap();
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    std::fs::create_dir_all(&out).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let mut readme = String::from(
        "# Gói ảnh duyệt chuẩn hóa phơi sáng GĐ2a\n\nMỗi tệp PNG là một hàng 4 cột, mỗi cột là cả khung ảnh thu nhỏ (độ rộng khoảng 800 px), từ trái sang phải: **EV 0** (không chỉnh), **tự động L 2%, ±2 EV**, \
**tự động L 5%, ±2 EV**, **tự động L 5%, ±4 EV**. L là tỷ lệ pixel được phép vượt 1,0 (cháy) sau khi chỉnh; ±N là giới hạn EV mỗi chiều. Recipe chỉ có `base.exposure`, không có tone hay màu.\n\n\
Hướng dẫn chấm: docs/gd2/GD2a-huong-dan-duyet-phoi-sang.md.\n\n",
    );
    for (i, name) in NAMES.iter().enumerate() {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let analyses: Vec<(&str, Analysis)> = SETS
            .iter()
            .map(|(label, clip, max_ev)| (*label, analyze(&img, &NormalizeParams { clip_limit: *clip, max_abs_ev: *max_ev, ..NormalizeParams::default() }).expect("analyze")))
            .collect();
        let small = thumb(&img, THUMB_W);
        let (iw, ih) = (img.width, img.height);
        drop(img);
        let (tw, th) = (small.width, small.height);
        let evs: Vec<f64> = std::iter::once(0.0).chain(analyses.iter().map(|(_, a)| a.exposure_ev)).collect();
        let gap = 6u32;
        let n = evs.len() as u32;
        let (w, h) = (n * tw + (n + 1) * gap, th + 2 * gap);
        let mut canvas = vec![32u8; (w * h * 3) as usize];
        for (c, ev) in evs.iter().enumerate() {
            let recipe = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev}}}}}"#)).unwrap();
            let px = to_rgb8(&pollster::block_on(r.render_with(&recipe, None, &small, RenderOpts::default())).unwrap());
            let x0 = gap + c as u32 * (tw + gap);
            for y in 0..th {
                let s = (y * tw * 3) as usize;
                let d = (((gap + y) * w + x0) * 3) as usize;
                canvas[d..d + (tw * 3) as usize].copy_from_slice(&px[s..s + (tw * 3) as usize]);
            }
        }
        let file = format!("{}_{name}.png", i + 1);
        write_png(&out.join(&file), w, h, &canvas);
        readme.push_str(&format!("## `{file}` — {name}, ảnh {iw}x{ih}, thu nhỏ {tw}x{th}\n\n| Cột | EV | Giới hạn | Trung vị Y sau (suy ra) | Pixel cháy sau | Trung bình Y sau |\n|---|---|---|---|---|---|\n| 1: EV 0 | +0,00 | — | — | — | — |\n"));
        for (c, (label, a)) in analyses.iter().enumerate() {
            readme.push_str(&format!("| {}: {label} | {:+.2} | {:?} | {:.4} | {:.2}% | {:.4} |\n", c + 2, a.exposure_ev, a.limited_by, 0.18 * (a.exposure_ev - a.ev_to_mid_gray).exp2(), a.clipped_highlights * 100.0, a.mean_luma));
        }
        readme.push('\n');
        println!("{name}: EV {:?}", evs);
    }
    std::fs::write(out.join("README.md"), readme).unwrap();
    println!("đã ghi {} ảnh và README.md vào {}", NAMES.len(), out.display());
}
