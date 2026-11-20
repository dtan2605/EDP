//! GĐ1c2: engine với dữ liệu thật vượt 1,0. Đọc ảnh đã phục hồi vùng cháy (`.f32` cùng `.json`) do `edp-raw-cli decode ... --highlight
//! rebuildN` sinh (đường dẫn trong biến môi trường `EDP_HIGHLIGHT_F32`), cắt cửa sổ 512x512 quanh vùng cháy lớn nhất, rồi so GPU với tham
//! chiếu CPU f64 trên 3 backend native. Thiếu biến hoặc thiếu tệp thì test HỎNG (không bỏ qua im lặng). Ảnh thật có thể chứa người: test chỉ đếm
//! và so số, không ghi ảnh ra đâu.
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{self, RenderOpts};
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::path::PathBuf;

fn read_f32(path: &std::path::Path) -> ImageBuf {
    let meta: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path.with_extension("json")).unwrap_or_else(|e| panic!("thiếu tệp .json cùng tên với {}: {e}", path.display()))).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("không đọc được {}: {e}", path.display()));
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn crop(img: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> ImageBuf {
    let mut data = Vec::with_capacity((w * h * 3) as usize);
    for yy in y..y + h {
        let s = ((yy * img.width + x) * 3) as usize;
        data.extend_from_slice(&img.data[s..s + (w * 3) as usize]);
    }
    ImageBuf::new(w, h, data).unwrap()
}

#[test]
fn gpu_matches_cpu_reference_on_real_recovered_highlights_on_every_backend() {
    let path = PathBuf::from(std::env::var("EDP_HIGHLIGHT_F32").expect("đặt EDP_HIGHLIGHT_F32 = tệp .f32 do edp-raw-cli decode --highlight rebuildN sinh"));
    let full = read_f32(&path);
    let (x, y) = brightest_window(&full, 512, 512, 64);
    let img = crop(&full, x, y, 512.min(full.width), 512.min(full.height));
    let over = img.data.chunks_exact(3).filter(|p| p[0].max(p[1]).max(p[2]) > 1.0).count();
    let max = img.data.iter().cloned().fold(0.0f32, f32::max);
    println!("ảnh {}x{}; cửa sổ {}x{} tại ({x}, {y}): {over} pixel vượt 1,0 trên {}; giá trị lớn nhất {max:.4}", full.width, full.height, img.width, img.height, img.width * img.height);
    assert!(over > 0 && max > 1.0, "cửa sổ phải chứa dữ liệu vượt 1,0 (ảnh phải ở chế độ rebuild)");
    let recipes = [
        ("exp_-1", r#"{"base":{"exposure":-1}}"#),
        ("exp_-1_highlights_-50", r#"{"base":{"exposure":-1},"tone":{"highlights":-50,"whites":-20}}"#),
        ("exp_-2_highlights_-80", r#"{"base":{"exposure":-2},"tone":{"highlights":-80,"whites":-30,"contrast":15}}"#),
    ];
    let cpu: Vec<ImageBuf> = recipes
        .iter()
        .map(|(_, j)| {
            let r = Recipe::from_json(j).unwrap();
            reference::render_with(&r, None, &img.quantize_f16(), RenderOpts::default()).unwrap()
        })
        .collect();
    for (bname, sel) in [("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12()), ("warp", AdapterSelector::warp())] {
        let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (i, (name, j)) in recipes.iter().enumerate() {
            let r = Recipe::from_json(j).unwrap();
            let gpu = pollster::block_on(rd.render_with(&r, None, &img, RenderOpts::default())).unwrap();
            let d = diff(&gpu, &cpu[i]);
            println!("{bname} / {name}: ΔE2000 tối đa {:.6}, lệch 8-bit tối đa {}", d.max_de2000, d.max_level8);
            assert!(within_tolerance(&d), "{bname} / {name}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
        }
    }
}
