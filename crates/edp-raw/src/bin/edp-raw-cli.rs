//! `edp-raw-cli decode <tệp RAW> --out <thư mục> [--highlight clip|rebuild3|…|rebuild9]`: giải mã một tệp, ghi `<tên>.f32` và
//! `<tên>.json`. Không có `--highlight` thì dùng `DecodeOptions::default()`.
//! Lỗi: thoát mã 2 và in một dòng JSON (`ErrorReport`) ra stderr. Dùng như tiến trình con có giới hạn (`decode_isolated`).
use edp_raw::{decode_file, write_decoded, DecodeOptions, HighlightMode, RawError};
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(e: &RawError) -> ExitCode {
    eprintln!("{}", serde_json::to_string(&e.to_report()).unwrap_or_else(|_| "{}".into()));
    ExitCode::from(2)
}

fn usage() -> ExitCode {
    eprintln!("dùng: edp-raw-cli decode <tệp RAW> --out <thư mục> [--highlight clip|rebuild3|...|rebuild9]");
    ExitCode::from(64)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (raw, out, highlight) = match args.as_slice() {
        [cmd, raw, flag, out] if cmd == "decode" && flag == "--out" => (PathBuf::from(raw), PathBuf::from(out), None),
        [cmd, raw, flag, out, hflag, mode] if cmd == "decode" && flag == "--out" && hflag == "--highlight" => match mode.parse::<HighlightMode>() {
            Ok(m) => (PathBuf::from(raw), PathBuf::from(out), Some(m)),
            Err(e) => {
                eprintln!("{e}");
                return usage();
            }
        },
        _ => return usage(),
    };
    let options = match highlight {
        Some(m) => DecodeOptions::default().with_highlight(m),
        None => DecodeOptions::default(),
    };
    let stem = raw.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
    match decode_file(&raw, &options) {
        Ok(d) => match write_decoded(&out, &stem, &d) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => fail(&RawError::Io(e)),
        },
        Err(e) => fail(&e),
    }
}
