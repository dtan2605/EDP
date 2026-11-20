//! Các phép màu trong OkLCh (bản tham chiếu f64): saturation, vibrance, HSL 8 dải, color grading (spec GĐ1b2 mục 3.3
//! đến 3.7). Mọi công thức là ĐỀ XUẤT của trợ lý (không phải hành vi của phần mềm khác); tham số ở `params`.
//! Mỗi phép là hàm thuần của (L, a, b) và tham số, để GĐ3 trộn theo mask mà không viết lại.
use super::color::*;
use super::tone::smoothstep;
use crate::params::*;
use std::f64::consts::PI;

/// Một dải HSL: mỗi giá trị là slider/100 trong [-1, 1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HslBand {
    pub hue: f64,
    pub sat: f64,
    pub lum: f64,
}

/// Một bánh xe grading: hue theo độ (OkLCh), sat trong [0, 1], lum trong [-1, 1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wheel {
    pub hue_deg: f64,
    pub sat: f64,
    pub lum: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grade {
    pub shadows: Wheel,
    pub midtones: Wheel,
    pub highlights: Wheel,
    /// 0..1 (slider/100).
    pub blending: f64,
    /// -1..1 (slider/100).
    pub balance: f64,
}

impl Grade {
    /// Không bánh xe nào có tác động (sat và lum đều 0).
    pub fn is_zero(&self) -> bool {
        [self.shadows, self.midtones, self.highlights].iter().all(|w| w.sat == 0.0 && w.lum == 0.0)
    }
}

/// Mọi phép màu của một Recipe. `hsl` và `grade` là `None` khi không có tác động.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorOps {
    /// slider/100.
    pub saturation: f64,
    /// slider/100.
    pub vibrance: f64,
    pub hsl: Option<[HslBand; 8]>,
    pub grade: Option<Grade>,
}

impl ColorOps {
    pub fn is_identity(&self) -> bool {
        self.saturation == 0.0 && self.vibrance == 0.0 && self.hsl.is_none() && self.grade.is_none()
    }
}

fn chroma_hue(lab: Vec3) -> (f64, f64) {
    let c = (lab[1] * lab[1] + lab[2] * lab[2]).sqrt();
    (c, lab[2].atan2(lab[1]).to_degrees().rem_euclid(360.0))
}

fn from_chroma_hue(l: f64, c: f64, h_deg: f64) -> Vec3 {
    let h = h_deg.to_radians();
    [l, c * h.cos(), c * h.sin()]
}

/// Cổng chroma: gần xám thì hue không có nghĩa nên các phép dựa trên hue tắt dần về 0.
pub fn gate(c: f64) -> f64 {
    smoothstep(0.0, COLOR_GATE_C, c)
}

/// Saturation: phía âm chroma nhân (1 + s); phía dương nhân (1 + SAT_POS_GAIN * s). L và hue giữ nguyên.
pub fn apply_saturation(lab: Vec3, s: f64) -> Vec3 {
    let k = if s > 0.0 { 1.0 + SAT_POS_GAIN * s } else { 1.0 + s };
    [lab[0], lab[1] * k, lab[2] * k]
}

/// Hiệu hue theo vòng tròn trong (-180, 180].
fn hue_diff(a: f64, b: f64) -> f64 {
    (a - b + 540.0).rem_euclid(360.0) - 180.0
}

fn bump(d: f64, half: f64) -> f64 {
    if d.abs() < half {
        0.5 * (1.0 + (PI * d / half).cos())
    } else {
        0.0
    }
}

/// Hệ số nhân chroma của vibrance tại chroma `c` và hue `h_deg` cho slider v = slider/100.
pub fn vibrance_gain(c: f64, h_deg: f64, v: f64) -> f64 {
    let w_c = 1.0 - smoothstep(VIB_C_LO, VIB_C_HI, c);
    let w_h = 1.0 - VIB_SKIN_PROTECT * bump(hue_diff(h_deg, VIB_SKIN_HUE), VIB_SKIN_HALF);
    1.0 + v * w_c * w_h
}

pub fn apply_vibrance(lab: Vec3, v: f64) -> Vec3 {
    let (c, h) = chroma_hue(lab);
    let k = vibrance_gain(c, h, v);
    [lab[0], lab[1] * k, lab[2] * k]
}

/// Trọng số của 8 dải theo hue: hai tâm kề nhau chia sẻ theo nửa cosin; tổng luôn bằng 1.
pub fn hsl_weights(h_deg: f64) -> [f64; 8] {
    let hs = HSL_CENTERS;
    let mut hh = h_deg.rem_euclid(360.0);
    if hh < hs[0] {
        hh += 360.0;
    }
    let mut i = 7;
    for k in 0..7 {
        if hh >= hs[k] && hh < hs[k + 1] {
            i = k;
            break;
        }
    }
    let (a, b) = if i == 7 { (hs[7], hs[0] + 360.0) } else { (hs[i], hs[i + 1]) };
    let t = (hh - a) / (b - a);
    let wi = 0.5 * (1.0 + (PI * t).cos());
    let mut w = [0.0; 8];
    w[i] = wi;
    w[(i + 1) % 8] = 1.0 - wi;
    w
}

pub fn apply_hsl(lab: Vec3, bands: &[HslBand; 8]) -> Vec3 {
    let (c, h) = chroma_hue(lab);
    let w = hsl_weights(h);
    let g = gate(c);
    let (mut dh, mut ds, mut dl) = (0.0, 0.0, 0.0);
    for k in 0..8 {
        dh += w[k] * bands[k].hue;
        ds += w[k] * bands[k].sat;
        dl += w[k] * bands[k].lum;
    }
    let h2 = h + g * dh * HSL_HUE_RANGE;
    let c2 = c * (1.0 + ds);
    let l2 = lab[0] * (1.0 + g * dl * HSL_LUM_GAIN);
    from_chroma_hue(l2, c2, h2)
}

/// Trọng số (shadows, midtones, highlights) theo L; blending 0..1, balance -1..1.
pub fn grade_weights(l: f64, blending: f64, balance: f64) -> (f64, f64, f64) {
    let c = 0.5 - GRADE_BALANCE_RANGE * balance;
    let width = GRADE_WIDTH_MIN + (GRADE_WIDTH_MAX - GRADE_WIDTH_MIN) * blending;
    let (cs, ch) = (c - GRADE_SPREAD, c + GRADE_SPREAD);
    let s1 = smoothstep(cs - width, cs + width, l);
    let s2 = smoothstep(ch - width, ch + width, l);
    let ws = 1.0 - s1;
    let wh = s2;
    let wm = (1.0 - ws - wh).clamp(0.0, 1.0);
    (ws, wm, wh)
}

pub fn apply_grade(lab: Vec3, g: &Grade) -> Vec3 {
    let (ws, wm, wh) = grade_weights(lab[0], g.blending, g.balance);
    let (mut l, mut a, mut b) = (lab[0], lab[1], lab[2]);
    for (w, wheel) in [(ws, &g.shadows), (wm, &g.midtones), (wh, &g.highlights)] {
        let h = wheel.hue_deg.to_radians();
        a += GRADE_MAX_CHROMA * wheel.sat * w * h.cos();
        b += GRADE_MAX_CHROMA * wheel.sat * w * h.sin();
        l += GRADE_LUM_RANGE * wheel.lum * w;
    }
    [l, a, b]
}

/// Áp mọi phép màu theo thứ tự saturation, vibrance, HSL, grading lên một pixel linear Rec.2020.
/// Không có phép nào thì trả nguyên đầu vào.
pub fn apply_color(rgb: Vec3, ops: &ColorOps) -> Vec3 {
    if ops.is_identity() {
        return rgb;
    }
    let mut lab = rec2020_to_oklab(rgb);
    if ops.saturation != 0.0 {
        lab = apply_saturation(lab, ops.saturation);
    }
    if ops.vibrance != 0.0 {
        lab = apply_vibrance(lab, ops.vibrance);
    }
    if let Some(b) = &ops.hsl {
        lab = apply_hsl(lab, b);
    }
    if let Some(g) = &ops.grade {
        lab = apply_grade(lab, g);
    }
    oklab_to_rec2020(lab)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    fn lab_of(r: f64, g: f64, b: f64) -> Vec3 {
        rec2020_to_oklab([r, g, b])
    }

    #[test]
    fn hsl_centers_match_the_oklch_hue_of_the_reference_colors() {
        // tâm 8 dải = hue OkLCh của 8 màu sRGB tham chiếu (spec mục 3.6), đo bằng chính chuỗi chuyển đổi của engine
        let cols: [[f64; 3]; 8] = [[1.0, 0.0, 0.0], [1.0, 0.5, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 1.0, 1.0], [0.0, 0.0, 1.0], [0.5, 0.0, 1.0], [1.0, 0.0, 1.0]];
        for (k, c) in cols.iter().enumerate() {
            let lin = [srgb_decode(c[0]), srgb_decode(c[1]), srgb_decode(c[2])];
            let lab = rec2020_to_oklab(mat_vec(&srgb_to_rec2020(), &lin));
            let h = lab[2].atan2(lab[1]).to_degrees().rem_euclid(360.0);
            assert!(close(h, HSL_CENTERS[k], 1e-4), "dải {k}: đo {h}, hằng số {}", HSL_CENTERS[k]);
        }
        for k in 0..7 {
            assert!(HSL_CENTERS[k] < HSL_CENTERS[k + 1], "tâm phải tăng dần");
        }
    }

    #[test]
    fn default_ops_are_the_identity() {
        let ops = ColorOps::default();
        assert!(ops.is_identity());
        for rgb in [[0.2, 0.4, 0.6], [5.0, 3.0, 1.0], [0.0, 0.0, 0.0]] {
            assert_eq!(apply_color(rgb, &ops), rgb);
        }
    }

    #[test]
    fn saturation_minus_100_gives_gray_and_keeps_lightness_and_hue() {
        for rgb in [[0.5, 0.2, 0.1], [0.05, 0.3, 0.2], [0.1, 0.1, 0.4]] {
            let lab = lab_of(rgb[0], rgb[1], rgb[2]);
            let o = apply_saturation(lab, -1.0);
            assert!(o[1].abs() < 1e-15 && o[2].abs() < 1e-15 && o[0] == lab[0]);
            let o2 = apply_saturation(lab, 0.5);
            let (c0, h0) = chroma_hue(lab);
            let (c2, h2) = chroma_hue(o2);
            assert!(close(c2, (1.0 + SAT_POS_GAIN * 0.5) * c0, 1e-12) && close(h0, h2, 1e-9) && o2[0] == lab[0]);
        }
        assert_eq!(apply_saturation([0.5, 0.1, -0.2], 0.0), [0.5, 0.1, -0.2]);
    }

    #[test]
    fn vibrance_gain_is_non_negative_decreases_with_chroma_and_protects_skin() {
        let mut h = 0.0;
        while h < 360.0 {
            let mut c = 0.0;
            while c < 0.4 {
                assert!(vibrance_gain(c, h, -1.0) >= 0.0, "gain âm tại C={c} h={h}");
                assert!(vibrance_gain(c, h, 1.0) >= 1.0);
                c += 0.005;
            }
            // tác động (gain - 1) không tăng theo chroma
            let mut prev = f64::INFINITY;
            let mut c2 = 0.0;
            while c2 < 0.4 {
                let g = vibrance_gain(c2, h, 1.0) - 1.0;
                assert!(g <= prev + 1e-12, "tác động tăng theo chroma tại h={h}");
                prev = g;
                c2 += 0.005;
            }
            h += 5.0;
        }
        // tại hue da tác động nhỏ hơn hue xa da, cùng chroma
        assert!(vibrance_gain(0.05, VIB_SKIN_HUE, 1.0) < vibrance_gain(0.05, VIB_SKIN_HUE + 120.0, 1.0));
        // xám không đổi
        let gray = lab_of(0.3, 0.3, 0.3);
        let o = apply_vibrance(gray, 1.0);
        // a, b của xám Rec.2020 qua Oklab của dự án cỡ 1e-4 (sai khác đã biết ở trắng, xem GD1a-results.md); nhân tối đa 2
        // vẫn dưới 5e-4
        assert!(close(o[1], gray[1], 5e-4) && close(o[2], gray[2], 5e-4) && o[0] == gray[0], "{gray:?} -> {o:?}");
    }

    #[test]
    fn hsl_weights_sum_to_one_are_unit_bounded_and_peak_at_centers() {
        let mut h = 0.0;
        while h < 360.0 {
            let w = hsl_weights(h);
            let sum: f64 = w.iter().sum();
            assert!(close(sum, 1.0, 1e-12), "tổng {sum} tại {h}");
            assert!(w.iter().all(|x| (0.0..=1.0).contains(x)));
            h += 0.01;
        }
        for k in 0..8 {
            let w = hsl_weights(HSL_CENTERS[k]);
            assert!(close(w[k], 1.0, 1e-12), "tâm {k}: {w:?}");
            for j in 0..8 {
                if j != k {
                    assert!(w[j].abs() < 1e-12, "tâm {k}, dải {j}: {}", w[j]);
                }
            }
        }
    }

    fn only_band(k: usize, band: HslBand) -> [HslBand; 8] {
        let mut b = [HslBand::default(); 8];
        b[k] = band;
        b
    }

    fn at_center(k: usize, c: f64, l: f64) -> Vec3 {
        from_chroma_hue(l, c, HSL_CENTERS[k])
    }

    #[test]
    fn hsl_only_the_set_band_changes_gray_is_untouched() {
        let bands = only_band(3, HslBand { hue: 0.5, sat: -0.4, lum: 0.3 }); // green
        let red = at_center(0, 0.2, 0.6);
        let o = apply_hsl(red, &bands);
        assert!(close(o[0], red[0], 1e-12) && close(o[1], red[1], 1e-12) && close(o[2], red[2], 1e-12), "{o:?}");
        let gray = [0.5, 0.0, 0.0];
        assert_eq!(apply_hsl(gray, &bands), gray);
        let green = at_center(3, 0.2, 0.6);
        let og = apply_hsl(green, &bands);
        assert!(!close(og[0], green[0], 1e-6) && !close(og[1], green[1], 1e-6));
    }

    #[test]
    fn hsl_sliders_act_on_the_right_quantity_and_direction() {
        let base = at_center(5, 0.15, 0.5); // blue, chroma đủ lớn: cổng = 1
        let (c0, h0) = chroma_hue(base);
        let hue_up = apply_hsl(base, &only_band(5, HslBand { hue: 1.0, sat: 0.0, lum: 0.0 }));
        let (c1, h1) = chroma_hue(hue_up);
        assert!(close(h1 - h0, HSL_HUE_RANGE, 1e-9) && close(c1, c0, 1e-12) && close(hue_up[0], base[0], 1e-12));
        let sat_up = apply_hsl(base, &only_band(5, HslBand { hue: 0.0, sat: 0.5, lum: 0.0 }));
        let (c2, h2) = chroma_hue(sat_up);
        assert!(close(c2, 1.5 * c0, 1e-12) && close(h2, h0, 1e-9) && close(sat_up[0], base[0], 1e-12));
        let lum_up = apply_hsl(base, &only_band(5, HslBand { hue: 0.0, sat: 0.0, lum: 1.0 }));
        let (c3, h3) = chroma_hue(lum_up);
        assert!(close(lum_up[0] / base[0], 1.0 + HSL_LUM_GAIN, 1e-12) && close(c3, c0, 1e-12) && close(h3, h0, 1e-9));
    }

    #[test]
    fn grade_weights_are_bounded_and_blending_and_balance_act_in_the_right_direction() {
        let mut l = -0.5;
        while l < 1.5 {
            for bl in [0.0, 0.25, 0.5, 1.0] {
                for ba in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                    let (s, m, h) = grade_weights(l, bl, ba);
                    assert!((0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&m) && (0.0..=1.0).contains(&h), "{s} {m} {h}");
                    assert!(s + h <= 1.0 + 1e-12, "{s}+{h} > 1 tại l={l} bl={bl} ba={ba}");
                }
            }
            l += 0.01;
        }
        // vùng tối nhất là shadows, sáng nhất là highlights, giữa là midtones
        let (s, _, h) = grade_weights(0.0, 0.5, 0.0);
        assert!(close(s, 1.0, 1e-12) && h == 0.0);
        let (s, _, h) = grade_weights(1.0, 0.5, 0.0);
        assert!(s == 0.0 && close(h, 1.0, 1e-12));
        let (_, m, _) = grade_weights(0.5, 0.5, 0.0);
        assert!(m > 0.99);
        // blending lớn làm shadows lan rộng hơn ngay trên ranh giới
        let cs = 0.5 - GRADE_SPREAD;
        assert!(grade_weights(cs + 0.1, 1.0, 0.0).0 > grade_weights(cs + 0.1, 0.0, 0.0).0);
        // balance dương làm highlights mạnh hơn, âm làm yếu đi (ở L = 0.65, trong vùng chuyển của highlights)
        assert!(grade_weights(0.65, 0.5, 1.0).2 > grade_weights(0.65, 0.5, 0.0).2);
        assert!(grade_weights(0.65, 0.5, -1.0).2 < grade_weights(0.65, 0.5, 0.0).2);
    }

    #[test]
    fn grade_zero_wheels_do_nothing_and_a_wheel_tints_gray_toward_its_hue() {
        let zero = Grade { blending: 0.5, ..Default::default() };
        assert!(zero.is_zero());
        let gray = [0.2, 0.0, 0.0];
        assert_eq!(apply_grade(gray, &zero), gray);
        let g = Grade { shadows: Wheel { hue_deg: 30.0, sat: 1.0, lum: 0.0 }, blending: 0.5, ..Default::default() };
        let o = apply_grade(gray, &g);
        let (c, h) = chroma_hue(o);
        assert!(close(h, 30.0, 1e-9) && c > 0.05, "hue {h}, chroma {c}");
        // chỉ vùng tối bị tô: L = 0.9 gần như không đổi
        let bright = apply_grade([0.9, 0.0, 0.0], &g);
        assert!(chroma_hue(bright).0 < 1e-9);
        // lum của bánh đổi L đúng chiều
        let gl = Grade { highlights: Wheel { hue_deg: 0.0, sat: 0.0, lum: 1.0 }, blending: 0.5, ..Default::default() };
        assert!(apply_grade([0.9, 0.0, 0.0], &gl)[0] > 0.9 && close(apply_grade([0.1, 0.0, 0.0], &gl)[0], 0.1, 1e-9));
    }

    #[test]
    fn apply_color_runs_the_stages_in_order_and_hdr_is_finite() {
        let ops = ColorOps {
            saturation: 0.3,
            vibrance: 0.5,
            hsl: Some(only_band(1, HslBand { hue: 0.2, sat: 0.2, lum: 0.1 })),
            grade: Some(Grade { shadows: Wheel { hue_deg: 200.0, sat: 0.5, lum: -0.2 }, blending: 0.5, ..Default::default() }),
        };
        for rgb in [[0.2, 0.1, 0.05], [8.0, 6.0, 5.0], [0.0, 0.0, 0.0], [-0.05, 0.3, 0.2], [0.01, 0.01, 0.01]] {
            let o = apply_color(rgb, &ops);
            assert!(o.iter().all(|v| v.is_finite()), "{rgb:?} -> {o:?}");
        }
    }
}
