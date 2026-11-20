//! GĐ1d1b: so GPU với tham chiếu CPU f64 cho từng đích màu ngoài sRGB, trên mọi ca của `cases()` và mọi ảnh của `golden_images()`, ở từng backend
//! native. Dung sai như các giai đoạn trước (`within_tolerance`: ΔE2000 tối đa < 1 đo bằng `dest_encoded_to_lab`, lệch 8-bit tối đa 1).
//! Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_core::OutputSpace;
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{self, RenderOpts};
use edp_engine::testutil::*;
use edp_engine::Renderer;

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12()), ("warp", AdapterSelector::warp())]
}

#[test]
fn gpu_matches_cpu_reference_for_every_destination_case_and_backend() {
    let cases = cases();
    let images = golden_images();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for space in OutputSpace::ALL.into_iter().filter(|s| *s != OutputSpace::Srgb) {
            let opts = RenderOpts { output: space, ..Default::default() };
            let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
            for case in &cases {
                let lut = lut_for(&case.recipe);
                for (iname, img) in &images {
                    let gpu = pollster::block_on(r.render_with(&case.recipe, lut.as_ref(), img, opts)).unwrap();
                    let cpu = reference::render_with(&case.recipe, lut.as_ref(), &img.quantize_f16(), opts).unwrap();
                    let d = diff_dest(space, &gpu, &cpu);
                    if d.max_de2000 > worst_de {
                        worst_de = d.max_de2000;
                        worst_case = format!("{} / {iname}", case.name);
                    }
                    worst_lv = worst_lv.max(d.max_level8);
                    assert!(within_tolerance(&d), "{bname} / {} / {} / {iname}: max_de2000={:.5} max_level8={}", space.name(), case.name, d.max_de2000, d.max_level8);
                }
            }
            println!("backend {bname} / {}: {} ca, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", space.name(), cases.len());
        }
    }
}

#[test]
fn srgb_output_option_is_bit_identical_to_the_default_render_on_gpu() {
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let rc = edp_core::Recipe::from_json(r#"{"base":{"exposure":0.5},"tone":{"contrast":30},"color":{"saturation":50,"vibrance":30}}"#).unwrap();
    for (iname, img) in golden_images() {
        let a = pollster::block_on(r.render(&rc, None, &img)).unwrap();
        let b = pollster::block_on(r.render_with(&rc, None, &img, RenderOpts { output: OutputSpace::Srgb, ..Default::default() })).unwrap();
        assert_eq!(a.data, b.data, "{iname}");
    }
}

#[test]
fn tiled_render_is_bit_identical_to_whole_render_for_a_wide_destination() {
    let img = noise(100, 60, 0.0, 1.5, 33);
    let rc = edp_core::Recipe::from_json(r#"{"color":{"saturation":60},"tone":{"contrast":20}}"#).unwrap();
    let opts = RenderOpts { output: OutputSpace::DisplayP3, ..Default::default() };
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let whole = pollster::block_on(r.render_with(&rc, None, &img, opts)).unwrap();
    let tiled = pollster::block_on(r.render_tiled_with(&rc, None, &img, 37, 23, opts)).unwrap();
    assert_eq!(tiled.data, whole.data);
}
