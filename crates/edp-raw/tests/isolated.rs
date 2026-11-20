//! (c) tiêu chí 4 và 5, (c2) tiêu chí 2: `decode_isolated` giống từng byte với `decode_file` ở cả hai chế độ vùng cháy; timeout và
//! giới hạn bộ nhớ trả RAW_DECODE_LIMIT; lỗi của tiến trình con có cấu trúc; CLI từ chối chế độ vùng cháy sai. Số đo thời gian và bộ nhớ
//! đỉnh ghi nhận.
mod common;
use common::*;
use edp_raw::{decode_file, decode_isolated, DecodeOptions, HighlightMode, Limits, RawError};
use std::path::PathBuf;
use std::time::Duration;

fn cli() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_edp-raw-cli"))
}

fn generous() -> Limits {
    Limits { timeout: Duration::from_secs(120), max_memory: None }
}

fn clip() -> DecodeOptions {
    DecodeOptions::default().with_highlight(HighlightMode::Clip)
}

/// So metadata đi qua JSON với bản trong tiến trình: mọi trường giống hệt, riêng `saturated_fraction` (f64) cho phép lệch tối đa 1e-12
/// vì serde_json mặc định có thể lệch 1 bit khi đọc lại số thực.
fn assert_same_info(a: &edp_raw::RawInfo, b: &edp_raw::RawInfo, what: &str) {
    assert!((a.saturated_fraction - b.saturated_fraction).abs() <= 1e-12, "{what}: saturated_fraction khác: {} so với {}", a.saturated_fraction, b.saturated_fraction);
    let (mut x, mut y) = (a.clone(), b.clone());
    x.saturated_fraction = 0.0;
    y.saturated_fraction = 0.0;
    assert_eq!(x, y, "{what}: metadata khác");
}

#[test]
fn isolated_decode_is_byte_identical_to_in_process_decode() {
    for ext in EXTS {
        let path = sample(ext);
        let direct = decode_file(&path, &clip()).unwrap();
        let out = scratch(&format!("iso_{ext}"));
        let iso = decode_isolated(&cli(), &path, &out, &clip(), &generous()).unwrap_or_else(|e| panic!(".{ext}: {e}"));
        let got = std::fs::read(&iso.f32_path).unwrap();
        assert!(got == bytemuck::cast_slice::<f32, u8>(&direct.image.data), ".{ext}: tệp .f32 khác decode_file");
        assert_same_info(&iso.info, &direct.info, ext);
        println!(
            ".{ext}: tiến trình con {:.3} s, bộ nhớ cam kết đỉnh {:.0} MiB",
            iso.elapsed.as_secs_f64(),
            iso.peak_memory_bytes as f64 / 1048576.0
        );
        assert!(iso.peak_memory_bytes > 0, "Job Object phải báo bộ nhớ đỉnh");
    }
}

#[test]
fn isolated_rebuild_is_byte_identical_to_in_process_rebuild() {
    let rebuild9 = DecodeOptions::default().with_highlight(HighlightMode::rebuild(9).unwrap());
    for (name, path) in [("nef", sample("nef")), ("r6", highlight_sample())] {
        let direct = decode_file(&path, &rebuild9).unwrap();
        let out = scratch(&format!("iso_rebuild_{name}"));
        let iso = decode_isolated(&cli(), &path, &out, &rebuild9, &generous()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(std::fs::read(&iso.f32_path).unwrap() == bytemuck::cast_slice::<f32, u8>(&direct.image.data), "{name}: tệp .f32 khác decode_file");
        assert_same_info(&iso.info, &direct.info, name);
        assert_eq!(iso.info.highlight_mode, "rebuild9");
        println!("{name} rebuild9: tiến trình con {:.3} s, bộ nhớ cam kết đỉnh {:.0} MiB", iso.elapsed.as_secs_f64(), iso.peak_memory_bytes as f64 / 1048576.0);
    }
}

#[test]
fn cli_rejects_an_invalid_highlight_mode() {
    let dir = scratch("cli_bad_mode");
    for mode in ["rebuild2", "unclip", ""] {
        let st = std::process::Command::new(cli())
            .args(["decode", "x.nef", "--out"])
            .arg(&dir)
            .args(["--highlight", mode])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap();
        assert_eq!(st.code(), Some(64), "chế độ {mode:?} phải bị từ chối với mã 64");
    }
}

#[test]
fn tiny_timeout_returns_decode_limit() {
    let out = scratch("iso_timeout");
    let e = decode_isolated(&cli(), &sample("nef"), &out, &clip(), &Limits { timeout: Duration::from_millis(1), max_memory: None }).err().expect("phải lỗi");
    assert_eq!(e.code(), Some("RAW_DECODE_LIMIT"), "{e}");
}

#[test]
fn tiny_memory_limit_returns_decode_limit() {
    let out = scratch("iso_memory");
    let e = decode_isolated(&cli(), &sample("nef"), &out, &clip(), &Limits { timeout: Duration::from_secs(60), max_memory: Some(48 * 1024 * 1024) })
        .err()
        .expect("phải lỗi");
    assert_eq!(e.code(), Some("RAW_DECODE_LIMIT"), "{e}");
}

#[test]
fn isolated_unreadable_file_returns_structured_error() {
    let dir = scratch("iso_bad");
    let bad = dir.join("not_raw.cr2");
    std::fs::write(&bad, "văn bản, không phải RAW\n".repeat(100)).unwrap();
    let e = decode_isolated(&cli(), &bad, &dir.join("out"), &clip(), &generous()).err().expect("phải lỗi");
    assert!(matches!(e, RawError::Unsupported { .. }), "{e}");
    let missing = decode_isolated(&cli(), std::path::Path::new("không_có.nef"), &dir.join("out2"), &clip(), &generous()).err().expect("phải lỗi");
    assert!(matches!(missing, RawError::Io(_)), "{missing}");
}
