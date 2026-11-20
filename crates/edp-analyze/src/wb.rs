//! Toán cân bằng trắng cho `estimate_wb` (spec GĐ2c, `docs/superpowers/specs/2026-11-13-edp-gd2c-auto-wb-design.md` mục 3.1).
//! `edp-analyze` không phụ thuộc `edp-engine`, nên ma trận Bradford, xấp xỉ Planckian locus (Kim và cộng sự) và `wb_matrix` được SAO từ
//! `edp_engine::reference::wb` và `reference::color`; test `wb_matrix_matches_the_engine_reference` kiểm khớp đến 1e-12 trên một lưới (kelvin, tint).
//! Nguồn số liệu của các hằng số: xem đầu `edp-engine/src/reference/wb.rs`.
type Mat3 = [[f64; 3]; 3];
type Vec3 = [f64; 3];

/// Kelvin mà tại đó thanh cân bằng trắng là "không đổi" (bản sao của `edp_engine::params::WB_REFERENCE_KELVIN`).
pub(crate) const WB_REFERENCE_KELVIN: f64 = 6500.0;
/// Dải hợp lệ của hàm Planckian (bản sao của `WB_MODEL_MIN_KELVIN` và `WB_MODEL_MAX_KELVIN`).
pub(crate) const WB_MODEL_MIN_KELVIN: f64 = 1667.0;
pub(crate) const WB_MODEL_MAX_KELVIN: f64 = 25000.0;
/// |Duv| ứng với tint = ±150 (bản sao của `WB_TINT_DUV_AT_150`).
const WB_TINT_DUV_AT_150: f64 = 0.015;

const BRADFORD: Mat3 = [[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]];
const D65_XY: [f64; 2] = [0.3127, 0.3290];
const BT2020_PRIMARIES: [[f64; 2]; 3] = [[0.708, 0.292], [0.170, 0.797], [0.131, 0.046]];

/// Số lần lặp tối đa của bộ giải, bước tối đa mỗi lần lặp (mired và đơn vị tint), bước sai phân của ma trận Jacobi, và ngưỡng dư để coi là hội tụ.
const SOLVE_MAX_ITER: usize = 60;
const SOLVE_MAX_STEP: f64 = 50.0;
const SOLVE_DIFF_STEP: f64 = 0.5;
const SOLVE_TOLERANCE: f64 = 1e-12;
/// Nghiệm phải nằm trong dải mired của mô hình Planckian và trong khoảng tint của Recipe.
const SOLVE_MAX_ABS_TINT: f64 = 150.0;

fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut o = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    o
}

fn mat_vec(m: &Mat3, v: &Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn mat_inv(m: &Mat3) -> Mat3 {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    let d = 1.0 / det;
    [
        [
            (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * d,
            (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * d,
            (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * d,
        ],
        [
            (m[1][2] * m[2][0] - m[1][0] * m[2][2]) * d,
            (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * d,
            (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * d,
        ],
        [
            (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * d,
            (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * d,
            (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * d,
        ],
    ]
}

fn rec2020_to_xyz() -> Mat3 {
    let col = |xy: [f64; 2]| -> Vec3 { [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]] };
    let (r, g, b) = (col(BT2020_PRIMARIES[0]), col(BT2020_PRIMARIES[1]), col(BT2020_PRIMARIES[2]));
    let m: Mat3 = [[r[0], g[0], b[0]], [r[1], g[1], b[1]], [r[2], g[2], b[2]]];
    let s = mat_vec(&mat_inv(&m), &col(D65_XY));
    [
        [m[0][0] * s[0], m[0][1] * s[1], m[0][2] * s[2]],
        [m[1][0] * s[0], m[1][1] * s[1], m[1][2] * s[2]],
        [m[2][0] * s[0], m[2][1] * s[1], m[2][2] * s[2]],
    ]
}

fn kim_xy(t: f64) -> [f64; 2] {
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

fn xy_to_uv(xy: [f64; 2]) -> [f64; 2] {
    let d = -2.0 * xy[0] + 12.0 * xy[1] + 3.0;
    [4.0 * xy[0] / d, 6.0 * xy[1] / d]
}

fn uv_to_xy(uv: [f64; 2]) -> [f64; 2] {
    let d = 2.0 * uv[0] - 8.0 * uv[1] + 4.0;
    [3.0 * uv[0] / d, 2.0 * uv[1] / d]
}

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

fn white_xy(kelvin: f64, tint: f64) -> [f64; 2] {
    let t = kelvin.clamp(WB_MODEL_MIN_KELVIN, WB_MODEL_MAX_KELVIN);
    let uv = xy_to_uv(kim_xy(t));
    let n = locus_normal_uv(t);
    let duv = tint / 150.0 * WB_TINT_DUV_AT_150;
    uv_to_xy([uv[0] + duv * n[0], uv[1] + duv * n[1]])
}

fn white_xyz(xy: [f64; 2]) -> Vec3 {
    [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]]
}

fn bradford_adapt(src_white_xyz: Vec3, dst_white_xyz: Vec3) -> Mat3 {
    let rs = mat_vec(&BRADFORD, &src_white_xyz);
    let rd = mat_vec(&BRADFORD, &dst_white_xyz);
    let d: Mat3 = [[rd[0] / rs[0], 0.0, 0.0], [0.0, rd[1] / rs[1], 0.0], [0.0, 0.0, rd[2] / rs[2]]];
    mat_mul(&mat_inv(&BRADFORD), &mat_mul(&d, &BRADFORD))
}

/// Ma trận cân bằng trắng trong linear Rec.2020 (bản sao của `edp_engine::reference::wb::wb_matrix`): coi nguồn sáng là (kelvin, tint) rồi đưa về (6500 K, tint 0).
pub(crate) fn wb_matrix(kelvin: f64, tint: f64) -> Mat3 {
    let src = white_xyz(white_xy(kelvin, tint));
    let dst = white_xyz(white_xy(WB_REFERENCE_KELVIN, 0.0));
    let a = bradford_adapt(src, dst);
    let to_xyz = rec2020_to_xyz();
    mat_mul(&mat_inv(&to_xyz), &mat_mul(&a, &to_xyz))
}

/// Dư của phương trình trung tính: `wb_matrix(kelvin, tint) · m` có ba kênh bằng nhau khi cả hai tỷ số `R'/G' − 1` và `B'/G' − 1` bằng 0. Ẩn x = (mired, tint).
fn residual(x: [f64; 2], m: &Vec3) -> [f64; 2] {
    let v = mat_vec(&wb_matrix(1e6 / x[0], x[1]), m);
    [v[0] / v[1] - 1.0, v[2] / v[1] - 1.0]
}

/// Tìm (kelvin, tint) sao cho `wb_matrix(kelvin, tint) · m` là trung tính (ba kênh bằng nhau). Tất định: Newton với ma trận Jacobi sai phân trung tâm,
/// điểm đầu (6500 K, tint 0), tối đa `SOLVE_MAX_ITER` lần, mỗi bước giới hạn `SOLVE_MAX_STEP`. `None` nếu không hội tụ hoặc nghiệm ngoài dải
/// mired của mô hình Planckian (1667 K đến 25000 K) hoặc |tint| > 150.
pub(crate) fn solve_neutral(m: Vec3) -> Option<(f64, f64)> {
    if !(m[1] > 0.0) || !m.iter().all(|v| v.is_finite()) {
        return None;
    }
    let (mired_min, mired_max) = (1e6 / WB_MODEL_MAX_KELVIN, 1e6 / WB_MODEL_MIN_KELVIN);
    let mut x = [1e6 / WB_REFERENCE_KELVIN, 0.0];
    for _ in 0..SOLVE_MAX_ITER {
        let r = residual(x, &m);
        if !(r[0].is_finite() && r[1].is_finite()) {
            return None;
        }
        if r[0].abs() < SOLVE_TOLERANCE && r[1].abs() < SOLVE_TOLERANCE {
            let ok = x[0] >= mired_min && x[0] <= mired_max && x[1].abs() <= SOLVE_MAX_ABS_TINT;
            return if ok { Some((1e6 / x[0], x[1])) } else { None };
        }
        let mut j = [[0.0f64; 2]; 2];
        for c in 0..2 {
            let (mut xp, mut xm) = (x, x);
            xp[c] += SOLVE_DIFF_STEP;
            xm[c] -= SOLVE_DIFF_STEP;
            let (rp, rm) = (residual(xp, &m), residual(xm, &m));
            for row in 0..2 {
                j[row][c] = (rp[row] - rm[row]) / (2.0 * SOLVE_DIFF_STEP);
            }
        }
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        if !(det.abs() > 1e-30) {
            return None;
        }
        let dx = [-(j[1][1] * r[0] - j[0][1] * r[1]) / det, -(-j[1][0] * r[0] + j[0][0] * r[1]) / det];
        x = [x[0] + dx[0].clamp(-SOLVE_MAX_STEP, SOLVE_MAX_STEP), x[1] + dx[1].clamp(-SOLVE_MAX_STEP, SOLVE_MAX_STEP)];
        if !(x[0] > 1.0) {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use edp_engine::reference::wb as engine_wb;

    #[test]
    fn wb_matrix_matches_the_engine_reference() {
        for kelvin in [1667.0, 2000.0, 3200.0, 4500.0, 6500.0, 8000.0, 12000.0, 25000.0, 40000.0] {
            for tint in [-150.0, -40.0, 0.0, 5.0, 75.0, 150.0] {
                let (got, want) = (wb_matrix(kelvin, tint), engine_wb::wb_matrix(kelvin, tint));
                for i in 0..3 {
                    for j in 0..3 {
                        assert!((got[i][j] - want[i][j]).abs() < 1e-12, "kelvin {kelvin} tint {tint} [{i}][{j}]: {} khác {}", got[i][j], want[i][j]);
                    }
                }
            }
        }
    }

    #[test]
    fn solver_inverts_wb_matrix_for_a_known_cast() {
        for (kelvin, tint) in [(4500.0, 20.0), (5200.0, -15.0), (8500.0, 0.0), (6500.0, 0.0), (3500.0, 30.0)] {
            // màu bị ám: trung tính đi qua nghịch đảo của ma trận cân bằng trắng
            let cast = mat_vec(&mat_inv(&wb_matrix(kelvin, tint)), &[0.3, 0.3, 0.3]);
            let (k, t) = solve_neutral(cast).expect("phải có nghiệm");
            assert!((1e6 / k - 1e6 / kelvin).abs() < 1e-6 && (t - tint).abs() < 1e-6, "({kelvin}, {tint}) giải ra ({k}, {t})");
        }
    }

    #[test]
    fn solver_rejects_invalid_input_and_unreachable_casts() {
        assert_eq!(solve_neutral([0.2, 0.0, 0.2]), None);
        assert_eq!(solve_neutral([0.2, f64::NAN, 0.2]), None);
        // gần như chỉ có kênh xanh dương: nghiệm (nếu có) nằm ngoài dải của mô hình
        assert_eq!(solve_neutral([1e-6, 0.2, 5.0]), None);
    }
}
