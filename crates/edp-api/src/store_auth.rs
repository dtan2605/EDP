//! Truy vấn cho xác thực v2 (GĐ1d23, CR-008): cột MFA của `user`, vé MFA, mã khôi phục,
//! refresh token và lời mời. Mọi SQL của phần này nằm ở đây (quy ước `store_*.rs`).
use crate::store::Store;
use sqlx::Row;

#[derive(Debug, Clone)]
pub struct TicketRow {
    pub id: String,
    pub user_id: String,
    pub purpose: String,
    pub expires_at: String,
}

#[derive(Debug, Clone)]
pub struct InviteRow {
    pub id: String,
    pub email: String,
    pub created_by: String,
    pub created_at: String,
    pub expires_at: String,
    pub used_at: Option<String>,
    pub revoked_at: Option<String>,
    pub email_sent: bool,
}

#[derive(Debug, Clone)]
pub struct RefreshRow {
    pub id: String,
    pub user_id: String,
    pub family_id: String,
    pub expires_at: String,
    pub used_at: Option<String>,
    pub revoked_at: Option<String>,
}

fn invite_from(r: &sqlx::sqlite::SqliteRow) -> InviteRow {
    InviteRow {
        id: r.get("id"),
        email: r.get("email"),
        created_by: r.get("created_by"),
        created_at: r.get("created_at"),
        expires_at: r.get("expires_at"),
        used_at: r.get("used_at"),
        revoked_at: r.get("revoked_at"),
        email_sent: r.get::<i64, _>("email_sent") != 0,
    }
}

impl Store {
    // ----- user: token_version và MFA -----

    /// Tăng `token_version`: mọi access token cũ bị từ chối (spec 4.5).
    pub async fn bump_token_version(&self, user_id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET token_version = token_version + 1 WHERE id = ?").bind(user_id).execute(&self.pool).await?;
        Ok(())
    }

    /// Ghi secret đã mã hóa (chưa bật) và xóa trạng thái MFA cũ.
    pub async fn set_mfa_secret(&self, user_id: &str, secret_enc: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET mfa_secret_enc = ?, mfa_enabled = 0, mfa_confirmed_at = NULL, mfa_last_step = NULL, mfa_failed_count = 0, mfa_first_failed_at = NULL, mfa_locked_until = NULL WHERE id = ?")
            .bind(secret_enc)
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn enable_mfa(&self, user_id: &str, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET mfa_enabled = 1, mfa_confirmed_at = ?, mfa_failed_count = 0, mfa_locked_until = NULL WHERE id = ?")
            .bind(now)
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Tắt hoặc đặt lại MFA: xóa secret, mã khôi phục, trạng thái khóa.
    pub async fn clear_mfa(&self, user_id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET mfa_enabled = 0, mfa_secret_enc = NULL, mfa_confirmed_at = NULL, mfa_last_step = NULL, mfa_failed_count = 0, mfa_first_failed_at = NULL, mfa_locked_until = NULL WHERE id = ?")
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        sqlx::query("DELETE FROM mfa_recovery_code WHERE user_id = ?").bind(user_id).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn set_mfa_last_step(&self, user_id: &str, step: i64) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET mfa_last_step = ?, mfa_failed_count = 0, mfa_locked_until = NULL WHERE id = ?").bind(step).bind(user_id).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn set_mfa_failures(&self, user_id: &str, count: i64, first: Option<&str>, locked_until: Option<&str>) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE user SET mfa_failed_count = ?, mfa_first_failed_at = ?, mfa_locked_until = ? WHERE id = ?").bind(count).bind(first).bind(locked_until).bind(user_id).execute(&self.pool).await?;
        Ok(())
    }

    // ----- mã khôi phục -----

    /// Xóa mã chưa dùng rồi ghi lô mã mới (đã băm).
    pub async fn replace_recovery_codes(&self, user_id: &str, hashes: &[String], now: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM mfa_recovery_code WHERE user_id = ? AND used_at IS NULL").bind(user_id).execute(&mut *tx).await?;
        for h in hashes {
            sqlx::query("INSERT INTO mfa_recovery_code (user_id, code_hash, created_at) VALUES (?, ?, ?)").bind(user_id).bind(h).bind(now).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Trả `id` của mã chưa dùng khớp băm.
    pub async fn find_unused_recovery_code(&self, user_id: &str, code_hash: &str) -> Result<Option<i64>, sqlx::Error> {
        let r = sqlx::query("SELECT id FROM mfa_recovery_code WHERE user_id = ? AND code_hash = ? AND used_at IS NULL")
            .bind(user_id)
            .bind(code_hash)
            .fetch_optional(&self.pool)
            .await?;
        Ok(r.map(|r| r.get("id")))
    }

    pub async fn use_recovery_code(&self, id: i64, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE mfa_recovery_code SET used_at = ? WHERE id = ? AND used_at IS NULL").bind(now).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    // ----- vé MFA -----

    pub async fn create_ticket(&self, id: &str, user_id: &str, purpose: &str, now: &str, expires_at: &str) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO mfa_ticket (id, user_id, purpose, created_at, expires_at) VALUES (?, ?, ?, ?, ?)")
            .bind(id)
            .bind(user_id)
            .bind(purpose)
            .bind(now)
            .bind(expires_at)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn find_ticket(&self, id: &str) -> Result<Option<TicketRow>, sqlx::Error> {
        let r = sqlx::query("SELECT id, user_id, purpose, expires_at FROM mfa_ticket WHERE id = ? AND used_at IS NULL").bind(id).fetch_optional(&self.pool).await?;
        Ok(r.map(|r| TicketRow { id: r.get("id"), user_id: r.get("user_id"), purpose: r.get("purpose"), expires_at: r.get("expires_at") }))
    }

    pub async fn use_ticket(&self, id: &str, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE mfa_ticket SET used_at = ? WHERE id = ? AND used_at IS NULL").bind(now).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    // ----- refresh token -----

    pub async fn create_refresh(&self, id: &str, user_id: &str, family_id: &str, token_hash: &str, now: &str, expires_at: &str) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO refresh_token (id, user_id, family_id, token_hash, created_at, expires_at) VALUES (?, ?, ?, ?, ?, ?)")
            .bind(id)
            .bind(user_id)
            .bind(family_id)
            .bind(token_hash)
            .bind(now)
            .bind(expires_at)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn find_refresh_by_hash(&self, token_hash: &str) -> Result<Option<RefreshRow>, sqlx::Error> {
        let r = sqlx::query("SELECT id, user_id, family_id, expires_at, used_at, revoked_at FROM refresh_token WHERE token_hash = ?")
            .bind(token_hash)
            .fetch_optional(&self.pool)
            .await?;
        Ok(r.map(|r| RefreshRow { id: r.get("id"), user_id: r.get("user_id"), family_id: r.get("family_id"), expires_at: r.get("expires_at"), used_at: r.get("used_at"), revoked_at: r.get("revoked_at") }))
    }

    pub async fn use_refresh(&self, id: &str, replaced_by: &str, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE refresh_token SET used_at = ?, replaced_by = ? WHERE id = ? AND used_at IS NULL").bind(now).bind(replaced_by).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    /// Thu hồi cả họ token (phát hiện dùng lại) và trả số dòng đổi.
    pub async fn revoke_refresh_family(&self, family_id: &str, now: &str) -> Result<u64, sqlx::Error> {
        let r = sqlx::query("UPDATE refresh_token SET revoked_at = ? WHERE family_id = ? AND revoked_at IS NULL").bind(now).bind(family_id).execute(&self.pool).await?;
        Ok(r.rows_affected())
    }

    pub async fn revoke_all_refresh(&self, user_id: &str, now: &str) -> Result<u64, sqlx::Error> {
        let r = sqlx::query("UPDATE refresh_token SET revoked_at = ? WHERE user_id = ? AND revoked_at IS NULL").bind(now).bind(user_id).execute(&self.pool).await?;
        Ok(r.rows_affected())
    }

    // ----- lời mời -----

    #[allow(clippy::too_many_arguments)]
    pub async fn create_invite(&self, id: &str, email: &str, token_hash: &str, created_by: &str, now: &str, expires_at: &str) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO registration_invite (id, email, token_hash, created_by, created_at, expires_at) VALUES (?, ?, ?, ?, ?, ?)")
            .bind(id)
            .bind(email)
            .bind(token_hash)
            .bind(created_by)
            .bind(now)
            .bind(expires_at)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn count_pending_invites(&self, created_by: &str, now: &str) -> Result<i64, sqlx::Error> {
        let r = sqlx::query("SELECT COUNT(*) FROM registration_invite WHERE created_by = ? AND used_at IS NULL AND revoked_at IS NULL AND expires_at > ?")
            .bind(created_by)
            .bind(now)
            .fetch_one(&self.pool)
            .await?;
        Ok(r.get(0))
    }

    pub async fn list_invites(&self, limit: i64) -> Result<Vec<InviteRow>, sqlx::Error> {
        let rows = sqlx::query("SELECT id, email, created_by, created_at, expires_at, used_at, revoked_at, email_sent FROM registration_invite ORDER BY created_at DESC, id DESC LIMIT ?")
            .bind(limit)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.iter().map(invite_from).collect())
    }

    pub async fn find_invite_by_hash(&self, token_hash: &str) -> Result<Option<InviteRow>, sqlx::Error> {
        let r = sqlx::query("SELECT id, email, created_by, created_at, expires_at, used_at, revoked_at, email_sent FROM registration_invite WHERE token_hash = ?")
            .bind(token_hash)
            .fetch_optional(&self.pool)
            .await?;
        Ok(r.as_ref().map(invite_from))
    }

    pub async fn use_invite(&self, id: &str, now: &str) -> Result<bool, sqlx::Error> {
        let r = sqlx::query("UPDATE registration_invite SET used_at = ? WHERE id = ? AND used_at IS NULL AND revoked_at IS NULL").bind(now).bind(id).execute(&self.pool).await?;
        Ok(r.rows_affected() == 1)
    }

    /// Trả `true` nếu lời mời còn chờ và vừa bị thu hồi.
    pub async fn revoke_invite(&self, id: &str, now: &str) -> Result<bool, sqlx::Error> {
        let r = sqlx::query("UPDATE registration_invite SET revoked_at = ? WHERE id = ? AND used_at IS NULL AND revoked_at IS NULL").bind(now).bind(id).execute(&self.pool).await?;
        Ok(r.rows_affected() == 1)
    }

    pub async fn set_invite_email_sent(&self, id: &str, sent: bool) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE registration_invite SET email_sent = ? WHERE id = ?").bind(sent as i64).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    // ----- dọn dẹp -----

    /// Xóa vé, refresh token và lời mời đã hết hạn/thu hồi trước `cutoff`. Trả tổng số dòng.
    pub async fn purge_auth(&self, cutoff: &str) -> Result<u64, sqlx::Error> {
        let tickets = sqlx::query("DELETE FROM mfa_ticket WHERE expires_at < ? OR (used_at IS NOT NULL AND used_at < ?)").bind(cutoff).bind(cutoff).execute(&self.pool).await?.rows_affected();
        let refresh = sqlx::query("DELETE FROM refresh_token WHERE expires_at < ? OR (revoked_at IS NOT NULL AND revoked_at < ?)").bind(cutoff).bind(cutoff).execute(&self.pool).await?.rows_affected();
        let invites = sqlx::query("DELETE FROM registration_invite WHERE expires_at < ? OR (used_at IS NOT NULL AND used_at < ?) OR (revoked_at IS NOT NULL AND revoked_at < ?)")
            .bind(cutoff)
            .bind(cutoff)
            .bind(cutoff)
            .execute(&self.pool)
            .await?
            .rows_affected();
        Ok(tickets + refresh + invites)
    }
}
