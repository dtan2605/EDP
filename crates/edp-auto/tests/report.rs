//! Test báo cáo và `summary.csv` (spec GĐ2e mục 3.3, 3.6 điểm 1): khóa bắt buộc, không số seri, không GPS.
use edp_analyze::{analyze, NormalizeParams};
use edp_auto::report::{csv_field, SUMMARY_HEADER};
use edp_auto::*;
use edp_core::ImageBuf;
use edp_raw::RawInfo;

fn raw_info(with_gps: bool) -> RawInfo {
    let gps = if with_gps { r#"{"latitude":[10.0,20.0,30.0],"latitude_ref":"N","longitude":[106.0,40.0,10.0],"longitude_ref":"E","altitude":5.0}"# } else { "null" };
    let j = format!(
        r#"{{"make":"Sony","model":"ILCE-7RM3","iso":100.0,"shutter_s":0.004,"aperture":2.8,"focal_length_mm":85.0,"capture_time_unix":1667376834,"gps":{gps},"width":5320,"height":7968,
        "orientation_flip":5,"wb_camera_mul":[3072.0,1024.0,1360.0,1024.0],"black_level":0,"white_level_data_max":15871,"white_level_max":15871,
        "cam_xyz":[[0.664,-0.1847,-0.0503],[-0.5238,1.301,0.2474],[-0.0993,0.1673,0.6527],[0.0,0.0,0.0]],"decoder":"unpacked_load_raw()","libraw_version":"0.22.3-Release",
        "saturated_fraction":0.0028,"decode_params":"wb=camera","highlight_mode":"rebuild7","highlight_gain":1.0}}"#
    );
    serde_json::from_str(&j).expect("RawInfo hợp lệ")
}

fn analysis() -> edp_analyze::Analysis {
    let mut data = Vec::new();
    for y in 0..48u32 {
        for x in 0..64u32 {
            let t = (x + y) as f32 / 112.0;
            data.extend_from_slice(&[0.02 + 0.5 * t, 0.015 + 0.3 * t * t, 0.01 + 0.2 * (1.0 - t)]);
        }
    }
    let mut a = analyze(&ImageBuf::new(64, 48, data).unwrap(), &NormalizeParams::default()).unwrap();
    a.skin_fraction = Some(0.1234);
    a
}

fn outputs() -> Vec<OutputInfo> {
    vec![OutputInfo { format: "jpeg".into(), color_space: "srgb".into(), width: 5320, height: 7968, bytes: 123456, file: "a.neutral-muse.jpg".into() }]
}

#[test]
fn ok_report_has_every_key_and_no_gps_or_serial() {
    let info = raw_info(true);
    let a = analysis();
    let t = Timings { decode: 1.5, analyze: 2.0, render: 3.0, export: 4.0, preview: 0.5, total: 11.0 };
    let prev = PreviewInfo { file: "a.neutral-muse.preview.jpg".into(), width: 853, height: 1280, bytes: 99 };
    let notes = vec!["ghi chú".to_string()];
    let r = build_report(&ReportInput {
        status: Status::Ok,
        theme_id: "neutral-muse",
        theme_version: 1,
        source: Some(&info),
        peak_memory_bytes: Some(1_000_000),
        analysis: Some(&a),
        rules: &[],
        notes: &notes,
        clamped: &[],
        outputs: &outputs(),
        preview: Some(&prev),
        baseline_preview: None,
        timings: &t,
        subject: None,
        layer_ids: &[],
        cube: None,
        error: None,
    });
    for k in ["status", "theme", "source", "decode", "analysis", "rules", "notes", "clamped", "outputs", "preview", "baseline_preview", "timings_seconds", "error"] {
        assert!(r.get(k).is_some(), "thiếu khóa {k}");
    }
    assert_eq!(r["status"], "ok");
    assert_eq!((r["theme"]["id"].as_str(), r["theme"]["version"].as_u64()), (Some("neutral-muse"), Some(1)));
    assert_eq!((r["source"]["make"].as_str(), r["source"]["width"].as_u64(), r["source"]["height"].as_u64()), (Some("Sony"), Some(5320), Some(7968)));
    assert_eq!(r["decode"]["highlight_mode"], "rebuild7");
    assert_eq!(r["decode"]["peak_memory_bytes"].as_u64(), Some(1_000_000));
    assert_eq!(r["analysis"]["skin_fraction"].as_f64(), Some(0.1234));
    assert!(r["analysis"]["wb"]["reason"].is_string() && r["analysis"]["exposure_ev"].is_number());
    assert_eq!(r["outputs"][0]["bytes"].as_u64(), Some(123456));
    assert_eq!(r["preview"]["height"].as_u64(), Some(1280));
    assert!(r["baseline_preview"].is_null() && r["error"].is_null());
    assert_eq!(r["timings_seconds"]["total"].as_f64(), Some(11.0));
    let text = serde_json::to_string(&r).unwrap().to_lowercase();
    for bad in ["gps", "latitude", "longitude", "serial", "altitude"] {
        assert!(!text.contains(bad), "báo cáo không được chứa {bad}");
    }
}

#[test]
fn failed_report_carries_the_error_and_tolerates_missing_parts() {
    let t = Timings::default();
    let r = build_report(&ReportInput {
        status: Status::Failed,
        theme_id: "elegant",
        theme_version: 2,
        source: None,
        peak_memory_bytes: None,
        analysis: None,
        rules: &[],
        notes: &[],
        clamped: &[],
        outputs: &[],
        preview: None,
        baseline_preview: None,
        timings: &t,
        subject: None,
        layer_ids: &[],
        cube: None,
        error: Some(("RAW_UNSUPPORTED", "không đọc được")),
    });
    assert_eq!(r["status"], "failed");
    assert_eq!((r["error"]["code"].as_str(), r["error"]["detail"].as_str()), (Some("RAW_UNSUPPORTED"), Some("không đọc được")));
    assert!(r["source"].is_null() && r["decode"].is_null() && r["analysis"].is_null());
    assert_eq!(r["outputs"].as_array().unwrap().len(), 0);
}

#[test]
fn summary_csv_has_header_rows_and_quoting() {
    assert_eq!(csv_field("plain"), "plain");
    assert_eq!(csv_field("a,b \"c\""), "\"a,b \"\"c\"\"\"");
    let rows = vec![
        SummaryRow { stem: "x01".into(), status: Status::Ok, error_code: String::new(), formats: "jpeg;webp".into(), width: 5320, height: 7968, skin_fraction: Some(0.0378), exposure_ev: Some(1.259), wb_applied: Some(true), total_seconds: 61.234, layers: "auto-skin;auto-background".into(), cube: "ok".into() },
        SummaryRow { stem: "a,b".into(), status: Status::Failed, error_code: "RAW_UNSUPPORTED".into(), formats: "jpeg".into(), width: 0, height: 0, skin_fraction: None, exposure_ev: None, wb_applied: None, total_seconds: 0.2, layers: String::new(), cube: String::new() },
        SummaryRow { stem: "s".into(), status: Status::SkippedExists, error_code: String::new(), formats: "jpeg".into(), width: 0, height: 0, skin_fraction: None, exposure_ev: None, wb_applied: None, total_seconds: 0.0, layers: String::new(), cube: String::new() },
    ];
    let csv = summary_csv(&rows);
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines[0], SUMMARY_HEADER);
    assert_eq!(lines[1], "x01,ok,,jpeg;webp,5320,7968,0.037800,1.2590,true,61.2,auto-skin;auto-background,ok");
    assert_eq!(lines[2], "\"a,b\",failed,RAW_UNSUPPORTED,jpeg,0,0,,,,0.2,,");
    assert_eq!(lines[3], "s,skipped_exists,,jpeg,0,0,,,,0.0,,");
    assert!(csv.ends_with('\n') && !csv.contains('\r'));
    assert_eq!(Status::Ok.as_str(), "ok");
}
