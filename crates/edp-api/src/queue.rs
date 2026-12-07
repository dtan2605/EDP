//! Hàng đợi job `ingest`, `auto_edit` và `export` trong tiến trình (ADR-008; spec GĐ1d5b mục 4.6 và 4.9, GĐ1d5c mục 4.5, GĐ1d5d mục 4.5). Job nằm trong bảng `job`;
//! worker lấy job `queued` cũ nhất của ba loại, tối đa `EDP_MAX_DECODE_JOBS` job cùng lúc (job `export` còn bị giới hạn bởi `EDP_MAX_GPU_JOBS`).
//! Lấy job và đăng ký cờ hủy là một bước dưới cùng một khóa, để yêu cầu xóa ảnh luôn thấy job đã được lấy.
use crate::clock::fmt;
use crate::routes::AppState;
use crate::store_images::Claimed;
use crate::export::{self, ExportConfig};
use crate::store_exports::ItemOutcome;
use crate::{autoedit, ingest, storage};
use serde_json::json;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

/// Sau khởi động lại: dọn `tmp/` (mọi thứ trong đó là dang dở) và đưa job `running` về `queued`. Trả số job được đưa về hàng đợi.
pub async fn recover(st: &AppState) -> Result<u64, String> {
    storage::reset_tmp(&st.config).map_err(|e| format!("không dọn được thư mục tạm: {e}"))?;
    let n = st.store.requeue_running().await.map_err(|e| e.to_string())?;
    // GĐ1d5d: gói `packing` về `running`; gói đã đủ mục thì đóng gói lại (còn mục chưa xong thì bỏ qua)
    for id in st.store.recover_exports().await.map_err(|e| e.to_string())? {
        let st = st.clone();
        tokio::spawn(async move { maybe_pack(&st, &id).await });
    }
    Ok(n)
}

/// Chạy `EDP_MAX_DECODE_JOBS` worker.
pub fn spawn_workers(st: &AppState) -> Vec<tokio::task::JoinHandle<()>> {
    (0..st.config.max_decode_jobs).map(|_| tokio::spawn(worker(st.clone()))).collect()
}

async fn worker(st: AppState) {
    loop {
        match claim(&st).await {
            Some((c, flag)) => run(&st, c, flag).await,
            None => {
                tokio::select! {
                    _ = st.notify.notified() => {}
                    _ = tokio::time::sleep(Duration::from_secs(1)) => {}
                }
            }
        }
    }
}

async fn claim(st: &AppState) -> Option<(Claimed, Arc<AtomicBool>)> {
    let mut reg = st.registry.lock().await;
    match st.store.claim_job_capped(&fmt(st.now()), st.config.max_gpu_jobs as i64).await {
        Ok(Some(c)) => {
            let flag = Arc::new(AtomicBool::new(false));
            reg.insert(c.job_id.clone(), (c.image_id.clone(), flag.clone()));
            Some((c, flag))
        }
        Ok(None) => None,
        Err(e) => {
            tracing::error!("không lấy được job: {e}");
            None
        }
    }
}

async fn release(st: &AppState, job_id: &str) {
    st.registry.lock().await.remove(job_id);
}

/// Job `auto_edit` (GĐ1d5c): ảnh vẫn `ready`; lỗi chỉ làm job `failed`.
async fn run_auto_edit(st: &AppState, c: Claimed, flag: Arc<AtomicBool>, image: crate::store_images::ImageRow) {
    let payload: serde_json::Value = serde_json::from_str(&c.payload_json).unwrap_or_default();
    let theme_id = payload["theme_id"].as_str().unwrap_or("").to_string();
    let now = fmt(st.now());
    let theme = crate::themes::resolve_theme(st, &image.user_id, &theme_id).await.ok().flatten();
    let (Some(theme), Some(skin)) = (theme, st.skin.clone()) else {
        let (code, msg) = if st.skin.is_none() { ("MODEL_UNAVAILABLE", "Mô hình mặt nạ chưa được nạp") } else { ("THEME_NOT_FOUND", "Chủ đề không còn tồn tại") };
        if let Err(e) = st.store.finish_auto_edit_failed(&c.job_id, code, msg, &now).await {
            tracing::error!(job_id = %c.job_id, "không ghi được lỗi auto_edit: {e}");
        }
        release(st, &c.job_id).await;
        return;
    };
    let cfg = st.config.clone();
    let (uid, iid, stored, jid) = (image.user_id.clone(), image.id.clone(), image.stored_name.clone(), c.job_id.clone());
    let f2 = flag.clone();
    let res = tokio::task::spawn_blocking(move || autoedit::process(&cfg, &skin, &theme, &uid, &iid, &stored, &jid, &f2)).await;
    let now = fmt(st.now());
    match res {
        Ok(Ok(mut done)) => {
            // cắt, xoay và xóa vật thể của Recipe đang có được giữ khi áp lại chủ đề (GĐ1d22)
            if let Ok(Some(old)) = st.store.latest_revision(&c.image_id).await {
                done.recipe_json = crate::recipes::carry_user_edits(&done.recipe_json, &old.recipe_json);
            }
            match st.store.finish_auto_edit_ok(&c.job_id, &c.image_id, &done.recipe_json, done.schema_version, &done.theme_id, done.theme_version, &done.result_json, &now).await {
            Ok(rev) => tracing::info!(job_id = %c.job_id, image_id = %c.image_id, revision = rev, "auto_edit xong"),
            // thường là ảnh đã bị xóa trong lúc chạy (khóa ngoại): không còn gì để ghi
            Err(e) => tracing::warn!(job_id = %c.job_id, "không ghi được revision auto_edit: {e}"),
        }
        }
        Ok(Err(f)) if f.cancelled => {}
        Ok(Err(f)) => {
            tracing::warn!(job_id = %c.job_id, image_id = %c.image_id, code = f.code, "auto_edit lỗi");
            if let Err(e) = st.store.finish_auto_edit_failed(&c.job_id, f.code, &f.detail, &now).await {
                tracing::error!(job_id = %c.job_id, "không ghi được lỗi auto_edit: {e}");
            }
        }
        Err(_) => {
            tracing::error!(job_id = %c.job_id, "tác vụ auto_edit bị gián đoạn");
            if let Err(e) = st.store.finish_auto_edit_failed(&c.job_id, "AUTO_EDIT_FAILED", "Xử lý bị gián đoạn", &now).await {
                tracing::error!(job_id = %c.job_id, "không ghi được lỗi auto_edit: {e}");
            }
        }
    }
    release(st, &c.job_id).await;
}

async fn run(st: &AppState, c: Claimed, flag: Arc<AtomicBool>) {
    let image = match st.store.get_image_by_id(&c.image_id).await {
        Ok(Some(i)) => i,
        Ok(None) => {
            release(st, &c.job_id).await;
            return;
        }
        Err(e) => {
            tracing::error!(job_id = %c.job_id, "không đọc được ảnh của job: {e}");
            release(st, &c.job_id).await;
            return;
        }
    };
    if c.kind == "auto_edit" {
        run_auto_edit(st, c, flag, image).await;
        return;
    }
    if c.kind == "export" {
        run_export(st, c, flag, image).await;
        return;
    }
    let cfg = st.config.clone();
    let (uid, iid, stored, jid) = (image.user_id.clone(), image.id.clone(), image.stored_name.clone(), c.job_id.clone());
    let f2 = flag.clone();
    let res = tokio::task::spawn_blocking(move || ingest::process(&cfg, &uid, &iid, &stored, &jid, &f2)).await;
    let now = fmt(st.now());
    let saved = match res {
        Ok(Ok(done)) => {
            let result = json!({
                "elapsed_ms": done.elapsed_ms,
                "decode_ms": done.decode_ms,
                "peak_memory_bytes": done.peak_memory_bytes,
                "proxy": {"width": done.proxy_width, "height": done.proxy_height},
            })
            .to_string();
            tracing::info!(job_id = %c.job_id, image_id = %c.image_id, elapsed_ms = done.elapsed_ms as u64, "ingest xong");
            st.store
                .finish_ingest_ok(
                    &c.job_id,
                    &c.image_id,
                    &crate::store_images::IngestDone {
                        make: &done.info.make,
                        model: &done.info.model,
                        width: done.info.width as i64,
                        height: done.info.height as i64,
                        libraw_version: &done.info.libraw_version,
                        result_json: &result,
                    },
                    &now,
                )
                .await
        }
        // bị hủy vì ảnh đang bị xóa: bản ghi đã bị xóa, không ghi gì
        Ok(Err(f)) if f.cancelled => Ok(()),
        Ok(Err(f)) => {
            tracing::warn!(job_id = %c.job_id, image_id = %c.image_id, code = f.code, "ingest lỗi");
            st.store.finish_ingest_failed(&c.job_id, &c.image_id, f.code, f.make.as_deref(), f.model.as_deref(), &f.detail, &now).await
        }
        Err(_) => {
            tracing::error!(job_id = %c.job_id, "tác vụ ingest bị gián đoạn");
            st.store.finish_ingest_failed(&c.job_id, &c.image_id, "INGEST_IO", None, None, "Xử lý bị gián đoạn", &now).await
        }
    };
    if let Err(e) = saved {
        tracing::error!(job_id = %c.job_id, "không ghi được kết quả ingest: {e}");
    }
    release(st, &c.job_id).await;
}

/// Job `export` (GĐ1d5d): render Recipe đã đóng băng bằng `edp-auto render`; ảnh vẫn `ready`; lỗi chỉ làm mục và job `failed`. Xong thì thử đóng gói.
async fn run_export(st: &AppState, c: Claimed, flag: Arc<AtomicBool>, image: crate::store_images::ImageRow) {
    let payload: serde_json::Value = serde_json::from_str(&c.payload_json).unwrap_or_default();
    let export_id = payload["export_id"].as_str().unwrap_or("").to_string();
    let now = fmt(st.now());
    let ctx = st.store.export_item_context(&export_id, &c.image_id).await;
    let (config_json, stem) = match ctx {
        Ok(Some(v)) => v,
        // gói hay mục đã bị xóa (xóa ảnh hoặc hết hạn): không còn gì để làm
        Ok(None) => {
            release(st, &c.job_id).await;
            return;
        }
        Err(e) => {
            tracing::error!(job_id = %c.job_id, "không đọc được mục xuất: {e}");
            release(st, &c.job_id).await;
            return;
        }
    };
    let (Ok(ec), Some(recipe_json)) = (serde_json::from_str::<ExportConfig>(&config_json), payload["recipe_json"].as_str().map(str::to_string)) else {
        let _ = st.store.finish_export_item(&c.job_id, &export_id, &c.image_id, ItemOutcome::Failed { code: "EXPORT_FAILED", detail: export::message("EXPORT_FAILED") }, &now).await;
        maybe_pack(st, &export_id).await;
        release(st, &c.job_id).await;
        return;
    };
    let mask_ev = payload["mask_ev"].as_f64();
    // GĐ1d10d: VRAM 4 GB dùng chung với render GPU, dừng mô hình chạy sẵn trước (lượt đang sinh được chờ tối đa 30 giây)
    crate::llm::stop_resident(st).await;
    let cfg = st.config.clone();
    let raw = storage::original_path(&cfg, &image.user_id, &image.id, &image.stored_name);
    let item_dir = storage::export_item_dir(&cfg, &image.user_id, &export_id, &image.id);
    let jid = c.job_id.clone();
    let f2 = flag.clone();
    let res = tokio::task::spawn_blocking(move || export::process(&cfg, &raw, &item_dir, &jid, &stem, &recipe_json, mask_ev, &ec, &f2)).await;
    let now = fmt(st.now());
    let saved = match res {
        Ok(Ok(done)) => {
            let files = serde_json::Value::Array(done.files.iter().map(|(n, s)| json!({"name": n, "size_bytes": s})).collect());
            let mut result: serde_json::Value = serde_json::from_str(&done.result_json).unwrap_or_default();
            result["export_id"] = json!(export_id);
            result["image_id"] = json!(c.image_id);
            tracing::info!(job_id = %c.job_id, image_id = %c.image_id, elapsed_ms = result["elapsed_ms"].as_u64().unwrap_or(0), "export xong");
            st.store.finish_export_item(&c.job_id, &export_id, &c.image_id, ItemOutcome::Ok { files_json: &files.to_string(), report_json: &done.report_json, result_json: &result.to_string() }, &now).await
        }
        // bị hủy vì gói hoặc ảnh đang bị xóa: không ghi gì, không đóng gói
        Ok(Err(f)) if f.cancelled => {
            release(st, &c.job_id).await;
            return;
        }
        Ok(Err(f)) => {
            tracing::warn!(job_id = %c.job_id, image_id = %c.image_id, code = f.code, "export lỗi");
            st.store.finish_export_item(&c.job_id, &export_id, &c.image_id, ItemOutcome::Failed { code: f.code, detail: &f.detail }, &now).await
        }
        Err(_) => {
            tracing::error!(job_id = %c.job_id, "tác vụ export bị gián đoạn");
            st.store.finish_export_item(&c.job_id, &export_id, &c.image_id, ItemOutcome::Failed { code: "EXPORT_FAILED", detail: export::message("EXPORT_FAILED") }, &now).await
        }
    };
    if let Err(e) = saved {
        tracing::error!(job_id = %c.job_id, "không ghi được kết quả export: {e}");
    }
    maybe_pack(st, &export_id).await;
    release(st, &c.job_id).await;
}

/// Đóng gói nếu mục cuối của gói vừa xong (đúng một worker nhận được việc này, xem `try_begin_pack`).
pub async fn maybe_pack(st: &AppState, export_id: &str) {
    match st.store.try_begin_pack(export_id).await {
        Ok(true) => {}
        Ok(false) => return,
        Err(e) => {
            tracing::error!(export_id, "không nhận được việc đóng gói: {e}");
            return;
        }
    }
    let (Ok(Some(ex)), Ok(items)) = (st.store.export_by_id(export_id).await, st.store.export_items(export_id).await) else { return };
    let cfg = st.config.clone();
    let now = fmt(st.now());
    let res = tokio::task::spawn_blocking(move || export::pack(&cfg, &ex.user_id, &ex.id, &ex.config_json, &ex.created_at, &now, &items)).await;
    let (status, name, size) = match res {
        Ok(Ok(p)) => (p.status, p.file_name, p.size_bytes),
        Ok(Err(e)) => {
            tracing::error!(export_id, "đóng gói lỗi: {e}");
            ("failed", None, None)
        }
        Err(_) => ("failed", None, None),
    };
    if let Err(e) = st.store.finish_pack(export_id, status, name.as_deref(), size, &fmt(st.now())).await {
        tracing::error!(export_id, "không ghi được kết quả đóng gói: {e}");
    }
}

/// Đặt cờ hủy cho các job (theo `job_id` hoặc theo `image_id`) rồi chờ chúng gỡ khỏi sổ (tối đa 30 giây).
pub async fn cancel_and_wait(st: &AppState, job_ids: &[String], image_id: Option<&str>) {
    let matches = |jid: &String, iid: &String| job_ids.contains(jid) || image_id == Some(iid.as_str());
    {
        let reg = st.registry.lock().await;
        for (jid, (iid, flag)) in reg.iter() {
            if matches(jid, iid) {
                flag.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
    }
    for _ in 0..600 {
        let busy = st.registry.lock().await.iter().any(|(jid, (iid, _))| matches(jid, iid));
        if !busy {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
