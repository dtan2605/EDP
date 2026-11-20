//! GĐ1d6c3c: lớp vùng có `saturation`, `vibrance` và `hsl` (nhân độ mạnh với trọng số lớp). So GPU với tham chiếu CPU f64 trên từng backend native; render theo tile giống từng bit;
//! điểm ảnh có mặt nạ 0 giống từng bit với ảnh không có lớp; lớp chỉ có phơi sáng và nhiệt độ giữ đường cũ. Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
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

fn resolve(rec: &Recipe, base: &LayerMasks, img: &ImageBuf) -> LayerMasks {
    let (gw, gh) = grid_size(img.width, img.height);
    let g = Guide::from_image(img, gw, gh);
    resolve_layer_masks(rec, base, Some(&g), img.width, img.height).unwrap()
}

const SKIN_ORANGE: &str = r#"{"id":"s","mask":{"type":"skin"},"adjust":{"hsl":{"orange":{"sat":-80}}}}"#;
const BG_VIBRANCE: &str = r#"{"id":"b","mask":{"type":"background"},"adjust":{"vibrance":70,"exposure":0.3}}"#;
const AREA_HSL: &str = r#"{"id":"area-1","mask":{"type":"brush","strokes":[{"mode":"add","radius":2200,"hardness":40,"pts":[2500,3000,6500,6000]}]},"adjust":{"saturation":20,"temp":-20,"hsl":{"orange":{"hue":30,"sat":15},"green":{"sat":-40,"lum":-10},"blue":{"lum":25,"hue":-20},"magenta":{"sat":50}}}}"#;
const SUBJ_INVERT_60: &str = r#"{"id":"p","opacity":60,"mask":{"type":"subject","invert":true},"adjust":{"saturation":-70,"hsl":{"red":{"lum":20}}}}"#;
const SAT_NEG_FULL: &str = r#"{"id":"n","mask":{"type":"skin"},"adjust":{"saturation":-100}}"#;
const SAT_POS_FULL: &str = r#"{"id":"q","mask":{"type":"background"},"adjust":{"saturation":100,"vibrance":-60}}"#;

fn recipe(layers: &[&str]) -> Recipe {
    let j = format!(r#"{{"base":{{"exposure":0.2}},"tone":{{"contrast":10}},"color":{{"vibrance":6}},"layers":[{}]}}"#, layers.join(","));
    Recipe::from_json(&j).unwrap_or_else(|e| panic!("{e}: {j}"))
}

fn cases() -> Vec<(&'static str, Recipe)> {
    vec![
        ("skin_orange_desaturate", recipe(&[SKIN_ORANGE])),
        ("background_vibrance_and_exposure", recipe(&[BG_VIBRANCE])),
        ("area_hsl_many_bands", recipe(&[AREA_HSL])),
        ("subject_invert_opacity", recipe(&[SUBJ_INVERT_60])),
        ("saturation_extremes", recipe(&[SAT_NEG_FULL, SAT_POS_FULL])),
        ("all_layers_together", recipe(&[SKIN_ORANGE, BG_VIBRANCE, AREA_HSL, SUBJ_INVERT_60])),
    ]
}

#[test]
fn layer_color_gpu_matches_cpu_reference_on_every_backend() {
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
fn layer_color_tiled_render_is_bit_identical_to_whole_render() {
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
fn zero_mask_pixels_are_bit_identical_to_the_image_without_the_layer() {
    let _g = serial();
    // vùng tự vẽ: một chấm ở góc trên trái; saturation và HSL mạnh; điểm ảnh xa chấm (mặt nạ 0) phải giống từng bit ảnh không có lớp
    let img = noise(64, 48, 0.2, 0.4, 5);
    let with = Recipe::from_json(r#"{"layers":[{"id":"a","mask":{"type":"brush","strokes":[{"mode":"add","radius":1200,"hardness":100,"pts":[1500,2000]}]},"adjust":{"saturation":100,"hsl":{"orange":{"hue":60,"sat":80}}}}]}"#).unwrap();
    let without = Recipe::from_json("{}").unwrap();
    let m = resolve(&with, &LayerMasks::new(), &img);
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let a = pollster::block_on(r.render_with_masks(&with, None, &img, RenderOpts::default(), &m)).unwrap();
    let b = pollster::block_on(r.render(&without, None, &img)).unwrap();
    let mut changed_near = 0;
    for y in 0..48u32 {
        for x in 0..64u32 {
            let (pa, pb) = (a.pixel(x, y), b.pixel(x, y));
            if x >= 28 || y >= 24 {
                assert_eq!(pa, pb, "điểm ({x}, {y}) xa vùng vẽ phải giống từng bit");
            } else if pa != pb {
                changed_near += 1;
            }
        }
    }
    assert!(changed_near > 20, "quanh chấm phải đổi (đổi {changed_near} điểm)");
}

#[test]
fn layers_without_color_keep_the_old_path_bit_for_bit() {
    let _g = serial();
    // lớp chỉ có exposure và temp: kết quả không phụ thuộc phần màu mới (tham số màu bằng 0)
    let img = noise(100, 60, 0.0, 1.5, 21);
    let base = base_masks();
    let rec = recipe(&[r#"{"id":"e","mask":{"type":"skin"},"adjust":{"exposure":0.8,"temp":-30}}"#]);
    let m = resolve(&rec, &base, &img);
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let gpu = pollster::block_on(r.render_with_masks(&rec, None, &img, RenderOpts::default(), &m)).unwrap();
        let cpu = reference::render_with_masks(&rec, None, &img.quantize_f16(), RenderOpts::default(), &m).unwrap();
        assert!(within_tolerance(&diff(&gpu, &cpu)), "{bname}");
    }
}
