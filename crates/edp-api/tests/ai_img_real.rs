//! Bộ đo gắn ảnh (GĐ1d18 Task 6, spec mục 4 và 5): tiêu chí 4 của chế độ AI chỉnh ảnh.
//! Chế độ A: prompt v6, không mô tả cảnh, không vòng kiểm (`run_report` + `apply_ai`).
//! Chế độ B: prompt v7 + mô tả cảnh (`vision::describe`, nếu có mô hình thị giác) + `ai_plan::plan` (có vòng kiểm).
//! Ảnh: `EDP_G1D17_CAL/<mã>.f32` và `.json` (linear Rec.2020, cạnh dài ≤ 1024), dùng làm proxy. Recipe vào: `auto_edit_adaptive` của `neutral-muse`.
//! Chấm: đo trước và sau bằng `render_for_measure` (512 px, có lớp vùng) và `ai_verify::measure`. Không assert ngưỡng; chỉ panic khi có lỗi hạ tầng.
//! Chạy: `cargo test -j 2 -p edp-api --test ai_img_real -- --nocapture --test-threads=1` với các biến trong hướng dẫn GĐ1d18.
//! Thiếu `EDP_LLAMA_SERVER`, `EDP_LLM_MODEL` hoặc `EDP_G1D17_CAL` thì bỏ qua.
//! Biến: `EDP_AI_IMG_SPLIT` (`dev`|`test`|`all`, mặc định `dev`), `EDP_AI_IMG_MODES` (mặc định `A,B`).
//! Báo cáo: `target/review/g1d18/ai_img_<split>_<mode>.log`. Báo cáo không chép mô tả ảnh (chỉ đếm).
use edp_analyze::NormalizeParams;
use edp_api::ai_apply::{apply_ai, value_of, Applied};
use edp_api::ai_edit::{self, People, WHOLE_KEYS};
use edp_api::ai_plan::{self, PlanInput};
use edp_api::ai_verify::{measure, Region, RegionMasks};
use edp_api::vision::{self, Scene};
use edp_api::{llm, preview, AppState, Config, Store};
use edp_core::{ImageBuf, LayerMasks, Recipe, SubjectMasks};
use edp_engine::reference::{render_for_measure, shrink_for_measure, MEASURE_LONG_EDGE};
use edp_api::ai_verify::RegionMetrics;
use edp_mask::SkinModel;
use edp_theme::auto_edit_adaptive;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const EVAL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/ai_img_eval.json");
const MODEL_FILE: &str = "models/selfie_multiclass_256x256.onnx";
const USER: &str = "u-d18-harness";
const THEME: &str = "neutral-muse";

/// Trạng thái một ca: `Pass` đạt; `Fail` trượt tiêu chí; `Broken` không đo được hoặc lỗi hạ tầng.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Status {
    Pass,
    Fail,
    Broken,
}

#[allow(dead_code)] // `infra` chỉ để đọc khi gỡ lỗi; lỗi hạ tầng được đếm ở vòng chính
struct Graded {
    status: Status,
    why: Vec<String>,
    nums: Vec<String>,
    infra: bool,
}

/// Dữ liệu của một ảnh, tính một lần cho cả hai chế độ.
struct Prep {
    proxy: ImageBuf,
    small: ImageBuf,
    long: u32,
    recipe: Value,
    ev: f64,
    kelvin: f64,
    sm: Option<SubjectMasks>,
    people: Option<People>,
    base: LayerMasks,
    masks: RegionMasks,
}

impl Prep {
    /// Render Recipe (dạng JSON) để đo, có lớp vùng như `ai_plan`.
    fn render(&self, r: &Value) -> Result<ImageBuf, String> {
        let recipe = Recipe::from_json(&r.to_string())?;
        let lm = preview::resolve_masks(&recipe, &self.base, &self.proxy, self.proxy.width, self.proxy.height)?;
        render_for_measure(&recipe, &self.small, self.long, &lm)
    }
}

fn load_f32(cal: &str, code: &str) -> ImageBuf {
    let meta: Value = serde_json::from_slice(&std::fs::read(format!("{cal}/{code}.json")).expect("đọc .json")).expect("json hợp lệ");
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(format!("{cal}/{code}.f32")).expect("đọc .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).expect("kích thước khớp")
}

fn prep(code: &str, cal: &str, skin: &SkinModel, theme: &edp_theme::Theme) -> Prep {
    let img = load_f32(cal, code);
    let small = shrink_for_measure(&img, MEASURE_LONG_EDGE);
    let long = img.width.max(img.height);
    let mut measure_fn = |r: &Recipe, m: &LayerMasks| render_for_measure(r, &small, long, m);
    let (tr, _) = auto_edit_adaptive(
        &img,
        theme,
        |im, ev| skin.estimate_masks(im, ev).map(|(e, m)| (e.skin_fraction, m)).map_err(|e| e.to_string()),
        &mut measure_fn,
    )
    .unwrap_or_else(|e| panic!("auto-edit {code}: {e:?}"));
    let ev = tr.recipe.base.exposure;
    let recipe = serde_json::to_value(&tr.recipe).expect("Recipe thành JSON");
    let kelvin = ai_plan::estimate_kelvin(&img, ev).expect("ước lượng Kelvin");
    let (sm, people) = match skin.estimate_masks(&img, ev) {
        Ok((_, sm)) => {
            let p = ai_edit::people_from_masks(&img, ev, &sm);
            (Some(sm), p)
        }
        Err(e) => panic!("mặt nạ {code}: {e}"),
    };
    let base = sm.clone().map(preview::layer_masks).unwrap_or_default();
    let masks = match &sm {
        Some(m) => RegionMasks { w: m.skin.width, h: m.skin.height, skin: Some(m.skin.data.clone()), person: Some(m.person.data.clone()) },
        None => RegionMasks { w: 1, h: 1, skin: None, person: None },
    };
    Prep { proxy: img, small, long, recipe, ev, kelvin, sm, people, base, masks }
}

fn region_of(name: &str) -> Option<Region> {
    match name {
        "whole" => Some(Region::Whole),
        "skin" => Some(Region::Skin),
        "background" => Some(Region::Background),
        "person" => Some(Region::Person),
        _ => None,
    }
}

fn metric_of(m: &RegionMetrics, name: &str) -> Option<f64> {
    match name {
        "l_median" => Some(m.l_median),
        "l_p25" => Some(m.l_p25),
        "l_p90" => Some(m.l_p90),
        "spread" => Some(m.spread),
        "warmth" => Some(m.warmth),
        "tint" => Some(m.tint),
        "chroma" => Some(m.chroma),
        _ => None,
    }
}

/// Ngưỡng đổi tối thiểu theo chỉ số (spec mục 3.4).
fn threshold(name: &str) -> f64 {
    match name {
        "chroma" => 0.003,
        "warmth" | "tint" => 0.002,
        _ => 0.01,
    }
}

/// Đánh giá một ràng buộc đơn (`{region, metric, dir}` hoặc `{region, metric, max_abs}`).
/// `ok` là `None` khi vùng hoặc chỉ số không đo được. Với `max_abs`, `ok` là "không vượt ngưỡng".
fn eval_leaf(spec: &Value, before: &ImageBuf, after: &ImageBuf, masks: &RegionMasks) -> (Option<bool>, String) {
    let rname = spec["region"].as_str().unwrap_or("?");
    let mname = spec["metric"].as_str().unwrap_or("?");
    let Some(region) = region_of(rname) else {
        return (None, format!("{rname}.{mname} vùng lạ"));
    };
    let (mb, ma) = (measure(before, region, masks), measure(after, region, masks));
    let (Some(mb), Some(ma)) = (mb, ma) else {
        return (None, format!("{rname}.{mname} không đo được (ít điểm)"));
    };
    let (Some(vb), Some(va)) = (metric_of(&mb, mname), metric_of(&ma, mname)) else {
        return (None, format!("{rname}.{mname} chỉ số lạ"));
    };
    let d = va - vb;
    let text = format!("{rname}.{mname} {vb:.3}→{va:.3} ({d:+.3})");
    let ok = if let Some(max) = spec["max_abs"].as_f64() {
        d.abs() <= max
    } else {
        match spec["dir"].as_str() {
            Some("+") => d > threshold(mname),
            Some("-") => -d > threshold(mname),
            Some("0") => d.abs() < 0.02,
            _ => false,
        }
    };
    (Some(ok), text)
}

fn grade(case: &Value, before: &Value, after: &Value, prep: &Prep) -> Graded {
    let neutral = case["neutral"].as_bool() == Some(true);
    if neutral && before == after {
        return Graded { status: Status::Pass, why: vec![], nums: vec!["Recipe không đổi".into()], infra: false };
    }
    let (rb, ra) = match (prep.render(before), prep.render(after)) {
        (Ok(b), Ok(a)) => (b, a),
        _ => return Graded { status: Status::Broken, why: vec!["không render được Recipe".into()], nums: vec![], infra: false },
    };
    let mut nums = Vec::new();
    let mut why = Vec::new();
    let (mut broken, mut failed) = (false, false);

    if neutral {
        let mut ok = true;
        for name in ["whole", "skin", "background", "person"] {
            let Some(region) = region_of(name) else { continue };
            if let (Some(x), Some(y)) = (measure(&rb, region, &prep.masks), measure(&ra, region, &prep.masks)) {
                let d = (y.l_median - x.l_median).abs();
                nums.push(format!("{name} |ΔL| {d:.4}"));
                if d >= 0.005 {
                    ok = false;
                }
            }
        }
        if !ok {
            why.push("đổi Recipe và số đo vượt 0,005 ở vùng trung tính".into());
            return Graded { status: Status::Fail, why, nums, infra: false };
        }
        return Graded { status: Status::Pass, why, nums, infra: false };
    }

    for (i, c) in case["expect"].as_array().into_iter().flatten().enumerate() {
        let leaves: Vec<&Value> = match c["any"].as_array() {
            Some(arr) => arr.iter().collect(),
            None => vec![c],
        };
        let evals: Vec<(Option<bool>, String)> = leaves.iter().map(|l| eval_leaf(l, &rb, &ra, &prep.masks)).collect();
        nums.extend(evals.iter().map(|(_, t)| t.clone()));
        if evals.iter().any(|(ok, _)| *ok == Some(true)) {
            continue;
        }
        if evals.iter().any(|(ok, _)| ok.is_none()) {
            broken = true;
            why.push(format!("expect[{i}] không đo được: {}", evals.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" | ")));
        } else {
            failed = true;
            why.push(format!("expect[{i}] không đạt: {}", evals.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" | ")));
        }
    }
    for (i, c) in case["forbid"].as_array().into_iter().flatten().enumerate() {
        let (ok, text) = eval_leaf(c, &rb, &ra, &prep.masks);
        nums.push(text.clone());
        match ok {
            None => {
                broken = true;
                why.push(format!("forbid[{i}] không đo được: {text}"));
            }
            Some(false) => {
                failed = true;
                why.push(format!("forbid[{i}] dính: {text}"));
            }
            Some(true) => {}
        }
    }
    let status = if broken {
        Status::Broken
    } else if failed {
        Status::Fail
    } else {
        Status::Pass
    };
    Graded { status, why, nums, infra: false }
}

/// Tóm tắt thanh và hiệu ứng đã áp (chỉ số, không chứa nội dung ảnh).
fn summary(a: &Applied) -> (String, String) {
    let sl: Vec<String> = a.sliders.iter().filter(|s| s.applied && s.to != s.from).map(|s| format!("{}.{} {:.2}→{:.2}", s.scope, s.key, s.from, s.to)).collect();
    let fx: Vec<String> = a.effects.iter().map(|e| format!("{}:{}", e.op, e.what)).collect();
    (if sl.is_empty() { "-".into() } else { sl.join(", ") }, if fx.is_empty() { "-".into() } else { fx.join(", ") })
}

async fn make_state(version: u8, dir: &Path) -> AppState {
    std::fs::create_dir_all(dir).expect("tạo thư mục thử");
    let data = dir.to_string_lossy().into_owned();
    let db = dir.join("edp.sqlite").to_string_lossy().into_owned();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(data.clone()),
        "EDP_DB_PATH" => Some(db.clone()),
        "EDP_AI_EDIT_PROMPT_VERSION" => Some(version.to_string()),
        _ => std::env::var(k).ok(),
    })
    .expect("cấu hình thử");
    let store = Store::open(&cfg.db_path).await.expect("csdl thử");
    AppState::new(store, Arc::new(cfg), edp_api::system_clock())
}

#[tokio::test]
async fn real_ai_img_eval() {
    let vars = ["EDP_LLAMA_SERVER", "EDP_LLM_MODEL", "EDP_G1D17_CAL"];
    if vars.iter().any(|v| std::env::var(v).is_err()) {
        eprintln!("bỏ qua: thiếu một trong {vars:?}");
        return;
    }
    let cal = std::env::var("EDP_G1D17_CAL").unwrap();
    let split = std::env::var("EDP_AI_IMG_SPLIT").unwrap_or_else(|_| "dev".into());
    let modes: Vec<String> = std::env::var("EDP_AI_IMG_MODES").unwrap_or_else(|_| "A,B".into()).split(',').map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty()).collect();

    let doc: Value = serde_json::from_str(&std::fs::read_to_string(EVAL).expect("đọc bộ đo")).expect("JSON bộ đo");
    let cases: Vec<Value> = doc["cases"].as_array().expect("mảng cases").iter().filter(|c| split == "all" || c["split"].as_str() == Some(split.as_str())).cloned().collect();
    let mut codes: Vec<String> = Vec::new();
    for c in &cases {
        let code = c["code"].as_str().unwrap().to_string();
        if !codes.contains(&code) {
            codes.push(code);
        }
    }

    let skin = Arc::new(SkinModel::load(&PathBuf::from(ROOT).join(MODEL_FILE)).expect("nạp mô hình mặt nạ"));
    // chủ đề nạp sẵn trong AppState (không cần sao chép)
    let theme_st = make_state(6, &std::env::temp_dir().join(format!("edp-ai-img-theme-{}", std::process::id()))).await;
    let theme = theme_st.themes.iter().find(|t| t.id == THEME).expect("có chủ đề neutral-muse");
    let preps: BTreeMap<String, Prep> = codes.iter().map(|c| (c.clone(), prep(c, &cal, &skin, theme))).collect();

    let work = std::env::temp_dir().join(format!("edp-ai-img-{}", std::process::id()));
    let log_dir = PathBuf::from(ROOT).join("target/review/g1d18");
    std::fs::create_dir_all(&log_dir).expect("tạo thư mục báo cáo");
    let mut infra_total = 0u32;

    for mode in &modes {
        let version: u8 = if mode == "B" { 7 } else { 6 };
        let st = make_state(version, &work.join(mode)).await;
        let mut scenes: BTreeMap<String, Option<Scene>> = BTreeMap::new();
        let mut log = Vec::new();
        let mut counts = (0u32, 0u32, 0u32); // đạt, trượt, hỏng

        if mode == "B" {
            for code in &codes {
                let p = &preps[code];
                match vision::describe(&st, USER, &format!("img-{code}"), &p.proxy, p.ev).await {
                    Ok(s) => {
                        log.push(format!("mô tả {code}: {}", if s.is_some() { "có" } else { "không (chưa cấu hình mô hình thị giác)" }));
                        scenes.insert(code.clone(), s);
                    }
                    Err(e) => {
                        infra_total += 1;
                        log.push(format!("mô tả {code}: LỖI HẠ TẦNG {}", e.code));
                        scenes.insert(code.clone(), None);
                    }
                }
            }
            // VRAM 4 GB: dừng mô hình thị giác trước khi nạp mô hình ngôn ngữ
            llm::stop_resident(&st).await;
        }

        for case in &cases {
            let id = case["id"].as_str().unwrap_or("?");
            let code = case["code"].as_str().unwrap();
            let command = case["command"].as_str().unwrap();
            let p = &preps[code];
            let t = Instant::now();
            let mut llm_ms = 0u128;
            let outcome: Result<(Value, Applied, bool), String> = if mode == "B" {
                let scene = scenes.get(code).cloned().flatten();
                let r = ai_plan::plan(
                    &st,
                    PlanInput {
                        command,
                        recipe: &p.recipe,
                        proxy: &p.proxy,
                        scene: scene.as_ref(),
                        people: p.people.clone(),
                        masks: p.sm.as_ref(),
                        as_shot_kelvin: p.kelvin,
                        user_id: "test-user",
                        image_id: "test-image",
                        revision: 0,
                    },
                )
                .await;
                match r {
                    Ok(plan) => {
                        llm_ms = plan.timings.get("llm_ms").copied().unwrap_or(0) as u128;
                        Ok((plan.verified.recipe.clone(), plan.applied.clone(), plan.neutral))
                    }
                    Err(e) => Err(format!("{}", e.code)),
                }
            } else {
                let obj: Map<String, Value> = p.recipe.as_object().cloned().unwrap_or_default();
                match edp_analyze::analyze(&p.proxy, &NormalizeParams::default()) {
                    Err(e) => Err(format!("phân tích: {e:?}")),
                    Ok(a) => {
                        let exposure = value_of(&obj, "whole", "exposure", p.kelvin);
                        let report = ai_edit::report_of(&a, exposure, p.people.clone());
                        let current: BTreeMap<String, f64> = WHOLE_KEYS.iter().map(|k| (k.to_string(), value_of(&obj, "whole", k, p.kelvin))).collect();
                        let tl = Instant::now();
                        let parsed = ai_edit::run_report(&st, command, &report, &current).await;
                        llm_ms = tl.elapsed().as_millis();
                        match parsed {
                            Err(e) => Err(format!("{}", e.code)),
                            Ok(parsed) => {
                                let applied = apply_ai(&p.recipe, &parsed.edits, &parsed.effects, p.kelvin, p.people.is_some());
                                let neutral = parsed.neutral;
                                Ok((applied.recipe.clone(), applied, neutral))
                            }
                        }
                    }
                }
            };
            let total = t.elapsed().as_millis();
            let line = match outcome {
                Err(code) => {
                    // lỗi chất lượng đầu ra (không phải hạ tầng) được ghi là hỏng nhưng không tính là lỗi mô hình không trả lời
                    let infra = code != "LLM_BAD_OUTPUT" && code != "PLAN_RENDER_FAILED";
                    if infra {
                        infra_total += 1;
                    }
                    counts.2 += 1;
                    format!("[{id}] {mode} hỏng {total} ms | {command} | {} {code}", if infra { "LỖI HẠ TẦNG" } else { "lỗi đầu ra" })
                }
                Ok((after, applied, _neutral)) => {
                    let edits_fx = summary(&applied);
                    let g = grade(case, &p.recipe, &after, p);
                    match g.status {
                        Status::Pass => counts.0 += 1,
                        Status::Fail => counts.1 += 1,
                        Status::Broken => counts.2 += 1,
                    }
                    let st_s = match g.status {
                        Status::Pass => "đạt",
                        Status::Fail => "trượt",
                        Status::Broken => "hỏng",
                    };
                    format!(
                        "[{id}] {mode} {st_s} {total} ms (LLM {llm_ms} ms) | {command} | {} | {} | sửa: {} | hiệu ứng: {}",
                        if g.why.is_empty() { "-".into() } else { g.why.join("; ") },
                        g.nums.join("; "),
                        edits_fx.0,
                        edits_fx.1
                    )
                }
            };
            println!("{line}");
            log.push(line);
        }

        // dừng mô hình ngôn ngữ của chế độ này (luôn chạy: không có nhánh thoát sớm trong vòng ca)
        llm::stop_resident(&st).await;
        let head = format!(
            "split {split} | chế độ {mode} (prompt v{version}) | đạt {} / trượt {} / hỏng {} / tổng {} | lỗi hạ tầng tích lũy {infra_total}",
            counts.0,
            counts.1,
            counts.2,
            cases.len()
        );
        println!("{head}");
        let body = format!("{head}\n{}\n", log.join("\n"));
        let path = log_dir.join(format!("ai_img_{split}_{mode}.log"));
        std::fs::write(&path, body).expect("ghi báo cáo");
        println!("ghi: {}", path.display());
    }

    let _ = std::fs::remove_dir_all(&work);
    assert_eq!(infra_total, 0, "có {infra_total} lỗi hạ tầng (mô hình không trả lời)");
}
