//! GĐ1b3a: so GPU với bản tham chiếu CPU f64 cho clarity và sharpen trên ảnh đủ lớn; render theo tile có halo giống từng bit với
//! render nguyên ảnh; vài tính chất đo trực tiếp trên GPU. Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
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
fn b3_gpu_matches_cpu_reference_for_detail_cases_on_every_backend() {
    let img = detail_image(640, 400);
    let cases = detail_cases();
    // tham chiếu CPU nhận ảnh vào đã qua f16 (hợp đồng lưu f16 của engine), tính một lần cho mọi backend
    let cpu: Vec<ImageBuf> = cases
        .iter()
        .map(|(_, r, sc)| {
            let lut = lut_for(r);
            reference::render_with(r, lut.as_ref(), &img.quantize_f16(), RenderOpts { scale: *sc, ..Default::default() }).unwrap()
        })
        .collect();
    for (bname, sel) in backends() {
        let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        for (i, (name, r, sc)) in cases.iter().enumerate() {
            let lut = lut_for(r);
            let gpu = pollster::block_on(rd.render_with(r, lut.as_ref(), &img, RenderOpts { scale: *sc, ..Default::default() })).unwrap();
            let d = diff(&gpu, &cpu[i]);
            if d.max_de2000 > worst_de {
                worst_de = d.max_de2000;
                worst_case = name.clone();
            }
            worst_lv = worst_lv.max(d.max_level8);
            assert!(within_tolerance(&d), "{bname} / {name}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
        }
        println!("backend {bname}: {} ca clarity/sharpen trên 640x400, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", cases.len());
    }
}

#[test]
fn b3_tiled_render_with_halo_is_bit_identical_to_whole_render() {
    let img = detail_image(320, 200);
    for (bname, sel) in backends() {
        let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (name, r, sc) in detail_cases() {
            let lut = lut_for(&r);
            let opts = RenderOpts { scale: sc, ..Default::default() };
            let whole = pollster::block_on(rd.render_with(&r, lut.as_ref(), &img, opts)).unwrap();
            // gồm tile hẹp hơn halo (7 px) và tile không chia hết
            for (tw, th) in [(37u32, 23u32), (101, 16), (7, 200)] {
                let tiled = pollster::block_on(rd.render_tiled_with(&r, lut.as_ref(), &img, tw, th, opts)).unwrap();
                assert_eq!(tiled.data, whole.data, "{bname} / {name} / tile {tw}x{th} khác render nguyên ảnh");
            }
        }
    }
}

#[test]
fn b3_zero_detail_recipes_are_bit_identical_to_the_plain_render() {
    let mut rd = renderer();
    let img = detail_image(160, 100);
    let plain = pollster::block_on(rd.render(&Recipe::from_json("{}").unwrap(), None, &img)).unwrap();
    let zero = Recipe::from_json(r#"{"detail":{"clarity":0,"sharpen":{"amount":0,"radius":3,"masking":90}}}"#).unwrap();
    let o = pollster::block_on(rd.render(&zero, None, &img)).unwrap();
    assert_eq!(o.data, plain.data);
}

#[test]
fn b3_gpu_flat_image_is_unchanged_and_sharpen_overshoots_a_step() {
    let mut rd = renderer();
    let flat = ImageBuf::new(64, 40, vec![0.2; 64 * 40 * 3]).unwrap();
    let plain = pollster::block_on(rd.render(&Recipe::from_json("{}").unwrap(), None, &flat)).unwrap();
    let strong = Recipe::from_json(r#"{"detail":{"clarity":100,"sharpen":{"amount":150,"radius":3,"masking":0}}}"#).unwrap();
    let o = pollster::block_on(rd.render(&strong, None, &flat)).unwrap();
    for i in 0..plain.data.len() {
        assert!((plain.data[i] - o.data[i]).abs() < 2e-3, "i={i}: {} vs {}", plain.data[i], o.data[i]);
    }
    // cạnh bậc: bên tối tối hơn và bên sáng sáng hơn sát cạnh khi làm nét
    let mut data = Vec::new();
    for _y in 0..32 {
        for x in 0..64 {
            let v = if x < 32 { 0.05 } else { 0.3 };
            data.extend_from_slice(&[v, v, v]);
        }
    }
    let step = ImageBuf::new(64, 32, data).unwrap();
    let base = pollster::block_on(rd.render(&Recipe::from_json("{}").unwrap(), None, &step)).unwrap();
    let sharp = pollster::block_on(rd.render(&Recipe::from_json(r#"{"detail":{"sharpen":{"amount":150,"radius":2,"masking":0}}}"#).unwrap(), None, &step)).unwrap();
    assert!(sharp.pixel(31, 10)[0] < base.pixel(31, 10)[0] && sharp.pixel(32, 10)[0] > base.pixel(32, 10)[0], "{:?} {:?}", sharp.pixel(31, 10), sharp.pixel(32, 10));
    assert!((sharp.pixel(2, 10)[0] - base.pixel(2, 10)[0]).abs() < 2e-3 && (sharp.pixel(60, 10)[0] - base.pixel(60, 10)[0]).abs() < 2e-3, "vùng phẳng không đổi");
}
