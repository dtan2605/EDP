//! Test tích hợp GĐ1d5a: SQLite tạm, gọi router bằng `tower` (không mở cổng), đồng hồ giả. Không cần GPU hay RAW.
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::{admin, router, AppState, Config, Store};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use time::OffsetDateTime;
use tower::ServiceExt;

const PW: &str = "mat-khau-manh-123";
const PW2: &str = "mat-khau-moi-4567";

struct Env {
    app: Router,
    state: AppState,
    offset: Arc<AtomicI64>,
    dir: PathBuf,
}

impl Env {
    fn advance(&self, seconds: i64) {
        self.offset.fetch_add(seconds, Ordering::SeqCst);
    }
    fn now(&self) -> OffsetDateTime {
        (self.state.clock)()
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn env_with(idle: i64) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-api-test-{}", uuid_like()));
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(dir.to_string_lossy().into_owned()),
        "EDP_SESSION_IDLE_SECONDS" => Some(idle.to_string()),
        _ => None,
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let base = OffsetDateTime::from_unix_timestamp(1_800_000_000).unwrap();
    let offset = Arc::new(AtomicI64::new(0));
    let o = offset.clone();
    let clock: edp_api::Clock = Arc::new(move || base + time::Duration::seconds(o.load(Ordering::SeqCst)));
    let state = AppState::new(store, Arc::new(cfg), clock);
    Env { app: router(state.clone()), state, offset, dir }
}

async fn env() -> Env {
    env_with(28800).await
}

fn uuid_like() -> String {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).unwrap();
    b.iter().map(|x| format!("{x:02x}")).collect()
}

struct Resp {
    status: StatusCode,
    cookie: Option<String>,
    body: String,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }
}

async fn call(app: &Router, method: Method, uri: &str, cookie: Option<&str>, csrf: bool, body: Option<Value>) -> Resp {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, format!("edp_session={c}"));
    }
    if csrf {
        req = req.header("x-edp-request", "1");
    }
    let req = match body {
        Some(b) => req.header(header::CONTENT_TYPE, "application/json").body(Body::from(b.to_string())).unwrap(),
        None => req.body(Body::empty()).unwrap(),
    };
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let cookie = resp.headers().get(header::SET_COOKIE).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    Resp { status, cookie, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn post(app: &Router, uri: &str, cookie: Option<&str>, body: Value) -> Resp {
    call(app, Method::POST, uri, cookie, true, Some(body)).await
}

async fn get(app: &Router, uri: &str, cookie: Option<&str>) -> Resp {
    call(app, Method::GET, uri, cookie, false, None).await
}

fn token_of(r: &Resp) -> String {
    let c = r.cookie.as_ref().expect("có Set-Cookie");
    c.split(';').next().unwrap().strip_prefix("edp_session=").unwrap().to_string()
}

async fn make_admin(e: &Env, email: &str) {
    admin::create_or_update_admin(&e.state.store, email, PW, e.now()).await.unwrap();
}

async fn login(e: &Env, email: &str, pw: &str) -> Resp {
    post(&e.app, "/v1/auth/login", None, json!({"email": email, "password": pw})).await
}

/// Quản trị đăng nhập và tạo `email` với mật khẩu tạm `PW`; trả mã phiên quản trị.
async fn admin_session_with_user(e: &Env, user_email: &str) -> String {
    make_admin(e, "admin@example.com").await;
    let a = login(e, "admin@example.com", PW).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.body);
    let tok = token_of(&a);
    let c = post(&e.app, "/v1/admin/users", Some(&tok), json!({"email": user_email, "temp_password": PW})).await;
    assert_eq!(c.status, StatusCode::CREATED, "{}", c.body);
    tok
}

/// Người dùng thường đã đổi mật khẩu tạm (mật khẩu hiện là `PW2`); trả mã phiên.
async fn user_ready(e: &Env, admin_tok: &str, user_email: &str) -> String {
    let _ = admin_tok;
    let l = login(e, user_email, PW).await;
    assert_eq!(l.status, StatusCode::OK, "{}", l.body);
    let tok = token_of(&l);
    let p = post(&e.app, "/v1/auth/password", Some(&tok), json!({"current": PW, "new": PW2})).await;
    assert_eq!(p.status, StatusCode::NO_CONTENT, "{}", p.body);
    tok
}

// ----- tiêu chí 1: đăng nhập -----

#[tokio::test]
async fn login_ok_returns_me_and_all_failures_look_the_same() {
    let e = env().await;
    admin_session_with_user(&e, "an@example.com").await;
    let ok = login(&e, "AN@Example.com ", PW).await;
    assert_eq!(ok.status, StatusCode::OK);
    assert_eq!(ok.json()["email"], "an@example.com");
    let tok = token_of(&ok);
    let cookie = ok.cookie.unwrap();
    assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict") && cookie.contains("Path=/"));
    assert!(!cookie.contains("Secure"), "EDP_COOKIE_SECURE mặc định tắt");
    let me = get(&e.app, "/v1/auth/me", Some(&tok)).await;
    assert_eq!(me.json()["email"], "an@example.com");
    assert_eq!(me.json()["must_change_password"], true);

    let wrong = login(&e, "an@example.com", "sai-mat-khau-lam").await;
    let nobody = login(&e, "khong-co@example.com", PW).await;
    let junk = login(&e, "khong-phai-email", PW).await;
    for r in [&wrong, &nobody, &junk] {
        assert_eq!(r.status, StatusCode::UNAUTHORIZED);
        assert_eq!(r.json()["code"], "AUTH_INVALID");
    }
    assert_eq!(wrong.json()["message"], nobody.json()["message"]);
    assert_eq!(wrong.json()["message"], junk.json()["message"]);
}

#[tokio::test]
async fn cookie_secure_flag_follows_config() {
    let dir = std::env::temp_dir().join(format!("edp-api-test-{}", uuid_like()));
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(dir.to_string_lossy().into_owned()),
        "EDP_COOKIE_SECURE" => Some("true".into()),
        _ => None,
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    admin::create_or_update_admin(&store, "a@example.com", PW, OffsetDateTime::now_utc()).await.unwrap();
    let state = AppState::new(store, Arc::new(cfg), edp_api::system_clock());
    let app = router(state);
    let r = post(&app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": PW})).await;
    assert!(r.cookie.unwrap().contains("; Secure"));
    let _ = std::fs::remove_dir_all(&dir);
}

// ----- tiêu chí 2: khóa tạm -----

#[tokio::test]
async fn five_wrong_logins_lock_even_the_right_password_then_unlock() {
    let e = env().await;
    admin_session_with_user(&e, "an@example.com").await;
    for i in 0..5 {
        let r = login(&e, "an@example.com", "sai-mat-khau-lam").await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "lần {i}");
    }
    assert_eq!(login(&e, "an@example.com", PW).await.status, StatusCode::UNAUTHORIZED, "lần 6 đúng mật khẩu vẫn bị từ chối");
    e.advance(14 * 60);
    assert_eq!(login(&e, "an@example.com", PW).await.status, StatusCode::UNAUTHORIZED, "đang khóa, chưa đủ 15 phút");
    e.advance(2 * 60);
    assert_eq!(login(&e, "an@example.com", PW).await.status, StatusCode::OK, "hết khóa (khóa không bị kéo dài)");
}

#[tokio::test]
async fn failures_outside_the_window_do_not_add_up() {
    let e = env().await;
    admin_session_with_user(&e, "an@example.com").await;
    for _ in 0..4 {
        login(&e, "an@example.com", "sai-mat-khau-lam").await;
    }
    e.advance(16 * 60);
    login(&e, "an@example.com", "sai-mat-khau-lam").await; // đếm lại từ 1
    assert_eq!(login(&e, "an@example.com", PW).await.status, StatusCode::OK);
}

#[tokio::test]
async fn a_good_login_resets_the_failure_counter() {
    let e = env().await;
    admin_session_with_user(&e, "an@example.com").await;
    for _ in 0..4 {
        login(&e, "an@example.com", "sai-mat-khau-lam").await;
    }
    assert_eq!(login(&e, "an@example.com", PW).await.status, StatusCode::OK);
    for _ in 0..4 {
        login(&e, "an@example.com", "sai-mat-khau-lam").await;
    }
    assert_eq!(login(&e, "an@example.com", PW).await.status, StatusCode::OK, "4 + đúng + 4 chưa đủ 5 liên tiếp");
}

// ----- tiêu chí 3: phiên -----

#[tokio::test]
async fn session_expires_after_idle_and_activity_keeps_it_alive() {
    let e = env_with(600).await;
    make_admin(&e, "a@example.com").await;
    let tok = token_of(&login(&e, "a@example.com", PW).await);
    e.advance(400);
    assert_eq!(get(&e.app, "/v1/auth/me", Some(&tok)).await.status, StatusCode::OK);
    e.advance(400); // 400 s kể từ lần dùng gần nhất, tổng 800 > 600 nhưng có hoạt động
    assert_eq!(get(&e.app, "/v1/auth/me", Some(&tok)).await.status, StatusCode::OK);
    e.advance(601);
    let r = get(&e.app, "/v1/auth/me", Some(&tok)).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert_eq!(r.json()["code"], "AUTH_REQUIRED");
}

#[tokio::test]
async fn no_cookie_or_unknown_cookie_is_auth_required() {
    let e = env().await;
    assert_eq!(get(&e.app, "/v1/auth/me", None).await.json()["code"], "AUTH_REQUIRED");
    assert_eq!(get(&e.app, "/v1/auth/me", Some("khong-phai-ma-phien")).await.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn logout_revokes_the_session() {
    let e = env().await;
    make_admin(&e, "a@example.com").await;
    let tok = token_of(&login(&e, "a@example.com", PW).await);
    let out = post(&e.app, "/v1/auth/logout", Some(&tok), json!({})).await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);
    assert!(out.cookie.unwrap().contains("Max-Age=0"));
    assert_eq!(get(&e.app, "/v1/auth/me", Some(&tok)).await.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn changing_password_revokes_other_sessions_only() {
    let e = env().await;
    make_admin(&e, "a@example.com").await;
    let t1 = token_of(&login(&e, "a@example.com", PW).await);
    let t2 = token_of(&login(&e, "a@example.com", PW).await);
    let bad = post(&e.app, "/v1/auth/password", Some(&t1), json!({"current": "sai-mat-khau-lam", "new": PW2})).await;
    assert_eq!(bad.json()["code"], "AUTH_INVALID");
    let weak = post(&e.app, "/v1/auth/password", Some(&t1), json!({"current": PW, "new": "ngan"})).await;
    assert_eq!(weak.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(weak.json()["code"], "PASSWORD_TOO_WEAK");
    let ok = post(&e.app, "/v1/auth/password", Some(&t1), json!({"current": PW, "new": PW2})).await;
    assert_eq!(ok.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&e.app, "/v1/auth/me", Some(&t1)).await.status, StatusCode::OK, "phiên đang dùng còn");
    assert_eq!(get(&e.app, "/v1/auth/me", Some(&t2)).await.status, StatusCode::UNAUTHORIZED, "phiên khác bị thu hồi");
    assert_eq!(login(&e, "a@example.com", PW).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(login(&e, "a@example.com", PW2).await.status, StatusCode::OK);
}

// ----- tiêu chí 4: quản trị -----

#[tokio::test]
async fn admin_creates_users_duplicates_conflict_and_no_self_registration() {
    let e = env().await;
    let adm = admin_session_with_user(&e, "an@example.com").await;
    let dup = post(&e.app, "/v1/admin/users", Some(&adm), json!({"email": "AN@example.com", "temp_password": PW})).await;
    assert_eq!(dup.status, StatusCode::CONFLICT);
    assert_eq!(dup.json()["code"], "EMAIL_EXISTS");
    let bad_email = post(&e.app, "/v1/admin/users", Some(&adm), json!({"email": "khong-hop-le", "temp_password": PW})).await;
    assert_eq!(bad_email.json()["code"], "EMAIL_INVALID");
    let weak = post(&e.app, "/v1/admin/users", Some(&adm), json!({"email": "b@example.com", "temp_password": "ngan"})).await;
    assert_eq!(weak.json()["code"], "PASSWORD_TOO_WEAK");
    let list = get(&e.app, "/v1/admin/users", Some(&adm)).await;
    assert_eq!(list.json()["items"].as_array().unwrap().len(), 2);
    for item in list.json()["items"].as_array().unwrap() {
        assert!(item.get("password_hash").is_none());
    }
    // Không có đường tự đăng ký công khai: chỉ nhận lời mời (GĐ1d23, FR-046).
    let reg = post(&e.app, "/v1/auth/register", None, json!({"token": "khong-hop-le", "password": PW})).await;
    assert_eq!(reg.status, StatusCode::UNPROCESSABLE_ENTITY, "lời mời không hợp lệ bị từ chối");
    assert_eq!(reg.json()["code"], "INVITE_INVALID");
    for uri in ["/v1/users", "/v1/auth/signup"] {
        let r = post(&e.app, uri, None, json!({"email": "x@example.com", "password": PW})).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[tokio::test]
async fn non_admin_gets_403_and_anonymous_gets_401_on_admin_routes() {
    let e = env().await;
    let adm = admin_session_with_user(&e, "an@example.com").await;
    let user = user_ready(&e, &adm, "an@example.com").await;
    for (m, uri) in [(Method::GET, "/v1/admin/users"), (Method::GET, "/v1/admin/audit"), (Method::POST, "/v1/admin/users")] {
        let r = call(&e.app, m.clone(), uri, Some(&user), true, Some(json!({"email": "x@example.com", "temp_password": PW}))).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{uri}");
        assert_eq!(r.json()["code"], "FORBIDDEN");
        let r = call(&e.app, m, uri, None, true, Some(json!({}))).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{uri}");
    }
}

#[tokio::test]
async fn lock_revokes_sessions_blocks_login_and_unlock_restores() {
    let e = env().await;
    let adm = admin_session_with_user(&e, "an@example.com").await;
    let user = user_ready(&e, &adm, "an@example.com").await;
    let id = get(&e.app, "/v1/auth/me", Some(&user)).await.json()["id"].as_str().unwrap().to_string();
    assert_eq!(post(&e.app, &format!("/v1/admin/users/{id}/lock"), Some(&adm), json!({})).await.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&e.app, "/v1/auth/me", Some(&user)).await.status, StatusCode::UNAUTHORIZED, "phiên bị thu hồi");
    assert_eq!(login(&e, "an@example.com", PW2).await.status, StatusCode::UNAUTHORIZED, "tài khoản bị khóa");
    assert_eq!(post(&e.app, &format!("/v1/admin/users/{id}/unlock"), Some(&adm), json!({})).await.status, StatusCode::NO_CONTENT);
    assert_eq!(login(&e, "an@example.com", PW2).await.status, StatusCode::OK, "dữ liệu và mật khẩu còn nguyên");
}

#[tokio::test]
async fn admin_cannot_lock_self_and_unknown_user_is_404() {
    let e = env().await;
    let adm = admin_session_with_user(&e, "an@example.com").await;
    let me_id = get(&e.app, "/v1/auth/me", Some(&adm)).await.json()["id"].as_str().unwrap().to_string();
    let r = post(&e.app, &format!("/v1/admin/users/{me_id}/lock"), Some(&adm), json!({})).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.json()["code"], "CANNOT_LOCK_SELF");
    assert_eq!(post(&e.app, "/v1/admin/users/khong-co/lock", Some(&adm), json!({})).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn reset_password_forces_change_clears_lock_and_revokes_sessions() {
    let e = env().await;
    let adm = admin_session_with_user(&e, "an@example.com").await;
    let user = user_ready(&e, &adm, "an@example.com").await;
    let id = get(&e.app, "/v1/auth/me", Some(&user)).await.json()["id"].as_str().unwrap().to_string();
    for _ in 0..5 {
        login(&e, "an@example.com", "sai-mat-khau-lam").await;
    }
    let r = post(&e.app, &format!("/v1/admin/users/{id}/reset-password"), Some(&adm), json!({"temp_password": "mat-khau-tam-9876"})).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&e.app, "/v1/auth/me", Some(&user)).await.status, StatusCode::UNAUTHORIZED);
    let l = login(&e, "an@example.com", "mat-khau-tam-9876").await;
    assert_eq!(l.status, StatusCode::OK, "đặt lại xóa cả khóa tạm");
    assert_eq!(l.json()["must_change_password"], true);
}

// ----- tiêu chí 5: cổng đổi mật khẩu -----

#[tokio::test]
async fn temp_password_user_can_only_use_me_logout_password() {
    let e = env().await;
    let adm = admin_session_with_user(&e, "an@example.com").await;
    let _ = adm;
    let tok = token_of(&login(&e, "an@example.com", PW).await);
    assert_eq!(get(&e.app, "/v1/auth/me", Some(&tok)).await.status, StatusCode::OK);
    let r = get(&e.app, "/v1/admin/users", Some(&tok)).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert_eq!(r.json()["code"], "PASSWORD_CHANGE_REQUIRED");
    let p = post(&e.app, "/v1/auth/password", Some(&tok), json!({"current": PW, "new": PW2})).await;
    assert_eq!(p.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&e.app, "/v1/auth/me", Some(&tok)).await.json()["must_change_password"], false);
}

// ----- tiêu chí 6: CSRF -----

#[tokio::test]
async fn state_changing_requests_need_the_csrf_header() {
    let e = env().await;
    make_admin(&e, "a@example.com").await;
    let r = call(&e.app, Method::POST, "/v1/auth/login", None, false, Some(json!({"email": "a@example.com", "password": PW}))).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert_eq!(r.json()["code"], "CSRF_HEADER_REQUIRED");
    let ok = login(&e, "a@example.com", PW).await;
    assert_eq!(ok.status, StatusCode::OK);
    let tok = token_of(&ok);
    let out = call(&e.app, Method::POST, "/v1/auth/logout", Some(&tok), false, Some(json!({}))).await;
    assert_eq!(out.status, StatusCode::FORBIDDEN);
    assert_eq!(get(&e.app, "/v1/auth/me", Some(&tok)).await.status, StatusCode::OK, "GET không cần tiêu đề");
}

// ----- tiêu chí 7: nhật ký -----

#[tokio::test]
async fn audit_records_actions_without_secrets_and_purges_by_age() {
    let e = env().await;
    let adm = admin_session_with_user(&e, "an@example.com").await;
    login(&e, "an@example.com", "sai-mat-khau-lam").await;
    let user = user_ready(&e, &adm, "an@example.com").await;
    post(&e.app, "/v1/auth/logout", Some(&user), json!({})).await;
    let a = get(&e.app, "/v1/admin/audit?limit=1000", Some(&adm)).await;
    assert_eq!(a.status, StatusCode::OK);
    let actions: Vec<String> = a.json()["items"].as_array().unwrap().iter().map(|i| i["action"].as_str().unwrap().to_string()).collect();
    for want in ["login", "login_failed", "logout", "account_create", "password_change"] {
        assert!(actions.iter().any(|x| x == want), "thiếu {want}: {actions:?}");
    }
    assert!(!a.body.contains(PW) && !a.body.contains(PW2) && !a.body.contains("argon2"), "nhật ký không chứa mật khẩu hay băm");
    // khoảng thời gian
    assert_eq!(get(&e.app, "/v1/admin/audit?from=khong-hop-le", Some(&adm)).await.json()["code"], "BAD_QUERY");
    let none = get(&e.app, "/v1/admin/audit?to=2000-01-01T00:00:00Z", Some(&adm)).await;
    assert_eq!(none.json()["items"].as_array().unwrap().len(), 0);
    // dọn: sau 89 ngày còn, sau 91 ngày mất; phiên quá hạn bị xóa
    let (sessions, gone, _auth) = edp_api::tasks::purge(&e.state.store, e.now() + time::Duration::days(89), 28800, 90).await.unwrap();
    assert_eq!(gone, 0, "89 ngày chưa quá hạn nhật ký");
    assert!(sessions > 0, "phiên không hoạt động quá 8 giờ bị xóa");
    let (_, gone, _auth) = edp_api::tasks::purge(&e.state.store, e.now() + time::Duration::days(91), 28800, 90).await.unwrap();
    assert!(gone > 0, "91 ngày quá hạn nhật ký 90 ngày");
}

// ----- tiêu chí 8: không lộ bí mật -----

#[tokio::test]
async fn responses_never_contain_password_hashes() {
    let e = env().await;
    let adm = admin_session_with_user(&e, "an@example.com").await;
    for r in [
        get(&e.app, "/v1/admin/users", Some(&adm)).await,
        get(&e.app, "/v1/auth/me", Some(&adm)).await,
        login(&e, "an@example.com", PW).await,
        login(&e, "an@example.com", "sai-mat-khau-lam").await,
    ] {
        assert!(!r.body.contains("argon2") && !r.body.contains("password_hash") && !r.body.contains(PW), "{}", r.body);
    }
}

// ----- health và request_id -----

#[tokio::test]
async fn health_endpoints_and_request_id() {
    let e = env().await;
    assert_eq!(get(&e.app, "/healthz", None).await.status, StatusCode::OK);
    assert_eq!(get(&e.app, "/readyz", None).await.status, StatusCode::OK);
    let err = get(&e.app, "/v1/auth/me", None).await;
    assert!(err.json()["request_id"].as_str().is_some_and(|s| s.len() == 36), "lỗi có request_id: {}", err.body);
    // thư mục dữ liệu không ghi được (không tồn tại, cơ sở dữ liệu ở nơi khác): readyz 503, không lộ đường dẫn
    let missing = e.dir.join("khong-ton-tai");
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(missing.to_string_lossy().into_owned()),
        "EDP_DB_PATH" => Some(e.dir.join("edp.sqlite").to_string_lossy().into_owned()),
        _ => None,
    })
    .unwrap();
    let app = router(AppState::new(e.state.store.clone(), Arc::new(cfg), e.state.clock.clone()));
    let r = get(&app, "/readyz", None).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(r.json()["failed"].as_array().unwrap().iter().any(|v| v == "data_dir"));
    assert!(!r.body.contains(&*missing.to_string_lossy()) && !r.body.contains("khong-ton-tai"));
}

// ----- create-admin và cấu hình -----

#[tokio::test]
async fn create_admin_creates_then_resets_existing_account() {
    let e = env().await;
    let id = admin::create_or_update_admin(&e.state.store, "Boss@Example.com", PW, e.now()).await.unwrap();
    let l = login(&e, "boss@example.com", PW).await;
    assert_eq!(l.json()["is_admin"], true);
    assert_eq!(l.json()["must_change_password"], false);
    let again = admin::create_or_update_admin(&e.state.store, "boss@example.com", PW2, e.now()).await.unwrap();
    assert_eq!(id, again);
    assert_eq!(login(&e, "boss@example.com", PW).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(login(&e, "boss@example.com", PW2).await.status, StatusCode::OK);
    assert!(admin::create_or_update_admin(&e.state.store, "khong-hop-le", PW, e.now()).await.is_err());
    assert!(admin::create_or_update_admin(&e.state.store, "x@example.com", "ngan", e.now()).await.is_err());
}

#[test]
fn config_defaults_and_errors() {
    let c = Config::from_lookup(|_| None).unwrap();
    assert_eq!(c.bind.to_string(), "127.0.0.1:8080");
    assert!(!c.cookie_secure);
    assert_eq!(c.session_idle_seconds, 28800);
    assert_eq!(c.audit_retention_days, 90);
    assert!(c.db_path.ends_with("edp.sqlite"));
    for (k, v) in [("EDP_BIND", "khong-phai-dia-chi"), ("EDP_COOKIE_SECURE", "co"), ("EDP_SESSION_IDLE_SECONDS", "-5"), ("EDP_SESSION_IDLE_SECONDS", "abc"), ("EDP_AUDIT_RETENTION_DAYS", "0")] {
        assert!(Config::from_lookup(|name| (name == k).then(|| v.to_string())).is_err(), "{k}={v}");
    }
}
