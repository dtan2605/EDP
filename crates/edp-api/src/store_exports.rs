//! Phần của lớp lưu trữ cho bảng `export` và `export_item` (GĐ1d5d). Cùng tầng với `store.rs` và `store_images.rs`: mọi truy vấn SQLite nằm ở các tệp này.
use crate::storage::{export_stem, unique_stems};
use crate::store::Store;
use sqlx::sqlite::SqliteRow;
use sqlx::Row;

#[derive(Debug, Clone)]
pub struct ExportRow {
    pub id: String,
    pub user_id: String,
    pub status: String,
    pub config_json: String,
    pub file_name: Option<String>,
    pub size_bytes: Option<i64>,
    pub expires_at: String,
    pub created_at: String,
    pub finished_at: Option<String>,
    pub image_count: i64,
}

#[derive(Debug, Clone)]
pub struct ItemRow {
    pub image_id: String,
    pub filename: String,
    pub job_id: String,
    pub recipe_revision: i64,
    pub stem: String,
    pub status: String,
    pub error_code: Option<String>,
    pub error_detail: Option<String>,
    pub files_json: Option<String>,
    pub report_json: Option<String>,
}

macro_rules! export_cols {
    () => {
        "id, user_id, status, config_json, file_name, size_bytes, expires_at, created_at, finished_at, (SELECT COUNT(*) FROM export_item i WHERE i.export_id = export.id) AS image_count"
    };
}

fn export_from(r: &SqliteRow) -> ExportRow {
    ExportRow {
        id: r.get("id"),
        user_id: r.get("user_id"),
        status: r.get("status"),
        config_json: r.get("config_json"),
        file_name: r.get("file_name"),
        size_bytes: r.get("size_bytes"),
        expires_at: r.get("expires_at"),
        created_at: r.get("created_at"),
        finished_at: r.get("finished_at"),
        image_count: r.get("image_count"),
    }
}

fn item_from(r: &SqliteRow) -> ItemRow {
    ItemRow {
        image_id: r.get("image_id"),
        filename: r.get("filename"),
        job_id: r.get("job_id"),
        recipe_revision: r.get("recipe_revision"),
        stem: r.get("stem"),
        status: r.get("status"),
        error_code: r.get("error_code"),
        error_detail: r.get("error_detail"),
        files_json: r.get("files_json"),
        report_json: r.get("report_json"),
    }
}

/// Kết quả của yêu cầu tạo gói xuất (tất cả hoặc không).
#[derive(Debug)]
pub enum StartExport {
    /// `(image_id, job_id)` theo thứ tự yêu cầu.
    Started(Vec<(String, String)>),
    /// Có ảnh không tồn tại hoặc của người khác.
    NotFound,
    /// Mọi ảnh vướng: `IMAGE_NOT_READY` hoặc `NO_RECIPE`.
    Problems(Vec<(String, &'static str)>),
}

pub enum ItemOutcome<'a> {
    Ok { files_json: &'a str, report_json: &'a str, result_json: &'a str },
    Failed { code: &'a str, detail: &'a str },
}

impl Store {
    /// Một giao dịch `BEGIN IMMEDIATE`: kiểm mọi ảnh (của người dùng, `ready`, có Recipe), đóng băng revision mới nhất của từng ảnh vào `payload` của job
    /// (cùng `mask_ev`), tên gốc không trùng trong gói, rồi chèn `export`, các `export_item` và job `export`.
    pub async fn start_export(&self, user_id: &str, export_id: &str, image_ids: &[String], config_json: &str, expires_at: &str, now: &str) -> Result<StartExport, sqlx::Error> {
        let mut conn = self.pool.acquire().await?;
        sqlx::query("BEGIN IMMEDIATE").execute(&mut *conn).await?;
        let r: Result<StartExport, sqlx::Error> = async {
            let mut rows = Vec::new();
            for id in image_ids {
                let Some(img) = sqlx::query("SELECT id, filename, status FROM image WHERE id = ? AND user_id = ?").bind(id).bind(user_id).fetch_optional(&mut *conn).await? else {
                    return Ok(StartExport::NotFound);
                };
                let rev = sqlx::query("SELECT revision, recipe_json, mask_ev FROM recipe_revision WHERE image_id = ? ORDER BY revision DESC LIMIT 1").bind(id).fetch_optional(&mut *conn).await?;
                rows.push((id.clone(), img.get::<String, _>("filename"), img.get::<String, _>("status"), rev));
            }
            let problems: Vec<(String, &'static str)> = rows
                .iter()
                .filter_map(|(id, _, status, rev)| if status != "ready" { Some((id.clone(), "IMAGE_NOT_READY")) } else if rev.is_none() { Some((id.clone(), "NO_RECIPE")) } else { None })
                .collect();
            if !problems.is_empty() {
                return Ok(StartExport::Problems(problems));
            }
            let stems = unique_stems(&rows.iter().map(|(_, f, _, _)| export_stem(f)).collect::<Vec<_>>());
            sqlx::query("INSERT INTO export (id, user_id, status, config_json, expires_at, created_at) VALUES (?, ?, 'running', ?, ?, ?)").bind(export_id).bind(user_id).bind(config_json).bind(expires_at).bind(now).execute(&mut *conn).await?;
            let mut started = Vec::with_capacity(rows.len());
            for ((image_id, _, _, rev), stem) in rows.iter().zip(stems.iter()) {
                let rev = rev.as_ref().expect("đã kiểm có revision");
                let revision: i64 = rev.get("revision");
                let job_id = uuid::Uuid::new_v4().to_string();
                let payload = serde_json::json!({
                    "export_id": export_id,
                    "revision": revision,
                    "mask_ev": rev.get::<Option<f64>, _>("mask_ev"),
                    "recipe_json": rev.get::<String, _>("recipe_json"),
                })
                .to_string();
                sqlx::query("INSERT INTO job (id, image_id, kind, status, attempt, payload_json, created_at) VALUES (?, ?, 'export', 'queued', 0, ?, ?)").bind(&job_id).bind(image_id).bind(payload).bind(now).execute(&mut *conn).await?;
                sqlx::query("INSERT INTO export_item (export_id, image_id, job_id, recipe_revision, stem, status) VALUES (?, ?, ?, ?, ?, 'queued')").bind(export_id).bind(image_id).bind(&job_id).bind(revision).bind(stem).execute(&mut *conn).await?;
                started.push((image_id.clone(), job_id));
            }
            Ok(StartExport::Started(started))
        }
        .await;
        match r {
            Ok(StartExport::Started(v)) => {
                sqlx::query("COMMIT").execute(&mut *conn).await?;
                Ok(StartExport::Started(v))
            }
            Ok(other) => {
                sqlx::query("ROLLBACK").execute(&mut *conn).await?;
                Ok(other)
            }
            Err(e) => {
                let _ = sqlx::query("ROLLBACK").execute(&mut *conn).await;
                Err(e)
            }
        }
    }

    /// `(config_json, stem)` của mục xuất mà job đang chạy; `None` nếu gói hay mục đã bị xóa.
    pub async fn export_item_context(&self, export_id: &str, image_id: &str) -> Result<Option<(String, String)>, sqlx::Error> {
        Ok(sqlx::query("SELECT e.config_json AS config_json, i.stem AS stem FROM export e JOIN export_item i ON i.export_id = e.id WHERE e.id = ? AND i.image_id = ?")
            .bind(export_id)
            .bind(image_id)
            .fetch_optional(&self.pool)
            .await?
            .map(|r| (r.get("config_json"), r.get("stem"))))
    }

    /// Ghi kết quả của một mục và job của nó trong một giao dịch. Gói hay mục đã bị xóa thì không có gì để ghi (không lỗi).
    pub async fn finish_export_item(&self, job_id: &str, export_id: &str, image_id: &str, outcome: ItemOutcome<'_>, now: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        match outcome {
            ItemOutcome::Ok { files_json, report_json, result_json } => {
                sqlx::query("UPDATE export_item SET status = 'done', error_code = NULL, error_detail = NULL, files_json = ?, report_json = ? WHERE export_id = ? AND image_id = ?").bind(files_json).bind(report_json).bind(export_id).bind(image_id).execute(&mut *tx).await?;
                sqlx::query("UPDATE job SET status = 'done', finished_at = ?, error_code = NULL, result_json = ? WHERE id = ?").bind(now).bind(result_json).bind(job_id).execute(&mut *tx).await?;
            }
            ItemOutcome::Failed { code, detail } => {
                sqlx::query("UPDATE export_item SET status = 'failed', error_code = ?, error_detail = ? WHERE export_id = ? AND image_id = ?").bind(code).bind(detail).bind(export_id).bind(image_id).execute(&mut *tx).await?;
                sqlx::query("UPDATE job SET status = 'failed', finished_at = ?, error_code = ?, result_json = json_object('message', ?) WHERE id = ?").bind(now).bind(code).bind(detail).bind(job_id).execute(&mut *tx).await?;
            }
        }
        tx.commit().await
    }

    /// Đúng một worker nhận việc đóng gói: gói `running` và không còn mục `queued` hay `running`. Trả `true` nếu nhận được.
    pub async fn try_begin_pack(&self, export_id: &str) -> Result<bool, sqlx::Error> {
        let n = sqlx::query("UPDATE export SET status = 'packing' WHERE id = ? AND status = 'running' AND NOT EXISTS (SELECT 1 FROM export_item WHERE export_id = ? AND status IN ('queued', 'running'))")
            .bind(export_id)
            .bind(export_id)
            .execute(&self.pool)
            .await?
            .rows_affected();
        Ok(n == 1)
    }

    /// Kết thúc đóng gói: `status` là `done`, `partial` hoặc `failed`. Gói đã bị xóa trong lúc đóng gói thì không đổi gì.
    pub async fn finish_pack(&self, export_id: &str, status: &str, file_name: Option<&str>, size_bytes: Option<i64>, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE export SET status = ?, file_name = ?, size_bytes = ?, finished_at = ? WHERE id = ? AND status = 'packing'").bind(status).bind(file_name).bind(size_bytes).bind(now).bind(export_id).execute(&self.pool).await?;
        Ok(())
    }

    /// Số job `export` đang `running` (GĐ1d7b: chờ GPU rảnh trước khi sinh ý định).
    pub async fn running_export_count(&self) -> Result<i64, sqlx::Error> {
        Ok(sqlx::query("SELECT COUNT(*) FROM job WHERE kind = 'export' AND status = 'running'").fetch_one(&self.pool).await?.get(0))
    }

    /// Sau khởi động lại: gói `packing` về `running`; trả mọi gói `running` để thử đóng gói lại (còn mục chưa xong thì `try_begin_pack` bỏ qua).
    pub async fn recover_exports(&self) -> Result<Vec<String>, sqlx::Error> {
        sqlx::query("UPDATE export SET status = 'running' WHERE status = 'packing'").execute(&self.pool).await?;
        Ok(sqlx::query("SELECT id FROM export WHERE status = 'running'").fetch_all(&self.pool).await?.iter().map(|r| r.get("id")).collect())
    }

    pub async fn get_export(&self, user_id: &str, id: &str) -> Result<Option<ExportRow>, sqlx::Error> {
        Ok(sqlx::query(concat!("SELECT ", export_cols!(), " FROM export WHERE id = ? AND user_id = ?")).bind(id).bind(user_id).fetch_optional(&self.pool).await?.as_ref().map(export_from))
    }

    /// Chỉ cho worker (không lọc người dùng).
    pub async fn export_by_id(&self, id: &str) -> Result<Option<ExportRow>, sqlx::Error> {
        Ok(sqlx::query(concat!("SELECT ", export_cols!(), " FROM export WHERE id = ?")).bind(id).fetch_optional(&self.pool).await?.as_ref().map(export_from))
    }

    /// Mới nhất trước.
    pub async fn list_exports(&self, user_id: &str, limit: i64) -> Result<Vec<ExportRow>, sqlx::Error> {
        let rows = sqlx::query(concat!("SELECT ", export_cols!(), " FROM export WHERE user_id = ? ORDER BY created_at DESC, rowid DESC LIMIT ?")).bind(user_id).bind(limit).fetch_all(&self.pool).await?;
        Ok(rows.iter().map(export_from).collect())
    }

    /// Các mục của gói theo thứ tự tên gốc xuất hiện trong yêu cầu (`rowid`).
    pub async fn export_items(&self, export_id: &str) -> Result<Vec<ItemRow>, sqlx::Error> {
        let rows = sqlx::query(
            "SELECT i.image_id, m.filename, i.job_id, i.recipe_revision, i.stem, i.status, i.error_code, i.error_detail, i.files_json, i.report_json \
             FROM export_item i JOIN image m ON m.id = i.image_id WHERE i.export_id = ? ORDER BY i.rowid",
        )
        .bind(export_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.iter().map(item_from).collect())
    }

    /// Gói đã xong (`done`, `partial`, `failed`) và quá hạn: `(export_id, user_id)`.
    pub async fn expired_exports(&self, now: &str) -> Result<Vec<(String, String)>, sqlx::Error> {
        Ok(sqlx::query("SELECT id, user_id FROM export WHERE status IN ('done', 'partial', 'failed') AND expires_at < ?").bind(now).fetch_all(&self.pool).await?.iter().map(|r| (r.get("id"), r.get("user_id"))).collect())
    }

    /// Giữ dòng để báo hết hạn và cho xuất lại; bỏ tên tệp, kích thước, danh sách tệp và báo cáo.
    pub async fn mark_expired(&self, export_id: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE export SET status = 'expired', file_name = NULL, size_bytes = NULL WHERE id = ?").bind(export_id).execute(&mut *tx).await?;
        sqlx::query("UPDATE export_item SET files_json = NULL, report_json = NULL WHERE export_id = ?").bind(export_id).execute(&mut *tx).await?;
        tx.commit().await
    }

    /// Các gói có mục thuộc ảnh: `(export_id, user_id)` (để xóa theo FR-032).
    pub async fn exports_of_image(&self, image_id: &str) -> Result<Vec<(String, String)>, sqlx::Error> {
        Ok(sqlx::query("SELECT DISTINCT e.id AS id, e.user_id AS user_id FROM export e JOIN export_item i ON i.export_id = e.id WHERE i.image_id = ?").bind(image_id).fetch_all(&self.pool).await?.iter().map(|r| (r.get("id"), r.get("user_id"))).collect())
    }

    pub async fn export_job_ids(&self, export_id: &str) -> Result<Vec<String>, sqlx::Error> {
        Ok(sqlx::query("SELECT job_id FROM export_item WHERE export_id = ?").bind(export_id).fetch_all(&self.pool).await?.iter().map(|r| r.get("job_id")).collect())
    }

    /// Xóa gói: job `export` của mọi mục, rồi dòng `export` (các mục xóa theo khóa ngoại).
    pub async fn delete_export(&self, export_id: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM job WHERE kind = 'export' AND id IN (SELECT job_id FROM export_item WHERE export_id = ?)").bind(export_id).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM export WHERE id = ?").bind(export_id).execute(&mut *tx).await?;
        tx.commit().await
    }
}
