use super::*;
use edp_analyze::{Analysis, EvLimit, WbEstimate, WbReason};
use edp_core::ImageBuf;

fn analysis() -> Analysis {
    Analysis {
        exposure_ev: 1.0,
        ev_to_mid_gray: 1.0,
        ev_highlight_cap: f64::INFINITY,
        limited_by: EvLimit::None,
        mean_luma: 0.30,
        luma_p05: 0.02,
        luma_p95: 0.8,
        clipped_highlights: 0.04,
        clipped_shadows: 0.01,
        mean_saturation: 0.05,
        mean_hue_warmth: 0.7,
        wb: wb_estimate(WbReason::TooFewNeutrals),
        skin_fraction: None,
    }
}

/// Ước lượng cân bằng trắng giả: `Applied` đã kẹp ở mức trần (kelvin 4800, tint −12, nghiệm gốc 4500 và −55); các lý do khác không áp.
fn wb_estimate(reason: WbReason) -> WbEstimate {
    let applied = reason == WbReason::Applied;
    WbEstimate {
        applied,
        clamped: applied,
        reason,
        kelvin: if applied { 4800.0 } else { 6500.0 },
        tint: if applied { -12.0 } else { 0.0 },
        raw_kelvin: if applied { 4500.0 } else { 6500.0 },
        raw_tint: if applied { -55.0 } else { 0.0 },
        cast_mired: if applied { 68.4 } else { 0.0 },
        neutral_count: 1234,
        neutral_fraction: 0.0456,
    }
}

fn theme_json(base: &str, normalize: &str, rules: &str) -> String {
    format!(r#"{{"id":"t","version":3,"name":{{"en":"T","vi":"T"}},"base_recipe":{base},"normalize":{normalize},"rules":{rules}}}"#)
}

fn theme_with(base: &str, normalize: &str, rules: &str) -> Theme {
    Theme::from_json(&theme_json(base, normalize, rules)).unwrap_or_else(|e| panic!("{e}"))
}

fn theme(rules: &str) -> Theme {
    theme_with(r#"{"tone":{"contrast":10,"highlights":-5}}"#, "{}", rules)
}

fn run(rules: &str) -> ThemeResult {
    apply_theme(&theme(rules), &analysis()).unwrap()
}

fn rule(id: &str, when: &str, then: &str) -> String {
    format!(r#"{{"id":"{id}","when":{when},"then":{then}}}"#)
}

fn cmp(metric: &str, op: &str, value: f64) -> String {
    format!(r#"{{"metric":"{metric}","op":"{op}","value":{value}}}"#)
}

fn status(r: &ThemeResult, id: &str) -> RuleStatus {
    r.rules.iter().find(|o| o.id == id).unwrap_or_else(|| panic!("không có quy tắc {id}")).status.clone()
}

/// Ảnh tổng hợp xác định (có cả vùng tối, vùng sáng và màu).
fn pattern_image(w: u32, h: u32) -> ImageBuf {
    let mut data = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let t = (x + y) as f32 / (w + h) as f32;
            data.extend_from_slice(&[0.02 + 0.5 * t, 0.015 + 0.3 * t * t, 0.01 + 0.2 * (1.0 - t)]);
        }
    }
    ImageBuf::new(w, h, data).unwrap()
}

#[test]
fn builtin_themes_load_in_order() {
    let t = builtin_themes().unwrap();
    let ids: Vec<&str> = t.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["studio-pro", "dreamy-muse", "neutral-muse", "elegant", "warm-film"]);
    assert!(t.iter().all(|x| x.version >= 4 && x.target.is_some() && !x.name.vi.is_empty() && !x.name.en.is_empty() && !x.rules.is_empty()));
    assert_eq!(t[1].name.vi, "Thơ mộng");
}

#[test]
fn rule_paths_include_lut_intensity_and_exclude_base_and_version() {
    let p = crate::model::rule_paths();
    assert!(p.contains("lut.intensity") && p.contains("tone.highlights") && p.contains("color.hsl.orange.sat") && p.contains("color.grade.highlights.sat") && p.contains("detail.denoise.luma"));
    assert!(!p.contains("base.exposure") && !p.contains("base.wb.kelvin") && !p.contains("version"));
}

#[test]
fn invalid_themes_are_rejected_with_a_reason() {
    let ok_rule = rule("r", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.shadows","value":5}}"#);
    let cases: Vec<(String, &str)> = vec![
        (theme_json("{}", "{}", "[]").replace(r#""version":3"#, r#""version":3,"extra":1"#), "unknown field"),
        (theme_json("{}", "{}", "[]").replace(r#""version":3"#, r#""version":0"#), "version"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("brightness", ">", 0.1), r#"{"add":{"path":"tone.shadows","value":5}}"#))), "brightness"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", "=", 0.1), r#"{"add":{"path":"tone.shadows","value":5}}"#))), "="),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.contrst","value":5}}"#))), "tone.contrst"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"base.exposure","value":1}}"#))), "base.exposure"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"version","value":1}}"#))), "version"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", ">", 0.1), r#"{"clamp":{"path":"tone.shadows","min":5,"max":1}}"#))), "min"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.shadows","value":5,"extra":1}}"#))), "unknown field"),
        (theme_json("{}", "{}", &format!("[{},{}]", ok_rule, ok_rule)), "trùng"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", r#"{"all":[]}"#, r#"{"add":{"path":"tone.shadows","value":5}}"#))), "all rỗng"),
        (theme_json(r#"{"tone":{"contrst":5}}"#, "{}", "[]"), "tone.contrst"),
        (theme_json(r#"{"base":{"exposure":1}}"#, "{}", "[]"), "base.exposure"),
        (theme_json(r#"{"theme":{"id":"x","version":1}}"#, "{}", "[]"), "theme"),
        (theme_json(r#"{"tone":{"contrast":500}}"#, "{}", "[]"), "base_recipe"),
        (theme_json("{}", r#"{"exposure":"manual"}"#, "[]"), "manual"),
        (theme_json("{}", r#"{"exposure_offset":9}"#, "[]"), "exposure_offset"),
        (theme_json("{}", r#"{"targets":{"mid_gray_luma":0}}"#, "[]"), "mid_gray_luma"),
        (theme_json("{}", r#"{"wb":"manual"}"#, "[]"), "manual"),
        // GĐ1d22: chủ đề không đặt được cắt/xoay (geometry không nằm trong mẫu, kiểm khóa lạ).
        (theme_json(r#"{"geometry":{"angle":3}}"#, "{}", "[]"), "geometry"),
    ];
    for (json, expect) in cases {
        let e = Theme::from_json(&json).expect_err(&format!("phải bị từ chối: {json}"));
        assert!(e.contains(expect), "lỗi {e:?} thiếu {expect:?} cho {json}");
    }
}

#[test]
fn set_add_scale_clamp_change_the_recipe() {
    let r = run(&format!(
        "[{},{},{},{}]",
        rule("a", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"tone.contrast","value":33}}"#),
        rule("b", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.highlights","value":-15}}"#),
        rule("c", &cmp("mean_luma", ">", 0.1), r#"{"scale":{"path":"detail.sharpen.radius","factor":2.0}}"#),
        rule("d", &cmp("mean_luma", ">", 0.1), r#"{"clamp":{"path":"tone.highlights","min":-12,"max":5}}"#),
    ));
    assert_eq!(r.recipe.tone.contrast, 33.0);
    assert_eq!(r.recipe.detail.sharpen.radius, 2.0);
    assert_eq!(r.recipe.tone.highlights, -12.0, "-5 cộng -15 là -20 rồi kẹp vào [-12, 5]");
    assert!(r.rules.iter().all(|o| o.status == RuleStatus::Applied));
}

#[test]
fn rules_run_in_order_and_later_rules_see_earlier_changes() {
    let r = run(&format!(
        "[{},{}]",
        rule("a", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"tone.contrast","value":50}}"#),
        rule("b", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.contrast","value":10}}"#),
    ));
    assert_eq!(r.recipe.tone.contrast, 60.0);
    // đảo thứ tự cho kết quả khác: set sau add
    let r2 = run(&format!(
        "[{},{}]",
        rule("b", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.contrast","value":10}}"#),
        rule("a", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"tone.contrast","value":50}}"#),
    ));
    assert_eq!(r2.recipe.tone.contrast, 50.0);
}

#[test]
fn comparison_operators_and_all_any() {
    let a = analysis(); // mean_luma 0,30; clipped_highlights 0,04; mean_hue_warmth 0,7
    let _ = a;
    let add = r#"{"add":{"path":"tone.shadows","value":1}}"#;
    let cases: Vec<(String, bool)> = vec![
        (cmp("mean_luma", ">", 0.30), false),
        (cmp("mean_luma", ">=", 0.30), true),
        (cmp("mean_luma", "<", 0.30), false),
        (cmp("mean_luma", "<=", 0.30), true),
        (cmp("clipped_highlights", "==", 0.04), true),
        (cmp("clipped_highlights", "==", 0.05), false),
        (format!(r#"{{"all":[{},{}]}}"#, cmp("mean_luma", ">", 0.2), cmp("mean_hue_warmth", ">", 0.6)), true),
        (format!(r#"{{"all":[{},{}]}}"#, cmp("mean_luma", ">", 0.2), cmp("mean_hue_warmth", ">", 0.8)), false),
        (format!(r#"{{"any":[{},{}]}}"#, cmp("mean_luma", ">", 0.9), cmp("mean_hue_warmth", ">", 0.6)), true),
        (format!(r#"{{"any":[{},{}]}}"#, cmp("mean_luma", ">", 0.9), cmp("mean_hue_warmth", ">", 0.8)), false),
        (format!(r#"{{"all":[{},{{"any":[{},{}]}}]}}"#, cmp("mean_luma", ">", 0.2), cmp("clipped_shadows", ">", 0.5), cmp("mean_saturation", "<", 0.06)), true),
    ];
    for (when, want) in cases {
        let r = run(&format!("[{}]", rule("x", &when, add)));
        let got = status(&r, "x");
        assert_eq!(got == RuleStatus::Applied, want, "{when}: {got:?}");
        assert!(got == RuleStatus::Applied || got == RuleStatus::NotMatched, "{when}: {got:?}");
    }
}

#[test]
fn rules_using_unavailable_metrics_are_skipped_and_recorded() {
    let add = r#"{"add":{"path":"color.hsl.orange.sat","value":-50}}"#;
    let r = run(&format!(
        "[{},{},{}]",
        rule("skin", &cmp("skin_fraction", ">", 0.05), add),
        rule("hue", &cmp("dominant_hue", ">", 10.0), add),
        rule("mixed", &format!(r#"{{"all":[{},{}]}}"#, cmp("mean_luma", ">", 0.1), cmp("skin_fraction", ">", 0.0)), add),
    ));
    assert_eq!(status(&r, "skin"), RuleStatus::Skipped("số liệu skin_fraction chưa có".into()));
    assert_eq!(status(&r, "hue"), RuleStatus::Skipped("số liệu dominant_hue chưa có".into()));
    assert_eq!(status(&r, "mixed"), RuleStatus::Skipped("số liệu skin_fraction chưa có".into()));
    assert_eq!(r.recipe.color.hsl.orange.sat, 0.0, "quy tắc bị bỏ qua không đổi Recipe");
}

#[test]
fn missing_lut_path_is_skipped_and_present_lut_is_scaled() {
    let scale = r#"{"scale":{"path":"lut.intensity","factor":0.6}}"#;
    let r = run(&format!("[{}]", rule("l", &cmp("mean_luma", ">", 0.1), scale)));
    match status(&r, "l") {
        RuleStatus::Skipped(why) => assert!(why.contains("lut.intensity"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(r.recipe.lut.is_none());
    let t = theme_with(r#"{"lut":{"id":"film.cube","intensity":70}}"#, "{}", &format!("[{}]", rule("l", &cmp("mean_luma", ">", 0.1), scale)));
    let r2 = apply_theme(&t, &analysis()).unwrap();
    assert_eq!(status(&r2, "l"), RuleStatus::Applied);
    assert!((r2.recipe.lut.unwrap().intensity - 42.0).abs() < 1e-12);
}

#[test]
fn non_finite_results_are_skipped() {
    let r = run(&format!("[{}]", rule("big", &cmp("mean_luma", ">", 0.1), r#"{"scale":{"path":"tone.contrast","factor":1e308}}"#)));
    // 10 × 1e308 tràn thành vô cực: bỏ qua, Recipe giữ nguyên
    assert!(matches!(status(&r, "big"), RuleStatus::Skipped(_)));
    assert_eq!(r.recipe.tone.contrast, 10.0);
}

#[test]
fn final_clamp_is_reported_and_recipe_validates() {
    let r = run(&format!("[{}]", rule("hi", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"tone.contrast","value":150}}"#)));
    assert_eq!(r.recipe.tone.contrast, 100.0);
    assert_eq!(r.clamped, vec![ClampedField { path: "tone.contrast".into(), before: 150.0, after: 100.0 }]);
    assert!(r.recipe.validate().is_ok());
    assert!(run("[]").clamped.is_empty());
}

use edp_core::ClampedField;

#[test]
fn exposure_offset_theme_ref_and_wb_note() {
    let t = theme_with(r#"{}"#, r#"{"exposure_offset":0.3,"wb":"auto"}"#, "[]");
    let r = apply_theme(&t, &analysis()).unwrap();
    assert!((r.recipe.base.exposure - 1.3).abs() < 1e-12);
    assert_eq!(r.recipe.base.wb.mode, edp_core::recipe::WbMode::AsShot);
    assert_eq!(r.recipe.theme, Some(edp_core::ThemeRef { id: "t".into(), version: 3 }));
    assert_eq!(r.notes.len(), 1);
    let t2 = theme_with(r#"{}"#, r#"{"wb":"as_shot"}"#, "[]");
    assert!(apply_theme(&t2, &analysis()).unwrap().notes.is_empty());
    // exposure_offset đẩy base.exposure ra ngoài [-5, 5] thì bị kẹp
    let t3 = theme_with(r#"{}"#, r#"{"exposure_offset":4.5}"#, "[]");
    let mut a = analysis();
    a.exposure_ev = 3.0;
    let r3 = apply_theme(&t3, &a).unwrap();
    assert_eq!(r3.recipe.base.exposure, 5.0);
    assert_eq!(r3.clamped.len(), 1);
    assert_eq!(r3.clamped[0].path, "base.exposure");
}

#[test]
fn auto_white_balance_is_written_into_the_recipe_when_the_estimate_applies() {
    use edp_core::recipe::{Wb, WbMode};
    let t = theme_with(r#"{}"#, r#"{"wb":"auto"}"#, "[]");
    let mut a = analysis();
    a.wb = wb_estimate(WbReason::Applied);
    let r = apply_theme(&t, &a).unwrap();
    assert_eq!(r.recipe.base.wb, Wb { mode: WbMode::Auto, kelvin: 4800.0, tint: -12.0 });
    assert_eq!(r.notes.len(), 1);
    assert!(r.notes[0].contains("áp cân bằng trắng tự động") && r.notes[0].contains("4800") && r.notes[0].contains("đã kẹp"), "{}", r.notes[0]);
    assert!(r.clamped.is_empty(), "kelvin 4800 và tint -12 nằm trong khoảng của Recipe");
    // chủ đề đặt as_shot không bao giờ nhận cân bằng trắng tự động, dù ước lượng áp được
    let t2 = theme_with(r#"{}"#, r#"{"wb":"as_shot"}"#, "[]");
    let r2 = apply_theme(&t2, &a).unwrap();
    assert_eq!(r2.recipe.base.wb.mode, WbMode::AsShot);
    assert!(r2.notes.is_empty());
}

#[test]
fn auto_white_balance_keeps_as_shot_and_says_why_when_the_estimate_does_not_apply() {
    use edp_core::recipe::WbMode;
    let t = theme_with(r#"{}"#, r#"{"wb":"auto"}"#, "[]");
    for (reason, text) in [
        (WbReason::TooFewNeutrals, "ít điểm gần trung tính: 1234 điểm, 4.6% số mẫu"),
        (WbReason::WithinDeadZone, "trong vùng chết"),
        (WbReason::SolveFailed, "không hội tụ"),
    ] {
        let mut a = analysis();
        a.wb = wb_estimate(reason);
        let r = apply_theme(&t, &a).unwrap();
        assert_eq!(r.recipe.base.wb.mode, WbMode::AsShot, "{reason:?}");
        assert_eq!((r.recipe.base.wb.kelvin, r.recipe.base.wb.tint), (6500.0, 0.0), "{reason:?}");
        assert_eq!(r.notes.len(), 1);
        assert!(r.notes[0].starts_with("normalize.wb = auto: giữ as_shot") && r.notes[0].contains(text), "{reason:?}: {}", r.notes[0]);
    }
}

#[test]
fn auto_edit_is_deterministic_and_uses_the_theme_mid_gray_target() {
    let img = pattern_image(48, 32);
    let t = theme("[]");
    let a = auto_edit(&img, &t).unwrap();
    let b = auto_edit(&img, &t).unwrap();
    assert_eq!(a, b);
    // mục tiêu xám giữa 0,36 thay vì 0,18: cần thêm đúng 1 EV so với mục tiêu 0,18 (khi không bị chặn bởi chống cháy)
    let flat = ImageBuf::new(16, 16, vec![0.09; 16 * 16 * 3]).unwrap();
    let low = auto_edit(&flat, &theme_with("{}", r#"{"targets":{"mid_gray_luma":0.18}}"#, "[]")).unwrap();
    let high = auto_edit(&flat, &theme_with("{}", r#"{"targets":{"mid_gray_luma":0.36}}"#, "[]")).unwrap();
    assert!((high.recipe.base.exposure - low.recipe.base.exposure - 1.0).abs() < 0.0125, "{} và {}", high.recipe.base.exposure, low.recipe.base.exposure);
}

#[test]
fn every_builtin_theme_gives_a_valid_recipe_and_skips_the_skin_rules() {
    let img = pattern_image(64, 48);
    for t in builtin_themes().unwrap() {
        let r = auto_edit(&img, &t).unwrap();
        assert!(r.recipe.validate().is_ok(), "{}", t.id);
        assert_eq!(r.recipe.theme, Some(edp_core::ThemeRef { id: t.id.clone(), version: t.version }));
        assert_eq!(r.rules.len(), t.rules.len());
        assert!((-5.0..=5.0).contains(&r.recipe.base.exposure));
        let skin = r.rules.iter().find(|o| o.id == "protect-skin");
        if let Some(o) = skin {
            assert_eq!(o.status, RuleStatus::Skipped("số liệu skin_fraction chưa có".into()), "{}", t.id);
        }
        assert_eq!(r.notes.len(), 1, "{}: normalize.wb là auto nên có ghi chú", t.id);
    }
}

const SKIN_BASE: &str = r#"{"color":{"hsl":{"orange":{"sat":20}}}}"#;
const SKIN_RULE: &str = r#"{"clamp":{"path":"color.hsl.orange.sat","min":-10,"max":5}}"#;

fn run_with_skin(skin: Option<f64>) -> ThemeResult {
    let rules = format!("[{},{}]", rule("protect", &cmp("skin_fraction", ">", 0.05), SKIN_RULE), rule("hue", &cmp("dominant_hue", ">", 10.0), SKIN_RULE));
    let mut a = analysis();
    a.skin_fraction = skin;
    apply_theme(&theme_with(SKIN_BASE, "{}", &rules), &a).unwrap()
}

#[test]
fn skin_fraction_present_drives_the_rule_and_absent_skips_it() {
    let r = run_with_skin(Some(0.2));
    assert_eq!(status(&r, "protect"), RuleStatus::Applied);
    assert_eq!(r.recipe.color.hsl.orange.sat, 5.0, "kẹp 20 về biên 5");
    assert_eq!(r.analysis.skin_fraction, Some(0.2));
    let r = run_with_skin(Some(0.03));
    assert_eq!(status(&r, "protect"), RuleStatus::NotMatched);
    assert_eq!(r.recipe.color.hsl.orange.sat, 20.0);
    let r = run_with_skin(None);
    assert_eq!(status(&r, "protect"), RuleStatus::Skipped("số liệu skin_fraction chưa có".into()));
    assert_eq!(r.recipe.color.hsl.orange.sat, 20.0);
    assert_eq!(status(&r, "hue"), RuleStatus::Skipped("số liệu dominant_hue chưa có".into()), "dominant_hue vẫn chưa có");
}

#[test]
fn auto_edit_with_skin_passes_the_normalized_ev_and_records_errors() {
    let img = pattern_image(64, 48);
    let t = theme_with(SKIN_BASE, r#"{"wb":"as_shot"}"#, &format!("[{}]", rule("protect", &cmp("skin_fraction", ">", 0.05), SKIN_RULE)));
    let seen = std::cell::Cell::new(f64::NAN);
    let ok = auto_edit_with_skin(&img, &t, |i, ev| {
        assert_eq!((i.width, i.height), (64, 48));
        seen.set(ev);
        Ok(0.2)
    })
    .unwrap();
    assert_eq!(seen.get(), ok.analysis.exposure_ev, "hàm nhận EV chuẩn hóa, chưa cộng exposure_offset");
    assert_eq!(status(&ok, "protect"), RuleStatus::Applied);
    assert_eq!(ok.recipe.color.hsl.orange.sat, 5.0);
    let bad = auto_edit_with_skin(&img, &t, |_, _| Err("hỏng".to_string())).unwrap();
    assert_eq!(status(&bad, "protect"), RuleStatus::Skipped("số liệu skin_fraction chưa có".into()));
    assert_eq!(bad.notes, vec!["skin_fraction không tính được: hỏng".to_string()]);
    // không có skin: giống hệt auto_edit ngoài ghi chú
    let plain = auto_edit(&img, &t).unwrap();
    assert_eq!(plain.recipe, bad.recipe);
    assert_eq!(plain.analysis, bad.analysis);
    assert_eq!(plain.rules, bad.rules);
    assert!(plain.notes.is_empty());
}

#[test]
fn builtin_themes_apply_protect_skin_when_skin_fraction_is_high() {
    let img = pattern_image(64, 48);
    for t in builtin_themes().unwrap() {
        let r = auto_edit_with_skin(&img, &t, |_, _| Ok(0.3)).unwrap();
        assert!(r.recipe.validate().is_ok(), "{}", t.id);
        if let Some(o) = r.rules.iter().find(|o| o.id == "protect-skin") {
            assert_eq!(o.status, RuleStatus::Applied, "{}", t.id);
        }
        let low = auto_edit_with_skin(&img, &t, |_, _| Ok(0.0)).unwrap();
        if let Some(o) = low.rules.iter().find(|o| o.id == "protect-skin") {
            assert_eq!(o.status, RuleStatus::NotMatched, "{}", t.id);
        }
    }
}

/// Số liệu giả cho luật tông (GĐ2f): chỉ đổi `luma_p05`, `luma_p95`, `clipped_highlights`; các số khác không kích hoạt luật nào khác đáng kể.
fn tone_analysis(p05: f64, p95: f64, clipped: f64) -> Analysis {
    let mut a = analysis();
    a.luma_p05 = p05;
    a.luma_p95 = p95;
    a.clipped_highlights = clipped;
    a.clipped_shadows = 0.0;
    a.mean_luma = 0.3;
    a
}

fn status_of(r: &ThemeResult, id: &str) -> Option<RuleStatus> {
    r.rules.iter().find(|o| o.id == id).map(|o| o.status.clone())
}

#[test]
fn tone_rules_apply_to_all_five_themes_on_a_high_contrast_analysis() {
    for t in builtin_themes().unwrap() {
        let r = apply_theme(&t, &tone_analysis(0.005, 0.9, 0.05)).unwrap();
        assert_eq!(status_of(&r, "lift-deep-shadows"), Some(RuleStatus::Applied), "{}", t.id);
        assert_eq!(status_of(&r, "tame-bright-areas"), Some(RuleStatus::Applied), "{}", t.id);
        // studio-pro đã có `protect-highlights` giống hệt `tame-clipping` nên không thêm luật thứ hai (spec GĐ2f D4)
        let clip_rule = if t.id == "studio-pro" { "protect-highlights" } else { "tame-clipping" };
        assert_eq!(status_of(&r, clip_rule), Some(RuleStatus::Applied), "{}", t.id);
        assert_eq!(status_of(&r, "tame-clipping").is_some(), t.id != "studio-pro", "{}", t.id);
        assert_eq!(r.recipe.tone.shadows, t.base_recipe.tone.shadows + 25.0, "{}", t.id);
        assert_eq!(r.recipe.tone.highlights, t.base_recipe.tone.highlights - 40.0, "{}", t.id);
    }
}

#[test]
fn tone_rules_stay_quiet_on_a_balanced_or_boundary_analysis_and_every_theme_is_version_4() {
    for t in builtin_themes().unwrap() {
        assert!(t.version >= 4, "{}", t.id); // GĐ1d17: thêm target; GĐ1d20: Studio, Dreamy, Neutral lên 5
        // ảnh cân bằng, và ảnh đúng trên biên (điều kiện là bất đẳng thức chặt)
        for a in [tone_analysis(0.05, 0.6, 0.0), tone_analysis(0.01, 0.85, 0.02)] {
            let r = apply_theme(&t, &a).unwrap();
            for id in ["lift-deep-shadows", "tame-bright-areas", "tame-clipping", "protect-highlights"] {
                if let Some(s) = status_of(&r, id) {
                    assert_eq!(s, RuleStatus::NotMatched, "{}/{id}", t.id);
                }
            }
            assert_eq!(r.recipe.tone.shadows, t.base_recipe.tone.shadows, "{}", t.id);
            assert_eq!(r.recipe.tone.highlights, t.base_recipe.tone.highlights, "{}", t.id);
        }
    }
}

// ---- GĐ2g: chỉnh tự động theo người (subject)
use edp_core::{Mask, SubjectMasks};

const SUBJECT: &str = r#"{"min_person_fraction":0.05,"skin_target_luma":0.28,"skin_ev_range":[-0.3,1.5],"background_ev":-0.3,"skin_wb":"skin_only"}"#;

fn subject_theme(subject: &str) -> Theme {
    let j = format!(r#"{{"id":"t","version":3,"name":{{"en":"T","vi":"T"}},"base_recipe":{{}},"normalize":{{"wb":"auto"}},"subject":{subject},"rules":[]}}"#);
    Theme::from_json(&j).unwrap_or_else(|e| panic!("{e}"))
}

/// Ảnh phẳng `v` và mặt nạ: da phủ nửa trái, người phủ cả ảnh (nên nền = 0).
fn subject_case(v: f32, person_all: f32) -> (ImageBuf, SubjectMasks) {
    let img = ImageBuf::new(64, 48, vec![v; 64 * 48 * 3]).unwrap();
    let skin = Mask::new(2, 1, vec![1.0, 0.0]).unwrap();
    let person = Mask::new(2, 1, vec![person_all, person_all]).unwrap();
    // quần áo không dùng trong các ca này (GĐ1d9a: chủ đề tự động không thêm lớp quần áo)
    let clothes = Mask::new(2, 1, vec![0.0, 0.0]).unwrap();
    (img, SubjectMasks { skin, person, clothes })
}

fn with_subject(t: &Theme, img: &ImageBuf, m: &SubjectMasks) -> ThemeResult {
    auto_edit_with_subject(img, t, |_, _| Ok((0.1, m.clone()))).unwrap()
}

#[test]
fn subject_is_validated() {
    for (bad, what) in [
        (r#"{"min_person_fraction":1.5,"skin_target_luma":0.3,"skin_ev_range":[0,1],"background_ev":0}"#, "min_person_fraction"),
        (r#"{"min_person_fraction":0.1,"skin_target_luma":0,"skin_ev_range":[0,1],"background_ev":0}"#, "skin_target_luma"),
        (r#"{"min_person_fraction":0.1,"skin_target_luma":0.3,"skin_ev_range":[1,0],"background_ev":0}"#, "skin_ev_range"),
        (r#"{"min_person_fraction":0.1,"skin_target_luma":0.3,"skin_ev_range":[0,9],"background_ev":0}"#, "skin_ev_range"),
        (r#"{"min_person_fraction":0.1,"skin_target_luma":0.3,"skin_ev_range":[0,1],"background_ev":0.5}"#, "background_ev"),
        (r#"{"min_person_fraction":0.1,"skin_target_luma":0.3,"skin_ev_range":[0,1],"background_ev":0,"extra":1}"#, "unknown field"),
    ] {
        let j = format!(r#"{{"id":"t","version":3,"name":{{"en":"T","vi":"T"}},"base_recipe":{{}},"subject":{bad}}}"#);
        let e = Theme::from_json(&j).unwrap_err();
        assert!(e.contains(what), "{what}: {e}");
    }
    let t = subject_theme(SUBJECT);
    let s = t.subject.unwrap();
    assert_eq!((s.min_person_fraction, s.skin_target_luma, s.skin_ev_range, s.background_ev, s.skin_wb), (0.05, 0.28, [-0.3, 1.5], -0.3, SkinWb::SkinOnly));
    // skin_wb mặc định là global; chủ đề không có subject thì None
    let d = subject_theme(r#"{"min_person_fraction":0.1,"skin_target_luma":0.3,"skin_ev_range":[0,1],"background_ev":0}"#);
    assert_eq!(d.subject.unwrap().skin_wb, SkinWb::Global);
    assert!(theme("[]").subject.is_none());
}

#[test]
fn dark_skin_gets_a_clamped_positive_layer_and_the_background_is_dimmed() {
    // ảnh phẳng 0,05: EV chuẩn hóa +1,85 (0,18 / 0,05 = 3,6 -> 1,85) kẹp tối đa 4 nên EV là 1,85; da cũng 0,05 x 2^1,85 = 0,18: đích 0,28 -> +0,64 EV
    let t = subject_theme(SUBJECT);
    let (img, m) = subject_case(0.05, 0.5);
    let r = with_subject(&t, &img, &m);
    let info = r.subject.clone().unwrap();
    assert!((info.person_fraction - 1.0).abs() < 1e-9, "mọi ô có xác suất người 0,5 trở lên");
    let skin_luma = info.skin_luma.unwrap();
    let want_ev = (0.28 / skin_luma).log2().clamp(-0.3, 1.5);
    assert!(want_ev > 0.3, "da tối phải được nâng: {want_ev}");
    let ids: Vec<&str> = r.recipe.layers.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["auto-skin", "auto-background", "auto-clothes"]);
    assert!((r.recipe.layers[0].adjust.exposure - want_ev).abs() < 1e-12);
    assert_eq!(r.recipe.layers[1].adjust.exposure, -0.3);
    assert_eq!((r.recipe.layers[0].mask.kind, r.recipe.layers[1].mask.kind), (edp_core::MaskType::Skin, edp_core::MaskType::Background));
    assert_eq!(r.masks.len(), 3);
    assert_eq!(r.masks["clothes"], m.clothes);
    assert_eq!(r.masks["background"].data, m.person.inverted().data);
    assert_eq!(r.masks["skin"], m.skin);
    assert_eq!((info.skin_ev, info.background_ev), (Some(want_ev), Some(-0.3)));
    r.recipe.validate().unwrap();
    // kẹp ở biên trên: đích rất sáng so với da
    let hi = subject_theme(r#"{"min_person_fraction":0.05,"skin_target_luma":1.0,"skin_ev_range":[-0.3,0.4],"background_ev":0}"#);
    let r = with_subject(&hi, &img, &m);
    assert_eq!(r.recipe.layers.len(), 2, "background_ev 0 thì không có lớp nền; còn lớp da và lớp quần áo");
    assert_eq!(r.recipe.layers[0].adjust.exposure, 0.4);
    assert_eq!(r.recipe.layers[1].id, "auto-clothes");
}

#[test]
fn personal_theme_also_adds_the_clothes_layer() {
    // GĐ1d9a C7: chủ đề cá nhân có mục subject do hệ thống gắn, nên cũng có lớp quần áo
    let base = edp_core::Recipe::from_json(r#"{"version":1}"#).unwrap();
    let t = crate::personal::personal_theme("my-test", 1, "Mine", &base, 0.0).unwrap();
    let (img, m) = subject_case(0.05, 0.5);
    let r = with_subject(&t, &img, &m);
    assert!(r.recipe.layers.iter().any(|l| l.id == "auto-clothes" && l.mask_key() == "clothes"));
    assert!(r.masks.contains_key("clothes"));
}

#[test]
fn clothes_layer_is_neutral_and_added_whenever_person_passes_the_gate() {
    // GĐ1d9a C7: mọi chủ đề có mục subject, qua cổng người: lớp quần áo trung tính, mặt nạ `clothes` vào kết quả
    let t = subject_theme(SUBJECT);
    let (img, m) = subject_case(0.05, 0.5);
    let r = with_subject(&t, &img, &m);
    let c = r.recipe.layers.iter().find(|l| l.id == "auto-clothes").expect("có lớp quần áo");
    assert_eq!(c.mask.kind, edp_core::MaskType::Clothes);
    assert_eq!(c.mask_key(), "clothes");
    assert_eq!(c.adjust, edp_core::LayerAdjust::default(), "adjust trung tính");
    assert!(r.subject.as_ref().unwrap().clothes_layer);
    assert_eq!(r.masks["clothes"], m.clothes);
    // dưới ngưỡng người: không có lớp, không có mặt nạ
    let (img, m) = subject_case(0.05, 0.01);
    let r = with_subject(&t, &img, &m);
    assert!(!r.recipe.layers.iter().any(|l| l.id == "auto-clothes") && !r.masks.contains_key("clothes"));
    assert!(!r.subject.unwrap().clothes_layer);
}

#[test]
fn skin_already_at_target_or_person_too_small_adds_no_skin_layer() {
    let t = subject_theme(SUBJECT);
    // người quá nhỏ: không thêm lớp nào
    let (img, m) = subject_case(0.05, 0.01);
    let r = with_subject(&t, &img, &m);
    assert!(r.recipe.layers.is_empty() && r.masks.is_empty());
    let info = r.subject.unwrap();
    assert!(info.skipped[0].contains("dưới ngưỡng"), "{:?}", info.skipped);
    // da đã đúng mức đích (đích bằng đúng độ sáng da đo được): lớp da bỏ, lớp nền vẫn có
    let (img, m) = subject_case(0.05, 0.5);
    let measured = with_subject(&t, &img, &m).subject.unwrap().skin_luma.unwrap();
    let on = subject_theme(&format!(r#"{{"min_person_fraction":0.05,"skin_target_luma":{measured},"skin_ev_range":[-1,1],"background_ev":-0.3}}"#));
    let r = with_subject(&on, &img, &m);
    let ids: Vec<&str> = r.recipe.layers.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["auto-background", "auto-clothes"]);
    assert!(r.subject.unwrap().skipped.iter().any(|s| s.contains("không thêm EV cho lớp da")));
}

#[test]
fn skin_only_wb_moves_the_correction_from_the_whole_image_to_the_skin_layer() {
    let t = subject_theme(SUBJECT);
    let (img, m) = subject_case(0.05, 0.5);
    let mut a = analysis();
    a.wb = wb_estimate(WbReason::Applied); // kelvin đã kẹp 4800
    let mut r = apply_theme(&t, &a).unwrap();
    assert_eq!(r.recipe.base.wb.mode, edp_core::recipe::WbMode::Auto);
    crate::apply::apply_subject(&mut r, t.subject.as_ref().unwrap(), &img, &m).unwrap();
    assert_eq!(r.recipe.base.wb, edp_core::recipe::Wb::default(), "giữ as_shot toàn ảnh");
    let cast = 1e6 / 4800.0 - 1e6 / 6500.0;
    let temp = r.recipe.layers[0].adjust.temp;
    assert!((temp - (-cast / SKIN_TEMP_MIRED_PER_UNIT)).abs() < 1e-9 && temp < 0.0, "da được làm lạnh: {temp}");
    assert!(r.notes.iter().any(|n| n.contains("skin_only")));
    // global: base.wb giữ nguyên và lớp da không có temp
    let g = subject_theme(r#"{"min_person_fraction":0.05,"skin_target_luma":0.28,"skin_ev_range":[-0.3,1.5],"background_ev":0,"skin_wb":"global"}"#);
    let mut r = apply_theme(&g, &a).unwrap();
    crate::apply::apply_subject(&mut r, g.subject.as_ref().unwrap(), &img, &m).unwrap();
    assert_eq!(r.recipe.base.wb.mode, edp_core::recipe::WbMode::Auto);
    assert_eq!(r.recipe.layers[0].adjust.temp, 0.0);
}

#[test]
fn mask_failure_and_themes_without_subject_add_no_layers() {
    let t = subject_theme(SUBJECT);
    let img = ImageBuf::new(64, 48, vec![0.05; 64 * 48 * 3]).unwrap();
    let r = auto_edit_with_subject(&img, &t, |_, _| Err("không nạp được model".to_string())).unwrap();
    assert!(r.recipe.layers.is_empty() && r.subject.is_none());
    assert!(r.notes.iter().any(|n| n.contains("không nạp được model")));
    // chủ đề không có subject: Recipe giống từng trường với auto_edit_with_skin
    let plain = theme("[]");
    let (img2, m) = subject_case(0.05, 0.5);
    let a = auto_edit_with_subject(&img2, &plain, |_, _| Ok((0.1, m.clone()))).unwrap();
    let b = auto_edit_with_skin(&img2, &plain, |_, _| Ok(0.1)).unwrap();
    assert_eq!(a.recipe, b.recipe);
    assert!(a.recipe.layers.is_empty() && a.masks.is_empty() && a.subject.is_none());
}

#[test]
fn every_builtin_theme_has_a_valid_subject() {
    for t in builtin_themes().unwrap() {
        let s = t.subject.unwrap_or_else(|| panic!("{} thiếu subject", t.id));
        assert_eq!(s.min_person_fraction, 0.05, "{}", t.id);
        assert_eq!(s.skin_wb, if t.id == "studio-pro" { SkinWb::Global } else { SkinWb::SkinOnly }, "{}", t.id);
        assert!(s.background_ev <= 0.0 && s.skin_ev_range[0] <= s.skin_ev_range[1], "{}", t.id);
    }
}

#[test]
fn theme_effects_are_kept_and_their_masks_resolved() {
    // GĐ1d20: chủ đề có hiệu ứng (glow toàn ảnh): Recipe mang hiệu ứng và `masks` có khóa `layer:fx-<id>` để render được
    let t = theme_with(
        r#"{"effects":[{"id":"theme-glow","type":"glow","intensity":30,"blend":"add","color":{"hue":28,"sat":30,"value":100},"shape":{"radius":28,"threshold":55}}]}"#,
        "{}",
        "[]",
    );
    let img = ImageBuf::new(64, 48, vec![0.18; 64 * 48 * 3]).unwrap();
    let r = auto_edit(&img, &t).unwrap();
    assert_eq!(r.recipe.effects.len(), 1);
    assert!(r.masks.contains_key("layer:fx-theme-glow"), "{:?}", r.masks.keys().collect::<Vec<_>>());
    // chủ đề không có hiệu ứng: không thêm mặt nạ nào
    assert!(auto_edit(&img, &theme("[]")).unwrap().masks.is_empty());
}
