//! Tiện ích chung cho test `edp-raw`: tìm tệp mẫu theo phần mở rộng, đọc băm tham chiếu.
//! Thiếu mẫu hoặc thiếu băm thì test HỎNG (không bỏ qua im lặng).
#![allow(dead_code)]
use serde::Deserialize;
use std::path::PathBuf;

pub const EXTS: [&str; 4] = ["nef", "arw", "cr2", "cr3"];

/// Thư mục mẫu: biến `EDP_RAW_SAMPLES` hoặc `<gốc dự án>/spikes/samples`.
pub fn samples_dir() -> PathBuf {
    match std::env::var_os("EDP_RAW_SAMPLES") {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/samples"),
    }
}

fn only_one_in(dir: &std::path::Path, ext: Option<&str>) -> PathBuf {
    let rd = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("không đọc được thư mục mẫu {}: {e} (đặt EDP_RAW_SAMPLES)", dir.display()));
    // Nếu thư mục có `manifest.csv` thì chỉ các tệp được liệt kê trong đó là mẫu của test; ảnh bổ sung chưa ghi vào manifest (ví dụ bộ ảnh duyệt của GĐ2d) bị bỏ qua.
    let manifest = std::fs::read_to_string(dir.join("manifest.csv")).ok();
    let listed = |p: &PathBuf| match (&manifest, p.file_name()) {
        (Some(m), Some(n)) => m.contains(&*n.to_string_lossy()),
        _ => true,
    };
    let found: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && listed(p) && ext.map(|x| p.extension().map(|e| e.to_string_lossy().eq_ignore_ascii_case(x)).unwrap_or(false)).unwrap_or(true))
        .collect();
    assert_eq!(found.len(), 1, "cần đúng một tệp{} trong {}, thấy {}", ext.map(|x| format!(" .{x}")).unwrap_or_default(), dir.display(), found.len());
    found.into_iter().next().unwrap()
}

/// Đúng một tệp có phần mở rộng `ext` (không phân biệt hoa thường) trong thư mục mẫu.
pub fn sample(ext: &str) -> PathBuf {
    only_one_in(&samples_dir(), Some(ext))
}

/// Mẫu vùng cháy (Canon EOS R6): đúng một tệp trong thư mục con `highlights` của thư mục mẫu.
pub fn highlight_sample() -> PathBuf {
    only_one_in(&samples_dir().join("highlights"), None)
}

#[derive(Deserialize)]
pub struct RefFile {
    pub ext: String,
    pub width: u32,
    pub height: u32,
    pub sha256: String,
}

#[derive(Deserialize)]
pub struct RefDoc {
    pub rawpy: String,
    pub libraw: String,
    pub files: Vec<RefFile>,
}

pub fn reference() -> RefDoc {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/reference_hashes.json");
    serde_json::from_slice(&std::fs::read(&p).unwrap_or_else(|e| panic!("thiếu {}: {e}", p.display()))).expect("reference_hashes.json hợp lệ")
}

pub fn reference_for(ext: &str) -> RefFile {
    reference().files.into_iter().find(|f| f.ext == ext).unwrap_or_else(|| panic!("không có băm tham chiếu cho .{ext}"))
}

#[derive(Deserialize)]
pub struct HlMode {
    pub sha256: String,
    pub gain: f32,
}

#[derive(Deserialize)]
pub struct HlFile {
    pub key: String,
    pub width: u32,
    pub height: u32,
    pub modes: std::collections::BTreeMap<String, HlMode>,
}

#[derive(Deserialize)]
pub struct HlDoc {
    pub rawpy: String,
    pub libraw: String,
    pub files: Vec<HlFile>,
}

/// Băm tham chiếu rebuild do rawpy sinh (`tools/raw-bridge/make_reference_highlight_hashes.py`); khóa nef, arw, cr2, cr3, r6.
pub fn highlight_reference() -> HlDoc {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/reference_highlight_hashes.json");
    serde_json::from_slice(&std::fs::read(&p).unwrap_or_else(|e| panic!("thiếu {}: {e}", p.display()))).expect("reference_highlight_hashes.json hợp lệ")
}

/// Thư mục tạm trong `target/` (không ghi ra ngoài target).
pub fn scratch(name: &str) -> PathBuf {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/edp-raw-tests").join(name);
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}
