//! Hiệu ứng ánh sáng (GĐ1d10a, spec mục 2, 3.6, 4), bản tham chiếu CPU f64. Áp ngay sau các lớp vùng, theo thứ tự mảng `Recipe.effects`.
//! Mặt nạ cuối `layer:fx-<id>` (hình dạng × vùng giới hạn, do `edp_core::mask_resolve` dựng) đã gồm hình dạng; engine nhân thêm `opacity·intensity`:
//! `aw = a·m(u, v)` với `a = opacity/100 · intensity/100`. `aw = 0` thì bỏ qua (điểm ảnh không đổi).
//! Hạt (`grain`): `aw = a·m` với `a = 0,3 · amount/100 · opacity/100`, `rgb *= 1 + aw · n · (0,3 + 0,7·mt)`; `n` từ `grain_noise` (cài giống hệt ở WGSL).
use super::color::*;
use edp_core::effects::{Blend, FxType, FOLLOW_HI, FOLLOW_LO, LIGHT_GAIN, RELIGHT_GAIN};
use edp_core::{EffectColor, LayerMasks, Mask, Recipe};

/// Một hiệu ứng đã chuẩn bị. `kind`: 0 add, 1 screen, 2 normal, 3 multiply, 4 relight, 5 grain (cùng mã trong WGSL).
#[derive(Clone, Debug)]
pub struct PreparedFx<'a> {
    pub kind: u32,
    /// Hằng số nhân với mặt nạ (xem đầu tệp).
    pub a: f64,
    /// Màu sơn tuyến tính Rec.2020 (không dùng cho grain).
    pub color: Vec3,
    /// Số ô theo cạnh dài của hạt (chỉ grain), `N = 2200 − 2000·size/100`.
    pub grain_n: f64,
    /// Luma tuyến tính Rec.2020 (hàng Y của `rec2020_to_xyz`), dùng cho grain.
    pub luma: Vec3,
    /// Cổng `follow` = s/100 (0 nếu tắt hoặc là grain); xem `apply_effects`.
    pub follow: f64,
    pub mask: &'a Mask,
}

/// `HSV(hue, sat, value/100)` thành sRGB mã hóa trong [0, 1] (`hue` 0…360, `sat` và `value` 0…100). Dùng chung cho hiệu ứng điểm ảnh và không gian (GĐ1d10b).
pub fn hsv_srgb(c: &EffectColor) -> [f64; 3] {
    let (h, s, v) = (c.hue.rem_euclid(360.0), c.sat / 100.0, c.value / 100.0);
    let hp = h / 60.0;
    let i = hp.floor();
    let f = hp - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i as i64 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

/// Màu sơn tuyến tính Rec.2020 của `HSV(hue, sat, value/100)`. Đổi qua sRGB mã hóa rồi tuyến tính hóa.
pub fn effect_color_linear(c: &EffectColor) -> Vec3 {
    let srgb = hsv_srgb(c);
    let lin = [srgb_decode(srgb[0]), srgb_decode(srgb[1]), srgb_decode(srgb[2])];
    mat_vec(&srgb_to_rec2020(), &lin)
}

/// Chuẩn bị các hiệu ứng điểm ảnh **đang hoạt động** (`is_active`, không gồm kiểu không gian GĐ1d10b). Thiếu mặt nạ `layer:fx-<id>` thì lỗi `LAYER_MASK_MISSING: fx-<id>`.
pub fn prepare_effects<'a>(recipe: &Recipe, masks: &'a LayerMasks) -> Result<Vec<PreparedFx<'a>>, String> {
    let luma = rec2020_to_xyz()[1];
    let mut out = Vec::new();
    for e in recipe.effects.iter().filter(|e| e.is_active() && !e.kind.is_spatial()) {
        let mask = masks.get(&e.mask_key()).ok_or_else(|| format!("LAYER_MASK_MISSING: fx-{}", e.id))?;
        let s = e.shape.filled(e.kind);
        let opacity = e.opacity / 100.0;
        let p = if e.kind == FxType::Grain {
            PreparedFx { kind: 5, a: 0.3 * (s.amount / 100.0) * opacity, color: [0.0; 3], grain_n: 2200.0 - 2000.0 * s.size / 100.0, luma, follow: 0.0, mask }
        } else {
            let kind = match e.blend {
                Blend::Add => 0,
                Blend::Screen => 1,
                Blend::Normal => 2,
                Blend::Multiply => 3,
                Blend::Relight => 4,
            };
            // mọi kiểu hòa trộn dùng HSV(hue, sat, value/100) (sửa spec mục 2 sau duyệt ảnh mẫu: Fade dùng screen với value 20)
            PreparedFx { kind, a: opacity * e.intensity / 100.0, color: effect_color_linear(&e.color), grain_n: 0.0, luma, follow: s.follow / 100.0, mask }
        };
        out.push(p);
    }
    Ok(out)
}

/// Lệch gốc ô của hạt, `1/π`: tránh tâm pixel rơi đúng biên ô (ví dụ ảnh 100 px và 600 ô cho `(x+0,5)·6 = 6x+3`), nơi sai làm tròn f32 của GPU
/// đổi `floor`. Lệch này là quyết định tự của mô hình chính (dưới 1/3 ô), không có trong công thức spec mục 3.6. Dùng cho CPU và WGSL.
pub const GRAIN_CELL_OFFSET: f64 = 0.318_309_886_183_790_7;

/// Hàm băm số nguyên 32-bit (lowbias32) cho hạt, trả về [−1, 1]. Cài giống hệt trong `shader.rs` (`fx_noise`).
/// `xi`, `yi` lấy phần thấp 32-bit (quấn), như `bitcast<u32>` ở WGSL. `x = xi·73856093 ^ yi·19349663 ^ seed·83492791`, rồi
/// `x ^= x>>16; x *= 0x7feb352d; x ^= x>>15; x *= 0x846ca68b; x ^= x>>16`; `n = (x & 0xFFFF)/32767,5 − 1`.
pub fn grain_noise(xi: i64, yi: i64, seed: u32) -> f64 {
    let mut x: u32 = ((xi as u32).wrapping_mul(73856093)) ^ ((yi as u32).wrapping_mul(19349663)) ^ (seed.wrapping_mul(83492791));
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^= x >> 16;
    (x & 0xFFFF) as f64 / 32767.5 - 1.0
}

/// Áp mọi hiệu ứng (theo thứ tự) lên `rgb` (tuyến tính Rec.2020) tại (u, v). `aspect` = (W/max, H/max) của ảnh đầy đủ (chỉ hạt dùng).
pub fn apply_effects(fx: &[PreparedFx], rgb: Vec3, u: f64, v: f64, aspect: (f64, f64)) -> Vec3 {
    let mut rgb = rgb;
    for f in fx {
        let mut aw = f.a * f.mask.sample(u, v);
        if aw == 0.0 {
            continue;
        }
        // cổng `follow` (GĐ1d12): chỉ sáng nơi đã có sáng; chỉ chạy khi follow > 0 để bản cũ giữ nguyên từng bit
        if f.follow > 0.0 && f.kind < 5 {
            let y = f.luma[0] * rgb[0] + f.luma[1] * rgb[1] + f.luma[2] * rgb[2];
            let t = ((y - FOLLOW_LO) / (FOLLOW_HI - FOLLOW_LO)).clamp(0.0, 1.0);
            aw *= (1.0 - f.follow) + f.follow * t * t * (3.0 - 2.0 * t);
            if aw == 0.0 {
                continue;
            }
        }
        let c = f.color;
        let mut o = rgb;
        match f.kind {
            0 => {
                for k in 0..3 {
                    o[k] = rgb[k] + aw * LIGHT_GAIN * c[k];
                }
            }
            1 => {
                // kênh vượt 1 giữ nguyên (không kéo vùng sáng đã phục hồi xuống 1); còn lại screen trên [0, 1]
                for k in 0..3 {
                    if rgb[k] <= 1.0 {
                        let r = rgb[k].max(0.0);
                        o[k] = 1.0 - (1.0 - r) * (1.0 - aw * c[k]);
                    }
                }
            }
            2 => {
                for k in 0..3 {
                    o[k] = rgb[k] + aw * (c[k] - rgb[k]);
                }
            }
            3 => {
                for k in 0..3 {
                    o[k] = rgb[k] * (1.0 + aw * (c[k] - 1.0));
                }
            }
            4 => {
                // relight (GĐ1d13): nhân theo bề mặt, đen giữ đen
                for k in 0..3 {
                    o[k] = rgb[k] * (1.0 + aw * RELIGHT_GAIN * c[k]);
                }
            }
            _ => {
                let (sx, sy) = aspect;
                let xi = (u * f.grain_n * sx + GRAIN_CELL_OFFSET).floor() as i64;
                let yi = (v * f.grain_n * sy + GRAIN_CELL_OFFSET).floor() as i64;
                let n = 0.5 * (grain_noise(xi, yi, 1) + grain_noise(xi, yi, 2));
                let y = (f.luma[0] * rgb[0] + f.luma[1] * rgb[1] + f.luma[2] * rgb[2]).clamp(0.0, 1.0);
                let mt = 4.0 * y * (1.0 - y);
                let g = 1.0 + aw * n * (0.3 + 0.7 * mt);
                for k in 0..3 {
                    o[k] = rgb[k] * g;
                }
            }
        }
        rgb = o;
    }
    rgb
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fx(kind: u32, a: f64, c: Vec3, m: &Mask) -> PreparedFx<'_> {
        PreparedFx { kind, a, color: c, grain_n: 0.0, luma: rec2020_to_xyz()[1], follow: 0.0, mask: m }
    }

    fn close(a: Vec3, b: [f64; 3]) {
        for k in 0..3 {
            assert!((a[k] - b[k]).abs() < 1e-12, "kênh {k}: {} vs {}", a[k], b[k]);
        }
    }

    #[test]
    fn four_blends_match_hand_computed_values() {
        // mặt nạ 0,5 và a = 1 nên aw = 0,5; rgb = (0,2; 0,4; 0,6), c = (0,8; 0,2; 0,4)
        let m = Mask::new(2, 2, vec![0.5; 4]).unwrap();
        let (rgb, c) = ([0.2, 0.4, 0.6], [0.8, 0.2, 0.4]);
        close(apply_effects(&[fx(0, 1.0, c, &m)], rgb, 0.5, 0.5, (1.0, 1.0)), [0.4, 0.45, 0.7]);
        close(apply_effects(&[fx(1, 1.0, c, &m)], rgb, 0.5, 0.5, (1.0, 1.0)), [0.52, 0.46, 0.68]);
        close(apply_effects(&[fx(2, 1.0, c, &m)], rgb, 0.5, 0.5, (1.0, 1.0)), [0.5, 0.3, 0.5]);
        close(apply_effects(&[fx(3, 1.0, c, &m)], rgb, 0.5, 0.5, (1.0, 1.0)), [0.18, 0.24, 0.42]);
    }

    #[test]
    fn relight_multiplies_by_paint_and_keeps_black() {
        let m = Mask::new(2, 2, vec![0.5; 4]).unwrap();
        let c = [0.8, 0.2, 0.4];
        // aw = 0,5: rgb · (1 + 0,5·c) = (0,2·1,4; 0,4·1,1; 0,6·1,2)
        close(apply_effects(&[fx(4, 1.0, c, &m)], [0.2, 0.4, 0.6], 0.5, 0.5, (1.0, 1.0)), [0.28, 0.44, 0.72]);
        close(apply_effects(&[fx(4, 1.0, c, &m)], [0.0; 3], 0.5, 0.5, (1.0, 1.0)), [0.0; 3]);
        // follow 1 ở điểm tối (Y ≈ 0,002 < FOLLOW_LO): cổng về 0, không đổi
        let mf = Mask::new(2, 2, vec![1.0; 4]).unwrap();
        let dark = [0.002; 3];
        assert_eq!(apply_effects(&[PreparedFx { follow: 1.0, ..fx(4, 1.0, c, &mf) }], dark, 0.5, 0.5, (1.0, 1.0)), dark);
    }

    #[test]
    fn normal_at_full_weight_gives_the_paint_colour() {
        let m = Mask::new(2, 2, vec![1.0; 4]).unwrap();
        let c = [0.3, 0.6, 0.9];
        close(apply_effects(&[fx(2, 1.0, c, &m)], [0.1, 0.2, 0.7], 0.5, 0.5, (1.0, 1.0)), c);
    }

    #[test]
    fn zero_weight_and_empty_stack_change_nothing() {
        let m0 = Mask::new(2, 2, vec![0.0; 4]).unwrap();
        let rgb = [1.7, -0.2, 0.5];
        // screen với w = 0 không được kẹp rgb vượt 1 (bỏ qua hoàn toàn)
        assert_eq!(apply_effects(&[fx(1, 1.0, [1.0; 3], &m0)], rgb, 0.5, 0.5, (1.0, 1.0)), rgb);
        assert_eq!(apply_effects(&[], rgb, 0.5, 0.5, (1.0, 1.0)), rgb);
    }

    #[test]
    fn grain_noise_is_deterministic_and_centred() {
        assert_eq!(grain_noise(12, -7, 1), grain_noise(12, -7, 1));
        assert_ne!(grain_noise(12, -7, 1), grain_noise(12, -7, 2));
        let (mut sum, mut sq, mut n) = (0.0f64, 0.0f64, 0u32);
        for xi in 0..1000i64 {
            for yi in 0..100i64 {
                let v = grain_noise(xi, yi, 1);
                assert!((-1.0..=1.0).contains(&v));
                sum += v;
                sq += v * v;
                n += 1;
            }
        }
        let mean = sum / n as f64;
        let var = sq / n as f64 - mean * mean;
        assert!(mean.abs() < 0.01, "trung bình {mean}");
        assert!(var > 0.0, "phương sai {var}");
    }

    #[test]
    fn effect_color_hsv_corners() {
        // hue 0, sat 100, value 100 là đỏ sRGB thuần: tuyến tính Rec.2020 (1, 0, 0) đổi qua sRGB → Rec.2020 không phải (1,0,0); kiểm tương đương qua ma trận
        let red = effect_color_linear(&EffectColor { hue: 0.0, sat: 100.0, value: 100.0 });
        let want = mat_vec(&srgb_to_rec2020(), &[1.0, 0.0, 0.0]);
        close(red, want);
        // sat 0 là xám: ba kênh bằng nhau
        let grey = effect_color_linear(&EffectColor { hue: 200.0, sat: 0.0, value: 50.0 });
        assert!((grey[0] - grey[1]).abs() < 1e-12 && (grey[1] - grey[2]).abs() < 1e-12);
    }

    fn fx_follow(kind: u32, follow: f64, m: &Mask) -> PreparedFx<'_> {
        PreparedFx { follow, ..fx(kind, 1.0, [0.8, 0.2, 0.4], m) }
    }

    #[test]
    fn follow_gate_keeps_dark_pixels_and_passes_bright_ones() {
        let m = Mask::new(2, 2, vec![1.0; 4]).unwrap();
        // follow 0 (bản cũ) và follow 1 ở điểm sáng: giống nhau từng bit (cổng bằng 1, không đổi giá trị)
        let bright = [0.3; 3];
        let plain = apply_effects(&[fx(0, 1.0, [0.8, 0.2, 0.4], &m)], bright, 0.5, 0.5, (1.0, 1.0));
        assert_eq!(apply_effects(&[fx_follow(0, 0.0, &m)], bright, 0.5, 0.5, (1.0, 1.0)), plain);
        let full = apply_effects(&[fx_follow(0, 1.0, &m)], bright, 0.5, 0.5, (1.0, 1.0));
        for k in 0..3 {
            assert!((full[k] - plain[k]).abs() < 1e-12, "sáng: kênh {k}");
        }
        // điểm tối (Y ≈ 0,002 < FOLLOW_LO): cổng về 0, không đổi
        let dark = [0.002; 3];
        assert_eq!(apply_effects(&[fx_follow(0, 1.0, &m)], dark, 0.5, 0.5, (1.0, 1.0)), dark);
        // điểm giữa (Y ≈ 0,08): nằm giữa điểm không cổng và điểm đầy đủ
        let mid = [0.08; 3];
        let no_gate = apply_effects(&[fx(0, 1.0, [0.8, 0.2, 0.4], &m)], mid, 0.5, 0.5, (1.0, 1.0));
        let gated = apply_effects(&[fx_follow(0, 1.0, &m)], mid, 0.5, 0.5, (1.0, 1.0));
        for k in 0..3 {
            assert!(gated[k] > mid[k] + 1e-9 && gated[k] < no_gate[k] - 1e-9, "giữa: kênh {k}: {} {} {}", mid[k], gated[k], no_gate[k]);
        }
    }
}
