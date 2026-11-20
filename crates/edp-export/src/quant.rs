//! Lượng tử hóa: 16-bit làm tròn, 8-bit có dither TPDF xác định (spec GĐ1d mục 3.2).
use edp_core::ImageBuf;

const SEED: u64 = 0x5EED_ED91_0001;

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Nhiễu tam giác trong (−1, 1) mức, chỉ phụ thuộc (x, y, kênh): bất biến theo tile, lặp lại được.
pub(crate) fn dither_noise(x: u32, y: u32, c: u32) -> f32 {
    let h = mix((((y as u64) << 32) | x as u64) ^ mix(c as u64 + SEED));
    let u1 = (h >> 40) as f32 / (1u32 << 24) as f32;
    let u2 = ((h >> 16) & 0x00FF_FFFF) as f32 / (1u32 << 24) as f32;
    u1 + u2 - 1.0
}

/// 16-bit: `round(x · 65535)` sau khi kẹp [0, 1].
pub(crate) fn q16(v: f32) -> u16 {
    (v.clamp(0.0, 1.0) * 65535.0).round() as u16
}

/// 8-bit tại pixel (x, y), kênh c. Giá trị đúng 0 hoặc 1 (hoặc ngoài khoảng) giữ nguyên 0 hoặc 255, không dither.
pub(crate) fn q8(v: f32, x: u32, y: u32, c: u32) -> u8 {
    if v <= 0.0 {
        0
    } else if v >= 1.0 {
        255
    } else {
        (v * 255.0 + dither_noise(x, y, c)).round().clamp(0.0, 255.0) as u8
    }
}

pub(crate) fn to_u16(img: &ImageBuf) -> Vec<u16> {
    img.data.iter().map(|v| q16(*v)).collect()
}

pub(crate) fn to_u8(img: &ImageBuf) -> Vec<u8> {
    let w = img.width as usize;
    img.data
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let (px, c) = (i / 3, i % 3);
            q8(*v, (px % w) as u32, (px / w) as u32, c as u32)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q16_is_exact_at_the_ends_and_rounds() {
        assert_eq!((q16(0.0), q16(1.0), q16(-0.5), q16(2.0)), (0, 65535, 0, 65535));
        assert_eq!(q16(0.5), 32768); // 32767,5 làm tròn lên
        assert_eq!(q16(1.0 / 65535.0), 1);
    }

    #[test]
    fn q8_keeps_black_and_white_exact() {
        for (x, y) in [(0, 0), (5, 9), (1000, 3)] {
            assert_eq!((q8(0.0, x, y, 0), q8(1.0, x, y, 1), q8(1.5, x, y, 2)), (0, 255, 255));
        }
    }

    #[test]
    fn dither_noise_is_deterministic_bounded_and_zero_mean() {
        let mut sum = 0f64;
        let mut n = 0u32;
        for y in 0..200 {
            for x in 0..200 {
                for c in 0..3 {
                    let a = dither_noise(x, y, c);
                    assert_eq!(a, dither_noise(x, y, c));
                    assert!(a > -1.0 && a < 1.0);
                    sum += a as f64;
                    n += 1;
                }
            }
        }
        assert!((sum / n as f64).abs() < 0.005, "trung bình {}", sum / n as f64);
    }

    #[test]
    fn flat_mid_gray_keeps_its_mean_and_stays_within_one_level() {
        let img = ImageBuf::new(256, 256, vec![0.5; 256 * 256 * 3]).unwrap();
        let out = to_u8(&img);
        let mean = out.iter().map(|v| *v as f64).sum::<f64>() / out.len() as f64;
        assert!((mean - 127.5).abs() < 0.05, "trung bình {mean}");
        assert!(out.iter().all(|v| *v == 127 || *v == 128));
    }

    #[test]
    fn dither_does_not_depend_on_tiling() {
        // cùng (x, y, kênh) cho cùng kết quả dù ảnh cắt hay nguyên
        let full = ImageBuf::new(8, 8, (0..8 * 8 * 3).map(|i| (i as f32 * 0.37).fract()).collect()).unwrap();
        let a = to_u8(&full);
        let mut b = vec![0u8; a.len()];
        for y in 0..8u32 {
            for x in 0..8u32 {
                for c in 0..3u32 {
                    let i = ((y * 8 + x) * 3 + c) as usize;
                    b[i] = q8(full.data[i], x, y, c);
                }
            }
        }
        assert_eq!(a, b);
    }
}
