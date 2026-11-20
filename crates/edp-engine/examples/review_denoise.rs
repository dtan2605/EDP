//! Gói ảnh duyệt gọn cho khử nhiễu (spec GĐ1b3b mục 3.7). Mỗi tệp PNG là một hàng các ô; mọi ô là một vùng cắt của cùng một ảnh đã
//! render ở độ phân giải đầy đủ của ảnh nguồn (render theo vùng, nên cũng thử luôn đường halo). Nhiễu chỉ thấy đúng ở độ phân giải
//! gốc, nên dùng ảnh RAW chưa thu nhỏ (`tools/raw-bridge/raw_to_f32.py` KHÔNG có `--long-edge`).
//! Dùng: cargo run --release -p edp-engine --example review_denoise -- <thư mục đích> [tệp.f32 [exposure_ev [x y]]]
//! Không có tệp .f32 thì dùng ảnh tổng hợp `denoise_image(1600, 1066)`. `x y` là góc trên trái của vùng cắt 400x300 (mặc định: giữa ảnh).
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::testutil::denoise_image;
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
        None => (denoise_image(1600, 1066), "ảnh tổng hợp denoise_image(1600, 1066)".to_string()),
    };
    let ev: f64 = args.next().map(|s| s.parse().expect("exposure_ev là số")).unwrap_or(0.0);
    let k = 2f64.powf(ev) as f32;
    img = ImageBuf::new(img.width, img.height, img.data.iter().map(|v| v * k).collect()).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let src = r.upload(&img).unwrap();
    let (cw, ch) = (400.min(img.width), 300.min(img.height));
    let (rx, ry) = match (args.next(), args.next()) {
        (Some(a), Some(b)) => (a.parse::<u32>().expect("x").min(img.width - cw), b.parse::<u32>().expect("y").min(img.height - ch)),
        _ => ((img.width - cw) / 2, (img.height - ch) / 2),
    };
    let region = (rx, ry, cw, ch);
    let dn = |l: i32, c: i32| format!(r#"{{"detail":{{"denoise":{{"luma":{l},"chroma":{c}}}}}}}"#);
    row(&mut r, &src, &[dn(0, 0), dn(20, 0), dn(40, 0), dn(70, 0), dn(100, 0)], region, 1, &out.join("1_luma.png"));
    row(&mut r, &src, &[dn(0, 0), dn(0, 20), dn(0, 40), dn(0, 70), dn(0, 100)], region, 1, &out.join("2_chroma.png"));
    row(&mut r, &src, &[dn(0, 0), dn(10, 20), dn(20, 25), dn(50, 50), dn(100, 100)], region, 1, &out.join("3_chu_de_va_ket_hop.png"));
    let zoom_region = (region.0 + cw / 2 - 80.min(cw / 2), region.1 + ch / 2 - 60.min(ch / 2), 160.min(cw), 120.min(ch));
    row(&mut r, &src, &[dn(0, 0), dn(40, 0), dn(100, 0), dn(0, 70), dn(70, 70)], zoom_region, 3, &out.join("4_zoom_x3_luma40_luma100_chroma70_ca_hai70.png"));
    let both = r#"{"detail":{"clarity":30,"sharpen":{"amount":60,"radius":1,"masking":20},"denoise":{"luma":20,"chroma":25}}}"#.to_string();
    let no_dn = r#"{"detail":{"clarity":30,"sharpen":{"amount":60,"radius":1,"masking":20}}}"#.to_string();
    row(&mut r, &src, &[dn(0, 0), no_dn, both], region, 1, &out.join("5_cung_clarity_sharpen.png"));
    let md = format!(
        "# Gói ảnh duyệt gọn GĐ1b3b (khử nhiễu)\n\nNguồn: {label}; tăng sáng {ev:+} EV. Mỗi tệp là một hàng ô; mọi ô cắt từ cùng một vùng {cw}x{ch} tại ({rx}, {ry}) (tệp 4 phóng 3 lần vùng giữa), ảnh render ở độ phân giải đầy đủ của nguồn ({}x{}).\n\n\
- `1_luma.png`: luma 0 (gốc), 20, 40, 70, 100 (chroma 0).\n\
- `2_chroma.png`: chroma 0 (gốc), 20, 40, 70, 100 (luma 0): nhìn vệt màu và màu có bị nhạt hay tràn qua cạnh.\n\
- `3_chu_de_va_ket_hop.png`: gốc, (luma 10, chroma 20), (20, 25) là khoảng của các chủ đề, (50, 50), (100, 100).\n\
- `4_zoom_x3_...png`: vùng giữa phóng 3 lần: gốc, luma 40, luma 100, chroma 70, cả hai 70. Nhìn hạt nhiễu, chi tiết da và cạnh.\n\
- `5_cung_clarity_sharpen.png`: gốc, clarity 30 cộng sharpen (60, 1, 20) không khử nhiễu, và cùng clarity cộng sharpen có khử nhiễu (20, 25): khử nhiễu chạy trước nên clarity và sharpen không khuếch đại nhiễu.\n\nHướng dẫn chấm chroma (cần thấy, không được thấy, cách chọn cột): docs/gd1/GD1b3b-huong-dan-duyet-chroma.md.\n",
        img.width, img.height
    );
    std::fs::write(out.join("README.md"), md).unwrap();
    println!("đã ghi 5 ảnh và README.md vào {}", out.display());
}
