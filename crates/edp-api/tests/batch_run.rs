//! GĐ1d19 Task 2: chạy lô (`batch_run`). Dùng RAW thật (`EDP_RAW_SAMPLES`, chỉ tệp trong `manifest.csv`), `edp-raw-cli` thật (`EDP_RAW_CLI`)
//! và mô hình mặt nạ của dự án. Thiếu biến thì test HỎNG (như `autoedit.rs`). Ca câu hỏi và giới hạn 25 ảnh không cần RAW.
//! Mô hình ngôn ngữ là máy chủ giả qua `EDP_LLM_BASE_URL`. Không mở ảnh; không ghi câu lệnh vào nhật ký.
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::{admin, batch_run, queue, router, AppState, Config, Store};
use edp_mask::SkinModel;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tower::ServiceExt;

const PW: &str = "mat-khau-manh-123";

fn samples_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("EDP_RAW_SAMPLES").expect("đặt EDP_RAW_SAMPLES"))
}

fn raw_cli() -> PathBuf {
    PathBuf::from(std::env::var_os("EDP_RAW_CLI").expect("đặt EDP_RAW_CLI"))
}

fn skin() -> Arc<SkinModel> {
    static SKIN: OnceLock<Arc<SkinModel>> = OnceLock::new();
    SKIN.get_or_init(|| {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models").join(edp_api::autoedit::MODEL_FILE);
        Arc::new(SkinModel::load(&p).expect("nạp mô hình mặt nạ"))
    })
    .clone()
}

/// Hai tệp RAW nhỏ nhất trong `manifest.csv` (tránh chạy quá lâu).
fn two_samples() -> Vec<PathBuf> {
    let dir = samples_dir();
    let manifest = std::fs::read_to_string(dir.join("manifest.csv")).expect("thiếu manifest.csv");
    let mut v: Vec<PathBuf> = manifest.lines().skip(1).filter_map(|l| l.split(',').next()).map(|f| dir.join(f.trim())).filter(|p| p.is_file()).collect();
    assert!(v.len() >= 2, "cần ít nhất 2 mẫu trong manifest.csv");
    v.sort_by_key(|p| std::fs::metadata(p).unwrap().len());
    v.truncate(2);
    v
}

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

/// Máy chủ thử có `queue` (ingest) nhưng KHÔNG có vòng chạy lô: các ca gọi `batch_run::run_next` trực tiếp.
async fn env(extra: &[(&str, String)]) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-batch-run-test-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let extra: Vec<(String, String)> = extra.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    let cfg = Config::from_lookup(|k| {
        if let Some((_, v)) = extra.iter().find(|(n, _)| n == k) {
            return Some(v.clone());
        }
        match k {
            "EDP_DATA_DIR" => Some(dir.to_string_lossy().into_owned()),
            "EDP_RAW_CLI" => Some(raw_cli().to_string_lossy().into_owned()),
            _ => None,
        }
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let state = AppState::new(store, Arc::new(cfg), edp_api::system_clock()).with_skin(skin());
    queue::recover(&state).await.unwrap();
    queue::spawn_workers(&state);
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

async fn get(app: &Router, uri: &str, tok: &str) -> Resp {
    call(app, Method::GET, uri, Some(tok), None).await
}

async fn post(app: &Router, uri: &str, tok: &str, body: Value) -> Resp {
    call(app, Method::POST, uri, Some(tok), Some(body)).await
}

fn token_of(r: &Resp) -> String {
    r.cookie.as_ref().expect("có Set-Cookie").split(';').next().unwrap().strip_prefix("edp_session=").unwrap().to_string()
}

/// Người dùng thường đã đổi mật khẩu tạm; trả cookie phiên.
async fn user_session(e: &Env, email: &str) -> String {
    admin::create_or_update_admin(&e.state.store, "admin@example.com", PW, e.state.now()).await.unwrap();
    let a = call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": "admin@example.com", "password": PW}))).await;
    let atok = token_of(&a);
    let c = post(&e.app, "/v1/admin/users", &atok, json!({"email": email, "temp_password": PW})).await;
    assert_eq!(c.status, StatusCode::CREATED);
    let l = call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": email, "password": PW}))).await;
    let tok = token_of(&l);
    let p = post(&e.app, "/v1/auth/password", &tok, json!({"current": PW, "new": format!("{PW}-moi")})).await;
    assert_eq!(p.status, StatusCode::NO_CONTENT);
    tok
}

fn multipart(name: &str, data: &[u8]) -> (String, Vec<u8>) {
    let boundary = format!("----edp{}", rnd());
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
    body.extend_from_slice(data);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (boundary, body)
}

/// Tải một RAW lên rồi chờ `ready` (ingest thật); trả `image_id`.
async fn ingest_one(e: &Env, tok: &str, path: &Path) -> String {
    let (boundary, body) = multipart("a.nef", &std::fs::read(path).unwrap());
    let req = Request::builder()
        .method(Method::POST)
        .uri("/v1/images")
        .header("x-edp-request", "1")
        .header(header::COOKIE, format!("edp_session={tok}"))
        .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={boundary}"))
        .body(Body::from(body))
        .unwrap();
    let r = send(&e.app, req).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let id = r.json()["items"][0]["image"]["id"].as_str().expect("tệp được nhận").to_string();
    let start = Instant::now();
    loop {
        let v = get(&e.app, &format!("/v1/images/{id}"), tok).await.json();
        if v["status"] == "ready" {
            return id;
        }
        assert!(v["status"] != "failed", "ảnh bị lỗi khi ingest: {}", v["error"]);
        assert!(start.elapsed() < Duration::from_secs(240), "quá 240 giây chờ ingest");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Chạy mọi lô đang `queued` cho đến khi không còn lô nào.
async fn run_all(e: &Env) {
    while batch_run::run_next(&e.state).await.expect("chạy lô") {}
}

async fn batch_of(e: &Env, tok: &str, id: &str) -> Value {
    get(&e.app, &format!("/v1/batches/{id}"), tok).await.json()
}

fn item<'a>(b: &'a Value, image: &str) -> &'a Value {
    b["items"].as_array().unwrap().iter().find(|i| i["image_id"] == image).expect("có mục của ảnh")
}

/// Đầu ra chữ đúng khuôn prompt v7: một đề xuất tăng phơi sáng trên `scope`.
fn edits_out(scope: &str) -> String {
    let edit = json!({"scope": scope, "param": "exposure", "band": "none", "channel": "none", "direction": "increase", "amount": "moderate", "reason": "brighten"});
    json!({"analysis": "Brighten the skin.", "edits": [edit], "effects": [], "unsupported": []}).to_string()
}

fn scene_out() -> String {
    json!({"scene": "indoor", "time_of_day": "day", "main_light": "side_left", "people": 0, "subject": "a window", "background": "wall", "mood": "calm"}).to_string()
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

/// Máy chủ giả đóng vai `llama-server`: yêu cầu có ảnh trả mô tả cảnh, yêu cầu chữ trả đề xuất `edits`.
async fn fake_llm(edits: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = listener.accept().await else { break };
            let edits = edits.clone();
            tokio::spawn(async move {
                let body = read_body(&mut s).await;
                let content = if body.contains("image_url") { scene_out() } else { edits };
                let text = json!({"choices": [{"message": {"content": content}}]}).to_string();
                let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len());
                let _ = s.write_all(resp.as_bytes()).await;
                let _ = s.shutdown().await;
            });
        }
    });
    addr
}

// ----- ca không cần RAW -----

#[tokio::test]
async fn question_and_oversized_batches_are_refused() {
    let e = env(&[]).await;
    let tok = user_session(&e, "lo-cau-hoi@example.com").await;
    // câu hỏi không phải lệnh chỉnh ảnh: 422 trước khi có lô (không gọi mô hình)
    for q in ["what can you do with this photo?", "ảnh này là gì?"] {
        let r = post(&e.app, "/v1/batches", &tok, json!({"image_ids": ["00000000-0000-0000-0000-000000000001"], "command": q})).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "câu hỏi phải bị chặn");
        assert_eq!(r.json()["code"], "BATCH_INVALID");
    }
    // 26 ảnh: vượt giới hạn 25 (DEC-041)
    let ids: Vec<String> = (0..26).map(|i| format!("00000000-0000-0000-0000-{i:012}")).collect();
    let r = post(&e.app, "/v1/batches", &tok, json!({"image_ids": ids, "theme_id": "neutral-muse"})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.json()["code"], "BATCH_INVALID");
}

// ----- ca cần RAW, mô hình mặt nạ và edp-raw-cli -----

#[tokio::test]
async fn theme_batch_writes_one_batch_revision_per_image() {
    let e = env(&[]).await;
    let tok = user_session(&e, "lo-chu-de@example.com").await;
    let paths = two_samples();
    let a = ingest_one(&e, &tok, &paths[0]).await;
    let b = ingest_one(&e, &tok, &paths[1]).await;
    let r = post(&e.app, "/v1/batches", &tok, json!({"image_ids": [a, b], "theme_id": "neutral-muse"})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{}", String::from_utf8_lossy(&r.bytes));
    let bid = r.json()["batch_id"].as_str().unwrap().to_string();

    run_all(&e).await;

    let lot = batch_of(&e, &tok, &bid).await;
    assert_eq!(lot["status"], "done", "lô: {lot}");
    assert_eq!(lot["done"], 2);
    let mut recipes = Vec::new();
    for image in [&a, &b] {
        let it = item(&lot, image);
        assert_eq!(it["status"], "done", "mục: {it}");
        let rev = get(&e.app, &format!("/v1/images/{image}/recipe"), &tok).await.json();
        assert_eq!(rev["label"], format!("batch:{bid}"));
        assert_eq!(rev["theme"]["id"], "neutral-muse");
        assert!(it["report"]["theme"]["adapt"].is_object(), "báo cáo phải có adapt");
        assert_eq!(get(&e.app, &format!("/v1/images/{image}/thumbnail"), &tok).await.status, StatusCode::OK);
        recipes.push(rev["recipe"].to_string());
    }
    // mỗi ảnh tự có Recipe riêng (không dùng số đo của ảnh kia)
    assert_ne!(recipes[0], recipes[1], "hai ảnh khác nhau phải có Recipe khác nhau");
}

#[tokio::test]
async fn command_batch_adds_skin_or_explains_why_not() {
    let llm = fake_llm(edits_out("skin")).await;
    let e = env(&[("EDP_LLM_BASE_URL", llm), ("EDP_AI_EDIT_PROMPT_VERSION", "7".to_string())]).await;
    let tok = user_session(&e, "lo-cau-lenh@example.com").await;
    let paths = two_samples();
    let a = ingest_one(&e, &tok, &paths[0]).await;
    let r = post(&e.app, "/v1/batches", &tok, json!({"image_ids": [a], "command": "làm da sáng hơn một chút"})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let bid = r.json()["batch_id"].as_str().unwrap().to_string();

    run_all(&e).await;

    let lot = batch_of(&e, &tok, &bid).await;
    let it = item(&lot, &a);
    assert_eq!(it["status"], "done", "mục: {it}");
    let report = &it["report"];
    assert!(report["ai"].is_object(), "phải có phần AI: {report}");
    // ảnh có người: đề xuất da phải được áp; ảnh không người: phải có ghi chú "không áp dụng được phần da" và không chỉnh toàn ảnh
    let skin_applied = report["ai"]["sliders"].as_array().unwrap().iter().any(|s| s["scope"] == "skin" && s["applied"] == true);
    let no_person = report["attention"].as_array().unwrap().iter().any(|s| s.as_str().unwrap_or("").contains("skin part could not be applied"));
    assert!(skin_applied || no_person, "ảnh có người phải áp da; ảnh không người phải có ghi chú: {report}");
}

#[tokio::test]
async fn cancel_stops_a_running_batch() {
    let e = env(&[]).await;
    let tok = user_session(&e, "lo-huy@example.com").await;
    let paths = two_samples();
    let a = ingest_one(&e, &tok, &paths[0]).await;
    let b = ingest_one(&e, &tok, &paths[1]).await;
    let r = post(&e.app, "/v1/batches", &tok, json!({"image_ids": [a, b], "theme_id": "neutral-muse"})).await;
    let bid = r.json()["batch_id"].as_str().unwrap().to_string();

    let st = e.state.clone();
    let runner = tokio::spawn(async move { batch_run::run_next(&st).await });
    tokio::time::sleep(Duration::from_millis(400)).await;
    let c = post(&e.app, &format!("/v1/batches/{bid}/cancel"), &tok, json!({})).await;
    assert_eq!(c.status, StatusCode::OK);
    runner.await.unwrap().unwrap();

    let lot = batch_of(&e, &tok, &bid).await;
    assert_eq!(lot["status"], "cancelled");
    assert_eq!(lot["done"], 0, "không mục nào được xong: {lot}");
    for it in lot["items"].as_array().unwrap() {
        assert_eq!(it["status"], "skipped", "mục sau hủy phải là skipped: {it}");
    }
}

#[tokio::test]
async fn restart_resumes_a_running_batch() {
    let e = env(&[]).await;
    let tok = user_session(&e, "lo-khoi-dong@example.com").await;
    let paths = two_samples();
    let a = ingest_one(&e, &tok, &paths[0]).await;
    let r = post(&e.app, "/v1/batches", &tok, json!({"image_ids": [a], "theme_id": "neutral-muse"})).await;
    let bid = r.json()["batch_id"].as_str().unwrap().to_string();
    // mô phỏng máy chủ tắt giữa lô: lô và mục còn `running`
    let now = edp_api::clock::fmt(e.state.now());
    e.state.store.set_batch_status(&bid, "running", &now).await.unwrap();
    e.state.store.set_item_running(&bid, &a, &now).await.unwrap();

    assert_eq!(batch_run::recover(&e.state).await.unwrap(), 1, "lô running được đưa về queued");
    run_all(&e).await;

    let lot = batch_of(&e, &tok, &bid).await;
    assert_eq!(lot["status"], "done", "lô: {lot}");
    assert_eq!(item(&lot, &a)["status"], "done");
}
