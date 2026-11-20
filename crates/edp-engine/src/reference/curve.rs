//! Đường cong tone: nội suy monotone cubic (Fritsch-Carlson), dựng thành bảng 1D để dùng chung cho CPU và GPU.
//! Nguồn thuật toán: Fritsch và Carlson (1980); mô tả ở https://en.wikipedia.org/wiki/Monotone_cubic_interpolation
//! Ngoài khoảng [x đầu, x cuối] đường cong giữ giá trị hằng của điểm đầu/cuối (quy ước của GĐ1a).

/// Kích thước bảng 1D (tham số thử của GĐ1a).
pub const CURVE_TABLE_SIZE: usize = 1024;

/// Hàm đường cong chính xác (f64) qua các điểm (x tăng ngặt).
pub fn eval_curve(points: &[[f64; 2]], x: f64) -> f64 {
    let n = points.len();
    assert!(n >= 2);
    let xs: Vec<f64> = points.iter().map(|p| p[0]).collect();
    let ys: Vec<f64> = points.iter().map(|p| p[1]).collect();
    if x <= xs[0] {
        return ys[0];
    }
    if x >= xs[n - 1] {
        return ys[n - 1];
    }
    let h: Vec<f64> = (0..n - 1).map(|k| xs[k + 1] - xs[k]).collect();
    let delta: Vec<f64> = (0..n - 1).map(|k| (ys[k + 1] - ys[k]) / h[k]).collect();
    // tiếp tuyến ban đầu
    let mut m = vec![0.0; n];
    m[0] = delta[0];
    m[n - 1] = delta[n - 2];
    for k in 1..n - 1 {
        m[k] = if delta[k - 1] * delta[k] <= 0.0 { 0.0 } else { (delta[k - 1] + delta[k]) / 2.0 };
    }
    // điều kiện đơn điệu của Fritsch-Carlson
    for k in 0..n - 1 {
        if delta[k] == 0.0 {
            m[k] = 0.0;
            m[k + 1] = 0.0;
        } else {
            let a = m[k] / delta[k];
            let b = m[k + 1] / delta[k];
            let s = a * a + b * b;
            if s > 9.0 {
                let tau = 3.0 / s.sqrt();
                m[k] = tau * a * delta[k];
                m[k + 1] = tau * b * delta[k];
            }
        }
    }
    // tìm đoạn chứa x
    let mut k = 0;
    while k < n - 2 && x >= xs[k + 1] {
        k += 1;
    }
    let t = (x - xs[k]) / h[k];
    let (t2, t3) = (t * t, t * t * t);
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    h00 * ys[k] + h10 * h[k] * m[k] + h01 * ys[k + 1] + h11 * h[k] * m[k + 1]
}

/// Bảng 1D gồm `CURVE_TABLE_SIZE` giá trị tại x = i / (N-1).
pub fn build_table(points: &[[f64; 2]]) -> Vec<f64> {
    (0..CURVE_TABLE_SIZE).map(|i| eval_curve(points, i as f64 / (CURVE_TABLE_SIZE - 1) as f64)).collect()
}

/// Bảng của đường chéo (đường cong "không đổi").
pub fn identity_table() -> Vec<f64> {
    build_table(&[[0.0, 0.0], [1.0, 1.0]])
}

/// Áp bảng lên L (nội suy tuyến tính, tự viết giống shader). Ngoài [0,1] giữ độ dốc 1:
/// kết quả = bảng(clamp(l)) + (l - clamp(l)); không cắt giá trị (color-pipeline.md mục 1.3).
pub fn lookup(table: &[f64], l: f64) -> f64 {
    let n = table.len();
    let c = l.clamp(0.0, 1.0);
    let t = c * (n - 1) as f64;
    let i0 = (t.floor() as usize).min(n - 2);
    let f = t - i0 as f64;
    table[i0] * (1.0 - f) + table[i0 + 1] * f + (l - c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_is_identity() {
        let t = identity_table();
        for i in 0..=200 {
            let x = i as f64 / 200.0;
            assert!((lookup(&t, x) - x).abs() < 1e-9, "x={x}");
        }
    }

    #[test]
    fn passes_through_control_points() {
        let pts = [[0.0, 0.0], [0.25, 0.4], [0.6, 0.55], [1.0, 1.0]];
        for p in pts {
            assert!((eval_curve(&pts, p[0]) - p[1]).abs() < 1e-12, "{p:?}");
        }
    }

    #[test]
    fn is_monotone_for_monotone_data_including_flat_and_steep_segments() {
        let pts = [[0.0, 0.0], [0.1, 0.0], [0.2, 0.9], [0.5, 0.95], [1.0, 1.0]];
        let mut prev = -1.0;
        for i in 0..=2000 {
            let y = eval_curve(&pts, i as f64 / 2000.0);
            assert!(y >= prev - 1e-12, "không đơn điệu tại i={i}: {y} < {prev}");
            prev = y;
        }
    }

    #[test]
    fn constant_outside_the_point_range() {
        let pts = [[0.2, 0.3], [0.8, 0.7]];
        assert_eq!(eval_curve(&pts, 0.0), 0.3);
        assert_eq!(eval_curve(&pts, 1.0), 0.7);
    }

    #[test]
    fn table_lookup_close_to_exact_curve() {
        let pts = [[0.0, 0.0], [0.3, 0.2], [0.7, 0.85], [1.0, 1.0]];
        let t = build_table(&pts);
        for i in 0..=1000 {
            let x = i as f64 / 1000.0;
            assert!((lookup(&t, x) - eval_curve(&pts, x)).abs() < 1e-5, "x={x}");
        }
    }

    #[test]
    fn lookup_keeps_slope_one_outside_unit_interval() {
        let t = build_table(&[[0.0, 0.0], [0.5, 0.7], [1.0, 1.0]]);
        // curve(1) = 1 và curve(0) = 0 => ngoài [0,1] là đường chéo
        assert!((lookup(&t, 1.5) - 1.5).abs() < 1e-9);
        assert!((lookup(&t, -0.25) - (-0.25)).abs() < 1e-9);
        // nếu điểm cuối y=0.9 thì ngoài khoảng dịch 0.9-1.0
        let t2 = build_table(&[[0.0, 0.0], [1.0, 0.9]]);
        assert!((lookup(&t2, 1.5) - (0.9 + 0.5)).abs() < 1e-9);
    }
}
