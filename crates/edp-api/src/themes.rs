//! Chủ đề cá nhân ở tầng API (GĐ1d7a): danh sách hợp nhất, tạo, sửa, xóa, và `resolve_theme` thay chỗ tra `st.themes`.
use crate::clock::fmt;
use crate::error::ApiError;
use crate::routes::{ActiveUser, AppState};
use crate::store_themes::{InsertTheme, PersonalThemeRow, UpdateTheme};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use edp_core::Recipe;
use edp_theme::{global_part, personal_theme, Theme};
use serde::Deserialize;
use serde_json::{json, Value};

pub const PERSONAL_PREFIX: &str = "my-";

fn name_invalid() -> ApiError {
    ApiError::bad_request("THEME_NAME_INVALID", "Tên chủ đề phải từ 1 đến 60 ký tự, không có ký tự điều khiển")
}

fn not_found() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "THEME_NOT_FOUND", "Không có chủ đề này")
}

fn invalid(detail: String) -> ApiError {
    ApiError::bad_request("RECIPE_INVALID", "Recipe không hợp lệ").with_extra(json!({"detail": detail.chars().take(200).collect::<String>()}))
}

/// Cắt khoảng trắng hai đầu, kiểm 1 đến 60 ký tự và không ký tự điều khiển. Trả (tên, khóa so trùng không phân biệt hoa thường).
pub fn clean_name(raw: &str) -> Result<(String, String), ApiError> {
    let n = raw.trim();
    let len = n.chars().count();
    if len == 0 || len > 60 || n.chars().any(char::is_control) {
        return Err(name_invalid());
    }
    Ok((n.to_string(), n.to_lowercase()))
}

fn theme_of(row: &PersonalThemeRow) -> Result<Theme, ApiError> {
    let recipe = Recipe::from_json(&row.recipe_json).map_err(|e| {
        tracing::error!(theme_id = %row.id, "Recipe chủ đề cá nhân hỏng: {e}");
        ApiError::internal()
    })?;
    personal_theme(&row.id, row.version as u32, &row.name, &recipe, row.exposure_offset).map_err(|e| {
        tracing::error!(theme_id = %row.id, "không dựng được chủ đề cá nhân: {e}");
        ApiError::internal()
    })
}

/// Chủ đề có sẵn trước, rồi chủ đề cá nhân của chính `user_id`; không thấy (kể cả của người khác) thì `None`.
pub async fn resolve_theme(st: &AppState, user_id: &str, theme_id: &str) -> Result<Option<Theme>, ApiError> {
    if let Some(t) = st.themes.iter().find(|t| t.id == theme_id) {
        return Ok(Some(t.clone()));
    }
    if !theme_id.starts_with(PERSONAL_PREFIX) {
        return Ok(None);
    }
    match st.store.get_personal_theme(user_id, theme_id).await? {
        Some(row) => Ok(Some(theme_of(&row)?)),
        None => Ok(None),
    }
}

fn item(row: &PersonalThemeRow) -> Value {
    json!({"id": row.id, "version": row.version, "name": {"en": row.name, "vi": row.name}, "kind": "personal", "exposure_offset": row.exposure_offset})
}

/// Độ lệch phơi sáng (EV) của chủ đề cá nhân: hữu hạn và trong [−2, +2] (GĐ1d7b).
fn check_offset(v: f64) -> Result<f64, ApiError> {
    if v.is_finite() && v.abs() <= 2.0 {
        Ok(v)
    } else {
        Err(ApiError::bad_request("THEME_OFFSET_INVALID", "exposure_offset phải là số trong khoảng −2 đến +2"))
    }
}

/// Đọc, kẹp biên, kiểm schema như `PUT /recipe`, rồi lấy phần toàn cục và thử dựng thành chủ đề. Trả (JSON đã lưu, phần đã bỏ).
fn prepare(recipe: Value) -> Result<(String, Vec<&'static str>), ApiError> {
    let mut r: Recipe = serde_json::from_value(recipe).map_err(|e| invalid(e.to_string()))?;
    r.clamp_to_ranges();
    r.validate().map_err(invalid)?;
    let (g, dropped) = global_part(&r);
    personal_theme("my-check", 1, "check", &g, 0.0).map_err(invalid)?;
    Ok((serde_json::to_string(&g).map_err(|e| invalid(e.to_string()))?, dropped))
}

pub async fn list(State(st): State<AppState>, ActiveUser(user): ActiveUser) -> Result<Json<Value>, ApiError> {
    let mut items: Vec<Value> = st.themes.iter().map(|t| json!({"id": t.id, "version": t.version, "name": {"en": t.name.en, "vi": t.name.vi}, "kind": "builtin"})).collect();
    items.extend(st.store.list_personal_themes(&user.id).await?.iter().map(item));
    Ok(Json(Value::Array(items)))
}

#[derive(Deserialize)]
pub struct CreateBody {
    name: String,
    recipe: Value,
    exposure_offset: Option<f64>,
}

pub async fn create(State(st): State<AppState>, ActiveUser(user): ActiveUser, Json(b): Json<CreateBody>) -> Result<Response, ApiError> {
    let (name, key) = clean_name(&b.name)?;
    let exposure_offset = check_offset(b.exposure_offset.unwrap_or(0.0))?;
    let (recipe_json, dropped) = prepare(b.recipe)?;
    let now = fmt(st.now());
    let row = PersonalThemeRow { id: format!("{PERSONAL_PREFIX}{}", uuid::Uuid::new_v4().simple()), user_id: user.id.clone(), name, version: 1, recipe_json, exposure_offset, created_at: now.clone(), updated_at: now };
    match st.store.insert_personal_theme(&row, &key).await? {
        InsertTheme::Ok => {
            let mut v = item(&row);
            v["dropped"] = json!(dropped);
            Ok((StatusCode::CREATED, Json(v)).into_response())
        }
        InsertTheme::NameExists => Err(ApiError::new(StatusCode::CONFLICT, "THEME_NAME_EXISTS", "Đã có chủ đề cùng tên")),
        InsertTheme::LimitReached => Err(ApiError::new(StatusCode::CONFLICT, "THEME_LIMIT_REACHED", "Đã đạt tối đa 50 chủ đề cá nhân")),
    }
}

#[derive(Deserialize)]
pub struct UpdateBody {
    name: Option<String>,
    recipe: Option<Value>,
    exposure_offset: Option<f64>,
}

pub async fn update(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Json(b): Json<UpdateBody>) -> Result<Response, ApiError> {
    if b.name.is_none() && b.recipe.is_none() && b.exposure_offset.is_none() {
        return Err(ApiError::bad_request("THEME_UPDATE_EMPTY", "Cần name, recipe hoặc exposure_offset"));
    }
    let name = b.name.as_deref().map(clean_name).transpose()?;
    let exposure_offset = b.exposure_offset.map(check_offset).transpose()?;
    let (recipe_json, dropped) = match b.recipe.map(prepare).transpose()? {
        Some((j, d)) => (Some(j), d),
        None => (None, Vec::new()),
    };
    let nm = name.as_ref().map(|(n, k)| (n.as_str(), k.as_str()));
    match st.store.update_personal_theme(&user.id, &id, nm, recipe_json.as_deref(), exposure_offset, &fmt(st.now())).await? {
        UpdateTheme::Ok(row) => {
            let mut v = item(&row);
            v["dropped"] = json!(dropped);
            Ok(Json(v).into_response())
        }
        UpdateTheme::NotFound => Err(not_found()),
        UpdateTheme::NameExists => Err(ApiError::new(StatusCode::CONFLICT, "THEME_NAME_EXISTS", "Đã có chủ đề cùng tên")),
    }
}

pub async fn delete(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    if st.store.delete_personal_theme(&user.id, &id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found())
    }
}
