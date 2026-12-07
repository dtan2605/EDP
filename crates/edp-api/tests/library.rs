//! Test `GET /v1/library` (GĐ1d24, CR-009 mục 2.3–2.5) và trường `batch` ở `GET /v1/images/{id}`.
//! Ảnh nạp thẳng vào cơ sở dữ liệu, không RAW, không GPU, không mô hình.
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use edp_api::store_batches::NewBatch;
use edp_api::store_images::{IngestDone, NewImage};
use edp_api::{admin, router, AppState, Config, Store};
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

async fn env() -> Env {
    let dir = std::env::temp_dir().join(format!("edp-library-test-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(dir.to_string_lossy().into_owned()),
        "EDP_MODEL_DIR" => Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models").to_string_lossy().into_owned()),
        _ => None,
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

async fn call(app: &Router, method: Method, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Resp {
    let mut r = Request::builder().method(method).uri(uri).header("x-edp-request", "1");
    if let Some(c) = cookie {
        r = r.header(header::COOKIE, format!("edp_session={c}"));
    }
    let req = match body {
        Some(b) => r.header(header::CONTENT_TYPE, "application/json").body(Body::from(b.to_string())).unwrap(),
        None => r.body(Body::empty()).unwrap(),
    };
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let cookie = resp.headers().get(header::SET_COOKIE).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes().to_vec();
    Resp { status, cookie, bytes }
}

async fn get(app: &Router, uri: &str, cookie: &str) -> Resp {
    call(app, Method::GET, uri, Some(cookie), None).await
}

fn token_of(r: &Resp) -> String {
    r.cookie.as_ref().expect("có Set-Cookie").split(';').next().unwrap().strip_prefix("edp_session=").unwrap().to_string()
}

/// Tạo người dùng (quản trị tạo, người dùng đổi mật khẩu tạm) và trả (phiên, id).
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
    let id = get(&e.app, "/v1/auth/me", &tok).await.json()["id"].as_str().unwrap().to_string();
    (tok, id)
}

/// Nạp một ảnh `ready` với mốc thời gian cho trước (dùng để kiểm thứ tự nhóm).
async fn seed(e: &Env, user_id: &str, now: &str) -> String {
    let image_id = uuid::Uuid::new_v4().to_string();
    let job_id = uuid::Uuid::new_v4().to_string();
    let stored = format!("{image_id}.nef");
    let new = NewImage { image_id: &image_id, job_id: &job_id, user_id, filename: "p.nef", stored_name: &stored, sha256: "0", size_bytes: 1, now };
    e.state.store.insert_image_with_job(&new, None).await.unwrap();
    e.state.store.finish_ingest_ok(&job_id, &image_id, &IngestDone { make: "X", model: "Y", width: 1600, height: 1000, libraw_version: "0", result_json: "{}" }, now).await.unwrap();
    image_id
}

/// Tạo lô với mốc `created_at` cho trước.
async fn make_batch(e: &Env, user_id: &str, created_at: &str, image_ids: &[String]) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    let b = NewBatch { id: &id, user_id, theme_id: Some("elegant"), theme_version: Some(1), command: None, created_at };
    e.state.store.create_batch(&b, image_ids).await.unwrap();
    id
}

/// Ghi một revision Recipe (nhãn `manual`) để ảnh thành "đã chỉnh".
async fn edit(e: &Env, image_id: &str, now: &str) {
    e.state.store.add_revision(image_id, "{}", 1, Some("elegant"), Some(1), "manual", None, now).await.unwrap();
}

fn items<'a>(v: &'a Value, group: &str) -> &'a Vec<Value> {
    v[group]["items"].as_array().unwrap()
}

fn kinds<'a>(v: &'a Value, group: &str) -> Vec<&'a str> {
    items(v, group).iter().map(|i| i["kind"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn merges_batch_and_lone_image_into_fresh_group() {
    let e = env().await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let i1 = seed(&e, &uid, "2026-01-02T00:00:00Z").await;
    let i2 = seed(&e, &uid, "2026-01-02T00:00:00Z").await;
    let lone = seed(&e, &uid, "2026-01-01T00:00:00Z").await;
    let bid = make_batch(&e, &uid, "2026-01-03T00:00:00Z", &[i1.clone(), i2.clone()]).await;

    let v = get(&e.app, "/v1/library", &tok).await.json();
    assert_eq!(v["edited"]["total_images"], 0);
    assert_eq!(v["edited"]["total_items"], 0);
    assert_eq!(v["edited"]["items"], json!([]));
    assert_eq!(v["fresh"]["total_images"], 3);
    assert_eq!(v["fresh"]["total_items"], 2);
    assert_eq!(kinds(&v, "fresh"), vec!["batch", "image"]);

    // Thẻ lô đứng trước (MAX(created_at) lớn hơn); ảnh đại diện là thành viên id lớn hơn khi hòa thời điểm.
    let b = &items(&v, "fresh")[0];
    assert_eq!(b["batch"]["id"], bid);
    assert_eq!(b["batch"]["total"], 2);
    assert_eq!(b["batch"]["done"], 0);
    assert_eq!(b["batch"]["status"], "queued");
    assert_eq!(b["image_ids"], json!([i1, i2]));
    let rep = b["image"]["id"].as_str().unwrap();
    assert_eq!(rep, if i1 > i2 { i1.as_str() } else { i2.as_str() });

    let lone_item = &items(&v, "fresh")[1];
    assert_eq!(lone_item["image_ids"], json!([lone]));
    assert_eq!(lone_item["batch"], Value::Null);
    // `image` giống hệt `image_json`, không lộ trường nội bộ.
    assert!(lone_item["image"].get("stored_name").is_none());
    assert!(lone_item["image"].get("sha256").is_none());
    assert!(lone_item["image"].get("user_id").is_none());
    assert!(lone_item["image"].get("revision").is_some());
    assert!(lone_item["image"].get("edited_at").is_some());
}

#[tokio::test]
async fn edited_member_moves_whole_batch_and_is_representative() {
    let e = env().await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let i1 = seed(&e, &uid, "2026-01-02T00:00:00Z").await;
    let i2 = seed(&e, &uid, "2026-01-02T00:00:00Z").await;
    let lone = seed(&e, &uid, "2026-01-02T00:00:00Z").await;
    let bid = make_batch(&e, &uid, "2026-01-03T00:00:00Z", &[i1.clone(), i2.clone()]).await;
    edit(&e, &i1, "2026-01-05T00:00:00Z").await;

    let v = get(&e.app, "/v1/library", &tok).await.json();
    // Cả lô sang nhóm Đang chỉnh; ảnh đại diện là ảnh đã chỉnh.
    assert_eq!(v["edited"]["total_items"], 1);
    assert_eq!(v["edited"]["total_images"], 2);
    assert_eq!(v["fresh"]["total_items"], 1);
    assert_eq!(v["fresh"]["total_images"], 1);
    let b = &items(&v, "edited")[0];
    assert_eq!(b["kind"], "batch");
    assert_eq!(b["batch"]["id"], bid);
    assert_eq!(b["image"]["id"], i1);
    assert_eq!(b["image"]["revision"], 1);
    assert_eq!(b["image"]["edited_at"], "2026-01-05T00:00:00Z");
    assert_eq!(b["image_ids"], json!([i1, i2]));
    assert_eq!(items(&v, "fresh")[0]["image"]["id"], lone);

    // Ảnh lẻ đã chỉnh cũng sang nhóm Đang chỉnh.
    edit(&e, &lone, "2026-01-06T00:00:00Z").await;
    let v = get(&e.app, "/v1/library", &tok).await.json();
    assert_eq!(kinds(&v, "edited"), vec!["image", "batch"]);
    assert_eq!(items(&v, "edited")[0]["image"]["id"], lone);
    assert_eq!(v["fresh"]["total_items"], 0);
    assert_eq!(v["fresh"]["items"], json!([]));
}

#[tokio::test]
async fn ordering_by_group_sort_key_then_group_key() {
    let e = env().await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let old = seed(&e, &uid, "2026-01-01T00:00:00Z").await;
    let mid = seed(&e, &uid, "2026-01-02T00:00:00Z").await;
    let new = seed(&e, &uid, "2026-01-03T00:00:00Z").await;

    let v = get(&e.app, "/v1/library", &tok).await.json();
    let got: Vec<&str> = items(&v, "fresh").iter().map(|i| i["image"]["id"].as_str().unwrap()).collect();
    assert_eq!(got, vec![new.as_str(), mid.as_str(), old.as_str()]);

    // Nhóm Đang chỉnh xếp theo MAX(edited_at), không theo created_at.
    edit(&e, &old, "2026-01-09T00:00:00Z").await;
    edit(&e, &new, "2026-01-07T00:00:00Z").await;
    let v = get(&e.app, "/v1/library", &tok).await.json();
    let got: Vec<&str> = items(&v, "edited").iter().map(|i| i["image"]["id"].as_str().unwrap()).collect();
    assert_eq!(got, vec![old.as_str(), new.as_str()]);
}

#[tokio::test]
async fn cursor_counts_cards_not_images() {
    let e = env().await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let old = seed(&e, &uid, "2026-01-01T00:00:00Z").await;
    let b1 = seed(&e, &uid, "2026-01-02T00:00:00Z").await;
    let b2 = seed(&e, &uid, "2026-01-02T00:00:00Z").await;
    let new = seed(&e, &uid, "2026-01-03T00:00:00Z").await;
    let bid = make_batch(&e, &uid, "2026-01-04T00:00:00Z", &[b1.clone(), b2.clone()]).await;

    let p1 = get(&e.app, "/v1/library?limit=1", &tok).await.json();
    assert_eq!(items(&p1, "fresh").len(), 1);
    assert_eq!(items(&p1, "fresh")[0]["image"]["id"], new);
    assert_eq!(p1["fresh"]["next_cursor"], format!("2026-01-03T00:00:00Z_i:{new}"));
    // Tổng của nhóm là toàn bộ, không phải trang.
    assert_eq!(p1["fresh"]["total_items"], 3);
    assert_eq!(p1["fresh"]["total_images"], 4);

    let c2 = p1["fresh"]["next_cursor"].as_str().unwrap();
    let p2 = get(&e.app, &format!("/v1/library?limit=1&fresh_cursor={c2}"), &tok).await.json();
    // Cả lô là một thẻ, không bị cắt giữa chừng.
    assert_eq!(items(&p2, "fresh").len(), 1);
    assert_eq!(items(&p2, "fresh")[0]["kind"], "batch");
    assert_eq!(items(&p2, "fresh")[0]["image_ids"], json!([b1, b2]));
    assert_eq!(items(&p2, "fresh")[0]["batch"]["id"], bid);
    assert_eq!(p2["fresh"]["next_cursor"], format!("2026-01-02T00:00:00Z_b:{bid}"));

    let c3 = p2["fresh"]["next_cursor"].as_str().unwrap();
    let p3 = get(&e.app, &format!("/v1/library?limit=1&fresh_cursor={c3}"), &tok).await.json();
    assert_eq!(items(&p3, "fresh").len(), 1);
    assert_eq!(items(&p3, "fresh")[0]["image"]["id"], old);
    assert_eq!(p3["fresh"]["next_cursor"], Value::Null);
}

#[tokio::test]
async fn latest_batch_wins_and_batch_field_in_detail() {
    let e = env().await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let shared = seed(&e, &uid, "2026-01-03T00:00:00Z").await;
    let other = seed(&e, &uid, "2026-01-01T00:00:00Z").await;
    let first = make_batch(&e, &uid, "2026-01-02T00:00:00Z", &[shared.clone(), other.clone()]).await;
    let second = make_batch(&e, &uid, "2026-01-03T00:00:00Z", &[shared.clone()]).await;

    // Ảnh `shared` thuộc lô mới nhất; lô cũ còn `other` nên vẫn hiện nhưng chỉ với một ảnh.
    let v = get(&e.app, "/v1/library", &tok).await.json();
    assert_eq!(v["fresh"]["total_items"], 2);
    let batches: Vec<&Value> = items(&v, "fresh").iter().filter(|i| i["kind"] == "batch").collect();
    assert_eq!(batches.len(), 2);
    assert_eq!(batches[0]["batch"]["id"], second);
    assert_eq!(batches[0]["image_ids"], json!([shared]));
    assert_eq!(batches[1]["batch"]["id"], first);
    // `image_ids` của thẻ lô là mọi `batch_item` của lô đó (spec 2.3 điều 4), theo `position`.
    assert_eq!(batches[1]["image_ids"], json!([shared, other]));
    assert_eq!(batches[1]["batch"]["total"], 2);
    // Ảnh đại diện của lô cũ là ảnh còn thuộc lô đó (shared đã chuyển sang lô mới).
    assert_eq!(batches[1]["image"]["id"], other);

    // Chi tiết ảnh: lô mới nhất, `total` đếm lại.
    let d = get(&e.app, &format!("/v1/images/{shared}"), &tok).await.json();
    assert_eq!(d["batch"]["id"], second);
    assert_eq!(d["batch"]["total"], 1);
    assert_eq!(d["batch"]["status"], "queued");

    // Ảnh không thuộc lô nào: `batch` là null.
    let lone = seed(&e, &uid, "2026-01-04T00:00:00Z").await;
    assert_eq!(get(&e.app, &format!("/v1/images/{lone}"), &tok).await.json()["batch"], Value::Null);
}

#[tokio::test]
async fn deleting_images_recounts_and_removes_empty_batch() {
    let e = env().await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let i1 = seed(&e, &uid, "2026-01-01T00:00:00Z").await;
    let i2 = seed(&e, &uid, "2026-01-01T00:00:00Z").await;
    make_batch(&e, &uid, "2026-01-02T00:00:00Z", &[i1.clone(), i2.clone()]).await;

    let del = call(&e.app, Method::DELETE, &format!("/v1/images/{i1}"), Some(&tok), None).await;
    assert_eq!(del.status, StatusCode::NO_CONTENT, "{}", String::from_utf8_lossy(&del.bytes));
    let v = get(&e.app, "/v1/library", &tok).await.json();
    assert_eq!(v["fresh"]["total_items"], 1);
    assert_eq!(v["fresh"]["total_images"], 1);
    assert_eq!(items(&v, "fresh")[0]["batch"]["total"], 1);
    assert_eq!(items(&v, "fresh")[0]["image_ids"], json!([i2]));

    // Xóa ảnh cuối: lô rỗng tự biến mất.
    call(&e.app, Method::DELETE, &format!("/v1/images/{i2}"), Some(&tok), None).await;
    let v = get(&e.app, "/v1/library", &tok).await.json();
    assert_eq!(v["fresh"]["total_items"], 0);
    assert_eq!(v["fresh"]["total_images"], 0);
    assert_eq!(v["fresh"]["items"], json!([]));
}

#[tokio::test]
async fn user_isolation_and_bad_cursor() {
    let e = env().await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let (other_tok, _) = user_session(&e, "b@example.com").await;
    let img = seed(&e, &uid, "2026-01-01T00:00:00Z").await;
    make_batch(&e, &uid, "2026-01-02T00:00:00Z", &[img.clone()]).await;

    let v = get(&e.app, "/v1/library", &other_tok).await.json();
    assert_eq!(v["edited"]["items"], json!([]));
    assert_eq!(v["fresh"]["items"], json!([]));
    assert_eq!(v["fresh"]["total_items"], 0);
    assert_eq!(get(&e.app, &format!("/v1/images/{img}"), &other_tok).await.status, StatusCode::NOT_FOUND);

    for bad in ["abc", "2026-01-01T00:00:00Z_zzz", "not-a-date_b:1234", "2026-01-01T00:00:00Z_b:khong-phai-uuid"] {
        let r = get(&e.app, &format!("/v1/library?edited_cursor={bad}"), &tok).await;
        // Theo quy ước API hiện có (`ApiError::bad_request`, openapi: `BAD_QUERY` = 422); spec CR-009 ghi 400.
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
        assert_eq!(r.json()["code"], "BAD_QUERY", "{bad}");
    }
    // Con trỏ đúng nhưng không có mục nào sau nó: trả rỗng, không lỗi.
    let r = get(&e.app, "/v1/library?fresh_cursor=2000-01-01T00:00:00Z_i:00000000-0000-0000-0000-000000000000", &tok).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["fresh"]["items"], json!([]));

    // Không có phiên: 401, không trả dữ liệu.
    let r = call(&e.app, Method::GET, "/v1/library", None, None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert_eq!(r.json()["code"], "AUTH_REQUIRED");
}

#[tokio::test]
async fn edited_cursor_does_not_cut_a_batch_across_pages() {
    let e = env().await;
    let (tok, uid) = user_session(&e, "a@example.com").await;
    let b1 = seed(&e, &uid, "2026-01-01T00:00:00Z").await;
    let b2 = seed(&e, &uid, "2026-01-01T00:00:00Z").await;
    let lone = seed(&e, &uid, "2026-01-01T00:00:00Z").await;
    let bid = make_batch(&e, &uid, "2026-01-02T00:00:00Z", &[b1.clone(), b2.clone()]).await;
    edit(&e, &b1, "2026-01-05T00:00:00Z").await;
    edit(&e, &lone, "2026-01-04T00:00:00Z").await;

    let p1 = get(&e.app, "/v1/library?limit=1", &tok).await.json();
    // Lô có ảnh chỉnh gần nhất đứng trước; cả lô là một thẻ.
    assert_eq!(items(&p1, "edited").len(), 1);
    assert_eq!(items(&p1, "edited")[0]["kind"], "batch");
    assert_eq!(items(&p1, "edited")[0]["batch"]["id"], bid);
    assert_eq!(items(&p1, "edited")[0]["image_ids"], json!([b1, b2]));
    assert_eq!(p1["edited"]["total_items"], 2);
    assert_eq!(p1["edited"]["total_images"], 3);
    assert_eq!(p1["edited"]["next_cursor"], format!("2026-01-05T00:00:00Z_b:{bid}"));

    let c2 = p1["edited"]["next_cursor"].as_str().unwrap();
    let p2 = get(&e.app, &format!("/v1/library?limit=1&edited_cursor={c2}"), &tok).await.json();
    // Không lặp thẻ lô, chỉ còn ảnh lẻ; hết trang.
    assert_eq!(items(&p2, "edited").len(), 1);
    assert_eq!(items(&p2, "edited")[0]["image"]["id"], lone);
    assert_eq!(p2["edited"]["next_cursor"], Value::Null);
    // Nhóm còn lại không bị ảnh hưởng bởi con trỏ của nhóm này.
    assert_eq!(p2["fresh"]["total_items"], 0);
}
