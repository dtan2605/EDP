//! Lớp lưu trữ SQLite: mọi truy vấn nằm ở đây (spec mục 4.2), để sau này đổi cơ sở dữ liệu chỉ sửa tệp này.
//! Thời gian là chuỗi ISO-8601 UTC (giây), so sánh được như chuỗi.
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteRow};
use sqlx::{Row, SqlitePool};
use std::path::Path;
use std::time::Duration;

#[derive(Clone)]
pub struct Store {
    pub(crate) pool: SqlitePool,
}

#[derive(Debug, Clone)]
pub struct UserRow {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub is_admin: bool,
    pub created_at: String,
    pub disabled_at: Option<String>,
    pub must_change_password: bool,
    pub failed_count: i64,
    pub first_failed_at: Option<String>,
    pub locked_until: Option<String>,
    /// Hạn mức RAW gốc riêng của người dùng (byte); `None` = theo cấu hình mặc định (GĐ1d5b).
    pub quota_bytes: Option<i64>,
    /// GĐ1d23: claim `ver` của JWT; tăng khi cần thu hồi mọi token.
    pub token_version: i64,
    pub mfa_enabled: bool,
    /// Secret TOTP đã mã hóa (chỉ `store_auth` dùng); không đưa ra ngoài.
    pub mfa_secret_enc: Option<String>,
    pub mfa_last_step: Option<i64>,
    pub mfa_failed_count: i64,
    /// Đầu cửa sổ đếm mã MFA sai (15 phút, spec 4.3).
    pub mfa_first_failed_at: Option<String>,
    pub mfa_locked_until: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SessionRow {
    pub id: String,
    pub user_id: String,
    pub last_seen_at: String,
}

#[derive(Debug, Clone)]
pub struct AuditRow {
    pub id: i64,
    pub user_id: Option<String>,
    pub action: String,
    pub target_id: Option<String>,
    pub request_id: Option<String>,
    pub result: String,
    pub created_at: String,
}

fn user_from(r: &SqliteRow) -> UserRow {
    UserRow {
        id: r.get("id"),
        email: r.get("email"),
        password_hash: r.get("password_hash"),
        is_admin: r.get::<i64, _>("is_admin") != 0,
        created_at: r.get("created_at"),
        disabled_at: r.get("disabled_at"),
        must_change_password: r.get::<i64, _>("must_change_password") != 0,
        failed_count: r.get("failed_count"),
        first_failed_at: r.get("first_failed_at"),
        locked_until: r.get("locked_until"),
        quota_bytes: r.get("quota_bytes"),
        token_version: r.get("token_version"),
        mfa_enabled: r.get::<i64, _>("mfa_enabled") != 0,
        mfa_secret_enc: r.get("mfa_secret_enc"),
        mfa_last_step: r.get("mfa_last_step"),
        mfa_failed_count: r.get("mfa_failed_count"),
        mfa_first_failed_at: r.get("mfa_first_failed_at"),
        mfa_locked_until: r.get("mfa_locked_until"),
    }
}

impl Store {
    /// Mở (tạo nếu chưa có) tệp SQLite và áp migration. Thư mục chứa tệp phải có sẵn.
    pub async fn open(db_path: &Path) -> Result<Store, sqlx::Error> {
        let opts = SqliteConnectOptions::new()
            .filename(db_path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));
        let pool = SqlitePoolOptions::new().max_connections(4).connect_with(opts).await?;
        let store = Store { pool };
        store.migrate().await?;
        Ok(store)
    }

    async fn migrate(&self) -> Result<(), sqlx::Error> {
        let v: i64 = sqlx::query("PRAGMA user_version").fetch_one(&self.pool).await?.get(0);
        if v < 1 {
            sqlx::raw_sql(include_str!("../migrations/0001_init.sql")).execute(&self.pool).await?;
        }
        if v < 2 {
            sqlx::raw_sql(include_str!("../migrations/0002_images.sql")).execute(&self.pool).await?;
        }
        if v < 3 {
            sqlx::raw_sql(include_str!("../migrations/0003_recipes.sql")).execute(&self.pool).await?;
        }
        if v < 4 {
            sqlx::raw_sql(include_str!("../migrations/0004_exports.sql")).execute(&self.pool).await?;
        }
        if v < 5 {
            sqlx::raw_sql(include_str!("../migrations/0005_personal_themes.sql")).execute(&self.pool).await?;
        }
        if v < 6 {
            sqlx::raw_sql(include_str!("../migrations/0006_theme_exposure_offset.sql")).execute(&self.pool).await?;
        }
        if v < 7 {
            sqlx::raw_sql(include_str!("../migrations/0007_batches.sql")).execute(&self.pool).await?;
        }
        if v < 8 {
            sqlx::raw_sql(include_str!("../migrations/0008_auth_v2.sql")).execute(&self.pool).await?;
        }
        Ok(())
    }

    pub async fn ping(&self) -> Result<(), sqlx::Error> {
        sqlx::query("SELECT 1").fetch_one(&self.pool).await.map(|_| ())
    }

    // ----- người dùng -----

    pub async fn find_user_by_email(&self, email: &str) -> Result<Option<UserRow>, sqlx::Error> {
        let sql = "SELECT id, email, password_hash, is_admin, created_at, disabled_at, must_change_password, failed_count, first_failed_at, locked_until, quota_bytes, token_version, mfa_enabled, mfa_secret_enc, mfa_last_step, mfa_failed_count, mfa_first_failed_at, mfa_locked_until FROM user WHERE email = ?";
        Ok(sqlx::query(sql).bind(email).fetch_optional(&self.pool).await?.as_ref().map(user_from))
    }

    pub async fn find_user_by_id(&self, id: &str) -> Result<Option<UserRow>, sqlx::Error> {
        let sql = "SELECT id, email, password_hash, is_admin, created_at, disabled_at, must_change_password, failed_count, first_failed_at, locked_until, quota_bytes, token_version, mfa_enabled, mfa_secret_enc, mfa_last_step, mfa_failed_count, mfa_first_failed_at, mfa_locked_until FROM user WHERE id = ?";
        Ok(sqlx::query(sql).bind(id).fetch_optional(&self.pool).await?.as_ref().map(user_from))
    }

    pub async fn list_users(&self) -> Result<Vec<UserRow>, sqlx::Error> {
        let sql = "SELECT id, email, password_hash, is_admin, created_at, disabled_at, must_change_password, failed_count, first_failed_at, locked_until, quota_bytes, token_version, mfa_enabled, mfa_secret_enc, mfa_last_step, mfa_failed_count, mfa_first_failed_at, mfa_locked_until FROM user ORDER BY created_at, email";
        Ok(sqlx::query(sql).fetch_all(&self.pool).await?.iter().map(user_from).collect())
    }

    /// Trả `false` nếu email đã có.
    pub async fn create_user(&self, id: &str, email: &str, password_hash: &str, is_admin: bool, must_change: bool, now: &str) -> Result<bool, sqlx::Error> {
        let r = sqlx::query("INSERT INTO user (id, email, password_hash, is_admin, created_at, must_change_password) VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT(email) DO NOTHING")
            .bind(id)
            .bind(email)
            .bind(password_hash)
            .bind(is_admin as i64)
            .bind(now)
            .bind(must_change as i64)
            .execute(&self.pool)
            .await?;
        Ok(r.rows_affected() == 1)
    }

    /// Đặt mật khẩu mới và xóa trạng thái đăng nhập sai (dùng cho đổi và đặt lại mật khẩu).
    pub async fn set_password(&self, id: &str, password_hash: &str, must_change: bool) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET password_hash = ?, must_change_password = ?, failed_count = 0, first_failed_at = NULL, locked_until = NULL WHERE id = ?")
            .bind(password_hash)
            .bind(must_change as i64)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Dùng cho `create-admin` khi email đã có: đặt mật khẩu, thành quản trị, mở khóa.
    pub async fn promote_admin(&self, id: &str, password_hash: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET password_hash = ?, is_admin = 1, must_change_password = 0, disabled_at = NULL, failed_count = 0, first_failed_at = NULL, locked_until = NULL WHERE id = ?")
            .bind(password_hash)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Đặt hạn mức RAW gốc riêng của người dùng (byte); `None` = theo cấu hình mặc định (GĐ1d5b).
    pub async fn set_quota(&self, id: &str, quota_bytes: Option<i64>) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET quota_bytes = ? WHERE id = ?").bind(quota_bytes).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn set_disabled(&self, id: &str, disabled_at: Option<&str>) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET disabled_at = ?, failed_count = 0, first_failed_at = NULL, locked_until = NULL WHERE id = ?").bind(disabled_at).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn set_failures(&self, id: &str, count: i64, first_failed_at: Option<&str>, locked_until: Option<&str>) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET failed_count = ?, first_failed_at = ?, locked_until = ? WHERE id = ?").bind(count).bind(first_failed_at).bind(locked_until).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    // ----- phiên -----

    pub async fn create_session(&self, id: &str, user_id: &str, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO session (id, user_id, created_at, last_seen_at) VALUES (?, ?, ?, ?)").bind(id).bind(user_id).bind(now).bind(now).execute(&self.pool).await?;
        Ok(())
    }

    /// Chỉ phiên chưa thu hồi.
    pub async fn find_session(&self, id: &str) -> Result<Option<SessionRow>, sqlx::Error> {
        let r = sqlx::query("SELECT id, user_id, last_seen_at FROM session WHERE id = ? AND revoked_at IS NULL").bind(id).fetch_optional(&self.pool).await?;
        Ok(r.map(|r| SessionRow { id: r.get("id"), user_id: r.get("user_id"), last_seen_at: r.get("last_seen_at") }))
    }

    pub async fn touch_session(&self, id: &str, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE session SET last_seen_at = ? WHERE id = ?").bind(now).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn revoke_session(&self, id: &str, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE session SET revoked_at = ? WHERE id = ? AND revoked_at IS NULL").bind(now).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    /// Thu hồi mọi phiên của người dùng, trừ `except` nếu có.
    pub async fn revoke_user_sessions(&self, user_id: &str, except: Option<&str>, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE session SET revoked_at = ? WHERE user_id = ? AND revoked_at IS NULL AND id <> ?").bind(now).bind(user_id).bind(except.unwrap_or("")).execute(&self.pool).await?;
        Ok(())
    }

    /// Xóa phiên đã thu hồi hoặc có `last_seen_at` trước `idle_cutoff`. Trả số dòng xóa.
    pub async fn purge_sessions(&self, idle_cutoff: &str) -> Result<u64, sqlx::Error> {
        let r = sqlx::query("DELETE FROM session WHERE revoked_at IS NOT NULL OR last_seen_at < ?").bind(idle_cutoff).execute(&self.pool).await?;
        Ok(r.rows_affected())
    }

    // ----- nhật ký -----

    pub async fn add_audit(&self, user_id: Option<&str>, action: &str, target_id: Option<&str>, request_id: Option<&str>, result: &str, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO audit_log (user_id, action, target_id, request_id, result, created_at) VALUES (?, ?, ?, ?, ?, ?)")
            .bind(user_id)
            .bind(action)
            .bind(target_id)
            .bind(request_id)
            .bind(result)
            .bind(now)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Mới nhất trước. `from` tính cả, `to` không tính (khoảng nửa mở).
    pub async fn list_audit(&self, from: Option<&str>, to: Option<&str>, limit: i64) -> Result<Vec<AuditRow>, sqlx::Error> {
        let rows = sqlx::query("SELECT id, user_id, action, target_id, request_id, result, created_at FROM audit_log WHERE (? IS NULL OR created_at >= ?) AND (? IS NULL OR created_at < ?) ORDER BY id DESC LIMIT ?")
            .bind(from)
            .bind(from)
            .bind(to)
            .bind(to)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .iter()
            .map(|r| AuditRow { id: r.get("id"), user_id: r.get("user_id"), action: r.get("action"), target_id: r.get("target_id"), request_id: r.get("request_id"), result: r.get("result"), created_at: r.get("created_at") })
            .collect())
    }

    pub async fn purge_audit(&self, cutoff: &str) -> Result<u64, sqlx::Error> {
        let r = sqlx::query("DELETE FROM audit_log WHERE created_at < ?").bind(cutoff).execute(&self.pool).await?;
        Ok(r.rows_affected())
    }
}
