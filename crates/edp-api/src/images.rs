//! Handler của thư viện ảnh (spec GĐ1d5b mục 4.5, 4.9, 4.10): tải lên, danh sách, xem, thử lại, xóa, proxy, thumbnail, job.
//! Mọi truy vấn lọc theo `user_id` của phiên; ảnh hay job của người khác trả 404 như không tồn tại (DEC-022).
use crate::clock::fmt;
use crate::error::ApiError;
use crate::routes::{ActiveUser, AppState};
use crate::store_images::{ImageRow, Inserted, NewImage, Retry};
use crate::storage;
use axum::extract::multipart::Field;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

fn file_err(filename: &str, code: &str, message: &str) -> Value {
    json!({"filename": filename, "error": {"code": code, "message": message}})
}

pub fn image_json(r: &ImageRow, job_id: Option<&str>) -> Value {
    let source = r.stored_name.rsplit('.').next().unwrap_or("raw");
    let mut v = json!({
        "id": r.id, "status": r.status, "filename": r.filename, "make": r.make, "model": r.model,
        "source": source,
        "width": r.width, "height": r.height, "size_bytes": r.size_bytes, "created_at": r.created_at,
        "revision": r.revision,
        "theme": r.theme_id.as_ref().map(|id| json!({"id": id, "version": r.theme_version})),
        "edited_at": r.edited_at, "edit_label": r.edit_label,
    });
    if r.status == "failed" {
        v["error"] = json!({"code": r.error_code, "message": r.error_detail});
    }
    if let Some(j) = job_id {
        v["job_id"] = json!(j);
    }
    v
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn remove_dir(p: &std::path::Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

// ----- tải lên -----

pub async fn upload(State(st): State<AppState>, ActiveUser(user): ActiveUser, mut mp: Multipart) -> Result<Response, ApiError> {
    let mut items: Vec<Value> = Vec::new();
    loop {
        let field = match mp.next_field().await {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(_) if items.is_empty() => return Err(ApiError::new(StatusCode::BAD_REQUEST, "UPLOAD_MALFORMED", "Yêu cầu tải lên không hợp lệ")),
            Err(_) => break,
        };
        if field.name() != Some("file") {
            continue;
        }
        let filename = storage::sanitize_filename(field.file_name().unwrap_or(""));
        items.push(receive_file(&st, &user, &filename, field).await);
    }
    if items.is_empty() {
        return Err(ApiError::bad_request("UPLOAD_EMPTY", "Không có tệp nào trong yêu cầu"));
    }
    Ok((StatusCode::ACCEPTED, Json(json!({"items": items}))).into_response())
}

/// Nhận một tệp: truyền dòng vào `tmp/`, kiểm kích thước, đầu tệp, hạn mức; rồi chuyển vào chỗ lưu và ghi nhận (spec mục 4.5).
async fn receive_file(st: &AppState, user: &crate::store::UserRow, filename: &str, mut field: Field<'_>) -> Value {
    let cfg = &st.config;
    let max = cfg.max_upload_bytes;
    let quota: Option<u64> = if user.is_admin { None } else { Some(user.quota_bytes.map(|q| q.max(0) as u64).unwrap_or(cfg.user_quota_bytes)) };
    let used = match st.store.used_bytes(&user.id).await {
        Ok(n) => n.max(0) as u64,
        Err(e) => {
            tracing::error!("không đọc được dung lượng đã dùng: {e}");
            return file_err(filename, "INTERNAL", "Lỗi máy chủ");
        }
    };
    let (limit, over_code, over_msg) = match quota {
        Some(q) if q.saturating_sub(used) < max => (q.saturating_sub(used), "QUOTA_EXCEEDED", "Vượt hạn mức dung lượng"),
        _ => (max, "UPLOAD_TOO_LARGE", "Tệp vượt kích thước tối đa"),
    };
    let tmp_dir = storage::tmp_dir(cfg);
    if tokio::fs::create_dir_all(&tmp_dir).await.is_err() {
        return file_err(filename, "STORAGE_FULL", "Không ghi được vào ổ lưu trữ");
    }
    let tmp_path = tmp_dir.join(format!("upload-{}", storage::random_hex()));
    let mut file = match tokio::fs::File::create(&tmp_path).await {
        Ok(f) => f,
        Err(_) => return file_err(filename, "STORAGE_FULL", "Không ghi được vào ổ lưu trữ"),
    };
    let discard = |p: &std::path::PathBuf| {
        let _ = std::fs::remove_file(p);
    };
    let (mut hasher, mut total, mut head, mut family) = (Sha256::new(), 0u64, Vec::with_capacity(storage::HEAD_BYTES), None::<&'static str>);
    loop {
        match field.chunk().await {
            Ok(Some(chunk)) => {
                total += chunk.len() as u64;
                if total > limit {
                    drop(file);
                    discard(&tmp_path);
                    return file_err(filename, over_code, over_msg);
                }
                if family.is_none() {
                    let take = chunk.len().min(storage::HEAD_BYTES - head.len());
                    head.extend_from_slice(&chunk[..take]);
                    if let Some(f) = storage::input_family(&head) {
                        family = Some(f);
                    } else if head.len() >= storage::HEAD_BYTES {
                        drop(file);
                        discard(&tmp_path);
                        return file_err(filename, "UPLOAD_UNSUPPORTED_FORMAT", "Không phải tệp RAW, PNG hoặc JPEG được hỗ trợ");
                    }
                }
                hasher.update(&chunk);
                if file.write_all(&chunk).await.is_err() {
                    drop(file);
                    discard(&tmp_path);
                    return file_err(filename, "STORAGE_FULL", "Không ghi được vào ổ lưu trữ");
                }
            }
            Ok(None) => break,
            Err(_) => {
                drop(file);
                discard(&tmp_path);
                return file_err(filename, "UPLOAD_ABORTED", "Tải lên bị ngắt giữa chừng");
            }
        }
    }
    let flushed = file.flush().await.is_ok();
    drop(file);
    let Some(family) = family.filter(|_| total > 0 && flushed) else {
        discard(&tmp_path);
        return file_err(filename, "UPLOAD_UNSUPPORTED_FORMAT", "Không phải tệp RAW, PNG hoặc JPEG được hỗ trợ");
    };
    let sha = hex(&hasher.finalize());
    let (image_id, job_id) = (uuid::Uuid::new_v4().to_string(), uuid::Uuid::new_v4().to_string());
    let stored_name = format!("{}.{}", storage::random_hex(), family);
    let final_path = storage::original_path(cfg, &user.id, &image_id, &stored_name);
    let dir = storage::image_dir(cfg, &user.id, &image_id);
    let moved = match final_path.parent() {
        Some(p) => std::fs::create_dir_all(p).and_then(|_| std::fs::rename(&tmp_path, &final_path)),
        None => Err(std::io::Error::other("đường dẫn không hợp lệ")),
    };
    if moved.is_err() {
        discard(&tmp_path);
        let _ = remove_dir(&dir);
        return file_err(filename, "STORAGE_FULL", "Không ghi được vào ổ lưu trữ");
    }
    let now = fmt(st.now());
    let new = NewImage { image_id: &image_id, job_id: &job_id, user_id: &user.id, filename, stored_name: &stored_name, sha256: &sha, size_bytes: total as i64, now: &now };
    match st.store.insert_image_with_job(&new, quota.map(|q| q.min(i64::MAX as u64) as i64)).await {
        Ok(Inserted::Ok) => {}
        Ok(Inserted::QuotaExceeded) => {
            let _ = remove_dir(&dir);
            return file_err(filename, "QUOTA_EXCEEDED", "Vượt hạn mức dung lượng");
        }
        Err(e) => {
            tracing::error!("không ghi nhận được ảnh: {e}");
            let _ = remove_dir(&dir);
            return file_err(filename, "INTERNAL", "Lỗi máy chủ");
        }
    }
    crate::routes::audit(&st, Some(&user.id), "upload", Some(&image_id)).await;
    st.notify.notify_one();
    match st.store.get_image(&user.id, &image_id).await {
        Ok(Some(row)) => json!({"filename": filename, "image": image_json(&row, Some(&job_id))}),
        _ => file_err(filename, "INTERNAL", "Lỗi máy chủ"),
    }
}

// ----- danh sách, xem -----

#[derive(Deserialize)]
pub struct ListQuery {
    cursor: Option<String>,
    limit: Option<i64>,
}

pub async fn list(State(st): State<AppState>, ActiveUser(user): ActiveUser, Query(q): Query<ListQuery>) -> Result<Json<Value>, ApiError> {
    let limit = q.limit.unwrap_or(50).clamp(1, 100);
    let cursor = match q.cursor.as_deref() {
        None => None,
        Some(c) => Some(c.split_once('_').ok_or_else(|| ApiError::bad_request("BAD_QUERY", "cursor không hợp lệ"))?),
    };
    let mut rows = st.store.list_images(&user.id, cursor, limit + 1).await?;
    let next = if rows.len() as i64 > limit {
        rows.truncate(limit as usize);
        rows.last().map(|r| format!("{}_{}", r.created_at, r.id))
    } else {
        None
    };
    let items: Vec<Value> = rows.iter().map(|r| image_json(r, None)).collect();
    Ok(Json(json!({"items": items, "next_cursor": next})))
}

pub async fn get_one(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<Json<Value>, ApiError> {
    let row = st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    let mut v = image_json(&row, None);
    // GĐ1d24 (CR-009 mục 2.5): lô mới nhất chứa ảnh, để giao diện có liên kết quay lại lô.
    v["batch"] = match st.store.latest_batch_of_image(&user.id, &id).await? {
        Some(b) => json!({"id": b.id, "total": b.total, "status": b.status}),
        None => Value::Null,
    };
    Ok(Json(v))
}

// ----- thử lại, xóa -----

pub async fn retry(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<Response, ApiError> {
    let job_id = uuid::Uuid::new_v4().to_string();
    match st.store.retry_image(&user.id, &id, &job_id, &fmt(st.now())).await? {
        Retry::NotFound => Err(ApiError::not_found()),
        Retry::NotFailed => Err(ApiError::new(StatusCode::CONFLICT, "RETRY_NOT_ALLOWED", "Chỉ thử lại được ảnh bị lỗi")),
        Retry::Ok => {
            st.notify.notify_one();
            let row = st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
            Ok((StatusCode::ACCEPTED, Json(image_json(&row, Some(&job_id)))).into_response())
        }
    }
}

/// Xóa cứng (FR-032): xóa bản ghi trước (trả lại dung lượng ngay, worker không lấy được nữa), hủy giải mã đang chạy và chờ nó dừng,
/// rồi xóa thư mục của ảnh (RAW gốc, proxy, thumbnail).
pub async fn delete(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    // GĐ1d5d (FR-032): mọi gói xuất có ảnh này bị xóa cả gói (ZIP có thể chứa ảnh), kể cả job đang chạy
    let mut export_jobs: Vec<String> = Vec::new();
    let mut dirs = Vec::new();
    for (eid, uid) in st.store.exports_of_image(&id).await? {
        export_jobs.extend(st.store.export_job_ids(&eid).await?);
        st.store.delete_export(&eid).await?;
        dirs.push(storage::export_dir(&st.config, &uid, &eid));
    }
    let img = st.store.delete_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    crate::queue::cancel_and_wait(&st, &export_jobs, Some(&img.id)).await;
    dirs.push(storage::image_dir(&st.config, &user.id, &img.id));
    let removed = tokio::task::spawn_blocking(move || dirs.iter().try_for_each(|d| remove_dir(d))).await;
    if !matches!(removed, Ok(Ok(()))) {
        tracing::error!(image_id = %img.id, "không xóa hết thư mục của ảnh");
        return Err(ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "DELETE_INCOMPLETE", "Đã xóa bản ghi nhưng chưa xóa hết tệp"));
    }
    crate::routes::audit(&st, Some(&user.id), "delete", Some(&img.id)).await;
    Ok(StatusCode::NO_CONTENT)
}

// ----- proxy, thumbnail, job -----

pub(crate) async fn serve_file(st: &AppState, user_id: &str, id: &str, which: &str, content_type: &'static str) -> Result<Response, ApiError> {
    let img = st.store.get_image(user_id, id).await?.ok_or_else(ApiError::not_found)?;
    if img.status != "ready" {
        return Err(ApiError::new(StatusCode::CONFLICT, "IMAGE_NOT_READY", "Ảnh chưa xử lý xong"));
    }
    let path = if which == "proxy" { storage::proxy_path(&st.config, user_id, id) } else { storage::thumb_path(&st.config, user_id, id) };
    let bytes = tokio::fs::read(&path).await.map_err(|e| {
        tracing::error!(image_id = %id, "không đọc được tệp {which}: {:?}", e.kind());
        ApiError::internal()
    })?;
    Ok(([(header::CONTENT_TYPE, content_type), (header::CACHE_CONTROL, "private, no-store")], bytes).into_response())
}

#[derive(Deserialize)]
pub struct ProxyQuery {
    /// `1`: proxy đã áp các thao tác xóa vật thể của Recipe mới nhất (GĐ1d15); vắng hoặc khác thì như cũ.
    heal: Option<String>,
}

pub async fn proxy(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Query(q): Query<ProxyQuery>, headers: axum::http::HeaderMap) -> Result<Response, ApiError> {
    if q.heal.as_deref() == Some("1") {
        return crate::heal::proxy_healed(&st, &user.id, &id, &headers).await;
    }
    serve_file(&st, &user.id, &id, "proxy", "application/octet-stream").await
}

pub async fn thumbnail(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<Response, ApiError> {
    serve_file(&st, &user.id, &id, "thumbnail", "image/webp").await
}

pub async fn job(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<Json<Value>, ApiError> {
    let j = st.store.get_job(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    Ok(Json(json!({
        "id": j.id, "image_id": j.image_id, "kind": j.kind, "status": j.status, "attempt": j.attempt,
        "error_code": j.error_code, "created_at": j.created_at, "started_at": j.started_at, "finished_at": j.finished_at,
        "result": j.result_json.as_deref().and_then(|s| serde_json::from_str::<Value>(s).ok()),
    })))
}
