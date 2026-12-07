//! Test chủ đề cá nhân (GĐ1d7a, spec mục 5 và 7): kho, quyền sở hữu, kẹp và lọc Recipe, xem trước và auto-edit bằng chủ đề cá nhân.
//! Ảnh nạp thẳng vào cơ sở dữ liệu kèm `proxy.f16` tổng hợp (không RAW, không GPU). Mô hình mặt nạ thật ở `models/` (test xem trước và auto-edit).
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::store_images::{IngestDone, NewImage};
use edp_api::{admin, router, AppState, Config, Store};
use edp_core::recipe::Base;
use edp_core::{ImageBuf, Recipe};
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

fn model_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models").join(edp_api::autoedit::MODEL_FILE)
}

async fn env(extra: &[(&str, &str)], with_skin: bool) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-themes-test-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let extra: Vec<(String, String)> = extra.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let cfg = Config::from_lookup(|k| {
        if let Some((_, v)) = extra.iter().find(|(n, _)| n == k) {
            return Some(v.clone());
        }
        match k {
            "EDP_DATA_DIR" => Some(dir.to_string_lossy().into_owned()),
            "EDP_MODEL_DIR" => Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models").to_string_lossy().into_owned()),
            // GĐ1d23 thêm rate limit ghi 50/phút; test này tạo 50 chủ đề liền nên tắt giới hạn (chỉ trong test).
            "EDP_RATE_LIMIT_DISABLED" => Some("1".to_owned()),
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
    bytes: Vec<u8>,
    headers: axum::http::HeaderMap,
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
    Resp { status, cookie, bytes, headers }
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
const RECIPE_LAYERED: &str = r#"{"version":1,"base":{"exposure":1.2},"tone":{"contrast":8},"layers":[{"id":"auto-skin","name":"Da","enabled":true,"opacity":100,"mask":{"type":"skin","feather":0,"expand":0,"invert":false},"adjust":{"exposure":0.3}}]}"#;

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
            let norm = Recipe::from_json(r).unwrap();
            let text = serde_json::to_string(&norm).unwrap();
            e.state.store.put_revision(user_id, &image_id, 0, &text, 1, None, None, "manual", None, now).await.unwrap();
        }
    }
    image_id
}

fn cache_files(e: &Env, user: &str, image: &str) -> Vec<String> {
    let dir = edp_api::storage::cache_dir(&e.state.config, user, image);
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|d| d.filter_map(|x| x.ok()).map(|x| x.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

/// Tạo chủ đề cá nhân và trả JSON phản hồi (201).
async fn create_theme(e: &Env, tok: &str, name: &str, recipe: Value) -> Value {
    let r = call(&e.app, Method::POST, "/v1/themes/personal", Some(tok), Some(json!({"name": name, "recipe": recipe})), None).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", String::from_utf8_lossy(&r.bytes));
    r.json()
}

async fn put_theme(e: &Env, tok: &str, id: &str, body: Value) -> Resp {
    call(&e.app, Method::PUT, &format!("/v1/themes/personal/{id}"), Some(tok), Some(body), None).await
}

fn err_code(r: &Resp) -> String {
    r.json()["code"].as_str().unwrap_or("").to_string()
}

#[tokio::test]
async fn create_list_update_delete() {
    let e = env(&[], false).await;
    let (tok, _) = user_session(&e, "a@example.com").await;
    let c1 = create_theme(&e, &tok, "Của tôi 1", json!({"tone": {"contrast": 12}})).await;
    let c2 = create_theme(&e, &tok, "Của tôi 2", json!({"tone": {"contrast": 5}})).await;
    assert!(c1["id"].as_str().unwrap().starts_with("my-"));
    assert_eq!(c1["version"], 1);
    assert_eq!(c1["kind"], "personal");
    assert_eq!(c1["dropped"], json!([]));
    let list = get(&e.app, "/v1/themes", &tok).await.json();
    let items = list.as_array().unwrap();
    assert_eq!(items.len(), 7);
    assert!(items[..5].iter().all(|i| i["kind"] == "builtin"));
    assert_eq!(items[5]["id"], c1["id"]);
    assert_eq!(items[6]["id"], c2["id"]);
    // đổi tên: version giữ nguyên
    let r = put_theme(&e, &tok, c1["id"].as_str().unwrap(), json!({"name": "Đổi tên"})).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["version"], 1);
    assert_eq!(r.json()["name"]["vi"], "Đổi tên");
    // đổi nội dung: version tăng
    let r = put_theme(&e, &tok, c1["id"].as_str().unwrap(), json!({"recipe": {"tone": {"contrast": 30}}})).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["version"], 2);
    // xóa
    let id = c1["id"].as_str().unwrap();
    let d = call(&e.app, Method::DELETE, &format!("/v1/themes/personal/{id}"), Some(&tok), None, None).await;
    assert_eq!(d.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&e.app, "/v1/themes", &tok).await.json().as_array().unwrap().len(), 6);
    let d2 = call(&e.app, Method::DELETE, &format!("/v1/themes/personal/{id}"), Some(&tok), None, None).await;
    assert_eq!(d2.status, StatusCode::NOT_FOUND);
    assert_eq!(err_code(&d2), "THEME_NOT_FOUND");
}

#[tokio::test]
async fn names_are_validated_and_unique_per_user() {
    let e = env(&[], false).await;
    let (tok_a, _) = user_session(&e, "a@example.com").await;
    let (tok_b, _) = user_session(&e, "b@example.com").await;
    let recipe = json!({"tone": {"contrast": 1}});
    let long61 = "x".repeat(61);
    for bad in ["", "   ", long61.as_str(), "a\nb"] {
        let r = call(&e.app, Method::POST, "/v1/themes/personal", Some(&tok_a), Some(json!({"name": bad, "recipe": recipe})), None).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "tên {bad:?}");
        assert_eq!(err_code(&r), "THEME_NAME_INVALID");
    }
    // 60 ký tự sau khi cắt khoảng trắng hai đầu
    let long = format!("  {}  ", "x".repeat(60));
    let ok = create_theme(&e, &tok_a, &long, recipe.clone()).await;
    assert_eq!(ok["name"]["vi"], "x".repeat(60).as_str());
    create_theme(&e, &tok_a, "Mẫu", recipe.clone()).await;
    let dup = call(&e.app, Method::POST, "/v1/themes/personal", Some(&tok_a), Some(json!({"name": "mẪu", "recipe": recipe})), None).await;
    assert_eq!(dup.status, StatusCode::CONFLICT);
    assert_eq!(err_code(&dup), "THEME_NAME_EXISTS");
    // đổi tên sang tên của chủ đề khác
    let other = create_theme(&e, &tok_a, "Khác", recipe.clone()).await;
    let r = put_theme(&e, &tok_a, other["id"].as_str().unwrap(), json!({"name": "MẪU"})).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(err_code(&r), "THEME_NAME_EXISTS");
    // người dùng B dùng được cùng tên
    create_theme(&e, &tok_b, "Mẫu", recipe).await;
}

#[tokio::test]
async fn limit_is_50_per_user() {
    let e = env(&[], false).await;
    let (tok_a, _) = user_session(&e, "a@example.com").await;
    let (tok_b, _) = user_session(&e, "b@example.com").await;
    let recipe = json!({"tone": {"contrast": 1}});
    for i in 0..50 {
        create_theme(&e, &tok_a, &format!("t{i:02}"), recipe.clone()).await;
    }
    let full = call(&e.app, Method::POST, "/v1/themes/personal", Some(&tok_a), Some(json!({"name": "t50", "recipe": recipe})), None).await;
    assert_eq!(full.status, StatusCode::CONFLICT);
    assert_eq!(err_code(&full), "THEME_LIMIT_REACHED");
    create_theme(&e, &tok_b, "t00", recipe.clone()).await;
    let list = get(&e.app, "/v1/themes", &tok_a).await;
    assert_eq!(list.json().as_array().unwrap().len(), 55);
    // xóa một cái rồi tạo lại được
    let first = get(&e.app, "/v1/themes", &tok_a).await.json()[5]["id"].as_str().unwrap().to_string();
    let d = call(&e.app, Method::DELETE, &format!("/v1/themes/personal/{first}"), Some(&tok_a), None, None).await;
    assert_eq!(d.status, StatusCode::NO_CONTENT);
    create_theme(&e, &tok_a, "t50", recipe).await;
}

#[tokio::test]
async fn others_cannot_see_edit_delete_or_use_a_theme() {
    let e = env(&[], false).await;
    let (tok_a, _uid_a) = user_session(&e, "a@example.com").await;
    let (tok_b, uid_b) = user_session(&e, "b@example.com").await;
    let mine = create_theme(&e, &tok_a, "Riêng", json!({"tone": {"contrast": 9}})).await;
    let id = mine["id"].as_str().unwrap().to_string();
    let list_b = get(&e.app, "/v1/themes", &tok_b).await.json();
    assert!(list_b.as_array().unwrap().iter().all(|i| i["id"] != id.as_str()));
    let r = put_theme(&e, &tok_b, &id, json!({"name": "Trộm"})).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let d = call(&e.app, Method::DELETE, &format!("/v1/themes/personal/{id}"), Some(&tok_b), None, None).await;
    assert_eq!(d.status, StatusCode::NOT_FOUND);
    // B không xem trước và không auto-edit bằng chủ đề của A
    let img_b = seed(&e, &uid_b, true, None).await;
    let p = get(&e.app, &format!("/v1/images/{img_b}/theme-preview/{id}?size=160"), &tok_b).await;
    assert_eq!(p.status, StatusCode::NOT_FOUND);
    assert_eq!(err_code(&p), "THEME_NOT_FOUND");
    let a = call(&e.app, Method::POST, &format!("/v1/images/{img_b}/auto-edit"), Some(&tok_b), Some(json!({"theme_id": id})), None).await;
    assert_eq!(a.status, StatusCode::NOT_FOUND);
    assert_eq!(err_code(&a), "THEME_NOT_FOUND");
    // chủ đề vẫn còn của A
    assert!(get(&e.app, "/v1/themes", &tok_a).await.json().as_array().unwrap().iter().any(|i| i["id"] == id.as_str()));
}

#[tokio::test]
async fn builtin_ids_are_read_only() {
    let e = env(&[], false).await;
    let (tok, _) = user_session(&e, "a@example.com").await;
    let r = put_theme(&e, &tok, "neutral-muse", json!({"name": "Đổi"})).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let d = call(&e.app, Method::DELETE, "/v1/themes/personal/neutral-muse", Some(&tok), None, None).await;
    assert_eq!(d.status, StatusCode::NOT_FOUND);
    assert_eq!(get(&e.app, "/v1/themes", &tok).await.json().as_array().unwrap().len(), 5);
}

#[tokio::test]
async fn saving_drops_exposure_and_layers() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let c = create_theme(&e, &tok, "Lọc", json!(serde_json::from_str::<Value>(RECIPE_LAYERED).unwrap())).await;
    assert_eq!(c["dropped"], json!(["base", "layers"]));
    let row = e.state.store.get_personal_theme(&uid, c["id"].as_str().unwrap()).await.unwrap().unwrap();
    assert!(!row.recipe_json.contains("layers"));
    let stored = Recipe::from_json(&row.recipe_json).unwrap();
    assert_eq!(stored.base, Base::default());
    assert_eq!(stored.tone.contrast, 8.0, "phần toàn cục được giữ");
}

#[tokio::test]
async fn bad_recipe_is_rejected_and_out_of_range_is_clamped() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let bad = call(&e.app, Method::POST, "/v1/themes/personal", Some(&tok), Some(json!({"name": "x", "recipe": {"tone": {"contrast": "x"}}})), None).await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(err_code(&bad), "RECIPE_INVALID");
    let c = create_theme(&e, &tok, "Kẹp", json!({"tone": {"contrast": 500}})).await;
    let row = e.state.store.get_personal_theme(&uid, c["id"].as_str().unwrap()).await.unwrap().unwrap();
    assert_eq!(Recipe::from_json(&row.recipe_json).unwrap().tone.contrast, 100.0);
    let empty = put_theme(&e, &tok, c["id"].as_str().unwrap(), json!({})).await;
    assert_eq!(empty.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(err_code(&empty), "THEME_UPDATE_EMPTY");
}

#[tokio::test]
async fn a_personal_theme_previews_and_the_version_changes_the_key() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let id_img = seed(&e, &uid, true, None).await;
    let c = create_theme(&e, &tok, "Xem trước", json!({"tone": {"contrast": 15}})).await;
    let tid = c["id"].as_str().unwrap().to_string();
    let r = get(&e.app, &format!("/v1/images/{id_img}/theme-preview/{tid}?size=160"), &tok).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.headers[header::CONTENT_TYPE], "image/jpeg");
    assert_eq!(cache_files(&e, &uid, &id_img), vec![format!("theme-{tid}-v1-160.jpg")]);
    let etag1 = r.headers[header::ETAG].to_str().unwrap().to_string();
    let put = put_theme(&e, &tok, &tid, json!({"recipe": {"tone": {"contrast": 25}}})).await;
    assert_eq!(put.json()["version"], 2);
    let r2 = get(&e.app, &format!("/v1/images/{id_img}/theme-preview/{tid}?size=160"), &tok).await;
    assert_eq!(r2.status, StatusCode::OK);
    assert!(cache_files(&e, &uid, &id_img).contains(&format!("theme-{tid}-v2-160.jpg")));
    assert_ne!(r2.headers[header::ETAG].to_str().unwrap(), etag1);
}

#[tokio::test]
async fn auto_edit_accepts_a_personal_theme() {
    let e = env(&[], true).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let img = seed(&e, &uid, true, None).await;
    let c = create_theme(&e, &tok, "Tự động", json!({"tone": {"contrast": 10}})).await;
    let tid = c["id"].as_str().unwrap().to_string();
    let r = call(&e.app, Method::POST, &format!("/v1/images/{img}/auto-edit"), Some(&tok), Some(json!({"theme_id": tid})), None).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{}", String::from_utf8_lossy(&r.bytes));
    assert_eq!(r.json()["theme_id"], tid.as_str());
    assert_eq!(r.json()["theme_version"], 1);
    let job = r.json()["job_id"].as_str().unwrap().to_string();
    let j = get(&e.app, &format!("/v1/jobs/{job}"), &tok).await;
    assert_eq!(j.json()["status"], "queued");
}

#[tokio::test]
async fn deleting_a_theme_keeps_the_images_recipe() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let img = seed(&e, &uid, true, None).await;
    let c = create_theme(&e, &tok, "Sẽ xóa", json!({"tone": {"contrast": 10}})).await;
    let tid = c["id"].as_str().unwrap().to_string();
    let now = "2026-01-02T00:00:00Z";
    let text = serde_json::to_string(&Recipe::from_json(RECIPE_A).unwrap()).unwrap();
    e.state.store.put_revision(&uid, &img, 0, &text, 1, Some(&tid), Some(1), "auto", None, now).await.unwrap();
    let before = get(&e.app, &format!("/v1/images/{img}/recipe"), &tok).await.json();
    assert_eq!(before["theme"], json!({"id": tid, "version": 1}));
    let d = call(&e.app, Method::DELETE, &format!("/v1/themes/personal/{tid}"), Some(&tok), None, None).await;
    assert_eq!(d.status, StatusCode::NO_CONTENT);
    let after = get(&e.app, &format!("/v1/images/{img}/recipe"), &tok).await.json();
    assert_eq!(after, before, "Recipe và tham chiếu chủ đề của ảnh không đổi");
}

#[tokio::test]
async fn resolve_theme_prefers_builtin_and_ignores_unknown_prefixes() {
    let e = env(&[], false).await;
    let (_tok, uid) = user_session(&e, "a@example.com").await;
    let st = &e.state;
    assert!(edp_api::themes::resolve_theme(st, &uid, "neutral-muse").await.ok().flatten().is_some());
    assert!(edp_api::themes::resolve_theme(st, &uid, "my-khongco").await.ok().flatten().is_none());
    assert!(edp_api::themes::resolve_theme(st, &uid, "khac").await.ok().flatten().is_none());
}

#[tokio::test]
async fn exposure_offset_round_trips_and_bumps_version_only_on_change() {
    let e = env(&[], false).await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    // mặc định 0; tạo với 0,35
    let d = create_theme(&e, &tok, "Mặc định", json!({"tone": {"contrast": 4}})).await;
    assert_eq!(d["exposure_offset"].as_f64(), Some(0.0));
    let c = call(&e.app, Method::POST, "/v1/themes/personal", Some(&tok), Some(json!({"name": "Sáng", "recipe": {"tone": {"contrast": 4}}, "exposure_offset": 0.35})), None).await;
    assert_eq!(c.status, StatusCode::CREATED, "{}", String::from_utf8_lossy(&c.bytes));
    let c = c.json();
    assert_eq!(c["exposure_offset"].as_f64(), Some(0.35));
    let id = c["id"].as_str().unwrap().to_string();
    let list = get(&e.app, "/v1/themes", &tok).await.json();
    let row = list.as_array().unwrap().iter().find(|i| i["id"] == id.as_str()).unwrap();
    assert_eq!(row["exposure_offset"].as_f64(), Some(0.35));
    // chỉ đổi offset: version tăng, tên giữ
    let r = put_theme(&e, &tok, &id, json!({"exposure_offset": -0.5})).await.json();
    assert_eq!(r["version"], 2);
    assert_eq!(r["name"]["vi"], "Sáng");
    assert_eq!(r["exposure_offset"].as_f64(), Some(-0.5));
    // chỉ đổi tên: version không tăng, offset giữ
    let r = put_theme(&e, &tok, &id, json!({"name": "Sáng hơn"})).await.json();
    assert_eq!(r["version"], 2);
    assert_eq!(r["exposure_offset"].as_f64(), Some(-0.5));
    // chỉ đổi recipe: offset giữ
    let r = put_theme(&e, &tok, &id, json!({"recipe": {"tone": {"contrast": 9}}})).await.json();
    assert_eq!(r["version"], 3);
    assert_eq!(r["exposure_offset"].as_f64(), Some(-0.5));
    let row = e.state.store.get_personal_theme(&uid, &id).await.unwrap().unwrap();
    assert_eq!(row.exposure_offset, -0.5);
    // chủ đề có offset 0,3 dựng được và mang offset vào normalize (xem trước và auto-edit dùng cùng đường này)
    let t = edp_api::themes::resolve_theme(&e.state, &uid, &id).await.unwrap().unwrap();
    assert_eq!(t.normalize.exposure_offset, -0.5);
}

#[tokio::test]
async fn exposure_offset_out_of_range_is_rejected() {
    let e = env(&[], false).await;
    let (tok, _) = user_session(&e, "a@example.com").await;
    for v in [2.5, -2.5] {
        let r = call(&e.app, Method::POST, "/v1/themes/personal", Some(&tok), Some(json!({"name": format!("x{v}"), "recipe": {}, "exposure_offset": v})), None).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(err_code(&r), "THEME_OFFSET_INVALID");
    }
    let c = create_theme(&e, &tok, "Đúng", json!({})).await;
    let id = c["id"].as_str().unwrap().to_string();
    let r = put_theme(&e, &tok, &id, json!({"exposure_offset": 3})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(err_code(&r), "THEME_OFFSET_INVALID");
}

async fn match_of(e: &Env, tok: &str, description: &str) -> Resp {
    call(&e.app, Method::POST, "/v1/themes/match", Some(tok), Some(json!({"description": description})), None).await
}

/// GĐ1d7c: dò chủ đề có sẵn hoặc của chính người dùng trước khi tạo mới; chạy được khi chưa cấu hình mô hình ngôn ngữ.
#[tokio::test]
async fn match_finds_builtin_and_own_themes_without_a_model() {
    let e = env(&[], false).await;
    let (tok, _) = user_session(&e, "a@example.com").await;
    let r = match_of(&e, &tok, "nắng chiều vàng ấm").await;
    assert_eq!(r.status, StatusCode::OK);
    let m = r.json()["match"].clone();
    assert_eq!(m["id"], "warm-film");
    assert_eq!(m["kind"], "builtin");
    assert_eq!(m["covered"], m["total"]);
    // mô tả riêng: không khớp, để bước tạo mới lo
    assert!(match_of(&e, &tok, "black and white high contrast").await.json()["match"].is_null());
    // chủ đề cá nhân khớp theo tên, và chỉ thấy của chính mình
    let c = create_theme(&e, &tok, "Cà phê sáng", json!({"tone": {"contrast": 5}})).await;
    assert_eq!(match_of(&e, &tok, "cà phê sáng").await.json()["match"]["id"], c["id"]);
    let (tok2, _) = user_session(&e, "b@example.com").await;
    assert!(match_of(&e, &tok2, "cà phê sáng").await.json()["match"].is_null());
    // đầu vào sai và chưa đăng nhập
    let bad = match_of(&e, &tok, "   ").await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(err_code(&bad), "DESCRIPTION_INVALID");
    let anon = call(&e.app, Method::POST, "/v1/themes/match", None, Some(json!({"description": "warm"})), None).await;
    assert_eq!(anon.status, StatusCode::UNAUTHORIZED);
}
