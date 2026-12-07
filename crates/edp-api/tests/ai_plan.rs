//! Test `POST /v1/images/{id}/ai-plan` (GĐ1d18 Task 5): không cần mô hình thật. Máy chủ giả trên 127.0.0.1 đóng vai `llama-server`
//! qua `EDP_LLM_BASE_URL`: yêu cầu có ảnh (mô tả cảnh) trả JSON cảnh, yêu cầu chữ trả đề xuất. Ảnh nạp thẳng vào CSDL kèm `proxy.f16` tổng hợp.
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::store_images::{IngestDone, NewImage};
use edp_api::{admin, router, AppState, Config, Store};
use edp_core::ImageBuf;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tower::ServiceExt;

const PW: &str = "mat-khau-manh-123";

fn rnd() -> String {
    let mut b = [0u8; 6];
    getrandom::fill(&mut b).unwrap();
    b.iter().map(|x| format!("{x:02x}")).collect()
}

struct Env {
    app: Router,
    state: AppState,
    dir: PathBuf,
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn env(extra: &[(&str, &str)]) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-ai-plan-test-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let extra: Vec<(String, String)> = extra.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let cfg = Config::from_lookup(|k| {
        if let Some((_, v)) = extra.iter().find(|(n, _)| n == k) {
            return Some(v.clone());
        }
        match k {
            "EDP_DATA_DIR" => Some(dir.to_string_lossy().into_owned()),
            _ => None,
        }
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let state = AppState::new(store, Arc::new(cfg), edp_api::system_clock());
    Env { app: router(state.clone()), state, dir }
}

struct Resp {
    status: StatusCode,
    cookie: Option<String>,
    bytes: Vec<u8>,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or(Value::Null)
    }
}

async fn send(app: &Router, req: Request<Body>) -> Resp {
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let cookie = resp.headers().get(header::SET_COOKIE).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes().to_vec();
    Resp { status, cookie, bytes }
}

async fn call(app: &Router, method: Method, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Resp {
    let mut r = Request::builder().method(method).uri(uri).header("x-edp-request", "1");
    if let Some(c) = cookie {
        r = r.header(header::COOKIE, format!("edp_session={c}"));
    }
    let req = match body {
        Some(b) => r.header(header::CONTENT_TYPE, "application/json").body(Body::from(b.to_string())).unwrap(),
        None => r.body(Body::empty()).unwrap(),
    };
    send(app, req).await
}

fn token_of(r: &Resp) -> String {
    r.cookie.as_ref().expect("có Set-Cookie").split(';').next().unwrap().strip_prefix("edp_session=").unwrap().to_string()
}

/// Tạo người dùng thường, đổi mật khẩu tạm; trả (cookie phiên, id).
async fn user_session(e: &Env, email: &str) -> (String, String) {
    admin::create_or_update_admin(&e.state.store, "admin@example.com", PW, e.state.now()).await.unwrap();
    let a = call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": "admin@example.com", "password": PW}))).await;
    let atok = token_of(&a);
    let c = call(&e.app, Method::POST, "/v1/admin/users", Some(&atok), Some(json!({"email": email, "temp_password": PW}))).await;
    assert_eq!(c.status, StatusCode::CREATED);
    let l = call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": email, "password": PW}))).await;
    let tok = token_of(&l);
    let p = call(&e.app, Method::POST, "/v1/auth/password", Some(&tok), Some(json!({"current": PW, "new": format!("{PW}-moi")}))).await;
    assert_eq!(p.status, StatusCode::NO_CONTENT);
    let id = call(&e.app, Method::GET, "/v1/auth/me", Some(&tok), None).await.json()["id"].as_str().unwrap().to_string();
    (tok, id)
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    hay.get(from..)?.windows(needle.len()).position(|w| w == needle).map(|p| from + p)
}

/// Đọc một yêu cầu HTTP (đầu và thân theo Content-Length); trả thân.
async fn read_body(s: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        if let Some(p) = find(&buf, b"\r\n\r\n", 0) {
            let head = String::from_utf8_lossy(&buf[..p]).to_ascii_lowercase();
            let len = head.lines().find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok())).unwrap_or(0);
            if buf.len() >= p + 4 + len {
                return String::from_utf8_lossy(&buf[p + 4..p + 4 + len]).into_owned();
            }
        }
        match s.read(&mut tmp).await {
            Ok(0) | Err(_) => return String::from_utf8_lossy(&buf).into_owned(),
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
    }
}

/// Máy chủ giả: yêu cầu có ảnh (`image_url`) trả `scene`, yêu cầu còn lại trả `edits`. Mọi thân POST được ghi lại.
struct Fake {
    addr: String,
    posts: Arc<Mutex<Vec<String>>>,
}

async fn fake(edits: String, scene: String) -> Fake {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let posts = Arc::new(Mutex::new(Vec::new()));
    let p2 = posts.clone();
    tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = listener.accept().await else { break };
            let (posts, edits, scene) = (p2.clone(), edits.clone(), scene.clone());
            tokio::spawn(async move {
                let body = read_body(&mut s).await;
                let (status, text) = if body.is_empty() {
                    (200, "{\"status\":\"ok\"}".to_string())
                } else {
                    let content = if body.contains("image_url") { scene } else { edits };
                    posts.lock().unwrap().push(body);
                    (200, json!({"choices": [{"message": {"content": content}}]}).to_string())
                };
                let resp = format!("HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len());
                let _ = s.write_all(resp.as_bytes()).await;
                let _ = s.shutdown().await;
            });
        }
    });
    Fake { addr, posts }
}

/// Ảnh tổng hợp 320 × 200 (dải màu có nhiễu nhẹ, đủ để phân tích).
fn synthetic_proxy() -> ImageBuf {
    let (w, h) = (320u32, 200u32);
    let mut img = ImageBuf::zeros(w, h);
    let mut seed = 12345u32;
    for y in 0..h {
        for x in 0..w {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = ((seed >> 16) as f32 / 65535.0 - 0.5) * 0.01;
            let i = ((y * w + x) * 3) as usize;
            img.data[i] = 0.05 + 0.5 * (x as f32 / w as f32) + noise;
            img.data[i + 1] = 0.05 + 0.4 * (y as f32 / h as f32) + noise;
            img.data[i + 2] = 0.04 + 0.2 * ((x + y) as f32 / (w + h) as f32) + noise;
        }
    }
    img
}

/// Nạp một ảnh (`ready` hoặc đang xử lý) kèm `proxy.f16` tổng hợp; trả id ảnh.
async fn seed(e: &Env, user_id: &str, ready: bool) -> String {
    let image_id = uuid::Uuid::new_v4().to_string();
    let job_id = uuid::Uuid::new_v4().to_string();
    let now = "2026-01-01T00:00:00Z";
    let new = NewImage { image_id: &image_id, job_id: &job_id, user_id, filename: "p.raw", stored_name: "x.raw", sha256: "0", size_bytes: 1, now };
    e.state.store.insert_image_with_job(&new, None).await.unwrap();
    if ready {
        e.state.store.finish_ingest_ok(&job_id, &image_id, &IngestDone { make: "X", model: "Y", width: 1600, height: 1000, libraw_version: "0", result_json: "{}" }, now).await.unwrap();
        let dir = edp_api::storage::image_dir(&e.state.config, user_id, &image_id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(edp_api::storage::proxy_path(&e.state.config, user_id, &image_id), edp_api::proxy::encode(&synthetic_proxy())).unwrap();
    }
    image_id
}

/// Đầu ra chữ đúng khuôn v6 và v7: mỗi đề xuất và hiệu ứng có `reason`.
fn edits_out() -> String {
    let edit = json!({"scope": "whole", "param": "exposure", "band": "none", "channel": "none", "direction": "increase", "amount": "moderate", "reason": "brighten the photo"});
    json!({"analysis": "Brighten the photo.", "edits": [edit], "effects": [], "unsupported": []}).to_string()
}

/// Mô tả cảnh đúng khuôn `vision::parse_scene`.
fn scene_out() -> String {
    json!({"scene": "indoor", "time_of_day": "day", "main_light": "side_left", "people": 0, "subject": "a window", "background": "wall", "mood": "calm"}).to_string()
}

async fn ai_plan(e: &Env, tok: Option<&str>, image: &str, body: Value) -> Resp {
    call(&e.app, Method::POST, &format!("/v1/images/{image}/ai-plan"), tok, Some(body)).await
}

fn code(r: &Resp) -> String {
    r.json()["code"].as_str().unwrap_or("").to_string()
}

#[tokio::test]
async fn plan_returns_scene_sliders_and_checks() {
    let f = fake(edits_out(), scene_out()).await;
    let e = env(&[("EDP_LLM_BASE_URL", f.addr.as_str()), ("EDP_AI_EDIT_PROMPT_VERSION", "7")]).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let img = seed(&e, &uid, true).await;
    let r = ai_plan(&e, Some(&tok), &img, json!({"command": "make it brighter", "recipe": {"base": {"exposure": 0.0}}})).await;
    assert_eq!(r.status, StatusCode::OK, "thân: {}", String::from_utf8_lossy(&r.bytes));
    let b = r.json();

    // mô tả cảnh đi vào kết quả và vào yêu cầu chữ
    assert_eq!(b["scene"]["scene"], "indoor");
    let posts = f.posts.lock().unwrap().clone();
    assert!(posts.iter().any(|p| p.contains("image_url")), "phải có yêu cầu mô tả ảnh");
    assert!(posts.iter().any(|p| !p.contains("image_url") && p.contains("<scene>scene: indoor, day, light from side_left")), "yêu cầu chữ phải có khối <scene>");

    // đề xuất thanh đã áp: phơi sáng toàn ảnh tăng
    let sl = b["sliders"].as_array().unwrap();
    let ex = sl.iter().find(|s| s["key"] == "exposure").expect("có thanh exposure");
    assert_eq!(ex["applied"], true);
    assert!(b["recipe_after"]["base"]["exposure"].as_f64().unwrap() > 0.0);

    // kiểm bằng số đo: mọi mục có đủ trường và outcome hợp lệ
    let checks = b["checks"].as_array().unwrap();
    assert!(!checks.is_empty());
    for c in checks {
        for k in ["region", "metric", "dir", "before", "after", "outcome", "source"] {
            assert!(c.get(k).is_some(), "thiếu {k}");
        }
        assert!(["pass", "fixed", "fail"].contains(&c["outcome"].as_str().unwrap()));
    }

    for k in ["vision_ms", "llm_ms", "verify_ms", "total_ms"] {
        assert!(b["timings"].get(k).is_some(), "thiếu timings.{k}");
    }
}

#[tokio::test]
async fn invalid_recipe_is_422_and_not_ready_is_409() {
    let f = fake(edits_out(), scene_out()).await;
    let e = env(&[("EDP_LLM_BASE_URL", f.addr.as_str())]).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let img = seed(&e, &uid, true).await;
    let r = ai_plan(&e, Some(&tok), &img, json!({"command": "brighter", "recipe": {"base": "sai"}})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(code(&r), "RECIPE_INVALID");

    let pending = seed(&e, &uid, false).await;
    let r = ai_plan(&e, Some(&tok), &pending, json!({"command": "brighter", "recipe": {}})).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(code(&r), "IMAGE_NOT_READY");
}

#[tokio::test]
async fn requires_session_and_others_images_are_404() {
    let f = fake(edits_out(), scene_out()).await;
    let e = env(&[("EDP_LLM_BASE_URL", f.addr.as_str())]).await;
    let r = ai_plan(&e, None, "00000000-0000-0000-0000-000000000000", json!({"command": "brighter", "recipe": {}})).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);

    let (tok_a, uid_a) = user_session(&e, "a@example.com").await;
    let (tok_b, _) = user_session(&e, "b@example.com").await;
    let img = seed(&e, &uid_a, true).await;
    let r = ai_plan(&e, Some(&tok_b), &img, json!({"command": "brighter", "recipe": {}})).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    // chủ ảnh vẫn gọi được (kiểm đối chứng cho ca trên)
    let r = ai_plan(&e, Some(&tok_a), &img, json!({"command": "brighter", "recipe": {}})).await;
    assert_eq!(r.status, StatusCode::OK);
}
