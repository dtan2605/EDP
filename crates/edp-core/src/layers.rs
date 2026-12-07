//! Lớp vùng (GĐ2g, spec mục 3.2): kiểu `Mask`, `Layer` theo `docs/specs/recipe.schema.json` (`layer`, `layerAdjust`), kiểm khoảng, kẹp và kiểm "chưa hỗ trợ".
//! Engine chỉ hỗ trợ `adjust.exposure` và `adjust.temp` (spec D3); các trường khác vẫn đọc và ghi lại được.
use crate::recipe::{ClampedField, Hsl};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Tối đa 16 lớp (FR-020, schema `maxItems`).
pub const MAX_LAYERS: usize = 16;
/// Giới hạn nét cọ (GĐ1d6c3b, spec mục 3; đề xuất của trợ lý): nét mỗi lớp, điểm mỗi nét, điểm cả Recipe.
pub const MAX_STROKES_PER_LAYER: usize = 200;
pub const MAX_POINTS_PER_STROKE: usize = 1000;
pub const MAX_POINTS_PER_RECIPE: usize = 20000;
/// Khoảng của `Stroke.radius` (phần mười nghìn cạnh dài ảnh) và của tọa độ điểm (phần mười nghìn mỗi chiều).
pub const STROKE_RADIUS_MIN: u32 = 5;
pub const STROKE_RADIUS_MAX: u32 = 2500;
pub const STROKE_PT_MAX: u32 = 10000;

/// Các mặt nạ truyền cho engine lúc render, theo khóa (`Layer::mask_key`). BTreeMap để thứ tự tất định.
pub type LayerMasks = BTreeMap<String, Mask>;

/// Đặt bốn mặt nạ AI built-in vào `m` (`background` = 1 − `person`), **giữ nguyên các khóa khác**.
///
/// Dùng khi tải lại mặt nạ sau khi ảnh đổi (xóa vật thể): object mask của SAM 3 (CR-012,
/// khóa `object:<cụm>`) phải còn, nếu không lớp object báo `LAYER_MASK_MISSING`.
pub fn set_builtin_masks(m: &mut LayerMasks, skin: Mask, person: Mask, clothes: Mask) {
    m.insert("background".to_string(), person.inverted());
    m.insert("skin".to_string(), skin);
    m.insert("person".to_string(), person);
    m.insert("clothes".to_string(), clothes);
}

/// Mặt nạ một kênh, giá trị [0, 1], hàng trước. Phủ toàn ảnh bất kể độ phân giải: tọa độ chuẩn hóa (u, v) trong [0, 1].
#[derive(Clone, Debug, PartialEq)]
pub struct Mask {
    pub width: u32,
    pub height: u32,
    pub data: Vec<f32>,
}

impl Mask {
    /// Kiểm kích thước khác 0, đủ `width * height` phần tử, mọi giá trị hữu hạn trong [0, 1].
    pub fn new(width: u32, height: u32, data: Vec<f32>) -> Result<Mask, String> {
        if width == 0 || height == 0 {
            return Err("mặt nạ có chiều bằng 0".into());
        }
        if data.len() != width as usize * height as usize {
            return Err(format!("mặt nạ {width}x{height} cần {} phần tử, có {}", width as usize * height as usize, data.len()));
        }
        if data.iter().any(|v| !v.is_finite() || *v < 0.0 || *v > 1.0) {
            return Err("mặt nạ có giá trị ngoài [0, 1] hoặc không hữu hạn".into());
        }
        Ok(Mask { width, height, data })
    }

    /// Giá trị tại ô (x, y), tọa độ ngoài biên bị kẹp vào biên.
    pub fn at(&self, x: i64, y: i64) -> f64 {
        let xi = x.clamp(0, self.width as i64 - 1) as usize;
        let yi = y.clamp(0, self.height as i64 - 1) as usize;
        self.data[yi * self.width as usize + xi] as f64
    }

    /// Lấy mẫu song tuyến tính tại (u, v) chuẩn hóa: tâm ô i ở (i + 0,5) / chiều; ngoài biên kẹp vào ô biên (spec mục 3.3).
    pub fn sample(&self, u: f64, v: f64) -> f64 {
        let fx = u * self.width as f64 - 0.5;
        let fy = v * self.height as f64 - 0.5;
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let (xi, yi) = (x0 as i64, y0 as i64);
        let top = self.at(xi, yi) * (1.0 - tx) + self.at(xi + 1, yi) * tx;
        let bottom = self.at(xi, yi + 1) * (1.0 - tx) + self.at(xi + 1, yi + 1) * tx;
        top * (1.0 - ty) + bottom * ty
    }

    /// Trung bình mọi ô (tổng theo f64).
    pub fn mean(&self) -> f64 {
        self.data.iter().map(|v| *v as f64).sum::<f64>() / self.data.len() as f64
    }

    /// Mặt nạ đảo `1 − m` từng ô.
    pub fn inverted(&self) -> Mask {
        Mask { width: self.width, height: self.height, data: self.data.iter().map(|v| 1.0 - *v).collect() }
    }
}

/// Mặt nạ mềm của người trong ảnh (GĐ2g), do `edp-mask` sinh: `skin` (da) và `person` (mọi lớp trừ nền). Mặt nạ nền là `person.inverted()`.
#[derive(Clone, Debug, PartialEq)]
pub struct SubjectMasks {
    pub skin: Mask,
    pub person: Mask,
    /// Quần áo (GĐ1d9a): p(lớp 4) của model, không gồm tóc và lớp khác.
    pub clothes: Mask,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskType {
    Skin,
    Background,
    Subject,
    Brush,
    Clothes,
    Object,
}

fn default_true() -> bool {
    true
}

fn default_opacity() -> f64 {
    100.0
}

/// Một nét cọ (GĐ1d6c3b, spec mục 3): thêm hoặc bớt khỏi mặt nạ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StrokeMode {
    Add,
    Erase,
}

fn default_hardness() -> f64 {
    50.0
}

/// Nét cọ: `radius` là phần mười nghìn của cạnh dài ảnh (5…2500); `hardness` 0…100; `pts` là mảng phẳng `x0, y0, x1, y1, ...`
/// (mỗi giá trị 0…10000, phần mười nghìn của chiều tương ứng), nối thành đường gấp khúc; một điểm là một chấm.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    pub mode: StrokeMode,
    pub radius: u32,
    #[serde(default = "default_hardness")]
    pub hardness: f64,
    /// Cọ thông minh (GĐ1d6c3b2): 0 = cọ thường (không xuất ra JSON); 1…100 = độ nhạy khi cắt nét theo biên vật thể (`mask_resolve`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub snap: f64,
    pub pts: Vec<u32>,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

/// Nguồn mặt nạ của một lớp: `kind`, `reference` (JSON `ref`, không dùng), nét cọ `strokes` và tinh chỉnh biên.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayerMask {
    #[serde(rename = "type")]
    pub kind: MaskType,
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Khóa semantic ổn định của object mask (CR-012); chỉ dùng khi `type` là `object`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semantic: Option<String>,
    /// 0…100.
    #[serde(default)]
    pub feather: f64,
    /// −50…+50.
    #[serde(default)]
    pub expand: f64,
    #[serde(default)]
    pub invert: bool,
    /// Nét cọ theo thứ tự (GĐ1d6c3b); rỗng thì không có trong JSON.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strokes: Vec<Stroke>,
}

/// Điều chỉnh của một lớp (schema `layerAdjust`). Mọi giá trị vắng mặt là 0. `exposure` −5…+5 (EV); các thanh còn lại −100…+100.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LayerAdjust {
    #[serde(default)]
    pub exposure: f64,
    #[serde(default)]
    pub contrast: f64,
    #[serde(default)]
    pub highlights: f64,
    #[serde(default)]
    pub shadows: f64,
    #[serde(default)]
    pub temp: f64,
    #[serde(default)]
    pub tint: f64,
    #[serde(default)]
    pub vibrance: f64,
    #[serde(default)]
    pub saturation: f64,
    #[serde(default)]
    pub hsl: Hsl,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 0…100, mặc định 100.
    #[serde(default = "default_opacity")]
    pub opacity: f64,
    pub mask: LayerMask,
    pub adjust: LayerAdjust,
}

fn in_range(v: f64, lo: f64, hi: f64) -> bool {
    !v.is_nan() && v >= lo && v <= hi
}

/// Kiểm một nét (dùng chung cho lớp vùng và xóa vật thể, `heal.rs`). `q` là đường dẫn để báo lỗi.
pub(crate) fn validate_stroke(q: &str, st: &Stroke) -> Result<(), String> {
    if !(STROKE_RADIUS_MIN..=STROKE_RADIUS_MAX).contains(&st.radius) {
        return Err(format!("{q}.radius {} ngoài [{STROKE_RADIUS_MIN}, {STROKE_RADIUS_MAX}]", st.radius));
    }
    if !in_range(st.hardness, 0.0, 100.0) {
        return Err(format!("{q}.hardness {} ngoài [0, 100]", st.hardness));
    }
    if !in_range(st.snap, 0.0, 100.0) {
        return Err(format!("{q}.snap {} ngoài [0, 100]", st.snap));
    }
    if st.pts.len() < 2 || st.pts.len() % 2 != 0 {
        return Err(format!("{q}.pts phải có số phần tử chẵn và tối thiểu 2 (có {})", st.pts.len()));
    }
    if st.pts.len() > 2 * MAX_POINTS_PER_STROKE {
        return Err(format!("{q}.pts có {} điểm, tối đa {MAX_POINTS_PER_STROKE}", st.pts.len() / 2));
    }
    if let Some(v) = st.pts.iter().find(|v| **v > STROKE_PT_MAX) {
        return Err(format!("{q}.pts có giá trị {v} ngoài [0, {STROKE_PT_MAX}]"));
    }
    Ok(())
}

/// Kẹp một nét về khoảng của `validate_stroke`.
pub(crate) fn clamp_stroke(q: &str, st: &mut Stroke, o: &mut Vec<ClampedField>) {
    let r = st.radius.clamp(STROKE_RADIUS_MIN, STROKE_RADIUS_MAX);
    if r != st.radius {
        o.push(ClampedField { path: format!("{q}.radius"), before: st.radius as f64, after: r as f64 });
        st.radius = r;
    }
    clamp_field(&format!("{q}.hardness"), &mut st.hardness, 0.0, 100.0, 50.0, o);
    clamp_field(&format!("{q}.snap"), &mut st.snap, 0.0, 100.0, 0.0, o);
    for (j, v) in st.pts.iter_mut().enumerate() {
        if *v > STROKE_PT_MAX {
            o.push(ClampedField { path: format!("{q}.pts[{j}]"), before: *v as f64, after: STROKE_PT_MAX as f64 });
            *v = STROKE_PT_MAX;
        }
    }
}

fn clamp_field(path: &str, v: &mut f64, lo: f64, hi: f64, def: f64, out: &mut Vec<ClampedField>) {
    let before = *v;
    let after = if before.is_nan() { def } else { before.clamp(lo, hi) };
    if before.is_nan() || after != before {
        *v = after;
        out.push(ClampedField { path: path.to_string(), before, after });
    }
}

impl Layer {
    /// Lớp có chỉnh sửa mặt nạ (GĐ1d6c3b): vùng tự vẽ (`brush`), có nét cọ, hoặc `expand`/`feather` khác 0. Mặt nạ cuối của lớp này do `mask_resolve` dựng.
    pub fn has_mask_edits(&self) -> bool {
        self.mask.kind == MaskType::Brush || !self.mask.strokes.is_empty() || self.mask.expand != 0.0 || self.mask.feather != 0.0
    }

    /// Lớp cần mặt nạ AI (da, nền, người) làm mặt nạ gốc.
    pub fn needs_ai_mask(&self) -> bool {
        matches!(self.mask.kind, MaskType::Skin | MaskType::Background | MaskType::Subject | MaskType::Clothes | MaskType::Object)
    }

    /// Bản sao cho **khung tạm khi kéo** (2026-12-07): nét thông minh vẽ như cọ thường (`snap` = 0), đúng như `BrushLayer` chỉ gắn `snap` lúc thả chuột.
    /// Nhờ vậy khung tạm dựng được ở lưới thô và không cần `Guide`; ảnh của chủ dự án (lớp Quần áo 13 nét snap 50) kéo cọ rất giật khi
    /// mỗi khung phải cắt lại cả lớp ở lưới 1024 (đo: 61,5 ms so với 7,2 ms ở lưới 256, `crates/edp-core/examples/mask_bench.rs`).
    pub fn without_snap(&self) -> Layer {
        let mut l = self.clone();
        for s in &mut l.mask.strokes {
            s.snap = 0.0;
        }
        l
    }

    /// Khóa của mặt nạ trong `LayerMasks`: `layer:<id>` cho lớp có chỉnh sửa mặt nạ (GĐ1d6c3b); không thì `reference` nếu có; ngược lại theo loại
    /// (`skin`, `background`, `person` cho `subject`, `brush`).
    pub fn mask_key(&self) -> String {
        if self.has_mask_edits() {
            return format!("layer:{}", self.id);
        }
        if let Some(r) = &self.mask.reference {
            return r.clone();
        }
        match self.mask.kind {
            MaskType::Skin => "skin",
            MaskType::Background => "background",
            MaskType::Subject => "person",
            MaskType::Brush => "brush",
            MaskType::Clothes => "clothes",
            MaskType::Object => return self.mask.reference.clone().unwrap_or_else(|| format!("layer:{}", self.id)),
        }
        .to_string()
    }

    /// Tên các trường engine chưa hỗ trợ mà lớp này đang đặt khác mặc định (`invert` do engine, `feather`, `expand` và nét cọ do `mask_resolve` đảm nhiệm).
    /// Từ GĐ1d6c3c engine hỗ trợ `exposure`, `temp`, `saturation`, `vibrance` và `hsl`; còn từ chối `contrast`, `highlights`, `shadows`, `tint`.
    pub fn unsupported(&self) -> Vec<String> {
        let a = &self.adjust;
        let mut v = Vec::new();
        for (name, x) in [("adjust.contrast", a.contrast), ("adjust.highlights", a.highlights), ("adjust.shadows", a.shadows), ("adjust.tint", a.tint)] {
            if x != 0.0 {
                v.push(name.to_string());
            }
        }
        v
    }

    fn validate(&self, i: usize) -> Result<(), String> {
        let p = format!("layers[{i}]");
        if self.id.is_empty() {
            return Err(format!("{p}.id rỗng"));
        }
        match self.mask.kind {
            MaskType::Object => {
                if self.mask.semantic.as_deref().unwrap_or("").trim().is_empty() {
                    return Err(format!("{p}.mask.semantic bắt buộc cho object"));
                }
                if self.mask.reference.as_deref().unwrap_or("").trim().is_empty() {
                    return Err(format!("{p}.mask.ref bắt buộc cho object"));
                }
            }
            _ if self.mask.semantic.is_some() => return Err(format!("{p}.mask.semantic chỉ dùng cho object")),
            _ => {}
        }
        if !in_range(self.opacity, 0.0, 100.0) {
            return Err(format!("{p}.opacity {} ngoài [0, 100]", self.opacity));
        }
        if !in_range(self.mask.feather, 0.0, 100.0) {
            return Err(format!("{p}.mask.feather {} ngoài [0, 100]", self.mask.feather));
        }
        if !in_range(self.mask.expand, -50.0, 50.0) {
            return Err(format!("{p}.mask.expand {} ngoài [-50, 50]", self.mask.expand));
        }
        if self.mask.strokes.len() > MAX_STROKES_PER_LAYER {
            return Err(format!("{p}.mask.strokes có {} nét, tối đa {MAX_STROKES_PER_LAYER}", self.mask.strokes.len()));
        }
        for (k, st) in self.mask.strokes.iter().enumerate() {
            validate_stroke(&format!("{p}.mask.strokes[{k}]"), st)?;
        }
        let a = &self.adjust;
        if !in_range(a.exposure, -5.0, 5.0) {
            return Err(format!("{p}.adjust.exposure {} ngoài [-5, 5]", a.exposure));
        }
        for (name, x) in [
            ("contrast", a.contrast),
            ("highlights", a.highlights),
            ("shadows", a.shadows),
            ("temp", a.temp),
            ("tint", a.tint),
            ("vibrance", a.vibrance),
            ("saturation", a.saturation),
        ] {
            if !in_range(x, -100.0, 100.0) {
                return Err(format!("{p}.adjust.{name} {x} ngoài [-100, 100]"));
            }
        }
        for (band, b) in a.hsl.bands() {
            for (field, x) in [("hue", b.hue), ("sat", b.sat), ("lum", b.lum)] {
                if !in_range(x, -100.0, 100.0) {
                    return Err(format!("{p}.adjust.hsl.{band}.{field} {x} ngoài [-100, 100]"));
                }
            }
        }
        Ok(())
    }

    fn clamp(&mut self, i: usize, o: &mut Vec<ClampedField>) {
        let p = format!("layers[{i}]");
        clamp_field(&format!("{p}.opacity"), &mut self.opacity, 0.0, 100.0, 100.0, o);
        clamp_field(&format!("{p}.mask.feather"), &mut self.mask.feather, 0.0, 100.0, 0.0, o);
        clamp_field(&format!("{p}.mask.expand"), &mut self.mask.expand, -50.0, 50.0, 0.0, o);
        for (k, st) in self.mask.strokes.iter_mut().enumerate() {
            clamp_stroke(&format!("{p}.mask.strokes[{k}]"), st, o);
        }
        let a = &mut self.adjust;
        clamp_field(&format!("{p}.adjust.exposure"), &mut a.exposure, -5.0, 5.0, 0.0, o);
        for (name, x) in [
            ("contrast", &mut a.contrast),
            ("highlights", &mut a.highlights),
            ("shadows", &mut a.shadows),
            ("temp", &mut a.temp),
            ("tint", &mut a.tint),
            ("vibrance", &mut a.vibrance),
            ("saturation", &mut a.saturation),
        ] {
            clamp_field(&format!("{p}.adjust.{name}"), x, -100.0, 100.0, 0.0, o);
        }
        let h = &mut a.hsl;
        for (band, b) in [
            ("red", &mut h.red),
            ("orange", &mut h.orange),
            ("yellow", &mut h.yellow),
            ("green", &mut h.green),
            ("aqua", &mut h.aqua),
            ("blue", &mut h.blue),
            ("purple", &mut h.purple),
            ("magenta", &mut h.magenta),
        ] {
            clamp_field(&format!("{p}.adjust.hsl.{band}.hue"), &mut b.hue, -100.0, 100.0, 0.0, o);
            clamp_field(&format!("{p}.adjust.hsl.{band}.sat"), &mut b.sat, -100.0, 100.0, 0.0, o);
            clamp_field(&format!("{p}.adjust.hsl.{band}.lum"), &mut b.lum, -100.0, 100.0, 0.0, o);
        }
    }
}

/// Kiểm danh sách lớp: tối đa 16, `id` không rỗng và không trùng, từng lớp trong khoảng của schema.
pub fn validate_layers(layers: &[Layer]) -> Result<(), String> {
    if layers.len() > MAX_LAYERS {
        return Err(format!("layers có {} lớp, tối đa {MAX_LAYERS}", layers.len()));
    }
    for (i, l) in layers.iter().enumerate() {
        l.validate(i)?;
        if layers[..i].iter().any(|o| o.id == l.id) {
            return Err(format!("layers[{i}].id {:?} trùng", l.id));
        }
    }
    let points: usize = layers.iter().flat_map(|l| l.mask.strokes.iter()).map(|s| s.pts.len() / 2).sum();
    if points > MAX_POINTS_PER_RECIPE {
        return Err(format!("các nét cọ có {points} điểm, tối đa {MAX_POINTS_PER_RECIPE} cho cả Recipe"));
    }
    Ok(())
}

/// Có lớp **bật** cần mặt nạ AI (da, nền, người) không: không thì không cần chạy mô hình (spec GĐ1d6c3b mục 4).
pub fn needs_ai_masks(layers: &[Layer]) -> bool {
    layers.iter().any(|l| l.enabled && l.needs_ai_mask())
}

/// Có lớp **bật** có nét cọ thông minh (`snap > 0`) không: có thì cần `Guide` (spec GĐ1d6c3b2 mục 5).
pub fn needs_guide(layers: &[Layer]) -> bool {
    layers.iter().any(|l| l.enabled && l.mask.strokes.iter().any(|s| s.snap > 0.0))
}

/// Kẹp mọi trường số của các lớp về khoảng của `validate_layers`; NaN thành mặc định.
pub fn clamp_layers(layers: &mut [Layer], out: &mut Vec<ClampedField>) {
    for (i, l) in layers.iter_mut().enumerate() {
        l.clamp(i, out);
    }
}

/// Engine GĐ2g chỉ hỗ trợ `exposure` và `temp`: lỗi `LAYER_ADJUST_UNSUPPORTED` hoặc `LAYER_MASK_OPTION_UNSUPPORTED` cho lớp **bật** có trường khác (lớp tắt bị bỏ qua).
pub fn check_supported(layers: &[Layer]) -> Result<(), String> {
    for (i, l) in layers.iter().enumerate().filter(|(_, l)| l.enabled) {
        if let Some(f) = l.unsupported().into_iter().next() {
            let code = if f.starts_with("mask.") { "LAYER_MASK_OPTION_UNSUPPORTED" } else { "LAYER_ADJUST_UNSUPPORTED" };
            return Err(format!("{code}: layers[{i}].{f}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(id: &str, kind: MaskType) -> Layer {
        Layer { id: id.into(), name: None, enabled: true, opacity: 100.0, mask: LayerMask { kind, reference: None, semantic: None, feather: 0.0, expand: 0.0, invert: false, strokes: Vec::new() }, adjust: LayerAdjust::default() }
    }

    #[test]
    fn layer_json_roundtrip_and_defaults() {
        let j = r#"{"id":"a","mask":{"type":"skin"},"adjust":{"exposure":0.5,"temp":-20}}"#;
        let l: Layer = serde_json::from_str(j).unwrap();
        assert!(l.enabled && l.opacity == 100.0 && l.name.is_none());
        assert_eq!((l.mask.kind, l.mask.feather, l.mask.invert), (MaskType::Skin, 0.0, false));
        assert_eq!((l.adjust.exposure, l.adjust.temp, l.adjust.tint), (0.5, -20.0, 0.0));
        let back: Layer = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
        assert_eq!(back, l);
        assert!(serde_json::to_string(&l).unwrap().contains(r#""type":"skin""#));
    }

    #[test]
    fn mask_key_follows_reference_then_kind() {
        assert_eq!(layer("a", MaskType::Skin).mask_key(), "skin");
        assert_eq!(layer("a", MaskType::Background).mask_key(), "background");
        assert_eq!(layer("a", MaskType::Subject).mask_key(), "person");
        assert_eq!(layer("a", MaskType::Clothes).mask_key(), "clothes", "GĐ1d9a: quần áo có khóa riêng");
        assert!(layer("a", MaskType::Clothes).needs_ai_mask(), "quần áo là mặt nạ AI");
        let c: Layer = serde_json::from_str(r#"{"id":"c","enabled":true,"opacity":100,"mask":{"type":"clothes"},"adjust":{}}"#).unwrap();
        assert_eq!(c.mask.kind, MaskType::Clothes);
        assert!(serde_json::to_string(&c).unwrap().contains(r#""type":"clothes""#));
        assert_eq!(layer("a", MaskType::Brush).mask_key(), "layer:a", "vùng tự vẽ luôn có khóa theo lớp");
        let mut l = layer("a", MaskType::Skin);
        l.mask.reference = Some("m1".into());
        assert_eq!(l.mask_key(), "m1");
        l.mask.feather = 5.0;
        assert_eq!(l.mask_key(), "layer:a", "lớp có chỉnh sửa mặt nạ ưu tiên khóa theo lớp");
    }

    /// Tải lại mặt nạ AI sau khi xóa vật thể không được xóa object mask đã nạp (CR-012).
    #[test]
    fn builtin_masks_keep_object_masks() {
        let mut m = LayerMasks::new();
        m.insert("object:stone".into(), Mask::new(2, 1, vec![0.5, 1.0]).unwrap());
        set_builtin_masks(&mut m, Mask::new(1, 1, vec![0.2]).unwrap(), Mask::new(1, 1, vec![0.4]).unwrap(), Mask::new(1, 1, vec![0.1]).unwrap());
        assert_eq!(m.get("object:stone").map(|x| x.data.clone()), Some(vec![0.5, 1.0]));
        assert_eq!(m["skin"].data, vec![0.2]);
        assert_eq!(m["person"].data, vec![0.4]);
        assert_eq!(m["clothes"].data, vec![0.1]);
        assert_eq!(m["background"].data, vec![0.6]);
    }

    #[test]
    fn validate_layers_rejects_bad_lists() {
        let many: Vec<Layer> = (0..17).map(|i| layer(&format!("l{i}"), MaskType::Skin)).collect();
        assert!(validate_layers(&many[..16]).is_ok());
        assert!(validate_layers(&many).unwrap_err().contains("tối đa 16"));
        assert!(validate_layers(&[layer("a", MaskType::Skin), layer("a", MaskType::Background)]).unwrap_err().contains("trùng"));
        assert!(validate_layers(&[layer("", MaskType::Skin)]).unwrap_err().contains("id rỗng"));
        let mut l = layer("a", MaskType::Skin);
        l.opacity = 120.0;
        assert!(validate_layers(&[l]).unwrap_err().contains("opacity"));
        let mut l = layer("a", MaskType::Skin);
        l.adjust.exposure = 5.5;
        assert!(validate_layers(&[l]).unwrap_err().contains("exposure"));
        let mut l = layer("a", MaskType::Skin);
        l.adjust.hsl.red.sat = 150.0;
        assert!(validate_layers(&[l]).unwrap_err().contains("hsl.red.sat"));
    }

    #[test]
    fn clamp_layers_reports_paths() {
        let mut ls = vec![layer("a", MaskType::Skin), layer("b", MaskType::Background)];
        ls[1].opacity = 150.0;
        ls[1].adjust.exposure = -7.0;
        ls[0].adjust.temp = f64::NAN;
        let mut o = Vec::new();
        clamp_layers(&mut ls, &mut o);
        let paths: Vec<&str> = o.iter().map(|c| c.path.as_str()).collect();
        assert_eq!(paths, ["layers[0].adjust.temp", "layers[1].opacity", "layers[1].adjust.exposure"]);
        assert_eq!((ls[0].adjust.temp, ls[1].opacity, ls[1].adjust.exposure), (0.0, 100.0, -5.0));
        assert!(validate_layers(&ls).is_ok());
    }

    #[test]
    fn check_supported_accepts_exposure_temp_invert_feather_expand_and_rejects_rest() {
        let mut l = layer("a", MaskType::Skin);
        l.adjust.exposure = 0.7;
        l.adjust.temp = -30.0;
        l.mask.invert = true;
        assert!(check_supported(&[l.clone()]).is_ok());
        let mut c = l.clone();
        c.adjust.contrast = 5.0;
        assert_eq!(check_supported(&[c.clone()]).unwrap_err(), "LAYER_ADJUST_UNSUPPORTED: layers[0].adjust.contrast");
        c.enabled = false;
        assert!(check_supported(&[c]).is_ok(), "lớp tắt bị bỏ qua");
        let mut f = l.clone();
        f.mask.feather = 10.0;
        f.mask.expand = -5.0;
        assert!(check_supported(&[l, f]).is_ok(), "feather và expand do mask_resolve đảm nhiệm nên không còn bị từ chối");
        // GĐ1d6c3c: saturation, vibrance và hsl được hỗ trợ; contrast, highlights, shadows, tint vẫn bị từ chối
        let mut h = layer("h", MaskType::Skin);
        h.adjust.hsl.blue.lum = 3.0;
        h.adjust.saturation = -20.0;
        h.adjust.vibrance = 15.0;
        assert!(check_supported(&[h.clone()]).is_ok());
        for (name, set) in [("highlights", 1), ("shadows", 2), ("tint", 3)] {
            let mut x = h.clone();
            match set {
                1 => x.adjust.highlights = 4.0,
                2 => x.adjust.shadows = 4.0,
                _ => x.adjust.tint = 4.0,
            }
            assert_eq!(check_supported(&[x]).unwrap_err(), format!("LAYER_ADJUST_UNSUPPORTED: layers[0].adjust.{name}"));
        }
    }

    fn stroke(radius: u32, pts: &[u32]) -> Stroke {
        Stroke { mode: StrokeMode::Add, radius, hardness: 50.0, snap: 0.0, pts: pts.to_vec() }
    }

    #[test]
    fn strokes_roundtrip_default_empty_and_hardness_default() {
        let j = r#"{"id":"a","mask":{"type":"brush","strokes":[{"mode":"erase","radius":300,"pts":[1,2,3,4]},{"mode":"add","radius":5,"hardness":0,"pts":[10000,0]}]},"adjust":{}}"#;
        let l: Layer = serde_json::from_str(j).unwrap();
        assert_eq!(l.mask.kind, MaskType::Brush);
        assert_eq!(l.mask.strokes.len(), 2);
        assert_eq!((l.mask.strokes[0].mode, l.mask.strokes[0].hardness), (StrokeMode::Erase, 50.0), "hardness mặc định 50");
        assert_eq!(l.mask.strokes[1].pts, vec![10000, 0]);
        let back: Layer = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
        assert_eq!(back, l);
        // không nét thì không có trong JSON
        let none = layer("a", MaskType::Skin);
        assert!(!serde_json::to_string(&none).unwrap().contains("strokes"));
        // giá trị không nguyên hoặc âm không đọc được (giao diện luôn gửi số nguyên)
        assert!(serde_json::from_str::<Layer>(r#"{"id":"a","mask":{"type":"brush","strokes":[{"mode":"add","radius":300.5,"pts":[1,2]}]},"adjust":{}}"#).is_err());
        assert!(serde_json::from_str::<Layer>(r#"{"id":"a","mask":{"type":"brush","strokes":[{"mode":"add","radius":300,"pts":[-1,2]}]},"adjust":{}}"#).is_err());
        assert!(serde_json::from_str::<Layer>(r#"{"id":"a","mask":{"type":"brush","strokes":[{"mode":"draw","radius":300,"pts":[1,2]}]},"adjust":{}}"#).is_err());
    }

    #[test]
    fn strokes_are_validated_against_the_limits() {
        let mut l = layer("a", MaskType::Brush);
        l.mask.strokes = vec![stroke(300, &[1, 2])];
        assert!(validate_layers(&[l.clone()]).is_ok());
        for (bad, what) in [
            (stroke(4, &[1, 2]), "radius"),
            (stroke(2501, &[1, 2]), "radius"),
            (stroke(300, &[1]), "pts"),
            (stroke(300, &[]), "pts"),
            (stroke(300, &[1, 2, 3]), "pts"),
            (stroke(300, &[10001, 2]), "pts"),
        ] {
            let mut x = l.clone();
            x.mask.strokes = vec![bad];
            assert!(validate_layers(&[x]).unwrap_err().contains(what), "{what}");
        }
        let mut x = l.clone();
        x.mask.strokes = vec![Stroke { mode: StrokeMode::Add, radius: 300, hardness: 101.0, snap: 0.0, pts: vec![1, 2] }];
        assert!(validate_layers(&[x]).unwrap_err().contains("hardness"));
        // giới hạn số nét, số điểm mỗi nét, số điểm cả Recipe
        let mut many = l.clone();
        many.mask.strokes = vec![stroke(300, &[1, 2]); MAX_STROKES_PER_LAYER];
        assert!(validate_layers(&[many.clone()]).is_ok());
        many.mask.strokes.push(stroke(300, &[1, 2]));
        assert!(validate_layers(&[many]).unwrap_err().contains("tối đa 200"));
        let mut long = l.clone();
        long.mask.strokes = vec![stroke(300, &vec![5; 2 * MAX_POINTS_PER_STROKE])];
        assert!(validate_layers(&[long.clone()]).is_ok());
        long.mask.strokes = vec![stroke(300, &vec![5; 2 * MAX_POINTS_PER_STROKE + 2])];
        assert!(validate_layers(&[long]).unwrap_err().contains("tối đa 1000"));
        // 20 nét × 1000 điểm = đúng 20000 điểm thì đạt, thêm một điểm thì vượt giới hạn cả Recipe
        let mut total = l.clone();
        total.mask.strokes = vec![stroke(300, &vec![5; 2 * MAX_POINTS_PER_STROKE]); 20];
        assert!(validate_layers(&[total.clone()]).is_ok());
        total.mask.strokes.push(stroke(300, &[5, 5]));
        assert!(validate_layers(&[total]).unwrap_err().contains("tối đa 20000"));
    }

    #[test]
    fn strokes_are_clamped_and_reported() {
        let mut l = layer("a", MaskType::Brush);
        l.mask.strokes = vec![Stroke { mode: StrokeMode::Erase, radius: 3, hardness: 150.0, snap: 0.0, pts: vec![10001, 5] }];
        let mut o = Vec::new();
        clamp_layers(std::slice::from_mut(&mut l), &mut o);
        let paths: Vec<&str> = o.iter().map(|c| c.path.as_str()).collect();
        assert_eq!(paths, ["layers[0].mask.strokes[0].radius", "layers[0].mask.strokes[0].hardness", "layers[0].mask.strokes[0].pts[0]"]);
        assert_eq!((l.mask.strokes[0].radius, l.mask.strokes[0].hardness, l.mask.strokes[0].pts[0]), (5, 100.0, 10000));
        assert!(validate_layers(&[l]).is_ok());
    }

    #[test]
    fn has_mask_edits_needs_ai_and_the_model_gate() {
        assert!(!layer("a", MaskType::Skin).has_mask_edits());
        assert!(layer("a", MaskType::Brush).has_mask_edits());
        let mut e = layer("a", MaskType::Background);
        e.mask.expand = 1.0;
        assert!(e.has_mask_edits() && e.needs_ai_mask());
        let mut s = layer("a", MaskType::Subject);
        s.mask.strokes = vec![stroke(300, &[1, 2])];
        assert!(s.has_mask_edits());
        assert!(!layer("b", MaskType::Brush).needs_ai_mask());
        // chỉ lớp BẬT cần AI mới đòi mô hình
        let brush = layer("b", MaskType::Brush);
        let mut off = layer("c", MaskType::Skin);
        off.enabled = false;
        assert!(!needs_ai_masks(&[]));
        assert!(!needs_ai_masks(&[brush.clone()]));
        assert!(!needs_ai_masks(&[brush.clone(), off.clone()]));
        assert!(needs_ai_masks(&[brush, layer("d", MaskType::Subject)]));
    }

    #[test]
    fn without_snap_keeps_everything_else_for_the_drag_frame() {
        let mut l = layer("a", MaskType::Clothes);
        l.mask.feather = 15.0;
        let mut s1 = stroke(300, &[1, 2, 3, 4]);
        s1.snap = 50.0;
        let mut s2 = stroke(300, &[5, 6]);
        s2.snap = 0.0;
        l.mask.strokes = vec![s1, s2];
        let f = l.without_snap();
        assert_eq!(f.mask.strokes[0].snap, 0.0);
        assert_eq!(f.mask.strokes[0].pts, vec![1, 2, 3, 4]);
        assert_eq!(f.mask.strokes[1].mode, StrokeMode::Add);
        assert_eq!(f.mask.feather, 15.0);
        assert_eq!(f.id, "a");
        assert_eq!(l.mask.strokes[0].snap, 50.0, "bản gốc không đổi");
    }

    #[test]
    fn mask_inverted_flips_each_cell() {
        let m = Mask::new(2, 1, vec![0.25, 1.0]).unwrap();
        assert_eq!(m.inverted().data, vec![0.75, 0.0]);
        assert_eq!(m.inverted().inverted(), m);
    }

    #[test]
    fn mask_new_validates() {
        assert!(Mask::new(0, 2, vec![]).is_err());
        assert!(Mask::new(2, 2, vec![0.0; 3]).is_err());
        assert!(Mask::new(1, 1, vec![1.5]).is_err());
        assert!(Mask::new(1, 1, vec![f32::NAN]).is_err());
        assert!(Mask::new(2, 2, vec![0.0, 0.25, 0.5, 1.0]).is_ok());
    }

    #[test]
    fn mask_sample_is_bilinear_with_clamped_edges() {
        let m = Mask::new(2, 2, vec![0.0, 1.0, 0.5, 0.0]).unwrap();
        // tâm các ô: u, v = 0,25 và 0,75
        assert!((m.sample(0.25, 0.25) - 0.0).abs() < 1e-12);
        assert!((m.sample(0.75, 0.25) - 1.0).abs() < 1e-12);
        assert!((m.sample(0.25, 0.75) - 0.5).abs() < 1e-12);
        // giữa bốn tâm = trung bình
        assert!((m.sample(0.5, 0.5) - 0.375).abs() < 1e-12);
        // giữa hai tâm hàng trên
        assert!((m.sample(0.5, 0.25) - 0.5).abs() < 1e-12);
        // ngoài biên kẹp vào ô biên
        assert!((m.sample(0.0, 0.0) - 0.0).abs() < 1e-12);
        assert!((m.sample(1.0, 0.0) - 1.0).abs() < 1e-12);
        assert!((m.sample(-3.0, 9.0) - 0.5).abs() < 1e-12);
        assert!((m.mean() - 0.375).abs() < 1e-12);
    }
}
