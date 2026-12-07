//! Vòng kiểm bằng số đo (GĐ1d18 bước 4, spec mục 3.4): từ thay đổi thanh và hiệu ứng đã áp suy ra kỳ vọng đo được
//! trên ảnh đã render (toàn ảnh, da, nền, người), đo trước và sau; kỳ vọng chưa đạt được sửa một vòng (biên độ ×2).
//! Hàm render là tham số: máy chủ truyền `render_for_measure`, test truyền render giả.

use crate::ai_apply::{set_slider, Applied, EffectChange, SliderChange};
use edp_analyze::oklab_srgb_linear;
use edp_core::ImageBuf;
use edp_engine::reference::color::srgb_decode;
use serde_json::Value;

/// Vùng đo: toàn ảnh, da (mặt nạ `skin`), người (`person`), nền (1 − người).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Whole,
    Skin,
    Background,
    Person,
}

/// Số đo của một vùng trên ảnh sRGB đã render (Oklab).
#[derive(Clone, Debug, PartialEq)]
pub struct RegionMetrics {
    pub l_median: f64,
    pub l_p25: f64,
    pub l_p90: f64,
    /// p95 − p05 của L.
    pub spread: f64,
    /// b trung bình (dương là ấm).
    pub warmth: f64,
    /// a trung bình (dương là magenta).
    pub tint: f64,
    /// Chroma trung bình.
    pub chroma: f64,
    pub n: u64,
}

/// Mặt nạ mềm của mô hình (0..1), kích thước `w × h`; `person` và `skin` có thể vắng (ảnh không có người).
pub struct RegionMasks {
    pub w: u32,
    pub h: u32,
    pub skin: Option<Vec<f32>>,
    pub person: Option<Vec<f32>>,
}

/// Kỳ vọng đo được suy từ một thay đổi. `dir` là +1 hoặc −1; `source` là `vùng:khóa` hoặc `effect:mẫu`.
#[derive(Clone, Debug, PartialEq)]
pub struct Expectation {
    pub region: Region,
    pub metric: &'static str,
    pub dir: i8,
    pub source: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    Fixed,
    Fail,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub exp: Expectation,
    /// NaN khi vùng quá nhỏ để đo (dưới 1% điểm ảnh).
    pub before: f64,
    pub after: f64,
    pub outcome: Outcome,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verified {
    pub recipe: Value,
    pub checks: Vec<Check>,
    pub outside_warning: Option<String>,
}

/// Mẫu hiệu ứng ánh sáng: thêm thì L trung vị toàn ảnh tăng (dải `what` của GĐ1d18 bước 4).
const LIGHT_EFFECTS: [&str; 13] = [
    "sunlight", "backlight", "rim", "halo", "spotlight", "glow", "leak", "flare", "shafts", "dapple", "window", "goldenhour", "mist",
];
/// Ngưỡng đổi tối thiểu: L 0,01; chroma 0,003; a và b 0,002.
const L_THRESHOLD: f64 = 0.01;
const CHROMA_THRESHOLD: f64 = 0.003;
const AB_THRESHOLD: f64 = 0.002;
/// Tối thiểu 1% điểm ảnh để đo vùng.
const MIN_FRACTION: f64 = 0.01;
/// Ngưỡng đổi L trung vị phần ngoài vùng để cảnh báo.
const OUTSIDE_L_THRESHOLD: f64 = 0.02;

/// Đo một vùng. `weight` (cùng số điểm ảnh) chọn điểm có giá trị ≥ 0,5; `None` là toàn ảnh.
/// Trả `None` khi số điểm được chọn dưới 1% ảnh.
pub fn region_metrics(out: &ImageBuf, weight: Option<&[f32]>) -> Option<RegionMetrics> {
    let total = out.width as usize * out.height as usize;
    let mut ls: Vec<f64> = Vec::new();
    let (mut sa, mut sb, mut sc) = (0.0, 0.0, 0.0);
    for i in 0..total {
        if let Some(w) = weight {
            if w.get(i).copied().unwrap_or(0.0) < 0.5 {
                continue;
            }
        }
        let p = &out.data[i * 3..i * 3 + 3];
        let (r, g, b) = (srgb_decode(p[0] as f64), srgb_decode(p[1] as f64), srgb_decode(p[2] as f64));
        let (l, a, bb) = oklab_srgb_linear(r, g, b);
        ls.push(l);
        sa += a;
        sb += bb;
        sc += (a * a + bb * bb).sqrt();
    }
    let n = ls.len();
    if n == 0 || (n as f64) < MIN_FRACTION * total as f64 {
        return None;
    }
    ls.sort_by(|x, y| x.total_cmp(y));
    let q = |p: f64| ls[((p * (n - 1) as f64).round() as usize).min(n - 1)];
    let nf = n as f64;
    Some(RegionMetrics {
        l_median: q(0.5),
        l_p25: q(0.25),
        l_p90: q(0.9),
        spread: q(0.95) - q(0.05),
        warmth: sb / nf,
        tint: sa / nf,
        chroma: sc / nf,
        n: n as u64,
    })
}

/// Lấy mẫu gần nhất mặt nạ `mw × mh` về `w × h`.
fn resample(mask: &[f32], mw: u32, mh: u32, w: u32, h: u32) -> Vec<f32> {
    let (mw, mh, w, h) = (mw as u64, mh as u64, w as u64, h as u64);
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        let sy = (y * mh / h.max(1)).min(mh.max(1) - 1);
        for x in 0..w {
            let sx = (x * mw / w.max(1)).min(mw.max(1) - 1);
            out.push(mask.get((sy * mw + sx) as usize).copied().unwrap_or(0.0));
        }
    }
    out
}

/// Độ thuộc vùng trên ảnh `w × h`; `None` khi vùng không có mặt nạ (ảnh không có người).
fn membership(region: Region, m: &RegionMasks, w: u32, h: u32) -> Option<Vec<f32>> {
    let person = || m.person.as_ref().map(|p| resample(p, m.w, m.h, w, h));
    match region {
        Region::Whole => Some(vec![1.0; w as usize * h as usize]),
        Region::Skin => m.skin.as_ref().map(|s| resample(s, m.w, m.h, w, h)),
        Region::Person => person(),
        Region::Background => person().map(|p| p.iter().map(|v| 1.0 - v).collect()),
    }
}

fn metric_value(m: &RegionMetrics, metric: &str) -> f64 {
    match metric {
        "l_median" => m.l_median,
        "l_p25" => m.l_p25,
        "l_p90" => m.l_p90,
        "spread" => m.spread,
        "warmth" => m.warmth,
        "tint" => m.tint,
        "chroma" => m.chroma,
        _ => f64::NAN,
    }
}

fn threshold(metric: &str) -> f64 {
    match metric {
        "chroma" => CHROMA_THRESHOLD,
        "warmth" | "tint" => AB_THRESHOLD,
        _ => L_THRESHOLD,
    }
}

fn region_of(scope: &str) -> Option<Region> {
    match scope {
        "whole" => Some(Region::Whole),
        "skin" => Some(Region::Skin),
        "background" => Some(Region::Background),
        "subject" => Some(Region::Person),
        _ => None,
    }
}

/// Khóa thanh → số đo. Bỏ qua `clarity` và `hsl-*-hue` (không có số đo rõ).
fn metric_of(key: &str) -> Option<&'static str> {
    if let Some(rest) = key.strip_prefix("hsl-") {
        return if rest.ends_with("-sat") {
            Some("chroma")
        } else if rest.ends_with("-lum") {
            Some("l_median")
        } else {
            None
        };
    }
    match key {
        "exposure" => Some("l_median"),
        "shadows" | "blacks" => Some("l_p25"),
        "highlights" | "whites" => Some("l_p90"),
        "contrast" => Some("spread"),
        "kelvin" | "temp" => Some("warmth"),
        "tint" => Some("tint"),
        "saturation" | "vibrance" => Some("chroma"),
        _ => None,
    }
}

/// Suy kỳ vọng từ thanh đã áp (chỉ dòng `applied` và đổi giá trị) và hiệu ứng `add`.
/// Các kỳ vọng cùng vùng và số đo: chiều giống nhau thì giữ một; mâu thuẫn thì bỏ cả nhóm.
pub fn expectations(sliders: &[SliderChange], effects: &[EffectChange]) -> Vec<Expectation> {
    let mut out: Vec<Expectation> = Vec::new();
    for s in sliders.iter().filter(|s| s.applied && s.to != s.from) {
        let (Some(region), Some(metric)) = (region_of(&s.scope), metric_of(&s.key)) else { continue };
        let dir = if s.to > s.from { 1 } else { -1 };
        out.push(Expectation { region, metric, dir, source: format!("{}:{}", s.scope, s.key) });
    }
    for e in effects.iter().filter(|e| e.op == "add") {
        if LIGHT_EFFECTS.contains(&e.what.as_str()) {
            out.push(Expectation { region: Region::Whole, metric: "l_median", dir: 1, source: format!("effect:{}", e.what) });
        } else if e.what == "vignette" {
            out.push(Expectation { region: Region::Whole, metric: "l_median", dir: -1, source: format!("effect:{}", e.what) });
        }
    }
    let mut keep: Vec<Expectation> = Vec::new();
    for e in &out {
        let same = |x: &&Expectation| x.region == e.region && x.metric == e.metric;
        if out.iter().filter(same).any(|x| x.dir != e.dir) {
            continue;
        }
        if keep.iter().any(|k| k.region == e.region && k.metric == e.metric) {
            continue;
        }
        keep.push(e.clone());
    }
    keep
}

/// Đo một vùng trên ảnh đã render, cho bộ đo gắn ảnh (GĐ1d18 Task 6). `None` khi vùng không đo được.
pub fn measure(out: &ImageBuf, region: Region, masks: &RegionMasks) -> Option<RegionMetrics> {
    let mem = membership(region, masks, out.width, out.height)?;
    region_metrics(out, Some(mem.as_slice()))
}

/// Giá trị số đo của mọi kỳ vọng trên một ảnh; NaN khi vùng không đo được.
fn values(exps: &[Expectation], img: &ImageBuf, masks: &RegionMasks) -> Vec<f64> {
    exps.iter()
        .map(|e| {
            let Some(mem) = membership(e.region, masks, img.width, img.height) else { return f64::NAN };
            region_metrics(img, Some(mem.as_slice())).map_or(f64::NAN, |m| metric_value(&m, e.metric))
        })
        .collect()
}

fn passes(e: &Expectation, before: f64, after: f64) -> bool {
    before.is_finite() && after.is_finite() && (e.dir as f64) * (after - before) > threshold(e.metric)
}

/// Đo phần ngoài vùng của thanh đã áp (chỉ khi mọi thanh cùng một vùng không phải toàn ảnh).
fn outside_warning(applied: &Applied, before: &ImageBuf, after: &ImageBuf, masks: &RegionMasks) -> Option<String> {
    let changed: Vec<&SliderChange> = applied.sliders.iter().filter(|s| s.applied && s.to != s.from).collect();
    let scope = changed.first()?.scope.clone();
    if scope == "whole" || changed.iter().any(|s| s.scope != scope) {
        return None;
    }
    let region = region_of(&scope)?;
    let outside = |img: &ImageBuf| -> Option<f64> {
        let inside = membership(region, masks, img.width, img.height)?;
        let out: Vec<f32> = inside.iter().map(|v| 1.0 - v).collect();
        region_metrics(img, Some(out.as_slice())).map(|m| m.l_median)
    };
    let (b, a) = (outside(before)?, outside(after)?);
    if (a - b).abs() > OUTSIDE_L_THRESHOLD {
        Some(format!("chỉ chỉnh vùng {scope} nhưng phần ngoài vùng đổi độ sáng trung vị {:.3}", a - b))
    } else {
        None
    }
}

/// Đo trước và sau, rồi một vòng sửa nếu có kỳ vọng chưa đạt. Vòng sửa đặt mỗi thanh gây lỗi về `from + 2·(to − from)`
/// (kẹp như `apply_ai`). Recipe vòng sửa chỉ được giữ khi số kỳ vọng đạt không giảm.
/// `as_shot_kelvin` là Kelvin hiển thị khi cân bằng trắng là As shot (như `apply_ai`).
pub fn verify<R>(before: &Value, applied: &Applied, as_shot_kelvin: f64, masks: &RegionMasks, mut render: R) -> Result<Verified, String>
where
    R: FnMut(&Value) -> Result<ImageBuf, String>,
{
    let exps = expectations(&applied.sliders, &applied.effects);
    let img_before = render(before)?;
    let img_after = render(&applied.recipe)?;
    let before_v = values(&exps, &img_before, masks);
    let after_v = values(&exps, &img_after, masks);
    let orig_ok: Vec<bool> = (0..exps.len()).map(|i| passes(&exps[i], before_v[i], after_v[i])).collect();

    let (mut chosen, mut chosen_after, mut chosen_ok) = (applied.recipe.clone(), after_v.clone(), orig_ok.clone());
    if orig_ok.iter().any(|ok| !ok) {
        let mut fixed = applied.recipe.clone();
        let mut changed = false;
        for s in applied.sliders.iter().filter(|s| s.applied && s.to != s.from) {
            let src = format!("{}:{}", s.scope, s.key);
            if exps.iter().enumerate().any(|(i, e)| e.source == src && !orig_ok[i]) {
                fixed = set_slider(&fixed, &s.scope, &s.key, s.from + 2.0 * (s.to - s.from), as_shot_kelvin);
                changed = true;
            }
        }
        if changed {
            let img_fix = render(&fixed)?;
            let fix_v = values(&exps, &img_fix, masks);
            let fix_ok: Vec<bool> = (0..exps.len()).map(|i| passes(&exps[i], before_v[i], fix_v[i])).collect();
            let n_orig = orig_ok.iter().filter(|x| **x).count();
            let n_fix = fix_ok.iter().filter(|x| **x).count();
            if n_fix >= n_orig {
                chosen = fixed;
                chosen_after = fix_v;
                chosen_ok = fix_ok;
            }
        }
    }

    let checks = exps
        .into_iter()
        .enumerate()
        .map(|(i, exp)| {
            let outcome = match (orig_ok[i], chosen_ok[i]) {
                (true, true) => Outcome::Pass,
                (false, true) => Outcome::Fixed,
                _ => Outcome::Fail,
            };
            Check { exp, before: before_v[i], after: chosen_after[i], outcome }
        })
        .collect();
    Ok(Verified { recipe: chosen, checks, outside_warning: outside_warning(applied, &img_before, &img_after, masks) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const W: u32 = 16;
    const H: u32 = 8;

    /// Render giả: nửa trái theo tổng `adjust.exposure` của lớp `mask.type == "skin"`, nửa phải theo `base.exposure`.
    fn fake(recipe: &Value) -> Result<ImageBuf, String> {
        let skin: f64 = recipe["layers"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|l| l["mask"]["type"] == "skin")
            .map(|l| l["adjust"]["exposure"].as_f64().unwrap_or(0.0))
            .sum();
        let base = recipe["base"]["exposure"].as_f64().unwrap_or(0.0);
        let mut data = Vec::new();
        for _ in 0..H {
            for x in 0..W {
                let v = (if x < W / 2 { 0.5 + 0.2 * skin } else { 0.5 + 0.2 * base }) as f32;
                data.extend_from_slice(&[v, v, v]);
            }
        }
        ImageBuf::new(W, H, data)
    }

    fn masks() -> RegionMasks {
        let skin: Vec<f32> = (0..W * H).map(|i| if (i % W) < W / 2 { 1.0 } else { 0.0 }).collect();
        RegionMasks { w: W, h: H, skin: Some(skin), person: None }
    }

    fn slider(scope: &str, key: &str, from: f64, to: f64, applied: bool) -> SliderChange {
        SliderChange { scope: scope.into(), key: key.into(), from, to, reason: String::new(), applied }
    }

    fn skin_layer(exp: f64) -> Value {
        json!({"id": "auto-skin", "enabled": true, "opacity": 100, "mask": {"type": "skin"}, "adjust": {"exposure": exp}})
    }

    fn applied_with(recipe: Value, sliders: Vec<SliderChange>) -> Applied {
        Applied { recipe, sliders, effects: vec![], skipped: vec![] }
    }

    #[test]
    fn skin_exposure_up_passes() {
        let before = json!({"base": {"exposure": 0.0}, "layers": []});
        let after = json!({"base": {"exposure": 0.0}, "layers": [skin_layer(1.0)]});
        let a = applied_with(after, vec![slider("skin", "exposure", 0.0, 1.0, true)]);
        let v = verify(&before, &a, 6500.0, &masks(), fake).unwrap();
        assert_eq!(v.checks.len(), 1);
        assert_eq!(v.checks[0].outcome, Outcome::Pass);
        assert!(v.outside_warning.is_none());
    }

    #[test]
    fn too_small_change_is_fixed_by_doubling() {
        // +0,04 đổi L khoảng 0,007 (dưới 0,01); ×2 cho khoảng 0,014 (đạt).
        let before = json!({"base": {"exposure": 0.0}, "layers": []});
        let after = json!({"base": {"exposure": 0.0}, "layers": [skin_layer(0.04)]});
        let a = applied_with(after, vec![slider("skin", "exposure", 0.0, 0.04, true)]);
        let v = verify(&before, &a, 6500.0, &masks(), fake).unwrap();
        assert_eq!(v.checks[0].outcome, Outcome::Fixed);
        assert_eq!(v.recipe["layers"][0]["adjust"]["exposure"], json!(0.08));
    }

    #[test]
    fn wrong_direction_fails() {
        let before = json!({"base": {"exposure": 0.0}, "layers": []});
        let after = json!({"base": {"exposure": 0.0}, "layers": [skin_layer(0.5)]});
        let a = applied_with(after, vec![slider("skin", "exposure", 1.0, 0.5, true)]);
        let v = verify(&before, &a, 6500.0, &masks(), fake).unwrap();
        assert_eq!(v.checks[0].outcome, Outcome::Fail);
    }

    #[test]
    fn conflicting_and_unapplied_expectations_are_dropped() {
        let sliders = vec![
            slider("skin", "exposure", 0.0, 1.0, true),
            slider("skin", "exposure", 0.0, -1.0, true),
            slider("whole", "saturation", 0.0, 10.0, true),
            slider("whole", "contrast", 0.0, 10.0, false),
        ];
        let exps = expectations(&sliders, &[EffectChange { op: "add".into(), what: "vignette".into(), reason: String::new() }]);
        assert_eq!(exps.len(), 2);
        assert_eq!(exps[0].metric, "chroma");
        assert_eq!(exps[0].dir, 1);
        assert_eq!(exps[1].source, "effect:vignette");
        assert_eq!(exps[1].dir, -1);
    }

    #[test]
    fn outside_warning_fires_when_other_region_changes() {
        let before = json!({"base": {"exposure": 0.0}, "layers": []});
        let after = json!({"base": {"exposure": 0.5}, "layers": [skin_layer(1.0)]});
        let a = applied_with(after, vec![slider("skin", "exposure", 0.0, 1.0, true)]);
        let v = verify(&before, &a, 6500.0, &masks(), fake).unwrap();
        assert!(v.outside_warning.is_some());
    }

    #[test]
    fn region_metrics_respects_weight_and_minimum() {
        let img = fake(&json!({"layers": [skin_layer(1.0)], "base": {"exposure": 0.0}})).unwrap();
        let m = masks();
        let left = membership(Region::Skin, &m, W, H).unwrap();
        let r = region_metrics(&img, Some(left.as_slice())).unwrap();
        assert_eq!(r.n, (W * H / 2) as u64);
        assert!(region_metrics(&img, Some(vec![0.0; (W * H) as usize].as_slice())).is_none());
    }
}
