//! Handler của chủ đề, auto-edit và Recipe có revision (spec GĐ1d5c mục 4.4 đến 4.6). Mọi truy vấn lọc theo `user_id` của phiên;
//! ảnh hay job của người khác trả 404 như không tồn tại (DEC-022).
use crate::clock::fmt;
use crate::error::ApiError;
use crate::routes::{ActiveUser, AppState};
use crate::store_images::{AutoEditStart, PutRevision, RevisionRow};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use edp_core::Recipe;
use serde::Deserialize;
use serde_json::{json, Value};

fn theme_json(r: &RevisionRow) -> Value {
    match &r.theme_id {
        Some(id) => json!({"id": id, "version": r.theme_version}),
        None => Value::Null,
    }
}

/// `{revision, recipe, label, theme, created_at}`; `None` là revision 0 (chưa có Recipe: Recipe rỗng hợp lệ).
fn envelope(r: Option<&RevisionRow>) -> Value {
    match r {
        Some(r) => json!({
            "revision": r.revision,
            "recipe": serde_json::from_str::<Value>(&r.recipe_json).unwrap_or(Value::Null),
            "label": r.label,
            "theme": theme_json(r),
            "created_at": r.created_at,
        }),
        None => json!({
            "revision": 0,
            "recipe": Recipe::from_json("{}").ok().and_then(|r| serde_json::to_value(r).ok()).unwrap_or(Value::Null),
            "label": Value::Null,
            "theme": Value::Null,
            "created_at": Value::Null,
        }),
    }
}

// ----- auto-edit -----

#[derive(Deserialize)]
pub struct AutoEditBody {
    theme_id: String,
    #[serde(default)]
    force: bool,
}

pub async fn auto_edit(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Json(b): Json<AutoEditBody>) -> Result<Response, ApiError> {
    st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    let theme = crate::themes::resolve_theme(&st, &user.id, &b.theme_id).await?.ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "THEME_NOT_FOUND", "Không có chủ đề này"))?;
    if st.skin.is_none() {
        return Err(ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "MODEL_UNAVAILABLE", "Mô hình mặt nạ chưa được nạp"));
    }
    let job_id = uuid::Uuid::new_v4().to_string();
    match st.store.start_auto_edit(&user.id, &id, &job_id, &theme.id, theme.version as i64, b.force, &fmt(st.now())).await? {
        AutoEditStart::NotFound => Err(ApiError::not_found()),
        AutoEditStart::NotReady => Err(ApiError::new(StatusCode::CONFLICT, "IMAGE_NOT_READY", "Ảnh chưa xử lý xong")),
        AutoEditStart::InProgress => Err(ApiError::new(StatusCode::CONFLICT, "AUTO_EDIT_IN_PROGRESS", "Ảnh đang được auto-edit")),
        AutoEditStart::HasManualEdits(rev) => {
            Err(ApiError::new(StatusCode::CONFLICT, "RECIPE_HAS_MANUAL_EDITS", "Ảnh đã có chỉnh sửa tay; đặt force để áp lại chủ đề").with_extra(json!({"current_revision": rev})))
        }
        AutoEditStart::Ok => {
            st.notify.notify_one();
            Ok((StatusCode::ACCEPTED, Json(json!({"job_id": job_id, "image_id": id, "theme_id": theme.id, "theme_version": theme.version}))).into_response())
        }
    }
}

// ----- Recipe -----

#[derive(Deserialize)]
pub struct RecipeQuery {
    revision: Option<i64>,
}

pub async fn get_recipe(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Query(q): Query<RecipeQuery>) -> Result<Json<Value>, ApiError> {
    st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    let rev = match q.revision {
        None => st.store.latest_revision(&id).await?,
        Some(0) => None,
        Some(n) => Some(st.store.get_revision(&id, n).await?.ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "REVISION_NOT_FOUND", "Không có revision này"))?),
    };
    Ok(Json(envelope(rev.as_ref())))
}

fn invalid(detail: String) -> ApiError {
    ApiError::bad_request("RECIPE_INVALID", "Recipe không hợp lệ").with_extra(json!({"detail": detail.chars().take(200).collect::<String>()}))
}

/// Chép các trường do người dùng đặt (`geometry`, `heal`) từ Recipe cũ sang Recipe mới do chủ đề sinh, nếu Recipe mới chưa có (GĐ1d22).
/// Không đọc được JSON thì trả nguyên `new_json`.
pub fn carry_user_edits(new_json: &str, old_json: &str) -> String {
    let (Ok(mut new), Ok(old)) = (serde_json::from_str::<Value>(new_json), serde_json::from_str::<Value>(old_json)) else {
        return new_json.to_string();
    };
    let (Some(nm), Some(om)) = (new.as_object_mut(), old.as_object()) else {
        return new_json.to_string();
    };
    for k in ["geometry", "heal"] {
        if !nm.contains_key(k) {
            if let Some(v) = om.get(k) {
                nm.insert(k.to_string(), v.clone());
            }
        }
    }
    serde_json::to_string(&new).unwrap_or_else(|_| new_json.to_string())
}

#[cfg(test)]
mod carry_tests {
    use super::carry_user_edits;

    #[test]
    fn carries_geometry_and_heal_only_when_new_lacks_them() {
        let old = r#"{"version":1,"geometry":{"rotate90":1,"angle":2.5},"heal":[{"id":"a","method":"smooth","strokes":[{"mode":"add","radius":10,"pts":[1,1]}]}],"tone":{"contrast":9}}"#;
        let new = r#"{"version":1,"tone":{"contrast":40}}"#;
        let out: serde_json::Value = serde_json::from_str(&carry_user_edits(new, old)).unwrap();
        assert_eq!(out["geometry"]["rotate90"], 1);
        assert_eq!(out["heal"][0]["id"], "a");
        assert_eq!(out["tone"]["contrast"], 40, "không ghi đè tone của chủ đề");
        // Recipe mới đã có geometry thì giữ của nó
        let new2 = r#"{"version":1,"geometry":{"rotate90":3,"angle":0}}"#;
        let out2: serde_json::Value = serde_json::from_str(&carry_user_edits(new2, old)).unwrap();
        assert_eq!(out2["geometry"]["rotate90"], 3);
        // Không có gì để chép: không thêm khóa
        let out3: serde_json::Value = serde_json::from_str(&carry_user_edits(new, r#"{"version":1}"#)).unwrap();
        assert!(out3.get("geometry").is_none() && out3.get("heal").is_none());
    }
}

/// Kết quả ghi revision thành phản hồi; xung đột trả 409 kèm bản mới nhất (FR-016, AC-02).
fn put_result(r: PutRevision, body: impl FnOnce(i64) -> Value) -> Result<Response, ApiError> {
    match r {
        PutRevision::Ok(rev) => Ok((StatusCode::OK, Json(body(rev))).into_response()),
        PutRevision::NotFound => Err(ApiError::not_found()),
        PutRevision::NotReady => Err(ApiError::new(StatusCode::CONFLICT, "IMAGE_NOT_READY", "Ảnh chưa xử lý xong")),
        PutRevision::Conflict(latest) => Err(ApiError::new(StatusCode::CONFLICT, "REVISION_CONFLICT", "Recipe đã có revision mới hơn").with_extra(json!({"current": envelope(latest.as_ref())}))),
    }
}

#[derive(Deserialize)]
pub struct PutBody {
    base_revision: i64,
    recipe: Value,
}

pub async fn put_recipe(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Json(b): Json<PutBody>) -> Result<Response, ApiError> {
    st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    if b.base_revision < 0 {
        return Err(invalid("base_revision phải không âm".into()));
    }
    let mut recipe: Recipe = serde_json::from_value(b.recipe).map_err(|e| invalid(e.to_string()))?;
    // FR-014 AC-02: vượt khoảng thì kẹp về biên (báo `clamped`), rồi kiểm cấu trúc
    let clamped = recipe.clamp_to_ranges();
    recipe.validate().map_err(invalid)?;
    let json_text = serde_json::to_string(&recipe).map_err(|e| invalid(e.to_string()))?;
    let (tid, tver) = match &recipe.theme {
        Some(t) => (Some(t.id.as_str()), Some(t.version as i64)),
        None => (None, None),
    };
    let r = st.store.put_revision(&user.id, &id, b.base_revision, &json_text, recipe.version as i64, tid, tver, "manual", None, &fmt(st.now())).await?;
    let value = serde_json::to_value(&recipe).unwrap_or(Value::Null);
    put_result(r, |rev| json!({"revision": rev, "recipe": value, "clamped": clamped}))
}

pub async fn history(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<Json<Value>, ApiError> {
    st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    let items: Vec<Value> = st
        .store
        .list_revisions(&id)
        .await?
        .iter()
        .map(|r| json!({"revision": r.revision, "label": r.label, "theme_id": r.theme_id, "theme_version": r.theme_version, "created_at": r.created_at}))
        .collect();
    Ok(Json(Value::Array(items)))
}

#[derive(Deserialize)]
pub struct RestoreBody {
    revision: i64,
    base_revision: i64,
}

/// Khôi phục: tạo revision MỚI sao chép nội dung revision cũ; không xóa lịch sử (FR-016 AC-01, FR-012 AC-02).
pub async fn restore(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Json(b): Json<RestoreBody>) -> Result<Response, ApiError> {
    st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    if b.base_revision < 0 {
        return Err(invalid("base_revision phải không âm".into()));
    }
    let old = st.store.get_revision(&id, b.revision).await?.ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "REVISION_NOT_FOUND", "Không có revision này"))?;
    let label = format!("restore:{}", old.revision);
    let r = st.store.put_revision(&user.id, &id, b.base_revision, &old.recipe_json, old.schema_version, old.theme_id.as_deref(), old.theme_version, &label, old.mask_ev, &fmt(st.now())).await?;
    let value = serde_json::from_str::<Value>(&old.recipe_json).unwrap_or(Value::Null);
    put_result(r, |rev| json!({"revision": rev, "recipe": value, "label": label, "restored_from": old.revision}))
}
