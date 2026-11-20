//! GĐ2c: `estimate_wb` trên ảnh tổng hợp có lệch màu ĐÃ BIẾT (spec mục 3.8 điểm 1). Lệch được tạo bằng nghịch đảo của `wb_matrix` của engine (tham chiếu độc lập với mã ước lượng).
use edp_analyze::{analyze, estimate_wb, AnalyzeError, NormalizeParams, WbReason};
use edp_core::ImageBuf;
use edp_engine::reference::color::{mat_inv, mat_vec};
use edp_engine::reference::wb::wb_matrix;

const SIZE: u32 = 256;

/// Nửa trái là dải xám (0,1 đến 0,5), nửa phải là các mảng màu bão hòa; mọi pixel đi qua nghịch đảo của `wb_matrix(kelvin, tint)` (ám màu).
/// `kelvin = 6500` và `tint = 0` là ảnh không ám.
fn cast_image(kelvin: f64, tint: f64, with_gray: bool) -> ImageBuf {
    cast_image_gray(kelvin, tint, with_gray, (0.1, 0.5))
}

/// Như `cast_image` nhưng dải xám là `gray.0` đến `gray.1` (xám tối ít màu hơn khi bị ám: chroma Oklab tăng theo độ sáng).
fn cast_image_gray(kelvin: f64, tint: f64, with_gray: bool, gray: (f64, f64)) -> ImageBuf {
    let cast = mat_inv(&wb_matrix(kelvin, tint));
    let colors = [[0.6, 0.1, 0.05], [0.05, 0.5, 0.1], [0.1, 0.1, 0.6]];
    let mut data = Vec::new();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let rgb = if x < SIZE / 2 && with_gray {
                let v = gray.0 + (gray.1 - gray.0) * (y as f64 / SIZE as f64);
                [v, v, v]
            } else {
                colors[((x / 16 + y / 16) % 3) as usize]
            };
            let c = mat_vec(&cast, &rgb);
            data.extend_from_slice(&[c[0] as f32, c[1] as f32, c[2] as f32]);
        }
    }
    ImageBuf::new(SIZE, SIZE, data).unwrap()
}

fn flat(v: f32) -> ImageBuf {
    ImageBuf::new(SIZE, SIZE, vec![v; (SIZE * SIZE * 3) as usize]).unwrap()
}

#[test]
fn an_uncast_image_is_inside_the_dead_zone() {
    let e = estimate_wb(&cast_image(6500.0, 0.0, true), 0.0).unwrap();
    assert_eq!((e.applied, e.clamped, e.reason), (false, false, WbReason::WithinDeadZone));
    assert_eq!((e.kelvin, e.tint), (6500.0, 0.0));
    assert!(e.cast_mired.abs() < 1e-6 && e.raw_tint.abs() < 1e-6, "{e:?}");
    assert!(e.neutral_count >= 500 && e.neutral_fraction > 0.4 && e.neutral_fraction < 0.6, "{e:?}");
}

#[test]
fn a_known_cast_within_the_cap_is_recovered() {
    // lệch nhẹ (khoảng 13 đến 19 mired): xám bị ám vẫn có chroma Oklab dưới 0,02 nên được chọn làm điểm trung tính
    for (kelvin, tint) in [(5900.0, 5.0), (6000.0, -8.0), (7200.0, 0.0), (7000.0, 12.0)] {
        let e = estimate_wb(&cast_image(kelvin, tint, true), 0.0).unwrap();
        assert!(e.applied && !e.clamped && e.reason == WbReason::Applied, "({kelvin}, {tint}): {e:?}");
        assert!((1e6 / e.kelvin - 1e6 / kelvin).abs() < 1e-3 && (e.tint - tint).abs() < 1e-3, "({kelvin}, {tint}) ước lượng ({}, {})", e.kelvin, e.tint);
        assert!((e.raw_kelvin - e.kelvin).abs() < 1e-6 && (e.raw_tint - e.tint).abs() < 1e-9);
    }
}

#[test]
fn warm_and_cool_casts_have_opposite_signs() {
    let warm = estimate_wb(&cast_image(5800.0, 0.0, true), 0.0).unwrap();
    let cool = estimate_wb(&cast_image(7400.0, 0.0, true), 0.0).unwrap();
    assert!(warm.cast_mired > 10.0 && warm.kelvin < 6500.0, "{warm:?}");
    assert!(cool.cast_mired < -10.0 && cool.kelvin > 6500.0, "{cool:?}");
}

#[test]
fn a_cast_beyond_the_cap_is_clamped() {
    // lệch tint +50 (trần là 40): xám tối (0,06 đến 0,09) để chroma sau khi bị ám vẫn dưới 0,02 và đủ điểm trung tính
    let e = estimate_wb(&cast_image_gray(6500.0, 50.0, true, (0.06, 0.09)), 0.0).unwrap();
    assert!(e.applied && e.clamped && e.reason == WbReason::Applied, "{e:?}");
    // tint bị kẹp ở +40; nghiệm chưa kẹp (+50) vẫn được ghi; kelvin không đổi
    assert!((e.tint - 40.0).abs() < 1e-9, "{e:?}");
    assert!((e.raw_tint - 50.0).abs() < 1e-3 && e.cast_mired.abs() < 1e-3, "{e:?}");
    assert!((e.kelvin - 6500.0).abs() < 1e-2, "{e:?}");
}

#[test]
fn a_strong_cast_makes_the_grays_too_colorful_to_be_neutral_points() {
    // giới hạn đã biết: ám nặng làm chroma Oklab của xám vượt 0,02 nên không còn đủ điểm trung tính; giữ as_shot
    let e = estimate_wb(&cast_image(4300.0, 60.0, true), 0.0).unwrap();
    assert_eq!((e.applied, e.reason), (false, WbReason::TooFewNeutrals), "{e:?}");
}

#[test]
fn a_small_cast_stays_as_shot() {
    let e = estimate_wb(&cast_image(6300.0, 2.0, true), 0.0).unwrap();
    assert_eq!((e.applied, e.reason), (false, WbReason::WithinDeadZone));
    assert_eq!((e.kelvin, e.tint), (6500.0, 0.0));
    assert!(e.cast_mired > 0.0 && e.cast_mired < 10.0, "{e:?}");
}

#[test]
fn an_image_of_saturated_colors_has_too_few_neutrals() {
    let e = estimate_wb(&cast_image(5000.0, 0.0, false), 0.0).unwrap();
    assert_eq!((e.applied, e.reason, e.neutral_count), (false, WbReason::TooFewNeutrals, 0));
    assert_eq!((e.kelvin, e.tint, e.raw_kelvin, e.raw_tint, e.cast_mired), (6500.0, 0.0, 6500.0, 0.0, 0.0));
}

#[test]
fn clipped_and_dark_pixels_are_not_neutral_points() {
    // 0,95 là vùng cháy (trên 0,9); 0,01 là quá tối (luma dưới 0,05)
    assert_eq!(estimate_wb(&flat(0.95), 0.0).unwrap().reason, WbReason::TooFewNeutrals);
    assert_eq!(estimate_wb(&flat(0.01), 0.0).unwrap().reason, WbReason::TooFewNeutrals);
    // EV đưa giá trị vào hoặc ra khỏi khoảng được chọn
    assert_eq!(estimate_wb(&flat(0.3), 0.0).unwrap().reason, WbReason::WithinDeadZone);
    assert_eq!(estimate_wb(&flat(0.3), 2.0).unwrap().reason, WbReason::TooFewNeutrals);
    assert_eq!(estimate_wb(&flat(0.01), 3.0).unwrap().reason, WbReason::WithinDeadZone);
}

#[test]
fn too_few_samples_is_not_enough_even_if_all_are_neutral() {
    // 32 x 32 pixel cho 64 mẫu, ít hơn 500
    let img = ImageBuf::new(32, 32, vec![0.3; 32 * 32 * 3]).unwrap();
    let e = estimate_wb(&img, 0.0).unwrap();
    assert_eq!((e.reason, e.neutral_count, e.neutral_fraction), (WbReason::TooFewNeutrals, 64, 1.0));
}

#[test]
fn analyze_carries_the_estimate_at_its_own_exposure() {
    let img = cast_image(5300.0, 10.0, true);
    let a = analyze(&img, &NormalizeParams::default()).unwrap();
    assert_eq!(a.wb, estimate_wb(&img, a.exposure_ev).unwrap());
}

#[test]
fn bad_input_is_reported() {
    assert_eq!(estimate_wb(&ImageBuf::new(0, 0, vec![]).unwrap(), 0.0), Err(AnalyzeError::EmptyImage));
    let mut data = vec![0.3f32; 12 * 12 * 3];
    data[7] = f32::NAN;
    assert_eq!(estimate_wb(&ImageBuf::new(12, 12, data).unwrap(), 0.0), Err(AnalyzeError::NonFinite));
}
