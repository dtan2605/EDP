//! GĐ2g: lớp vùng (`layers[]`: `exposure` và `temp` theo mặt nạ). So GPU với tham chiếu CPU f64 trên từng backend native;
//! render theo tile giống từng bit với render nguyên ảnh; mặt nạ bằng 0 giống từng bit với không có lớp; lỗi thiếu mặt nạ và thanh chưa hỗ trợ.
//! Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_core::{LayerMasks, Mask, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{self, RenderOpts};
use edp_engine::testutil::*;
use edp_engine::Renderer;

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12()), ("warp", AdapterSelector::warp())]
}

/// Mặt nạ thử (w x h), giá trị tất định trong [0, 1] biến đổi mạnh giữa các ô để thử nội suy.
fn mask(w: u32, h: u32, seed: u32) -> Mask {
    let data = (0..w * h).map(|i| (((i.wrapping_mul(2654435761).wrapping_add(seed.wrapping_mul(40503))) >> 8) % 1001) as f32 / 1000.0).collect();
    Mask::new(w, h, data).unwrap()
}

fn masks() -> LayerMasks {
    let mut m = LayerMasks::new();
    // cùng kích thước: engine phóng mặt nạ khác kích thước bằng song tuyến tính trước khi tải lên, là xấp xỉ so với lấy mẫu trực tiếp của tham chiếu
    m.insert("skin".into(), mask(16, 12, 1));
    m.insert("background".into(), mask(16, 12, 2));
    m.insert("person".into(), mask(16, 12, 3));
    m
}

const LA: &str = r#"{"id":"a","mask":{"type":"skin"},"adjust":{"exposure":0.7}}"#;
const LB: &str = r#"{"id":"b","opacity":60,"mask":{"type":"background"},"adjust":{"exposure":-0.5,"temp":35}}"#;
const LT: &str = r#"{"id":"t","mask":{"type":"subject"},"adjust":{"temp":-73}}"#;
const LI: &str = r#"{"id":"i","mask":{"type":"skin","invert":true},"adjust":{"exposure":-1.2}}"#;

fn recipe(extra: &str, layers: &[&str]) -> Recipe {
    let sep = if extra.is_empty() { "" } else { "," };
    let j = format!(r#"{{{extra}{sep}"layers":[{}]}}"#, layers.join(","));
    Recipe::from_json(&j).unwrap_or_else(|e| panic!("{e}: {j}"))
}

fn cases() -> Vec<(&'static str, Recipe)> {
    vec![
        ("skin_exposure", recipe("", &[LA])),
        ("background_exp_temp", recipe("", &[LB])),
        ("subject_temp", recipe("", &[LT])),
        ("inverted", recipe("", &[LI])),
        ("two_layers", recipe("", &[LA, LB])),
        ("all_four", recipe("", &[LA, LB, LT, LI])),
        ("with_globals", recipe(r#""base":{"exposure":0.4,"wb":{"mode":"manual","kelvin":5200,"tint":8}},"tone":{"contrast":12,"highlights":-30,"shadows":20},"color":{"vibrance":15,"hsl":{"orange":{"sat":-8}}}"#, &[LA, LB])),
        ("with_clarity", recipe(r#""detail":{"clarity":40}"#, &[LA, LB])),
        ("with_sharpen", recipe(r#""detail":{"sharpen":{"amount":60,"radius":1.2,"masking":20}}"#, &[LA])),
        ("with_denoise", recipe(r#""detail":{"denoise":{"luma":40,"chroma":50}}"#, &[LA, LB])),
        ("with_all_detail", recipe(r#""base":{"exposure":0.3},"detail":{"clarity":30,"sharpen":{"amount":50,"radius":1.0,"masking":10},"denoise":{"luma":30,"chroma":30}}"#, &[LA, LB, LT])),
    ]
}

#[test]
fn layers_gpu_matches_cpu_reference_on_every_backend() {
    let imgs = [("noise", noise(100, 60, 0.0, 1.5, 21)), ("detail", detail_image(320, 200)), ("gradient", gradient(64, 48))];
    let m = masks();
    let cs = cases();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        for (cname, rec) in &cs {
            for (iname, img) in &imgs {
                let gpu = pollster::block_on(r.render_with_masks(rec, None, img, RenderOpts::default(), &m)).unwrap();
                let cpu = reference::render_with_masks(rec, None, &img.quantize_f16(), RenderOpts::default(), &m).unwrap();
                let d = diff(&gpu, &cpu);
                if d.max_de2000 > worst_de {
                    worst_de = d.max_de2000;
                    worst_case = format!("{cname} / {iname}");
                }
                worst_lv = worst_lv.max(d.max_level8);
                assert!(within_tolerance(&d), "{bname} / {cname} / {iname}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
            }
        }
        println!("backend {bname}: {} ca x {} ảnh, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", cs.len(), imgs.len());
    }
}

#[test]
fn layers_tiled_render_is_bit_identical_to_whole_render() {
    let img = noise(100, 60, 0.0, 1.5, 21);
    let m = masks();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (cname, rec) in &cases() {
            let whole = pollster::block_on(r.render_with_masks(rec, None, &img, RenderOpts::default(), &m)).unwrap();
            for (tw, th) in [(37u32, 23u32), (100, 7)] {
                let tiled = pollster::block_on(r.render_tiled_with_masks(rec, None, &img, tw, th, RenderOpts::default(), &m)).unwrap();
                assert_eq!(tiled.data, whole.data, "{bname} / {cname} / tile {tw}x{th} khác render nguyên ảnh");
            }
        }
    }
}

#[test]
fn zero_weight_layers_equal_no_layers_bit_for_bit() {
    let img = noise(100, 60, 0.0, 1.5, 21);
    let zero: LayerMasks = ["skin", "background", "person"].iter().map(|k| (k.to_string(), Mask::new(4, 4, vec![0.0; 16]).unwrap())).collect();
    let none = Recipe::from_json(r#"{"base":{"exposure":0.4},"tone":{"contrast":12},"detail":{"clarity":30}}"#).unwrap();
    let with = recipe(r#""base":{"exposure":0.4},"tone":{"contrast":12},"detail":{"clarity":30}"#, &[LA, LB, LT]);
    // LI đảo mặt nạ nên không thuộc ca này (trọng số 1)
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let a = pollster::block_on(r.render(&none, None, &img)).unwrap();
        let b = pollster::block_on(r.render_with_masks(&with, None, &img, RenderOpts::default(), &zero)).unwrap();
        assert_eq!(a.data, b.data, "{bname}: lớp có trọng số 0 làm đổi ảnh");
    }
    let a = reference::render(&none, None, &img.quantize_f16()).unwrap();
    let b = reference::render_with_masks(&with, None, &img.quantize_f16(), RenderOpts::default(), &zero).unwrap();
    assert_eq!(a.data, b.data, "tham chiếu CPU: lớp có trọng số 0 làm đổi ảnh");
}

#[test]
fn missing_masks_and_unsupported_adjusts_are_reported() {
    let img = gradient(16, 16);
    let rec = recipe("", &[LA]);
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let e = pollster::block_on(r.render(&rec, None, &img)).unwrap_err();
    assert_eq!(e, "LAYER_MASK_MISSING: a");
    let e = reference::render(&rec, None, &img).unwrap_err();
    assert_eq!(e, "LAYER_MASK_MISSING: a");
    let bad = recipe("", &[r#"{"id":"c","mask":{"type":"skin"},"adjust":{"contrast":10}}"#]);
    let e = pollster::block_on(r.render_with_masks(&bad, None, &img, RenderOpts::default(), &masks())).unwrap_err();
    assert_eq!(e, "LAYER_ADJUST_UNSUPPORTED: layers[0].adjust.contrast");
    // lớp tắt không cần mặt nạ
    let off = recipe("", &[r#"{"id":"o","enabled":false,"mask":{"type":"skin"},"adjust":{"exposure":1}}"#]);
    pollster::block_on(r.render(&off, None, &img)).unwrap();
}

#[test]
fn layers_change_the_image_where_the_mask_is() {
    // mặt nạ da 1 ở nửa trái, 0 ở nửa phải (ảnh 64 x 48, mặt nạ 2 x 1): exposure +1 chỉ làm sáng nửa trái xa đường giữa
    let img = noise(64, 48, 0.2, 0.4, 5);
    let mut m = LayerMasks::new();
    m.insert("skin".into(), Mask::new(2, 1, vec![1.0, 0.0]).unwrap());
    let rec = recipe("", &[r#"{"id":"a","mask":{"type":"skin"},"adjust":{"exposure":1.0}}"#]);
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let base = pollster::block_on(r.render(&Recipe::from_json("{}").unwrap(), None, &img)).unwrap();
    let out = pollster::block_on(r.render_with_masks(&rec, None, &img, RenderOpts::default(), &m)).unwrap();
    let avg = |i: &edp_core::ImageBuf, x0: u32, x1: u32| -> f64 { (x0..x1).flat_map(|x| (0..48).map(move |y| (x, y))).map(|(x, y)| i.pixel(x, y)[1] as f64).sum::<f64>() / ((x1 - x0) as f64 * 48.0) };
    assert!(avg(&out, 0, 8) > avg(&base, 0, 8) + 0.05, "nửa trái phải sáng lên");
    assert!((avg(&out, 56, 64) - avg(&base, 56, 64)).abs() < 1e-6, "nửa phải giữ nguyên");
}

#[test]
fn theme_and_engine_agree_on_the_temp_scale() {
    // edp-theme chuyển phần ấm của cân bằng trắng (mired) thành thanh `temp` của lớp da; engine chuyển `temp` về mired: hai hằng số phải khớp
    assert_eq!(edp_theme::SKIN_TEMP_MIRED_PER_UNIT, edp_engine::params::LAYER_TEMP_MIRED_PER_UNIT);
}
