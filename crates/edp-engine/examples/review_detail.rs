//! Gói ảnh duyệt gọn cho clarity và sharpen (spec GĐ1b3a mục 3.8). Mỗi tệp PNG là một hàng các ô; mọi ô là một vùng cắt của cùng
//! một ảnh đã render ở độ phân giải đầy đủ của ảnh nguồn (render theo vùng, nên cũng thử luôn đường halo). Cột đầu hoặc cột
//! ghi 0 là ảnh gốc.
//! Dùng: cargo run --release -p edp-engine --example review_detail -- <thư mục đích> [tệp.f32 [exposure_ev]]
//! Không có tệp .f32 thì dùng ảnh tổng hợp `detail_image(1600, 1066)`. Ảnh RAW nên có cạnh dài khoảng 1600 px
//! (`tools/raw-bridge/raw_to_f32.py --long-edge 1600`).
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::testutil::detail_image;
use edp_engine::Renderer;
use std::path::{Path, PathBuf};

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
    let data: Vec<f32> = std::fs::read(path).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// Một hàng ô: mỗi Recipe JSON được render theo vùng (x, y, cw, ch) của `src`, rồi phóng `zoom` lần (gần nhất) và ghép.
#[allow(clippy::too_many_arguments)]
fn row(r: &mut Renderer, src: &edp_engine::GpuImage, jsons: &[String], region: (u32, u32, u32, u32), zoom: u32, path: &Path) {
    let (x, y, cw, ch) = region;
    let gap = 6u32;
    let (tw, th) = (cw * zoom, ch * zoom);
    let n = jsons.len() as u32;
    let (w, h) = (n * tw + (n + 1) * gap, th + 2 * gap);
    let mut canvas = vec![32u8; (w * h * 3) as usize];
    for (i, j) in jsons.iter().enumerate() {
        let recipe = Recipe::from_json(j).unwrap();
        let out = pollster::block_on(r.render_region_with(&recipe, None, src, x, y, cw, ch, RenderOpts::default())).unwrap();
        let px = to_rgb8(&out);
        let x0 = gap + i as u32 * (tw + gap);
        for yy in 0..th {
            for xx in 0..tw {
                let s = (((yy / zoom) * cw + xx / zoom) * 3) as usize;
                let d = (((gap + yy) * w + x0 + xx) * 3) as usize;
                canvas[d..d + 3].copy_from_slice(&px[s..s + 3]);
            }
        }
    }
    write_png(path, w, h, &canvas);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let (mut img, label) = match args.next() {
        Some(p) => (read_raw_f32(&PathBuf::from(&p)), p),
        None => (detail_image(1600, 1066), "ảnh tổng hợp detail_image(1600, 1066)".to_string()),
    };
    let ev: f64 = args.next().map(|s| s.parse().expect("exposure_ev là số")).unwrap_or(0.0);
    let k = 2f64.powf(ev) as f32;
    img = ImageBuf::new(img.width, img.height, img.data.iter().map(|v| v * k).collect()).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let src = r.upload(&img).unwrap();
    let (cw, ch) = (400.min(img.width), 300.min(img.height));
    let region = ((img.width - cw) / 2, (img.height - ch) / 2, cw, ch);
    let orig = "{}".to_string();
    let clar = |v: i32| format!(r#"{{"detail":{{"clarity":{v}}}}}"#);
    let sharp = |a: i32, rad: f64, m: i32| format!(r#"{{"detail":{{"sharpen":{{"amount":{a},"radius":{rad},"masking":{m}}}}}}}"#);
    row(&mut r, &src, &[clar(-100), clar(-50), orig.clone(), clar(50), clar(100)], region, 1, &out.join("1_clarity.png"));
    row(&mut r, &src, &[orig.clone(), sharp(50, 1.0, 0), sharp(100, 1.0, 0), sharp(150, 1.0, 0)], region, 1, &out.join("2_sharpen_amount.png"));
    row(&mut r, &src, &[sharp(100, 0.5, 0), sharp(100, 1.0, 0), sharp(100, 2.0, 0), sharp(100, 3.0, 0)], region, 1, &out.join("3_sharpen_radius.png"));
    row(&mut r, &src, &[sharp(100, 1.5, 0), sharp(100, 1.5, 30), sharp(100, 1.5, 60), sharp(100, 1.5, 100)], region, 1, &out.join("4_sharpen_masking.png"));
    let combo = format!(r#"{{"detail":{{"clarity":50,"sharpen":{{"amount":100,"radius":1,"masking":30}}}}}}"#);
    row(&mut r, &src, &[orig.clone(), clar(50), sharp(100, 1.0, 30), combo], region, 1, &out.join("5_combo.png"));
    let zoom_region = (region.0 + cw / 2 - 80.min(cw / 2), region.1 + ch / 2 - 60.min(ch / 2), 160.min(cw), 120.min(ch));
    row(&mut r, &src, &[orig.clone(), clar(100), sharp(150, 1.5, 0), sharp(150, 1.5, 60)], zoom_region, 3, &out.join("6_zoom_canh_goc_clarity100_sharpen150_sharpen150mask60.png"));
    let md = format!(
        "# Gói ảnh duyệt gọn GĐ1b3a (clarity và sharpen)\n\nNguồn: {label}; tăng sáng {ev:+} EV. Mỗi tệp là một hàng ô; mọi ô cắt từ cùng một vùng {cw}x{ch} giữa ảnh (tệp 6 phóng 3 lần), ảnh render ở độ phân giải đầy đủ của nguồn ({}x{}).\n\n\
- `1_clarity.png`: clarity -100, -50, gốc, +50, +100.\n\
- `2_sharpen_amount.png`: sharpen amount gốc, 50, 100, 150 (radius 1, masking 0).\n\
- `3_sharpen_radius.png`: sharpen radius 0,5, 1, 2, 3 (amount 100, masking 0).\n\
- `4_sharpen_masking.png`: sharpen masking 0, 30, 60, 100 (amount 100, radius 1,5): masking cao thì vùng phẳng và nhiễu nhỏ không bị làm nét.\n\
- `5_combo.png`: gốc, clarity 50, sharpen (100, 1, 30), clarity 50 cộng sharpen (100, 1, 30).\n\
- `6_zoom_canh_goc_clarity100_sharpen150_sharpen150mask60.png`: vùng cạnh phóng 3 lần: gốc, clarity 100, sharpen 150 (radius 1,5), sharpen 150 với masking 60. Nhìn quầng sáng quanh cạnh và nhiễu.\n",
        img.width, img.height
    );
    std::fs::write(out.join("README.md"), md).unwrap();
    println!("đã ghi 6 ảnh và README.md vào {}", out.display());
}
