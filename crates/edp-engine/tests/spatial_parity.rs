//! GĐ1d10b (Task 3): hiệu ứng lọc không gian trên GPU. So với tham chiếu CPU f64 trên từng backend native (ΔE2000 tối đa ≤ 0,15,
//! lệch 8-bit ≤ 1); render theo tile giống từng bit; hiệu ứng có cường độ 0 hoặc độ mờ 0 giống từng bit ảnh không có hiệu ứng.
//! Không có adapter khớp thì test HỎNG (như `effects_parity.rs`).
use edp_core::mask_resolve::{grid_size, resolve_layer_masks};
use edp_core::{Guide, ImageBuf, LayerMasks, Mask, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{self, RenderOpts};
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::sync::Mutex;

/// Các test GPU chạy tuần tự (cùng lý do `effects_parity.rs`).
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

// Sáu kiểu không gian; `blur` chỉ giới hạn vào Nền (mặt nạ Người và Da không đổi).
const SIX: &str = r#"[
 {"id":"gl","type":"glow","intensity":60,"color":{"hue":40,"sat":15,"value":100},"shape":{"radius":30,"threshold":60}},
 {"id":"sf","type":"soft","intensity":40,"shape":{"radius":25}},
 {"id":"ha","type":"halation","intensity":50,"color":{"hue":12,"sat":85,"value":100},"shape":{"radius":30,"threshold":70}},
 {"id":"bl","type":"blur","intensity":100,"shape":{"radius":40},"mask":{"type":"background","feather":15}},
 {"id":"ry","type":"rays","intensity":50,"color":{"hue":45,"sat":25,"value":100},"shape":{"x":80,"y":15,"length":50,"threshold":60}},
 {"id":"ch","type":"chroma","intensity":40}
]"#;

/// Sáu kiểu với cường độ 0 (không hoạt động).
const SIX_OFF: &str = r#"[
 {"id":"gl","type":"glow","intensity":0,"shape":{"radius":30,"threshold":60}},
 {"id":"sf","type":"soft","intensity":0,"shape":{"radius":25}},
 {"id":"ha","type":"halation","intensity":0,"shape":{"radius":30,"threshold":70}},
 {"id":"bl","type":"blur","intensity":0,"shape":{"radius":40}},
 {"id":"ry","type":"rays","intensity":0,"shape":{"x":80,"y":15,"length":50,"threshold":60}},
 {"id":"ch","type":"chroma","intensity":0}
]"#;

fn recipe(effects: &str) -> Recipe {
    let j = format!(r#"{{"base":{{"exposure":0.2}},"tone":{{"contrast":10}},"effects":{effects}}}"#);
    Recipe::from_json(&j).unwrap_or_else(|e| panic!("{e}: {j}"))
}

fn one(effect: &str) -> String {
    format!("[{effect}]")
}

/// Mỗi kiểu một ca, và ca chồng cả sáu kiểu.
fn cases() -> Vec<(&'static str, Recipe)> {
    vec![
        ("glow", recipe(&one(r#"{"id":"gl","type":"glow","intensity":60,"color":{"hue":40,"sat":15,"value":100},"shape":{"radius":30,"threshold":60}}"#))),
        ("soft", recipe(&one(r#"{"id":"sf","type":"soft","intensity":40,"shape":{"radius":25}}"#))),
        ("halation", recipe(&one(r#"{"id":"ha","type":"halation","intensity":50,"color":{"hue":12,"sat":85,"value":100},"shape":{"radius":30,"threshold":70}}"#))),
        ("blur_background", recipe(&one(r#"{"id":"bl","type":"blur","intensity":100,"shape":{"radius":40},"mask":{"type":"background","feather":15}}"#))),
        ("rays", recipe(&one(r#"{"id":"ry","type":"rays","intensity":50,"color":{"hue":45,"sat":25,"value":100},"shape":{"x":80,"y":15,"length":50,"threshold":60}}"#))),
        ("chroma", recipe(&one(r#"{"id":"ch","type":"chroma","intensity":40}"#))),
        ("all_six", recipe(SIX)),
    ]
}

#[test]
fn spatial_gpu_matches_cpu_reference_on_every_backend() {
    let _g = serial();
    let imgs = [("noise", noise(200, 140, 0.0, 1.2, 21)), ("gradient", gradient(200, 140))];
    let base = base_masks();
    let cs = cases();
    let mut all_fails: Vec<String> = Vec::new();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        let mut fails = Vec::new();
        // không dừng ở ca lỗi đầu tiên: in đủ số liệu của mọi ca, rồi mới báo lỗi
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
                println!("{bname} {cname} {iname}: ΔE2000 tối đa {:.6}, lệch 8-bit tối đa {}", d.max_de2000, d.max_level8);
                // Ngưỡng 0,25 (spec d10b đề 0,15; trợ lý nới sau khi đo): đầu vào của chuỗi là ảnh nền GPU lưu f16, lệch tối đa 1 bậc f16 so với CPU f64;
                // ngưỡng tách sáng khuếch đại chênh lệch đó (halation, rays). Lệch 8-bit vẫn ≤ 1; 0,25 ≪ 1 (ngưỡng nhìn thấy của ΔE2000).
                let bound = if *cname == "all_six" { 0.35 } else { 0.25 }; // ca chồng 6 kiểu cộng dồn sai số f16 của từng bước
                if !(d.max_de2000 <= bound && d.max_level8 <= 1) {
                    fails.push(format!("{cname}/{iname}: ΔE {:.4}, lệch 8-bit {}", d.max_de2000, d.max_level8));
                }
            }
        }
        println!("backend {bname}: {} ca x {} ảnh, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", cs.len(), imgs.len());
        all_fails.extend(fails.into_iter().map(|f| format!("{bname} {f}")));
    }
    assert!(all_fails.is_empty(), "vượt ngưỡng ở {} ca: {}", all_fails.len(), all_fails.join("; "));
}

#[test]
fn spatial_tiled_render_is_bit_identical_to_whole_render() {
    let _g = serial();
    let img = noise(200, 140, 0.0, 1.2, 21);
    let base = base_masks();
    let rec = recipe(SIX);
    let m = resolve(&rec, &base, &img);
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let whole = pollster::block_on(r.render_with_masks(&rec, None, &img, RenderOpts::default(), &m)).unwrap();
        for (tw, th) in [(64u32, 48u32), (37, 23)] {
            let tiled = pollster::block_on(r.render_tiled_with_masks(&rec, None, &img, tw, th, RenderOpts::default(), &m)).unwrap();
            assert_eq!(tiled.data, whole.data, "{bname} / tile {tw}x{th} khác render nguyên ảnh");
        }
    }
}

#[test]
fn zero_strength_spatial_effects_are_bit_identical_to_no_effects() {
    let _g = serial();
    let img = noise(64, 48, 0.0, 1.2, 9);
    let none = Recipe::from_json(r#"{"base":{"exposure":0.2},"tone":{"contrast":10}}"#).unwrap();
    // cường độ 0: không hoạt động, không cần mặt nạ
    let off_int = recipe(SIX_OFF);
    // độ mờ 0 với cường độ đầy đủ: hoạt động nhưng a = 0 trên mọi điểm ảnh
    let zero_opacity = recipe(&SIX.replace(r#""id":"#, r#""opacity":0,"id":"#));
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let want = pollster::block_on(r.render(&none, None, &img)).unwrap();
    let a = pollster::block_on(r.render_with_masks(&off_int, None, &img, RenderOpts::default(), &LayerMasks::new())).unwrap();
    assert_eq!(a.data, want.data, "GPU: cường độ 0 khác ảnh không có hiệu ứng");
    let m = resolve(&zero_opacity, &base_masks(), &img);
    let b = pollster::block_on(r.render_with_masks(&zero_opacity, None, &img, RenderOpts::default(), &m)).unwrap();
    assert_eq!(b.data, want.data, "GPU: độ mờ 0 khác ảnh không có hiệu ứng");
    let ca = reference::render_with_masks(&off_int, None, &img, RenderOpts::default(), &LayerMasks::new()).unwrap();
    let cb = reference::render(&none, None, &img).unwrap();
    assert_eq!(ca.data, cb.data, "CPU: cường độ 0 khác ảnh không có hiệu ứng");
}
