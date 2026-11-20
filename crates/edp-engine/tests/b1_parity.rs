//! GĐ1b1: so GPU với bản tham chiếu CPU f64 cho mọi ca của `cases()` (cân bằng trắng, vùng tông, contrast,
//! đường cong) trên từng backend native; render theo tile; vài tính chất đo trực tiếp trên GPU.
//! Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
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
fn b1_gpu_matches_cpu_reference_for_every_case_on_every_backend() {
    let cases = cases();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        for case in &cases {
            let lut = lut_for(&case.recipe);
            for (iname, img) in golden_images() {
                let gpu = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                // tham chiếu nhận ảnh vào đã qua f16, đúng hợp đồng lưu f16 của engine (như GĐ1a)
                let cpu = reference::render(&case.recipe, lut.as_ref(), &img.quantize_f16()).unwrap();
                let d = diff(&gpu, &cpu);
                if d.max_de2000 > worst_de {
                    worst_de = d.max_de2000;
                    worst_case = format!("{} / {iname}", case.name);
                }
                worst_lv = worst_lv.max(d.max_level8);
                assert!(
                    within_tolerance(&d),
                    "{bname} / {} / {iname}: max_de2000={:.5} max_level8={}",
                    case.name,
                    d.max_de2000,
                    d.max_level8
                );
            }
        }
        println!("backend {bname}: {} ca, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", cases.len());
    }
}

#[test]
fn b1_tiled_render_is_bit_identical_to_whole_render_for_every_case() {
    let img = noise(100, 60, 0.0, 1.5, 21);
    let cases = cases();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for case in &cases {
            let lut = lut_for(&case.recipe);
            let whole = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
            for (tw, th) in [(37u32, 23u32), (100, 7)] {
                let tiled = pollster::block_on(r.render_tiled(&case.recipe, lut.as_ref(), &img, tw, th)).unwrap();
                assert_eq!(tiled.data, whole.data, "{bname} / {} / tile {tw}x{th} khác render nguyên ảnh", case.name);
            }
        }
    }
}

#[test]
fn b1_default_and_noop_wb_recipes_are_bit_identical_to_the_plain_render() {
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let all = cases();
    let get = |n: &str| all.iter().find(|c| c.name == n).unwrap().recipe.clone();
    for (iname, img) in golden_images() {
        let plain = pollster::block_on(r.render(&get("neutral"), None, &img)).unwrap();
        for name in ["wb_manual_ref", "wb_as_shot_ignored"] {
            let o = pollster::block_on(r.render(&get(name), None, &img)).unwrap();
            assert_eq!(o.data, plain.data, "{name} / {iname} phải giống hệt Recipe rỗng");
        }
    }
}

#[test]
fn b1_gpu_white_balance_and_tone_directions() {
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let all = cases();
    let get = |n: &str| all.iter().find(|c| c.name == n).unwrap().recipe.clone();
    let ramp = gray_ramp(128, 4);
    let mid = |img: &edp_core::ImageBuf| img.pixel(80, 1);
    let neutral = pollster::block_on(r.render(&get("neutral"), None, &ramp)).unwrap();
    let cool = pollster::block_on(r.render(&get("wb_k3000"), None, &ramp)).unwrap();
    let warm = pollster::block_on(r.render(&get("wb_k12000"), None, &ramp)).unwrap();
    let magenta = pollster::block_on(r.render(&get("wb_tint_p150"), None, &ramp)).unwrap();
    let (c, w, m, n) = (mid(&cool), mid(&warm), mid(&magenta), mid(&neutral));
    assert!(c[2] > c[0], "kelvin 3000 phải xanh hơn: {c:?}");
    assert!(w[0] > w[2], "kelvin 12000 phải ấm hơn: {w:?}");
    assert!(m[1] < m[0] && m[1] < m[2], "tint +150 phải về magenta: {m:?}");
    assert!(n[0] == n[1] && n[1] == n[2], "xám trung tính phải giữ nguyên: {n:?}");
    // vùng tông: thanh dương làm sáng, thanh âm làm tối ở đúng vùng (dải xám, mọi kênh bằng nhau)
    let lum = |p: [f32; 3]| p[0];
    let at = |img: &edp_core::ImageBuf, x: u32| lum(img.pixel(x, 1));
    let sh_p = pollster::block_on(r.render(&get("zone_shadows_p100"), None, &ramp)).unwrap();
    let sh_m = pollster::block_on(r.render(&get("zone_shadows_m100"), None, &ramp)).unwrap();
    let hi_p = pollster::block_on(r.render(&get("zone_highlights_p100"), None, &ramp)).unwrap();
    let hi_m = pollster::block_on(r.render(&get("zone_highlights_m100"), None, &ramp)).unwrap();
    assert!(at(&sh_p, 24) > at(&neutral, 24) && at(&sh_m, 24) < at(&neutral, 24), "shadows ở vùng tối");
    assert!(at(&hi_p, 100) >= at(&neutral, 100) && at(&hi_m, 100) < at(&neutral, 100), "highlights ở vùng sáng");
    let cs = all.iter().find(|c| c.name == "contrast_p100").unwrap();
    let o = pollster::block_on(r.render(&cs.recipe, None, &ramp)).unwrap();
    assert!(at(&o, 24) < at(&neutral, 24), "contrast dương làm tối vùng dưới điểm trụ");
    assert!(at(&o, 110) > at(&neutral, 110), "contrast dương làm sáng vùng trên điểm trụ");
}

#[test]
fn b1_auto_white_balance_is_bit_identical_to_manual_and_matches_the_cpu_reference() {
    // GĐ2c: `auto` với kelvin và tint đã lưu hoạt động như `manual` (spec mục 3.4)
    let manual = edp_core::Recipe::from_json(r#"{"base":{"wb":{"mode":"manual","kelvin":5200,"tint":12}}}"#).unwrap();
    let auto = edp_core::Recipe::from_json(r#"{"base":{"wb":{"mode":"auto","kelvin":5200,"tint":12}}}"#).unwrap();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (iname, img) in golden_images() {
            let gm = pollster::block_on(r.render(&manual, None, &img)).unwrap();
            let ga = pollster::block_on(r.render(&auto, None, &img)).unwrap();
            assert_eq!(ga.data, gm.data, "{bname} / {iname}: auto phải giống manual từng bit");
            let cpu = reference::render(&auto, None, &img.quantize_f16()).unwrap();
            let d = diff(&ga, &cpu);
            assert!(within_tolerance(&d), "{bname} / {iname}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
        }
    }
}
