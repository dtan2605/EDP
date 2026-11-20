//! (c) tiêu chí 4: lỗi có cấu trúc, không panic. Tệp lỗi tạo trong `target/` từ tệp mẫu (cắt cụt) hoặc văn bản.
mod common;
use common::*;
use edp_raw::{decode_file, DecodeOptions, RawError};

#[test]
fn truncated_raw_is_unsupported_with_make_model_when_readable() {
    let dir = scratch("errors");
    let src = std::fs::read(sample("cr2")).unwrap();
    let cut = dir.join("cut.cr2");
    std::fs::write(&cut, &src[..src.len() / 20]).unwrap();
    match decode_file(&cut, &DecodeOptions::default()) {
        Err(RawError::Unsupported { make, model, detail }) => {
            println!("tệp cắt cụt: make={make:?} model={model:?} detail={detail}");
        }
        other => panic!("cần RAW_UNSUPPORTED, được {:?}", other.map(|d| d.info.model)),
    }
}

#[test]
fn text_file_and_empty_file_are_unsupported() {
    let dir = scratch("errors2");
    let txt = dir.join("not_raw.nef");
    std::fs::write(&txt, "đây không phải tệp RAW, chỉ là văn bản.\n".repeat(200)).unwrap();
    let empty = dir.join("empty.arw");
    std::fs::write(&empty, b"").unwrap();
    for p in [&txt, &empty] {
        let e = decode_file(p, &DecodeOptions::default()).err().unwrap_or_else(|| panic!("{} phải lỗi", p.display()));
        assert_eq!(e.code(), Some("RAW_UNSUPPORTED"), "{}: {e}", p.display());
    }
}

#[test]
fn missing_file_is_an_io_error_not_an_api_code() {
    let e = decode_file(std::path::Path::new("không_có_tệp_này.nef"), &DecodeOptions::default()).err().expect("phải lỗi");
    assert!(matches!(e, RawError::Io(_)), "{e}");
    assert_eq!(e.code(), None);
}
