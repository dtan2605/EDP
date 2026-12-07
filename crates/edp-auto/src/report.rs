//! Báo cáo từng ảnh (`<stem>.<chủ đề>.report.json`) và `summary.csv` (spec GĐ2e mục 3.3). Thuần: không GPU, không I/O.
//! Không có số seri máy ảnh và không có GPS (CLAUDE.md quy tắc 9, FR-030).
use edp_analyze::Analysis;
use edp_core::ClampedField;
use crate::cube::{cube_json, CubeInfo};
use edp_raw::RawInfo;
use edp_theme::{RuleOutcome, RuleStatus, SubjectInfo};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    SkippedExists,
    Failed,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::SkippedExists => "skipped_exists",
            Status::Failed => "failed",
        }
    }
}

/// Giây cho từng bước.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timings {
    pub decode: f64,
    pub analyze: f64,
    pub render: f64,
    pub export: f64,
    pub preview: f64,
    pub total: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutputInfo {
    pub format: String,
    pub color_space: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub file: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreviewInfo {
    pub file: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
}

pub struct ReportInput<'a> {
    pub status: Status,
    pub theme_id: &'a str,
    pub theme_version: u32,
    pub source: Option<&'a RawInfo>,
    pub peak_memory_bytes: Option<u64>,
    pub analysis: Option<&'a Analysis>,
    pub rules: &'a [RuleOutcome],
    pub notes: &'a [String],
    pub clamped: &'a [ClampedField],
    pub outputs: &'a [OutputInfo],
    pub preview: Option<&'a PreviewInfo>,
    pub baseline_preview: Option<&'a PreviewInfo>,
    pub timings: &'a Timings,
    /// Kết quả bước `subject` (GĐ2g) và id các lớp vùng trong Recipe.
    pub subject: Option<&'a SubjectInfo>,
    pub layer_ids: &'a [String],
    /// Kết quả bước `.cube` (GĐ1d2); `None` khi không có `--cube` hoặc ảnh lỗi trước bước đó.
    pub cube: Option<&'a CubeInfo>,
    /// (mã, chi tiết) khi `Failed`.
    pub error: Option<(&'a str, &'a str)>,
}

fn rule_status(s: &RuleStatus) -> Value {
    match s {
        RuleStatus::Applied => json!("applied"),
        RuleStatus::NotMatched => json!("not_matched"),
        RuleStatus::Skipped(why) => json!({"skipped": why}),
    }
}

fn preview_json(p: Option<&PreviewInfo>) -> Value {
    match p {
        Some(p) => json!({"file": p.file, "width": p.width, "height": p.height, "bytes": p.bytes}),
        None => Value::Null,
    }
}

pub fn build_report(r: &ReportInput) -> Value {
    let source = r.source.map(|i| json!({"make": i.make, "model": i.model, "width": i.width, "height": i.height}));
    let decode = r.source.map(|i| json!({"highlight_mode": i.highlight_mode, "highlight_gain": i.highlight_gain, "seconds": r.timings.decode, "peak_memory_bytes": r.peak_memory_bytes}));
    let analysis = r.analysis.map(|a| {
        json!({
            "exposure_ev": a.exposure_ev,
            "limited_by": format!("{:?}", a.limited_by),
            "wb": {"applied": a.wb.applied, "clamped": a.wb.clamped, "reason": format!("{:?}", a.wb.reason), "kelvin": a.wb.kelvin, "tint": a.wb.tint,
                   "cast_mired": a.wb.cast_mired, "neutral_count": a.wb.neutral_count, "neutral_fraction": a.wb.neutral_fraction},
            "skin_fraction": a.skin_fraction,
        })
    });
    let subject = r.subject.map(|s| {
        json!({
            "person_fraction": s.person_fraction,
            "skin_luma": s.skin_luma,
            "skin_ev": s.skin_ev,
            "skin_temp": s.skin_temp,
            "background_ev": s.background_ev,
            "clothes_layer": s.clothes_layer,
            "layers": r.layer_ids,
            "skipped": s.skipped,
        })
    });
    json!({
        "status": r.status.as_str(),
        "theme": {"id": r.theme_id, "version": r.theme_version},
        "source": source,
        "decode": decode,
        "analysis": analysis,
        "rules": r.rules.iter().map(|o| json!({"id": o.id, "status": rule_status(&o.status)})).collect::<Vec<_>>(),
        "notes": r.notes,
        "clamped": r.clamped.iter().map(|c| json!({"path": c.path, "before": c.before, "after": c.after})).collect::<Vec<_>>(),
        "outputs": r.outputs.iter().map(|o| json!({"format": o.format, "color_space": o.color_space, "width": o.width, "height": o.height, "bytes": o.bytes, "file": o.file})).collect::<Vec<_>>(),
        "preview": preview_json(r.preview),
        "baseline_preview": preview_json(r.baseline_preview),
        "subject": subject,
        "cube": r.cube.map(cube_json),
        "timings_seconds": {"decode": r.timings.decode, "analyze": r.timings.analyze, "render": r.timings.render, "export": r.timings.export, "preview": r.timings.preview, "total": r.timings.total},
        "error": r.error.map(|(c, d)| json!({"code": c, "detail": d})),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct SummaryRow {
    pub stem: String,
    pub status: Status,
    pub error_code: String,
    /// tên định dạng nối bằng dấu chấm phẩy, ví dụ `jpeg;webp`
    pub formats: String,
    pub width: u32,
    pub height: u32,
    pub skin_fraction: Option<f64>,
    pub exposure_ev: Option<f64>,
    pub wb_applied: Option<bool>,
    pub total_seconds: f64,
    /// id các lớp vùng tự động nối bằng dấu chấm phẩy (rỗng khi không có lớp)
    pub layers: String,
    /// `ok` khi đã xuất `.cube` và ảnh nền, rỗng nếu không
    pub cube: String,
}

/// Ô CSV: bọc dấu nháy kép khi có dấu phẩy, nháy kép hoặc xuống dòng (nháy kép nhân đôi).
pub fn csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub const SUMMARY_HEADER: &str = "stem,status,error_code,formats,width,height,skin_fraction,exposure_ev,wb_applied,total_seconds,layers,cube";

/// Nội dung `summary.csv`: dòng tiêu đề rồi mỗi ảnh một dòng; kết thúc dòng LF.
pub fn summary_csv(rows: &[SummaryRow]) -> String {
    let mut s = String::from(SUMMARY_HEADER);
    s.push('\n');
    for r in rows {
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{:.1},{},{}\n",
            csv_field(&r.stem),
            r.status.as_str(),
            csv_field(&r.error_code),
            csv_field(&r.formats),
            r.width,
            r.height,
            r.skin_fraction.map_or(String::new(), |v| format!("{v:.6}")),
            r.exposure_ev.map_or(String::new(), |v| format!("{v:.4}")),
            r.wb_applied.map_or(String::new(), |v| v.to_string()),
            r.total_seconds,
            csv_field(&r.layers),
            csv_field(&r.cube)
        ));
    }
    s
}
