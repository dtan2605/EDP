//! So bộ dựng mặt nạ cọ (GĐ1d6c3b, spec mục 4) với tham chiếu độc lập `tools/mask/brush_reference.py` (numpy, f64, viết lại từ định nghĩa).
//! Dữ liệu `tests/data/brush_reference.json` do script sinh; test hỏng nếu công thức Rust lệch định nghĩa.
use edp_core::mask_resolve::{apply_stroke, expand, feather};
use edp_core::{Stroke, StrokeMode};
use serde_json::Value;

const TOL: f32 = 2e-4;

fn floats(v: &Value) -> Vec<f32> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect()
}

fn max_diff(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max)
}

#[test]
fn rust_matches_the_independent_numpy_reference() {
    let doc: Value = serde_json::from_str(include_str!("data/brush_reference.json")).unwrap();
    let blob = floats(&doc["blob"]["data"]);
    let cases = doc["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 12);
    let mut worst = 0f32;
    for (n, c) in cases.iter().enumerate() {
        let (w, h) = (c["w"].as_u64().unwrap() as usize, c["h"].as_u64().unwrap() as usize);
        let expected = floats(&c["expected"]);
        let got = match c["kind"].as_str().unwrap() {
            "strokes" => {
                let mut m = if c["base"] == "blob" { blob.clone() } else { vec![0f32; w * h] };
                for s in c["strokes"].as_array().unwrap() {
                    let st = Stroke {
                        mode: if s["mode"] == "add" { StrokeMode::Add } else { StrokeMode::Erase },
                        radius: s["radius"].as_u64().unwrap() as u32,
                        hardness: s["hardness"].as_f64().unwrap(),
                        snap: 0.0,
                        pts: s["pts"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect(),
                    };
                    apply_stroke(&mut m, w, h, &st);
                }
                m
            }
            "expand" => expand(&blob, w, h, c["e"].as_f64().unwrap()),
            "feather" => feather(&blob, w, h, c["f"].as_f64().unwrap()),
            k => panic!("loại ca lạ {k}"),
        };
        let d = max_diff(&got, &expected);
        worst = worst.max(d);
        assert!(d < TOL, "ca {n} ({}) lệch tối đa {d}", c["kind"]);
        // kiểm thêm: ca có tác dụng thật (không trùng đầu vào) trừ khi cố ý
        if c["kind"] != "strokes" {
            assert!(max_diff(&got, &blob) > 1e-3, "ca {n} không đổi mặt nạ");
        }
    }
    println!("lệch tối đa Rust so với numpy: {worst:e}");
}
