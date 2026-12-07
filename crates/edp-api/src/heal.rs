//! Xóa vật thể (GĐ1d15, FR-040, spec mục 4): `POST /v1/images/{id}/heal/method` (phương pháp gợi ý) và proxy đã xóa
//! (`GET /v1/images/{id}/proxy?heal=1`; lõi `resolve` dùng lại cho xem trước và mặt nạ). Đệm theo tiền tố thao tác ở
//! `images/<id>/cache/heal-<khóa>.f16`: thao tác thứ n băm nối tiếp các thao tác 1…n nên Undo/Redo dùng lại đệm.
use crate::error::ApiError;
use crate::preview;
use crate::previews::{cached_or_render, etag_of, not_modified, write_atomic};
use crate::proxy;
use crate::routes::{ActiveUser, AppState};
use crate::storage;
use crate::store_images::RevisionRow;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use edp_core::heal::validate_heal;
use edp_core::{HealMethod, HealOp, Recipe, Stroke};
use edp_inpaint::LamaModel;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path as FsPath, PathBuf};
use std::sync::Arc;

/// Tệp mô hình LaMa trong `EDP_MODEL_DIR` (không đưa vào kho; `models/MODEL.md`).
pub const LAMA_FILE: &str = "lama_fp32.onnx";

/// Nạp LaMa lúc `serve`. Thiếu tệp hoặc sai băm: cảnh báo và trả `None` (máy chủ vẫn chạy; thao tác `lama` trả 503).
pub fn load_lama(model_dir: &FsPath) -> Option<Arc<LamaModel>> {
    match LamaModel::load(&model_dir.join(LAMA_FILE)) {
        Ok(m) => Some(Arc::new(m)),
        Err(e) => {
            tracing::warn!("xóa vật thể bằng LaMa tắt: {e} (đặt EDP_MODEL_DIR; thao tác lama trả 503)");
            None
        }
    }
}

fn invalid(detail: &str) -> ApiError {
    ApiError::bad_request("RECIPE_INVALID", "Nét xóa vật thể không hợp lệ").with_extra(json!({"detail": detail.chars().take(200).collect::<String>()}))
}

#[derive(Deserialize)]
pub struct MethodBody {
    strokes: Vec<Stroke>,
}

/// `POST /v1/images/{id}/heal/method`: phương pháp gợi ý cho nét vừa tô (không lưu). EV là `mask_ev` của revision mới nhất, không có thì 0.
pub async fn method(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Json(b): Json<MethodBody>) -> Result<Json<Value>, ApiError> {
    let img = st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    if img.status != "ready" {
        return Err(ApiError::new(StatusCode::CONFLICT, "IMAGE_NOT_READY", "Ảnh chưa xử lý xong"));
    }
    let probe = HealOp { id: "method".into(), enabled: true, method: HealMethod::Smooth, strokes: b.strokes };
    validate_heal(std::slice::from_ref(&probe)).map_err(|d| invalid(&d))?;
    let ev = match st.store.latest_revision(&id).await? {
        Some(r) => {
            let recipe = Recipe::from_json(&r.recipe_json).map_err(|e| fail("Recipe đã lưu", &e.to_string()))?;
            r.mask_ev.unwrap_or(recipe.base.exposure)
        }
        None => 0.0,
    };
    let proxy_file = storage::proxy_path(&st.config, &user.id, &id);
    let method = tokio::task::spawn_blocking(move || -> Result<HealMethod, String> {
        let proxy = preview::load_proxy(&proxy_file)?;
        Ok(edp_inpaint::choose_method(&proxy, &probe.strokes, ev))
    })
    .await
    .map_err(|_| ApiError::internal())?
    .map_err(|e| fail("phương pháp", &e))?;
    Ok(Json(json!({"method": method})))
}

fn fail(what: &str, e: &str) -> ApiError {
    tracing::error!("xóa vật thể: {what}: {e}");
    ApiError::internal()
}

/// Khóa 16 ký tự của từng tiền tố thao tác: băm (SHA-256) nối tiếp khóa trước, JSON của thao tác và EV (`mask_ev`).
pub fn chain_keys(ops: &[HealOp], ev: f64) -> Vec<String> {
    let mut prev = String::new();
    let mut out = Vec::with_capacity(ops.len());
    for op in ops {
        let json = serde_json::to_string(op).unwrap_or_default();
        let digest = Sha256::digest(format!("{prev}|{json}|{ev:.6}").as_bytes());
        prev = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
        out.push(prev.clone());
    }
    out
}

/// Proxy đã xóa của một Recipe: đường dẫn tệp đệm và khóa (16 ký tự).
#[derive(Clone, Debug)]
pub struct Healed {
    pub path: PathBuf,
    pub key: String,
}

/// Hậu tố khóa đệm của xem trước khi có xóa vật thể (`-h<khóa>`), rỗng khi không có.
pub fn suffix(h: &Option<Healed>) -> String {
    h.as_ref().map(|h| format!("-h{}", h.key)).unwrap_or_default()
}

/// Proxy đã xóa cho một revision; `None` khi không có thao tác bật (dùng proxy gốc).
pub async fn for_revision(st: &AppState, user_id: &str, image_id: &str, rev: &RevisionRow) -> Result<Option<Healed>, ApiError> {
    let recipe = Recipe::from_json(&rev.recipe_json).map_err(|e| fail("Recipe đã lưu", &e.to_string()))?;
    let ev = rev.mask_ev.unwrap_or(recipe.base.exposure);
    resolve(st, user_id, image_id, &recipe, ev).await
}

/// Đảm bảo tệp đệm của proxy đã xóa cho `recipe` (EV `ev`) rồi trả đường dẫn. Thao tác `lama` mà chưa nạp mô hình: 503.
pub async fn resolve(st: &AppState, user_id: &str, image_id: &str, recipe: &Recipe, ev: f64) -> Result<Option<Healed>, ApiError> {
    let ops: Vec<HealOp> = recipe.heal.iter().filter(|o| o.is_active()).cloned().collect();
    if ops.is_empty() {
        return Ok(None);
    }
    let lama = st.lama.clone();
    if lama.is_none() && ops.iter().any(|o| o.method == HealMethod::Lama) {
        return Err(ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "INPAINT_MODEL_UNAVAILABLE", "Mô hình xóa vật thể (LaMa) chưa được nạp"));
    }
    let keys = chain_keys(&ops, ev);
    let key = keys.last().cloned().unwrap_or_default();
    let cache = storage::cache_dir(&st.config, user_id, image_id);
    let file = cache.join(format!("heal-{key}.f16"));
    let proxy_file = storage::proxy_path(&st.config, user_id, image_id);
    let job_cache = cache.clone();
    cached_or_render(st, file.clone(), move || build(&proxy_file, &job_cache, &ops, &keys, ev, lama.as_deref())).await?;
    Ok(Some(Healed { path: file, key }))
}

/// Chạy các thao tác từ tiền tố đệm dài nhất (hoặc từ proxy gốc), lưu đệm sau mỗi thao tác; trả nhị phân EDPPROXY của kết quả cuối.
fn build(proxy_file: &FsPath, cache: &FsPath, ops: &[HealOp], keys: &[String], ev: f64, model: Option<&LamaModel>) -> Result<Vec<u8>, ApiError> {
    let n = ops.len();
    let mut start = 0;
    let mut img = None;
    for k in (1..n).rev() {
        let f = cache.join(format!("heal-{}.f16", keys[k - 1]));
        if f.is_file() {
            if let Ok(i) = preview::load_proxy(&f) {
                img = Some(i);
                start = k;
                break;
            }
        }
    }
    let mut img = match img {
        Some(i) => i,
        None => preview::load_proxy(proxy_file).map_err(|e| fail("proxy", &e))?,
    };
    let mut last = Vec::new();
    for k in start..n {
        edp_inpaint::heal_image(&mut img, &ops[k..=k], ev, model).map_err(|e| fail("vá", &e))?;
        let bytes = proxy::encode(&img);
        if let Err(e) = write_atomic(&cache.join(format!("heal-{}.f16", keys[k])), &bytes) {
            // không ghi được đệm không làm hỏng yêu cầu
            tracing::warn!("không ghi được đệm xóa vật thể: {:?}", e.kind());
        }
        last = bytes;
    }
    Ok(last)
}

/// `GET /v1/images/{id}/proxy?heal=1`: proxy đã áp mọi thao tác bật của revision mới nhất; không có thao tác thì như `GET /proxy`.
pub async fn proxy_healed(st: &AppState, user_id: &str, image_id: &str, headers: &HeaderMap) -> Result<Response, ApiError> {
    let img = st.store.get_image(user_id, image_id).await?.ok_or_else(ApiError::not_found)?;
    if img.status != "ready" {
        return Err(ApiError::new(StatusCode::CONFLICT, "IMAGE_NOT_READY", "Ảnh chưa xử lý xong"));
    }
    let healed = match st.store.latest_revision(image_id).await? {
        Some(r) => for_revision(st, user_id, image_id, &r).await?,
        None => None,
    };
    let Some(h) = healed else {
        return crate::images::serve_file(st, user_id, image_id, "proxy", "application/octet-stream").await;
    };
    let etag = etag_of(&format!("heal-{}", h.key));
    if let Some(r) = not_modified(headers, &etag) {
        return Ok(r);
    }
    let bytes = tokio::fs::read(&h.path).await.map_err(|_| ApiError::internal())?;
    let mut r = (StatusCode::OK, bytes).into_response();
    let hm = r.headers_mut();
    hm.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/octet-stream"));
    hm.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=0, must-revalidate"));
    if let Ok(v) = HeaderValue::from_str(&etag) {
        hm.insert(header::ETAG, v);
    }
    Ok(r)
}
