//! Test `edp-mask` (spec GĐ2d mục 3.8 điểm 1). Cần tệp model ở `models/` của dự án.
use edp_core::ImageBuf;
use edp_mask::*;
use std::path::PathBuf;

fn model_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/selfie_multiclass_256x256.onnx")
}

fn constant(w: u32, h: u32, v: f32) -> ImageBuf {
    ImageBuf::new(w, h, vec![v; (w * h * 3) as usize]).unwrap()
}

fn encode(v: f64) -> f64 {
    if v > 0.0031308 { 1.055 * v.powf(1.0 / 2.4) - 0.055 } else { 12.92 * v }
}

#[test]
fn matrix_matches_engine() {
    let m = edp_engine::reference::color::rec2020_to_srgb();
    for i in 0..3 {
        for j in 0..3 {
            assert!((m[i][j] - REC2020_TO_SRGB[i][j]).abs() < 1e-12, "[{i}][{j}]");
        }
    }
}

#[test]
fn prepare_input_gray_is_exact_and_normalizes_any_size() {
    // xám phẳng (Rec.2020 và sRGB cùng D65: xám giữ xám); kích thước không chia hết 256 vẫn ra đúng hằng số
    for (w, h) in [(512u32, 512u32), (300, 200), (100, 37), (1, 1)] {
        let x = prepare_input(&constant(w, h, 0.18), 0.0).unwrap();
        assert_eq!(x.len(), 256 * 256 * 3);
        let want = (2.0 * encode(0.18) - 1.0) as f32;
        assert!(x.iter().all(|v| (v - want).abs() < 1e-5), "{w}x{h}: {} đến {}", x.iter().cloned().fold(f32::MAX, f32::min), x.iter().cloned().fold(f32::MIN, f32::max));
    }
    // EV +1 nhân đôi giá trị tuyến tính; giá trị cháy bị kẹp về 1 (x = 1)
    let up = prepare_input(&constant(64, 64, 0.18), 1.0).unwrap();
    assert!((up[0] - (2.0 * encode(0.36) - 1.0) as f32).abs() < 1e-5);
    let hot = prepare_input(&constant(64, 64, 100.0), 0.0).unwrap();
    assert!(hot.iter().all(|v| (v - 1.0).abs() < 1e-6));
    // không hữu hạn coi là 0 (x = −1)
    let nan = prepare_input(&constant(8, 8, f32::NAN), 0.0).unwrap();
    assert!(nan.iter().all(|v| (v + 1.0).abs() < 1e-6));
}

#[test]
fn prepare_input_averages_by_area() {
    // nửa trái 0, nửa phải 1 ở 512 × 512: cột 0..127 ra −1, cột 128..255 ra +1
    let mut data = vec![0.0f32; 512 * 512 * 3];
    for y in 0..512usize {
        for x in 256..512usize {
            for c in 0..3 {
                data[(y * 512 + x) * 3 + c] = 1.0;
            }
        }
    }
    let x = prepare_input(&ImageBuf::new(512, 512, data).unwrap(), 0.0).unwrap();
    assert!((x[0] + 1.0).abs() < 1e-6 && (x[(100 * 256 + 127) * 3] + 1.0).abs() < 1e-6);
    assert!((x[(100 * 256 + 128) * 3] - 1.0).abs() < 1e-6 && (x[(255 * 256 + 255) * 3 + 2] - 1.0).abs() < 1e-6);
    // 384 chia 256 = 1,5 pixel mỗi ô: ô 0 phủ pixel 0 và nửa pixel 1; ảnh 0 ở pixel chẵn và 1 ở pixel lẻ -> (0·1 + 1·0,5)/1,5 = 1/3
    let mut d2 = vec![0.0f32; 384 * 4 * 3];
    for y in 0..4usize {
        for x in (1..384usize).step_by(2) {
            for c in 0..3 {
                d2[(y * 384 + x) * 3 + c] = 1.0;
            }
        }
    }
    let x = prepare_input(&ImageBuf::new(384, 4, d2).unwrap(), 0.0).unwrap();
    let third = (2.0 * encode(1.0 / 3.0) - 1.0) as f32;
    assert!((x[0] - third).abs() < 1e-5, "{} và {third}", x[0]);
}

#[test]
fn invalid_input_is_rejected() {
    assert!(matches!(prepare_input(&ImageBuf::zeros(0, 5), 0.0), Err(MaskError::InvalidImage(_))));
    assert!(matches!(prepare_input(&constant(4, 4, 0.5), f64::NAN), Err(MaskError::InvalidImage(_))));
}

#[test]
fn wrong_hash_missing_file_are_rejected() {
    let dir = std::env::temp_dir().join("edp_mask_test_hash");
    std::fs::create_dir_all(&dir).unwrap();
    let bad = dir.join("not_the_model.onnx");
    std::fs::write(&bad, b"khong phai model").unwrap();
    match SkinModel::load(&bad) {
        Err(MaskError::HashMismatch { expected, actual }) => {
            assert_eq!(expected, MODEL_SHA256);
            assert_ne!(actual, MODEL_SHA256);
        }
        other => panic!("mong HashMismatch, được {:?}", other.map(|_| ())),
    }
    assert!(matches!(SkinModel::load(&dir.join("khong_co.onnx")), Err(MaskError::Io(_))));
}

#[test]
fn estimate_is_deterministic_and_in_range() {
    let m = SkinModel::load(&model_path()).expect("nạp model");
    // ảnh nhẹ có cấu trúc, không vuông
    let (w, h) = (200u32, 120u32);
    let mut data = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let t = (x + y) as f32 / (w + h) as f32;
            data.extend_from_slice(&[0.2 + 0.4 * t, 0.12 + 0.2 * t, 0.08 + 0.1 * (1.0 - t)]);
        }
    }
    let img = ImageBuf::new(w, h, data).unwrap();
    let a = m.estimate(&img, 0.5).unwrap();
    let b = m.estimate(&img, 0.5).unwrap();
    assert_eq!(a, b, "hai lần chạy giống từng bit");
    assert!((0.0..=1.0).contains(&a.skin_fraction));
    assert_eq!(a.class_map.len(), 256 * 256);
    assert!(a.class_map.iter().all(|&c| (c as usize) < CLASSES));
    let skin = a.class_map.iter().filter(|c| SKIN_CLASSES.contains(c)).count();
    assert_eq!(a.skin_fraction, skin as f64 / 65536.0);
    // ảnh vuông và không vuông đều ra kết quả hữu hạn; EV khác nhau cho kết quả hợp lệ
    let sq = m.estimate(&constant(64, 64, 0.2), 0.0).unwrap();
    assert!((0.0..=1.0).contains(&sq.skin_fraction));
}

#[test]
fn soft_masks_follow_softmax_of_the_logits() {
    let n = 256 * 256;
    let mut logits = vec![0.0f32; n * CLASSES];
    // ô 0: lớp 2 (da thân) chiếm ưu thế; ô 1: lớp 0 (nền) chiếm ưu thế; ô 2: lớp 4 (quần áo); ô 3 và còn lại: đều nhau
    logits[2] = 20.0;
    logits[CLASSES] = 20.0;
    logits[2 * CLASSES + 4] = 20.0;
    let m = soft_masks(&logits).unwrap();
    assert_eq!((m.skin.width, m.skin.height, m.person.width, m.person.height), (256, 256, 256, 256));
    assert!(m.skin.data[0] > 0.999 && m.person.data[0] > 0.999);
    assert!(m.skin.data[1] < 1e-6 && m.person.data[1] < 1e-6);
    assert!(m.skin.data[2] < 1e-6 && m.person.data[2] > 0.999, "quần áo là người nhưng không phải da");
    assert!((m.skin.data[3] - 1.0 / 3.0).abs() < 1e-6 && (m.person.data[3] - 5.0 / 6.0).abs() < 1e-6, "đều nhau: p = 1/6 mỗi lớp");
    // GĐ1d9a: quần áo = p(lớp 4)
    assert!(m.clothes.data[2] > 0.99 && m.clothes.data[0] < 1e-6 && m.clothes.data[1] < 1e-6, "lớp 4 → clothes ≈ 1, lớp khác ≈ 0");
    assert!((m.clothes.data[3] - 1.0 / 6.0).abs() < 1e-6, "đều nhau: p = 1/6");
    assert!(m.skin.data.iter().chain(m.person.data.iter()).chain(m.clothes.data.iter()).all(|v| (0.0..=1.0).contains(v)));
    // giá trị logit lớn không tràn số (trừ giá trị lớn nhất)
    let mut big = vec![0.0f32; n * CLASSES];
    big[0] = 1.0e4;
    assert!(soft_masks(&big).unwrap().person.data[0] < 1e-6);
}

#[test]
fn soft_masks_reject_bad_input() {
    assert!(soft_masks(&[0.0; 10]).is_err());
    let mut l = vec![0.0f32; 256 * 256 * CLASSES];
    l[5] = f32::NAN;
    assert!(soft_masks(&l).is_err());
    // estimate_from_logits giữ hành vi argmax của GĐ2d
    let mut l = vec![0.0f32; 256 * 256 * CLASSES];
    l[3] = 1.0; // ô 0: lớp 3
    let e = estimate_from_logits(&l);
    assert_eq!(e.class_map[0], 3);
    assert_eq!(e.skin_fraction, 1.0 / 65536.0);
}

#[test]
fn estimate_masks_matches_estimate_on_the_real_model() {
    let model = SkinModel::load(&model_path()).unwrap();
    let img = constant(64, 64, 0.18);
    let (est, masks) = model.estimate_masks(&img, 0.0).unwrap();
    assert_eq!(est, model.estimate(&img, 0.0).unwrap());
    assert_eq!(masks.skin.data.len(), 65536);
    assert!(masks.skin.data.iter().chain(masks.person.data.iter()).all(|v| (0.0..=1.0).contains(v)));
}
