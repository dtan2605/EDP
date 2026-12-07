//! Test của hai endpoint xem trước (spec GĐ1d6b mục 4.2): `GET /v1/images/{id}/preview` và `GET /v1/images/{id}/theme-preview/{theme_id}`.
//! Ảnh nạp thẳng vào cơ sở dữ liệu kèm một `proxy.f16` tổng hợp (không RAW, không GPU). Mô hình mặt nạ thật ở `models/` (cho theme-preview và Recipe có lớp).
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::store_images::{IngestDone, NewImage};
use edp_api::{admin, router, AppState, Config, Store};
use edp_core::ImageBuf;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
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

fn model_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models").join(edp_api::autoedit::MODEL_FILE)
}

async fn env(extra: &[(&str, &str)], with_skin: bool) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-preview-test-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let extra: Vec<(String, String)> = extra.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let cfg = Config::from_lookup(|k| {
        if let Some((_, v)) = extra.iter().find(|(n, _)| n == k) {
            return Some(v.clone());
        }
        match k {
            "EDP_DATA_DIR" => Some(dir.to_string_lossy().into_owned()),
            "EDP_MODEL_DIR" => Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models").to_string_lossy().into_owned()),
            _ => None,
        }
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let mut state = AppState::new(store, Arc::new(cfg), edp_api::system_clock());
    if with_skin {
        state = state.with_skin(Arc::new(edp_mask::SkinModel::load(&model_path()).expect("nạp mô hình mặt nạ")));
    }
    Env { app: router(state.clone()), state, dir }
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
}

async fn send(app: &Router, req: Request<Body>) -> Resp {
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let cookie = headers.get(header::SET_COOKIE).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes().to_vec();
    Resp { status, cookie, headers, bytes }
}

async fn call(app: &Router, method: Method, uri: &str, cookie: Option<&str>, body: Option<Value>, inm: Option<&str>) -> Resp {
    let mut r = Request::builder().method(method).uri(uri).header("x-edp-request", "1");
    if let Some(c) = cookie {
        r = r.header(header::COOKIE, format!("edp_session={c}"));
    }
    if let Some(t) = inm {
        r = r.header(header::IF_NONE_MATCH, t);
    }
    let req = match body {
        Some(b) => r.header(header::CONTENT_TYPE, "application/json").body(Body::from(b.to_string())).unwrap(),
        None => r.body(Body::empty()).unwrap(),
    };
    send(app, req).await
}

async fn get(app: &Router, uri: &str, cookie: &str) -> Resp {
    call(app, Method::GET, uri, Some(cookie), None, None).await
}

fn token_of(r: &Resp) -> String {
    r.cookie.as_ref().expect("có Set-Cookie").split(';').next().unwrap().strip_prefix("edp_session=").unwrap().to_string()
}

async fn user_session(e: &Env, email: &str) -> (String, String) {
    admin::create_or_update_admin(&e.state.store, "admin@example.com", PW, e.state.now()).await.unwrap();
    let a = call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": "admin@example.com", "password": PW})), None).await;
    let atok = token_of(&a);
    let c = call(&e.app, Method::POST, "/v1/admin/users", Some(&atok), Some(json!({"email": email, "temp_password": PW})), None).await;
    assert_eq!(c.status, StatusCode::CREATED);
    let l = call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": email, "password": PW})), None).await;
    let tok = token_of(&l);
    let p = call(&e.app, Method::POST, "/v1/auth/password", Some(&tok), Some(json!({"current": PW, "new": format!("{PW}-moi")})), None).await;
    assert_eq!(p.status, StatusCode::NO_CONTENT);
    let id = get(&e.app, "/v1/auth/me", &tok).await.json()["id"].as_str().unwrap().to_string();
    (tok, id)
}

/// Ảnh tổng hợp 320 × 200 (dải màu có nhiễu nhẹ, đủ để phân tích và render).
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

const RECIPE_A: &str = r#"{"version":1,"base":{"exposure":0.5},"tone":{"contrast":20}}"#;

/// Nạp một ảnh `ready` (1600 × 1000 trong cơ sở dữ liệu) kèm `proxy.f16` tổng hợp; `recipe` là Recipe revision 1 (nếu có).
async fn seed(e: &Env, user_id: &str, ready: bool, recipe: Option<&str>) -> String {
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
        if let Some(r) = recipe {
            let norm = edp_core::Recipe::from_json(r).unwrap();
            let text = serde_json::to_string(&norm).unwrap();
            e.state.store.put_revision(user_id, &image_id, 0, &text, 1, None, None, "manual", None, now).await.unwrap();
        }
    }
    image_id
}

/// Kích thước (rộng, cao) từ đoạn SOF của JPEG; `None` nếu không phải JPEG hợp lệ.
fn jpeg_size(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 4 || b[0] != 0xFF || b[1] != 0xD8 {
        return None;
    }
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xFF {
            return None;
        }
        let m = b[i + 1];
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        if (0xC0..=0xCF).contains(&m) && m != 0xC4 && m != 0xC8 && m != 0xCC {
            let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as u32;
            let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as u32;
            return Some((w, h));
        }
        i += 2 + len;
    }
    None
}

fn cache_files(e: &Env, user: &str, image: &str) -> Vec<String> {
    let dir = edp_api::storage::cache_dir(&e.state.config, user, image);
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|d| d.filter_map(|x| x.ok()).map(|x| x.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

#[tokio::test]
async fn the_saved_recipe_preview_is_a_jpeg_of_the_requested_size_and_is_cached() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, Some(RECIPE_A)).await;
    let r = get(&e.app, &format!("/v1/images/{id}/preview?size=200"), &tok).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.headers[header::CONTENT_TYPE], "image/jpeg");
    assert_eq!(jpeg_size(&r.bytes), Some((200, 125)), "cạnh dài 200, đúng tỷ lệ 320:200");
    let etag = r.headers[header::ETAG].to_str().unwrap().to_string();
    assert_eq!(etag, "\"preview-r1-200\"");
    assert_eq!(cache_files(&e, &uid, &id), vec!["preview-r1-200.jpg".to_string()]);
    // lần hai: cùng nội dung từ đệm; If-None-Match khớp thì 304 không thân
    let r2 = get(&e.app, &format!("/v1/images/{id}/preview?size=200"), &tok).await;
    assert_eq!(r2.bytes, r.bytes);
    let r3 = call(&e.app, Method::GET, &format!("/v1/images/{id}/preview?size=200"), Some(&tok), None, Some(&etag)).await;
    assert_eq!(r3.status, StatusCode::NOT_MODIFIED);
    assert!(r3.bytes.is_empty());
    // mặc định 1280 nhưng proxy chỉ 320: không phóng to
    let big = get(&e.app, &format!("/v1/images/{id}/preview"), &tok).await;
    assert_eq!(jpeg_size(&big.bytes), Some((320, 200)));
}

#[tokio::test]
async fn a_new_revision_changes_the_key_and_the_picture() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, Some(RECIPE_A)).await;
    let first = get(&e.app, &format!("/v1/images/{id}/preview?size=160"), &tok).await;
    let newer = edp_core::Recipe::from_json(r#"{"version":1,"base":{"exposure":1.5},"tone":{"contrast":-30}}"#).unwrap();
    let put = call(&e.app, Method::PUT, &format!("/v1/images/{id}/recipe"), Some(&tok), Some(json!({"recipe": serde_json::to_value(&newer).unwrap(), "base_revision": 1})), None).await;
    assert_eq!(put.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&put.bytes));
    let second = get(&e.app, &format!("/v1/images/{id}/preview?size=160"), &tok).await;
    assert_eq!(second.headers[header::ETAG], "\"preview-r2-160\"");
    assert_ne!(first.bytes, second.bytes, "Recipe khác thì ảnh khác");
    assert_eq!(cache_files(&e, &uid, &id), vec!["preview-r1-160.jpg".to_string(), "preview-r2-160.jpg".to_string()]);
}

#[tokio::test]
async fn before_image_needs_no_recipe_and_the_saved_preview_does() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, None).await;
    let no = get(&e.app, &format!("/v1/images/{id}/preview"), &tok).await;
    assert_eq!(no.status, StatusCode::CONFLICT);
    assert_eq!(no.json()["code"], "NO_RECIPE");
    let base = get(&e.app, &format!("/v1/images/{id}/preview?base=1&size=128"), &tok).await;
    assert_eq!(base.status, StatusCode::OK);
    assert_eq!(jpeg_size(&base.bytes), Some((128, 80)));
    assert_eq!(base.headers[header::ETAG], "\"base-128\"");
}

#[tokio::test]
async fn bad_sizes_unknown_and_foreign_images_and_unfinished_images_are_rejected() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let (other, _) = user_session(&e, "b@example.com").await;
    let id = seed(&e, &uid, true, Some(RECIPE_A)).await;
    for q in ["size=63", "size=1801", "size=abc", "size=-5", "size="] {
        let r = get(&e.app, &format!("/v1/images/{id}/preview?{q}"), &tok).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{q}");
        assert_eq!(r.json()["code"], "PREVIEW_SIZE_INVALID");
        let t = get(&e.app, &format!("/v1/images/{id}/theme-preview/neutral-muse?{q}"), &tok).await;
        assert_eq!(t.status, StatusCode::UNPROCESSABLE_ENTITY, "{q}");
    }
    assert_eq!(get(&e.app, &format!("/v1/images/{id}/preview?size=64"), &tok).await.status, StatusCode::OK);
    // người khác và ảnh không tồn tại: 404; chưa đăng nhập: 401
    assert_eq!(get(&e.app, &format!("/v1/images/{id}/preview"), &other).await.status, StatusCode::NOT_FOUND);
    assert_eq!(get(&e.app, &format!("/v1/images/{id}/theme-preview/neutral-muse"), &other).await.status, StatusCode::NOT_FOUND);
    assert_eq!(get(&e.app, "/v1/images/khong-co/preview", &tok).await.status, StatusCode::NOT_FOUND);
    assert_eq!(call(&e.app, Method::GET, &format!("/v1/images/{id}/preview"), None, None, None).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&e.app, Method::GET, &format!("/v1/images/{id}/theme-preview/neutral-muse"), None, None, None).await.status, StatusCode::UNAUTHORIZED);
    // ảnh chưa xong
    let pending = seed(&e, &uid, false, None).await;
    for u in [format!("/v1/images/{pending}/preview?base=1"), format!("/v1/images/{pending}/theme-preview/neutral-muse")] {
        let r = get(&e.app, &u, &tok).await;
        assert_eq!(r.status, StatusCode::CONFLICT, "{u}");
        assert_eq!(r.json()["code"], "IMAGE_NOT_READY");
    }
}

#[tokio::test]
async fn theme_preview_renders_every_theme_and_saves_nothing() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, None).await;
    let thumb = edp_api::storage::thumb_path(&e.state.config, &uid, &id);
    let ids: Vec<String> = e.state.themes.iter().map(|t| t.id.clone()).collect();
    assert_eq!(ids.len(), 5);
    let mut pics = Vec::new();
    for t in &ids {
        let r = get(&e.app, &format!("/v1/images/{id}/theme-preview/{t}?size=160"), &tok).await;
        assert_eq!(r.status, StatusCode::OK, "{t}: {:?}", String::from_utf8_lossy(&r.bytes));
        assert_eq!(jpeg_size(&r.bytes), Some((160, 100)));
        let v = e.state.themes.iter().find(|x| &x.id == t).unwrap().version;
        assert_eq!(r.headers[header::ETAG].to_str().unwrap(), format!("\"theme-{t}-v{v}-160\""));
        pics.push(r.bytes);
    }
    assert!(pics.windows(2).any(|w| w[0] != w[1]), "các chủ đề phải cho ảnh khác nhau");
    // không lưu gì: không revision, không thumbnail, không đổi ảnh
    assert!(e.state.store.list_revisions(&id).await.unwrap().is_empty());
    assert!(!thumb.exists());
    assert_eq!(get(&e.app, &format!("/v1/images/{id}"), &tok).await.json()["revision"], 0);
    assert_eq!(cache_files(&e, &uid, &id).len(), 5);
    // chủ đề không tồn tại
    let nf = get(&e.app, &format!("/v1/images/{id}/theme-preview/khong-co"), &tok).await;
    assert_eq!(nf.status, StatusCode::NOT_FOUND);
    assert_eq!(nf.json()["code"], "THEME_NOT_FOUND");
}

#[tokio::test]
async fn theme_preview_needs_the_mask_model() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, None).await;
    let r = get(&e.app, &format!("/v1/images/{id}/theme-preview/neutral-muse"), &tok).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(r.json()["code"], "MODEL_UNAVAILABLE");
    // Recipe không có lớp thì xem trước đã lưu không cần mô hình
    let id2 = seed(&e, &uid, true, Some(RECIPE_A)).await;
    assert_eq!(get(&e.app, &format!("/v1/images/{id2}/preview?size=100"), &tok).await.status, StatusCode::OK);
}

#[tokio::test]
async fn deleting_the_image_removes_the_cache_and_isolated_users_do_not_share_it() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, Some(RECIPE_A)).await;
    assert_eq!(get(&e.app, &format!("/v1/images/{id}/preview?size=100"), &tok).await.status, StatusCode::OK);
    let dir = edp_api::storage::cache_dir(&e.state.config, &uid, &id);
    assert!(dir.exists());
    let del = call(&e.app, Method::DELETE, &format!("/v1/images/{id}"), Some(&tok), None, None).await;
    assert_eq!(del.status, StatusCode::NO_CONTENT);
    assert!(!dir.exists());
    assert!(!edp_api::storage::image_dir(&e.state.config, &uid, &id).exists());
}

#[tokio::test]
async fn at_most_max_preview_jobs_render_at_the_same_time() {
    let e = env(&[("EDP_MAX_PREVIEW_JOBS", "1")], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, Some(RECIPE_A)).await;
    // giữ chỗ duy nhất: yêu cầu phải chờ, không trả lời
    let held = e.state.preview_sem.clone().acquire_owned().await.unwrap();
    let app = e.app.clone();
    let (t2, u2) = (tok.clone(), format!("/v1/images/{id}/preview?size=100"));
    let pending = tokio::spawn(async move { get(&app, &u2, &t2).await });
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert!(!pending.is_finished(), "chưa có chỗ thì phải chờ");
    // hủy yêu cầu đang chờ (trình duyệt ngắt) không tốn chỗ: trả chỗ rồi yêu cầu mới chạy được ngay
    pending.abort();
    drop(held);
    let t = Instant::now();
    let r = get(&e.app, &format!("/v1/images/{id}/preview?size=100"), &tok).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(t.elapsed() < Duration::from_secs(30));
    assert_eq!(e.state.preview_sem.available_permits(), 1);
}

#[test]
fn config_default_and_validation_of_max_preview_jobs() {
    let none = Config::from_lookup(|_| None).unwrap();
    assert_eq!(none.max_preview_jobs, 2);
    let four = Config::from_lookup(|k| (k == "EDP_MAX_PREVIEW_JOBS").then(|| "4".to_string())).unwrap();
    assert_eq!(four.max_preview_jobs, 4);
    assert!(Config::from_lookup(|k| (k == "EDP_MAX_PREVIEW_JOBS").then(|| "0".to_string())).is_err());
    assert!(Config::from_lookup(|k| (k == "EDP_MAX_PREVIEW_JOBS").then(|| "x".to_string())).is_err());
}

// ---------- GĐ1d6c1: GET /v1/images/{id}/masks ----------

const RECIPE_LAYERED: &str = r#"{"version":1,"base":{"exposure":0.5},"layers":[{"id":"auto-skin","name":"Da","enabled":true,"opacity":100,"mask":{"type":"skin","feather":0,"expand":0,"invert":false},"adjust":{"exposure":0.3}}]}"#;

#[tokio::test]
async fn masks_are_f16_soft_masks_cached_by_mask_ev() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, Some(RECIPE_LAYERED)).await;
    let r = get(&e.app, &format!("/v1/images/{id}/masks"), &tok).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&r.bytes));
    assert_eq!(r.headers[header::CONTENT_TYPE], "application/octet-stream");
    let (w, h, skin, person, clothes) = edp_api::preview::decode_masks(&r.bytes).expect("nhị phân hợp lệ");
    assert_eq!((w, h), (256, 256));
    assert_eq!(r.bytes.len(), 32 + 3 * 256 * 256 * 2);
    assert_eq!(&r.bytes[..8], b"EDPMASKS");
    assert!(skin.iter().chain(person.iter()).chain(clothes.iter()).all(|v| (0.0..=1.0).contains(v)), "giá trị trong [0, 1]");
    // `mask_ev` = base.exposure 0,5 (revision `manual` không có mask_ev): khóa đệm theo mask_ev, không theo revision
    assert_eq!(r.headers[header::ETAG], "\"masks-v2-ev0.500000\"");
    assert_eq!(cache_files(&e, &uid, &id), vec!["masks-v2-ev0.500000.bin".to_string()]);
    let again = get(&e.app, &format!("/v1/images/{id}/masks"), &tok).await;
    assert_eq!(again.bytes, r.bytes, "lần hai từ đệm");
    let nm = call(&e.app, Method::GET, &format!("/v1/images/{id}/masks"), Some(&tok), None, Some("\"masks-v2-ev0.500000\"")).await;
    assert_eq!(nm.status, StatusCode::NOT_MODIFIED);
    assert!(nm.bytes.is_empty());
    // revision mới có cùng mask_ev: không tính lại, không thêm tệp đệm
    let put = call(&e.app, Method::PUT, &format!("/v1/images/{id}/recipe"), Some(&tok), Some(json!({"recipe": serde_json::from_str::<Value>(RECIPE_LAYERED).unwrap(), "base_revision": 1})), None).await;
    assert_eq!(put.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&put.bytes));
    let third = get(&e.app, &format!("/v1/images/{id}/masks"), &tok).await;
    assert_eq!(third.bytes, r.bytes);
    assert_eq!(cache_files(&e, &uid, &id).len(), 1);
}

#[tokio::test]
async fn masks_need_layers_a_recipe_the_model_and_the_owner() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let (other, _) = user_session(&e, "b@example.com").await;
    // Recipe không có lớp: 204, không thân, không đệm
    let plain = seed(&e, &uid, true, Some(RECIPE_A)).await;
    let r = get(&e.app, &format!("/v1/images/{plain}/masks"), &tok).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert!(r.bytes.is_empty());
    assert!(cache_files(&e, &uid, &plain).is_empty());
    // chưa có Recipe: 409 NO_RECIPE; chưa xong: 409 IMAGE_NOT_READY
    let none = seed(&e, &uid, true, None).await;
    let n = get(&e.app, &format!("/v1/images/{none}/masks"), &tok).await;
    assert_eq!((n.status, n.json()["code"].as_str()), (StatusCode::CONFLICT, Some("NO_RECIPE")));
    let pending = seed(&e, &uid, false, None).await;
    let p = get(&e.app, &format!("/v1/images/{pending}/masks"), &tok).await;
    assert_eq!((p.status, p.json()["code"].as_str()), (StatusCode::CONFLICT, Some("IMAGE_NOT_READY")));
    // người khác 404, chưa đăng nhập 401, ảnh không có 404
    let layered = seed(&e, &uid, true, Some(RECIPE_LAYERED)).await;
    assert_eq!(get(&e.app, &format!("/v1/images/{layered}/masks"), &other).await.status, StatusCode::NOT_FOUND);
    assert_eq!(call(&e.app, Method::GET, &format!("/v1/images/{layered}/masks"), None, None, None).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(get(&e.app, "/v1/images/khong-co/masks", &tok).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn masks_without_the_model_are_503_but_plain_recipes_still_204() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let layered = seed(&e, &uid, true, Some(RECIPE_LAYERED)).await;
    let r = get(&e.app, &format!("/v1/images/{layered}/masks"), &tok).await;
    assert_eq!((r.status, r.json()["code"].as_str()), (StatusCode::SERVICE_UNAVAILABLE, Some("MODEL_UNAVAILABLE")));
    let plain = seed(&e, &uid, true, Some(RECIPE_A)).await;
    assert_eq!(get(&e.app, &format!("/v1/images/{plain}/masks"), &tok).await.status, StatusCode::NO_CONTENT);
}

// ---------- GĐ1d6c3a: GET /v1/images/{id}/masks?force=1 ----------

#[tokio::test]
async fn masks_force_computes_for_a_recipe_without_layers() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let plain = seed(&e, &uid, true, Some(RECIPE_A)).await;
    // không `force=1` (vắng, 0, true hay rỗng): hành vi cũ, 204 và không đệm
    for q in ["", "?force=0", "?force=true", "?force="] {
        let r = get(&e.app, &format!("/v1/images/{plain}/masks{q}"), &tok).await;
        assert_eq!(r.status, StatusCode::NO_CONTENT, "{q}");
        assert!(r.bytes.is_empty(), "{q}");
    }
    assert!(cache_files(&e, &uid, &plain).is_empty());
    // `force=1`: tính mặt nạ như thường, khóa đệm theo `mask_ev` (= base.exposure 0,5 của RECIPE_A)
    let r = get(&e.app, &format!("/v1/images/{plain}/masks?force=1"), &tok).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&r.bytes));
    assert_eq!(r.headers[header::CONTENT_TYPE], "application/octet-stream");
    let (w, h, skin, person, clothes) = edp_api::preview::decode_masks(&r.bytes).expect("nhị phân hợp lệ");
    assert_eq!((w, h), (256, 256));
    assert!(skin.iter().chain(person.iter()).chain(clothes.iter()).all(|v| (0.0..=1.0).contains(v)));
    assert_eq!(r.headers[header::ETAG], "\"masks-v2-ev0.500000\"");
    assert_eq!(cache_files(&e, &uid, &plain), vec!["masks-v2-ev0.500000.bin".to_string()]);
    // lần hai từ đệm, và 304 theo ETag
    let again = get(&e.app, &format!("/v1/images/{plain}/masks?force=1"), &tok).await;
    assert_eq!(again.bytes, r.bytes);
    let nm = call(&e.app, Method::GET, &format!("/v1/images/{plain}/masks?force=1"), Some(&tok), None, Some("\"masks-v2-ev0.500000\"")).await;
    assert_eq!(nm.status, StatusCode::NOT_MODIFIED);
    // không `force`: vẫn 204 dù đã có đệm
    assert_eq!(get(&e.app, &format!("/v1/images/{plain}/masks"), &tok).await.status, StatusCode::NO_CONTENT);
    // Recipe có lớp: `force=1` cho đúng nội dung như không `force`, cùng khóa đệm
    let layered = seed(&e, &uid, true, Some(RECIPE_LAYERED)).await;
    let a = get(&e.app, &format!("/v1/images/{layered}/masks"), &tok).await;
    let b = get(&e.app, &format!("/v1/images/{layered}/masks?force=1"), &tok).await;
    assert_eq!((a.status, b.status), (StatusCode::OK, StatusCode::OK));
    assert_eq!(a.bytes, b.bytes);
    assert_eq!(cache_files(&e, &uid, &layered).len(), 1);
}

#[tokio::test]
async fn masks_force_still_needs_the_owner_a_recipe_a_ready_image_and_the_model() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let (other, _) = user_session(&e, "b@example.com").await;
    let plain = seed(&e, &uid, true, Some(RECIPE_A)).await;
    let url = |id: &str| format!("/v1/images/{id}/masks?force=1");
    assert_eq!(get(&e.app, &url(&plain), &other).await.status, StatusCode::NOT_FOUND);
    assert_eq!(call(&e.app, Method::GET, &url(&plain), None, None, None).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(get(&e.app, &url("khong-co"), &tok).await.status, StatusCode::NOT_FOUND);
    let none = seed(&e, &uid, true, None).await;
    let n = get(&e.app, &url(&none), &tok).await;
    assert_eq!((n.status, n.json()["code"].as_str()), (StatusCode::CONFLICT, Some("NO_RECIPE")));
    let pending = seed(&e, &uid, false, None).await;
    let p = get(&e.app, &url(&pending), &tok).await;
    assert_eq!((p.status, p.json()["code"].as_str()), (StatusCode::CONFLICT, Some("IMAGE_NOT_READY")));
    // không mô hình: 503 với `force=1`, vẫn 204 khi không `force`
    let e2 = env(&[], false).await;
    let (tok2, uid2) = user_session(&e2, "a@example.com").await;
    let plain2 = seed(&e2, &uid2, true, Some(RECIPE_A)).await;
    let r = get(&e2.app, &url(&plain2), &tok2).await;
    assert_eq!((r.status, r.json()["code"].as_str()), (StatusCode::SERVICE_UNAVAILABLE, Some("MODEL_UNAVAILABLE")));
    assert_eq!(get(&e2.app, &format!("/v1/images/{plain2}/masks"), &tok2).await.status, StatusCode::NO_CONTENT);
}

// ---------- GĐ1d6c3b: cọ, vùng tự vẽ, Expand, Feather ----------

const RECIPE_PLAIN: &str = r#"{"version":1,"base":{"exposure":0.5}}"#;
const RECIPE_BRUSH: &str = r#"{"version":1,"base":{"exposure":0.5},"layers":[{"id":"area-1","enabled":true,"opacity":100,"mask":{"type":"brush","strokes":[{"mode":"add","radius":2500,"hardness":100,"pts":[5000,5000]}]},"adjust":{"exposure":2.0}}]}"#;
const RECIPE_SKIN_PLAIN: &str = r#"{"version":1,"base":{"exposure":0.5},"layers":[{"id":"s","enabled":true,"mask":{"type":"skin"},"adjust":{"exposure":2.0}}]}"#;
const RECIPE_SKIN_ERASED: &str = r#"{"version":1,"base":{"exposure":0.5},"layers":[{"id":"s","enabled":true,"mask":{"type":"skin","strokes":[{"mode":"erase","radius":2500,"hardness":100,"pts":[5000,5000]}]},"adjust":{"exposure":2.0}}]}"#;
const RECIPE_SKIN_FEATHER: &str = r#"{"version":1,"base":{"exposure":0.5},"layers":[{"id":"s","enabled":true,"mask":{"type":"skin","feather":60,"expand":-30},"adjust":{"exposure":2.0}}]}"#;

#[tokio::test]
async fn a_brush_only_recipe_previews_without_the_model_but_an_ai_layer_still_needs_it() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let plain = seed(&e, &uid, true, Some(RECIPE_PLAIN)).await;
    let brush = seed(&e, &uid, true, Some(RECIPE_BRUSH)).await;
    let a = get(&e.app, &format!("/v1/images/{plain}/preview?size=160"), &tok).await;
    let b = get(&e.app, &format!("/v1/images/{brush}/preview?size=160"), &tok).await;
    assert_eq!((a.status, b.status), (StatusCode::OK, StatusCode::OK), "{:?}", String::from_utf8_lossy(&b.bytes));
    assert_ne!(a.bytes, b.bytes, "vùng tự vẽ phải đổi ảnh");
    let layered = seed(&e, &uid, true, Some(RECIPE_LAYERED)).await;
    let r = get(&e.app, &format!("/v1/images/{layered}/preview?size=160"), &tok).await;
    assert_eq!((r.status, r.json()["code"].as_str()), (StatusCode::SERVICE_UNAVAILABLE, Some("MODEL_UNAVAILABLE")));
}

const RECIPE_RADIAL: &str = r#"{"version":1,"base":{"exposure":0.5},"effects":[{"id":"f1","type":"radial","intensity":80}]}"#;
const RECIPE_RIM: &str = r#"{"version":1,"base":{"exposure":0.5},"effects":[{"id":"r1","type":"rim","intensity":60}]}"#;

// GĐ1d10a: hiệu ứng không lớp. Radial không cần người nên xem trước và /masks không cần mô hình; Rim cần mô hình như lớp AI.
#[tokio::test]
async fn a_radial_effect_previews_without_the_model_and_changes_the_picture() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let plain = seed(&e, &uid, true, Some(RECIPE_PLAIN)).await;
    let radial = seed(&e, &uid, true, Some(RECIPE_RADIAL)).await;
    let a = get(&e.app, &format!("/v1/images/{plain}/preview?size=160"), &tok).await;
    let b = get(&e.app, &format!("/v1/images/{radial}/preview?size=160"), &tok).await;
    assert_eq!((a.status, b.status), (StatusCode::OK, StatusCode::OK), "{:?}", String::from_utf8_lossy(&b.bytes));
    assert_ne!(a.bytes, b.bytes, "hiệu ứng radial phải đổi ảnh xem trước");
    // không cần người nên /masks vẫn 204 (không chạy mô hình)
    assert_eq!(get(&e.app, &format!("/v1/images/{radial}/masks"), &tok).await.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn a_rim_effect_without_the_model_is_a_clear_error_like_an_ai_layer() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let rim = seed(&e, &uid, true, Some(RECIPE_RIM)).await;
    let r = get(&e.app, &format!("/v1/images/{rim}/preview?size=160"), &tok).await;
    assert_eq!((r.status, r.json()["code"].as_str()), (StatusCode::SERVICE_UNAVAILABLE, Some("MODEL_UNAVAILABLE")));
    let m = get(&e.app, &format!("/v1/images/{rim}/masks"), &tok).await;
    assert_eq!((m.status, m.json()["code"].as_str()), (StatusCode::SERVICE_UNAVAILABLE, Some("MODEL_UNAVAILABLE")));
}

// GĐ1d10b: hiệu ứng không gian. `glow` không cần người nên xem trước không cần mô hình; `blur` trên Nền cần mô hình như `rim`.
// `threshold` 0 để mọi điểm sáng tham gia (ảnh tổng hợp không đủ sáng cho ngưỡng mặc định 60).
const RECIPE_GLOW: &str = r#"{"version":1,"base":{"exposure":0.5},"effects":[{"id":"g1","type":"glow","intensity":80,"shape":{"threshold":0}}]}"#;
const RECIPE_BLUR_BG: &str = r#"{"version":1,"base":{"exposure":0.5},"effects":[{"id":"b1","type":"blur","intensity":100,"mask":{"type":"background"}}]}"#;

#[tokio::test]
async fn a_glow_effect_previews_without_the_model_and_a_new_revision_changes_the_picture() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, Some(RECIPE_PLAIN)).await;
    let plain = get(&e.app, &format!("/v1/images/{id}/preview?size=160"), &tok).await;
    assert_eq!(plain.status, StatusCode::OK);
    let glow = edp_core::Recipe::from_json(RECIPE_GLOW).unwrap();
    let put = call(&e.app, Method::PUT, &format!("/v1/images/{id}/recipe"), Some(&tok), Some(json!({"recipe": serde_json::to_value(&glow).unwrap(), "base_revision": 1})), None).await;
    assert_eq!(put.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&put.bytes));
    let g = get(&e.app, &format!("/v1/images/{id}/preview?size=160"), &tok).await;
    assert_eq!((g.status, g.headers[header::ETAG].to_str().unwrap()), (StatusCode::OK, "\"preview-r2-160\""), "{:?}", String::from_utf8_lossy(&g.bytes));
    assert_ne!(plain.bytes, g.bytes, "hiệu ứng glow phải đổi ảnh xem trước");
}

#[tokio::test]
async fn a_blur_on_the_background_is_a_clear_error_without_the_model_and_changes_the_picture_with_it() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let blur = seed(&e, &uid, true, Some(RECIPE_BLUR_BG)).await;
    let r = get(&e.app, &format!("/v1/images/{blur}/preview?size=160"), &tok).await;
    assert_eq!((r.status, r.json()["code"].as_str()), (StatusCode::SERVICE_UNAVAILABLE, Some("MODEL_UNAVAILABLE")));

    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let plain = seed(&e, &uid, true, Some(RECIPE_PLAIN)).await;
    let blur = seed(&e, &uid, true, Some(RECIPE_BLUR_BG)).await;
    let a = get(&e.app, &format!("/v1/images/{plain}/preview?size=160"), &tok).await;
    let b = get(&e.app, &format!("/v1/images/{blur}/preview?size=160"), &tok).await;
    assert_eq!((a.status, b.status), (StatusCode::OK, StatusCode::OK), "{:?}", String::from_utf8_lossy(&b.bytes));
    assert_ne!(a.bytes, b.bytes, "làm mờ nền phải đổi ảnh xem trước");
}

// GĐ1d10a: /masks trả 200 khi chỉ có `rim` (cần mô hình, nạp từ `models/`; test không cần RAW hay GPU)
#[tokio::test]
async fn masks_are_served_for_a_rim_effect_only_and_radial_alone_is_204() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let rim = seed(&e, &uid, true, Some(RECIPE_RIM)).await;
    let r = get(&e.app, &format!("/v1/images/{rim}/masks"), &tok).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&r.bytes));
    assert!(r.bytes.starts_with(b"EDPMASKS"));
    let radial = seed(&e, &uid, true, Some(RECIPE_RADIAL)).await;
    assert_eq!(get(&e.app, &format!("/v1/images/{radial}/masks"), &tok).await.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn strokes_feather_and_expand_change_the_server_preview() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let mut jpegs = Vec::new();
    for rec in [RECIPE_SKIN_PLAIN, RECIPE_SKIN_ERASED, RECIPE_SKIN_FEATHER] {
        let id = seed(&e, &uid, true, Some(rec)).await;
        let r = get(&e.app, &format!("/v1/images/{id}/preview?size=160"), &tok).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&r.bytes));
        jpegs.push(r.bytes);
    }
    assert_ne!(jpegs[0], jpegs[1], "nét xóa đổi ảnh");
    assert_ne!(jpegs[0], jpegs[2], "Feather và Expand đổi ảnh (trước đây bị từ chối)");
    assert_ne!(jpegs[1], jpegs[2]);
}

const RECIPE_SMART: &str = r#"{"version":1,"base":{"exposure":0.5},"layers":[{"id":"area-1","enabled":true,"opacity":100,"mask":{"type":"brush","strokes":[{"mode":"add","radius":2500,"hardness":100,"snap":60,"pts":[5000,5000]}]},"adjust":{"exposure":2.0}}]}"#;

#[tokio::test]
async fn a_smart_stroke_previews_with_a_guide_from_the_proxy_and_snap_is_stored_and_clamped() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    // xem trước: cọ thông minh cần ảnh dẫn đường (dựng từ proxy), không cần mô hình; ảnh đổi so với Recipe không lớp
    let plain = seed(&e, &uid, true, Some(RECIPE_PLAIN)).await;
    let smart = seed(&e, &uid, true, Some(RECIPE_SMART)).await;
    let a = get(&e.app, &format!("/v1/images/{plain}/preview?size=160"), &tok).await;
    let b = get(&e.app, &format!("/v1/images/{smart}/preview?size=160"), &tok).await;
    assert_eq!((a.status, b.status), (StatusCode::OK, StatusCode::OK), "{:?}", String::from_utf8_lossy(&b.bytes));
    assert_ne!(a.bytes, b.bytes, "vùng vẽ bằng nét thông minh phải đổi ảnh");
    // lưu: snap được giữ nguyên, 0 không xuất ra, ngoài [0, 100] bị kẹp và báo
    let id = seed(&e, &uid, true, Some(RECIPE_PLAIN)).await;
    let url = format!("/v1/images/{id}/recipe");
    let layer = |strokes: Value| json!({"version":1,"layers":[{"id":"area-1","mask":{"type":"brush","strokes":strokes},"adjust":{"exposure":0.5}}]});
    let ok = json!([{"mode":"add","radius":300,"hardness":50.0,"snap":60.0,"pts":[100,200,300,400]},{"mode":"erase","radius":900,"hardness":0.0,"pts":[5000,5000]}]);
    let put = call(&e.app, Method::PUT, &url, Some(&tok), Some(json!({"recipe": layer(ok.clone()), "base_revision": 1})), None).await;
    assert_eq!(put.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&put.bytes));
    assert_eq!(put.json()["recipe"]["layers"][0]["mask"]["strokes"], ok, "snap 60 giữ nguyên, nét thường không có trường snap");
    let over = json!([{"mode":"add","radius":300,"hardness":50.0,"snap":150.0,"pts":[100,200]}]);
    let put = call(&e.app, Method::PUT, &url, Some(&tok), Some(json!({"recipe": layer(over), "base_revision": 2})), None).await;
    assert_eq!(put.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&put.bytes));
    assert_eq!(put.json()["recipe"]["layers"][0]["mask"]["strokes"][0]["snap"].as_f64(), Some(100.0));
    let paths: Vec<String> = put.json()["clamped"].as_array().unwrap().iter().map(|c| c["path"].as_str().unwrap().to_string()).collect();
    assert!(paths.contains(&"layers[0].mask.strokes[0].snap".to_string()), "{paths:?}");
}

#[tokio::test]
async fn put_accepts_valid_strokes_clamps_ranges_and_rejects_structure_errors() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, Some(RECIPE_PLAIN)).await;
    let url = format!("/v1/images/{id}/recipe");
    let layer = |strokes: Value| json!({"version":1,"layers":[{"id":"area-1","mask":{"type":"brush","strokes":strokes},"adjust":{"exposure":0.5}}]});
    // hợp lệ: lưu và đọc lại đúng nguyên văn
    let ok = json!([{"mode":"add","radius":300,"hardness":50.0,"pts":[100,200,300,400]},{"mode":"erase","radius":900,"hardness":0.0,"pts":[5000,5000]}]);
    let put = call(&e.app, Method::PUT, &url, Some(&tok), Some(json!({"recipe": layer(ok.clone()), "base_revision": 1})), None).await;
    assert_eq!(put.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&put.bytes));
    assert_eq!(put.json()["recipe"]["layers"][0]["mask"]["strokes"], ok);
    let got = get(&e.app, &url, &tok).await;
    assert_eq!(got.json()["recipe"]["layers"][0]["mask"]["strokes"], ok);
    // ngoài khoảng: kẹp về biên và báo `clamped` (như các trường khác)
    let over = json!([{"mode":"add","radius":3,"hardness":150.0,"pts":[10001,5]}]);
    let put = call(&e.app, Method::PUT, &url, Some(&tok), Some(json!({"recipe": layer(over), "base_revision": 2})), None).await;
    assert_eq!(put.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&put.bytes));
    let s = &put.json()["recipe"]["layers"][0]["mask"]["strokes"][0];
    assert_eq!((s["radius"].as_u64(), s["hardness"].as_f64(), s["pts"][0].as_u64()), (Some(5), Some(100.0), Some(10000)));
    let paths: Vec<String> = put.json()["clamped"].as_array().unwrap().iter().map(|c| c["path"].as_str().unwrap().to_string()).collect();
    assert!(paths.contains(&"layers[0].mask.strokes[0].radius".to_string()), "{paths:?}");
    // lỗi cấu trúc: pts lẻ, quá 200 nét, quá 1000 điểm một nét: 422 RECIPE_INVALID
    let too_many: Vec<Value> = (0..201).map(|_| json!({"mode":"add","radius":300,"hardness":50.0,"pts":[1,2]})).collect();
    let too_long = json!([{"mode":"add","radius":300,"hardness":50.0,"pts": vec![5u32; 2002]}]);
    for (bad, what) in [(json!([{"mode":"add","radius":300,"hardness":50.0,"pts":[1,2,3]}]), "pts lẻ"), (json!(too_many), "201 nét"), (too_long, "1001 điểm")] {
        let r = call(&e.app, Method::PUT, &url, Some(&tok), Some(json!({"recipe": layer(bad), "base_revision": 3})), None).await;
        assert_eq!((r.status, r.json()["code"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("RECIPE_INVALID")), "{what}");
    }
    // sai kiểu (số thực ở trường nguyên, chế độ lạ): cũng 422 RECIPE_INVALID
    for bad in [json!([{"mode":"add","radius":300.5,"hardness":50.0,"pts":[1,2]}]), json!([{"mode":"paint","radius":300,"hardness":50.0,"pts":[1,2]}])] {
        let r = call(&e.app, Method::PUT, &url, Some(&tok), Some(json!({"recipe": layer(bad), "base_revision": 3})), None).await;
        assert_eq!((r.status, r.json()["code"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("RECIPE_INVALID")));
    }
}

#[tokio::test]
async fn masks_share_the_preview_semaphore() {
    let e = env(&[("EDP_MAX_PREVIEW_JOBS", "1")], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id = seed(&e, &uid, true, Some(RECIPE_LAYERED)).await;
    let held = e.state.preview_sem.clone().acquire_owned().await.unwrap();
    let app = e.app.clone();
    let (t2, u2) = (tok.clone(), format!("/v1/images/{id}/masks"));
    let pending = tokio::spawn(async move { get(&app, &u2, &t2).await });
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!pending.is_finished(), "chưa có chỗ thì phải chờ");
    drop(held);
    let r = tokio::time::timeout(Duration::from_secs(30), pending).await.expect("xong sau khi có chỗ").unwrap();
    assert_eq!(r.status, StatusCode::OK);
}

#[test]
fn masks_binary_round_trips_and_clamps() {
    use edp_core::{Mask, SubjectMasks};
    let m = SubjectMasks {
        skin: Mask { width: 3, height: 2, data: vec![0.0, 0.25, 0.5, 0.75, 1.0, 1.5] },
        person: Mask { width: 3, height: 2, data: vec![1.0, -0.5, 0.125, 0.5, 0.0, 0.875] },
        clothes: Mask { width: 3, height: 2, data: vec![0.5, 2.0, -1.0, 0.25, 0.75, 0.0] },
    };
    let b = edp_api::preview::encode_masks(&m).unwrap();
    assert_eq!(b.len(), 32 + 3 * 6 * 2);
    assert_eq!(&b[8..12], &2u32.to_le_bytes(), "version 2");
    assert_eq!(&b[20..24], &3u32.to_le_bytes(), "ba mặt phẳng");
    let (w, h, s, p, c) = edp_api::preview::decode_masks(&b).unwrap();
    assert_eq!((w, h), (3, 2));
    assert_eq!(s, vec![0.0, 0.25, 0.5, 0.75, 1.0, 1.0]);
    assert_eq!(p, vec![1.0, 0.0, 0.125, 0.5, 0.0, 0.875]);
    assert_eq!(c, vec![0.5, 1.0, 0.0, 0.25, 0.75, 0.0]);
    // hỏng: sai magic, cụt, sai kích thước
    let mut bad = b.clone();
    bad[0] = b'X';
    assert!(edp_api::preview::decode_masks(&bad).is_none());
    assert!(edp_api::preview::decode_masks(&b[..b.len() - 2]).is_none());
    assert!(edp_api::preview::decode_masks(&b[..10]).is_none());
    // version 1 và version 3 (bốn mặt phẳng, bản d9b) bị từ chối
    let mut v1 = b.clone();
    v1[8..12].copy_from_slice(&1u32.to_le_bytes());
    v1[20..24].copy_from_slice(&2u32.to_le_bytes());
    assert!(edp_api::preview::decode_masks(&v1).is_none());
    let mut v3 = b.clone();
    v3[8..12].copy_from_slice(&3u32.to_le_bytes());
    v3[20..24].copy_from_slice(&4u32.to_le_bytes());
    assert!(edp_api::preview::decode_masks(&v3).is_none(), "version 3 bị từ chối");
    // các mặt nạ khác kích thước thì không mã hóa
    let odd = SubjectMasks {
        skin: Mask { width: 2, height: 2, data: vec![0.0; 4] },
        person: Mask { width: 3, height: 2, data: vec![0.0; 6] },
        clothes: Mask { width: 2, height: 2, data: vec![0.0; 4] },
    };
    assert!(edp_api::preview::encode_masks(&odd).is_err());
}

/// GĐ1d22: khung 0,5 × 0,6 nghiêng 3° trên ảnh 200 × 125: xem trước đã lưu và "Trước" đều ra đúng kích thước tính trước;
/// Recipe không có khung thì vẫn 200 × 125.
#[tokio::test]
async fn geometry_crops_the_saved_and_before_previews_and_plain_recipes_are_not_cropped() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let geo = r#"{"version":1,"geometry":{"rotate90":0,"angle":3,"crop":{"cx":0.5,"cy":0.5,"w":0.5,"h":0.6}}}"#;
    let id = seed(&e, &uid, true, Some(geo)).await;
    let want = {
        let g = edp_core::Recipe::from_json(geo).unwrap().geometry.unwrap();
        edp_core::geometry::output_size(&edp_core::geometry::fit_crop(&g, 200, 125), 200, 125)
    };
    assert_eq!(want, (100, 75));
    let r = get(&e.app, &format!("/v1/images/{id}/preview?size=200"), &tok).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(jpeg_size(&r.bytes), Some(want), "xem trước đã lưu cắt theo khung");
    let b = get(&e.app, &format!("/v1/images/{id}/preview?size=200&base=1"), &tok).await;
    assert_eq!(jpeg_size(&b.bytes), Some(want), "Trước mang cùng khung");
    let plain_id = seed(&e, &uid, true, Some(RECIPE_A)).await;
    let plain = get(&e.app, &format!("/v1/images/{plain_id}/preview?size=200"), &tok).await;
    assert_eq!(jpeg_size(&plain.bytes), Some((200, 125)), "không có geometry thì không cắt");
}
