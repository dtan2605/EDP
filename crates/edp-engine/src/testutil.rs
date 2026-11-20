//! Công cụ dùng chung cho test và golden: ảnh thử tổng hợp, bộ Recipe thử, và đo sai khác.
//! Chỉ ảnh tổng hợp, không dùng ảnh người (spec GĐ1a mục 5).
use crate::reference::color::{delta_e2000_srgb, oklab_to_rec2020};
use crate::reference::lut::Lut3D;
use edp_core::{ImageBuf, Recipe};

/// Bộ sinh số giả ngẫu nhiên cố định hạt giống (LCG 64-bit), tái lập tuyệt đối.
pub struct Lcg(pub u64);
impl Lcg {
    pub fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

/// Dải xám linear: w x h, cột chạy 0..1 (mũ 2.2 để phủ cả vùng tối).
pub fn gray_ramp(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let t = x as f32 / (w - 1).max(1) as f32;
            let v = t.powf(2.2);
            img.set_pixel(x, y, [v, v, v]);
        }
    }
    img
}

/// Bảng 24 màu số (6x4 ô) trong linear Rec.2020, mỗi ô `cell` pixel vuông.
/// Giá trị ô: dải xám 6 mức, rồi 18 màu lấy từ lưới (r,g,b) cố định, gồm vài màu bão hòa.
pub fn chart24(cell: u32) -> ImageBuf {
    let mut patches: Vec<[f32; 3]> = Vec::new();
    for i in 0..6 {
        let v = (i as f32 / 5.0).powf(2.2);
        patches.push([v, v, v]);
    }
    let levels = [0.02f32, 0.18, 0.5, 0.9];
    let mut seed = Lcg(2026);
    for _ in 0..18 {
        let pick = |s: &mut Lcg| levels[(s.next_f32() * 4.0) as usize % 4];
        patches.push([pick(&mut seed), pick(&mut seed), pick(&mut seed)]);
    }
    let (w, h) = (6 * cell, 4 * cell);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let idx = (y / cell * 6 + x / cell) as usize;
            img.set_pixel(x, y, patches[idx]);
        }
    }
    img
}

/// Lưới 216 màu (6 x 6 x 6 giá trị mỗi kênh, gồm màu bão hòa và HDR) trong linear Rec.2020, nhiều màu nằm ngoài gam sRGB;
/// 18 cột x 12 hàng ô, mỗi ô `cell` pixel vuông. Dùng để thử gamut mapping.
pub fn sat_grid(cell: u32) -> ImageBuf {
    let levels = [0.0f32, 0.05, 0.3, 0.7, 1.2, 3.0];
    let (w, h) = (18 * cell, 12 * cell);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let idx = ((y / cell) * 18 + x / cell) as usize;
            img.set_pixel(x, y, [levels[idx / 36], levels[(idx / 6) % 6], levels[idx % 6]]);
        }
    }
    img
}

/// Ảnh có chi tiết để thử clarity và sharpen: nền mượt, các ô sọc vuông (cạnh bậc), nhiễu nhỏ cố định hạt giống; mọi kênh
/// trong khoảng 0,02 đến 0,75 (linear Rec.2020).
pub fn detail_image(w: u32, h: u32) -> ImageBuf {
    let mut g = Lcg(77);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32, y as f32);
            let base = 0.18 + 0.08 * (u * 0.05).sin() + 0.06 * (v * 0.07).cos();
            let block = if ((x / 16) + (y / 16)) % 2 == 0 { 0.18 } else { 0.0 };
            let n = 0.02 * (g.next_f32() - 0.5);
            img.set_pixel(x, y, [base + block + n, 0.9 * base + 0.5 * block + 0.01 * (u * 0.02).sin() + n, 0.7 * base + 0.8 * block + 0.05 + n]);
        }
    }
    img
}

/// Các ca thử clarity và sharpen: (tên, Recipe, scale của lần render). Dùng với ảnh đủ lớn (từ 320 px) để nhân Gaussian có nhiều tap.
pub fn detail_cases() -> Vec<(String, Recipe, f64)> {
    let list: Vec<(&str, &str, f64)> = vec![
        ("clarity_p100", r#"{"detail":{"clarity":100}}"#, 1.0),
        ("clarity_m100", r#"{"detail":{"clarity":-100}}"#, 1.0),
        ("clarity_p50", r#"{"detail":{"clarity":50}}"#, 1.0),
        ("sharpen_a100_r1", r#"{"detail":{"sharpen":{"amount":100,"radius":1,"masking":0}}}"#, 1.0),
        ("sharpen_a150_r3", r#"{"detail":{"sharpen":{"amount":150,"radius":3,"masking":0}}}"#, 1.0),
        ("sharpen_a100_r0_5", r#"{"detail":{"sharpen":{"amount":100,"radius":0.5,"masking":0}}}"#, 1.0),
        ("sharpen_a100_mask60", r#"{"detail":{"sharpen":{"amount":100,"radius":1.5,"masking":60}}}"#, 1.0),
        ("sharpen_scale_half", r#"{"detail":{"sharpen":{"amount":100,"radius":2,"masking":20}}}"#, 0.5),
        ("clarity_sharpen", r#"{"detail":{"clarity":60,"sharpen":{"amount":80,"radius":1.5,"masking":30}}}"#, 1.0),
        (
            "all_b3",
            r#"{"base":{"exposure":0.4,"wb":{"mode":"manual","kelvin":5000,"tint":10}},"tone":{"contrast":20,"shadows":30,"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}},"color":{"saturation":20,"vibrance":30,"hsl":{"orange":{"sat":-20}},"grade":{"shadows":{"hue":220,"sat":30},"blending":60}},"detail":{"clarity":-40,"sharpen":{"amount":120,"radius":1,"masking":25}},"lut":{"id":"warm","intensity":50}}"#,
            1.0,
        ),
    ];
    list.into_iter()
        .map(|(n, j, sc)| {
            let r = Recipe::from_json(j).unwrap_or_else(|e| panic!("ca {n}: {e}"));
            (n.to_string(), r, sc)
        })
        .collect()
}

/// Ảnh nhiễu để thử khử nhiễu: nền mượt, ô vuông 24 px (cạnh bậc cả sáng lẫn màu), nhiễu độc lập từng kênh ±0,03 (có cả nhiễu
/// màu), hạt giống cố định; mọi kênh trong khoảng khoảng 0,02 đến 0,8 (linear Rec.2020).
pub fn denoise_image(w: u32, h: u32) -> ImageBuf {
    let mut g = Lcg(2027);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32, y as f32);
            let base = 0.2 + 0.06 * (u * 0.04).sin() + 0.05 * (v * 0.06).cos();
            let block = if ((x / 24) + (y / 24)) % 2 == 0 { 0.2 } else { 0.0 };
            let tint = if (x / 24) % 3 == 0 { [0.0, 0.08, -0.04] } else { [0.05, -0.03, 0.0] };
            let mut px = [0.0f32; 3];
            for c in 0..3 {
                let n = 0.06 * (g.next_f32() - 0.5);
                px[c] = (base * [1.0, 0.9, 0.75][c] + block * [1.0, 0.7, 0.6][c] + tint[c] + 0.05 + n).max(0.01);
            }
            img.set_pixel(x, y, px);
        }
    }
    img
}

/// Các ca thử khử nhiễu: (tên, Recipe). Dùng với `denoise_image` (từ 96 px).
pub fn denoise_cases() -> Vec<(String, Recipe)> {
    let list: Vec<(&str, &str)> = vec![
        ("dn_luma_100", r#"{"detail":{"denoise":{"luma":100}}}"#),
        ("dn_luma_30", r#"{"detail":{"denoise":{"luma":30}}}"#),
        ("dn_chroma_100", r#"{"detail":{"denoise":{"chroma":100}}}"#),
        ("dn_chroma_40", r#"{"detail":{"denoise":{"chroma":40}}}"#),
        ("dn_both_50", r#"{"detail":{"denoise":{"luma":50,"chroma":50}}}"#),
        ("dn_exposure_zones", r#"{"base":{"exposure":1},"tone":{"shadows":40,"contrast":20},"detail":{"denoise":{"luma":40,"chroma":30}}}"#),
        ("dn_theme_detail", r#"{"detail":{"clarity":30,"sharpen":{"amount":60,"radius":1,"masking":20},"denoise":{"luma":15,"chroma":25}}}"#),
        (
            "dn_all_b3b",
            r#"{"base":{"exposure":0.4,"wb":{"mode":"manual","kelvin":5000,"tint":10}},"tone":{"contrast":20,"shadows":30,"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}},"color":{"saturation":20,"vibrance":30,"hsl":{"orange":{"sat":-20}},"grade":{"shadows":{"hue":220,"sat":30},"blending":60}},"detail":{"clarity":-40,"sharpen":{"amount":120,"radius":1,"masking":25},"denoise":{"luma":60,"chroma":70}},"lut":{"id":"warm","intensity":50}}"#,
        ),
    ];
    list.into_iter()
        .map(|(n, j)| {
            let r = Recipe::from_json(j).unwrap_or_else(|e| panic!("ca {n}: {e}"));
            (n.to_string(), r)
        })
        .collect()
}

/// Quét màu theo (hue, L, C) của Oklab, đổi sang linear Rec.2020 (nhiều màu ngoài gam sRGB, có thể âm); ảnh n x 1.
fn gamut_sweep(hues: impl Iterator<Item = f64>, ls: &[f64], cs: &[f64]) -> ImageBuf {
    let mut data = Vec::new();
    for hue in hues {
        for &l in ls {
            for &c in cs {
                let rgb = oklab_to_rec2020([l, c * hue.to_radians().cos(), c * hue.to_radians().sin()]);
                data.extend_from_slice(&[rgb[0] as f32, rgb[1] as f32, rgb[2] as f32]);
            }
        }
    }
    let n = (data.len() / 3) as u32;
    ImageBuf::new(n, 1, data).unwrap()
}

/// Quét rộng để thử gamut mapping: hue 0 đến 359,5 (bước 0,5 độ), 5 mức L, 4 mức C (14400 màu).
pub fn gamut_sweep_wide() -> ImageBuf {
    gamut_sweep((0..720).map(|i| i as f64 * 0.5), &[0.2, 0.35, 0.5, 0.65, 0.8], &[0.1, 0.2, 0.3, 0.4])
}

/// Quét hẹp quanh cusp xanh dương sRGB (hue 263,5 đến 266,49 độ, bước 0,01 độ; 4 mức L quanh 0,46; 6 mức C; 7200 màu). Ở đây GPU dùng bước
/// Halley đơn từng lệch tham chiếu CPU tới 46,5 bậc 8-bit (GĐ1b3b).
pub fn gamut_sweep_blue() -> ImageBuf {
    gamut_sweep((0..300).map(|i| 263.5 + i as f64 * 0.01), &[0.44, 0.46, 0.482, 0.50], &[0.30, 0.32, 0.34, 0.35, 0.36, 0.38])
}

/// Ảnh golden cho ca khử nhiễu (nhỏ, gọn): `denoise_image(64, 48)`, tên `DENOISE_GOLDEN_NAME`.
pub fn denoise_golden_image() -> ImageBuf {
    denoise_image(64, 48)
}

pub const DENOISE_GOLDEN_NAME: &str = "denoise64";

/// Gradient hai chiều trong gam (r theo x, g theo y, b chéo), linear Rec.2020 trong [0, 1].
pub fn gradient(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / (w - 1).max(1) as f32;
            let v = y as f32 / (h - 1).max(1) as f32;
            img.set_pixel(x, y, [u * u, v * v, ((u + v) / 2.0) * ((u + v) / 2.0)]);
        }
    }
    img
}

/// Nhiễu đều trong [lo, hi] mỗi kênh, hạt giống cố định; có thể ra ngoài [0, 1] để thử HDR (hi > 1).
pub fn noise(w: u32, h: u32, lo: f32, hi: f32, seed: u64) -> ImageBuf {
    let mut g = Lcg(seed);
    let data = (0..w as usize * h as usize * 3).map(|_| lo + (hi - lo) * g.next_f32()).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// LUT thử: "warm" của S-3 (R x 1.06 kẹp 1, B x 0.94) kích thước `size`.
pub fn warm_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        p[0] = (p[0] * 1.06).min(1.0);
        p[2] *= 0.94;
    }
    l
}

/// LUT phi tuyến thử: đảo kênh và bóp mềm để tetrahedral khác trilinear rõ.
pub fn twist_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        let (r, g, b) = (p[0], p[1], p[2]);
        p[0] = (0.6 * g + 0.4 * b * b).min(1.0);
        p[1] = (r * r * 0.7 + 0.3 * b).min(1.0);
        p[2] = (0.5 * r + 0.5 * g * g).min(1.0);
    }
    l
}

/// Các Recipe thử (tên, JSON). Gồm biên theo spec mục 8: exposure ±5, đường cong 2 và 32 điểm, LUT intensity 0/50/100.
pub fn recipes() -> Vec<(String, Recipe)> {
    let mut v: Vec<(String, String)> = vec![
        ("neutral".into(), "{}".into()),
        ("exp_plus1".into(), r#"{"base":{"exposure":1}}"#.into()),
        ("exp_minus2_5".into(), r#"{"base":{"exposure":-2.5}}"#.into()),
        ("exp_plus5".into(), r#"{"base":{"exposure":5}}"#.into()),
        ("exp_minus5".into(), r#"{"base":{"exposure":-5}}"#.into()),
        ("curve_2pts".into(), r#"{"tone":{"curve":{"points":[[0,0.05],[1,0.95]]}}}"#.into()),
        ("curve_s".into(), r#"{"tone":{"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}}}"#.into()),
    ];
    let pts: Vec<String> = (0..32)
        .map(|i| {
            let x = i as f64 / 31.0;
            let y = x + 0.08 * (6.0 * x).sin() * (1.0 - x) * x * 4.0;
            format!("[{x},{}]", y.clamp(0.0, 1.0))
        })
        .collect();
    v.push(("curve_32pts".into(), format!(r#"{{"tone":{{"curve":{{"points":[{}]}}}}}}"#, pts.join(","))));
    for k in [0, 50, 100] {
        v.push((format!("lut_warm_{k}"), format!(r#"{{"lut":{{"id":"warm","intensity":{k}}}}}"#)));
    }
    v.push((
        "all_ops".into(),
        r#"{"base":{"exposure":0.7},"tone":{"curve":{"points":[[0,0],[0.3,0.2],[0.7,0.85],[1,1]]}},"lut":{"id":"twist","intensity":75}}"#.into(),
    ));
    v.into_iter()
        .map(|(n, j)| {
            let r = Recipe::from_json(&j).unwrap_or_else(|e| panic!("recipe {n}: {e}"));
            (n, r)
        })
        .collect()
}

/// Một ca thử đầy đủ: tên (dùng làm tên tệp golden) và Recipe.
#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    pub recipe: Recipe,
}

/// Mọi ca thử: Recipe của GĐ1a, ca của GĐ1b1, ca màu của GĐ1b2 và ca clarity, sharpen của GĐ1b3a (chỉ ca có scale 1). Ca khử nhiễu (GĐ1b3b) KHÔNG nằm ở đây mà ở `denoise_cases()` trên ảnh `denoise_golden_image()`: `cases()` chạy trên cả ảnh HDR ngoài gam, nơi gamut mapping GPU (bước Halley đơn của tác giả) và bản tham chiếu chia đôi lệch nhau gần cusp xanh dương (xem docs/gd1/GD1b3b-results.md, mục Phát hiện). (Từ GĐ1b2 không còn hậu tố `_A`/`_B`: phương án B đã xóa; ca `curve_s_A`
/// trùng hệt ca `curve_s` của GĐ1a nên bị bỏ.)
pub fn cases() -> Vec<Case> {
    let mut out: Vec<Case> = recipes().into_iter().map(|(name, recipe)| Case { name, recipe }).collect();
    let curve_s = r#""curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}"#;
    let list: Vec<(&str, String)> = vec![
        ("wb_manual_ref", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":0}}}"#.into()),
        ("wb_k2000", r#"{"base":{"wb":{"mode":"manual","kelvin":2000,"tint":0}}}"#.into()),
        ("wb_k3000", r#"{"base":{"wb":{"mode":"manual","kelvin":3000,"tint":0}}}"#.into()),
        ("wb_k12000", r#"{"base":{"wb":{"mode":"manual","kelvin":12000,"tint":0}}}"#.into()),
        ("wb_k25000", r#"{"base":{"wb":{"mode":"manual","kelvin":25000,"tint":0}}}"#.into()),
        ("wb_k50000", r#"{"base":{"wb":{"mode":"manual","kelvin":50000,"tint":0}}}"#.into()),
        ("wb_tint_p150", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":150}}}"#.into()),
        ("wb_tint_m150", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":-150}}}"#.into()),
        ("wb_k4500_tint_p75", r#"{"base":{"wb":{"mode":"manual","kelvin":4500,"tint":75}}}"#.into()),
        ("wb_as_shot_ignored", r#"{"base":{"wb":{"mode":"as_shot","kelvin":3000,"tint":100}}}"#.into()),
        ("zone_shadows_p100", r#"{"tone":{"shadows":100}}"#.into()),
        ("zone_shadows_m100", r#"{"tone":{"shadows":-100}}"#.into()),
        ("zone_highlights_p100", r#"{"tone":{"highlights":100}}"#.into()),
        ("zone_highlights_m100", r#"{"tone":{"highlights":-100}}"#.into()),
        ("zone_whites_p100", r#"{"tone":{"whites":100}}"#.into()),
        ("zone_whites_m100", r#"{"tone":{"whites":-100}}"#.into()),
        ("zone_blacks_p100", r#"{"tone":{"blacks":100}}"#.into()),
        ("zone_blacks_m100", r#"{"tone":{"blacks":-100}}"#.into()),
        ("zones_all_p100", r#"{"tone":{"shadows":100,"highlights":100,"whites":100,"blacks":100}}"#.into()),
        ("zones_all_m100", r#"{"tone":{"shadows":-100,"highlights":-100,"whites":-100,"blacks":-100}}"#.into()),
        ("zones_mixed", r#"{"base":{"exposure":0.5},"tone":{"shadows":60,"highlights":-70,"whites":30,"blacks":-40}}"#.into()),
        ("contrast_p100", r#"{"tone":{"contrast":100}}"#.into()),
        ("contrast_m100", r#"{"tone":{"contrast":-100}}"#.into()),
        ("contrast_p50", r#"{"tone":{"contrast":50}}"#.into()),
        ("contrast_curve", format!(r#"{{"tone":{{"contrast":40,{curve_s}}}}}"#)),
        // GĐ1b2: phép màu
        ("sat_p100", r#"{"color":{"saturation":100}}"#.into()),
        ("sat_m100", r#"{"color":{"saturation":-100}}"#.into()),
        ("sat_p50", r#"{"color":{"saturation":50}}"#.into()),
        ("vib_p100", r#"{"color":{"vibrance":100}}"#.into()),
        ("vib_m100", r#"{"color":{"vibrance":-100}}"#.into()),
        ("vib_p50", r#"{"color":{"vibrance":50}}"#.into()),
        ("hsl_red_hue_p100", r#"{"color":{"hsl":{"red":{"hue":100}}}}"#.into()),
        ("hsl_orange_sat_m100", r#"{"color":{"hsl":{"orange":{"sat":-100}}}}"#.into()),
        ("hsl_green_lum_p100", r#"{"color":{"hsl":{"green":{"lum":100}}}}"#.into()),
        ("hsl_blue_sat_p100_hue_m50", r#"{"color":{"hsl":{"blue":{"sat":100,"hue":-50}}}}"#.into()),
        (
            "hsl_all_mixed",
            r#"{"color":{"hsl":{"red":{"hue":30,"sat":20},"orange":{"sat":-30,"lum":10},"yellow":{"hue":-40},"green":{"sat":50,"lum":-20},"aqua":{"lum":30},"blue":{"hue":60,"sat":-40},"purple":{"sat":80},"magenta":{"hue":-70,"lum":15}}}}"#.into(),
        ),
        ("grade_shadows_teal", r#"{"color":{"grade":{"shadows":{"hue":200,"sat":60,"lum":-20}}}}"#.into()),
        ("grade_highlights_orange", r#"{"color":{"grade":{"highlights":{"hue":40,"sat":50,"lum":15}}}}"#.into()),
        ("grade_midtones_lum", r#"{"color":{"grade":{"midtones":{"hue":120,"sat":30,"lum":60}}}}"#.into()),
        (
            "grade_balance_blend",
            r#"{"color":{"grade":{"shadows":{"hue":250,"sat":80},"highlights":{"hue":30,"sat":80},"blending":20,"balance":60}}}"#.into(),
        ),
        (
            "color_all",
            r#"{"base":{"exposure":0.3},"tone":{"contrast":25,"shadows":20},"color":{"saturation":15,"vibrance":30,"hsl":{"orange":{"sat":-20},"blue":{"hue":20}},"grade":{"shadows":{"hue":220,"sat":30},"highlights":{"hue":50,"sat":25},"blending":60}},"lut":{"id":"warm","intensity":40}}"#.into(),
        ),
        (
            "all_b1",
            format!(
                r#"{{"base":{{"exposure":0.5,"wb":{{"mode":"manual","kelvin":4500,"tint":20}}}},"tone":{{"contrast":30,"shadows":40,"highlights":-30,{curve_s}}},"lut":{{"id":"twist","intensity":60}}}}"#
            ),
        ),
    ];
    for (name, json) in list {
        let recipe = Recipe::from_json(&json).unwrap_or_else(|e| panic!("ca {name}: {e}"));
        out.push(Case { name: name.to_string(), recipe });
    }
    for (name, recipe, scale) in detail_cases() {
        if scale == 1.0 {
            out.push(Case { name, recipe });
        }
    }
    out
}

/// LUT ứng với `lut.id` của các Recipe thử.
pub fn lut_for(recipe: &Recipe) -> Option<Lut3D> {
    recipe.lut.as_ref().map(|l| match l.id.as_str() {
        "warm" => warm_lut(33),
        "twist" => twist_lut(17),
        other => panic!("lut.id thử không biết: {other}"),
    })
}

/// Lưu ảnh sRGB mã hóa dạng 16-bit (làm tròn v*65535) để làm golden: "EDPG", rộng u32, cao u32, rồi u16 little-endian.
pub fn golden_bytes(img: &ImageBuf) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + img.data.len() * 2);
    out.extend_from_slice(b"EDPG");
    out.extend_from_slice(&img.width.to_le_bytes());
    out.extend_from_slice(&img.height.to_le_bytes());
    for v in &img.data {
        out.extend_from_slice(&((v.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes());
    }
    out
}

pub fn parse_golden(bytes: &[u8]) -> Result<ImageBuf, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"EDPG" {
        return Err("không phải tệp golden EDPG".into());
    }
    let w = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let h = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    let n = w as usize * h as usize * 3;
    if bytes.len() != 12 + n * 2 {
        return Err(format!("độ dài {} khác kỳ vọng {}", bytes.len(), 12 + n * 2));
    }
    let data = bytes[12..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as f32 / 65535.0).collect();
    ImageBuf::new(w, h, data)
}

/// Các ảnh thử dùng cho golden: (tên, ảnh). Kích thước nhỏ để golden gọn.
pub fn golden_images() -> Vec<(&'static str, ImageBuf)> {
    vec![
        ("gray_ramp", gray_ramp(128, 4)),
        ("chart24", chart24(6)),
        ("gradient", gradient(61, 47)),
        ("noise_unit", noise(53, 41, 0.0, 1.0, 11)),
        ("noise_hdr", noise(37, 29, -0.05, 3.0, 12)),
        ("sat_grid", sat_grid(2)),
    ]
}

/// Số đo sai khác giữa hai ảnh sRGB mã hóa cùng kích thước.
#[derive(Clone, Debug, Default)]
pub struct Diff {
    pub max_de2000: f64,
    pub mean_de2000: f64,
    pub max_level8: u32,
    pub pixels: usize,
}

pub fn diff(a: &ImageBuf, b: &ImageBuf) -> Diff {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let n = a.width as usize * a.height as usize;
    let mut d = Diff { pixels: n, ..Default::default() };
    let mut sum = 0.0;
    for i in 0..n {
        let pa = [a.data[i * 3] as f64, a.data[i * 3 + 1] as f64, a.data[i * 3 + 2] as f64];
        let pb = [b.data[i * 3] as f64, b.data[i * 3 + 1] as f64, b.data[i * 3 + 2] as f64];
        let de = delta_e2000_srgb(pa, pb);
        sum += de;
        d.max_de2000 = d.max_de2000.max(de);
        for c in 0..3 {
            let (qa, qb) = ((pa[c] * 255.0).round() as i32, (pb[c] * 255.0).round() as i32);
            d.max_level8 = d.max_level8.max((qa - qb).unsigned_abs());
        }
    }
    d.mean_de2000 = sum / n as f64;
    d
}

/// Như `diff` nhưng cho hai ảnh mã hóa theo cùng một đích màu (ΔE2000 đo bằng `dest_encoded_to_lab`).
pub fn diff_dest(space: edp_core::OutputSpace, a: &ImageBuf, b: &ImageBuf) -> Diff {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let n = a.width as usize * a.height as usize;
    let mut d = Diff { pixels: n, ..Default::default() };
    let mut sum = 0.0;
    for i in 0..n {
        let pa = [a.data[i * 3] as f64, a.data[i * 3 + 1] as f64, a.data[i * 3 + 2] as f64];
        let pb = [b.data[i * 3] as f64, b.data[i * 3 + 1] as f64, b.data[i * 3 + 2] as f64];
        let de = crate::reference::color::delta_e2000_dest(space, pa, pb);
        sum += de;
        d.max_de2000 = d.max_de2000.max(de);
        for c in 0..3 {
            let (qa, qb) = ((pa[c] * 255.0).round() as i32, (pb[c] * 255.0).round() as i32);
            d.max_level8 = d.max_level8.max((qa - qb).unsigned_abs());
        }
    }
    d.mean_de2000 = sum / n as f64;
    d
}

/// Dung sai giữa các backend và so với tham chiếu CPU (color-pipeline.md mục 8): ΔE2000 tối đa < 1, lệch 8-bit tối đa 1.
pub fn within_tolerance(d: &Diff) -> bool {
    d.max_de2000 < 1.0 && d.max_level8 <= 1
}

/// Tìm cửa sổ `win_w` × `win_h` (căn theo ô `step` × `step`) có điểm cao nhất, điểm = `score(s, area)` với `s` là số pixel vượt 1,0 (kênh lớn nhất > 1,0)
/// trong cửa sổ và `area` là số pixel của cửa sổ. Xác định: hòa thì lấy cửa sổ đầu tiên theo thứ tự hàng rồi cột; ảnh không lớn hơn cửa sổ thì trả (0, 0).
fn window_by(img: &ImageBuf, win_w: u32, win_h: u32, step: u32, score: impl Fn(u64, u64) -> u64) -> (u32, u32) {
    assert!(step > 0 && win_w >= step && win_h >= step);
    if img.width <= win_w || img.height <= win_h {
        return (0, 0);
    }
    let (cw, ch) = ((img.width / step) as usize, (img.height / step) as usize);
    let mut cells = vec![0u32; cw * ch];
    for y in 0..ch * step as usize {
        for x in 0..cw * step as usize {
            let i = (y * img.width as usize + x) * 3;
            if img.data[i].max(img.data[i + 1]).max(img.data[i + 2]) > 1.0 {
                cells[(y / step as usize) * cw + x / step as usize] += 1;
            }
        }
    }
    let (wc, hc) = ((win_w / step) as usize, (win_h / step) as usize);
    let area = (wc * hc) as u64 * (step as u64) * (step as u64);
    let mut best = (0u64, 0usize, 0usize);
    for cy in 0..=ch.saturating_sub(hc) {
        for cx in 0..=cw.saturating_sub(wc) {
            let mut s = 0u64;
            for yy in cy..cy + hc {
                for xx in cx..cx + wc {
                    s += cells[yy * cw + xx] as u64;
                }
            }
            let sc = score(s, area);
            if sc > best.0 {
                best = (sc, cx, cy);
            }
        }
    }
    (best.1 as u32 * step, best.2 as u32 * step)
}

/// Góc trên trái (x, y) của cửa sổ có nhiều pixel vượt 1,0 nhất (lưới ô `step`). Dùng chọn vùng cắt cho test engine với dữ liệu đã phục hồi
/// vùng cháy (spec GĐ1c2 mục 3.5): đảm bảo cửa sổ chứa dữ liệu vượt 1,0.
pub fn brightest_window(img: &ImageBuf, win_w: u32, win_h: u32, step: u32) -> (u32, u32) {
    window_by(img, win_w, win_h, step, |s, _| s)
}

/// Góc trên trái của cửa sổ có biên giữa vùng vượt 1,0 và vùng không vượt (điểm = min(số pixel vượt, số pixel không vượt)): dùng cho gói ảnh duyệt,
/// nơi cần thấy cả biên vùng cháy lẫn độ chuyển sắc.
pub fn edge_window(img: &ImageBuf, win_w: u32, win_h: u32, step: u32) -> (u32, u32) {
    window_by(img, win_w, win_h, step, |s, area| s.min(area - s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brightest_window_finds_the_block_with_most_pixels_above_one() {
        let (w, h) = (256u32, 192u32);
        let mut data = vec![0.5f32; (w * h * 3) as usize];
        // một khối 64x64 tại (128, 64) có mọi pixel > 1,0; vài pixel lẻ ở nơi khác
        for y in 64..128u32 {
            for x in 128..192u32 {
                data[((y * w + x) * 3) as usize + 1] = 1.5;
            }
        }
        data[0] = 2.0;
        let img = ImageBuf::new(w, h, data).unwrap();
        assert_eq!(brightest_window(&img, 64, 64, 32), (128, 64));
        let (bx, by) = brightest_window(&img, 128, 128, 32);
        assert!(bx <= 128 && bx + 128 > 128 && by <= 64 && by + 128 > 64, "cửa sổ 128x128 phải phủ khối sáng: ({bx}, {by})");
        // ảnh không có pixel vượt 1,0: trả (0, 0)
        let flat = ImageBuf::new(w, h, vec![0.5; (w * h * 3) as usize]).unwrap();
        assert_eq!(brightest_window(&flat, 64, 64, 32), (0, 0));
        // ảnh nhỏ hơn cửa sổ
        assert_eq!(brightest_window(&img, 512, 512, 64), (0, 0));
    }

    #[test]
    fn edge_window_prefers_a_window_split_between_bright_and_not_bright() {
        let (w, h) = (256u32, 128u32);
        let mut data = vec![0.5f32; (w * h * 3) as usize];
        // nửa phải (x >= 128) toàn pixel vượt 1,0: biên dọc tại x = 128
        for y in 0..h {
            for x in 128..w {
                data[((y * w + x) * 3) as usize] = 1.4;
            }
        }
        let img = ImageBuf::new(w, h, data).unwrap();
        let (x, _y) = edge_window(&img, 64, 64, 32);
        assert_eq!(x, 96, "cửa sổ 64 rộng quanh biên x = 128 phải bắt đầu ở x = 96");
        // brightest_window thì chọn cửa sổ hoàn toàn trong vùng sáng (đầu tiên theo thứ tự quét)
        let (bx, _) = brightest_window(&img, 64, 64, 32);
        assert!(bx >= 128, "{bx}");
    }

    #[test]
    fn lcg_is_deterministic_and_in_range() {
        let mut a = Lcg(5);
        let mut b = Lcg(5);
        for _ in 0..1000 {
            let (x, y) = (a.next_f32(), b.next_f32());
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn cases_have_unique_names() {
        let cs = cases();
        let mut names: Vec<&str> = cs.iter().map(|c| c.name.as_str()).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "tên ca trùng");
        assert!(cs.iter().any(|c| c.name == "wb_k50000") && cs.iter().any(|c| c.name == "all_b1") && cs.iter().any(|c| c.name == "contrast_p100"));
        assert!(cs.iter().any(|c| c.name == "hsl_all_mixed") && cs.iter().any(|c| c.name == "color_all") && cs.iter().any(|c| c.name == "grade_balance_blend"));
        assert!(cs.iter().any(|c| c.name == "clarity_sharpen") && cs.iter().any(|c| c.name == "all_b3") && !cs.iter().any(|c| c.name == "sharpen_scale_half"));
        // mọi ca của GĐ1a vẫn có mặt với tên cũ
        for (name, _) in recipes() {
            assert!(cs.iter().any(|c| c.name == name), "{name}");
        }
        for c in &cs {
            if c.recipe.lut.is_some() {
                assert!(lut_for(&c.recipe).is_some());
            }
        }
    }

    #[test]
    fn sat_grid_has_216_distinct_cells_and_many_out_of_srgb_pixels() {
        let g = sat_grid(2);
        assert_eq!((g.width, g.height), (36, 24));
        assert_eq!(g.pixel(0, 0), g.pixel(1, 1));
        let mut cells = std::collections::BTreeSet::new();
        let mut outside = 0;
        for cy in 0..12 {
            for cx in 0..18 {
                let p = g.pixel(cx * 2, cy * 2);
                cells.insert(p.map(|v| v.to_bits()));
                let s = crate::reference::color::mat_vec(&crate::reference::color::rec2020_to_srgb(), &p.map(|v| v as f64));
                if s.iter().any(|v| *v < 0.0 || *v > 1.0) {
                    outside += 1;
                }
            }
        }
        assert_eq!(cells.len(), 216);
        assert!(outside > 100, "{outside}");
    }

    #[test]
    fn detail_image_and_cases_are_valid() {
        let img = detail_image(64, 48);
        assert!(img.data.iter().all(|v| (0.0..0.8).contains(v)));
        assert_ne!(img.pixel(3, 3), img.pixel(20, 3));
        let cs = detail_cases();
        assert!(cs.len() >= 10 && cs.iter().any(|c| c.0 == "all_b3") && cs.iter().any(|c| c.2 != 1.0));
        for (_, r, _) in &cs {
            if r.lut.is_some() {
                assert!(lut_for(r).is_some());
            }
        }
    }

    #[test]
    fn chart_and_recipes_build() {
        let c = chart24(4);
        assert_eq!((c.width, c.height), (24, 16));
        assert_eq!(c.pixel(0, 0), c.pixel(3, 3)); // cùng một ô
        let rs = recipes();
        assert!(rs.len() >= 12);
        assert!(rs.iter().any(|(n, _)| n == "curve_32pts"));
        for (_, r) in &rs {
            if r.lut.is_some() {
                assert!(lut_for(r).is_some());
            }
        }
    }

    #[test]
    fn diff_of_identical_images_is_zero() {
        let img = noise(8, 8, 0.0, 1.0, 3);
        let d = diff(&img, &img);
        assert_eq!(d.max_de2000, 0.0);
        assert_eq!(d.max_level8, 0);
        assert!(within_tolerance(&d));
    }

    #[test]
    fn golden_roundtrip_within_16bit_quantization() {
        let img = noise(9, 7, 0.0, 1.0, 5);
        let back = parse_golden(&golden_bytes(&img)).unwrap();
        assert_eq!((back.width, back.height), (9, 7));
        for (a, b) in img.data.iter().zip(back.data.iter()) {
            assert!((a - b).abs() <= 0.5 / 65535.0 + 1e-7);
        }
        assert!(parse_golden(b"XXXX").is_err());
        let mut bad = golden_bytes(&img);
        bad.pop();
        assert!(parse_golden(&bad).is_err());
    }

    #[test]
    fn diff_detects_difference() {
        let a = noise(8, 8, 0.2, 0.8, 3);
        let mut b = a.clone();
        b.data[0] += 0.1;
        let d = diff(&a, &b);
        assert!(d.max_level8 >= 25 && !within_tolerance(&d));
    }
}
