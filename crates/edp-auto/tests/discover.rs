//! Test quét đầu vào (spec GĐ2e mục 3.4).
use edp_auto::*;
use std::path::PathBuf;

fn fresh(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("edp_auto_discover_{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn directory_scan_is_flat_filtered_by_extension_and_sorted() {
    let d = fresh("scan");
    for n in ["b.ARW", "a.nef", "C.cr2", "d.cr3", "e.jpg", "f.txt", "g.dng"] {
        std::fs::write(d.join(n), b"x").unwrap();
    }
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("sub").join("h.nef"), b"x").unwrap();
    let got = discover_inputs(&[d.clone()]).unwrap();
    let names: Vec<String> = got.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["a.nef", "b.ARW", "C.cr2", "d.cr3"], "không đệ quy, không .jpg .txt .dng, sắp theo tên không phân biệt hoa thường");
}

#[test]
fn explicit_files_are_kept_and_errors_are_reported() {
    let d = fresh("files");
    std::fs::write(d.join("z.jpg"), b"x").unwrap();
    std::fs::write(d.join("a.nef"), b"x").unwrap();
    let got = discover_inputs(&[d.join("z.jpg"), d.clone()]).unwrap();
    assert_eq!(got.len(), 2, "tệp chỉ định tường minh được giữ dù đuôi lạ; thư mục thêm a.nef");
    assert!(discover_inputs(&[d.join("khong_co.nef")]).unwrap_err().contains("không tìm thấy"));
    let empty = fresh("empty");
    assert!(discover_inputs(&[empty]).unwrap_err().contains("không có ảnh RAW"));
    assert!(is_raw_ext_list_ok());
}

fn is_raw_ext_list_ok() -> bool {
    RAW_EXTS == ["nef", "arw", "cr2", "cr3"]
}
