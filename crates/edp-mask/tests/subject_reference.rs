//! So `SkinModel::estimate_masks` + `edp_analyze::{skin_luma, person_fraction}` với tham chiếu numpy độc lập (spec GĐ2g mục 3.4, tiêu chí 4).
//! Cần hai biến môi trường (thiếu thì test hỏng, không bỏ qua): `EDP_SKIN_REF` (thư mục `NNNNNN.f32` của `tools/mask/skin_reference.py`) và
//! `EDP_SUBJECT_REF` (tệp `subject_reference.json` do `tools/mask/subject_reference.py` sinh).
use edp_analyze::{person_fraction, skin_luma};
use edp_core::ImageBuf;
use edp_mask::SkinModel;
use std::path::PathBuf;

#[test]
fn rust_subject_metrics_match_numpy_reference() {
    let dir = PathBuf::from(std::env::var("EDP_SKIN_REF").expect("đặt EDP_SKIN_REF (xem tools/mask/subject_reference.py)"));
    let jp = PathBuf::from(std::env::var("EDP_SUBJECT_REF").expect("đặt EDP_SUBJECT_REF tới subject_reference.json"));
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(jp).unwrap()).unwrap();
    assert_eq!(j["model_sha256"].as_str().unwrap(), edp_mask::MODEL_SHA256, "tham chiếu sinh bằng model khác");
    let ev = j["ev"].as_f64().unwrap();
    let hw = (j["height_width"][0].as_u64().unwrap() as u32, j["height_width"][1].as_u64().unwrap() as u32);
    let model = SkinModel::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/selfie_multiclass_256x256.onnx")).expect("nạp model");
    let results = j["results"].as_object().unwrap();
    assert_eq!(results.len(), 100);
    let (mut max_pf, mut max_luma, mut max_count, mut with_luma) = (0.0f64, 0.0f64, 0.0f64, 0usize);
    for (stem, want) in results {
        let data: Vec<f32> = std::fs::read(dir.join(format!("{stem}.f32"))).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let img = ImageBuf::new(hw.1, hw.0, data).unwrap();
        let (_, masks) = model.estimate_masks(&img, ev).unwrap();
        let pf = person_fraction(&masks.person);
        let d = (pf - want["person_fraction"].as_f64().unwrap()).abs();
        max_pf = max_pf.max(d);
        assert!(d <= 5e-4, "{stem}: person_fraction {pf} khác numpy {} ", want["person_fraction"]);
        let got = skin_luma(&img, ev, &masks.skin);
        match (got, want["skin_luma"].as_f64()) {
            (None, None) => {}
            (Some(g), Some(w)) => {
                with_luma += 1;
                let rel = (g.median - w).abs() / w.abs().max(1e-12);
                let crel = (g.count as f64 - want["count"].as_f64().unwrap()).abs() / want["count"].as_f64().unwrap().max(1.0);
                max_luma = max_luma.max(rel);
                max_count = max_count.max(crel);
                assert_eq!(g.samples, want["samples"].as_u64().unwrap(), "{stem}: số điểm lấy mẫu");
                assert!(rel <= 2e-3, "{stem}: skin_luma {} khác numpy {w} (tương đối {rel})", g.median);
                assert!(crel <= 2e-3, "{stem}: số điểm da {} khác numpy {}", g.count, want["count"]);
            }
            (g, w) => panic!("{stem}: Rust {g:?}, numpy {w:?} (một bên không đo được)"),
        }
    }
    println!("100 ảnh, EV {ev}: {with_luma} ảnh có skin_luma; chênh tối đa person_fraction {max_pf:.3e}, skin_luma (tương đối) {max_luma:.3e}, số điểm da (tương đối) {max_count:.3e}");
    assert!(with_luma >= 90, "ít ảnh có skin_luma: {with_luma}");
}
