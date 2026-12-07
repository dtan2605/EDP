//! `GET /v1/library`: Thư viện hai tab (GĐ1d24, CR-009). Gộp ảnh theo lô ở máy chủ: mỗi ảnh thuộc đúng một mục
//! (lô mới nhất chứa nó, hoặc chính nó), mỗi mục nằm ở đúng một nhóm theo việc có ảnh đã chỉnh hay chưa.
//! Chỉ đọc dữ liệu của người dùng trong phiên (DEC-022); đây là endpoint đọc nên không cần `X-EDP-Request`.
use crate::error::ApiError;
use crate::images::image_json;
use crate::routes::{ActiveUser, AppState};
use crate::store_library::{LibraryBatch, LibraryGroup, LibraryItemRow};
use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub struct LibraryQuery {
    limit: Option<i64>,
    edited_cursor: Option<String>,
    fresh_cursor: Option<String>,
}

/// Tách con trỏ `<sort_key>_<group_key>`; `sort_key` là ISO-8601 giây (không có `_`), `group_key` là `b:<uuid>` hoặc `i:<uuid>`.
fn parse_cursor(s: &str) -> Result<(String, String), ApiError> {
    let bad = || ApiError::bad_request("BAD_QUERY", "cursor không hợp lệ");
    let (sort, key) = s.split_once('_').ok_or_else(bad)?;
    if crate::clock::parse(sort).is_none() {
        return Err(bad());
    }
    let id = key.strip_prefix("b:").or_else(|| key.strip_prefix("i:")).ok_or_else(bad)?;
    if uuid::Uuid::parse_str(id).is_err() {
        return Err(bad());
    }
    Ok((sort.to_owned(), key.to_owned()))
}

fn batch_json(b: &LibraryBatch) -> Value {
    json!({"id": b.id, "total": b.total, "done": b.done, "failed": b.failed, "status": b.status, "created_at": b.created_at})
}

fn item_json(it: &LibraryItemRow) -> Value {
    json!({
        "kind": if it.batch.is_some() { "batch" } else { "image" },
        "image": image_json(&it.image, None),
        "image_ids": it.image_ids,
        "batch": it.batch.as_ref().map(batch_json),
    })
}

fn group_json(g: LibraryGroup) -> Value {
    json!({
        "total_images": g.total_images,
        "total_items": g.total_items,
        "items": g.items.iter().map(item_json).collect::<Vec<_>>(),
        "next_cursor": g.next_cursor,
    })
}

pub async fn get_library(State(st): State<AppState>, ActiveUser(user): ActiveUser, Query(q): Query<LibraryQuery>) -> Result<Json<Value>, ApiError> {
    let limit = q.limit.unwrap_or(50).clamp(1, 100);
    let edited_cursor = match q.edited_cursor.as_deref() {
        None => None,
        Some(c) => Some(parse_cursor(c)?),
    };
    let fresh_cursor = match q.fresh_cursor.as_deref() {
        None => None,
        Some(c) => Some(parse_cursor(c)?),
    };
    let edited = st
        .store
        .list_library(&user.id, true, edited_cursor.as_ref().map(|(s, k)| (s.as_str(), k.as_str())), limit)
        .await?;
    let fresh = st
        .store
        .list_library(&user.id, false, fresh_cursor.as_ref().map(|(s, k)| (s.as_str(), k.as_str())), limit)
        .await?;
    Ok(Json(json!({"edited": group_json(edited), "fresh": group_json(fresh)})))
}
