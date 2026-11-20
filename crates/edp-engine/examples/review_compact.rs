//! Gói ảnh duyệt GỌN cho GĐ1b2 (theo yêu cầu chủ dự án 2026-11-09: gói đầy đủ có quá nhiều ảnh giống nhau): chỉ MỘT ảnh RAW
//! do chủ dự án chọn, mỗi tệp PNG là một lưới hàng x cột, cột đầu luôn là ảnh gốc. Thêm một tệp so gamut mapping cũ và mới
//! trên ảnh tổng hợp `sat_grid`.
//! Dùng: cargo run --release -p edp-engine --example review_compact -- <thư mục đích> <tệp.f32>
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference;
use edp_engine::testutil::sat_grid;
use edp_engine::Renderer;
use std::path::{Path, PathBuf};

const BANDS: [&str; 8] = ["red", "orange", "yellow", "green", "aqua", "blue", "purple", "magenta"];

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

fn read_raw_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu tệp .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap();
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// Một lưới: mỗi hàng là danh sách Recipe JSON theo cột; ảnh `img` được dựng bằng GPU (hoặc CPU cắt từng kênh nếu `old_clip`).
fn grid(r: &mut Renderer, img: &ImageBuf, rows: &[(Vec<String>, bool)], path: &Path) {
    let gap = 6u32;
    let cols = rows.iter().map(|(c, _)| c.len()).max().unwrap() as u32;
    let (cw, ch) = (img.width, img.height);
    let (w, h) = (cols * cw + (cols + 1) * gap, rows.len() as u32 * ch + (rows.len() as u32 + 1) * gap);
    let mut canvas = vec![32u8; (w * h * 3) as usize];
    for (ri, (jsons, old_clip)) in rows.iter().enumerate() {
        for (ci, j) in jsons.iter().enumerate() {
            let recipe = Recipe::from_json(j).unwrap();
            let out = if *old_clip { reference::render_old_clip(&recipe, None, &img.quantize_f16()).unwrap() } else { pollster::block_on(r.render(&recipe, None, img)).unwrap() };
            let px = to_rgb8(&out);
            let (x0, y0) = (gap + ci as u32 * (cw + gap), gap + ri as u32 * (ch + gap));
            for y in 0..ch {
                let src = (y * cw * 3) as usize;
                let dst = (((y0 + y) * w + x0) * 3) as usize;
                canvas[dst..dst + (cw * 3) as usize].copy_from_slice(&px[src..src + (cw * 3) as usize]);
            }
        }
    }
    write_png(path, w, h, &canvas);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let raw = read_raw_f32(&PathBuf::from(args.next().expect("cần tệp .f32")));
    // exposure_ev tùy chọn: nhân ảnh nguồn với 2^ev trước khi dựng (cầu nối RAW không tự làm sáng)
    let ev: f64 = args.next().map(|s| s.parse().expect("exposure_ev là số")).unwrap_or(0.0);
    let k = 2f64.powf(ev) as f32;
    let raw = ImageBuf::new(raw.width, raw.height, raw.data.iter().map(|v| v * k).collect()).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let orig = "{}".to_string();

    // 1. saturation và vibrance: 2 hàng, 5 cột
    let sv = |field: &str| -> (Vec<String>, bool) {
        (["-100", "-50", "0", "50", "100"].iter().map(|v| format!(r#"{{"color":{{"{field}":{v}}}}}"#)).collect(), false)
    };
    grid(&mut r, &raw, &[sv("saturation"), sv("vibrance")], &out.join("1_saturation_vibrance.png"));

    // 2 đến 4. HSL: 8 hàng (mỗi dải), 3 cột: -100, gốc, +100
    for (n, field) in ["hue", "sat", "lum"].iter().enumerate() {
        let rows: Vec<(Vec<String>, bool)> = BANDS
            .iter()
            .map(|b| {
                let j = |v: i32| format!(r#"{{"color":{{"hsl":{{"{b}":{{"{field}":{v}}}}}}}}}"#);
                (vec![j(-100), orig.clone(), j(100)], false)
            })
            .collect();
        grid(&mut r, &raw, &rows, &out.join(format!("{}_hsl_{field}.png", n + 2)));
    }

    // 5. grading: cột gốc, nửa, đầy
    let wheel = |zone: &str, hue: i32, sat: i32, lum: i32, k: f64| format!(r#""{zone}":{{"hue":{hue},"sat":{},"lum":{}}}"#, (sat as f64 * k) as i32, (lum as f64 * k) as i32);
    let g = |parts: Vec<String>, k: f64| -> String { format!(r#"{{"color":{{"grade":{{{}}}}}}}"#, parts.iter().map(|p| p.replace("@K", &format!("{k}"))).collect::<Vec<_>>().join(",")) };
    let rows_spec: Vec<Vec<(&str, i32, i32, i32)>> = vec![
        vec![("shadows", 200, 60, -20)],                          // bóng tối xanh ngọc
        vec![("highlights", 40, 50, 15)],                         // vùng sáng cam
        vec![("midtones", 320, 40, 0)],                           // vùng giữa hồng tím
        vec![("shadows", 250, 80, 0), ("highlights", 30, 80, 0)], // split tone lam và cam
    ];
    let rows: Vec<(Vec<String>, bool)> = rows_spec
        .iter()
        .map(|zones| {
            let cols: Vec<String> = [0.0, 0.5, 1.0]
                .iter()
                .map(|k| if *k == 0.0 { orig.clone() } else { g(zones.iter().map(|(z, h, s, l)| wheel(z, *h, *s, *l, *k)).collect(), *k) })
                .collect();
            (cols, false)
        })
        .collect();
    grid(&mut r, &raw, &rows, &out.join("5_grading.png"));

    // 6. gamut mapping: cắt từng kênh cũ (hàng trên) và gamut mapping mới (hàng dưới) trên sat_grid
    let sg = sat_grid(24);
    grid(&mut r, &sg, &[(vec![orig.clone()], true), (vec![orig.clone()], false)], &out.join("6_gamut_cu_tren_moi_duoi_sat_grid.png"));

    let md = format!("# Gói ảnh duyệt gọn GĐ1b2\n\nẢnh nguồn đã được tăng sáng {ev:+} EV trước khi dựng (cầu nối RAW không tự làm sáng).\n\nMỗi tệp là một lưới; cột đầu hoặc cột giữa có ghi 0 luôn là ảnh gốc.\n\n\
- `1_saturation_vibrance.png`: hàng trên saturation, hàng dưới vibrance; cột -100, -50, 0, +50, +100.\n\
- `2_hsl_hue.png`, `3_hsl_sat.png`, `4_hsl_lum.png`: mỗi hàng một dải theo thứ tự red, orange, yellow, green, aqua, blue, purple, magenta; cột -100, gốc, +100.\n\
- `5_grading.png`: hàng 1 shadows hue 200 sat 60 lum -20; hàng 2 highlights hue 40 sat 50 lum 15; hàng 3 midtones hue 320 sat 40; hàng 4 shadows hue 250 sat 80 cộng highlights hue 30 sat 80; cột gốc, nửa mức, đủ mức.\n\
- `6_gamut_cu_tren_moi_duoi_sat_grid.png`: ảnh tổng hợp 216 màu bão hòa; hàng trên cắt từng kênh (cũ), hàng dưới gamut mapping (mới); chỉ chỗ màu ngoài gam sRGB khác nhau.\n");
    std::fs::write(out.join("README.md"), md).unwrap();
    println!("đã ghi 6 ảnh và README.md vào {}", out.display());
}
