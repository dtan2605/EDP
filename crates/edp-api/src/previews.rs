//! Handler xem trước ảnh (spec GĐ1d6b mục 4.2): `GET /v1/images/{id}/preview` (Recipe đã lưu, hoặc "Trước") và
//! `GET /v1/images/{id}/theme-preview/{theme_id}` (auto-edit của chủ đề trên proxy, không lưu). Render CPU đầy đủ Recipe qua `preview.rs`.
//! Mọi truy vấn lọc theo `user_id` của phiên (ảnh của người khác là 404). Kết quả đệm ở `images/<id>/cache/` (khóa theo revision hoặc chủ đề và version).
use crate::error::ApiError;
use crate::preview;
use crate::routes::{ActiveUser, AppState};
use crate::storage;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use edp_core::Recipe;
use serde::Deserialize;
use std::path::PathBuf;

pub const DEFAULT_PREVIEW_SIZE: u32 = 1280;
pub const DEFAULT_THEME_PREVIEW_SIZE: u32 = 640;
/// Cạnh dài tối đa của xem trước (bằng cạnh dài của proxy, `ingest::PROXY_LONG_EDGE`): lớn hơn chỉ là phóng to.
pub const MAX_SIZE: u32 = crate::ingest::PROXY_LONG_EDGE;

#[derive(Deserialize)]
pub struct PreviewQuery {
    size: Option<String>,
    base: Option<String>,
}

#[derive(Deserialize)]
pub struct ThemePreviewQuery {
    size: Option<String>,
}

#[derive(Deserialize)]
pub struct MasksQuery {
    /// `1`: luôn tính mặt nạ, kể cả khi Recipe mới nhất chưa có lớp (GĐ1d6c3a: Editor cần mặt nạ để thêm lớp vùng đầu tiên). Giá trị khác hoặc vắng: hành vi cũ (204).
    force: Option<String>,
}

fn parse_size(raw: &Option<String>, default: u32) -> Result<u32, ApiError> {
    let bad = || ApiError::bad_request("PREVIEW_SIZE_INVALID", "Kích thước xem trước không hợp lệ");
    match raw {
        None => Ok(default),
        Some(s) => {
            let n: u32 = s.trim().parse().map_err(|_| bad())?;
            if (preview::MIN_SIZE..=MAX_SIZE).contains(&n) {
                Ok(n)
            } else {
                Err(bad())
            }
        }
    }
}

fn etag_of(key: &str) -> String {
    format!("\"{key}\"")
}

/// 304 nếu `If-None-Match` khớp khóa đệm; ngược lại `None`.
fn not_modified(headers: &HeaderMap, etag: &str) -> Option<Response> {
    let inm = headers.get(header::IF_NONE_MATCH)?.to_str().ok()?;
    if inm.split(',').any(|t| t.trim().trim_start_matches("W/") == etag) {
        let mut r = Response::new(axum::body::Body::empty());
        *r.status_mut() = StatusCode::NOT_MODIFIED;
        r.headers_mut().insert(header::ETAG, HeaderValue::from_str(etag).ok()?);
        return Some(r);
    }
    None
}

fn jpeg_response(bytes: Vec<u8>, etag: &str) -> Response {
    let mut r = (StatusCode::OK, bytes).into_response();
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/jpeg"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=0, must-revalidate"));
    if let Ok(v) = HeaderValue::from_str(etag) {
        h.insert(header::ETAG, v);
    }
    r
}

fn write_atomic(dest: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(p) = dest.parent() {
        std::fs::create_dir_all(p)?;
    }
    let mut tmp = dest.as_os_str().to_owned();
    tmp.push(".part");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, dest).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// Đọc đệm nếu có; không thì lấy chỗ trong semaphore, kiểm lại đệm (yêu cầu giống nhau đến trước có thể vừa ghi xong), render trong `spawn_blocking`, ghi đệm.
async fn cached_or_render<F>(st: &AppState, cache_file: PathBuf, job: F) -> Result<Vec<u8>, ApiError>
where
    F: FnOnce() -> Result<Vec<u8>, ApiError> + Send + 'static,
{
    if let Ok(b) = tokio::fs::read(&cache_file).await {
        return Ok(b);
    }
    // yêu cầu bị hủy (trình duyệt ngắt) khi đang chờ chỗ thì future này bị bỏ và không tốn gì
    let _permit = st.preview_sem.clone().acquire_owned().await.map_err(|_| ApiError::internal())?;
    if let Ok(b) = tokio::fs::read(&cache_file).await {
        return Ok(b);
    }
    let bytes = tokio::task::spawn_blocking(job).await.map_err(|_| ApiError::internal())??;
    if let Err(e) = write_atomic(&cache_file, &bytes) {
        // không ghi được đệm không làm hỏng yêu cầu
        tracing::warn!("không ghi được đệm xem trước: {:?}", e.kind());
    }
    Ok(bytes)
}

fn fail(what: &str, e: &str) -> ApiError {
    tracing::error!("xem trước: {what}: {e}");
    ApiError::internal()
}

pub async fn image_preview(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Query(q): Query<PreviewQuery>, headers: HeaderMap) -> Result<Response, ApiError> {
    let img = st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    if img.status != "ready" {
        return Err(ApiError::new(StatusCode::CONFLICT, "IMAGE_NOT_READY", "Ảnh chưa xử lý xong"));
    }
    let size = parse_size(&q.size, DEFAULT_PREVIEW_SIZE)?;
    let base = q.base.as_deref() == Some("1");
    let cache = storage::cache_dir(&st.config, &user.id, &id);
    let proxy_file = storage::proxy_path(&st.config, &user.id, &id);
    let full_long = img.width.unwrap_or(0).max(img.height.unwrap_or(0)).max(1) as u32;

    if base {
        let key = format!("base-{size}");
        let etag = etag_of(&key);
        if let Some(r) = not_modified(&headers, &etag) {
            return Ok(r);
        }
        let bytes = cached_or_render(&st, cache.join(format!("{key}.jpg")), move || {
            let proxy = preview::load_proxy(&proxy_file).map_err(|e| fail("proxy", &e))?;
            let recipe = preview::base_recipe(&proxy).map_err(|e| fail("recipe trước", &e))?;
            let img = preview::render(&recipe, &Default::default(), &proxy, full_long, size).map_err(|e| fail("render", &e))?;
            preview::jpeg(&img).map_err(|e| fail("jpeg", &e))
        })
        .await?;
        return Ok(jpeg_response(bytes, &etag));
    }

    let rev = st.store.latest_revision(&id).await?.ok_or_else(|| ApiError::new(StatusCode::CONFLICT, "NO_RECIPE", "Ảnh chưa có Recipe: hãy áp một chủ đề trước"))?;
    let key = format!("preview-r{}-{size}", rev.revision);
    let etag = etag_of(&key);
    if let Some(r) = not_modified(&headers, &etag) {
        return Ok(r);
    }
    let skin = st.skin.clone();
    let (full_w, full_h) = (img.width.unwrap_or(0).max(1) as u32, img.height.unwrap_or(0).max(1) as u32);
    let bytes = cached_or_render(&st, cache.join(format!("{key}.jpg")), move || {
        let recipe = Recipe::from_json(&rev.recipe_json).map_err(|e| fail("Recipe đã lưu", &e.to_string()))?;
        let proxy = preview::load_proxy(&proxy_file).map_err(|e| fail("proxy", &e))?;
        let masks = if recipe.layers.is_empty() {
            Default::default()
        } else {
            // mô hình chỉ cần khi có lớp bật thuộc loại AI (GĐ1d6c3b): Recipe chỉ có vùng tự vẽ xem trước được khi không có mô hình
            let model = if edp_core::needs_ai_masks(&recipe.layers) {
                Some(skin.ok_or_else(|| ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "MODEL_UNAVAILABLE", "Mô hình mặt nạ chưa được nạp"))?)
            } else {
                None
            };
            // như xuất file (d5d): EV của mô hình mặt nạ theo `mask_ev` của revision, không có thì `base.exposure`
            preview::masks_for(model.as_deref(), &proxy, &recipe, rev.mask_ev.unwrap_or(recipe.base.exposure), full_w, full_h).map_err(|e| fail("mặt nạ", &e))?
        };
        let img = preview::render(&recipe, &masks, &proxy, full_long, size).map_err(|e| fail("render", &e))?;
        preview::jpeg(&img).map_err(|e| fail("jpeg", &e))
    })
    .await?;
    Ok(jpeg_response(bytes, &etag))
}

/// `GET /v1/images/{id}/masks` (GĐ1d6c1): mặt nạ mềm da và người của ảnh cho Editor. `204` khi Recipe không có lớp vùng (không cần mặt nạ), trừ khi có `?force=1` (GĐ1d6c3a).
/// Mô hình chạy trên proxy với `mask_ev` của revision mới nhất (`rev.mask_ev`, không có thì `recipe.base.exposure`), đúng như xuất file và xem trước.
pub async fn image_masks(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Query(q): Query<MasksQuery>, headers: HeaderMap) -> Result<Response, ApiError> {
    let img = st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    if img.status != "ready" {
        return Err(ApiError::new(StatusCode::CONFLICT, "IMAGE_NOT_READY", "Ảnh chưa xử lý xong"));
    }
    let rev = st.store.latest_revision(&id).await?.ok_or_else(|| ApiError::new(StatusCode::CONFLICT, "NO_RECIPE", "Ảnh chưa có Recipe: hãy áp một chủ đề trước"))?;
    let recipe = Recipe::from_json(&rev.recipe_json).map_err(|e| fail("Recipe đã lưu", &e.to_string()))?;
    if recipe.layers.is_empty() && q.force.as_deref() != Some("1") {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let skin = st.skin.clone().ok_or_else(|| ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "MODEL_UNAVAILABLE", "Mô hình mặt nạ chưa được nạp"))?;
    let mask_ev = rev.mask_ev.unwrap_or(recipe.base.exposure);
    let key = format!("masks-ev{mask_ev:.6}");
    let etag = etag_of(&key);
    if let Some(r) = not_modified(&headers, &etag) {
        return Ok(r);
    }
    let proxy_file = storage::proxy_path(&st.config, &user.id, &id);
    let cache_file = storage::cache_dir(&st.config, &user.id, &id).join(format!("{key}.bin"));
    let bytes = cached_or_render(&st, cache_file, move || {
        let proxy = preview::load_proxy(&proxy_file).map_err(|e| fail("proxy", &e))?;
        let (_, sm) = skin.estimate_masks(&proxy, mask_ev).map_err(|e| fail("mặt nạ", &e.to_string()))?;
        preview::encode_masks(&sm).map_err(|e| fail("mã hóa mặt nạ", &e))
    })
    .await?;
    let mut r = (StatusCode::OK, bytes).into_response();
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/octet-stream"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=0, must-revalidate"));
    if let Ok(v) = HeaderValue::from_str(&etag) {
        h.insert(header::ETAG, v);
    }
    Ok(r)
}

pub async fn theme_preview(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path((id, theme_id)): Path<(String, String)>, Query(q): Query<ThemePreviewQuery>, headers: HeaderMap) -> Result<Response, ApiError> {
    let img = st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    if img.status != "ready" {
        return Err(ApiError::new(StatusCode::CONFLICT, "IMAGE_NOT_READY", "Ảnh chưa xử lý xong"));
    }
    let size = parse_size(&q.size, DEFAULT_THEME_PREVIEW_SIZE)?;
    let theme = st.themes.iter().find(|t| t.id == theme_id).cloned().ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "THEME_NOT_FOUND", "Không có chủ đề này"))?;
    let skin = st.skin.clone().ok_or_else(|| ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "MODEL_UNAVAILABLE", "Mô hình mặt nạ chưa được nạp"))?;
    let key = format!("theme-{}-v{}-{size}", theme.id, theme.version);
    let etag = etag_of(&key);
    if let Some(r) = not_modified(&headers, &etag) {
        return Ok(r);
    }
    let proxy_file = storage::proxy_path(&st.config, &user.id, &id);
    let full_long = img.width.unwrap_or(0).max(img.height.unwrap_or(0)).max(1) as u32;
    let cache_file = storage::cache_dir(&st.config, &user.id, &id).join(format!("{key}.jpg"));
    let bytes = cached_or_render(&st, cache_file, move || {
        let proxy = preview::load_proxy(&proxy_file).map_err(|e| fail("proxy", &e))?;
        let tr = preview::theme_result(&proxy, &theme, &skin).map_err(|e| fail("áp chủ đề", &e))?;
        let img = preview::render(&tr.recipe, &tr.masks, &proxy, full_long, size).map_err(|e| fail("render", &e))?;
        preview::jpeg(&img).map_err(|e| fail("jpeg", &e))
    })
    .await?;
    Ok(jpeg_response(bytes, &etag))
}
