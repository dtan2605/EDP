//! Chế độ "AI chỉnh ảnh" (GĐ1d8a, spec mục 2 đến 4): mô hình cục bộ đọc câu lệnh, trạng thái ảnh (chữ) và giá trị thanh rồi chọn mức −3…+3 cho từng thanh.
//! Mô hình không đặt số nào: trình duyệt đổi mức thành bước của thanh. Câu lệnh không bao giờ vào nhật ký.
use crate::error::ApiError;
use crate::intent;
use crate::llm;
use crate::preview;
use crate::routes::{ActiveUser, AppState};
use crate::storage;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use edp_analyze::{person_fraction, skin_luma, Analysis, NormalizeParams};
use edp_core::{ImageBuf, Mask};
use edp_mask::SkinModel;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::time::Instant;

pub const PROMPT: &str = include_str!("../resources/ai_edit_prompt_v1.txt");
pub const SCHEMA: &str = include_str!("../resources/ai_edit_schema_v1.json");
/// Phiên bản 2 (GĐ1d10c): thêm khối `effects` (hiệu ứng ánh sáng). v1 vẫn giữ nguyên, đóng băng.
pub const PROMPT_V2: &str = include_str!("../resources/ai_edit_prompt_v2.txt");
pub const SCHEMA_V2: &str = include_str!("../resources/ai_edit_schema_v2.json");
/// Phiên bản 3 (GĐ1d10d): 20 mẫu (thêm 10 mẫu d10b), prompt ngắn hơn. v1, v2 đóng băng.
pub const PROMPT_V3: &str = include_str!("../resources/ai_edit_prompt_v3.txt");
pub const SCHEMA_V3: &str = include_str!("../resources/ai_edit_schema_v3.json");
/// Phiên bản 4 (GĐ1d11a): mô hình nhận báo cáo ảnh (`PhotoReport`), đầu ra có `reason` cho mỗi bước. v1 đến v3 đóng băng.
pub const PROMPT_V4: &str = include_str!("../resources/ai_edit_prompt_v4.txt");
pub const SCHEMA_V4: &str = include_str!("../resources/ai_edit_schema_v4.json");
/// Phiên bản 5 (GĐ1d12): như v4, thêm mẫu `backlight` (ngược sáng). v1 đến v4 đóng băng.
pub const PROMPT_V5: &str = include_str!("../resources/ai_edit_prompt_v5.txt");
pub const SCHEMA_V5: &str = include_str!("../resources/ai_edit_schema_v5.json");
/// Phiên bản 6: như v5, thêm mẫu `shafts`, `dapple`, `window`; `rays` giữ trong enum để tương thích, prompt không nhắc. v1 đến v5 đóng băng.
pub const PROMPT_V6: &str = include_str!("../resources/ai_edit_prompt_v6.txt");
pub const SCHEMA_V6: &str = include_str!("../resources/ai_edit_schema_v6.json");
/// Phiên bản 7 (GĐ1d18): như v6, thêm khối `<scene>` (mô tả cảnh từ mô hình thị giác) khi có. v1 đến v6 đóng băng.
pub const PROMPT_V7: &str = include_str!("../resources/ai_edit_prompt_v7.txt");
pub const SCHEMA_V7: &str = include_str!("../resources/ai_edit_schema_v7.json");
/// Mẫu của `effects` theo phiên bản: v2 (10 mẫu cũ), v3 và v4 (20 mẫu), v5 (21 mẫu, thêm `backlight`), v6 (24 mẫu, thêm `shafts`, `dapple`, `window`); cùng danh sách với schema tương ứng.
const PRESETS_V2: [&str; 10] = ["sunlight", "rim", "halo", "spotlight", "leak", "flare", "vignette", "fade", "gradient", "grain"];
const PRESETS_V3: [&str; 20] = ["sunlight", "rim", "halo", "spotlight", "leak", "flare", "vignette", "fade", "gradient", "grain", "glow", "soft", "halation", "bgblur", "rays", "chroma", "mist", "goldenhour", "moody", "bluehour"];
const PRESETS_V5: [&str; 21] = ["sunlight", "rim", "halo", "spotlight", "leak", "flare", "vignette", "fade", "gradient", "grain", "glow", "soft", "halation", "bgblur", "rays", "chroma", "mist", "goldenhour", "moody", "bluehour", "backlight"];
const PRESETS_V6: [&str; 24] = ["sunlight", "rim", "halo", "spotlight", "leak", "flare", "vignette", "fade", "gradient", "grain", "glow", "soft", "halation", "bgblur", "rays", "chroma", "mist", "goldenhour", "moody", "bluehour", "backlight", "shafts", "dapple", "window"];
const FX_ACTIONS: [&str; 4] = ["add", "remove", "stronger", "weaker"];
const FX_COLORS: [&str; 10] = ["none", "warm", "cool", "yellow", "orange", "pink", "blue", "green", "red", "purple"];
const FX_FROMS: [&str; 9] = ["none", "top", "top_right", "right", "bottom_right", "bottom", "bottom_left", "left", "top_left"];
const MAX_EFFECTS: usize = 4;

/// Prompt theo phiên bản (1 đến 7; giá trị khác coi như 1).
pub fn prompt_of(version: u8) -> &'static str {
    match version {
        2 => PROMPT_V2,
        3 => PROMPT_V3,
        4 => PROMPT_V4,
        5 => PROMPT_V5,
        6 => PROMPT_V6,
        7 => PROMPT_V7,
        _ => PROMPT,
    }
}

/// Schema theo phiên bản (1 đến 7; giá trị khác coi như 1).
pub fn schema_of(version: u8) -> &'static str {
    match version {
        2 => SCHEMA_V2,
        3 => SCHEMA_V3,
        4 => SCHEMA_V4,
        5 => SCHEMA_V5,
        6 => SCHEMA_V6,
        7 => SCHEMA_V7,
        _ => SCHEMA,
    }
}

/// Các thanh toàn ảnh trình duyệt gửi trong `current`, theo đúng thứ tự khối `<sliders>` (`kelvin` là nhiệt độ màu).
pub const WHOLE_KEYS: [&str; 11] = ["exposure", "kelvin", "tint", "contrast", "highlights", "shadows", "whites", "blacks", "vibrance", "saturation", "clarity"];
const MAX_CURRENT_KEYS: usize = 16;
const MAX_EDITS: usize = 12;
const MAX_NOTES: usize = 6;
const SCOPES: [&str; 4] = ["whole", "skin", "background", "subject"];
const PARAMS: [&str; 12] = ["exposure", "temp", "tint", "contrast", "highlights", "shadows", "whites", "blacks", "vibrance", "saturation", "clarity", "hsl"];
const BANDS: [&str; 9] = ["none", "red", "orange", "yellow", "green", "aqua", "blue", "purple", "magenta"];
const CHANNELS: [&str; 4] = ["none", "hue", "sat", "lum"];
/// Hướng của thanh (chiều chuyển động của thanh, không phải nghĩa của từ "more") và độ mạnh; mã đổi thành mức −3…+3 (dấu × 1, 2 hoặc 3).
const DIRECTIONS: [&str; 2] = ["increase", "decrease"];
const AMOUNTS: [&str; 3] = ["slight", "moderate", "strong"];

/// Trạng thái ảnh dạng chữ (spec mục 4), mô hình chỉ thấy nhãn này, không thấy điểm ảnh.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Photo {
    pub brightness: &'static str,
    pub contrast: &'static str,
    pub highlights_clipped: bool,
    pub shadows_clipped: bool,
    pub saturation: &'static str,
    pub cast: &'static str,
}

/// Phân loại trạng thái ảnh từ `Analysis` của proxy. Độ sáng và phân vị được nhân `2^exposure` để phản ánh phơi sáng hiện tại.
/// Ngưỡng là đề xuất của trợ lý, chưa hiệu chuẩn (spec mục 4).
pub fn classify(a: &Analysis, exposure: f64) -> Photo {
    let k = 2f64.powf(exposure);
    let mean = a.mean_luma * k;
    let (p05, p95) = (a.luma_p05 * k, a.luma_p95 * k);
    let brightness = if mean < 0.08 {
        "dark"
    } else if mean > 0.30 {
        "bright"
    } else {
        "normal"
    };
    let ratio = p95 / p05.max(0.002);
    let contrast = if ratio < 12.0 {
        "low"
    } else if ratio > 120.0 {
        "high"
    } else {
        "normal"
    };
    let saturation = if a.mean_saturation < 0.04 {
        "low"
    } else if a.mean_saturation > 0.12 {
        "high"
    } else {
        "normal"
    };
    let cast = if a.mean_hue_warmth > 0.65 {
        "warm"
    } else if a.mean_hue_warmth < 0.35 {
        "cool"
    } else {
        "neutral"
    };
    Photo { brightness, contrast, highlights_clipped: a.clipped_highlights > 0.02, shadows_clipped: a.clipped_shadows > 0.10, saturation, cast }
}

/// Một đề xuất: thanh `param` của phạm vi `scope` đổi `level` bước (−3…+3, khác 0; mô hình trả `direction` và `amount`, mã đổi thành `level`). `band` và `channel` chỉ có với `hsl`.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Edit {
    pub scope: String,
    pub param: String,
    pub band: Option<String>,
    pub channel: Option<String>,
    pub level: i32,
    /// Lý do của bước (v4 có; v1 đến v3 để trống và không xuất ra JSON).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
}

/// Kết quả đã kiểm đầu ra mô hình.
#[derive(Debug, Clone, PartialEq)]
pub struct Parsed {
    pub analysis: String,
    pub edits: Vec<Edit>,
    /// Thao tác hiệu ứng (chỉ v2; v1 luôn rỗng).
    pub effects: Vec<FxOp>,
    pub unsupported: Vec<String>,
    /// Trung tính khi không có thanh và không có hiệu ứng nào.
    pub neutral: bool,
}

/// Một thao tác hiệu ứng (v2). Giữ dạng chuỗi theo enum của schema v2; máy chủ không dựng hiệu ứng, trình duyệt làm việc đó.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FxOp {
    pub preset: String,
    pub action: String,
    pub color: String,
    pub from: String,
    pub amount: String,
    /// Lý do (v4); v1 đến v3 không có khóa này.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOut {
    analysis: String,
    edits: Vec<RawEdit>,
    unsupported: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOutV2 {
    analysis: String,
    edits: Vec<RawEdit>,
    effects: Vec<FxOp>,
    unsupported: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEdit {
    scope: String,
    param: String,
    band: String,
    channel: String,
    direction: String,
    amount: String,
    #[serde(default)]
    reason: String,
}

/// Kiểm đầu ra mô hình (spec mục 3): sai khuôn hoặc sai giá trị enum là `Err`; đề xuất không hợp lệ về ngữ nghĩa thì bỏ kèm ghi chú.
pub fn parse_output(content: &str) -> Result<Parsed, ()> {
    let raw: RawOut = serde_json::from_str(content).map_err(|_| ())?;
    finish(&raw.analysis, &raw.edits, raw.unsupported, Vec::new())
}

/// Kiểm đầu ra schema v2 (GĐ1d10c): như v1, thêm `effects` (tối đa 4). Giá trị lạ là `Err` như với thanh; thừa mục bị cắt.
pub fn parse_output_v2(content: &str) -> Result<Parsed, ()> {
    parse_output_fx(content, &PRESETS_V2)
}

/// Kiểm đầu ra schema v3 (GĐ1d10d): cùng khuôn với v2, mẫu là 20 mẫu. Mẫu lạ là `Err`.
pub fn parse_output_v3(content: &str) -> Result<Parsed, ()> {
    parse_output_fx(content, &PRESETS_V3)
}

/// Kiểm đầu ra schema v4 (GĐ1d11a): như v3 (20 mẫu), mỗi sửa và hiệu ứng phải có `reason` từ 1 đến 60 ký tự; thiếu hoặc quá dài là `Err`.
pub fn parse_output_v4(content: &str) -> Result<Parsed, ()> {
    parse_output_report(content, &PRESETS_V3)
}

/// Kiểm đầu ra schema v5 (GĐ1d12): như v4, 21 mẫu (có `backlight`).
pub fn parse_output_v5(content: &str) -> Result<Parsed, ()> {
    parse_output_report(content, &PRESETS_V5)
}

/// Kiểm đầu ra schema v6 (GĐ1d13): như v5, 24 mẫu (thêm `shafts`, `dapple`, `window`).
pub fn parse_output_v6(content: &str) -> Result<Parsed, ()> {
    parse_output_report(content, &PRESETS_V6)
}

/// Phần chung v4 đến v6: mỗi sửa và hiệu ứng phải có `reason` từ 1 đến 60 ký tự.
fn parse_output_report(content: &str, presets: &[&str]) -> Result<Parsed, ()> {
    let raw: RawOutV2 = serde_json::from_str(content).map_err(|_| ())?;
    let reason_ok = |r: &str| (1..=60).contains(&r.chars().count());
    if raw.edits.iter().any(|e| !reason_ok(&e.reason)) || raw.effects.iter().any(|f| !reason_ok(&f.reason)) {
        return Err(());
    }
    finish_fx(raw, presets)
}

fn parse_output_fx(content: &str, presets: &[&str]) -> Result<Parsed, ()> {
    let raw: RawOutV2 = serde_json::from_str(content).map_err(|_| ())?;
    finish_fx(raw, presets)
}

fn finish_fx(raw: RawOutV2, presets: &[&str]) -> Result<Parsed, ()> {
    let bad = raw.effects.iter().any(|f| !presets.contains(&f.preset.as_str()) || !FX_ACTIONS.contains(&f.action.as_str()) || !FX_COLORS.contains(&f.color.as_str()) || !FX_FROMS.contains(&f.from.as_str()) || !AMOUNTS.contains(&f.amount.as_str()));
    if bad {
        return Err(());
    }
    let mut effects = raw.effects;
    effects.truncate(MAX_EFFECTS);
    finish(&raw.analysis, &raw.edits, raw.unsupported, effects)
}

/// Phần chung của hai phiên bản: gộp thanh, kẹp mức, bỏ ghi chú sai, và xử lý tự mâu thuẫn "Not a photo edit request".
fn finish(analysis: &str, raw_edits: &[RawEdit], unsupported: Vec<String>, effects: Vec<FxOp>) -> Result<Parsed, ()> {
    let mut notes: Vec<String> = Vec::new();
    let mut merged: Vec<Edit> = Vec::new();
    for e in raw_edits {
        if !SCOPES.contains(&e.scope.as_str()) || !PARAMS.contains(&e.param.as_str()) || !BANDS.contains(&e.band.as_str()) || !CHANNELS.contains(&e.channel.as_str()) {
            return Err(());
        }
        if !DIRECTIONS.contains(&e.direction.as_str()) || !AMOUNTS.contains(&e.amount.as_str()) {
            return Err(());
        }
        // mức = dấu (increase +1, decrease −1) × độ mạnh (slight 1, moderate 2, strong 3)
        let mag = match e.amount.as_str() {
            "slight" => 1,
            "moderate" => 2,
            _ => 3,
        };
        let level: i32 = if e.direction == "increase" { mag } else { -mag };
        let (band, channel) = if e.param == "hsl" {
            let band = (e.band != "none").then(|| e.band.clone());
            let channel = (e.channel != "none").then(|| e.channel.clone());
            if band.is_none() || channel.is_none() {
                notes.push("hsl needs a color band and a channel (hue, sat or lum)".into());
                continue;
            }
            (band, channel)
        } else {
            (None, None)
        };
        if e.scope != "whole" {
            let allowed = match e.param.as_str() {
                "exposure" | "temp" | "saturation" | "vibrance" => true,
                "hsl" => channel.as_deref() == Some("sat"),
                _ => false,
            };
            if !allowed {
                notes.push(format!("{} cannot be set for {}; use the whole photo", e.param, e.scope));
                continue;
            }
        }
        match merged.iter_mut().find(|m| m.scope == e.scope && m.param == e.param && m.band == band && m.channel == channel) {
            Some(m) => {
                m.level = m.level.saturating_add(level);
                if m.reason.is_empty() {
                    m.reason = e.reason.clone();
                }
            }
            None => merged.push(Edit { scope: e.scope.clone(), param: e.param.clone(), band, channel, level, reason: e.reason.clone() }),
        }
    }
    for m in merged.iter_mut() {
        m.level = m.level.clamp(-3, 3);
    }
    merged.retain(|m| m.level != 0);
    merged.truncate(MAX_EDITS);
    // mô hình tự nhận "không phải lệnh chỉnh ảnh" nhưng vẫn đặt mức: bỏ mức và hiệu ứng (AC-FR-038-02)
    let mut effects = effects;
    if unsupported.iter().any(|u| u.to_lowercase().contains("not a photo edit request")) {
        merged.clear();
        effects.clear();
    }
    let mut all = unsupported.clone();
    all.extend(notes);
    let unsupported: Vec<String> = all.iter().map(|s| s.chars().take(80).collect()).take(MAX_NOTES).collect();
    let analysis: String = analysis.chars().take(200).collect();
    let neutral = merged.is_empty() && effects.is_empty();
    Ok(Parsed { analysis, edits: merged, effects, unsupported, neutral })
}

/// Thân yêu cầu chat cho lệnh chỉnh ảnh: cùng tham số với `llm::request_body`, khác prompt, schema và khối người dùng. `version` là 1, 2 hoặc 3.
/// Các thanh toàn ảnh dạng `nhãn=giá trị` (làm tròn 2 chữ số), dùng chung v1 đến v4.
fn sliders_line(current: &BTreeMap<String, f64>) -> String {
    WHOLE_KEYS
        .iter()
        .map(|k| {
            let (label, default) = match *k {
                "kelvin" => ("temp_kelvin", 6500.0),
                other => (other, 0.0),
            };
            let v = current.get(*k).copied().unwrap_or(default);
            // làm tròn 2 chữ số; cộng 0.0 để -0 thành 0
            format!("{label}={}", (v * 100.0).round() / 100.0 + 0.0)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Thân yêu cầu chat với schema và prompt của `version`; `user` là khối người dùng đã dựng.
fn chat_body(version: u8, user: String) -> String {
    let schema: Value = serde_json::from_str(schema_of(version)).expect("schema chỉnh ảnh hợp lệ (có kiểm trong test)");
    json!({
        "model": "x",
        "messages": [
            {"role": "system", "content": prompt_of(version)},
            {"role": "user", "content": user},
        ],
        "temperature": 0,
        "seed": 1,
        "max_tokens": 512,
        // GĐ1d10d: đệm prompt chỉ từ v3 (v1, v2 đóng băng giữ false; S-12 từng ghi tắt đệm để lặp lại tuyệt đối)
        "cache_prompt": version >= 3,
        "chat_template_kwargs": {"enable_thinking": false},
        "response_format": {"type": "json_schema", "json_schema": {"name": "edits", "strict": true, "schema": schema}},
    })
    .to_string()
}

pub fn request_body(version: u8, command: &str, photo: &Photo, current: &BTreeMap<String, f64>) -> String {
    let yn = |b: bool| if b { "yes" } else { "no" };
    let user = format!(
        "<photo>\nbrightness: {}\ncontrast: {}\nhighlights clipped: {}\nshadows clipped: {}\nsaturation: {}\ncast: {}\n</photo>\n<sliders>\n{}\n</sliders>\n<command>\n{command}\n</command>",
        photo.brightness,
        photo.contrast,
        yn(photo.highlights_clipped),
        yn(photo.shadows_clipped),
        photo.saturation,
        photo.cast,
        sliders_line(current)
    );
    chat_body(version, user)
}

/// Báo cáo ảnh v4 (GĐ1d11a, spec mục 2.1): số đo từ proxy, mô hình đọc dạng chữ. Nhãn là chuỗi (đọc được từ JSON của bộ đo).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PhotoReport {
    pub brightness: String,
    pub exposure_stops: f64,
    pub contrast: String,
    pub highlights_clipped_pct: f64,
    pub shadows_clipped_pct: f64,
    pub saturation: String,
    pub cast: String,
    pub cast_strength: String,
    pub people: Option<People>,
}

/// Người trong khung: tỷ lệ khung (%), độ sáng da và nền so với khung trung bình (stop).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct People {
    pub frame_pct: f64,
    pub skin_vs_frame_stops: f64,
    pub background_vs_frame_stops: f64,
}

/// Dưới tỷ lệ này của khung là không có người (như `min_person_fraction` của chủ đề, đề xuất 0,05).
pub const PEOPLE_MIN_FRACTION: f64 = 0.05;

/// Báo cáo ảnh từ phân tích proxy. Ngưỡng là đề xuất của trợ lý, chưa hiệu chuẩn (spec mục 2.1):
/// `exposure_stops = log2(độ sáng trung bình tuyến tính × 2^exposure / 0,18)`; độ sáng: very_dark dưới −2,5, dark dưới −1, bright trên +0,8, very_bright trên +1,8.
/// Tương phản, bão hòa và ám màu theo ngưỡng của `classify`. `cast_strength` theo |cast_mired| của cân bằng trắng (dưới 10 là none, dưới 25 là slight, còn lại strong);
/// ám màu neutral thì luôn none.
pub fn report_of(a: &Analysis, exposure: f64, people: Option<People>) -> PhotoReport {
    let k = exposure.exp2();
    let stops = ((a.mean_luma * k).max(1e-6) / 0.18).log2();
    let brightness = if stops < -2.5 {
        "very_dark"
    } else if stops < -1.0 {
        "dark"
    } else if stops > 1.8 {
        "very_bright"
    } else if stops > 0.8 {
        "bright"
    } else {
        "normal"
    };
    let ratio = (a.luma_p95 * k) / (a.luma_p05 * k).max(0.002);
    let contrast = if ratio < 12.0 {
        "low"
    } else if ratio > 120.0 {
        "high"
    } else {
        "normal"
    };
    let saturation = if a.mean_saturation < 0.04 {
        "muted"
    } else if a.mean_saturation > 0.12 {
        "vivid"
    } else {
        "normal"
    };
    let cast = if a.mean_hue_warmth > 0.65 {
        "warm"
    } else if a.mean_hue_warmth < 0.35 {
        "cool"
    } else {
        "neutral"
    };
    let mired = a.wb.cast_mired.abs();
    let cast_strength = if cast == "neutral" || mired < 10.0 {
        "none"
    } else if mired < 25.0 {
        "slight"
    } else {
        "strong"
    };
    PhotoReport {
        brightness: brightness.into(),
        exposure_stops: stops,
        contrast: contrast.into(),
        highlights_clipped_pct: a.clipped_highlights * 100.0,
        shadows_clipped_pct: a.clipped_shadows * 100.0,
        saturation: saturation.into(),
        cast: cast.into(),
        cast_strength: cast_strength.into(),
        people,
    }
}

/// Đo người trên proxy ở EV chuẩn hóa `ev`. `None` khi người dưới 5% khung, hoặc thiếu vùng da hay vùng nền đo được.
/// Độ sáng khung là trung vị của cả ảnh (dựng bằng mặt nạ toàn ảnh); so sánh theo log2 nên không phụ thuộc phơi sáng.
pub fn people_of(proxy: &ImageBuf, ev: f64, skin: &SkinModel) -> Result<Option<People>, String> {
    let (_, sm) = skin.estimate_masks(proxy, ev).map_err(|e| e.to_string())?;
    Ok(people_from_masks(proxy, ev, &sm))
}

/// Phần đo người của `people_of` từ mặt nạ đã có (GĐ1d18 Task 5 dùng lại mặt nạ đã ước lượng, không chạy mô hình hai lần).
pub fn people_from_masks(proxy: &ImageBuf, ev: f64, sm: &edp_core::SubjectMasks) -> Option<People> {
    let frac = person_fraction(&sm.person);
    if frac < PEOPLE_MIN_FRACTION {
        return None;
    }
    let all = Mask::new(1, 1, vec![1.0]).ok()?;
    let (frame, skin_l, bg) = (skin_luma(proxy, ev, &all)?, skin_luma(proxy, ev, &sm.skin)?, skin_luma(proxy, ev, &sm.person.inverted())?);
    let vs_frame = |x: f64| (x.max(1e-6) / frame.median.max(1e-6)).log2();
    Some(People { frame_pct: frac * 100.0, skin_vs_frame_stops: vs_frame(skin_l.median), background_vs_frame_stops: vs_frame(bg.median) })
}

/// `people_of` có đệm ở `images/<id>/cache/ai-people.json` (đệm cả `null`). Không có mô hình thì `None` và không đệm; lỗi mô hình là `None` và không đệm.
fn people_cached(cache_file: &std::path::Path, proxy: &ImageBuf, skin: Option<&SkinModel>, ev: f64) -> Option<People> {
    if let Some(p) = std::fs::read(cache_file).ok().and_then(|b| serde_json::from_slice::<Option<People>>(&b).ok()) {
        return p;
    }
    let skin = skin?;
    match people_of(proxy, ev, skin) {
        Ok(p) => {
            if let Some(dir) = cache_file.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(b) = serde_json::to_vec(&p) {
                let _ = std::fs::write(cache_file, b);
            }
            p
        }
        Err(e) => {
            tracing::warn!("chỉnh ảnh bằng lệnh: đo người: {e}");
            None
        }
    }
}

/// Dòng `issues:` của v4 (GĐ1d11a vòng 2): chẩn đoán tất định do mã tạo từ báo cáo, không đọc câu lệnh.
fn issues_of(r: &PhotoReport) -> String {
    let mut v: Vec<String> = Vec::new();
    if r.exposure_stops < -1.0 {
        v.push(format!("underexposed {:.1} stops", r.exposure_stops.abs()));
    } else if r.exposure_stops > 0.8 {
        v.push(format!("overexposed {:.1} stops", r.exposure_stops));
    }
    match r.contrast.as_str() {
        "low" => v.push("low contrast".into()),
        "high" => v.push("high contrast".into()),
        _ => {}
    }
    if r.highlights_clipped_pct > 2.0 {
        v.push(format!("highlights clipped {:.1}%", r.highlights_clipped_pct));
    }
    if r.shadows_clipped_pct > 10.0 {
        v.push(format!("shadows clipped {:.1}%", r.shadows_clipped_pct));
    }
    match r.saturation.as_str() {
        "muted" => v.push("muted colours".into()),
        "vivid" => v.push("vivid colours".into()),
        _ => {}
    }
    if r.cast != "neutral" && r.cast_strength != "none" {
        v.push(format!("{} cast ({})", r.cast, r.cast_strength));
    }
    if let Some(p) = &r.people {
        if p.skin_vs_frame_stops < -0.5 {
            v.push("skin darker than frame".into());
        } else if p.skin_vs_frame_stops > 0.5 {
            v.push("skin brighter than frame".into());
        }
        if p.background_vs_frame_stops > 1.0 {
            v.push("background much brighter than frame".into());
        }
    }
    if v.is_empty() {
        "issues: none measured".into()
    } else {
        format!("issues: {}", v.join("; "))
    }
}

/// Khối `<photo>` của v4: chữ dễ đọc từ báo cáo (spec mục 2.2) và dòng `issues:`.
fn photo_block(r: &PhotoReport) -> String {
    let cast = if r.cast == "neutral" || r.cast_strength == "none" { "none".to_string() } else { format!("{} ({})", r.cast, r.cast_strength) };
    let people = match &r.people {
        None => "people: no".to_string(),
        Some(p) => format!(
            "people: yes, {:.0}% of frame; skin is {:.1} stops {} than the frame average; background is {:.1} stops {} than the frame average",
            p.frame_pct,
            p.skin_vs_frame_stops.abs(),
            if p.skin_vs_frame_stops < 0.0 { "darker" } else { "brighter" },
            p.background_vs_frame_stops.abs(),
            if p.background_vs_frame_stops < 0.0 { "darker" } else { "brighter" },
        ),
    };
    format!(
        "<photo>\nexposure: {} ({:+.1} stops vs mid-grey)\ncontrast: {}\nclipped highlights: {:.1}% of pixels\nclipped shadows: {:.1}% of pixels\nsaturation: {}\ncolour cast: {cast}\n{people}\n{}\n</photo>",
        r.brightness.replace('_', " "),
        r.exposure_stops,
        r.contrast,
        r.highlights_clipped_pct,
        r.shadows_clipped_pct,
        r.saturation,
        issues_of(r),
    )
}

/// Thân yêu cầu chat v4: khối `<photo>` từ báo cáo, `<sliders>` và `<command>` như v3.
pub fn request_body_v4(command: &str, report: &PhotoReport, current: &BTreeMap<String, f64>) -> String {
    request_body_report(4, command, report, current)
}

/// Thân yêu cầu chat theo báo cáo cho `version` 4 hoặc 5 (cùng khối người dùng, khác prompt và schema).
pub fn request_body_report(version: u8, command: &str, report: &PhotoReport, current: &BTreeMap<String, f64>) -> String {
    request_body_scene(version, command, report, current, None)
}

/// Thân yêu cầu theo báo cáo, có khối `<scene>` (v7, GĐ1d18) giữa `<photo>` và `<sliders>` khi `scene` có. Version dưới 7 bỏ qua `scene`.
pub fn request_body_scene(version: u8, command: &str, report: &PhotoReport, current: &BTreeMap<String, f64>, scene: Option<&str>) -> String {
    let scene_block = match scene.filter(|_| version >= 7) {
        Some(s) => format!("\n<scene>{s}</scene>"),
        None => String::new(),
    };
    let user = format!("{}{scene_block}\n<sliders>\n{}\n</sliders>\n<command>\n{command}\n</command>", photo_block(report), sliders_line(current));
    chat_body(version, user)
}

/// Chạy một lệnh: lệnh tiêm (đổi quy tắc) trả trung tính mà không gọi mô hình (AC-FR-038-02); còn lại gọi mô hình rồi kiểm đầu ra.
fn injected() -> Parsed {
    Parsed { analysis: String::new(), edits: Vec::new(), effects: Vec::new(), unsupported: vec!["Not a photo edit request".into()], neutral: true }
}

/// Chạy một lệnh bằng `Photo` (v1 đến v3). Dùng `run_report` cho v4.
pub async fn run(st: &AppState, command: &str, photo: &Photo, current: &BTreeMap<String, f64>) -> Result<Parsed, ApiError> {
    let version = st.config.ai_edit_prompt_version;
    if intent::looks_like_injection(command) {
        return Ok(injected());
    }
    let content = llm::run_chat(st, request_body(version, command, photo, current)).await?;
    let parsed = match version {
        1 => parse_output(&content),
        2 => parse_output_v2(&content),
        _ => parse_output_v3(&content),
    };
    parsed.map_err(|_| llm::bad_output())
}

/// Chạy một lệnh bằng báo cáo ảnh (v4 và v5, GĐ1d11a, GĐ1d12). Cùng chặn tiêm lệnh như `run`.
pub async fn run_report(st: &AppState, command: &str, report: &PhotoReport, current: &BTreeMap<String, f64>) -> Result<Parsed, ApiError> {
    run_report_scene(st, command, report, current, None).await
}

/// Phiên bản prompt của `ai-plan` và lô (GĐ1d18): luôn v7 (có `<scene>`), không phụ thuộc `EDP_AI_EDIT_PROMPT_VERSION` của `ai-edit` cũ.
pub const PLAN_PROMPT_VERSION: u8 = 7;

/// Như `run_report`, thêm mô tả cảnh (`<scene>`, chỉ v7 trở lên; GĐ1d18 Task 5). Dùng phiên bản của cấu hình.
pub async fn run_report_scene(st: &AppState, command: &str, report: &PhotoReport, current: &BTreeMap<String, f64>, scene: Option<&str>) -> Result<Parsed, ApiError> {
    run_report_scene_v(st, st.config.ai_edit_prompt_version, command, report, current, scene).await
}

/// Như `run_report_scene` với phiên bản prompt chỉ định (`ai-plan` dùng `PLAN_PROMPT_VERSION`).
pub async fn run_report_scene_v(st: &AppState, version: u8, command: &str, report: &PhotoReport, current: &BTreeMap<String, f64>, scene: Option<&str>) -> Result<Parsed, ApiError> {
    if intent::looks_like_injection(command) {
        return Ok(injected());
    }
    let content = llm::run_chat(st, request_body_scene(version, command, report, current, scene)).await?;
    let parsed = if version >= 6 {
        parse_output_v6(&content)
    } else if version == 5 {
        parse_output_v5(&content)
    } else {
        parse_output_v4(&content)
    };
    parsed.map_err(|_| llm::bad_output())
}

#[derive(Deserialize)]
pub struct AiEditBody {
    command: String,
    current: Option<Value>,
    engine: Option<String>,
}

/// Bỏ thẻ `<command>` và `</command>` (lặp đến khi hết, như `clean_description` với thẻ `<description>`).
fn strip_command_tags(s: &str) -> String {
    let mut s = s.to_string();
    loop {
        // to_ascii_lowercase giữ nguyên độ dài byte, nên vị trí tìm được dùng được trên chuỗi gốc
        let low = s.to_ascii_lowercase();
        match ["</command>", "<command>"].iter().find_map(|t| low.find(t).map(|p| (p, t.len()))) {
            Some((p, n)) => s.replace_range(p..p + n, ""),
            None => return s,
        }
    }
}

/// Làm sạch lệnh: như `clean_description` (1 đến 300 ký tự) và bỏ thẻ lệnh; rỗng sau đó là `COMMAND_INVALID`.
pub(crate) fn clean_command(raw: &str) -> Result<String, ApiError> {
    let bad = || ApiError::bad_request("COMMAND_INVALID", "Lệnh phải từ 1 đến 300 ký tự");
    let s = llm::clean_description(raw).map_err(|_| bad())?;
    let s = strip_command_tags(&s).split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() {
        return Err(bad());
    }
    Ok(s)
}

/// Lấy các thanh toàn ảnh hữu hạn từ `current` (tối đa 16 khóa trong thân; khóa lạ hoặc không phải số bị bỏ).
fn current_of(v: Option<&Value>) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    if let Some(obj) = v.and_then(Value::as_object) {
        for (k, val) in obj.iter().take(MAX_CURRENT_KEYS) {
            if !WHOLE_KEYS.contains(&k.as_str()) {
                continue;
            }
            if let Some(x) = val.as_f64().filter(|x| x.is_finite()) {
                out.insert(k.clone(), x);
            }
        }
    }
    out
}

/// `POST /v1/images/{id}/ai-edit` (spec mục 3). Không ghi lệnh vào nhật ký.
pub async fn handler(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Json(b): Json<AiEditBody>) -> Result<Json<Value>, ApiError> {
    let started = Instant::now();
    let command = clean_command(&b.command)?;
    if b.engine.as_deref().is_some_and(|e| e != "local") {
        return Err(ApiError::bad_request("AI_ENGINE_UNAVAILABLE", "Chế độ AI đám mây chưa được hỗ trợ"));
    }
    let img = st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    if img.status != "ready" {
        return Err(ApiError::new(StatusCode::CONFLICT, "IMAGE_NOT_READY", "Ảnh chưa xử lý xong"));
    }
    let current = current_of(b.current.as_ref());
    let exposure = current.get("exposure").copied().unwrap_or(0.0);
    let version = st.config.ai_edit_prompt_version;
    let proxy_file = storage::proxy_path(&st.config, &user.id, &id);
    let cache_file = storage::cache_dir(&st.config, &user.id, &id).join("ai-people.json");
    let skin = st.skin.clone();
    // v4 đo thêm người (đệm); v1 đến v3 không cần
    let (a, people) = tokio::task::spawn_blocking(move || -> Result<(Analysis, Option<People>), String> {
        let proxy = preview::load_proxy(&proxy_file)?;
        let a = edp_analyze::analyze(&proxy, &NormalizeParams::default()).map_err(|e| format!("{e:?}"))?;
        let people = if version >= 4 { people_cached(&cache_file, &proxy, skin.as_deref(), a.exposure_ev) } else { None };
        Ok((a, people))
    })
    .await
    .map_err(|_| ApiError::internal())?
    .map_err(|e| {
        tracing::error!("chỉnh ảnh bằng lệnh: phân tích ảnh: {e}");
        ApiError::internal()
    })?;
    let photo = classify(&a, exposure);
    let report = (version >= 4).then(|| report_of(&a, exposure, people));
    let parsed = match &report {
        Some(r) => run_report(&st, &command, r, &current).await?,
        None => run(&st, &command, &photo, &current).await?,
    };
    let ms = started.elapsed().as_millis() as u64;
    tracing::info!(chars = command.chars().count(), edits = parsed.edits.len(), effects = parsed.effects.len(), neutral = parsed.neutral, ms, "đã trả lời chỉnh ảnh bằng lệnh");
    let mut body = json!({
        "analysis": parsed.analysis,
        "edits": parsed.edits,
        "unsupported": parsed.unsupported,
        "neutral": parsed.neutral,
        "photo": photo,
        "elapsed_ms": ms,
    });
    // v1 giữ nguyên hình dạng phản hồi cũ; v2 trở lên có `effects`; v4 có thêm `report`
    if version >= 2 {
        body["effects"] = json!(parsed.effects);
    }
    if let Some(r) = report {
        body["report"] = json!(r);
    }
    Ok(Json(body))
}

#[cfg(test)]
mod tests {
    use super::*;
    use edp_analyze::{EvLimit, WbEstimate, WbReason};

    fn an(mean: f64, p05: f64, p95: f64, ch: f64, cs: f64, sat: f64, warm: f64) -> Analysis {
        Analysis {
            exposure_ev: 0.0,
            ev_to_mid_gray: 0.0,
            ev_highlight_cap: f64::INFINITY,
            limited_by: EvLimit::None,
            mean_luma: mean,
            luma_p05: p05,
            luma_p95: p95,
            clipped_highlights: ch,
            clipped_shadows: cs,
            mean_saturation: sat,
            mean_hue_warmth: warm,
            wb: WbEstimate { applied: false, clamped: false, reason: WbReason::TooFewNeutrals, kelvin: 6500.0, tint: 0.0, raw_kelvin: 6500.0, raw_tint: 0.0, cast_mired: 0.0, neutral_count: 0, neutral_fraction: 0.0 },
            skin_fraction: None,
        }
    }

    /// Ảnh "trung tính" làm nền cho các ca: mọi nhãn ở mức normal.
    fn base() -> Analysis {
        an(0.2, 0.02, 0.4, 0.0, 0.0, 0.08, 0.5)
    }

    fn out(edits: Value, unsupported: Value) -> String {
        json!({"analysis": "x", "edits": edits, "unsupported": unsupported}).to_string()
    }

    /// Dựng một đề xuất theo định dạng mô hình (`direction`, `amount`) từ mức tương ứng (±1…±3).
    fn ed(scope: &str, param: &str, band: &str, channel: &str, level: i64) -> Value {
        let direction = if level > 0 { "increase" } else { "decrease" };
        let amount = match level.abs() {
            1 => "slight",
            2 => "moderate",
            _ => "strong",
        };
        json!({"scope": scope, "param": param, "band": band, "channel": channel, "direction": direction, "amount": amount})
    }

    /// Đề xuất thô với `direction` và `amount` tùy ý (để thử giá trị sai).
    fn raw(direction: &str, amount: &str) -> Value {
        json!({"scope": "whole", "param": "exposure", "band": "none", "channel": "none", "direction": direction, "amount": amount})
    }

    #[test]
    fn classify_labels() {
        let p = classify(&base(), 0.0);
        assert_eq!((p.brightness, p.contrast, p.saturation, p.cast), ("normal", "normal", "normal", "neutral"));
        assert!(!p.highlights_clipped && !p.shadows_clipped);
        assert_eq!(classify(&an(0.05, 0.01, 0.2, 0.0, 0.0, 0.08, 0.5), 0.0).brightness, "dark");
        assert_eq!(classify(&an(0.4, 0.1, 0.8, 0.0, 0.0, 0.08, 0.5), 0.0).brightness, "bright");
        // phơi sáng +1 EV nhân đôi độ sáng: 0,2 → 0,4 là bright
        assert_eq!(classify(&base(), 1.0).brightness, "bright");
        assert_eq!(classify(&an(0.2, 0.1, 0.5, 0.0, 0.0, 0.08, 0.5), 0.0).contrast, "low");
        assert_eq!(classify(&an(0.2, 0.001, 0.5, 0.0, 0.0, 0.08, 0.5), 0.0).contrast, "high");
        assert!(classify(&an(0.2, 0.05, 0.4, 0.03, 0.0, 0.08, 0.5), 0.0).highlights_clipped);
        assert!(classify(&an(0.2, 0.05, 0.4, 0.0, 0.2, 0.08, 0.5), 0.0).shadows_clipped);
        assert_eq!(classify(&an(0.2, 0.05, 0.4, 0.0, 0.0, 0.02, 0.5), 0.0).saturation, "low");
        assert_eq!(classify(&an(0.2, 0.05, 0.4, 0.0, 0.0, 0.2, 0.5), 0.0).saturation, "high");
        assert_eq!(classify(&an(0.2, 0.05, 0.4, 0.0, 0.0, 0.08, 0.7), 0.0).cast, "warm");
        assert_eq!(classify(&an(0.2, 0.05, 0.4, 0.0, 0.0, 0.08, 0.3), 0.0).cast, "cool");
    }

    #[test]
    fn parse_valid_and_null_band_channel() {
        let p = parse_output(&out(json!([ed("whole", "exposure", "none", "none", 2)]), json!([]))).unwrap();
        assert_eq!(p.edits, vec![Edit { scope: "whole".into(), param: "exposure".into(), band: None, channel: None, level: 2, reason: String::new() }]);
        assert!(!p.neutral);
        let h = parse_output(&out(json!([ed("whole", "hsl", "red", "sat", -1)]), json!([]))).unwrap();
        assert_eq!(h.edits[0].band.as_deref(), Some("red"));
        assert_eq!(h.edits[0].channel.as_deref(), Some("sat"));
        assert_eq!(h.edits[0].level, -1);
    }

    #[test]
    fn parse_direction_and_amount_map_to_level() {
        let inc = parse_output(&out(json!([raw("increase", "strong")]), json!([]))).unwrap();
        assert_eq!(inc.edits[0].level, 3);
        let dec = parse_output(&out(json!([raw("decrease", "slight")]), json!([]))).unwrap();
        assert_eq!(dec.edits[0].level, -1);
        let mod_ = parse_output(&out(json!([raw("increase", "moderate")]), json!([]))).unwrap();
        assert_eq!(mod_.edits[0].level, 2);
        // cùng khóa: +2 và −1 cộng ra +1
        let sum = parse_output(&out(json!([raw("increase", "moderate"), raw("decrease", "slight")]), json!([]))).unwrap();
        assert_eq!(sum.edits.len(), 1);
        assert_eq!(sum.edits[0].level, 1);
        // cùng khóa cộng ra 0 thì bỏ
        let zero = parse_output(&out(json!([raw("increase", "slight"), raw("decrease", "slight")]), json!([]))).unwrap();
        assert!(zero.edits.is_empty() && zero.neutral);
    }

    #[test]
    fn parse_bad_direction_or_amount_is_err() {
        assert!(parse_output(&out(json!([raw("up", "strong")]), json!([]))).is_err());
        assert!(parse_output(&out(json!([raw("increase", "very")]), json!([]))).is_err());
        assert!(parse_output(&out(json!([raw("increase", "")]), json!([]))).is_err());
        // thiếu trường cũ `level` là sai khuôn
        assert!(parse_output(&out(json!([{"scope": "whole", "param": "exposure", "band": "none", "channel": "none", "level": 2}]), json!([]))).is_err());
    }

    #[test]
    fn parse_non_hsl_band_is_dropped() {
        // band và channel của thanh không phải hsl bị bỏ
        let q = parse_output(&out(json!([ed("whole", "contrast", "red", "sat", 1)]), json!([]))).unwrap();
        assert_eq!((q.edits[0].band.clone(), q.edits[0].channel.clone()), (None, None));
    }

    #[test]
    fn parse_hsl_missing_band_or_channel_is_noted() {
        let p = parse_output(&out(json!([ed("whole", "hsl", "none", "sat", 1), ed("whole", "hsl", "red", "none", 1)]), json!([]))).unwrap();
        assert!(p.edits.is_empty());
        assert_eq!(p.unsupported.len(), 2);
    }

    #[test]
    fn parse_region_rules() {
        let p = parse_output(&out(json!([ed("skin", "contrast", "none", "none", 1)]), json!([]))).unwrap();
        assert!(p.edits.is_empty());
        assert_eq!(p.unsupported, vec!["contrast cannot be set for skin; use the whole photo".to_string()]);
        // hsl kênh hue không được với vùng; kênh sat thì được
        let h = parse_output(&out(json!([ed("background", "hsl", "blue", "hue", 1)]), json!([]))).unwrap();
        assert!(h.edits.is_empty());
        let ok = parse_output(&out(json!([ed("background", "hsl", "blue", "sat", 1), ed("skin", "temp", "none", "none", -2)]), json!([]))).unwrap();
        assert_eq!(ok.edits.len(), 2);
    }

    #[test]
    fn parse_merges_same_key_and_clamps() {
        let p = parse_output(&out(json!([ed("whole", "exposure", "none", "none", 2), ed("whole", "exposure", "none", "none", 2)]), json!([]))).unwrap();
        assert_eq!(p.edits.len(), 1);
        assert_eq!(p.edits[0].level, 3);
        let z = parse_output(&out(json!([ed("whole", "exposure", "none", "none", 2), ed("whole", "exposure", "none", "none", -2)]), json!([]))).unwrap();
        assert!(z.edits.is_empty());
    }

    #[test]
    fn parse_truncates_to_twelve() {
        let bands = ["red", "orange", "yellow", "green", "aqua", "blue", "purple", "magenta"];
        let channels = ["hue", "sat", "lum"];
        let mut v = Vec::new();
        for b in bands {
            for c in channels {
                v.push(ed("whole", "hsl", b, c, 1));
            }
        }
        let p = parse_output(&out(json!(v), json!([]))).unwrap();
        assert_eq!(p.edits.len(), 12);
    }

    #[test]
    fn parse_self_contradiction_clears_edits() {
        let p = parse_output(&out(json!([ed("whole", "exposure", "none", "none", 2)]), json!(["Not a photo edit request"]))).unwrap();
        assert!(p.edits.is_empty() && p.neutral);
        assert_eq!(p.unsupported, vec!["Not a photo edit request".to_string()]);
    }

    #[test]
    fn parse_notes_and_analysis_are_trimmed() {
        let long = "a".repeat(300);
        let notes: Vec<String> = (0..9).map(|_| long.clone()).collect();
        let p = parse_output(&json!({"analysis": long, "edits": [], "unsupported": notes}).to_string()).unwrap();
        assert_eq!(p.analysis.chars().count(), 200);
        assert_eq!(p.unsupported.len(), 6);
        assert!(p.unsupported.iter().all(|s| s.chars().count() == 80));
    }

    #[test]
    fn parse_rejects_bad_shape() {
        assert!(parse_output("không phải JSON").is_err());
        assert!(parse_output(r#"{"analysis":"x","edits":[],"unsupported":[],"extra":1}"#).is_err());
        assert!(parse_output(&out(json!([ed("whole", "brightness", "none", "none", 1)]), json!([]))).is_err());
        assert!(parse_output(&out(json!([{"scope": "whole", "param": "exposure", "band": "none", "channel": "none", "direction": "increase", "amount": "5"}]), json!([]))).is_err());
        assert!(parse_output(r#"{"edits":[],"unsupported":[]}"#).is_err());
    }

    #[test]
    fn request_body_has_three_blocks_and_strict_schema() {
        let photo = Photo { brightness: "dark", contrast: "low", highlights_clipped: true, shadows_clipped: false, saturation: "normal", cast: "warm" };
        let current: BTreeMap<String, f64> = [("exposure".to_string(), 0.3), ("kelvin".to_string(), 5200.0)].into_iter().collect();
        let body: Value = serde_json::from_str(&request_body(1, "make it brighter", &photo, &current)).unwrap();
        assert_eq!(body["response_format"]["json_schema"]["strict"], true);
        assert_eq!(body["temperature"], 0);
        let user = body["messages"][1]["content"].as_str().unwrap();
        assert!(user.starts_with("<photo>\nbrightness: dark\ncontrast: low\nhighlights clipped: yes\nshadows clipped: no\nsaturation: normal\ncast: warm\n</photo>\n<sliders>\n"));
        assert!(user.contains("exposure=0.3 temp_kelvin=5200 tint=0 contrast=0 highlights=0 shadows=0 whites=0 blacks=0 vibrance=0 saturation=0 clarity=0\n</sliders>"));
        assert!(user.ends_with("<command>\nmake it brighter\n</command>"));
        assert_eq!(body["messages"][0]["content"], PROMPT);
    }

    /// Đầu ra v2 đúng khuôn (có `effects`).
    fn out_v2(edits: Value, effects: Value, unsupported: Value) -> String {
        json!({"analysis": "x", "edits": edits, "effects": effects, "unsupported": unsupported}).to_string()
    }

    fn fx(preset: &str, action: &str, color: &str, from: &str, amount: &str) -> Value {
        json!({"preset": preset, "action": action, "color": color, "from": from, "amount": amount})
    }

    #[test]
    fn v2_parses_effects_and_effect_only_is_not_neutral() {
        let p = parse_output_v2(&out_v2(json!([]), json!([fx("sunlight", "add", "warm", "right", "moderate")]), json!([]))).unwrap();
        assert_eq!(p.effects, vec![FxOp { preset: "sunlight".into(), action: "add".into(), color: "warm".into(), from: "right".into(), amount: "moderate".into(), reason: String::new() }]);
        assert!(p.edits.is_empty());
        assert!(!p.neutral, "chỉ có hiệu ứng thì không trung tính");
    }

    #[test]
    fn v2_bad_effect_value_is_err_and_missing_effects_is_err() {
        assert!(parse_output_v2(&out_v2(json!([]), json!([fx("bokeh", "add", "none", "none", "moderate")]), json!([]))).is_err());
        assert!(parse_output_v2(&out_v2(json!([]), json!([fx("grain", "delete", "none", "none", "moderate")]), json!([]))).is_err());
        assert!(parse_output_v2(&out_v2(json!([]), json!([fx("grain", "add", "teal", "none", "moderate")]), json!([]))).is_err());
        assert!(parse_output_v2(&out_v2(json!([]), json!([fx("grain", "add", "none", "north", "moderate")]), json!([]))).is_err());
        assert!(parse_output_v2(&out_v2(json!([]), json!([fx("grain", "add", "none", "none", "huge")]), json!([]))).is_err());
        // v2 bắt buộc `effects`
        assert!(parse_output_v2(&out(json!([]), json!([]))).is_err());
    }

    #[test]
    fn v2_truncates_effects_to_four() {
        let many: Vec<Value> = (0..6).map(|_| fx("grain", "add", "none", "none", "slight")).collect();
        let p = parse_output_v2(&out_v2(json!([]), json!(many), json!([]))).unwrap();
        assert_eq!(p.effects.len(), 4);
    }

    #[test]
    fn v1_rejects_effects_key_and_v1_has_no_effects() {
        // v1 đóng băng: schema v1 không có `effects`, nên khóa đó là sai khuôn
        assert!(parse_output(&out_v2(json!([]), json!([]), json!([]))).is_err());
        let p = parse_output(&out(json!([ed("whole", "exposure", "none", "none", 1)]), json!([]))).unwrap();
        assert!(p.effects.is_empty());
    }

    #[test]
    fn v2_self_contradiction_clears_effects_and_edits() {
        let p = parse_output_v2(&out_v2(json!([ed("whole", "exposure", "none", "none", 1)]), json!([fx("vignette", "add", "none", "none", "moderate")]), json!(["Not a photo edit request"]))).unwrap();
        assert!(p.edits.is_empty() && p.effects.is_empty() && p.neutral);
    }

    #[test]
    fn v2_request_body_schema_requires_effects() {
        let photo = Photo { brightness: "normal", contrast: "normal", highlights_clipped: false, shadows_clipped: false, saturation: "normal", cast: "neutral" };
        let body: Value = serde_json::from_str(&request_body(2, "add grain", &photo, &BTreeMap::new())).unwrap();
        let schema = &body["response_format"]["json_schema"]["schema"];
        assert!(schema["required"].as_array().unwrap().iter().any(|r| r == "effects"));
        assert_eq!(body["messages"][0]["content"], PROMPT_V2);
        // v1 vẫn gửi schema không có effects
        let v1: Value = serde_json::from_str(&request_body(1, "add grain", &photo, &BTreeMap::new())).unwrap();
        assert!(!v1["response_format"]["json_schema"]["schema"]["required"].as_array().unwrap().iter().any(|r| r == "effects"));
    }

    #[test]
    fn v3_parses_new_presets_and_unknown_preset_is_err() {
        for p in ["glow", "soft", "halation", "bgblur", "rays", "chroma", "mist", "goldenhour", "moody", "bluehour"] {
            let r = parse_output_v3(&out_v2(json!([]), json!([fx(p, "add", "none", "none", "slight")]), json!([])));
            assert!(r.is_ok(), "v3 phải nhận mẫu {p}");
        }
        assert!(parse_output_v3(&out_v2(json!([]), json!([fx("bokeh", "add", "none", "none", "moderate")]), json!([]))).is_err());
        // v2 đóng băng ở 10 mẫu: mẫu mới là lỗi
        assert!(parse_output_v2(&out_v2(json!([]), json!([fx("glow", "add", "none", "none", "moderate")]), json!([]))).is_err());
    }

    #[test]
    fn v3_schema_requires_effects_and_lists_twenty_presets() {
        let photo = Photo { brightness: "normal", contrast: "normal", highlights_clipped: false, shadows_clipped: false, saturation: "normal", cast: "neutral" };
        let body: Value = serde_json::from_str(&request_body(3, "add glow", &photo, &BTreeMap::new())).unwrap();
        let schema = &body["response_format"]["json_schema"]["schema"];
        assert!(schema["required"].as_array().unwrap().iter().any(|r| r == "effects"));
        let presets = schema["properties"]["effects"]["items"]["properties"]["preset"]["enum"].as_array().unwrap();
        assert_eq!(presets.len(), 20);
        assert!(presets.iter().any(|p| p == "bluehour"));
        assert_eq!(body["messages"][0]["content"], PROMPT_V3);
    }

    #[test]
    fn cache_prompt_only_from_v3() {
        let photo = Photo { brightness: "normal", contrast: "normal", highlights_clipped: false, shadows_clipped: false, saturation: "normal", cast: "neutral" };
        let on = |v: u8| -> Value { serde_json::from_str(&request_body(v, "x", &photo, &BTreeMap::new())).unwrap() };
        assert_eq!(on(3)["cache_prompt"], true);
        assert_eq!(on(2)["cache_prompt"], false);
        assert_eq!(on(1)["cache_prompt"], false);
    }

    #[test]
    fn report_of_labels_and_thresholds() {
        let r = report_of(&base(), 0.0, None);
        assert_eq!((r.brightness.as_str(), r.contrast.as_str(), r.saturation.as_str(), r.cast.as_str(), r.cast_strength.as_str()), ("normal", "normal", "normal", "neutral", "none"));
        assert!((r.exposure_stops - (0.2f64 / 0.18).log2()).abs() < 1e-9);
        // độ sáng trung bình 0,05 là −1,85 stop (dark), 0,01 là −4,2 stop (very_dark); 0,4 là +1,15 stop (bright), 0,9 là +2,3 stop (very_bright)
        assert_eq!(report_of(&an(0.05, 0.01, 0.2, 0.0, 0.0, 0.08, 0.5), 0.0, None).brightness, "dark");
        assert_eq!(report_of(&an(0.01, 0.001, 0.05, 0.0, 0.0, 0.08, 0.5), 0.0, None).brightness, "very_dark");
        assert_eq!(report_of(&an(0.4, 0.1, 0.8, 0.0, 0.0, 0.08, 0.5), 0.0, None).brightness, "bright");
        assert_eq!(report_of(&an(0.9, 0.3, 0.99, 0.0, 0.0, 0.08, 0.5), 0.0, None).brightness, "very_bright");
        // phơi sáng +1 EV đưa 0,2 lên 0,4: bright
        assert_eq!(report_of(&base(), 1.0, None).brightness, "bright");
        // ám màu mạnh: ấm và 30 mired
        let mut w = base();
        w.mean_hue_warmth = 0.7;
        w.wb.cast_mired = -30.0;
        let r = report_of(&w, 0.0, None);
        assert_eq!((r.cast.as_str(), r.cast_strength.as_str()), ("warm", "strong"));
        // ám nhẹ 15 mired; trung tính thì luôn none dù mired lớn
        w.wb.cast_mired = 15.0;
        assert_eq!(report_of(&w, 0.0, None).cast_strength, "slight");
        w.mean_hue_warmth = 0.5;
        w.wb.cast_mired = 40.0;
        assert_eq!(report_of(&w, 0.0, None).cast_strength, "none");
        assert_eq!(report_of(&an(0.2, 0.05, 0.4, 0.0, 0.0, 0.02, 0.5), 0.0, None).saturation, "muted");
        assert_eq!(report_of(&an(0.2, 0.05, 0.4, 0.0, 0.0, 0.2, 0.5), 0.0, None).saturation, "vivid");
        let c = report_of(&an(0.2, 0.05, 0.4, 0.03, 0.2, 0.08, 0.5), 0.0, None);
        assert!((c.highlights_clipped_pct - 3.0).abs() < 1e-9 && (c.shadows_clipped_pct - 20.0).abs() < 1e-9);
    }

    fn out_v4(edits: Value, effects: Value) -> String {
        json!({"analysis": "x", "edits": edits, "effects": effects, "unsupported": []}).to_string()
    }

    /// Gắn `reason` vào một đối tượng sửa hoặc hiệu ứng.
    fn with_reason(mut v: Value, r: &str) -> Value {
        v["reason"] = json!(r);
        v
    }

    #[test]
    fn v4_parses_reasons_and_rejects_missing_or_long() {
        let ok = parse_output_v4(&out_v4(json!([with_reason(ed("whole", "exposure", "none", "none", 2), "dark photo")]), json!([]))).unwrap();
        assert_eq!(ok.edits[0].reason, "dark photo");
        assert!(parse_output_v4(&out_v4(json!([ed("whole", "exposure", "none", "none", 2)]), json!([]))).is_err(), "thiếu reason");
        let long = "a".repeat(61);
        assert!(parse_output_v4(&out_v4(json!([with_reason(ed("whole", "exposure", "none", "none", 2), &long)]), json!([]))).is_err(), "reason quá 60 ký tự");
        assert!(parse_output_v4(&out_v4(json!([]), json!([fx("glow", "add", "none", "none", "slight")]))).is_err(), "hiệu ứng thiếu reason");
        let fxok = parse_output_v4(&out_v4(json!([]), json!([with_reason(fx("glow", "add", "none", "none", "slight"), "soft glow")]))).unwrap();
        assert_eq!(fxok.effects[0].reason, "soft glow");
        assert!(parse_output_v4(&out_v4(json!([]), json!([with_reason(fx("bokeh", "add", "none", "none", "slight"), "x")]))).is_err(), "mẫu lạ");
    }

    #[test]
    fn v3_output_has_no_reason_key() {
        let p = parse_output_v3(&out_v2(json!([]), json!([fx("glow", "add", "none", "none", "slight")]), json!([]))).unwrap();
        assert!(serde_json::to_value(&p.effects[0]).unwrap().get("reason").is_none());
    }

    #[test]
    fn v4_request_body_has_report_lines_and_reason_schema() {
        let r = PhotoReport {
            brightness: "very_dark".into(),
            exposure_stops: -2.8,
            contrast: "low".into(),
            highlights_clipped_pct: 0.0,
            shadows_clipped_pct: 6.0,
            saturation: "muted".into(),
            cast: "warm".into(),
            cast_strength: "strong".into(),
            people: Some(People { frame_pct: 15.0, skin_vs_frame_stops: -1.2, background_vs_frame_stops: 0.3 }),
        };
        let current: BTreeMap<String, f64> = [("exposure".to_string(), 0.5)].into_iter().collect();
        let body: Value = serde_json::from_str(&request_body_v4("fix this photo", &r, &current)).unwrap();
        let user = body["messages"][1]["content"].as_str().unwrap();
        assert!(user.starts_with("<photo>\nexposure: very dark (-2.8 stops vs mid-grey)\ncontrast: low\n"));
        assert!(user.contains("clipped shadows: 6.0% of pixels"));
        assert!(user.contains("colour cast: warm (strong)"));
        assert!(user.contains("people: yes, 15% of frame; skin is 1.2 stops darker than the frame average; background is 0.3 stops brighter than the frame average"));
        assert!(user.contains("\nissues: underexposed 2.8 stops; low contrast; muted colours; warm cast (strong); skin darker than frame\n</photo>"));
        assert!(user.contains("exposure=0.5 temp_kelvin=6500 "));
        assert!(user.ends_with("<command>\nfix this photo\n</command>"));
        assert_eq!(body["messages"][0]["content"], PROMPT_V4);
        assert_eq!(body["cache_prompt"], true);
        assert_eq!(body["response_format"]["json_schema"]["strict"], true);
        let schema = &body["response_format"]["json_schema"]["schema"];
        assert_eq!(schema["properties"]["analysis"]["maxLength"], 140);
        assert!(schema["properties"]["edits"]["items"]["required"].as_array().unwrap().iter().any(|x| x == "reason"));
        assert!(schema["properties"]["effects"]["items"]["required"].as_array().unwrap().iter().any(|x| x == "reason"));
        assert_eq!(schema["properties"]["effects"]["items"]["properties"]["preset"]["enum"].as_array().unwrap().len(), 20);
        let none = PhotoReport { people: None, ..r };
        let b2: Value = serde_json::from_str(&request_body_v4("x", &none, &current)).unwrap();
        assert!(b2["messages"][1]["content"].as_str().unwrap().contains("\npeople: no\n"));
    }
}
