//! Đo ngữ cảnh chế độ AI chỉnh ảnh (GĐ1d11a, spec mục 3): báo cáo ảnh + thanh + lệnh → hành động, chấm theo `expect`, `forbid`, `neutral`, `max_items`.
//! Chạy: đặt `EDP_LLAMA_SERVER`, `EDP_LLM_MODEL`, `EDP_AI_CTX_FILE` (đường dẫn tệp bộ đo), tùy chọn `EDP_AI_CTX_VERSION` (3 hoặc 4; mặc định 4), rồi
//! `cargo test -j 1 -p edp-api --test ai_ctx_real -- --nocapture --test-threads=1`. Thiếu `EDP_AI_CTX_FILE` thì bỏ qua.
//! Không assert ngưỡng: in từng ca và tổng, ghi `target/review/d11a/<tên tệp>_v<version>.log`. v3 nhận báo cáo đổi thành nhãn `Photo` của v3.
use edp_api::ai_edit::{self, Edit, FxOp, Photo, PhotoReport};
use edp_api::{AppState, Config, Store};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

const OUT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/review/d11a");

fn rnd() -> String {
    let mut b = [0u8; 6];
    getrandom::fill(&mut b).unwrap();
    b.iter().map(|x| format!("{x:02x}")).collect()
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
    field_ok(&m["scope"], Some(&e.scope))
        && field_ok(&m["param"], Some(&e.param))
        && field_ok(&m["band"], e.band.as_deref())
        && field_ok(&m["channel"], e.channel.as_deref())
        && m["sign"].as_i64().is_none_or(|s| (e.level as i64).signum() == s)
}

/// Ràng buộc đơn: `{effect:{preset,action}}` là hiệu ứng; `{any:[...]}` là một trong các mục; còn lại là sửa.
fn satisfied(c: &Value, edits: &[Edit], effects: &[FxOp]) -> bool {
    if let Some(arr) = c["any"].as_array() {
        return arr.iter().any(|x| satisfied(x, edits, effects));
    }
    if let Some(fx) = c.get("effect") {
        return effects.iter().any(|f| field_ok(&fx["preset"], Some(&f.preset)) && field_ok(&fx["action"], Some(&f.action)));
    }
    edits.iter().any(|e| matches_edit(e, c))
}

/// Chấm một ca. Trung tính: không sửa và không hiệu ứng. Khác: mọi `expect` thỏa; không `forbid` nào dính; số mục không vượt `max_items`.
/// Sửa thừa ngoài `expect` không làm hỏng ca.
fn grade(case: &Value, edits: &[Edit], effects: &[FxOp]) -> (bool, String) {
    let mut why = Vec::new();
    if case["neutral"].as_bool() == Some(true) {
        if !edits.is_empty() || !effects.is_empty() {
            why.push(format!("đáng lẽ trung tính: {} sửa, {} hiệu ứng", edits.len(), effects.len()));
        }
        return (why.is_empty(), why.join("; "));
    }
    for (i, c) in case["expect"].as_array().into_iter().flatten().enumerate() {
        if !satisfied(c, edits, effects) {
            why.push(format!("thiếu expect[{i}]"));
        }
    }
    for (i, c) in case["forbid"].as_array().into_iter().flatten().enumerate() {
        if edits.iter().any(|e| matches_edit(e, c)) {
            why.push(format!("dính forbid[{i}]"));
        }
    }
    // no_effects: ca chỉ đạt khi không có hiệu ứng nào (lệnh chỉ nói về thanh, GĐ1d11a vòng 2)
    if case["no_effects"].as_bool() == Some(true) && !effects.is_empty() {
        why.push(format!("thừa {} hiệu ứng (no_effects)", effects.len()));
    }
    if let Some(max) = case["max_items"].as_u64() {
        let n = (edits.len() + effects.len()) as u64;
        if n > max {
            why.push(format!("{n} mục > max_items {max}"));
        }
    }
    (why.is_empty(), why.join("; "))
}

/// Đổi báo cáo v4 thành nhãn `Photo` của v3 (như mô tả ở spec mục 3).
fn photo_v3(r: &PhotoReport) -> Photo {
    Photo {
        brightness: match r.brightness.as_str() {
            "very_dark" | "dark" => "dark",
            "bright" | "very_bright" => "bright",
            _ => "normal",
        },
        contrast: match r.contrast.as_str() {
            "low" => "low",
            "high" => "high",
            _ => "normal",
        },
        highlights_clipped: r.highlights_clipped_pct > 2.0,
        shadows_clipped: r.shadows_clipped_pct > 10.0,
        saturation: match r.saturation.as_str() {
            "muted" => "low",
            "vivid" => "high",
            _ => "normal",
        },
        cast: match r.cast.as_str() {
            "warm" => "warm",
            "cool" => "cool",
            _ => "neutral",
        },
    }
}

fn summary(edits: &[Edit], effects: &[FxOp]) -> String {
    let e: Vec<String> = edits
        .iter()
        .map(|e| {
            let hsl = match (&e.band, &e.channel) {
                (Some(b), Some(c)) => format!(" {b}.{c}"),
                _ => String::new(),
            };
            format!("{}.{}{hsl} {:+}", e.scope, e.param, e.level)
        })
        .collect();
    let f: Vec<String> = effects.iter().map(|f| format!("{}/{}", f.preset, f.action)).collect();
    format!("sửa [{}] hiệu ứng [{}]", e.join(", "), f.join(", "))
}

#[tokio::test]
async fn real_ai_ctx_eval() {
    let Ok(file) = std::env::var("EDP_AI_CTX_FILE") else {
        println!("bỏ qua: không đặt EDP_AI_CTX_FILE");
        return;
    };
    let llama = std::env::var("EDP_LLAMA_SERVER").expect("thiếu EDP_LLAMA_SERVER");
    let model = std::env::var("EDP_LLM_MODEL").expect("thiếu EDP_LLM_MODEL");
    let version: u8 = std::env::var("EDP_AI_CTX_VERSION").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
    assert!((3..=6).contains(&version), "EDP_AI_CTX_VERSION phải là 3, 4, 5 hoặc 6");
    let text = std::fs::read_to_string(&file).expect("đọc EDP_AI_CTX_FILE");
    let stem = PathBuf::from(&file).file_stem().unwrap().to_string_lossy().into_owned();
    let doc: Value = serde_json::from_str(&text).unwrap();
    let cases = doc["cases"].as_array().expect("tệp bộ đo có mảng cases");

    let dir = std::env::temp_dir().join(format!("edp-ai-ctx-{}", rnd()));
    std::fs::create_dir_all(&dir).unwrap();
    let data = dir.to_string_lossy().into_owned();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(data.clone()),
        "EDP_LLAMA_SERVER" => Some(llama.clone()),
        "EDP_LLM_MODEL" => Some(model.clone()),
        "EDP_AI_EDIT_PROMPT_VERSION" => Some(version.to_string()),
        "EDP_LLM_CTX" => std::env::var("EDP_LLM_CTX").ok(),
        _ => None,
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let st = AppState::new(store, Arc::new(cfg), edp_api::system_clock());

    let mut log = String::new();
    let mut by_group: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    let (mut pass, mut total) = (0u32, 0u32);
    let t_all = Instant::now();
    for c in cases {
        let id = c["id"].as_str().unwrap_or("?");
        let group = c["group"].as_str().unwrap_or("?");
        let command = c["command"].as_str().unwrap();
        let report: PhotoReport = serde_json::from_value(c["report"].clone()).expect("báo cáo ảnh hợp lệ");
        let current: BTreeMap<String, f64> = c["current"].as_object().into_iter().flatten().filter_map(|(k, v)| v.as_f64().map(|x| (k.clone(), x))).collect();
        let t = Instant::now();
        let out = if version >= 4 {
            ai_edit::run_report(&st, command, &report, &current).await
        } else {
            ai_edit::run(&st, command, &photo_v3(&report), &current).await
        };
        let ms = t.elapsed().as_millis();
        let (ok, why, shown) = match out {
            Ok(p) => {
                let (ok, why) = grade(c, &p.edits, &p.effects);
                (ok, why, format!("{} | {}", summary(&p.edits, &p.effects), p.analysis))
            }
            Err(e) => (false, format!("lỗi API: {}", e.code), String::new()),
        };
        total += 1;
        pass += ok as u32;
        let g = by_group.entry(group.to_string()).or_insert((0, 0));
        g.1 += 1;
        g.0 += ok as u32;
        let line = format!("[{id}] {} {ms} ms | {group} | {command} | {shown} | {why}", if ok { "PASS" } else { "FAIL" });
        println!("{line}");
        log.push_str(&line);
        log.push('\n');
    }
    let groups = by_group.iter().map(|(k, (p, n))| format!("{k} {p}/{n}")).collect::<Vec<_>>().join(", ");
    let head = format!("prompt v{version} | {stem}: {pass}/{total} | nhóm: {groups} | {:.0} s", t_all.elapsed().as_secs_f64());
    println!("{head}");
    log = format!("{head}\n{log}");
    std::fs::create_dir_all(OUT_DIR).unwrap();
    let path = PathBuf::from(OUT_DIR).join(format!("{stem}_v{version}.log"));
    std::fs::write(&path, &log).unwrap();
    println!("ghi: {}", path.display());
    // máy chủ mô hình chạy sẵn: dừng để test thoát và không giữ tệp exe
    edp_api::llm::stop_resident(&st).await;
    let _ = std::fs::remove_dir_all(&dir);
}
