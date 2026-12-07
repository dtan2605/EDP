//! Đổi đầu ra AI thành thay đổi trên Recipe, khớp web (GĐ1d18 bước 2a: thanh toàn ảnh và thanh vùng).
//! Hành vi nguồn: `web/src/editor/commands/aiEdits.ts` (`editsToChanges`, `proposalsFromEdits`), `interpret.ts` (`proposalsFrom`),
//! `ProposalList.tsx` (`whyNot`), `EditorWorkspace.tsx` (`onCommand`), `recipeEdit.ts`, `regions.ts`, `wb.ts`.
//! Làm việc trên JSON của Recipe để `recipe_out` so được với fixtures. Hiệu ứng (bước 2b): dựng thẳng đề xuất từ `FxOp`,
//! không tách câu; hành vi lấy từ `effectsFromAi` (aiEdits.ts), `interpret.ts` (`effectClause`, `lookClause`), `effectsEdit.ts`, `effectApply.ts`, `EffectProposalList.tsx` (`effectWhy`).

use crate::ai_edit::{Edit, FxOp};
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

type Obj = Map<String, Value>;

/// Bảng mẫu dùng chung với TS (`themes/effect-presets.json`), đọc một lần.
const PRESETS_JSON: &str = include_str!("../../../themes/effect-presets.json");

fn presets() -> &'static Value {
    static P: OnceLock<Value> = OnceLock::new();
    P.get_or_init(|| serde_json::from_str(PRESETS_JSON).expect("themes/effect-presets.json hợp lệ"))
}

/// Bước nhảy của một thanh (`steps` trong bảng mẫu, như `STEP` của lexicon.ts).
fn step(key: &str) -> f64 {
    presets().get("steps").and_then(|s| s.get(key)).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// Hệ số nhân theo mức AI (`ai_level_factor`): 1 → 0,5; 2 → 1; 3 → 2; khác thì 0 (như `LEVEL_FACTOR_AI[|mức|] ?? 0`).
fn level_factor(n: i32) -> f64 {
    presets().get("ai_level_factor").and_then(|f| f.get(n.to_string().as_str())).and_then(Value::as_f64).unwrap_or(0.0)
}

const HSL_BANDS: [&str; 8] = ["red", "orange", "yellow", "green", "aqua", "blue", "purple", "magenta"];
const MAX_LAYERS: usize = 16;
/// Thanh chỉ chế độ AI đổi được theo vùng bị khóa (`REGION_ONLY_UNSUPPORTED` của interpret.ts).
const REGION_ONLY_UNSUPPORTED: [&str; 3] = ["contrast", "highlights", "shadows"];

/// Khoảng, bước và mặc định của một thanh (`ControlSpec` / `SliderSpec`).
#[derive(Clone, Copy)]
struct Spec {
    min: f64,
    max: f64,
    step: f64,
    def: f64,
}
const WIDE: Spec = Spec { min: -100.0, max: 100.0, step: 1.0, def: 0.0 };
const KELVIN: Spec = Spec { min: 2000.0, max: 50000.0, step: 50.0, def: 6500.0 };
const TINT: Spec = Spec { min: -150.0, max: 150.0, step: 1.0, def: 0.0 };

/// Kết quả áp đề xuất AI (khớp các trường cần so với web).
#[derive(Debug, Clone, PartialEq)]
pub struct SliderChange {
    pub scope: String,
    pub key: String,
    pub from: f64,
    pub to: f64,
    pub reason: String,
    /// `true` khi thanh được áp vào Recipe (không bị cổng `why_not` chặn, không tại biên).
    pub applied: bool,
}
/// Hiệu ứng đã áp: `op` là `add`, `remove` hoặc `edit`; `what` là mẫu đơn hoặc nhóm (`sunlight`, `leaf`, `rim`, ...).
#[derive(Debug, Clone, PartialEq)]
pub struct EffectChange {
    pub op: String,
    pub what: String,
    pub reason: String,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    pub recipe: Value,
    /// Mọi đề xuất thanh (cả dòng không áp được), theo thứ tự gộp như web.
    pub sliders: Vec<SliderChange>,
    /// Chỉ hiệu ứng đã áp (đề xuất qua cổng `effectWhy`).
    pub effects: Vec<EffectChange>,
    /// Thao tác hiệu ứng không ra đề xuất (`mẫu/động từ: không ra đề xuất`) và đề xuất bị cổng chặn (`mẫu: lý do`).
    pub skipped: Vec<String>,
}

/// Thay đổi thô trước khi gộp (`Change` của interpret.ts; `key` luôn đặt tường minh).
#[derive(Clone)]
struct Change {
    scope: String,
    prop: String,
    key: String,
    delta: f64,
}

struct Proposal {
    scope: String,
    key: String,
    from: f64,
    to: f64,
    unsupported: bool,
    at_limit: bool,
    reason: String,
}

/// `editsToChanges`: mức → thay đổi theo bước × hệ số. `temp` toàn ảnh là khóa `kelvin`; HSL là `hsl-<dải>-<kênh>`.
fn edits_to_changes(edits: &[Edit]) -> Vec<Change> {
    edits
        .iter()
        .map(|e| {
            let sign = e.level.signum() as f64;
            let factor = level_factor(e.level.abs());
            let scope = e.scope.clone();
            if e.param == "hsl" {
                let band = e.band.clone().unwrap_or_default();
                let channel = e.channel.clone().unwrap_or_else(|| "sat".to_string());
                let st = match channel.as_str() {
                    "hue" => step("hslHue"),
                    "lum" => step("hslLum"),
                    _ => step("hslSat"),
                };
                return Change { scope, prop: "hsl".into(), key: format!("hsl-{band}-{channel}"), delta: sign * factor * st };
            }
            if e.param == "temp" {
                let (key, st) = if e.scope == "whole" { ("kelvin", step("kelvin")) } else { ("temp", step("temp")) };
                return Change { scope, prop: "temp".into(), key: key.into(), delta: sign * factor * st };
            }
            Change { scope, prop: e.param.clone(), key: e.param.clone(), delta: sign * factor * step(&e.param) }
        })
        .collect()
}

/// `proposalsFrom` + `proposalsFromEdits`: gộp trùng `phạm vi:khóa` (giữ thứ tự đầu), kẹp theo thanh, gắn lý do của mức đầu có lý do.
fn proposals_from(changes: &[Change], edits: &[Edit], r: &Obj, as_shot_kelvin: f64) -> Vec<Proposal> {
    let mut merged: Vec<Change> = Vec::new();
    for c in changes {
        match merged.iter_mut().find(|m| m.scope == c.scope && m.key == c.key) {
            Some(m) => m.delta += c.delta,
            None => merged.push(c.clone()),
        }
    }
    merged
        .iter()
        .map(|c| {
            let reason = edits
                .iter()
                .zip(changes)
                .find(|(e, ch)| ch.scope == c.scope && ch.key == c.key && !e.reason.is_empty())
                .map(|(e, _)| e.reason.clone())
                .unwrap_or_default();
            let unsupported = || Proposal { scope: c.scope.clone(), key: c.key.clone(), from: 0.0, to: 0.0, unsupported: true, at_limit: false, reason: reason.clone() };
            if c.scope != "whole" && c.prop != "hsl" && REGION_ONLY_UNSUPPORTED.contains(&c.prop.as_str()) {
                return unsupported();
            }
            // web: thanh không có spec thì `clampControl` lỗi; ở đây coi là không hỗ trợ (không xảy ra với tham số của schema)
            let Some(spec) = spec_of(&c.scope, &c.key) else { return unsupported() };
            let from = value_of(r, &c.scope, &c.key, as_shot_kelvin);
            let to = clamp_control(spec, from + c.delta);
            Proposal { scope: c.scope.clone(), key: c.key.clone(), from, to, unsupported: false, at_limit: to == from, reason: reason.clone() }
        })
        .collect()
}

/// `whyNot` (ProposalList.tsx) với trạng thái AI luôn sẵn sàng: không áp được thì trả lý do; `None` là áp được.
fn why_not(p: &Proposal, base_in: &Obj, has_person: bool, can_add: bool) -> Option<&'static str> {
    if p.unsupported {
        return Some("unsupported");
    }
    if p.at_limit {
        return Some("atLimit");
    }
    if p.scope != "whole" {
        if !has_person {
            return Some("noPerson");
        }
        if find_region_layer(base_in, &p.scope).is_none() && !can_add {
            return Some("limit");
        }
    }
    None
}

/// Đặt một thanh về `value`, kẹp theo khoảng của thanh và cùng hàm `apply_ai` dùng (GĐ1d18 bước 4: vòng sửa ×2).
pub fn set_slider(recipe: &Value, scope: &str, key: &str, value: f64, as_shot_kelvin: f64) -> Value {
    let mut r: Obj = recipe.as_object().cloned().unwrap_or_default();
    let v = spec_of(scope, key).map_or(value, |s| clamp_control(s, value));
    if scope == "whole" {
        apply_whole(&mut r, key, v, as_shot_kelvin);
    } else {
        set_region_value(&mut r, scope, key, v);
    }
    Value::Object(r)
}

/// Áp đề xuất AI lên Recipe (JSON) như `onCommand` của web: thanh trước, hiệu ứng sau (cùng thứ tự web).
/// `as_shot_kelvin` là Kelvin hiển thị khi cân bằng trắng là As shot; `has_person` quyết khóa hiệu ứng cần người.
pub fn apply_ai(recipe: &Value, edits: &[Edit], effects: &[FxOp], as_shot_kelvin: f64, has_person: bool) -> Applied {
    apply_ai_named(recipe, edits, effects, as_shot_kelvin, has_person, &[])
}

/// Áp AI với tên vùng lấy từ prompt. `region_names` chứa cặp `(mask.type, tên semantic)`;
/// hàm sẽ ưu tiên layer cùng loại có tên tương ứng, rồi mới tạo layer mới có tên đó.
pub fn apply_ai_named(
    recipe: &Value,
    edits: &[Edit],
    effects: &[FxOp],
    as_shot_kelvin: f64,
    has_person: bool,
    region_names: &[(String, String)],
) -> Applied {
    let base_in: Obj = recipe.as_object().cloned().unwrap_or_default();
    let props = proposals_from(&edits_to_changes(edits), edits, &base_in, as_shot_kelvin);
    let can_add = layers(&base_in).len() < MAX_LAYERS;
    let mut r = base_in.clone();
    let mut flags = Vec::with_capacity(props.len());
    for p in &props {
        let ok = why_not(p, &base_in, has_person, can_add).is_none();
        flags.push(ok);
        if !ok {
            continue;
        }
        if p.scope == "whole" {
            apply_whole(&mut r, &p.key, p.to, as_shot_kelvin);
        } else {
            let name = region_names.iter().find(|(scope, _)| scope == &p.scope).map(|(_, name)| name.as_str());
            set_region_value_named(&mut r, &p.scope, &p.key, p.to, name);
        }
    }
    let sliders = props
        .into_iter()
        .zip(flags)
        .map(|(p, applied)| SliderChange { scope: p.scope, key: p.key, from: p.from, to: p.to, reason: p.reason, applied })
        .collect();

    // hiệu ứng: đề xuất dựng từ `base_in` (như `effectsFromAi(ops, ctx)` với ctx của Recipe gốc), cổng `effectWhy` (ảnh đã sẵn sàng)
    let existing = fx_list(&base_in);
    let mut fxs: Vec<FxProp> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    for op in effects {
        match build_fx(op, &existing) {
            Some(p) => fxs.push(p),
            None => skipped.push(format!("{}/{}: không ra đề xuất", op.preset, op.action)),
        }
    }
    // `full`: đếm cộng dồn theo mọi đề xuất `add` (kể cả bị chặn), như vòng lặp cuối của effectsFromAi
    let mut n = existing.len();
    for p in fxs.iter_mut() {
        if p.op != "add" {
            continue;
        }
        let size = p.look.as_ref().map_or(1, |l| look_size(&l.id));
        p.full = n + size > MAX_EFFECTS;
        n += size;
    }
    let mut fx_out: Vec<EffectChange> = Vec::new();
    for p in fxs {
        match fx_why(&p, has_person) {
            None => {
                apply_fx(&mut r, &p);
                fx_out.push(EffectChange { op: p.op.to_string(), what: p.what.clone(), reason: p.reason.clone() });
            }
            Some(why) => skipped.push(format!("{}: {why}", p.what)),
        }
    }
    Applied { recipe: Value::Object(r), sliders, effects: fx_out, skipped }
}

// ---------- hiệu ứng (GĐ1d18 bước 2b) ----------

/// Bước nhảy cường độ khi mạnh hơn, yếu hơn (`EFFECT_STEP`).
const EFFECT_STEP: f64 = 20.0;
const MAX_EFFECTS: usize = 12;
/// Góc mặc định của nhóm mẫu khi câu không nêu hướng (`LOOK_ANGLE`).
const LOOK_ANGLE: f64 = 60.0;
/// Loại có `shape.angle` và loại có `shape.x`, `shape.y` (theo `EFFECT_SHAPE_FIELDS`).
const ANGLE_TYPES: [&str; 3] = ["rim", "halo", "linear"];
const XY_TYPES: [&str; 3] = ["radial", "flare", "rays"];
const ANGLE_SHAPE_TYPES: [&str; 5] = ["rim", "halo", "linear", "dapple", "window"];
const XY_SHAPE_TYPES: [&str; 5] = ["radial", "flare", "rays", "shafts", "window"];
const LOOK_IDS: [&str; 5] = ["sunlight", "backlight", "leaf", "window", "shafts"];

/// Mẫu AI → mẫu trong lexicon (`AI_PRESET_TO_LEXICON`); cụm tên được nhận lại đúng mẫu đó.
fn lexicon_preset(p: &str) -> &str {
    match p {
        "dapple" => "leaf",
        "rays" => "shafts",
        other => other,
    }
}

fn preset_def(id: &str) -> Option<&'static Value> {
    presets()["presets"].as_array()?.iter().find(|p| p["id"] == id)
}

fn look_def(id: &str) -> Option<&'static Value> {
    if LOOK_IDS.contains(&id) {
        presets()["looks"].get(id)
    } else {
        None
    }
}

fn look_size(id: &str) -> usize {
    look_def(id).and_then(|l| l["parts"].as_array()).map_or(0, |p| p.len())
}

/// Màu của mẫu (`EFFECT_COLORS`): (hue, sat); khác thì `None` (như `colorPhrase` vắng: câu không có màu).
fn color_def(name: &str) -> Option<(f64, f64)> {
    let c = presets()["colors"].as_array()?.iter().find(|c| c["name"] == name)?;
    Some((c["hue"].as_f64()?, c["sat"].as_f64()?))
}

/// Hướng (`EFFECT_DIRECTIONS` của lexicon.ts): góc, và điểm x, y nếu có.
struct Dir {
    name: &'static str,
    angle: f64,
    x: Option<f64>,
    y: Option<f64>,
}

fn dir_of(from: &str) -> Option<Dir> {
    let (name, angle, x, y) = match from {
        "top" => ("top", 0.0, None, Some(10.0)),
        "top_right" => ("top_right", 45.0, Some(85.0), Some(15.0)),
        "right" => ("right", 90.0, Some(90.0), None),
        "bottom_right" => ("bottom_right", 135.0, Some(85.0), Some(85.0)),
        "bottom" => ("bottom", 180.0, None, Some(90.0)),
        "bottom_left" => ("bottom_left", 225.0, Some(15.0), Some(85.0)),
        "left" => ("left", 270.0, Some(10.0), None),
        "top_left" => ("top_left", 315.0, Some(15.0), Some(15.0)),
        _ => return None,
    };
    Some(Dir { name, angle, x, y })
}

fn sun_angle(d: &str) -> f64 {
    presets()["sun"][d]["angle"].as_f64().unwrap_or(0.0)
}

fn sun_xy(d: &str) -> (f64, f64) {
    (presets()["sun"][d]["x"].as_f64().unwrap_or(0.0), presets()["sun"][d]["y"].as_f64().unwrap_or(0.0))
}

/// Đề xuất hiệu ứng đã dựng (`EffectProposal` của interpret.ts, phần cần để áp và gọi cổng `effectWhy`).
struct FxProp {
    /// `add`, `remove` hoặc `edit`.
    op: &'static str,
    /// Mẫu đơn (id lexicon) hoặc nhóm (id nhóm).
    what: String,
    look: Option<LookAct>,
    /// Id hiệu ứng có sẵn (`remove` và `edit` của mẫu đơn).
    target: Option<String>,
    /// Thay đổi `(đường dẫn, giá trị)` theo thứ tự của interpret.ts.
    changes: Vec<(&'static str, f64)>,
    needs_person: bool,
    full: bool,
    noop: bool,
    reason: String,
}

/// Đề xuất cho nhóm mẫu: `angle` và `from` khi thêm, `scale` theo mức AI, `step` khi chỉnh cả nhóm.
struct LookAct {
    id: String,
    angle: f64,
    from: Option<String>,
    scale: f64,
    step: f64,
}

fn name_of(e: &Obj) -> Option<&str> {
    e.get("name")?.as_str()
}

fn has_prefix(e: &Obj, prefix: &str) -> bool {
    name_of(e).is_some_and(|n| n.starts_with(prefix))
}

fn id_of(e: &Obj) -> String {
    e.get("id").and_then(Value::as_str).unwrap_or("").to_string()
}

fn is_id(e: &Obj, id: &str) -> bool {
    e.get("id").and_then(Value::as_str) == Some(id)
}

/// Cường độ của hiệu ứng (`effectNumber(e, 'intensity')`): vắng hoặc sai thì 50.
fn intensity_of(e: &Obj) -> f64 {
    e.get("intensity").and_then(Value::as_f64).filter(|v| v.is_finite()).unwrap_or(50.0)
}

fn effect_area(e: &Obj) -> &str {
    match e.get("mask").and_then(Value::as_object).and_then(|m| m.get("type")).and_then(Value::as_str) {
        Some(t @ ("skin" | "background" | "subject" | "clothes")) => t,
        _ => "whole",
    }
}

/// Mảng `effects` của Recipe, chỉ giữ mục là đối tượng (`readEffects`).
fn fx_list(r: &Obj) -> Vec<Obj> {
    r.get("effects").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_object().cloned()).collect()).unwrap_or_default()
}

/// Ghi lại danh sách; rỗng thì bỏ khóa `effects` (`withList`).
fn fx_store(r: &mut Obj, fx: Vec<Obj>) {
    if fx.is_empty() {
        r.remove("effects");
    } else {
        r.insert("effects".into(), Value::Array(fx.into_iter().map(Value::Object).collect()));
    }
}

/// Rim và Halo luôn gắn vùng Người (`guardEffectMask`): mặt nạ đã là `subject` không `invert` thì giữ; khác thì đặt lại, giữ `feather` (mặc định 20).
fn guard(mut e: Obj) -> Obj {
    let t = e.get("type").and_then(Value::as_str);
    if t != Some("rim") && t != Some("halo") {
        return e;
    }
    let m = e.get("mask").and_then(Value::as_object);
    if let Some(m) = m {
        if m.get("type") == Some(&json!("subject")) && m.get("invert") != Some(&json!(true)) {
            return e;
        }
    }
    let feather = m.and_then(|m| m.get("feather")).and_then(Value::as_f64).unwrap_or(20.0);
    e.insert("mask".into(), json!({"type": "subject", "invert": false, "feather": feather, "expand": 0}));
    e
}

/// `fx<n>` nhỏ nhất chưa dùng (`nextEffectId`).
fn next_effect_id(r: &Obj) -> String {
    let fx = fx_list(r);
    (1..).map(|n| format!("fx{n}")).find(|id| !fx.iter().any(|e| is_id(e, id))).expect("có vô hạn số")
}

/// Thay một hiệu ứng theo id bằng `f(e)` (qua `guard`); không có id thì không đổi (`updateEffect`).
fn update_effect(r: &mut Obj, id: &str, f: impl Fn(Obj) -> Obj) {
    let fx = fx_list(r);
    if !fx.iter().any(|e| is_id(e, id)) {
        return;
    }
    let next = fx
        .into_iter()
        .map(|e| {
            if is_id(&e, id) {
                guard(f(e))
            } else {
                e
            }
        })
        .collect();
    fx_store(r, next);
}

/// Đặt `o[path]` (đường dẫn có dấu chấm), tạo đối tượng trung gian khi thiếu (`putAt`).
fn put_at(o: &mut Obj, path: &str, v: Value) {
    match path.split_once('.') {
        None => {
            o.insert(path.into(), v);
        }
        Some((head, rest)) => {
            let child = o.entry(head.to_string()).or_insert_with(|| Value::Object(Obj::new()));
            if !child.is_object() {
                *child = Value::Object(Obj::new());
            }
            put_at(child.as_object_mut().expect("vừa đặt thành đối tượng"), rest, v);
        }
    }
}

/// Kiểm và kẹp giá trị số của một trường (`coerce` + `numericSpec`); trường không thuộc loại thì `None`.
fn coerce(e: &Obj, path: &str, v: f64) -> Option<f64> {
    let t = e.get("type").and_then(Value::as_str).unwrap_or("");
    let (lo, hi) = match path {
        "intensity" => (0.0, 100.0),
        "color.hue" => (0.0, 360.0),
        "color.sat" | "color.value" => (0.0, 100.0),
        "shape.angle" if ANGLE_SHAPE_TYPES.contains(&t) => (0.0, 360.0),
        "shape.x" | "shape.y" if XY_SHAPE_TYPES.contains(&t) => (0.0, 100.0),
        _ => return None,
    };
    Some(v.clamp(lo, hi))
}

/// Đặt một trường số của hiệu ứng theo id (`setEffectField`).
fn set_effect_field(r: &mut Obj, id: &str, path: &str, v: f64) {
    update_effect(r, id, |mut e| {
        if let Some(v) = coerce(&e, path, v) {
            put_at(&mut e, path, json!(v));
        }
        e
    });
}

/// Thêm một mẫu đơn (`addEffect`): đủ 12 hoặc mẫu lạ thì `false`.
fn add_effect(r: &mut Obj, preset_id: &str) -> bool {
    let Some(def) = preset_def(preset_id) else { return false };
    let mut fx = fx_list(r);
    if fx.len() >= MAX_EFFECTS {
        return false;
    }
    let mut e = def["body"].as_object().cloned().unwrap_or_default();
    e.insert("id".into(), json!(next_effect_id(r)));
    e.insert("name".into(), def["name"].clone());
    e.insert("enabled".into(), json!(true));
    fx.push(guard(e));
    fx_store(r, fx);
    true
}

fn remove_effect(r: &mut Obj, id: &str) {
    let fx = fx_list(r).into_iter().filter(|e| !is_id(e, id)).collect();
    fx_store(r, fx);
}

/// Thêm cả nhóm mẫu (`addLook`): góc hoặc điểm theo hướng mặt trời, cường độ nhân `scale` và kẹp 0…100.
fn add_look(r: &mut Obj, look: &str, from: Option<&str>, angle_opt: f64, scale: f64) {
    let Some(def) = look_def(look) else { return };
    let parts = def["parts"].as_array().map_or(&[][..], |p| p.as_slice());
    if fx_list(r).len() + parts.len() > MAX_EFFECTS {
        return;
    }
    let angle = match from {
        Some(f) => sun_angle(f),
        None => angle_opt,
    };
    let (sx, sy) = sun_xy(from.unwrap_or("top_right"));
    for part in parts {
        let mut body = part["body"].as_object().cloned().unwrap_or_default();
        if let Some(Value::Object(shape)) = body.get_mut("shape") {
            if shape.contains_key("angle") {
                shape.insert("angle".into(), json!(angle));
            }
            if shape.contains_key("x") {
                shape.insert("x".into(), json!(sx));
                shape.insert("y".into(), json!(sy));
            }
        }
        let it = body["intensity"].as_f64().unwrap_or(0.0) * scale;
        body.insert("intensity".into(), json!(js_round(it).clamp(0.0, 100.0)));
        let mut e = body;
        e.insert("id".into(), json!(next_effect_id(r)));
        e.insert("name".into(), part["name"].clone());
        e.insert("enabled".into(), json!(true));
        let mut fx = fx_list(r);
        fx.push(guard(e));
        fx_store(r, fx);
    }
}

fn remove_look(r: &mut Obj, look: &str) {
    let prefix = look_def(look).and_then(|d| d["prefix"].as_str()).unwrap_or("");
    let fx = fx_list(r).into_iter().filter(|e| !has_prefix(e, prefix)).collect();
    fx_store(r, fx);
}

/// Cộng `step` vào cường độ của mọi hiệu ứng trong nhóm (`stepLook`).
fn step_look(r: &mut Obj, look: &str, step: f64) {
    let prefix = look_def(look).and_then(|d| d["prefix"].as_str()).unwrap_or("").to_string();
    for e in fx_list(r) {
        if has_prefix(&e, &prefix) {
            let id = id_of(&e);
            set_effect_field(r, &id, "intensity", intensity_of(&e) + step);
        }
    }
}

/// `Math.round` của JS (hòa lên): `floor(x + 0.5)`; giá trị ở đây luôn dương.
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn clamp_pct(x: f64) -> f64 {
    x.clamp(0.0, 100.0)
}

/// Dựng đề xuất cho một mẫu nhóm (`lookClause`). `None` là không ra đề xuất (xóa khi chưa có).
fn look_clause(look_id: &str, op: &FxOp, verb: &str, dir: Option<&Dir>, existing: &[Obj]) -> Option<FxProp> {
    let prefix = look_def(look_id)?["prefix"].as_str()?;
    let present: Vec<&Obj> = existing.iter().filter(|e| has_prefix(e, prefix)).collect();
    let needs_person = look_id == "backlight";
    let angle = dir.map_or(LOOK_ANGLE, |d| d.angle);
    let prop = |op_name: &'static str, look: LookAct, noop: bool| FxProp {
        op: op_name,
        what: look_id.to_string(),
        look: Some(look),
        target: None,
        changes: Vec::new(),
        needs_person,
        full: false,
        noop,
        reason: op.reason.clone(),
    };
    if verb == "remove" {
        if present.is_empty() {
            return None;
        }
        return Some(prop("remove", LookAct { id: look_id.into(), angle, from: None, scale: 1.0, step: 0.0 }, false));
    }
    if !present.is_empty() {
        let step = if verb == "weaker" { -EFFECT_STEP } else { EFFECT_STEP };
        let from = intensity_of(present[0]);
        let to = clamp_pct(from + step);
        return Some(prop("edit", LookAct { id: look_id.into(), angle, from: None, scale: 1.0, step }, to == from));
    }
    // thêm: cỡ theo mức AI (`AI_BACKLIGHT_SCALE`) ghi đè cỡ của lookClause, như effectsFromAi
    let scale = presets()["ai_backlight_scale"][op.amount.as_str()].as_f64().unwrap_or(1.0);
    Some(prop("add", LookAct { id: look_id.into(), angle, from: dir.map(|d| d.name.to_string()), scale, step: 0.0 }, false))
}

/// Dựng đề xuất cho mẫu đơn (`effectClause`, nhánh thường). `None` là không ra đề xuất.
fn standard_clause(op: &FxOp, verb: &str, small: bool, color: Option<(f64, f64)>, dir: Option<&Dir>, existing: &[Obj]) -> Option<FxProp> {
    let lex = lexicon_preset(&op.preset);
    let def = preset_def(lex)?;
    let pname = def["name"].as_str()?.to_lowercase();
    let target = existing.iter().find(|e| name_of(e).is_some_and(|n| n.trim().to_lowercase() == pname));
    let ptype = def["body"]["type"].as_str().unwrap_or("");
    let ty = target.and_then(|t| t.get("type")?.as_str()).unwrap_or(ptype);
    let reason = op.reason.clone();
    if verb == "remove" {
        let t = target?;
        return Some(FxProp { op: "remove", what: lex.into(), look: None, target: Some(id_of(t)), changes: Vec::new(), needs_person: false, full: false, noop: false, reason });
    }
    let mut changes: Vec<(&'static str, f64)> = Vec::new();
    if let Some((hue, sat)) = color {
        changes.push(("color.hue", hue));
        changes.push(("color.sat", sat));
    }
    if let Some(d) = dir {
        if ANGLE_TYPES.contains(&ty) {
            changes.push(("shape.angle", d.angle));
        }
        if XY_TYPES.contains(&ty) {
            if let Some(x) = d.x {
                changes.push(("shape.x", x));
            }
            if let Some(y) = d.y {
                changes.push(("shape.y", y));
            }
        }
    }
    let area = match target {
        Some(t) => effect_area(t).to_string(),
        None => def["body"]["mask"]["type"].as_str().unwrap_or("whole").to_string(),
    };
    let needs_person = ty == "rim" || ty == "halo" || area != "whole";
    match target {
        None => {
            let base = def["body"]["intensity"].as_f64().unwrap_or(50.0);
            let intensity = if verb == "stronger" {
                clamp_pct(base + EFFECT_STEP)
            } else if verb == "weaker" {
                clamp_pct(base - EFFECT_STEP)
            } else if small {
                js_round(base / 2.0)
            } else {
                base
            };
            changes.push(("intensity", intensity));
            Some(FxProp { op: "add", what: lex.into(), look: None, target: None, changes, needs_person, full: false, noop: false, reason })
        }
        Some(t) => {
            let from = intensity_of(t);
            let to = clamp_pct(from + if verb == "weaker" { -EFFECT_STEP } else { EFFECT_STEP });
            changes.push(("intensity", to));
            let noop = changes.len() == 1 && to == from;
            Some(FxProp { op: "edit", what: lex.into(), look: None, target: Some(id_of(t)), changes, needs_person, full: false, noop, reason })
        }
    }
}

/// Dựng đề xuất từ một thao tác (`effectsFromAi` + `interpret` trên mệnh đề đã dựng). `None` là không ra đề xuất.
fn build_fx(op: &FxOp, existing: &[Obj]) -> Option<FxProp> {
    let verb = match op.action.as_str() {
        a @ ("add" | "remove" | "stronger" | "weaker") => a,
        _ => return None,
    };
    let lex = lexicon_preset(&op.preset);
    let small = verb == "add" && op.amount == "slight";
    let dir = dir_of(&op.from);
    if look_def(lex).is_some() {
        return look_clause(lex, op, verb, dir.as_ref(), existing);
    }
    let color = color_def(&op.color);
    standard_clause(op, verb, small, color, dir.as_ref(), existing)
}

/// Cổng `effectWhy` với ảnh đã sẵn sàng: đủ 12, đã ở biên, hoặc cần người mà ảnh không có.
fn fx_why(p: &FxProp, has_person: bool) -> Option<&'static str> {
    if p.full {
        return Some("effectLimit");
    }
    if p.noop {
        return Some("atLimit");
    }
    if p.needs_person && !has_person {
        return Some("noPerson");
    }
    None
}

/// Áp một đề xuất hiệu ứng (`applyEffectProposal`).
fn apply_fx(r: &mut Obj, p: &FxProp) {
    if let Some(l) = &p.look {
        match p.op {
            "add" => add_look(r, &l.id, l.from.as_deref(), l.angle, l.scale),
            "remove" => remove_look(r, &l.id),
            _ => step_look(r, &l.id, l.step),
        }
        return;
    }
    match p.op {
        "remove" => {
            if let Some(t) = &p.target {
                remove_effect(r, t);
            }
        }
        "add" => {
            let id = next_effect_id(r);
            if !add_effect(r, &p.what) {
                return;
            }
            for (path, v) in &p.changes {
                set_effect_field(r, &id, path, *v);
            }
        }
        _ => {
            if let Some(t) = &p.target {
                for (path, v) in &p.changes {
                    set_effect_field(r, t, path, *v);
                }
            }
        }
    }
}

// ---------- đường dẫn, số, kẹp ----------

fn path(p: &[&str]) -> Vec<String> {
    p.iter().map(|s| s.to_string()).collect()
}

fn path_get<'a>(r: &'a Obj, p: &[String]) -> Option<&'a Value> {
    let (first, rest) = p.split_first()?;
    let mut cur = r.get(first)?;
    for k in rest {
        cur = cur.as_object()?.get(k)?;
    }
    Some(cur)
}

/// Đặt trường `path` (tạo đối tượng trung gian khi thiếu, như `setPath` của recipeEdit.ts).
fn set_path(r: &mut Obj, p: &[String], v: Value) {
    let (head, rest) = p.split_first().expect("đường dẫn không rỗng");
    if rest.is_empty() {
        r.insert(head.clone(), v);
        return;
    }
    if !matches!(r.get(head), Some(Value::Object(_))) {
        r.insert(head.clone(), Value::Object(Map::new()));
    }
    if let Some(Value::Object(child)) = r.get_mut(head) {
        set_path(child, rest, v);
    }
}

fn num(v: Option<&Value>, fallback: f64) -> f64 {
    v.and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(fallback)
}

fn get_number(r: &Obj, p: &[String], fallback: f64) -> f64 {
    num(path_get(r, p), fallback)
}

/// `Number(v.toFixed(d))` của JS: làm tròn theo khai triển thập phân đúng của số, hòa thì ra xa 0 (Rust `format!` làm tròn chẵn, lệch ở 12,5).
fn to_fixed(v: f64, d: usize) -> f64 {
    let s = format!("{:.*}", d + 30, v.abs());
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes().take(d)).map(|b| b - b'0').collect();
    if frac.as_bytes().get(d).is_some_and(|&b| b >= b'5') {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, 1);
                break;
            }
            i -= 1;
            if digits[i] == 9 {
                digits[i] = 0;
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let text: String = digits.iter().map(|x| (x + b'0') as char).collect();
    let (ip, fp) = text.split_at(digits.len() - d);
    let mag: f64 = if fp.is_empty() { ip.parse().unwrap_or(v.abs()) } else { format!("{ip}.{fp}").parse().unwrap_or(v.abs()) };
    if v < 0.0 {
        -mag
    } else {
        mag
    }
}

/// `clampControl`: kẹp vào khoảng, làm tròn theo bước (tối đa 6 chữ số thập phân).
fn clamp_control(s: Spec, v: f64) -> f64 {
    if !v.is_finite() {
        return s.def;
    }
    let v = v.min(s.max).max(s.min);
    let decimals = (-s.step.log10()).ceil().max(0.0).min(6.0) as usize;
    to_fixed(v, decimals)
}

/// `hsl-<dải>-<hue|sat|lum>` → (dải, kênh); khác thì `None`.
fn hsl_parts(key: &str) -> Option<(&str, &str)> {
    let (band, prop) = key.strip_prefix("hsl-")?.split_once('-')?;
    (HSL_BANDS.contains(&band) && matches!(prop, "hue" | "sat" | "lum")).then_some((band, prop))
}

/// Thanh toàn ảnh: khóa, đường dẫn trong Recipe, khoảng (`controlSpec`).
fn control(id: &str) -> Option<(Spec, Vec<String>)> {
    if let Some((band, prop)) = hsl_parts(id) {
        return Some((WIDE, path(&["color", "hsl", band, prop])));
    }
    let (spec, p) = match id {
        "exposure" => (Spec { min: -5.0, max: 5.0, step: 0.05, def: 0.0 }, &["base", "exposure"][..]),
        "kelvin" => (KELVIN, &["base", "wb", "kelvin"][..]),
        "tint" => (TINT, &["base", "wb", "tint"][..]),
        "contrast" => (WIDE, &["tone", "contrast"][..]),
        "highlights" => (WIDE, &["tone", "highlights"][..]),
        "shadows" => (WIDE, &["tone", "shadows"][..]),
        "whites" => (WIDE, &["tone", "whites"][..]),
        "blacks" => (WIDE, &["tone", "blacks"][..]),
        "vibrance" => (WIDE, &["color", "vibrance"][..]),
        "saturation" => (WIDE, &["color", "saturation"][..]),
        "clarity" => (WIDE, &["detail", "clarity"][..]),
        _ => return None,
    };
    Some((spec, path(p)))
}

/// Khoảng của thanh vùng (`regionSpec`): exposure, temp, saturation, vibrance và HSL; khác thì `None`.
fn region_spec(key: &str) -> Option<Spec> {
    if hsl_parts(key).is_some() {
        return Some(WIDE);
    }
    match key {
        "exposure" => Some(Spec { min: -5.0, max: 5.0, step: 0.05, def: 0.0 }),
        "temp" => Some(Spec { min: -100.0, max: 100.0, step: 1.0, def: 0.0 }),
        "saturation" | "vibrance" => Some(WIDE),
        _ => None,
    }
}

/// Giá trị hiện tại của một thanh (toàn ảnh hoặc vùng), như `ctx.value`.
pub fn value_of(r: &Obj, scope: &str, key: &str, as_shot_kelvin: f64) -> f64 {
    if scope == "whole" {
        whole_value(r, as_shot_kelvin, key)
    } else {
        region_value(r, scope, key)
    }
}

fn spec_of(scope: &str, key: &str) -> Option<Spec> {
    if scope == "whole" {
        control(key).map(|(s, _)| s)
    } else {
        region_spec(key)
    }
}

// ---------- cân bằng trắng toàn ảnh (wb.ts) ----------

/// (chế độ, Kelvin, tint) của `base.wb` như `getWb`.
fn get_wb(r: &Obj) -> (&'static str, f64, f64) {
    let mode = match path_get(r, &path(&["base", "wb", "mode"])).and_then(Value::as_str) {
        Some("auto") => "auto",
        Some("manual") => "manual",
        _ => "as_shot",
    };
    (mode, get_number(r, &path(&["base", "wb", "kelvin"]), 6500.0), get_number(r, &path(&["base", "wb", "tint"]), 0.0))
}

/// `displayWb`: As shot hiện Kelvin của ước lượng (ảnh) và tint 0; chế độ khác hiện giá trị đã lưu.
fn display_wb(r: &Obj, as_shot_kelvin: f64) -> (f64, f64) {
    let (mode, kelvin, tint) = get_wb(r);
    if mode == "as_shot" {
        (as_shot_kelvin, 0.0)
    } else {
        (kelvin, tint)
    }
}

/// `setWb`: đặt cả `base.wb` ở chế độ `mode`, Kelvin và tint đã kẹp.
fn set_wb(r: &mut Obj, mode: &str, kelvin: f64, tint: f64) {
    let v = json!({"mode": mode, "kelvin": clamp_control(KELVIN, kelvin), "tint": clamp_control(TINT, tint)});
    set_path(r, &path(&["base", "wb"]), v);
}

/// Giá trị hiện tại của một thanh toàn ảnh (`ctx.value`): Kelvin theo `displayWb`, các thanh khác theo `getControl`.
fn whole_value(r: &Obj, as_shot_kelvin: f64, key: &str) -> f64 {
    if key == "kelvin" {
        return display_wb(r, as_shot_kelvin).0;
    }
    control(key).map_or(0.0, |(s, p)| get_number(r, &p, s.def))
}

/// `onCommand` cho thanh toàn ảnh: Kelvin và tint qua `wbFromSlider` (chuyển sang Manual), còn lại `setControl`.
fn apply_whole(r: &mut Obj, key: &str, v: f64, as_shot_kelvin: f64) {
    if key == "kelvin" || key == "tint" {
        let (dk, dt) = display_wb(r, as_shot_kelvin);
        let (k, t) = if key == "kelvin" { (v, dt) } else { (dk, v) };
        set_wb(r, "manual", k, t);
        return;
    }
    if let Some((spec, p)) = control(key) {
        set_path(r, &p, json!(clamp_control(spec, v)));
    }
}

// ---------- vùng (regions.ts) ----------

fn layers(r: &Obj) -> &[Value] {
    match r.get("layers").and_then(Value::as_array) {
        Some(v) => v.as_slice(),
        None => &[],
    }
}

/// Loại vùng của một lớp (`mask.type`).
fn kind_of(l: &Value) -> Option<&str> {
    l.get("mask")?.get("type")?.as_str()
}

fn find_region_layer<'a>(r: &'a Obj, scope: &str) -> Option<&'a Value> {
    layers(r).iter().find(|l| kind_of(l) == Some(scope))
}

/// `getRegionValue`: lớp chưa có thì mặc định; lớp không có `adjust` thì 0.
fn region_value(r: &Obj, scope: &str, key: &str) -> f64 {
    let def = region_spec(key).map_or(0.0, |s| s.def);
    let Some(layer) = find_region_layer(r, scope) else { return def };
    let Some(adj) = layer.get("adjust").filter(|a| a.is_object()) else { return 0.0 };
    match hsl_parts(key) {
        Some((band, prop)) => num(adj.get("hsl").and_then(|h| h.get(band)).and_then(|b| b.get(prop)), 0.0),
        None => num(adj.get(key), 0.0),
    }
}

/// `withAdjust`: `adjust` mới với một khóa đặt thành `v` (HSL lồng theo dải).
fn with_adjust(adjust: Option<&Value>, key: &str, v: f64) -> Value {
    let mut a: Obj = adjust.and_then(Value::as_object).cloned().unwrap_or_default();
    match hsl_parts(key) {
        None => {
            a.insert(key.into(), json!(v));
        }
        Some((band, prop)) => {
            let mut hsl: Obj = a.get("hsl").and_then(Value::as_object).cloned().unwrap_or_default();
            let mut cur: Obj = hsl.get(band).and_then(Value::as_object).cloned().unwrap_or_default();
            cur.insert(prop.into(), json!(v));
            hsl.insert(band.into(), Value::Object(cur));
            a.insert("hsl".into(), Value::Object(hsl));
        }
    }
    Value::Object(a)
}

/// `newRegionId`: `region-<loại>`, rồi `region-<loại>-2`, ... chưa trùng.
fn new_region_id(list: &[Value], scope: &str) -> String {
    let used: Vec<&str> = list.iter().filter_map(|l| l.get("id").and_then(Value::as_str)).collect();
    let mut id = format!("region-{scope}");
    let mut n = 2;
    while used.contains(&id.as_str()) {
        id = format!("region-{scope}-{n}");
        n += 1;
    }
    id
}

/// `setRegionValue`: chưa có lớp thì tạo ở lần chỉnh khác mặc định (đủ 16 lớp thì bỏ); có lớp thì bật lại và đặt giá trị.
fn set_region_value(r: &mut Obj, scope: &str, key: &str, value: f64) {
    set_region_value_named(r, scope, key, value, None);
}

fn semantic_name_matches(layer: &Value, name: &str) -> bool {
    let Some(existing) = layer.get("name").and_then(Value::as_str) else { return false };
    let wanted = name.split_whitespace().filter(|w| w.len() >= 3).map(str::to_lowercase).collect::<Vec<_>>();
    let existing = existing.to_lowercase();
    !wanted.is_empty() && wanted.iter().all(|token| existing.contains(token))
}

/// Giống `set_region_value`, nhưng giữ các vùng semantic độc lập. Một layer cùng loại
/// nhưng tên khác không bị dùng nhầm khi prompt yêu cầu một đích cụ thể.
fn set_region_value_named(r: &mut Obj, scope: &str, key: &str, value: f64, name: Option<&str>) {
    let Some(spec) = region_spec(key) else { return };
    let v = clamp_control(spec, value);
    let mut list = layers(r).to_vec();
    let existing = name.and_then(|wanted| list.iter().position(|l| kind_of(l) == Some(scope) && semantic_name_matches(l, wanted)))
        .or_else(|| list.iter().position(|l| kind_of(l) == Some(scope) && name.is_none()));
    match existing {
        None => {
            if v == spec.def || list.len() >= MAX_LAYERS {
                return;
            }
            let id = new_region_id(&list, scope);
            let mut layer = json!({"id": id, "enabled": true, "opacity": 100, "mask": {"type": scope}, "adjust": with_adjust(None, key, v)});
            if let Some(label) = name.filter(|n| !n.trim().is_empty()) {
                layer["name"] = json!(label);
            }
            list.push(layer);
        }
        Some(i) => {
            let mut next = list[i].as_object().cloned().unwrap_or_default();
            next.insert("enabled".into(), json!(true));
            next.insert("adjust".into(), with_adjust(list[i].get("adjust"), key, v));
            list[i] = Value::Object(next);
        }
    }
    r.insert("layers".into(), Value::Array(list));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Thanh HSL vùng: tạo lớp mới khi đặt khác 0, không tạo khi bằng 0.
    #[test]
    fn hsl_vung_tao_lop_khi_khac_mac_dinh() {
        let mut r = Obj::new();
        set_region_value(&mut r, "skin", "hsl-orange-hue", 0.0);
        assert!(r.get("layers").is_none());
        set_region_value(&mut r, "skin", "hsl-orange-hue", -15.0);
        let want = json!([{"id": "region-skin", "enabled": true, "opacity": 100, "mask": {"type": "skin"}, "adjust": {"hsl": {"orange": {"hue": -15.0}}}}]);
        assert_eq!(r.get("layers"), Some(&want));
    }

    #[test]
    fn prompt_region_reuses_matching_name_or_creates_named_layer() {
        let recipe = json!({"layers": [
            {"id":"region-skin","name":"Skin portrait","enabled":true,"opacity":100,"mask":{"type":"skin"},"adjust":{}},
            {"id":"region-skin-2","name":"Skin hands","enabled":true,"opacity":100,"mask":{"type":"skin"},"adjust":{}}
        ]});
        let edits = vec![Edit { scope: "skin".into(), param: "exposure".into(), band: None, channel: None, level: 1, reason: String::new() }];
        let out = apply_ai_named(&recipe, &edits, &[], 6500.0, true, &[("skin".into(), "Skin hands".into())]);
        let layers = out.recipe["layers"].as_array().unwrap();
        assert_eq!(layers.len(), 2);
        assert!(layers[1]["adjust"]["exposure"].as_f64().unwrap() > 0.0);

        let out = apply_ai_named(&json!({}), &edits, &[], 6500.0, true, &[("skin".into(), "Face skin".into())]);
        assert_eq!(out.recipe["layers"][0]["name"], "Face skin");
        assert_eq!(out.recipe["layers"][0]["mask"]["type"], "skin");
    }
}
