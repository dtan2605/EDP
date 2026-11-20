//! Gói ảnh duyệt gọn cho phục hồi vùng cháy (spec GĐ1c2 mục 3.5). Mỗi tệp PNG là một hàng 5 ô: Clip, Rebuild 3, 5, 7, 9; mọi ô là cùng một vùng
//! cắt (cửa sổ 400x300) quanh biên của vùng cháy lớn nhất của ảnh, render ở độ phân giải đầy đủ. Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example review_highlight -- <thư mục đích> <thư mục có clip.f32 rebuild3.f32 rebuild5.f32 rebuild7.f32 rebuild9.f32>
//! (mỗi `.f32` có `.json` cùng tên; sinh bằng `edp-raw-cli decode <raw> --out <thư mục> --highlight <chế độ>` rồi đổi tên tệp theo chế độ).
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::testutil::edge_window;
use edp_engine::{GpuImage, Renderer};
use std::path::{Path, PathBuf};

const NAMES: [&str; 5] = ["clip", "rebuild3", "rebuild5", "rebuild7", "rebuild9"];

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

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu tệp .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// Một hàng ô: mỗi ô là nguồn `i` render theo vùng `region` bằng cùng Recipe JSON, phóng `zoom` lần (gần nhất), ghép ngang.
fn row(r: &mut Renderer, srcs: &[GpuImage], json: &str, region: (u32, u32, u32, u32), zoom: u32, path: &Path) {
    let (x, y, cw, ch) = region;
    let gap = 6u32;
    let (tw, th) = (cw * zoom, ch * zoom);
    let n = srcs.len() as u32;
    let (w, h) = (n * tw + (n + 1) * gap, th + 2 * gap);
    let mut canvas = vec![32u8; (w * h * 3) as usize];
    let recipe = Recipe::from_json(json).unwrap();
    for (i, src) in srcs.iter().enumerate() {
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
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    std::fs::create_dir_all(&out).unwrap();
    // chọn vùng cắt từ ảnh rebuild9: cửa sổ có biên giữa vùng vượt 1,0 và vùng không vượt (cần thấy cả biên lẫn độ chuyển sắc)
    let last = read_f32(&dir.join("rebuild9.f32"));
    let (cw, ch) = (400.min(last.width), 300.min(last.height));
    let (rx, ry) = edge_window(&last, cw, ch, 50.min(cw).min(ch));
    let (iw, ih) = (last.width, last.height);
    drop(last);
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let srcs: Vec<GpuImage> = NAMES
        .iter()
        .map(|n| {
            let img = read_f32(&dir.join(format!("{n}.f32")));
            assert_eq!((img.width, img.height), (iw, ih), "{n}: kích thước khác rebuild9");
            r.upload(&img).unwrap()
        })
        .collect();
    let region = (rx, ry, cw, ch);
    let exp = |ev: f64| format!(r#"{{"base":{{"exposure":{ev}}}}}"#);
    let exp_hi = |ev: f64, hi: i32| format!(r#"{{"base":{{"exposure":{ev}}},"tone":{{"highlights":{hi}}}}}"#);
    row(&mut r, &srcs, &exp(0.0), region, 1, &out.join("1_phoi_sang_0.png"));
    row(&mut r, &srcs, &exp(-1.0), region, 1, &out.join("2_giam_1EV.png"));
    row(&mut r, &srcs, &exp(-2.0), region, 1, &out.join("3_giam_2EV.png"));
    row(&mut r, &srcs, &exp_hi(-1.0, -60), region, 1, &out.join("4_giam_1EV_highlights_am60.png"));
    let zoom_region = (rx + cw / 2 - 80.min(cw / 2), ry + ch / 2 - 60.min(ch / 2), 160.min(cw), 120.min(ch));
    row(&mut r, &srcs, &exp(-1.0), zoom_region, 3, &out.join("5_zoom_x3_giam_1EV.png"));
    let md = format!(
        "# Gói ảnh duyệt phục hồi vùng cháy GĐ1c2\n\nNguồn: ảnh {iw}x{ih}; mỗi tệp là một hàng 5 ô, từ trái sang phải: **Clip** (cột 1, chế độ hiện tại, kẹp ở 1,0), **Rebuild 3, 5, 7, 9** (cột 2 đến 5). \
Mọi ô cắt từ cùng một vùng {cw}x{ch} tại ({rx}, {ry}), chọn tự động là vùng có biên giữa vùng vượt 1,0 (cháy khi kẹp) và vùng không vượt (tệp 5 phóng 3 lần vùng giữa).\n\n\
- `1_phoi_sang_0.png`: không đổi phơi sáng. Năm ô gần như giống nhau (màn hình chỉ hiện tới 1,0).\n\
- `2_giam_1EV.png`: giảm phơi sáng 1 EV. Cột 1 (Clip) vùng cháy thành xám phẳng; cột 2 đến 5 nên hiện lại độ chuyển sắc.\n\
- `3_giam_2EV.png`: giảm 2 EV, kiểm tra mạnh hơn.\n\
- `4_giam_1EV_highlights_am60.png`: giảm 1 EV và kéo thanh highlights xuống 60.\n\
- `5_zoom_x3_giam_1EV.png`: vùng giữa phóng 3 lần ở giảm 1 EV: nhìn viền vùng cháy, ám màu, vệt hay răng cưa.\n\n\
Hướng dẫn chấm: docs/gd1/GD1c2-huong-dan-duyet-vung-chay.md. Lưu ý thời gian giải mã tăng nhanh theo mức (xem docs/gd1/GD1c2-results.md).\n"
    );
    std::fs::write(out.join("README.md"), md).unwrap();
    println!("đã ghi 5 ảnh và README.md vào {}", out.display());
}
