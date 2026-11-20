//! GĐ1d6a: `edp-api` phục vụ giao diện web đã build (spec mục 4.2). Không cần GPU, RAW hay mô hình.
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::{router, AppState, Config, Store};
use http_body_util::BodyExt;
use std::path::PathBuf;
use std::sync::Arc;
use tower::ServiceExt;

fn rnd() -> String {
    let mut b = [0u8; 6];
    getrandom::fill(&mut b).unwrap();
    b.iter().map(|x| format!("{x:02x}")).collect()
}

struct Env {
    app: Router,
    dir: PathBuf,
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// `with_web`: tạo `web/` có `index.html`, `assets/app.abc123.js` và một tệp bí mật nằm NGOÀI `web/` để thử `..`.
async fn env(with_web: bool, web_is_empty_dir: bool) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-web-test-{}", rnd()));
    let web = dir.join("web");
    std::fs::create_dir_all(web.join("assets")).unwrap();
    if with_web {
        std::fs::write(web.join("index.html"), "<!doctype html><title>EDP</title><div id=root></div>").unwrap();
        std::fs::write(web.join("assets").join("app.abc123.js"), "console.log('ok')").unwrap();
    }
    if !with_web && !web_is_empty_dir {
        std::fs::remove_dir_all(&web).unwrap();
    }
    std::fs::write(dir.join("secret.txt"), "BI-MAT").unwrap();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(dir.join("data").to_string_lossy().into_owned()),
        "EDP_WEB_DIR" => Some(web.to_string_lossy().into_owned()),
        _ => None,
    })
    .unwrap();
    std::fs::create_dir_all(&cfg.data_dir).unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let state = AppState::new(store, Arc::new(cfg), edp_api::system_clock());
    Env { app: router(state), dir }
}

struct Resp {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: String,
}

async fn get(app: &Router, uri: &str) -> Resp {
    let r = app.clone().oneshot(Request::builder().method(Method::GET).uri(uri).body(Body::empty()).unwrap()).await.unwrap();
    let (status, headers) = (r.status(), r.headers().clone());
    let body = String::from_utf8_lossy(&r.into_body().collect().await.unwrap().to_bytes()).into_owned();
    Resp { status, headers, body }
}

fn h<'a>(r: &'a Resp, k: &str) -> &'a str {
    r.headers.get(k).and_then(|v| v.to_str().ok()).unwrap_or("")
}

#[tokio::test]
async fn app_paths_get_index_html_with_security_headers() {
    let e = env(true, true).await;
    for p in ["/", "/library", "/login", "/change-password", "/khong/co/trang/nay"] {
        let r = get(&e.app, p).await;
        assert_eq!(r.status, StatusCode::OK, "{p}");
        assert!(r.body.contains("<div id=root>"), "{p}: {}", r.body);
        assert!(h(&r, "content-type").starts_with("text/html"), "{p}");
        assert_eq!(h(&r, "cache-control"), "no-cache", "{p}");
        assert_eq!(h(&r, "x-content-type-options"), "nosniff");
        assert_eq!(h(&r, "x-frame-options"), "DENY");
        assert_eq!(h(&r, "referrer-policy"), "no-referrer");
        let csp = h(&r, "content-security-policy");
        // GĐ1d6c1: chỉ thêm `'wasm-unsafe-eval'` (biên dịch WebAssembly); không `'unsafe-eval'`, không `'unsafe-inline'`
        assert!(csp.contains("default-src 'self'") && csp.contains("script-src 'self' 'wasm-unsafe-eval';") && csp.contains("frame-ancestors 'none'"), "{csp}");
        assert!(!csp.contains("unsafe-inline") && !csp.contains("'unsafe-eval'"), "{csp}");
    }
}

#[tokio::test]
async fn hashed_assets_are_immutable_and_typed() {
    let e = env(true, true).await;
    let r = get(&e.app, "/assets/app.abc123.js").await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, "console.log('ok')");
    assert_eq!(h(&r, "cache-control"), "public, max-age=31536000, immutable");
    assert!(h(&r, "content-type").contains("javascript"), "{}", h(&r, "content-type"));
    assert_eq!(h(&r, "x-content-type-options"), "nosniff");
}

#[tokio::test]
async fn nothing_outside_the_web_dir_is_served() {
    let e = env(true, true).await;
    for p in ["/../secret.txt", "/%2e%2e/secret.txt", "/assets/../../secret.txt", "/%2e%2e%2fsecret.txt", "/..%5csecret.txt", "/assets/%2e%2e/%2e%2e/secret.txt"] {
        let r = get(&e.app, p).await;
        assert!(!r.body.contains("BI-MAT"), "{p} lộ tệp ngoài thư mục: {}", r.body);
    }
}

#[tokio::test]
async fn api_paths_stay_json_and_never_fall_back_to_the_app() {
    let e = env(true, true).await;
    let r = get(&e.app, "/v1/khong-co").await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert!(r.body.contains("\"code\":\"NOT_FOUND\""), "{}", r.body);
    assert!(!r.body.contains("<div id=root>"));
    assert!(h(&r, "content-type").starts_with("application/json"));
    // đường dẫn API có thật vẫn chạy như cũ
    let r = get(&e.app, "/v1/auth/me").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert!(r.body.contains("AUTH_REQUIRED"));
    assert_eq!(get(&e.app, "/healthz").await.status, StatusCode::OK);
    // phương thức sai trên đường dẫn có thật vẫn là 405, không phải 404
    let r = e.app.clone().oneshot(Request::builder().method(Method::GET).uri("/v1/auth/login").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(r.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn without_a_web_dir_only_the_api_runs() {
    for (with_web, empty) in [(false, false), (false, true)] {
        // (false,false): thư mục không tồn tại; (false,true): thư mục rỗng không có index.html
        let e = env(with_web, empty).await;
        let r = get(&e.app, "/").await;
        assert_eq!(r.status, StatusCode::NOT_FOUND);
        assert!(!r.body.contains("<div id=root>"));
        assert_eq!(get(&e.app, "/healthz").await.status, StatusCode::OK);
        assert_eq!(get(&e.app, "/v1/auth/me").await.status, StatusCode::UNAUTHORIZED);
    }
}

#[test]
fn web_dir_config_default_and_override() {
    let c = Config::from_lookup(|_| None).unwrap();
    assert_eq!(c.web_dir, PathBuf::from("web/dist"));
    let c = Config::from_lookup(|k| (k == "EDP_WEB_DIR").then(|| "X:\\w".to_string())).unwrap();
    assert_eq!(c.web_dir, PathBuf::from("X:\\w"));
    let _ = header::CONTENT_TYPE;
}
