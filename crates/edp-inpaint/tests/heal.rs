//! Kiểm `heal_image` và `choose_method` trên ảnh tổng hợp (không cần mô hình): bất biến ngoài vùng vá, chọn phương pháp, không có thao tác, thiếu mô hình.
use edp_core::{HealMethod, HealOp, ImageBuf, Stroke, StrokeMode};
use edp_inpaint::{choose_method, heal_image};

const W: u32 = 200;
const H: u32 = 150;

/// Ảnh gradient cộng nhiễu tất định (LCG), linear Rec.2020 trong (0, 1).
fn textured(w: u32, h: u32) -> ImageBuf {
    let mut seed: u32 = 12345;
    let mut data = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h {
        for x in 0..w {
            for c in 0..3 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let noise = (seed >> 8) as f32 / (1u32 << 24) as f32;
                data.push(0.2 + 0.4 * (x as f32 / w as f32) + 0.1 * c as f32 + 0.1 * noise + 0.1 * (y as f32 / h as f32));
            }
        }
    }
    ImageBuf::new(w, h, data).unwrap()
}

fn dot(cx: f64, cy: f64, radius_tenth: u32, method: HealMethod) -> HealOp {
    HealOp {
        id: "h1".into(),
        enabled: true,
        method,
        strokes: vec![Stroke { mode: StrokeMode::Add, radius: radius_tenth, hardness: 80.0, snap: 0.0, pts: vec![(cx * 10000.0) as u32, (cy * 10000.0) as u32] }],
    }
}

#[test]
fn smooth_leaves_pixels_outside_the_mask_bit_identical() {
    let mut img = textured(W, H);
    let before = img.clone();
    // Nét tròn tâm (100, 75), bán kính 500/10000 × 200 = 10 px.
    let op = dot(0.5, 0.5, 500, HealMethod::Smooth);
    let rep = heal_image(&mut img, &[op], 0.0, None).unwrap();
    assert_eq!(rep.applied, 1);
    let (mut changed, mut outside_checked) = (0usize, 0usize);
    for y in 0..H {
        for x in 0..W {
            let d = ((x as f64 + 0.5 - 100.0).powi(2) + (y as f64 + 0.5 - 75.0).powi(2)).sqrt();
            let a = img.pixel(x, y);
            let b = before.pixel(x, y);
            if d > 1.2 * 10.0 + 8.0 {
                outside_checked += 1;
                for c in 0..3 {
                    assert_eq!(a[c].to_bits(), b[c].to_bits(), "điểm ({x},{y}) ngoài vùng vá đổi (d = {d:.2})");
                }
            } else if a != b {
                changed += 1;
            }
        }
    }
    assert!(changed > 0, "vùng vá không đổi");
    assert!(outside_checked > 20000);
    assert!(img.data.iter().all(|v| v.is_finite()));
}

#[test]
fn no_active_ops_leaves_image_unchanged() {
    let mut img = textured(W, H);
    let before = img.clone();
    let disabled = HealOp { enabled: false, ..dot(0.5, 0.5, 500, HealMethod::Smooth) };
    let rep = heal_image(&mut img, &[disabled], 0.0, None).unwrap();
    assert_eq!(rep.applied, 0);
    let rep = heal_image(&mut img, &[], 0.0, None).unwrap();
    assert_eq!(rep.applied, 0);
    assert_eq!(img, before);
}

#[test]
fn lama_without_model_is_an_error_before_any_change() {
    let mut img = textured(W, H);
    let before = img.clone();
    let err = heal_image(&mut img, &[dot(0.5, 0.5, 500, HealMethod::Lama)], 0.0, None).unwrap_err();
    assert!(err.starts_with("INPAINT_MODEL_UNAVAILABLE"), "{err}");
    assert_eq!(img, before);
}

#[test]
fn choose_method_flat_is_smooth_and_striped_is_lama() {
    let s = [Stroke { mode: StrokeMode::Add, radius: 500, hardness: 80.0, snap: 0.0, pts: vec![5000, 5000] }];
    // Nền phẳng với nhiễu nhỏ: độ lệch chuẩn luma 8-bit dưới 6.
    let mut flat = textured(W, H);
    for (i, v) in flat.data.iter_mut().enumerate() {
        *v = 0.5 + 0.001 * ((i % 7) as f32 - 3.0) / 3.0;
    }
    assert_eq!(choose_method(&flat, &s, 0.0), HealMethod::Smooth);
    // Vân sọc đứng tương phản cao quanh lỗ.
    let mut stripes = textured(W, H);
    for y in 0..H {
        for x in 0..W {
            let v = if (x / 2) % 2 == 0 { 0.05 } else { 0.9 };
            stripes.set_pixel(x, y, [v, v, v]);
        }
    }
    assert_eq!(choose_method(&stripes, &s, 0.0), HealMethod::Lama);
}
