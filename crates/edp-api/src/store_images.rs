//! Phần của lớp lưu trữ cho bảng `image` và `job` (GĐ1d5b). Cùng tầng với `store.rs`: mọi truy vấn SQLite nằm ở hai tệp này.
use crate::store::Store;
use sqlx::pool::PoolConnection;
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, Sqlite};

macro_rules! img_cols {
    () => {
        "id, user_id, filename, stored_name, sha256, size_bytes, make, model, width, height, status, error_code, error_detail, libraw_version, created_at, \
         COALESCE((SELECT MAX(r.revision) FROM recipe_revision r WHERE r.image_id = image.id), 0) AS revision, \
         (SELECT r.theme_id FROM recipe_revision r WHERE r.image_id = image.id ORDER BY r.revision DESC LIMIT 1) AS theme_id, \
         (SELECT r.theme_version FROM recipe_revision r WHERE r.image_id = image.id ORDER BY r.revision DESC LIMIT 1) AS theme_version,          (SELECT r.created_at FROM recipe_revision r WHERE r.image_id = image.id ORDER BY r.revision DESC LIMIT 1) AS edited_at,          (SELECT r.label FROM recipe_revision r WHERE r.image_id = image.id ORDER BY r.revision DESC LIMIT 1) AS edit_label"
    };
}
// GĐ1d24: `store_library` dùng chung danh sách cột và bộ đọc dòng để ảnh trả về giống hệt `GET /v1/images`.
pub(crate) use img_cols;

#[derive(Debug, Clone)]
pub struct ImageRow {
    pub id: String,
    pub user_id: String,
    pub filename: String,
    pub stored_name: String,
    pub sha256: String,
    pub size_bytes: i64,
    pub make: Option<String>,
    pub model: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub status: String,
    pub error_code: Option<String>,
    pub error_detail: Option<String>,
    pub libraw_version: Option<String>,
    pub created_at: String,
    /// Số revision Recipe mới nhất (0 nếu chưa có) và chủ đề của revision đó (GĐ1d5c).
    pub revision: i64,
    pub theme_id: Option<String>,
    pub theme_version: Option<i64>,
    /// Thời điểm và nhãn của revision mới nhất (`auto`, `manual`, `batch:<id>`, `restore:N`); `None` khi chưa có Recipe (GĐ1d21).
    pub edited_at: Option<String>,
    pub edit_label: Option<String>,
}

/// Một revision Recipe (GĐ1d5c).
#[derive(Debug, Clone)]
pub struct RevisionRow {
    pub revision: i64,
    pub schema_version: i64,
    pub recipe_json: String,
    pub theme_id: Option<String>,
    pub theme_version: Option<i64>,
    pub label: String,
    pub created_at: String,
    /// EV chuẩn hóa dùng cho mô hình mặt nạ (GĐ1d5d); `None` nếu chưa từng có revision `auto` trong chuỗi.
    pub mask_ev: Option<f64>,
}

fn revision_from(r: &SqliteRow) -> RevisionRow {
    RevisionRow {
        revision: r.get("revision"),
        schema_version: r.get("schema_version"),
        recipe_json: r.get("recipe_json"),
        theme_id: r.get("theme_id"),
        theme_version: r.get("theme_version"),
        label: r.get("label"),
        created_at: r.get("created_at"),
        mask_ev: r.get("mask_ev"),
    }
}

macro_rules! rev_cols {
    () => {
        "revision, schema_version, recipe_json, theme_id, theme_version, label, created_at, mask_ev"
    };
}

#[derive(Debug, Clone)]
pub struct JobRow {
    pub id: String,
    pub image_id: Option<String>,
    pub kind: String,
    pub status: String,
    pub attempt: i64,
    pub error_code: Option<String>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub result_json: Option<String>,
}

pub(crate) fn image_from(r: &SqliteRow) -> ImageRow {
    ImageRow {
        id: r.get("id"),
        user_id: r.get("user_id"),
        filename: r.get("filename"),
        stored_name: r.get("stored_name"),
        sha256: r.get("sha256"),
        size_bytes: r.get("size_bytes"),
        make: r.get("make"),
        model: r.get("model"),
        width: r.get("width"),
        height: r.get("height"),
        status: r.get("status"),
        error_code: r.get("error_code"),
        error_detail: r.get("error_detail"),
        libraw_version: r.get("libraw_version"),
        created_at: r.get("created_at"),
        revision: r.get("revision"),
        theme_id: r.get("theme_id"),
        theme_version: r.get("theme_version"),
        edited_at: r.get("edited_at"),
        edit_label: r.get("edit_label"),
    }
}

fn job_from(r: &SqliteRow) -> JobRow {
    JobRow {
        id: r.get("id"),
        image_id: r.get("image_id"),
        kind: r.get("kind"),
        status: r.get("status"),
        attempt: r.get("attempt"),
        error_code: r.get("error_code"),
        created_at: r.get("created_at"),
        started_at: r.get("started_at"),
        finished_at: r.get("finished_at"),
        result_json: r.get("result_json"),
    }
}

/// Dữ liệu để chèn một ảnh và job `ingest` của nó.
pub struct NewImage<'a> {
    pub image_id: &'a str,
    pub job_id: &'a str,
    pub user_id: &'a str,
    pub filename: &'a str,
    pub stored_name: &'a str,
    pub sha256: &'a str,
    pub size_bytes: i64,
    pub now: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Inserted {
    Ok,
    QuotaExceeded,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Retry {
    Ok,
    NotFound,
    NotFailed,
}

/// Job vừa được worker lấy.
#[derive(Debug, Clone)]
pub struct Claimed {
    pub job_id: String,
    pub image_id: String,
    pub attempt: i64,
    /// `ingest` hoặc `auto_edit` (GĐ1d5c).
    pub kind: String,
    pub payload_json: String,
}

/// Kết quả của yêu cầu tạo job `auto_edit` (GĐ1d5c).
#[derive(Debug, PartialEq, Eq)]
pub enum AutoEditStart {
    Ok,
    NotFound,
    NotReady,
    InProgress,
    /// Revision mới nhất không phải `auto` và không `force`.
    HasManualEdits(i64),
}

/// Kết quả ghi revision có kiểm `base_revision` (GĐ1d5c).
#[derive(Debug)]
pub enum PutRevision {
    Ok(i64),
    NotFound,
    NotReady,
    /// Revision mới nhất khác `base_revision`; `None` nếu ảnh chưa có Recipe (revision 0).
    Conflict(Option<RevisionRow>),
}

/// Kết quả ingest thành công để ghi vào ảnh và job.
pub struct IngestDone<'a> {
    pub make: &'a str,
    pub model: &'a str,
    pub width: i64,
    pub height: i64,
    pub libraw_version: &'a str,
    pub result_json: &'a str,
}

pub(crate) async fn begin_immediate(store: &Store) -> Result<PoolConnection<Sqlite>, sqlx::Error> {
    let mut conn = store.pool.acquire().await?;
    sqlx::query("BEGIN IMMEDIATE").execute(&mut *conn).await?;
    Ok(conn)
}

pub(crate) async fn end(mut conn: PoolConnection<Sqlite>, commit: bool) -> Result<(), sqlx::Error> {
    sqlx::query(if commit { "COMMIT" } else { "ROLLBACK" }).execute(&mut *conn).await.map(|_| ())
}

impl Store {
    /// Tổng `size_bytes` RAW gốc của người dùng.
    pub async fn used_bytes(&self, user_id: &str) -> Result<i64, sqlx::Error> {
        Ok(sqlx::query("SELECT COALESCE(SUM(size_bytes), 0) AS n FROM image WHERE user_id = ?").bind(user_id).fetch_one(&self.pool).await?.get("n"))
    }

    /// Kiểm hạn mức, chèn ảnh (`queued`) và job `ingest` (`queued`) trong một giao dịch `BEGIN IMMEDIATE` (chống hai tải lên đồng thời cùng qua hạn mức).
    /// `quota` là `None` cho quản trị (không giới hạn).
    pub async fn insert_image_with_job(&self, n: &NewImage<'_>, quota: Option<i64>) -> Result<Inserted, sqlx::Error> {
        let mut conn = begin_immediate(self).await?;
        let r: Result<Inserted, sqlx::Error> = async {
            if let Some(q) = quota {
                let used: i64 = sqlx::query("SELECT COALESCE(SUM(size_bytes), 0) AS n FROM image WHERE user_id = ?").bind(n.user_id).fetch_one(&mut *conn).await?.get("n");
                if used.saturating_add(n.size_bytes) > q {
                    return Ok(Inserted::QuotaExceeded);
                }
            }
            sqlx::query("INSERT INTO image (id, user_id, filename, stored_name, sha256, size_bytes, status, created_at) VALUES (?, ?, ?, ?, ?, ?, 'queued', ?)")
                .bind(n.image_id)
                .bind(n.user_id)
                .bind(n.filename)
                .bind(n.stored_name)
                .bind(n.sha256)
                .bind(n.size_bytes)
                .bind(n.now)
                .execute(&mut *conn)
                .await?;
            sqlx::query("INSERT INTO job (id, image_id, kind, status, attempt, payload_json, created_at) VALUES (?, ?, 'ingest', 'queued', 0, '{}', ?)")
                .bind(n.job_id)
                .bind(n.image_id)
                .bind(n.now)
                .execute(&mut *conn)
                .await?;
            Ok(Inserted::Ok)
        }
        .await;
        match r {
            Ok(Inserted::Ok) => {
                end(conn, true).await?;
                Ok(Inserted::Ok)
            }
            Ok(other) => {
                end(conn, false).await?;
                Ok(other)
            }
            Err(e) => {
                let _ = end(conn, false).await;
                Err(e)
            }
        }
    }

    /// Ảnh của người dùng (lọc theo `user_id`: ảnh của người khác là `None`, DEC-022).
    pub async fn get_image(&self, user_id: &str, id: &str) -> Result<Option<ImageRow>, sqlx::Error> {
        Ok(sqlx::query(concat!("SELECT ", img_cols!(), " FROM image WHERE id = ? AND user_id = ?")).bind(id).bind(user_id).fetch_optional(&self.pool).await?.as_ref().map(image_from))
    }

    /// Chỉ cho worker (không lọc người dùng).
    pub async fn get_image_by_id(&self, id: &str) -> Result<Option<ImageRow>, sqlx::Error> {
        Ok(sqlx::query(concat!("SELECT ", img_cols!(), " FROM image WHERE id = ?")).bind(id).fetch_optional(&self.pool).await?.as_ref().map(image_from))
    }

    /// Mới nhất trước. `cursor` là `(created_at, id)` của phần tử cuối trang trước.
    pub async fn list_images(&self, user_id: &str, cursor: Option<(&str, &str)>, limit: i64) -> Result<Vec<ImageRow>, sqlx::Error> {
        let (c_at, c_id) = match cursor {
            Some((a, b)) => (Some(a), Some(b)),
            None => (None, None),
        };
        let rows = sqlx::query(concat!("SELECT ", img_cols!(), " FROM image WHERE user_id = ? AND (? IS NULL OR created_at < ? OR (created_at = ? AND id < ?)) ORDER BY created_at DESC, id DESC LIMIT ?"))
            .bind(user_id)
            .bind(c_at)
            .bind(c_at)
            .bind(c_at)
            .bind(c_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.iter().map(image_from).collect())
    }

    /// Lấy job `ingest` `queued` cũ nhất (nguyên tử), đặt `running` và ảnh `processing`.
    pub async fn claim_job(&self, now: &str) -> Result<Option<Claimed>, sqlx::Error> {
        self.claim_job_capped(now, i64::MAX).await
    }

    /// Như `claim_job` và thêm job `export` (GĐ1d5d): job `export` chỉ được lấy khi số job `export` đang `running` còn dưới `max_gpu`
    /// (điều kiện nằm trong cùng câu `UPDATE` nguyên tử; job không đạt điều kiện bị bỏ qua, không chặn hàng đợi).
    pub async fn claim_job_capped(&self, now: &str, max_gpu: i64) -> Result<Option<Claimed>, sqlx::Error> {
        let row = sqlx::query(
            "UPDATE job SET status = 'running', started_at = ?, attempt = attempt + 1 \
             WHERE id = (SELECT id FROM job WHERE status = 'queued' AND kind IN ('ingest', 'auto_edit', 'export') \
                         AND (kind <> 'export' OR (SELECT COUNT(*) FROM job x WHERE x.kind = 'export' AND x.status = 'running') < ?) \
                         ORDER BY created_at, id LIMIT 1) \
             RETURNING id, image_id, attempt, kind, payload_json",
        )
        .bind(now)
        .bind(max_gpu)
        .fetch_optional(&self.pool)
        .await?;
        let Some(r) = row else { return Ok(None) };
        let c = Claimed { job_id: r.get("id"), image_id: r.get("image_id"), attempt: r.get("attempt"), kind: r.get("kind"), payload_json: r.get("payload_json") };
        // chỉ ingest đổi trạng thái ảnh; ảnh vẫn `ready` suốt job auto_edit và export
        if c.kind == "ingest" {
            sqlx::query("UPDATE image SET status = 'processing' WHERE id = ?").bind(&c.image_id).execute(&self.pool).await?;
        } else if c.kind == "export" {
            sqlx::query("UPDATE export_item SET status = 'running' WHERE job_id = ?").bind(&c.job_id).execute(&self.pool).await?;
        }
        Ok(Some(c))
    }

    pub async fn finish_ingest_ok(&self, job_id: &str, image_id: &str, d: &IngestDone<'_>, now: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE image SET status = 'ready', make = ?, model = ?, width = ?, height = ?, libraw_version = ?, error_code = NULL, error_detail = NULL WHERE id = ?")
            .bind(d.make)
            .bind(d.model)
            .bind(d.width)
            .bind(d.height)
            .bind(d.libraw_version)
            .bind(image_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE job SET status = 'done', finished_at = ?, result_json = ?, error_code = NULL WHERE id = ?").bind(now).bind(d.result_json).bind(job_id).execute(&mut *tx).await?;
        tx.commit().await
    }

    pub async fn finish_ingest_failed(&self, job_id: &str, image_id: &str, code: &str, make: Option<&str>, model: Option<&str>, detail: &str, now: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE image SET status = 'failed', error_code = ?, error_detail = ?, make = COALESCE(?, make), model = COALESCE(?, model) WHERE id = ?")
            .bind(code)
            .bind(detail)
            .bind(make)
            .bind(model)
            .bind(image_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE job SET status = 'failed', finished_at = ?, error_code = ? WHERE id = ?").bind(now).bind(code).bind(job_id).execute(&mut *tx).await?;
        tx.commit().await
    }

    /// Khởi động lại: job `running` và ảnh `processing` về `queued`. Trả số job được đưa về hàng đợi.
    pub async fn requeue_running(&self) -> Result<u64, sqlx::Error> {
        let n = sqlx::query("UPDATE job SET status = 'queued' WHERE status = 'running'").execute(&self.pool).await?.rows_affected();
        sqlx::query("UPDATE image SET status = 'queued' WHERE status = 'processing'").execute(&self.pool).await?;
        Ok(n)
    }

    /// Thử lại ảnh `failed`: ảnh về `queued` (xóa lỗi) và thêm job `ingest` mới.
    pub async fn retry_image(&self, user_id: &str, image_id: &str, job_id: &str, now: &str) -> Result<Retry, sqlx::Error> {
        let mut conn = begin_immediate(self).await?;
        let r: Result<Retry, sqlx::Error> = async {
            let Some(row) = sqlx::query("SELECT status FROM image WHERE id = ? AND user_id = ?").bind(image_id).bind(user_id).fetch_optional(&mut *conn).await? else {
                return Ok(Retry::NotFound);
            };
            if row.get::<String, _>("status") != "failed" {
                return Ok(Retry::NotFailed);
            }
            sqlx::query("UPDATE image SET status = 'queued', error_code = NULL, error_detail = NULL WHERE id = ?").bind(image_id).execute(&mut *conn).await?;
            sqlx::query("INSERT INTO job (id, image_id, kind, status, attempt, payload_json, created_at) VALUES (?, ?, 'ingest', 'queued', 0, '{}', ?)").bind(job_id).bind(image_id).bind(now).execute(&mut *conn).await?;
            Ok(Retry::Ok)
        }
        .await;
        match r {
            Ok(Retry::Ok) => {
                end(conn, true).await?;
                Ok(Retry::Ok)
            }
            Ok(other) => {
                end(conn, false).await?;
                Ok(other)
            }
            Err(e) => {
                let _ = end(conn, false).await;
                Err(e)
            }
        }
    }

    // ----- GĐ1d5c: auto-edit và revision Recipe -----

    /// Tạo job `auto_edit` sau khi kiểm (một giao dịch `BEGIN IMMEDIATE`): ảnh của người dùng và `ready`, chưa có job `auto_edit` đang chờ
    /// hoặc chạy, và (nếu không `force`) revision mới nhất không phải do tay (`label` khác `auto`).
    #[allow(clippy::too_many_arguments)]
    pub async fn start_auto_edit(&self, user_id: &str, image_id: &str, job_id: &str, theme_id: &str, theme_version: i64, force: bool, now: &str) -> Result<AutoEditStart, sqlx::Error> {
        let mut conn = begin_immediate(self).await?;
        let r: Result<AutoEditStart, sqlx::Error> = async {
            let Some(row) = sqlx::query("SELECT status FROM image WHERE id = ? AND user_id = ?").bind(image_id).bind(user_id).fetch_optional(&mut *conn).await? else {
                return Ok(AutoEditStart::NotFound);
            };
            if row.get::<String, _>("status") != "ready" {
                return Ok(AutoEditStart::NotReady);
            }
            let busy: i64 = sqlx::query("SELECT COUNT(*) AS n FROM job WHERE image_id = ? AND kind = 'auto_edit' AND status IN ('queued', 'running')").bind(image_id).fetch_one(&mut *conn).await?.get("n");
            if busy > 0 {
                return Ok(AutoEditStart::InProgress);
            }
            if !force {
                if let Some(l) = sqlx::query("SELECT revision, label FROM recipe_revision WHERE image_id = ? ORDER BY revision DESC LIMIT 1").bind(image_id).fetch_optional(&mut *conn).await? {
                    if l.get::<String, _>("label") != "auto" {
                        return Ok(AutoEditStart::HasManualEdits(l.get("revision")));
                    }
                }
            }
            let payload = serde_json::json!({"theme_id": theme_id, "theme_version": theme_version}).to_string();
            sqlx::query("INSERT INTO job (id, image_id, kind, status, attempt, payload_json, created_at) VALUES (?, ?, 'auto_edit', 'queued', 0, ?, ?)").bind(job_id).bind(image_id).bind(payload).bind(now).execute(&mut *conn).await?;
            Ok(AutoEditStart::Ok)
        }
        .await;
        match r {
            Ok(AutoEditStart::Ok) => {
                end(conn, true).await?;
                Ok(AutoEditStart::Ok)
            }
            Ok(other) => {
                end(conn, false).await?;
                Ok(other)
            }
            Err(e) => {
                let _ = end(conn, false).await;
                Err(e)
            }
        }
    }

    pub async fn latest_revision(&self, image_id: &str) -> Result<Option<RevisionRow>, sqlx::Error> {
        Ok(sqlx::query(concat!("SELECT ", rev_cols!(), " FROM recipe_revision WHERE image_id = ? ORDER BY revision DESC LIMIT 1")).bind(image_id).fetch_optional(&self.pool).await?.as_ref().map(revision_from))
    }

    pub async fn get_revision(&self, image_id: &str, revision: i64) -> Result<Option<RevisionRow>, sqlx::Error> {
        Ok(sqlx::query(concat!("SELECT ", rev_cols!(), " FROM recipe_revision WHERE image_id = ? AND revision = ?")).bind(image_id).bind(revision).fetch_optional(&self.pool).await?.as_ref().map(revision_from))
    }

    /// Mới nhất trước.
    pub async fn list_revisions(&self, image_id: &str) -> Result<Vec<RevisionRow>, sqlx::Error> {
        let rows = sqlx::query(concat!("SELECT ", rev_cols!(), " FROM recipe_revision WHERE image_id = ? ORDER BY revision DESC")).bind(image_id).fetch_all(&self.pool).await?;
        Ok(rows.iter().map(revision_from).collect())
    }

    /// Ghi revision mới có kiểm `base_revision` (FR-016): ảnh của người dùng và `ready`; revision mới nhất phải bằng `base_revision` (0 nếu chưa có).
    #[allow(clippy::too_many_arguments)]
    pub async fn put_revision(&self, user_id: &str, image_id: &str, base_revision: i64, recipe_json: &str, schema_version: i64, theme_id: Option<&str>, theme_version: Option<i64>, label: &str, mask_ev: Option<f64>, now: &str) -> Result<PutRevision, sqlx::Error> {
        let mut conn = begin_immediate(self).await?;
        let r: Result<PutRevision, sqlx::Error> = async {
            let Some(row) = sqlx::query("SELECT status FROM image WHERE id = ? AND user_id = ?").bind(image_id).bind(user_id).fetch_optional(&mut *conn).await? else {
                return Ok(PutRevision::NotFound);
            };
            if row.get::<String, _>("status") != "ready" {
                return Ok(PutRevision::NotReady);
            }
            let latest = sqlx::query(concat!("SELECT ", rev_cols!(), " FROM recipe_revision WHERE image_id = ? ORDER BY revision DESC LIMIT 1")).bind(image_id).fetch_optional(&mut *conn).await?.as_ref().map(revision_from);
            let current = latest.as_ref().map(|l| l.revision).unwrap_or(0);
            if current != base_revision {
                return Ok(PutRevision::Conflict(latest));
            }
            // `mask_ev`: giá trị truyền vào (khôi phục) hoặc kế thừa từ revision mới nhất (chỉnh tay)
            let mask_ev = mask_ev.or(latest.as_ref().and_then(|l| l.mask_ev));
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
            Ok(PutRevision::Ok(current + 1))
        }
        .await;
        match r {
            Ok(PutRevision::Ok(n)) => {
                end(conn, true).await?;
                Ok(PutRevision::Ok(n))
            }
            Ok(other) => {
                end(conn, false).await?;
                Ok(other)
            }
            Err(e) => {
                let _ = end(conn, false).await;
                Err(e)
            }
        }
    }

    /// Job `auto_edit` xong: ghi revision `auto` kế tiếp và job `done` trong một giao dịch; `result_json` được thêm trường `revision`.
    /// Trả số revision mới. Ảnh đã bị xóa thì lỗi khóa ngoại (nơi gọi bỏ qua).
    #[allow(clippy::too_many_arguments)]
    pub async fn finish_auto_edit_ok(&self, job_id: &str, image_id: &str, recipe_json: &str, schema_version: i64, theme_id: &str, theme_version: i64, result_json: &str, now: &str) -> Result<i64, sqlx::Error> {
        let mut conn = begin_immediate(self).await?;
        let r: Result<i64, sqlx::Error> = async {
            let current: i64 = sqlx::query("SELECT COALESCE(MAX(revision), 0) AS n FROM recipe_revision WHERE image_id = ?").bind(image_id).fetch_one(&mut *conn).await?.get("n");
            sqlx::query("INSERT INTO recipe_revision (image_id, revision, schema_version, recipe_json, theme_id, theme_version, label, created_at, mask_ev) VALUES (?, ?, ?, ?, ?, ?, 'auto', ?, ?)")
                .bind(image_id)
                .bind(current + 1)
                .bind(schema_version)
                .bind(recipe_json)
                .bind(theme_id)
                .bind(theme_version)
                .bind(now)
                // bind từ Rust để giữ đúng từng bit của f64 (đọc văn bản của SQLite có thể lệch 1 ulp)
                .bind(serde_json::from_str::<serde_json::Value>(result_json).ok().and_then(|v| v["analysis"]["exposure_ev"].as_f64()))
                .execute(&mut *conn)
                .await?;
            sqlx::query("UPDATE job SET status = 'done', finished_at = ?, error_code = NULL, result_json = json_set(?, '$.revision', ?) WHERE id = ?").bind(now).bind(result_json).bind(current + 1).bind(job_id).execute(&mut *conn).await?;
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

    /// Job `auto_edit` lỗi: chỉ job đổi trạng thái; ảnh vẫn `ready`.
    pub async fn finish_auto_edit_failed(&self, job_id: &str, code: &str, detail: &str, now: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE job SET status = 'failed', finished_at = ?, error_code = ?, result_json = json_object('message', ?) WHERE id = ?").bind(now).bind(code).bind(detail).bind(job_id).execute(&self.pool).await?;
        Ok(())
    }

    /// Xóa cứng bản ghi ảnh (và job theo khóa ngoại); trả dòng đã xóa để nơi gọi xóa tệp. Ảnh của người khác là `None`.
    pub async fn delete_image(&self, user_id: &str, image_id: &str) -> Result<Option<ImageRow>, sqlx::Error> {
        let mut conn = begin_immediate(self).await?;
        let r: Result<Option<ImageRow>, sqlx::Error> = async {
            let Some(row) = sqlx::query(concat!("SELECT ", img_cols!(), " FROM image WHERE id = ? AND user_id = ?")).bind(image_id).bind(user_id).fetch_optional(&mut *conn).await? else {
                return Ok(None);
            };
            let img = image_from(&row);
            sqlx::query("DELETE FROM job WHERE image_id = ?").bind(image_id).execute(&mut *conn).await?;
            sqlx::query("DELETE FROM image WHERE id = ?").bind(image_id).execute(&mut *conn).await?;
            Ok(Some(img))
        }
        .await;
        match r {
            Ok(v) => {
                end(conn, true).await?;
                Ok(v)
            }
            Err(e) => {
                let _ = end(conn, false).await;
                Err(e)
            }
        }
    }

    /// Job thuộc ảnh của người dùng.
    pub async fn get_job(&self, user_id: &str, job_id: &str) -> Result<Option<JobRow>, sqlx::Error> {
        let sql = "SELECT j.id, j.image_id, j.kind, j.status, j.attempt, j.error_code, j.created_at, j.started_at, j.finished_at, j.result_json FROM job j JOIN image i ON i.id = j.image_id WHERE j.id = ? AND i.user_id = ?";
        Ok(sqlx::query(sql).bind(job_id).bind(user_id).fetch_optional(&self.pool).await?.as_ref().map(job_from))
    }

    pub async fn count_jobs_with_status(&self, status: &str) -> Result<i64, sqlx::Error> {
        Ok(sqlx::query("SELECT COUNT(*) AS n FROM job WHERE status = ?").bind(status).fetch_one(&self.pool).await?.get("n"))
    }

    /// `result_json` của job (số đo ingest), cho test và công cụ kiểm tra.
    pub async fn job_result_json(&self, job_id: &str) -> Result<Option<String>, sqlx::Error> {
        Ok(sqlx::query("SELECT result_json FROM job WHERE id = ?").bind(job_id).fetch_optional(&self.pool).await?.and_then(|r| r.get("result_json")))
    }

    /// Job mới nhất của ảnh (theo `created_at` rồi rowid).
    pub async fn latest_job_id(&self, image_id: &str) -> Result<Option<String>, sqlx::Error> {
        Ok(sqlx::query("SELECT id FROM job WHERE image_id = ? ORDER BY created_at DESC, rowid DESC LIMIT 1").bind(image_id).fetch_optional(&self.pool).await?.map(|r| r.get("id")))
    }
}
