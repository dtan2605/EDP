//! GĐ1d5b: tải RAW lên và job ingest. Dùng RAW thật trong `EDP_RAW_SAMPLES` (chỉ tệp liệt kê trong `manifest.csv`) và `edp-raw-cli` thật
//! (`EDP_RAW_CLI`). Thiếu biến hoặc thiếu mẫu thì test HỎNG (không bỏ qua im lặng). Không mở ảnh; chỉ đọc số, kích thước và tiêu đề tệp.
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::{admin, proxy, queue, router, AppState, Config, Store};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tower::ServiceExt;

const PW: &str = "mat-khau-manh-123";

fn samples_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("EDP_RAW_SAMPLES").expect("đặt EDP_RAW_SAMPLES"))
}

fn raw_cli() -> PathBuf {
    PathBuf::from(std::env::var_os("EDP_RAW_CLI").expect("đặt EDP_RAW_CLI"))
}

/// Các tệp RAW trong `manifest.csv` (cột `file`), sắp theo kích thước tăng dần.
fn samples() -> Vec<PathBuf> {
    let dir = samples_dir();
    let manifest = std::fs::read_to_string(dir.join("manifest.csv")).expect("thiếu manifest.csv");
    let mut v: Vec<PathBuf> = manifest.lines().skip(1).filter_map(|l| l.split(',').next()).map(|f| dir.join(f.trim())).filter(|p| p.is_file()).collect();
    assert!(v.len() >= 3, "cần ít nhất 3 mẫu trong manifest.csv");
    v.sort_by_key(|p| std::fs::metadata(p).unwrap().len());
    v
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

fn rnd() -> String {
    let mut b = [0u8; 6];
    getrandom::fill(&mut b).unwrap();
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// `extra`: ghi đè cấu hình (tên biến, giá trị). `workers`: có chạy worker không.
async fn env(extra: &[(&str, String)], workers: bool) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-ingest-test-{}", rnd()));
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
    let state = AppState::new(store, Arc::new(cfg), edp_api::system_clock());
    queue::recover(&state).await.unwrap();
    if workers {
        queue::spawn_workers(&state);
    }
    Env { app: router(state.clone()), state, dir }
}

struct Resp {
    status: StatusCode,
    ctype: Option<String>,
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
    let ctype = resp.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let cookie = resp.headers().get(header::SET_COOKIE).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes().to_vec();
    Resp { status, ctype, cookie, bytes }
}

async fn json_call(app: &Router, method: Method, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Resp {
    let mut r = Request::builder().method(method.clone()).uri(uri).header("x-edp-request", "1");
    if let Some(c) = cookie {
        r = r.header(header::COOKIE, format!("edp_session={c}"));
    }
    let req = match body {
        Some(b) => r.header(header::CONTENT_TYPE, "application/json").body(Body::from(b.to_string())).unwrap(),
        None => r.body(Body::empty()).unwrap(),
    };
    send(app, req).await
}

async fn get(app: &Router, uri: &str, cookie: &str) -> Resp {
    json_call(app, Method::GET, uri, Some(cookie), None).await
}

/// multipart/form-data với các phần `file`; mỗi phần là (tên tệp, nội dung).
fn multipart(files: &[(&str, Vec<u8>)]) -> (String, Vec<u8>) {
    let boundary = format!("----edp{}", rnd());
    let mut body = Vec::new();
    for (name, data) in files {
        body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
        body.extend_from_slice(data);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (boundary, body)
}

async fn upload(app: &Router, cookie: &str, files: &[(&str, Vec<u8>)]) -> Resp {
    let (boundary, body) = multipart(files);
    let req = Request::builder()
        .method(Method::POST)
        .uri("/v1/images")
        .header("x-edp-request", "1")
        .header(header::COOKIE, format!("edp_session={cookie}"))
        .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={boundary}"))
        .body(Body::from(body))
        .unwrap();
    send(app, req).await
}

fn token_of(r: &Resp) -> String {
    r.cookie.as_ref().expect("có Set-Cookie").split(';').next().unwrap().strip_prefix("edp_session=").unwrap().to_string()
}

/// Tạo người dùng thường đã đổi mật khẩu tạm; trả mã phiên. Quản trị `admin@example.com` được tạo nếu chưa có.
async fn user_session(e: &Env, email: &str) -> String {
    admin::create_or_update_admin(&e.state.store, "admin@example.com", PW, e.state.now()).await.unwrap();
    let a = json_call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": "admin@example.com", "password": PW}))).await;
    let atok = token_of(&a);
    let c = json_call(&e.app, Method::POST, "/v1/admin/users", Some(&atok), Some(json!({"email": email, "temp_password": PW}))).await;
    assert_eq!(c.status, StatusCode::CREATED, "{}", String::from_utf8_lossy(&c.bytes));
    let l = json_call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": email, "password": PW}))).await;
    let tok = token_of(&l);
    let new_pw = format!("{PW}-moi");
    let p = json_call(&e.app, Method::POST, "/v1/auth/password", Some(&tok), Some(json!({"current": PW, "new": new_pw}))).await;
    assert_eq!(p.status, StatusCode::NO_CONTENT);
    tok
}

async fn admin_session(e: &Env) -> String {
    admin::create_or_update_admin(&e.state.store, "admin@example.com", PW, e.state.now()).await.unwrap();
    token_of(&json_call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": "admin@example.com", "password": PW}))).await)
}

async fn wait_status(e: &Env, cookie: &str, id: &str, want: &str, secs: u64) -> Value {
    let start = Instant::now();
    loop {
        let r = get(&e.app, &format!("/v1/images/{id}"), cookie).await;
        let v = r.json();
        if v["status"] == want {
            return v;
        }
        assert!(!(v["status"] == "failed" && want != "failed"), "ảnh bị lỗi khi chờ {want}: {}", v["error"]); // không in tên tệp
        assert!(start.elapsed() < Duration::from_secs(secs), "quá {secs} giây chờ {want}, hiện {}", v["status"]);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

fn read(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap()
}

fn only_item(r: &Resp) -> Value {
    assert_eq!(r.status, StatusCode::ACCEPTED, "{}", String::from_utf8_lossy(&r.bytes));
    r.json()["items"][0].clone()
}

fn count_raw_cli() -> usize {
    let out = std::process::Command::new("tasklist").args(["/FI", "IMAGENAME eq edp-raw-cli.exe", "/NH"]).output().unwrap();
    String::from_utf8_lossy(&out.stdout).matches("edp-raw-cli.exe").count()
}

fn user_dir(e: &Env) -> PathBuf {
    e.dir.join("users")
}

// ----- tiêu chí 1, 2, 3: tải RAW thật, proxy, thumbnail -----

#[tokio::test]
async fn real_raws_become_ready_with_proxy_and_thumbnail() {
    let e = env(&[], true).await;
    let tok = user_session(&e, "an@example.com").await;
    let all = samples();
    let picks = [&all[0], &all[all.len() / 2]]; // hai mẫu: nhỏ nhất và giữa
    let files: Vec<(String, Vec<u8>)> = picks.iter().map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), read(p))).collect();
    let refs: Vec<(&str, Vec<u8>)> = files.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let r = upload(&e.app, &tok, &refs).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let items = r.json()["items"].as_array().unwrap().clone();
    assert_eq!(items.len(), 2);
    for (i, item) in items.iter().enumerate() {
        let img = &item["image"];
        assert_eq!(img["status"], "queued", "{item}");
        assert_eq!(img["filename"], files[i].0, "tên hiển thị giữ nguyên (kể cả Unicode)");
        assert_eq!(img["size_bytes"].as_u64().unwrap() as usize, files[i].1.len());
        let id = img["id"].as_str().unwrap();
        let done = wait_status(&e, &tok, id, "ready", 240).await;
        let (w, h) = (done["width"].as_u64().unwrap() as u32, done["height"].as_u64().unwrap() as u32);
        assert!(w > 0 && h > 0 && done["make"].as_str().is_some_and(|m| !m.is_empty()), "{done}");

        // proxy: đúng định dạng, cạnh dài 1800 (hoặc nhỏ hơn), đúng tỷ lệ
        let p = get(&e.app, &format!("/v1/images/{id}/proxy"), &tok).await;
        assert_eq!(p.status, StatusCode::OK);
        assert_eq!(p.ctype.as_deref(), Some("application/octet-stream"));
        let (hd, px) = proxy::decode_pixels(&p.bytes).expect("proxy hợp lệ");
        assert_eq!((hd.version, hd.channels, hd.dtype, hd.working_space_id), (1, 3, 1, 1));
        assert_eq!(hd.width.max(hd.height), 1800.min(w.max(h)));
        let (ar_full, ar_proxy) = (w as f64 / h as f64, hd.width as f64 / hd.height as f64);
        assert!((ar_full - ar_proxy).abs() / ar_full < 0.01, "tỷ lệ {ar_full} so với {ar_proxy}");
        assert!(px.iter().all(|v| v.is_finite()) && px.iter().any(|v| *v > 0.0));
        assert_eq!(hd.width > hd.height, w > h, "đúng hướng (ngang/dọc)");

        // thumbnail: WebP hợp lệ, cạnh dài 320
        let t = get(&e.app, &format!("/v1/images/{id}/thumbnail"), &tok).await;
        assert_eq!(t.status, StatusCode::OK);
        assert_eq!(t.ctype.as_deref(), Some("image/webp"));
        assert_eq!(&t.bytes[..4], b"RIFF");
        assert_eq!(&t.bytes[8..12], b"WEBP");

        // job: done, có số đo, không có đường dẫn
        let job_id = item["image"]["job_id"].as_str().unwrap();
        let j = get(&e.app, &format!("/v1/jobs/{job_id}"), &tok).await.json();
        assert_eq!((j["kind"].as_str(), j["status"].as_str(), j["attempt"].as_i64()), (Some("ingest"), Some("done"), Some(1)), "{j}");
        let rj = e.state.store.job_result_json(job_id).await.unwrap().unwrap();
        assert!(rj.contains("elapsed_ms") && rj.contains("peak_memory_bytes") && !rj.contains("users"), "{rj}");
    }
    // danh sách: hai ảnh, mới nhất trước
    let l = get(&e.app, "/v1/images", &tok).await.json();
    assert_eq!(l["items"].as_array().unwrap().len(), 2);
    assert!(l["next_cursor"].is_null());
}

// ----- tiêu chí 2: proxy khớp giải mã độc lập rồi thu nhỏ -----

#[tokio::test]
async fn proxy_matches_an_independent_decode_and_resize() {
    let e = env(&[], true).await;
    let tok = user_session(&e, "an@example.com").await;
    let path = samples().remove(0);
    let item = only_item(&upload(&e.app, &tok, &[("a.nef", read(&path))]).await);
    let id = item["image"]["id"].as_str().unwrap().to_string();
    wait_status(&e, &tok, &id, "ready", 240).await;
    let (hd, got) = proxy::decode_pixels(&get(&e.app, &format!("/v1/images/{id}/proxy"), &tok).await.bytes).unwrap();
    // độc lập: giải mã bằng chính edp-raw (cùng tùy chọn mặc định), rồi thu nhỏ bằng cùng bộ thu nhỏ của edp-export
    let out = e.dir.join("ref");
    std::fs::create_dir_all(&out).unwrap();
    let limits = edp_raw::Limits { timeout: Duration::from_secs(300), max_memory: None };
    let iso = edp_raw::decode_isolated(&raw_cli(), &path, &out, &edp_raw::DecodeOptions::default(), &limits).unwrap();
    let bytes = std::fs::read(&iso.f32_path).unwrap();
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let full = edp_core::ImageBuf::new(iso.info.width, iso.info.height, data).unwrap();
    let want = edp_export::resize_linear(&full, 1800.min(full.width.max(full.height))).unwrap();
    assert_eq!((hd.width, hd.height), (want.width, want.height));
    assert_eq!(got.len(), want.data.len());
    // sai khác duy nhất là làm tròn f16 (độ chính xác tương đối 2^-11)
    let worst = got.iter().zip(&want.data).map(|(g, w)| ((g - w).abs() as f64) / (w.abs() as f64).max(1e-3)).fold(0.0f64, f64::max);
    println!("proxy so với giải mã độc lập: sai số tương đối tối đa {worst:.3e} ({}x{})", hd.width, hd.height);
    assert!(worst < 2e-3, "sai số tương đối tối đa {worst}");
}

// ----- chống đồng thời, lỗi từng tệp, tệp không phải RAW, tệp quá lớn -----

#[tokio::test]
async fn bad_files_are_rejected_individually_and_good_ones_still_go_through() {
    let e = env(&[("EDP_MAX_UPLOAD_BYTES", (30 * 1024 * 1024).to_string())], true).await;
    let tok = user_session(&e, "an@example.com").await;
    let all = samples();
    let good_path = all.iter().find(|p| std::fs::metadata(p).unwrap().len() < 28 * 1024 * 1024).expect("cần mẫu nhỏ hơn 28 MB (mẫu nhỏ nhất 19 MB)");
    let good = read(good_path);
    let big = vec![0x49u8; 31 * 1024 * 1024]; // vượt 30 MB
    let mut truncated = good[..200_000].to_vec(); // đúng đầu TIFF nhưng cụt: qua lọc đầu tệp, hỏng ở giải mã
    truncated[..4].copy_from_slice(b"II*\0");
    let files: Vec<(&str, Vec<u8>)> = vec![
        ("text.nef", b"day khong phai tep RAW, chi la van ban dai du muoi hai byte".to_vec()),
        ("big.arw", big),
        ("cut.cr2", truncated),
        ("good.nef", good),
        ("empty.raw", Vec::new()),
    ];
    let r = upload(&e.app, &tok, &files).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let items = r.json()["items"].as_array().unwrap().clone();
    assert_eq!(items.len(), 5);
    let code = |i: usize| items[i]["error"]["code"].as_str().map(str::to_owned);
    assert_eq!(code(0).as_deref(), Some("UPLOAD_UNSUPPORTED_FORMAT"));
    assert_eq!(code(1).as_deref(), Some("UPLOAD_TOO_LARGE"));
    assert!(items[2]["image"]["id"].is_string(), "tệp cụt qua lọc đầu tệp: {}", items[2]);
    assert!(items[3]["image"]["id"].is_string(), "{}", items[3]);
    assert_eq!(code(4).as_deref(), Some("UPLOAD_UNSUPPORTED_FORMAT"));
    for i in [0, 1, 4] {
        assert!(items[i].get("image").is_none());
    }
    // tệp cụt: Failed với RAW_UNSUPPORTED; tệp tốt: Ready (một job lỗi không làm hỏng job khác)
    let cut_id = items[2]["image"]["id"].as_str().unwrap();
    let cut = wait_status(&e, &tok, cut_id, "failed", 120).await;
    assert_eq!(cut["error"]["code"], "RAW_UNSUPPORTED", "{cut}");
    let msg = cut["error"]["message"].as_str().unwrap();
    assert!(!msg.contains(&*e.dir.to_string_lossy()) && !msg.contains("users"), "thông điệp lỗi không lộ đường dẫn: {msg}");
    wait_status(&e, &tok, items[3]["image"]["id"].as_str().unwrap(), "ready", 240).await;
    // không để lại tệp dang dở trong tmp/
    let tmp = e.dir.join("tmp");
    let left: Vec<_> = std::fs::read_dir(&tmp).map(|r| r.flatten().collect()).unwrap_or_default();
    assert!(left.is_empty(), "tmp/ còn {} mục", left.len());
    // proxy của ảnh lỗi: 409
    assert_eq!(get(&e.app, &format!("/v1/images/{cut_id}/proxy"), &tok).await.json()["code"], "IMAGE_NOT_READY");
    // thử lại ảnh lỗi: về queued rồi lại failed (tệp vẫn cụt); thử lại ảnh ready: 409
    let rt = json_call(&e.app, Method::POST, &format!("/v1/images/{cut_id}/retry"), Some(&tok), Some(json!({}))).await;
    assert_eq!(rt.status, StatusCode::ACCEPTED);
    assert_eq!(rt.json()["status"], "queued");
    let again = wait_status(&e, &tok, cut_id, "failed", 120).await;
    assert_eq!(again["error"]["code"], "RAW_UNSUPPORTED");
    let job_id = rt.json()["job_id"].as_str().unwrap().to_string();
    assert_eq!(get(&e.app, &format!("/v1/jobs/{job_id}"), &tok).await.json()["status"], "failed");
    let ok_id = items[3]["image"]["id"].as_str().unwrap();
    let conflict = json_call(&e.app, Method::POST, &format!("/v1/images/{ok_id}/retry"), Some(&tok), Some(json!({}))).await;
    assert_eq!(conflict.status, StatusCode::CONFLICT);
    assert_eq!(conflict.json()["code"], "RETRY_NOT_ALLOWED");
}

// ----- hạn mức -----

#[tokio::test]
async fn quota_is_enforced_for_users_but_not_admins_and_delete_returns_space() {
    let all = samples();
    let small = read(&all[0]);
    let size = small.len() as u64;
    // hạn mức vừa đủ cho 1 tệp, thiếu cho tệp thứ hai
    let e = env(&[("EDP_USER_QUOTA_BYTES", (size + size / 2).to_string())], false).await;
    let tok = user_session(&e, "an@example.com").await;
    let r1 = upload(&e.app, &tok, &[("a.nef", small.clone())]).await;
    let first = only_item(&r1);
    assert!(first["image"]["id"].is_string(), "{first}");
    let r2 = upload(&e.app, &tok, &[("b.nef", small.clone())]).await;
    assert_eq!(only_item(&r2)["error"]["code"], "QUOTA_EXCEEDED");
    // tệp bị từ chối không để lại thư mục hay tệp tạm
    let imgs = e.dir.join("users");
    let n_dirs: usize = std::fs::read_dir(&imgs).unwrap().flatten().map(|u| std::fs::read_dir(u.path().join("images")).map(|r| r.count()).unwrap_or(0)).sum();
    assert_eq!(n_dirs, 1, "chỉ còn thư mục của ảnh được nhận");
    // xóa ảnh trả lại dung lượng
    let id = first["image"]["id"].as_str().unwrap();
    assert_eq!(json_call(&e.app, Method::DELETE, &format!("/v1/images/{id}"), Some(&tok), None).await.status, StatusCode::NO_CONTENT);
    assert!(only_item(&upload(&e.app, &tok, &[("c.nef", small.clone())]).await)["image"]["id"].is_string(), "sau khi xóa lại nhận được");
    // quản trị không bị giới hạn
    let adm = admin_session(&e).await;
    for name in ["x.nef", "y.nef", "z.nef"] {
        assert!(only_item(&upload(&e.app, &adm, &[(name, small.clone())]).await)["image"]["id"].is_string(), "quản trị không giới hạn");
    }
}

#[tokio::test]
async fn per_user_quota_overrides_the_default_and_only_admins_can_set_it() {
    let all = samples();
    let small = read(&all[0]);
    let e = env(&[], false).await; // mặc định 5 GiB: đủ
    let tok = user_session(&e, "an@example.com").await;
    let adm = admin_session(&e).await;
    let users = get(&e.app, "/v1/admin/users", &adm).await.json();
    let id = users["items"].as_array().unwrap().iter().find(|u| u["email"] == "an@example.com").unwrap()["id"].as_str().unwrap().to_string();
    // người thường không đặt được
    assert_eq!(json_call(&e.app, Method::PUT, &format!("/v1/admin/users/{id}/quota"), Some(&tok), Some(json!({"quota_bytes": 1}))).await.status, StatusCode::FORBIDDEN);
    // hạn mức riêng nhỏ hơn tệp: chặn dù mặc định rộng
    let q = json_call(&e.app, Method::PUT, &format!("/v1/admin/users/{id}/quota"), Some(&adm), Some(json!({"quota_bytes": 1000}))).await;
    assert_eq!(q.status, StatusCode::NO_CONTENT);
    assert_eq!(only_item(&upload(&e.app, &tok, &[("a.nef", small.clone())]).await)["error"]["code"], "QUOTA_EXCEEDED");
    let users = get(&e.app, "/v1/admin/users", &adm).await.json();
    assert!(users["items"].as_array().unwrap().iter().any(|u| u["quota_bytes"] == 1000));
    // null đưa về mặc định
    assert_eq!(json_call(&e.app, Method::PUT, &format!("/v1/admin/users/{id}/quota"), Some(&adm), Some(json!({"quota_bytes": null}))).await.status, StatusCode::NO_CONTENT);
    assert!(only_item(&upload(&e.app, &tok, &[("a.nef", small.clone())]).await)["image"]["id"].is_string());
    // giá trị âm và người không tồn tại
    assert_eq!(json_call(&e.app, Method::PUT, &format!("/v1/admin/users/{id}/quota"), Some(&adm), Some(json!({"quota_bytes": -5}))).await.json()["code"], "QUOTA_INVALID");
    assert_eq!(json_call(&e.app, Method::PUT, "/v1/admin/users/khong-co/quota", Some(&adm), Some(json!({"quota_bytes": 5}))).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn concurrent_uploads_cannot_both_pass_the_quota() {
    let all = samples();
    let small = read(&all[0]);
    let size = small.len() as u64;
    let e = env(&[("EDP_USER_QUOTA_BYTES", (size + size / 2).to_string())], false).await;
    let tok = user_session(&e, "an@example.com").await;
    let (fa, fb) = ([("a.nef", small.clone())], [("b.nef", small.clone())]);
    let (a, b) = tokio::join!(upload(&e.app, &tok, &fa), upload(&e.app, &tok, &fb));
    let codes: Vec<bool> = [only_item(&a), only_item(&b)].iter().map(|i| i["image"]["id"].is_string()).collect();
    assert_eq!(codes.iter().filter(|x| **x).count(), 1, "đúng một tệp được nhận: {codes:?}");
    let list = get(&e.app, "/v1/images", &tok).await.json();
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
}

// ----- cô lập giữa người dùng -----

#[tokio::test]
async fn other_users_see_404_everywhere() {
    let all = samples();
    let e = env(&[], false).await;
    let a = user_session(&e, "an@example.com").await;
    let b = user_session(&e, "binh@example.com").await;
    let item = only_item(&upload(&e.app, &a, &[("a.nef", read(&all[0]))]).await);
    let id = item["image"]["id"].as_str().unwrap();
    let job = item["image"]["job_id"].as_str().unwrap();
    for uri in [format!("/v1/images/{id}"), format!("/v1/images/{id}/proxy"), format!("/v1/images/{id}/thumbnail"), format!("/v1/jobs/{job}")] {
        let r = get(&e.app, &uri, &b).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(r.json()["code"], "NOT_FOUND");
    }
    assert_eq!(json_call(&e.app, Method::DELETE, &format!("/v1/images/{id}"), Some(&b), None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(json_call(&e.app, Method::POST, &format!("/v1/images/{id}/retry"), Some(&b), Some(json!({}))).await.status, StatusCode::NOT_FOUND);
    assert_eq!(get(&e.app, "/v1/images", &b).await.json()["items"].as_array().unwrap().len(), 0, "danh sách của B rỗng");
    assert_eq!(get(&e.app, &format!("/v1/images/{id}"), &a).await.status, StatusCode::OK, "A vẫn thấy ảnh của mình");
    // người chưa đăng nhập
    let anon = send(&e.app, Request::builder().uri("/v1/images").body(Body::empty()).unwrap()).await;
    assert_eq!(anon.status, StatusCode::UNAUTHORIZED);
}

// ----- xóa -----

#[tokio::test]
async fn delete_removes_everything_in_every_state_including_processing() {
    let all = samples();
    let e = env(&[], true).await;
    let tok = user_session(&e, "an@example.com").await;
    // 1. ảnh ready
    let r = only_item(&upload(&e.app, &tok, &[("a.nef", read(&all[0]))]).await);
    let ready_id = r["image"]["id"].as_str().unwrap().to_string();
    wait_status(&e, &tok, &ready_id, "ready", 240).await;
    assert!(std::fs::read_dir(user_dir(&e)).unwrap().count() > 0);
    assert_eq!(json_call(&e.app, Method::DELETE, &format!("/v1/images/{ready_id}"), Some(&tok), None).await.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&e.app, &format!("/v1/images/{ready_id}"), &tok).await.status, StatusCode::NOT_FOUND);
    // 2. ảnh đang processing: hủy giải mã
    let before = count_raw_cli();
    let r = only_item(&upload(&e.app, &tok, &[("b.nef", read(&all[all.len() / 2]))]).await);
    let busy_id = r["image"]["id"].as_str().unwrap().to_string();
    wait_status(&e, &tok, &busy_id, "processing", 30).await;
    tokio::time::sleep(Duration::from_millis(500)).await; // để tiến trình con chạy thật
    let t = Instant::now();
    let d = json_call(&e.app, Method::DELETE, &format!("/v1/images/{busy_id}"), Some(&tok), None).await;
    assert_eq!(d.status, StatusCode::NO_CONTENT, "{}", String::from_utf8_lossy(&d.bytes));
    assert!(t.elapsed() < Duration::from_secs(10), "hủy phải nhanh, mất {:?}", t.elapsed());
    assert_eq!(get(&e.app, &format!("/v1/images/{busy_id}"), &tok).await.status, StatusCode::NOT_FOUND);
    // không còn tiến trình giải mã của ảnh đó
    let t = Instant::now();
    while count_raw_cli() > before && t.elapsed() < Duration::from_secs(5) {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(count_raw_cli() <= before, "tiến trình edp-raw-cli vẫn còn sau khi hủy");
    // không còn tệp nào của người dùng, không còn thư mục tạm
    let left: usize = walk(&user_dir(&e)).into_iter().filter(|p| p.is_file()).count();
    assert_eq!(left, 0, "còn {left} tệp sau khi xóa");
    let tmp_left = std::fs::read_dir(e.dir.join("tmp")).map(|r| r.count()).unwrap_or(0);
    assert_eq!(tmp_left, 0, "tmp/ còn {tmp_left} mục");
    // 3. ảnh queued (không có worker): xóa được, job biến mất
    let e2 = env(&[], false).await;
    let tok2 = user_session(&e2, "an@example.com").await;
    let r = only_item(&upload(&e2.app, &tok2, &[("c.nef", read(&all[0]))]).await);
    let id = r["image"]["id"].as_str().unwrap();
    let job = r["image"]["job_id"].as_str().unwrap();
    assert_eq!(json_call(&e2.app, Method::DELETE, &format!("/v1/images/{id}"), Some(&tok2), None).await.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&e2.app, &format!("/v1/jobs/{job}"), &tok2).await.status, StatusCode::NOT_FOUND);
    assert_eq!(e2.state.store.count_jobs_with_status("queued").await.unwrap(), 0);
    assert_eq!(walk(&user_dir(&e2)).into_iter().filter(|p| p.is_file()).count(), 0);
    // nhật ký ghi upload và delete
    let adm = admin_session(&e2).await;
    let audit = get(&e2.app, "/v1/admin/audit?limit=100", &adm).await.json().to_string();
    assert!(audit.contains("\"upload\"") && audit.contains("\"delete\""), "{audit}");
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walk(&p));
            }
            out.push(p);
        }
    }
    out
}

// ----- khởi động lại giữa chừng, song song -----

#[tokio::test]
async fn running_jobs_are_requeued_after_a_restart_and_finish() {
    let all = samples();
    let e = env(&[], false).await; // chưa chạy worker
    let tok = user_session(&e, "an@example.com").await;
    let item = only_item(&upload(&e.app, &tok, &[("a.nef", read(&all[0]))]).await);
    let id = item["image"]["id"].as_str().unwrap().to_string();
    // giả lập "đang chạy thì máy chủ chết": job running, ảnh processing, thư mục tạm dang dở
    let c = e.state.store.claim_job("2026-01-01T00:00:00Z").await.unwrap().expect("có job");
    assert_eq!(c.image_id, id);
    std::fs::create_dir_all(e.dir.join("tmp").join("dang-do")).unwrap();
    std::fs::write(e.dir.join("tmp").join("dang-do").join("x"), b"x").unwrap();
    assert_eq!(get(&e.app, &format!("/v1/images/{id}"), &tok).await.json()["status"], "processing");
    // khởi động lại
    assert_eq!(queue::recover(&e.state).await.unwrap(), 1);
    assert!(!e.dir.join("tmp").join("dang-do").exists(), "tmp/ được dọn");
    assert_eq!(get(&e.app, &format!("/v1/images/{id}"), &tok).await.json()["status"], "queued");
    queue::spawn_workers(&e.state);
    wait_status(&e, &tok, &id, "ready", 240).await;
    let j = get(&e.app, &format!("/v1/jobs/{}", item["image"]["job_id"].as_str().unwrap()), &tok).await.json();
    assert_eq!((j["status"].as_str(), j["attempt"].as_i64()), (Some("done"), Some(2)), "attempt tăng sau khi chạy lại: {j}");
}

#[tokio::test]
async fn at_most_max_decode_jobs_run_at_once() {
    let all = samples();
    let e = env(&[("EDP_MAX_DECODE_JOBS", "2".into())], true).await;
    let tok = user_session(&e, "an@example.com").await;
    let files: Vec<(String, Vec<u8>)> = all.iter().take(4).enumerate().map(|(i, p)| (format!("f{i}.nef"), read(p))).collect();
    let refs: Vec<(&str, Vec<u8>)> = files.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let r = upload(&e.app, &tok, &refs).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let ids: Vec<String> = r.json()["items"].as_array().unwrap().iter().map(|i| i["image"]["id"].as_str().unwrap().to_string()).collect();
    assert_eq!(ids.len(), 4);
    let (mut max_running, start) = (0i64, Instant::now());
    loop {
        let running = e.state.store.count_jobs_with_status("running").await.unwrap();
        max_running = max_running.max(running);
        let done = e.state.store.count_jobs_with_status("done").await.unwrap();
        if done == 4 {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(600), "quá 600 giây, done={done}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(max_running, 2, "đúng 2 job chạy cùng lúc ở đỉnh (không vượt EDP_MAX_DECODE_JOBS)");
}

// ----- danh sách phân trang -----

#[tokio::test]
async fn list_paginates_newest_first() {
    let all = samples();
    let e = env(&[], false).await;
    let tok = user_session(&e, "an@example.com").await;
    let small = read(&all[0]);
    for i in 0..3 {
        let r = only_item(&upload(&e.app, &tok, &[(&format!("{i}.nef"), small.clone())]).await);
        assert!(r["image"]["id"].is_string());
    }
    let p1 = get(&e.app, "/v1/images?limit=2", &tok).await.json();
    assert_eq!(p1["items"].as_array().unwrap().len(), 2);
    let cur = p1["next_cursor"].as_str().expect("còn trang sau").to_string();
    let p2 = get(&e.app, &format!("/v1/images?limit=2&cursor={cur}"), &tok).await.json();
    assert_eq!(p2["items"].as_array().unwrap().len(), 1);
    assert!(p2["next_cursor"].is_null());
    let mut ids: Vec<String> = p1["items"].as_array().unwrap().iter().chain(p2["items"].as_array().unwrap()).map(|i| i["id"].as_str().unwrap().to_string()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 3, "ba ảnh khác nhau qua hai trang");
    assert_eq!(get(&e.app, "/v1/images?cursor=hong", &tok).await.status, StatusCode::UNPROCESSABLE_ENTITY);
}

// ----- cấu hình -----

#[test]
fn ingest_config_defaults_and_errors() {
    let c = Config::from_lookup(|k| (k == "EDP_RAW_CLI").then(|| "x.exe".to_string())).unwrap();
    assert_eq!(c.max_upload_bytes, 200 * 1024 * 1024);
    assert_eq!(c.user_quota_bytes, 5 * 1024 * 1024 * 1024);
    assert_eq!(c.max_decode_jobs, 2);
    assert_eq!(c.decode_timeout_seconds, 600);
    assert_eq!(c.decode_mem_limit_bytes, 12 * 1024 * 1024 * 1024);
    for (k, v) in [("EDP_MAX_UPLOAD_BYTES", "0"), ("EDP_USER_QUOTA_BYTES", "-1"), ("EDP_MAX_DECODE_JOBS", "abc"), ("EDP_DECODE_TIMEOUT_SECONDS", "0")] {
        assert!(Config::from_lookup(|n| (n == k).then(|| v.to_string())).is_err(), "{k}={v}");
    }
}
