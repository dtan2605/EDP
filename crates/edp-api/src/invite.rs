//! Lời mời đăng ký một lần (GĐ1d23, FR-046, DEC-044). Mã nằm trong phần `#` của liên kết nên
//! không bao giờ đi lên máy chủ qua URL; cơ sở dữ liệu chỉ lưu băm.
use time::OffsetDateTime;

/// 32 byte ngẫu nhiên base64url, không đệm.
pub fn new_token() -> String {
    crate::tokens::new_refresh()
}

pub fn hash_token(token: &str) -> String {
    crate::auth::hash_token(token)
}

/// `{base}/register#{token}` — phần sau `#` không gửi lên máy chủ.
pub fn link(base: &str, token: &str) -> String {
    format!("{}/register#{token}", base.trim_end_matches('/'))
}

/// `pending|used|revoked|expired` (spec 4.6).
pub fn status(used_at: Option<&str>, revoked_at: Option<&str>, expires_at: &str, now: OffsetDateTime) -> &'static str {
    if used_at.is_some() {
        return "used";
    }
    if revoked_at.is_some() {
        return "revoked";
    }
    match crate::clock::parse(expires_at) {
        Some(t) if t > now => "pending",
        _ => "expired",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_keeps_token_in_fragment() {
        assert_eq!(link("http://127.0.0.1:8080/", "abc"), "http://127.0.0.1:8080/register#abc");
    }

    #[test]
    fn status_order() {
        let now = OffsetDateTime::from_unix_timestamp(1_000_000).unwrap();
        assert_eq!(status(None, None, "1970-01-13T13:46:40Z", now), "pending");
        assert_eq!(status(Some("x"), None, "1970-01-13T13:46:40Z", now), "used");
        assert_eq!(status(None, Some("x"), "1970-01-13T13:46:40Z", now), "revoked");
        assert_eq!(status(None, None, "1970-01-01T00:00:00Z", now), "expired");
    }
}
