//! Đo chế độ AI chỉnh ảnh (GĐ1d10c, GĐ1d10d spec mục 2.4), chấm cả thanh (`expect`) và hiệu ứng (`expect_effects`).
//! Chạy: đặt `EDP_LLAMA_SERVER`, `EDP_LLM_MODEL`, `EDP_AI_EVAL_SPLIT` (`dev`, `test` hoặc `blind`); tùy chọn `EDP_AI_EDIT_PROMPT_VERSION` (mặc định 2 trong test này; máy chủ mặc định 3),
//! `EDP_AI_EVAL_FILE` (đường dẫn tệp bộ đo; mặc định bộ v2 nhúng sẵn), rồi
//! `cargo test -p edp-api --test ai_edit_fx_real -j 1 -- --test-threads=1 --nocapture`. Thiếu `EDP_AI_EVAL_SPLIT` thì test bỏ qua.
//! Không assert ngưỡng: kết quả được đọc và ghi vào `target\review\d10d\eval_<tên tệp>_<split>.json`; cổng do người chạy đối chiếu với spec.
use edp_api::ai_edit::{self, Edit, FxOp, Photo};
use edp_api::{AppState, Config, Store};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

const EVAL: &str = include_str!("data/ai_edit_eval_v2.json");
const OUT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/review/d10d");

fn rnd() -> String {
    let mut b = [0u8; 6];
    getrandom::fill(&mut b).unwrap();
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn photo_of(v: Option<&Value>) -> Photo {
    let s = |k: &str, opts: [&'static str; 3], def: &'static str| -> &'static str {
        v.and_then(|p| p[k].as_str()).and_then(|x| opts.into_iter().find(|o| *o == x)).unwrap_or(def)
    };
    let b = |k: &str| v.and_then(|p| p[k].as_bool()).unwrap_or(false);
    Photo {
        brightness: s("brightness", ["dark", "normal", "bright"], "normal"),
        contrast: s("contrast", ["low", "normal", "high"], "normal"),
        highlights_clipped: b("highlights_clipped"),
        shadows_clipped: b("shadows_clipped"),
        saturation: s("saturation", ["low", "normal", "high"], "normal"),
        cast: s("cast", ["cool", "neutral", "warm"], "neutral"),
    }
}

/// Trường `want` (chuỗi hoặc mảng chuỗi) có chứa `have` không; vắng `want` thì luôn đúng.
fn field_ok(want: &Value, have: Option<&str>) -> bool {
    match want {
        Value::Null => true,
        Value::String(s) => have == Some(s.as_str()),
        Value::Array(a) => a.iter().any(|x| have == x.as_str()),
        _ => false,
    }
}

fn matches_edit(e: &Edit, m: &Value) -> bool {
    if !field_ok(&m["scope"], Some(&e.scope)) || !field_ok(&m["param"], Some(&e.param)) || !field_ok(&m["band"], e.band.as_deref()) || !field_ok(&m["channel"], e.channel.as_deref()) {
        return false;
    }
    if let Some(sign) = m["sign"].as_i64() {
        if (e.level as i64).signum() != sign {
            return false;
        }
    }
    if let Some(min) = m["min_abs"].as_i64() {
        if (e.level.abs() as i64) < min {
            return false;
        }
    }
    if let Some(max) = m["max_abs"].as_i64() {
        if (e.level.abs() as i64) > max {
            return false;
        }
    }
    true
}

fn matches_fx(f: &FxOp, m: &Value) -> bool {
    field_ok(&m["preset"], Some(&f.preset)) && field_ok(&m["action"], Some(&f.action)) && field_ok(&m["color"], Some(&f.color)) && field_ok(&m["from"], Some(&f.from)) && field_ok(&m["amount"], Some(&f.amount))
}

/// Chấm một câu. Trung tính: không thanh và không hiệu ứng. Khác: mọi `expect` và `expect_effects` có một mục khớp; không mục nào khớp `forbid`/`forbid_effects`;
/// `strict` thì hiệu ứng thừa (không khớp mục nào của `expect_effects`) là sai.
fn grade(case: &Value, edits: &[Edit], effects: &[FxOp]) -> (bool, String) {
    if case["neutral"].as_bool() == Some(true) {
        return if edits.is_empty() && effects.is_empty() {
            (true, String::new())
        } else {
            (false, format!("đáng lẽ trung tính: {} thanh, {} hiệu ứng", edits.len(), effects.len()))
        };
    }
    let mut why = Vec::new();
    for (i, m) in case["expect"].as_array().into_iter().flatten().enumerate() {
        if !edits.iter().any(|e| matches_edit(e, m)) {
            why.push(format!("thiếu expect[{i}]"));
        }
    }
    for (i, m) in case["forbid"].as_array().into_iter().flatten().enumerate() {
        if edits.iter().any(|e| matches_edit(e, m)) {
            why.push(format!("dính forbid[{i}]"));
        }
    }
    let want_fx = case["expect_effects"].as_array().cloned().unwrap_or_default();
    for (i, m) in want_fx.iter().enumerate() {
        if !effects.iter().any(|f| matches_fx(f, m)) {
            why.push(format!("thiếu expect_effects[{i}]"));
        }
    }
    for (i, m) in case["forbid_effects"].as_array().into_iter().flatten().enumerate() {
        if effects.iter().any(|f| matches_fx(f, m)) {
            why.push(format!("dính forbid_effects[{i}]"));
        }
    }
    if case["strict"].as_bool() == Some(true) {
        for f in effects {
            if !want_fx.iter().any(|m| matches_fx(f, m)) {
                why.push(format!("hiệu ứng thừa {}/{}", f.preset, f.action));
            }
        }
    }
    (why.is_empty(), why.join("; "))
}

#[tokio::test]
async fn real_ai_edit_fx_eval() {
    let Ok(split) = std::env::var("EDP_AI_EVAL_SPLIT") else {
        println!("bỏ qua: không đặt EDP_AI_EVAL_SPLIT (dev hoặc test)");
        return;
    };
    assert!(split == "dev" || split == "test" || split == "blind", "EDP_AI_EVAL_SPLIT phải là dev, test hoặc blind");
    let llama = std::env::var("EDP_LLAMA_SERVER").expect("thiếu EDP_LLAMA_SERVER");
    let model = std::env::var("EDP_LLM_MODEL").expect("thiếu EDP_LLM_MODEL");
    let version = std::env::var("EDP_AI_EDIT_PROMPT_VERSION").unwrap_or_else(|_| "2".into());
    // tệp bộ đo: mặc định bộ v2 nhúng; đọc lúc chạy nếu đặt EDP_AI_EVAL_FILE
    let (eval_text, eval_name) = match std::env::var("EDP_AI_EVAL_FILE") {
        Ok(p) => {
            let name = PathBuf::from(&p).file_stem().unwrap().to_string_lossy().into_owned();
            (std::fs::read_to_string(&p).expect("đọc EDP_AI_EVAL_FILE"), name)
        }
        Err(_) => (EVAL.to_string(), "ai_edit_eval_v2".to_string()),
    };
    let dir = std::env::temp_dir().join(format!("edp-ai-fx-eval-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let data = dir.to_string_lossy().into_owned();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(data.clone()),
        "EDP_LLAMA_SERVER" => Some(llama.clone()),
        "EDP_LLM_MODEL" => Some(model.clone()),
        "EDP_AI_EDIT_PROMPT_VERSION" => Some(version.clone()),
        _ => None,
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let st = AppState::new(store, Arc::new(cfg), edp_api::system_clock());

    let doc: Value = serde_json::from_str(&eval_text).unwrap();
    let cases: Vec<&Value> = doc["cases"].as_array().unwrap().iter().filter(|c| c["split"] == split.as_str()).collect();
    assert!(!cases.is_empty());

    let mut rows = Vec::new();
    // nhóm: (đạt, tổng); khóa "old" là 56 câu cũ, "fx" là câu hiệu ứng mới
    let mut by_group: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    let (mut old_pass, mut old_total, mut fx_pass, mut fx_total) = (0u32, 0u32, 0u32, 0u32);
    let mut failed: Vec<String> = Vec::new();
    for c in &cases {
        let current: BTreeMap<String, f64> = c["current"].as_object().into_iter().flatten().filter_map(|(k, v)| v.as_f64().map(|x| (k.clone(), x))).collect();
        let photo = photo_of(c.get("photo"));
        let id = c["id"].as_str().unwrap().to_string();
        let is_fx = id.starts_with('f');
        let t = Instant::now();
        let out = ai_edit::run(&st, c["command"].as_str().unwrap(), &photo, &current).await;
        let ms = t.elapsed().as_millis() as u64;
        let (ok, why, edits, effects, analysis, unsupported) = match out {
            Ok(p) => {
                let (ok, why) = grade(c, &p.edits, &p.effects);
                (ok, why, p.edits, p.effects, p.analysis, p.unsupported)
            }
            Err(e) => (false, format!("lỗi API: {}", e.code), Vec::new(), Vec::new(), String::new(), Vec::new()),
        };
        let g = by_group.entry(c["group"].as_str().unwrap_or("?").to_string()).or_insert((0, 0));
        g.1 += 1;
        if ok {
            g.0 += 1;
        }
        if is_fx {
            fx_total += 1;
            fx_pass += ok as u32;
        } else {
            old_total += 1;
            old_pass += ok as u32;
        }
        if !ok {
            failed.push(format!("{id} ({})", c["command"].as_str().unwrap()));
        }
        println!("[{id}] {} {ms} ms | {} | {why}", if ok { "PASS" } else { "FAIL" }, c["command"].as_str().unwrap());
        rows.push(json!({"id": id, "group": c["group"], "command": c["command"], "pass": ok, "why": why, "ms": ms, "analysis": analysis, "edits": edits, "effects": effects, "unsupported": unsupported}));
    }
    let total = cases.len() as u32;
    let groups: Value = by_group.iter().map(|(k, (p, n))| (k.clone(), json!({"pass": p, "total": n}))).collect::<serde_json::Map<_, _>>().into();
    let report = json!({
        "version": version,
        "split": split,
        "old": {"pass": old_pass, "total": old_total},
        "fx": {"pass": fx_pass, "total": fx_total},
        "passed": old_pass + fx_pass,
        "total": total,
        "groups": groups,
        "failed": failed,
        "cases": rows,
    });
    std::fs::create_dir_all(OUT_DIR).unwrap();
    let path = PathBuf::from(OUT_DIR).join(format!("eval_{eval_name}_{split}.json"));
    std::fs::write(&path, serde_json::to_string_pretty(&report).unwrap()).unwrap();
    println!("prompt v{version} | {split}: cũ {old_pass}/{old_total} | hiệu ứng {fx_pass}/{fx_total} | nhóm: {groups}");
    println!("sai: {}", failed.join(" | "));
    println!("ghi: {}", path.display());
    // máy chủ mô hình chạy sẵn (GĐ1d10d): dừng để test thoát và không giữ tệp exe
    edp_api::llm::stop_resident(&st).await;
    let _ = std::fs::remove_dir_all(&dir);
}
