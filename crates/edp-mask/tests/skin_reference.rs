//! So `edp-mask` với tham chiếu numpy độc lập và với nhãn trên 100 ảnh FaceSynthetics (spec GĐ2d mục 3.8 điểm 2 và 3).
//! Cần biến môi trường `EDP_SKIN_REF`: thư mục có `NNNNNN.f32` và `reference.json` do `tools/mask/skin_reference.py` sinh (thiếu thì test hỏng, không bỏ qua).
use edp_core::ImageBuf;
use edp_mask::SkinModel;
use std::path::PathBuf;

fn corr(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        sab += (x - ma) * (y - mb);
        saa += (x - ma) * (x - ma);
        sbb += (y - mb) * (y - mb);
    }
    sab / (saa * sbb).sqrt()
}

#[test]
fn rust_matches_numpy_reference_and_correlates_with_labels() {
    let dir = PathBuf::from(std::env::var("EDP_SKIN_REF").expect("đặt EDP_SKIN_REF tới thư mục tham chiếu da (xem plan GĐ2d)"));
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("reference.json")).unwrap()).unwrap();
    let hw = (j["height_width"][0].as_u64().unwrap() as u32, j["height_width"][1].as_u64().unwrap() as u32);
    let files: Vec<String> = j["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    let reference: Vec<f64> = j["ref_fraction"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    let gt: Vec<f64> = j["gt_fraction"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!(j["model_sha256"].as_str().unwrap(), edp_mask::MODEL_SHA256, "tham chiếu sinh bằng model khác");
    assert_eq!(files.len(), 100);
    let model = SkinModel::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/selfie_multiclass_256x256.onnx")).expect("nạp model");
    let (mut got, mut max_diff) = (Vec::new(), 0.0f64);
    for (k, stem) in files.iter().enumerate() {
        let data: Vec<f32> = std::fs::read(dir.join(format!("{stem}.f32"))).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let img = ImageBuf::new(hw.1, hw.0, data).unwrap();
        let f = model.estimate(&img, 0.0).unwrap().skin_fraction;
        max_diff = max_diff.max((f - reference[k]).abs());
        got.push(f);
    }
    let c = corr(&got, &gt);
    let mae = got.iter().zip(&gt).map(|(a, b)| (a - b).abs()).sum::<f64>() / 100.0;
    let bias = got.iter().zip(&gt).map(|(a, b)| a - b).sum::<f64>() / 100.0;
    let same = got.iter().zip(&gt).filter(|(a, b)| (**a > 0.05) == (**b > 0.05)).count();
    println!("chênh tối đa so numpy {max_diff:.3e}; tương quan so nhãn {c:.4}; MAE {mae:.4}; bias {bias:+.4}; trùng quyết định ngưỡng 0,05: {same}/100");
    assert!(max_diff <= 1e-3, "chênh so với numpy {max_diff}");
    assert!(c >= 0.65, "tương quan so với nhãn {c}");
}
