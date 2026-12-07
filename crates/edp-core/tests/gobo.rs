//! GĐ1d14: hoa văn ánh sáng `dapple`, `window`, `shafts`. Đối chiếu numpy (cần biến `EDP_GOBO_REF`: JSON do
//! `py -3 tools/effects/gobo_reference.py <ra.json>` sinh; thiếu biến thì bỏ qua) và các tính chất không cần numpy.
use edp_core::effects::{clamp_effects, validate_effects};
use edp_core::mask_resolve::resolve_effect_masks;
use edp_core::{Effect, EffectShape, FxType, LayerMasks};

fn build(kind: &str, shape: &serde_json::Value) -> Effect {
    serde_json::from_value(serde_json::json!({"id": "t", "type": kind, "opacity": 100, "intensity": 100, "shape": shape})).unwrap()
}

fn mask_of(kind: &str, gw: u32, gh: u32, shape: &serde_json::Value) -> Vec<f32> {
    let e = build(kind, shape);
    let out = resolve_effect_masks(&[e], &LayerMasks::new(), None, gw, gh).unwrap();
    out.into_iter().next().unwrap().1.data
}

/// Chỉ số ô của tọa độ chuẩn hóa (u, v) trên lưới gw × gh (tâm ô).
fn px(gw: u32, gh: u32, u: f64, v: f64) -> usize {
    let x = (u * gw as f64 - 0.5).round() as usize;
    let y = (v * gh as f64 - 0.5).round() as usize;
    y * gw as usize + x
}

#[test]
fn matches_numpy_reference() {
    let Ok(path) = std::env::var("EDP_GOBO_REF") else {
        eprintln!("bỏ qua: thiếu EDP_GOBO_REF");
        return;
    };
    let cases: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let mut worst = 0f64;
    for c in &cases {
        let kind = c["type"].as_str().unwrap();
        let (gw, gh) = (c["gw"].as_u64().unwrap() as u32, c["gh"].as_u64().unwrap() as u32);
        let got = mask_of(kind, gw, gh, &c["shape"]);
        let want: Vec<f64> = c["mask"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        assert_eq!(got.len(), want.len(), "{kind} {gw}x{gh}");
        let d = got.iter().zip(&want).map(|(a, b)| (f64::from(*a) - b).abs()).fold(0.0, f64::max);
        println!("{kind} {gw}x{gh}: lệch tối đa so numpy {d:e}");
        worst = worst.max(d);
    }
    println!("lệch tối đa so numpy (tất cả ca): {worst:e}");
    assert!(worst <= 1e-5, "lệch {worst:e} > 1e-5");
}

#[test]
fn masks_stay_in_unit_range_and_are_deterministic() {
    let shapes = [
        ("dapple", serde_json::json!({})),
        ("dapple", serde_json::json!({"invert": true, "seed": 11, "angle": 200})),
        ("window", serde_json::json!({})),
        ("window", serde_json::json!({"columns": 3, "rows": 1, "bars": 60, "angle": 300})),
        ("shafts", serde_json::json!({})),
        ("shafts", serde_json::json!({"x": 10, "y": 100, "density": 60, "seed": 42})),
    ];
    for (kind, shape) in &shapes {
        let a = mask_of(kind, 96, 64, shape);
        assert!(a.iter().all(|v| (0.0..=1.0).contains(v)), "{kind} ngoài [0,1]");
        assert_eq!(a, mask_of(kind, 96, 64, shape), "{kind} không tất định");
    }
}

#[test]
fn invert_is_the_complement() {
    // Mặt nạ lưu f32 nên tổng sai khoảng 2^-24; ngưỡng 1e-6 (không phải 1e-12 của spec).
    for kind in ["dapple", "window", "shafts"] {
        let plain = mask_of(kind, 80, 80, &serde_json::json!({}));
        let inv = mask_of(kind, 80, 80, &serde_json::json!({"invert": true}));
        for (k, (a, b)) in plain.iter().zip(&inv).enumerate() {
            assert!((a + b - 1.0).abs() < 1e-6, "{kind} ô {k}: {a} + {b}");
        }
    }
}

#[test]
fn default_densities_are_in_expected_bands() {
    let (gw, gh) = (1024u32, 683u32);
    let mean = |m: &[f32]| m.iter().map(|v| f64::from(*v)).sum::<f64>() / m.len() as f64;
    let d = mean(&mask_of("dapple", gw, gh, &serde_json::json!({})));
    assert!((0.12..=0.22).contains(&d), "mật độ dapple mặc định {d}");
    let s = mean(&mask_of("shafts", gw, gh, &serde_json::json!({})));
    assert!((0.08..=0.16).contains(&s), "mật độ shafts mặc định {s}");
}

#[test]
fn window_default_has_bars_between_panes() {
    // Tâm khung mặc định (u, v) = (0,55; 0,42); thanh đứng giữa tại pp = 0, ô kính ở pp = Wd/4 ≈ 0,134.
    let (gw, gh) = (1024u32, 683u32);
    let m = mask_of("window", gw, gh, &serde_json::json!({}));
    let pane = m[px(gw, gh, 0.55 + 0.134, 0.42)];
    let bar = m[px(gw, gh, 0.55, 0.42)];
    assert!(pane > 0.9, "ô kính {pane}");
    // Thanh giữa không về 0 vì độ mềm (softness 30) làm mép thanh loang; đo được ≈ 0,385. Ngưỡng: dưới một nửa ô kính.
    assert!(bar < 0.5 * pane, "thanh giữa {bar} không tối hơn ô kính {pane}");
}

#[test]
fn json_keeps_new_fields_and_filled_reads_them() {
    let j = r#"{"id":"d","type":"dapple","shape":{"size":18,"density":55}}"#;
    let e: Effect = serde_json::from_str(j).unwrap();
    assert_eq!(e.kind, FxType::Dapple);
    assert_eq!(e.shape.filled(FxType::Dapple).density, 55.0);
    let back = serde_json::to_string(&e).unwrap();
    let e2: Effect = serde_json::from_str(&back).unwrap();
    assert_eq!(e2, e);
    assert!(back.contains("\"density\":55") && back.contains("\"size\":18") && !back.contains("radius"), "{back}");
    assert_eq!(EffectShape::default().filled(FxType::Window).columns, 2.0);
    assert_eq!(EffectShape::default().filled(FxType::Radial).columns, 1.0, "cột mặc định 1 cho loại cũ");
}

#[test]
fn clamp_limits_new_fields() {
    let mut effs: Vec<Effect> = vec![
        serde_json::from_str(r#"{"id":"w","type":"window","shape":{"columns":0}}"#).unwrap(),
        serde_json::from_str(r#"{"id":"w2","type":"window","shape":{"rows":20}}"#).unwrap(),
        serde_json::from_str(r#"{"id":"d","type":"dapple","shape":{"density":150}}"#).unwrap(),
    ];
    let mut out = Vec::new();
    clamp_effects(&mut effs, &mut out);
    assert_eq!(effs[0].shape.columns, Some(1.0));
    assert_eq!(effs[1].shape.rows, Some(8.0));
    assert_eq!(effs[2].shape.density, Some(100.0));
    assert!(validate_effects(&effs).is_ok());
}
