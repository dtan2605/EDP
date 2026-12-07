//! Tác vụ nền (spec mục 4.11): xóa phiên hết hạn hoặc đã thu hồi và nhật ký quá hạn.
use crate::clock::fmt;
use crate::routes::AppState;
use crate::store::Store;
use std::time::Duration;
use time::OffsetDateTime;

/// Trả (số phiên đã xóa, số dòng nhật ký đã xóa, số bản ghi xác thực tạm đã xóa).
pub async fn purge(store: &Store, now: OffsetDateTime, idle_seconds: i64, retention_days: i64) -> Result<(u64, u64, u64), sqlx::Error> {
    let sessions = store.purge_sessions(&fmt(now - time::Duration::seconds(idle_seconds))).await?;
    let audit = store.purge_audit(&fmt(now - time::Duration::days(retention_days))).await?;
    // GĐ1d23: vé MFA, refresh token và lời mời hết hạn quá 30 ngày (plan Task 5.5).
    let auth = store.purge_auth(&fmt(now - time::Duration::days(30))).await?;
    Ok((sessions, audit, auth))
}

/// Chạy một lần ngay khi khởi động rồi mỗi giờ.
pub fn spawn_purge(st: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match purge(&st.store, st.now(), st.config.session_idle_seconds, st.config.audit_retention_days).await {
                Ok((s, a, auth)) => tracing::info!(sessions = s, audit = a, auth = auth, "dọn dẹp định kỳ"),
                Err(e) => tracing::error!("dọn dẹp định kỳ lỗi: {e}"),
            }
        }
    })
}

/// Dừng mô hình chạy sẵn khi rỗi (GĐ1d10d), mỗi 15 giây. Gọi khi chế độ không phải `EDP_LLM_BASE_URL` (xem `main`).
pub fn spawn_llm_idle(st: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(15));
        loop {
            tick.tick().await;
            crate::llm::stop_if_idle(&st).await;
        }
    })
}

/// Dọn gói xuất quá hạn (FR-031, GĐ1d5d): xóa thư mục của gói rồi đặt `expired` (giữ dòng để báo hết hạn và cho xuất lại). Xóa tệp lỗi thì giữ nguyên để lần sau thử lại.
/// Trả số gói đã dọn.
pub async fn sweep_exports(st: &AppState) -> Result<u64, sqlx::Error> {
    let mut n = 0;
    for (id, user_id) in st.store.expired_exports(&fmt(st.now())).await? {
        let dir = crate::storage::export_dir(&st.config, &user_id, &id);
        let removed = tokio::task::spawn_blocking(move || match std::fs::remove_dir_all(&dir) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        })
        .await;
        if matches!(removed, Ok(Ok(()))) {
            st.store.mark_expired(&id).await?;
            n += 1;
        } else {
            tracing::error!(export_id = %id, "không xóa được tệp của gói xuất quá hạn");
        }
    }
    Ok(n)
}

/// Chạy một lần ngay khi khởi động rồi mỗi giờ.
pub fn spawn_export_sweep(st: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match sweep_exports(&st).await {
                Ok(n) => tracing::info!(expired = n, "dọn gói xuất quá hạn"),
                Err(e) => tracing::error!("dọn gói xuất quá hạn lỗi: {e}"),
            }
        }
    })
}
