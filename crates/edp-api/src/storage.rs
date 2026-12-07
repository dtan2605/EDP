//! Bố cục thư mục dữ liệu (data-model.md mục 3), kiểm đầu tệp RAW và làm sạch tên tệp hiển thị (GĐ1d5b).
//! Mọi đường dẫn dựng từ `user_id` và `image_id` do hệ thống sinh, không từ dữ liệu của người dùng (không path traversal).
use crate::config::Config;
use std::path::PathBuf;

pub fn tmp_dir(c: &Config) -> PathBuf {
    c.data_dir.join("tmp")
}

pub fn image_dir(c: &Config, user_id: &str, image_id: &str) -> PathBuf {
    c.data_dir.join("users").join(user_id).join("images").join(image_id)
}

pub fn original_path(c: &Config, user_id: &str, image_id: &str, stored_name: &str) -> PathBuf {
    image_dir(c, user_id, image_id).join("original").join(stored_name)
}

pub fn proxy_path(c: &Config, user_id: &str, image_id: &str) -> PathBuf {
    image_dir(c, user_id, image_id).join("proxy.f16")
}

pub fn thumb_path(c: &Config, user_id: &str, image_id: &str) -> PathBuf {
    image_dir(c, user_id, image_id).join("thumb.webp")
}

/// Bộ nhớ đệm ảnh xem trước (GĐ1d6b): `images/<image>/cache/`; xóa cùng thư mục ảnh, không tính hạn mức.
pub fn cache_dir(c: &Config, user_id: &str, image_id: &str) -> PathBuf {
    image_dir(c, user_id, image_id).join("cache")
}

/// Thư mục của một gói xuất (GĐ1d5d): `users/<user>/exports/<export_id>/`; tệp từng ảnh ở `items/<image_id>/`, ZIP ở `package.zip`.
pub fn export_dir(c: &Config, user_id: &str, export_id: &str) -> PathBuf {
    c.data_dir.join("users").join(user_id).join("exports").join(export_id)
}

pub fn export_item_dir(c: &Config, user_id: &str, export_id: &str, image_id: &str) -> PathBuf {
    export_dir(c, user_id, export_id).join("items").join(image_id)
}

pub fn export_zip_path(c: &Config, user_id: &str, export_id: &str) -> PathBuf {
    export_dir(c, user_id, export_id).join("package.zip")
}

/// Tên gốc cho tệp xuất: bỏ đuôi RAW cuối cùng, thay ký tự cấm của Windows và ZIP (`<>:"/\|?*`) bằng `_`, bỏ khoảng trắng và dấu chấm ở hai đầu;
/// rỗng thì `image`; cắt còn 120 ký tự.
pub fn export_stem(filename: &str) -> String {
    let base = match filename.rsplit_once('.') {
        Some((s, ext)) if !s.is_empty() && ext.len() <= 5 && ext.chars().all(|c| c.is_ascii_alphanumeric()) => s,
        _ => filename,
    };
    let clean: String = base.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    let clean: String = clean.trim_matches(|c: char| c == ' ' || c == '.').chars().take(120).collect();
    if clean.is_empty() {
        "image".to_string()
    } else {
        clean
    }
}

/// Làm các tên gốc không trùng nhau (không phân biệt hoa thường, vì Windows): lần trùng thứ n thêm `_n` (n từ 2). Giữ thứ tự.
pub fn unique_stems(stems: &[String]) -> Vec<String> {
    let mut seen: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    let mut out = Vec::with_capacity(stems.len());
    for s in stems {
        let key = s.to_lowercase();
        let n = seen.entry(key).or_insert(0);
        *n += 1;
        out.push(if *n == 1 { s.clone() } else { format!("{s}_{n}") });
    }
    out
}

/// Xóa sạch rồi tạo lại `tmp/` (mọi tệp trong đó là dang dở sau khi khởi động).
pub fn reset_tmp(c: &Config) -> std::io::Result<()> {
    let t = tmp_dir(c);
    match std::fs::remove_dir_all(&t) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    std::fs::create_dir_all(&t)
}

/// 128 bit ngẫu nhiên của hệ điều hành, dạng hex.
pub fn random_hex() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("không lấy được số ngẫu nhiên của hệ điều hành");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Số byte đầu tệp cần để nhận ra họ định dạng.
pub const HEAD_BYTES: usize = 12;

/// Lọc nhanh đầu tệp (không tin phần mở rộng): họ TIFF (CR2, NEF, ARW, DNG) hoặc CR3 (ISO BMFF, `ftypcrx ` ở byte 4 đến 12).
/// Trả đuôi dùng cho tên lưu (`raw` hoặc `cr3`); `None` nếu không nhận ra. Giải mã thật ở job ingest mới là phép thử cuối.
pub fn raw_family(head: &[u8]) -> Option<&'static str> {
    if head.len() < HEAD_BYTES {
        return None;
    }
    if head.starts_with(b"II*\0") || head.starts_with(b"MM\0*") {
        return Some("raw");
    }
    if &head[4..12] == b"ftypcrx " {
        return Some("cr3");
    }
    None
}

/// Nhận diện nội dung đầu vào trước khi chọn đường LibRaw hoặc raster.
pub fn input_family(head: &[u8]) -> Option<&'static str> {
    if head.starts_with(b"\x89PNG\r\n\x1a\n") { return Some("png"); }
    if head.len() >= 3 && head[..3] == [0xff, 0xd8, 0xff] { return Some("jpg"); }
    raw_family(head)
}

/// Tên hiển thị: bỏ thành phần đường dẫn và ký tự điều khiển, cắt còn tối đa 255 ký tự; rỗng thì `image`.
pub fn sanitize_filename(raw: &str) -> String {
    let last = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let clean: String = last.chars().filter(|c| !c.is_control()).collect();
    let clean = clean.trim();
    let cut: String = clean.chars().take(255).collect();
    if cut.is_empty() {
        "image".to_string()
    } else {
        cut
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_family_detects_raster_before_raw() {
        assert_eq!(input_family(b"\x89PNG\r\n\x1a\n"), Some("png"));
        assert_eq!(input_family(&[0xff, 0xd8, 0xff]), Some("jpg"));
    }

    #[test]
    fn family_detects_tiff_and_cr3_and_rejects_others() {
        assert_eq!(raw_family(b"II*\0\x08\0\0\0abcd"), Some("raw"));
        assert_eq!(raw_family(b"MM\0*\0\0\0\x08abcd"), Some("raw"));
        assert_eq!(raw_family(b"\0\0\0\x18ftypcrx \0\0"), Some("cr3"));
        assert_eq!(raw_family(b"\xff\xd8\xff\xe0\0\x10JFIF\0\x01\x01"), None);
        assert_eq!(raw_family(b"hello world, this is text"), None);
        assert_eq!(raw_family(b"II*\0"), None, "ngắn hơn 12 byte");
    }

    #[test]
    fn filename_is_sanitized() {
        assert_eq!(sanitize_filename("C:\\Users\\a\\x.NEF"), "x.NEF");
        assert_eq!(sanitize_filename("../../etc/passwd"), "passwd");
        assert_eq!(sanitize_filename("  a\u{0}b\n.cr2 "), "ab.cr2");
        assert_eq!(sanitize_filename(""), "image");
        assert_eq!(sanitize_filename("///"), "image");
        assert_eq!(sanitize_filename(&"x".repeat(400)).chars().count(), 255);
        assert_eq!(sanitize_filename("明制 汉服.arw"), "明制 汉服.arw");
    }

    #[test]
    fn export_stems_are_clean_and_unique() {
        assert_eq!(export_stem("IMG_0001.NEF"), "IMG_0001");
        assert_eq!(export_stem("a:b*c?.cr2"), "a_b_c_");
        assert_eq!(export_stem("明制 汉服.arw"), "明制 汉服");
        assert_eq!(export_stem("noext"), "noext");
        assert_eq!(export_stem("..."), "image");
        assert_eq!(export_stem(&format!("{}.nef", "x".repeat(300))).chars().count(), 120);
        let u = unique_stems(&["a".into(), "A".into(), "b".into(), "a".into()]);
        assert_eq!(u, vec!["a", "A_2", "b", "a_3"]);
    }

    #[test]
    fn export_paths_stay_inside_the_data_dir() {
        let c = Config::from_lookup(|k| (k == "EDP_DATA_DIR").then(|| "d".to_string())).unwrap();
        let p = export_item_dir(&c, "u1", "e1", "i1");
        assert!(p.starts_with("d") && p.ends_with("i1"));
        assert!(export_zip_path(&c, "u1", "e1").ends_with("package.zip"));
    }

    #[test]
    fn random_names_differ_and_paths_stay_inside_the_data_dir() {
        assert_ne!(random_hex(), random_hex());
        assert_eq!(random_hex().len(), 32);
        let c = Config::from_lookup(|k| (k == "EDP_DATA_DIR").then(|| "d".to_string())).unwrap();
        let p = original_path(&c, "u1", "i1", "abc.raw");
        assert!(p.starts_with("d") && p.ends_with("abc.raw"));
    }
}
