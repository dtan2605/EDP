//! Băm mật khẩu (argon2id, tham số mặc định của thư viện), mã phiên, chính sách mật khẩu và hằng số giới hạn đăng nhập.
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::Argon2;
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

/// FR-002 (Đề xuất trong SRS): 5 lần sai liên tiếp trong 15 phút thì khóa 15 phút.
pub const MAX_FAILED: i64 = 5;
pub const FAIL_WINDOW_SECONDS: i64 = 15 * 60;
pub const LOCK_SECONDS: i64 = 15 * 60;
/// Chỉ ghi lại `last_seen_at` khi đã quá khoảng này kể từ lần ghi trước.
pub const TOUCH_SECONDS: i64 = 60;
/// Đề xuất của trợ lý (spec mục 4.8).
pub const MIN_PASSWORD_CHARS: usize = 10;
pub const MAX_PASSWORD_CHARS: usize = 128;
pub const SESSION_COOKIE: &str = "edp_session";

pub fn hash_password(password: &str) -> Result<String, String> {
    let h: PasswordHash = Argon2::default().hash_password(password.as_bytes()).map_err(|e| e.to_string())?;
    Ok(h.to_string())
}

pub fn verify_password(password: &str, phc: &str) -> bool {
    Argon2::default().verify_password(password.as_bytes(), phc).is_ok()
}

/// Băm giả để mọi lần đăng nhập thất bại tốn thời gian như nhau, kể cả khi không có tài khoản.
pub fn verify_dummy(password: &str) {
    static DUMMY: OnceLock<String> = OnceLock::new();
    let phc = DUMMY.get_or_init(|| hash_password("mat-khau-gia-khong-ai-biet").expect("băm giả"));
    let _ = verify_password(password, phc);
}

pub fn password_ok(password: &str) -> bool {
    let n = password.chars().count();
    (MIN_PASSWORD_CHARS..=MAX_PASSWORD_CHARS).contains(&n)
}

/// Mã phiên: 256 bit ngẫu nhiên của hệ điều hành, dạng hex.
pub fn new_session_token() -> String {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).expect("không lấy được số ngẫu nhiên của hệ điều hành");
    hex(&b)
}

/// Chỉ bản băm này nằm trong cơ sở dữ liệu.
pub fn hash_token(token: &str) -> String {
    hex(&Sha256::digest(token.as_bytes()))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Email chuẩn hóa: bỏ khoảng trắng hai đầu, chữ thường. Kiểm tra tối thiểu (một `@`, miền có dấu chấm, không khoảng trắng).
pub fn normalize_email(raw: &str) -> Option<String> {
    let e = raw.trim().to_lowercase();
    let (local, domain) = e.split_once('@')?;
    let ok = !local.is_empty() && domain.contains('.') && !domain.contains('@') && !domain.starts_with('.') && !domain.ends_with('.') && e.len() <= 254 && !e.chars().any(|c| c.is_whitespace());
    ok.then_some(e)
}
