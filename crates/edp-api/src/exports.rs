//! Handler của xuất file (spec GĐ1d5d mục 4.6): tạo gói xuất, danh sách, trạng thái, tải về. Mọi truy vấn lọc theo `user_id` của phiên;
//! gói của người khác trả 404 như không tồn tại (DEC-022). Tải về chỉ bằng cookie phiên, không có URL ký.
use crate::clock::{fmt, parse};
use crate::error::ApiError;
use crate::export::{self, ExportBody, ExportConfig};
use crate::routes::{ActiveUser, AppState};
use crate::store_exports::{ExportRow, ItemRow, StartExport};
use axum::body::{Body, Bytes};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::io::AsyncReadExt;

fn files_of(i: &ItemRow) -> Value {
    i.files_json.as_deref().and_then(|s| serde_json::from_str::<Value>(s).ok()).unwrap_or(Value::Null)
}

fn item_json(i: &ItemRow) -> Value {
    json!({
        "image_id": i.image_id,
        "filename": i.filename,
        "recipe_revision": i.recipe_revision,
        "status": i.status,
        "error": i.error_code.as_ref().map(|c| json!({"code": c, "message": export::message(c)})),
        "files": files_of(i),
        "report": i.report_json.as_deref().and_then(|s| serde_json::from_str::<Value>(s).ok()),
    })
}

fn summary_json(e: &ExportRow) -> Value {
    json!({
        "id": e.id, "status": e.status, "created_at": e.created_at, "expires_at": e.expires_at, "finished_at": e.finished_at,
        "file_name": e.file_name, "size_bytes": e.size_bytes, "image_count": e.image_count,
        "config": serde_json::from_str::<Value>(&e.config_json).unwrap_or(Value::Null),
    })
}

fn gpu_unavailable() -> ApiError {
    ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "GPU_UNAVAILABLE", "Không dùng được GPU để xuất")
}

pub async fn create(State(st): State<AppState>, ActiveUser(user): ActiveUser, Json(b): Json<ExportBody>) -> Result<Response, ApiError> {
    let ec: ExportConfig = export::validate(&b)?;
    if !st.gpu_state().ok {
        return Err(gpu_unavailable());
    }
    let export_id = uuid::Uuid::new_v4().to_string();
    let now = st.now();
    let expires = fmt(now + time::Duration::seconds(st.config.export_ttl_seconds));
    let config_json = serde_json::to_string(&ec).map_err(|_| ApiError::internal())?;
    match st.store.start_export(&user.id, &export_id, &b.image_ids, &config_json, &expires, &fmt(now)).await? {
        StartExport::NotFound => Err(ApiError::not_found()),
        StartExport::Problems(p) => {
            let code = if p.iter().any(|(_, c)| *c == "IMAGE_NOT_READY") { "IMAGE_NOT_READY" } else { "NO_RECIPE" };
            let msg = if code == "IMAGE_NOT_READY" { "Có ảnh chưa xử lý xong" } else { "Có ảnh chưa có Recipe (chạy auto-edit hoặc lưu Recipe trước)" };
            let items: Vec<Value> = p.iter().map(|(id, c)| json!({"image_id": id, "code": c})).collect();
            Err(export::conflict(code, msg).with_extra(json!({"items": items})))
        }
        StartExport::Started(items) => {
            for _ in 0..items.len().min(8) {
                st.notify.notify_one();
            }
            let items: Vec<Value> = items.iter().map(|(i, j)| json!({"image_id": i, "job_id": j})).collect();
            Ok((StatusCode::ACCEPTED, Json(json!({"export_id": export_id, "status": "running", "expires_at": expires, "items": items}))).into_response())
        }
    }
}

#[derive(Deserialize)]
pub struct ListQuery {
    limit: Option<i64>,
}

pub async fn list(State(st): State<AppState>, ActiveUser(user): ActiveUser, Query(q): Query<ListQuery>) -> Result<Json<Value>, ApiError> {
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let rows = st.store.list_exports(&user.id, limit).await?;
    Ok(Json(json!({"items": rows.iter().map(summary_json).collect::<Vec<_>>()})))
}

pub async fn get_one(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<Json<Value>, ApiError> {
    let e = st.store.get_export(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    let items = st.store.export_items(&e.id).await?;
    let count = |s: &str| items.iter().filter(|i| i.status == s).count();
    let mut v = summary_json(&e);
    v["progress"] = json!({"done": count("done"), "failed": count("failed"), "total": items.len()});
    v["items"] = Value::Array(items.iter().map(item_json).collect());
    if matches!(e.status.as_str(), "done" | "partial") {
        v["download_url"] = json!(format!("/v1/exports/{}/download", e.id));
    }
    Ok(Json(v))
}

/// Truyền tệp từng khúc 256 KiB qua kênh có đệm (bộ nhớ không phụ thuộc kích thước tệp); khách ngắt kết nối thì dừng đọc.
fn stream_file(path: std::path::PathBuf) -> Body {
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<Bytes, std::io::Error>>(4);
    tokio::spawn(async move {
        let mut f = match tokio::fs::File::open(&path).await {
            Ok(f) => f,
            Err(e) => {
                let _ = tx.send(Err(e)).await;
                return;
            }
        };
        loop {
            let mut buf = vec![0u8; 256 * 1024];
            match f.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    buf.truncate(n);
                    if tx.send(Ok(Bytes::from(buf))).await.is_err() {
                        break;
                    }
                }
                Err(e) => {
                    let _ = tx.send(Err(e)).await;
                    break;
                }
            }
        }
    });
    Body::from_stream(tokio_stream::wrappers::ReceiverStream::new(rx))
}

/// `Content-Disposition: attachment` với tên đã làm sạch: `filename` ASCII (ký tự khác thành `_`) và `filename*` UTF-8 phần trăm.
fn disposition(name: &str) -> HeaderValue {
    let ascii: String = name.chars().map(|c| if c.is_ascii_graphic() && !matches!(c, '"' | '\\' | ';' | '%') || c == ' ' { c } else { '_' }).collect();
    let mut enc = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_') {
            enc.push(b as char);
        } else {
            enc.push_str(&format!("%{b:02X}"));
        }
    }
    HeaderValue::from_str(&format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{enc}")).unwrap_or_else(|_| HeaderValue::from_static("attachment"))
}

pub async fn download(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<Response, ApiError> {
    let e = st.store.get_export(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    let expired = e.status == "expired" || parse(&e.expires_at).is_some_and(|t| t < st.now());
    if expired {
        return Err(ApiError::new(StatusCode::GONE, "EXPORT_EXPIRED", "Tệp xuất đã hết hạn; hãy xuất lại"));
    }
    match e.status.as_str() {
        "running" | "packing" => return Err(export::conflict("EXPORT_NOT_READY", "Gói xuất chưa xong")),
        "failed" => return Err(export::conflict("EXPORT_FAILED", "Không có tệp nào xuất được")),
        _ => {}
    }
    let name = e.file_name.clone().ok_or_else(ApiError::internal)?;
    let items = st.store.export_items(&e.id).await?;
    let path = export::download_path(&st.config, &user.id, &e.id, &name, &items).ok_or_else(|| {
        tracing::error!(export_id = %e.id, "không thấy tệp của gói xuất");
        ApiError::internal()
    })?;
    let len = tokio::fs::metadata(&path).await.map_err(|_| ApiError::internal())?.len();
    let mut resp = Response::new(stream_file(path));
    let h = resp.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(export::content_type(&name)));
    h.insert(header::CONTENT_LENGTH, HeaderValue::from(len));
    h.insert(header::CONTENT_DISPOSITION, disposition(&name));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    Ok(resp)
}
