//! Test tích hợp `Session::process` (spec GĐ2e mục 3.6 điểm 2): cần GPU NVIDIA qua Vulkan, mẫu RAW (`EDP_RAW_SAMPLES`, tệp `DSC_0995.NEF` của S-1),
//! `edp-raw-cli` (biến `EDP_RAW_CLI` hoặc `edp-raw-cli.exe` trong `target/<cấu hình>`) và `models/selfie_multiclass_256x256.onnx`.
//! Thiếu bất kỳ thứ nào thì test HỎNG (không bỏ qua im lặng). `edp-raw-cli` cần `E:\msys64\mingw64\bin` trong PATH để chạy.
use edp_auto::*;
use edp_core::Recipe;
use edp_raw::{HighlightMode, Limits};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn raw_cli() -> PathBuf {
    if let Some(p) = std::env::var_os("EDP_RAW_CLI") {
        return PathBuf::from(p);
    }
    let exe = std::env::current_exe().unwrap();
    exe.parent().unwrap().parent().unwrap().join("edp-raw-cli.exe")
}

fn sample() -> PathBuf {
    let d = std::env::var_os("EDP_RAW_SAMPLES").expect("đặt EDP_RAW_SAMPLES tới thư mục mẫu RAW");
    let p = PathBuf::from(d).join("DSC_0995.NEF");
    assert!(p.is_file(), "thiếu mẫu {}", p.display());
    p
}

fn models() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models")
}

fn fresh(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("edp_auto_session_{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn session(tmp: &Path) -> Session {
    let cli = raw_cli();
    assert!(cli.is_file(), "thiếu edp-raw-cli tại {} (đặt EDP_RAW_CLI hoặc build `cargo build -p edp-raw --bin edp-raw-cli`)", cli.display());
    Session::new(&SessionOptions { raw_cli: cli, models_dir: Some(models()), models_required: true, tmp_dir: tmp.to_path_buf() }).expect("khởi tạo phiên")
}

fn job(out: &Path, formats: &str, preview: Option<u32>, baseline: bool) -> Job {
    Job {
        theme: validate_theme("neutral-muse").unwrap(),
        out_dir: out.to_path_buf(),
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
        limits: Limits { timeout: Duration::from_secs(600), max_memory: Some(12 * 1024 * 1024 * 1024) },
    }
}

fn read_json(p: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).unwrap()
}

#[test]
fn adapt_reports_rounds_and_no_adapt_skips_it() {
    // GĐ1d17: neutral-muse (version 4) có `target`: báo cáo có `adapt.rounds` (ít nhất một lần đo); --no-adapt thì `adapt` là null
    let (out_a, out_b, tmp) = (fresh("adapt_on"), fresh("adapt_off"), fresh("adapt_tmp"));
    let mut s = session(&tmp);
    let mut off = job(&out_b, "jpeg", None, false);
    off.use_adapt = false;
    let a = s.process(&sample(), &job(&out_a, "jpeg", None, false));
    assert_eq!(a.status, Status::Ok, "{}", a.report);
    let b = s.process(&sample(), &off);
    assert_eq!(b.status, Status::Ok, "{}", b.report);
    assert!(read_json(&out_b.join("DSC_0995.neutral-muse.report.json"))["adapt"].is_null());
    assert!(!read_json(&out_a.join("DSC_0995.neutral-muse.report.json"))["adapt"]["rounds"].as_array().unwrap().is_empty());
}

#[test]
fn four_formats_preview_baseline_recipe_and_report_are_written() {
    let (out, tmp) = (fresh("four_out"), fresh("four_tmp"));
    let mut s = session(&tmp);
    let o = s.process(&sample(), &job(&out, "jpeg,png16,tiff16,webp", Some(640), true));
    assert_eq!(o.status, Status::Ok, "{}", o.report);
    assert_eq!(o.stem, "DSC_0995");
    for suffix in ["jpg", "png", "tif", "webp", "preview.jpg", "baseline.preview.jpg", "recipe.json", "report.json"] {
        let p = out.join(format!("DSC_0995.neutral-muse.{suffix}"));
        assert!(p.is_file() && std::fs::metadata(&p).unwrap().len() > 0, "thiếu hoặc rỗng {}", p.display());
    }
    let r = read_json(&out.join("DSC_0995.neutral-muse.report.json"));
    assert_eq!(r["status"], "ok");
    let (w, h) = (r["source"]["width"].as_u64().unwrap(), r["source"]["height"].as_u64().unwrap());
    let outs = r["outputs"].as_array().unwrap();
    assert_eq!(outs.len(), 4);
    for (k, want) in ["jpeg", "png16", "tiff16", "webp"].iter().enumerate() {
        assert_eq!(outs[k]["format"], *want);
        assert_eq!((outs[k]["width"].as_u64().unwrap(), outs[k]["height"].as_u64().unwrap()), (w, h), "kích thước ảnh xuất bằng ảnh giải mã");
    }
    assert!(r["analysis"]["skin_fraction"].is_number(), "có model da nên có skin_fraction");
    assert_eq!(r["preview"]["width"].as_u64().unwrap().max(r["preview"]["height"].as_u64().unwrap()), 640);
    assert!(r["baseline_preview"].is_object());
    let text = r.to_string().to_lowercase();
    assert!(!text.contains("gps") && !text.contains("serial"));
    let recipe = Recipe::from_json(&std::fs::read_to_string(out.join("DSC_0995.neutral-muse.recipe.json")).unwrap()).expect("Recipe đọc lại được");
    recipe.validate().expect("Recipe hợp lệ");
    assert_eq!(recipe.theme.as_ref().map(|t| t.id.as_str()), Some("neutral-muse"));
    let leftovers: Vec<_> = std::fs::read_dir(&tmp).unwrap().filter_map(|e| e.ok()).collect();
    assert!(leftovers.is_empty(), "tệp tạm phải bị xóa: {:?}", leftovers.iter().map(|e| e.path()).collect::<Vec<_>>());
    // chạy lại không --overwrite: bỏ qua; có --overwrite: ghi lại
    let again = s.process(&sample(), &job(&out, "jpeg,png16,tiff16,webp", Some(640), true));
    assert_eq!(again.status, Status::SkippedExists);
    let mut j = job(&out, "jpeg", None, false);
    j.overwrite = true;
    let third = s.process(&sample(), &j);
    assert_eq!(third.status, Status::Ok, "{}", third.report);
    // PNG 8-bit riêng (cùng đuôi với PNG-16 nên dùng thư mục khác)
    let out8 = fresh("png8_out");
    let p8 = s.process(&sample(), &job(&out8, "png8", None, false));
    assert_eq!(p8.status, Status::Ok, "{}", p8.report);
    assert!(out8.join("DSC_0995.neutral-muse.png").is_file());
    assert!(!out8.join("DSC_0995.neutral-muse.preview.jpg").exists(), "không bản xem trước khi tắt");
}

#[test]
fn unsupported_input_fails_cleanly_with_a_report_and_no_temp_files() {
    let (out, tmp) = (fresh("bad_out"), fresh("bad_tmp"));
    let mut s = session(&tmp);
    let bad = out.join("not_raw.nef");
    std::fs::write(&bad, b"day khong phai la tep RAW").unwrap();
    let o = s.process(&bad, &job(&out, "jpeg", Some(640), false));
    assert_eq!(o.status, Status::Failed);
    assert_eq!(o.summary.error_code, "RAW_UNSUPPORTED", "{}", o.report);
    let r = read_json(&out.join("not_raw.neutral-muse.report.json"));
    assert_eq!((r["status"].as_str(), r["error"]["code"].as_str()), (Some("failed"), Some("RAW_UNSUPPORTED")));
    assert!(!out.join("not_raw.neutral-muse.jpg").exists());
    assert_eq!(std::fs::read_dir(&tmp).unwrap().count(), 0);
}

#[test]
fn missing_required_model_is_an_environment_error_and_optional_one_is_not() {
    let tmp = fresh("model_tmp");
    let cli = raw_cli();
    let e = Session::new(&SessionOptions { raw_cli: cli.clone(), models_dir: Some(tmp.join("khong_co")), models_required: true, tmp_dir: tmp.clone() });
    assert!(matches!(e, Err(AutoError::Model(_))), "model thiếu mà bắt buộc phải là lỗi");
    let s = Session::new(&SessionOptions { raw_cli: cli.clone(), models_dir: Some(tmp.join("khong_co")), models_required: false, tmp_dir: tmp.clone() }).expect("model tùy chọn thiếu thì chạy tiếp");
    assert!(!s.has_skin_model());
    let s = Session::new(&SessionOptions { raw_cli: cli, models_dir: None, models_required: false, tmp_dir: tmp }).unwrap();
    assert!(!s.has_skin_model());
}

#[test]
fn cube_and_base_image_are_written_and_reported() {
    let (out, tmp) = (fresh("cube_out"), fresh("cube_tmp"));
    let mut s = session(&tmp);
    let mut j = job(&out, "jpeg", None, false);
    j.cube = Some(17);
    let o = s.process(&sample(), &j);
    assert_eq!(o.status, Status::Ok, "{}", o.report);
    assert_eq!(o.summary.cube, "ok");
    let cube = std::fs::read_to_string(out.join("DSC_0995.neutral-muse.cube")).unwrap();
    let lines: Vec<&str> = cube.lines().collect();
    assert_eq!(&lines[..4], ["TITLE \"EDP neutral-muse v5\"", "LUT_3D_SIZE 17", "DOMAIN_MIN 0.0 0.0 0.0", "DOMAIN_MAX 1.0 1.0 1.0"]);
    assert_eq!(lines.len(), 4 + 17 * 17 * 17);
    let base = out.join("DSC_0995.neutral-muse.base.tif");
    assert!(base.is_file() && std::fs::metadata(&base).unwrap().len() > 0);
    let r = read_json(&out.join("DSC_0995.neutral-muse.report.json"));
    let c = &r["cube"];
    assert_eq!((c["size"].as_u64(), c["file"].as_str(), c["base_file"].as_str()), (Some(17), Some("DSC_0995.neutral-muse.cube"), Some("DSC_0995.neutral-muse.base.tif")));
    let f = c["clipped_fraction"].as_f64().unwrap();
    assert!((0.0..=1.0).contains(&f));
    assert_eq!(c["in_base"][0], "base.exposure");
    assert!(c["baked"].as_array().unwrap().iter().any(|g| g == "tone" || g == "color"), "{c}");
    let skipped: Vec<&str> = c["skipped"].as_array().unwrap().iter().map(|g| g["group"].as_str().unwrap()).collect();
    assert!(skipped.contains(&"layers"), "ảnh có người nên có lớp vùng: {c}");
    // đã có đầu ra (kể cả .cube) thì bỏ qua
    assert_eq!(s.process(&sample(), &j).status, Status::SkippedExists);
    // không --cube: không có tệp .cube và mục cube rỗng
    let out2 = fresh("nocube_out");
    let o2 = s.process(&sample(), &job(&out2, "jpeg", None, false));
    assert_eq!(o2.status, Status::Ok);
    assert!(!out2.join("DSC_0995.neutral-muse.cube").exists() && !out2.join("DSC_0995.neutral-muse.base.tif").exists());
    assert!(read_json(&out2.join("DSC_0995.neutral-muse.report.json"))["cube"].is_null());
    assert_eq!(o2.summary.cube, "");
}
