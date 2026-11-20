//! GĐ1b3b: so GPU với bản tham chiếu CPU f64 cho khử nhiễu (non-local means) trên ảnh nhiễu; render theo tile có halo giống từng
//! bit với render nguyên ảnh; vài tính chất đo trực tiếp trên GPU. Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{self, RenderOpts};
use edp_engine::testutil::*;
use edp_engine::Renderer;

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![
        ("nvidia_vulkan", AdapterSelector::nvidia_vulkan()),
        ("nvidia_dx12", AdapterSelector::nvidia_dx12()),
        ("warp", AdapterSelector::warp()),
    ]
}

fn renderer() -> Renderer {
    pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap()
}

#[test]
fn b3b_gpu_matches_cpu_reference_for_denoise_cases_on_every_backend() {
    let img = denoise_image(160, 100);
    let cases = denoise_cases();
    // tham chiếu CPU nhận ảnh vào đã qua f16 (hợp đồng lưu f16 của engine), tính một lần cho mọi backend
    let cpu: Vec<ImageBuf> = cases
        .iter()
        .map(|(_, r)| {
            let lut = lut_for(r);
            reference::render_with(r, lut.as_ref(), &img.quantize_f16(), RenderOpts::default()).unwrap()
        })
        .collect();
    for (bname, sel) in backends() {
        let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        for (i, (name, r)) in cases.iter().enumerate() {
            let lut = lut_for(r);
            let gpu = pollster::block_on(rd.render_with(r, lut.as_ref(), &img, RenderOpts::default())).unwrap();
            let d = diff(&gpu, &cpu[i]);
            if d.max_de2000 > worst_de {
                worst_de = d.max_de2000;
                worst_case = name.clone();
            }
            worst_lv = worst_lv.max(d.max_level8);
            assert!(within_tolerance(&d), "{bname} / {name}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
        }
        println!("backend {bname}: {} ca khử nhiễu trên 160x100, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", cases.len());
    }
}

#[test]
fn b3b_tiled_render_with_halo_is_bit_identical_to_whole_render() {
    let img = denoise_image(96, 64);
    for (bname, sel) in backends() {
        let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (name, r) in denoise_cases() {
            let lut = lut_for(&r);
            let whole = pollster::block_on(rd.render_with(&r, lut.as_ref(), &img, RenderOpts::default())).unwrap();
            // gồm tile hẹp hơn halo khử nhiễu (7 px) và tile không chia hết
            for (tw, th) in [(37u32, 23u32), (101, 16), (5, 64)] {
                let tiled = pollster::block_on(rd.render_tiled_with(&r, lut.as_ref(), &img, tw, th, RenderOpts::default())).unwrap();
                assert_eq!(tiled.data, whole.data, "{bname} / {name} / tile {tw}x{th} khác render nguyên ảnh");
            }
        }
    }
}

#[test]
fn b3b_zero_denoise_recipes_are_bit_identical_to_the_plain_render() {
    let mut rd = renderer();
    let img = denoise_image(96, 64);
    let plain = pollster::block_on(rd.render(&Recipe::from_json("{}").unwrap(), None, &img)).unwrap();
    let zero = Recipe::from_json(r#"{"detail":{"denoise":{"luma":0,"chroma":0}}}"#).unwrap();
    let o = pollster::block_on(rd.render(&zero, None, &img)).unwrap();
    assert_eq!(o.data, plain.data);
}

#[test]
fn b3b_gpu_denoise_reduces_flat_noise_keeps_edges_and_leaves_flat_images_alone() {
    let mut rd = renderer();
    // ảnh phẳng không đổi
    let flat = ImageBuf::new(40, 30, vec![0.2; 40 * 30 * 3]).unwrap();
    let strong = Recipe::from_json(r#"{"detail":{"denoise":{"luma":100,"chroma":100}}}"#).unwrap();
    let plain = pollster::block_on(rd.render(&Recipe::from_json("{}").unwrap(), None, &flat)).unwrap();
    let o = pollster::block_on(rd.render(&strong, None, &flat)).unwrap();
    for i in 0..plain.data.len() {
        assert!((plain.data[i] - o.data[i]).abs() < 2e-3, "i={i}: {} vs {}", plain.data[i], o.data[i]);
    }
    // vùng phẳng có nhiễu: độ lệch chuẩn của kênh xanh (đã mã hóa) giảm rõ; cạnh bậc giữ nguyên
    let (w, h) = (64u32, 40u32);
    let mut g = Lcg(41);
    let mut data = Vec::new();
    for _y in 0..h {
        for x in 0..w {
            let base = if x < 32 { 0.1 } else { 0.4 };
            for _c in 0..3 {
                data.push(base + 0.03 * (g.next_f32() - 0.5));
            }
        }
    }
    let noisy = ImageBuf::new(w, h, data).unwrap();
    let before = pollster::block_on(rd.render(&Recipe::from_json("{}").unwrap(), None, &noisy)).unwrap();
    let after = pollster::block_on(rd.render(&Recipe::from_json(r#"{"detail":{"denoise":{"luma":100,"chroma":100}}}"#).unwrap(), None, &noisy)).unwrap();
    let std = |img: &ImageBuf, x0: u32, x1: u32| -> f64 {
        let v: Vec<f64> = (4..h - 4).flat_map(|y| (x0..x1).map(move |x| (y, x))).map(|(y, x)| img.pixel(x, y)[1] as f64).collect();
        let m = v.iter().sum::<f64>() / v.len() as f64;
        (v.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / v.len() as f64).sqrt()
    };
    let (sb, sa) = (std(&before, 4, 28), std(&after, 4, 28));
    println!("độ lệch chuẩn vùng phẳng tối (kênh G mã hóa): trước {sb:.5}, sau {sa:.5}");
    assert!(sa < 0.5 * sb, "{sa} vs {sb}");
    let jump_before = before.pixel(34, 20)[1] - before.pixel(29, 20)[1];
    let jump_after = after.pixel(34, 20)[1] - after.pixel(29, 20)[1];
    assert!(jump_after > 0.9 * jump_before, "bậc cạnh {jump_after} vs {jump_before}");
}
