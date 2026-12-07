//! GĐ1d5c: chủ đề, job auto-edit và Recipe có revision. Dùng RAW thật (`EDP_RAW_SAMPLES`, chỉ tệp trong `manifest.csv`), `edp-raw-cli` thật
//! (`EDP_RAW_CLI`) và mô hình thật (`models/selfie_multiclass_256x256.onnx` của dự án). Thiếu thì test HỎNG (không bỏ qua im lặng).
//! Không mở ảnh; chỉ đọc số, kích thước và tiêu đề tệp. Thông điệp panic không chứa tên tệp RAW.
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::store_images::IngestDone;
use edp_api::{admin, queue, router, AppState, Config, Store};
use edp_core::ImageBuf;
use edp_mask::SkinModel;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tower::ServiceExt;

const PW: &str = "mat-khau-manh-123";

fn samples_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("EDP_RAW_SAMPLES").expect("đặt EDP_RAW_SAMPLES"))
}

fn raw_cli() -> PathBuf {
    PathBuf::from(std::env::var_os("EDP_RAW_CLI").expect("đặt EDP_RAW_CLI"))
}

fn model_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models").join(edp_api::autoedit::MODEL_FILE)
}

fn skin() -> Arc<SkinModel> {
    static SKIN: OnceLock<Arc<SkinModel>> = OnceLock::new();
    SKIN.get_or_init(|| Arc::new(SkinModel::load(&model_path()).expect("nạp mô hình mặt nạ"))).clone()
}

/// Các tệp RAW trong `manifest.csv`, sắp theo kích thước tăng dần.
fn samples() -> Vec<PathBuf> {
    let dir = samples_dir();
    let manifest = std::fs::read_to_string(dir.join("manifest.csv")).expect("thiếu manifest.csv");
    let mut v: Vec<PathBuf> = manifest.lines().skip(1).filter_map(|l| l.split(',').next()).map(|f| dir.join(f.trim())).filter(|p| p.is_file()).collect();
    assert!(v.len() >= 3, "cần ít nhất 3 mẫu trong manifest.csv");
    v.sort_by_key(|p| std::fs::metadata(p).unwrap().len());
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

async fn env(extra: &[(&str, String)], workers: bool) -> Env {
    let dir = std::env::temp_dir().join(format!("edp-autoedit-test-{}", rnd()));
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
    if workers {
        queue::spawn_workers(&state);
    }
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

async fn user_session(e: &Env, email: &str) -> String {
    admin::create_or_update_admin(&e.state.store, "admin@example.com", PW, e.state.now()).await.unwrap();
    let a = json_call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": "admin@example.com", "password": PW}))).await;
    let atok = token_of(&a);
    let c = post(&e.app, "/v1/admin/users", &atok, json!({"email": email, "temp_password": PW})).await;
    assert_eq!(c.status, StatusCode::CREATED);
    let l = json_call(&e.app, Method::POST, "/v1/auth/login", None, Some(json!({"email": email, "password": PW}))).await;
    let tok = token_of(&l);
    let p = post(&e.app, "/v1/auth/password", &tok, json!({"current": PW, "new": format!("{PW}-moi")})).await;
    assert_eq!(p.status, StatusCode::NO_CONTENT);
    tok
}

fn read(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap()
}

/// Tải một RAW lên, trả `image_id` (chưa chờ).
async fn upload_one(e: &Env, tok: &str, path: &Path) -> String {
    let r = upload(&e.app, tok, &[("a.nef", read(path))]).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    r.json()["items"][0]["image"]["id"].as_str().expect("tệp được nhận").to_string()
}

async fn wait_image(e: &Env, tok: &str, id: &str, want: &str, secs: u64) {
    let start = Instant::now();
    loop {
        let v = get(&e.app, &format!("/v1/images/{id}"), tok).await.json();
        if v["status"] == want {
            return;
        }
        assert!(!(v["status"] == "failed" && want != "failed"), "ảnh bị lỗi khi chờ {want}: {}", v["error"]);
        assert!(start.elapsed() < Duration::from_secs(secs), "quá {secs} giây chờ {want}");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn ingest_one(e: &Env, tok: &str, path: &Path) -> String {
    let id = upload_one(e, tok, path).await;
    wait_image(e, tok, &id, "ready", 240).await;
    id
}

async fn wait_job(e: &Env, tok: &str, job: &str, secs: u64) -> Value {
    let start = Instant::now();
    loop {
        let j = get(&e.app, &format!("/v1/jobs/{job}"), tok).await.json();
        match j["status"].as_str() {
            Some("done") => return j,
            Some("failed") => panic!("job lỗi: {} {}", j["error_code"], j["result"]["message"]),
            _ => {}
        }
        assert!(start.elapsed() < Duration::from_secs(secs), "quá {secs} giây chờ job, trạng thái {}", j["status"]);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Auto-edit và chờ xong; trả (job_id, job).
async fn auto_edit_done(e: &Env, tok: &str, image: &str, theme: &str, force: bool) -> (String, Value) {
    let r = post(&e.app, &format!("/v1/images/{image}/auto-edit"), tok, json!({"theme_id": theme, "force": force})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{}", String::from_utf8_lossy(&r.bytes));
    let job = r.json()["job_id"].as_str().unwrap().to_string();
    let j = wait_job(e, tok, &job, 240).await;
    (job, j)
}

fn count_raw_cli() -> usize {
    let out = std::process::Command::new("tasklist").args(["/FI", "IMAGENAME eq edp-raw-cli.exe", "/NH"]).output().unwrap();
    String::from_utf8_lossy(&out.stdout).matches("edp-raw-cli.exe").count()
}

fn walk_files(dir: &Path) -> usize {
    let mut n = 0;
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            n += if p.is_dir() { walk_files(&p) } else { 1 };
        }
    }
    n
}

/// Tính độc lập: giải mã bằng `edp-raw`, rồi `auto_edit_with_subject` như `edp-auto`. Trả (Recipe dạng JSON, `exposure_ev`, số luật đã áp).
fn independent(path: &Path, theme_id: &str, scratch: &Path) -> (Value, f64, usize) {
    let out = scratch.join(format!("ind-{}", rnd()));
    std::fs::create_dir_all(&out).unwrap();
    let limits = edp_raw::Limits { timeout: Duration::from_secs(600), max_memory: None };
    let iso = edp_raw::decode_isolated(&raw_cli(), path, &out, &edp_raw::DecodeOptions::default(), &limits).unwrap();
    let data: Vec<f32> = std::fs::read(&iso.f32_path).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let img = ImageBuf::new(iso.info.width, iso.info.height, data).unwrap();
    let theme = edp_theme::builtin_themes().unwrap().into_iter().find(|t| t.id == theme_id).unwrap();
    let skin = skin();
    // GĐ1d17: như autoedit.rs: chỉnh thích ứng đo trên bản 512 px của ảnh đầy đủ
    let small = edp_engine::reference::shrink_for_measure(&img, edp_engine::reference::MEASURE_LONG_EDGE);
    let long = img.width.max(img.height);
    let (tr, _) = edp_theme::auto_edit_adaptive(
        &img,
        &theme,
        |i, ev| skin.estimate_masks(i, ev).map(|(e, m)| (e.skin_fraction, m)).map_err(|e| e.to_string()),
        |r, m| edp_engine::reference::render_for_measure(r, &small, long, m),
    )
    .unwrap();
    let applied = tr.rules.iter().filter(|r| matches!(r.status, edp_theme::RuleStatus::Applied)).count();
    (serde_json::to_value(&tr.recipe).unwrap(), tr.analysis.exposure_ev, applied)
}

// ----- tiêu chí 1: chủ đề -----

#[tokio::test]
async fn themes_list_matches_the_builtin_themes_and_needs_a_session() {
    let e = env(&[], false).await;
    let tok = user_session(&e, "an@example.com").await;
    let r = get(&e.app, "/v1/themes", &tok).await;
    assert_eq!(r.status, StatusCode::OK);
    let items = r.json();
    let items = items.as_array().unwrap();
    let builtin = edp_theme::builtin_themes().unwrap();
    assert_eq!(items.len(), 5);
    assert_eq!(items.len(), builtin.len());
    for (item, t) in items.iter().zip(&builtin) {
        assert_eq!(item["id"], t.id.as_str());
        assert_eq!(item["version"].as_u64().unwrap(), t.version as u64);
        assert_eq!(item["name"]["en"], t.name.en.as_str());
        assert_eq!(item["name"]["vi"], t.name.vi.as_str());
        assert!(!item["name"]["en"].as_str().unwrap().is_empty() && !item["name"]["vi"].as_str().unwrap().is_empty());
    }
    let anon = send(&e.app, Request::builder().uri("/v1/themes").body(Body::empty()).unwrap()).await;
    assert_eq!(anon.status, StatusCode::UNAUTHORIZED);
}

// ----- tiêu chí 2, 5: Recipe của job bằng đúng tính toán độc lập; thumbnail đổi -----

#[tokio::test]
async fn auto_edit_recipe_equals_an_independent_computation_and_the_thumbnail_changes() {
    let all = samples();
    let e = env(&[], true).await;
    let tok = user_session(&e, "an@example.com").await;
    for (path, theme) in [(&all[0], "neutral-muse"), (&all[1], "studio-pro")] {
        let id = ingest_one(&e, &tok, path).await;
        let before = get(&e.app, &format!("/v1/images/{id}/thumbnail"), &tok).await;
        assert_eq!(before.status, StatusCode::OK);
        let img0 = get(&e.app, &format!("/v1/images/{id}"), &tok).await.json();
        assert_eq!((img0["revision"].as_i64(), img0["theme"].is_null()), (Some(0), true), "chưa có Recipe: revision 0, không có chủ đề");

        let (_, job) = auto_edit_done(&e, &tok, &id, theme, false).await;
        let rec = get(&e.app, &format!("/v1/images/{id}/recipe"), &tok).await.json();
        assert_eq!(rec["revision"], 1);
        assert_eq!(rec["label"], "auto");
        let tver = edp_theme::builtin_themes().unwrap().into_iter().find(|t| t.id == theme).unwrap().version;
        assert_eq!(rec["theme"], json!({"id": theme, "version": tver}), "AC-FR-010-01: ghi chủ đề và phiên bản đã dùng");

        let (want, want_ev, want_applied) = independent(path, theme, &e.dir);
        assert_eq!(rec["recipe"], want, "Recipe của job phải bằng Recipe tính độc lập, từng trường");
        let report = &job["result"];
        assert_eq!(report["analysis"]["exposure_ev"].as_f64().unwrap(), want_ev);
        assert_eq!(report["rules"].as_array().unwrap().iter().filter(|r| r["status"] == "applied").count(), want_applied);
        assert_eq!(report["revision"], 1);
        assert!(report["peak_memory_bytes"].as_u64().unwrap() > 0 && !report.to_string().contains("users"), "báo cáo có số đo, không có đường dẫn");

        let after = get(&e.app, &format!("/v1/images/{id}/thumbnail"), &tok).await;
        assert_eq!(after.status, StatusCode::OK);
        assert_eq!((&after.bytes[..4], &after.bytes[8..12]), (&b"RIFF"[..], &b"WEBP"[..]));
        assert_ne!(before.bytes, after.bytes, "thumbnail được tạo lại theo Recipe");
        assert_eq!(report["thumbnail"], "regenerated");
        let img1 = get(&e.app, &format!("/v1/images/{id}"), &tok).await.json();
        assert_eq!((img1["revision"].as_i64(), &img1["theme"]), (Some(1), &json!({"id": theme, "version": tver})));
        assert_eq!(img1["status"], "ready", "ảnh vẫn ready sau auto-edit");
    }
}

// ----- tiêu chí 3, 4: FR-012, revision, xung đột, kẹp, khôi phục -----

#[tokio::test]
async fn revisions_conflicts_fr012_restore_and_clamping() {
    let all = samples();
    let e = env(&[], true).await;
    let tok = user_session(&e, "an@example.com").await;
    let id = ingest_one(&e, &tok, &all[0]).await;
    let uri = format!("/v1/images/{id}/recipe");
    // chưa có Recipe
    let none = get(&e.app, &uri, &tok).await.json();
    assert_eq!((none["revision"].as_i64(), none["label"].is_null()), (Some(0), true));
    assert_eq!(get(&e.app, &format!("{uri}?revision=0"), &tok).await.json()["revision"], 0);
    assert_eq!(get(&e.app, &format!("{uri}?revision=9"), &tok).await.json()["code"], "REVISION_NOT_FOUND");

    auto_edit_done(&e, &tok, &id, "neutral-muse", false).await; // revision 1, auto
    let r1 = get(&e.app, &uri, &tok).await.json()["recipe"].clone();

    // PUT hợp lệ: kẹp giá trị ngoài biên và báo `clamped`
    let mut over = r1.clone();
    over["tone"]["contrast"] = json!(500);
    let ok = put(&e.app, &uri, &tok, json!({"base_revision": 1, "recipe": over})).await;
    assert_eq!(ok.status, StatusCode::OK, "{}", String::from_utf8_lossy(&ok.bytes));
    let body = ok.json();
    assert_eq!(body["revision"], 2);
    assert_eq!(body["recipe"]["tone"]["contrast"], 100.0);
    assert!(body["clamped"].as_array().unwrap().iter().any(|c| c["path"] == "tone.contrast" && c["before"] == 500.0 && c["after"] == 100.0), "{}", body["clamped"]);
    let got = get(&e.app, &uri, &tok).await.json();
    assert_eq!((got["revision"].as_i64(), got["label"].as_str()), (Some(2), Some("manual")));

    // xung đột: base cũ
    let stale = put(&e.app, &uri, &tok, json!({"base_revision": 1, "recipe": r1})).await;
    assert_eq!(stale.status, StatusCode::CONFLICT);
    let sj = stale.json();
    assert_eq!(sj["code"], "REVISION_CONFLICT");
    assert_eq!(sj["current"]["revision"], 2, "kèm bản mới nhất");
    assert_eq!(sj["current"]["recipe"]["tone"]["contrast"], 100.0);

    // hai PUT đồng thời cùng base: chỉ một thành công
    let (a, b) = tokio::join!(
        put(&e.app, &uri, &tok, json!({"base_revision": 2, "recipe": got["recipe"].clone()})),
        put(&e.app, &uri, &tok, json!({"base_revision": 2, "recipe": got["recipe"].clone()}))
    );
    let mut codes = [a.status.as_u16(), b.status.as_u16()];
    codes.sort();
    assert_eq!(codes, [200, 409], "đúng một PUT thắng");
    assert_eq!(get(&e.app, &uri, &tok).await.json()["revision"], 3);

    // Recipe sai
    for bad in [json!({"version": 7}), json!({"tone": "x"}), json!([1, 2])] {
        let r = put(&e.app, &uri, &tok, json!({"base_revision": 3, "recipe": bad})).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(r.json()["code"], "RECIPE_INVALID");
    }
    assert_eq!(put(&e.app, &uri, &tok, json!({"base_revision": -1, "recipe": {}})).await.status, StatusCode::UNPROCESSABLE_ENTITY);

    // FR-012: revision mới nhất là `manual` thì auto-edit không force bị chặn
    let warn = post(&e.app, &format!("/v1/images/{id}/auto-edit"), &tok, json!({"theme_id": "dreamy-muse"})).await;
    assert_eq!(warn.status, StatusCode::CONFLICT);
    assert_eq!(warn.json()["code"], "RECIPE_HAS_MANUAL_EDITS");
    assert_eq!(warn.json()["current_revision"], 3);
    // force: áp, mọi revision cũ còn nguyên
    auto_edit_done(&e, &tok, &id, "dreamy-muse", true).await; // revision 4, auto
    let h = get(&e.app, &format!("/v1/images/{id}/recipe/history"), &tok).await.json();
    let labels: Vec<&str> = h.as_array().unwrap().iter().map(|x| x["label"].as_str().unwrap()).collect();
    assert_eq!(labels, ["auto", "manual", "manual", "auto"], "mới nhất trước, đủ 4 revision: {h}");
    assert_eq!(h[0]["theme_id"], "dreamy-muse");
    // revision mới nhất là `auto`: áp lại không bị cảnh báo
    auto_edit_done(&e, &tok, &id, "elegant", false).await; // revision 5, auto

    // khôi phục revision 2: tạo revision mới 6, không phá lịch sử
    let stale_restore = post(&e.app, &format!("{uri}/restore"), &tok, json!({"revision": 2, "base_revision": 4})).await;
    assert_eq!(stale_restore.status, StatusCode::CONFLICT);
    assert_eq!(post(&e.app, &format!("{uri}/restore"), &tok, json!({"revision": 99, "base_revision": 5})).await.json()["code"], "REVISION_NOT_FOUND");
    let rs = post(&e.app, &format!("{uri}/restore"), &tok, json!({"revision": 2, "base_revision": 5})).await;
    assert_eq!(rs.status, StatusCode::OK, "{}", String::from_utf8_lossy(&rs.bytes));
    assert_eq!(rs.json()["revision"], 6);
    let now = get(&e.app, &uri, &tok).await.json();
    assert_eq!((now["revision"].as_i64(), now["label"].as_str()), (Some(6), Some("restore:2")));
    let rev2 = get(&e.app, &format!("{uri}?revision=2"), &tok).await.json();
    assert_eq!(now["recipe"], rev2["recipe"], "nội dung bằng revision 2");
    assert_eq!(get(&e.app, &format!("/v1/images/{id}/recipe/history"), &tok).await.json().as_array().unwrap().len(), 6);
    let img = get(&e.app, &format!("/v1/images/{id}"), &tok).await.json();
    assert_eq!(img["revision"], 6);
}

// ----- tiêu chí 8: một job mỗi ảnh; ảnh chưa ready; chủ đề lạ -----

#[tokio::test]
async fn one_auto_edit_per_image_and_request_checks() {
    let all = samples();
    let e = env(&[], true).await;
    let tok = user_session(&e, "an@example.com").await;
    let id = ingest_one(&e, &tok, &all[0]).await;
    let uri = format!("/v1/images/{id}/auto-edit");
    assert_eq!(post(&e.app, &uri, &tok, json!({"theme_id": "khong-co"})).await.json()["code"], "THEME_NOT_FOUND");
    let first = post(&e.app, &uri, &tok, json!({"theme_id": "warm-film"})).await;
    assert_eq!(first.status, StatusCode::ACCEPTED);
    let second = post(&e.app, &uri, &tok, json!({"theme_id": "elegant"})).await;
    assert_eq!(second.status, StatusCode::CONFLICT);
    assert_eq!(second.json()["code"], "AUTO_EDIT_IN_PROGRESS");
    // ảnh chưa ready
    let other = upload_one(&e, &tok, &all[1]).await;
    let early = post(&e.app, &format!("/v1/images/{other}/auto-edit"), &tok, json!({"theme_id": "elegant"})).await;
    assert_eq!((early.status, early.json()["code"].as_str().map(str::to_owned)), (StatusCode::CONFLICT, Some("IMAGE_NOT_READY".to_string())));
    // PUT và restore trên ảnh chưa ready
    let put_early = put(&e.app, &format!("/v1/images/{other}/recipe"), &tok, json!({"base_revision": 0, "recipe": {}})).await;
    assert_eq!(put_early.json()["code"], "IMAGE_NOT_READY");
    // chờ job đầu xong để không để job treo khi kết thúc test
    wait_job(&e, &tok, first.json()["job_id"].as_str().unwrap(), 240).await;
    wait_image(&e, &tok, &other, "ready", 240).await;
}

// ----- tiêu chí 6: cô lập -----

#[tokio::test]
async fn other_users_see_404_for_recipes_history_restore_auto_edit_and_jobs() {
    let all = samples();
    let e = env(&[], false).await; // không cần worker: chỉ cần bản ghi ảnh
    let a = user_session(&e, "an@example.com").await;
    let b = user_session(&e, "binh@example.com").await;
    let id = upload_one(&e, &a, &all[0]).await;
    for (m, uri, body) in [
        (Method::GET, format!("/v1/images/{id}/recipe"), None),
        (Method::GET, format!("/v1/images/{id}/recipe/history"), None),
        (Method::PUT, format!("/v1/images/{id}/recipe"), Some(json!({"base_revision": 0, "recipe": {}}))),
        (Method::POST, format!("/v1/images/{id}/recipe/restore"), Some(json!({"revision": 1, "base_revision": 0}))),
        (Method::POST, format!("/v1/images/{id}/auto-edit"), Some(json!({"theme_id": "elegant"}))),
    ] {
        let r = json_call(&e.app, m.clone(), &uri, Some(&b), body).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{m} {uri}");
        assert_eq!(r.json()["code"], "NOT_FOUND");
    }
    // người chủ vẫn thấy; chưa đăng nhập 401
    assert_eq!(get(&e.app, &format!("/v1/images/{id}/recipe"), &a).await.status, StatusCode::OK);
    let anon = send(&e.app, Request::builder().uri(format!("/v1/images/{id}/recipe")).body(Body::empty()).unwrap()).await;
    assert_eq!(anon.status, StatusCode::UNAUTHORIZED);
    // ảnh chưa ready: chủ cũng không auto-edit được
    let early = post(&e.app, &format!("/v1/images/{id}/auto-edit"), &a, json!({"theme_id": "elegant"})).await;
    assert_eq!(early.json()["code"], "IMAGE_NOT_READY");
}

// ----- tiêu chí 7: xóa khi auto-edit đang chạy -----

#[tokio::test]
async fn delete_cancels_a_running_auto_edit_and_removes_everything() {
    let all = samples();
    let e = env(&[], true).await;
    let tok = user_session(&e, "an@example.com").await;
    let id = ingest_one(&e, &tok, &all[0]).await;
    let before = count_raw_cli();
    let r = post(&e.app, &format!("/v1/images/{id}/auto-edit"), &tok, json!({"theme_id": "neutral-muse"})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let job = r.json()["job_id"].as_str().unwrap().to_string();
    let start = Instant::now();
    while get(&e.app, &format!("/v1/jobs/{job}"), &tok).await.json()["status"] != "running" {
        assert!(start.elapsed() < Duration::from_secs(30), "job không chuyển sang running");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    tokio::time::sleep(Duration::from_millis(700)).await; // để tiến trình giải mã chạy thật
    let t = Instant::now();
    let d = json_call(&e.app, Method::DELETE, &format!("/v1/images/{id}"), Some(&tok), None).await;
    assert_eq!(d.status, StatusCode::NO_CONTENT);
    assert!(t.elapsed() < Duration::from_secs(10), "hủy phải nhanh, mất {:?}", t.elapsed());
    assert_eq!(get(&e.app, &format!("/v1/images/{id}"), &tok).await.status, StatusCode::NOT_FOUND);
    assert_eq!(get(&e.app, &format!("/v1/images/{id}/recipe"), &tok).await.status, StatusCode::NOT_FOUND);
    let t = Instant::now();
    while count_raw_cli() > before && t.elapsed() < Duration::from_secs(5) {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(count_raw_cli() <= before, "tiến trình edp-raw-cli vẫn còn sau khi hủy");
    assert_eq!(walk_files(&e.dir.join("users")), 0, "không còn tệp của ảnh");
    assert_eq!(std::fs::read_dir(e.dir.join("tmp")).map(|r| r.count()).unwrap_or(0), 0, "tmp/ trống");
    // không còn revision nào mồ côi (khóa ngoại xóa theo)
    assert!(e.state.store.latest_revision(&id).await.unwrap().is_none());
}

// ----- tiêu chí 9: khởi động lại giữa chừng -----

#[tokio::test]
async fn a_running_auto_edit_job_is_requeued_after_a_restart_and_finishes() {
    let all = samples();
    let e = env(&[], false).await; // chưa chạy worker
    let tok = user_session(&e, "an@example.com").await;
    let id = upload_one(&e, &tok, &all[0]).await;
    // đánh dấu ảnh ready mà không chạy ingest thật (auto-edit chỉ cần RAW gốc)
    let c = e.state.store.claim_job("2026-01-01T00:00:00Z").await.unwrap().expect("job ingest");
    assert_eq!((c.image_id.as_str(), c.kind.as_str()), (id.as_str(), "ingest"));
    e.state.store.finish_ingest_ok(&c.job_id, &id, &IngestDone { make: "X", model: "Y", width: 10, height: 10, libraw_version: "0", result_json: "{}" }, "2026-01-01T00:00:01Z").await.unwrap();
    let r = post(&e.app, &format!("/v1/images/{id}/auto-edit"), &tok, json!({"theme_id": "elegant"})).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let job = r.json()["job_id"].as_str().unwrap().to_string();
    // giả lập "đang chạy thì máy chủ chết"
    let c = e.state.store.claim_job("2026-01-01T00:00:02Z").await.unwrap().expect("job auto_edit");
    assert_eq!((c.job_id.as_str(), c.kind.as_str()), (job.as_str(), "auto_edit"));
    assert_eq!(get(&e.app, &format!("/v1/images/{id}"), &tok).await.json()["status"], "ready", "auto_edit không đổi trạng thái ảnh");
    assert_eq!(get(&e.app, &format!("/v1/jobs/{job}"), &tok).await.json()["status"], "running");
    assert_eq!(queue::recover(&e.state).await.unwrap(), 1);
    assert_eq!(get(&e.app, &format!("/v1/jobs/{job}"), &tok).await.json()["status"], "queued");
    queue::spawn_workers(&e.state);
    let j = wait_job(&e, &tok, &job, 240).await;
    assert_eq!(j["attempt"], 2, "attempt tăng sau khi chạy lại");
    assert_eq!(get(&e.app, &format!("/v1/images/{id}/recipe"), &tok).await.json()["revision"], 1);
}

// ----- tiêu chí 8: nhóm worker dùng chung cho ingest và auto_edit -----

#[tokio::test]
async fn the_decode_job_cap_is_shared_by_ingest_and_auto_edit() {
    let all = samples();
    let e = env(&[("EDP_MAX_DECODE_JOBS", "1".into())], true).await;
    let tok = user_session(&e, "an@example.com").await;
    let r = upload(&e.app, &tok, &[("a.nef", read(&all[0])), ("b.nef", read(&all[1]))]).await;
    let ids: Vec<String> = r.json()["items"].as_array().unwrap().iter().map(|i| i["image"]["id"].as_str().unwrap().to_string()).collect();
    assert_eq!(ids.len(), 2);
    let (mut max_running, mut asked, start) = (0i64, false, Instant::now());
    loop {
        max_running = max_running.max(e.state.store.count_jobs_with_status("running").await.unwrap());
        if !asked && get(&e.app, &format!("/v1/images/{}", ids[0]), &tok).await.json()["status"] == "ready" {
            let a = post(&e.app, &format!("/v1/images/{}/auto-edit", ids[0]), &tok, json!({"theme_id": "elegant"})).await;
            assert_eq!(a.status, StatusCode::ACCEPTED);
            asked = true;
        }
        if asked && e.state.store.count_jobs_with_status("done").await.unwrap() == 3 {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(900), "quá 900 giây");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(max_running, 1, "tổng job giải mã (ingest và auto_edit) không vượt EDP_MAX_DECODE_JOBS");
}

// ----- tiêu chí 10: mô hình và cấu hình -----

#[test]
fn serve_exits_2_without_the_model_or_with_a_wrong_hash_and_config_defaults() {
    let dir = std::env::temp_dir().join(format!("edp-model-test-{}", rnd()));
    let empty = dir.join("empty");
    let bad = dir.join("bad");
    std::fs::create_dir_all(&empty).unwrap();
    std::fs::create_dir_all(&bad).unwrap();
    let mut model = std::fs::read(model_path()).unwrap();
    model[100] ^= 0xff;
    std::fs::write(bad.join(edp_api::autoedit::MODEL_FILE), &model).unwrap();
    for (name, model_dir) in [("thiếu mô hình", &empty), ("sai băm SHA-256", &bad)] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_edp-api"))
            .arg("serve")
            .env("EDP_MODEL_DIR", model_dir)
            .env("EDP_DATA_DIR", dir.join("data"))
            .env("EDP_RAW_CLI", raw_cli())
            .env("EDP_BIND", "127.0.0.1:0")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        assert!(String::from_utf8_lossy(&out.stderr).contains("mô hình mặt nạ"), "{name}");
    }
    assert!(!dir.join("data").exists(), "thoát trước khi tạo thư mục dữ liệu");
    // tên cũ không còn tác dụng; mặc định của biến mới
    let c = Config::from_lookup(|k| (k == "EDP_MAX_INGEST_JOBS").then(|| "9".to_string())).unwrap();
    assert_eq!(c.max_decode_jobs, 2);
    assert!(c.model_dir.ends_with("models"));
    assert_eq!(Config::from_lookup(|k| (k == "EDP_MODEL_DIR").then(|| "X:\\m".to_string())).unwrap().model_dir, PathBuf::from("X:\\m"));
    assert!(Config::from_lookup(|k| (k == "EDP_MAX_DECODE_JOBS").then(|| "0".to_string())).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
