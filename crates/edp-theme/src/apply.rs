//! Áp Theme: chuẩn hóa phơi sáng, chạy quy tắc, kẹp giá trị, ghi `theme` vào Recipe (spec mục 3.3 và 3.5).
use crate::model::{Action, Cmp, Cond, Metric, Op, SkinWb, Subject, Theme, WbSetting};
use edp_analyze::{analyze, person_fraction, skin_luma, Analysis, AnalyzeError, NormalizeParams, WbEstimate, WbReason};
use edp_core::recipe::{Wb, WbMode};
use edp_core::{ClampedField, ImageBuf, Layer, LayerAdjust, LayerMask, LayerMasks, MaskType, Recipe, SubjectMasks, ThemeRef};
use edp_core::mask_resolve::resolve_layer_masks;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub enum RuleStatus {
    /// Điều kiện đúng và hành động đã áp.
    Applied,
    /// Điều kiện sai.
    NotMatched,
    /// Quy tắc không đánh giá hoặc không áp được (lý do bằng tiếng Việt): số liệu chưa có, đường dẫn vắng mặt, kết quả không hữu hạn.
    Skipped(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuleOutcome {
    pub id: String,
    pub status: RuleStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThemeResult {
    pub recipe: Recipe,
    pub analysis: Analysis,
    pub rules: Vec<RuleOutcome>,
    pub clamped: Vec<ClampedField>,
    pub notes: Vec<String>,
    /// Mặt nạ cho các lớp vùng tự động của `recipe.layers` (khóa `skin`, `background`); rỗng khi không có lớp (GĐ2g).
    pub masks: LayerMasks,
    /// Số đo và quyết định của bước `subject` (GĐ2g); `None` khi chủ đề không có `subject` hoặc không có mặt nạ.
    pub subject: Option<SubjectInfo>,
}

/// Kết quả bước `subject` (GĐ2g): số đo và lớp đã thêm hoặc lý do bỏ qua.
#[derive(Clone, Debug, PartialEq)]
pub struct SubjectInfo {
    pub person_fraction: f64,
    /// Trung vị luma tuyến tính của da (sau chuẩn hóa phơi sáng và `exposure_offset`, trước vùng tông); `None` khi quá ít điểm da.
    pub skin_luma: Option<f64>,
    /// EV của lớp da (nếu có), nhiệt độ của lớp da (nếu có) và EV của lớp nền (nếu có).
    pub skin_ev: Option<f64>,
    pub skin_temp: Option<f64>,
    pub background_ev: Option<f64>,
    /// Đã thêm lớp `auto-clothes` (GĐ1d9a, trung tính: không đổi ảnh, có sẵn để chỉnh tiếp).
    pub clothes_layer: bool,
    /// Lý do không thêm một phần hoặc toàn bộ lớp (tiếng Việt).
    pub skipped: Vec<String>,
}

/// Một đơn vị `temp` của lớp = 0,6 mired (trùng `edp-engine::params::LAYER_TEMP_MIRED_PER_UNIT`; test ở engine giữ cho hai hằng số khớp).
pub const SKIN_TEMP_MIRED_PER_UNIT: f64 = 0.6;
/// Lớp da có |EV| dưới mức này thì bỏ (không đáng kể).
const SKIN_EV_MIN: f64 = 0.05;

#[derive(Clone, Debug, PartialEq)]
pub enum ThemeError {
    Analyze(AnalyzeError),
    /// Lỗi nội bộ (Recipe sinh ra không hợp lệ sau khi kẹp): không xảy ra với chủ đề đã qua `Theme::from_json`.
    Internal(String),
}

impl std::fmt::Display for ThemeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThemeError::Analyze(e) => write!(f, "lỗi phân tích ảnh: {e:?}"),
            ThemeError::Internal(s) => write!(f, "lỗi nội bộ: {s}"),
        }
    }
}

impl std::error::Error for ThemeError {}

fn metric_value(a: &Analysis, m: Metric) -> Option<f64> {
    Some(match m {
        Metric::MeanLuma => a.mean_luma,
        Metric::LumaP05 => a.luma_p05,
        Metric::LumaP95 => a.luma_p95,
        Metric::ClippedHighlights => a.clipped_highlights,
        Metric::ClippedShadows => a.clipped_shadows,
        Metric::MeanSaturation => a.mean_saturation,
        Metric::MeanHueWarmth => a.mean_hue_warmth,
        Metric::SkinFraction => return a.skin_fraction,
        Metric::DominantHue => return None,
    })
}

/// Số liệu chưa có của ảnh này đầu tiên trong điều kiện (nếu có): quy tắc chứa nó bị bỏ qua nguyên quy tắc.
fn unavailable(a: &Analysis, c: &Cond) -> Option<Metric> {
    match c {
        Cond::Cmp(m) => metric_value(a, m.metric).is_none().then_some(m.metric),
        Cond::All(x) => x.all.iter().find_map(|c| unavailable(a, c)),
        Cond::Any(x) => x.any.iter().find_map(|c| unavailable(a, c)),
    }
}

fn compare(a: &Analysis, m: &Cmp) -> bool {
    let v = metric_value(a, m.metric).expect("số liệu có mặt đã kiểm trước");
    match m.op {
        Op::Gt => v > m.value,
        Op::Ge => v >= m.value,
        Op::Lt => v < m.value,
        Op::Le => v <= m.value,
        Op::Eq => v == m.value,
    }
}

fn eval(a: &Analysis, c: &Cond) -> bool {
    match c {
        Cond::Cmp(m) => compare(a, m),
        Cond::All(x) => x.all.iter().all(|c| eval(a, c)),
        Cond::Any(x) => x.any.iter().any(|c| eval(a, c)),
    }
}

/// Con trỏ tới trường số theo đường dẫn chấm; `None` nếu vắng mặt hoặc không phải số.
fn slot<'a>(v: &'a mut Value, path: &str) -> Option<&'a mut Value> {
    let mut cur = v;
    for key in path.split('.') {
        cur = cur.get_mut(key)?;
    }
    cur.is_number().then_some(cur)
}

/// Lý do không áp cân bằng trắng tự động (tiếng Việt, cho ghi chú của kết quả).
fn wb_reason_text(w: &WbEstimate) -> String {
    match w.reason {
        WbReason::TooFewNeutrals => format!("ít điểm gần trung tính: {} điểm, {:.1}% số mẫu", w.neutral_count, w.neutral_fraction * 100.0),
        WbReason::WithinDeadZone => format!("độ lệch nhỏ, trong vùng chết: {:+.1} mired, tint {:+.1}", w.cast_mired, w.raw_tint),
        WbReason::SolveFailed => "bộ giải không hội tụ hoặc nghiệm ngoài dải của mô hình".to_string(),
        WbReason::Applied => "đã áp".to_string(),
    }
}

/// Áp một hành động; trả lý do nếu bỏ qua.
fn act(recipe: &mut Value, action: &Action) -> Result<(), String> {
    let path = action.path();
    let cur = slot(recipe, path).ok_or_else(|| format!("đường dẫn {path} vắng mặt trong Recipe (ví dụ chưa có lut)"))?;
    let x = cur.as_f64().ok_or_else(|| format!("{path} không phải số"))?;
    let y = match action {
        Action::Set { value, .. } => *value,
        Action::Add { value, .. } => x + value,
        Action::Scale { factor, .. } => x * factor,
        Action::Clamp { min, max, .. } => x.clamp(*min, *max),
    };
    let n = serde_json::Number::from_f64(y).ok_or_else(|| format!("kết quả của {path} không hữu hạn"))?;
    *cur = Value::Number(n);
    Ok(())
}

/// Áp chủ đề lên số liệu ảnh đã có (hàm thuần, tất định). `analysis.exposure_ev` + `normalize.exposure_offset` thành `base.exposure`.
pub fn apply_theme(theme: &Theme, analysis: &Analysis) -> Result<ThemeResult, ThemeError> {
    let mut recipe = theme.base_recipe.clone();
    recipe.base.exposure = analysis.exposure_ev + theme.normalize.exposure_offset;
    let mut notes = Vec::new();
    if theme.normalize.wb == WbSetting::Auto {
        let w = &analysis.wb;
        if w.applied {
            recipe.base.wb = Wb { mode: WbMode::Auto, kelvin: w.kelvin, tint: w.tint };
            notes.push(format!(
                "normalize.wb = auto: áp cân bằng trắng tự động, kelvin {:.0}, tint {:.1} (lệch ước lượng {:+.1} mired{})",
                w.kelvin,
                w.tint,
                w.cast_mired,
                if w.clamped { ", đã kẹp ở mức trần" } else { "" }
            ));
        } else {
            notes.push(format!("normalize.wb = auto: giữ as_shot ({})", wb_reason_text(w)));
        }
    }
    let mut value = serde_json::to_value(&recipe).map_err(|e| ThemeError::Internal(e.to_string()))?;
    let mut outcomes = Vec::with_capacity(theme.rules.len());
    for rule in &theme.rules {
        let status = if let Some(m) = unavailable(analysis, &rule.when) {
            RuleStatus::Skipped(format!("số liệu {} chưa có", m.name()))
        } else if !eval(analysis, &rule.when) {
            RuleStatus::NotMatched
        } else {
            match act(&mut value, &rule.then) {
                Ok(()) => RuleStatus::Applied,
                Err(why) => RuleStatus::Skipped(why),
            }
        };
        outcomes.push(RuleOutcome { id: rule.id.clone(), status });
    }
    let mut recipe: Recipe = serde_json::from_value(value).map_err(|e| ThemeError::Internal(e.to_string()))?;
    let clamped = recipe.clamp_to_ranges();
    recipe.theme = Some(ThemeRef { id: theme.id.clone(), version: theme.version });
    recipe.validate().map_err(ThemeError::Internal)?;
    Ok(ThemeResult { recipe, analysis: *analysis, rules: outcomes, clamped, notes, masks: LayerMasks::new(), subject: None })
}

/// Chuỗi đầy đủ: phân tích ảnh (`mid_gray_luma` của chủ đề, các tham số còn lại mặc định GĐ2a) rồi áp chủ đề.
pub fn auto_edit(img: &ImageBuf, theme: &Theme) -> Result<ThemeResult, ThemeError> {
    let params = NormalizeParams { mid_gray_luma: theme.normalize.targets.mid_gray_luma, ..NormalizeParams::default() };
    let analysis = analyze(img, &params).map_err(ThemeError::Analyze)?;
    let mut result = apply_theme(theme, &analysis)?;
    add_effect_masks(&mut result, img.width, img.height)?;
    Ok(result)
}

/// Chủ đề có hiệu ứng (`effects` trong `base_recipe`, GĐ1d20): thêm mặt nạ của chúng (khóa `layer:fx-<id>`) vào `result.masks` để mọi nơi render kết quả chạy được.
/// Không có hiệu ứng thì không đổi gì.
pub(crate) fn add_effect_masks(result: &mut ThemeResult, width: u32, height: u32) -> Result<(), ThemeError> {
    if result.recipe.effects.is_empty() {
        return Ok(());
    }
    result.masks = resolve_layer_masks(&result.recipe, &result.masks, None, width, height).map_err(ThemeError::Internal)?;
    Ok(())
}

/// Như `auto_edit` nhưng điền `Analysis.skin_fraction` từ hàm `skin(ảnh, EV chuẩn hóa)` (GĐ2d; thường là `edp-mask::SkinModel::estimate`).
/// `Err(lý do)` giữ `skin_fraction = None` (quy tắc dùng nó bị bỏ qua như `auto_edit`) và ghi thêm một ghi chú.
pub fn auto_edit_with_skin<F>(img: &ImageBuf, theme: &Theme, skin: F) -> Result<ThemeResult, ThemeError>
where
    F: FnOnce(&ImageBuf, f64) -> Result<f64, String>,
{
    let params = NormalizeParams { mid_gray_luma: theme.normalize.targets.mid_gray_luma, ..NormalizeParams::default() };
    let mut analysis = analyze(img, &params).map_err(ThemeError::Analyze)?;
    let mut why = None;
    match skin(img, analysis.exposure_ev) {
        Ok(f) => analysis.skin_fraction = Some(f),
        Err(m) => why = Some(m),
    }
    let mut result = apply_theme(theme, &analysis)?;
    if let Some(m) = why {
        result.notes.push(format!("skin_fraction không tính được: {m}"));
    }
    add_effect_masks(&mut result, img.width, img.height)?;
    Ok(result)
}

/// Như `auto_edit_with_skin` và thêm lớp vùng tự động theo `theme.subject` (GĐ2g): `masks(ảnh, EV chuẩn hóa)` trả `(skin_fraction, mặt nạ mềm da và người)`
/// (thường là `edp-mask::SkinModel::estimate_masks`). `Err(lý do)` giữ `skin_fraction = None`, không thêm lớp và ghi một ghi chú.
pub fn auto_edit_with_subject<F>(img: &ImageBuf, theme: &Theme, masks: F) -> Result<ThemeResult, ThemeError>
where
    F: FnOnce(&ImageBuf, f64) -> Result<(f64, SubjectMasks), String>,
{
    auto_edit_subject_inner(img, theme, masks).map(|(r, _)| r)
}

/// Thân của `auto_edit_with_subject`, trả thêm mặt nạ đã dùng (GĐ1d17: `adapt` cần để tính lại lớp da khi phơi sáng đổi).
pub(crate) fn auto_edit_subject_inner<F>(img: &ImageBuf, theme: &Theme, masks: F) -> Result<(ThemeResult, Option<SubjectMasks>), ThemeError>
where
    F: FnOnce(&ImageBuf, f64) -> Result<(f64, SubjectMasks), String>,
{
    let params = NormalizeParams { mid_gray_luma: theme.normalize.targets.mid_gray_luma, ..NormalizeParams::default() };
    let mut analysis = analyze(img, &params).map_err(ThemeError::Analyze)?;
    let (mut got, mut why) = (None, None);
    match masks(img, analysis.exposure_ev) {
        Ok((f, m)) => {
            analysis.skin_fraction = Some(f);
            got = Some(m);
        }
        Err(m) => why = Some(m),
    }
    let mut result = apply_theme(theme, &analysis)?;
    if let Some(m) = why {
        result.notes.push(format!("skin_fraction và mặt nạ không tính được: {m}"));
    }
    if let (Some(s), Some(m)) = (&theme.subject, &got) {
        apply_subject(&mut result, s, img, m)?;
    }
    add_effect_masks(&mut result, img.width, img.height)?;
    Ok((result, got))
}

/// Bước `subject` (spec GĐ2g mục 3.5, GĐ1d9a C7): thêm lớp `auto-skin`, `auto-background` và `auto-clothes` (khi qua cổng người) vào `result.recipe.layers`, mặt nạ vào `result.masks`.
pub(crate) fn apply_subject(result: &mut ThemeResult, s: &Subject, img: &ImageBuf, masks: &SubjectMasks) -> Result<(), ThemeError> {
    let pf = person_fraction(&masks.person);
    let mut info = SubjectInfo { person_fraction: pf, skin_luma: None, skin_ev: None, skin_temp: None, background_ev: None, clothes_layer: false, skipped: Vec::new() };
    if pf < s.min_person_fraction {
        info.skipped.push(format!("tỷ lệ người {pf:.4} dưới ngưỡng {}: không thêm lớp", s.min_person_fraction));
        result.subject = Some(info);
        return Ok(());
    }
    let mut layers = Vec::new();
    let sl = skin_luma(img, result.recipe.base.exposure, &masks.skin);
    let mut skin = LayerAdjust::default();
    let mut skin_on = false;
    match sl {
        Some(v) => {
            info.skin_luma = Some(v.median);
            let want = (s.skin_target_luma / v.median).log2();
            let ev = want.clamp(s.skin_ev_range[0], s.skin_ev_range[1]);
            if ev.abs() >= SKIN_EV_MIN {
                skin.exposure = ev;
                info.skin_ev = Some(ev);
                skin_on = true;
            } else {
                info.skipped.push(format!("độ sáng da {:.4}, mức đích {}: EV cần {want:+.2}, sau khi kẹp {ev:+.2} (dưới 0,05): không thêm EV cho lớp da", v.median, s.skin_target_luma));
            }
            if s.skin_wb == SkinWb::SkinOnly && result.analysis.wb.applied {
                // phần ấm mà cân bằng trắng toàn ảnh định bỏ (mired của kelvin đã kẹp), chuyển thành thanh `temp` của lớp da; tint không sửa ở lớp
                let cast = 1e6 / result.analysis.wb.kelvin - 1e6 / 6500.0;
                let temp = (-cast / SKIN_TEMP_MIRED_PER_UNIT).clamp(-100.0, 100.0);
                skin.temp = temp;
                info.skin_temp = Some(temp);
                skin_on = true;
                result.recipe.base.wb = Wb::default();
                result.notes.push(format!("subject.skin_wb = skin_only: giữ as_shot toàn ảnh, lớp da sửa nhiệt độ {temp:+.1} (cân bằng trắng toàn ảnh định lệch {cast:+.1} mired)"));
            }
        }
        None => info.skipped.push("không đo được độ sáng da (quá ít điểm da): không thêm lớp da và giữ cân bằng trắng toàn ảnh".to_string()),
    }
    let layer = |id: &str, name: &str, kind: MaskType, adjust: LayerAdjust| Layer {
        id: id.to_string(),
        name: Some(name.to_string()),
        enabled: true,
        opacity: 100.0,
        mask: LayerMask { kind, reference: None, semantic: None, feather: 0.0, expand: 0.0, invert: false, strokes: Vec::new() },
        adjust,
    };
    if skin_on {
        layers.push(layer("auto-skin", "Da (tự động)", MaskType::Skin, skin));
        result.masks.insert("skin".to_string(), masks.skin.clone());
    }
    if s.background_ev != 0.0 {
        layers.push(layer("auto-background", "Nền (tự động)", MaskType::Background, LayerAdjust { exposure: s.background_ev, ..Default::default() }));
        result.masks.insert("background".to_string(), masks.person.inverted());
        info.background_ev = Some(s.background_ev);
    }
    // GĐ1d9a (spec C7): quần áo luôn có khi đã qua cổng người; lớp trung tính (adjust mặc định) không đổi ảnh
    layers.push(layer("auto-clothes", "Quần áo (tự động)", MaskType::Clothes, LayerAdjust::default()));
    result.masks.insert("clothes".to_string(), masks.clothes.clone());
    info.clothes_layer = true;
    result.recipe.layers = layers;
    let more = result.recipe.clamp_to_ranges();
    result.clamped.extend(more);
    result.recipe.validate().map_err(ThemeError::Internal)?;
    result.subject = Some(info);
    Ok(())
}
