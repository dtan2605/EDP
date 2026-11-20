//! Thu nhỏ Lanczos3 tách trục trong không gian tuyến tính (spec GĐ1d mục 3.3).
use crate::{validate_image, ExportError};
use edp_core::ImageBuf;

fn lanczos3(x: f64) -> f64 {
    let ax = x.abs();
    if ax >= 3.0 {
        0.0
    } else if ax < 1e-12 {
        1.0
    } else {
        let px = std::f64::consts::PI * x;
        3.0 * px.sin() * (px / 3.0).sin() / (px * px)
    }
}

/// Với mỗi tọa độ đích: (chỉ số nguồn đầu tiên, trọng số chuẩn hóa tổng bằng 1). Chỉ số ngoài biên được kẹp khi dùng.
fn weights(src: usize, dst: usize) -> Vec<(isize, Vec<f32>)> {
    let scale = src as f64 / dst as f64; // >= 1
    let filter = scale.max(1.0);
    let support = 3.0 * filter;
    (0..dst)
        .map(|d| {
            let center = (d as f64 + 0.5) * scale - 0.5;
            let first = (center - support).floor() as isize + 1;
            let last = (center + support).floor() as isize;
            let mut w: Vec<f64> = (first..=last).map(|i| lanczos3((i as f64 - center) / filter)).collect();
            let sum: f64 = w.iter().sum();
            for v in &mut w {
                *v /= sum;
            }
            (first, w.into_iter().map(|v| v as f32).collect())
        })
        .collect()
}

fn dst_size(w: u32, h: u32, long_edge: u32) -> (u32, u32) {
    if w >= h {
        (long_edge, ((h as f64 * long_edge as f64 / w as f64).round() as u32).max(1))
    } else {
        (((w as f64 * long_edge as f64 / h as f64).round() as u32).max(1), long_edge)
    }
}

/// Thu nhỏ ảnh tuyến tính sao cho cạnh dài bằng `long_edge`. Lỗi `InvalidOptions` nếu `long_edge` bằng 0 hoặc lớn hơn cạnh dài gốc.
/// Kết quả kẹp không âm (thùy âm của Lanczos); giá trị trên 1 giữ nguyên.
pub fn resize_linear(img: &ImageBuf, long_edge: u32) -> Result<ImageBuf, ExportError> {
    validate_image(img)?;
    let (w, h) = (img.width, img.height);
    if long_edge == 0 {
        return Err(ExportError::InvalidOptions("cạnh dài đầu ra phải lớn hơn 0".into()));
    }
    if long_edge > w.max(h) {
        return Err(ExportError::InvalidOptions(format!("cạnh dài đầu ra {long_edge} lớn hơn cạnh dài gốc {}: không phóng to", w.max(h))));
    }
    if long_edge == w.max(h) {
        return Ok(img.clone());
    }
    let (dw, dh) = dst_size(w, h, long_edge);
    let (wu, hu, dwu, dhu) = (w as usize, h as usize, dw as usize, dh as usize);
    let wx = weights(wu, dwu);
    let wy = weights(hu, dhu);
    // ngang: (dw × h)
    let mut mid = vec![0f32; dwu * hu * 3];
    for y in 0..hu {
        let row = &img.data[y * wu * 3..(y + 1) * wu * 3];
        for (x, (first, ws)) in wx.iter().enumerate() {
            let mut acc = [0f32; 3];
            for (k, wt) in ws.iter().enumerate() {
                let sx = (*first + k as isize).clamp(0, wu as isize - 1) as usize;
                for c in 0..3 {
                    acc[c] += wt * row[sx * 3 + c];
                }
            }
            mid[(y * dwu + x) * 3..(y * dwu + x) * 3 + 3].copy_from_slice(&acc);
        }
    }
    // dọc: (dw × dh)
    let mut out = vec![0f32; dwu * dhu * 3];
    for (y, (first, ws)) in wy.iter().enumerate() {
        for x in 0..dwu {
            let mut acc = [0f32; 3];
            for (k, wt) in ws.iter().enumerate() {
                let sy = (*first + k as isize).clamp(0, hu as isize - 1) as usize;
                for c in 0..3 {
                    acc[c] += wt * mid[(sy * dwu + x) * 3 + c];
                }
            }
            for c in 0..3 {
                out[(y * dwu + x) * 3 + c] = acc[c].max(0.0);
            }
        }
    }
    ImageBuf::new(dw, dh, out).map_err(ExportError::Encode)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(w: u32, h: u32, v: f32) -> ImageBuf {
        ImageBuf::new(w, h, vec![v; (w * h * 3) as usize]).unwrap()
    }

    #[test]
    fn output_size_follows_the_long_edge_rule() {
        assert_eq!(dst_size(6000, 4000, 2000), (2000, 1333));
        assert_eq!(dst_size(4000, 6000, 2000), (1333, 2000));
        assert_eq!(dst_size(100, 1, 10), (10, 1));
        let r = resize_linear(&flat(60, 40, 0.3), 20).unwrap();
        assert_eq!((r.width, r.height), (20, 13));
    }

    #[test]
    fn flat_image_stays_flat() {
        let r = resize_linear(&flat(64, 48, 0.25), 20).unwrap();
        assert!(r.data.iter().all(|v| (v - 0.25).abs() < 1e-6));
        let hdr = resize_linear(&flat(64, 48, 3.0), 16).unwrap();
        assert!(hdr.data.iter().all(|v| (v - 3.0).abs() < 1e-5));
    }

    #[test]
    fn weights_sum_to_one() {
        for (src, dst) in [(100, 10), (100, 99), (7, 3), (1000, 333)] {
            for (_, w) in weights(src, dst) {
                let s: f32 = w.iter().sum();
                assert!((s - 1.0).abs() < 1e-5, "{src}->{dst}: {s}");
            }
        }
    }

    #[test]
    fn linear_ramp_keeps_its_mean() {
        let w = 120u32;
        let data: Vec<f32> = (0..w).flat_map(|x| [x as f32 / (w - 1) as f32; 3]).collect();
        let img = ImageBuf::new(w, 1, data).unwrap();
        let r = resize_linear(&img, 30).unwrap();
        let mean = r.data.iter().sum::<f32>() / r.data.len() as f32;
        assert!((mean - 0.5).abs() < 0.01, "trung bình {mean}");
        // đơn điệu (không đảo chiều) ở phần giữa của dốc
        let mid: Vec<f32> = (5..25).map(|x| r.data[x * 3]).collect();
        assert!(mid.windows(2).all(|p| p[1] >= p[0] - 1e-4));
    }

    #[test]
    fn bad_long_edge_is_invalid_options_and_equal_is_a_copy() {
        let img = flat(40, 30, 0.5);
        assert!(matches!(resize_linear(&img, 0), Err(ExportError::InvalidOptions(_))));
        assert!(matches!(resize_linear(&img, 41), Err(ExportError::InvalidOptions(_))));
        assert_eq!(resize_linear(&img, 40).unwrap(), img);
    }

    #[test]
    fn result_is_never_negative() {
        // cạnh sắc trắng-đen: thùy âm của Lanczos phải bị kẹp
        let w = 64u32;
        let data: Vec<f32> = (0..w).flat_map(|x| [if x < 32 { 0.0 } else { 1.0 }; 3]).collect();
        let r = resize_linear(&ImageBuf::new(w, 1, data).unwrap(), 16).unwrap();
        assert!(r.data.iter().all(|v| *v >= 0.0));
    }

    #[test]
    fn invalid_image_is_rejected() {
        let bad = ImageBuf { width: 4, height: 4, data: vec![0.0; 5] };
        assert!(matches!(resize_linear(&bad, 2), Err(ExportError::InvalidImage)));
    }
}
