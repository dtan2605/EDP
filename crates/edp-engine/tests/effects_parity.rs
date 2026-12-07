//! GĐ1d10a (Task 3): ngăn xếp hiệu ứng ánh sáng. GPU so với tham chiếu CPU f64 trên từng backend native (ΔE2000 tối đa ≤ 0,15, lệch 8-bit ≤ 1);
//! render theo tile giống từng bit; hiệu ứng không bật (cường độ 0) giống từng bit ảnh không có hiệu ứng. Không có adapter khớp thì test HỎNG.
use edp_core::mask_resolve::{grid_size, resolve_layer_masks};
use edp_core::{Guide, ImageBuf, LayerMasks, Mask, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{self, RenderOpts};
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::sync::Mutex;

/// Các test GPU chạy tuần tự (cùng lý do `layer_color_parity.rs`).
static GPU: Mutex<()> = Mutex::new(());
fn serial() -> std::sync::MutexGuard<'static, ()> {
    GPU.lock().unwrap_or_else(|e| e.into_inner())
}

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12()), ("warp", AdapterSelector::warp())]
}

/// Mặt nạ AI thử 16 × 12 (tất định trong [0, 1]).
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

fn resolve(rec: &Recipe, base: &LayerMasks, img: &ImageBuf) -> LayerMasks {
    let (gw, gh) = grid_size(img.width, img.height);
    let g = Guide::from_image(img, gw, gh);
    resolve_layer_masks(rec, base, Some(&g), img.width, img.height).unwrap()
}

// Bảy loại hình dạng và bốn kiểu hòa trộn: rim add, halo screen, linear normal, radial multiply (invert), flare add, uniform screen, grain (không blend).
const ALL_KINDS: &str = r#"[
 {"id":"rim1","type":"rim","blend":"add","intensity":40,"color":{"hue":35,"sat":55},"shape":{"angle":120,"width":30,"spread":40}},
 {"id":"halo1","type":"halo","blend":"screen","intensity":30,"color":{"hue":210,"sat":40},"shape":{"angle":300,"size":50,"directional":70}},
 {"id":"lin1","type":"linear","blend":"normal","intensity":35,"color":{"hue":18,"sat":85,"value":60},"shape":{"angle":45,"reach":60},"mask":{"type":"skin","invert":true,"feather":10}},
 {"id":"rad1","type":"radial","blend":"multiply","intensity":50,"color":{"hue":0,"sat":0,"value":20},"shape":{"x":40,"y":55,"radius":70,"softness":70,"invert":true}},
 {"id":"fl1","type":"flare","blend":"add","intensity":50,"color":{"hue":40,"sat":25},"shape":{"x":80,"y":15,"size":50,"streak":40,"ghosts":40}},
 {"id":"uni1","type":"uniform","blend":"screen","intensity":30,"color":{"hue":0,"sat":0,"value":20}},
 {"id":"gr1","type":"grain","opacity":80,"shape":{"size":30,"amount":40},"mask":{"type":"background"}}
]"#;

fn recipe(effects: &str) -> Recipe {
    let j = format!(r#"{{"base":{{"exposure":0.2}},"tone":{{"contrast":10}},"effects":{effects}}}"#);
    Recipe::from_json(&j).unwrap_or_else(|e| panic!("{e}: {j}"))
}

fn one(effect: &str) -> String {
    format!("[{effect}]")
}

fn cases() -> Vec<(&'static str, Recipe)> {
    vec![
        ("all_kinds_three_blends", recipe(ALL_KINDS)),
        ("rim_only_add", recipe(&one(r#"{"id":"r","type":"rim","blend":"add","intensity":60,"color":{"hue":35,"sat":55},"shape":{"angle":210}}"#))),
        ("halo_only_screen", recipe(&one(r#"{"id":"h","type":"halo","blend":"screen","intensity":60,"shape":{"angle":30,"size":70}}"#))),
        ("linear_radial_normal", recipe(&format!("[{},{}]", r#"{"id":"l","type":"linear","blend":"normal","intensity":50,"color":{"hue":200,"sat":60,"value":70},"shape":{"angle":90,"reach":80}}"#, r#"{"id":"r","type":"radial","blend":"normal","intensity":40,"color":{"hue":60,"sat":80,"value":90},"shape":{"x":20,"y":70,"radius":30,"softness":40}}"#))),
        ("grain_strong", recipe(&one(r#"{"id":"g","type":"grain","shape":{"size":80,"amount":100}}"#))),
        ("radial_relight_follow", recipe(&one(r#"{"id":"rl","type":"radial","blend":"relight","intensity":80,"color":{"hue":32,"sat":70,"value":100},"shape":{"x":50,"y":50,"radius":60,"softness":60,"follow":75}}"#))),
        ("rim_follow_70_subject", recipe(&one(r#"{"id":"rf","type":"rim","blend":"add","intensity":70,"color":{"hue":35,"sat":55},"shape":{"angle":210,"follow":70},"mask":{"type":"subject","feather":0,"expand":0}}"#))),
        // GĐ1d14: hoa văn ánh sáng (mặt nạ qua texture như mọi hình dạng)
        ("dapple_relight_follow", recipe(&one(r#"{"id":"dp","type":"dapple","blend":"relight","intensity":50,"color":{"hue":32,"sat":70,"value":100},"shape":{"angle":60,"size":18,"density":55,"softness":30,"reach":80,"seed":3,"follow":50}}"#))),
        ("window_multiply_invert", recipe(&one(r#"{"id":"wd","type":"window","blend":"multiply","intensity":40,"color":{"hue":220,"sat":20,"value":85},"shape":{"x":55,"y":42,"width":62,"height":68,"columns":2,"rows":3,"bars":22,"angle":60,"softness":30,"invert":true}}"#))),
        ("shafts_add_color", recipe(&one(r#"{"id":"sh","type":"shafts","blend":"add","intensity":90,"color":{"hue":42,"sat":28,"value":100},"shape":{"x":88,"y":0,"length":95,"size":30,"softness":70,"density":28,"seed":5}}"#))),
        ("multiply_vignette_masked", recipe(&one(r#"{"id":"v","type":"radial","blend":"multiply","intensity":70,"color":{"hue":0,"sat":0,"value":0},"shape":{"x":50,"y":50,"radius":80,"softness":70,"invert":true},"mask":{"type":"background","feather":20,"expand":10}}"#))),
    ]
}

#[test]
fn effects_gpu_matches_cpu_reference_on_every_backend() {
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
                assert!(d.max_de2000 <= 0.15 && d.max_level8 <= 1, "{bname} / {cname} / {iname}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
            }
        }
        println!("backend {bname}: {} ca x {} ảnh, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", cs.len(), imgs.len());
    }
}

#[test]
fn effects_tiled_render_is_bit_identical_to_whole_render() {
    let _g = serial();
    let img = noise(100, 60, 0.0, 1.5, 21);
    let base = base_masks();
    let rec = recipe(ALL_KINDS);
    let m = resolve(&rec, &base, &img);
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let whole = pollster::block_on(r.render_with_masks(&rec, None, &img, RenderOpts::default(), &m)).unwrap();
        for (tw, th) in [(37u32, 23u32), (100, 7)] {
            let tiled = pollster::block_on(r.render_tiled_with_masks(&rec, None, &img, tw, th, RenderOpts::default(), &m)).unwrap();
            assert_eq!(tiled.data, whole.data, "{bname} / tile {tw}x{th} khác render nguyên ảnh");
        }
    }
}

#[test]
fn inactive_effects_are_bit_identical_to_no_effects_on_cpu_and_gpu() {
    let _g = serial();
    // hiệu ứng cường độ 0 và hạt cường độ 0 không hoạt động: không cần mặt nạ, ảnh giống từng bit ảnh không có hiệu ứng
    let img = noise(64, 48, 0.0, 1.2, 9);
    let off = recipe(&format!("[{},{}]", r#"{"id":"a","type":"linear","intensity":0}"#, r#"{"id":"b","type":"grain","intensity":0,"shape":{"amount":0}}"#));
    // cùng phơi sáng và tương phản với `off` (recipe() thêm base và tone), chỉ khác phần hiệu ứng
    let none = Recipe::from_json(r#"{"base":{"exposure":0.2},"tone":{"contrast":10}}"#).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let a = pollster::block_on(r.render_with_masks(&off, None, &img, RenderOpts::default(), &LayerMasks::new())).unwrap();
    let b = pollster::block_on(r.render(&none, None, &img)).unwrap();
    assert_eq!(a.data, b.data, "GPU: hiệu ứng tắt khác ảnh gốc");
    let ca = reference::render_with_masks(&off, None, &img, RenderOpts::default(), &LayerMasks::new()).unwrap();
    let cb = reference::render(&none, None, &img).unwrap();
    assert_eq!(ca.data, cb.data, "CPU: hiệu ứng tắt khác ảnh gốc");
}

#[test]
fn effect_without_mask_is_reported_by_name() {
    let _g = serial();
    // hiệu ứng bật mà không có mặt nạ (không gọi resolve): lỗi có tên hiệu ứng
    let img = noise(32, 24, 0.0, 1.0, 3);
    let rec = recipe(&one(r#"{"id":"zz","type":"uniform","intensity":50}"#));
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let err = pollster::block_on(r.render_with_masks(&rec, None, &img, RenderOpts::default(), &LayerMasks::new())).unwrap_err();
    assert!(err.contains("LAYER_MASK_MISSING: fx-zz"), "{err}");
}
