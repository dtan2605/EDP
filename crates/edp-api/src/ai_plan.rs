//! Lõi `ai-plan` (GĐ1d18 Task 5, spec mục 3.2 và 3.5): mô tả cảnh (nếu có), mô hình đổi câu lệnh thành đề xuất, `apply_ai` lên Recipe,
//! rồi kiểm bằng số đo (`ai_verify`). Không lưu gì; câu lệnh và mô tả cảnh không vào nhật ký.
//! Lõi `plan` không phụ thuộc handler, để lô (GĐ1d19) gọi lại.
use crate::ai_apply::{apply_ai_named, value_of, Applied};
use crate::ai_edit::{self, Edit, People, WHOLE_KEYS};
use crate::ai_verify::{verify, Check, Outcome, Region, RegionMasks};
use crate::capabilities;
use crate::error::ApiError;
use crate::preview;
use crate::routes::{ActiveUser, AppState};
use crate::storage;
use crate::vision::{self, Scene};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use edp_analyze::{analyze, estimate_wb, NormalizeParams, WbReason};
use edp_core::{ImageBuf, Recipe, SubjectMasks};
use edp_engine::reference::{render_for_measure, shrink_for_measure, MEASURE_LONG_EDGE};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::time::Instant;

/// Cảnh chiếu vào khi mô hình thị giác không trả lời được hoặc chưa cấu hình: Kelvin hiển thị (`FALLBACK_WB` của wb.ts).
const FALLBACK_KELVIN: f64 = 5500.0;

/// Đầu vào của `plan`. `as_shot_kelvin` là Kelvin hiển thị khi cân bằng trắng là As shot (`displayWb`, xem `estimate_kelvin`).
pub struct PlanInput<'a> {
    pub command: &'a str,
    pub recipe: &'a Value,
    pub proxy: &'a ImageBuf,
    pub scene: Option<&'a Scene>,
    pub people: Option<People>,
    pub masks: Option<&'a SubjectMasks>,
    pub as_shot_kelvin: f64,
    pub user_id: &'a str,
    pub image_id: &'a str,
    pub revision: i64,
}

/// Kết quả lập kế hoạch: đề xuất đã áp, Recipe sau kiểm, và thời gian (ms) từng bước.
pub struct Plan {
    pub understood: String,
    pub scene: Option<Scene>,
    pub applied: Applied,
    pub verified: crate::ai_verify::Verified,
    pub neutral: bool,
    pub unsupported: Vec<String>,
    pub timings: BTreeMap<String, u64>,
    /// Cụm object mask mà câu lệnh này vừa tạo (CR-012), để giao diện nêu đúng một cụm
    /// thay vì mọi lớp object có trong Recipe.
    pub object_mask: Option<String>,
}

/// Mặt nạ mô hình ở độ phân giải của mô hình; `None` khi không có mô hình mặt nạ (ảnh không đo được vùng).
fn region_masks(m: Option<&SubjectMasks>) -> RegionMasks {
    match m {
        Some(sm) => RegionMasks { w: sm.skin.width, h: sm.skin.height, skin: Some(sm.skin.data.clone()), person: Some(sm.person.data.clone()) },
        None => RegionMasks { w: 1, h: 1, skin: None, person: None },
    }
}

/// Câu hỏi không phải lệnh chỉnh ảnh (GĐ1d19, cài lại `isQuestion` của `web/.../commands/hybrid.ts`): chuẩn hóa không dấu, rồi so mẫu đầu câu hoặc cuối câu.
/// Chỉ là cổng tất định; mô hình không được hỏi khi câu khớp.
pub fn is_question(command: &str) -> bool {
    let ends_q = command.trim().ends_with('?');
    let t = crate::intent::fold(&command.to_lowercase().replace("độ", " "));
    let t = t.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let starts = |p: &str| t == p || t.starts_with(&format!("{p} "));
    let ends = |p: &str| t == p || t.ends_with(&format!(" {p}"));
    const Q1: [&str; 20] = ["what", "whats", "why", "how", "when", "where", "which", "who", "is", "are", "does", "do", "did", "can you tell", "la gi", "tai sao", "nhu the nao", "the nao", "co phai", "what s"];
    const Q2: [&str; 12] = ["how do i", "how do you", "how can i", "how to", "what does", "what is", "what s", "whats", "can you tell me", "could you tell me", "tell me", "explain"];
    (ends_q && Q1.iter().any(|p| starts(p)))
        || Q2.iter().any(|p| starts(p))
        || ends("la gi")
        || ends("nhu the nao")
        || (starts("co phai") && ends("khong"))
        // hỏi về khả năng ("bạn có thể làm gì với ảnh này"), đồng bộ với `isQuestion` ở web (GĐ1d19)
        || (ends_q && (t.contains(" lam gi ") || t.ends_with(" lam gi")) && (starts("ban") || starts("em") || starts("co the") || starts("minh")))
}

/// Nhận diện yêu cầu tạo lớp/mặt nạ từ prompt. Đường `ai-plan` hiện chỉ có
/// mask sinh sẵn cho các vùng đã hỗ trợ; không được để mô hình suy diễn yêu
/// cầu này thành một hiệu ứng ánh sáng hoặc look toàn ảnh.
fn requests_mask_creation(command: &str) -> bool {
    capabilities::object_mask_requested(command)
}

fn object_semantic(command: &str) -> String {
    let stop = ["them", "tao", "add", "create", "new", "moi", "sinh", "mot", "lop", "mask", "layer", "bang", "by", "for", "a", "an", "the", "object"];
    let mut words = command
        .split(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
        .filter(|w| !w.is_empty())
        .map(|w| crate::intent::fold(&w.to_lowercase()))
        .filter(|w| !stop.contains(&w.as_str()))
        .collect::<Vec<_>>();
    words.truncate(8);
    let semantic = words.join("_");
    if semantic.is_empty() { "object".into() } else { semantic.chars().take(80).collect() }
}

fn object_display_name(semantic: &str) -> String {
    semantic.split('_').filter(|w| !w.is_empty()).map(|w| {
        let mut chars = w.chars();
        chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
    }).collect::<Vec<_>>().join(" ")
}

/// Lập kế hoạch cho một câu lệnh: phân tích ảnh, hỏi mô hình (có mô tả cảnh nếu có), áp đề xuất, rồi kiểm bằng số đo.
pub async fn plan(st: &AppState, input: PlanInput<'_>) -> Result<Plan, ApiError> {
    // câu hỏi: trung tính, không gọi mô hình và không đổi Recipe (GĐ1d19)
    if is_question(input.command) {
        return Ok(Plan {
            understood: "Not a photo edit request".to_string(),
            scene: input.scene.cloned(),
            applied: Applied { recipe: input.recipe.clone(), sliders: vec![], effects: vec![], skipped: vec![] },
            verified: crate::ai_verify::Verified { recipe: input.recipe.clone(), checks: vec![], outside_warning: None },
            neutral: true,
            unsupported: vec![],
            timings: BTreeMap::new(),
            object_mask: None,
        });
    }
    // Object mask là capability riêng: không để lệnh rơi sang look/effect.
    if requests_mask_creation(input.command) {
        // SAM 3 chỉ nhận cụm danh từ tiếng Anh: đo trên ảnh tổng hợp 2026-12-06,
        // "add a mask for the red rectangle" trả 0 mask còn "red rectangle" trả 1
        // mask (score 0,809); câu tiếng Việt trả 0 mask. Dịch cụm đối tượng bằng
        // mô hình ngôn ngữ cục bộ (CR-012) rồi mới lọc từ khoá.
        let mut mask_prompt = object_semantic(input.command).replace('_', " ");
        let mut translate_ms = 0u64;
        if st.config.sam3_translate && crate::object_prompt::needs_translation(input.command) {
            let t = Instant::now();
            // Giới hạn riêng: dịch là bước phụ, không được giữ người dùng chờ
            // quá lâu nếu mô hình ngôn ngữ treo; quá hạn thì dùng cụm từ khoá.
            match tokio::time::timeout(std::time::Duration::from_secs(45), crate::object_prompt::english_phrase(st, input.command)).await {
                Ok(Some(phrase)) => mask_prompt = phrase,
                Ok(None) => tracing::warn!("ai-plan: không dịch được cụm đối tượng, dùng cụm từ khoá"),
                Err(_) => tracing::warn!("ai-plan: dịch cụm đối tượng quá 45 giây, dùng cụm từ khoá"),
            }
            translate_ms = t.elapsed().as_millis() as u64;
        }
        let semantic = object_semantic(&mask_prompt);
        // CR-012: SAM3 bf16 chiếm ~2,15 GiB VRAM; `llama-server` chạy sẵn giữ phần lớn
        // 4 GiB còn lại, nên dừng nó trước khi chạy worker (cùng cơ chế với job export).
        // Chỉ dừng khi thật sự phải chạy SAM3, không dừng khi đã có cache.
        if crate::sam3::cached_mask(&st.config, input.user_id, input.image_id, &semantic)
            .ok()
            .flatten()
            .is_none()
        {
            crate::llm::stop_resident(st).await;
        }
        let t = Instant::now();
        let (_objects, cache_hit) = match crate::sam3::segment_cached((*st.config).clone(), input.proxy.clone(), input.user_id.to_string(), input.image_id.to_string(), semantic.clone(), mask_prompt.clone()).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!("ai-plan: SAM3 object mask thất bại: {e}");
                let mut timings = BTreeMap::new();
                timings.insert("mask_ms".to_string(), t.elapsed().as_millis() as u64);
                if translate_ms > 0 {
                    timings.insert("translate_ms".to_string(), translate_ms);
                }
                return Ok(Plan {
                    understood: "The command asks to create an object mask, but SAM3 could not generate a usable local mask.".to_string(),
                    scene: input.scene.cloned(),
                    applied: Applied { recipe: input.recipe.clone(), sliders: vec![], effects: vec![], skipped: vec![] },
                    verified: crate::ai_verify::Verified { recipe: input.recipe.clone(), checks: vec![], outside_warning: None },
                    neutral: true,
                    unsupported: vec![format!("Object mask was not applied: {e}")],
                    timings,
                    object_mask: None,
                });
            }
        };
        let mut recipe = input.recipe.clone();
        if !recipe.get("layers").is_some_and(Value::is_array) {
            recipe["layers"] = Value::Array(Vec::new());
        }
        let layers = recipe.get_mut("layers").and_then(Value::as_array_mut).ok_or_else(|| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "OBJECT_MASK_RECIPE_INVALID", "Recipe layers không hợp lệ"))?;
        let ref_key = format!("object:{semantic}");
        if !layers.iter().any(|l| l["mask"]["type"] == "object" && l["mask"]["semantic"] == semantic) {
            let id = format!("object-{}", semantic.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>());
            layers.push(json!({"id": id, "name": object_display_name(&semantic), "enabled": true, "opacity": 100, "mask": {"type": "object", "semantic": semantic, "ref": ref_key}, "adjust": {}}));
        }
        let recipe_checked = Recipe::from_json(&recipe.to_string()).map_err(|_| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "OBJECT_MASK_RECIPE_INVALID", "Không tạo được lớp mask object"))?;
        // Recipe có thể còn lớp object từ lần thử trước nhưng cache tương ứng
        // không còn trong data dir hiện tại. Bảo đảm mọi lớp đang bật đều có
        // cache trước khi resolve preview.
        let mut cached_semantics = Vec::new();
        for layer in recipe_checked.layers.iter().filter(|l| l.enabled && l.mask.kind == edp_core::MaskType::Object) {
            let semantic = layer.mask.semantic.as_deref().ok_or_else(|| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "OBJECT_MASK_SEMANTIC_MISSING", "Lớp mask object thiếu semantic"))?;
            if cached_semantics.iter().any(|value: &String| value == semantic) { continue; }
            cached_semantics.push(semantic.to_string());
            if crate::sam3::cached_mask(&st.config, input.user_id, input.image_id, semantic)
                .map_err(|_| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "OBJECT_MASK_CACHE_INVALID", "Object mask cache không hợp lệ"))?
                .is_none()
            {
                // CR-012: giải phóng VRAM của `llama-server` trước khi chạy SAM3 (như job export).
                crate::llm::stop_resident(st).await;
                crate::sam3::segment_cached((*st.config).clone(), input.proxy.clone(), input.user_id.to_string(), input.image_id.to_string(), semantic.to_string(), semantic.replace('_', " ")).await.map_err(|error| {
                    tracing::warn!(user_id = input.user_id, image_id = input.image_id, revision = input.revision, semantic, error = %error, "ai-plan: không tái sinh được object mask cache");
                    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "OBJECT_MASK_CACHE_INVALID", "Object mask cache không hợp lệ")
                })?;
            }
        }
        let mut base = input.masks.map(|m| preview::layer_masks(m.clone())).unwrap_or_default();
        preview::add_cached_object_masks(&st.config, input.user_id, input.image_id, &recipe_checked, &mut base).map_err(|error| {
            tracing::warn!(
                user_id = input.user_id,
                image_id = input.image_id,
                revision = input.revision,
                error = %error,
                "ai-plan: object mask cache không hợp lệ"
            );
            ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "OBJECT_MASK_CACHE_INVALID", "Object mask cache không hợp lệ")
        })?;
        let small = shrink_for_measure(input.proxy, MEASURE_LONG_EDGE);
        let long = input.proxy.width.max(input.proxy.height);
        let render = |r: &Value| -> Result<ImageBuf, String> {
            let checked = Recipe::from_json(&r.to_string())?;
            let lm = preview::resolve_masks(&checked, &base, input.proxy, input.proxy.width, input.proxy.height)?;
            render_for_measure(&checked, &small, long, &lm)
        };
        let applied = Applied { recipe, sliders: vec![], effects: vec![], skipped: vec![] };
        let verified = verify(input.recipe, &applied, input.as_shot_kelvin, &region_masks(input.masks), render).map_err(|_| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "PLAN_RENDER_FAILED", "Không render được object mask"))?;
        let mut timings = BTreeMap::new();
        timings.insert("mask_ms".into(), t.elapsed().as_millis() as u64);
        timings.insert("mask_cache_hit".into(), u64::from(cache_hit));
        if translate_ms > 0 {
            timings.insert("translate_ms".into(), translate_ms);
        }
        return Ok(Plan {
            understood: format!("Created object mask for {}", object_display_name(&semantic)),
            scene: input.scene.cloned(),
            applied,
            verified,
            neutral: false,
            unsupported: vec![],
            timings,
            object_mask: Some(semantic.clone()),
        });
    }
    let mut timings = BTreeMap::new();
    let obj: Map<String, Value> = input.recipe.as_object().cloned().unwrap_or_default();
    let a = analyze(input.proxy, &NormalizeParams::default()).map_err(|e| {
        tracing::error!("ai-plan: phân tích ảnh: {e:?}");
        ApiError::internal()
    })?;
    let exposure = value_of(&obj, "whole", "exposure", input.as_shot_kelvin);
    let report = ai_edit::report_of(&a, exposure, input.people.clone());
    let current: BTreeMap<String, f64> = WHOLE_KEYS.iter().map(|k| (k.to_string(), value_of(&obj, "whole", k, input.as_shot_kelvin))).collect();

    let scene_text = input.scene.map(vision::scene_line);
    let t = Instant::now();
    let mut parsed = ai_edit::run_report_scene_v(st, ai_edit::PLAN_PROMPT_VERSION, input.command, &report, &current, scene_text.as_deref()).await?;
    timings.insert("llm_ms".to_string(), t.elapsed().as_millis() as u64);

    let has_person = input.people.is_some();
    let (edits, notes) = normalize_edits(input.command, std::mem::take(&mut parsed.edits), has_person);
    let region_names = prompt_region_names(input.command);
    let applied = apply_ai_named(input.recipe, &edits, &parsed.effects, input.as_shot_kelvin, has_person, &region_names);

    // Mặt nạ lớp của Recipe đang đo: cùng cách với xem trước (`masks_for`), nhưng dùng mặt nạ đã có thay vì chạy lại mô hình.
    let base = input.masks.map(|m| preview::layer_masks(m.clone())).unwrap_or_default();
    let small = shrink_for_measure(input.proxy, MEASURE_LONG_EDGE);
    let long = input.proxy.width.max(input.proxy.height);
    let (fw, fh) = (input.proxy.width, input.proxy.height);
    let render = |r: &Value| -> Result<ImageBuf, String> {
        let recipe = Recipe::from_json(&r.to_string())?;
        let lm = preview::resolve_masks(&recipe, &base, input.proxy, fw, fh)?;
        render_for_measure(&recipe, &small, long, &lm)
    };
    let t = Instant::now();
    let verified = verify(input.recipe, &applied, input.as_shot_kelvin, &region_masks(input.masks), render).map_err(|e| {
        tracing::error!("ai-plan: kiểm bằng số đo: {e}");
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "PLAN_RENDER_FAILED", "Không render được Recipe để kiểm")
    })?;
    timings.insert("verify_ms".to_string(), t.elapsed().as_millis() as u64);

    Ok(Plan {
        understood: parsed.analysis,
        scene: input.scene.cloned(),
        applied,
        verified,
        neutral: parsed.neutral,
        unsupported: parsed.unsupported.into_iter().chain(notes).collect(),
        timings,
        object_mask: None,
    })
}

const REGION_LIGHT: [&str; 4] = ["shadows", "whites", "highlights", "blacks"];
const REGION_DROP: [&str; 3] = ["contrast", "clarity", "tint"];
/// Từ chỉ ý làm sáng/trắng (đã bỏ dấu, chữ thường) và từ chỉ ý ngược; dùng cho quy tắc thêm nâng sáng da (GĐ1d20).
const BRIGHT_WORDS: [&str; 12] = ["sang", "trang", "bright", "brighter", "fair", "fairer", "glow", "glowing", "light", "lighter", "luminous", "radiant"];
const NEGATIVE_WORDS: [&str; 11] = ["toi", "den", "dark", "darker", "bot", "giam", "less", "reduce", "lower", "dim", "ngam"];

const ROUTE_TO_SKIN: [&str; 5] = ["exposure", "temp", "saturation", "vibrance", "hsl"];
/// Từ chỉ cả ảnh (chữ thường, đã bỏ dấu): có mặt thì câu không định tuyến sang da (GĐ1d20).
const WHOLE_WORDS: [&str; 11] = ["anh", "ca", "toan", "tong", "overall", "whole", "entire", "photo", "picture", "image", "all"];
const SKIN_WORDS: [&str; 4] = ["skin", "complexion", "face", "faces"];
const BACKGROUND_WORDS: [&str; 8] = ["background", "nen", "sky", "troi", "bầu", "bau", "backdrop", "wall"];
const SUBJECT_WORDS: [&str; 7] = ["person", "people", "subject", "nguoi", "nhan", "face", "faces"];
const CLOTHES_WORDS: [&str; 9] = ["clothes", "clothing", "dress", "shirt", "jacket", "outfit", "ao", "quan", "quần"];

fn prompt_regions(command: &str) -> Vec<(&'static str, &'static str)> {
    let lowered = command.to_lowercase();
    let raw = lowered.split(|c: char| c.is_whitespace() || c.is_ascii_punctuation()).filter(|w| !w.is_empty()).collect::<Vec<_>>();
    let folded = lowered.split(|c: char| c.is_whitespace() || c.is_ascii_punctuation()).filter(|w| !w.is_empty()).map(crate::intent::fold).collect::<Vec<_>>();
    let has = |words: &[&str]| folded.iter().any(|w| words.contains(&w.as_str()));
    let mut out = Vec::new();
    if raw.iter().any(|w| *w == "da") || has(&SKIN_WORDS) { out.push(("skin", "Skin")); }
    if has(&BACKGROUND_WORDS) { out.push(("background", "Background")); }
    if has(&CLOTHES_WORDS) { out.push(("clothes", "Clothes")); }
    if has(&SUBJECT_WORDS) && !out.iter().any(|(scope, _)| *scope == "skin") { out.push(("subject", "Subject")); }
    out
}

fn prompt_region_names(command: &str) -> Vec<(String, String)> {
    prompt_regions(command).into_iter().map(|(scope, name)| (scope.to_string(), name.to_string())).collect()
}

/// Chuẩn hóa đầu ra mô hình (GĐ1d20). Vùng không có thanh tương đương đổi sang `exposure` cùng chiều; `contrast`, `clarity`, `tint` ở vùng bị bỏ.
/// Câu nhắc da (không có từ chỉ cả ảnh) thì thanh toàn ảnh `exposure`, `temp`, ... chuyển sang vùng da. Chỉ có tác dụng khi có người.
/// Trả về các edit đã sửa và ghi chú tiếng Anh cho từng thay đổi.
pub fn normalize_edits(command: &str, edits: Vec<Edit>, has_person: bool) -> (Vec<Edit>, Vec<String>) {
    if !has_person {
        return (edits, vec![]);
    }
    let raw: Vec<String> = command.to_lowercase().split(|c: char| c.is_whitespace() || c.is_ascii_punctuation()).filter(|w| !w.is_empty()).map(str::to_string).collect();
    let folded: Vec<String> = raw.iter().map(|w| crate::intent::fold(w)).collect();
    // "da" theo chữ thô: "đã" không khớp, nên không nhầm với "đã" (đã bỏ dấu thành "da" chỉ có khi cả câu không dấu)
    let skin_cmd = raw.iter().any(|w| w == "da") || folded.iter().any(|w| SKIN_WORDS.contains(&w.as_str())) || folded.windows(2).any(|p| p[0] == "khuon" && p[1] == "mat");
    let whole_cmd = folded.iter().any(|w| WHOLE_WORDS.contains(&w.as_str()));
    let targets = prompt_regions(command);

    let mut notes = Vec::new();
    let mut out = Vec::with_capacity(edits.len());
    for mut e in edits {
        if e.scope != "whole" && REGION_LIGHT.contains(&e.param.as_str()) {
            notes.push(format!("{} {} mapped to {} exposure", e.scope, e.param, e.scope));
            e.param = "exposure".into();
        } else if e.scope != "whole" && REGION_DROP.contains(&e.param.as_str()) {
            notes.push(format!("{} {} is not available for a region; dropped", e.scope, e.param));
            continue;
        }
        out.push(e);
    }
    if !targets.is_empty() && !whole_cmd {
        let mut routed = Vec::with_capacity(out.len());
        for e in out {
            if e.scope == "whole" && ROUTE_TO_SKIN.contains(&e.param.as_str()) {
                for (scope, _) in &targets {
                    let mut copy = e.clone();
                    copy.scope = (*scope).into();
                    notes.push(format!("{} routed to {}", e.param, scope));
                    routed.push(copy);
                }
            } else {
                routed.push(e);
            }
        }
        out = routed;
    }
    // Câu nói về da kèm ý "sáng/trắng" mà mô hình không nâng độ sáng da (chỉ đổi bão hòa, hoặc không đổi gì): thêm nâng sáng da vừa phải.
    // Đo thật (GĐ1d20): "da người trắng sáng lên" ra riêng `skin saturation −20`, ảnh không sáng lên. Không thêm khi câu có ý ngược (tối, bớt, giảm...) hoặc nhắc cả ảnh.
    let bright = folded.iter().any(|w| BRIGHT_WORDS.contains(&w.as_str()));
    let negative = folded.iter().any(|w| NEGATIVE_WORDS.contains(&w.as_str()));
    let has_skin_light = out.iter().any(|e| e.scope == "skin" && e.param == "exposure");
    let has_whole_light = out.iter().any(|e| e.scope == "whole" && e.param == "exposure");
    if skin_cmd && !whole_cmd && bright && !negative && !has_skin_light && !has_whole_light && out.len() < 12 {
        notes.push("skin brightening added: the request asks for brighter skin".to_string());
        out.push(Edit { scope: "skin".into(), param: "exposure".into(), band: None, channel: None, level: 2, reason: "brighter skin, as asked".into() });
    }
    (out, notes)
}

/// Kelvin hiển thị của As shot (`displayWb`): ước lượng trên proxy ở `ev`; không có nghiệm thì `FALLBACK_KELVIN`.
pub fn estimate_kelvin(proxy: &ImageBuf, ev: f64) -> Result<f64, String> {
    let e = estimate_wb(proxy, ev).map_err(|e| format!("{e:?}"))?;
    Ok(match e.reason {
        WbReason::TooFewNeutrals | WbReason::SolveFailed => FALLBACK_KELVIN,
        _ => e.raw_kelvin,
    })
}

fn region_name(r: Region) -> &'static str {
    match r {
        Region::Whole => "whole",
        Region::Skin => "skin",
        Region::Background => "background",
        Region::Person => "subject",
    }
}

fn outcome_name(o: Outcome) -> &'static str {
    match o {
        Outcome::Pass => "pass",
        Outcome::Fixed => "fixed",
        Outcome::Fail => "fail",
    }
}

pub(crate) fn check_json(c: &Check) -> Value {
    // NaN (vùng quá nhỏ để đo) thành null trong JSON
    json!({
        "region": region_name(c.exp.region),
        "metric": c.exp.metric,
        "dir": c.exp.dir,
        "before": c.before,
        "after": c.after,
        "outcome": outcome_name(c.outcome),
        "source": c.exp.source,
    })
}

#[derive(Deserialize)]
pub struct AiPlanBody {
    command: String,
    recipe: Value,
}

/// Dữ liệu cần tính trước khi gọi mô hình (chạy trong `spawn_blocking`).
struct Prep {
    proxy: ImageBuf,
    kelvin: f64,
    masks: Option<SubjectMasks>,
    people: Option<People>,
}

/// `POST /v1/images/{id}/ai-plan` (GĐ1d18 Task 5). Không lưu Recipe; không ghi câu lệnh hay mô tả vào nhật ký.
pub async fn handler(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Json(b): Json<AiPlanBody>) -> Result<Json<Value>, ApiError> {
    let started = Instant::now();
    let command = ai_edit::clean_command(&b.command)?;
    let img = st.store.get_image(&user.id, &id).await?.ok_or_else(ApiError::not_found)?;
    if img.status != "ready" {
        return Err(ApiError::new(StatusCode::CONFLICT, "IMAGE_NOT_READY", "Ảnh chưa xử lý xong"));
    }
    let recipe_invalid = || ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "RECIPE_INVALID", "Recipe không hợp lệ");
    let recipe = Recipe::from_json(&b.recipe.to_string()).map_err(|_| recipe_invalid())?;
    recipe.validate().map_err(|_| recipe_invalid())?;

    let ev = recipe.base.exposure;
    let proxy_file = storage::proxy_path(&st.config, &user.id, &id);
    let skin = st.skin.clone();
    let prep = tokio::task::spawn_blocking(move || -> Result<Prep, String> {
        let proxy = preview::load_proxy(&proxy_file)?;
        let kelvin = estimate_kelvin(&proxy, ev)?;
        // mặt nạ và đo người ở cùng EV với Editor (`base.exposure`), một lần suy luận
        let (masks, people) = match skin.as_deref() {
            Some(m) => {
                let (_, sm) = m.estimate_masks(&proxy, ev).map_err(|e| e.to_string())?;
                let people = ai_edit::people_from_masks(&proxy, ev, &sm);
                (Some(sm), people)
            }
            None => (None, None),
        };
        Ok(Prep { proxy, kelvin, masks, people })
    })
    .await
    .map_err(|_| ApiError::internal())?
    .map_err(|e| {
        tracing::error!("ai-plan: chuẩn bị ảnh: {e}");
        ApiError::internal()
    })?;

    // mô tả cảnh: lỗi hoặc chưa cấu hình thì bỏ qua (`scene: null`), không chặn lập kế hoạch
    let (scene, vision_ms) = if requests_mask_creation(&command) {
        (None, 0)
    } else {
        let t = Instant::now();
        let scene = match vision::describe(&st, &user.id, &id, &prep.proxy, ev).await {
            Ok(s) => s,
            Err(_) => {
                tracing::warn!("ai-plan: không có mô tả cảnh, bỏ qua");
                None
            }
        };
        (scene, t.elapsed().as_millis() as u64)
    };

    let mut p = plan(
        &st,
        PlanInput {
            command: &command,
            recipe: &b.recipe,
            proxy: &prep.proxy,
            scene: scene.as_ref(),
            people: prep.people.clone(),
            masks: prep.masks.as_ref(),
            as_shot_kelvin: prep.kelvin,
            user_id: &user.id,
            image_id: &id,
            revision: img.revision,
        },
    )
    .await?;
    p.timings.insert("vision_ms".to_string(), vision_ms);
    p.timings.insert("total_ms".to_string(), started.elapsed().as_millis() as u64);
    tracing::info!(edits = p.applied.sliders.len(), effects = p.applied.effects.len(), neutral = p.neutral, ms = started.elapsed().as_millis() as u64, "đã lập kế hoạch chỉnh ảnh bằng lệnh");

    Ok(Json(json!({
        "understood": p.understood,
        "scene": p.scene,
        "sliders": p.applied.sliders.iter().map(|s| json!({"scope": s.scope, "key": s.key, "from": s.from, "to": s.to, "reason": s.reason, "applied": s.applied})).collect::<Vec<_>>(),
        "effects": p.applied.effects.iter().map(|e| json!({"op": e.op, "what": e.what, "reason": e.reason})).collect::<Vec<_>>(),
        "skipped": p.applied.skipped,
        "unsupported": p.unsupported,
        "neutral": p.neutral,
        "recipe_after": p.verified.recipe,
        "checks": p.verified.checks.iter().map(check_json).collect::<Vec<_>>(),
        "outside_warning": p.verified.outside_warning,
        "timings": p.timings,
        "object_mask": p.object_mask,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_edit::PhotoReport;

    fn report() -> PhotoReport {
        PhotoReport {
            brightness: "normal".into(),
            exposure_stops: 0.0,
            contrast: "normal".into(),
            highlights_clipped_pct: 0.0,
            shadows_clipped_pct: 0.0,
            saturation: "normal".into(),
            cast: "neutral".into(),
            cast_strength: "none".into(),
            people: None,
        }
    }

    #[test]
    fn prompt_v7_fits_context_budget() {
        // ngân sách ký tự của prompt v7 (GĐ1d18, ≤ 20 500)
        assert!(ai_edit::prompt_of(7).chars().count() <= 20_500);
    }

    #[test]
    fn scene_block_sits_between_photo_and_sliders() {
        let cur: BTreeMap<String, f64> = BTreeMap::new();
        let with = ai_edit::request_body_scene(7, "warmer", &report(), &cur, Some("scene: indoor, day"));
        let v: Value = serde_json::from_str(&with).unwrap();
        let user = v["messages"][1]["content"].as_str().unwrap();
        assert!(user.contains("</photo>\n<scene>scene: indoor, day</scene>\n<sliders>"));
        // không có mô tả thì giống hệt yêu cầu theo báo cáo
        assert_eq!(ai_edit::request_body_scene(7, "warmer", &report(), &cur, None), ai_edit::request_body_report(7, "warmer", &report(), &cur));
        // v6 bỏ qua mô tả
        assert!(!ai_edit::request_body_scene(6, "warmer", &report(), &cur, Some("x")).contains("<scene>"));
    }

    #[test]
    fn questions_are_caught_before_the_model() {
        // câu hỏi (cổng tất định của GĐ1d19), kể cả có dấu và đuôi "là gì"
        for q in ["what can you do with this photo?", "ảnh này là gì?", "How do I make it warmer?", "có phải ảnh này quá tối không?", "tell me about the sky", "bạn có thể làm gì với ảnh này?"] {
            assert!(is_question(q), "phải là câu hỏi: {q}");
        }
        // lệnh chỉnh ảnh không bị chặn
        for c in ["làm da sáng hơn một chút", "make the sky bluer", "warmer and brighter", "độ sáng tăng nhẹ", "cho ảnh sáng hơn được không?"] {
            assert!(!is_question(c), "không phải câu hỏi: {c}");
        }
    }

    #[test]
    fn explicit_mask_creation_is_not_reinterpreted_as_a_look() {
        assert!(requests_mask_creation("thêm một lớp mask bằng tốt nghiệp celebratory"));
        assert!(requests_mask_creation("create a new layer for the diploma"));
        assert!(!requests_mask_creation("make the graduation photo celebratory"));
    }

    fn edit(scope: &str, param: &str, level: i32) -> Edit {
        Edit { scope: scope.into(), param: param.into(), band: None, channel: None, level, reason: String::new() }
    }

    #[test]
    fn region_light_params_map_to_exposure() {
        let (out, notes) = normalize_edits("làm da trắng sáng hơn", vec![edit("skin", "whites", 2)], true);
        assert_eq!((out[0].scope.as_str(), out[0].param.as_str(), out[0].level), ("skin", "exposure", 2));
        assert_eq!(notes.len(), 1);
        // giảm giữ chiều
        let (out, _) = normalize_edits("bg", vec![edit("background", "blacks", -2)], true);
        assert_eq!((out[0].param.as_str(), out[0].level), ("exposure", -2));
    }

    #[test]
    fn region_contrast_clarity_tint_are_dropped() {
        let (out, notes) = normalize_edits("làm da đẹp", vec![edit("skin", "contrast", 1), edit("subject", "tint", 1), edit("whole", "contrast", 1)], true);
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].scope.as_str(), out[0].param.as_str()), ("whole", "contrast"));
        assert_eq!(notes.len(), 2);
    }

    #[test]
    fn skin_command_routes_whole_to_skin() {
        let (out, notes) = normalize_edits("làm da trắng sáng", vec![edit("whole", "exposure", 2), edit("whole", "whites", 1)], true);
        assert_eq!((out[0].scope.as_str(), out[0].param.as_str()), ("skin", "exposure"));
        // thanh ngoài danh sách định tuyến giữ nguyên
        assert_eq!((out[1].scope.as_str(), out[1].param.as_str()), ("whole", "whites"));
        assert_eq!(notes, vec!["exposure routed to skin".to_string()]);
        // tiếng Anh
        let (out, _) = normalize_edits("make her face brighter", vec![edit("whole", "exposure", 2)], true);
        assert_eq!(out[0].scope, "skin");
    }

    #[test]
    fn brighter_skin_request_without_a_brightness_edit_gets_one() {
        // đo thật: mô hình chỉ trả `skin saturation −20` cho "da người trắng sáng lên"
        let (out, notes) = normalize_edits("da người trắng sáng lên", vec![edit("skin", "saturation", -2)], true);
        assert_eq!(out.len(), 2);
        assert_eq!((out[1].scope.as_str(), out[1].param.as_str(), out[1].level), ("skin", "exposure", 2));
        assert!(notes.iter().any(|n| n.contains("skin brightening added")));
        // không có sửa nào: vẫn thêm
        let (out, _) = normalize_edits("make the skin look fairer", vec![], true);
        assert_eq!(out.len(), 1);
        // đã có nâng sáng da hoặc cả ảnh: không thêm
        let (out, _) = normalize_edits("da trắng sáng", vec![edit("skin", "exposure", 1)], true);
        assert_eq!(out.len(), 1);
        let (out, _) = normalize_edits("da trắng sáng", vec![edit("whole", "exposure", 1)], true);
        assert_eq!(out.len(), 1, "{out:?}");
        // ý ngược, nhắc cả ảnh, không có người: không thêm
        assert_eq!(normalize_edits("làm da tối bớt", vec![], true).0.len(), 0);
        assert_eq!(normalize_edits("làm da và cả ảnh sáng hơn", vec![], true).0.len(), 0);
        assert_eq!(normalize_edits("da trắng sáng", vec![], false).0.len(), 0);
        // câu không nhắc da: không thêm
        assert_eq!(normalize_edits("make it brighter", vec![], true).0.len(), 0);
    }

    #[test]
    fn whole_word_or_accented_da_blocks_routing() {
        // có "ảnh" thì không định tuyến
        let (out, _) = normalize_edits("làm ảnh sáng và da hồng hào", vec![edit("whole", "exposure", 2)], true);
        assert_eq!(out[0].scope, "whole");
        // "đã" có dấu không phải "da"
        let (out, _) = normalize_edits("làm đã sáng hơn", vec![edit("whole", "exposure", 2)], true);
        assert_eq!(out[0].scope, "whole");
    }

    #[test]
    fn no_person_changes_nothing() {
        let input = vec![edit("skin", "whites", 2), edit("whole", "exposure", 2)];
        let (out, notes) = normalize_edits("làm da trắng sáng", input.clone(), false);
        assert_eq!(out, input);
        assert!(notes.is_empty());
    }

    #[test]
    fn region_names_match_scopes() {
        assert_eq!(region_name(Region::Person), "subject");
        assert_eq!(region_name(Region::Background), "background");
        assert_eq!(outcome_name(Outcome::Fixed), "fixed");
    }

    #[test]
    fn prompt_routes_multiple_regions_independently() {
        let (out, _) = normalize_edits("làm da và bầu trời sáng hơn", vec![edit("whole", "exposure", 1)], true);
        assert_eq!(out.iter().map(|e| e.scope.as_str()).collect::<Vec<_>>(), vec!["skin", "background"]);
        assert_eq!(prompt_region_names("làm da và bầu trời sáng hơn"), vec![("skin".into(), "Skin".into()), ("background".into(), "Background".into())]);
    }
}
