//! Test xóa vật thể (GĐ1d15, spec mục 4): `POST /v1/images/{id}/heal/method` và `GET /v1/images/{id}/proxy?heal=1` (đệm theo tiền tố, ETag, 503).
//! Ảnh nạp thẳng vào cơ sở dữ liệu kèm một `proxy.f16` tổng hợp (không RAW, không GPU). Ca LaMa thật chỉ chạy khi có `EDP_INPAINT_MODEL`.
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::store_images::{IngestDone, NewImage};
use edp_api::{admin, router, AppState, Config, Store};
use edp_core::ImageBuf;
use edp_inpaint::LamaModel;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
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

async fn env(lama: Option<Arc<LamaModel>>) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-heal-test-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let data = dir.to_string_lossy().into_owned();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(data.clone()),
        _ => None,
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let state = AppState::new(store, Arc::new(cfg), edp_api::system_clock()).with_lama(lama);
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

const W: u32 = 320;
const H: u32 = 200;

/// Ảnh có kết cấu không tuyến tính (nội suy điều hòa đổi giá trị tâm).
fn textured() -> ImageBuf {
    let mut img = ImageBuf::zeros(W, H);
    for y in 0..H {
        for x in 0..W {
            let v = 0.2 + 0.5 * (((x * 7919 + y * 104729) % 97) as f32 / 97.0);
            img.set_pixel(x, y, [v, v * 0.8, v * 0.6]);
        }
    }
    img
}

/// Sọc đứng tương phản cao: vành quanh lỗ có cấu trúc, `choose_method` chọn `lama`.
fn stripes() -> ImageBuf {
    let mut img = ImageBuf::zeros(W, H);
    for y in 0..H {
        for x in 0..W {
            let v = if (x / 2) % 2 == 0 { 0.05 } else { 0.9 };
            img.set_pixel(x, y, [v, v, v]);
        }
    }
    img
}

fn flat() -> ImageBuf {
    let mut img = ImageBuf::zeros(W, H);
    for y in 0..H {
        for x in 0..W {
            img.set_pixel(x, y, [0.18, 0.18, 0.18]);
        }
    }
    img
}

/// Nạp một ảnh `ready` kèm `proxy.f16` là `proxy`; `recipe` (JSON) là revision 1 nếu có.
async fn seed(e: &Env, user_id: &str, proxy: &ImageBuf, recipe: Option<&str>) -> String {
    let image_id = uuid::Uuid::new_v4().to_string();
    let job_id = uuid::Uuid::new_v4().to_string();
    let now = "2026-01-01T00:00:00Z";
    let new = NewImage { image_id: &image_id, job_id: &job_id, user_id, filename: "p.raw", stored_name: "x.raw", sha256: "0", size_bytes: 1, now };
    e.state.store.insert_image_with_job(&new, None).await.unwrap();
    e.state.store.finish_ingest_ok(&job_id, &image_id, &IngestDone { make: "X", model: "Y", width: 320, height: 200, libraw_version: "0", result_json: "{}" }, now).await.unwrap();
    let dir = edp_api::storage::image_dir(&e.state.config, user_id, &image_id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(edp_api::storage::proxy_path(&e.state.config, user_id, &image_id), edp_api::proxy::encode(proxy)).unwrap();
    if let Some(r) = recipe {
        let norm = edp_core::Recipe::from_json(r).unwrap();
        let text = serde_json::to_string(&norm).unwrap();
        e.state.store.put_revision(user_id, &image_id, 0, &text, 1, None, None, "manual", None, now).await.unwrap();
    }
    image_id
}

fn cache_files(e: &Env, user: &str, image: &str) -> Vec<String> {
    let dir = edp_api::storage::cache_dir(&e.state.config, user, image);
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|d| d.filter_map(|x| x.ok()).map(|x| x.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

/// Nét tô một chấm ở giữa ảnh (tọa độ phần mười nghìn); `radius` theo phần mười nghìn cạnh dài.
fn stroke(x: u32, y: u32) -> Value {
    json!({"mode": "add", "radius": 400, "hardness": 80, "pts": [x, y]})
}

fn heal_recipe(ops: Value) -> String {
    json!({"version": 1, "heal": ops}).to_string()
}

fn pixels(bytes: &[u8]) -> Vec<f32> {
    edp_api::proxy::decode_pixels(bytes).expect("proxy hợp lệ").1
}

fn px(data: &[f32], x: u32, y: u32) -> [f32; 3] {
    let i = ((y * W + x) * 3) as usize;
    [data[i], data[i + 1], data[i + 2]]
}

#[tokio::test]
async fn method_is_smooth_on_flat_and_lama_on_stripes_and_rejects_bad_strokes() {
    let e = env(None).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let flat_id = seed(&e, &uid, &flat(), None).await;
    let stripe_id = seed(&e, &uid, &stripes(), None).await;
    let body = json!({"strokes": [stroke(5000, 5000)]});
    let r = call(&e.app, Method::POST, &format!("/v1/images/{flat_id}/heal/method"), Some(&tok), Some(body.clone()), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", String::from_utf8_lossy(&r.bytes));
    assert_eq!(r.json()["method"], "smooth");
    let r = call(&e.app, Method::POST, &format!("/v1/images/{stripe_id}/heal/method"), Some(&tok), Some(body), None).await;
    assert_eq!(r.json()["method"], "lama");
    // nét chế độ erase không được chấp nhận ở xóa vật thể
    let bad = json!({"strokes": [{"mode": "erase", "radius": 400, "hardness": 80, "pts": [5000, 5000]}]});
    let r = call(&e.app, Method::POST, &format!("/v1/images/{flat_id}/heal/method"), Some(&tok), Some(bad), None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.json()["code"], "RECIPE_INVALID");
    // người khác: 404
    let (other, _) = user_session(&e, "b@example.com").await;
    let r = call(&e.app, Method::POST, &format!("/v1/images/{flat_id}/heal/method"), Some(&other), Some(json!({"strokes": [stroke(5000, 5000)]})), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn healed_proxy_changes_inside_only_is_cached_and_answers_304() {
    let e = env(None).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let recipe = heal_recipe(json!([{"id": "h1", "method": "smooth", "strokes": [stroke(5000, 5000)]}]));
    let id = seed(&e, &uid, &textured(), Some(&recipe)).await;
    let plain = get(&e.app, &format!("/v1/images/{id}/proxy"), &tok).await;
    let healed = get(&e.app, &format!("/v1/images/{id}/proxy?heal=1"), &tok).await;
    assert_eq!(healed.status, StatusCode::OK);
    let (a, b) = (pixels(&plain.bytes), pixels(&healed.bytes));
    assert_eq!(px(&a, 3, 3), px(&b, 3, 3), "ngoài vùng tô không đổi");
    assert_eq!(px(&a, W - 4, H - 4), px(&b, W - 4, H - 4), "góc khác không đổi");
    assert_ne!(px(&a, W / 2, H / 2), px(&b, W / 2, H / 2), "tâm vùng tô có đổi");
    let files = cache_files(&e, &uid, &id);
    assert_eq!(files.len(), 1, "một tệp đệm cho một thao tác: {files:?}");
    assert!(files[0].starts_with("heal-") && files[0].ends_with(".f16"));
    let etag = healed.headers[header::ETAG].to_str().unwrap().to_string();
    let again = get(&e.app, &format!("/v1/images/{id}/proxy?heal=1"), &tok).await;
    assert_eq!(again.bytes, healed.bytes, "lần hai từ đệm, cùng nội dung");
    let nm = call(&e.app, Method::GET, &format!("/v1/images/{id}/proxy?heal=1"), Some(&tok), None, Some(&etag)).await;
    assert_eq!(nm.status, StatusCode::NOT_MODIFIED);
    assert!(nm.bytes.is_empty());
}

#[tokio::test]
async fn without_active_heal_the_healed_proxy_is_the_plain_proxy() {
    let e = env(None).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let off = heal_recipe(json!([{"id": "h1", "enabled": false, "method": "smooth", "strokes": [stroke(5000, 5000)]}]));
    let id = seed(&e, &uid, &textured(), Some(&off)).await;
    let plain = get(&e.app, &format!("/v1/images/{id}/proxy"), &tok).await;
    let healed = get(&e.app, &format!("/v1/images/{id}/proxy?heal=1"), &tok).await;
    assert_eq!(healed.bytes, plain.bytes, "không thao tác bật thì như GET /proxy");
    assert!(cache_files(&e, &uid, &id).is_empty(), "không có đệm");
}

#[tokio::test]
async fn prefix_cache_lets_an_undo_reuse_the_first_step() {
    let e = env(None).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let two = heal_recipe(json!([
        {"id": "h1", "method": "smooth", "strokes": [stroke(5000, 5000)]},
        {"id": "h2", "method": "smooth", "strokes": [stroke(2000, 3000)]}
    ]));
    let id = seed(&e, &uid, &textured(), Some(&two)).await;
    let both = get(&e.app, &format!("/v1/images/{id}/proxy?heal=1"), &tok).await;
    assert_eq!(both.status, StatusCode::OK);
    let files = cache_files(&e, &uid, &id);
    assert_eq!(files.len(), 2, "đệm sau thao tác 1 và sau thao tác 2: {files:?}");
    // Undo: Recipe chỉ còn h1 (revision mới) → khóa trùng tiền tố đã có, không vá lại
    let one = heal_recipe(json!([{"id": "h1", "method": "smooth", "strokes": [stroke(5000, 5000)]}]));
    let text = serde_json::to_string(&edp_core::Recipe::from_json(&one).unwrap()).unwrap();
    e.state.store.put_revision(&uid, &id, 1, &text, 1, None, None, "undo", None, "2026-01-01T00:00:01Z").await.unwrap();
    let undone = get(&e.app, &format!("/v1/images/{id}/proxy?heal=1"), &tok).await;
    assert_eq!(undone.status, StatusCode::OK);
    assert_eq!(cache_files(&e, &uid, &id), files, "không tạo tệp mới");
    let prefix = edp_api::storage::cache_dir(&e.state.config, &uid, &id);
    let first = files.iter().find(|f| std::fs::read(prefix.join(f)).ok().as_deref() == Some(undone.bytes.as_slice()));
    assert!(first.is_some(), "Undo trả đúng tiền tố đã lưu");
}

#[tokio::test]
async fn lama_without_model_answers_503() {
    let e = env(None).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let recipe = heal_recipe(json!([{"id": "h1", "method": "lama", "strokes": [stroke(5000, 5000)]}]));
    let id = seed(&e, &uid, &stripes(), Some(&recipe)).await;
    let r = get(&e.app, &format!("/v1/images/{id}/proxy?heal=1"), &tok).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(r.json()["code"], "INPAINT_MODEL_UNAVAILABLE");
}

#[tokio::test]
async fn real_lama_fills_the_stripes_when_the_model_is_given() {
    let Ok(path) = std::env::var("EDP_INPAINT_MODEL") else {
        println!("bỏ qua: không có EDP_INPAINT_MODEL (đường dẫn lama_fp32.onnx)");
        return;
    };
    let model = Arc::new(LamaModel::load(std::path::Path::new(&path)).expect("nạp LaMa và kiểm băm"));
    let e = env(Some(model)).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let recipe = heal_recipe(json!([{"id": "h1", "method": "lama", "strokes": [stroke(5000, 5000)]}]));
    let id = seed(&e, &uid, &stripes(), Some(&recipe)).await;
    let plain = get(&e.app, &format!("/v1/images/{id}/proxy"), &tok).await;
    let healed = get(&e.app, &format!("/v1/images/{id}/proxy?heal=1"), &tok).await;
    assert_eq!(healed.status, StatusCode::OK);
    let (a, b) = (pixels(&plain.bytes), pixels(&healed.bytes));
    assert_eq!(px(&a, 3, 3), px(&b, 3, 3), "ngoài vùng tô không đổi");
    assert_ne!(px(&a, W / 2, H / 2), px(&b, W / 2, H / 2), "trong vùng tô có đổi");
}
