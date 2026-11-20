//! Vùng tông (highlights, shadows, whites, blacks), contrast và đường cong (bản tham chiếu f64). Contrast và đường cong
//! chỉ biến đổi kênh L của Oklab (phương án A, chủ dự án chọn 2026-11-09; phương án B đã xóa ở GĐ1b2).
//! Mọi công thức là ĐỀ XUẤT của trợ lý (spec GĐ1b1 mục 3.4 đến 3.6); tham số ở `params`.
use super::color::*;
use super::curve;
use crate::params::*;

pub fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Độ sáng Y của linear Rec.2020 (hàng Y của ma trận sang XYZ).
pub fn luminance(rgb: Vec3) -> f64 {
    let m = rec2020_to_xyz();
    m[1][0] * rgb[0] + m[1][1] * rgb[1] + m[1][2] * rgb[2]
}

/// Giá trị bốn thanh vùng tông, mỗi thanh là slider/100 trong [-1, 1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Zones {
    pub shadows: f64,
    pub highlights: f64,
    pub whites: f64,
    pub blacks: f64,
}

impl Zones {
    pub fn is_zero(&self) -> bool {
        self.shadows == 0.0 && self.highlights == 0.0 && self.whites == 0.0 && self.blacks == 0.0
    }
}

/// Số stop gain tại độ sáng `y`.
pub fn zone_ev(y: f64, z: &Zones) -> f64 {
    let u = (y.max(1e-6) / MID_GRAY).log2();
    SHADOWS.range_ev * z.shadows * (1.0 - smoothstep(SHADOWS.lo, SHADOWS.hi, u))
        + HIGHLIGHTS.range_ev * z.highlights * smoothstep(HIGHLIGHTS.lo, HIGHLIGHTS.hi, u)
        + WHITES.range_ev * z.whites * smoothstep(WHITES.lo, WHITES.hi, u)
        + BLACKS.range_ev * z.blacks * (1.0 - smoothstep(BLACKS.lo, BLACKS.hi, u))
}

/// Nhân đều ba kênh bằng 2^ev: giữ tỉ lệ kênh (không lệch hue, xám giữ trung tính).
pub fn apply_zones(rgb: Vec3, z: &Zones) -> Vec3 {
    let k = 2f64.powf(zone_ev(luminance(rgb), z));
    [rgb[0] * k, rgb[1] * k, rgb[2] * k]
}

/// Gain của contrast: g = 2^(CONTRAST_RANGE * slider/100).
pub fn contrast_gain(slider: f64) -> f64 {
    2f64.powf(CONTRAST_RANGE * slider / 100.0)
}

/// Điểm trụ `m` của contrast: L của xám 18 % trong Oklab.
pub fn pivot() -> f64 {
    MID_GRAY.cbrt()
}

/// Đường cong tông: f(0)=0, f(m)=m, f(1)=1, đạo hàm tại m bằng g từ hai phía; ngoài [0,1] giữ độ dốc 1.
pub fn tone_f(x: f64, m: f64, g: f64) -> f64 {
    if x <= 0.0 || x >= 1.0 {
        x
    } else if x < m {
        m * (x / m).powf(g)
    } else {
        1.0 - (1.0 - m) * ((1.0 - x) / (1.0 - m)).powf(g)
    }
}

/// Áp contrast (nếu có) rồi đường cong (nếu có) lên một giá trị tông.
fn tone_value(x: f64, m: f64, contrast_g: Option<f64>, table: Option<&[f64]>) -> f64 {
    let mut v = x;
    if let Some(g) = contrast_g {
        v = tone_f(v, m, g);
    }
    if let Some(t) = table {
        v = curve::lookup(t, v);
    }
    v
}

/// Áp contrast và đường cong lên kênh L của Oklab, giữ nguyên a và b. Không có cả hai thì trả nguyên đầu vào.
pub fn apply_tone(rgb: Vec3, contrast_g: Option<f64>, table: Option<&[f64]>) -> Vec3 {
    if contrast_g.is_none() && table.is_none() {
        return rgb;
    }
    let mut lab = rec2020_to_oklab(rgb);
    lab[0] = tone_value(lab[0], pivot(), contrast_g, table);
    oklab_to_rec2020(lab)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    fn all_zone_combos() -> Vec<Zones> {
        let v = [-1.0, 0.0, 1.0];
        let mut out = Vec::new();
        for &s in &v {
            for &h in &v {
                for &w in &v {
                    for &b in &v {
                        out.push(Zones { shadows: s, highlights: h, whites: w, blacks: b });
                    }
                }
            }
        }
        out
    }

    #[test]
    fn zones_at_zero_are_identity() {
        let z = Zones::default();
        assert!(z.is_zero());
        for rgb in [[0.2, 0.4, 0.6], [5.0, 3.0, 1.0], [0.0, 0.0, 0.0], [0.001, 0.002, 0.0005]] {
            assert_eq!(apply_zones(rgb, &z), rgb);
        }
    }

    #[test]
    fn zones_keep_channel_ratios_so_gray_stays_gray_and_hue_is_kept() {
        let z = Zones { shadows: 0.7, highlights: -0.4, whites: 1.0, blacks: -1.0 };
        for rgb in [[0.5, 0.5, 0.5], [0.02, 0.02, 0.02], [3.0, 3.0, 3.0]] {
            let o = apply_zones(rgb, &z);
            assert!(close(o[0], o[1], 1e-12) && close(o[1], o[2], 1e-12));
        }
        let rgb = [0.6, 0.3, 0.1];
        let o = apply_zones(rgb, &z);
        assert!(close(o[0] / o[1], rgb[0] / rgb[1], 1e-12) && close(o[1] / o[2], rgb[1] / rgb[2], 1e-12));
    }

    #[test]
    fn each_zone_brightens_with_positive_slider_and_darkens_with_negative() {
        // ở độ sáng mà trọng số của vùng đó đáng kể
        let cases: [(&str, f64, fn(f64) -> Zones); 4] = [
            ("shadows", 0.02, |s| Zones { shadows: s, ..Default::default() }),
            ("highlights", 0.9, |s| Zones { highlights: s, ..Default::default() }),
            ("whites", 2.5, |s| Zones { whites: s, ..Default::default() }),
            ("blacks", 0.002, |s| Zones { blacks: s, ..Default::default() }),
        ];
        for (name, y, make) in cases {
            let up = zone_ev(y, &make(1.0));
            let half = zone_ev(y, &make(0.5));
            let down = zone_ev(y, &make(-1.0));
            assert!(up > half && half > 0.0 && down < 0.0, "{name}: {up} {half} {down}");
        }
    }

    #[test]
    fn zones_total_gain_is_bounded_by_the_ranges() {
        let bound = SHADOWS.range_ev + HIGHLIGHTS.range_ev + WHITES.range_ev + BLACKS.range_ev;
        for z in all_zone_combos() {
            let mut y = 1e-6;
            while y < 1e3 {
                assert!(zone_ev(y, &z).abs() <= bound + 1e-12);
                y *= 1.1;
            }
        }
    }

    #[test]
    fn output_luminance_never_decreases_with_input_luminance_for_every_slider_combination() {
        // Tính đơn điệu của đường cong độ sáng tổng hợp ở ±100 (spec mục 4, 3).
        for z in all_zone_combos() {
            let mut prev = 0.0f64;
            let mut y = 1e-5;
            while y < 100.0 {
                let out = y * 2f64.powf(zone_ev(y, &z));
                assert!(out >= prev - 1e-15, "không đơn điệu tại y={y}, zones={z:?}: {out} < {prev}");
                prev = out;
                y *= 1.0005;
            }
        }
    }

    #[test]
    fn smoothstep_basics() {
        assert_eq!(smoothstep(0.0, 1.0, -1.0), 0.0);
        assert_eq!(smoothstep(0.0, 1.0, 2.0), 1.0);
        assert!(close(smoothstep(0.0, 1.0, 0.5), 0.5, 1e-15));
    }

    #[test]
    fn contrast_curve_properties() {
        let m = pivot();
        assert!(m > 0.0 && m < 1.0);
        for slider in [-100.0, -50.0, 0.0, 30.0, 100.0] {
            let g = contrast_gain(slider);
            assert!(close(tone_f(0.0, m, g), 0.0, 1e-15) && close(tone_f(1.0, m, g), 1.0, 1e-15));
            assert!(close(tone_f(m, m, g), m, 1e-12), "f(m)=m, slider={slider}");
            let mut prev = -1.0;
            for i in 0..=1000 {
                let y = tone_f(i as f64 / 1000.0, m, g);
                assert!(y >= prev, "không đơn điệu, slider={slider}");
                prev = y;
            }
            // ngoài [0,1] giữ độ dốc 1
            assert_eq!(tone_f(1.7, m, g), 1.7);
            assert_eq!(tone_f(-0.3, m, g), -0.3);
        }
        assert_eq!(contrast_gain(0.0), 1.0);
        for i in 0..=100 {
            let x = i as f64 / 100.0;
            assert!(close(tone_f(x, m, 1.0), x, 1e-12), "g=1 phải là phép đồng nhất");
        }
        // contrast dương làm tối vùng dưới điểm trụ và sáng vùng trên điểm trụ
        let g = contrast_gain(100.0);
        assert!(tone_f(m * 0.5, m, g) < m * 0.5 && tone_f(m + (1.0 - m) * 0.5, m, g) > m + (1.0 - m) * 0.5);
    }

    #[test]
    fn pivot_value_matches_definition() {
        assert!(close(pivot(), 0.18f64.cbrt(), 1e-15));
        // xám 18 % tuyến tính có L của Oklab bằng cbrt(0.18) (hàng của M2 cộng bằng 1)
        let lab = rec2020_to_oklab([0.18, 0.18, 0.18]);
        assert!(close(lab[0], pivot(), 1e-6), "{}", lab[0]);
    }

    #[test]
    fn no_contrast_and_no_curve_returns_the_input() {
        let rgb = [0.3, 0.1, 5.0];
        assert_eq!(apply_tone(rgb, None, None), rgb);
    }

    #[test]
    fn tone_keeps_oklab_a_and_b_and_changes_only_lightness() {
        let g = contrast_gain(80.0);
        for rgb in [[0.1, 0.3, 0.2], [0.5, 0.2, 0.1], [0.05, 0.04, 0.3]] {
            let before = rec2020_to_oklab(rgb);
            let after = rec2020_to_oklab(apply_tone(rgb, Some(g), None));
            assert!(close(before[1], after[1], 1e-9) && close(before[2], after[2], 1e-9), "{rgb:?}");
            assert!(!close(before[0], after[0], 1e-6), "L phải đổi: {rgb:?}");
        }
    }

    #[test]
    fn values_outside_the_unit_range_are_not_clipped() {
        let g = contrast_gain(100.0);
        // HDR sáng: L của Oklab lớn hơn 1 nên giữ nguyên
        let rgb = [8.0, 6.0, 5.0];
        let o = apply_tone(rgb, Some(g), None);
        for c in 0..3 {
            assert!(o[c].is_finite() && close(o[c], rgb[c], 1e-9), "{o:?}");
        }
    }
}
