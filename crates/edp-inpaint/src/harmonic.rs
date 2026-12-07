//! Nội suy điều hòa (phương pháp `smooth`, spec GĐ1d15 mục 3 bước 4): nghiệm Laplace trong lỗ với biên là các điểm ngoài lỗ, giải bằng SOR.
//! Tính bằng f64 để khớp `tools/inpaint/harmonic_reference.py` (numpy, cùng thuật toán, cùng thứ tự quét). Tất định.

/// Hệ số SOR (spec mục 3).
pub const OMEGA: f64 = 1.9;
/// Dừng khi thay đổi lớn nhất của một lượt quét nhỏ hơn ngưỡng này (spec mục 3).
pub const TOL: f64 = 1e-4;
/// Số lượt quét tối đa (spec mục 3).
pub const MAX_SWEEPS: usize = 5000;

/// Điền các điểm `hole` của `rgb` (xen kẽ r,g,b; `w × h` điểm) bằng nghiệm điều hòa. Điểm ngoài lỗ giữ nguyên làm biên.
/// Khởi tạo: mọi điểm trong lỗ bằng trung bình các điểm ngoài lỗ kề lỗ (mỗi điểm biên tính một lần). Chỉ quét trong khung bao của lỗ nở 1 px.
// ponytail: quét Gauss-Seidel thuần, không đa lưới; đủ cho ô 512 px. Nâng lên đa lưới nếu vùng lớn làm chậm.
pub fn harmonic_fill(rgb: &mut [f32], w: usize, h: usize, hole: &[bool]) {
    assert_eq!(rgb.len(), w * h * 3, "rgb phải có w*h*3 phần tử");
    assert_eq!(hole.len(), w * h, "hole phải có w*h phần tử");
    let Some((x0, y0, x1, y1)) = bbox(hole, w, h) else {
        return;
    };
    let (bx0, by0) = (x0.saturating_sub(1), y0.saturating_sub(1));
    let (bx1, by1) = ((x1 + 1).min(w - 1), (y1 + 1).min(h - 1));

    let mut v: Vec<f64> = rgb.iter().map(|&x| x as f64).collect();

    // Khởi tạo bằng trung bình biên (điểm ngoài lỗ kề lỗ, mỗi điểm một lần).
    let mut seen = vec![false; w * h];
    let mut sum = [0f64; 3];
    let mut n = 0usize;
    for y in by0..=by1 {
        for x in bx0..=bx1 {
            let i = y * w + x;
            if !hole[i] {
                continue;
            }
            for (nx, ny) in neighbours(x, y, w, h) {
                let j = ny * w + nx;
                if !hole[j] && !seen[j] {
                    seen[j] = true;
                    n += 1;
                    for c in 0..3 {
                        sum[c] += v[j * 3 + c];
                    }
                }
            }
        }
    }
    let mean = if n > 0 { [sum[0] / n as f64, sum[1] / n as f64, sum[2] / n as f64] } else { [0.0; 3] };
    for y in by0..=by1 {
        for x in bx0..=bx1 {
            let i = y * w + x;
            if hole[i] {
                v[i * 3..i * 3 + 3].copy_from_slice(&mean);
            }
        }
    }

    for _ in 0..MAX_SWEEPS {
        let mut max_delta = 0f64;
        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let i = y * w + x;
                if !hole[i] {
                    continue;
                }
                let mut nsum = [0f64; 3];
                let mut cnt = 0usize;
                for (nx, ny) in neighbours(x, y, w, h) {
                    let j = ny * w + nx;
                    for c in 0..3 {
                        nsum[c] += v[j * 3 + c];
                    }
                    cnt += 1;
                }
                for c in 0..3 {
                    let gs = nsum[c] / cnt as f64;
                    let old = v[i * 3 + c];
                    let new = (1.0 - OMEGA) * old + OMEGA * gs;
                    max_delta = max_delta.max((new - old).abs());
                    v[i * 3 + c] = new;
                }
            }
        }
        if max_delta < TOL {
            break;
        }
    }

    for (i, &hv) in hole.iter().enumerate() {
        if hv {
            for c in 0..3 {
                rgb[i * 3 + c] = v[i * 3 + c] as f32;
            }
        }
    }
}

/// Khung bao (x0, y0, x1, y1) với x1, y1 loại trừ của các điểm `true`; `None` nếu không có.
fn bbox(mask: &[bool], w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0usize, 0usize);
    let mut any = false;
    for y in 0..h {
        for x in 0..w {
            if mask[y * w + x] {
                any = true;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    any.then_some((x0, y0, x1, y1))
}

/// Láng giềng 4 hướng nằm trong ảnh, theo thứ tự cố định (trên, dưới, trái, phải).
fn neighbours(x: usize, y: usize, w: usize, h: usize) -> impl Iterator<Item = (usize, usize)> {
    let mut out = [(0usize, 0usize); 4];
    let mut k = 0;
    if y > 0 {
        out[k] = (x, y - 1);
        k += 1;
    }
    if y + 1 < h {
        out[k] = (x, y + 1);
        k += 1;
    }
    if x > 0 {
        out[k] = (x - 1, y);
        k += 1;
    }
    if x + 1 < w {
        out[k] = (x + 1, y);
        k += 1;
    }
    out.into_iter().take(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_field_stays_constant_and_outside_is_untouched() {
        let (w, h) = (8, 6);
        let mut rgb = vec![0.25f32; w * h * 3];
        let mut hole = vec![false; w * h];
        for y in 2..4 {
            for x in 3..6 {
                hole[y * w + x] = true;
                rgb[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&[0.9, 0.1, 0.5]);
            }
        }
        let before = rgb.clone();
        harmonic_fill(&mut rgb, w, h, &hole);
        for i in 0..w * h {
            for c in 0..3 {
                if hole[i] {
                    assert!((rgb[i * 3 + c] - 0.25).abs() < 1e-3);
                } else {
                    assert_eq!(rgb[i * 3 + c].to_bits(), before[i * 3 + c].to_bits());
                }
            }
        }
    }
}
