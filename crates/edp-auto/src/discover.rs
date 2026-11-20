//! Quét đầu vào (spec GĐ2e mục 3.4): tệp được lấy nguyên; thư mục quét KHÔNG đệ quy, lấy tệp RAW theo đuôi, sắp theo tên.
use std::path::PathBuf;

/// Đuôi RAW của các hãng ưu tiên (DEC-007); không `.dng` vì chưa kiểm.
pub const RAW_EXTS: [&str; 4] = ["nef", "arw", "cr2", "cr3"];

pub fn is_raw(p: &std::path::Path) -> bool {
    p.extension().map(|e| RAW_EXTS.iter().any(|x| e.to_string_lossy().eq_ignore_ascii_case(x))).unwrap_or(false)
}

pub fn discover_inputs(paths: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for p in paths {
        if p.is_dir() {
            let rd = std::fs::read_dir(p).map_err(|e| format!("không đọc được thư mục {}: {e}", p.display()))?;
            let mut files: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|f| f.is_file() && is_raw(f)).collect();
            files.sort_by_key(|f| f.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default());
            out.extend(files);
        } else if p.is_file() {
            out.push(p.clone());
        } else {
            return Err(format!("không tìm thấy {}", p.display()));
        }
    }
    if out.is_empty() {
        return Err("không có ảnh RAW nào trong đầu vào (đuôi .nef, .arw, .cr2, .cr3)".to_string());
    }
    Ok(out)
}
