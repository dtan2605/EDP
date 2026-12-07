//! Phần `.cube` của `edp-auto` (spec GĐ1d2 mục 3.4): phân loại nhóm tham số đã bake, bỏ qua, nằm trong ảnh nền; đếm điểm ảnh bị kẹp. Thuần: không GPU, không I/O.
use edp_core::recipe::{Color, Detail, Tone};
use edp_core::{ImageBuf, Recipe};
use serde_json::{json, Value};

/// Ngưỡng "bị kẹp" của kênh lớn nhất ở ảnh nền (spec mục 3.5).
pub const CLIP_LEVEL: f32 = 0.999;

/// Kết quả bước `.cube` của một ảnh.
#[derive(Clone, Debug, PartialEq)]
pub struct CubeInfo {
    pub size: usize,
    pub file: String,
    pub base_file: String,
    pub clipped_fraction: f64,
    pub in_base: Vec<String>,
    pub baked: Vec<String>,
    /// (nhóm, lý do)
    pub skipped: Vec<(String, String)>,
}

/// Nhóm nằm trong ảnh nền, nhóm đã bake vào LUT, nhóm bỏ qua (kèm lý do). `lut` của Recipe chưa được đường auto-edit áp dụng (`render_tiled_with(..., None, ...)`) nên báo bỏ qua.
pub fn cube_groups(recipe: &Recipe) -> (Vec<String>, Vec<String>, Vec<(String, String)>) {
    let in_base = vec!["base.exposure".to_string(), "base.wb".to_string()];
    let mut baked = Vec::new();
    if recipe.tone != Tone::default() {
        baked.push("tone".to_string());
    }
    if recipe.color != Color::default() {
        baked.push("color".to_string());
    }
    let mut skipped = Vec::new();
    if recipe.detail != Detail::default() {
        skipped.push(("detail".to_string(), "phụ thuộc điểm ảnh lân cận, không đại diện được bằng LUT".to_string()));
    }
    if !recipe.layers.is_empty() {
        skipped.push(("layers".to_string(), "phụ thuộc vị trí (mặt nạ), không đại diện được bằng LUT".to_string()));
    }
    if recipe.effects.iter().any(|e| e.is_active()) {
        skipped.push(("effects".to_string(), "phụ thuộc vị trí (mặt nạ hiệu ứng), không đại diện được bằng LUT".to_string()));
    }
    if recipe.lut.is_some() {
        skipped.push(("lut".to_string(), "LUT của Recipe chưa được đường auto-edit áp dụng".to_string()));
    }
    (in_base, baked, skipped)
}

/// Tỷ lệ điểm ảnh có kênh lớn nhất ≥ `CLIP_LEVEL`.
pub fn clipped_fraction(img: &ImageBuf) -> f64 {
    let n = img.width as usize * img.height as usize;
    if n == 0 {
        return 0.0;
    }
    let clipped = img.data.chunks_exact(3).filter(|p| p[0].max(p[1]).max(p[2]) >= CLIP_LEVEL).count();
    clipped as f64 / n as f64
}

/// Mục `cube` của `report.json`.
pub fn cube_json(c: &CubeInfo) -> Value {
    json!({
        "size": c.size,
        "file": c.file,
        "base_file": c.base_file,
        "clipped_fraction": c.clipped_fraction,
        "in_base": c.in_base,
        "baked": c.baked,
        "skipped": c.skipped.iter().map(|(k, why)| json!({"group": k, "reason": why})).collect::<Vec<_>>(),
    })
}
