//! Lệnh `create-admin`: tạo quản trị, hoặc nếu email đã có thì đặt lại mật khẩu, thành quản trị và mở khóa (spec mục 4.10).
use crate::auth;
use crate::clock::fmt;
use crate::store::Store;
use time::OffsetDateTime;

/// Trả id tài khoản. `Err` là thông báo cho người dùng dòng lệnh.
pub async fn create_or_update_admin(store: &Store, email: &str, password: &str, now: OffsetDateTime) -> Result<String, String> {
    let email = auth::normalize_email(email).ok_or("email không hợp lệ")?;
    if !auth::password_ok(password) {
        return Err(format!("mật khẩu phải từ {} đến {} ký tự", auth::MIN_PASSWORD_CHARS, auth::MAX_PASSWORD_CHARS));
    }
    let pw = password.to_string();
    let hash = tokio::task::spawn_blocking(move || auth::hash_password(&pw)).await.map_err(|e| e.to_string())??;
    let now_s = fmt(now);
    let existing = store.find_user_by_email(&email).await.map_err(|e| e.to_string())?;
    let id = match existing {
        Some(u) => {
            store.promote_admin(&u.id, &hash).await.map_err(|e| e.to_string())?;
            store.revoke_user_sessions(&u.id, None, &now_s).await.map_err(|e| e.to_string())?;
            u.id
        }
        None => {
            let id = uuid::Uuid::new_v4().to_string();
            store.create_user(&id, &email, &hash, true, false, &now_s).await.map_err(|e| e.to_string())?;
            id
        }
    };
    Ok(id)
}
