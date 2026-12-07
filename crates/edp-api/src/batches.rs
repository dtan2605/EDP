//! Handler lô xử lý riêng từng ảnh (GĐ1d19, spec mục 4): tạo, xem, hủy, chạy lại một ảnh. Mọi truy vấn lọc theo `user_id` của phiên;
//! lô của người khác trả 404 như không tồn tại (DEC-022). Việc chạy lô nằm ở `batch_run` (Task 2).
use crate::ai_edit::clean_command;
use crate::clock::fmt;
use crate::error::ApiError;
use crate::intent::looks_like_injection;
use crate::routes::{ActiveUser, AppState};
use crate::store_batches::{BatchItemRow, BatchRow, CancelBatch, NewBatch, MAX_BATCH_IMAGES};
use crate::themes::resolve_theme;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashSet;

/// Số lô gần nhất trả trong danh sách.
const LIST_LIMIT: i64 = 20;

/// Lô đã kiểm: chủ đề và câu đã chuẩn hóa (câu đã làm sạch).
struct Checked {
    theme_id: Option<String>,
    theme_version: Option<i64>,
    command: Option<String>,
}

fn nonblank(s: Option<String>) -> Option<String> {
    s.filter(|v| !v.trim().is_empty())
}

fn invalid(problems: Vec<Value>) -> ApiError {
    ApiError::bad_request("BATCH_INVALID", "Lô không hợp lệ").with_extra(json!({"problems": problems}))
}

/// Kiểm lô theo spec mục 4. Mọi lỗi gom vào `problems` (trừ số lượng ảnh: dừng ngay để không truy vấn hàng loạt).
async fn check(st: &AppState, user_id: &str, image_ids: &[String], theme_id: Option<&str>, command: Option<&str>) -> Result<Checked, ApiError> {
    if image_ids.is_empty() || image_ids.len() > MAX_BATCH_IMAGES {
        return Err(invalid(vec![json!({"code": "BATCH_COUNT"})]));
    }
    let mut problems: Vec<Value> = Vec::new();
    let mut seen = HashSet::new();
    for id in image_ids {
        if !seen.insert(id.as_str()) {
            problems.push(json!({"code": "BATCH_DUPLICATE", "image_id": id}));
        }
    }
    for id in image_ids {
        match st.store.get_image(user_id, id).await? {
            // ảnh của người khác cũng báo không tìm thấy (DEC-022)
            None => problems.push(json!({"code": "IMAGE_NOT_FOUND", "image_id": id})),
            Some(img) if img.status != "ready" => problems.push(json!({"code": "IMAGE_NOT_READY", "image_id": id})),
            Some(_) => {}
        }
    }
    if theme_id.is_none() && command.is_none() {
        problems.push(json!({"code": "BATCH_NO_ACTION"}));
    }
    let (theme_id, theme_version) = match theme_id {
        Some(t) => match resolve_theme(st, user_id, t).await? {
            Some(th) => (Some(t.to_string()), Some(i64::from(th.version))),
            None => {
                problems.push(json!({"code": "THEME_NOT_FOUND"}));
                (None, None)
            }
        },
        None => (None, None),
    };
    let command = match command {
        Some(raw) => match clean_command(raw) {
            Ok(c) if looks_like_injection(&c) => {
                problems.push(json!({"code": "COMMAND_INJECTION"}));
                None
            }
            // câu hỏi không phải lệnh chỉnh ảnh (GĐ1d19): chặn ở đây, không để lô chạy mô hình rồi đổi ảnh
            Ok(c) if crate::ai_plan::is_question(&c) => {
                problems.push(json!({"code": "COMMAND_QUESTION"}));
                None
            }
            Ok(c) => Some(c),
            Err(_) => {
                problems.push(json!({"code": "COMMAND_INVALID"}));
                None
            }
        },
        None => None,
    };
    if !problems.is_empty() {
        return Err(invalid(problems));
    }
    Ok(Checked { theme_id, theme_version, command })
}

/// Ghi lô và trả `batch_id`. Dùng chung cho tạo lô và chạy lại một ảnh.
async fn insert(st: &AppState, user_id: &str, c: &Checked, image_ids: &[String]) -> Result<String, ApiError> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = fmt(st.now());
    let nb = NewBatch { id: &id, user_id, theme_id: c.theme_id.as_deref(), theme_version: c.theme_version, command: c.command.as_deref(), created_at: &now };
    st.store.create_batch(&nb, image_ids).await?;
    Ok(id)
}

#[derive(Deserialize)]
pub struct CreateBody {
    #[serde(default)]
    image_ids: Vec<String>,
    theme_id: Option<String>,
    command: Option<String>,
}

/// `POST /v1/batches`: 202 `{batch_id}`; trạng thái ban đầu `queued`.
pub async fn create(State(st): State<AppState>, ActiveUser(user): ActiveUser, Json(b): Json<CreateBody>) -> Result<Response, ApiError> {
    let theme_id = nonblank(b.theme_id);
    let command = nonblank(b.command);
    let c = check(&st, &user.id, &b.image_ids, theme_id.as_deref(), command.as_deref()).await?;
    let batch_id = insert(&st, &user.id, &c, &b.image_ids).await?;
    Ok((StatusCode::ACCEPTED, Json(json!({"batch_id": batch_id}))).into_response())
}

fn summary(b: &BatchRow) -> Value {
    json!({
        "id": b.id, "status": b.status, "theme_id": b.theme_id, "theme_version": b.theme_version, "command": b.command,
        "total": b.total, "done": b.done, "failed": b.failed, "created_at": b.created_at, "finished_at": b.finished_at,
    })
}

fn item_json(i: &BatchItemRow) -> Value {
    json!({
        "image_id": i.image_id, "filename": i.filename, "position": i.position, "status": i.status, "revision": i.revision,
        "error_code": i.error_code, "error_detail": i.error_detail,
        "report": i.report_json.as_deref().and_then(|s| serde_json::from_str::<Value>(s).ok()),
    })
}

async fn detail(st: &AppState, b: &BatchRow) -> Result<Value, ApiError> {
    let items = st.store.batch_items(&b.id).await?;
    let mut v = summary(b);
    v["items"] = Value::Array(items.iter().map(item_json).collect());
    Ok(v)
}

/// `GET /v1/batches`: 20 lô gần nhất của người dùng, mới nhất trước.
pub async fn list(State(st): State<AppState>, ActiveUser(user): ActiveUser) -> Result<Json<Value>, ApiError> {
    let rows = st.store.list_batches(&user.id, LIST_LIMIT).await?;
    Ok(Json(json!({"items": rows.iter().map(summary).collect::<Vec<_>>()})))
}

/// `GET /v1/batches/{id}`: lô, từng mục và `report` của mục.
pub async fn get_one(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<Json<Value>, ApiError> {
    let b = st.store.get_batch(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    Ok(Json(detail(&st, &b).await?))
}

/// `POST /v1/batches/{id}/cancel`: lô `queued` hoặc `running` thành `cancelled`, mục `queued` thành `skipped`; lô đã kết thúc thì 409.
pub async fn cancel(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<Json<Value>, ApiError> {
    match st.store.cancel_batch(&user.id, &id, &fmt(st.now())).await? {
        CancelBatch::NotFound => Err(ApiError::not_found()),
        CancelBatch::Finished => Err(ApiError::new(StatusCode::CONFLICT, "BATCH_FINISHED", "Lô đã xong hoặc đã hủy")),
        CancelBatch::Cancelled => {
            let b = st.store.get_batch(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
            Ok(Json(detail(&st, &b).await?))
        }
    }
}

/// `POST /v1/batches/{id}/items/{image_id}/retry`: lô mới một ảnh, cùng chủ đề và câu của lô gốc; chỉ khi mục `done` hoặc `failed`. 202 `{batch_id}`.
pub async fn retry(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path((id, image_id)): Path<(String, String)>) -> Result<Response, ApiError> {
    let b = st.store.get_batch(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    let item = st.store.get_batch_item(&b.id, &image_id).await?.ok_or_else(ApiError::not_found)?;
    if !matches!(item.status.as_str(), "done" | "failed") {
        return Err(ApiError::new(StatusCode::CONFLICT, "ITEM_NOT_RETRYABLE", "Chỉ chạy lại được mục đã xong hoặc lỗi"));
    }
    let ids = [image_id];
    let c = check(&st, &user.id, &ids, b.theme_id.as_deref(), b.command.as_deref()).await?;
    let batch_id = insert(&st, &user.id, &c, &ids).await?;
    Ok((StatusCode::ACCEPTED, Json(json!({"batch_id": batch_id}))).into_response())
}
