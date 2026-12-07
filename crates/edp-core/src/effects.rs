//! Hiệu ứng ánh sáng (GĐ1d10a, spec mục 2 đến 4): kiểu `Effect` trong `Recipe.effects`, kiểm khoảng, kẹp, và hình dạng trên lưới mặt nạ.
//! Hình dạng chỉ dùng `+ − × /`, so sánh và `sqrt`; sin và cos tự viết bằng Taylor (xem `sin_cos`) để giữ tất định giữa native và WASM.
use crate::layers::{LayerMasks, MaskType};
use crate::mask_resolve::{expand, feather, resample};
use crate::recipe::{clamp_field, ClampedField};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Tối đa 12 hiệu ứng mỗi Recipe (spec mục 2).
pub const MAX_EFFECTS: usize = 12;
/// Hệ số của `add`: `rgb += a · LIGHT_GAIN · c` (spec mục 2; engine dùng ở GĐ1d10a Task 3).
pub const LIGHT_GAIN: f64 = 0.5;
/// Hệ số của `relight` (GĐ1d13): `rgb *= 1 + aw · RELIGHT_GAIN · c`; WGSL dùng cùng giá trị.
pub const RELIGHT_GAIN: f64 = 1.0;
/// Ngưỡng luma tuyến tính Rec.2020 của cổng `follow` (GĐ1d12): dưới `FOLLOW_LO` thì cổng về 0, trên `FOLLOW_HI` thì về 1; WGSL dùng cùng giá trị.
pub const FOLLOW_LO: f64 = 0.01;
pub const FOLLOW_HI: f64 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FxType {
    Rim,
    Halo,
    Linear,
    Radial,
    Flare,
    Uniform,
    Grain,
    /// GĐ1d10b: hiệu ứng lọc không gian (chạy sau cùng trên ảnh đã render).
    Glow,
    Soft,
    Halation,
    Blur,
    Rays,
    Chroma,
    /// GĐ1d14: tia nắng (`add`), không phải kiểu không gian: hoa văn trên lưới như `radial`.
    Shafts,
    /// GĐ1d14: nắng xuyên lá (`relight`, hoặc `multiply` đảo).
    Dapple,
    /// GĐ1d14: nắng xuyên cửa sổ (khung và thanh chấn song).
    Window,
}

impl FxType {
    /// Hiệu ứng lọc không gian (GĐ1d10b, spec mục 2.1): cần lân cận điểm ảnh, không nằm trong chuỗi điểm ảnh của d10a.
    pub fn is_spatial(self) -> bool {
        matches!(self, FxType::Glow | FxType::Soft | FxType::Halation | FxType::Blur | FxType::Rays | FxType::Chroma)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Blend {
    #[default]
    Add,
    Screen,
    Normal,
    Multiply,
    /// GĐ1d13: nhân theo bề mặt, đen giữ đen.
    Relight,
}

/// Màu sơn: `hue` 0…360 (mặc định 35), `sat` 0…100 (50), `value` 0…100 (100; chỉ `multiply` và `normal` dùng).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EffectColor {
    pub hue: f64,
    pub sat: f64,
    pub value: f64,
}

impl Default for EffectColor {
    fn default() -> Self {
        EffectColor { hue: 35.0, sat: 50.0, value: 100.0 }
    }
}

/// Các trường hình dạng như JSON ghi. Trường vắng là `None` và lấy mặc định theo loại (`EffectShape::filled`); không ghi lại trường không đặt.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EffectShape {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spread: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directional: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reach: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub softness: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub streak: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ghosts: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<f64>,
    /// GĐ1d14: mật độ 0…100 (`shafts`, `dapple`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub density: Option<f64>,
    /// GĐ1d14: hạt giống 0…100, làm tròn khi dùng (`shafts`, `dapple`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<f64>,
    /// GĐ1d14: chiều cao khung cửa sổ 0…100 (`window`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    /// GĐ1d14: số cột khung cửa sổ 1…8 (`window`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<f64>,
    /// GĐ1d14: số hàng khung cửa sổ 1…8 (`window`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<f64>,
    /// GĐ1d14: độ dày thanh chấn song 0…100 (`window`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bars: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invert: Option<bool>,
}

/// Hình dạng đã điền mặc định theo loại (spec mục 3). Dùng trong tính toán.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub angle: f64,
    pub width: f64,
    pub spread: f64,
    pub size: f64,
    pub directional: f64,
    pub reach: f64,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub softness: f64,
    pub streak: f64,
    pub ghosts: f64,
    pub amount: f64,
    pub threshold: f64,
    pub length: f64,
    /// 0…100: chỉ sáng nơi đã có sáng (GĐ1d12); 0 là bản cũ.
    pub follow: f64,
    pub density: f64,
    pub seed: f64,
    pub height: f64,
    pub columns: f64,
    pub rows: f64,
    pub bars: f64,
    pub invert: bool,
}

impl Shape {
    /// Mặc định theo loại (spec mục 3, bảng mục 2.1 của GĐ1d10b). Trường không thuộc loại là 0; `angle` 45 cho mọi loại (không dùng ở loại không có góc).
    fn defaults(kind: FxType) -> Shape {
        let mut s = Shape { angle: 45.0, width: 0.0, spread: 0.0, size: 0.0, directional: 0.0, reach: 0.0, x: 0.0, y: 0.0, radius: 0.0, softness: 0.0, streak: 0.0, ghosts: 0.0, amount: 0.0, threshold: 0.0, length: 0.0, follow: 0.0, density: 0.0, seed: 0.0, height: 0.0, columns: 1.0, rows: 1.0, bars: 0.0, invert: false };
        match kind {
            FxType::Rim => {
                s.width = 30.0;
                s.spread = 40.0;
            }
            FxType::Halo => {
                s.size = 50.0;
                s.directional = 70.0;
            }
            FxType::Linear => s.reach = 60.0,
            FxType::Radial => {
                s.x = 50.0;
                s.y = 30.0;
                s.radius = 40.0;
                s.softness = 60.0;
            }
            FxType::Flare => {
                s.x = 80.0;
                s.y = 15.0;
                s.size = 50.0;
                s.streak = 40.0;
                s.ghosts = 40.0;
            }
            FxType::Uniform | FxType::Chroma => {}
            FxType::Grain => {
                s.size = 30.0;
                s.amount = 40.0;
            }
            FxType::Glow => {
                s.radius = 30.0;
                s.threshold = 60.0;
            }
            FxType::Soft => s.radius = 25.0,
            FxType::Halation => {
                s.radius = 30.0;
                s.threshold = 70.0;
            }
            FxType::Blur => s.radius = 40.0,
            FxType::Rays => {
                s.threshold = 60.0;
                s.length = 50.0;
                s.x = 80.0;
                s.y = 15.0;
            }
            // GĐ1d14 (spec mục 2; khớp DEFAULTS của tools/effects/gobo_reference.py)
            FxType::Shafts => {
                s.x = 88.0;
                s.y = 0.0;
                s.length = 95.0;
                s.size = 30.0;
                s.softness = 70.0;
                s.density = 28.0;
                s.seed = 5.0;
            }
            FxType::Dapple => {
                s.size = 18.0;
                s.density = 55.0;
                s.softness = 30.0;
                s.angle = 60.0;
                s.reach = 80.0;
                s.seed = 3.0;
            }
            FxType::Window => {
                s.x = 55.0;
                s.y = 42.0;
                s.width = 62.0;
                s.height = 68.0;
                s.columns = 2.0;
                s.rows = 3.0;
                s.bars = 22.0;
                s.angle = 60.0;
                s.softness = 30.0;
            }
        }
        s
    }
}

impl EffectShape {
    /// Hình dạng đầy đủ cho loại `kind`: trường đã đặt thắng, trường vắng lấy mặc định của loại.
    pub fn filled(&self, kind: FxType) -> Shape {
        let d = Shape::defaults(kind);
        Shape {
            angle: self.angle.unwrap_or(d.angle),
            width: self.width.unwrap_or(d.width),
            spread: self.spread.unwrap_or(d.spread),
            size: self.size.unwrap_or(d.size),
            directional: self.directional.unwrap_or(d.directional),
            reach: self.reach.unwrap_or(d.reach),
            x: self.x.unwrap_or(d.x),
            y: self.y.unwrap_or(d.y),
            radius: self.radius.unwrap_or(d.radius),
            softness: self.softness.unwrap_or(d.softness),
            streak: self.streak.unwrap_or(d.streak),
            ghosts: self.ghosts.unwrap_or(d.ghosts),
            amount: self.amount.unwrap_or(d.amount),
            threshold: self.threshold.unwrap_or(d.threshold),
            length: self.length.unwrap_or(d.length),
            follow: self.follow.unwrap_or(d.follow),
            density: self.density.unwrap_or(d.density),
            seed: self.seed.unwrap_or(d.seed),
            height: self.height.unwrap_or(d.height),
            columns: self.columns.unwrap_or(d.columns),
            rows: self.rows.unwrap_or(d.rows),
            bars: self.bars.unwrap_or(d.bars),
            invert: self.invert.unwrap_or(d.invert),
        }
    }
}

/// Các trường số của `EffectShape` với mặc định theo loại và khoảng: (tên, trường, mặc định, lo, hi). Góc 0…360, còn lại 0…100 (đề xuất của trợ lý).
fn shape_slots<'a>(s: &'a mut EffectShape, d: &Shape) -> Vec<(&'static str, &'a mut Option<f64>, f64, f64, f64)> {
    vec![
        ("angle", &mut s.angle, d.angle, 0.0, 360.0),
        ("width", &mut s.width, d.width, 0.0, 100.0),
        ("spread", &mut s.spread, d.spread, 0.0, 100.0),
        ("size", &mut s.size, d.size, 0.0, 100.0),
        ("directional", &mut s.directional, d.directional, 0.0, 100.0),
        ("reach", &mut s.reach, d.reach, 0.0, 100.0),
        ("x", &mut s.x, d.x, 0.0, 100.0),
        ("y", &mut s.y, d.y, 0.0, 100.0),
        ("radius", &mut s.radius, d.radius, 0.0, 100.0),
        ("softness", &mut s.softness, d.softness, 0.0, 100.0),
        ("streak", &mut s.streak, d.streak, 0.0, 100.0),
        ("ghosts", &mut s.ghosts, d.ghosts, 0.0, 100.0),
        ("amount", &mut s.amount, d.amount, 0.0, 100.0),
        ("threshold", &mut s.threshold, d.threshold, 0.0, 100.0),
        ("length", &mut s.length, d.length, 0.0, 100.0),
        ("follow", &mut s.follow, d.follow, 0.0, 100.0),
        ("density", &mut s.density, d.density, 0.0, 100.0),
        ("seed", &mut s.seed, d.seed, 0.0, 100.0),
        ("height", &mut s.height, d.height, 0.0, 100.0),
        ("columns", &mut s.columns, d.columns, 1.0, 8.0),
        ("rows", &mut s.rows, d.rows, 1.0, 8.0),
        ("bars", &mut s.bars, d.bars, 0.0, 100.0),
    ]
}

/// Vùng giới hạn hiệu ứng: cùng loại mặt nạ với lớp vùng (`MaskType`), chỉ đặt loại, `invert`, `feather`, `expand`; cọ ở GĐ1d10c.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EffectMask {
    #[serde(rename = "type")]
    pub kind: MaskType,
    #[serde(default)]
    pub invert: bool,
    /// 0…100.
    #[serde(default)]
    pub feather: f64,
    /// −50…+50.
    #[serde(default)]
    pub expand: f64,
}

fn default_true() -> bool {
    true
}

fn default_opacity() -> f64 {
    100.0
}

fn default_intensity() -> f64 {
    50.0
}

/// Một hiệu ứng ánh sáng (spec mục 2). `opacity` và `intensity` 0…100.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(rename = "type")]
    pub kind: FxType,
    #[serde(default = "default_opacity")]
    pub opacity: f64,
    #[serde(default = "default_intensity")]
    pub intensity: f64,
    #[serde(default)]
    pub blend: Blend,
    #[serde(default)]
    pub color: EffectColor,
    #[serde(default)]
    pub shape: EffectShape,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<EffectMask>,
}

impl Effect {
    /// Đang có tác dụng: bật, `opacity` > 0, và `intensity` > 0 (riêng `grain` cũng đúng khi `amount` > 0).
    pub fn is_active(&self) -> bool {
        let s = self.shape.filled(self.kind);
        self.enabled && self.opacity > 0.0 && (self.intensity > 0.0 || (self.kind == FxType::Grain && s.amount > 0.0))
    }

    /// Khóa của mặt nạ cuối trong `LayerMasks`: `layer:fx-<id>`.
    pub fn mask_key(&self) -> String {
        format!("layer:fx-{}", self.id)
    }

    /// Cần mặt nạ Người (`rim`, `halo`) hoặc mặt nạ AI (da, nền, người, quần áo) làm mặt nạ gốc.
    pub fn needs_person(&self) -> bool {
        matches!(self.kind, FxType::Rim | FxType::Halo) || self.mask.as_ref().is_some_and(|m| matches!(m.kind, MaskType::Skin | MaskType::Background | MaskType::Subject | MaskType::Clothes))
    }
}

fn in_range(v: f64, lo: f64, hi: f64) -> bool {
    !v.is_nan() && v >= lo && v <= hi
}

/// Kẹp mọi trường số của hiệu ứng về khoảng của `validate_effects`; NaN thành mặc định của trường. Đường dẫn dạng `effects[i].…`.
pub fn clamp_effects(effects: &mut [Effect], out: &mut Vec<ClampedField>) {
    for (i, e) in effects.iter_mut().enumerate() {
        let p = format!("effects[{i}]");
        let d = Shape::defaults(e.kind);
        clamp_field(&format!("{p}.opacity"), &mut e.opacity, 0.0, 100.0, 100.0, out);
        clamp_field(&format!("{p}.intensity"), &mut e.intensity, 0.0, 100.0, 50.0, out);
        clamp_field(&format!("{p}.color.hue"), &mut e.color.hue, 0.0, 360.0, 35.0, out);
        clamp_field(&format!("{p}.color.sat"), &mut e.color.sat, 0.0, 100.0, 50.0, out);
        clamp_field(&format!("{p}.color.value"), &mut e.color.value, 0.0, 100.0, 100.0, out);
        for (name, v, def, lo, hi) in shape_slots(&mut e.shape, &d) {
            if let Some(x) = v {
                clamp_field(&format!("{p}.shape.{name}"), x, lo, hi, def, out);
            }
        }
        if let Some(m) = &mut e.mask {
            clamp_field(&format!("{p}.mask.feather"), &mut m.feather, 0.0, 100.0, 0.0, out);
            clamp_field(&format!("{p}.mask.expand"), &mut m.expand, -50.0, 50.0, 0.0, out);
        }
    }
}

/// Kiểm danh sách hiệu ứng: tối đa 12; `id` 1…32 ký tự `[A-Za-z0-9_-]`, duy nhất; mọi trường số trong khoảng.
pub fn validate_effects(effects: &[Effect]) -> Result<(), String> {
    if effects.len() > MAX_EFFECTS {
        return Err(format!("effects có {} hiệu ứng, tối đa {MAX_EFFECTS}", effects.len()));
    }
    for (i, e) in effects.iter().enumerate() {
        let p = format!("effects[{i}]");
        let id_ok = (1..=32).contains(&e.id.chars().count()) && e.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !id_ok {
            return Err(format!("{p}.id {:?} không hợp lệ (1 đến 32 ký tự: chữ, số, - hoặc _)", e.id));
        }
        if effects[..i].iter().any(|o| o.id == e.id) {
            return Err(format!("{p}.id {:?} trùng", e.id));
        }
        let c = &e.color;
        let checks = [
            (format!("{p}.opacity"), e.opacity, 0.0, 100.0),
            (format!("{p}.intensity"), e.intensity, 0.0, 100.0),
            (format!("{p}.color.hue"), c.hue, 0.0, 360.0),
            (format!("{p}.color.sat"), c.sat, 0.0, 100.0),
            (format!("{p}.color.value"), c.value, 0.0, 100.0),
        ];
        for (path, v, lo, hi) in checks {
            if !in_range(v, lo, hi) {
                return Err(format!("{path} {v} ngoài [{lo}, {hi}]"));
            }
        }
        let mut s = e.shape.clone();
        let d = Shape::defaults(e.kind);
        for (name, v, _, lo, hi) in shape_slots(&mut s, &d) {
            if let Some(x) = *v {
                if !in_range(x, lo, hi) {
                    return Err(format!("{p}.shape.{name} {x} ngoài [{lo}, {hi}]"));
                }
            }
        }
        if let Some(m) = &e.mask {
            if !in_range(m.feather, 0.0, 100.0) {
                return Err(format!("{p}.mask.feather {} ngoài [0, 100]", m.feather));
            }
            if !in_range(m.expand, -50.0, 50.0) {
                return Err(format!("{p}.mask.expand {} ngoài [-50, 50]", m.expand));
            }
        }
    }
    Ok(())
}

/// sin và cos bằng chuỗi Taylor sau khi đưa góc về [−π, π] (chỉ `+ − × /`, tất định trên mọi nền). Sai số < 1e-10. Góc không hữu hạn trả NaN.
pub(crate) fn sin_cos(a: f64) -> (f64, f64) {
    if !a.is_finite() {
        return (f64::NAN, f64::NAN);
    }
    let tau = 2.0 * PI;
    let mut x = a;
    while x > PI {
        x -= tau;
    }
    while x < -PI {
        x += tau;
    }
    let x2 = x * x;
    let (mut s, mut ts) = (x, x);
    let (mut c, mut tc) = (1.0, 1.0);
    for k in 1..12 {
        let kf = k as f64;
        ts *= -x2 / ((2.0 * kf) * (2.0 * kf + 1.0));
        s += ts;
        tc *= -x2 / ((2.0 * kf - 1.0) * (2.0 * kf));
        c += tc;
    }
    (s, c)
}

/// Vectơ `L = (sin a, −cos a)` hướng về nguồn sáng, ảnh có y hướng xuống (spec mục 3).
fn light(angle_deg: f64) -> (f64, f64) {
    let (s, c) = sin_cos(angle_deg * PI / 180.0);
    (s, -c)
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Tọa độ chuẩn hóa (u, v) của ô (x, y) lưới `gw × gh` (tâm ô).
fn cell(x: usize, y: usize, gw: usize, gh: usize) -> (f64, f64) {
    ((x as f64 + 0.5) / gw as f64, (y as f64 + 0.5) / gh as f64)
}

/// `sx, sy` = `gw / max`, `gh / max` (tỷ lệ khung, spec mục 3).
fn aspect(gw: usize, gh: usize) -> (f64, f64) {
    let long = gw.max(gh) as f64;
    (gw as f64 / long, gh as f64 / long)
}

fn norm2(dx: f64, dy: f64) -> f64 {
    (dx * dx + dy * dy).sqrt()
}

/// `n · L` trên lưới (spec 3.1): `n = −∇F / |∇F|` với `F = feather(P, 12)`, sai phân trung tâm kẹp biên; `|∇F| < 1e-4` thì 0.
fn normal_dot_light(p: &[f32], gw: usize, gh: usize, l: (f64, f64)) -> Vec<f64> {
    let f = feather(p, gw, gh, 12.0);
    let at = |x: usize, y: usize| f[y * gw + x] as f64;
    let mut out = vec![0f64; gw * gh];
    for y in 0..gh {
        for x in 0..gw {
            let gx = (at((x + 1).min(gw - 1), y) - at(x.saturating_sub(1), y)) / 2.0;
            let gy = (at(x, (y + 1).min(gh - 1)) - at(x, y.saturating_sub(1))) / 2.0;
            let m = norm2(gx, gy);
            out[y * gw + x] = if m < 1e-4 { 0.0 } else { -(gx * l.0 + gy * l.1) / m };
        }
    }
    out
}

fn person_grid(b: &LayerMasks, e: &Effect, gw: usize, gh: usize) -> Result<Vec<f32>, String> {
    let m = b.get("person").ok_or_else(|| format!("LAYER_MASK_MISSING: fx-{}", e.id))?;
    Ok(resample(m, gw, gh))
}

/// Băm số nguyên 32-bit (GĐ1d14), giống `hash01` của tools/effects/gobo_reference.py: `ix`, `iy` quấn về u32 (cả số âm).
fn hash01(ix: f64, iy: f64, seed: i64) -> f64 {
    let a = (ix as i64 as u32).wrapping_mul(73856093);
    let b = (iy as i64 as u32).wrapping_mul(19349663);
    let c = (seed as u32).wrapping_mul(83492791);
    let mut x = a ^ b ^ c;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^= x >> 16;
    f64::from(x & 0xFFFF) / 65535.0
}

/// Nhiễu giá trị hai chiều (GĐ1d14): nội suy song tuyến với đường cong smoothstep.
fn vnoise(x: f64, y: f64, seed: i64) -> f64 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = hash01(ix, iy, seed);
    let b = hash01(ix + 1.0, iy, seed);
    let c = hash01(ix, iy + 1.0, seed);
    let d = hash01(ix + 1.0, iy + 1.0, seed);
    (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c * (1.0 - fx) + d * fx) * fy
}

/// Nhiễu giá trị một chiều (GĐ1d14).
fn vnoise1(x: f64, seed: i64) -> f64 {
    let ix = x.floor();
    let f = x - ix;
    let f = f * f * (3.0 - 2.0 * f);
    hash01(ix, 0.0, seed) * (1.0 - f) + hash01(ix + 1.0, 0.0, seed) * f
}

/// Hạt giống 0…100 làm tròn thành số nguyên (GĐ1d14).
fn seed_of(s: f64) -> i64 {
    s.round() as i64
}

/// Nắng xuyên lá (GĐ1d14, `dapple`): mảng sáng và tối theo nhiễu, nhân với dải theo hướng `angle`. Bản tham chiếu: `dapple` trong gobo_reference.py.
fn dapple_grid(s: &Shape, gw: usize, gh: usize, invert: bool) -> Vec<f64> {
    let (sx, sy) = aspect(gw, gh);
    let (lx, ly) = light(s.angle);
    let f = 3.0 + 22.0 * (1.0 - s.size / 100.0);
    let seed = seed_of(s.seed);
    let thr = 0.80 - 0.55 * s.density / 100.0;
    let wd = 0.02 + 0.18 * s.softness / 100.0;
    let r = 0.3 + 1.2 * s.reach / 100.0;
    let mut out = vec![0f64; gw * gh];
    for y in 0..gh {
        for x in 0..gw {
            let (u, v) = cell(x, y, gw, gh);
            let (xx, yy) = (u * sx, v * sy);
            let pp = (xx - 0.5 * sx) * lx + (yy - 0.5 * sy) * ly;
            let qq = -(xx - 0.5 * sx) * ly + (yy - 0.5 * sy) * lx;
            let n = 0.55 * vnoise(pp * f * 0.7, qq * f * 1.3, seed)
                + 0.30 * vnoise(pp * f * 1.9 + 7.1, qq * f * 3.5 + 3.3, seed + 1)
                + 0.15 * vnoise(pp * f * 4.3 + 1.7, qq * f * 7.9 + 9.2, seed + 2);
            let m = smoothstep(thr - wd, thr + wd, n);
            let g = (1.0 - (0.6 - pp) / r).clamp(0.0, 1.0);
            let v = m * g * g;
            out[y * gw + x] = if invert { 1.0 - v } else { v };
        }
    }
    out
}

/// Nắng xuyên cửa sổ (GĐ1d14, `window`): hình bình hành mềm, chia cột và hàng bằng thanh chấn song. Bản tham chiếu: `window` trong gobo_reference.py.
fn window_grid(s: &Shape, gw: usize, gh: usize, invert: bool) -> Vec<f64> {
    let (sx, sy) = aspect(gw, gh);
    let k = sin_cos(s.angle * PI / 180.0).0 * 0.8;
    let (cx, cy) = (s.x / 100.0 * sx, s.y / 100.0 * sy);
    let (wd, hd) = (0.1 + 0.7 * s.width / 100.0, 0.1 + 0.9 * s.height / 100.0);
    let e = 0.004 + 0.06 * s.softness / 100.0;
    let sr = |val: f64, lo: f64, hi: f64| smoothstep(lo - e, lo + e, val) * (1.0 - smoothstep(hi - e, hi + e, val));
    let (cols, rows) = (s.columns as i64, s.rows as i64);
    let bw = s.bars / 100.0 * 0.3 * wd / cols as f64;
    let bh = s.bars / 100.0 * 0.3 * hd / rows as f64;
    let mut out = vec![0f64; gw * gh];
    for y in 0..gh {
        for x in 0..gw {
            let (u, v) = cell(x, y, gw, gh);
            let (xx, yy) = (u * sx, v * sy);
            let pp = (xx - cx) + k * (yy - cy);
            let qq = yy - cy;
            let mut m = sr(pp, -wd / 2.0, wd / 2.0) * sr(qq, -hd / 2.0, hd / 2.0);
            for i in 1..cols {
                let c = -wd / 2.0 + i as f64 * wd / cols as f64;
                m *= 1.0 - sr(pp, c - bw / 2.0, c + bw / 2.0);
            }
            for i in 1..rows {
                let c = -hd / 2.0 + i as f64 * hd / rows as f64;
                m *= 1.0 - sr(qq, c - bh / 2.0, c + bh / 2.0);
            }
            out[y * gw + x] = if invert { 1.0 - m } else { m };
        }
    }
    out
}

/// Tia nắng (GĐ1d14, `shafts`): các vệt tỏa từ điểm `x, y` theo góc, mờ dần theo khoảng cách. Bản tham chiếu: `shafts` trong gobo_reference.py.
fn shafts_grid(s: &Shape, gw: usize, gh: usize, invert: bool) -> Vec<f64> {
    let (sx, sy) = aspect(gw, gh);
    let seed = seed_of(s.seed);
    let fq = 5.0 + 25.0 * s.size / 100.0;
    let thr = 0.85 - 0.5 * s.density / 100.0;
    let wd = 0.03 + 0.25 * s.softness / 100.0;
    let l = 0.3 + 1.2 * s.length / 100.0;
    let mut out = vec![0f64; gw * gh];
    for y in 0..gh {
        for x in 0..gw {
            let (u, v) = cell(x, y, gw, gh);
            let dx = (u - s.x / 100.0) * sx;
            let dy = (v - s.y / 100.0) * sy;
            let r = (dx * dx + dy * dy).sqrt() + 1e-6;
            let q = dx / (dx.abs() + dy.abs() + 1e-6);
            let pa = if dy < 0.0 { 3.0 + q } else { 1.0 - q };
            let n = 0.65 * vnoise1(pa * fq, seed) + 0.35 * vnoise1(pa * fq * 2.3 + 17.0, seed + 1);
            let st = smoothstep(thr - wd, thr + wd, n);
            let t = (1.0 - r / l).clamp(0.0, 1.0);
            let m = st * (t * t.sqrt());
            out[y * gw + x] = if invert { 1.0 - m } else { m };
        }
    }
    out
}

/// Hình dạng `s(u,v)` ∈ [0, 1] của hiệu ứng trên lưới `gw × gh` (spec mục 3.1 đến 3.5). `uniform` và `grain` cho 1 mọi ô (`grain` tính ở engine).
/// Lỗi `LAYER_MASK_MISSING: fx-<id>` khi `rim` hoặc `halo` thiếu mặt nạ Người trong `b`.
pub(crate) fn shape_on_grid(e: &Effect, b: &LayerMasks, gw: usize, gh: usize) -> Result<Vec<f32>, String> {
    let s = e.shape.filled(e.kind);
    let (sx, sy) = aspect(gw, gh);
    let n = gw * gh;
    let mut out = vec![0f64; n];
    match e.kind {
        FxType::Rim | FxType::Halo => {
            let p = person_grid(b, e, gw, gh)?;
            let nl = normal_dot_light(&p, gw, gh, light(s.angle));
            if e.kind == FxType::Rim {
                // 3.1: viền trong, có hướng
                let e_in = 5.0 + 35.0 * s.width / 100.0;
                let eroded = expand(&p, gw, gh, -e_in);
                let raw: Vec<f32> = p.iter().zip(&eroded).map(|(a, c)| (a - c).max(0.0)).collect();
                let inner = feather(&raw, gw, gh, 25.0);
                let t = 0.8 - 1.8 * s.spread / 100.0;
                let m = inner.iter().fold(0f64, |a, v| a.max(*v as f64));
                if m >= 1e-4 {
                    for k in 0..n {
                        let d = ((nl[k] - t) / (1.0 - t)).clamp(0.0, 1.0);
                        out[k] = (inner[k] as f64 * d / m).clamp(0.0, 1.0);
                    }
                }
            } else {
                // 3.2: quầng ngoài, thiên về nguồn sáng (spread = 100 nên t = −1)
                let e_out = 5.0 + 25.0 * s.size / 100.0;
                let f_out = 20.0 + 60.0 * s.size / 100.0;
                let grown = feather(&expand(&p, gw, gh, e_out), gw, gh, f_out);
                let k = s.directional / 100.0;
                for q in 0..n {
                    let halo = grown[q] as f64 * (1.0 - 0.85 * p[q] as f64);
                    let d = ((nl[q] + 1.0) / 2.0).clamp(0.0, 1.0);
                    out[q] = (halo * (1.0 - k + k * d)).clamp(0.0, 1.0);
                }
            }
        }
        FxType::Linear => {
            // 3.3: dải chéo từ phía nguồn sáng
            let l = light(s.angle);
            let r = 0.3 + 1.2 * s.reach / 100.0;
            for y in 0..gh {
                for x in 0..gw {
                    let (u, v) = cell(x, y, gw, gh);
                    let p = (u - 0.5) * sx * l.0 + (v - 0.5) * sy * l.1;
                    let q = (1.0 - (0.6 - p) / r).clamp(0.0, 1.0);
                    out[y * gw + x] = q * q;
                }
            }
        }
        FxType::Radial => {
            // 3.4: đĩa mềm; invert đảo thành vignette
            let (cx, cy) = (s.x / 100.0, s.y / 100.0);
            let big_r = 0.03 + 0.97 * s.radius / 100.0;
            let soft = (s.softness / 100.0).max(0.02);
            for y in 0..gh {
                for x in 0..gw {
                    let (u, v) = cell(x, y, gw, gh);
                    let dist = norm2((u - cx) * sx, (v - cy) * sy);
                    let val = 1.0 - smoothstep(big_r * (1.0 - soft), big_r, dist);
                    out[y * gw + x] = if s.invert { 1.0 - val } else { val };
                }
            }
        }
        FxType::Flare => {
            // 3.5: chói sáng + vệt ngang + bóng ma
            let (cx, cy) = (s.x / 100.0, s.y / 100.0);
            let g = 0.02 + 0.12 * s.size / 100.0;
            let (ax, ay) = (0.5 - cx, 0.5 - cy);
            let wd = 0.35 + 0.3 * s.size / 100.0;
            let ghost_t = [0.7, 1.2, 1.8];
            let ghost_r = [0.05, 0.035, 0.07];
            let ghost_w = [0.5, 0.35, 0.25];
            for y in 0..gh {
                for x in 0..gw {
                    let (u, v) = cell(x, y, gw, gh);
                    let (dxs, dys) = ((u - cx) * sx, (v - cy) * sy);
                    let q = 1.0 / (1.0 + (norm2(dxs, dys) / g).powi(2));
                    let glow = q * q;
                    let streak = (s.streak / 100.0) * (1.0 / (1.0 + (dys / 0.006).powi(2))) * (1.0 / (1.0 + (dxs / wd).powi(2)));
                    let mut ghost = 0.0;
                    for i in 0..3 {
                        let rho = ghost_r[i] * (0.5 + s.size / 100.0);
                        let w = ghost_w[i] * s.ghosts / 100.0;
                        let d = norm2((u - (cx + ghost_t[i] * ax)) * sx, (v - (cy + ghost_t[i] * ay)) * sy);
                        ghost += w * (1.0 - smoothstep(rho * 0.5, rho, d));
                    }
                    out[y * gw + x] = (glow + streak + ghost).clamp(0.0, 1.0);
                }
            }
        }
        FxType::Shafts => out = shafts_grid(&s, gw, gh, s.invert),
        FxType::Dapple => out = dapple_grid(&s, gw, gh, s.invert),
        FxType::Window => out = window_grid(&s, gw, gh, s.invert),
        // Spec GĐ1d10b mục 2.1: kiểu không gian có hình dạng 1,0 như `uniform`; `grain` tính ở engine.
        FxType::Uniform | FxType::Grain | FxType::Glow | FxType::Soft | FxType::Halation | FxType::Blur | FxType::Rays | FxType::Chroma => out.fill(1.0),
    }
    Ok(out.into_iter().map(|v| v as f32).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layers::{LayerMasks, Mask, MaskType};
    use crate::mask_resolve::{resolve_effect_masks, resolve_layer_masks};
    use crate::recipe::Recipe;

    const GW: u32 = 128;
    const GH: u32 = 96;

    /// Mặt nạ người cơ sở 32×24: hình chữ nhật 40% giữa ảnh (1 trong vùng, 0 ngoài).
    fn base() -> LayerMasks {
        let mut data = Vec::new();
        for j in 0..24 {
            for i in 0..32 {
                let u = (i as f64 + 0.5) / 32.0;
                let v = (j as f64 + 0.5) / 24.0;
                data.push(if (0.3..=0.7).contains(&u) && (0.3..=0.7).contains(&v) { 1.0f32 } else { 0.0 });
            }
        }
        let mut m = LayerMasks::new();
        m.insert("person".into(), Mask::new(32, 24, data).unwrap());
        m
    }

    /// Ô (x, y) lưới 128×96 nằm trong hình chữ nhật người, mở rộng `m` ô mỗi phía.
    fn in_rect(x: usize, y: usize, m: i64) -> bool {
        let (x, y) = (x as i64, y as i64);
        x >= 38 - m && x <= 89 + m && y >= 29 - m && y <= 66 + m
    }

    fn fx(id: &str, kind: FxType, shape: EffectShape) -> Effect {
        Effect { id: id.into(), name: None, enabled: true, kind, opacity: 100.0, intensity: 100.0, blend: Blend::Add, color: EffectColor::default(), shape, mask: None }
    }

    fn run(e: &Effect, b: &LayerMasks) -> Vec<f32> {
        let out = resolve_effect_masks(std::slice::from_ref(e), b, None, GW, GH).unwrap();
        assert_eq!(out.len(), 1);
        out.into_iter().next().unwrap().1.data
    }

    fn total(s: &[f32]) -> f64 {
        s.iter().map(|v| *v as f64).sum()
    }

    fn centroid_y(s: &[f32]) -> f64 {
        let mut num = 0.0;
        for (k, v) in s.iter().enumerate() {
            num += (k / GW as usize) as f64 * *v as f64;
        }
        num / total(s)
    }

    #[test]
    fn json_roundtrip_and_absent_effects_stay_absent() {
        let j = r#"{"effects":[{"id":"fx1","type":"rim","name":"Rim light","enabled":true,"opacity":100,"intensity":40,"blend":"add","color":{"hue":35,"sat":55},"shape":{"angle":45,"width":30,"spread":40},"mask":{"type":"subject","invert":false,"feather":0,"expand":0}}]}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!(r.effects.len(), 1);
        assert_eq!(r.effects[0].color.value, 100.0, "value mặc định 100");
        let back = Recipe::from_json(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(back, r);
        assert!(!serde_json::to_string(&Recipe::default()).unwrap().contains("effects"));
        let s = serde_json::to_string(&r.effects[0].shape).unwrap();
        assert!(s.contains("angle") && !s.contains("radius"), "chỉ trường đã đặt được ghi: {s}");
    }

    #[test]
    fn clamp_reports_paths_and_validate_rejects_bad_lists() {
        let mut r = Recipe::from_json("{}").unwrap();
        r.effects = vec![Effect { opacity: 150.0, shape: EffectShape { angle: Some(400.0), ..Default::default() }, ..fx("a", FxType::Rim, EffectShape::default()) }];
        let c = r.clamp_to_ranges();
        let paths: Vec<&str> = c.iter().map(|x| x.path.as_str()).collect();
        assert!(paths.contains(&"effects[0].opacity") && paths.contains(&"effects[0].shape.angle"), "{paths:?}");
        assert_eq!((r.effects[0].opacity, r.effects[0].shape.angle), (100.0, Some(360.0)));
        assert!(r.validate().is_ok());

        let ok = vec![fx("a-1_x", FxType::Uniform, EffectShape::default())];
        assert!(validate_effects(&ok).is_ok());
        let dup = vec![fx("a", FxType::Uniform, EffectShape::default()), fx("a", FxType::Uniform, EffectShape::default())];
        assert!(validate_effects(&dup).unwrap_err().contains("trùng"));
        let long_id = "x".repeat(33);
        for bad in ["a b", "", long_id.as_str()] {
            assert!(validate_effects(&[fx(bad, FxType::Uniform, EffectShape::default())]).is_err(), "id {bad:?}");
        }
        let many: Vec<Effect> = (0..13).map(|i| fx(&format!("e{i}"), FxType::Uniform, EffectShape::default())).collect();
        assert!(validate_effects(&many[..12]).is_ok());
        assert!(validate_effects(&many).unwrap_err().contains("12"));
        let mut hi = fx("h", FxType::Uniform, EffectShape::default());
        hi.opacity = 101.0;
        assert!(validate_effects(&[hi]).is_err());
    }

    #[test]
    fn rim_is_inside_the_person_and_follows_the_light_side() {
        let b = base();
        let e = fx("r", FxType::Rim, EffectShape { angle: Some(0.0), width: Some(30.0), spread: Some(40.0), ..Default::default() });
        let s = run(&e, &b);
        assert!(s.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(total(&s) > 0.0);
        let out: f64 = (0..s.len()).filter(|k| !in_rect(k % 128, k / 128, 6)).map(|k| s[k] as f64).sum();
        assert!(out / total(&s) < 0.05, "rim lọt ra ngoài: {}", out / total(&s));
        assert_eq!(s, run(&e, &b), "tất định");
        let s180 = run(&fx("r", FxType::Rim, EffectShape { angle: Some(180.0), width: Some(30.0), spread: Some(40.0), ..Default::default() }), &b);
        let (c0, c1) = (centroid_y(&s) - 47.5, centroid_y(&s180) - 47.5);
        assert!(c0 * c1 < 0.0 && (c0 - c1).abs() > 1.0, "angle 0 và 180 phải lệch hai bên: {c0} {c1}");
    }

    #[test]
    fn halo_lies_mostly_outside_the_person() {
        let b = base();
        let s = run(&fx("h", FxType::Halo, EffectShape::default()), &b);
        assert!(s.iter().all(|v| (0.0..=1.0).contains(v)));
        // Spec mục 8 ghi "≥ 80% ngoài người", nhưng công thức 3.2 (hệ số 0,3 trong người) với hình chữ nhật 16% khung chỉ cho ~0,39 (NEEDS_CONTEXT).
        // Test giữ tính chất suy ra từ công thức: sâu trong người ≤ 0,3, và có ô ngoài biên > 0,3.
        let deep_inside_max = (0..s.len()).filter(|k| in_rect(k % 128, k / 128, -4)).map(|k| s[k]).fold(0f32, f32::max);
        let band_max = (0..s.len()).filter(|k| !in_rect(k % 128, k / 128, 0)).map(|k| s[k]).fold(0f32, f32::max);
        assert!(deep_inside_max <= 0.3 + 1e-6, "trong người {deep_inside_max}");
        assert!(band_max > 0.3, "quầng ngoài biên {band_max}");
    }

    #[test]
    fn linear_brightens_toward_the_source() {
        let b = base();
        let right = run(&fx("l", FxType::Linear, EffectShape { angle: Some(90.0), ..Default::default() }), &b);
        let (mut l, mut r) = (0.0, 0.0);
        for (k, v) in right.iter().enumerate() {
            if k % 128 < 64 { l += *v as f64 } else { r += *v as f64 }
        }
        assert!(r > l, "angle 90: cột phải phải sáng hơn");
        let top = run(&fx("l", FxType::Linear, EffectShape { angle: Some(0.0), ..Default::default() }), &b);
        let (mut t, mut d) = (0.0, 0.0);
        for (k, v) in top.iter().enumerate() {
            if k / 128 < 48 { t += *v as f64 } else { d += *v as f64 }
        }
        assert!(t > d, "angle 0: hàng trên phải sáng hơn");
    }

    #[test]
    fn radial_peaks_at_centre_and_invert_flips_it() {
        let b = base();
        let shape = EffectShape { x: Some(50.0), y: Some(50.0), radius: Some(40.0), softness: Some(2.0), ..Default::default() };
        let s = run(&fx("c", FxType::Radial, shape.clone()), &b);
        let mx = s.iter().cloned().fold(0f32, f32::max);
        assert!((mx - 1.0).abs() < 1e-6, "đỉnh ở tâm phải bằng 1: {mx}");
        assert!(s[0] < 0.05, "góc ngoài bán kính phải gần 0");
        let inv = run(&fx("c", FxType::Radial, EffectShape { invert: Some(true), ..shape }), &b);
        for k in 0..s.len() {
            assert!((inv[k] - (1.0 - s[k])).abs() < 1e-6, "invert = 1 − s tại {k}");
        }
    }

    #[test]
    fn flare_is_brightest_near_its_source_and_stays_in_range() {
        let b = base();
        let s = run(&fx("f", FxType::Flare, EffectShape::default()), &b);
        assert!(s.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(s[14 * 128 + 102] >= 0.99, "nguồn sáng ở (x80, y15)");
        assert!(s[95 * 128] < 0.05, "góc xa nguồn gần 0");
    }

    #[test]
    fn uniform_is_one_and_area_mask_multiplies_with_invert() {
        let b = base();
        assert!(run(&fx("u", FxType::Uniform, EffectShape::default()), &b).iter().all(|v| *v == 1.0));
        let mut e = fx("u", FxType::Uniform, EffectShape::default());
        e.mask = Some(EffectMask { kind: MaskType::Subject, invert: false, feather: 0.0, expand: 0.0 });
        let a = run(&e, &b);
        e.mask.as_mut().unwrap().invert = true;
        let c = run(&e, &b);
        for k in 0..a.len() {
            assert!((a[k] + c[k] - 1.0).abs() < 1e-6, "đảo vùng tại {k}");
        }
        assert!(a.iter().any(|v| *v > 0.9) && a.iter().any(|v| *v < 0.1));
    }

    #[test]
    fn spatial_kinds_serde_defaults_and_flag() {
        for (k, n) in [(FxType::Glow, "glow"), (FxType::Soft, "soft"), (FxType::Halation, "halation"), (FxType::Blur, "blur"), (FxType::Rays, "rays"), (FxType::Chroma, "chroma")] {
            let s = serde_json::to_string(&k).unwrap();
            assert_eq!(s, format!("\"{n}\""));
            assert_eq!(serde_json::from_str::<FxType>(&s).unwrap(), k);
            assert!(k.is_spatial(), "{n}");
        }
        for k in [FxType::Rim, FxType::Halo, FxType::Linear, FxType::Radial, FxType::Flare, FxType::Uniform, FxType::Grain] {
            assert!(!k.is_spatial(), "{k:?}");
        }
        let g = EffectShape { threshold: Some(75.0), length: Some(20.0), ..Default::default() };
        let j = serde_json::to_string(&g).unwrap();
        assert!(j.contains("threshold") && j.contains("length") && !j.contains("radius"), "{j}");
        assert_eq!(serde_json::from_str::<EffectShape>(&j).unwrap(), g);
        // Mặc định theo bảng mục 2.1 của GĐ1d10b
        let gl = EffectShape::default().filled(FxType::Glow);
        assert_eq!((gl.radius, gl.threshold, gl.length), (30.0, 60.0, 0.0));
        let ra = EffectShape::default().filled(FxType::Rays);
        assert_eq!((ra.threshold, ra.length, ra.x, ra.y), (60.0, 50.0, 80.0, 15.0));
        assert_eq!(EffectShape::default().filled(FxType::Halation).threshold, 70.0);
        assert_eq!(EffectShape::default().filled(FxType::Blur).radius, 40.0);
        assert_eq!(EffectShape::default().filled(FxType::Soft).radius, 25.0);
        // Kiểu cũ: threshold và length là 0
        let r = EffectShape::default().filled(FxType::Radial);
        assert_eq!((r.threshold, r.length), (0.0, 0.0));
    }

    #[test]
    fn spatial_effects_roundtrip_in_a_recipe() {
        let mut r = Recipe::from_json("{}").unwrap();
        r.effects = [FxType::Glow, FxType::Soft, FxType::Halation, FxType::Blur, FxType::Rays, FxType::Chroma]
            .iter()
            .enumerate()
            .map(|(i, k)| fx(&format!("s{i}"), *k, EffectShape { threshold: Some(40.0), length: Some(30.0), ..Default::default() }))
            .collect();
        assert!(r.validate().is_ok());
        let back = Recipe::from_json(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(back, r);
    }

    #[test]
    fn spatial_fields_clamp_and_validate() {
        let mut r = Recipe::from_json("{}").unwrap();
        r.effects = vec![fx("g", FxType::Glow, EffectShape { threshold: Some(150.0), length: Some(-5.0), ..Default::default() })];
        let c = r.clamp_to_ranges();
        let paths: Vec<&str> = c.iter().map(|x| x.path.as_str()).collect();
        assert!(paths.contains(&"effects[0].shape.threshold") && paths.contains(&"effects[0].shape.length"), "{paths:?}");
        assert_eq!((r.effects[0].shape.threshold, r.effects[0].shape.length), (Some(100.0), Some(0.0)));
        assert!(r.validate().is_ok());
        let bad = vec![fx("g", FxType::Glow, EffectShape { threshold: Some(101.0), ..Default::default() })];
        assert!(validate_effects(&bad).unwrap_err().contains("shape.threshold"));
        let bad2 = vec![fx("b", FxType::Blur, EffectShape { length: Some(-1.0), ..Default::default() })];
        assert!(validate_effects(&bad2).unwrap_err().contains("shape.length"));
    }

    #[test]
    fn spatial_shape_is_one_and_background_area_applies() {
        let b = base();
        for k in [FxType::Glow, FxType::Soft, FxType::Halation, FxType::Blur, FxType::Rays, FxType::Chroma] {
            let s = run(&fx("sp", k, EffectShape::default()), &b);
            assert!(s.iter().all(|v| *v == 1.0), "{k:?} phải là 1,0 mọi nơi");
        }
        // Mặt nạ nền tự dựng: 1 ngoài hình chữ nhật người, 0 trong (khóa "background").
        let mut bg = base();
        let mut data = Vec::new();
        for j in 0..24 {
            for i in 0..32 {
                let u = (i as f64 + 0.5) / 32.0;
                let v = (j as f64 + 0.5) / 24.0;
                data.push(if (0.3..=0.7).contains(&u) && (0.3..=0.7).contains(&v) { 0.0f32 } else { 1.0 });
            }
        }
        bg.insert("background".into(), Mask::new(32, 24, data).unwrap());
        let mut e = fx("bl", FxType::Blur, EffectShape::default());
        e.mask = Some(EffectMask { kind: MaskType::Background, invert: false, feather: 0.0, expand: 0.0 });
        let s = run(&e, &bg);
        assert!(s[0] > 0.9, "góc ngoài người phải gần 1: {}", s[0]);
        assert!(s[47 * 128 + 64] < 0.1, "giữa ảnh trong người phải gần 0: {}", s[47 * 128 + 64]);
    }

    #[test]
    fn missing_person_is_an_error_naming_the_effect() {
        let empty = LayerMasks::new();
        let err = resolve_effect_masks(&[fx("r", FxType::Rim, EffectShape::default())], &empty, None, GW, GH).unwrap_err();
        assert!(err.contains("LAYER_MASK_MISSING: fx-r"), "{err}");
        let mut e = fx("u", FxType::Uniform, EffectShape::default());
        e.mask = Some(EffectMask { kind: MaskType::Subject, invert: false, feather: 0.0, expand: 0.0 });
        assert!(resolve_effect_masks(&[e], &empty, None, GW, GH).unwrap_err().contains("fx-u"));
    }

    #[test]
    fn no_effects_keeps_the_base_masks_identical() {
        let b = base();
        assert_eq!(resolve_layer_masks(&Recipe::default(), &b, None, 1024, 768).unwrap(), b);
    }

    #[test]
    fn active_person_and_key_rules() {
        let mut g = fx("g", FxType::Grain, EffectShape { amount: Some(40.0), ..Default::default() });
        g.intensity = 0.0;
        assert!(g.is_active(), "grain hoạt động theo amount");
        g.shape.amount = Some(0.0);
        assert!(!g.is_active());
        let mut u = fx("u", FxType::Uniform, EffectShape::default());
        u.intensity = 0.0;
        assert!(!u.is_active());
        let mut r = fx("r", FxType::Rim, EffectShape::default());
        assert!(r.is_active() && r.needs_person() && r.mask_key() == "layer:fx-r");
        r.enabled = false;
        assert!(!r.is_active());
        let mut m = fx("m", FxType::Uniform, EffectShape::default());
        assert!(!m.needs_person());
        m.mask = Some(EffectMask { kind: MaskType::Skin, invert: false, feather: 0.0, expand: 0.0 });
        assert!(m.needs_person());
        let mut rec = Recipe::default();
        rec.effects = vec![fx("x", FxType::Uniform, EffectShape::default())];
        assert!(rec.has_paint() && !rec.needs_ai_masks());
        rec.effects = vec![fx("x", FxType::Halo, EffectShape::default())];
        assert!(rec.needs_ai_masks());
    }

    #[test]
    fn sin_cos_match_std_within_1e10() {
        for a in [0.0f64, 0.7, -1.2, 3.1, std::f64::consts::PI / 4.0, 400f64.to_radians(), -270f64.to_radians()] {
            let (s, c) = sin_cos(a);
            assert!((s - a.sin()).abs() < 1e-10 && (c - a.cos()).abs() < 1e-10, "a={a}");
        }
    }

    /// Ghi dữ liệu tham chiếu cho `tools/mask/effects_reference.py` (chạy tay): `EDP_EFFECTS_DIR=<thư mục> cargo test -p edp-core dump_reference -- --ignored`.
    #[test]
    #[ignore]
    fn dump_reference_for_python() {
        let dir = std::env::var("EDP_EFFECTS_DIR").expect("đặt EDP_EFFECTS_DIR");
        let b = base();
        let p = b.get("person").unwrap();
        let cases = [
            ("rim", fx("c", FxType::Rim, EffectShape { angle: Some(200.0), width: Some(55.0), spread: Some(25.0), ..Default::default() })),
            ("halo", fx("c", FxType::Halo, EffectShape { angle: Some(120.0), size: Some(70.0), directional: Some(40.0), ..Default::default() })),
            ("linear", fx("c", FxType::Linear, EffectShape { angle: Some(33.0), reach: Some(45.0), ..Default::default() })),
            ("radial", fx("c", FxType::Radial, EffectShape { x: Some(30.0), y: Some(70.0), radius: Some(25.0), softness: Some(50.0), invert: Some(true), ..Default::default() })),
            ("flare", fx("c", FxType::Flare, EffectShape { x: Some(10.0), y: Some(80.0), size: Some(60.0), streak: Some(30.0), ghosts: Some(70.0), ..Default::default() })),
        ];
        let mut out = serde_json::Map::new();
        for (name, e) in cases {
            let data = run(&e, &b);
            let sh = e.shape.filled(e.kind);
            out.insert(name.into(), serde_json::json!({"angle": sh.angle, "width": sh.width, "spread": sh.spread, "size": sh.size, "directional": sh.directional, "reach": sh.reach, "x": sh.x, "y": sh.y, "radius": sh.radius, "softness": sh.softness, "streak": sh.streak, "ghosts": sh.ghosts, "invert": sh.invert, "data": data}));
        }
        let doc = serde_json::json!({"gw": GW, "gh": GH, "pw": 32, "ph": 24, "person": p.data, "cases": out});
        std::fs::write(format!("{dir}/effects_ref.json"), doc.to_string()).unwrap();
    }

    #[test]
    fn relight_blend_roundtrips_as_json() {
        let j = r#"{"effects":[{"id":"rl","type":"radial","blend":"relight"}]}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!(r.effects[0].blend, Blend::Relight);
        let back = serde_json::to_string(&r).unwrap();
        assert!(back.contains("\"blend\":\"relight\""), "{back}");
        assert_eq!(Recipe::from_json(&back).unwrap(), r);
        assert_eq!(RELIGHT_GAIN, 1.0);
    }

    #[test]
    fn follow_roundtrips_defaults_zero_and_clamps() {
        let j = r#"{"effects":[{"id":"r","type":"rim","blend":"add","shape":{"follow":70}}]}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!(r.effects[0].shape.follow, Some(70.0));
        let back = serde_json::to_string(&r).unwrap();
        assert!(back.contains("\"follow\":70"), "{back}");
        assert_eq!(r.effects[0].shape.filled(FxType::Rim).follow, 70.0);
        assert_eq!(EffectShape::default().filled(FxType::Rim).follow, 0.0);
        let mut bad = Recipe::from_json("{}").unwrap();
        bad.effects = vec![fx("f", FxType::Rim, EffectShape { follow: Some(150.0), ..Default::default() })];
        let c = bad.clamp_to_ranges();
        assert!(c.iter().any(|x| x.path == "effects[0].shape.follow"), "{c:?}");
        assert_eq!(bad.effects[0].shape.follow, Some(100.0));
    }
}
