//! Test `edp-auto render` với hiệu ứng không gian (GĐ1d10b Task 4): cần GPU NVIDIA qua Vulkan, mẫu RAW (`EDP_RAW_SAMPLES`, `DSC_0995.NEF`),
//! `edp-raw-cli` (`EDP_RAW_CLI` hoặc cạnh tệp chạy) và PATH của MSYS2 (`. E:\tools\edp-env.ps1`). Thiếu thì test HỎNG (không bỏ qua im lặng).
use edp_auto::render::{parse_render_args, run_render};
use std::path::PathBuf;

fn models() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models")
}

/// Render `recipe_json` ra PNG 16-bit cạnh dài 600; trả (bytes ảnh, report.json).
fn render(name: &str, recipe_json: &str) -> (Vec<u8>, serde_json::Value) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("edp_auto_render_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let recipe = dir.join("recipe.json");
    std::fs::write(&recipe, recipe_json).unwrap();
    let raw = PathBuf::from(std::env::var_os("EDP_RAW_SAMPLES").expect("đặt EDP_RAW_SAMPLES tới thư mục mẫu RAW")).join("DSC_0995.NEF");
    assert!(raw.is_file(), "thiếu mẫu {}", raw.display());
    let out = dir.join("out");
    let args: Vec<String> = [raw.to_string_lossy().into_owned(), "--recipe".into(), recipe.to_string_lossy().into_owned(), "--out".into(), out.to_string_lossy().into_owned(), "--format".into(), "png16".into(), "--max-long-edge".into(), "600".into(), "--models".into(), models().to_string_lossy().into_owned()].to_vec();
    let cli = parse_render_args(&args).expect("tham số render");
    assert_eq!(run_render(&cli), 0, "render phải thoát 0");
    let img = std::fs::read(out.join("out.png")).unwrap();
    let report: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    (img, report)
}

#[test]
fn a_glow_effect_changes_the_exported_file_and_is_reported() {
    let plain = render("plain", r#"{"version":1,"base":{"exposure":0.5}}"#);
    let glow = render("glow", r#"{"version":1,"base":{"exposure":0.5},"effects":[{"id":"g1","type":"glow","intensity":80,"shape":{"threshold":0}}]}"#);
    assert_eq!(glow.1["status"], "ok", "{}", glow.1);
    assert_eq!(glow.1["effects"], serde_json::json!(["g1"]));
    assert_ne!(plain.0, glow.0, "hiệu ứng glow phải đổi tệp xuất");
}

/// GĐ1d22: cắt và xoay 90° + nghiêng 3° đặt kích thước tệp xuất đúng như `output_size` của khung đã vừa; report có `geometry`, Recipe không có thì không.
#[test]
fn a_crop_and_rotation_set_the_exported_size_and_the_report() {
    let plain = render("geo_plain", r#"{"version":1,"base":{"exposure":0.5}}"#);
    let geo_json = r#"{"version":1,"base":{"exposure":0.5},"geometry":{"rotate90":1,"angle":3,"crop":{"cx":0.5,"cy":0.5,"w":0.5,"h":0.6}}}"#;
    let geo = render("geo", geo_json);
    assert_eq!(geo.1["status"], "ok", "{}", geo.1);
    let (w0, h0) = (plain.1["width"].as_u64().unwrap() as u32, plain.1["height"].as_u64().unwrap() as u32);
    let g = edp_core::Recipe::from_json(geo_json).unwrap().geometry.unwrap();
    let want = edp_core::geometry::output_size(&edp_core::geometry::fit_crop(&g, w0, h0), w0, h0);
    assert_eq!(geo.1["geometry"]["output_width"], want.0);
    assert_eq!(geo.1["geometry"]["output_height"], want.1);
    assert_eq!(geo.1["geometry"]["applied"], true);
    assert_eq!((geo.1["width"].as_u64(), geo.1["height"].as_u64()), (Some(want.0 as u64), Some(want.1 as u64)));
    // PNG: IHDR rộng và cao ở byte 16..24 (big-endian)
    let png = &geo.0;
    assert_eq!((u32::from_be_bytes(png[16..20].try_into().unwrap()), u32::from_be_bytes(png[20..24].try_into().unwrap())), want);
    assert!(plain.1.get("geometry").is_none(), "không có geometry thì report không có khóa này");
}
