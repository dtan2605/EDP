//! Bảng `batch` và `batch_item` (GĐ1d19, spec mục 3). Cùng tầng với `store.rs`: mọi truy vấn SQLite nằm ở đây.
use crate::store::Store;
use crate::store_images::{begin_immediate, end};
use crate::store_library::LibraryBatch;
use sqlx::sqlite::SqliteRow;
use sqlx::Row;

/// Giới hạn số ảnh mỗi lô (DEC-041, chủ dự án chốt 25).
pub const MAX_BATCH_IMAGES: usize = 25;

#[derive(Debug, Clone)]
pub struct BatchRow {
    pub id: String,
    pub user_id: String,
    pub theme_id: Option<String>,
    pub theme_version: Option<i64>,
    pub command: Option<String>,
    pub status: String,
    pub total: i64,
    pub done: i64,
    pub failed: i64,
    pub created_at: String,
    pub finished_at: Option<String>,
}

/// Một mục của lô kèm tên tệp gốc của ảnh.
#[derive(Debug, Clone)]
pub struct BatchItemRow {
    pub batch_id: String,
    pub image_id: String,
    pub filename: String,
    pub position: i64,
    pub status: String,
    pub revision: Option<i64>,
    pub report_json: Option<String>,
    pub error_code: Option<String>,
    pub error_detail: Option<String>,
}

pub struct NewBatch<'a> {
    pub id: &'a str,
    pub user_id: &'a str,
    pub theme_id: Option<&'a str>,
    pub theme_version: Option<i64>,
    pub command: Option<&'a str>,
    pub created_at: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CancelBatch {
    Cancelled,
    NotFound,
    /// Lô đã `done`, `failed` hoặc `cancelled`: không hủy nữa.
    Finished,
}

fn batch_from(r: &SqliteRow) -> BatchRow {
    BatchRow {
        id: r.get("id"),
        user_id: r.get("user_id"),
        theme_id: r.get("theme_id"),
        theme_version: r.get("theme_version"),
        command: r.get("command"),
        status: r.get("status"),
        total: r.get("total"),
        done: r.get("done"),
        failed: r.get("failed"),
        created_at: r.get("created_at"),
        finished_at: r.get("finished_at"),
    }
}

fn item_from(r: &SqliteRow) -> BatchItemRow {
    BatchItemRow {
        batch_id: r.get("batch_id"),
        image_id: r.get("image_id"),
        filename: r.get("filename"),
        position: r.get("position"),
        status: r.get("status"),
        revision: r.get("revision"),
        report_json: r.get("report_json"),
        error_code: r.get("error_code"),
        error_detail: r.get("error_detail"),
    }
}

macro_rules! item_select {
    () => {
        "SELECT bi.batch_id, bi.image_id, i.filename, bi.position, bi.status, bi.revision, bi.report_json, bi.error_code, bi.error_detail \
         FROM batch_item bi JOIN image i ON i.id = bi.image_id"
    };
}

impl Store {
    /// Tạo lô (`queued`) và các mục (`queued`, theo thứ tự `image_ids`) trong một giao dịch.
    pub async fn create_batch(&self, b: &NewBatch<'_>, image_ids: &[String]) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("INSERT INTO batch (id, user_id, theme_id, theme_version, command, status, total, done, failed, created_at) VALUES (?, ?, ?, ?, ?, 'queued', ?, 0, 0, ?)")
            .bind(b.id)
            .bind(b.user_id)
            .bind(b.theme_id)
            .bind(b.theme_version)
            .bind(b.command)
            .bind(image_ids.len() as i64)
            .bind(b.created_at)
            .execute(&mut *tx)
            .await?;
        for (pos, image_id) in image_ids.iter().enumerate() {
            sqlx::query("INSERT INTO batch_item (batch_id, image_id, position, status) VALUES (?, ?, ?, 'queued')").bind(b.id).bind(image_id).bind(pos as i64).execute(&mut *tx).await?;
        }
        tx.commit().await
    }

    /// Lô của người dùng, mới nhất trước.
    pub async fn list_batches(&self, user_id: &str, limit: i64) -> Result<Vec<BatchRow>, sqlx::Error> {
        let rows = sqlx::query("SELECT id, user_id, theme_id, theme_version, command, status, total, done, failed, created_at, finished_at FROM batch WHERE user_id = ? ORDER BY created_at DESC, rowid DESC LIMIT ?")
            .bind(user_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.iter().map(batch_from).collect())
    }

    pub async fn get_batch(&self, user_id: &str, id: &str) -> Result<Option<BatchRow>, sqlx::Error> {
        let row = sqlx::query("SELECT id, user_id, theme_id, theme_version, command, status, total, done, failed, created_at, finished_at FROM batch WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.as_ref().map(batch_from))
    }

    /// Lô mới nhất chứa ảnh (GĐ1d24, `GET /v1/images/{id}` trả trường `batch`). `total`/`done`/`failed` đếm lại
    /// từ `batch_item` hiện có; `None` khi ảnh không thuộc lô nào của người dùng này.
    pub async fn latest_batch_of_image(&self, user_id: &str, image_id: &str) -> Result<Option<LibraryBatch>, sqlx::Error> {
        let row = sqlx::query(
            "SELECT b.id, b.status, b.created_at, \
             (SELECT COUNT(*) FROM batch_item x WHERE x.batch_id = b.id) AS total, \
             (SELECT COUNT(*) FROM batch_item x WHERE x.batch_id = b.id AND x.status = 'done') AS done, \
             (SELECT COUNT(*) FROM batch_item x WHERE x.batch_id = b.id AND x.status = 'failed') AS failed \
             FROM batch b JOIN batch_item bi ON bi.batch_id = b.id \
             WHERE b.user_id = ? AND bi.image_id = ? \
             ORDER BY b.created_at DESC, b.rowid DESC LIMIT 1",
        )
        .bind(user_id)
        .bind(image_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.as_ref().map(|r| LibraryBatch {
            id: r.get("id"),
            total: r.get("total"),
            done: r.get("done"),
            failed: r.get("failed"),
            status: r.get("status"),
            created_at: r.get("created_at"),
        }))
    }

    pub async fn batch_items(&self, batch_id: &str) -> Result<Vec<BatchItemRow>, sqlx::Error> {
        let rows = sqlx::query(concat!(item_select!(), " WHERE bi.batch_id = ? ORDER BY bi.position")).bind(batch_id).fetch_all(&self.pool).await?;
        Ok(rows.iter().map(item_from).collect())
    }

    pub async fn get_batch_item(&self, batch_id: &str, image_id: &str) -> Result<Option<BatchItemRow>, sqlx::Error> {
        let row = sqlx::query(concat!(item_select!(), " WHERE bi.batch_id = ? AND bi.image_id = ?")).bind(batch_id).bind(image_id).fetch_optional(&self.pool).await?;
        Ok(row.as_ref().map(item_from))
    }

    /// Hủy lô đang `queued` hoặc `running`: lô thành `cancelled`, mục `queued` thành `skipped`. Mục đang `running` được Task 2 xử lý bằng cờ hủy.
    pub async fn cancel_batch(&self, user_id: &str, id: &str, now: &str) -> Result<CancelBatch, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let Some(row) = sqlx::query("SELECT status FROM batch WHERE id = ? AND user_id = ?").bind(id).bind(user_id).fetch_optional(&mut *tx).await? else {
            return Ok(CancelBatch::NotFound);
        };
        let status: String = row.get("status");
        if !matches!(status.as_str(), "queued" | "running") {
            return Ok(CancelBatch::Finished);
        }
        sqlx::query("UPDATE batch SET status = 'cancelled', finished_at = ? WHERE id = ?").bind(now).bind(id).execute(&mut *tx).await?;
        sqlx::query("UPDATE batch_item SET status = 'skipped' WHERE batch_id = ? AND status = 'queued'").bind(id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(CancelBatch::Cancelled)
    }

    /// Đổi trạng thái lô; `finished_at` đặt khi trạng thái là `done`, `failed` hoặc `cancelled`.
    pub async fn set_batch_status(&self, batch_id: &str, status: &str, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE batch SET status = ?, finished_at = CASE WHEN ? IN ('done', 'failed', 'cancelled') THEN ? END WHERE id = ?")
            .bind(status)
            .bind(status)
            .bind(now)
            .bind(batch_id)
            .execute(&self.pool)
            .await
            .map(|_| ())
    }

    /// Lô `queued` cũ nhất (theo thời điểm tạo), để chạy lần lượt.
    pub async fn next_queued_batch(&self) -> Result<Option<BatchRow>, sqlx::Error> {
        let row = sqlx::query("SELECT id, user_id, theme_id, theme_version, command, status, total, done, failed, created_at, finished_at FROM batch WHERE status = 'queued' ORDER BY created_at ASC, rowid ASC LIMIT 1")
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.as_ref().map(batch_from))
    }

    /// Trạng thái lô theo id (không lọc chủ sở hữu: chỉ dùng trong tiến trình chạy lô).
    pub async fn batch_status(&self, id: &str) -> Result<Option<String>, sqlx::Error> {
        Ok(sqlx::query("SELECT status FROM batch WHERE id = ?").bind(id).fetch_optional(&self.pool).await?.map(|r| r.get("status")))
    }

    /// Khi khởi động: lô `running` về `queued`; mục `running` của lô đó về `queued`, mục `running` của lô đã hủy thành `skipped`. Trả số lô đưa về hàng đợi.
    pub async fn requeue_running_batches(&self) -> Result<u64, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE batch_item SET status = 'skipped' WHERE status = 'running' AND batch_id IN (SELECT id FROM batch WHERE status = 'cancelled')").execute(&mut *tx).await?;
        sqlx::query("UPDATE batch_item SET status = 'queued' WHERE status = 'running'").execute(&mut *tx).await?;
        let n = sqlx::query("UPDATE batch SET status = 'queued', finished_at = NULL WHERE status = 'running'").execute(&mut *tx).await?.rows_affected();
        tx.commit().await?;
        Ok(n)
    }

    /// Bắt đầu chạy lô: `queued` thành `running` chỉ khi còn `queued` (lô đã hủy sau khi được chọn thì không chạy). Trả `false` nếu không đổi.
    pub async fn start_batch(&self, id: &str, now: &str) -> Result<bool, sqlx::Error> {
        let n = sqlx::query("UPDATE batch SET status = 'running', finished_at = NULL WHERE id = ? AND status = 'queued'").bind(id).bind(now).execute(&self.pool).await?.rows_affected();
        Ok(n > 0)
    }

    /// Mục bắt đầu chạy: trạng thái `running`, giữ nguyên báo cáo tạm (để tiếp tục sau khi khởi động lại).
    pub async fn set_item_running(&self, batch_id: &str, image_id: &str, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE batch_item SET status = 'running', started_at = COALESCE(started_at, ?) WHERE batch_id = ? AND image_id = ?").bind(now).bind(batch_id).bind(image_id).execute(&self.pool).await.map(|_| ())
    }

    /// Ghi báo cáo tạm của mục (JSON) mà không đổi trạng thái.
    pub async fn save_item_report(&self, batch_id: &str, image_id: &str, report_json: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE batch_item SET report_json = ? WHERE batch_id = ? AND image_id = ?").bind(report_json).bind(batch_id).bind(image_id).execute(&self.pool).await.map(|_| ())
    }

    /// Đặt trạng thái lô kết thúc (`done` hoặc `failed`) chỉ khi lô còn `running`: lô đã bị hủy thì giữ `cancelled`.
    pub async fn finish_batch(&self, id: &str, status: &str, now: &str) -> Result<bool, sqlx::Error> {
        let n = sqlx::query("UPDATE batch SET status = ?, finished_at = ? WHERE id = ? AND status = 'running'").bind(status).bind(now).bind(id).execute(&self.pool).await?.rows_affected();
        Ok(n > 0)
    }

    /// Đổi trạng thái một mục và đếm lại `done`, `failed` của lô, trong một giao dịch.
    #[allow(clippy::too_many_arguments)]
    pub async fn set_batch_item(&self, batch_id: &str, image_id: &str, status: &str, revision: Option<i64>, report_json: Option<&str>, error_code: Option<&str>, error_detail: Option<&str>, now: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE batch_item SET status = ?, revision = ?, report_json = ?, error_code = ?, error_detail = ?, finished_at = CASE WHEN ? IN ('done', 'failed') THEN ? END WHERE batch_id = ? AND image_id = ?")
            .bind(status)
            .bind(revision)
            .bind(report_json)
            .bind(error_code)
            .bind(error_detail)
            .bind(status)
            .bind(now)
            .bind(batch_id)
            .bind(image_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE batch SET done = (SELECT COUNT(*) FROM batch_item WHERE batch_id = ? AND status = 'done'), failed = (SELECT COUNT(*) FROM batch_item WHERE batch_id = ? AND status = 'failed') WHERE id = ?")
            .bind(batch_id)
            .bind(batch_id)
            .bind(batch_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await
    }

    /// Ghi revision mới nhãn tùy ý (`batch:<id>`), không đụng bảng `job`; giống `finish_auto_edit_ok` về số thứ tự. Trả số revision mới.
    #[allow(clippy::too_many_arguments)]
    pub async fn add_revision(&self, image_id: &str, recipe_json: &str, schema_version: i64, theme_id: Option<&str>, theme_version: Option<i64>, label: &str, mask_ev: Option<f64>, now: &str) -> Result<i64, sqlx::Error> {
        let mut conn = begin_immediate(self).await?;
        let r: Result<i64, sqlx::Error> = async {
            let current: i64 = sqlx::query("SELECT COALESCE(MAX(revision), 0) AS n FROM recipe_revision WHERE image_id = ?").bind(image_id).fetch_one(&mut *conn).await?.get("n");
            sqlx::query("INSERT INTO recipe_revision (image_id, revision, schema_version, recipe_json, theme_id, theme_version, label, created_at, mask_ev) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
                .bind(image_id)
                .bind(current + 1)
                .bind(schema_version)
                .bind(recipe_json)
                .bind(theme_id)
                .bind(theme_version)
                .bind(label)
                .bind(now)
                .bind(mask_ev)
                .execute(&mut *conn)
                .await?;
            Ok(current + 1)
        }
        .await;
        match r {
            Ok(n) => {
                end(conn, true).await?;
                Ok(n)
            }
            Err(e) => {
                let _ = end(conn, false).await;
                Err(e)
            }
        }
    }
}
