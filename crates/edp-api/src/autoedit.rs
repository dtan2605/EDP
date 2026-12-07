//! Xử lý một job `auto_edit` (spec GĐ1d5c mục 4.5): giải mã lại RAW (hủy được), `auto_edit_with_subject` với mô hình mặt nạ giống `edp-auto`,
//! tạo lại thumbnail bằng cách render Recipe trên CPU. Chạy đồng bộ trong `spawn_blocking`; CPU thuần, không dùng GPU.
use crate::config::Config;
use crate::ingest::{decode_source, short, shrink, write_atomic, Failure, TmpGuard, THUMB_LONG_EDGE};
use crate::storage;
use edp_core::{LayerMasks, OutputSpace, Recipe};
use edp_engine::reference::{render_for_measure, render_with_masks, shrink_for_measure, RenderOpts, MEASURE_LONG_EDGE};
use edp_export::{export, ColorSpace, ExportMeta, ExportOptions, Format};
use edp_mask::SkinModel;
use edp_theme::{auto_edit_adaptive, AdaptReport, RuleStatus, Theme, ThemeResult};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Tên tệp mô hình mặt nạ trong `EDP_MODEL_DIR` (kiểm SHA-256 bởi `SkinModel::load`).
pub const MODEL_FILE: &str = "selfie_multiclass_256x256.onnx";

pub struct Done {
    pub recipe_json: String,
    pub schema_version: i64,
    pub theme_id: String,
    pub theme_version: i64,
    /// Báo cáo (số đo, luật, ghi chú); chưa có trường `revision` (thêm khi ghi cơ sở dữ liệu).
    pub result_json: String,
}

fn failed(code: &'static str, detail: String) -> Failure {
    Failure { code, make: None, model: None, detail, cancelled: false }
}

fn report(tr: &ThemeResult, adapt: &AdaptReport, elapsed_ms: u128, decode_ms: u128, peak: u64, thumbnail: &str, notes: &[String]) -> Value {
    let a = &tr.analysis;
    let rules: Vec<Value> = tr
        .rules
        .iter()
        .map(|r| match &r.status {
            RuleStatus::Applied => json!({"id": r.id, "status": "applied"}),
            RuleStatus::NotMatched => json!({"id": r.id, "status": "not_matched"}),
            RuleStatus::Skipped(why) => json!({"id": r.id, "status": "skipped", "reason": why}),
        })
        .collect();
    json!({
        "elapsed_ms": elapsed_ms as u64,
        "decode_ms": decode_ms as u64,
        "adapt": adapt.to_json(),
        "peak_memory_bytes": peak,
        "thumbnail": thumbnail,
        "analysis": {
            "exposure_ev": a.exposure_ev,
            "limited_by": format!("{:?}", a.limited_by),
            "luma_p05": a.luma_p05,
            "luma_p95": a.luma_p95,
            "mean_luma": a.mean_luma,
            "clipped_highlights": a.clipped_highlights,
            "clipped_shadows": a.clipped_shadows,
            "mean_saturation": a.mean_saturation,
            "mean_hue_warmth": a.mean_hue_warmth,
            "skin_fraction": a.skin_fraction,
            "wb": {"applied": a.wb.applied, "clamped": a.wb.clamped, "reason": format!("{:?}", a.wb.reason), "kelvin": a.wb.kelvin, "tint": a.wb.tint, "cast_mired": a.wb.cast_mired},
        },
        "rules": rules,
        "clamped": serde_json::to_value(&tr.clamped).unwrap_or(Value::Null),
        "notes": notes,
        "subject": tr.subject.as_ref().map(|s| json!({
            "person_fraction": s.person_fraction,
            "skin_luma": s.skin_luma,
            "skin_ev": s.skin_ev,
            "skin_temp": s.skin_temp,
            "background_ev": s.background_ev,
            "clothes_layer": s.clothes_layer,
            "skipped": s.skipped,
        })),
    })
}

#[allow(clippy::too_many_arguments)]
pub fn process(cfg: &Config, skin: &SkinModel, theme: &Theme, user_id: &str, image_id: &str, stored_name: &str, job_id: &str, cancel: &AtomicBool) -> Result<Done, Failure> {
    let start = Instant::now();
    let raw = storage::original_path(cfg, user_id, image_id, stored_name);
    let tmp = storage::tmp_dir(cfg).join(job_id);
    std::fs::create_dir_all(&tmp).map_err(|_| Failure::io("Không tạo được thư mục tạm"))?;
    let _guard = TmpGuard(tmp.clone());
    let t = Instant::now();
    let decoded = decode_source(cfg, &raw, &tmp, cancel)?;
    let decode_ms = t.elapsed().as_millis();
    if cancel.load(Ordering::Relaxed) {
        return Err(Failure::cancelled());
    }
    let full = decoded.image;

    // giống edp-auto: lớp da và nền theo mục `subject` của chủ đề, mặt nạ mềm từ mô hình; chỉnh thích ứng đo trên bản thu nhỏ bằng engine CPU
    let small = shrink_for_measure(&full, MEASURE_LONG_EDGE);
    let long = full.width.max(full.height);
    let mut measure = |r: &Recipe, m: &LayerMasks| render_for_measure(r, &small, long, m);
    let (tr, adapt) = auto_edit_adaptive(&full, theme, |img, ev| skin.estimate_masks(img, ev).map(|(e, masks)| (e.skin_fraction, masks)).map_err(|e| e.to_string()), &mut measure)
        .map_err(|e| failed("AUTO_EDIT_FAILED", short("Không áp được chủ đề", &e.to_string())))?;
    if cancel.load(Ordering::Relaxed) {
        return Err(Failure::cancelled());
    }

    // thumbnail theo Recipe (CPU tham chiếu của engine, kể cả lớp vùng); lỗi thì giữ thumbnail cũ và ghi chú
    let mut notes = tr.notes.clone();
    let long = full.width.max(full.height) as f64;
    let thumb_status = match shrink(&full, THUMB_LONG_EDGE) {
        Err(_) => {
            notes.push("thumbnail: không thu nhỏ được ảnh, giữ thumbnail cũ".into());
            "kept"
        }
        Ok(src) => {
            let scale = src.width.max(src.height) as f64 / long;
            match render_with_masks(&tr.recipe, None, &src, RenderOpts { scale, output: OutputSpace::Srgb }, &tr.masks) {
                Err(e) => {
                    notes.push(short("thumbnail: không render được Recipe, giữ thumbnail cũ", &e));
                    "kept"
                }
                Ok(img) => match export(&img, &ExportMeta::default(), &ExportOptions { format: Format::webp(), color_space: ColorSpace::Srgb }) {
                    Err(e) => {
                        notes.push(short("thumbnail: không mã hóa được, giữ thumbnail cũ", &format!("{e:?}")));
                        "kept"
                    }
                    Ok(webp) => match write_atomic(&storage::thumb_path(cfg, user_id, image_id), &webp) {
                        Err(_) => {
                            notes.push("thumbnail: không ghi được, giữ thumbnail cũ".into());
                            "kept"
                        }
                        Ok(()) => "regenerated",
                    },
                },
            }
        }
    };
    drop(full);

    let recipe_json = serde_json::to_string(&tr.recipe).map_err(|_| Failure::io("Không tuần tự hóa được Recipe"))?;
    let result = report(&tr, &adapt, start.elapsed().as_millis(), decode_ms, decoded.peak_memory_bytes, thumb_status, &notes);
    Ok(Done { recipe_json, schema_version: tr.recipe.version as i64, theme_id: theme.id.clone(), theme_version: theme.version as i64, result_json: result.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use edp_core::ImageBuf;
    use edp_theme::{adapt, auto_edit};

    /// Chủ đề thử: `neutral-muse` cộng `target` trong bộ nhớ (không sửa tệp chủ đề thật).
    fn theme_with_target() -> Theme {
        let mut v: Value = serde_json::from_str(include_str!("../../../themes/neutral-muse/theme.json")).unwrap();
        v["target"] = json!({"l_median": [0.45, 0.55], "clip_hi_max": 0.02});
        Theme::from_json(&v.to_string()).expect("chủ đề thử hợp lệ")
    }

    #[test]
    fn report_has_adapt_rounds_when_the_theme_has_a_target() {
        // ảnh phẳng tối: trung vị L thấp hơn đích nên vòng chỉnh phải chạy (render thật của engine CPU trên bản thu nhỏ)
        let img = ImageBuf::new(64, 64, vec![0.02f32; 64 * 64 * 3]).unwrap();
        let theme = theme_with_target();
        let mut tr = auto_edit(&img, &theme).unwrap();
        let small = shrink_for_measure(&img, MEASURE_LONG_EDGE);
        let mut measure = |r: &Recipe, m: &LayerMasks| render_for_measure(r, &small, 64, m);
        let rep = adapt(&mut tr, &theme, &img, None, &mut measure).unwrap();
        assert!(!rep.rounds.is_empty(), "chủ đề có target phải có vòng đo");
        let out = report(&tr, &rep, 1, 0, 0, "kept", &[]);
        assert!(!out["adapt"]["rounds"].as_array().unwrap().is_empty(), "báo cáo phải có adapt.rounds không rỗng");
        assert!(out.get("elapsed_ms").is_some() && out.get("analysis").is_some(), "khóa cũ của báo cáo còn nguyên");
    }
}
