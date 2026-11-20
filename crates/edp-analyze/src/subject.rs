//! Số liệu cho lớp vùng tự động (GĐ2g, spec mục 3.4): độ sáng da `skin_luma` và tỷ lệ người `person_fraction` từ mặt nạ mềm do `edp-mask` sinh.
//! CPU thuần, tất định, một luồng; build được wasm32.
use edp_core::{ImageBuf, Mask};

/// Lấy mẫu mỗi 4 pixel theo cả hai chiều (như `estimate_wb`).
const SAMPLE_STEP: usize = 4;
/// Hệ số luma Rec.2020 (như `analyze`), tổng bằng 1.
const LUMA: [f64; 3] = [0.2627, 0.6780, 0.0593];
/// Chỉ tính các điểm lấy mẫu có mặt nạ da từ ngưỡng này trở lên.
pub const SKIN_MASK_THRESHOLD: f64 = 0.5;
/// Ít hơn tỷ lệ này (0,25%) số điểm lấy mẫu là da thì không đo (`None`). THẨM MỸ/HIỆU CHỈNH (đề xuất, chốt sau spike S-7).
pub const SKIN_MIN_FRACTION: f64 = 0.0025;

/// Độ sáng da: trung vị luma tuyến tính (sau nhân `2^ev`) của các điểm lấy mẫu thuộc da, số điểm da và số điểm lấy mẫu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkinLuma {
    pub median: f64,
    pub count: u64,
    pub samples: u64,
}

/// Trung vị luma tuyến tính Rec.2020 của vùng da. Điểm lấy mẫu (x, y) là bội của 4; mặt nạ lấy mẫu song tuyến tính tại tâm pixel,
/// tọa độ chuẩn hóa `((x + 0,5) / w, (y + 0,5) / h)`. Giá trị lấy là phần tử thứ `n / 2` của dãy đã sắp tăng (n lẻ: giữa; n chẵn: phần tử giữa trên).
/// `None` khi số điểm da ít hơn `SKIN_MIN_FRACTION` số điểm lấy mẫu, ảnh rỗng hoặc `ev` không hữu hạn.
pub fn skin_luma(img: &ImageBuf, ev: f64, skin: &Mask) -> Option<SkinLuma> {
    let (w, h) = (img.width as usize, img.height as usize);
    if w == 0 || h == 0 || !ev.is_finite() {
        return None;
    }
    let gain = ev.exp2();
    let mut vals: Vec<f64> = Vec::new();
    let mut samples = 0u64;
    for y in (0..h).step_by(SAMPLE_STEP) {
        for x in (0..w).step_by(SAMPLE_STEP) {
            samples += 1;
            if skin.sample((x as f64 + 0.5) / w as f64, (y as f64 + 0.5) / h as f64) < SKIN_MASK_THRESHOLD {
                continue;
            }
            let p = img.pixel(x as u32, y as u32);
            if !p.iter().all(|c| c.is_finite()) {
                continue;
            }
            vals.push((LUMA[0] * p[0] as f64 + LUMA[1] * p[1] as f64 + LUMA[2] * p[2] as f64) * gain);
        }
    }
    if vals.is_empty() || (vals.len() as f64) < SKIN_MIN_FRACTION * samples as f64 {
        return None;
    }
    vals.sort_by(|a, b| a.total_cmp(b));
    Some(SkinLuma { median: vals[vals.len() / 2], count: vals.len() as u64, samples })
}

/// Tỷ lệ diện tích người: phần các ô của mặt nạ người (mọi lớp trừ nền) có xác suất từ `SKIN_MASK_THRESHOLD` (0,5) trở lên.
/// Không dùng trung bình mềm vì mặt nạ người có nền nhiễu khoảng 0,08 ở mọi ảnh (spike S-7: nhỏ nhất 0,090 trên 42 ảnh, kể cả ảnh gần như không có người).
pub fn person_fraction(person: &Mask) -> f64 {
    person.data.iter().filter(|v| **v as f64 >= SKIN_MASK_THRESHOLD).count() as f64 / person.data.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(w: u32, h: u32, v: [f32; 3]) -> ImageBuf {
        ImageBuf::new(w, h, (0..w * h).flat_map(|_| v).collect()).unwrap()
    }

    #[test]
    fn uniform_skin_gives_its_luma_times_the_ev_gain() {
        let img = flat(64, 48, [0.1, 0.1, 0.1]);
        let m = Mask::new(2, 2, vec![1.0; 4]).unwrap();
        let s = skin_luma(&img, 1.0, &m).unwrap();
        assert!((s.median - 0.2).abs() < 1e-6, "{}", s.median);
        assert_eq!(s.samples, 16 * 12);
        assert_eq!(s.count, s.samples);
        let c = flat(64, 48, [0.3, 0.2, 0.1]);
        let want = 0.2627 * 0.3 + 0.6780 * 0.2 + 0.0593 * 0.1;
        assert!((skin_luma(&c, 0.0, &m).unwrap().median - want).abs() < 1e-6);
    }

    #[test]
    fn only_masked_pixels_count_and_none_when_too_few() {
        // nửa trái là da (mặt nạ 2 x 1: [1, 0]); ảnh trái sáng 0,4, phải sáng 0,1
        let mut data = Vec::new();
        for _y in 0..48 {
            for x in 0..64 {
                let v = if x < 32 { 0.4f32 } else { 0.1 };
                data.extend([v, v, v]);
            }
        }
        let img = ImageBuf::new(64, 48, data).unwrap();
        let m = Mask::new(2, 1, vec![1.0, 0.0]).unwrap();
        let s = skin_luma(&img, 0.0, &m).unwrap();
        assert!((s.median - 0.4).abs() < 1e-6, "chỉ nửa trái: {}", s.median);
        assert!(s.count < s.samples && s.count > s.samples / 4);
        // da quá ít: mặt nạ 0 ở mọi nơi trừ một ô góc nhỏ
        let big = ImageBuf::new(640, 480, vec![0.2; 640 * 480 * 3]).unwrap();
        let tiny = Mask::new(640, 480, (0..640 * 480).map(|i| if i < 3 { 1.0 } else { 0.0 }).collect()).unwrap();
        assert!(skin_luma(&big, 0.0, &tiny).is_none(), "1 trên 19200 điểm lấy mẫu là da: dưới 0,25%");
        let some = Mask::new(640, 480, (0..640 * 480).map(|i| if i % 640 < 64 { 1.0 } else { 0.0 }).collect()).unwrap();
        assert!(skin_luma(&big, 0.0, &some).is_some(), "10% là da");
        assert!(skin_luma(&img, f64::NAN, &m).is_none());
    }

    #[test]
    fn person_fraction_is_the_share_of_cells_at_or_above_half() {
        assert!((person_fraction(&Mask::new(2, 2, vec![0.0, 0.5, 1.0, 1.0]).unwrap()) - 0.75).abs() < 1e-12);
        assert_eq!(person_fraction(&Mask::new(2, 2, vec![0.1, 0.49, 0.3, 0.08]).unwrap()), 0.0, "nền nhiễu thấp không tính là người");
    }
}
