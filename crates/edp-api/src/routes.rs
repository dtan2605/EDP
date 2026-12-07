//! Bộ định tuyến, middleware (request_id, CSRF), bộ trích xuất phiên và các handler (spec mục 4).
use crate::auth::{self, FAIL_WINDOW_SECONDS, LOCK_SECONDS, MAX_FAILED, SESSION_COOKIE, TOUCH_SECONDS};
use crate::clock::{fmt, parse, Clock};
use crate::config::Config;
use crate::error::{ApiError, REQUEST_ID};
use crate::ratelimit::{Decision, RateClass};
use crate::{ai_edit, ai_plan, batches, exports, generate, heal, images, library, previews, recipes, theme_match, themes};
use crate::store::{Store, UserRow};
use axum::extract::{ConnectInfo, DefaultBodyLimit, FromRequestParts, Path, Query, Request, State};
use axum::http::request::Parts;
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, delete, get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};

// IP của kết nối, do `request_context` đặt; test dựng router trực tiếp không có thì dùng loopback.
tokio::task_local! {
    pub static CLIENT_IP: IpAddr;
}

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
    /// Trạng thái sinh ý định chủ đề từ mô tả (GĐ1d7b): một lần cùng lúc, đệm.
    pub llm: Arc<crate::llm::LlmState>,
    /// Mô hình LaMa xóa vật thể (GĐ1d15); `None` khi thiếu tệp hoặc sai băm (thao tác `lama` trả 503).
    pub lama: Option<Arc<edp_inpaint::LamaModel>>,
    /// Giới hạn tần suất trong bộ nhớ (GĐ1d23).
    pub rate: Arc<crate::ratelimit::RateLimiter>,
    /// Khóa mã hóa secret TOTP (GĐ1d23); `None` khi thiếu `EDP_MFA_KEY`.
    pub mfa: Option<Arc<crate::mfa::MfaKeys>>,
    /// Gửi lời mời qua SMTP (GĐ1d23); `None` khi thiếu cấu hình.
    pub mailer: Option<Arc<crate::smtp::Mailer>>,
}

impl AppState {
    pub fn new(store: Store, config: Arc<Config>, clock: Clock) -> AppState {
        let themes = edp_theme::builtin_themes().expect("5 chủ đề nhúng hợp lệ");
        let preview_sem = Arc::new(tokio::sync::Semaphore::new(config.max_preview_jobs.max(1)));
        let rate = Arc::new(crate::ratelimit::RateLimiter::new(crate::ratelimit::Limits {
            auth: config.rate_auth_per_minute,
            write: config.rate_write_per_minute,
            ai: config.rate_ai_per_minute,
            export: config.rate_export_per_minute,
        }));
        let mfa = config.mfa_key.as_deref().map(|k| {
            crate::mfa::MfaKeys::new(k).expect("Config đã kiểm độ dài khóa MFA")
        }).map(Arc::new);
        let mailer = crate::smtp::Mailer::from_config(config.smtp_url.as_deref(), config.smtp_from.as_deref()).map(Arc::new);
        AppState { store, config, clock, registry: Arc::default(), notify: Arc::default(), themes: Arc::new(themes), skin: None, gpu: Arc::new(std::sync::RwLock::new(crate::gpu::GpuState::assumed_ok())), preview_sem, llm: Arc::default(), lama: None, rate, mfa, mailer }
    }

    pub fn with_skin(mut self, skin: Arc<edp_mask::SkinModel>) -> AppState {
        self.skin = Some(skin);
        self
    }

    pub fn with_lama(mut self, lama: Option<Arc<edp_inpaint::LamaModel>>) -> AppState {
        self.lama = lama;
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
        .route("/v1/auth/register", post(register))
        .route("/v1/auth/mfa/enroll", post(mfa_enroll))
        .route("/v1/auth/mfa/enroll/confirm", post(mfa_enroll_confirm))
        .route("/v1/auth/mfa/verify", post(mfa_verify))
        .route("/v1/auth/mfa/disable", post(mfa_disable))
        .route("/v1/auth/token", post(token_issue))
        .route("/v1/auth/token/refresh", post(token_refresh))
        .route("/v1/auth/token/revoke", post(token_revoke))
        .route("/v1/auth/logout", post(logout))
        .route("/v1/auth/me", get(me))
        .route("/v1/auth/password", post(change_password))
        .route("/v1/admin/users", get(list_users).post(create_user))
        .route("/v1/admin/users/{id}/lock", post(lock_user))
        .route("/v1/admin/users/{id}/unlock", post(unlock_user))
        .route("/v1/admin/users/{id}/reset-password", post(reset_password))
        .route("/v1/admin/users/{id}/mfa-reset", post(mfa_reset))
        .route("/v1/admin/users/{id}/quota", put(set_quota))
        .route("/v1/admin/invites", get(list_invites).post(create_invite))
        .route("/v1/admin/invites/{id}", delete(revoke_invite))
        .route("/v1/admin/audit", get(list_audit))
        .route("/v1/images", post(images::upload).layer(DefaultBodyLimit::disable()).get(images::list))
        .route("/v1/library", get(library::get_library))
        .route("/v1/images/{id}", get(images::get_one).delete(images::delete))
        .route("/v1/images/{id}/retry", post(images::retry))
        .route("/v1/images/{id}/proxy", get(images::proxy))
        .route("/v1/images/{id}/thumbnail", get(images::thumbnail))
        .route("/v1/images/{id}/masks", get(previews::image_masks))
        .route("/v1/images/{id}/object-masks", get(previews::object_mask))
        .route("/v1/images/{id}/preview", get(previews::image_preview))
        .route("/v1/images/{id}/theme-preview/{theme_id}", get(previews::theme_preview))
        .route("/v1/jobs/{id}", get(images::job))
        .route("/v1/themes", get(themes::list))
        .route("/v1/themes/generate", post(generate::handler))
        .route("/v1/themes/match", post(theme_match::handler))
        .route("/v1/themes/personal", post(themes::create))
        .route("/v1/themes/personal/{id}", put(themes::update).delete(themes::delete))
        .route("/v1/images/{id}/auto-edit", post(recipes::auto_edit))
        .route("/v1/images/{id}/ai-edit", post(ai_edit::handler))
        .route("/v1/images/{id}/ai-plan", post(ai_plan::handler))
        .route("/v1/images/{id}/heal/method", post(heal::method))
        .route("/v1/images/{id}/recipe", get(recipes::get_recipe).put(recipes::put_recipe))
        .route("/v1/images/{id}/recipe/history", get(recipes::history))
        .route("/v1/images/{id}/recipe/restore", post(recipes::restore))
        .route("/v1/batches", post(batches::create).get(batches::list))
        .route("/v1/batches/{id}", get(batches::get_one))
        .route("/v1/batches/{id}/cancel", post(batches::cancel))
        .route("/v1/batches/{id}/items/{image_id}/retry", post(batches::retry))
        .route("/v1/exports", post(exports::create).get(exports::list))
        .route("/v1/exports/{id}", get(exports::get_one))
        .route("/v1/exports/{id}/download", get(exports::download))
        // GĐ1d6a: `/v1/...` không khớp luôn là JSON 404 (không rơi xuống `index.html` của giao diện)
        .route("/v1/{*rest}", any(api_not_found))
        .layer(middleware::from_fn(csrf))
        .layer(middleware::from_fn_with_state(state.clone(), rate_limit))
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
/// GĐ1d23: đặt thêm `CLIENT_IP` cho rate limit (không ghi IP vào nhật ký).
async fn request_context(req: Request, next: Next) -> Response {
    let id = uuid::Uuid::new_v4().to_string();
    let (method, path) = (req.method().clone(), req.uri().path().to_owned());
    let ip = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip()).unwrap_or(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
    let mut resp = REQUEST_ID.scope(id.clone(), CLIENT_IP.scope(ip, next.run(req))).await;
    resp.headers_mut().insert("x-request-id", HeaderValue::from_str(&id).expect("uuid là ASCII"));
    tracing::info!(request_id = %id, %method, %path, status = resp.status().as_u16(), "request");
    resp
}

/// Phân lớp giới hạn tần suất theo phương thức và đường dẫn (spec d23 mục 5).
/// `PUT /v1/images/{id}/recipe` là tự lưu của Editor nên **không** bị đếm (FR-002 không liệt kê).
fn rate_class(method: &Method, path: &str) -> Option<RateClass> {
    if matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS) {
        return None;
    }
    if *method == Method::POST {
        match path {
            "/v1/auth/login" | "/v1/auth/register" | "/v1/auth/mfa/verify" | "/v1/auth/mfa/enroll" | "/v1/auth/mfa/enroll/confirm" | "/v1/auth/token" | "/v1/auth/token/refresh" | "/v1/admin/invites" => return Some(RateClass::Auth),
            "/v1/exports" => return Some(RateClass::Export),
            p if p.ends_with("/ai-edit") || p.ends_with("/ai-plan") || p == "/v1/themes/generate" => return Some(RateClass::Ai),
            _ => return Some(RateClass::Write),
        }
    }
    if *method == Method::PUT && path.starts_with("/v1/images/") && path.ends_with("/recipe") {
        return None;
    }
    if matches!(*method, Method::PUT | Method::DELETE | Method::PATCH) {
        return Some(RateClass::Write);
    }
    None
}

/// Giới hạn tần suất (FR-002): lớp `auth` theo IP, các lớp còn lại theo người dùng (không xác định được thì theo IP).
async fn rate_limit(State(st): State<AppState>, req: Request, next: Next) -> Response {
    if st.config.rate_limit_disabled {
        return next.run(req).await;
    }
    let Some(class) = rate_class(req.method(), req.uri().path()) else { return next.run(req).await };
    let ip = CLIENT_IP.try_with(|i| *i).unwrap_or(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
    let ident = if class == RateClass::Auth { None } else { identify_request(&st, req.headers()).await };
    let key = match &ident {
        Some(u) => format!("u:{}", u.user.id),
        None => format!("ip:{ip}"),
    };
    match st.rate.check(class, &key, st.now()) {
        Decision::Allow => next.run(req).await,
        Decision::Limited { retry_after, first } => {
            if first {
                // Lấy mẫu: một dòng cho mỗi khóa mỗi cửa sổ. Không ghi IP vào nhật ký (Q-032).
                let user = ident.as_ref().map(|u| u.user.id.as_str());
                audit_result(&st, user, "rate_limited", None, "denied").await;
            }
            ApiError::rate_limited(retry_after).into_response()
        }
    }
}

/// Mọi phương thức thay đổi dữ liệu bắt buộc tiêu đề `X-EDP-Request: 1` (spec mục 4.6).
/// GĐ1d23: yêu cầu có `Authorization: Bearer` bỏ qua (không có nguy cơ CSRF; trình duyệt không tự gắn tiêu đề này).
async fn csrf(req: Request, next: Next) -> Response {
    let safe = matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    let bearer = req.headers().get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with("Bearer "));
    if !safe && !bearer && req.headers().get("x-edp-request").map(|v| v.as_bytes()) != Some(b"1") {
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

/// Người dùng đã xác thực, qua cookie phiên **hoặc** `Authorization: Bearer` (GĐ1d23, DEC-046).
/// Bộ trích xuất này không kiểm cổng đổi mật khẩu (dùng cho `me`, `logout`, `password`).
pub struct AuthUser {
    pub user: UserRow,
    /// Phiên cookie đã dùng; `None` khi xác thực bằng Bearer.
    pub session_id: Option<String>,
    pub via_bearer: bool,
}

/// Cookie phiên hợp lệ; `Ok(None)` khi không có cookie, cookie không dùng được hoặc đã quá hạn.
async fn session_from_cookie(state: &AppState, headers: &HeaderMap) -> Result<Option<AuthUser>, ApiError> {
    let Some(token) = cookie_value(headers, SESSION_COOKIE) else { return Ok(None) };
    let sid = auth::hash_token(&token);
    let now = state.now();
    let Some(s) = state.store.find_session(&sid).await? else { return Ok(None) };
    let Some(last) = parse(&s.last_seen_at) else { return Ok(None) };
    if now - last > Duration::seconds(state.config.session_idle_seconds) {
        return Ok(None);
    }
    let Some(user) = state.store.find_user_by_id(&s.user_id).await?.filter(|u| u.disabled_at.is_none()) else { return Ok(None) };
    if now - last >= Duration::seconds(TOUCH_SECONDS) {
        state.store.touch_session(&sid, &fmt(now)).await?;
    }
    Ok(Some(AuthUser { user, session_id: Some(sid), via_bearer: false }))
}

/// Bearer JWT hợp lệ: chữ ký, hạn, `typ`, `ver` khớp `user.token_version`, tài khoản chưa khóa.
async fn bearer_user(state: &AppState, headers: &HeaderMap) -> Result<Option<AuthUser>, ApiError> {
    let Some(raw) = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")) else { return Ok(None) };
    let Some(key) = state.config.jwt_key.as_deref() else { return Err(ApiError::auth_not_configured()) };
    let claims = crate::tokens::decode_access(key, raw.trim()).map_err(|_| ApiError::token_invalid())?;
    if claims.typ != "access" {
        return Err(ApiError::token_invalid());
    }
    let Some(user) = state.store.find_user_by_id(&claims.sub).await?.filter(|u| u.disabled_at.is_none()) else { return Err(ApiError::auth_required()) };
    if claims.ver != user.token_version {
        return Err(ApiError::auth_required());
    }
    Ok(Some(AuthUser { user, session_id: None, via_bearer: true }))
}

/// Nhận diện cho rate limit: không trả lỗi, chỉ `None` khi không xác định được.
async fn identify_request(state: &AppState, headers: &HeaderMap) -> Option<AuthUser> {
    match bearer_user(state, headers).await {
        Ok(Some(u)) => return Some(u),
        Ok(None) => {}
        Err(_) => return None,
    }
    session_from_cookie(state, headers).await.ok().flatten()
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        if parts.headers.contains_key(header::AUTHORIZATION) {
            return bearer_user(state, &parts.headers).await?.ok_or_else(ApiError::auth_required);
        }
        session_from_cookie(state, &parts.headers).await?.ok_or_else(ApiError::auth_required)
    }
}

/// Phiên hợp lệ (cookie hoặc Bearer).
pub type SessionUser = AuthUser;

/// Phiên hợp lệ và đã đổi mật khẩu tạm (AC-FR-003-04).
pub struct ActiveUser(pub UserRow);

impl FromRequestParts<AppState> for ActiveUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let s = AuthUser::from_request_parts(parts, state).await?;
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
    json!({"id": u.id, "email": u.email, "is_admin": u.is_admin, "must_change_password": u.must_change_password, "mfa_enabled": u.mfa_enabled})
}

fn summary_json(u: &UserRow) -> Value {
    json!({"id": u.id, "email": u.email, "is_admin": u.is_admin, "must_change_password": u.must_change_password, "mfa_enabled": u.mfa_enabled, "disabled_at": u.disabled_at, "created_at": u.created_at, "quota_bytes": u.quota_bytes})
}

/// Ghi nhật ký; lỗi ghi chỉ log, không làm hỏng yêu cầu. `request_id` lấy từ middleware (GĐ1d23, FR-035).
pub async fn audit(st: &AppState, user: Option<&str>, action: &str, target: Option<&str>) {
    audit_result(st, user, action, target, "ok").await;
}

/// Như `audit` nhưng ghi kết quả khác `ok` (`denied`, `recovery`, `reuse_detected`).
pub async fn audit_result(st: &AppState, user: Option<&str>, action: &str, target: Option<&str>, result: &str) {
    let request_id = REQUEST_ID.try_with(|r| r.clone()).ok();
    if let Err(e) = st.store.add_audit(user, action, target, request_id.as_deref(), result, &fmt(st.now())).await {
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
    let user = authenticate(&st, &b.email, b.password).await?;
    let secure = transport_secure(&st.config) && st.mfa.is_some();
    if secure && user.mfa_enabled {
        let (ticket, expires_in) = make_ticket(&st, &user.id, "verify").await?;
        return Ok(Json(json!({"mfa_required": true, "ticket": ticket, "expires_in": expires_in})).into_response());
    }
    if secure && user.is_admin && !user.mfa_enabled {
        let (ticket, expires_in) = make_ticket(&st, &user.id, "enroll").await?;
        return Ok(Json(json!({"mfa_setup_required": true, "ticket": ticket, "expires_in": expires_in})).into_response());
    }
    if !secure && user.is_admin && !user.mfa_enabled {
        // Chưa có TLS và bind ra mạng: không ép MFA để quản trị không tự khóa (spec mục 10.2).
        tracing::warn!(user = %user.id, "MFA_SKIPPED_INSECURE");
    }
    open_session(&st, &user, "ok").await
}

/// Kiểm email/mật khẩu và khóa đăng nhập sai (FR-002); trả người dùng khi đúng.
async fn authenticate(st: &AppState, email: &str, password: String) -> Result<UserRow, ApiError> {
    let now = st.now();
    let now_s = fmt(now);
    let user = match auth::normalize_email(email) {
        Some(e) => st.store.find_user_by_email(&e).await?,
        None => None,
    };
    let Some(user) = user else {
        let _ = tokio::task::spawn_blocking(move || auth::verify_dummy(&password)).await;
        audit(st, None, "login_failed", None).await;
        return Err(ApiError::auth_invalid());
    };
    let ok = verify_blocking(password, user.password_hash.clone()).await;
    let locked = user.locked_until.as_deref().and_then(parse).is_some_and(|t| t > now);
    if user.disabled_at.is_some() || locked {
        audit(st, Some(&user.id), "login_failed", None).await;
        return Err(ApiError::auth_invalid());
    }
    if !ok {
        let in_window = user.first_failed_at.as_deref().and_then(parse).is_some_and(|f| now - f <= Duration::seconds(FAIL_WINDOW_SECONDS));
        let (count, first) = match (&user.first_failed_at, in_window) {
            (Some(f), true) => (user.failed_count + 1, f.clone()),
            _ => (1, now_s),
        };
        let lock = (count >= MAX_FAILED).then(|| fmt(now + Duration::seconds(LOCK_SECONDS)));
        st.store.set_failures(&user.id, count, Some(&first), lock.as_deref()).await?;
        audit(st, Some(&user.id), "login_failed", None).await;
        return Err(ApiError::auth_invalid());
    }
    if user.failed_count != 0 || user.first_failed_at.is_some() || user.locked_until.is_some() {
        st.store.set_failures(&user.id, 0, None, None).await?;
    }
    Ok(user)
}

/// Mở phiên cookie và ghi nhật ký `login` (`result`: `ok` hoặc `recovery`).
async fn open_session(st: &AppState, user: &UserRow, result: &str) -> Result<Response, ApiError> {
    let token = auth::new_session_token();
    st.store.create_session(&auth::hash_token(&token), &user.id, &fmt(st.now())).await?;
    audit_result(st, Some(&user.id), "login", None, result).await;
    Ok((StatusCode::OK, [(header::SET_COOKIE, session_cookie(&token, st.config.cookie_secure))], Json(me_json(user))).into_response())
}

async fn logout(State(st): State<AppState>, s: SessionUser) -> Result<Response, ApiError> {
    match (&s.session_id, s.via_bearer) {
        (Some(sid), _) => st.store.revoke_session(sid, &fmt(st.now())).await?,
        // GĐ1d23: đăng xuất bằng Bearer tăng `token_version` (thu hồi mọi access token của người dùng).
        (None, true) => st.store.bump_token_version(&s.user.id).await?,
        (None, false) => {}
    }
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
    st.store.revoke_user_sessions(&s.user.id, s.session_id.as_deref(), &fmt(st.now())).await?;
    // GĐ1d23: đổi mật khẩu thu hồi mọi JWT cũ.
    st.store.bump_token_version(&s.user.id).await?;
    audit(&st, Some(&s.user.id), "password_change", Some(&s.user.id)).await;
    Ok(StatusCode::NO_CONTENT)
}

// ----- xác thực v2: MFA, JWT, lời mời (GĐ1d23, CR-008) -----

/// Giao thông an toàn: chỉ khi bind loopback (chưa có TLS, spec mục 10.2).
fn transport_secure(config: &Config) -> bool {
    config.bind.ip().is_loopback()
}

fn mfa_keys(st: &AppState) -> Result<Arc<crate::mfa::MfaKeys>, ApiError> {
    st.mfa.clone().ok_or_else(ApiError::auth_not_configured)
}

const MFA_MAX_FAILED: i64 = 5;
const MFA_LOCK_SECONDS: i64 = 900;
const MFA_WINDOW_SECONDS: i64 = 900;

/// Tạo vé dùng một lần (chỉ băm nằm trong cơ sở dữ liệu); trả (vé, số giây còn hạn).
async fn make_ticket(st: &AppState, user_id: &str, purpose: &str) -> Result<(String, i64), ApiError> {
    let ticket = crate::mfa::new_ticket();
    let now = st.now();
    let ttl = st.config.mfa_ticket_seconds;
    st.store
        .create_ticket(&auth::hash_token(&ticket), user_id, purpose, &fmt(now), &fmt(now + Duration::seconds(ttl)))
        .await?;
    Ok((ticket, ttl))
}

/// Kiểm vé còn hạn, đúng mục đích và người dùng chưa khóa; trả (id đã băm, người dùng).
async fn load_ticket(st: &AppState, ticket: &str, purpose: &str) -> Result<(String, UserRow), ApiError> {
    let id = auth::hash_token(ticket.trim());
    let row = st.store.find_ticket(&id).await?.ok_or_else(ApiError::mfa_ticket_invalid)?;
    let now = st.now();
    if row.purpose != purpose || parse(&row.expires_at).is_none_or(|e| e <= now) {
        return Err(ApiError::mfa_ticket_invalid());
    }
    let user = st
        .store
        .find_user_by_id(&row.user_id)
        .await?
        .filter(|u| u.disabled_at.is_none())
        .ok_or_else(ApiError::mfa_ticket_invalid)?;
    Ok((id, user))
}

/// Đếm một lần nhập mã sai; trả `true` khi vừa chạm ngưỡng khóa.
async fn record_mfa_failure(st: &AppState, user: &UserRow) -> Result<bool, ApiError> {
    let now = st.now();
    let in_window = user
        .mfa_first_failed_at
        .as_deref()
        .and_then(parse)
        .is_some_and(|f| now - f <= Duration::seconds(MFA_WINDOW_SECONDS));
    let (count, first) = match (&user.mfa_first_failed_at, in_window) {
        (Some(f), true) => (user.mfa_failed_count + 1, f.clone()),
        _ => (1, fmt(now)),
    };
    let locked = count >= MFA_MAX_FAILED;
    let lock = locked.then(|| fmt(now + Duration::seconds(MFA_LOCK_SECONDS)));
    st.store.set_mfa_failures(&user.id, if locked { 0 } else { count }, Some(&first), lock.as_deref()).await?;
    audit_result(st, Some(&user.id), "mfa_verify_failed", Some(&user.id), "denied").await;
    Ok(locked)
}

/// Kiểm TOTP (6 chữ số) hoặc mã khôi phục; tiêu vé khi đúng. Trả (người dùng, `ok` hoặc `recovery`).
async fn verify_mfa(st: &AppState, ticket: &str, otp: &str) -> Result<(UserRow, &'static str), ApiError> {
    let keys = mfa_keys(st)?;
    let (id, user) = load_ticket(st, ticket, "verify").await?;
    if !user.mfa_enabled {
        return Err(ApiError::mfa_invalid());
    }
    let now = st.now();
    if user.mfa_locked_until.as_deref().and_then(parse).is_some_and(|t| t > now) {
        return Err(ApiError::mfa_locked());
    }
    let secret = keys.decrypt(user.mfa_secret_enc.as_deref().ok_or_else(ApiError::mfa_invalid)?).ok_or_else(ApiError::internal)?;
    let otp = otp.trim();
    let digits = otp.len() == 6 && otp.chars().all(|c| c.is_ascii_digit());
    if digits {
        if let Some(step) = crate::mfa::verify_totp(&secret, &user.email, otp, now) {
            if user.mfa_last_step.is_none_or(|last| step > last) {
                st.store.set_mfa_last_step(&user.id, step).await?;
                st.store.set_mfa_failures(&user.id, 0, None, None).await?;
                st.store.use_ticket(&id, &fmt(now)).await?;
                return Ok((user, "ok"));
            }
        }
    } else {
        let code_hash = crate::mfa::hash_recovery(otp);
        if let Some(code_id) = st.store.find_unused_recovery_code(&user.id, &code_hash).await? {
            st.store.use_recovery_code(code_id, &fmt(now)).await?;
            st.store.set_mfa_failures(&user.id, 0, None, None).await?;
            st.store.use_ticket(&id, &fmt(now)).await?;
            return Ok((user, "recovery"));
        }
    }
    if record_mfa_failure(st, &user).await? {
        return Err(ApiError::mfa_locked());
    }
    Err(ApiError::mfa_invalid())
}

#[derive(Deserialize)]
struct TicketBody {
    /// Vé `enroll` từ đăng nhập (quản trị lần đầu). Bỏ trống khi người dùng đã đăng nhập tự bật MFA.
    ticket: Option<String>,
}

/// Bước 1 bật MFA: sinh secret + mã khôi phục; vé **chưa** bị tiêu (spec 4.2).
/// GĐ1d23 bổ sung: người dùng thường đã đăng nhập tự bật MFA bằng phiên (FR-047 "tùy chọn"), không cần vé.
async fn mfa_enroll(State(st): State<AppState>, headers: HeaderMap, Json(b): Json<TicketBody>) -> Result<Json<Value>, ApiError> {
    if !transport_secure(&st.config) {
        return Err(ApiError::insecure_transport());
    }
    let keys = mfa_keys(&st)?;
    let user = match b.ticket.as_deref() {
        Some(ticket) => load_ticket(&st, ticket, "enroll").await?.1,
        None => session_from_cookie(&st, &headers).await?.map(|a| a.user).ok_or_else(ApiError::auth_required)?,
    };
    if user.mfa_enabled {
        return Err(ApiError::mfa_invalid());
    }
    let secret = crate::mfa::new_secret();
    let codes = crate::mfa::new_recovery_codes();
    let hashes: Vec<String> = codes.iter().map(|c| crate::mfa::hash_recovery(c)).collect();
    let now = fmt(st.now());
    st.store.replace_recovery_codes(&user.id, &hashes, &now).await?;
    st.store.set_mfa_secret(&user.id, &keys.encrypt(&secret)).await?;
    audit(&st, Some(&user.id), "mfa_enroll_start", Some(&user.id)).await;
    let url = crate::mfa::otpauth_url(&secret, &user.email).ok_or_else(ApiError::internal)?;
    Ok(Json(json!({"secret": secret, "otpauth_url": url, "recovery_codes": codes})))
}

#[derive(Deserialize)]
struct ConfirmBody {
    /// Vé `enroll` (quản trị lần đầu); bỏ trống khi dùng phiên đã đăng nhập.
    ticket: Option<String>,
    otp: String,
}

/// Bước 2 bật MFA: xác nhận TOTP, bật MFA, tiêu vé (nếu có) và mở phiên.
async fn mfa_enroll_confirm(State(st): State<AppState>, headers: HeaderMap, Json(b): Json<ConfirmBody>) -> Result<Response, ApiError> {
    if !transport_secure(&st.config) {
        return Err(ApiError::insecure_transport());
    }
    let keys = mfa_keys(&st)?;
    let (id, user) = match b.ticket.as_deref() {
        Some(ticket) => load_ticket(&st, ticket, "enroll").await?,
        None => {
            let user = session_from_cookie(&st, &headers).await?.map(|a| a.user).ok_or_else(ApiError::auth_required)?;
            (String::new(), user)
        }
    };
    if user.mfa_enabled {
        return Err(ApiError::mfa_invalid());
    }
    let secret = keys.decrypt(user.mfa_secret_enc.as_deref().ok_or_else(ApiError::mfa_invalid)?).ok_or_else(ApiError::internal)?;
    let now = st.now();
    let step = crate::mfa::verify_totp(&secret, &user.email, &b.otp, now)
        .filter(|step| user.mfa_last_step.is_none_or(|last| *step > last))
        .ok_or_else(ApiError::mfa_invalid)?;
    st.store.set_mfa_last_step(&user.id, step).await?;
    st.store.enable_mfa(&user.id, &fmt(now)).await?;
    if !id.is_empty() {
        st.store.use_ticket(&id, &fmt(now)).await?;
    }
    audit(&st, Some(&user.id), "mfa_enroll", Some(&user.id)).await;
    let fresh = st.store.find_user_by_id(&user.id).await?.ok_or_else(ApiError::internal)?;
    open_session(&st, &fresh, "ok").await
}

#[derive(Deserialize)]
struct VerifyBody {
    ticket: String,
    otp: String,
}

async fn mfa_verify(State(st): State<AppState>, Json(b): Json<VerifyBody>) -> Result<Response, ApiError> {
    if !transport_secure(&st.config) {
        return Err(ApiError::insecure_transport());
    }
    let (user, result) = verify_mfa(&st, &b.ticket, &b.otp).await?;
    open_session(&st, &user, result).await
}

#[derive(Deserialize)]
struct DisableBody {
    password: String,
    otp: String,
}

/// Người dùng thường tắt MFA (quản trị bị từ chối); cần mật khẩu **và** TOTP.
async fn mfa_disable(State(st): State<AppState>, ActiveUser(user): ActiveUser, Json(b): Json<DisableBody>) -> Result<StatusCode, ApiError> {
    if user.is_admin {
        return Err(ApiError::mfa_required_for_admin());
    }
    if !user.mfa_enabled {
        return Err(ApiError::mfa_invalid());
    }
    if !verify_blocking(b.password, user.password_hash.clone()).await {
        return Err(ApiError::auth_invalid());
    }
    let keys = mfa_keys(&st)?;
    let secret = keys.decrypt(user.mfa_secret_enc.as_deref().ok_or_else(ApiError::mfa_invalid)?).ok_or_else(ApiError::internal)?;
    let step = crate::mfa::verify_totp(&secret, &user.email, &b.otp, st.now())
        .filter(|step| user.mfa_last_step.is_none_or(|last| *step > last))
        .ok_or_else(ApiError::mfa_invalid)?;
    st.store.set_mfa_last_step(&user.id, step).await?;
    st.store.clear_mfa(&user.id).await?;
    st.store.bump_token_version(&user.id).await?;
    audit(&st, Some(&user.id), "mfa_disable", Some(&user.id)).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Quản trị đặt lại MFA của người khác (không cho tự đặt lại chính mình).
async fn mfa_reset(State(st): State<AppState>, AdminUser(admin): AdminUser, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    if id == admin.id {
        return Err(ApiError::new(StatusCode::CONFLICT, "CANNOT_RESET_SELF_MFA", "Không thể tự đặt lại MFA của mình"));
    }
    let target = target_user(&st, &id).await?;
    let now = fmt(st.now());
    st.store.clear_mfa(&target.id).await?;
    st.store.bump_token_version(&target.id).await?;
    st.store.revoke_user_sessions(&target.id, None, &now).await?;
    audit(&st, Some(&admin.id), "mfa_reset", Some(&target.id)).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Cấp cặp token cho client ngoài (không đặt cookie, spec 4.5).
async fn issue_tokens(st: &AppState, user: &UserRow) -> Result<Response, ApiError> {
    let key = st.config.jwt_key.as_deref().ok_or_else(ApiError::auth_not_configured)?;
    let now = st.now();
    let access = crate::tokens::issue_access(key, &user.id, user.token_version, st.config.jwt_access_seconds, now)
        .map_err(|e| {
            tracing::error!("không ký được JWT: {e}");
            ApiError::internal()
        })?;
    let refresh = crate::tokens::new_refresh();
    let id = uuid::Uuid::new_v4().to_string();
    let family = uuid::Uuid::new_v4().to_string();
    let expires = fmt(now + Duration::days(st.config.jwt_refresh_days));
    st.store
        .create_refresh(&id, &user.id, &family, &crate::tokens::hash_refresh(&refresh), &fmt(now), &expires)
        .await?;
    audit(st, Some(&user.id), "token_issue", Some(&user.id)).await;
    Ok(Json(json!({
        "access_token": access,
        "token_type": "Bearer",
        "expires_in": st.config.jwt_access_seconds,
        "refresh_token": refresh,
        "refresh_expires_in": st.config.jwt_refresh_days * 86_400,
    }))
    .into_response())
}

#[derive(Deserialize)]
struct TokenBody {
    email: Option<String>,
    password: Option<String>,
    ticket: Option<String>,
    otp: Option<String>,
}

async fn token_issue(State(st): State<AppState>, Json(b): Json<TokenBody>) -> Result<Response, ApiError> {
    if st.config.jwt_key.is_none() {
        return Err(ApiError::auth_not_configured());
    }
    if !transport_secure(&st.config) {
        return Err(ApiError::insecure_transport());
    }
    if let (Some(ticket), Some(otp)) = (b.ticket.as_deref(), b.otp.as_deref()) {
        let (user, _) = verify_mfa(&st, ticket, otp).await?;
        return issue_tokens(&st, &user).await;
    }
    let user = authenticate(&st, b.email.as_deref().unwrap_or(""), b.password.unwrap_or_default()).await?;
    if user.mfa_enabled && st.mfa.is_some() {
        let (ticket, expires_in) = make_ticket(&st, &user.id, "verify").await?;
        return Ok(Json(json!({"mfa_required": true, "ticket": ticket, "expires_in": expires_in})).into_response());
    }
    if user.is_admin && transport_secure(&st.config) && st.mfa.is_some() {
        let (ticket, expires_in) = make_ticket(&st, &user.id, "enroll").await?;
        return Ok(Json(json!({"mfa_setup_required": true, "ticket": ticket, "expires_in": expires_in})).into_response());
    }
    issue_tokens(&st, &user).await
}

#[derive(Deserialize)]
struct RefreshBody {
    refresh_token: String,
}

async fn token_refresh(State(st): State<AppState>, Json(b): Json<RefreshBody>) -> Result<Response, ApiError> {
    if st.config.jwt_key.is_none() {
        return Err(ApiError::auth_not_configured());
    }
    if !transport_secure(&st.config) {
        return Err(ApiError::insecure_transport());
    }
    let row = st
        .store
        .find_refresh_by_hash(&crate::tokens::hash_refresh(&b.refresh_token))
        .await?
        .ok_or_else(ApiError::token_invalid)?;
    let now = st.now();
    if row.used_at.is_some() {
        st.store.revoke_refresh_family(&row.family_id, &fmt(now)).await?;
        st.store.bump_token_version(&row.user_id).await?;
        audit_result(&st, Some(&row.user_id), "token_refresh", Some(&row.user_id), "reuse_detected").await;
        return Err(ApiError::token_reused());
    }
    if row.revoked_at.is_some() || parse(&row.expires_at).is_none_or(|e| e <= now) {
        return Err(ApiError::token_invalid());
    }
    let user = st
        .store
        .find_user_by_id(&row.user_id)
        .await?
        .filter(|u| u.disabled_at.is_none())
        .ok_or_else(ApiError::token_invalid)?;
    let new_token = crate::tokens::new_refresh();
    let new_id = uuid::Uuid::new_v4().to_string();
    st.store.use_refresh(&row.id, &new_id, &fmt(now)).await?;
    let expires = fmt(now + Duration::days(st.config.jwt_refresh_days));
    st.store
        .create_refresh(&new_id, &user.id, &row.family_id, &crate::tokens::hash_refresh(&new_token), &fmt(now), &expires)
        .await?;
    let key = st.config.jwt_key.as_deref().ok_or_else(ApiError::auth_not_configured)?;
    let access = crate::tokens::issue_access(key, &user.id, user.token_version, st.config.jwt_access_seconds, now)
        .map_err(|e| {
            tracing::error!("không ký được JWT: {e}");
            ApiError::internal()
        })?;
    audit(&st, Some(&user.id), "token_refresh", Some(&user.id)).await;
    Ok(Json(json!({
        "access_token": access,
        "token_type": "Bearer",
        "expires_in": st.config.jwt_access_seconds,
        "refresh_token": new_token,
        "refresh_expires_in": st.config.jwt_refresh_days * 86_400,
    }))
    .into_response())
}

async fn token_revoke(State(st): State<AppState>, Json(b): Json<RefreshBody>) -> Result<StatusCode, ApiError> {
    if !transport_secure(&st.config) {
        return Err(ApiError::insecure_transport());
    }
    if let Some(row) = st.store.find_refresh_by_hash(&crate::tokens::hash_refresh(&b.refresh_token)).await? {
        st.store.revoke_refresh_family(&row.family_id, &fmt(st.now())).await?;
        st.store.bump_token_version(&row.user_id).await?;
        audit(&st, Some(&row.user_id), "token_revoke", Some(&row.user_id)).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct RegisterBody {
    token: String,
    password: String,
}

/// Nhận lời mời: tạo tài khoản thường, tiêu lời mời, mở phiên (spec 4.6).
async fn register(State(st): State<AppState>, Json(b): Json<RegisterBody>) -> Result<Response, ApiError> {
    let invite = st
        .store
        .find_invite_by_hash(&crate::invite::hash_token(b.token.trim()))
        .await?
        .ok_or_else(ApiError::invite_invalid)?;
    let now = st.now();
    if crate::invite::status(invite.used_at.as_deref(), invite.revoked_at.as_deref(), &invite.expires_at, now) != "pending" {
        return Err(ApiError::invite_invalid());
    }
    if !auth::password_ok(&b.password) {
        return Err(weak());
    }
    let email = auth::normalize_email(&invite.email).ok_or_else(ApiError::invite_invalid)?;
    if st.store.find_user_by_email(&email).await?.is_some() {
        return Err(ApiError::invite_invalid());
    }
    let password_hash = hash_blocking(b.password).await?;
    let id = uuid::Uuid::new_v4().to_string();
    let now_s = fmt(now);
    if !st.store.create_user(&id, &email, &password_hash, false, false, &now_s).await? {
        return Err(ApiError::invite_invalid());
    }
    if !st.store.use_invite(&invite.id, &now_s).await? {
        return Err(ApiError::invite_invalid());
    }
    audit(&st, Some(&id), "invite_accept", Some(&invite.id)).await;
    let user = st.store.find_user_by_id(&id).await?.ok_or_else(ApiError::internal)?;
    open_session(&st, &user, "ok").await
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
    // GĐ1d23: khóa tài khoản thu hồi mọi JWT (spec 4.5).
    st.store.bump_token_version(&target.id).await?;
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
    // GĐ1d23: đặt lại mật khẩu thu hồi mọi JWT (spec 4.5).
    st.store.bump_token_version(&target.id).await?;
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

// ----- lời mời (GĐ1d23, FR-046) -----

#[derive(Deserialize)]
struct InviteBody {
    email: String,
}

async fn create_invite(State(st): State<AppState>, AdminUser(admin): AdminUser, Json(b): Json<InviteBody>) -> Result<Response, ApiError> {
    let email = auth::normalize_email(&b.email).ok_or_else(|| ApiError::bad_request("EMAIL_INVALID", "Email không hợp lệ"))?;
    if st.store.find_user_by_email(&email).await?.is_some() {
        return Err(ApiError::new(StatusCode::CONFLICT, "EMAIL_EXISTS", "Email đã được dùng"));
    }
    let now = st.now();
    if st.store.count_pending_invites(&admin.id, &fmt(now)).await? >= st.config.invite_max_pending {
        return Err(ApiError::invite_limit());
    }
    let token = crate::invite::new_token();
    let id = uuid::Uuid::new_v4().to_string();
    let expires = now + Duration::hours(st.config.invite_ttl_hours);
    st.store
        .create_invite(&id, &email, &crate::invite::hash_token(&token), &admin.id, &fmt(now), &fmt(expires))
        .await?;
    let link = crate::invite::link(&st.config.public_base_url, &token);
    let mut email_sent = false;
    if let Some(mailer) = st.mailer.clone() {
        match mailer.send_invite(&email, &link, st.config.invite_ttl_hours).await {
            Ok(()) => {
                email_sent = true;
                st.store.set_invite_email_sent(&id, true).await?;
                audit(&st, Some(&admin.id), "invite_email_sent", Some(&id)).await;
            }
            Err(e) => {
                // Không ghi địa chỉ người nhận vào log (spec mục 6).
                tracing::warn!(invite = %id, "gửi thư mời hỏng: {e}");
                audit(&st, Some(&admin.id), "invite_email_failed", Some(&id)).await;
            }
        }
    }
    audit(&st, Some(&admin.id), "invite_create", Some(&id)).await;
    Ok((StatusCode::CREATED, Json(json!({
        "id": id,
        "email": email,
        "expires_at": fmt(expires),
        "email_sent": email_sent,
        "link": link,
    })))
    .into_response())
}

async fn list_invites(State(st): State<AppState>, _a: AdminUser) -> Result<Json<Value>, ApiError> {
    let now = st.now();
    let items: Vec<Value> = st
        .store
        .list_invites(1000)
        .await?
        .iter()
        .map(|i| {
            json!({
                "id": i.id,
                "email": i.email,
                "created_at": i.created_at,
                "expires_at": i.expires_at,
                "status": crate::invite::status(i.used_at.as_deref(), i.revoked_at.as_deref(), &i.expires_at, now),
                "email_sent": i.email_sent,
            })
        })
        .collect();
    Ok(Json(json!({"items": items})))
}

async fn revoke_invite(State(st): State<AppState>, AdminUser(admin): AdminUser, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    if !st.store.revoke_invite(&id, &fmt(st.now())).await? {
        return Err(ApiError::not_found());
    }
    audit(&st, Some(&admin.id), "invite_revoke", Some(&id)).await;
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
    let items: Vec<Value> = rows
        .iter()
        .map(|r| json!({"id": r.id, "user_id": r.user_id, "action": r.action, "target_id": r.target_id, "request_id": r.request_id, "result": r.result, "created_at": r.created_at}))
        .collect();
    Ok(Json(json!({"items": items})))
}
