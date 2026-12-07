//! Đối chiếu `apply_ai` với fixtures do web sinh (GĐ1d18 Task 1). Bước 2b: mọi 176 ca, có hiệu ứng.
//! So `recipe_out` (số thực sai ≤ 1e-9), danh sách đề xuất thanh (phạm vi, khóa, từ, đến) và số hiệu ứng đã áp (`why` vắng).

use edp_api::ai_apply::apply_ai;
use edp_api::ai_edit::{Edit, FxOp};
use serde_json::Value;
use std::collections::BTreeSet;

const FIXTURES: &str = include_str!("data/ai_apply_fixtures.json");

fn edit_of(v: &Value) -> Edit {
    Edit {
        scope: v["scope"].as_str().unwrap().to_string(),
        param: v["param"].as_str().unwrap().to_string(),
        band: v["band"].as_str().map(str::to_string),
        channel: v["channel"].as_str().map(str::to_string),
        level: v["level"].as_i64().unwrap() as i32,
        reason: v["reason"].as_str().unwrap_or("").to_string(),
    }
}

fn fx_of(v: &Value) -> FxOp {
    let s = |k: &str| v[k].as_str().unwrap().to_string();
    FxOp { preset: s("preset"), action: s("action"), color: s("color"), from: s("from"), amount: s("amount"), reason: v["reason"].as_str().unwrap_or("").to_string() }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9
}

/// Khác biệt đầu tiên giữa hai JSON (thứ tự khóa không quan trọng; số so theo sai số). `None` là bằng nhau.
fn json_diff(a: &Value, b: &Value, p: &str) -> Option<String> {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64()?, y.as_f64()?);
            (!close(x, y)).then(|| format!("{p}: {x} != {y}"))
        }
        (Value::Object(x), Value::Object(y)) => {
            let keys: BTreeSet<&String> = x.keys().chain(y.keys()).collect();
            keys.into_iter().find_map(|k| match (x.get(k), y.get(k)) {
                (Some(u), Some(v)) => json_diff(u, v, &format!("{p}.{k}")),
                _ => Some(format!("{p}.{k}: chỉ một bên có khóa")),
            })
        }
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                return Some(format!("{p}: độ dài {} != {}", x.len(), y.len()));
            }
            x.iter().zip(y).enumerate().find_map(|(i, (u, v))| json_diff(u, v, &format!("{p}[{i}]")))
        }
        _ => (a != b).then(|| format!("{p}: {a} != {b}")),
    }
}

#[test]
fn tat_ca_ca_khop_web() {
    let cases: Vec<Value> = serde_json::from_str(FIXTURES).expect("fixtures là JSON mảng");
    let mut checked = 0;
    let mut loi: Vec<String> = Vec::new();
    for c in &cases {
        let name = c["name"].as_str().unwrap();
        checked += 1;
        let edits: Vec<Edit> = c["ai"]["edits"].as_array().unwrap().iter().map(edit_of).collect();
        let fxs: Vec<FxOp> = c["ai"]["effects"].as_array().unwrap().iter().map(fx_of).collect();
        let out = apply_ai(&c["recipe_in"], &edits, &fxs, c["as_shot_kelvin"].as_f64().unwrap(), c["has_person"].as_bool().unwrap());
        if let Some(d) = json_diff(&out.recipe, &c["recipe_out"], "recipe") {
            loi.push(format!("[{name}] {d}"));
        }
        let want = c["proposals"].as_array().unwrap();
        if want.len() != out.sliders.len() {
            loi.push(format!("[{name}] số đề xuất {} != {}", out.sliders.len(), want.len()));
        } else {
            for (w, g) in want.iter().zip(&out.sliders) {
                let same = w["scope"].as_str() == Some(g.scope.as_str())
                    && w["key"].as_str() == Some(g.key.as_str())
                    && close(w["from"].as_f64().unwrap(), g.from)
                    && close(w["to"].as_f64().unwrap(), g.to);
                if !same {
                    loi.push(format!("[{name}] đề xuất {}:{} {}→{} != fixture {} {}→{}", g.scope, g.key, g.from, g.to, w["key"], w["from"], w["to"]));
                }
            }
        }
        // hiệu ứng đã áp: số mục fixture có `why` vắng (null)
        let want_fx = c["effects"].as_array().unwrap().iter().filter(|e| e["why"].is_null()).count();
        if want_fx != out.effects.len() {
            loi.push(format!("[{name}] số hiệu ứng đã áp {} != {}", out.effects.len(), want_fx));
        }
    }
    for l in &loi {
        eprintln!("{l}");
    }
    eprintln!("khớp {checked} / {} ca", cases.len());
    assert!(loi.is_empty(), "{} chỗ lệch", loi.len());
    assert_eq!(checked, cases.len());
}
