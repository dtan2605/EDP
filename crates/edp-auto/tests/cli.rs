//! Test phân tích dòng lệnh (spec GĐ2e mục 3.4, 3.5).
use edp_auto::*;
use edp_export::{Chroma, ColorSpace, Format};
use std::path::PathBuf;

fn args(s: &[&str]) -> Vec<String> {
    s.iter().map(|x| x.to_string()).collect()
}

#[test]
fn defaults_match_the_spec() {
    let c = parse_args(&args(&["x.nef", "--theme", "neutral-muse", "--out", "out"])).unwrap();
    assert_eq!(c.inputs, vec![PathBuf::from("x.nef")]);
    assert_eq!((c.theme.as_str(), c.out.clone()), ("neutral-muse", PathBuf::from("out")));
    assert_eq!(c.formats, vec![Format::Jpeg { quality: 92, chroma: Chroma::C444, progressive: true }]);
    assert_eq!(c.space, ColorSpace::Srgb);
    assert_eq!((c.preview_long_edge, c.with_baseline, c.use_skin, c.overwrite), (Some(1280), false, true, false));
    assert_eq!((c.models_dir.clone(), c.models_required), (Some(PathBuf::from("models")), false));
    assert_eq!((c.tile, c.timeout_s, c.max_memory_gb), (2048, 600, 12));
    assert_eq!(c.highlight.name(), "rebuild7");
    assert!(c.raw_cli.is_none() && c.tmp.is_none() && !c.list_themes);
}

#[test]
fn every_option_is_read() {
    let c = parse_args(&args(&[
        "a.nef", "dir", "--theme", "elegant", "--out", "o", "--format", "jpeg,webp,tiff16", "--space", "display-p3", "--jpeg-quality", "80", "--webp-quality", "70", "--no-preview", "--with-baseline",
        "--models", "m", "--tile", "1024", "--overwrite", "--highlight", "clip", "--tmp", "tt", "--raw-cli", "r.exe", "--timeout-s", "30", "--max-memory-gb", "4",
    ]))
    .unwrap();
    assert_eq!(c.inputs.len(), 2);
    assert_eq!(c.formats.len(), 3);
    assert_eq!(c.formats[0], Format::Jpeg { quality: 80, chroma: Chroma::C444, progressive: true });
    assert_eq!(c.formats[1], Format::Webp { quality: 70 });
    assert_eq!(c.space, ColorSpace::DisplayP3);
    assert_eq!((c.preview_long_edge, c.with_baseline, c.overwrite), (None, true, true));
    assert_eq!((c.models_dir.clone(), c.models_required), (Some(PathBuf::from("m")), true));
    assert_eq!((c.tile, c.timeout_s, c.max_memory_gb), (1024, 30, 4));
    assert_eq!(c.highlight.name(), "clip");
    assert_eq!((c.tmp.clone(), c.raw_cli.clone()), (Some(PathBuf::from("tt")), Some(PathBuf::from("r.exe"))));
    let c = parse_args(&args(&["a.nef", "--theme", "t", "--out", "o", "--no-skin", "--preview-long-edge", "800"])).unwrap();
    assert_eq!((c.use_skin, c.models_dir.clone(), c.preview_long_edge), (false, None, Some(800)));
}

#[test]
fn invalid_command_lines_are_rejected_with_a_reason() {
    let ok = ["a.nef", "--theme", "t", "--out", "o"];
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (vec!["a.nef", "--out", "o"], "--theme"),
        (vec!["a.nef", "--theme", "t"], "--out"),
        (vec!["--theme", "t", "--out", "o"], "đầu vào"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--format", "png8,png16"], ".png"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--format", "jpeg", "--space", "prophoto"], "jpeg"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--space", "xyz"], "xyz"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--no-preview", "--preview-long-edge", "800"], "--no-preview"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--no-skin", "--models", "m"], "--no-skin"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--tile", "0"], "--tile"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--tile", "abc"], "--tile"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--jpeg-quality", "0"], "--jpeg-quality"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--preview-long-edge", "0"], "--preview-long-edge"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--timeout-s", "0"], "--timeout-s"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--highlight", "rebuild2"], "--highlight"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--bogus"], "--bogus"),
        (vec!["a.nef", "--theme"], "--theme"),
    ];
    for (a, want) in cases {
        let e = parse_args(&args(&a)).unwrap_err();
        assert!(e.contains(want), "{a:?}: {e}");
    }
    assert!(parse_args(&args(&ok)).is_ok());
}

#[test]
fn cube_options_are_read_and_validated() {
    let base = ["a.nef", "--theme", "t", "--out", "o"];
    assert_eq!(parse_args(&args(&base)).unwrap().cube, None);
    let with = |extra: &[&str]| args(&[&base[..], extra].concat());
    assert_eq!(parse_args(&with(&["--cube"])).unwrap().cube, Some(33));
    assert_eq!(parse_args(&with(&["--cube", "--cube-size", "17"])).unwrap().cube, Some(17));
    assert!(parse_args(&with(&["--cube-size", "33"])).unwrap_err().contains("--cube-size cần --cube"));
    for bad in ["1", "66", "abc"] {
        assert!(parse_args(&with(&["--cube", "--cube-size", bad])).unwrap_err().contains("--cube-size"), "{bad}");
    }
    assert!(parse_args(&with(&["--cube", "--cube-size"])).unwrap_err().contains("--cube-size"));
    assert!(USAGE.contains("--cube"));
}

#[test]
fn list_themes_and_theme_validation() {
    let c = parse_args(&args(&["--list-themes"])).unwrap();
    assert!(c.list_themes);
    assert_eq!(validate_theme("neutral-muse").unwrap().id, "neutral-muse");
    let e = validate_theme("khong-co").unwrap_err();
    assert!(e.contains("khong-co") && e.contains("neutral-muse") && e.contains("studio-pro"), "{e}");
    assert!(USAGE.contains("--format") && USAGE.contains("mã thoát"));
}

#[test]
fn no_adapt_turns_the_adaptive_step_off() {
    let base = args(&["x.nef", "--theme", "neutral-muse", "--out", "out"]);
    assert!(parse_args(&base).unwrap().use_adapt);
    let mut off = base.clone();
    off.push("--no-adapt".into());
    assert!(!parse_args(&off).unwrap().use_adapt);
    assert!(USAGE.contains("--no-adapt"));
}
