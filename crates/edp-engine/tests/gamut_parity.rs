//! GĐ1b3b: gamut mapping của GPU khớp bản tham chiếu CPU f64 (quét rồi chia đôi) trên lưới màu dày, gồm dải hue quanh cusp xanh dương sRGB
//! nơi bước Halley đơn của tác giả từng lệch tới 46,5 bậc 8-bit. Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_core::Recipe;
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

#[test]
fn gamut_mapping_matches_the_cpu_reference_on_dense_hue_sweeps_on_every_backend() {
    let r = Recipe::from_json("{}").unwrap();
    for (sname, img) in [("rộng 14400 màu", gamut_sweep_wide()), ("xanh dương 7200 màu", gamut_sweep_blue())] {
        let cpu = reference::render(&r, None, &img.quantize_f16()).unwrap();
        for (bname, sel) in backends() {
            let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
            let gpu = pollster::block_on(rd.render(&r, None, &img)).unwrap();
            let d = diff(&gpu, &cpu);
            println!("{bname} / quét {sname}: ΔE2000 tối đa {:.6}, lệch 8-bit tối đa {}", d.max_de2000, d.max_level8);
            assert!(within_tolerance(&d), "{bname} / quét {sname}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
        }
    }
}
