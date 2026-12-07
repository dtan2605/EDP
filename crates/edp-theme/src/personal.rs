//! Chủ đề cá nhân (GĐ1d7a, spec mục 4): dựng `Theme` từ phần toàn cục của một Recipe cộng tham số cố định của hệ thống
//! (`themes/personal-defaults.json`: normalize, subject, bốn luật bảo vệ). AI hay người dùng không viết luật.
use crate::model::Theme;
use edp_core::recipe::Base;
use edp_core::Recipe;
use serde_json::{json, Value};

const DEFAULTS: &str = include_str!("../../../themes/personal-defaults.json");

/// Phần toàn cục của Recipe (FR-023): bỏ `base` (phơi sáng, cân bằng trắng), `layers`, `effects`, `lut` và `theme`.
/// Trả thêm tên các phần **thực sự có nội dung** đã bỏ (`base`, `layers`, `effects`, `lut`, theo thứ tự đó).
pub fn global_part(recipe: &Recipe) -> (Recipe, Vec<&'static str>) {
    let mut r = recipe.clone();
    let mut dropped = Vec::new();
    if r.base != Base::default() {
        dropped.push("base");
        r.base = Base::default();
    }
    if !r.layers.is_empty() {
        dropped.push("layers");
        r.layers.clear();
    }
    if !r.effects.is_empty() {
        dropped.push("effects");
        r.effects.clear();
    }
    if r.lut.is_some() {
        dropped.push("lut");
        r.lut = None;
    }
    r.theme = None;
    (r, dropped)
}

/// Dựng chủ đề cá nhân. `base_recipe` phải là kết quả của `global_part` (không `base`, không `theme`); `exposure_offset` (EV) ghi vào `normalize.exposure_offset`; lỗi là chuỗi tiếng Việt của `Theme::from_json`.
pub fn personal_theme(id: &str, version: u32, name: &str, base_recipe: &Recipe, exposure_offset: f64) -> Result<Theme, String> {
    let d: Value = serde_json::from_str(DEFAULTS).map_err(|e| format!("personal-defaults.json sai: {e}"))?;
    let base = serde_json::to_value(base_recipe).map_err(|e| e.to_string())?;
    let mut t = json!({"id": id, "version": version, "name": {"en": name, "vi": name}, "base_recipe": base});
    for k in ["normalize", "subject", "rules"] {
        if let Some(v) = d.get(k) {
            t[k] = v.clone();
        }
    }
    t["normalize"]["exposure_offset"] = json!(exposure_offset);
    Theme::from_json(&t.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_edit;
    use edp_core::recipe::Base;
    use edp_core::{ImageBuf, Recipe, ThemeRef};

    fn img() -> ImageBuf {
        let mut data = Vec::new();
        for y in 0..48u32 {
            for x in 0..64u32 {
                let t = (x + y) as f32 / 112.0;
                data.extend_from_slice(&[0.02 + 0.5 * t, 0.015 + 0.3 * t * t, 0.01 + 0.2 * (1.0 - t)]);
            }
        }
        ImageBuf::new(64, 48, data).unwrap()
    }

    #[test]
    fn global_part_drops_per_image_parts() {
        let r = Recipe::from_json(r#"{"base":{"exposure":1.5},"tone":{"contrast":10},"theme":{"id":"x","version":1}}"#).unwrap();
        let (g, dropped) = global_part(&r);
        assert_eq!(dropped, vec!["base"]);
        assert_eq!(g.base, Base::default());
        assert_eq!(serde_json::to_value(&g).unwrap()["tone"]["contrast"].as_f64(), Some(10.0));
        assert!(g.theme.is_none());
    }

    #[test]
    fn global_part_drops_layers_and_lut() {
        let r = Recipe::from_json(
            r#"{"base":{"exposure":0.5},"tone":{"contrast":4},"lut":{"id":"x.cube"},"layers":[{"id":"a","mask":{"type":"skin"},"adjust":{"exposure":0.5}}]}"#,
        )
        .unwrap();
        let (g, dropped) = global_part(&r);
        assert_eq!(dropped, vec!["base", "layers", "lut"]);
        assert!(g.layers.is_empty());
        assert!(g.lut.is_none());
        assert_eq!(g.tone.contrast, 4.0);
    }

    #[test]
    fn global_part_drops_effects_too() {
        let r = Recipe::from_json(r#"{"tone":{"contrast":4},"effects":[{"id":"f1","type":"radial","shape":{"radius":30}}]}"#).unwrap();
        let (g, dropped) = global_part(&r);
        assert_eq!(dropped, vec!["effects"]);
        assert!(g.effects.is_empty());
        assert_eq!(g.tone.contrast, 4.0);
    }

    #[test]
    fn global_part_of_plain_recipe_drops_nothing() {
        let r = Recipe::from_json(r#"{"tone":{"contrast":4}}"#).unwrap();
        let (g, dropped) = global_part(&r);
        assert!(dropped.is_empty());
        assert_eq!(g, r);
    }

    #[test]
    fn personal_theme_is_valid_and_has_the_four_guard_rules() {
        let t = personal_theme("my-abc", 1, "Của tôi", &Recipe::from_json("{}").unwrap(), 0.0).unwrap();
        assert_eq!(t.id, "my-abc");
        assert_eq!(t.version, 1);
        assert_eq!(t.name.en, "Của tôi");
        assert_eq!(t.name.vi, "Của tôi");
        let ids: Vec<&str> = t.rules.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["protect-skin", "lift-deep-shadows", "tame-bright-areas", "tame-clipping"]);
        assert!(t.subject.is_some());
    }

    #[test]
    fn personal_theme_keeps_tone_color_detail_and_curve() {
        let r = Recipe::from_json(
            r#"{"tone":{"contrast":12,"curve":{"points":[[0,0],[0.5,0.4],[1,1]]}},"color":{"saturation":-5},"detail":{"clarity":10}}"#,
        )
        .unwrap();
        let t = personal_theme("my-c", 1, "C", &r, 0.0).unwrap();
        assert_eq!(t.base_recipe.tone.contrast, 12.0);
        assert_eq!(t.base_recipe.color.saturation, -5.0);
        assert_eq!(t.base_recipe.detail.clarity, 10.0);
        assert!(t.base_recipe.tone.curve.is_some());
    }

    #[test]
    fn personal_theme_rejects_per_image_parts() {
        let r = Recipe::from_json(r#"{"base":{"exposure":1.0}}"#).unwrap();
        assert!(personal_theme("my-b", 1, "B", &r, 0.0).is_err());
    }

    #[test]
    fn personal_theme_sets_exposure_offset() {
        let t = personal_theme("my-o", 1, "O", &Recipe::from_json("{}").unwrap(), 0.35).unwrap();
        assert_eq!(t.normalize.exposure_offset, 0.35);
        let t = personal_theme("my-o", 1, "O", &Recipe::from_json("{}").unwrap(), 0.0).unwrap();
        assert_eq!(t.normalize.exposure_offset, 0.0);
    }

    #[test]
    fn personal_theme_applies_to_an_image() {
        let (g, _) = global_part(&Recipe::from_json(r#"{"tone":{"contrast":6},"base":{"exposure":2}}"#).unwrap());
        let t = personal_theme("my-abc", 1, "Của tôi", &g, 0.0).unwrap();
        let out = auto_edit(&img(), &t).unwrap();
        assert_eq!(out.recipe.theme, Some(ThemeRef { id: "my-abc".into(), version: 1 }));
        assert!(out.recipe.validate().is_ok());
    }
}
