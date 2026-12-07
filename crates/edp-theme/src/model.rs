//! Mô hình Theme: đọc từ JSON và kiểm hợp lệ (spec mục 3.2). Trường lạ ở mọi cấp bị từ chối.
use edp_core::Recipe;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Name {
    pub en: String,
    pub vi: String,
}

/// Chuẩn hóa phơi sáng: chỉ `auto` ở GĐ2b.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExposureMode {
    #[default]
    Auto,
}

/// Cân bằng trắng của chủ đề. `Auto` hoạt động như `as_shot` ở GĐ2b (chưa có ước lượng tự động).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WbSetting {
    #[default]
    Auto,
    AsShot,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Targets {
    #[serde(default = "default_mid_gray")]
    pub mid_gray_luma: f64,
}

fn default_mid_gray() -> f64 {
    0.18
}

impl Default for Targets {
    fn default() -> Self {
        Targets { mid_gray_luma: 0.18 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Normalize {
    #[serde(default)]
    pub exposure: ExposureMode,
    /// EV cộng thêm sau chuẩn hóa (khẩu vị của chủ đề), mặc định 0.
    #[serde(default)]
    pub exposure_offset: f64,
    #[serde(default)]
    pub wb: WbSetting,
    #[serde(default)]
    pub targets: Targets,
}

/// Cân bằng trắng cho vùng da (GĐ2g): `Global` giữ hành vi trước (`base.wb` theo ước lượng toàn ảnh); `SkinOnly` giữ `as_shot` toàn ảnh
/// và sửa nhiệt độ màu riêng cho lớp da.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkinWb {
    Global,
    SkinOnly,
}

fn default_skin_wb() -> SkinWb {
    SkinWb::Global
}

/// Chỉnh tự động theo người trong ảnh (GĐ2g, spec mục 3.5): lớp da nâng hoặc hạ để độ sáng da đạt `skin_target_luma`, lớp nền hạ `background_ev`.
/// Chỉ thêm lớp khi tỷ lệ người từ `min_person_fraction` trở lên. Vắng mặt (chủ đề cũ) thì không thêm lớp nào.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    /// 0…1.
    pub min_person_fraction: f64,
    /// Mức đích của độ sáng da (luma tuyến tính sau chuẩn hóa phơi sáng, trước vùng tông), (0, 1].
    pub skin_target_luma: f64,
    /// [thấp, cao] của EV lớp da, trong [−5, 5].
    pub skin_ev_range: [f64; 2],
    /// EV của lớp nền, [−5, 0]; 0 thì không thêm lớp nền.
    pub background_ev: f64,
    #[serde(default = "default_skin_wb")]
    pub skin_wb: SkinWb,
}

/// Số liệu ảnh dùng trong điều kiện. `SkinFraction` có khi nơi gọi điền `Analysis.skin_fraction` (GĐ2d); `DominantHue` chưa có. Quy tắc dùng số liệu vắng bị bỏ qua khi áp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    MeanLuma,
    LumaP05,
    LumaP95,
    ClippedHighlights,
    ClippedShadows,
    MeanSaturation,
    MeanHueWarmth,
    SkinFraction,
    DominantHue,
}

impl Metric {
    pub fn name(self) -> &'static str {
        match self {
            Metric::MeanLuma => "mean_luma",
            Metric::LumaP05 => "luma_p05",
            Metric::LumaP95 => "luma_p95",
            Metric::ClippedHighlights => "clipped_highlights",
            Metric::ClippedShadows => "clipped_shadows",
            Metric::MeanSaturation => "mean_saturation",
            Metric::MeanHueWarmth => "mean_hue_warmth",
            Metric::SkinFraction => "skin_fraction",
            Metric::DominantHue => "dominant_hue",
        }
    }

}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Op {
    #[serde(rename = ">")]
    Gt,
    #[serde(rename = ">=")]
    Ge,
    #[serde(rename = "<")]
    Lt,
    #[serde(rename = "<=")]
    Le,
    #[serde(rename = "==")]
    Eq,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cmp {
    pub metric: Metric,
    pub op: Op,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllCond {
    pub all: Vec<Cond>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnyCond {
    pub any: Vec<Cond>,
}

/// Điều kiện: một so sánh, hoặc `all` hay `any` chứa danh sách điều kiện (lồng được).
#[derive(Clone, Debug, PartialEq)]
pub enum Cond {
    All(AllCond),
    Any(AnyCond),
    Cmp(Cmp),
}

/// Đọc theo khóa có mặt (`all`, `any`, hay `metric`) để lỗi nêu đúng nguyên nhân thay vì "không khớp biến thể nào".
impl<'de> Deserialize<'de> for Cond {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        if v.get("all").is_some() {
            serde_json::from_value::<AllCond>(v).map(Cond::All).map_err(D::Error::custom)
        } else if v.get("any").is_some() {
            serde_json::from_value::<AnyCond>(v).map(Cond::Any).map_err(D::Error::custom)
        } else {
            serde_json::from_value::<Cmp>(v).map(Cond::Cmp).map_err(D::Error::custom)
        }
    }
}

/// Hành động trên một đường dẫn số của Recipe, ví dụ `tone.highlights`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Set { path: String, value: f64 },
    Add { path: String, value: f64 },
    Scale { path: String, factor: f64 },
    Clamp { path: String, min: f64, max: f64 },
}

impl Action {
    pub fn path(&self) -> &str {
        match self {
            Action::Set { path, .. } | Action::Add { path, .. } | Action::Scale { path, .. } | Action::Clamp { path, .. } => path,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub when: Cond,
    pub then: Action,
}

/// Mục tiêu đo của ảnh KẾT QUẢ cho chủ đề thích ứng (GĐ1d17, spec mục 3.2): mỗi trường là khoảng [thấp, cao] hoặc vắng mặt (không ràng buộc).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    #[serde(default)]
    pub l_median: Option<[f64; 2]>,
    #[serde(default)]
    pub l_spread: Option<[f64; 2]>,
    #[serde(default)]
    pub chroma_mean: Option<[f64; 2]>,
    #[serde(default)]
    pub warmth: Option<[f64; 2]>,
    #[serde(default)]
    pub clip_hi_max: Option<f64>,
    #[serde(default)]
    pub noise: Option<NoiseTarget>,
}

/// Điều chỉnh khử nhiễu và làm nét theo mức nhiễu đo được của ảnh vào: σ ≤ `sigma_lo` thì không đổi, σ ≥ `sigma_hi` thì đạt hết mức.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoiseTarget {
    #[serde(default)]
    pub sigma_lo: f64,
    #[serde(default)]
    pub sigma_hi: f64,
    #[serde(default)]
    pub denoise_luma_max: f64,
    #[serde(default)]
    pub denoise_chroma_max: f64,
    #[serde(default)]
    pub sharpen_min: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub id: String,
    pub version: u32,
    pub name: Name,
    pub base_recipe: Recipe,
    pub normalize: Normalize,
    pub rules: Vec<Rule>,
    pub preview: Option<String>,
    /// Chỉnh tự động theo người trong ảnh (GĐ2g); `None` thì chủ đề không thêm lớp vùng.
    pub subject: Option<Subject>,
    /// Mục tiêu đo cho chủ đề thích ứng (GĐ1d17); `None` thì chủ đề không thích ứng và Recipe giữ như trước.
    pub target: Option<Target>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTheme {
    id: String,
    version: u32,
    name: Name,
    base_recipe: Value,
    #[serde(default)]
    normalize: Normalize,
    #[serde(default)]
    rules: Vec<Rule>,
    #[serde(default)]
    preview: Option<String>,
    #[serde(default)]
    subject: Option<Subject>,
    #[serde(default)]
    target: Option<Target>,
}

/// Recipe đầy đủ làm mẫu: mọi trường (kể cả `tone.curve` và `lut`) có mặt để lấy tập khóa và đường dẫn số hợp lệ.
fn template() -> Value {
    let r = Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}},"lut":{"id":"x.cube"}}"#).expect("Recipe mẫu hợp lệ");
    serde_json::to_value(&r).expect("Recipe tuần tự hóa được")
}

fn collect_numeric_paths(v: &Value, prefix: &str, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                let p = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                collect_numeric_paths(x, &p, out);
            }
        }
        Value::Number(_) => {
            out.insert(prefix.to_string());
        }
        _ => {}
    }
}

/// Các đường dẫn số mà quy tắc được phép sửa: mọi trường số của Recipe trừ `version` và `base.*` (chủ đề không ghi đè kết quả chuẩn hóa).
pub(crate) fn rule_paths() -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    collect_numeric_paths(&template(), "", &mut all);
    all.retain(|p| p != "version" && !p.starts_with("base."));
    all
}

/// Khóa nào của `base` không có trong `full` (đệ quy theo đối tượng; mảng và giá trị lá không kiểm).
fn unknown_keys(base: &Value, full: &Value, prefix: &str, out: &mut Vec<String>) {
    if let (Value::Object(b), Value::Object(f)) = (base, full) {
        for (k, x) in b {
            let p = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
            match f.get(k) {
                None => out.push(p),
                Some(fx) => unknown_keys(x, fx, &p, out),
            }
        }
    }
}

fn check_subject(s: &Subject, theme: &str) -> Result<(), String> {
    let [lo, hi] = s.skin_ev_range;
    if !(s.min_person_fraction.is_finite() && (0.0..=1.0).contains(&s.min_person_fraction)) {
        return Err(format!("chủ đề {theme}: subject.min_person_fraction {} ngoài [0, 1]", s.min_person_fraction));
    }
    if !(s.skin_target_luma.is_finite() && s.skin_target_luma > 0.0 && s.skin_target_luma <= 1.0) {
        return Err(format!("chủ đề {theme}: subject.skin_target_luma {} ngoài (0, 1]", s.skin_target_luma));
    }
    if !(lo.is_finite() && hi.is_finite() && lo <= hi && lo >= -5.0 && hi <= 5.0) {
        return Err(format!("chủ đề {theme}: subject.skin_ev_range [{lo}, {hi}] không hợp lệ (cần thấp ≤ cao, trong [-5, 5])"));
    }
    if !(s.background_ev.is_finite() && (-5.0..=0.0).contains(&s.background_ev)) {
        return Err(format!("chủ đề {theme}: subject.background_ev {} ngoài [-5, 0]", s.background_ev));
    }
    Ok(())
}

fn check_target(t: &Target, theme: &str) -> Result<(), String> {
    let range = |name: &str, r: Option<[f64; 2]>, lo: f64, hi: f64| -> Result<(), String> {
        match r {
            Some([a, b]) if !(a.is_finite() && b.is_finite() && a <= b && a >= lo && b <= hi) => {
                Err(format!("chủ đề {theme}: target.{name} [{a}, {b}] không hợp lệ (cần thấp ≤ cao, trong [{lo}, {hi}])"))
            }
            _ => Ok(()),
        }
    };
    range("l_median", t.l_median, 0.0, 1.0)?;
    range("l_spread", t.l_spread, 0.0, 1.0)?;
    range("chroma_mean", t.chroma_mean, 0.0, 0.5)?;
    range("warmth", t.warmth, -0.2, 0.2)?;
    if let Some(c) = t.clip_hi_max {
        if !(c.is_finite() && (0.0..=1.0).contains(&c)) {
            return Err(format!("chủ đề {theme}: target.clip_hi_max {c} ngoài [0, 1]"));
        }
    }
    if let Some(n) = &t.noise {
        if !(n.sigma_lo.is_finite() && n.sigma_hi.is_finite() && n.sigma_lo > 0.0 && n.sigma_lo < n.sigma_hi) {
            return Err(format!("chủ đề {theme}: target.noise cần 0 < sigma_lo < sigma_hi (có {} và {})", n.sigma_lo, n.sigma_hi));
        }
        for (name, v, hi) in [("denoise_luma_max", n.denoise_luma_max, 100.0), ("denoise_chroma_max", n.denoise_chroma_max, 100.0), ("sharpen_min", n.sharpen_min, 150.0)] {
            if !(v.is_finite() && (0.0..=hi).contains(&v)) {
                return Err(format!("chủ đề {theme}: target.noise.{name} {v} ngoài [0, {hi}]"));
            }
        }
    }
    Ok(())
}

fn check_cond(c: &Cond, rule: &str, theme: &str) -> Result<(), String> {
    match c {
        Cond::Cmp(m) => {
            if !m.value.is_finite() {
                return Err(format!("chủ đề {theme}, quy tắc {rule}: giá trị so sánh không hữu hạn"));
            }
            Ok(())
        }
        Cond::All(a) => {
            if a.all.is_empty() {
                return Err(format!("chủ đề {theme}, quy tắc {rule}: all rỗng"));
            }
            a.all.iter().try_for_each(|x| check_cond(x, rule, theme))
        }
        Cond::Any(a) => {
            if a.any.is_empty() {
                return Err(format!("chủ đề {theme}, quy tắc {rule}: any rỗng"));
            }
            a.any.iter().try_for_each(|x| check_cond(x, rule, theme))
        }
    }
}

impl Theme {
    /// Đọc và kiểm một Theme từ JSON. Lỗi là chuỗi tiếng Việt có tên chủ đề và quy tắc.
    pub fn from_json(s: &str) -> Result<Theme, String> {
        let raw: RawTheme = serde_json::from_str(s).map_err(|e| format!("JSON Theme sai: {e}"))?;
        let t = &raw.id;
        if raw.id.is_empty() {
            return Err("Theme có id rỗng".into());
        }
        if raw.version < 1 {
            return Err(format!("chủ đề {t}: version phải từ 1"));
        }
        let mut unknown = Vec::new();
        unknown_keys(&raw.base_recipe, &template(), "", &mut unknown);
        // GĐ1d20: chủ đề có thể mang hiệu ứng (`effects`, ví dụ Dreamy: glow và soft nhẹ), Recipe::from_json kiểm từng hiệu ứng
        unknown.retain(|k| k != "theme" && k != "effects");
        if !unknown.is_empty() || raw.base_recipe.get("theme").is_some() {
            return Err(format!("chủ đề {t}: base_recipe có trường lạ hoặc không được phép: {}", if unknown.is_empty() { "theme".to_string() } else { unknown.join(", ") }));
        }
        let base_recipe = Recipe::from_json(&raw.base_recipe.to_string()).map_err(|e| format!("chủ đề {t}: base_recipe không hợp lệ: {e}"))?;
        if base_recipe.base.exposure != 0.0 || base_recipe.base.wb != edp_core::recipe::Wb::default() {
            return Err(format!("chủ đề {t}: base_recipe không được đặt base.exposure hay base.wb (kết quả chuẩn hóa không bị chủ đề ghi đè)"));
        }
        let n = &raw.normalize;
        if !(n.targets.mid_gray_luma > 0.0 && n.targets.mid_gray_luma <= 1.0) {
            return Err(format!("chủ đề {t}: normalize.targets.mid_gray_luma {} ngoài (0, 1]", n.targets.mid_gray_luma));
        }
        if !(n.exposure_offset.is_finite() && n.exposure_offset.abs() <= 5.0) {
            return Err(format!("chủ đề {t}: normalize.exposure_offset {} ngoài [-5, 5]", n.exposure_offset));
        }
        if let Some(s) = &raw.subject {
            check_subject(s, t)?;
        }
        if let Some(tg) = &raw.target {
            check_target(tg, t)?;
        }
        let paths = rule_paths();
        let mut seen = BTreeSet::new();
        for r in &raw.rules {
            if r.id.is_empty() || !seen.insert(r.id.clone()) {
                return Err(format!("chủ đề {t}: id quy tắc rỗng hoặc trùng ({:?})", r.id));
            }
            check_cond(&r.when, &r.id, t)?;
            let path = r.then.path();
            if !paths.contains(path) {
                return Err(format!("chủ đề {t}, quy tắc {}: đường dẫn {path} không phải trường số hợp lệ của Recipe (hoặc nằm dưới base.)", r.id));
            }
            let finite = match &r.then {
                Action::Set { value, .. } | Action::Add { value, .. } => value.is_finite(),
                Action::Scale { factor, .. } => factor.is_finite(),
                Action::Clamp { min, max, .. } => {
                    if !(min.is_finite() && max.is_finite()) {
                        false
                    } else if min > max {
                        return Err(format!("chủ đề {t}, quy tắc {}: clamp có min {min} lớn hơn max {max}", r.id));
                    } else {
                        true
                    }
                }
            };
            if !finite {
                return Err(format!("chủ đề {t}, quy tắc {}: giá trị hành động không hữu hạn", r.id));
            }
        }
        Ok(Theme { id: raw.id, version: raw.version, name: raw.name, base_recipe, normalize: raw.normalize, rules: raw.rules, preview: raw.preview, subject: raw.subject, target: raw.target })
    }
}
