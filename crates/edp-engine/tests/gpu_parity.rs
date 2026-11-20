//! So kết quả GPU với bản tham chiếu CPU f64 trên từng backend native, và render theo tile với nguyên ảnh.
//! Không có adapter khớp thì test HỎNG (không bỏ qua im lặng): thiếu adapter là kết quả cần biết.
use edp_core::ImageBuf;
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference;
use edp_engine::testutil::*;
use edp_engine::Renderer;

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![
        ("nvidia_vulkan", AdapterSelector::nvidia_vulkan()),
        ("nvidia_dx12", AdapterSelector::nvidia_dx12()),
        ("warp", AdapterSelector::warp()),
    ]
}

fn images() -> Vec<(&'static str, ImageBuf)> {
    vec![
        ("gray_ramp", gray_ramp(128, 4)),
        ("chart24", chart24(6)),
        ("gradient", gradient(61, 47)),
        ("noise_unit", noise(53, 41, 0.0, 1.0, 11)),
        ("noise_hdr", noise(37, 29, -0.05, 3.0, 12)),
    ]
}

#[test]
fn gpu_matches_cpu_reference_on_every_backend() {
    // Tham chiếu CPU nhận ảnh vào đã qua f16, đúng với hợp đồng lưu f16 của engine (ADR-005).
    // `worst_f32_input` chỉ để ghi nhận: ảnh hưởng của việc lưu ảnh vào ở f16 so với giữ f32.
    let (mut worst, mut worst_level, mut worst_f32_input, mut worst_f32_input_level) = (0.0f64, 0u32, 0.0f64, 0u32);
    let mut worst_f32_case = String::new();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        println!("backend {bname}: {} ({})", r.gpu.summary.name, r.gpu.summary.backend);
        let (mut b_de, mut b_lv, mut b32_de, mut b32_lv) = (0.0f64, 0u32, 0.0f64, 0u32);
        for (rname, recipe) in recipes() {
            let lut = lut_for(&recipe);
            for (iname, img) in images() {
                let gpu = pollster::block_on(r.render(&recipe, lut.as_ref(), &img)).unwrap();
                let cpu = reference::render(&recipe, lut.as_ref(), &img.quantize_f16()).unwrap();
                let d = diff(&gpu, &cpu);
                worst = worst.max(d.max_de2000);
                worst_level = worst_level.max(d.max_level8);
                b_de = b_de.max(d.max_de2000);
                b_lv = b_lv.max(d.max_level8);
                assert!(
                    within_tolerance(&d),
                    "{bname} / {rname} / {iname}: max_de2000={:.5} max_level8={}",
                    d.max_de2000,
                    d.max_level8
                );
                let cpu32 = reference::render(&recipe, lut.as_ref(), &img).unwrap();
                let d32 = diff(&gpu, &cpu32);
                if d32.max_level8 > worst_f32_input_level {
                    worst_f32_case = format!("{bname} / {rname} / {iname}");
                }
                worst_f32_input = worst_f32_input.max(d32.max_de2000);
                worst_f32_input_level = worst_f32_input_level.max(d32.max_level8);
                b32_de = b32_de.max(d32.max_de2000);
                b32_lv = b32_lv.max(d32.max_level8);
            }
        }
        println!("backend {bname}: so với tham chiếu (ảnh vào qua f16) ΔE2000 tối đa {b_de:.6}, lệch 8-bit tối đa {b_lv}; so với tham chiếu ảnh vào f32 (chỉ ghi nhận) ΔE2000 tối đa {b32_de:.6}, lệch 8-bit tối đa {b32_lv}");
    }
    println!("GPU so với tham chiếu (ảnh vào qua f16): ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}");
    println!("GPU so với tham chiếu ảnh vào f32 (chỉ ghi nhận): ΔE2000 tối đa {worst_f32_input:.6}, lệch 8-bit tối đa {worst_f32_input_level}");
    println!("ca đầu tiên đạt lệch 8-bit lớn nhất so với tham chiếu ảnh vào f32: {worst_f32_case}");
}

#[test]
fn tiled_render_is_bit_identical_to_whole_render() {
    let img = noise(100, 60, 0.0, 1.5, 21);
    let recipes = recipes();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (rname, recipe) in &recipes {
            let lut = lut_for(recipe);
            let whole = pollster::block_on(r.render(recipe, lut.as_ref(), &img)).unwrap();
            // 16x16 và 37x23 không chia hết cả hai chiều của ảnh 100x60; 100x7 vừa khít chiều rộng, 7 không chia hết 60
            for (tw, th) in [(16u32, 16u32), (37, 23), (100, 7)] {
                let tiled = pollster::block_on(r.render_tiled(recipe, lut.as_ref(), &img, tw, th)).unwrap();
                assert_eq!(tiled.data, whole.data, "{bname} / {rname} / tile {tw}x{th} khác render nguyên ảnh");
            }
        }
    }
}

#[test]
fn rejects_bad_region_and_oversized_input() {
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let img = gradient(10, 10);
    let src = r.upload(&img).unwrap();
    let recipe = edp_core::Recipe::default();
    assert!(r.dispatch(&recipe, None, &src, 5, 5, 6, 1).is_err());
    assert!(r.dispatch(&recipe, None, &src, 0, 0, 0, 1).is_err());
    let too_wide = ImageBuf::zeros(r.gpu.device.limits().max_texture_dimension_2d + 1, 1);
    assert!(r.upload(&too_wide).is_err());
}
