//! GĐ1d22a: hình học ảnh (xoay 90°, chỉnh nghiêng, cắt khung). Spec: docs/superpowers/specs/2026-11-26-edp-gd1d22-crop-rotate-design.md mục 1 đến 3.
//! CPU thuần, không phụ thuộc mới, build được wasm32. Tham chiếu numpy: tools/geometry/geometry_reference.py.
use serde::{Deserialize, Serialize};

use crate::image::ImageBuf;
use crate::recipe::{clamp_field, ClampedField};

/// Dung sai kiểm khung (điểm ảnh).
const TOL: f64 = 1e-9;
/// Cỡ khung tối thiểu sau kẹp (tỷ lệ): tránh khung bằng 0.
const MIN_SIZE: f64 = 1e-3;
const MAX_ANGLE: f64 = 45.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    /// Số bước xoay 90° theo chiều kim đồng hồ, 0..3.
    #[serde(default)]
    pub rotate90: u8,
    /// Chỉnh nghiêng, độ, [−45, 45]; dương là theo chiều kim đồng hồ.
    #[serde(default)]
    pub angle: f64,
    /// Khung cắt song song trục trong hệ sau rotate90, chuẩn hóa theo W', H'. Vắng thì là toàn khung.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<Crop>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crop {
    pub cx: f64,
    pub cy: f64,
    pub w: f64,
    pub h: f64,
}

impl Crop {
    fn is_full(&self) -> bool {
        self.cx == 0.5 && self.cy == 0.5 && self.w == 1.0 && self.h == 1.0
    }
}

fn rotated_dims(k: u8, w: u32, h: u32) -> (u32, u32) {
    if k % 2 == 1 {
        (h, w)
    } else {
        (w, h)
    }
}

/// Nửa cạnh khung cắt (điểm ảnh) khi thu nhỏ với hệ số `s`.
fn half_extents(c: &Crop, wp: f64, hp: f64, s: f64) -> (f64, f64) {
    (s * c.w * wp / 2.0, s * c.h * hp / 2.0)
}

/// Bốn góc khung tâm `pc`, nửa cạnh (hw, hh) có nằm trọn trong ảnh đã xoay nghiêng không.
/// S' = C + R(−θ)(P − C), R(−θ) = [[c, s], [−s, c]].
fn inside(theta: f64, wp: f64, hp: f64, pc: (f64, f64), hw: f64, hh: f64) -> bool {
    let (sn, cs) = theta.sin_cos();
    let (cx, cy) = (wp / 2.0, hp / 2.0);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let dx = pc.0 + sx * hw - cx;
        let dy = pc.1 + sy * hh - cy;
        let x = cx + cs * dx + sn * dy;
        let y = cy - sn * dx + cs * dy;
        if x < -TOL || x > wp + TOL || y < -TOL || y > hp + TOL {
            return false;
        }
    }
    true
}

impl Geometry {
    /// Không đổi ảnh: không xoay, không nghiêng, khung là toàn khung.
    pub fn is_identity(&self) -> bool {
        self.rotate90 == 0 && self.angle == 0.0 && self.crop.map_or(true, |c| c.is_full())
    }

    /// Kiểm khoảng giá trị (không cần kích thước ảnh). Việc khung có lòi ra ngoài ảnh đã xoay phụ thuộc
    /// kích thước ảnh nên kiểm bằng `fits` và được đưa về hợp lệ bằng `fit_crop` khi render.
    pub fn validate(&self) -> Result<(), String> {
        if self.rotate90 > 3 {
            return Err(format!("geometry.rotate90 {} ngoài {{0, 1, 2, 3}}", self.rotate90));
        }
        if !self.angle.is_finite() || self.angle.abs() > MAX_ANGLE {
            return Err(format!("geometry.angle {} ngoài [-45, 45]", self.angle));
        }
        if let Some(c) = self.crop {
            for (name, v) in [("cx", c.cx), ("cy", c.cy)] {
                if !v.is_finite() {
                    return Err(format!("geometry.crop.{name} {v} không hữu hạn"));
                }
            }
            for (name, v) in [("w", c.w), ("h", c.h)] {
                if !(v > 0.0 && v <= 1.0) {
                    return Err(format!("geometry.crop.{name} {v} ngoài (0, 1]"));
                }
            }
        }
        Ok(())
    }

    /// Khung cắt có nằm trọn trong ảnh đã xoay nghiêng (kích thước ảnh gốc `w`×`h`) không.
    pub fn fits(&self, w: u32, h: u32) -> bool {
        let Some(c) = self.crop else { return true };
        let (wp, hp) = rotated_dims(self.rotate90 % 4, w, h);
        let (wp, hp) = (f64::from(wp), f64::from(hp));
        let (hw, hh) = half_extents(&c, wp, hp, 1.0);
        inside(self.angle.to_radians(), wp, hp, (c.cx * wp, c.cy * hp), hw, hh)
    }
}

/// Kẹp các trường số của hình học vào khoảng (gọi từ `Recipe::clamp_to_ranges`). Không kẹp khung theo ảnh.
pub(crate) fn clamp_geometry(g: &mut Geometry, out: &mut Vec<ClampedField>) {
    clamp_field("geometry.angle", &mut g.angle, -MAX_ANGLE, MAX_ANGLE, 0.0, out);
    if let Some(c) = &mut g.crop {
        clamp_field("geometry.crop.cx", &mut c.cx, 0.0, 1.0, 0.5, out);
        clamp_field("geometry.crop.cy", &mut c.cy, 0.0, 1.0, 0.5, out);
        clamp_field("geometry.crop.w", &mut c.w, MIN_SIZE, 1.0, 1.0, out);
        clamp_field("geometry.crop.h", &mut c.h, MIN_SIZE, 1.0, 1.0, out);
    }
}

/// Đưa khung về vừa trong ảnh `w`×`h`: thu nhỏ quanh tâm đến hệ số lớn nhất vừa cho 4 góc; nếu tâm nằm
/// ngoài vùng hợp lệ thì dịch tâm về phía tâm ảnh trước. Khung đã vừa thì trả về đúng giá trị cũ. Tất định.
pub fn fit_crop(g: &Geometry, w: u32, h: u32) -> Geometry {
    let Some(c) = g.crop else { return g.clone() };
    let (wp, hp) = rotated_dims(g.rotate90 % 4, w, h);
    let (wp, hp) = (f64::from(wp), f64::from(hp));
    let theta = g.angle.to_radians();
    let ok = |p: (f64, f64), s: f64| {
        let (hw, hh) = half_extents(&c, wp, hp, s);
        inside(theta, wp, hp, p, hw, hh)
    };
    let p0 = (c.cx * wp, c.cy * hp);
    if ok(p0, 1.0) {
        return g.clone();
    }
    let center = (wp / 2.0, hp / 2.0);
    let mut pc = p0;
    if !ok(pc, 0.0) {
        // Bisection: t lớn nhất để C + t(P0 − C) vào vùng hợp lệ (C luôn hợp lệ, vùng lồi).
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if ok((center.0 + mid * (p0.0 - center.0), center.1 + mid * (p0.1 - center.1)), 0.0) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        pc = (center.0 + lo * (p0.0 - center.0), center.1 + lo * (p0.1 - center.1));
    }
    let shrink = |p: (f64, f64)| {
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if ok(p, mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    };
    let mut s = shrink(pc);
    if s < MIN_SIZE {
        pc = center;
        s = shrink(pc);
    }
    Geometry { rotate90: g.rotate90, angle: g.angle, crop: Some(Crop { cx: pc.0 / wp, cy: pc.1 / hp, w: c.w * s, h: c.h * s }) }
}

/// Kích thước đầu ra (điểm ảnh) cho ảnh `w`×`h`: `max(1, round(w'·W'))` với `round` là floor(x + 0,5).
pub fn output_size(g: &Geometry, w: u32, h: u32) -> (u32, u32) {
    let (wp, hp) = rotated_dims(g.rotate90 % 4, w, h);
    match g.crop {
        None => (wp, hp),
        Some(c) => (
            ((c.w * f64::from(wp)) + 0.5).floor().max(1.0) as u32,
            ((c.h * f64::from(hp)) + 0.5).floor().max(1.0) as u32,
        ),
    }
}

/// Điểm trong hệ sau rotate90 (liên tục) về tọa độ liên tục của ảnh gốc `w`×`h`.
fn frame_to_src(k: u8, w: f64, h: f64, x: f64, y: f64) -> (f64, f64) {
    match k {
        0 => (x, y),
        1 => (y, h - x),
        2 => (w - x, h - y),
        _ => (w - y, x),
    }
}

/// Catmull-Rom (cubic convolution, a = −0,5).
fn cubic(x: f64) -> f64 {
    const A: f64 = -0.5;
    let x = x.abs();
    if x <= 1.0 {
        (A + 2.0) * x * x * x - (A + 3.0) * x * x + 1.0
    } else if x < 2.0 {
        A * x * x * x - 5.0 * A * x * x + 8.0 * A * x - 4.0 * A
    } else {
        0.0
    }
}

fn weights(d: f64) -> [f64; 4] {
    [cubic(d + 1.0), cubic(d), cubic(1.0 - d), cubic(2.0 - d)]
}

/// Lấy mẫu bicubic tại (x, y) trong tọa độ chỉ số (tâm ô = số nguyên), kẹp chỉ số ở biên, kẹp giá trị [0, 1].
fn sample(img: &ImageBuf, x: f64, y: f64) -> [f32; 3] {
    let (w, h) = (img.width as i64, img.height as i64);
    let (x0, y0) = (x.floor(), y.floor());
    let wx = weights(x - x0);
    let wy = weights(y - y0);
    let mut out = [0f32; 3];
    for (c, o) in out.iter_mut().enumerate() {
        let mut acc = 0.0f64;
        for (m, wyv) in wy.iter().enumerate() {
            let yy = (y0 as i64 - 1 + m as i64).clamp(0, h - 1);
            for (n, wxv) in wx.iter().enumerate() {
                let xx = (x0 as i64 - 1 + n as i64).clamp(0, w - 1);
                acc += wyv * wxv * f64::from(img.data[(yy * w + xx) as usize * 3 + c]);
            }
        }
        *o = acc.clamp(0.0, 1.0) as f32;
    }
    out
}

/// Áp hình học lên ảnh (sau khi render, trước khi mã hóa). Khung nên đã qua `fit_crop` (ngược lại mẫu ở biên bị kẹp).
/// `angle == 0`: đường nhanh, sao chép điểm nguyên (không nội suy). Khác: Catmull-Rom.
pub fn apply_geometry(img: &ImageBuf, g: &Geometry) -> ImageBuf {
    let k = g.rotate90 % 4;
    let (w, h) = (img.width, img.height);
    let (wf, hf) = (f64::from(w), f64::from(h));
    let (wp, hp) = rotated_dims(k, w, h);
    let (fw, fh) = (f64::from(wp), f64::from(hp));
    let (ow, oh) = output_size(g, w, h);
    let c = g.crop.unwrap_or(Crop { cx: 0.5, cy: 0.5, w: 1.0, h: 1.0 });
    let mut data = Vec::with_capacity(ow as usize * oh as usize * 3);
    if g.angle == 0.0 {
        let x0 = (((c.cx * fw) - f64::from(ow) / 2.0) + 0.5).floor() as i64;
        let y0 = (((c.cy * fh) - f64::from(oh) / 2.0) + 0.5).floor() as i64;
        let x0 = x0.clamp(0, (i64::from(wp) - i64::from(ow)).max(0));
        let y0 = y0.clamp(0, (i64::from(hp) - i64::from(oh)).max(0));
        for j in 0..oh {
            for i in 0..ow {
                let (sx, sy) = frame_to_src(k, wf, hf, (x0 + i64::from(i)) as f64 + 0.5, (y0 + i64::from(j)) as f64 + 0.5);
                let idx = (sy.floor() as usize * img.width as usize + sx.floor() as usize) * 3;
                data.extend_from_slice(&img.data[idx..idx + 3]);
            }
        }
    } else {
        let (sn, cs) = g.angle.to_radians().sin_cos();
        let (ccx, ccy) = (fw / 2.0, fh / 2.0);
        for j in 0..oh {
            let v = f64::from(j) + 0.5;
            for i in 0..ow {
                let u = f64::from(i) + 0.5;
                let px = c.cx * fw + (u - f64::from(ow) / 2.0);
                let py = c.cy * fh + (v - f64::from(oh) / 2.0);
                let (dx, dy) = (px - ccx, py - ccy);
                let sxp = ccx + cs * dx + sn * dy;
                let syp = ccy - sn * dx + cs * dy;
                let (sx, sy) = frame_to_src(k, wf, hf, sxp, syp);
                data.extend_from_slice(&sample(img, sx - 0.5, sy - 0.5));
            }
        }
    }
    ImageBuf { width: ow, height: oh, data }
}

/// Áp hình học của Recipe lên ảnh đã render (khung được đưa về vừa trước). Không có hoặc đồng nhất thì trả `img` nguyên.
pub fn apply_recipe_geometry(img: ImageBuf, g: Option<&Geometry>) -> ImageBuf {
    match g {
        Some(g) if !g.is_identity() => apply_geometry(&img, &fit_crop(g, img.width, img.height)),
        _ => img,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient(w: u32, h: u32) -> ImageBuf {
        let mut d = Vec::new();
        for y in 0..h {
            for x in 0..w {
                d.extend_from_slice(&[x as f32 / w as f32, y as f32 / h as f32, 0.5]);
            }
        }
        ImageBuf::new(w, h, d).unwrap()
    }

    #[test]
    fn validate_rejects_bad_values_and_accepts_bounds() {
        let ok = Geometry { rotate90: 3, angle: -45.0, crop: Some(Crop { cx: 0.1, cy: 0.9, w: 1.0, h: 0.001 }) };
        assert!(ok.validate().is_ok());
        assert!(Geometry { rotate90: 4, ..Default::default() }.validate().is_err());
        assert!(Geometry { angle: 45.5, ..Default::default() }.validate().is_err());
        assert!(Geometry { angle: f64::NAN, ..Default::default() }.validate().is_err());
        assert!(Geometry { crop: Some(Crop { cx: 0.5, cy: 0.5, w: 0.0, h: 1.0 }), ..Default::default() }.validate().is_err());
        assert!(Geometry { crop: Some(Crop { cx: 0.5, cy: 0.5, w: 1.2, h: 1.0 }), ..Default::default() }.validate().is_err());
    }

    #[test]
    fn identity_and_output_size() {
        assert!(Geometry::default().is_identity());
        assert!(Geometry { crop: Some(Crop { cx: 0.5, cy: 0.5, w: 1.0, h: 1.0 }), ..Default::default() }.is_identity());
        assert_eq!(output_size(&Geometry { rotate90: 1, ..Default::default() }, 6000, 4000), (4000, 6000));
        let g = Geometry { rotate90: 0, angle: 0.0, crop: Some(Crop { cx: 0.5, cy: 0.5, w: 0.8, h: 1.0 }) };
        assert_eq!(output_size(&g, 6000, 4000), (4800, 4000));
    }

    #[test]
    fn fit_crop_makes_fitting_crop_and_keeps_fitting_ones() {
        let fitting = Geometry { rotate90: 0, angle: 0.0, crop: Some(Crop { cx: 0.5, cy: 0.5, w: 0.5, h: 0.5 }) };
        assert_eq!(fit_crop(&fitting, 600, 400), fitting);
        let bad = Geometry { rotate90: 0, angle: 30.0, crop: Some(Crop { cx: 0.5, cy: 0.5, w: 1.0, h: 1.0 }) };
        assert!(!bad.fits(600, 400));
        let fixed = fit_crop(&bad, 600, 400);
        assert!(fixed.fits(600, 400));
        let c = fixed.crop.unwrap();
        assert!(c.w < 1.0 && c.w > 0.3);
        // Tâm lệch xa: vẫn vừa sau khi dịch tâm.
        let far = Geometry { rotate90: 1, angle: -40.0, crop: Some(Crop { cx: 0.05, cy: 0.95, w: 0.9, h: 0.9 }) };
        assert!(fit_crop(&far, 600, 400).fits(600, 400));
    }

    #[test]
    fn rotate90_is_exact_permutation() {
        let img = gradient(7, 5);
        for k in 0..4u8 {
            let out = apply_geometry(&img, &Geometry { rotate90: k, ..Default::default() });
            let (ow, oh) = if k % 2 == 1 { (5, 7) } else { (7, 5) };
            assert_eq!((out.width, out.height), (ow, oh));
            // k = 1 (cùng chiều kim đồng hồ): điểm (i, j) của ảnh mới = điểm (j, H−1−i) của ảnh gốc.
            if k == 1 {
                for j in 0..oh {
                    for i in 0..ow {
                        let src = ((img.height - 1 - i) * img.width + j) as usize * 3;
                        let dst = ((j * ow + i) * 3) as usize;
                        assert_eq!(&out.data[dst..dst + 3], &img.data[src..src + 3]);
                    }
                }
            }
        }
    }

    #[test]
    fn fast_path_is_exact_copy_of_crop() {
        let img = gradient(20, 12);
        let g = Geometry { rotate90: 0, angle: 0.0, crop: Some(Crop { cx: 0.25, cy: 0.5, w: 0.5, h: 0.5 }) };
        let out = apply_geometry(&img, &g);
        assert_eq!((out.width, out.height), (10, 6));
        // Khung: x0 = round(0.25·20 − 5) = 0, y0 = round(6 − 3) = 3.
        for j in 0..6usize {
            for i in 0..10usize {
                let s = ((j + 3) * 20 + i) * 3;
                assert_eq!(&out.data[(j * 10 + i) * 3..(j * 10 + i) * 3 + 3], &img.data[s..s + 3]);
            }
        }
    }

    #[test]
    fn identity_is_exact_copy() {
        let img = gradient(9, 6);
        let out = apply_geometry(&img, &Geometry::default());
        assert_eq!(out, img);
    }
}
