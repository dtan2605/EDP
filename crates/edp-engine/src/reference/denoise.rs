//! Khử nhiễu non-local means trên (L, a, b) của Oklab (bản tham chiếu f64, spec GĐ1b3b mục 3.3). Công thức là ĐỀ XUẤT của trợ lý
//! (không phải hành vi của phần mềm khác); tham số ở `params`. Viết thẳng từ định nghĩa, không chia sẻ mã với shader.
//!
//! Với mỗi pixel p và mỗi độ lệch o trong cửa sổ tìm [-R_s, R_s]^2: khoảng cách mảnh lấy trung bình trên (2R_p+1)^2 điểm
//! u: `dL2 = mean (L(p+u) - L(p+o+u))^2`, `dC2 = mean (a(p+u) - a(p+o+u))^2 + (b(p+u) - b(p+o+u))^2`. Toạ độ nào ra ngoài ảnh
//! thì kẹp về pixel biên (từng toạ độ một). Giá trị ứng viên là pixel tại p + o (kẹp). Luma: trọng số `exp(-dL2 / h_L^2)`;
//! chroma: trọng số `exp(-(dL2 + dC2) / h_C^2)`. Kết quả mỗi kênh là trung bình có trọng số; điểm giữa (o = 0) có trọng số 1.
use super::color::Vec3;
use crate::params::*;

/// `luma` và `chroma` là slider/100 (0 = không khử kênh đó, giữ nguyên từng bit).
pub fn denoise_lab(lab: &[Vec3], w: usize, h: usize, luma: f64, chroma: f64) -> Vec<Vec3> {
    assert_eq!(lab.len(), w * h);
    let (rs, rp) = (DN_SEARCH_R as i64, DN_PATCH_R as i64);
    let (hl, hc) = (luma * DN_H_LUMA_MAX, chroma * DN_H_CHROMA_MAX);
    let n = ((2 * rp + 1) * (2 * rp + 1)) as f64;
    let at = |x: i64, y: i64| lab[y.clamp(0, h as i64 - 1) as usize * w + x.clamp(0, w as i64 - 1) as usize];
    let mut out = lab.to_vec();
    if luma <= 0.0 && chroma <= 0.0 {
        return out;
    }
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            let (mut swl, mut sl, mut swc, mut sa, mut sb) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for oy in -rs..=rs {
                for ox in -rs..=rs {
                    let (mut dl, mut dc) = (0.0, 0.0);
                    for uy in -rp..=rp {
                        for ux in -rp..=rp {
                            let (p, q) = (at(x + ux, y + uy), at(x + ox + ux, y + oy + uy));
                            dl += (p[0] - q[0]) * (p[0] - q[0]);
                            dc += (p[1] - q[1]) * (p[1] - q[1]) + (p[2] - q[2]) * (p[2] - q[2]);
                        }
                    }
                    let (dl, dc) = (dl / n, dc / n);
                    let c = at(x + ox, y + oy);
                    if luma > 0.0 {
                        let wt = (-dl / (hl * hl)).exp();
                        swl += wt;
                        sl += wt * c[0];
                    }
                    if chroma > 0.0 {
                        let wt = (-(dl + dc) / (hc * hc)).exp();
                        swc += wt;
                        sa += wt * c[1];
                        sb += wt * c[2];
                    }
                }
            }
            let o = &mut out[y as usize * w + x as usize];
            if luma > 0.0 {
                o[0] = sl / swl;
            }
            if chroma > 0.0 {
                o[1] = sa / swc;
                o[2] = sb / swc;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Lcg;

    /// Ảnh Oklab w x h: L, a, b nền cộng nhiễu đều ±amp (hạt giống cố định); `base(x, y)` cho giá trị nền.
    fn noisy(w: usize, h: usize, amp: [f64; 3], seed: u64, base: impl Fn(usize, usize) -> Vec3) -> (Vec<Vec3>, Vec<Vec3>) {
        let mut g = Lcg(seed);
        let (mut clean, mut img) = (Vec::new(), Vec::new());
        for y in 0..h {
            for x in 0..w {
                let b = base(x, y);
                clean.push(b);
                img.push([b[0] + amp[0] * (2.0 * g.next_f32() as f64 - 1.0), b[1] + amp[1] * (2.0 * g.next_f32() as f64 - 1.0), b[2] + amp[2] * (2.0 * g.next_f32() as f64 - 1.0)]);
            }
        }
        (clean, img)
    }

    fn rms(a: &[Vec3], b: &[Vec3], ch: usize) -> f64 {
        (a.iter().zip(b).map(|(p, q)| (p[ch] - q[ch]) * (p[ch] - q[ch])).sum::<f64>() / a.len() as f64).sqrt()
    }

    #[test]
    fn flat_image_is_unchanged() {
        let flat = vec![[0.5, 0.05, -0.03]; 12 * 9];
        let o = denoise_lab(&flat, 12, 9, 1.0, 1.0);
        for (p, q) in flat.iter().zip(&o) {
            for c in 0..3 {
                assert!((p[c] - q[c]).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn zero_sliders_return_the_input_bit_for_bit_and_each_channel_is_independent() {
        let (_, img) = noisy(20, 16, [0.02, 0.02, 0.02], 5, |_, _| [0.5, 0.02, 0.01]);
        assert_eq!(denoise_lab(&img, 20, 16, 0.0, 0.0), img);
        let l_only = denoise_lab(&img, 20, 16, 1.0, 0.0);
        let c_only = denoise_lab(&img, 20, 16, 0.0, 1.0);
        for i in 0..img.len() {
            assert_eq!((l_only[i][1], l_only[i][2]), (img[i][1], img[i][2]), "luma-only đổi a, b ở {i}");
            assert_eq!(c_only[i][0], img[i][0], "chroma-only đổi L ở {i}");
        }
    }

    #[test]
    fn luma_slider_reduces_flat_region_noise_and_is_monotonic() {
        let (clean, img) = noisy(48, 48, [0.02, 0.0, 0.0], 9, |_, _| [0.5, 0.0, 0.0]);
        let before = rms(&img, &clean, 0);
        let errs: Vec<f64> = [0.25, 0.5, 1.0].iter().map(|k| rms(&denoise_lab(&img, 48, 48, *k, 0.0), &clean, 0)).collect();
        println!("RMS sai L so với ảnh sạch: trước {before:.5}, luma 0,25 / 0,5 / 1,0 -> {:.5} / {:.5} / {:.5}", errs[0], errs[1], errs[2]);
        assert!(errs[2] < 0.5 * before, "{} vs {}", errs[2], before);
        assert!(errs[0] >= errs[1] && errs[1] >= errs[2], "{errs:?}");
        assert!(errs[0] < before);
    }

    #[test]
    fn luma_denoise_keeps_a_step_edge() {
        let (clean, img) = noisy(48, 32, [0.02, 0.0, 0.0], 3, |x, _| if x < 24 { [0.3, 0.0, 0.0] } else { [0.6, 0.0, 0.0] });
        let o = denoise_lab(&img, 48, 32, 1.0, 0.0);
        let (before, after) = (rms(&img, &clean, 0), rms(&o, &clean, 0));
        // bậc nhìn từ hai cột sát cạnh, trung bình theo hàng
        let jump: f64 = (0..32).map(|y| o[y * 48 + 24][0] - o[y * 48 + 23][0]).sum::<f64>() / 32.0;
        println!("cạnh bậc: RMS trước {before:.5}, sau {after:.5}; bậc sát cạnh sau khử nhiễu {jump:.4} (gốc 0,3)");
        assert!(after < before);
        assert!(jump > 0.27, "{jump}");
    }

    #[test]
    fn chroma_slider_reduces_ab_noise_and_keeps_l() {
        let (clean, img) = noisy(48, 48, [0.0, 0.03, 0.03], 21, |_, _| [0.5, 0.02, 0.01]);
        let o = denoise_lab(&img, 48, 48, 0.0, 1.0);
        let (ba, bb) = (rms(&img, &clean, 1), rms(&img, &clean, 2));
        let (aa, ab) = (rms(&o, &clean, 1), rms(&o, &clean, 2));
        println!("RMS a: {ba:.5} -> {aa:.5}; RMS b: {bb:.5} -> {ab:.5}");
        assert!(aa < 0.5 * ba && ab < 0.5 * bb);
        for i in 0..img.len() {
            assert_eq!(o[i][0], img[i][0]);
        }
    }

    #[test]
    fn moderate_chroma_does_not_blend_across_an_equal_luminance_color_edge() {
        // trái a = +0,08, phải a = -0,08, cùng L; nhiễu nhỏ
        let (_, img) = noisy(48, 32, [0.005, 0.01, 0.01], 33, |x, _| if x < 24 { [0.5, 0.08, 0.0] } else { [0.5, -0.08, 0.0] });
        let edge = |k: f64| {
            let o = denoise_lab(&img, 48, 32, 0.0, k);
            ((0..32).map(|y| o[y * 48 + 23][1]).sum::<f64>() / 32.0, (0..32).map(|y| o[y * 48 + 24][1]).sum::<f64>() / 32.0)
        };
        let (l50, r50) = edge(0.5);
        let (l100, r100) = edge(1.0);
        println!("a sát cạnh màu (gốc +0,08 và -0,08): chroma 0,5 -> {l50:.4} / {r50:.4}; chroma 1,0 -> {l100:.4} / {r100:.4}");
        assert!(l50 > 0.07 && r50 < -0.07, "{l50} {r50}");
        // ở chroma 1,0 cạnh màu cực mạnh vẫn còn rõ, dù bị trộn một phần (ghi nhận, không phải mục tiêu)
        assert!(l100 > 0.02 && r100 < -0.02, "{l100} {r100}");
    }
}
