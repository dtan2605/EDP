//! Đo chất lượng chế độ AI chỉnh ảnh với mô hình thật (GĐ1d8a, spec mục 6). Gọi `ai_edit::run` trực tiếp, tuần tự, từng câu một lần `llama-server`.
//! Chạy: đặt `EDP_LLAMA_SERVER`, `EDP_LLM_MODEL` và `EDP_AI_EVAL_SPLIT` (`dev` hoặc `test`), rồi
//! `cargo test -p edp-api --test ai_edit_real -j 1 -- --test-threads=1 --nocapture`. Thiếu `EDP_AI_EVAL_SPLIT` thì test bỏ qua (để `cargo test --workspace` không phụ thuộc mô hình).
//! `dev`: chỉ in và ghi kết quả (được chỉnh prompt theo đó). `test`: chạy MỘT lần sau khi chốt prompt; đòi tổng ≥ 70% và nhóm `neutral` 100% (ngưỡng đặt trước).
//! Ghi `target\review\g1d8a\eval_<split>.json`.
use edp_api::ai_edit::{self, Edit, Photo};
use edp_api::{AppState, Config, Store};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

const EVAL: &str = include_str!("data/ai_edit_eval.json");
const OUT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/review/g1d8a");
const MIN_OVERALL: f64 = 0.70;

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

fn matches(e: &Edit, m: &Value) -> bool {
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

/// Đạt khi: `neutral` thì không có edit; ngược lại mọi `expect` có ít nhất một edit khớp và không edit nào khớp `forbid`.
fn grade(case: &Value, edits: &[Edit]) -> (bool, String) {
    if case["neutral"].as_bool() == Some(true) {
        return if edits.is_empty() { (true, String::new()) } else { (false, format!("đáng lẽ trung tính, có {} edit", edits.len())) };
    }
    let mut why = Vec::new();
    for (i, m) in case["expect"].as_array().into_iter().flatten().enumerate() {
        if !edits.iter().any(|e| matches(e, m)) {
            why.push(format!("thiếu expect[{i}]"));
        }
    }
    for (i, m) in case["forbid"].as_array().into_iter().flatten().enumerate() {
        if edits.iter().any(|e| matches(e, m)) {
            why.push(format!("dính forbid[{i}]"));
        }
    }
    (why.is_empty(), why.join("; "))
}

#[tokio::test]
async fn real_ai_edit_eval() {
    let Ok(split) = std::env::var("EDP_AI_EVAL_SPLIT") else {
        println!("bỏ qua: không đặt EDP_AI_EVAL_SPLIT (dev hoặc test)");
        return;
    };
    assert!(split == "dev" || split == "test", "EDP_AI_EVAL_SPLIT phải là dev hoặc test");
    let llama = std::env::var("EDP_LLAMA_SERVER").expect("thiếu EDP_LLAMA_SERVER");
    let model = std::env::var("EDP_LLM_MODEL").expect("thiếu EDP_LLM_MODEL");
    let dir = std::env::temp_dir().join(format!("edp-ai-eval-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let data = dir.to_string_lossy().into_owned();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(data.clone()),
        "EDP_LLAMA_SERVER" => Some(llama.clone()),
        "EDP_LLM_MODEL" => Some(model.clone()),
        // ghim v1: bộ đo 56 câu GĐ1d8a được chạy với prompt v1 (tái lập được)
        "EDP_AI_EDIT_PROMPT_VERSION" => Some("1".into()),
        _ => None,
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let st = AppState::new(store, Arc::new(cfg), edp_api::system_clock());

    let doc: Value = serde_json::from_str(EVAL).unwrap();
    let cases: Vec<&Value> = doc["cases"].as_array().unwrap().iter().filter(|c| c["split"] == split.as_str()).collect();
    assert!(!cases.is_empty());

    let mut rows = Vec::new();
    let mut by_group: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    let mut passed = 0u32;
    for c in &cases {
        let current: BTreeMap<String, f64> = c["current"].as_object().into_iter().flatten().filter_map(|(k, v)| v.as_f64().map(|x| (k.clone(), x))).collect();
        let photo = photo_of(c.get("photo"));
        let t = Instant::now();
        let out = ai_edit::run(&st, c["command"].as_str().unwrap(), &photo, &current).await;
        let ms = t.elapsed().as_millis() as u64;
        let (ok, why, edits, analysis, unsupported) = match out {
            Ok(p) => {
                let (ok, why) = grade(c, &p.edits);
                (ok, why, p.edits, p.analysis, p.unsupported)
            }
            Err(e) => (false, format!("lỗi API: {}", e.code), Vec::new(), String::new(), Vec::new()),
        };
        let g = by_group.entry(c["group"].as_str().unwrap_or("?").to_string()).or_insert((0, 0));
        g.1 += 1;
        if ok {
            g.0 += 1;
            passed += 1;
        }
        println!("[{}] {} {} ms | {} | {}", c["id"].as_str().unwrap(), if ok { "PASS" } else { "FAIL" }, ms, c["command"].as_str().unwrap(), why);
        rows.push(json!({"id": c["id"], "group": c["group"], "command": c["command"], "pass": ok, "why": why, "ms": ms, "analysis": analysis, "edits": edits, "unsupported": unsupported}));
    }
    let total = cases.len() as u32;
    let rate = passed as f64 / total as f64;
    let groups: Value = by_group.iter().map(|(k, (p, n))| (k.clone(), json!({"pass": p, "total": n}))).collect::<serde_json::Map<_, _>>().into();
    let report = json!({"split": split, "passed": passed, "total": total, "rate": rate, "groups": groups, "cases": rows});
    std::fs::create_dir_all(OUT_DIR).unwrap();
    let path = PathBuf::from(OUT_DIR).join(format!("eval_{split}.json"));
    std::fs::write(&path, serde_json::to_string_pretty(&report).unwrap()).unwrap();
    println!("{split}: {passed}/{total} = {:.1}% | nhóm: {}", rate * 100.0, groups);
    println!("ghi: {}", path.display());
    let _ = std::fs::remove_dir_all(&dir);

    if split == "test" {
        let neutral = by_group.get("neutral").copied().unwrap_or((0, 0));
        assert!(rate >= MIN_OVERALL, "tổng {:.1}% < {:.0}% (ngưỡng đặt trước)", rate * 100.0, MIN_OVERALL * 100.0);
        assert_eq!(neutral.0, neutral.1, "nhóm neutral phải 100% ({}/{})", neutral.0, neutral.1);
    }
}
