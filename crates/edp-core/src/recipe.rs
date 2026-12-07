use serde::{Deserialize, Serialize};

use crate::effects::{clamp_effects, validate_effects, Effect};
use crate::geometry::{clamp_geometry, Geometry};
use crate::heal::{clamp_heal, heal_points, validate_heal, HealOp};
use crate::layers::{clamp_layers, validate_layers, Layer, MAX_POINTS_PER_RECIPE};

/// Recipe, trùng tên trường trong docs/specs/recipe.schema.json (GĐ2g: có `layers`, xem `layers.rs`).
/// Trường lạ trong JSON bị bỏ qua khi đọc (serde mặc định).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub base: Base,
    #[serde(default)]
    pub tone: Tone,
    #[serde(default)]
    pub color: Color,
    #[serde(default)]
    pub detail: Detail,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lut: Option<Lut>,
    /// Chủ đề đã dùng để sinh Recipe này (để truy vết, không ảnh hưởng render; GĐ2b). Vắng mặt thì không có trong JSON.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ThemeRef>,
    /// Lớp vùng (GĐ2g, `layers.rs`): áp theo thứ tự mảng, trộn bằng `opacity × mặt nạ`. Rỗng thì không có trong JSON.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<Layer>,
    /// Hiệu ứng ánh sáng (GĐ1d10a, `effects.rs`): áp sau các lớp vùng, theo thứ tự mảng. Rỗng thì không có trong JSON.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<Effect>,
    /// Xóa vật thể và bù nền (GĐ1d15, `heal.rs`): áp trên ảnh nguồn trước mọi chỉnh sửa. Rỗng thì không có trong JSON.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heal: Vec<HealOp>,
    /// Cắt và xoay (GĐ1d22, `geometry.rs`): áp sau render, trước mã hóa. Vắng mặt thì không có trong JSON.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geometry: Option<Geometry>,
}

/// Tham chiếu chủ đề đã dùng: `id` và `version` của Theme (docs/specs/recipe.schema.json, mục `theme`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeRef {
    pub id: String,
    pub version: u32,
}

/// Một trường bị `Recipe::clamp_to_ranges` đổi giá trị: đường dẫn, giá trị trước và sau.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClampedField {
    pub path: String,
    pub before: f64,
    pub after: f64,
}

fn default_version() -> u32 {
    1
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Base {
    /// Đơn vị stop (EV), khoảng −5…+5, mặc định 0. Nhân linear 2^ev.
    #[serde(default)]
    pub exposure: f64,
    #[serde(default)]
    pub wb: Wb,
}

/// Chế độ cân bằng trắng. `AsShot` và `Auto` là phép không đổi ở GĐ1b1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WbMode {
    #[default]
    AsShot,
    Auto,
    Manual,
}

/// Cân bằng trắng. `kelvin` và `tint` chỉ có tác dụng khi `mode` là `Manual`.
/// Thanh tương đối: kelvin 6500 và tint 0 là không đổi (spec GĐ1b1 mục 3.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wb {
    #[serde(default)]
    pub mode: WbMode,
    /// 2000…50000, mặc định 6500.
    #[serde(default = "default_kelvin")]
    pub kelvin: f64,
    /// −150…+150, mặc định 0. Dương là về phía magenta, âm là về phía xanh lá.
    #[serde(default)]
    pub tint: f64,
}

fn default_kelvin() -> f64 {
    6500.0
}

impl Default for Wb {
    fn default() -> Self {
        Wb { mode: WbMode::AsShot, kelvin: 6500.0, tint: 0.0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tone {
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub contrast: f64,
    #[serde(default)]
    pub highlights: f64,
    #[serde(default)]
    pub shadows: f64,
    #[serde(default)]
    pub whites: f64,
    #[serde(default)]
    pub blacks: f64,
    /// None nghĩa là đường chéo (không đổi).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve: Option<Curve>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Curve {
    /// 2…32 điểm (x, y) trong [0, 1], x tăng ngặt.
    pub points: Vec<[f64; 2]>,
}

/// Chi tiết (GĐ1b3a, GĐ1b3b): clarity, sharpen và khử nhiễu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Detail {
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub clarity: f64,
    #[serde(default)]
    pub sharpen: Sharpen,
    #[serde(default)]
    pub denoise: Denoise,
}

/// Khử nhiễu (GĐ1b3b): luma và chroma 0…100, mặc định 0 (không khử).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Denoise {
    #[serde(default)]
    pub luma: f64,
    #[serde(default)]
    pub chroma: f64,
}

/// Làm nét: amount 0…150 (mặc định 0), radius 0,5…3 px (mặc định 1,0), masking 0…100 (mặc định 0).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sharpen {
    #[serde(default)]
    pub amount: f64,
    #[serde(default = "default_radius")]
    pub radius: f64,
    #[serde(default)]
    pub masking: f64,
}

fn default_radius() -> f64 {
    1.0
}

impl Default for Sharpen {
    fn default() -> Self {
        Sharpen { amount: 0.0, radius: 1.0, masking: 0.0 }
    }
}

/// Màu (GĐ1b2): saturation, vibrance, HSL 8 dải và color grading. Mọi giá trị vắng mặt là 0 (riêng `grade.blending` là 50).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Color {
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub vibrance: f64,
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub saturation: f64,
    #[serde(default)]
    pub hsl: Hsl,
    #[serde(default)]
    pub grade: Grade,
}

/// Một dải HSL: mỗi giá trị −100…+100, mặc định 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HslBand {
    #[serde(default)]
    pub hue: f64,
    #[serde(default)]
    pub sat: f64,
    #[serde(default)]
    pub lum: f64,
}

/// Tám dải HSL theo thứ tự hue tăng dần.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hsl {
    #[serde(default)]
    pub red: HslBand,
    #[serde(default)]
    pub orange: HslBand,
    #[serde(default)]
    pub yellow: HslBand,
    #[serde(default)]
    pub green: HslBand,
    #[serde(default)]
    pub aqua: HslBand,
    #[serde(default)]
    pub blue: HslBand,
    #[serde(default)]
    pub purple: HslBand,
    #[serde(default)]
    pub magenta: HslBand,
}

impl Hsl {
    /// Tên và giá trị của tám dải theo thứ tự hue tăng dần (red, orange, yellow, green, aqua, blue, purple, magenta).
    pub fn bands(&self) -> [(&'static str, HslBand); 8] {
        [
            ("red", self.red),
            ("orange", self.orange),
            ("yellow", self.yellow),
            ("green", self.green),
            ("aqua", self.aqua),
            ("blue", self.blue),
            ("purple", self.purple),
            ("magenta", self.magenta),
        ]
    }
}

/// Một bánh xe grading: hue 0…360, sat 0…100, lum −100…+100; mặc định 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GradeWheel {
    #[serde(default)]
    pub hue: f64,
    #[serde(default)]
    pub sat: f64,
    #[serde(default)]
    pub lum: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grade {
    #[serde(default)]
    pub shadows: GradeWheel,
    #[serde(default)]
    pub midtones: GradeWheel,
    #[serde(default)]
    pub highlights: GradeWheel,
    /// 0…100, mặc định 50.
    #[serde(default = "default_blending")]
    pub blending: f64,
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub balance: f64,
}

fn default_blending() -> f64 {
    50.0
}

impl Default for Grade {
    fn default() -> Self {
        Grade { shadows: GradeWheel::default(), midtones: GradeWheel::default(), highlights: GradeWheel::default(), blending: 50.0, balance: 0.0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lut {
    /// Ở GĐ1a: tên tệp .cube thử, không phải kho LUT.
    pub id: String,
    /// 0…100, mặc định 100.
    #[serde(default = "default_intensity")]
    pub intensity: f64,
}

fn default_intensity() -> f64 {
    100.0
}

fn in_range(v: f64, lo: f64, hi: f64) -> bool {
    !v.is_nan() && v >= lo && v <= hi
}

/// Kẹp một số vào [lo, hi]; NaN được thay bằng `def`. Ghi vào `out` nếu giá trị đổi (NaN luôn tính là đổi).
pub(crate) fn clamp_field(path: &str, v: &mut f64, lo: f64, hi: f64, def: f64, out: &mut Vec<ClampedField>) {
    let before = *v;
    let after = if before.is_nan() { def } else { before.clamp(lo, hi) };
    if before.is_nan() || after != before {
        *v = after;
        out.push(ClampedField { path: path.to_string(), before, after });
    }
}

impl Recipe {
    /// Kẹp mọi trường số về khoảng của `validate` (một nguồn: cùng bảng khoảng). NaN thành mặc định của trường.
    /// Trả danh sách trường đã đổi theo thứ tự cố định. Điểm của `tone.curve` không được kẹp (không phải trường số đơn).
    pub fn clamp_to_ranges(&mut self) -> Vec<ClampedField> {
        let mut o: Vec<ClampedField> = Vec::new();
        clamp_field("base.exposure", &mut self.base.exposure, -5.0, 5.0, 0.0, &mut o);
        clamp_field("base.wb.kelvin", &mut self.base.wb.kelvin, 2000.0, 50000.0, 6500.0, &mut o);
        clamp_field("base.wb.tint", &mut self.base.wb.tint, -150.0, 150.0, 0.0, &mut o);
        let t = &mut self.tone;
        clamp_field("tone.contrast", &mut t.contrast, -100.0, 100.0, 0.0, &mut o);
        clamp_field("tone.highlights", &mut t.highlights, -100.0, 100.0, 0.0, &mut o);
        clamp_field("tone.shadows", &mut t.shadows, -100.0, 100.0, 0.0, &mut o);
        clamp_field("tone.whites", &mut t.whites, -100.0, 100.0, 0.0, &mut o);
        clamp_field("tone.blacks", &mut t.blacks, -100.0, 100.0, 0.0, &mut o);
        clamp_field("color.vibrance", &mut self.color.vibrance, -100.0, 100.0, 0.0, &mut o);
        clamp_field("color.saturation", &mut self.color.saturation, -100.0, 100.0, 0.0, &mut o);
        let h = &mut self.color.hsl;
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
            clamp_field(&format!("color.hsl.{band}.hue"), &mut b.hue, -100.0, 100.0, 0.0, &mut o);
            clamp_field(&format!("color.hsl.{band}.sat"), &mut b.sat, -100.0, 100.0, 0.0, &mut o);
            clamp_field(&format!("color.hsl.{band}.lum"), &mut b.lum, -100.0, 100.0, 0.0, &mut o);
        }
        let g = &mut self.color.grade;
        for (zone, w) in [("shadows", &mut g.shadows), ("midtones", &mut g.midtones), ("highlights", &mut g.highlights)] {
            clamp_field(&format!("color.grade.{zone}.hue"), &mut w.hue, 0.0, 360.0, 0.0, &mut o);
            clamp_field(&format!("color.grade.{zone}.sat"), &mut w.sat, 0.0, 100.0, 0.0, &mut o);
            clamp_field(&format!("color.grade.{zone}.lum"), &mut w.lum, -100.0, 100.0, 0.0, &mut o);
        }
        clamp_field("color.grade.blending", &mut g.blending, 0.0, 100.0, 50.0, &mut o);
        clamp_field("color.grade.balance", &mut g.balance, -100.0, 100.0, 0.0, &mut o);
        let d = &mut self.detail;
        clamp_field("detail.clarity", &mut d.clarity, -100.0, 100.0, 0.0, &mut o);
        clamp_field("detail.sharpen.amount", &mut d.sharpen.amount, 0.0, 150.0, 0.0, &mut o);
        clamp_field("detail.sharpen.radius", &mut d.sharpen.radius, 0.5, 3.0, 1.0, &mut o);
        clamp_field("detail.sharpen.masking", &mut d.sharpen.masking, 0.0, 100.0, 0.0, &mut o);
        clamp_field("detail.denoise.luma", &mut d.denoise.luma, 0.0, 100.0, 0.0, &mut o);
        clamp_field("detail.denoise.chroma", &mut d.denoise.chroma, 0.0, 100.0, 0.0, &mut o);
        if let Some(l) = &mut self.lut {
            clamp_field("lut.intensity", &mut l.intensity, 0.0, 100.0, 100.0, &mut o);
        }
        clamp_layers(&mut self.layers, &mut o);
        clamp_effects(&mut self.effects, &mut o);
        clamp_heal(&mut self.heal, &mut o);
        if let Some(g) = &mut self.geometry {
            clamp_geometry(g, &mut o);
        }
        o
    }

    /// Cần mô hình mặt nạ AI: lớp AI đang bật, hoặc hiệu ứng đang hoạt động cần mặt nạ Người/AI (GĐ1d10a mục 4).
    pub fn needs_ai_masks(&self) -> bool {
        crate::layers::needs_ai_masks(&self.layers) || self.effects.iter().any(|e| e.is_active() && e.needs_person())
    }

    /// Có lớp hoặc hiệu ứng để vẽ (GĐ1d10a Task 2, tên theo plan).
    pub fn has_paint(&self) -> bool {
        !self.layers.is_empty() || self.effects.iter().any(|e| e.is_active())
    }

    /// Có thao tác xóa vật thể đang bật và có nét (GĐ1d15).
    pub fn has_heal(&self) -> bool {
        self.heal.iter().any(|h| h.is_active())
    }

    pub fn from_json(s: &str) -> Result<Self, String> {
        let r: Recipe = serde_json::from_str(s).map_err(|e| format!("JSON Recipe sai: {e}"))?;
        r.validate()?;
        Ok(r)
    }

    /// Phần "nền" (spec GĐ1d2 mục 3.1): chỉ `version` và `base` (phơi sáng, cân bằng trắng); mọi trường khác về mặc định.
    pub fn base_only(&self) -> Recipe {
        Recipe { version: self.version, base: self.base.clone(), ..Recipe::default() }
    }

    /// Phần "look" (spec GĐ1d2 mục 3.1): giữ `tone`, `color`, `lut`; `base`, `detail`, `layers` và `theme` về mặc định.
    /// Đây là phần bake được thành LUT 3D (hàm của một điểm ảnh).
    pub fn look_only(&self) -> Recipe {
        Recipe { version: self.version, tone: self.tone.clone(), color: self.color.clone(), lut: self.lut.clone(), ..Recipe::default() }
    }

    /// Kiểm tra khoảng giá trị theo docs/specs/recipe-theme.md mục 3.
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!("version {} không được hỗ trợ (chỉ 1)", self.version));
        }
        if !in_range(self.base.exposure, -5.0, 5.0) {
            return Err(format!("base.exposure {} ngoài [-5, 5]", self.base.exposure));
        }
        if !in_range(self.base.wb.kelvin, 2000.0, 50000.0) {
            return Err(format!("base.wb.kelvin {} ngoài [2000, 50000]", self.base.wb.kelvin));
        }
        if !in_range(self.base.wb.tint, -150.0, 150.0) {
            return Err(format!("base.wb.tint {} ngoài [-150, 150]", self.base.wb.tint));
        }
        for (name, v) in [
            ("tone.contrast", self.tone.contrast),
            ("tone.highlights", self.tone.highlights),
            ("tone.shadows", self.tone.shadows),
            ("tone.whites", self.tone.whites),
            ("tone.blacks", self.tone.blacks),
        ] {
            if !in_range(v, -100.0, 100.0) {
                return Err(format!("{name} {v} ngoài [-100, 100]"));
            }
        }
        for (name, v) in [("color.vibrance", self.color.vibrance), ("color.saturation", self.color.saturation)] {
            if !in_range(v, -100.0, 100.0) {
                return Err(format!("{name} {v} ngoài [-100, 100]"));
            }
        }
        for (band, b) in self.color.hsl.bands() {
            for (field, v) in [("hue", b.hue), ("sat", b.sat), ("lum", b.lum)] {
                if !in_range(v, -100.0, 100.0) {
                    return Err(format!("color.hsl.{band}.{field} {v} ngoài [-100, 100]"));
                }
            }
        }
        if !in_range(self.detail.clarity, -100.0, 100.0) {
            return Err(format!("detail.clarity {} ngoài [-100, 100]", self.detail.clarity));
        }
        let sh = &self.detail.sharpen;
        if !in_range(sh.amount, 0.0, 150.0) {
            return Err(format!("detail.sharpen.amount {} ngoài [0, 150]", sh.amount));
        }
        if !in_range(sh.radius, 0.5, 3.0) {
            return Err(format!("detail.sharpen.radius {} ngoài [0.5, 3]", sh.radius));
        }
        if !in_range(sh.masking, 0.0, 100.0) {
            return Err(format!("detail.sharpen.masking {} ngoài [0, 100]", sh.masking));
        }
        let dn = &self.detail.denoise;
        if !in_range(dn.luma, 0.0, 100.0) {
            return Err(format!("detail.denoise.luma {} ngoài [0, 100]", dn.luma));
        }
        if !in_range(dn.chroma, 0.0, 100.0) {
            return Err(format!("detail.denoise.chroma {} ngoài [0, 100]", dn.chroma));
        }
        let g = &self.color.grade;
        for (zone, w) in [("shadows", g.shadows), ("midtones", g.midtones), ("highlights", g.highlights)] {
            if !in_range(w.hue, 0.0, 360.0) {
                return Err(format!("color.grade.{zone}.hue {} ngoài [0, 360]", w.hue));
            }
            if !in_range(w.sat, 0.0, 100.0) {
                return Err(format!("color.grade.{zone}.sat {} ngoài [0, 100]", w.sat));
            }
            if !in_range(w.lum, -100.0, 100.0) {
                return Err(format!("color.grade.{zone}.lum {} ngoài [-100, 100]", w.lum));
            }
        }
        if !in_range(g.blending, 0.0, 100.0) {
            return Err(format!("color.grade.blending {} ngoài [0, 100]", g.blending));
        }
        if !in_range(g.balance, -100.0, 100.0) {
            return Err(format!("color.grade.balance {} ngoài [-100, 100]", g.balance));
        }
        if let Some(c) = &self.tone.curve {
            let n = c.points.len();
            if !(2..=32).contains(&n) {
                return Err(format!("tone.curve.points có {n} điểm, cần 2 đến 32"));
            }
            for (i, p) in c.points.iter().enumerate() {
                if !(0.0..=1.0).contains(&p[0]) || !(0.0..=1.0).contains(&p[1]) {
                    return Err(format!("điểm {i} {:?} ngoài [0, 1]", p));
                }
                if i > 0 && p[0] <= c.points[i - 1][0] {
                    return Err(format!("x của điểm {i} không tăng ngặt"));
                }
            }
        }
        if let Some(l) = &self.lut {
            if l.id.is_empty() {
                return Err("lut.id rỗng".into());
            }
            if !in_range(l.intensity, 0.0, 100.0) {
                return Err(format!("lut.intensity {} ngoài [0, 100]", l.intensity));
            }
        }
        validate_layers(&self.layers)?;
        validate_effects(&self.effects)?;
        validate_heal(&self.heal)?;
        if let Some(g) = &self.geometry {
            g.validate()?;
        }
        // Giới hạn điểm chung cho cả lớp vùng và xóa vật thể (layers.rs, MAX_POINTS_PER_RECIPE).
        let layer_points: usize = self.layers.iter().flat_map(|l| l.mask.strokes.iter()).map(|s| s.pts.len() / 2).sum();
        let points = layer_points + heal_points(&self.heal);
        if points > MAX_POINTS_PER_RECIPE {
            return Err(format!("các nét cọ có {points} điểm, tối đa {MAX_POINTS_PER_RECIPE} cho cả Recipe"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_object_gives_defaults() {
        let r = Recipe::from_json("{}").unwrap();
        assert_eq!(r.version, 1);
        assert_eq!(r.base.exposure, 0.0);
        assert_eq!(r.base.wb, Wb { mode: WbMode::AsShot, kelvin: 6500.0, tint: 0.0 });
        assert_eq!((r.tone.contrast, r.tone.highlights, r.tone.shadows, r.tone.whites, r.tone.blacks), (0.0, 0.0, 0.0, 0.0, 0.0));
        assert!(r.tone.curve.is_none());
        assert!(r.lut.is_none());
        assert_eq!(r.color, Color::default());
        assert_eq!(r.detail, Detail::default());
        assert_eq!((r.detail.clarity, r.detail.sharpen.amount, r.detail.sharpen.radius, r.detail.sharpen.masking), (0.0, 0.0, 1.0, 0.0));
        assert_eq!(r.color.grade.blending, 50.0);
        assert_eq!((r.color.vibrance, r.color.saturation), (0.0, 0.0));
    }

    #[test]
    fn parses_subset_and_ignores_other_fields() {
        let j = r#"{"version":1,"base":{"exposure":1.5,"wb":{"mode":"manual","kelvin":4500,"tint":-20}},
                    "tone":{"contrast":10,"highlights":-30,"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}},
                    "color":{"vibrance":20},
                    "lut":{"id":"warm_33.cube","intensity":50}}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!(r.base.exposure, 1.5);
        assert_eq!(r.base.wb, Wb { mode: WbMode::Manual, kelvin: 4500.0, tint: -20.0 });
        assert_eq!((r.tone.contrast, r.tone.highlights), (10.0, -30.0));
        assert_eq!(r.tone.curve.as_ref().unwrap().points.len(), 3);
        assert_eq!(r.lut.as_ref().unwrap().intensity, 50.0);
    }

    #[test]
    fn json_roundtrip_keeps_everything() {
        let j = r#"{"base":{"exposure":-1,"wb":{"mode":"manual","kelvin":9000,"tint":50}},
                    "tone":{"contrast":-40,"shadows":25,"whites":-10,"blacks":100,"curve":{"points":[[0,0],[1,1]]}},
                    "lut":{"id":"x.cube","intensity":10}}"#;
        let r = Recipe::from_json(j).unwrap();
        let back = Recipe::from_json(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(r, back);
    }

    #[test]
    fn clamp_reports_changed_fields_and_result_validates() {
        let mut r = Recipe::from_json("{}").unwrap();
        r.tone.contrast = 150.0;
        r.color.hsl.orange.sat = -130.0;
        r.detail.sharpen.radius = 5.0;
        r.base.exposure = 6.0;
        r.color.grade.highlights.hue = 400.0;
        r.lut = Some(Lut { id: "x.cube".into(), intensity: 120.0 });
        let c = r.clamp_to_ranges();
        let paths: Vec<&str> = c.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["base.exposure", "tone.contrast", "color.hsl.orange.sat", "color.grade.highlights.hue", "detail.sharpen.radius", "lut.intensity"]);
        assert_eq!((c[0].before, c[0].after), (6.0, 5.0));
        assert_eq!((c[2].before, c[2].after), (-130.0, -100.0));
        assert!(r.validate().is_ok());
        assert!(r.clamp_to_ranges().is_empty(), "kẹp lần hai không đổi gì");
    }

    #[test]
    fn clamp_replaces_nan_with_field_default_and_keeps_in_range_untouched() {
        let mut r = Recipe::from_json("{}").unwrap();
        r.base.wb.kelvin = f64::NAN;
        r.color.grade.blending = f64::NAN;
        r.detail.sharpen.radius = f64::NAN;
        let c = r.clamp_to_ranges();
        assert_eq!(c.len(), 3);
        assert_eq!((r.base.wb.kelvin, r.color.grade.blending, r.detail.sharpen.radius), (6500.0, 50.0, 1.0));
        assert!(r.validate().is_ok());
        let mut ok = Recipe::from_json(r#"{"tone":{"contrast":22,"curve":{"points":[[0,0],[0.5,0.55],[1,1]]}},"color":{"vibrance":5}}"#).unwrap();
        let before = ok.clone();
        assert!(ok.clamp_to_ranges().is_empty());
        assert_eq!(ok, before);
    }

    #[test]
    fn theme_ref_roundtrips_and_absent_theme_keeps_json_unchanged() {
        let mut r = Recipe::from_json("{}").unwrap();
        let plain = serde_json::to_string(&r).unwrap();
        assert!(!plain.contains("theme"), "không theme thì JSON không có khóa theme: {plain}");
        r.theme = Some(ThemeRef { id: "studio-pro".into(), version: 2 });
        let j = serde_json::to_string(&r).unwrap();
        assert!(j.contains(r#""theme":{"id":"studio-pro","version":2}"#), "{j}");
        let back = Recipe::from_json(&j).unwrap();
        assert_eq!(back.theme, Some(ThemeRef { id: "studio-pro".into(), version: 2 }));
        assert_eq!(back, r);
    }

    #[test]
    fn absent_lut_and_curve_are_not_serialized_as_null() {
        let j = serde_json::to_string(&Recipe::from_json("{}").unwrap()).unwrap();
        assert!(!j.contains("null") && !j.contains("lut") && !j.contains("curve"), "{j}");
        let with = Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}},"lut":{"id":"a.cube"}}"#).unwrap();
        let k = serde_json::to_string(&with).unwrap();
        assert!(k.contains("curve") && k.contains("lut"), "{k}");
        assert_eq!(Recipe::from_json(&k).unwrap(), with);
    }

    #[test]
    fn lut_intensity_defaults_to_100() {
        let r = Recipe::from_json(r#"{"lut":{"id":"x.cube"}}"#).unwrap();
        assert_eq!(r.lut.unwrap().intensity, 100.0);
    }

    #[test]
    fn rejects_out_of_range_and_bad_curves() {
        assert!(Recipe::from_json(r#"{"base":{"exposure":5.01}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"exposure":-5.01}}"#).is_err());
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0]]}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[0,1]]}}}"#).is_err()); // x không tăng ngặt
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[1,1.2]]}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"lut":{"id":"a.cube","intensity":101}}"#).is_err());
        assert!(Recipe::from_json(r#"{"lut":{"id":""}}"#).is_err());
        assert!(Recipe::from_json(r#"{"version":2}"#).is_err());
    }

    #[test]
    fn rejects_out_of_range_wb_and_tone_sliders() {
        assert!(Recipe::from_json(r#"{"base":{"wb":{"kelvin":1999.9}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"kelvin":50000.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"tint":150.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"tint":-150.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"mode":"sunny"}}}"#).is_err());
        for f in ["contrast", "highlights", "shadows", "whites", "blacks"] {
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":100.1}}}}"#)).is_err(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":-100.1}}}}"#)).is_err(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":100}}}}"#)).is_ok(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":-100}}}}"#)).is_ok(), "{f}");
        }
    }

    #[test]
    fn rejects_more_than_32_points() {
        let pts: Vec<String> = (0..33).map(|i| format!("[{},{}]", i as f64 / 32.0, i as f64 / 32.0)).collect();
        let j = format!(r#"{{"tone":{{"curve":{{"points":[{}]}}}}}}"#, pts.join(","));
        assert!(Recipe::from_json(&j).is_err());
    }

    #[test]
    fn parses_detail_with_denoise_and_roundtrips() {
        let j = r#"{"detail":{"clarity":-30,"sharpen":{"amount":80,"radius":1.5,"masking":40},"denoise":{"luma":10,"chroma":20}}}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!(r.detail.clarity, -30.0);
        assert_eq!(r.detail.sharpen, Sharpen { amount: 80.0, radius: 1.5, masking: 40.0 });
        assert_eq!(r.detail.denoise, Denoise { luma: 10.0, chroma: 20.0 });
        assert_eq!(Recipe::from_json(r#"{"detail":{"denoise":{"luma":30}}}"#).unwrap().detail.denoise, Denoise { luma: 30.0, chroma: 0.0 });
        let only = Recipe::from_json(r#"{"detail":{"sharpen":{"amount":50}}}"#).unwrap();
        assert_eq!((only.detail.sharpen.radius, only.detail.sharpen.masking, only.detail.clarity), (1.0, 0.0, 0.0));
        let back = Recipe::from_json(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(r, back);
    }

    #[test]
    fn rejects_out_of_range_detail_values_and_accepts_boundaries() {
        assert!(Recipe::from_json(r#"{"detail":{"clarity":100.1}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"clarity":-100.1}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"clarity":-100}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"amount":150.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"amount":-0.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"amount":150,"radius":3,"masking":100}}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"radius":0.49}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"radius":3.01}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"radius":0.5}}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"masking":100.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"masking":-0.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"denoise":{"luma":100.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"denoise":{"luma":-0.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"denoise":{"chroma":100.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"denoise":{"chroma":-0.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"denoise":{"luma":100,"chroma":100}}}"#).is_ok());
    }

    #[test]
    fn parses_color_and_roundtrips() {
        let j = r#"{"color":{"vibrance":20,"saturation":-10,
                    "hsl":{"orange":{"sat":-8,"lum":8},"green":{"hue":10}},
                    "grade":{"shadows":{"hue":340,"sat":8},"highlights":{"lum":-5},"blending":70,"balance":-20}}}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!((r.color.vibrance, r.color.saturation), (20.0, -10.0));
        assert_eq!(r.color.hsl.orange, HslBand { hue: 0.0, sat: -8.0, lum: 8.0 });
        assert_eq!(r.color.hsl.green.hue, 10.0);
        assert_eq!(r.color.hsl.red, HslBand::default());
        assert_eq!(r.color.grade.shadows, GradeWheel { hue: 340.0, sat: 8.0, lum: 0.0 });
        assert_eq!((r.color.grade.blending, r.color.grade.balance), (70.0, -20.0));
        let back = Recipe::from_json(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(r, back);
        assert_eq!(r.color.hsl.bands()[1].0, "orange");
    }

    #[test]
    fn rejects_out_of_range_color_values_and_accepts_boundaries() {
        for f in ["vibrance", "saturation"] {
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"{f}":100.1}}}}"#)).is_err(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"{f}":-100.1}}}}"#)).is_err(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"{f}":100}}}}"#)).is_ok(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"{f}":-100}}}}"#)).is_ok(), "{f}");
        }
        for band in ["red", "orange", "yellow", "green", "aqua", "blue", "purple", "magenta"] {
            for field in ["hue", "sat", "lum"] {
                assert!(Recipe::from_json(&format!(r#"{{"color":{{"hsl":{{"{band}":{{"{field}":100.1}}}}}}}}"#)).is_err(), "{band}.{field}");
                assert!(Recipe::from_json(&format!(r#"{{"color":{{"hsl":{{"{band}":{{"{field}":-100.1}}}}}}}}"#)).is_err(), "{band}.{field}");
                assert!(Recipe::from_json(&format!(r#"{{"color":{{"hsl":{{"{band}":{{"{field}":-100}}}}}}}}"#)).is_ok(), "{band}.{field}");
            }
        }
        for zone in ["shadows", "midtones", "highlights"] {
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"hue":360.1}}}}}}}}"#)).is_err());
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"hue":-0.1}}}}}}}}"#)).is_err());
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"hue":360,"sat":100,"lum":-100}}}}}}}}"#)).is_ok());
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"sat":100.1}}}}}}}}"#)).is_err());
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"sat":-0.1}}}}}}}}"#)).is_err());
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"lum":100.1}}}}}}}}"#)).is_err());
        }
        assert!(Recipe::from_json(r#"{"color":{"grade":{"blending":100.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"color":{"grade":{"blending":-0.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"color":{"grade":{"balance":100.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"color":{"grade":{"blending":0,"balance":-100}}}"#).is_ok());
    }

    #[test]
    fn accepts_boundary_values() {
        assert!(Recipe::from_json(r#"{"base":{"exposure":5},"lut":{"id":"a.cube","intensity":0}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"base":{"exposure":-5,"wb":{"mode":"manual","kelvin":2000,"tint":-150}}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"mode":"manual","kelvin":50000,"tint":150}}}"#).is_ok());
    }

    #[test]
    fn layers_are_absent_by_default_and_roundtrip_when_present() {
        let r = Recipe::from_json("{}").unwrap();
        assert!(r.layers.is_empty());
        assert!(!serde_json::to_string(&r).unwrap().contains("layers"), "Recipe không lớp giữ nguyên JSON");
        let j = r#"{"layers":[{"id":"auto-skin","mask":{"type":"skin"},"adjust":{"exposure":0.4}},{"id":"auto-background","opacity":60,"mask":{"type":"background"},"adjust":{"exposure":-0.3}}]}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!(r.layers.len(), 2);
        assert_eq!(r.layers[1].opacity, 60.0);
        let back = Recipe::from_json(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(back, r);
    }

    #[test]
    fn layers_are_validated_and_clamped_with_the_recipe() {
        let bad = r#"{"layers":[{"id":"a","opacity":150,"mask":{"type":"skin"},"adjust":{}}]}"#;
        assert!(Recipe::from_json(bad).unwrap_err().contains("layers[0].opacity"));
        let mut r: Recipe = serde_json::from_str(bad).unwrap();
        let c = r.clamp_to_ranges();
        assert_eq!(c.len(), 1);
        assert_eq!((c[0].path.as_str(), c[0].before, c[0].after), ("layers[0].opacity", 150.0, 100.0));
        assert!(r.validate().is_ok());
    }

    const FULL: &str = r#"{"version":1,"base":{"exposure":1.2,"wb":{"mode":"manual","kelvin":5200,"tint":8}},
        "tone":{"contrast":10,"highlights":-30,"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}},
        "color":{"vibrance":20,"hsl":{"orange":{"sat":-8}}},
        "detail":{"clarity":30,"sharpen":{"amount":50,"radius":1.2,"masking":10},"denoise":{"luma":20,"chroma":30}},
        "lut":{"id":"warm_33.cube","intensity":70},
        "theme":{"id":"neutral-muse","version":3},
        "layers":[{"id":"a","mask":{"type":"skin"},"adjust":{"exposure":0.7}}]}"#;

    #[test]
    fn base_only_keeps_exactly_base() {
        let full = Recipe::from_json(FULL).unwrap();
        let b = full.base_only();
        assert_eq!(b.base, full.base);
        assert_eq!(b.version, full.version);
        assert_eq!((b.tone.clone(), b.color.clone(), b.detail.clone()), (Tone::default(), Color::default(), Detail::default()));
        assert!(b.lut.is_none() && b.theme.is_none() && b.layers.is_empty());
        assert!(b.validate().is_ok());
    }

    #[test]
    fn look_only_keeps_tone_color_lut_and_drops_the_rest() {
        let full = Recipe::from_json(FULL).unwrap();
        let l = full.look_only();
        assert_eq!((l.tone.clone(), l.color.clone(), l.lut.clone()), (full.tone.clone(), full.color.clone(), full.lut.clone()));
        assert_eq!(l.base, Base::default());
        assert_eq!(l.detail, Detail::default());
        assert!(l.theme.is_none() && l.layers.is_empty());
        assert!(l.validate().is_ok());
    }

    #[test]
    fn geometry_absent_keeps_json_unchanged_and_present_roundtrips() {
        let r = Recipe::from_json(FULL).unwrap();
        let json = serde_json::to_string(&r).unwrap();
        assert!(!json.contains("geometry"));
        let g = Recipe::from_json(r#"{"geometry":{"rotate90":1,"angle":3,"crop":{"cx":0.5,"cy":0.5,"w":0.8,"h":0.8}}}"#).unwrap();
        assert_eq!(g.geometry.as_ref().unwrap().rotate90, 1);
        let back = Recipe::from_json(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(g, back);
        // Khóa lạ trong geometry bị từ chối (deny_unknown_fields).
        assert!(Recipe::from_json(r#"{"geometry":{"flip":true}}"#).is_err());
    }

    #[test]
    fn geometry_is_clamped_and_validated() {
        let mut r = Recipe::from_json("{}").unwrap();
        r.geometry = Some(Geometry { rotate90: 0, angle: 60.0, crop: Some(crate::geometry::Crop { cx: 0.5, cy: 0.5, w: 2.0, h: 0.5 }) });
        let changed = r.clamp_to_ranges();
        let paths: Vec<&str> = changed.iter().map(|c| c.path.as_str()).collect();
        assert_eq!(paths, vec!["geometry.angle", "geometry.crop.w"]);
        assert!(r.validate().is_ok());
        r.geometry.as_mut().unwrap().rotate90 = 4;
        assert!(r.validate().is_err());
    }
}
