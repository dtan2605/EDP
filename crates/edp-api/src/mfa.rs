//! Xác thực hai lớp TOTP (GĐ1d23, FR-047, DEC-045): secret mã hóa khi lưu, vé tạm, mã khôi phục.
//!
//! Secret TOTP chỉ nằm trong cơ sở dữ liệu dưới dạng `base64(nonce(12) || ciphertext)` với khóa
//! `EDP_MFA_KEY` (ChaCha20-Poly1305). Vé và mã khôi phục chỉ lưu băm SHA-256.
use base64::Engine as _;
use chacha20poly1305::aead::{Aead, Generate, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use time::OffsetDateTime;
use totp_rs::{Algorithm, Secret, Totp};

/// Tên hiện trong ứng dụng xác thực.
pub const ISSUER: &str = "EDP";
/// Bước TOTP 30 giây, 6 chữ số, cửa sổ ±1 (spec mục 2, K2).
pub const STEP_SECONDS: u64 = 30;
pub const SKEW: u16 = 1;

/// Khóa mã hóa secret TOTP (32 byte từ `EDP_MFA_KEY`).
#[derive(Clone)]
pub struct MfaKeys {
    cipher: ChaCha20Poly1305,
}

impl std::fmt::Debug for MfaKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MfaKeys(…)")
    }
}

impl MfaKeys {
    pub fn new(key: &[u8]) -> Result<MfaKeys, String> {
        if key.len() != 32 {
            return Err(format!("khóa mã hóa MFA phải là 32 byte (đang {} byte)", key.len()));
        }
        let k = Key::try_from(key).map_err(|_| "khóa mã hóa MFA phải là 32 byte".to_owned())?;
        Ok(MfaKeys { cipher: ChaCha20Poly1305::new(&k) })
    }

    /// `base64(nonce || ciphertext)`, nonce ngẫu nhiên cho mỗi lần mã hóa.
    pub fn encrypt(&self, plain: &str) -> String {
        let nonce = Nonce::generate();
        let ct = self.cipher.encrypt(&nonce, plain.as_bytes()).expect("mã hóa tại chỗ không hỏng");
        let mut out = Vec::with_capacity(12 + ct.len());
        out.extend_from_slice(nonce.as_slice());
        out.extend_from_slice(&ct);
        base64::engine::general_purpose::STANDARD.encode(out)
    }

    pub fn decrypt(&self, encoded: &str) -> Option<String> {
        let raw = base64::engine::general_purpose::STANDARD.decode(encoded).ok()?;
        if raw.len() < 13 {
            return None;
        }
        let (nonce, ct) = raw.split_at(12);
        let nonce: [u8; 12] = nonce.try_into().ok()?;
        let plain = self.cipher.decrypt(&Nonce::from(nonce), ct).ok()?;
        String::from_utf8(plain).ok()
    }
}

/// Secret mới dạng base32 (160 bit).
pub fn new_secret() -> String {
    Secret::generate().to_base32()
}

/// Đối tượng TOTP từ secret base32; `None` nếu secret hỏng.
pub fn totp(secret_b32: &str, account: &str) -> Option<Totp> {
    let secret = Secret::try_from_base32(secret_b32).ok()?;
    totp_rs::Builder::new()
        .with_secret(secret)
        .with_algorithm(Algorithm::SHA1)
        .with_digits(6)
        .with_skew(SKEW)
        .with_step_duration(STEP_SECONDS)
        .with_issuer(Some(ISSUER))
        .with_account_name(account)
        .build()
        .ok()
}

/// Kiểm mã 6 chữ số; trả **bước** khớp để chống dùng lại (phải lớn hơn `mfa_last_step`).
pub fn verify_totp(secret_b32: &str, account: &str, code: &str, now: OffsetDateTime) -> Option<i64> {
    let code = code.trim().replace(' ', "");
    if code.len() != 6 || !code.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let t = totp(secret_b32, account)?;
    let secs = u64::try_from(now.unix_timestamp()).ok()?;
    t.check(&code, secs).and_then(|step| i64::try_from(step).ok())
}

/// Liên kết `otpauth://totp/...` để ứng dụng xác thực quét hoặc nhập tay.
pub fn otpauth_url(secret_b32: &str, account: &str) -> Option<String> {
    totp(secret_b32, account)?.to_url().ok()
}

/// Mã 6 chữ số tại thời điểm `now` (dùng cho test và công cụ kiểm).
pub fn code_at(secret_b32: &str, account: &str, now: OffsetDateTime) -> Option<String> {
    let t = totp(secret_b32, account)?;
    let secs = u64::try_from(now.unix_timestamp()).ok()?;
    Some(t.generate(secs).to_string())
}

/// Bảng chữ của mã khôi phục: bỏ `0O1I` để không nhầm khi chép tay.
const RECOVERY_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub const RECOVERY_COUNT: usize = 10;
const RECOVERY_LEN: usize = 10;

/// 10 mã khôi phục dạng `XXXXX-XXXXX` (hiển thị một lần).
pub fn new_recovery_codes() -> Vec<String> {
    (0..RECOVERY_COUNT)
        .map(|_| {
            let mut b = [0u8; RECOVERY_LEN];
            getrandom::fill(&mut b).expect("không lấy được số ngẫu nhiên của hệ điều hành");
            let raw: String = b.iter().map(|x| RECOVERY_ALPHABET[(*x as usize) % RECOVERY_ALPHABET.len()] as char).collect();
            format!("{}-{}", &raw[..5], &raw[5..])
        })
        .collect()
}

/// Bỏ dấu cách/gạch và chuyển hoa trước khi băm.
pub fn normalize_recovery(code: &str) -> String {
    code.chars().filter(|c| !c.is_whitespace() && *c != '-').flat_map(|c| c.to_uppercase()).collect()
}

/// Chỉ băm này nằm trong cơ sở dữ liệu.
pub fn hash_recovery(code: &str) -> String {
    crate::auth::hash_token(&normalize_recovery(code))
}

/// Vé MFA dùng một lần: 32 byte ngẫu nhiên base64url.
pub fn new_ticket() -> String {
    crate::tokens::new_refresh()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RFC_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

    #[test]
    fn secret_round_trip_with_wrong_key_rejected() {
        let keys = MfaKeys::new(&[9u8; 32]).unwrap();
        let enc = keys.encrypt("JBSWY3DPEHPK3PXP");
        assert_ne!(enc, "JBSWY3DPEHPK3PXP");
        assert_eq!(keys.decrypt(&enc).as_deref(), Some("JBSWY3DPEHPK3PXP"));
        let other = MfaKeys::new(&[8u8; 32]).unwrap();
        assert_eq!(other.decrypt(&enc), None);
        assert!(MfaKeys::new(&[0u8; 31]).is_err());
    }

    #[test]
    fn rfc6238_vector_at_59_seconds() {
        let now = OffsetDateTime::from_unix_timestamp(59).unwrap();
        assert_eq!(verify_totp(RFC_SECRET, "a@b.c", "287082", now), Some(1));
        assert_eq!(verify_totp(RFC_SECRET, "a@b.c", "000000", now), None);
        assert_eq!(verify_totp(RFC_SECRET, "a@b.c", "28708", now), None);
    }

    #[test]
    fn step_must_increase_to_block_replay() {
        let now = OffsetDateTime::from_unix_timestamp(59).unwrap();
        let step = verify_totp(RFC_SECRET, "a@b.c", "287082", now).unwrap();
        // Người gọi so với `mfa_last_step`; cùng bước không được nhận lần hai.
        assert!(verify_totp(RFC_SECRET, "a@b.c", "287082", now).is_some_and(|s| s <= step));
    }

    #[test]
    fn recovery_codes_are_distinct_and_normalized() {
        let codes = new_recovery_codes();
        assert_eq!(codes.len(), RECOVERY_COUNT);
        assert!(codes.iter().all(|c| c.len() == 11 && c.as_bytes()[5] == b'-'));
        let mut sorted = codes.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), RECOVERY_COUNT);
        assert_eq!(normalize_recovery("abcde-fghjk"), "ABCDEFGHJK");
        assert_eq!(hash_recovery("abcde-fghjk"), hash_recovery("ABCDE FGHJK"));
        assert_eq!(hash_recovery("abcde-fghjk").len(), 64);
    }

    #[test]
    fn otpauth_url_contains_issuer_and_secret() {
        let url = otpauth_url(RFC_SECRET, "user@example.com").unwrap();
        assert!(url.starts_with("otpauth://totp/"));
        assert!(url.contains("EDP"));
        assert!(url.contains("secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"));
    }
}
