//! Bộ định tuyến, middleware (request_id, CSRF), bộ trích xuất phiên và các handler (spec mục 4).
use crate::auth::{self, FAIL_WINDOW_SECONDS, LOCK_SECONDS, MAX_FAILED, SESSION_COOKIE, TOUCH_SECONDS};
use crate::clock::{fmt, parse, Clock};
use crate::config::Config;
use crate::error::{ApiError, REQUEST_ID};
use crate::{exports, images, previews, recipes};
use crate::store::{Store, UserRow};
use axum::extract::{DefaultBodyLimit, FromRequestParts, Path, Query, Request, State};
use axum::http::request::Parts;
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};

/// Sổ các job đang chạy: `job_id` → (`image_id`, cờ hủy). Worker thêm khi lấy job và gỡ khi xong; yêu cầu xóa ảnh (hoặc gói xuất) đặt cờ rồi chờ gỡ
/// (GĐ1d5b; GĐ1d5d đổi khóa từ `image_id` sang `job_id` vì một ảnh có thể đồng thời có job `export` và `auto_edit`).
pub type Registry = Arc<tokio::sync::Mutex<HashMap<String, (String, Arc<AtomicBool>)>>>;

#[derive(Clone)]
pub struct AppState {
    pub store: Store,
    pub config: Arc<Config>,
    pub clock: Clock,
    pub registry: Registry,
    /// Đánh thức worker khi có job mới (worker còn thăm dò mỗi giây phòng khi lỡ thông báo).
    pub notify: Arc<tokio::sync::Notify>,
    /// Chủ đề có sẵn, nạp một lần từ dữ liệu nhúng (GĐ1d5c).
    pub themes: Arc<Vec<edp_theme::Theme>>,
    /// Mô hình mặt nạ dùng chung giữa các worker (GĐ1d5c); `None` chỉ trong test không cần auto-edit (`main` thoát mã 2 nếu không nạp được).
    pub skin: Option<Arc<edp_mask::SkinModel>>,
    /// Kết quả kiểm GPU gần nhất (GĐ1d5d).
    pub gpu: Arc<std::sync::RwLock<crate::gpu::GpuState>>,
    /// Giới hạn số lần render xem trước chạy cùng lúc (GĐ1d6b, `EDP_MAX_PREVIEW_JOBS`).
    pub preview_sem: Arc<tokio::sync::Semaphore>,
}

impl AppState {
    pub fn new(store: Store, config: Arc<Config>, clock: Clock) -> AppState {
        let themes = edp_theme::builtin_themes().expect("5 chủ đề nhúng hợp lệ");
        let preview_sem = Arc::new(tokio::sync::Semaphore::new(config.max_preview_jobs.max(1)));
        AppState { store, config, clock, registry: Arc::default(), notify: Arc::default(), themes: Arc::new(themes), skin: None, gpu: Arc::new(std::sync::RwLock::new(crate::gpu::GpuState::assumed_ok())), preview_sem }
    }

    pub fn with_skin(mut self, skin: Arc<edp_mask::SkinModel>) -> AppState {
        self.skin = Some(skin);
        self
    }

    pub fn now(&self) -> OffsetDateTime {
        (self.clock)()
    }

    pub fn gpu_state(&self) -> crate::gpu::GpuState {
        self.gpu.read().map(|g| g.clone()).unwrap_or_else(|_| crate::gpu::GpuState::unavailable("Trạng thái GPU không đọc được"))
    }

    pub fn set_gpu(&self, g: crate::gpu::GpuState) {
        if let Ok(mut w) = self.gpu.write() {
            *w = g;
        }
    }
}

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/v1/auth/login", post(login))
        .route("/v1/auth/logout", post(logout))
        .route("/v1/auth/me", get(me))
        .route("/v1/auth/password", post(change_password))
        .route("/v1/admin/users", get(list_users).post(create_user))
        .route("/v1/admin/users/{id}/lock", post(lock_user))
        .route("/v1/admin/users/{id}/unlock", post(unlock_user))
        .route("/v1/admin/users/{id}/reset-password", post(reset_password))
        .route("/v1/admin/users/{id}/quota", put(set_quota))
        .route("/v1/admin/audit", get(list_audit))
        .route("/v1/images", post(images::upload).layer(DefaultBodyLimit::disable()).get(images::list))
        .route("/v1/images/{id}", get(images::get_one).delete(images::delete))
        .route("/v1/images/{id}/retry", post(images::retry))
        .route("/v1/images/{id}/proxy", get(images::proxy))
        .route("/v1/images/{id}/thumbnail", get(images::thumbnail))
        .route("/v1/images/{id}/masks", get(previews::image_masks))
        .route("/v1/images/{id}/preview", get(previews::image_preview))
        .route("/v1/images/{id}/theme-preview/{theme_id}", get(previews::theme_preview))
        .route("/v1/jobs/{id}", get(images::job))
        .route("/v1/themes", get(recipes::themes))
        .route("/v1/images/{id}/auto-edit", post(recipes::auto_edit))
        .route("/v1/images/{id}/recipe", get(recipes::get_recipe).put(recipes::put_recipe))
        .route("/v1/images/{id}/recipe/history", get(recipes::history))
        .route("/v1/images/{id}/recipe/restore", post(recipes::restore))
        .route("/v1/exports", post(exports::create).get(exports::list))
        .route("/v1/exports/{id}", get(exports::get_one))
        .route("/v1/exports/{id}/download", get(exports::download))
        // GĐ1d6a: `/v1/...` không khớp luôn là JSON 404 (không rơi xuống `index.html` của giao diện)
        .route("/v1/{*rest}", any(api_not_found))
        .layer(middleware::from_fn(csrf))
        .layer(middleware::from_fn(request_context))
        .with_state(state.clone());
    match crate::web::static_router(&state.config.web_dir) {
        Some(web) => api.merge(web),
        None => api,
    }
}

async fn api_not_found() -> ApiError {
    ApiError::not_found()
}

// ----- middleware -----

/// Đặt `request_id` cho mỗi yêu cầu (task-local, tiêu đề `x-request-id`) và ghi một dòng log: chỉ phương thức, đường dẫn (không query) và mã trạng thái.
async fn request_context(req: Request, next: Next) -> Response {
    let id = uuid::Uuid::new_v4().to_string();
    let (method, path) = (req.method().clone(), req.uri().path().to_owned());
    let mut resp = REQUEST_ID.scope(id.clone(), next.run(req)).await;
    resp.headers_mut().insert("x-request-id", HeaderValue::from_str(&id).expect("uuid là ASCII"));
    tracing::info!(request_id = %id, %method, %path, status = resp.status().as_u16(), "request");
    resp
}

/// Mọi phương thức thay đổi dữ liệu bắt buộc tiêu đề `X-EDP-Request: 1` (spec mục 4.6).
async fn csrf(req: Request, next: Next) -> Response {
    let safe = matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    if !safe && req.headers().get("x-edp-request").map(|v| v.as_bytes()) != Some(b"1") {
        return ApiError::new(StatusCode::FORBIDDEN, "CSRF_HEADER_REQUIRED", "Thiếu tiêu đề X-EDP-Request").into_response();
    }
    next.run(req).await
}

// ----- bộ trích xuất phiên -----

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    for v in headers.get_all(header::COOKIE) {
        let Ok(s) = v.to_str() else { continue };
        for part in s.split(';') {
            if let Some((k, val)) = part.trim().split_once('=') {
                if k == name {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn session_cookie(token: &str, secure: bool) -> HeaderValue {
    let mut c = format!("{SESSION_COOKIE}={token}; HttpOnly; SameSite=Strict; Path=/");
    if secure {
        c.push_str("; Secure");
    }
    HeaderValue::from_str(&c).expect("cookie hợp lệ")
}

fn clear_cookie(secure: bool) -> HeaderValue {
    let mut c = format!("{SESSION_COOKIE}=; Max-Age=0; HttpOnly; SameSite=Strict; Path=/");
    if secure {
        c.push_str("; Secure");
    }
    HeaderValue::from_str(&c).expect("cookie hợp lệ")
}

/// Phiên hợp lệ, chưa kiểm cổng đổi mật khẩu (dùng cho `me`, `logout`, `password`).
pub struct SessionUser {
    pub user: UserRow,
    pub session_id: String,
}

impl FromRequestParts<AppState> for SessionUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let token = cookie_value(&parts.headers, SESSION_COOKIE).ok_or_else(ApiError::auth_required)?;
        let sid = auth::hash_token(&token);
        let now = state.now();
        let s = state.store.find_session(&sid).await?.ok_or_else(ApiError::auth_required)?;
        let last = parse(&s.last_seen_at).ok_or_else(ApiError::auth_required)?;
        if now - last > Duration::seconds(state.config.session_idle_seconds) {
            return Err(ApiError::auth_required());
        }
        let user = state.store.find_user_by_id(&s.user_id).await?.filter(|u| u.disabled_at.is_none()).ok_or_else(ApiError::auth_required)?;
        if now - last >= Duration::seconds(TOUCH_SECONDS) {
            state.store.touch_session(&sid, &fmt(now)).await?;
        }
        Ok(SessionUser { user, session_id: sid })
    }
}

/// Phiên hợp lệ và đã đổi mật khẩu tạm (AC-FR-003-04).
pub struct ActiveUser(pub UserRow);

impl FromRequestParts<AppState> for ActiveUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let s = SessionUser::from_request_parts(parts, state).await?;
        if s.user.must_change_password {
            return Err(ApiError::new(StatusCode::FORBIDDEN, "PASSWORD_CHANGE_REQUIRED", "Cần đổi mật khẩu trước khi tiếp tục"));
        }
        Ok(ActiveUser(s.user))
    }
}

pub struct AdminUser(pub UserRow);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let ActiveUser(user) = ActiveUser::from_request_parts(parts, state).await?;
        if !user.is_admin {
            return Err(ApiError::forbidden());
        }
        Ok(AdminUser(user))
    }
}

// ----- tiện ích -----

fn me_json(u: &UserRow) -> Value {
    json!({"id": u.id, "email": u.email, "is_admin": u.is_admin, "must_change_password": u.must_change_password})
}

fn summary_json(u: &UserRow) -> Value {
    json!({"id": u.id, "email": u.email, "is_admin": u.is_admin, "must_change_password": u.must_change_password, "disabled_at": u.disabled_at, "created_at": u.created_at, "quota_bytes": u.quota_bytes})
}

/// Ghi nhật ký; lỗi ghi chỉ log, không làm hỏng yêu cầu.
async fn audit(st: &AppState, user: Option<&str>, action: &str, target: Option<&str>) {
    if let Err(e) = st.store.add_audit(user, action, target, &fmt(st.now())).await {
        tracing::error!("không ghi được nhật ký {action}: {e}");
    }
}

async fn verify_blocking(password: String, phc: String) -> bool {
    tokio::task::spawn_blocking(move || auth::verify_password(&password, &phc)).await.unwrap_or(false)
}

async fn hash_blocking(password: String) -> Result<String, ApiError> {
    tokio::task::spawn_blocking(move || auth::hash_password(&password))
        .await
        .map_err(|_| ApiError::internal())?
        .map_err(|e| {
            tracing::error!("không băm được mật khẩu: {e}");
            ApiError::internal()
        })
}

fn weak() -> ApiError {
    ApiError::bad_request("PASSWORD_TOO_WEAK", "Mật khẩu phải từ 10 đến 128 ký tự")
}

// ----- health -----

async fn healthz() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

async fn readyz(State(st): State<AppState>) -> Response {
    let mut failed = Vec::new();
    if st.store.ping().await.is_err() {
        failed.push("db");
    }
    let dir = st.config.data_dir.clone();
    let writable = tokio::task::spawn_blocking(move || {
        let probe = dir.join(format!(".readyz-{}", uuid::Uuid::new_v4()));
        let ok = std::fs::write(&probe, b"ok").is_ok();
        let _ = std::fs::remove_file(&probe);
        ok
    })
    .await
    .unwrap_or(false);
    if !writable {
        failed.push("data_dir");
    }
    // GĐ1d5d: thiếu GPU thì chưa sẵn sàng xuất (ingest và auto-edit vẫn chạy)
    let gpu = st.gpu_state();
    if !gpu.ok {
        failed.push("gpu");
    }
    let gpu_json = json!({"ok": gpu.ok, "adapter": gpu.adapter, "detail": gpu.detail});
    if failed.is_empty() {
        Json(json!({"status": "ready", "gpu": gpu_json})).into_response()
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"status": "unavailable", "failed": failed, "gpu": gpu_json}))).into_response()
    }
}

// ----- xác thực -----

#[derive(Deserialize)]
struct LoginBody {
    email: String,
    password: String,
}

async fn login(State(st): State<AppState>, Json(b): Json<LoginBody>) -> Result<Response, ApiError> {
    let now = st.now();
    let now_s = fmt(now);
    let user = match auth::normalize_email(&b.email) {
        Some(e) => st.store.find_user_by_email(&e).await?,
        None => None,
    };
    let Some(user) = user else {
        let pw = b.password;
        let _ = tokio::task::spawn_blocking(move || auth::verify_dummy(&pw)).await;
        audit(&st, None, "login_failed", None).await;
        return Err(ApiError::auth_invalid());
    };
    let ok = verify_blocking(b.password, user.password_hash.clone()).await;
    let locked = user.locked_until.as_deref().and_then(parse).is_some_and(|t| t > now);
    if user.disabled_at.is_some() || locked {
        audit(&st, Some(&user.id), "login_failed", None).await;
        return Err(ApiError::auth_invalid());
    }
    if !ok {
        let in_window = user.first_failed_at.as_deref().and_then(parse).is_some_and(|f| now - f <= Duration::seconds(FAIL_WINDOW_SECONDS));
        let (count, first) = match (&user.first_failed_at, in_window) {
            (Some(f), true) => (user.failed_count + 1, f.clone()),
            _ => (1, now_s.clone()),
        };
        let lock = (count >= MAX_FAILED).then(|| fmt(now + Duration::seconds(LOCK_SECONDS)));
        st.store.set_failures(&user.id, count, Some(&first), lock.as_deref()).await?;
        audit(&st, Some(&user.id), "login_failed", None).await;
        return Err(ApiError::auth_invalid());
    }
    if user.failed_count != 0 || user.first_failed_at.is_some() || user.locked_until.is_some() {
        st.store.set_failures(&user.id, 0, None, None).await?;
    }
    let token = auth::new_session_token();
    st.store.create_session(&auth::hash_token(&token), &user.id, &now_s).await?;
    audit(&st, Some(&user.id), "login", None).await;
    Ok((StatusCode::OK, [(header::SET_COOKIE, session_cookie(&token, st.config.cookie_secure))], Json(me_json(&user))).into_response())
}

async fn logout(State(st): State<AppState>, s: SessionUser) -> Result<Response, ApiError> {
    st.store.revoke_session(&s.session_id, &fmt(st.now())).await?;
    audit(&st, Some(&s.user.id), "logout", None).await;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, clear_cookie(st.config.cookie_secure))]).into_response())
}

async fn me(s: SessionUser) -> Json<Value> {
    Json(me_json(&s.user))
}

#[derive(Deserialize)]
struct PasswordBody {
    current: String,
    new: String,
}

async fn change_password(State(st): State<AppState>, s: SessionUser, Json(b): Json<PasswordBody>) -> Result<StatusCode, ApiError> {
    if !verify_blocking(b.current, s.user.password_hash.clone()).await {
        return Err(ApiError::auth_invalid());
    }
    if !auth::password_ok(&b.new) {
        return Err(weak());
    }
    let hash = hash_blocking(b.new).await?;
    st.store.set_password(&s.user.id, &hash, false).await?;
    st.store.revoke_user_sessions(&s.user.id, Some(&s.session_id), &fmt(st.now())).await?;
    audit(&st, Some(&s.user.id), "password_change", Some(&s.user.id)).await;
    Ok(StatusCode::NO_CONTENT)
}

// ----- quản trị -----

async fn list_users(State(st): State<AppState>, _a: AdminUser) -> Result<Json<Value>, ApiError> {
    let items: Vec<Value> = st.store.list_users().await?.iter().map(summary_json).collect();
    Ok(Json(json!({"items": items})))
}

#[derive(Deserialize)]
struct CreateUserBody {
    email: String,
    temp_password: String,
}

async fn create_user(State(st): State<AppState>, AdminUser(admin): AdminUser, Json(b): Json<CreateUserBody>) -> Result<Response, ApiError> {
    let email = auth::normalize_email(&b.email).ok_or_else(|| ApiError::bad_request("EMAIL_INVALID", "Email không hợp lệ"))?;
    if !auth::password_ok(&b.temp_password) {
        return Err(weak());
    }
    let hash = hash_blocking(b.temp_password).await?;
    let id = uuid::Uuid::new_v4().to_string();
    let now = fmt(st.now());
    if !st.store.create_user(&id, &email, &hash, false, true, &now).await? {
        return Err(ApiError::new(StatusCode::CONFLICT, "EMAIL_EXISTS", "Email đã được dùng"));
    }
    audit(&st, Some(&admin.id), "account_create", Some(&id)).await;
    let created = st.store.find_user_by_id(&id).await?.ok_or_else(ApiError::internal)?;
    Ok((StatusCode::CREATED, Json(summary_json(&created))).into_response())
}

async fn target_user(st: &AppState, id: &str) -> Result<UserRow, ApiError> {
    st.store.find_user_by_id(id).await?.ok_or_else(ApiError::not_found)
}

async fn lock_user(State(st): State<AppState>, AdminUser(admin): AdminUser, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    if id == admin.id {
        return Err(ApiError::new(StatusCode::CONFLICT, "CANNOT_LOCK_SELF", "Không thể tự khóa tài khoản của mình"));
    }
    let target = target_user(&st, &id).await?;
    let now = fmt(st.now());
    st.store.set_disabled(&target.id, Some(&now)).await?;
    st.store.revoke_user_sessions(&target.id, None, &now).await?;
    audit(&st, Some(&admin.id), "account_lock", Some(&target.id)).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn unlock_user(State(st): State<AppState>, AdminUser(admin): AdminUser, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    let target = target_user(&st, &id).await?;
    st.store.set_disabled(&target.id, None).await?;
    audit(&st, Some(&admin.id), "account_unlock", Some(&target.id)).await;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct ResetBody {
    temp_password: String,
}

async fn reset_password(State(st): State<AppState>, AdminUser(admin): AdminUser, Path(id): Path<String>, Json(b): Json<ResetBody>) -> Result<StatusCode, ApiError> {
    let target = target_user(&st, &id).await?;
    if !auth::password_ok(&b.temp_password) {
        return Err(weak());
    }
    let hash = hash_blocking(b.temp_password).await?;
    st.store.set_password(&target.id, &hash, true).await?;
    st.store.revoke_user_sessions(&target.id, None, &fmt(st.now())).await?;
    audit(&st, Some(&admin.id), "password_reset", Some(&target.id)).await;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct QuotaBody {
    /// Byte; `null` đưa về mức mặc định (`EDP_USER_QUOTA_BYTES`). Quản trị luôn không giới hạn bất kể giá trị này.
    quota_bytes: Option<i64>,
}

/// Đặt hạn mức RAW gốc riêng của một người dùng (GĐ1d5b, quyết định 3 của chủ dự án).
async fn set_quota(State(st): State<AppState>, AdminUser(_admin): AdminUser, Path(id): Path<String>, Json(b): Json<QuotaBody>) -> Result<StatusCode, ApiError> {
    if b.quota_bytes.is_some_and(|q| q < 0) {
        return Err(ApiError::bad_request("QUOTA_INVALID", "Hạn mức phải là số không âm"));
    }
    let target = target_user(&st, &id).await?;
    st.store.set_quota(&target.id, b.quota_bytes).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct AuditQuery {
    from: Option<String>,
    to: Option<String>,
    limit: Option<i64>,
}

async fn list_audit(State(st): State<AppState>, _a: AdminUser, Query(q): Query<AuditQuery>) -> Result<Json<Value>, ApiError> {
    let bad = || ApiError::bad_request("BAD_QUERY", "from và to phải dạng YYYY-MM-DDTHH:MM:SSZ");
    for v in [&q.from, &q.to].into_iter().flatten() {
        parse(v).ok_or_else(bad)?;
    }
    let limit = q.limit.unwrap_or(100).clamp(1, 1000);
    let rows = st.store.list_audit(q.from.as_deref(), q.to.as_deref(), limit).await?;
    let items: Vec<Value> = rows.iter().map(|r| json!({"id": r.id, "user_id": r.user_id, "action": r.action, "target_id": r.target_id, "created_at": r.created_at})).collect();
    Ok(Json(json!({"items": items})))
}
