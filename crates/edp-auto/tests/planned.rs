//! Test danh sách tệp đầu ra dự kiến (cơ sở của quy tắc "bỏ qua nếu đã có", spec GĐ2e mục 3.2 bước 1). Không cần GPU hay RAW.
use edp_auto::*;
use edp_raw::{HighlightMode, Limits};
use std::path::PathBuf;
use std::time::Duration;

fn job(formats: &str, preview: Option<u32>, baseline: bool) -> Job {
    Job {
        theme: validate_theme("neutral-muse").unwrap(),
        out_dir: PathBuf::from("out"),
        formats: parse_formats(formats, 92, 90).unwrap(),
        space: parse_space("srgb").unwrap(),
        preview_long_edge: preview,
        with_baseline: baseline,
        overwrite: false,
        use_skin: true,
        use_layers: true,
        use_adapt: true,
        cube: None,
        highlight: HighlightMode::rebuild(7).unwrap(),
        tile: 2048,
        limits: Limits { timeout: Duration::from_secs(10), max_memory: None },
    }
}

#[test]
fn planned_outputs_include_cube_and_base_when_requested() {
    let mut j = job("jpeg", None, false);
    j.cube = Some(33);
    assert_eq!(names(&j, "x01"), ["x01.neutral-muse.jpg", "x01.neutral-muse.cube", "x01.neutral-muse.base.tif", "x01.neutral-muse.recipe.json", "x01.neutral-muse.report.json"]);
}

fn names(j: &Job, stem: &str) -> Vec<String> {
    planned_outputs(j, stem).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect()
}

#[test]
fn planned_outputs_follow_the_selected_formats_and_previews() {
    assert_eq!(
        names(&job("jpeg,webp", Some(1280), true), "x01"),
        ["x01.neutral-muse.jpg", "x01.neutral-muse.webp", "x01.neutral-muse.recipe.json", "x01.neutral-muse.report.json", "x01.neutral-muse.preview.jpg", "x01.neutral-muse.baseline.preview.jpg"]
    );
    assert_eq!(names(&job("tiff16", Some(1280), false), "a b"), ["a b.neutral-muse.tif", "a b.neutral-muse.recipe.json", "a b.neutral-muse.report.json", "a b.neutral-muse.preview.jpg"]);
    assert_eq!(names(&job("png8", None, true), "p"), ["p.neutral-muse.png", "p.neutral-muse.recipe.json", "p.neutral-muse.report.json"], "không có bản xem trước thì không có bản trước");
}
