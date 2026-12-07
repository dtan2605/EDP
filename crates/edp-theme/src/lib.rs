//! `edp-theme`: Theme (chủ đề tone màu) và áp Theme để sinh Recipe (spec GĐ2b, `docs/superpowers/specs/2026-11-13-edp-gd2b-theme-apply-design.md`).
//! Thuần CPU, không GPU, không I/O, build được wasm32. `auto_edit(ảnh, chủ đề)` chuẩn hóa phơi sáng (`edp-analyze`), lấy `base_recipe`, chạy các quy tắc
//! `when/then` theo số liệu của ảnh, kẹp giá trị về khoảng cho phép và ghi `theme.id/version` vào Recipe.
mod adapt;
mod apply;
mod builtin;
mod model;
mod personal;

pub use adapt::{adapt, auto_edit_adaptive, AdaptReport, AdaptRound};
pub use personal::{global_part, personal_theme};
pub use apply::{apply_theme, auto_edit, auto_edit_with_skin, auto_edit_with_subject, RuleOutcome, RuleStatus, SubjectInfo, ThemeError, ThemeResult, SKIN_TEMP_MIRED_PER_UNIT};
pub use builtin::builtin_themes;
pub use model::{Action, Cmp, Cond, ExposureMode, Metric, Name, Normalize, NoiseTarget, Op, Rule, SkinWb, Subject, Target, Targets, Theme, WbSetting};

#[cfg(test)]
mod tests;
