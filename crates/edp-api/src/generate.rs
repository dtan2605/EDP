//! Handler `POST /v1/themes/generate` (GĐ1d7b, spec mục 3): sinh ý định chủ đề từ câu mô tả. Không lưu gì; người dùng bấm Lưu mới thành chủ đề.
use crate::error::ApiError;
use crate::llm;
use crate::routes::{ActiveUser, AppState};
use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Instant;

#[derive(Deserialize)]
pub struct GenerateBody {
    description: String,
}

pub async fn handler(State(st): State<AppState>, ActiveUser(_user): ActiveUser, Json(b): Json<GenerateBody>) -> Result<Json<Value>, ApiError> {
    let started = Instant::now();
    let desc = llm::clean_description(&b.description)?;
    let (g, cached) = llm::generate(&st, desc).await?;
    let i = &g.intent;
    let recipe = serde_json::to_value(&g.recipe).map_err(|_| ApiError::internal())?;
    let hsl: Vec<Value> = i.hsl.iter().map(|h| json!({"band": h.band, "hue": h.hue, "sat": h.sat, "lum": h.lum})).collect();
    Ok(Json(json!({
        "understood": i.analysis,
        "name": {"en": i.name_en, "vi": i.name_vi},
        "levels": {
            "exposure": i.exposure, "contrast": i.contrast, "highlights": i.highlights, "shadows": i.shadows, "fade": i.fade,
            "warmth": i.warmth, "tint": i.tint, "saturation": i.saturation, "vibrance": i.vibrance, "clarity": i.clarity,
            "monochrome": i.monochrome,
            "split_shadows": {"color": i.split_shadows_color, "strength": i.split_shadows_strength},
            "split_highlights": {"color": i.split_highlights_color, "strength": i.split_highlights_strength},
            "hsl": hsl,
        },
        "recipe": recipe,
        "exposure_offset": g.exposure_offset,
        "neutral": g.neutral,
        "unsupported": i.unsupported,
        "cached": cached,
        "elapsed_ms": started.elapsed().as_millis() as u64,
    })))
}
