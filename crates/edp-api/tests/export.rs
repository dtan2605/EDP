//! GĐ1d5d: xuất file, tải về, xuất cả lô, kiểm GPU. Hai nhóm test:
//! - nhóm giả lập (không cần GPU, RAW hay mô hình): dùng một `edp-auto` giả (tệp `.cmd`) và ảnh nạp thẳng vào cơ sở dữ liệu, kiểm logic hàng đợi, ZIP, hạn, xóa, khởi động lại;
//! - nhóm thật (`real_*`): RAW thật (`EDP_RAW_SAMPLES`, chỉ tệp trong `manifest.csv`), `edp-raw-cli` thật (`EDP_RAW_CLI`), `edp-auto` thật (`EDP_AUTO_CLI`), GPU NVIDIA
//!   và mô hình thật. Thiếu thì test HỎNG (không bỏ qua im lặng). Không mở ảnh; thông điệp panic không chứa tên tệp RAW.
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::gpu::GpuState;
use edp_api::store_images::{IngestDone, NewImage};
use edp_api::{admin, queue, router, AppState, Config, Store};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tower::ServiceExt;

const PW: &str = "mat-khau-manh-123";

fn rnd() -> String {
    let mut b = [0u8; 6];
    getrandom::fill(&mut b).unwrap();
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// `edp-auto` giả: `probe` báo có GPU; `render` sao chép nội dung tệp "RAW" thành đầu ra. Tệp "RAW" chứa `FAILME` thì lỗi (mã thoát 1, báo cáo có đường dẫn bí mật
/// để kiểm không lộ), chứa `SLOWME` thì chờ 60 giây (để thử hủy, giới hạn đồng thời).
const FAKE_AUTO: &str = "@echo off\r\n\
setlocal enabledelayedexpansion\r\n\
if \"%~1\"==\"probe\" goto probe\r\n\
set \"RAW=%~2\"\r\n\
set \"OUT=\"\r\n\
set \"FMT=jpeg\"\r\n\
set \"CUBE=\"\r\n\
:next\r\n\
shift\r\n\
if \"%~1\"==\"\" goto run\r\n\
if \"%~1\"==\"--out\" set \"OUT=%~2\"\r\n\
if \"%~1\"==\"--format\" set \"FMT=%~2\"\r\n\
if \"%~1\"==\"--cube\" set \"CUBE=1\"\r\n\
goto next\r\n\
:run\r\n\
if not exist \"%OUT%\" mkdir \"%OUT%\"\r\n\
findstr /C:\"FAILME\" \"%RAW%\" >nul\r\n\
if %errorlevel%==0 goto failit\r\n\
findstr /C:\"OOMME\" \"%RAW%\" >nul\r\n\
if %errorlevel%==0 exit /b 3221226505\r\n\
findstr /C:\"SLOWME\" \"%RAW%\" >nul\r\n\
if %errorlevel%==0 ping -n 60 127.0.0.1 >nul\r\n\
set \"EXT=tif\"\r\n\
if \"%FMT%\"==\"jpeg\" set \"EXT=jpg\"\r\n\
if \"%FMT%\"==\"png8\" set \"EXT=png\"\r\n\
if \"%FMT%\"==\"png16\" set \"EXT=png\"\r\n\
if \"%FMT%\"==\"webp\" set \"EXT=webp\"\r\n\
copy /Y \"%RAW%\" \"%OUT%\\out.%EXT%\" >nul\r\n\
if defined CUBE copy /Y \"%RAW%\" \"%OUT%\\out.cube\" >nul\r\n\
if defined CUBE copy /Y \"%RAW%\" \"%OUT%\\out.base.tif\" >nul\r\n\
> \"%OUT%\\report.json\" echo {\"status\":\"ok\",\"error\":null,\"format\":\"%FMT%\",\"width\":10,\"height\":8,\"bytes\":1,\"layers\":[],\"masks_computed\":false,\"cube\":null,\"peak_memory_bytes\":1,\"timings\":{\"decode\":0.1,\"mask\":0.0,\"render\":0.1,\"export\":0.1}}\r\n\
exit /b 0\r\n\
:failit\r\n\
> \"%OUT%\\report.json\" echo {\"status\":\"failed\",\"error\":{\"code\":\"EXPORT_RENDER\",\"detail\":\"C:/secret/path.nef\"},\"format\":\"%FMT%\"}\r\n\
exit /b 1\r\n\
:probe\r\n\
echo {\"ok\":true,\"adapter\":\"fake\",\"backend\":\"Vulkan\"}\r\n\
exit /b 0\r\n";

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

/// `auto_cli`: `None` thì dùng tệp giả; `Some` thì đường dẫn thật. `real` cần thêm `EDP_RAW_CLI` và mô hình ở `models/` của dự án.
async fn env_with(extra: &[(&str, String)], workers: bool, real: bool) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-export-test-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let fake = dir.join("fake-auto.cmd");
    std::fs::write(&fake, FAKE_AUTO).unwrap();
    let extra: Vec<(String, String)> = extra.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    let cfg = Config::from_lookup(|k| {
        if let Some((_, v)) = extra.iter().find(|(n, _)| n == k) {
            return Some(v.clone());
        }
        match k {
            "EDP_DATA_DIR" => Some(dir.to_string_lossy().into_owned()),
            "EDP_AUTO_CLI" => Some(if real { std::env::var("EDP_AUTO_CLI").expect("đặt EDP_AUTO_CLI") } else { fake.to_string_lossy().into_owned() }),
            "EDP_RAW_CLI" => Some(std::env::var("EDP_RAW_CLI").unwrap_or_else(|_| "edp-raw-cli.exe".into())),
            "EDP_MODEL_DIR" => Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models").to_string_lossy().into_owned()),
            _ => None,
        }
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let mut state = AppState::new(store, Arc::new(cfg), edp_api::system_clock());
    if real {
        // auto-edit thật cần mô hình mặt nạ
        let model = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models").join(edp_api::autoedit::MODEL_FILE);
        state = state.with_skin(Arc::new(edp_mask::SkinModel::load(&model).expect("nạp mô hình mặt nạ")));
    }
    queue::recover(&state).await.unwrap();
    if workers {
        queue::spawn_workers(&state);
    }
    Env { app: router(state.clone()), state, dir }
}

async fn env(extra: &[(&str, String)], workers: bool) -> Env {
    env_with(extra, workers, false).await
}

struct Resp {
    status: StatusCode,
    cookie: Option<String>,
    headers: axum::http::HeaderMap,
    bytes: Vec<u8>,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or(Value::Null)
    }
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }
}

async fn send(app: &Router, req: Request<Body>) -> Resp {
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let cookie = headers.get(header::SET_COOKIE).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes().to_vec();
    Resp { status, cookie, headers, bytes }
}

async fn json_call(app: &Router, method: Method, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Resp {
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

async fn get(app: &Router, uri: &str, cookie: &str) -> Resp {
    json_call(app, Method::GET, uri, Some(cookie), None).await
}

async fn post(app: &Router, uri: &str, cookie: &str, body: Value) -> Resp {
    json_call(app, Method::POST, uri, Some(cookie), Some(body)).await
}

async fn put(app: &Router, uri: &str, cookie: &str, body: Value) -> Resp {
    json_call(app, Method::PUT, uri, Some(cookie), Some(body)).await
}

async fn delete(app: &Router, uri: &str, cookie: &str) -> Resp {
    json_call(app, Method::DELETE, uri, Some(cookie), None).await
}

fn token_of(r: &Resp) -> String {
    r.cookie.as_ref().expect("có Set-Cookie").split(';').next().unwrap().strip_prefix("edp_session=").unwrap().to_string()
}

/// Tạo người dùng, đăng nhập, đổi mật khẩu tạm; trả (token, user_id).
async fn user_session(e: &Env, email: &str) -> (String, String) {
    admin::create_or_update_admin(&e.state.store, "admin@example.com", PW, e.state.now()).await.unwrap();
    let a = json_call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": "admin@example.com", "password": PW}))).await;
    let atok = token_of(&a);
    let c = post(&e.app, "/v1/admin/users", &atok, json!({"email": email, "temp_password": PW})).await;
    assert_eq!(c.status, StatusCode::CREATED);
    let l = json_call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": email, "password": PW}))).await;
    let tok = token_of(&l);
    let p = post(&e.app, "/v1/auth/password", &tok, json!({"current": PW, "new": format!("{PW}-moi")})).await;
    assert_eq!(p.status, StatusCode::NO_CONTENT);
    let id = get(&e.app, "/v1/auth/me", &tok).await.json()["id"].as_str().unwrap().to_string();
    (tok, id)
}

fn recipe_text() -> String {
    serde_json::to_string(&edp_core::Recipe::from_json("{}").unwrap()).unwrap()
}

/// Nạp thẳng một ảnh vào cơ sở dữ liệu (không ingest thật): `content` là nội dung "RAW" (tệp giả chép nó thành đầu ra); `ready` và `with_recipe` chọn trạng thái.
async fn seed(e: &Env, user_id: &str, filename: &str, content: &str, ready: bool, with_recipe: bool) -> String {
    seed_at(e, user_id, filename, content, ready, with_recipe, "2026-01-01T00:00:00Z").await
}

/// Như `seed` với thời điểm tạo cho trước (thứ tự job trong hàng đợi theo `created_at`).
async fn seed_at(e: &Env, user_id: &str, filename: &str, content: &str, ready: bool, with_recipe: bool, now: &str) -> String {
    let image_id = uuid::Uuid::new_v4().to_string();
    let job_id = uuid::Uuid::new_v4().to_string();
    let stored = "x.raw";
    let path = edp_api::storage::original_path(&e.state.config, user_id, &image_id, stored);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, content).unwrap();
    let new = NewImage { image_id: &image_id, job_id: &job_id, user_id, filename, stored_name: stored, sha256: "0", size_bytes: content.len() as i64, now };
    e.state.store.insert_image_with_job(&new, None).await.unwrap();
    if ready {
        // không `claim_job` (sẽ lấy job queued cũ nhất của ảnh khác): đánh dấu thẳng job ingest của ảnh này là xong
        e.state.store.finish_ingest_ok(&job_id, &image_id, &IngestDone { make: "X", model: "Y", width: 10, height: 8, libraw_version: "0", result_json: "{}" }, now).await.unwrap();
        if with_recipe {
            e.state.store.put_revision(user_id, &image_id, 0, &recipe_text(), 1, None, None, "auto", Some(1.25), now).await.unwrap();
        }
    }
    image_id
}

async fn wait_export(e: &Env, tok: &str, id: &str, secs: u64) -> Value {
    let start = Instant::now();
    loop {
        let v = get(&e.app, &format!("/v1/exports/{id}"), tok).await.json();
        if !matches!(v["status"].as_str(), Some("running" | "packing") | None) {
            return v;
        }
        assert!(start.elapsed() < Duration::from_secs(secs), "quá {secs} giây chờ gói xuất, trạng thái {}", v["status"]);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn start(e: &Env, tok: &str, ids: &[&str], extra: Value) -> Resp {
    let mut body = json!({"image_ids": ids, "format": "jpeg"});
    for (k, v) in extra.as_object().cloned().unwrap_or_default() {
        body[k] = v;
    }
    post(&e.app, "/v1/exports", tok, body).await
}

fn zip_names(bytes: &[u8]) -> Vec<String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).expect("ZIP hợp lệ");
    (0..z.len()).map(|i| z.by_index(i).unwrap().name().unwrap().to_string()).collect()
}

fn zip_read(bytes: &[u8], name: &str) -> Vec<u8> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut f = z.by_name(name).unwrap_or_else(|_| panic!("ZIP thiếu {name}"));
    let mut v = Vec::new();
    f.read_to_end(&mut v).unwrap();
    v
}

// ----- tiêu chí 3, 4, 6, 8, 12: kiểm yêu cầu và cổng -----

#[tokio::test]
async fn requests_are_validated_and_gated() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let (_tok2, uid2) = user_session(&e, "binh@example.com").await;
    let ok = seed(&e, &uid, "a.nef", "A", true, true).await;
    let queued = seed(&e, &uid, "q.nef", "Q", false, false).await;
    let norecipe = seed(&e, &uid, "n.nef", "N", true, false).await;
    let theirs = seed(&e, &uid2, "t.nef", "T", true, true).await;
    // chưa đăng nhập
    let r = json_call(&e.app, Method::POST, "/v1/exports", None, Some(json!({"image_ids": [ok], "format": "jpeg"}))).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    // sai tham số
    let bad = |extra: Value, ids: Vec<String>| {
        let mut b = json!({"image_ids": ids, "format": "jpeg"});
        for (k, v) in extra.as_object().cloned().unwrap_or_default() {
            b[k] = v;
        }
        b
    };
    let many: Vec<String> = (0..101).map(|i| format!("id{i}")).collect();
    for (name, body, status, code) in [
        ("rỗng", bad(json!({}), vec![]), 422, "EXPORT_INVALID"),
        ("quá 100 ảnh", bad(json!({}), many), 422, "EXPORT_INVALID"),
        ("ảnh trùng", bad(json!({}), vec![ok.clone(), ok.clone()]), 422, "EXPORT_INVALID"),
        ("định dạng lạ", bad(json!({"format": "bmp"}), vec![ok.clone()]), 422, "EXPORT_INVALID"),
        ("Linear DNG", bad(json!({"format": "linear_dng"}), vec![ok.clone()]), 422, "EXPORT_FORMAT_UNSUPPORTED"),
        ("DNG XMP", bad(json!({"format": "dng_xmp_cube"}), vec![ok.clone()]), 422, "EXPORT_FORMAT_UNSUPPORTED"),
        ("chế độ xấp xỉ", bad(json!({"mode": "approximate"}), vec![ok.clone()]), 422, "EXPORT_FORMAT_UNSUPPORTED"),
        ("JPEG ProPhoto", bad(json!({"color_space": "prophoto"}), vec![ok.clone()]), 422, "EXPORT_INVALID_COLORSPACE"),
        ("PNG-8 Rec.2020", bad(json!({"format": "png8", "color_space": "rec2020"}), vec![ok.clone()]), 422, "EXPORT_INVALID_COLORSPACE"),
        ("WebP ProPhoto", bad(json!({"format": "webp", "color_space": "prophoto"}), vec![ok.clone()]), 422, "EXPORT_INVALID_COLORSPACE"),
        ("không gian màu lạ", bad(json!({"color_space": "lab"}), vec![ok.clone()]), 422, "EXPORT_INVALID"),
        ("cạnh dài nhỏ", bad(json!({"max_long_edge": 10}), vec![ok.clone()]), 422, "EXPORT_INVALID"),
        ("chất lượng cho TIFF", bad(json!({"format": "tiff16", "quality": 80}), vec![ok.clone()]), 422, "EXPORT_INVALID"),
        ("chất lượng 0", bad(json!({"quality": 0}), vec![ok.clone()]), 422, "EXPORT_INVALID"),
        ("cube_size không có cube", bad(json!({"cube_size": 17}), vec![ok.clone()]), 422, "EXPORT_INVALID"),
        ("cube_size 1", bad(json!({"cube": true, "cube_size": 1}), vec![ok.clone()]), 422, "EXPORT_INVALID"),
    ] {
        let r = post(&e.app, "/v1/exports", &tok, body).await;
        assert_eq!((r.status.as_u16(), r.json()["code"].as_str().unwrap_or("")), (status, code), "{name}: {}", r.text());
    }
    // ảnh của người khác và ảnh không có: 404 (không lộ)
    assert_eq!(start(&e, &tok, &[&theirs], json!({})).await.status, StatusCode::NOT_FOUND);
    assert_eq!(start(&e, &tok, &[&ok, "khong-co"], json!({})).await.status, StatusCode::NOT_FOUND);
    // ảnh chưa ready, chưa có Recipe: 409 kèm danh sách, không tạo gì
    let r = start(&e, &tok, &[&ok, &queued, &norecipe], json!({})).await;
    assert_eq!((r.status, r.json()["code"].as_str().unwrap()), (StatusCode::CONFLICT, "IMAGE_NOT_READY"), "{}", r.text());
    let items = r.json()["items"].as_array().unwrap().clone();
    assert!(items.contains(&json!({"image_id": queued, "code": "IMAGE_NOT_READY"})) && items.contains(&json!({"image_id": norecipe, "code": "NO_RECIPE"})), "{items:?}");
    let r = start(&e, &tok, &[&ok, &norecipe], json!({})).await;
    assert_eq!((r.status, r.json()["code"].as_str().unwrap()), (StatusCode::CONFLICT, "NO_RECIPE"));
    assert_eq!(get(&e.app, "/v1/exports", &tok).await.json()["items"].as_array().unwrap().len(), 0, "yêu cầu bị từ chối không tạo gói nào");
    assert_eq!(e.state.store.count_jobs_with_status("queued").await.unwrap(), 1, "chỉ còn job ingest của ảnh `queued`");
    // thiếu GPU: 503 cho xuất, /readyz 503; nhóm khác không bị ảnh hưởng
    e.state.set_gpu(GpuState::unavailable("không có GPU"));
    let r = start(&e, &tok, &[&ok], json!({})).await;
    assert_eq!((r.status, r.json()["code"].as_str().unwrap()), (StatusCode::SERVICE_UNAVAILABLE, "GPU_UNAVAILABLE"));
    let rz = get(&e.app, "/readyz", &tok).await;
    assert_eq!(rz.status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(rz.json()["failed"].as_array().unwrap().contains(&json!("gpu")), "{}", rz.text());
    assert_eq!(get(&e.app, "/v1/images", &tok).await.status, StatusCode::OK, "ảnh vẫn dùng được khi thiếu GPU");
    e.state.set_gpu(GpuState { ok: true, adapter: Some("fake".into()), detail: None });
    let rz = get(&e.app, "/readyz", &tok).await;
    assert_eq!(rz.status, StatusCode::OK, "{}", rz.text());
    assert_eq!(rz.json()["gpu"]["adapter"], "fake");
    // hợp lệ
    let r = start(&e, &tok, &[&ok], json!({"format": "tiff16", "color_space": "prophoto", "cube": true})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{}", r.text());
}

// ----- tiêu chí 3, 5, 8: một ảnh, lô, ZIP, tên, tải về, cô lập -----

#[tokio::test]
async fn single_batch_zip_names_download_and_isolation() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let (tok2, _) = user_session(&e, "binh@example.com").await;
    let a = seed(&e, &uid, "Ảnh đẹp.NEF", "CONTENT-A", true, true).await;
    let b = seed(&e, &uid, "ảnh đẹp.cr2", "CONTENT-B", true, true).await; // cùng tên gốc (không phân biệt hoa thường)
    let c = seed(&e, &uid, "x:y*z.arw", "CONTENT-C", true, true).await;
    queue::spawn_workers(&e.state);
    // một ảnh, một tệp: không ZIP, tên <tên gốc>_edp.<đuôi>
    let r = start(&e, &tok, &[&a], json!({"format": "webp", "color_space": "display_p3", "quality": 77})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{}", r.text());
    let id1 = r.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &id1, 60).await;
    assert_eq!(v["status"], "done", "{v}");
    assert_eq!(v["file_name"], "Ảnh đẹp_edp.webp");
    assert_eq!(v["progress"], json!({"done": 1, "failed": 0, "total": 1}));
    assert_eq!(v["items"][0]["recipe_revision"], 1);
    assert_eq!(v["config"], json!({"format": "webp", "color_space": "display_p3", "max_long_edge": null, "quality": 77, "cube": false, "cube_size": null}));
    assert_eq!(v["download_url"], format!("/v1/exports/{id1}/download"));
    let d = get(&e.app, v["download_url"].as_str().unwrap(), &tok).await;
    assert_eq!(d.status, StatusCode::OK);
    assert_eq!(d.bytes, b"CONTENT-A");
    assert_eq!(d.headers[header::CONTENT_TYPE], "image/webp");
    let disp = d.headers[header::CONTENT_DISPOSITION].to_str().unwrap().to_string();
    assert!(disp.starts_with("attachment;") && disp.contains("filename*=UTF-8''%E1%BA%A2nh%20%C4%91%E1%BA%B9p_edp.webp"), "{disp}");
    assert!(!edp_api::storage::export_zip_path(&e.state.config, &uid, &id1).exists(), "một tệp thì không tạo ZIP");
    // cô lập: người khác thấy 404 ở mọi đường; chưa đăng nhập 401
    for uri in [format!("/v1/exports/{id1}"), format!("/v1/exports/{id1}/download")] {
        assert_eq!(get(&e.app, &uri, &tok2).await.status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(json_call(&e.app, Method::GET, &uri, None, None).await.status, StatusCode::UNAUTHORIZED);
    }
    assert_eq!(get(&e.app, "/v1/exports", &tok2).await.json()["items"].as_array().unwrap().len(), 0);
    let jid = v["items"][0].clone();
    assert!(jid["files"][0]["name"] == "Ảnh đẹp_edp.webp");
    // lô ba ảnh, JPEG: một ZIP, tên không trùng, kèm export_report.json
    let r = start(&e, &tok, &[&a, &b, &c], json!({})).await;
    let id2 = r.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &id2, 90).await;
    assert_eq!(v["status"], "done", "{v}");
    assert_eq!(v["progress"], json!({"done": 3, "failed": 0, "total": 3}));
    let name = v["file_name"].as_str().unwrap();
    assert!(name.starts_with("edp-export-") && name.ends_with(".zip"), "{name}");
    let d = get(&e.app, &format!("/v1/exports/{id2}/download"), &tok).await;
    assert_eq!((d.status, d.headers[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, "application/zip"));
    let mut names = zip_names(&d.bytes);
    names.sort();
    assert_eq!(names, vec!["export_report.json", "x_y_z_edp.jpg", "Ảnh đẹp_edp.jpg", "ảnh đẹp_2_edp.jpg"], "tên gốc trùng thêm _2, ký tự cấm thành _");
    assert_eq!(zip_read(&d.bytes, "Ảnh đẹp_edp.jpg"), b"CONTENT-A");
    assert_eq!(zip_read(&d.bytes, "ảnh đẹp_2_edp.jpg"), b"CONTENT-B");
    assert_eq!(zip_read(&d.bytes, "x_y_z_edp.jpg"), b"CONTENT-C");
    let rep: Value = serde_json::from_slice(&zip_read(&d.bytes, "export_report.json")).unwrap();
    assert_eq!(rep["items"].as_array().unwrap().len(), 3);
    assert!(rep["items"].as_array().unwrap().iter().all(|i| i["status"] == "done"));
    // có .cube: một ảnh nhưng ba tệp thì ZIP
    let r = start(&e, &tok, &[&c], json!({"format": "tiff16", "cube": true, "cube_size": 17})).await;
    let id3 = r.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &id3, 60).await;
    assert_eq!(v["status"], "done");
    let d = get(&e.app, &format!("/v1/exports/{id3}/download"), &tok).await;
    let mut names = zip_names(&d.bytes);
    names.sort();
    assert_eq!(names, vec!["export_report.json", "x_y_z_edp.base.tif", "x_y_z_edp.cube", "x_y_z_edp.tif"]);
    // danh sách: mới nhất trước, đủ ba gói
    let l = get(&e.app, "/v1/exports", &tok).await.json();
    let ids: Vec<&str> = l["items"].as_array().unwrap().iter().map(|i| i["id"].as_str().unwrap()).collect();
    assert_eq!(ids, vec![id3.as_str(), id2.as_str(), id1.as_str()]);
    // gói đang chạy: tải 409
    let slow = seed(&e, &uid, "slow.nef", "SLOWME", true, true).await;
    let r = start(&e, &tok, &[&slow], json!({})).await;
    let id4 = r.json()["export_id"].as_str().unwrap().to_string();
    assert_eq!(get(&e.app, &format!("/v1/exports/{id4}/download"), &tok).await.json()["code"], "EXPORT_NOT_READY");
    assert_eq!(delete(&e.app, &format!("/v1/images/{slow}"), &tok).await.status, StatusCode::NO_CONTENT);
}

// ----- tiêu chí 6: lỗi từng ảnh -----

#[tokio::test]
async fn partial_and_failed_exports_report_each_image_without_leaking_paths() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let good = seed(&e, &uid, "tot.nef", "GOOD", true, true).await;
    let bad = seed(&e, &uid, "hong.nef", "FAILME", true, true).await;
    queue::spawn_workers(&e.state);
    let r = start(&e, &tok, &[&good, &bad], json!({})).await;
    let id = r.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &id, 90).await;
    assert_eq!(v["status"], "partial", "{v}");
    assert_eq!(v["progress"], json!({"done": 1, "failed": 1, "total": 2}));
    let items = v["items"].as_array().unwrap();
    let ibad = items.iter().find(|i| i["image_id"] == bad).unwrap();
    assert_eq!((ibad["status"].clone(), ibad["error"]["code"].clone()), (json!("failed"), json!("EXPORT_RENDER")));
    assert!(!v.to_string().contains("secret"), "không lộ đường dẫn của tiến trình con: {v}");
    let d = get(&e.app, &format!("/v1/exports/{id}/download"), &tok).await;
    assert_eq!(d.status, StatusCode::OK);
    let mut names = zip_names(&d.bytes);
    names.sort();
    assert_eq!(names, vec!["export_report.json", "tot_edp.jpg"]);
    let rep: Value = serde_json::from_slice(&zip_read(&d.bytes, "export_report.json")).unwrap();
    let rbad = rep["items"].as_array().unwrap().iter().find(|i| i["status"] == "failed").unwrap().clone();
    assert_eq!(rbad["error"]["code"], "EXPORT_RENDER");
    assert!(!rep.to_string().contains("secret"));
    // job của mục lỗi: failed với mã
    let jb = get(&e.app, &format!("/v1/jobs/{}", ibad_job(&e, &id, &bad).await), &tok).await.json();
    assert_eq!((jb["status"].clone(), jb["error_code"].clone()), (json!("failed"), json!("EXPORT_RENDER")));
    // tiến trình chết với mã lỗi cấp phát, không có báo cáo: EXPORT_OOM
    let oom = seed(&e, &uid, "oom.nef", "OOMME", true, true).await;
    let x = start(&e, &tok, &[&oom], json!({})).await.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &x, 60).await;
    assert_eq!((v["status"].clone(), v["items"][0]["error"]["code"].clone()), (json!("failed"), json!("EXPORT_OOM")), "{v}");
    // mọi ảnh lỗi: failed, không có tệp tải
    let r = start(&e, &tok, &[&bad], json!({})).await;
    let id2 = r.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &id2, 60).await;
    assert_eq!(v["status"], "failed");
    assert!(v["download_url"].is_null());
    let d = get(&e.app, &format!("/v1/exports/{id2}/download"), &tok).await;
    assert_eq!((d.status, d.json()["code"].clone()), (StatusCode::CONFLICT, json!("EXPORT_FAILED")));
}

async fn ibad_job(e: &Env, export_id: &str, image_id: &str) -> String {
    e.state.store.export_items(export_id).await.unwrap().into_iter().find(|i| i.image_id == image_id).unwrap().job_id
}

// ----- tiêu chí 6: hết thời gian -----

#[tokio::test]
async fn a_slow_render_times_out_with_a_code() {
    let e = env(&[("EDP_EXPORT_TIMEOUT_SECONDS", "2".into())], false).await;
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let slow = seed(&e, &uid, "cham.nef", "SLOWME", true, true).await;
    queue::spawn_workers(&e.state);
    let t = Instant::now();
    let r = start(&e, &tok, &[&slow], json!({})).await;
    let id = r.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &id, 40).await;
    assert!(t.elapsed() < Duration::from_secs(30), "bị cắt sau 2 giây, không chờ 60 giây");
    assert_eq!((v["status"].clone(), v["items"][0]["error"]["code"].clone()), (json!("failed"), json!("EXPORT_TIMEOUT")), "{v}");
}

// ----- tiêu chí 7: hạn 7 ngày -----

#[tokio::test]
async fn expired_exports_cannot_be_downloaded_and_the_sweep_removes_the_files() {
    let e = env(&[("EDP_EXPORT_TTL_SECONDS", "3".into())], false).await;
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let a = seed(&e, &uid, "a.nef", "AAA", true, true).await;
    queue::spawn_workers(&e.state);
    let r = start(&e, &tok, &[&a], json!({"format": "png16", "color_space": "rec2020", "max_long_edge": 640})).await;
    let id = r.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &id, 60).await;
    assert_eq!(v["status"], "done");
    let dir = edp_api::storage::export_dir(&e.state.config, &uid, &id);
    assert!(dir.exists());
    assert_eq!(get(&e.app, &format!("/v1/exports/{id}/download"), &tok).await.status, StatusCode::OK);
    assert_eq!(edp_api::tasks::sweep_exports(&e.state).await.unwrap(), 0, "chưa hết hạn thì không dọn");
    tokio::time::sleep(Duration::from_secs(4)).await;
    // quá hạn nhưng chưa dọn: đã không tải được
    let d = get(&e.app, &format!("/v1/exports/{id}/download"), &tok).await;
    assert_eq!((d.status, d.json()["code"].clone()), (StatusCode::GONE, json!("EXPORT_EXPIRED")));
    assert_eq!(edp_api::tasks::sweep_exports(&e.state).await.unwrap(), 1);
    assert!(!dir.exists(), "tệp bị xóa");
    let v = get(&e.app, &format!("/v1/exports/{id}"), &tok).await.json();
    assert_eq!(v["status"], "expired");
    assert!(v["file_name"].is_null() && v["download_url"].is_null());
    assert_eq!(v["config"]["format"], "png16", "giữ cấu hình để xuất lại");
    assert_eq!(v["items"][0]["image_id"], a);
    let d = get(&e.app, &format!("/v1/exports/{id}/download"), &tok).await;
    assert_eq!((d.status, d.json()["code"].clone()), (StatusCode::GONE, json!("EXPORT_EXPIRED")));
    assert_eq!(edp_api::tasks::sweep_exports(&e.state).await.unwrap(), 0, "dọn một lần");
    // xuất lại bằng cùng cấu hình
    let r = start(&e, &tok, &[&a], json!({"format": "png16", "color_space": "rec2020", "max_long_edge": 640})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
}

// ----- tiêu chí 9: xóa ảnh -----

#[tokio::test]
async fn deleting_an_image_removes_exports_containing_it_even_while_running() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let a = seed(&e, &uid, "a.nef", "AAA", true, true).await;
    let b = seed(&e, &uid, "b.nef", "BBB", true, true).await;
    let slow = seed(&e, &uid, "slow.nef", "SLOWME", true, true).await;
    queue::spawn_workers(&e.state);
    // gói xong chứa a và b; gói khác chỉ chứa b
    let ab = start(&e, &tok, &[&a, &b], json!({})).await.json()["export_id"].as_str().unwrap().to_string();
    assert_eq!(wait_export(&e, &tok, &ab, 60).await["status"], "done");
    let only_b = start(&e, &tok, &[&b], json!({})).await.json()["export_id"].as_str().unwrap().to_string();
    assert_eq!(wait_export(&e, &tok, &only_b, 60).await["status"], "done");
    let (dir_ab, dir_b) = (edp_api::storage::export_dir(&e.state.config, &uid, &ab), edp_api::storage::export_dir(&e.state.config, &uid, &only_b));
    assert!(dir_ab.exists() && dir_b.exists());
    assert_eq!(delete(&e.app, &format!("/v1/images/{a}"), &tok).await.status, StatusCode::NO_CONTENT);
    assert!(!dir_ab.exists(), "gói chứa ảnh bị xóa mất cả gói");
    assert_eq!(get(&e.app, &format!("/v1/exports/{ab}"), &tok).await.status, StatusCode::NOT_FOUND);
    assert!(dir_b.exists(), "gói không chứa ảnh đó không đổi");
    assert_eq!(get(&e.app, &format!("/v1/exports/{only_b}"), &tok).await.json()["status"], "done");
    // gói đang chạy (job chậm) chứa ảnh bị xóa: job bị hủy ngay, không chờ 60 giây
    let running = start(&e, &tok, &[&slow, &b], json!({})).await.json()["export_id"].as_str().unwrap().to_string();
    let start_t = Instant::now();
    while e.state.store.count_jobs_with_status("running").await.unwrap() == 0 {
        assert!(start_t.elapsed() < Duration::from_secs(20), "job không bắt đầu chạy");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let t = Instant::now();
    assert_eq!(delete(&e.app, &format!("/v1/images/{slow}"), &tok).await.status, StatusCode::NO_CONTENT);
    assert!(t.elapsed() < Duration::from_secs(20), "hủy tiến trình con, không chờ hết 60 giây: {:?}", t.elapsed());
    assert_eq!(get(&e.app, &format!("/v1/exports/{running}"), &tok).await.status, StatusCode::NOT_FOUND);
    assert!(!edp_api::storage::export_dir(&e.state.config, &uid, &running).exists());
    assert_eq!(e.state.store.count_jobs_with_status("running").await.unwrap(), 0, "không còn job chạy dở");
    // thư mục tạm của job được dọn
    assert_eq!(std::fs::read_dir(edp_api::storage::tmp_dir(&e.state.config)).map(|d| d.count()).unwrap_or(0), 0);
}

// ----- tiêu chí 10: giới hạn đồng thời -----

#[tokio::test]
async fn export_jobs_respect_the_gpu_cap_and_do_not_block_other_jobs() {
    // mức SQL: job export cũ hơn bị bỏ qua khi đủ chỗ GPU, job khác vẫn được lấy
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let a = seed(&e, &uid, "a.nef", "AAA", true, true).await;
    let b = seed(&e, &uid, "b.nef", "BBB", true, true).await;
    let r = start(&e, &tok, &[&a, &b], json!({})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let later = seed_at(&e, &uid, "c.nef", "CCC", false, false, "2099-01-01T00:00:00Z").await; // job ingest tạo sau hai job export
    let c1 = e.state.store.claim_job_capped("2026-01-01T00:00:10Z", 1).await.unwrap().expect("export đầu tiên");
    assert_eq!(c1.kind, "export");
    let c2 = e.state.store.claim_job_capped("2026-01-01T00:00:11Z", 1).await.unwrap().expect("job khác");
    assert_eq!((c2.kind.as_str(), c2.image_id.as_str()), ("ingest", later.as_str()), "export thứ hai bị bỏ qua vì hết chỗ GPU, ingest đi trước");
    assert!(e.state.store.claim_job_capped("2026-01-01T00:00:12Z", 1).await.unwrap().is_none(), "chỉ còn export thứ hai, đang chờ chỗ GPU");
    let c3 = e.state.store.claim_job_capped("2026-01-01T00:00:13Z", 2).await.unwrap().expect("cap 2 thì lấy được");
    assert_eq!(c3.kind, "export");
    // payload đóng băng Recipe và mask_ev của revision
    let p: Value = serde_json::from_str(&c1.payload_json).unwrap();
    assert_eq!((p["revision"].clone(), p["mask_ev"].clone()), (json!(1), json!(1.25)));
    assert!(p["recipe_json"].as_str().unwrap().contains("\"version\""));
}

#[tokio::test]
async fn at_most_max_gpu_jobs_export_at_the_same_time() {
    let e = env(&[("EDP_MAX_GPU_JOBS", "1".into()), ("EDP_MAX_DECODE_JOBS", "3".into())], false).await;
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let mut ids = Vec::new();
    for i in 0..3 {
        ids.push(seed(&e, &uid, &format!("{i}.nef"), "X", true, true).await);
    }
    queue::spawn_workers(&e.state);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let id = start(&e, &tok, &refs, json!({})).await.json()["export_id"].as_str().unwrap().to_string();
    let (mut max_running, t) = (0i64, Instant::now());
    loop {
        max_running = max_running.max(e.state.store.count_jobs_with_status("running").await.unwrap());
        let v = get(&e.app, &format!("/v1/exports/{id}"), &tok).await.json();
        if v["status"] == "done" {
            break;
        }
        assert!(t.elapsed() < Duration::from_secs(120), "quá 120 giây");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(max_running, 1, "không quá EDP_MAX_GPU_JOBS job export chạy cùng lúc dù có 3 worker");
}

// ----- tiêu chí 11: khởi động lại -----

#[tokio::test]
async fn running_export_jobs_and_unpacked_exports_finish_after_a_restart() {
    let e = env(&[], false).await; // chưa chạy worker
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let a = seed(&e, &uid, "a.nef", "AAA", true, true).await;
    let b = seed(&e, &uid, "b.nef", "BBB", true, true).await;
    let id = start(&e, &tok, &[&a, &b], json!({})).await.json()["export_id"].as_str().unwrap().to_string();
    // ảnh bị lấy trước: "đang chạy thì máy chủ chết"; ảnh còn lại: đã xong nhưng chưa ai đóng gói (hai job cùng giây nên thứ tự lấy không cố định)
    let ca = e.state.store.claim_job("2026-01-01T00:00:10Z").await.unwrap().unwrap();
    assert_eq!(ca.kind, "export");
    let (done_img, done_stem) = if ca.image_id == a { (b.clone(), "b") } else { (a.clone(), "a") };
    let items = e.state.store.export_items(&id).await.unwrap();
    let jb = items.iter().find(|i| i.image_id == done_img).unwrap().job_id.clone();
    let name = format!("{done_stem}_edp.jpg");
    let files = json!([{"name": name, "size_bytes": 3}]).to_string();
    let dir = edp_api::storage::export_item_dir(&e.state.config, &uid, &id, &done_img);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(&name), "XXX").unwrap();
    e.state.store.finish_export_item(&jb, &id, &done_img, edp_api::store_exports::ItemOutcome::Ok { files_json: &files, report_json: "{}", result_json: "{}" }, "2026-01-01T00:00:11Z").await.unwrap();
    assert_eq!(get(&e.app, &format!("/v1/jobs/{}", ca.job_id), &tok).await.json()["status"], "running");
    assert_eq!(queue::recover(&e.state).await.unwrap(), 1);
    assert_eq!(get(&e.app, &format!("/v1/jobs/{}", ca.job_id), &tok).await.json()["status"], "queued");
    queue::spawn_workers(&e.state);
    let v = wait_export(&e, &tok, &id, 60).await;
    assert_eq!(v["status"], "done", "{v}");
    assert_eq!(get(&e.app, &format!("/v1/jobs/{}", ca.job_id), &tok).await.json()["attempt"], 2, "attempt tăng sau khi chạy lại");
    let d = get(&e.app, &format!("/v1/exports/{id}/download"), &tok).await;
    let mut names = zip_names(&d.bytes);
    names.sort();
    assert_eq!(names, vec!["a_edp.jpg", "b_edp.jpg", "export_report.json"]);
}

#[tokio::test]
async fn an_export_whose_items_are_all_done_is_packed_after_a_restart() {
    // gói đủ mục nhưng chưa đóng gói (máy chủ chết đúng lúc đó): recover đóng gói
    let e = env(&[], false).await; // chưa chạy worker
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let c = seed(&e, &uid, "c.nef", "CCC", true, true).await;
    let id2 = start(&e, &tok, &[&c], json!({})).await.json()["export_id"].as_str().unwrap().to_string();
    let job = e.state.store.export_items(&id2).await.unwrap()[0].job_id.clone();
    let cc = e.state.store.claim_job("2026-01-01T00:00:20Z").await.unwrap().unwrap();
    assert_eq!(cc.job_id, job);
    let dir = edp_api::storage::export_item_dir(&e.state.config, &uid, &id2, &c);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("c_edp.jpg"), "CCC").unwrap();
    let files = json!([{"name": "c_edp.jpg", "size_bytes": 3}]).to_string();
    e.state.store.finish_export_item(&job, &id2, &c, edp_api::store_exports::ItemOutcome::Ok { files_json: &files, report_json: "{}", result_json: "{}" }, "2026-01-01T00:00:21Z").await.unwrap();
    assert_eq!(e.state.store.get_export(&uid, &id2).await.unwrap().unwrap().status, "running");
    queue::recover(&e.state).await.unwrap();
    let v = wait_export(&e, &tok, &id2, 20).await;
    assert_eq!((v["status"].clone(), v["file_name"].clone()), (json!("done"), json!("c_edp.jpg")));
}

// ----- tiêu chí 12: cấu hình và khởi động -----

#[test]
fn serve_exits_2_without_edp_auto_and_config_defaults() {
    let dir = std::env::temp_dir().join(format!("edp-auto-cli-test-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let raw_cli = std::env::var("EDP_RAW_CLI").expect("đặt EDP_RAW_CLI");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_edp-api"))
        .arg("serve")
        .env("EDP_AUTO_CLI", dir.join("khong-co.exe"))
        .env("EDP_RAW_CLI", raw_cli)
        .env("EDP_MODEL_DIR", PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models"))
        .env("EDP_DATA_DIR", dir.join("data"))
        .env("EDP_BIND", "127.0.0.1:0")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stderr).contains("edp-auto"), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!dir.join("data").exists(), "thoát trước khi tạo thư mục dữ liệu");
    let c = Config::from_lookup(|_| None).unwrap();
    assert_eq!((c.max_gpu_jobs, c.export_ttl_seconds, c.export_timeout_seconds, c.export_mem_limit_bytes), (1, 7 * 24 * 3600, 900, 12 * 1024 * 1024 * 1024));
    assert!(c.auto_cli.ends_with("edp-auto.exe"));
    assert!(Config::from_lookup(|k| (k == "EDP_MAX_GPU_JOBS").then(|| "0".to_string())).is_err());
    assert_eq!(Config::from_lookup(|k| (k == "EDP_EXPORT_TTL_SECONDS").then(|| "60".to_string())).unwrap().export_ttl_seconds, 60);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn the_gpu_probe_reports_the_fake_adapter_and_a_missing_tool_as_unavailable() {
    let e = env(&[], false).await;
    let g = edp_api::gpu::refresh(&e.state).await;
    assert_eq!((g.ok, g.adapter.as_deref()), (true, Some("fake")));
    assert!(e.state.gpu_state().ok);
    let missing = env(&[("EDP_AUTO_CLI", e.dir.join("khong-co.exe").to_string_lossy().into_owned())], false).await;
    let g = edp_api::gpu::refresh(&missing.state).await;
    assert!(!g.ok && g.detail.is_some(), "{g:?}");
    assert!(!missing.state.gpu_state().ok);
}

// ----- nhóm thật -----

fn samples() -> Vec<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("EDP_RAW_SAMPLES").expect("đặt EDP_RAW_SAMPLES"));
    let manifest = std::fs::read_to_string(dir.join("manifest.csv")).expect("thiếu manifest.csv");
    let mut v: Vec<PathBuf> = manifest.lines().skip(1).filter_map(|l| l.split(',').next()).map(|f| dir.join(f.trim())).filter(|p| p.is_file()).collect();
    assert!(!v.is_empty(), "cần ít nhất 1 mẫu trong manifest.csv");
    v.sort_by_key(|p| std::fs::metadata(p).unwrap().len());
    v
}

async fn wait_ready(e: &Env, tok: &str, id: &str) {
    let start = Instant::now();
    loop {
        let v = get(&e.app, &format!("/v1/images/{id}"), tok).await.json();
        if v["status"] == "ready" {
            return;
        }
        assert!(v["status"] != "failed", "ingest lỗi: {}", v["error"]);
        assert!(start.elapsed() < Duration::from_secs(240), "quá 240 giây chờ ingest");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn upload_raw(e: &Env, tok: &str, path: &Path) -> String {
    let boundary = format!("----edp{}", rnd());
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"mau.nef\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
    body.extend_from_slice(&std::fs::read(path).unwrap());
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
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
    r.json()["items"][0]["image"]["id"].as_str().expect("tệp được nhận").to_string()
}

#[tokio::test]
async fn real_gpu_probe_finds_the_nvidia_adapter() {
    let e = env_with(&[], false, true).await;
    let g = edp_api::gpu::refresh(&e.state).await;
    assert!(g.ok, "{g:?}");
    assert!(g.adapter.as_deref().unwrap_or("").to_lowercase().contains("nvidia"), "{g:?}");
}

/// Tiêu chí 1 và 2: xuất qua API từ Recipe `auto` đã lưu cho đầu ra giống từng byte với `edp-auto` (đường theo chủ đề); xuất từ Recipe chỉnh tay đúng bản đã lưu.
#[tokio::test]
async fn real_export_equals_edp_auto_for_the_saved_auto_recipe_and_follows_manual_edits() {
    let raw = samples().remove(0);
    let e = env_with(&[], true, true).await;
    let (tok, uid) = user_session(&e, "an@example.com").await;
    let id = upload_raw(&e, &tok, &raw).await;
    wait_ready(&e, &tok, &id).await;
    let r = post(&e.app, &format!("/v1/images/{id}/auto-edit"), &tok, json!({"theme_id": "neutral-muse"})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{}", r.text());
    let job = r.json()["job_id"].as_str().unwrap().to_string();
    let start_t = Instant::now();
    loop {
        let j = get(&e.app, &format!("/v1/jobs/{job}"), &tok).await.json();
        if j["status"] == "done" {
            break;
        }
        assert!(j["status"] != "failed", "auto-edit lỗi: {}", j["error_code"]);
        assert!(start_t.elapsed() < Duration::from_secs(240));
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // đường theo chủ đề của edp-auto trên cùng RAW
    let cli = std::env::var("EDP_AUTO_CLI").unwrap();
    let out = e.dir.join("ref");
    let st = std::process::Command::new(&cli)
        .arg(&raw)
        .args(["--theme", "neutral-muse", "--format", "jpeg,tiff16", "--cube", "--no-preview", "--models"])
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models"))
        .arg("--out")
        .arg(&out)
        .status()
        .unwrap();
    assert!(st.success());
    let stem = raw.file_stem().unwrap().to_string_lossy().into_owned();
    let refp = |ext: &str| std::fs::read(out.join(format!("{stem}.neutral-muse.{ext}"))).unwrap();
    // xuất JPEG
    let r = start(&e, &tok, &[&id], json!({})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{}", r.text());
    let x1 = r.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &x1, 300).await;
    assert_eq!(v["status"], "done", "{v}");
    let jpg = get(&e.app, &format!("/v1/exports/{x1}/download"), &tok).await.bytes;
    assert_eq!(jpg, refp("jpg"), "JPEG xuất từ Recipe đã lưu giống từng byte với edp-auto");
    // xuất TIFF 16-bit kèm .cube
    let r = start(&e, &tok, &[&id], json!({"format": "tiff16", "cube": true})).await;
    let x2 = r.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &x2, 300).await;
    assert_eq!(v["status"], "done", "{v}");
    let z = get(&e.app, &format!("/v1/exports/{x2}/download"), &tok).await.bytes;
    let mut names = zip_names(&z);
    names.sort();
    let s = edp_api::storage::export_stem("mau.nef");
    assert_eq!(names, vec!["export_report.json".to_string(), format!("{s}_edp.base.tif"), format!("{s}_edp.cube"), format!("{s}_edp.tif")]);
    assert_eq!(zip_read(&z, &format!("{s}_edp.tif")), refp("tif"), "TIFF 16-bit giống từng byte");
    assert_eq!(zip_read(&z, &format!("{s}_edp.cube")), refp("cube"), ".cube giống từng byte");
    assert_eq!(zip_read(&z, &format!("{s}_edp.base.tif")), refp("base.tif"), "ảnh nền giống từng byte");
    // chỉnh tay: tăng tương phản rồi xuất lại; kết quả đổi, kích thước giữ nguyên; thu nhỏ theo cạnh dài
    let cur = get(&e.app, &format!("/v1/images/{id}/recipe"), &tok).await.json();
    let mut recipe = cur["recipe"].clone();
    recipe["tone"]["contrast"] = json!(35);
    let p = put(&e.app, &format!("/v1/images/{id}/recipe"), &tok, json!({"base_revision": cur["revision"], "recipe": recipe})).await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text());
    let r = start(&e, &tok, &[&id], json!({"max_long_edge": 1200, "quality": 80})).await;
    let x3 = r.json()["export_id"].as_str().unwrap().to_string();
    let v = wait_export(&e, &tok, &x3, 300).await;
    assert_eq!(v["status"], "done", "{v}");
    assert_eq!(v["items"][0]["recipe_revision"], p.json()["revision"]);
    assert_eq!(v["items"][0]["report"]["masks_computed"], true);
    let small = get(&e.app, &format!("/v1/exports/{x3}/download"), &tok).await.bytes;
    assert!(small.starts_with(&[0xFF, 0xD8]) && small.len() < jpg.len());
    assert_eq!(v["items"][0]["report"]["width"].as_u64().unwrap().max(v["items"][0]["report"]["height"].as_u64().unwrap()), 1200);
    let _ = uid;
}
