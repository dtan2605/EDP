//! Lớp vùng (GĐ2g, spec mục 3.3; GĐ1d6c3c thêm màu), bản tham chiếu CPU f64: `exposure`, `temp`, rồi `saturation`, `vibrance`, `hsl` theo mặt nạ, áp ngay sau cân bằng trắng và phơi sáng toàn cục.
//! Mỗi pixel: `w = opacity × m(u, v)` (m là mặt nạ lấy mẫu song tuyến tính tại tọa độ toàn ảnh, `invert` thì 1 − m);
//! `temp`: `rgb = rgb + w·(M − I)·rgb`; `exposure`: `rgb *= 2^(w·ev)`; màu (GĐ1d6c3c): chuyển Oklab, mỗi phép màu **nhân độ mạnh với `w`** (`apply_saturation(lab, w·s)`, `apply_vibrance(lab, w·v)`,
//! `apply_hsl` với mọi giá trị dải nhân `w`) rồi chuyển ngược; `w = 0` không đổi gì, `w = 1` đúng bằng phép toàn cục. Các lớp áp theo thứ tự mảng.
use super::color::*;
use super::coloradj::{apply_hsl, apply_saturation, apply_vibrance, HslBand};
use super::hsl_ops;
use super::wb::wb_matrix;
use crate::params::{LAYER_TEMP_MIRED_PER_UNIT, WB_REFERENCE_KELVIN};
use edp_core::layers::check_supported;
use edp_core::{LayerMasks, Mask, Recipe};

/// Một lớp đã chuẩn bị: opacity 0..1, EV, ma trận nhiệt độ (None khi `temp` bằng 0), phép màu (slider chia 100), mặt nạ và cờ đảo.
#[derive(Clone, Debug)]
pub struct PreparedLayer<'a> {
    pub opacity: f64,
    pub ev: f64,
    pub temp: Option<Mat3>,
    pub sat: f64,
    pub vib: f64,
    pub hsl: Option<[HslBand; 8]>,
    pub mask: &'a Mask,
    pub invert: bool,
}

/// Ma trận nhiệt độ của slider `temp` (−100…+100, dương = ấm hơn): nguồn sáng giả định lệch `−0,6 × temp` mired so với 6500 K,
/// rồi dùng đúng ma trận của cân bằng trắng toàn cục (Bradford). `None` khi `temp` bằng 0 (ma trận đơn vị).
pub fn temp_matrix(temp: f64) -> Option<Mat3> {
    if temp == 0.0 {
        return None;
    }
    let cast_mired = -LAYER_TEMP_MIRED_PER_UNIT * temp;
    let kelvin = 1e6 / (1e6 / WB_REFERENCE_KELVIN + cast_mired);
    Some(wb_matrix(kelvin, 0.0))
}

/// Chuẩn bị các lớp **bật** của Recipe. Lỗi: `LAYER_ADJUST_UNSUPPORTED` / `LAYER_MASK_OPTION_UNSUPPORTED` (thanh chưa hỗ trợ),
/// `LAYER_MASK_MISSING: <id>` (thiếu mặt nạ theo `Layer::mask_key`).
pub fn prepare_layers<'a>(recipe: &Recipe, masks: &'a LayerMasks) -> Result<Vec<PreparedLayer<'a>>, String> {
    check_supported(&recipe.layers)?;
    let mut out = Vec::new();
    for l in recipe.layers.iter().filter(|l| l.enabled) {
        let mask = masks.get(&l.mask_key()).ok_or_else(|| format!("LAYER_MASK_MISSING: {}", l.id))?;
        out.push(PreparedLayer {
            opacity: l.opacity / 100.0,
            ev: l.adjust.exposure,
            temp: temp_matrix(l.adjust.temp),
            sat: l.adjust.saturation / 100.0,
            vib: l.adjust.vibrance / 100.0,
            hsl: hsl_ops(&l.adjust.hsl),
            mask,
            invert: l.mask.invert,
        });
    }
    Ok(out)
}

/// Trọng số của lớp tại (u, v) chuẩn hóa.
pub fn layer_weight(l: &PreparedLayer, u: f64, v: f64) -> f64 {
    let m = l.mask.sample(u, v);
    l.opacity * if l.invert { 1.0 - m } else { m }
}

/// Áp mọi lớp lên `rgb` (linear Rec.2020 sau cân bằng trắng và phơi sáng toàn cục) tại (u, v).
pub fn apply_layers(layers: &[PreparedLayer], rgb: Vec3, u: f64, v: f64) -> Vec3 {
    let mut rgb = rgb;
    for l in layers {
        let w = layer_weight(l, u, v);
        if let Some(m) = &l.temp {
            let t = mat_vec(m, &rgb);
            rgb = [rgb[0] + w * (t[0] - rgb[0]), rgb[1] + w * (t[1] - rgb[1]), rgb[2] + w * (t[2] - rgb[2])];
        }
        if l.ev != 0.0 {
            let k = 2f64.powf(w * l.ev);
            rgb = [rgb[0] * k, rgb[1] * k, rgb[2] * k];
        }
        if w != 0.0 && (l.sat != 0.0 || l.vib != 0.0 || l.hsl.is_some()) {
            let mut lab = rec2020_to_oklab(rgb);
            if l.sat != 0.0 {
                lab = apply_saturation(lab, w * l.sat);
            }
            if l.vib != 0.0 {
                lab = apply_vibrance(lab, w * l.vib);
            }
            if let Some(bands) = &l.hsl {
                let mut scaled = *bands;
                for b in scaled.iter_mut() {
                    b.hue *= w;
                    b.sat *= w;
                    b.lum *= w;
                }
                lab = apply_hsl(lab, &scaled);
            }
            rgb = oklab_to_rec2020(lab);
        }
    }
    rgb
}

#[cfg(test)]
mod tests {
    use super::*;
    use edp_core::{Layer, LayerAdjust, LayerMask, MaskType};

    fn layer(id: &str, kind: MaskType, ev: f64, temp: f64) -> Layer {
        Layer { id: id.into(), name: None, enabled: true, opacity: 100.0, mask: LayerMask { kind, reference: None, semantic: None, feather: 0.0, expand: 0.0, invert: false, strokes: Vec::new() }, adjust: LayerAdjust { exposure: ev, temp, ..Default::default() } }
    }

    fn masks_of(pairs: &[(&str, f32)]) -> LayerMasks {
        pairs.iter().map(|(k, v)| (k.to_string(), Mask::new(2, 2, vec![*v; 4]).unwrap())).collect()
    }

    #[test]
    fn temp_zero_is_none_and_matches_global_wb_matrix() {
        assert!(temp_matrix(0.0).is_none());
        // temp -73 tương ứng nguồn ấm 43,8 mired: cùng ma trận với cân bằng trắng toàn cục ở kelvin tương ứng
        let k = 1e6 / (1e6 / 6500.0 + 0.6 * 73.0);
        assert_eq!(temp_matrix(-73.0).unwrap(), wb_matrix(k, 0.0));
        // dương là ấm hơn: kênh đỏ tăng, xanh dương giảm so với xám
        let warm = mat_vec(&temp_matrix(50.0).unwrap(), &[0.5, 0.5, 0.5]);
        assert!(warm[0] > 0.5 && warm[2] < 0.5, "warm {warm:?}");
        let cool = mat_vec(&temp_matrix(-50.0).unwrap(), &[0.5, 0.5, 0.5]);
        assert!(cool[0] < 0.5 && cool[2] > 0.5, "cool {cool:?}");
    }

    #[test]
    fn exposure_follows_the_weight() {
        let masks = masks_of(&[("skin", 1.0), ("background", 0.5)]);
        let mut r = Recipe::default();
        r.layers = vec![layer("a", MaskType::Skin, 1.0, 0.0)];
        let ls = prepare_layers(&r, &masks).unwrap();
        let out = apply_layers(&ls, [0.1, 0.2, 0.3], 0.5, 0.5);
        assert!((out[0] - 0.2).abs() < 1e-12 && (out[1] - 0.4).abs() < 1e-12, "{out:?}");
        // mặt nạ 0,5 và opacity 60%: w = 0,3
        r.layers = vec![layer("b", MaskType::Background, -2.0, 0.0)];
        r.layers[0].opacity = 60.0;
        let ls = prepare_layers(&r, &masks).unwrap();
        let out = apply_layers(&ls, [0.4, 0.4, 0.4], 0.5, 0.5);
        assert!((out[0] - 0.4 * 2f64.powf(-0.6)).abs() < 1e-12, "{out:?}");
        // đảo mặt nạ: 1 - 0,5
        r.layers[0].mask.invert = true;
        r.layers[0].opacity = 100.0;
        let ls = prepare_layers(&r, &masks).unwrap();
        let out = apply_layers(&ls, [0.4, 0.4, 0.4], 0.5, 0.5);
        assert!((out[0] - 0.4 * 2f64.powf(-1.0)).abs() < 1e-12, "{out:?}");
    }

    #[test]
    fn clothes_layer_uses_the_clothes_key() {
        // GĐ1d9a: lớp Clothes lấy mặt nạ ở khóa "clothes"; thiếu khóa thì lỗi LAYER_MASK_MISSING
        let mut masks = masks_of(&[("clothes", 0.5)]);
        let mut r = Recipe::default();
        r.layers = vec![layer("c", MaskType::Clothes, 1.0, 0.0)];
        let ls = prepare_layers(&r, &masks).unwrap();
        let out = apply_layers(&ls, [0.1, 0.2, 0.3], 0.5, 0.5);
        assert!((out[0] - 0.1 * 2f64.powf(0.5)).abs() < 1e-12, "{out:?}");
        masks.remove("clothes");
        assert!(prepare_layers(&r, &masks).unwrap_err().contains("LAYER_MASK_MISSING"));
    }

    #[test]
    fn neutral_clothes_layer_renders_bit_identical() {
        // GĐ1d9a C7: lớp `auto-clothes` (adjust mặc định) không đổi ảnh: render CPU giống từng bit có và không có lớp
        use crate::reference::{render_with_masks, RenderOpts};
        let img = edp_core::ImageBuf::new(4, 3, (0..36).map(|i| (i as f32) / 40.0).collect()).unwrap();
        let skin = masks_of(&[("skin", 0.5)]);
        let mut masks = skin.clone();
        masks.insert("clothes".to_string(), Mask::new(2, 2, vec![0.25, 0.75, 1.0, 0.0]).unwrap());
        let mut without = Recipe { version: 1, ..Default::default() };
        without.layers = vec![layer("auto-skin", MaskType::Skin, 0.5, 0.0)];
        let mut with = without.clone();
        with.layers.push(Layer { id: "auto-clothes".into(), name: None, enabled: true, opacity: 100.0, mask: LayerMask { kind: MaskType::Clothes, reference: None, semantic: None, feather: 0.0, expand: 0.0, invert: false, strokes: Vec::new() }, adjust: LayerAdjust::default() });
        let a = render_with_masks(&without, None, &img, RenderOpts::default(), &skin).unwrap();
        let b = render_with_masks(&with, None, &img, RenderOpts::default(), &masks).unwrap();
        assert_eq!(a.data.len(), b.data.len());
        assert!(a.data.iter().zip(&b.data).all(|(x, y)| x.to_bits() == y.to_bits()), "khác từng bit");
    }

    #[test]
    fn full_weight_temp_equals_matrix_and_zero_weight_changes_nothing() {
        let mut r = Recipe::default();
        r.layers = vec![layer("t", MaskType::Skin, 0.0, -73.0)];
        let one = masks_of(&[("skin", 1.0)]);
        let zero = masks_of(&[("skin", 0.0)]);
        let rgb = [0.3, 0.25, 0.2];
        let full = apply_layers(&prepare_layers(&r, &one).unwrap(), rgb, 0.5, 0.5);
        let want = mat_vec(&temp_matrix(-73.0).unwrap(), &rgb);
        for c in 0..3 {
            assert!((full[c] - want[c]).abs() < 1e-12);
        }
        assert_eq!(apply_layers(&prepare_layers(&r, &zero).unwrap(), rgb, 0.5, 0.5), rgb);
    }

    #[test]
    fn missing_mask_unsupported_and_disabled_layers() {
        let masks = masks_of(&[("skin", 1.0)]);
        let mut r = Recipe::default();
        r.layers = vec![layer("bg", MaskType::Background, 0.5, 0.0)];
        assert_eq!(prepare_layers(&r, &masks).unwrap_err(), "LAYER_MASK_MISSING: bg");
        r.layers[0].enabled = false;
        assert!(prepare_layers(&r, &masks).unwrap().is_empty(), "lớp tắt không cần mặt nạ");
        r.layers[0].enabled = true;
        r.layers[0].mask.kind = MaskType::Skin;
        r.layers[0].adjust.contrast = 10.0;
        assert_eq!(prepare_layers(&r, &masks).unwrap_err(), "LAYER_ADJUST_UNSUPPORTED: layers[0].adjust.contrast");
    }

    #[test]
    fn layers_apply_in_array_order() {
        let masks = masks_of(&[("skin", 1.0), ("background", 1.0)]);
        let mut r = Recipe::default();
        r.layers = vec![layer("a", MaskType::Skin, 1.0, 30.0), layer("b", MaskType::Background, -1.0, -30.0)];
        let ls = prepare_layers(&r, &masks).unwrap();
        let both = apply_layers(&ls, [0.2, 0.2, 0.2], 0.5, 0.5);
        let step1 = apply_layers(&ls[..1], [0.2, 0.2, 0.2], 0.5, 0.5);
        let step2 = apply_layers(&ls[1..], step1, 0.5, 0.5);
        assert_eq!(both, step2);
    }

    // ----- màu theo vùng (GĐ1d6c3c) -----

    use super::super::coloradj::{apply_color, ColorOps};

    fn color_layer(sat: f64, vib: f64, hsl_orange_sat: f64, hsl_blue_lum: f64) -> Layer {
        let mut l = layer("c", MaskType::Skin, 0.0, 0.0);
        l.adjust.saturation = sat;
        l.adjust.vibrance = vib;
        l.adjust.hsl.orange.sat = hsl_orange_sat;
        l.adjust.hsl.blue.lum = hsl_blue_lum;
        l
    }

    fn prepared<'a>(l: &Layer, masks: &'a LayerMasks) -> Vec<PreparedLayer<'a>> {
        let mut r = Recipe::default();
        r.layers = vec![l.clone()];
        prepare_layers(&r, masks).unwrap()
    }

    fn chroma(rgb: Vec3) -> f64 {
        let lab = rec2020_to_oklab(rgb);
        (lab[1] * lab[1] + lab[2] * lab[2]).sqrt()
    }

    const SAMPLES: [Vec3; 6] = [[0.35, 0.2, 0.15], [0.1, 0.4, 0.2], [0.05, 0.1, 0.5], [0.6, 0.5, 0.2], [0.3, 0.3, 0.3], [0.8, 0.1, 0.1]];

    #[test]
    fn full_weight_color_equals_the_global_color_ops() {
        let one = masks_of(&[("skin", 1.0)]);
        for (sat, vib, hs, hl) in [(-60.0, 0.0, 0.0, 0.0), (45.0, 0.0, 0.0, 0.0), (0.0, 70.0, 0.0, 0.0), (0.0, 0.0, -50.0, 30.0), (-30.0, 40.0, 25.0, -20.0)] {
            let l = color_layer(sat, vib, hs, hl);
            let ls = prepared(&l, &one);
            let ops = ColorOps { saturation: sat / 100.0, vibrance: vib / 100.0, hsl: hsl_ops(&l.adjust.hsl), grade: None };
            for rgb in SAMPLES {
                let got = apply_layers(&ls, rgb, 0.5, 0.5);
                let want = apply_color(rgb, &ops);
                for c in 0..3 {
                    assert!((got[c] - want[c]).abs() < 1e-9, "sat {sat} vib {vib} hsl ({hs}, {hl}) rgb {rgb:?}: {got:?} != {want:?}");
                }
            }
        }
    }

    #[test]
    fn zero_weight_color_changes_nothing_exactly() {
        let zero = masks_of(&[("skin", 0.0)]);
        let ls = prepared(&color_layer(-80.0, 60.0, 40.0, -30.0), &zero);
        for rgb in SAMPLES {
            assert_eq!(apply_layers(&ls, rgb, 0.5, 0.5), rgb);
        }
        // opacity 0 cũng vậy
        let one = masks_of(&[("skin", 1.0)]);
        let mut l = color_layer(-80.0, 60.0, 40.0, -30.0);
        l.opacity = 0.0;
        for rgb in SAMPLES {
            assert_eq!(apply_layers(&prepared(&l, &one), rgb, 0.5, 0.5), rgb);
        }
    }

    #[test]
    fn color_effect_grows_smoothly_and_monotonically_with_the_weight() {
        let rgb = [0.35, 0.2, 0.15];
        let mut last = chroma(rgb);
        for k in 1..=10 {
            let m = masks_of(&[("skin", k as f32 / 10.0)]);
            let out = apply_layers(&prepared(&color_layer(-90.0, 0.0, 0.0, 0.0), &m), rgb, 0.5, 0.5);
            let c = chroma(out);
            assert!(c < last + 1e-12, "giảm saturation: chroma phải giảm dần theo w (k = {k}: {c} so với {last})");
            last = c;
        }
        assert!(last < chroma(rgb) * 0.2);
        let mut last = chroma(rgb);
        for k in 1..=10 {
            let m = masks_of(&[("skin", k as f32 / 10.0)]);
            let out = apply_layers(&prepared(&color_layer(80.0, 0.0, 0.0, 0.0), &m), rgb, 0.5, 0.5);
            let c = chroma(out);
            assert!(c > last - 1e-12, "tăng saturation: chroma phải tăng dần theo w");
            last = c;
        }
    }

    #[test]
    fn color_follows_exposure_and_temp_inside_the_same_layer_and_the_layer_order() {
        let one = masks_of(&[("skin", 1.0)]);
        let mut l = color_layer(-50.0, 0.0, 0.0, 0.0);
        l.adjust.exposure = 0.7;
        l.adjust.temp = 25.0;
        let rgb = [0.3, 0.22, 0.12];
        let got = apply_layers(&prepared(&l, &one), rgb, 0.5, 0.5);
        // thủ công: nhiệt độ, phơi sáng, rồi saturation (cùng thứ tự với `apply_layers`)
        let t = mat_vec(&temp_matrix(25.0).unwrap(), &rgb);
        let k = 2f64.powf(0.7);
        let e = [t[0] * k, t[1] * k, t[2] * k];
        let want = apply_color(e, &ColorOps { saturation: -0.5, ..Default::default() });
        for c in 0..3 {
            assert!((got[c] - want[c]).abs() < 1e-9, "{got:?} != {want:?}");
        }
        // hai lớp: lớp màu rồi lớp phơi sáng khác lớp phơi sáng rồi lớp màu (thứ tự mảng có nghĩa vì phép màu không giao hoán với phơi sáng)
        let masks = masks_of(&[("skin", 1.0), ("background", 1.0)]);
        let a = color_layer(-70.0, 0.0, 0.0, 0.0);
        let mut b = layer("b", MaskType::Background, 1.2, 0.0);
        b.adjust.hsl.orange.lum = 0.0;
        let mut r = Recipe::default();
        r.layers = vec![a.clone(), b.clone()];
        let ab = apply_layers(&prepare_layers(&r, &masks).unwrap(), rgb, 0.5, 0.5);
        r.layers = vec![b, a];
        let ba = apply_layers(&prepare_layers(&r, &masks).unwrap(), rgb, 0.5, 0.5);
        let step = apply_layers(&prepare_layers(&r, &masks).unwrap()[..1], rgb, 0.5, 0.5);
        assert_ne!(ab, ba, "thứ tự lớp đổi kết quả");
        assert!(step.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn orange_band_saturation_only_touches_orange_like_colors_in_the_masked_area() {
        // AC-FR-020-01 ở mức engine: giảm saturation dải cam của lớp Da: điểm cam đổi mạnh, điểm xanh dương gần như không đổi
        let one = masks_of(&[("skin", 1.0)]);
        let ls = prepared(&color_layer(0.0, 0.0, -80.0, 0.0), &one);
        let orange = [0.35, 0.2, 0.1];
        let blue = [0.05, 0.1, 0.5];
        let (co, cb) = (apply_layers(&ls, orange, 0.5, 0.5), apply_layers(&ls, blue, 0.5, 0.5));
        assert!(chroma(co) < chroma(orange) * 0.6, "cam giảm bão hòa mạnh");
        assert!((chroma(cb) - chroma(blue)).abs() < chroma(blue) * 0.02, "xanh dương gần như không đổi");
    }
}
