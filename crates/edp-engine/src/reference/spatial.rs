//! Hiệu ứng lọc không gian (GĐ1d10b, spec mục 2.2 đến 2.4), bản tham chiếu CPU f64. Chạy sau cùng trên ảnh đã render (mã hóa theo đích),
//! theo thứ tự mảng `Recipe.effects`. Mọi tham số tỷ lệ với cạnh dài của ảnh đầy đủ nên tile, xem trước và xuất cho cùng kết quả.
//! Công thức và hằng số là đề xuất của trợ lý (spec GĐ1d10b mục 2.3), chưa hiệu chuẩn.
use super::detail::{blur_radius, gaussian_blur};
use super::effects::hsv_srgb;
use edp_core::effects::FxType;
use edp_core::{ImageBuf, LayerMasks, Mask, Recipe};
use std::f64::consts::SQRT_2;

/// Số mẫu dọc tia sáng (spec mục 2.3).
const RAY_SAMPLES: usize = 24;

/// Ngưỡng tổng trọng số mặt nạ sau làm mờ, dưới ngưỡng thì Blur giữ pixel gốc (tránh chia cho số rất nhỏ). Dùng chung với WGSL.
pub(crate) const NORM_EPS: f64 = 1e-6;

/// Pixel tính bằng f64: [R, G, B] mã hóa.
type Px = [f64; 3];

/// Hiệu ứng không gian đã chuẩn bị. `opacity` và `intensity` là phần (0…1); `radius`, `threshold`, `length`, `x`, `y` giữ đơn vị 0…100 như `Shape`.
/// `color` là HSV→RGB mã hóa trực tiếp, không tuyến tính hóa (spec mục 2.3).
#[derive(Clone, Debug)]
pub struct PreparedSpatial<'a> {
    pub kind: FxType,
    pub opacity: f64,
    pub intensity: f64,
    pub color: [f64; 3],
    pub radius: f64,
    pub threshold: f64,
    pub length: f64,
    pub x: f64,
    pub y: f64,
    pub mask: &'a Mask,
}

/// Chuẩn bị các hiệu ứng không gian đang hoạt động, theo thứ tự mảng. Thiếu mặt nạ `layer:fx-<id>` thì lỗi `LAYER_MASK_MISSING: fx-<id>`.
pub fn prepare_spatial<'a>(recipe: &Recipe, masks: &'a LayerMasks) -> Result<Vec<PreparedSpatial<'a>>, String> {
    let mut out = Vec::new();
    for e in recipe.effects.iter().filter(|e| e.is_active() && e.kind.is_spatial()) {
        let mask = masks.get(&e.mask_key()).ok_or_else(|| format!("LAYER_MASK_MISSING: fx-{}", e.id))?;
        let s = e.shape.filled(e.kind);
        out.push(PreparedSpatial { kind: e.kind, opacity: e.opacity / 100.0, intensity: e.intensity / 100.0, color: hsv_srgb(&e.color), radius: s.radius, threshold: s.threshold, length: s.length, x: s.x, y: s.y, mask });
    }
    Ok(out)
}

/// σ của Gaussian (điểm ảnh): radius/100 · 0,04 · L, tối thiểu 1.
pub(crate) fn sigma_px(radius: f64, long: f64) -> f64 {
    (radius / 100.0 * 0.04 * long).max(1.0)
}

/// Độ dài tia (điểm ảnh): length/100 · 0,12 · L.
pub(crate) fn ray_len_px(length: f64, long: f64) -> f64 {
    length / 100.0 * 0.12 * long
}

/// Halo của một hiệu ứng (điểm ảnh). Chroma: lệch tối đa ở góc ảnh là `√2 · d` (mục 2.4 ghi `d`, thiếu ở góc).
fn halo_of(f: &PreparedSpatial, long: f64) -> u32 {
    match f.kind {
        FxType::Glow | FxType::Soft | FxType::Halation | FxType::Blur => blur_radius(sigma_px(f.radius, long)) as u32,
        FxType::Rays => ray_len_px(f.length, long).ceil() as u32 + 2,
        FxType::Chroma => (SQRT_2 * f.intensity * 0.01 * long).ceil() as u32 + 2,
        _ => 0,
    }
}

/// Halo mỗi phía (điểm ảnh) để tile giống từng bit ảnh đầy đủ. Spec mục 2.4 ghi max; đo cho thấy max sai khi ghép chuỗi
/// (hiệu ứng sau ăn kết quả hiệu ứng trước, nên lề cộng dồn), nên dùng tổng. Tổng lớn hơn hoặc bằng max nên không làm sai kết quả.
pub fn spatial_halo(list: &[PreparedSpatial], long_edge: f64) -> u32 {
    list.iter().map(|f| halo_of(f, long_edge)).sum()
}

/// Hình học của bộ đệm đang xử lý: kích thước bộ đệm, gốc (ox, oy) trong ảnh đầy đủ, cỡ ảnh đầy đủ và cạnh dài.
struct Geo {
    bw: usize,
    bh: usize,
    ox: f64,
    oy: f64,
    fw: f64,
    fh: f64,
    long: f64,
}

/// Tọa độ liên tục (tâm pixel ở số nguyên + 0,5) của pixel `i` trong ảnh đầy đủ.
fn center(g: &Geo, i: usize) -> (f64, f64) {
    (g.ox + (i % g.bw) as f64 + 0.5, g.oy + (i / g.bw) as f64 + 0.5)
}

/// Mặt nạ cuối của hiệu ứng tại pixel `i`, lấy mẫu song tuyến tính tại tọa độ chuẩn hóa của ảnh đầy đủ (như `pixel_base_at`).
fn weight(f: &PreparedSpatial, g: &Geo, i: usize) -> f64 {
    let (gx, gy) = center(g, i);
    f.mask.sample(gx / g.fw, gy / g.fh)
}

fn cl(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

/// Lấy mẫu song tuyến tính của bộ đệm tại tọa độ liên tục (x, y) ảnh đầy đủ; kẹp vào biên bộ đệm (trùng biên ảnh khi bộ đệm chạm biên ảnh).
fn sample(buf: &[Px], g: &Geo, x: f64, y: f64) -> Px {
    let (fx, fy) = (x - g.ox - 0.5, y - g.oy - 0.5);
    let (x0, y0) = (fx.floor(), fy.floor());
    let (tx, ty) = (fx - x0, fy - y0);
    let at = |xi: f64, yi: f64| -> Px {
        let xi = (xi as i64).clamp(0, g.bw as i64 - 1) as usize;
        let yi = (yi as i64).clamp(0, g.bh as i64 - 1) as usize;
        buf[yi * g.bw + xi]
    };
    let (p00, p10, p01, p11) = (at(x0, y0), at(x0 + 1.0, y0), at(x0, y0 + 1.0), at(x0 + 1.0, y0 + 1.0));
    let mut out = [0.0; 3];
    for k in 0..3 {
        let top = p00[k] * (1.0 - tx) + p10[k] * tx;
        let bot = p01[k] * (1.0 - tx) + p11[k] * tx;
        out[k] = top * (1.0 - ty) + bot * ty;
    }
    out
}

/// H(p) = e(p) · h(p): vùng sáng giữ màu, `h` = clamp((Y − t)/(1 − t)), `t` = min(threshold/100, 0,95), Y theo hệ số Rec.709 trên giá trị mã hóa.
fn highlights(e: &[Px], threshold: f64) -> Vec<Px> {
    let t = (threshold / 100.0).min(0.95);
    e.iter()
        .map(|p| {
            let y = 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2];
            let h = ((y - t) / (1.0 - t)).clamp(0.0, 1.0);
            [p[0] * h, p[1] * h, p[2] * h]
        })
        .collect()
}

/// Gaussian tách trục từng kênh (dùng đúng `gaussian_blur` của clarity, kẹp biên bộ đệm).
fn blur_rgb(buf: &[Px], bw: usize, bh: usize, sigma: f64) -> Vec<Px> {
    let mut out = vec![[0.0; 3]; buf.len()];
    for k in 0..3 {
        let plane: Vec<f64> = buf.iter().map(|p| p[k]).collect();
        for (o, v) in out.iter_mut().zip(gaussian_blur(&plane, bw, bh, sigma)) {
            o[k] = v;
        }
    }
    out
}

/// Áp một hiệu ứng không gian lên bộ đệm `e`. `a = opacity · intensity · w`; `a = 0` thì pixel giữ nguyên bit.
fn apply_one(f: &PreparedSpatial, e: &[Px], g: &Geo) -> Vec<Px> {
    let n = g.bw * g.bh;
    let sigma = sigma_px(f.radius, g.long);
    let mut out = e.to_vec();
    let gain = |i: usize| f.opacity * f.intensity * weight(f, g, i);
    match f.kind {
        FxType::Glow | FxType::Halation => {
            let b = blur_rgb(&highlights(e, f.threshold), g.bw, g.bh, sigma);
            for i in 0..n {
                let a = gain(i);
                if a == 0.0 {
                    continue;
                }
                for k in 0..3 {
                    let t = a * f.color[k] * b[i][k];
                    out[i][k] = cl(if f.kind == FxType::Glow { 1.0 - (1.0 - e[i][k]) * (1.0 - t) } else { e[i][k] + t });
                }
            }
        }
        FxType::Soft | FxType::Blur => {
            // Blur: làm mờ chuẩn hóa theo mặt nạ, B = blur(e·m) / blur(m): điểm ảnh ngoài vùng (m ≈ 0) không lem màu vào vùng bị mờ
            // (không có viền sáng quanh người khi mờ nền). Soft giữ nguyên làm mờ toàn ảnh.
            let masked = f.kind == FxType::Blur;
            let wv: Vec<f64> = if masked { (0..n).map(|i| weight(f, g, i)).collect() } else { Vec::new() };
            let (b, bm) = if masked {
                let pre: Vec<Px> = e.iter().zip(&wv).map(|(p, m)| [p[0] * m, p[1] * m, p[2] * m]).collect();
                (blur_rgb(&pre, g.bw, g.bh, sigma), gaussian_blur(&wv, g.bw, g.bh, sigma))
            } else {
                (blur_rgb(e, g.bw, g.bh, sigma), Vec::new())
            };
            for i in 0..n {
                let a = gain(i);
                if a == 0.0 {
                    continue;
                }
                for k in 0..3 {
                    let p = e[i][k];
                    let v = if masked {
                        if bm[i] > NORM_EPS { b[i][k] / bm[i] } else { p }
                    } else {
                        1.0 - (1.0 - p) * (1.0 - b[i][k])
                    };
                    out[i][k] = cl(p * (1.0 - a) + v * a);
                }
            }
        }
        FxType::Rays => {
            let h = highlights(e, f.threshold);
            let lpx = ray_len_px(f.length, g.long);
            let (sx, sy) = (f.x / 100.0 * g.fw, f.y / 100.0 * g.fh);
            let wsum: f64 = (1..=RAY_SAMPLES).map(|s| 1.0 - s as f64 / (RAY_SAMPLES as f64 + 1.0)).sum();
            for i in 0..n {
                let a = gain(i);
                if a == 0.0 {
                    continue;
                }
                let (gx, gy) = center(g, i);
                let (dx, dy) = (sx - gx, sy - gy);
                let dist = (dx * dx + dy * dy).sqrt();
                let (ux, uy) = if dist < 1.0 { (0.0, 0.0) } else { (dx / dist, dy / dist) };
                let mut acc = [0.0f64; 3];
                for s in 1..=RAY_SAMPLES {
                    let t = s as f64 / RAY_SAMPLES as f64;
                    let ws = 1.0 - s as f64 / (RAY_SAMPLES as f64 + 1.0);
                    let hv = sample(&h, g, gx + ux * lpx * t, gy + uy * lpx * t);
                    for k in 0..3 {
                        acc[k] += ws * hv[k];
                    }
                }
                for k in 0..3 {
                    out[i][k] = cl(1.0 - (1.0 - e[i][k]) * (1.0 - a * f.color[k] * acc[k] / wsum));
                }
            }
        }
        FxType::Chroma => {
            // cường độ đã nằm trong độ lệch, nên trộn chỉ nhân opacity · w
            let dist = f.intensity * 0.01 * g.long;
            let kk = dist / (g.long / 2.0);
            for i in 0..n {
                let w = weight(f, g, i);
                if f.opacity * f.intensity * w == 0.0 {
                    continue;
                }
                let aw = f.opacity * w;
                let (gx, gy) = center(g, i);
                let (ox, oy) = ((gx - g.fw / 2.0) * kk, (gy - g.fh / 2.0) * kk);
                let r = sample(e, g, gx + ox, gy + oy)[0];
                let b = sample(e, g, gx - ox, gy - oy)[2];
                let shifted = [r, e[i][1], b];
                for k in 0..3 {
                    out[i][k] = cl(e[i][k] * (1.0 - aw) + shifted[k] * aw);
                }
            }
        }
        // prepare_spatial chỉ đưa các kiểu không gian vào danh sách
        _ => {}
    }
    out
}

/// Áp các hiệu ứng không gian theo thứ tự lên `img`. `img` là phần của ảnh đầy đủ bắt đầu tại `origin`; `full` là cỡ ảnh đầy đủ.
pub fn apply_spatial(list: &[PreparedSpatial], img: &mut ImageBuf, origin: (u32, u32), full: (u32, u32)) {
    if list.is_empty() {
        return;
    }
    let g = Geo { bw: img.width as usize, bh: img.height as usize, ox: origin.0 as f64, oy: origin.1 as f64, fw: full.0 as f64, fh: full.1 as f64, long: full.0.max(full.1) as f64 };
    let mut buf: Vec<Px> = img.data.chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect();
    for f in list {
        buf = apply_one(f, &buf, &g);
    }
    for (dst, p) in img.data.chunks_exact_mut(3).zip(&buf) {
        dst[0] = p[0] as f32;
        dst[1] = p[1] as f32;
        dst[2] = p[2] as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::{render_region_with_masks, render_with_masks, RenderOpts};
    use crate::testutil::noise;

    const SIX: [FxType; 6] = [FxType::Glow, FxType::Soft, FxType::Halation, FxType::Blur, FxType::Rays, FxType::Chroma];

    fn spat(kind: FxType, mask: &Mask) -> PreparedSpatial<'_> {
        PreparedSpatial { kind, opacity: 1.0, intensity: 1.0, color: [1.0, 1.0, 1.0], radius: 30.0, threshold: 60.0, length: 50.0, x: 80.0, y: 15.0, mask }
    }

    fn one(v: f32) -> Mask {
        Mask::new(1, 1, vec![v]).unwrap()
    }

    fn flat(w: u32, h: u32, v: f32) -> ImageBuf {
        ImageBuf::new(w, h, vec![v; (w * h * 3) as usize]).unwrap()
    }

    /// Nền `bg`, ô vuông [x0, x1) × [y0, y1) có giá trị `v`.
    fn block(w: u32, h: u32, bg: f32, (x0, x1, y0, y1): (u32, u32, u32, u32), v: f32) -> ImageBuf {
        let mut img = flat(w, h, bg);
        for y in y0..y1 {
            for x in x0..x1 {
                img.set_pixel(x, y, [v, v, v]);
            }
        }
        img
    }

    fn g1() -> Geo {
        Geo { bw: 1, bh: 1, ox: 0.0, oy: 0.0, fw: 1.0, fh: 1.0, long: 1.0 }
    }

    #[test]
    fn zero_strength_changes_no_bit_for_all_six_kinds() {
        let img = noise(40, 30, 0.0, 1.0, 3);
        let m = one(1.0);
        for k in SIX {
            for (op, it) in [(0.0, 1.0), (1.0, 0.0)] {
                let mut f = spat(k, &m);
                f.opacity = op;
                f.intensity = it;
                let mut out = img.clone();
                apply_spatial(&[f], &mut out, (0, 0), (40, 30));
                assert_eq!(out.data, img.data, "{k:?} opacity={op} intensity={it}");
            }
        }
    }

    #[test]
    fn glow_brightens_next_to_a_highlight_and_leaves_far_dark_pixels() {
        // σ = 0,3·0,04·200 = 2,4, bán kính nhân 8: điểm cách ô sáng 3 px phải sáng thêm; điểm cách 11 px (> 8) không đổi
        let img = block(200, 140, 0.02, (95, 105, 65, 75), 1.0);
        let m = one(1.0);
        let mut out = img.clone();
        apply_spatial(&[spat(FxType::Glow, &m)], &mut out, (0, 0), (200, 140));
        assert!(out.pixel(92, 70)[0] > img.pixel(92, 70)[0] + 1e-3, "{:?}", out.pixel(92, 70));
        for (x, y) in [(84, 70), (20, 70), (20, 10), (180, 130)] {
            for c in 0..3 {
                assert!((out.pixel(x, y)[c] - img.pixel(x, y)[c]).abs() < 1e-6, "({x},{y}) kênh {c}");
            }
        }
    }

    #[test]
    fn blur_with_zero_mask_area_keeps_pixels_bit_identical() {
        let img = noise(40, 20, 0.0, 1.0, 9);
        let m = Mask::new(2, 1, vec![0.0, 1.0]).unwrap();
        let mut out = img.clone();
        apply_spatial(&[spat(FxType::Blur, &m)], &mut out, (0, 0), (40, 20));
        for y in 0..20 {
            for x in 0..10 {
                assert_eq!(out.pixel(x, y), img.pixel(x, y), "({x},{y})");
            }
        }
        assert!((10..40).any(|x| out.pixel(x, 10) != img.pixel(x, 10)));
    }

    #[test]
    fn blur_does_not_bleed_the_masked_out_subject_into_the_blurred_area() {
        // Chủ thể sáng (1,0) ở ô giữa có mặt nạ 0; nền 0,2 có mặt nạ 1. Làm mờ chuẩn hóa: ngay sát chủ thể nền vẫn 0,2 (không viền sáng).
        let (w, h) = (100u32, 60u32);
        let img = block(w, h, 0.2, (40, 60, 20, 40), 1.0);
        let mut md = vec![1.0f32; (w * h) as usize];
        for y in 20..40 {
            for x in 40..60 {
                md[(y * w + x) as usize] = 0.0;
            }
        }
        let m = Mask::new(w, h, md).unwrap();
        let mut f = spat(FxType::Blur, &m);
        f.radius = 100.0; // σ = 1,0 · 0,04 · 100 = 4 px
        let mut out = img.clone();
        apply_spatial(&[f], &mut out, (0, 0), (w, h));
        for (x, y) in [(38, 30), (39, 30), (30, 30), (50, 18), (50, 41), (61, 30)] {
            for c in 0..3 {
                assert!((out.pixel(x, y)[c] - 0.2).abs() < 1e-9, "({x},{y}) kênh {c}: {}", out.pixel(x, y)[c]);
            }
        }
        // chủ thể (mặt nạ 0) giữ nguyên
        assert_eq!(out.pixel(50, 30), img.pixel(50, 30));
    }

    #[test]
    fn chroma_keeps_the_centre_and_flat_grey() {
        let m = one(1.0);
        let img = noise(201, 141, 0.0, 1.0, 4);
        let mut out = img.clone();
        apply_spatial(&[spat(FxType::Chroma, &m)], &mut out, (0, 0), (201, 141));
        for c in 0..3 {
            assert!((out.pixel(100, 70)[c] - img.pixel(100, 70)[c]).abs() < 1e-6, "tâm kênh {c}");
        }
        assert_ne!(out.pixel(2, 2), img.pixel(2, 2));
        let mut grey = flat(60, 40, 0.18);
        apply_spatial(&[spat(FxType::Chroma, &m)], &mut grey, (0, 0), (60, 40));
        for v in grey.data {
            assert!((v - 0.18).abs() < 1e-6, "{v}");
        }
    }

    #[test]
    fn rays_leave_black_alone_and_brighten_towards_a_highlight_near_the_source() {
        // nguồn ở (160, 21); tia dài 12 px. Pixel (146, 28) có đoạn về nguồn chạm ô sáng [150,156) × [25,30)
        let m = one(1.0);
        let black = flat(200, 140, 0.0);
        let mut out = black.clone();
        apply_spatial(&[spat(FxType::Rays, &m)], &mut out, (0, 0), (200, 140));
        assert_eq!(out.data, black.data);
        let img = block(200, 140, 0.0, (150, 156, 25, 30), 1.0);
        let mut o2 = img.clone();
        apply_spatial(&[spat(FxType::Rays, &m)], &mut o2, (0, 0), (200, 140));
        assert!(o2.pixel(146, 28)[0] > 1e-3, "{:?}", o2.pixel(146, 28));
        assert!(o2.pixel(20, 120)[0].abs() < 1e-6);
    }

    #[test]
    fn halation_adds_mostly_the_colour_it_is_given() {
        let img = block(200, 140, 0.3, (95, 105, 65, 75), 1.0);
        let m = one(1.0);
        let mut f = spat(FxType::Halation, &m);
        f.color = [1.0, 0.3, 0.1];
        let mut out = img.clone();
        apply_spatial(&[f], &mut out, (0, 0), (200, 140));
        let (p, e) = (out.pixel(92, 70), img.pixel(92, 70));
        let d = [p[0] - e[0], p[1] - e[1], p[2] - e[2]];
        assert!(d[0] > d[1] && d[1] > d[2] && d[2] > 0.0, "{d:?}");
    }

    #[test]
    fn blur_keeps_a_flat_image() {
        let m = one(1.0);
        let mut out = flat(30, 20, 0.37);
        apply_spatial(&[spat(FxType::Blur, &m)], &mut out, (0, 0), (30, 20));
        for v in out.data {
            assert!((v - 0.37).abs() < 1e-6, "{v}");
        }
    }

    /// Công thức tay trên một pixel (bộ đệm 1×1, mặt nạ 1): screen, cộng và lerp, so ở sai số 1e-12 trên f64.
    #[test]
    fn hand_formulas_match_on_a_single_pixel() {
        let m = one(1.0);
        let y08 = 0.2126 * 0.8 + 0.7152 * 0.8 + 0.0722 * 0.8;
        let hh = 0.8 * y08;
        let c = [1.0, 0.5, 0.25];
        // glow (screen): t = 0 nên h = Y, B = H trên ảnh 1 pixel
        let mut gl = spat(FxType::Glow, &m);
        gl.threshold = 0.0;
        gl.color = c;
        let o = apply_one(&gl, &[[0.8; 3]], &g1())[0];
        for k in 0..3 {
            let want = 1.0 - (1.0 - 0.8) * (1.0 - c[k] * hh);
            assert!((o[k] - want).abs() < 1e-12, "glow kênh {k}: {} vs {want}", o[k]);
        }
        // rays trên 1 pixel: nguồn cách dưới 1 px nên d = 0 và R = H, cùng công thức screen
        let mut ry = spat(FxType::Rays, &m);
        ry.threshold = 0.0;
        ry.color = c;
        let o = apply_one(&ry, &[[0.8; 3]], &g1())[0];
        for k in 0..3 {
            let want = 1.0 - (1.0 - 0.8) * (1.0 - c[k] * hh);
            assert!((o[k] - want).abs() < 1e-12, "rays kênh {k}");
        }
        // halation (cộng, kẹp 1): e = 0,3, H = 0,3·Y(0,3)
        let yy = 0.3 * (0.2126 + 0.7152 + 0.0722);
        let mut ha = spat(FxType::Halation, &m);
        ha.threshold = 0.0;
        ha.color = [0.5, 0.2, 0.1];
        let o = apply_one(&ha, &[[0.3; 3]], &g1())[0];
        for (k, ck) in [0.5f64, 0.2, 0.1].iter().enumerate() {
            let want = (0.3 + ck * 0.3 * yy).min(1.0);
            assert!((o[k] - want).abs() < 1e-12, "halation kênh {k}");
        }
        // soft (lerp với screen): S = 1 − (1 − e)², out = e(1 − a) + S·a với a = 0,5
        let mut sf = spat(FxType::Soft, &m);
        sf.opacity = 0.5;
        let o = apply_one(&sf, &[[0.3; 3]], &g1())[0];
        let s = 1.0 - 0.7 * 0.7;
        assert!((o[0] - (0.3 * 0.5 + s * 0.5)).abs() < 1e-12, "soft {}", o[0]);
        // blur (lerp): B = e trên 1 pixel, nên out = e
        let mut bl = spat(FxType::Blur, &m);
        bl.opacity = 0.5;
        let o = apply_one(&bl, &[[0.3; 3]], &g1())[0];
        assert!((o[0] - 0.3).abs() < 1e-12, "blur {}", o[0]);
    }

    fn fx_json(id: &str, ty: &str, intensity: u32) -> String {
        format!(r#"{{"id":"{id}","type":"{ty}","opacity":100,"intensity":{intensity}}}"#)
    }

    #[test]
    fn region_render_is_the_crop_of_the_full_render_for_every_kind_and_the_stack() {
        let img = noise(200, 140, 0.0, 1.0, 5);
        let m = Mask::new(2, 2, vec![0.2, 0.9, 0.5, 1.0]).unwrap();
        let singles = [("glow", 50), ("soft", 40), ("halation", 50), ("blur", 100), ("rays", 50), ("chroma", 100)];
        let mut sets: Vec<Vec<String>> = singles.iter().enumerate().map(|(i, (ty, it))| vec![fx_json(&format!("k{i}"), ty, *it)]).collect();
        sets.push(singles.iter().enumerate().map(|(i, (ty, it))| fx_json(&format!("s{i}"), ty, *it)).collect());
        for items in sets {
            let r = Recipe::from_json(&format!(r#"{{"effects":[{}]}}"#, items.join(","))).unwrap();
            let masks: LayerMasks = r.effects.iter().map(|e| (e.mask_key(), m.clone())).collect();
            let full = render_with_masks(&r, None, &img, RenderOpts::default(), &masks).unwrap();
            for (x, y, w, h) in [(60, 40, 70, 50), (0, 0, 50, 30), (150, 110, 50, 30)] {
                let part = render_region_with_masks(&r, None, &img, x, y, w, h, RenderOpts::default(), &masks).unwrap();
                for j in 0..h {
                    for i in 0..w {
                        assert_eq!(part.pixel(i, j), full.pixel(x + i, y + j), "{items:?} vùng ({x},{y}) pixel ({i},{j})");
                    }
                }
            }
        }
    }

    #[test]
    fn halo_values_follow_the_formulas() {
        let m = one(1.0);
        // glow radius 30 ở L = 200: σ = 2,4, bán kính nhân 8
        assert_eq!(spatial_halo(&[spat(FxType::Glow, &m)], 200.0), 8);
        // rays length 50 ở L = 200: tia 12 px, halo 14
        assert_eq!(spatial_halo(&[spat(FxType::Rays, &m)], 200.0), 14);
    }
}
