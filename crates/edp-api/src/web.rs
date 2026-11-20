//! Phục vụ giao diện web đã build (spec GĐ1d6a mục 4.2): tệp tĩnh từ `EDP_WEB_DIR` (mặc định `web/dist`) bằng `tower-http::ServeDir` (chống `..`),
//! `index.html` cho mọi đường dẫn của ứng dụng (điều hướng phía trình duyệt), kèm tiêu đề an toàn và CSP (T6, `docs/security/security-privacy.md`).
//! Đường dẫn `/v1/...` không khớp luôn trả JSON 404 (xem `routes.rs`), không bao giờ trả `index.html`.
use axum::extract::Request;
use axum::http::{header, HeaderName, HeaderValue};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::Router;
use std::path::Path;
use tower_http::services::{ServeDir, ServeFile};

/// CSP của ứng dụng: chỉ tài nguyên cùng nguồn gốc; không nội tuyến; không nhúng vào khung khác. `'wasm-unsafe-eval'` (GĐ1d6c1) chỉ để trình duyệt biên dịch WebAssembly:
/// **không** có `'unsafe-eval'` và **không** có `'unsafe-inline'`.
pub const CSP: &str = "default-src 'self'; img-src 'self' data: blob:; style-src 'self'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; font-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'";

async fn static_headers(req: Request, next: Next) -> Response {
    let immutable = req.uri().path().starts_with("/assets/");
    let mut resp = next.run(req).await;
    let h = resp.headers_mut();
    let cache = if immutable { "public, max-age=31536000, immutable" } else { "no-cache" };
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    for (k, v) in [
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_FRAME_OPTIONS, "DENY"),
        (header::CONTENT_SECURITY_POLICY, CSP),
    ] {
        h.insert(HeaderName::from(k), HeaderValue::from_static(v));
    }
    resp
}

/// Router tĩnh nếu `dir` là thư mục có `index.html`; ngược lại `None` (chỉ chạy API).
pub fn static_router(dir: &Path) -> Option<Router> {
    let index = dir.join("index.html");
    if !index.is_file() {
        return None;
    }
    let serve = ServeDir::new(dir).fallback(ServeFile::new(index));
    Some(Router::new().fallback_service(serve).layer(middleware::from_fn(static_headers)))
}
