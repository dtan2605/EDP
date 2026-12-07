//! JWT access token (HS256) và refresh token đục (GĐ1d23, FR-048, DEC-046).
use base64::Engine as _;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// `user.id`
    pub sub: String,
    /// `user.token_version` tại lúc cấp.
    pub ver: i64,
    /// `"access"`.
    pub typ: String,
    pub jti: String,
    pub iat: i64,
    pub exp: i64,
}

pub fn issue_access(key: &[u8], user_id: &str, ver: i64, ttl_seconds: i64, now: OffsetDateTime) -> Result<String, jsonwebtoken::errors::Error> {
    let claims = Claims {
        sub: user_id.to_owned(),
        ver,
        typ: "access".into(),
        jti: uuid::Uuid::new_v4().to_string(),
        iat: now.unix_timestamp(),
        exp: now.unix_timestamp() + ttl_seconds,
    };
    encode(&Header::new(Algorithm::HS256), &claims, &EncodingKey::from_secret(key)?)
}

pub fn decode_access(key: &[u8], token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let mut v = Validation::new(Algorithm::HS256);
    v.set_required_spec_claims(&["exp", "sub"]);
    v.leeway = 5;
    decode::<Claims>(token, &DecodingKey::from_secret(key)?, &v).map(|d| d.claims)
}

/// Refresh token đục: 32 byte ngẫu nhiên, base64url không đệm.
pub fn new_refresh() -> String {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).expect("không lấy được số ngẫu nhiên của hệ điều hành");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

/// Chỉ băm này nằm trong cơ sở dữ liệu.
pub fn hash_refresh(token: &str) -> String {
    crate::auth::hash_token(token)
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::Duration;

    #[test]
    fn access_round_trip_and_expiry() {
        let key = [7u8; 32];
        // `decode` kiểm hạn theo giờ thật, nên token phải cấp quanh hiện tại.
        let now = OffsetDateTime::now_utc();
        let t = issue_access(&key, "u1", 3, 900, now).unwrap();
        let c = decode_access(&key, &t).unwrap();
        assert_eq!((c.sub.as_str(), c.ver, c.typ.as_str()), ("u1", 3, "access"));
        assert_eq!(c.exp, now.unix_timestamp() + 900);
        // Token đã hết hạn bị từ chối.
        let expired = issue_access(&key, "u1", 3, -10, now).unwrap();
        assert!(decode_access(&key, &expired).is_err());
    }

    #[test]
    fn wrong_key_is_rejected() {
        let now = OffsetDateTime::from_unix_timestamp(1_000_000).unwrap();
        let t = issue_access(&[1u8; 32], "u1", 0, 900, now).unwrap();
        assert!(decode_access(&[2u8; 32], &t).is_err());
    }

    #[test]
    fn refresh_tokens_are_random_and_hashed() {
        let a = new_refresh();
        let b = new_refresh();
        assert_ne!(a, b);
        assert_eq!(a.len(), 43);
        assert_ne!(hash_refresh(&a), a);
        assert_eq!(hash_refresh(&a).len(), 64);
    }
}
