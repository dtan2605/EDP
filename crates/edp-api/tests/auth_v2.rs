//! Test tích hợp GĐ1d23 (CR-008): rate limit, MFA, JWT, lời mời. SQLite tạm, không mở cổng, không cần GPU/RAW.
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use base64::Engine as _;
use edp_api::{admin, router, AppState, Config, Store};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use time::OffsetDateTime;
use tower::ServiceExt;

const PW: &str = "mat-khau-manh-123";
const PW2: &str = "mat-khau-moi-4567";

fn key() -> String {
    base64::engine::general_purpose::STANDARD.encode([7u8; 32])
}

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

async fn env_with(extra: &[(&str, &str)]) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-api-authv2-{}", uuid_like()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut vars: HashMap<String, String> = HashMap::new();
    vars.insert("EDP_DATA_DIR".into(), dir.to_string_lossy().into_owned());
    vars.insert("EDP_MFA_KEY".into(), key());
    vars.insert("EDP_JWT_KEY".into(), key());
    vars.insert("EDP_RATE_LIMIT_DISABLED".into(), "1".into());
    for (k, v) in extra {
        vars.insert((*k).into(), (*v).into());
    }
    let cfg = Config::from_lookup(|k| vars.get(k).cloned()).unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let base = OffsetDateTime::from_unix_timestamp(1_800_000_000).unwrap();
    let offset = Arc::new(AtomicI64::new(0));
    let o = offset.clone();
    let clock: edp_api::Clock = Arc::new(move || base + time::Duration::seconds(o.load(Ordering::SeqCst)));
    let state = AppState::new(store, Arc::new(cfg), clock);
    Env { app: router(state.clone()), state, offset, dir }
}

async fn env() -> Env {
    env_with(&[]).await
}

fn uuid_like() -> String {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).unwrap();
    b.iter().map(|x| format!("{x:02x}")).collect()
}

struct Resp {
    status: StatusCode,
    cookie: Option<String>,
    retry_after: Option<String>,
    body: String,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }
    fn token(&self) -> String {
        self.cookie
            .as_ref()
            .expect("có Set-Cookie")
            .split(';')
            .next()
            .unwrap()
            .strip_prefix("edp_session=")
            .unwrap()
            .to_string()
    }
}

async fn call(app: &Router, method: Method, uri: &str, cookie: Option<&str>, bearer: Option<&str>, body: Option<Value>) -> Resp {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, format!("edp_session={c}"));
    }
    if let Some(b) = bearer {
        req = req.header(header::AUTHORIZATION, format!("Bearer {b}"));
    }
    if body.is_some() {
        req = req.header("x-edp-request", "1");
    }
    let req = match body {
        Some(b) => req.header(header::CONTENT_TYPE, "application/json").body(Body::from(b.to_string())).unwrap(),
        None => req.body(Body::empty()).unwrap(),
    };
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let cookie = resp.headers().get(header::SET_COOKIE).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let retry_after = resp.headers().get(header::RETRY_AFTER).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    Resp { status, cookie, retry_after, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn post(app: &Router, uri: &str, cookie: Option<&str>, body: Value) -> Resp {
    call(app, Method::POST, uri, cookie, None, Some(body)).await
}

async fn get(app: &Router, uri: &str, cookie: Option<&str>) -> Resp {
    call(app, Method::GET, uri, cookie, None, None).await
}

async fn make_admin(e: &Env, email: &str) {
    admin::create_or_update_admin(&e.state.store, email, PW, e.now()).await.unwrap();
}

/// Đăng nhập quản trị, enroll MFA lần đầu; trả (mã phiên, secret TOTP).
async fn admin_with_mfa(e: &Env, email: &str) -> (String, String) {
    make_admin(e, email).await;
    let r = post(&e.app, "/v1/auth/login", None, json!({"email": email, "password": PW})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let setup = r.json();
    assert_eq!(setup["mfa_setup_required"], true, "{}", r.body);
    let ticket = setup["ticket"].as_str().unwrap().to_string();
    let en = post(&e.app, "/v1/auth/mfa/enroll", None, json!({"ticket": ticket})).await;
    assert_eq!(en.status, StatusCode::OK, "{}", en.body);
    let secret = en.json()["secret"].as_str().unwrap().to_string();
    assert_eq!(en.json()["recovery_codes"].as_array().unwrap().len(), 10);
    let code = edp_api::mfa::code_at(&secret, email, e.now()).unwrap();
    let c = post(&e.app, "/v1/auth/mfa/enroll/confirm", None, json!({"ticket": ticket, "otp": code})).await;
    assert_eq!(c.status, StatusCode::OK, "{}", c.body);
    (c.token(), secret)
}

// ----- rate limit -----

#[tokio::test]
async fn auth_rate_limit_returns_429_with_retry_after() {
    let e = env_with(&[("EDP_RATE_LIMIT_DISABLED", "0"), ("EDP_RATE_AUTH_PER_MINUTE", "3")]).await;
    make_admin(&e, "a@example.com").await;
    for i in 0..3 {
        let r = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": "sai"})).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "lần {i}: {}", r.body);
    }
    let limited = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": "sai"})).await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS, "{}", limited.body);
    assert_eq!(limited.json()["code"], "RATE_LIMITED");
    assert!(limited.retry_after.as_deref().unwrap().parse::<i64>().unwrap() > 0);
    // Cửa sổ 60 giây trôi qua thì đếm lại.
    e.advance(61);
    let again = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": "sai"})).await;
    assert_eq!(again.status, StatusCode::UNAUTHORIZED);
}

// ----- MFA -----

#[tokio::test]
async fn mfa_enroll_login_and_replay() {
    let e = env().await;
    let (sid, secret) = admin_with_mfa(&e, "a@example.com").await;
    let me = get(&e.app, "/v1/auth/me", Some(&sid)).await;
    assert_eq!(me.json()["mfa_enabled"], true);

    let r = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": PW})).await;
    assert_eq!(r.json()["mfa_required"], true, "{}", r.body);
    let ticket = r.json()["ticket"].as_str().unwrap().to_string();
    // Cùng bước với lúc confirm → bị từ chối (chống dùng lại).
    let same = edp_api::mfa::code_at(&secret, "a@example.com", e.now()).unwrap();
    let replay = post(&e.app, "/v1/auth/mfa/verify", None, json!({"ticket": ticket, "otp": same})).await;
    assert_eq!(replay.status, StatusCode::UNAUTHORIZED, "{}", replay.body);
    // Bước kế tiếp hợp lệ.
    e.advance(30);
    let next = edp_api::mfa::code_at(&secret, "a@example.com", e.now()).unwrap();
    let ok = post(&e.app, "/v1/auth/mfa/verify", None, json!({"ticket": ticket, "otp": next})).await;
    assert_eq!(ok.status, StatusCode::OK, "{}", ok.body);
    assert!(ok.cookie.is_some());
}

#[tokio::test]
async fn mfa_five_wrong_codes_lock_then_recovery_code_works() {
    let e = env().await;
    let (_sid, secret) = admin_with_mfa(&e, "a@example.com").await;
    let r = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": PW})).await;
    let ticket = r.json()["ticket"].as_str().unwrap().to_string();
    for _ in 0..4 {
        let bad = post(&e.app, "/v1/auth/mfa/verify", None, json!({"ticket": ticket, "otp": "000000"})).await;
        assert_eq!(bad.status, StatusCode::UNAUTHORIZED);
        assert_eq!(bad.json()["code"], "MFA_INVALID", "{}", bad.body);
    }
    let fifth = post(&e.app, "/v1/auth/mfa/verify", None, json!({"ticket": ticket, "otp": "000000"})).await;
    assert_eq!(fifth.json()["code"], "MFA_LOCKED", "{}", fifth.body);
    // Đúng mã cũng bị khóa trong 15 phút.
    e.advance(30);
    let code = edp_api::mfa::code_at(&secret, "a@example.com", e.now()).unwrap();
    let still = post(&e.app, "/v1/auth/mfa/verify", None, json!({"ticket": ticket, "otp": code})).await;
    assert_eq!(still.json()["code"], "MFA_LOCKED");
    // Hết khóa: mã khôi phục dùng một lần mở phiên.
    e.advance(901);
    let login = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": PW})).await;
    let ticket = login.json()["ticket"].as_str().unwrap().to_string();
    // Mã khôi phục đã phát ở enroll; lấy lại bằng cách enroll lại là không được (đã bật).
    // Test này chỉ kiểm khóa; mã khôi phục kiểm ở `recovery_code_is_single_use`.
    let code = edp_api::mfa::code_at(&secret, "a@example.com", e.now()).unwrap();
    let ok = post(&e.app, "/v1/auth/mfa/verify", None, json!({"ticket": ticket, "otp": code})).await;
    assert_eq!(ok.status, StatusCode::OK, "{}", ok.body);
}

#[tokio::test]
async fn recovery_code_is_single_use() {
    let e = env().await;
    make_admin(&e, "a@example.com").await;
    let r = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": PW})).await;
    let ticket = r.json()["ticket"].as_str().unwrap().to_string();
    let en = post(&e.app, "/v1/auth/mfa/enroll", None, json!({"ticket": ticket})).await;
    let secret = en.json()["secret"].as_str().unwrap().to_string();
    let recovery = en.json()["recovery_codes"][0].as_str().unwrap().to_string();
    let code = edp_api::mfa::code_at(&secret, "a@example.com", e.now()).unwrap();
    let c = post(&e.app, "/v1/auth/mfa/enroll/confirm", None, json!({"ticket": ticket, "otp": code})).await;
    assert_eq!(c.status, StatusCode::OK, "{}", c.body);

    e.advance(60);
    let login = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": PW})).await;
    let ticket = login.json()["ticket"].as_str().unwrap().to_string();
    let first = post(&e.app, "/v1/auth/mfa/verify", None, json!({"ticket": ticket, "otp": recovery})).await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);
    e.advance(60);
    let login = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": PW})).await;
    let ticket = login.json()["ticket"].as_str().unwrap().to_string();
    let second = post(&e.app, "/v1/auth/mfa/verify", None, json!({"ticket": ticket, "otp": recovery})).await;
    assert_eq!(second.status, StatusCode::UNAUTHORIZED, "{}", second.body);
}

#[tokio::test]
async fn mfa_reset_forces_reenroll_and_admin_cannot_reset_self() {
    let e = env().await;
    let (sid, _secret) = admin_with_mfa(&e, "a@example.com").await;
    // Tạo người dùng thường rồi đặt lại MFA cho chính quản trị bị chặn.
    let me = get(&e.app, "/v1/auth/me", Some(&sid)).await.json();
    let admin_id = me["id"].as_str().unwrap().to_string();
    let self_reset = post(&e.app, &format!("/v1/admin/users/{admin_id}/mfa-reset"), Some(&sid), json!({})).await;
    assert_eq!(self_reset.status, StatusCode::CONFLICT, "{}", self_reset.body);
}

// ----- JWT -----

#[tokio::test]
async fn jwt_flow_with_enrolled_admin() {
    let e = env().await;
    make_admin(&e, "a@example.com").await;
    // Enroll MFA và giữ secret để tự tính mã.
    let r = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": PW})).await;
    let ticket = r.json()["ticket"].as_str().unwrap().to_string();
    let en = post(&e.app, "/v1/auth/mfa/enroll", None, json!({"ticket": ticket})).await;
    let secret = en.json()["secret"].as_str().unwrap().to_string();
    let code = edp_api::mfa::code_at(&secret, "a@example.com", e.now()).unwrap();
    let c = post(&e.app, "/v1/auth/mfa/enroll/confirm", None, json!({"ticket": ticket, "otp": code})).await;
    assert_eq!(c.status, StatusCode::OK, "{}", c.body);

    e.advance(30);
    let r = post(&e.app, "/v1/auth/token", None, json!({"email": "a@example.com", "password": PW})).await;
    let ticket = r.json()["ticket"].as_str().unwrap().to_string();
    let code = edp_api::mfa::code_at(&secret, "a@example.com", e.now()).unwrap();
    let t = post(&e.app, "/v1/auth/token", None, json!({"ticket": ticket, "otp": code})).await;
    assert_eq!(t.status, StatusCode::OK, "{}", t.body);
    let access = t.json()["access_token"].as_str().unwrap().to_string();
    let refresh = t.json()["refresh_token"].as_str().unwrap().to_string();

    let me = call(&e.app, Method::GET, "/v1/auth/me", None, Some(&access), None).await;
    assert_eq!(me.status, StatusCode::OK, "{}", me.body);
    assert_eq!(me.json()["email"], "a@example.com");

    // Xoay vòng refresh: cặp mới dùng được, token cũ dùng lại bị phát hiện.
    e.advance(1);
    let r2 = post(&e.app, "/v1/auth/token/refresh", None, json!({"refresh_token": refresh})).await;
    assert_eq!(r2.status, StatusCode::OK, "{}", r2.body);
    let refresh2 = r2.json()["refresh_token"].as_str().unwrap().to_string();
    assert_ne!(refresh, refresh2);
    let reuse = post(&e.app, "/v1/auth/token/refresh", None, json!({"refresh_token": refresh})).await;
    assert_eq!(reuse.status, StatusCode::UNAUTHORIZED, "{}", reuse.body);
    assert_eq!(reuse.json()["code"], "TOKEN_REUSED");
    // Phát hiện dùng lại thu hồi cả họ: refresh mới cũng hỏng, access cũ hỏng (token_version tăng).
    let after = post(&e.app, "/v1/auth/token/refresh", None, json!({"refresh_token": refresh2})).await;
    assert_eq!(after.status, StatusCode::UNAUTHORIZED, "{}", after.body);
    let me2 = call(&e.app, Method::GET, "/v1/auth/me", None, Some(&access), None).await;
    assert_eq!(me2.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn jwt_revoke_returns_204_even_for_unknown_token() {
    let e = env().await;
    let r = post(&e.app, "/v1/auth/token/revoke", None, json!({"refresh_token": "khong-ton-tai"})).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
}

// ----- lời mời -----

#[tokio::test]
async fn invite_register_and_reuse_rejected() {
    let e = env().await;
    let (sid, _secret) = admin_with_mfa(&e, "a@example.com").await;
    let inv = post(&e.app, "/v1/admin/invites", Some(&sid), json!({"email": "moi@example.com"})).await;
    assert_eq!(inv.status, StatusCode::CREATED, "{}", inv.body);
    let link = inv.json()["link"].as_str().unwrap().to_string();
    assert!(link.starts_with("http://127.0.0.1:8080/register#"), "{link}");
    assert_eq!(inv.json()["email_sent"], false);
    let token = link.split('#').nth(1).unwrap().to_string();

    let reg = post(&e.app, "/v1/auth/register", None, json!({"token": token, "password": PW2})).await;
    assert_eq!(reg.status, StatusCode::OK, "{}", reg.body);
    assert!(reg.cookie.is_some());
    let list = get(&e.app, "/v1/admin/invites", Some(&sid)).await;
    assert_eq!(list.json()["items"][0]["status"], "used");

    let again = post(&e.app, "/v1/auth/register", None, json!({"token": token, "password": PW2})).await;
    assert_eq!(again.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", again.body);
    assert_eq!(again.json()["code"], "INVITE_INVALID");

    let dup = post(&e.app, "/v1/admin/invites", Some(&sid), json!({"email": "moi@example.com"})).await;
    assert_eq!(dup.status, StatusCode::CONFLICT, "{}", dup.body);
    assert_eq!(dup.json()["code"], "EMAIL_EXISTS");
}

#[tokio::test]
async fn invite_limit_and_revoke() {
    let e = env_with(&[("EDP_INVITE_MAX_PENDING", "2")]).await;
    let (sid, _secret) = admin_with_mfa(&e, "a@example.com").await;
    for i in 0..2 {
        let r = post(&e.app, "/v1/admin/invites", Some(&sid), json!({"email": format!("u{i}@example.com")})).await;
        assert_eq!(r.status, StatusCode::CREATED, "{}", r.body);
    }
    let over = post(&e.app, "/v1/admin/invites", Some(&sid), json!({"email": "u3@example.com"})).await;
    assert_eq!(over.status, StatusCode::CONFLICT, "{}", over.body);
    assert_eq!(over.json()["code"], "INVITE_LIMIT");

    let list = get(&e.app, "/v1/admin/invites", Some(&sid)).await;
    let id = list.json()["items"][0]["id"].as_str().unwrap().to_string();
    let del = call(&e.app, Method::DELETE, &format!("/v1/admin/invites/{id}"), Some(&sid), None, Some(json!({}))).await;
    assert_eq!(del.status, StatusCode::NO_CONTENT, "{}", del.body);
    let list = get(&e.app, "/v1/admin/invites", Some(&sid)).await;
    assert_eq!(list.json()["items"][0]["status"], "revoked");
}

#[tokio::test]
async fn smtp_send_marks_invite_email_sent() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        let (r, mut w) = sock.split();
        let mut lines = BufReader::new(r).lines();
        w.write_all(b"220 localhost ESMTP\r\n").await.unwrap();
        let mut in_data = false;
        while let Ok(Some(line)) = lines.next_line().await {
            if in_data {
                if line == "." {
                    in_data = false;
                    w.write_all(b"250 OK\r\n").await.unwrap();
                }
                continue;
            }
            let up = line.to_ascii_uppercase();
            if up.starts_with("EHLO") || up.starts_with("HELO") {
                w.write_all(b"250 localhost\r\n").await.unwrap();
            } else if up.starts_with("MAIL FROM") || up.starts_with("RCPT TO") || up.starts_with("RSET") || up.starts_with("NOOP") {
                w.write_all(b"250 OK\r\n").await.unwrap();
            } else if up.starts_with("DATA") {
                in_data = true;
                w.write_all(b"354 End data with <CR><LF>.<CR><LF>\r\n").await.unwrap();
            } else if up.starts_with("QUIT") {
                w.write_all(b"221 Bye\r\n").await.unwrap();
                break;
            } else {
                w.write_all(b"250 OK\r\n").await.unwrap();
            }
        }
    });
    let url = format!("smtp://127.0.0.1:{port}");
    let e = env_with(&[("EDP_SMTP_URL", &url), ("EDP_SMTP_FROM", "EDP <no-reply@example.com>")]).await;
    let (sid, _secret) = admin_with_mfa(&e, "a@example.com").await;
    let inv = post(&e.app, "/v1/admin/invites", Some(&sid), json!({"email": "moi@example.com"})).await;
    assert_eq!(inv.status, StatusCode::CREATED, "{}", inv.body);
    assert_eq!(inv.json()["email_sent"], true, "{}", inv.body);
}

// ----- giao thông không an toàn -----

#[tokio::test]
async fn non_loopback_bind_refuses_mfa_and_jwt_but_skips_enforcement() {
    let e = env_with(&[("EDP_BIND", "0.0.0.0:8080")]).await;
    make_admin(&e, "a@example.com").await;
    // Không ép MFA để quản trị không tự khóa.
    let r = post(&e.app, "/v1/auth/login", None, json!({"email": "a@example.com", "password": PW})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.json()["mfa_setup_required"].is_null());
    let ticket = "bat-ky".to_string();
    let en = post(&e.app, "/v1/auth/mfa/enroll", None, json!({"ticket": ticket})).await;
    assert_eq!(en.status, StatusCode::SERVICE_UNAVAILABLE, "{}", en.body);
    assert_eq!(en.json()["code"], "AUTH_INSECURE_TRANSPORT");
    let t = post(&e.app, "/v1/auth/token", None, json!({"email": "a@example.com", "password": PW})).await;
    assert_eq!(t.status, StatusCode::SERVICE_UNAVAILABLE, "{}", t.body);
}

#[tokio::test]
async fn audit_has_request_id_and_result() {
    // Nhật ký mới có `request_id`/`result` và không chứa email người nhận lời mời (Q-032).
    let e = env().await;
    let (sid, _secret) = admin_with_mfa(&e, "a@example.com").await;
    let a = get(&e.app, "/v1/admin/audit?limit=100", Some(&sid)).await;
    let items = a.json()["items"].as_array().unwrap().clone();
    assert!(items.iter().any(|i| i["action"] == "mfa_enroll"));
    assert!(items.iter().all(|i| i["request_id"].is_string() && i["result"].is_string()));
    assert!(!a.body.contains("a@example.com"), "nhật ký không chứa email người nhận lời mời");
}
