//! Gamut mapping cho đích sRGB: đưa màu ngoài gam sRGB về trong gam, giữ hue (spec GĐ1b2 mục 3.8).
//!
//! Thuật toán: Björn Ottosson, "sRGB gamut clipping", https://bottosson.github.io/posts/gamutclipping/
//! (đăng 25 tháng 1 năm 2021), phương pháp "adaptive L0, độc lập hue" với alpha = 0.05 (giá trị tác giả khuyến nghị).
//! Mã nguồn trên trang đó theo giấy phép MIT:
//!
//!   Copyright (c) 2021 Björn Ottosson
//!   Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
//!   documentation files (the "Software"), to deal in the Software without restriction, including without limitation
//!   the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and
//!   to permit persons to whom the Software is furnished to do so, subject to the following conditions:
//!   The above copyright notice and this permission notice shall be included in all copies or substantial portions of
//!   the Software.
//!   THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO
//!   THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//!   AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
//!   TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//!
//! Các hằng số dưới đây được chép từ trang đó qua công cụ đọc web (không tải trực tiếp); độ đúng được kiểm bằng test
//! (nghịch đảo ma trận, độ bão hòa tối đa tìm bằng chia đôi, so với tham chiếu chia đôi).
//!
//! Hai bản cài đặt trong tệp này:
//! - `clip_bisect`: THAM CHIẾU của dự án. Tìm giao điểm với biên gam bằng quét và chia đôi, không dùng đa thức, bước
//!   Halley hay công thức cusp. Chỉ công thức `L0` dùng chung với tác giả.
//! - `clip_halley`: bản chép đúng thuật toán của tác giả (f64), chỉ dùng để kiểm và để chẩn đoán. Từ GĐ1b3b shader KHÔNG còn dùng bước
//!   Halley cho giao điểm mà quét rồi chia đôi như `clip_bisect` (xem `GAMUT_SCAN_STEPS`).
use super::color::*;
use edp_core::OutputSpace;

/// alpha của adaptive L0 (tác giả: "a good default choice would be adaptive L0 with alpha = 0.05").
pub const GAMUT_ALPHA: f64 = 0.05;
/// Một pixel có mọi kênh sRGB tuyến tính trong [-GAMUT_EPS_IN, 1 + GAMUT_EPS_IN] được coi là trong gam và giữ nguyên
/// (tránh kích hoạt nhánh vì nhiễu làm tròn float; đầu ra vẫn được cắt về [0,1] ở bước cuối).
pub const GAMUT_EPS_IN: f64 = 1e-6;
/// Số bước Halley cho độ bão hòa tối đa của cusp. Tác giả dùng 1 và viết "otherwise do two/three steps"; ở đây dùng 2
/// vì đã đo: 1 bước cho sai khác đầu ra tới 6.2e-3 so với tham chiếu chia đôi, 2 bước còn 2.5e-5 (test `halley_agrees_...`).
pub const CUSP_STEPS: usize = 2;
/// Giao điểm của shader (GĐ1b3b): quét `GAMUT_SCAN_STEPS` bước đều trên đường chiếu để tìm t đầu tiên ra ngoài gam, rồi chia đôi
/// `GAMUT_BISECT_STEPS` lần trong đoạn đó (cùng định nghĩa "giao điểm đầu tiên" với `clip_bisect`, tham chiếu của dự án, chỉ khác bước quét
/// 256 thay vì 512). Thay bước Halley đơn của tác giả, vốn cho t > 1 (sai) ở dải hue 263,5 đến 266,5 độ gần cusp xanh dương: xem
/// docs/gd1/GD1b3b-results.md.
pub const GAMUT_SCAN_STEPS: usize = 256;
pub const GAMUT_BISECT_STEPS: usize = 20;
/// Chroma tối thiểu khi chuẩn hóa hướng (a, b) (tác giả dùng 0.00001).
pub const GAMUT_C_EPS: f64 = 1e-5;

/// Ma trận linear sRGB -> LMS của tác giả (trước căn bậc ba).
pub const LMS_FROM_SRGB_O: Mat3 = [
    [0.4122214708, 0.5363325363, 0.0514459929],
    [0.2119034982, 0.6806995451, 0.1073969566],
    [0.0883024619, 0.2817188376, 0.6299787005],
];
/// Ma trận LMS' (sau căn bậc ba) <- Lab của tác giả: l' = L + 0.3963377774 a + 0.2158037573 b, ...
pub const LMSP_FROM_LAB_O: Mat3 = [
    [1.0, 0.3963377774, 0.2158037573],
    [1.0, -0.1055613458, -0.0638541728],
    [1.0, -0.0894841775, -1.2914855480],
];
/// Ma trận LMS -> linear sRGB của tác giả.
pub const SRGB_FROM_LMS_O: Mat3 = [
    [4.0767416621, -3.3077115913, 0.2309699292],
    [-1.2684380046, 2.6097574011, -0.3413193965],
    [-0.0041960863, -0.7034186147, 1.7076147010],
];

/// linear sRGB -> Oklab theo ma trận của tác giả (dùng cùng hằng số với các hệ số giao điểm).
pub fn srgb_to_oklab_o(rgb: Vec3) -> Vec3 {
    let lms = mat_vec(&LMS_FROM_SRGB_O, &rgb);
    mat_vec(&OKLAB_M2, &[lms[0].cbrt(), lms[1].cbrt(), lms[2].cbrt()])
}

/// Oklab -> linear sRGB theo ma trận của tác giả.
pub fn oklab_o_to_srgb(lab: Vec3) -> Vec3 {
    let lp = mat_vec(&LMSP_FROM_LAB_O, &lab);
    mat_vec(&SRGB_FROM_LMS_O, &[lp[0] * lp[0] * lp[0], lp[1] * lp[1] * lp[1], lp[2] * lp[2] * lp[2]])
}

pub fn in_gamut(rgb: &Vec3) -> bool {
    rgb.iter().all(|v| *v >= -GAMUT_EPS_IN && *v <= 1.0 + GAMUT_EPS_IN)
}

fn sgn(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// (L, C dùng cho đường chiếu, a, b hướng ĐƠN VỊ). SỬA SO VỚI MÃ CỦA TÁC GIẢ: mã gốc chia (a, b) cho max(eps, C),
/// nên với màu gần xám (C < eps, ví dụ trắng cháy sáng) (a, b) không còn là vector đơn vị và các hệ số giao điểm cho
/// kết quả vô nghĩa (đã đo: t = 1e30, đầu ra cỡ 1e89 với rgb = (-0.2, -0.2, -0.2)). Ở đây hướng luôn là vector đơn vị
/// (hướng (1, 0) nếu chroma bằng 0); C dùng cho đường chiếu vẫn là max(C, GAMUT_C_EPS) như tác giả.
pub fn polar(rgb: Vec3) -> (f64, f64, f64, f64) {
    let lab = srgb_to_oklab_o(rgb);
    let c_raw = (lab[1] * lab[1] + lab[2] * lab[2]).sqrt();
    let (a_, b_) = if c_raw > 1e-30 { (lab[1] / c_raw, lab[2] / c_raw) } else { (1.0, 0.0) };
    (lab[0], c_raw.max(GAMUT_C_EPS), a_, b_)
}

/// L0 của phương pháp adaptive L0 độc lập hue (công thức của tác giả).
pub fn adaptive_l0(l1: f64, c1: f64, alpha: f64) -> f64 {
    let ld = l1 - 0.5;
    let e1 = 0.5 + ld.abs() + alpha * c1;
    0.5 * (1.0 + sgn(ld) * (e1 - (e1 * e1 - 2.0 * ld.abs()).sqrt()))
}

/// THAM CHIẾU: đưa `rgb` (linear sRGB) về trong gam bằng quét rồi chia đôi trên đường chiếu
/// L = L0 (1 - t) + t L1, C = t C1, giữ nguyên hướng (a, b). Pixel trong gam trả về nguyên giá trị.
pub fn clip_bisect(rgb: Vec3, alpha: f64) -> Vec3 {
    if in_gamut(&rgb) {
        return rgb;
    }
    let (l1, c1, a_, b_) = polar(rgb);
    let l0 = adaptive_l0(l1, c1, alpha);
    let at = |t: f64| oklab_o_to_srgb([l0 * (1.0 - t) + t * l1, t * c1 * a_, t * c1 * b_]);
    let inside = |v: &Vec3| v.iter().all(|x| *x >= 0.0 && *x <= 1.0);
    // quét tìm t đầu tiên (từ phía trục xám) mà điểm ra ngoài gam, rồi chia đôi trong đoạn đó
    let n = 512;
    let (mut lo, mut hi) = (0.0, 1.0);
    for i in 1..=n {
        let t = i as f64 / n as f64;
        if !inside(&at(t)) {
            hi = t;
            lo = (i - 1) as f64 / n as f64;
            break;
        }
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if inside(&at(mid)) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(lo)
}

/// Độ bão hòa tối đa S = C/L của một hue (a, b CHUẨN HÓA ĐƠN VỊ) còn nằm trong sRGB: đa thức rồi `steps` bước Halley.
/// Tác giả dùng 1 bước ("should be sufficient for most applications, otherwise do two/three steps").
pub fn max_saturation_halley(a: f64, b: f64, steps: usize) -> f64 {
    let (k, w): ([f64; 5], [f64; 3]) = if -1.88170328 * a - 0.80936493 * b > 1.0 {
        ([1.19086277, 1.76576728, 0.59662641, 0.75515197, 0.56771245], [4.0767416621, -3.3077115913, 0.2309699292])
    } else if 1.81444104 * a - 1.19445276 * b > 1.0 {
        ([0.73956515, -0.45954404, 0.08285427, 0.12541070, 0.14503204], [-1.2684380046, 2.6097574011, -0.3413193965])
    } else {
        ([1.35733652, -0.00915799, -1.15130210, -0.50559606, 0.00692167], [-0.0041960863, -0.7034186147, 1.7076147010])
    };
    let mut s = k[0] + k[1] * a + k[2] * b + k[3] * a * a + k[4] * a * b;
    let k_l = 0.3963377774 * a + 0.2158037573 * b;
    let k_m = -0.1055613458 * a - 0.0638541728 * b;
    let k_s = -0.0894841775 * a - 1.2914855480 * b;
    for _ in 0..steps {
        let (l_, m_, s_) = (1.0 + s * k_l, 1.0 + s * k_m, 1.0 + s * k_s);
        let (l, m, ss) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
        let (l_ds, m_ds, s_ds) = (3.0 * k_l * l_ * l_, 3.0 * k_m * m_ * m_, 3.0 * k_s * s_ * s_);
        let (l_ds2, m_ds2, s_ds2) = (6.0 * k_l * k_l * l_, 6.0 * k_m * k_m * m_, 6.0 * k_s * k_s * s_);
        let f = w[0] * l + w[1] * m + w[2] * ss;
        let f1 = w[0] * l_ds + w[1] * m_ds + w[2] * s_ds;
        let f2 = w[0] * l_ds2 + w[1] * m_ds2 + w[2] * s_ds2;
        s -= f * f1 / (f1 * f1 - 0.5 * f * f2);
    }
    s
}

/// (L_cusp, C_cusp) của một hue (a, b chuẩn hóa).
pub fn find_cusp(a: f64, b: f64) -> (f64, f64) {
    let s_cusp = max_saturation_halley(a, b, CUSP_STEPS);
    let rgb = oklab_o_to_srgb([1.0, s_cusp * a, s_cusp * b]);
    let l_cusp = (1.0 / rgb[0].max(rgb[1]).max(rgb[2])).cbrt();
    (l_cusp, l_cusp * s_cusp)
}

/// Giao điểm của đường L = L0 (1 - t) + t L1, C = t C1 với biên gam sRGB (tác giả).
pub fn find_gamut_intersection(a: f64, b: f64, l1: f64, c1: f64, l0: f64) -> f64 {
    let (cusp_l, cusp_c) = find_cusp(a, b);
    if (l1 - l0) * cusp_c - (cusp_l - l0) * c1 <= 0.0 {
        return cusp_c * l0 / (c1 * cusp_l + cusp_c * (l0 - l1));
    }
    let mut t = cusp_c * (l0 - 1.0) / (c1 * (cusp_l - 1.0) + cusp_c * (l0 - l1));
    let (dl, dc) = (l1 - l0, c1);
    let k_l = 0.3963377774 * a + 0.2158037573 * b;
    let k_m = -0.1055613458 * a - 0.0638541728 * b;
    let k_s = -0.0894841775 * a - 1.2914855480 * b;
    let (l_dt, m_dt, s_dt) = (dl + dc * k_l, dl + dc * k_m, dl + dc * k_s);
    let l = l0 * (1.0 - t) + t * l1;
    let c = t * c1;
    let (l_, m_, s_) = (l + c * k_l, l + c * k_m, l + c * k_s);
    let (lc, mc, sc) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    let (ldt, mdt, sdt) = (3.0 * l_dt * l_ * l_, 3.0 * m_dt * m_ * m_, 3.0 * s_dt * s_ * s_);
    let (ldt2, mdt2, sdt2) = (6.0 * l_dt * l_dt * l_, 6.0 * m_dt * m_dt * m_, 6.0 * s_dt * s_dt * s_);
    let comp = |w: [f64; 3]| -> f64 {
        let r = w[0] * lc + w[1] * mc + w[2] * sc - 1.0;
        let r1 = w[0] * ldt + w[1] * mdt + w[2] * sdt;
        let r2 = w[0] * ldt2 + w[1] * mdt2 + w[2] * sdt2;
        let u = r1 / (r1 * r1 - 0.5 * r * r2);
        if u >= 0.0 {
            -r * u
        } else {
            1e30
        }
    };
    let t_r = comp([4.0767416621, -3.3077115913, 0.2309699292]);
    let t_g = comp([-1.2684380046, 2.6097574011, -0.3413193965]);
    let t_b = comp([-0.0041960863, -0.7034186147, 1.7076147010]);
    t += t_r.min(t_g.min(t_b));
    t
}

/// Bản chép thuật toán của tác giả (f64): chỉ để kiểm và chẩn đoán shader, KHÔNG phải tham chiếu của dự án.
pub fn clip_halley(rgb: Vec3, alpha: f64) -> Vec3 {
    if in_gamut(&rgb) {
        return rgb;
    }
    let (l1, c1, a_, b_) = polar(rgb);
    let l0 = adaptive_l0(l1, c1, alpha);
    let t = find_gamut_intersection(a_, b_, l1, c1, l0);
    let lc = l0 * (1.0 - t) + t * l1;
    let cc = t * c1;
    oklab_o_to_srgb([lc, cc * a_, cc * b_])
}

/// Như `clip_bisect` nhưng gam đích là gam RGB tuyến tính của `m_dest_from_srgb` (ma trận linear sRGB -> linear đích, spec GĐ1d1b mục 3.3):
/// `s` là màu linear sRGB (có thể ngoài gam sRGB); hình học Oklab (L, C, hue) và đường chiếu giữ nguyên, chỉ vị từ "trong gam" xét theo
/// tọa độ đích. Trả về màu linear của đích; pixel trong gam đích trả nguyên (đã đổi sang tọa độ đích).
pub fn clip_bisect_dest(s: Vec3, alpha: f64, m_dest_from_srgb: &Mat3) -> Vec3 {
    let d = mat_vec(m_dest_from_srgb, &s);
    if in_gamut(&d) {
        return d;
    }
    let (l1, c1, a_, b_) = polar(s);
    let l0 = adaptive_l0(l1, c1, alpha);
    let at = |t: f64| mat_vec(m_dest_from_srgb, &oklab_o_to_srgb([l0 * (1.0 - t) + t * l1, t * c1 * a_, t * c1 * b_]));
    let inside = |v: &Vec3| v.iter().all(|x| *x >= 0.0 && *x <= 1.0);
    let n = 512;
    let (mut lo, mut hi) = (0.0, 1.0);
    for i in 1..=n {
        let t = i as f64 / n as f64;
        if !inside(&at(t)) {
            hi = t;
            lo = (i - 1) as f64 / n as f64;
            break;
        }
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if inside(&at(mid)) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(lo)
}

/// Gamut mapping cho một pixel linear Rec.2020 theo gam của đích `space`. `Srgb` dùng đúng `map_rec2020_to_srgb_gamut`. Pixel trong gam trả nguyên.
pub fn map_rec2020_to_dest_gamut(rgb: Vec3, space: OutputSpace) -> Vec3 {
    if space == OutputSpace::Srgb {
        return map_rec2020_to_srgb_gamut(rgb);
    }
    let to_dest = rec2020_to_dest(space);
    if in_gamut(&mat_vec(&to_dest, &rgb)) {
        return rgb;
    }
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    let m_dest_from_srgb = mat_mul(&to_dest, &srgb_to_rec2020());
    mat_vec(&dest_to_rec2020(space), &clip_bisect_dest(s, GAMUT_ALPHA, &m_dest_from_srgb))
}

/// Gamut mapping cho một pixel linear Rec.2020 (đích sRGB), dùng tham chiếu chia đôi. Pixel trong gam trả nguyên.
pub fn map_rec2020_to_srgb_gamut(rgb: Vec3) -> Vec3 {
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    if in_gamut(&s) {
        return rgb;
    }
    mat_vec(&srgb_to_rec2020(), &clip_bisect(s, GAMUT_ALPHA))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hue_dir(rgb: Vec3) -> (f64, f64) {
        let lab = srgb_to_oklab_o(rgb);
        let c = (lab[1] * lab[1] + lab[2] * lab[2]).sqrt();
        (lab[1] / c, lab[2] / c)
    }

    fn max_abs_diff_mat(a: &Mat3, b: &Mat3) -> f64 {
        let mut m: f64 = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                m = m.max((a[i][j] - b[i][j]).abs());
            }
        }
        m
    }

    #[test]
    fn author_matrices_are_consistent_inverses() {
        // ma trận của tác giả có 10 chữ số: nghịch đảo của nhau trong sai số làm tròn
        let d = max_abs_diff_mat(&mat_inv(&LMS_FROM_SRGB_O), &SRGB_FROM_LMS_O);
        assert!(d < 2e-7, "sRGB<->LMS: {d}");
        let d2 = max_abs_diff_mat(&mat_inv(&OKLAB_M2), &LMSP_FROM_LAB_O);
        assert!(d2 < 2e-7, "Lab<->LMS': {d2}");
    }

    #[test]
    fn author_srgb_matrix_matches_project_derivation_within_declared_error() {
        // M1 (XYZ -> LMS) nhân sRGB -> XYZ suy ra từ primaries: cùng định nghĩa, khác cách làm tròn
        let derived = mat_mul(&OKLAB_M1, &srgb_to_xyz());
        let d = max_abs_diff_mat(&derived, &LMS_FROM_SRGB_O);
        assert!(d < 5e-4, "lệch ma trận sRGB->LMS giữa tác giả và dự án: {d}");
        println!("lệch tối đa ma trận sRGB->LMS (tác giả so với suy ra từ M1 và primaries): {d:e}");
    }

    #[test]
    fn max_saturation_matches_brute_force_over_all_hues() {
        // độ bão hòa tối đa S: lớn nhất sao cho oklab(L=1, S a, S b) còn có mọi kênh sRGB >= 0
        let mut worst: f64 = 0.0;
        let mut worst_h = 0.0;
        for h in 0..720 {
            let ang = (h as f64 * 0.5).to_radians();
            let (a, b) = (ang.cos(), ang.sin());
            let ok = |s: f64| oklab_o_to_srgb([1.0, s * a, s * b]).iter().all(|v| *v >= 0.0);
            let (mut lo, mut hi) = (0.0, 5.0);
            for _ in 0..100 {
                let mid = 0.5 * (lo + hi);
                if ok(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let e = (max_saturation_halley(a, b, CUSP_STEPS) - lo).abs();
            if e > worst {
                worst = e;
                worst_h = h as f64 * 0.5;
            }
        }
        println!("sai lệch tối đa của độ bão hòa tối đa (Halley so với chia đôi): {worst:e} tại hue {worst_h} độ");
        assert!(worst < 2e-4, "{worst} tại {worst_h}");
    }

    #[test]
    fn in_gamut_pixels_are_returned_unchanged() {
        for rgb in [[0.2, 0.5, 0.9], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [1.0000005, 0.3, -0.0000005]] {
            assert_eq!(clip_bisect(rgb, GAMUT_ALPHA), rgb);
            assert_eq!(clip_halley(rgb, GAMUT_ALPHA), rgb);
        }
    }

    #[test]
    fn bisect_output_is_in_gamut_and_keeps_hue() {
        let mut n = 0;
        for r in [-0.3, -0.05, 0.0, 0.4, 1.0, 1.6, 4.0] {
            for g in [-0.3, -0.05, 0.0, 0.4, 1.0, 1.6, 4.0] {
                for b in [-0.3, -0.05, 0.0, 0.4, 1.0, 1.6, 4.0] {
                    let rgb = [r, g, b];
                    if in_gamut(&rgb) {
                        continue;
                    }
                    let o = clip_bisect(rgb, GAMUT_ALPHA);
                    assert!(o.iter().all(|v| v.is_finite() && *v >= -1e-12 && *v <= 1.0 + 1e-12), "{rgb:?} -> {o:?}");
                    let lab = srgb_to_oklab_o(rgb);
                    if (lab[1] * lab[1] + lab[2] * lab[2]).sqrt() > 1e-3 {
                        let (a0, b0) = hue_dir(rgb);
                        let lab_o = srgb_to_oklab_o(o);
                        let co = (lab_o[1] * lab_o[1] + lab_o[2] * lab_o[2]).sqrt();
                        if co > 1e-3 {
                            let (a1, b1) = (lab_o[1] / co, lab_o[2] / co);
                            assert!((a0 - a1).abs() < 1e-4 && (b0 - b1).abs() < 1e-4, "hue đổi: {rgb:?} -> {o:?}");
                        }
                    }
                    n += 1;
                }
            }
        }
        assert!(n > 100, "{n}");
    }

    #[test]
    fn halley_agrees_with_bisect_reference() {
        let mut worst: f64 = 0.0;
        let mut worst_in = [0.0; 3];
        let mut n = 0;
        let vals = [-0.2, -0.02, 0.0, 0.1, 0.5, 0.9, 1.0, 1.3, 2.0, 6.0];
        for &r in &vals {
            for &g in &vals {
                for &b in &vals {
                    let rgb = [r, g, b];
                    if in_gamut(&rgb) {
                        continue;
                    }
                    let (x, y) = (clip_bisect(rgb, GAMUT_ALPHA), clip_halley(rgb, GAMUT_ALPHA));
                    let d = (0..3).map(|c| (x[c] - y[c]).abs()).fold(0.0, f64::max);
                    if d > worst {
                        worst = d;
                        worst_in = rgb;
                    }
                    n += 1;
                }
            }
        }
        println!("{n} pixel ngoài gam: sai khác tối đa Halley so với chia đôi {worst:e} tại {worst_in:?}");
        assert!(worst < 1e-4, "{worst} tại {worst_in:?}");
    }

    #[test]
    fn continuous_across_the_gamut_boundary() {
        // đi từ trong gam ra ngoài theo một đường: đầu ra không nhảy
        let a = [0.9, 0.2, 0.1];
        let b = [1.6, -0.1, 0.05];
        let mut prev = clip_bisect(a, GAMUT_ALPHA);
        let mut worst: f64 = 0.0;
        for i in 1..=20000 {
            let t = i as f64 / 20000.0;
            let p = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])];
            let o = clip_bisect(p, GAMUT_ALPHA);
            let d = (0..3).map(|c| (o[c] - prev[c]).abs()).fold(0.0, f64::max);
            worst = worst.max(d);
            prev = o;
        }
        println!("bước nhảy lớn nhất khi đi qua biên gam: {worst:e}");
        assert!(worst < 5e-3, "{worst}");
    }

    #[test]
    fn extreme_inputs_give_finite_in_gamut_output() {
        for rgb in [[1e4, 1e4, 1e4], [1e6, 0.0, 0.0], [-5.0, -5.0, -5.0], [3.0, 3.0, 3.0], [0.0, 1e-9, 7.0], [-1e-3, -1e-3, 2.0], [1e-12, 2.0, 1e-12]] {
            for f in [clip_bisect as fn(Vec3, f64) -> Vec3, clip_halley as fn(Vec3, f64) -> Vec3] {
                let o = f(rgb, GAMUT_ALPHA);
                assert!(o.iter().all(|v| v.is_finite()), "{rgb:?} -> {o:?}");
            }
            let o = clip_bisect(rgb, GAMUT_ALPHA);
            assert!(o.iter().all(|v| *v >= -1e-12 && *v <= 1.0 + 1e-12), "{rgb:?} -> {o:?}");
        }
    }

    #[test]
    fn rec2020_wrapper_keeps_in_gamut_pixels_bit_exact_and_maps_saturated_ones() {
        let inside = [0.2, 0.3, 0.1];
        assert_eq!(map_rec2020_to_srgb_gamut(inside), inside);
        // xanh lục bão hòa của Rec.2020 nằm ngoài sRGB
        let sat = [0.0, 0.8, 0.0];
        let o = map_rec2020_to_srgb_gamut(sat);
        let s = mat_vec(&rec2020_to_srgb(), &o);
        assert!(s.iter().all(|v| *v >= -1e-9 && *v <= 1.0 + 1e-9), "{s:?}");
        assert_ne!(o, sat);
    }
}
