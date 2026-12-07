//! Chạy lô xử lý riêng từng ảnh (GĐ1d19, spec mục 2 và 3). Một lô một lúc; các mục chạy lần lượt, mỗi ảnh đi đường xử lý của chính nó.
//! Ba pha, mỗi mô hình nạp một lần: (1) chủ đề thích ứng hoặc Recipe đã lưu → Recipe A, (2) mô tả ảnh (chỉ khi có câu và có mô hình thị giác),
//! (3) câu lệnh: số đo và mô tả của chính ảnh đó → Recipe cuối; ghi revision `batch:<id>` và tạo lại thumbnail.
//! Trạng thái tạm của mục nằm trong `report_json` (`recipe_a`, `mask_ev`, `theme`, `vision`), nên khởi động lại tiếp tục đúng pha.
//! Không ghi câu lệnh hay mô tả ảnh vào nhật ký.
use crate::ai_edit::people_from_masks;
use crate::ai_plan::{self, Plan, PlanInput};
use crate::ai_verify::Outcome;
use crate::autoedit;
use crate::clock::fmt;
use crate::error::ApiError;
use crate::ingest::{write_atomic, Failure, THUMB_LONG_EDGE};
use crate::intent::fold;
use crate::llm;
use crate::preview;
use crate::routes::AppState;
use crate::storage;
use crate::store_batches::{BatchItemRow, BatchRow};
use crate::store_images::ImageRow;
use crate::themes::resolve_theme;
use crate::vision::{self, Scene};
use edp_core::{ImageBuf, LayerMasks, Recipe, SubjectMasks};
use edp_export::{export, ColorSpace, ExportMeta, ExportOptions, Format};
use edp_theme::Theme;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

type Res<T> = Result<T, sqlx::Error>;

/// Chu kỳ thăm dò hàng đợi lô.
const POLL: Duration = Duration::from_secs(2);
/// Chu kỳ kiểm lô đã hủy trong lúc một việc đồng bộ (giải mã, chủ đề) đang chạy.
const CANCEL_POLL: Duration = Duration::from_millis(500);

/// Tác vụ nền: thăm dò mỗi 2 giây, chạy hết các lô `queued`. Khởi động trong `main`.
pub fn spawn(st: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(POLL);
        loop {
            tick.tick().await;
            loop {
                match run_next(&st).await {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(e) => {
                        tracing::error!("chạy lô lỗi: {e}");
                        break;
                    }
                }
            }
        }
    })
}

/// Khi khởi động: lô và mục đang `running` về `queued`, để chạy tiếp từ pha còn dở. Trả số lô.
pub async fn recover(st: &AppState) -> Res<u64> {
    st.store.requeue_running_batches().await
}

/// Chạy lô `queued` cũ nhất nếu có. Trả `true` khi đã chạy một lô.
pub async fn run_next(st: &AppState) -> Res<bool> {
    let Some(b) = st.store.next_queued_batch().await? else { return Ok(false) };
    run_batch(st, &b).await?;
    Ok(true)
}

fn fail(code: &'static str, detail: impl Into<String>) -> Failure {
    Failure { code, make: None, model: None, detail: detail.into(), cancelled: false }
}

fn from_api(e: ApiError) -> Failure {
    fail(e.code, e.message)
}

fn db(e: sqlx::Error) -> Failure {
    tracing::error!("lô: cơ sở dữ liệu: {e}");
    fail("BATCH_ITEM_FAILED", "Lỗi cơ sở dữ liệu")
}

fn partial_of(i: &BatchItemRow) -> Value {
    i.report_json.as_deref().and_then(|s| serde_json::from_str(s).ok()).unwrap_or_else(|| json!({}))
}

/// Khóa có mặt (kể cả `null`) trong báo cáo tạm: dấu của pha đã xong.
fn has(v: &Value, key: &str) -> bool {
    v.get(key).is_some()
}

/// Câu nhắc tới da hoặc người (cho `attention`); từ "da" trùng "đã" khi bỏ dấu, nên chỉ là cảnh báo phụ.
fn mentions_skin(command: &str) -> bool {
    fold(command).split(|c: char| !c.is_ascii_alphanumeric()).any(|w| matches!(w, "skin" | "da" | "person" | "people" | "nguoi"))
}

async fn is_cancelled(st: &AppState, batch_id: &str) -> bool {
    matches!(st.store.batch_status(batch_id).await, Ok(Some(s)) if s == "cancelled")
}

/// Mục chưa xong (kể cả `running` còn sót từ lần chạy trước).
async fn pending(st: &AppState, b: &BatchRow) -> Res<Vec<BatchItemRow>> {
    Ok(st.store.batch_items(&b.id).await?.into_iter().filter(|i| !matches!(i.status.as_str(), "done" | "failed" | "skipped")).collect())
}

async fn mark_failed(st: &AppState, b: &BatchRow, image_id: &str, f: &Failure) -> Res<()> {
    st.store.set_batch_item(&b.id, image_id, "failed", None, None, Some(f.code), Some(&f.detail), &fmt(st.now())).await
}

async fn mark_skipped(st: &AppState, b: &BatchRow, image_id: &str) -> Res<()> {
    st.store.set_batch_item(&b.id, image_id, "skipped", None, None, None, None, &fmt(st.now())).await
}

/// Hủy: mọi mục chưa xong thành `skipped`; lô đã `cancelled` từ yêu cầu hủy nên không đổi trạng thái lô.
async fn stop(st: &AppState, b: &BatchRow) -> Res<()> {
    for i in pending(st, b).await? {
        mark_skipped(st, b, &i.image_id).await?;
    }
    Ok(())
}

/// Chạy một việc đồng bộ có cờ hủy: cờ bật khi lô bị hủy trong lúc việc đang chạy (kiểm mỗi 0,5 giây).
async fn cancellable<T, F>(st: &AppState, batch_id: &str, work: F) -> Result<T, Failure>
where
    T: Send + 'static,
    F: FnOnce(&AtomicBool) -> T + Send + 'static,
{
    let flag = Arc::new(AtomicBool::new(false));
    let inner = flag.clone();
    let mut handle = tokio::task::spawn_blocking(move || work(&inner));
    let mut tick = tokio::time::interval(CANCEL_POLL);
    loop {
        tokio::select! {
            r = &mut handle => return r.map_err(|_| fail("BATCH_ITEM_FAILED", "Xử lý bị gián đoạn")),
            _ = tick.tick() => {
                if is_cancelled(st, batch_id).await {
                    flag.store(true, Ordering::Relaxed);
                }
            }
        }
    }
}

async fn load_proxy(st: &AppState, user_id: &str, image_id: &str) -> Result<ImageBuf, Failure> {
    let path = storage::proxy_path(&st.config, user_id, image_id);
    tokio::task::spawn_blocking(move || preview::load_proxy(&path))
        .await
        .map_err(|_| fail("BATCH_ITEM_FAILED", "Xử lý bị gián đoạn"))?
        .map_err(|e| fail("BATCH_ITEM_FAILED", e))
}

/// Pha 1 của một mục: chủ đề thích ứng (giải mã lại RAW) hoặc Recipe đã lưu / "Trước". Trả báo cáo tạm có `recipe_a`, `mask_ev`, `theme`.
async fn phase1(st: &AppState, b: &BatchRow, theme: Option<&Theme>, image_id: &str) -> Result<Value, Failure> {
    let image = st.store.get_image_by_id(image_id).await.map_err(db)?.ok_or_else(|| fail("IMAGE_NOT_FOUND", "Ảnh không còn tồn tại"))?;
    if let (Some(th), Some(skin)) = (theme, st.skin.clone()) {
        let (cfg, th) = (st.config.clone(), th.clone());
        let (uid, iid, stored, jid) = (image.user_id.clone(), image.id.clone(), image.stored_name.clone(), uuid::Uuid::new_v4().to_string());
        let done = cancellable(st, &b.id, move |flag| autoedit::process(&cfg, &skin, &th, &uid, &iid, &stored, &jid, flag)).await?;
        let mut done = done?;
        // cắt, xoay và xóa vật thể của Recipe đang có được giữ khi áp lại chủ đề (GĐ1d22), như auto-edit
        if let Some(old) = st.store.latest_revision(image_id).await.map_err(db)? {
            done.recipe_json = crate::recipes::carry_user_edits(&done.recipe_json, &old.recipe_json);
        }
        let rec = Recipe::from_json(&done.recipe_json).map_err(|e| fail("BATCH_ITEM_FAILED", e))?;
        let result: Value = serde_json::from_str(&done.result_json).unwrap_or(Value::Null);
        let theme_report = json!({"id": done.theme_id, "version": done.theme_version, "rules": result["rules"], "adapt": result["adapt"], "notes": result["notes"]});
        let recipe_a: Value = serde_json::from_str(&done.recipe_json).map_err(|_| fail("BATCH_ITEM_FAILED", "Recipe không đọc được"))?;
        return Ok(json!({"recipe_a": recipe_a, "mask_ev": rec.base.exposure, "theme": theme_report}));
    }
    // không chủ đề: Recipe đã lưu (mask_ev kế thừa như revision mới nhất), không thì Recipe "Trước"
    let latest = st.store.latest_revision(image_id).await.map_err(db)?;
    let (recipe_a, mask_ev) = match latest {
        Some(l) => {
            let rec = Recipe::from_json(&l.recipe_json).map_err(|e| fail("BATCH_ITEM_FAILED", e))?;
            (serde_json::from_str::<Value>(&l.recipe_json).map_err(|_| fail("BATCH_ITEM_FAILED", "Recipe không đọc được"))?, l.mask_ev.unwrap_or(rec.base.exposure))
        }
        None => {
            let path = storage::proxy_path(&st.config, &image.user_id, image_id);
            let rec = tokio::task::spawn_blocking(move || preview::load_proxy(&path).and_then(|p| preview::base_recipe(&p)))
                .await
                .map_err(|_| fail("BATCH_ITEM_FAILED", "Xử lý bị gián đoạn"))?
                .map_err(|e| fail("BATCH_ITEM_FAILED", e))?;
            let ev = rec.base.exposure;
            (serde_json::to_value(&rec).map_err(|_| fail("BATCH_ITEM_FAILED", "Recipe không tuần tự hóa được"))?, ev)
        }
    };
    Ok(json!({"recipe_a": recipe_a, "mask_ev": mask_ev, "theme": Value::Null}))
}

/// Mô tả ảnh của một mục (pha 2). Lỗi hoặc chưa cấu hình thì `None`, không làm hỏng mục.
async fn describe_one(st: &AppState, user_id: &str, image_id: &str, mask_ev: f64) -> Option<Scene> {
    let proxy = load_proxy(st, user_id, image_id).await.ok()?;
    match vision::describe(st, user_id, image_id, &proxy, mask_ev).await {
        Ok(s) => s,
        Err(_) => {
            tracing::warn!("lô: không có mô tả ảnh, bỏ qua");
            None
        }
    }
}

/// Kết quả pha 3 của một mục.
struct Outcome3 {
    recipe: Value,
    ai: Value,
    attention: Vec<String>,
    notes: Vec<String>,
    /// Câu lệnh đã đổi Recipe (có đề xuất áp được).
    changed: bool,
    /// Ảnh và mặt nạ để tạo lại thumbnail khi có câu lệnh.
    render: Option<(ImageBuf, Option<SubjectMasks>)>,
}

fn ai_json(p: &Plan) -> Value {
    json!({
        "understood": p.understood,
        "sliders": p.applied.sliders.iter().map(|s| json!({"scope": s.scope, "key": s.key, "from": s.from, "to": s.to, "reason": s.reason, "applied": s.applied})).collect::<Vec<_>>(),
        "effects": p.applied.effects.iter().map(|e| json!({"op": e.op, "what": e.what, "reason": e.reason})).collect::<Vec<_>>(),
        "checks": p.verified.checks.iter().map(ai_plan::check_json).collect::<Vec<_>>(),
        "outside_warning": p.verified.outside_warning,
    })
}

/// Pha 3 cho một ảnh có câu lệnh: đo người và mặt nạ trên proxy ở EV của mục, lập kế hoạch bằng `ai_plan::plan`, rồi thu thập `attention`.
async fn plan_one(st: &AppState, b: &BatchRow, image: &ImageRow, p: &Value, scene: Option<&Scene>, command: &str) -> Result<Outcome3, Failure> {
    let mask_ev = p["mask_ev"].as_f64().unwrap_or(0.0);
    let recipe_a = p["recipe_a"].clone();
    let proxy = load_proxy(st, &b.user_id, &image.id).await?;
    let skin = st.skin.clone();
    // đo trên proxy trong tiến trình tính (CPU): mặt nạ một lần; người lấy từ mặt nạ đó (không chạy mô hình hai lần)
    let (proxy, kelvin, sm, people) = tokio::task::spawn_blocking(move || -> Result<_, String> {
        let kelvin = ai_plan::estimate_kelvin(&proxy, mask_ev)?;
        let (sm, people) = match skin.as_deref() {
            Some(m) => {
                let (_, sm) = m.estimate_masks(&proxy, mask_ev).map_err(|e| e.to_string())?;
                let people = people_from_masks(&proxy, mask_ev, &sm);
                (Some(sm), people)
            }
            None => (None, None),
        };
        Ok((proxy, kelvin, sm, people))
    })
    .await
    .map_err(|_| fail("BATCH_ITEM_FAILED", "Xử lý bị gián đoạn"))?
    .map_err(|e| fail("BATCH_ITEM_FAILED", e))?;

    let plan = ai_plan::plan(
        st,
        PlanInput { command, recipe: &recipe_a, proxy: &proxy, scene, people: people.clone(), masks: sm.as_ref(), as_shot_kelvin: kelvin, user_id: &b.user_id, image_id: &image.id, revision: image.revision },
    )
    .await
    .map_err(from_api)?;

    let changed = !plan.neutral && plan.verified.recipe != recipe_a;
    let mut attention: Vec<String> = Vec::new();
    if plan.neutral {
        attention.push("The request was not an edit".into());
    } else if !changed {
        attention.push("No change could be applied".into());
    }
    for c in plan.verified.checks.iter().filter(|c| matches!(c.outcome, Outcome::Fail)) {
        attention.push(format!("Check failed: {}", c.exp.metric));
    }
    if let Some(w) = &plan.verified.outside_warning {
        attention.push(w.clone());
    }
    let out_of_range = p["theme"]["adapt"]["out_of_range"].as_array().map_or(0, |a| a.len());
    if out_of_range > 0 {
        attention.push(format!("Theme adapt out of range: {out_of_range} value(s)"));
    }
    if mentions_skin(command) && people.is_none() {
        attention.push("The skin part could not be applied: no person found".into());
    }
    if !llm::vision_configured(&st.config) {
        attention.push("No image description: vision model not configured".into());
    }
    Ok(Outcome3 { recipe: plan.verified.recipe.clone(), ai: ai_json(&plan), attention, notes: vec![], changed, render: Some((proxy, sm)) })
}

/// Tạo lại thumbnail theo Recipe cuối (CPU, như `autoedit.rs`, trên proxy). Lỗi chỉ được ghi chú.
async fn thumbnail(st: &AppState, b: &BatchRow, image: &ImageRow, recipe: &Value, proxy: ImageBuf, masks: Option<SubjectMasks>) -> Result<(), String> {
    let dest = storage::thumb_path(&st.config, &b.user_id, &image.id);
    let (full_w, full_h) = (image.width.unwrap_or(proxy.width as i64).max(1) as u32, image.height.unwrap_or(proxy.height as i64).max(1) as u32);
    let json = recipe.to_string();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let rec = Recipe::from_json(&json)?;
        let base: LayerMasks = masks.map(preview::layer_masks).unwrap_or_default();
        let lm = preview::resolve_masks(&rec, &base, &proxy, full_w, full_h)?;
        let img = preview::render(&rec, &lm, &proxy, full_w.max(full_h), THUMB_LONG_EDGE)?;
        let webp = export(&img, &ExportMeta::default(), &ExportOptions { format: Format::webp(), color_space: ColorSpace::Srgb }).map_err(|e| format!("{e:?}"))?;
        write_atomic(&dest, &webp).map_err(|f| f.detail)
    })
    .await
    .map_err(|_| "tác vụ bị gián đoạn".to_string())?
}

/// Hoàn tất một mục sau pha 1–3: ghi revision `batch:<id>` nếu có chủ đề hoặc câu lệnh đổi được Recipe, tạo lại thumbnail, rồi ghi báo cáo cuối.
async fn finish_item(st: &AppState, b: &BatchRow, item: &BatchItemRow, p: &Value, command: Option<&str>) -> Result<(), Failure> {
    let now = fmt(st.now());
    let image = st.store.get_image_by_id(&item.image_id).await.map_err(db)?.ok_or_else(|| fail("IMAGE_NOT_FOUND", "Ảnh không còn tồn tại"))?;
    let theme = p["theme"].clone();
    let theme_present = !theme.is_null();
    let scene: Option<Scene> = serde_json::from_value(p["vision"].clone()).ok();
    let mask_ev = p["mask_ev"].as_f64().unwrap_or(0.0);

    let mut out = match command {
        Some(cmd) => plan_one(st, b, &image, p, scene.as_ref(), cmd).await?,
        None => Outcome3 { recipe: p["recipe_a"].clone(), ai: Value::Null, attention: vec![], notes: vec![], changed: false, render: None },
    };
    let write = theme_present || out.changed;
    let revision = if write {
        let json = serde_json::to_string(&out.recipe).map_err(|_| fail("BATCH_ITEM_FAILED", "Recipe không tuần tự hóa được"))?;
        let rec = Recipe::from_json(&json).map_err(|e| fail("BATCH_ITEM_FAILED", e))?;
        let (tid, tver) = if theme_present { (theme["id"].as_str().map(str::to_string), theme["version"].as_i64()) } else { (None, None) };
        let label = format!("batch:{}", b.id);
        let rev = st
            .store
            .add_revision(&item.image_id, &json, rec.version as i64, tid.as_deref(), tver, &label, Some(mask_ev), &now)
            .await
            .map_err(db)?;
        Some(rev)
    } else {
        None
    };
    // thumbnail theo Recipe cuối khi có câu lệnh (chủ đề đã tạo thumbnail trong pha 1)
    if revision.is_some() {
        if let Some((proxy, masks)) = out.render.take() {
            if let Err(e) = thumbnail(st, b, &image, &out.recipe, proxy, masks).await {
                tracing::warn!("lô: thumbnail không tạo lại được: {e}");
                out.notes.push("thumbnail: not regenerated".into());
            }
        }
    }
    let report = json!({"theme": theme, "vision": scene, "ai": out.ai, "attention": out.attention, "notes": out.notes});
    st.store.set_batch_item(&b.id, &item.image_id, "done", revision, Some(&report.to_string()), None, None, &now).await.map_err(db)?;
    Ok(())
}

async fn run_batch(st: &AppState, b: &BatchRow) -> Res<()> {
    // hủy kịp thời (sau khi được chọn, trước khi chạy): không ghi đè `cancelled`
    if !st.store.start_batch(&b.id, &fmt(st.now())).await? {
        return Ok(());
    }
    let theme = match &b.theme_id {
        Some(t) => resolve_theme(st, &b.user_id, t).await.ok().flatten(),
        None => None,
    };
    let theme_missing = b.theme_id.is_some() && theme.is_none();
    let no_model = b.theme_id.is_some() && st.skin.is_none();

    // pha 1: chủ đề hoặc Recipe đã lưu (mục đã có `recipe_a` thì bỏ qua)
    for item in pending(st, b).await? {
        if is_cancelled(st, &b.id).await {
            return stop(st, b).await;
        }
        if has(&partial_of(&item), "recipe_a") {
            continue;
        }
        if theme_missing {
            mark_failed(st, b, &item.image_id, &fail("THEME_NOT_FOUND", "Chủ đề không còn tồn tại")).await?;
            continue;
        }
        if no_model {
            mark_failed(st, b, &item.image_id, &fail("MODEL_UNAVAILABLE", "Mô hình mặt nạ chưa được nạp")).await?;
            continue;
        }
        st.store.set_item_running(&b.id, &item.image_id, &fmt(st.now())).await?;
        match phase1(st, b, theme.as_ref(), &item.image_id).await {
            Ok(report) => st.store.save_item_report(&b.id, &item.image_id, &report.to_string()).await?,
            Err(f) if f.cancelled => {
                mark_skipped(st, b, &item.image_id).await?;
                return stop(st, b).await;
            }
            Err(f) => {
                tracing::warn!(image_id = %item.image_id, code = f.code, "lô: pha chủ đề lỗi");
                mark_failed(st, b, &item.image_id, &f).await?;
            }
        }
    }

    // pha 2: mô tả ảnh, chỉ khi có câu lệnh; không có mô hình thị giác thì ghi `vision: null`
    if let Some(cmd) = b.command.as_deref() {
        let vision_ok = llm::vision_configured(&st.config);
        for item in pending(st, b).await? {
            if is_cancelled(st, &b.id).await {
                return stop(st, b).await;
            }
            let mut p = partial_of(&item);
            if !has(&p, "recipe_a") || has(&p, "vision") {
                continue;
            }
            let scene = if vision_ok { describe_one(st, &b.user_id, &item.image_id, p["mask_ev"].as_f64().unwrap_or(0.0)).await } else { None };
            p["vision"] = serde_json::to_value(&scene).unwrap_or(Value::Null);
            st.store.save_item_report(&b.id, &item.image_id, &p.to_string()).await?;
        }
        // nhường VRAM cho mô hình ngôn ngữ ở pha 3
        llm::stop_resident(st).await;

        // pha 3: câu lệnh trên số đo và mô tả của chính ảnh đó
        for item in pending(st, b).await? {
            if is_cancelled(st, &b.id).await {
                return stop(st, b).await;
            }
            let p = partial_of(&item);
            if !has(&p, "recipe_a") {
                continue;
            }
            match finish_item(st, b, &item, &p, Some(cmd)).await {
                Ok(()) => {}
                Err(f) if f.cancelled => {
                    mark_skipped(st, b, &item.image_id).await?;
                    return stop(st, b).await;
                }
                Err(f) => mark_failed(st, b, &item.image_id, &f).await?,
            }
        }
    } else {
        // chỉ có chủ đề: không có pha 2 và 3 về câu lệnh, chỉ ghi revision
        for item in pending(st, b).await? {
            if is_cancelled(st, &b.id).await {
                return stop(st, b).await;
            }
            let p = partial_of(&item);
            if !has(&p, "recipe_a") {
                continue;
            }
            match finish_item(st, b, &item, &p, None).await {
                Ok(()) => {}
                Err(f) => mark_failed(st, b, &item.image_id, &f).await?,
            }
        }
    }

    // kết thúc: lô đã hủy giữ `cancelled`; còn lại `failed` khi mọi mục lỗi, không thì `done`
    stop(st, b).await?;
    let items = st.store.batch_items(&b.id).await?;
    let done = items.iter().filter(|i| i.status == "done").count();
    let failed = items.iter().filter(|i| i.status == "failed").count();
    let status = if done == 0 && failed > 0 { "failed" } else { "done" };
    st.store.finish_batch(&b.id, status, &fmt(st.now())).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_words_are_detected_without_accents() {
        assert!(mentions_skin("làm da sáng hơn một chút"));
        assert!(mentions_skin("brighten the skin"));
        assert!(mentions_skin("làm người sáng hơn"));
        assert!(!mentions_skin("make the sky bluer"));
    }

    #[test]
    fn partial_marker_detects_null_values() {
        let v = json!({"vision": null});
        assert!(has(&v, "vision"));
        assert!(!has(&v, "recipe_a"));
    }
}
