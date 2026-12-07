//! Số đo ảnh KẾT QUẢ (sRGB đã mã hóa, 0..1) cho chủ đề thích ứng (spec GĐ1d17 mục 3.1) và mức nhiễu (mục 3.2).
use crate::AnalyzeError;
use edp_core::ImageBuf;

/// Số ngăn histogram của L trên [0, 1].
pub const OUT_BINS: usize = 4096;
pub const WARMTH_MAX_CHROMA: f64 = 0.08;
pub const WARMTH_L_MIN: f64 = 0.2;
pub const WARMTH_L_MAX: f64 = 0.95;
pub const WARMTH_MIN_FRACTION: f64 = 0.02;
pub const CLIP_HI: f32 = 0.995;
pub const CLIP_LO: f32 = 0.005;
pub const NOISE_LONG_EDGE: u32 = 1024;
/// Bỏ phần trăm điểm có |Laplace| lớn nhất (cạnh, kết cấu) khi ước lượng nhiễu.
pub const NOISE_DROP_TOP: f64 = 0.10;
const LUMA2020: [f64; 3] = [0.2627, 0.6780, 0.0593];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutputMetrics {
    pub l_median: f64,
    pub l_spread: f64,
    pub chroma_mean: f64,
    pub warmth: Option<f64>,
    pub clip_hi: f64,
    pub clip_lo: f64,
}

fn srgb_decode(v: f64) -> f64 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

/// Oklab của sRGB tuyến tính (Ottosson 2020).
pub fn oklab_srgb_linear(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    (
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    )
}

/// Bách phân vị p của histogram L: điểm giữa ngăn đầu tiên có tổng tích lũy ≥ ceil(p·n) (tối thiểu 1).
fn hist_quantile(hist: &[u64], n: u64, p: f64) -> f64 {
    let target = ((p * n as f64).ceil() as u64).max(1);
    let mut acc = 0u64;
    for (i, &c) in hist.iter().enumerate() {
        acc += c;
        if acc >= target {
            return (i as f64 + 0.5) / OUT_BINS as f64;
        }
    }
    1.0 - 0.5 / OUT_BINS as f64
}

pub fn output_metrics(img: &ImageBuf) -> Result<OutputMetrics, AnalyzeError> {
    let n = img.width as u64 * img.height as u64;
    if n == 0 {
        return Err(AnalyzeError::EmptyImage);
    }
    let mut hist = vec![0u64; OUT_BINS];
    let (mut chroma_sum, mut warm_sum, mut warm_n, mut hi, mut lo) = (0.0f64, 0.0f64, 0u64, 0u64, 0u64);
    for px in img.data.chunks_exact(3) {
        if !(px[0].is_finite() && px[1].is_finite() && px[2].is_finite()) {
            return Err(AnalyzeError::NonFinite);
        }
        let mx = px[0].max(px[1]).max(px[2]);
        if mx >= CLIP_HI {
            hi += 1;
        }
        if mx <= CLIP_LO {
            lo += 1;
        }
        let c = |v: f32| srgb_decode((v as f64).clamp(0.0, 1.0));
        let (l, a, b) = oklab_srgb_linear(c(px[0]), c(px[1]), c(px[2]));
        let bin = ((l.clamp(0.0, 1.0) * OUT_BINS as f64) as usize).min(OUT_BINS - 1);
        hist[bin] += 1;
        let ch = (a * a + b * b).sqrt();
        chroma_sum += ch;
        if ch < WARMTH_MAX_CHROMA && (WARMTH_L_MIN..=WARMTH_L_MAX).contains(&l) {
            warm_sum += b;
            warm_n += 1;
        }
    }
    let p = |q: f64| hist_quantile(&hist, n, q);
    Ok(OutputMetrics {
        l_median: p(0.5),
        l_spread: p(0.95) - p(0.05),
        chroma_mean: chroma_sum / n as f64,
        warmth: (warm_n > 0 && warm_n as f64 >= WARMTH_MIN_FRACTION * n as f64).then(|| warm_sum / warm_n as f64),
        clip_hi: hi as f64 / n as f64,
        clip_lo: lo as f64 / n as f64,
    })
}

/// Độ lệch chuẩn nhiễu của luma tuyến tính (Rec.2020) sau khi nhân 2^ev (Immerkær 1996), trên lưới lấy mẫu cách k điểm
/// (k = ceil(cạnh dài / 1024), không trung bình để giữ nhiễu từng điểm), bỏ 10% điểm có |Laplace| lớn nhất.
/// Biến thể của trợ lý: mẫu số là 6 × số điểm GIỮ LẠI (không phải 6 × toàn bộ điểm). Lưu ý: bỏ 10% lớn nhất làm ước lượng
/// thấp khoảng 18% so với σ thật trên nhiễu Gauss thuần (tính lý thuyết, 0,824σ); xem báo cáo.
pub fn noise_sigma(img: &ImageBuf, ev: f64) -> Result<f64, AnalyzeError> {
    let (w, h) = (img.width as usize, img.height as usize);
    if w == 0 || h == 0 {
        return Err(AnalyzeError::EmptyImage);
    }
    let k = ((w.max(h) as f64 / NOISE_LONG_EDGE as f64).ceil() as usize).max(1);
    let (sw, sh) = (w.div_ceil(k), h.div_ceil(k));
    let gain = 2f64.powf(ev);
    let mut y = vec![0.0f64; sw * sh];
    for j in 0..sh {
        for i in 0..sw {
            let o = ((j * k) * w + i * k) * 3;
            let px = &img.data[o..o + 3];
            if !(px[0].is_finite() && px[1].is_finite() && px[2].is_finite()) {
                return Err(AnalyzeError::NonFinite);
            }
            let v = LUMA2020[0] * px[0] as f64 + LUMA2020[1] * px[1] as f64 + LUMA2020[2] * px[2] as f64;
            y[j * sw + i] = (v * gain).clamp(0.0, 1.0);
        }
    }
    // Kiểm NaN trước khi thoát sớm: ảnh nhỏ hơn 3 điểm vẫn phải báo lỗi NaN.
    if sw < 3 || sh < 3 {
        return Ok(0.0);
    }
    let mut r: Vec<f64> = Vec::with_capacity((sw - 2) * (sh - 2));
    for j in 1..sh - 1 {
        for i in 1..sw - 1 {
            let g = |di: isize, dj: isize| y[(j as isize + dj) as usize * sw + (i as isize + di) as usize];
            let v = g(-1, -1) - 2.0 * g(0, -1) + g(1, -1) - 2.0 * g(-1, 0) + 4.0 * g(0, 0) - 2.0 * g(1, 0) + g(-1, 1) - 2.0 * g(0, 1) + g(1, 1);
            r.push(v.abs());
        }
    }
    r.sort_by(|a, b| a.partial_cmp(b).expect("hữu hạn"));
    let keep = ((r.len() as f64) * (1.0 - NOISE_DROP_TOP)).floor() as usize;
    if keep == 0 {
        return Ok(0.0);
    }
    let sum: f64 = r[..keep].iter().sum();
    Ok((std::f64::consts::PI / 2.0).sqrt() * sum / (6.0 * keep as f64))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(w: u32, h: u32, v: f32) -> ImageBuf {
        ImageBuf::new(w, h, vec![v; (w * h * 3) as usize]).unwrap()
    }

    /// Nhiễu Gauss XÁM (cùng giá trị cho ba kênh, nên σ luma bằng sigma), LCG + Box–Muller, tất định.
    fn gauss_gray(w: u32, h: u32, base: f64, sigma: f64) -> ImageBuf {
        let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((s >> 11) as f64 + 0.5) / (1u64 << 53) as f64
        };
        let mut data = Vec::with_capacity((w * h * 3) as usize);
        for _ in 0..(w * h) {
            let (u1, u2) = (next(), next());
            let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
            let v = (base + sigma * z).clamp(0.0, 1.0) as f32;
            data.extend_from_slice(&[v, v, v]);
        }
        ImageBuf::new(w, h, data).unwrap()
    }

    #[test]
    fn neutral_gray_has_no_chroma_no_clip_and_exact_median() {
        let m = output_metrics(&flat(32, 32, 0.5)).unwrap();
        let (l, a, b) = oklab_srgb_linear(srgb_decode(0.5), srgb_decode(0.5), srgb_decode(0.5));
        assert!((m.l_median - l).abs() <= 2.0 / OUT_BINS as f64, "l_median {} khác {}", m.l_median, l);
        assert!(m.l_spread < 2.0 / OUT_BINS as f64);
        assert!(m.chroma_mean < 1e-3 && a.abs() < 1e-3 && b.abs() < 1e-3);
        assert!(m.warmth.is_some_and(|w| w.abs() < 1e-3));
        assert_eq!((m.clip_hi, m.clip_lo), (0.0, 0.0));
    }

    #[test]
    fn half_black_half_white_clips_both_ends_and_has_no_warmth() {
        let mut data = vec![0.0f32; 16 * 16 * 3];
        data[..(16 * 8 * 3)].fill(1.0);
        let m = output_metrics(&ImageBuf::new(16, 16, data).unwrap()).unwrap();
        assert_eq!(m.clip_hi, 0.5);
        assert_eq!(m.clip_lo, 0.5);
        assert!(m.l_spread > 0.99);
        assert_eq!(m.warmth, None);
    }

    #[test]
    fn saturated_orange_has_visible_chroma() {
        let data: Vec<f32> = (0..64).flat_map(|_| [1.0f32, 0.5, 0.0]).collect();
        let m = output_metrics(&ImageBuf::new(8, 8, data).unwrap()).unwrap();
        assert!(m.chroma_mean > 0.1, "chroma_mean {}", m.chroma_mean);
    }

    #[test]
    fn flat_image_has_zero_noise() {
        assert_eq!(noise_sigma(&flat(64, 64, 0.3), 0.0).unwrap(), 0.0);
    }

    #[test]
    fn noise_estimate_tracks_sigma_and_scales_with_exposure() {
        let img = gauss_gray(256, 256, 0.18, 0.01);
        // ponytail: ước lượng này thấp khoảng 18% do bỏ 10% |Laplace| lớn nhất (lý thuyết 0,824σ); dung sai ±25% chấp nhận.
        let s0 = noise_sigma(&img, 0.0).unwrap();
        println!("noise_sigma ev 0: {s0:.6} (σ thật 0,01, tỷ lệ {:.3})", s0 / 0.01);
        assert!((0.0075..=0.0125).contains(&s0), "noise_sigma {s0}");
        let s1 = noise_sigma(&img, 1.0).unwrap();
        assert!((s1 / s0 - 2.0).abs() <= 0.2, "tỷ lệ ev+1 {}", s1 / s0);
    }

    #[test]
    fn nan_and_empty_are_rejected() {
        let bad = ImageBuf::new(2, 2, vec![f32::NAN; 12]).unwrap();
        assert!(matches!(output_metrics(&bad), Err(AnalyzeError::NonFinite)));
        assert!(matches!(noise_sigma(&bad, 0.0), Err(AnalyzeError::NonFinite)));
        let empty = ImageBuf { width: 0, height: 0, data: vec![] };
        assert!(matches!(output_metrics(&empty), Err(AnalyzeError::EmptyImage)));
        assert!(matches!(noise_sigma(&empty, 0.0), Err(AnalyzeError::EmptyImage)));
    }
}
