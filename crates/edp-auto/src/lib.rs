//! `edp-auto`: đường auto-edit trọn gói (spec GĐ2e, `docs/superpowers/specs/2026-11-14-edp-gd2e-auto-edit-cli-design.md`).
//! Nối các crate đã có: giải mã RAW (`edp-raw`) → phân tích, chủ đề, tỷ lệ da (`edp-analyze`, `edp-theme`, `edp-mask`) → render nguyên độ phân giải
//! (`edp-engine`) → xuất nhiều định dạng (`edp-export`), kèm bản xem trước, Recipe JSON và báo cáo. Chỉ native; cần GPU NVIDIA qua Vulkan.
pub mod cli;
pub mod cube;
pub mod discover;
pub mod options;
pub mod render;
pub mod report;
pub mod session;

pub use cli::{parse_args, validate_theme, Cli, USAGE};
pub use cube::{clipped_fraction, cube_groups, cube_json, CubeInfo, CLIP_LEVEL};
pub use discover::{discover_inputs, RAW_EXTS};
pub use options::{check_combo, extension, format_name, output_path, parse_formats, parse_space, stem_collisions, stem_of};
pub use render::{parse_render_args, resolve_raw_cli, run_probe, run_render, RenderCli, RENDER_USAGE};
pub use report::{build_report, summary_csv, OutputInfo, PreviewInfo, ReportInput, Status, SummaryRow, Timings};
pub use session::{planned_outputs, AutoError, Job, Outcome, Session, SessionOptions, MODEL_FILE};
