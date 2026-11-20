//! GĐ1d6c3b: lớp vùng có mặt nạ cuối do `edp_core::mask_resolve` dựng (nét cọ, Expand, Feather, vùng tự vẽ). So GPU với tham chiếu CPU f64 trên từng backend native,
//! render theo tile giống từng bit, `feather` và `expand` không còn bị từ chối, Recipe không chỉnh sửa mặt nạ giữ đường cũ. Engine và shader không đổi.
//! Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_core::mask_resolve::{grid_size, resolve_layer_masks};
use edp_core::{Guide, ImageBuf, LayerMasks, Mask, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{self, RenderOpts};
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::sync::Mutex;

/// Các test GPU chạy tuần tự: nhiều test cùng tạo adapter song song thì có lúc không tìm thấy adapter khớp.
static GPU: Mutex<()> = Mutex::new(());
fn serial() -> std::sync::MutexGuard<'static, ()> {
    GPU.lock().unwrap_or_else(|e| e.into_inner())
}

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12()), ("warp", AdapterSelector::warp())]
}

/// Mặt nạ AI thử 16 × 12 (giá trị tất định trong [0, 1]).
fn mask(seed: u32) -> Mask {
    let data = (0..16 * 12u32).map(|i| (((i.wrapping_mul(2654435761).wrapping_add(seed.wrapping_mul(40503))) >> 8) % 1001) as f32 / 1000.0).collect();
    Mask::new(16, 12, data).unwrap()
}

fn base_masks() -> LayerMasks {
    let mut m = LayerMasks::new();
    m.insert("skin".into(), mask(1));
    m.insert("background".into(), mask(2));
    m.insert("person".into(), mask(3));
    m
}

const AREA: &str = r#"{"id":"area-1","mask":{"type":"brush","strokes":[{"mode":"add","radius":1500,"hardness":40,"pts":[2500,3000,6500,6000]},{"mode":"erase","radius":500,"hardness":100,"pts":[4500,4500]}]},"adjust":{"exposure":0.9,"temp":-30}}"#;
const SKIN_EDIT: &str = r#"{"id":"s","opacity":80,"mask":{"type":"skin","feather":20,"strokes":[{"mode":"erase","radius":1200,"hardness":50,"pts":[5000,5000,7000,4000]}]},"adjust":{"exposure":-0.6}}"#;
const BG_EXPAND: &str = r#"{"id":"b","mask":{"type":"background","expand":-25,"feather":35},"adjust":{"exposure":0.5,"temp":40}}"#;
const SUBJ_INVERT: &str = r#"{"id":"p","mask":{"type":"subject","invert":true,"expand":15,"strokes":[{"mode":"add","radius":800,"hardness":0,"pts":[1000,1000]}]},"adjust":{"temp":-60}}"#;
const SMART: &str = r#"{"id":"smart","mask":{"type":"brush","strokes":[{"mode":"add","radius":1500,"hardness":40,"snap":50,"pts":[2500,3000,6500,6000]},{"mode":"erase","radius":600,"hardness":100,"snap":80,"pts":[4500,4500]}]},"adjust":{"exposure":0.9,"temp":-30}}"#;
const AUTO_SKIN: &str = r#"{"id":"auto-skin","mask":{"type":"skin"},"adjust":{"exposure":0.4}}"#;

/// Mặt nạ cuối của Recipe trên ảnh `img`; có `Guide` dựng từ chính ảnh (cọ thông minh, GĐ1d6c3b2).
fn resolve(rec: &Recipe, base: &LayerMasks, img: &ImageBuf) -> LayerMasks {
    let (gw, gh) = grid_size(img.width, img.height);
    let g = Guide::from_image(img, gw, gh);
    resolve_layer_masks(rec, base, Some(&g), img.width, img.height).unwrap()
}

fn recipe(layers: &[&str]) -> Recipe {
    let j = format!(r#"{{"base":{{"exposure":0.2}},"tone":{{"contrast":10}},"layers":[{}]}}"#, layers.join(","));
    Recipe::from_json(&j).unwrap_or_else(|e| panic!("{e}: {j}"))
}

fn cases() -> Vec<(&'static str, Recipe)> {
    vec![
        ("brush_area", recipe(&[AREA])),
        ("smart_stroke", recipe(&[SMART])),
        ("skin_edit_feather", recipe(&[SKIN_EDIT])),
        ("background_expand_feather", recipe(&[BG_EXPAND])),
        ("subject_invert_stroke", recipe(&[SUBJ_INVERT])),
        ("mixed_unedited_and_edited", recipe(&[AUTO_SKIN, AREA, BG_EXPAND])),
        ("all_edited", recipe(&[AREA, SKIN_EDIT, BG_EXPAND, SUBJ_INVERT, SMART])),
    ]
}

#[test]
fn resolved_masks_gpu_matches_cpu_reference_on_every_backend() {
    let _g = serial();
    let imgs = [("noise", noise(100, 60, 0.0, 1.5, 21)), ("gradient", gradient(64, 48))];
    let base = base_masks();
    let cs = cases();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        for (cname, rec) in &cs {
            for (iname, img) in &imgs {
                let m = resolve(rec, &base, img);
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
fn resolved_masks_tiled_render_is_bit_identical_to_whole_render() {
    let _g = serial();
    let img = noise(100, 60, 0.0, 1.5, 21);
    let base = base_masks();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (cname, rec) in &cases() {
            let m = resolve(rec, &base, &img);
            let whole = pollster::block_on(r.render_with_masks(rec, None, &img, RenderOpts::default(), &m)).unwrap();
            for (tw, th) in [(37u32, 23u32), (100, 7)] {
                let tiled = pollster::block_on(r.render_tiled_with_masks(rec, None, &img, tw, th, RenderOpts::default(), &m)).unwrap();
                assert_eq!(tiled.data, whole.data, "{bname} / {cname} / tile {tw}x{th} khác render nguyên ảnh");
            }
        }
    }
}

#[test]
fn feather_and_expand_are_no_longer_rejected_and_a_missing_resolved_mask_is_loud() {
    let _g = serial();
    let img = gradient(32, 24);
    let rec = recipe(&[BG_EXPAND]);
    let base = base_masks();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    // đã dựng: render được (trước GĐ1d6c3b báo LAYER_MASK_OPTION_UNSUPPORTED)
    let m = resolve_layer_masks(&rec, &base, None, 32, 24).unwrap();
    pollster::block_on(r.render_with_masks(&rec, None, &img, RenderOpts::default(), &m)).unwrap();
    // quên gọi hàm dựng: lỗi to rõ, không render sai âm thầm
    let e = pollster::block_on(r.render_with_masks(&rec, None, &img, RenderOpts::default(), &base)).unwrap_err();
    assert_eq!(e, "LAYER_MASK_MISSING: b");
    let e = reference::render_with_masks(&rec, None, &img, RenderOpts::default(), &base).unwrap_err();
    assert_eq!(e, "LAYER_MASK_MISSING: b");
}

#[test]
fn unedited_layers_keep_the_old_path_bit_for_bit() {
    let _g = serial();
    let img = noise(100, 60, 0.0, 1.5, 21);
    let base = base_masks();
    let rec = recipe(&[AUTO_SKIN]);
    let m = resolve_layer_masks(&rec, &base, None, img.width, img.height).unwrap();
    assert_eq!(m, base, "không lớp chỉnh sửa mặt nạ: bản sao đúng của mặt nạ AI");
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let a = pollster::block_on(r.render_with_masks(&rec, None, &img, RenderOpts::default(), &base)).unwrap();
        let b = pollster::block_on(r.render_with_masks(&rec, None, &img, RenderOpts::default(), &m)).unwrap();
        assert_eq!(a.data, b.data, "{bname}");
    }
}

#[test]
fn a_painted_area_changes_the_image_only_where_the_strokes_are() {
    let _g = serial();
    // vùng tự vẽ: một chấm mềm ở góc trên trái; Exposure +1 chỉ làm sáng quanh chấm
    let img = noise(64, 48, 0.2, 0.4, 5);
    let rec = Recipe::from_json(r#"{"layers":[{"id":"a","mask":{"type":"brush","strokes":[{"mode":"add","radius":1200,"hardness":100,"pts":[1500,2000]}]},"adjust":{"exposure":1.0}}]}"#).unwrap();
    let m = resolve_layer_masks(&rec, &LayerMasks::new(), None, 64, 48).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let base = pollster::block_on(r.render(&Recipe::from_json("{}").unwrap(), None, &img)).unwrap();
    let out = pollster::block_on(r.render_with_masks(&rec, None, &img, RenderOpts::default(), &m)).unwrap();
    let avg = |i: &edp_core::ImageBuf, x0: u32, x1: u32, y0: u32, y1: u32| -> f64 { (x0..x1).flat_map(|x| (y0..y1).map(move |y| (x, y))).map(|(x, y)| i.pixel(x, y)[1] as f64).sum::<f64>() / ((x1 - x0) as f64 * (y1 - y0) as f64) };
    assert!(avg(&out, 6, 12, 6, 12) > avg(&base, 6, 12, 6, 12) + 0.05, "quanh chấm phải sáng lên");
    assert!((avg(&out, 40, 64, 20, 48) - avg(&base, 40, 64, 20, 48)).abs() < 1e-6, "xa chấm giữ nguyên");
}
