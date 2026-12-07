//! Test phần `.cube` thuần của `edp-auto` (spec GĐ1d2 mục 3.4): phân nhóm tham số và đếm điểm ảnh bị kẹp. Không cần GPU hay RAW.
use edp_auto::{clipped_fraction, cube_groups, cube_json, CubeInfo};
use edp_core::{ImageBuf, Recipe};

#[test]
fn groups_follow_what_the_recipe_actually_sets() {
    let neutral = Recipe::from_json("{}").unwrap();
    let (in_base, baked, skipped) = cube_groups(&neutral);
    assert_eq!(in_base, ["base.exposure", "base.wb"]);
    assert!(baked.is_empty() && skipped.is_empty());

    let r = Recipe::from_json(
        r#"{"base":{"exposure":1.0},"tone":{"contrast":10},"color":{"vibrance":15},"detail":{"clarity":20},
            "layers":[{"id":"a","mask":{"type":"skin"},"adjust":{"exposure":0.5}}]}"#,
    )
    .unwrap();
    let (_, baked, skipped) = cube_groups(&r);
    assert_eq!(baked, ["tone", "color"]);
    let names: Vec<&str> = skipped.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(names, ["detail", "layers"]);
    assert!(skipped.iter().all(|(_, why)| !why.is_empty()));

    let only_tone = Recipe::from_json(r#"{"tone":{"shadows":20}}"#).unwrap();
    assert_eq!(cube_groups(&only_tone).1, ["tone"]);
    let with_lut = Recipe::from_json(r#"{"lut":{"id":"x.cube","intensity":50}}"#).unwrap();
    assert_eq!(cube_groups(&with_lut).2[0].0, "lut");
}

#[test]
fn active_effects_are_skipped_by_the_cube_like_layers() {
    let r = Recipe::from_json(r#"{"effects":[{"id":"f1","type":"radial","intensity":80},{"id":"f2","type":"radial","enabled":false}]}"#).unwrap();
    let (_, baked, skipped) = cube_groups(&r);
    assert!(baked.is_empty());
    assert_eq!(skipped.len(), 1, "chỉ hiệu ứng đang bật được báo bỏ qua: {skipped:?}");
    assert_eq!(skipped[0].0, "effects");
}

#[test]
fn clipped_fraction_counts_pixels_with_max_channel_at_or_above_the_level() {
    // 4 điểm: kênh lớn nhất 1.0, 0.999, 0.998, 0.2
    let img = ImageBuf::new(4, 1, vec![1.0, 0.0, 0.0, 0.1, 0.999, 0.1, 0.998, 0.5, 0.5, 0.2, 0.2, 0.2]).unwrap();
    assert_eq!(clipped_fraction(&img), 0.5);
    assert_eq!(clipped_fraction(&ImageBuf::zeros(3, 3)), 0.0);
    assert_eq!(clipped_fraction(&ImageBuf::zeros(0, 0)), 0.0);
}

#[test]
fn cube_json_has_every_key() {
    let c = CubeInfo {
        size: 33,
        file: "a.t.cube".into(),
        base_file: "a.t.base.tif".into(),
        clipped_fraction: 0.02,
        in_base: vec!["base.exposure".into()],
        baked: vec!["tone".into()],
        skipped: vec![("detail".into(), "lý do".into())],
    };
    let j = cube_json(&c);
    assert_eq!((j["size"].as_u64(), j["file"].as_str(), j["base_file"].as_str()), (Some(33), Some("a.t.cube"), Some("a.t.base.tif")));
    assert_eq!(j["clipped_fraction"].as_f64(), Some(0.02));
    assert_eq!(j["baked"][0], "tone");
    assert_eq!((j["skipped"][0]["group"].as_str(), j["skipped"][0]["reason"].as_str()), (Some("detail"), Some("lý do")));
    let text = serde_json::to_string(&j).unwrap().to_lowercase();
    for bad in ["gps", "serial"] {
        assert!(!text.contains(bad));
    }
}
