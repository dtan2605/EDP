//! Các phép có hàng xóm (bản tham chiếu f64): làm mờ Gaussian, clarity, sharpen (spec GĐ1b3a mục 3.3 đến 3.5).
//! Mọi công thức là ĐỀ XUẤT của trợ lý (không phải hành vi của phần mềm khác); tham số ở `params`.
//! Cả hai phép chỉ biến đổi kênh L của Oklab (a và b giữ nguyên); phần chuyển đổi Oklab nằm ở `reference/mod.rs`.
use super::tone::smoothstep;
use crate::params::*;

/// Bán kính nhân Gaussian: ceil(3σ), tối thiểu 1.
pub fn blur_radius(sigma: f64) -> usize {
    ((3.0 * sigma).ceil() as usize).max(1)
}

/// σ của clarity: tỉ lệ theo cạnh dài của ảnh đang render (không phải của tile).
pub fn clarity_sigma(long_edge: f64) -> f64 {
    CLARITY_SIGMA_FRAC * long_edge
}

/// σ của sharpen: bán kính (px của ảnh đầu ra) nhân hệ số `scale` của lần render.
pub fn sharpen_sigma(radius_px: f64, scale: f64) -> f64 {
    radius_px * scale
}

/// Trọng số i = exp(-i² / (2σ²)) cho i từ -R đến R (chưa chuẩn hóa).
pub fn kernel_weights(sigma: f64) -> Vec<f64> {
    let r = blur_radius(sigma) as i64;
    (-r..=r).map(|i| (-((i * i) as f64) / (2.0 * sigma * sigma)).exp()).collect()
}

fn blur_axis(src: &[f64], w: usize, h: usize, weights: &[f64], horizontal: bool) -> Vec<f64> {
    let r = (weights.len() / 2) as i64;
    let wsum: f64 = weights.iter().sum();
    let mut out = vec![0.0; src.len()];
    for y in 0..h {
        for x in 0..w {
            let mut s = 0.0;
            for (k, wt) in weights.iter().enumerate() {
                let i = k as i64 - r;
                let (sx, sy) = if horizontal { ((x as i64 + i).clamp(0, w as i64 - 1) as usize, y) } else { (x, (y as i64 + i).clamp(0, h as i64 - 1) as usize) };
                s += wt * src[sy * w + sx];
            }
            out[y * w + x] = s / wsum;
        }
    }
    out
}

/// Gaussian tách trục (ngang rồi dọc), kẹp về pixel biên, chuẩn hóa chia tổng trọng số.
pub fn gaussian_blur(plane: &[f64], w: usize, h: usize, sigma: f64) -> Vec<f64> {
    assert_eq!(plane.len(), w * h);
    let weights = kernel_weights(sigma);
    let tmp = blur_axis(plane, w, h, &weights, true);
    blur_axis(&tmp, w, h, &weights, false)
}

/// Trọng số vùng tông giữa của clarity: 1 ở L = 0,5; 0 ở L = 0 và L = 1.
pub fn clarity_weight(l: f64) -> f64 {
    (4.0 * l * (1.0 - l)).clamp(0.0, 1.0)
}

/// L sau clarity: `l` là L hiện tại, `b` là L đã làm mờ, `c` = slider/100.
pub fn apply_clarity(l: f64, b: f64, c: f64) -> f64 {
    let d = (l - b).clamp(-CLARITY_DETAIL_LIMIT, CLARITY_DETAIL_LIMIT);
    l + c * CLARITY_GAIN * clarity_weight(l) * d
}

/// Mặt nạ cạnh của sharpen: `masking_frac` = masking/100. Bằng 1 ở mọi nơi khi masking bằng 0.
pub fn sharpen_mask(abs_d: f64, masking_frac: f64) -> f64 {
    if masking_frac <= 0.0 {
        return 1.0;
    }
    let lo = SHARPEN_MASK_THRESHOLD_MAX * masking_frac;
    smoothstep(lo, lo + SHARPEN_MASK_WIDTH, abs_d)
}

/// L sau sharpen: `amount` = slider/100 (0 đến 1,5).
pub fn apply_sharpen(l: f64, b: f64, amount: f64, masking_frac: f64) -> f64 {
    let d = l - b;
    l + amount * d * sharpen_mask(d.abs(), masking_frac)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn radius_and_sigma_definitions() {
        assert_eq!(blur_radius(0.1), 1);
        assert_eq!(blur_radius(1.0), 3);
        assert_eq!(blur_radius(1.01), 4);
        assert_eq!(blur_radius(30.0), 90);
        assert!(close(clarity_sigma(6000.0), 30.0, 1e-12));
        assert!(close(sharpen_sigma(2.0, 0.25), 0.5, 1e-12));
        let k = kernel_weights(2.0);
        assert_eq!(k.len(), 2 * blur_radius(2.0) + 1);
        assert!(close(k[k.len() / 2], 1.0, 1e-15) && close(k[0], k[k.len() - 1], 1e-15));
    }

    #[test]
    fn blur_keeps_a_constant_plane_and_a_linear_ramp_in_the_interior() {
        let (w, h) = (40, 30);
        let flat = vec![0.37; w * h];
        for v in gaussian_blur(&flat, w, h, 2.5) {
            assert!(close(v, 0.37, 1e-12));
        }
        let ramp: Vec<f64> = (0..w * h).map(|i| (i % w) as f64 / 100.0).collect();
        let out = gaussian_blur(&ramp, w, h, 1.5);
        let r = blur_radius(1.5);
        for y in 0..h {
            for x in r..w - r {
                assert!(close(out[y * w + x], ramp[y * w + x], 1e-9), "x={x}");
            }
        }
    }

    #[test]
    fn blur_of_an_impulse_is_symmetric_and_sums_to_one_with_edge_clamping() {
        let (w, h) = (21, 21);
        let mut p = vec![0.0; w * h];
        p[10 * w + 10] = 1.0;
        let out = gaussian_blur(&p, w, h, 1.2);
        let total: f64 = out.iter().sum();
        assert!(close(total, 1.0, 1e-9), "{total}");
        assert!(close(out[10 * w + 8], out[10 * w + 12], 1e-12) && close(out[8 * w + 10], out[12 * w + 10], 1e-12));
        // kẹp biên: xung ở góc không bị mất năng lượng (cộng dồn về góc)
        let mut q = vec![0.0; w * h];
        q[0] = 1.0;
        let oq = gaussian_blur(&q, w, h, 1.2);
        assert!(oq[0] > out[10 * w + 10], "góc phải giữ nhiều hơn vì kẹp biên");
    }

    #[test]
    fn clarity_weight_and_formula_properties() {
        assert!(close(clarity_weight(0.0), 0.0, 1e-15) && close(clarity_weight(1.0), 0.0, 1e-15) && close(clarity_weight(0.5), 1.0, 1e-15));
        assert_eq!(clarity_weight(-0.5), 0.0);
        assert_eq!(clarity_weight(1.5), 0.0);
        // c = 0 không đổi; slider dương tăng chi tiết, âm giảm
        assert_eq!(apply_clarity(0.5, 0.4, 0.0), 0.5);
        assert!(apply_clarity(0.5, 0.4, 1.0) > 0.5 && apply_clarity(0.5, 0.4, -1.0) < 0.5);
        // không có chi tiết (L bằng bản mờ) thì không đổi
        assert_eq!(apply_clarity(0.5, 0.5, 1.0), 0.5);
        // chi tiết bị giới hạn: d rất lớn cho cùng mức tăng như d bằng giới hạn
        let big = apply_clarity(0.5, 0.5 - 2.0, 1.0) - 0.5;
        let lim = apply_clarity(0.5, 0.5 - CLARITY_DETAIL_LIMIT, 1.0) - 0.5;
        assert!(close(big, lim, 1e-15));
        // ở L = 0 và L = 1 không tác động
        assert_eq!(apply_clarity(0.0, 0.1, 1.0), 0.0);
        assert_eq!(apply_clarity(1.0, 0.9, 1.0), 1.0);
    }

    #[test]
    fn sharpen_overshoots_a_step_edge_and_leaves_flat_areas_alone() {
        let (w, h) = (64, 1);
        let step: Vec<f64> = (0..w).map(|x| if x < 32 { 0.2 } else { 0.8 }).collect();
        let b = gaussian_blur(&step, w, h, 1.5);
        let out: Vec<f64> = (0..w).map(|x| apply_sharpen(step[x], b[x], 1.0, 0.0)).collect();
        assert!(out[31] < 0.2 && out[32] > 0.8, "phải vượt biên: {} {}", out[31], out[32]);
        assert!(close(out[5], 0.2, 1e-12) && close(out[60], 0.8, 1e-12), "vùng phẳng không đổi");
        for x in 0..w {
            assert_eq!(apply_sharpen(step[x], b[x], 0.0, 0.0), step[x], "amount 0 không đổi");
        }
    }

    #[test]
    fn sharpen_masking_blocks_small_detail_and_keeps_strong_edges() {
        assert_eq!(sharpen_mask(0.001, 0.0), 1.0);
        assert_eq!(sharpen_mask(0.001, 1.0), 0.0);
        assert!(close(sharpen_mask(0.03 + 0.02, 1.0), 1.0, 1e-12));
        assert_eq!(sharpen_mask(0.3, 1.0), 1.0);
        // masking tăng thì ngưỡng tăng, mặt nạ giảm ở cùng chi tiết
        let d = 0.02;
        assert!(sharpen_mask(d, 0.2) > sharpen_mask(d, 0.6));
        // nhiễu nhỏ không được làm nét khi masking cao
        assert_eq!(apply_sharpen(0.5, 0.5 - 0.01, 1.5, 1.0), 0.5);
        // cạnh mạnh được làm nét
        assert!(apply_sharpen(0.5, 0.5 - 0.2, 1.0, 1.0) > 0.5);
    }
}
