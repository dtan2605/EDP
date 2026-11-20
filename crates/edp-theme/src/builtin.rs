//! Năm chủ đề có sẵn (FR-009), nhúng từ `themes/<id>/theme.json` ở gốc dự án (nguồn chính của chủ đề từ GĐ2b).
use crate::model::Theme;

const SOURCES: [(&str, &str); 5] = [
    ("studio-pro", include_str!("../../../themes/studio-pro/theme.json")),
    ("dreamy-muse", include_str!("../../../themes/dreamy-muse/theme.json")),
    ("neutral-muse", include_str!("../../../themes/neutral-muse/theme.json")),
    ("elegant", include_str!("../../../themes/elegant/theme.json")),
    ("warm-film", include_str!("../../../themes/warm-film/theme.json")),
];

/// Đọc năm chủ đề có sẵn theo thứ tự `studio-pro`, `dreamy-muse`, `neutral-muse`, `elegant`, `warm-film`; `id` trong tệp phải khớp tên thư mục.
pub fn builtin_themes() -> Result<Vec<Theme>, String> {
    SOURCES
        .iter()
        .map(|(dir, json)| {
            let t = Theme::from_json(json).map_err(|e| format!("themes/{dir}/theme.json: {e}"))?;
            if t.id != *dir {
                return Err(format!("themes/{dir}/theme.json: id {:?} khác tên thư mục", t.id));
            }
            Ok(t)
        })
        .collect()
}
