//! Cân bằng trắng bằng chuyển đổi thích nghi Bradford trong working space (bản tham chiếu f64).
//! Nguồn số liệu (đã đọc 2026-11-09), và cách kiểm:
//! - Xấp xỉ Planckian locus của Kim và cộng sự (CIE 1931 xy, 1667 đến 25000 K): https://en.wikipedia.org/wiki/Planckian_locus
//!   mục "Approximation". Công cụ đọc làm mất dấu mũ và phân số nên các hệ số là suy ra từ chuỗi ký tự; được kiểm bằng
//!   cách so với xấp xỉ độc lập của Krystek (1985, CIE 1960 uv, 1000 đến 15000 K) trên cùng trang: lệch tối đa 2.9e-4 (test).
//! - Chuyển xy và uv (CIE 1960): https://en.wikipedia.org/wiki/CIE_1960_color_space. Duv là khoảng cách có dấu trong (u,v),
//!   dương khi điểm nằm trên locus: https://en.wikipedia.org/wiki/Correlated_color_temperature.
//! - Ma trận Bradford: chín số từ https://en.wikipedia.org/wiki/LMS_color_space (mục "Bradford's spectrally sharpened matrix");
//!   trang mất dấu âm. Dấu được xác định bằng phép thử: trong 2^6 tổ hợp dấu chỉ MỘT tổ hợp tái tạo đúng ma trận D65 sang D50
//!   của W3C CSS Color 4 mục 19 (sai số 2.2e-16); test `bradford_reproduces_w3c_d65_to_d50` giữ phép thử này.
use super::color::*;
use crate::params::*;

/// Ma trận Bradford XYZ -> đáp ứng nón.
pub const BRADFORD: Mat3 = [[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]];

/// Điểm trên Planckian locus (CIE 1931 xy) theo xấp xỉ Kim và cộng sự; `t` bị kẹp vào [1667, 25000] K.
pub fn kim_xy(t: f64) -> [f64; 2] {
    let t = t.clamp(WB_MODEL_MIN_KELVIN, WB_MODEL_MAX_KELVIN);
    let x = if t <= 4000.0 {
        -0.2661239e9 / t.powi(3) - 0.2343580e6 / t.powi(2) + 0.8776956e3 / t + 0.179910
    } else {
        -3.0258469e9 / t.powi(3) + 2.1070379e6 / t.powi(2) + 0.2226347e3 / t + 0.240390
    };
    let y = if t <= 2222.0 {
        -1.1063814 * x.powi(3) - 1.34811020 * x.powi(2) + 2.18555832 * x - 0.20219683
    } else if t <= 4000.0 {
        -0.9549476 * x.powi(3) - 1.37418593 * x.powi(2) + 2.09137015 * x - 0.16748867
    } else {
        3.0817580 * x.powi(3) - 5.87338670 * x.powi(2) + 3.75112997 * x - 0.37001483
    };
    [x, y]
}

pub fn xy_to_uv(xy: [f64; 2]) -> [f64; 2] {
    let d = -2.0 * xy[0] + 12.0 * xy[1] + 3.0;
    [4.0 * xy[0] / d, 6.0 * xy[1] / d]
}

pub fn uv_to_xy(uv: [f64; 2]) -> [f64; 2] {
    let d = 2.0 * uv[0] - 8.0 * uv[1] + 4.0;
    [3.0 * uv[0] / d, 2.0 * uv[1] / d]
}

/// Pháp tuyến đơn vị của locus trong (u,v) tại nhiệt độ `t`, hướng lên (v tăng).
fn locus_normal_uv(t: f64) -> [f64; 2] {
    let delta = 10.0;
    let a = xy_to_uv(kim_xy((t - delta).max(WB_MODEL_MIN_KELVIN)));
    let b = xy_to_uv(kim_xy((t + delta).min(WB_MODEL_MAX_KELVIN)));
    let (tu, tv) = (b[0] - a[0], b[1] - a[1]);
    let len = (tu * tu + tv * tv).sqrt();
    let (mut nu, mut nv) = (-tv / len, tu / len);
    if nv < 0.0 {
        nu = -nu;
        nv = -nv;
    }
    [nu, nv]
}

/// Điểm trắng (CIE 1931 xy) cho kelvin và tint. Kelvin bị kẹp vào dải của mô hình; tint dịch theo pháp tuyến
/// của locus một khoảng Duv = tint/150 * WB_TINT_DUV_AT_150 (dương = phía trên locus = ngả xanh lá).
pub fn white_xy(kelvin: f64, tint: f64) -> [f64; 2] {
    let t = kelvin.clamp(WB_MODEL_MIN_KELVIN, WB_MODEL_MAX_KELVIN);
    let uv = xy_to_uv(kim_xy(t));
    let n = locus_normal_uv(t);
    let duv = tint / 150.0 * WB_TINT_DUV_AT_150;
    uv_to_xy([uv[0] + duv * n[0], uv[1] + duv * n[1]])
}

/// XYZ của điểm trắng với Y = 1.
pub fn white_xyz(xy: [f64; 2]) -> Vec3 {
    [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]]
}

/// Ma trận thích nghi Bradford XYZ -> XYZ từ điểm trắng nguồn sang điểm trắng đích.
pub fn bradford_adapt(src_white_xyz: Vec3, dst_white_xyz: Vec3) -> Mat3 {
    let rs = mat_vec(&BRADFORD, &src_white_xyz);
    let rd = mat_vec(&BRADFORD, &dst_white_xyz);
    let d: Mat3 = [[rd[0] / rs[0], 0.0, 0.0], [0.0, rd[1] / rs[1], 0.0], [0.0, 0.0, rd[2] / rs[2]]];
    mat_mul(&mat_inv(&BRADFORD), &mat_mul(&d, &BRADFORD))
}

/// Ma trận cân bằng trắng trong linear Rec.2020: coi nguồn sáng là (kelvin, tint) rồi đưa về điểm trắng
/// của kelvin 6500, tint 0 (thanh tương đối). Kelvin thấp làm ảnh xanh hơn, kelvin cao làm ảnh ấm hơn.
pub fn wb_matrix(kelvin: f64, tint: f64) -> Mat3 {
    let src = white_xyz(white_xy(kelvin, tint));
    let dst = white_xyz(white_xy(WB_REFERENCE_KELVIN, 0.0));
    let a = bradford_adapt(src, dst);
    let to_xyz = rec2020_to_xyz();
    mat_mul(&mat_inv(&to_xyz), &mat_mul(&a, &to_xyz))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    fn krystek_uv(t: f64) -> [f64; 2] {
        [
            (0.860117757 + 1.54118254e-4 * t + 1.28641212e-7 * t * t) / (1.0 + 8.42420235e-4 * t + 7.08145163e-7 * t * t),
            (0.317398726 + 4.22806245e-5 * t + 4.20481691e-8 * t * t) / (1.0 - 2.89741816e-5 * t + 1.61456053e-7 * t * t),
        ]
    }

    #[test]
    fn bradford_reproduces_w3c_d65_to_d50() {
        // W3C CSS Color 4 mục 19, D65_to_D50 (số thập phân như tóm tắt của công cụ đọc, chưa đối chiếu văn bản gốc;
        // khớp 2.2e-16 với ma trận Bradford 4 chữ số là bằng chứng đủ mạnh cho cả hai).
        let w3c: Mat3 = [
            [1.0479297925449969, 0.022946870601609652, -0.05019226628920524],
            [0.02962780877005599, 0.9904344267538799, -0.017073799063418826],
            [-0.009243040646204504, 0.015055191490298152, 0.7518742814281371],
        ];
        let a = bradford_adapt(white_xyz([0.3127, 0.3290]), white_xyz([0.3457, 0.3585]));
        for i in 0..3 {
            for j in 0..3 {
                assert!(close(a[i][j], w3c[i][j], 1e-12), "[{i}][{j}] {} vs {}", a[i][j], w3c[i][j]);
            }
        }
    }

    #[test]
    fn kim_agrees_with_krystek_in_uv() {
        let mut worst = 0.0f64;
        let mut t = 2000.0;
        while t <= 15000.0 {
            let k = xy_to_uv(kim_xy(t));
            let s = krystek_uv(t);
            worst = worst.max((k[0] - s[0]).abs()).max((k[1] - s[1]).abs());
            t += 50.0;
        }
        assert!(worst < 4e-4, "lệch uv tối đa {worst}");
    }

    #[test]
    fn kim_is_continuous_at_range_joins_and_clamps_outside() {
        for t in [2222.0, 4000.0] {
            let (a, b) = (kim_xy(t - 1e-9), kim_xy(t + 1e-9));
            assert!(close(a[0], b[0], 1e-4) && close(a[1], b[1], 1e-4), "gián đoạn tại {t}");
        }
        assert_eq!(kim_xy(50000.0), kim_xy(25000.0));
        assert_eq!(kim_xy(1000.0), kim_xy(1667.0));
        let hot = kim_xy(25000.0);
        // giới hạn T -> vô cùng theo trang nguồn là (0.2399, 0.2340); 25000 K phải gần nhưng chưa tới
        assert!(hot[0] > 0.2399 && hot[0] < 0.26 && hot[1] > 0.2340 && hot[1] < 0.26, "{hot:?}");
    }

    #[test]
    fn xy_uv_roundtrip() {
        for xy in [[0.3127, 0.3290], [0.5, 0.4], [0.25, 0.25]] {
            let back = uv_to_xy(xy_to_uv(xy));
            assert!(close(back[0], xy[0], 1e-12) && close(back[1], xy[1], 1e-12));
        }
    }

    #[test]
    fn tint_moves_along_the_normal_by_the_stated_duv_and_upward_for_positive() {
        for t in [2000.0, 4500.0, 6500.0, 12000.0, 25000.0] {
            let on = xy_to_uv(white_xy(t, 0.0));
            let up = xy_to_uv(white_xy(t, 150.0));
            let down = xy_to_uv(white_xy(t, -150.0));
            let dist = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
            assert!(close(dist(on, up), WB_TINT_DUV_AT_150, 1e-12), "T={t}");
            assert!(close(dist(on, down), WB_TINT_DUV_AT_150, 1e-12), "T={t}");
            assert!(up[1] > on[1] && down[1] < on[1], "T={t}: dương phải ở phía trên locus");
        }
    }

    #[test]
    fn reference_setting_is_identity() {
        let m = wb_matrix(6500.0, 0.0);
        for i in 0..3 {
            for j in 0..3 {
                assert!(close(m[i][j], if i == j { 1.0 } else { 0.0 }, 1e-12), "[{i}][{j}] {}", m[i][j]);
            }
        }
    }

    #[test]
    fn source_white_maps_exactly_to_destination_white() {
        for (k, tint) in [(3000.0, 0.0), (4500.0, 75.0), (12000.0, -100.0), (2000.0, 150.0), (25000.0, -150.0)] {
            let src = white_xyz(white_xy(k, tint));
            let dst = white_xyz(white_xy(WB_REFERENCE_KELVIN, 0.0));
            let a = bradford_adapt(src, dst);
            let got = mat_vec(&a, &src);
            for c in 0..3 {
                assert!(close(got[c], dst[c], 1e-12), "k={k} tint={tint} kênh {c}");
            }
            // cùng điều đó trong linear Rec.2020
            let to_xyz = rec2020_to_xyz();
            let src_rgb = mat_vec(&mat_inv(&to_xyz), &src);
            let dst_rgb = mat_vec(&mat_inv(&to_xyz), &dst);
            let m = wb_matrix(k, tint);
            let got_rgb = mat_vec(&m, &src_rgb);
            for c in 0..3 {
                assert!(close(got_rgb[c], dst_rgb[c], 1e-12), "k={k} tint={tint} rgb kênh {c}");
            }
        }
    }

    #[test]
    fn directions_are_as_specified() {
        let gray = [1.0, 1.0, 1.0];
        let cool = mat_vec(&wb_matrix(3000.0, 0.0), &gray); // nguồn sáng ngả cam được bù: xanh hơn
        assert!(cool[2] > cool[0], "kelvin thấp phải xanh hơn: {cool:?}");
        let warm = mat_vec(&wb_matrix(12000.0, 0.0), &gray); // nguồn sáng ngả xanh được bù: ấm hơn
        assert!(warm[0] > warm[2], "kelvin cao phải ấm hơn: {warm:?}");
        let magenta = mat_vec(&wb_matrix(6500.0, 150.0), &gray);
        assert!(magenta[1] < magenta[0] && magenta[1] < magenta[2], "tint dương phải về magenta: {magenta:?}");
        let green = mat_vec(&wb_matrix(6500.0, -150.0), &gray);
        assert!(green[1] > green[0] && green[1] > green[2], "tint âm phải về xanh lá: {green:?}");
    }

    #[test]
    fn kelvin_above_model_limit_equals_the_limit() {
        let (a, b) = (wb_matrix(25000.0, 20.0), wb_matrix(50000.0, 20.0));
        for i in 0..3 {
            for j in 0..3 {
                assert_eq!(a[i][j], b[i][j]);
            }
        }
    }
}
