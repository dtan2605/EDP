//! So cọ thông minh (GĐ1d6c3b2, spec mục 4) với tham chiếu độc lập `tools/mask/smart_reference.py` (numpy và scipy, f64, viết lại từ định nghĩa).
//! Dữ liệu `tests/data/smart_reference.json` do script sinh; test hỏng nếu thuật toán Rust lệch định nghĩa.
use edp_core::mask_resolve::resolve_layer_mask_on_grid;
use edp_core::{Guide, ImageBuf, Layer, LayerMasks};
use serde_json::Value;

const TOL: f32 = 2e-4;

#[test]
fn rust_matches_the_independent_numpy_reference() {
    let doc: Value = serde_json::from_str(include_str!("data/smart_reference.json")).unwrap();
    let cases = doc["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 11);
    let mut worst = 0f32;
    for c in cases {
        let name = c["name"].as_str().unwrap();
        let (sw, sh) = (c["src_w"].as_u64().unwrap() as u32, c["src_h"].as_u64().unwrap() as u32);
        let (gw, gh) = (c["gw"].as_u64().unwrap() as u32, c["gh"].as_u64().unwrap() as u32);
        let data: Vec<f32> = c["image"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
        let img = ImageBuf::new(sw, sh, data).unwrap();
        let guide = Guide::from_image(&img, gw, gh);
        let layer: Layer = serde_json::from_value(serde_json::json!({"id": "a", "mask": {"type": "brush", "strokes": c["strokes"]}, "adjust": {}})).unwrap();
        let got = resolve_layer_mask_on_grid(&layer, &LayerMasks::new(), Some(&guide), gw, gh).unwrap();
        let expected: Vec<f32> = c["expected"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
        assert_eq!(got.data.len(), expected.len(), "{name}");
        let d = got.data.iter().zip(&expected).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(d <= TOL, "{name}: lệch {d} (tối đa cho phép {TOL})");
        worst = worst.max(d);
    }
    println!("lệch tối đa Rust so với numpy: {worst:e}");
}
