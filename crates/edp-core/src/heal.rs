//! Xóa vật thể (GĐ1d15, FR-040, spec mục 2): `HealOp` trong `Recipe.heal`. Chỉ là dữ liệu; phép vá nằm ở `edp-inpaint` (native).
//! Nét dùng lại `Stroke` của lớp vùng (chỉ `mode: add`, `snap` bỏ qua).
use crate::layers::{clamp_stroke, validate_stroke, Stroke, StrokeMode};
use crate::recipe::ClampedField;
use serde::{Deserialize, Serialize};

/// Tối đa 50 thao tác xóa mỗi Recipe (spec mục 2).
pub const MAX_HEAL_OPS: usize = 50;
/// Tối đa 50 nét mỗi thao tác (spec mục 2).
pub const MAX_HEAL_STROKES: usize = 50;

/// `lama`: mô hình LaMa (vùng có cấu trúc); `smooth`: nội suy điều hòa (vùng phẳng).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealMethod {
    Lama,
    Smooth,
}

fn default_enabled() -> bool {
    true
}

/// Một thao tác xóa vật thể: `id` duy nhất trong Recipe, bật/tắt, phương pháp và các nét tô vùng cần xóa.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HealOp {
    pub id: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    pub method: HealMethod,
    pub strokes: Vec<Stroke>,
}

impl HealOp {
    /// Có tác dụng: bật và có nét.
    pub fn is_active(&self) -> bool {
        self.enabled && !self.strokes.is_empty()
    }
}

/// Tổng số điểm của các nét xóa vật thể (cộng vào giới hạn chung của Recipe, `layers.rs`).
pub fn heal_points(ops: &[HealOp]) -> usize {
    ops.iter().flat_map(|o| o.strokes.iter()).map(|s| s.pts.len() / 2).sum()
}

/// Kiểm danh sách: tối đa 50 thao tác; `id` 1…32 ký tự `[A-Za-z0-9_-]`, duy nhất; 1…50 nét; chỉ `mode: add`; nét theo `validate_stroke`.
pub fn validate_heal(ops: &[HealOp]) -> Result<(), String> {
    if ops.len() > MAX_HEAL_OPS {
        return Err(format!("heal có {} thao tác, tối đa {MAX_HEAL_OPS}", ops.len()));
    }
    for (i, op) in ops.iter().enumerate() {
        let p = format!("heal[{i}]");
        let id_ok = (1..=32).contains(&op.id.chars().count()) && op.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !id_ok {
            return Err(format!("{p}.id {:?} không hợp lệ (1 đến 32 ký tự: chữ, số, - hoặc _)", op.id));
        }
        if ops[..i].iter().any(|o| o.id == op.id) {
            return Err(format!("{p}.id {:?} trùng", op.id));
        }
        if op.strokes.is_empty() || op.strokes.len() > MAX_HEAL_STROKES {
            return Err(format!("{p}.strokes có {} nét, cần từ 1 đến {MAX_HEAL_STROKES}", op.strokes.len()));
        }
        for (k, st) in op.strokes.iter().enumerate() {
            if st.mode != StrokeMode::Add {
                return Err(format!("{p}.strokes[{k}].mode chỉ nhận add"));
            }
            validate_stroke(&format!("{p}.strokes[{k}]"), st)?;
        }
    }
    Ok(())
}

/// Kẹp các trường số của nét về khoảng của `validate_heal` (mode không kẹp được; `validate_heal` vẫn từ chối `erase`).
pub fn clamp_heal(ops: &mut [HealOp], out: &mut Vec<ClampedField>) {
    for (i, op) in ops.iter_mut().enumerate() {
        for (k, st) in op.strokes.iter_mut().enumerate() {
            clamp_stroke(&format!("heal[{i}].strokes[{k}]"), st, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::Recipe;

    const OP: &str = r#"{"id":"h1","method":"smooth","strokes":[{"mode":"add","radius":40,"pts":[7650,9130,7660,9140]}]}"#;

    #[test]
    fn op_roundtrip_and_defaults() {
        let op: HealOp = serde_json::from_str(OP).unwrap();
        assert!(op.enabled, "enabled mặc định là true");
        assert_eq!(op.method, HealMethod::Smooth);
        let back: HealOp = serde_json::from_str(&serde_json::to_string(&op).unwrap()).unwrap();
        assert_eq!(op, back);
    }

    #[test]
    fn recipe_without_heal_serializes_without_key() {
        let r = Recipe::from_json("{}").unwrap();
        assert!(!serde_json::to_string(&r).unwrap().contains("heal"));
        let with = Recipe::from_json(&format!(r#"{{"heal":[{OP}]}}"#)).unwrap();
        assert!(with.has_heal());
        assert!(serde_json::to_string(&with).unwrap().contains("\"heal\""));
    }

    #[test]
    fn validate_rejects_bad_lists() {
        let op: HealOp = serde_json::from_str(OP).unwrap();
        assert!(validate_heal(&[op.clone(), op.clone()]).is_err(), "id trùng");
        let mut erase = op.clone();
        erase.strokes[0].mode = StrokeMode::Erase;
        assert!(validate_heal(&[erase]).unwrap_err().contains("chỉ nhận add"));
        let many: Vec<HealOp> = (0..51).map(|i| HealOp { id: format!("h{i}"), ..op.clone() }).collect();
        assert!(validate_heal(&many).unwrap_err().contains("tối đa 50"));
        let mut empty = op.clone();
        empty.strokes.clear();
        assert!(validate_heal(&[empty]).is_err());
        let bad_id = HealOp { id: "a b".into(), ..op.clone() };
        assert!(validate_heal(&[bad_id]).is_err());
        assert!(validate_heal(&[op]).is_ok());
    }

    #[test]
    fn disabled_op_is_not_active() {
        let op = HealOp { enabled: false, ..serde_json::from_str::<HealOp>(OP).unwrap() };
        assert!(!op.is_active());
        let r = Recipe { heal: vec![op], ..Recipe::default() };
        assert!(!r.has_heal());
    }
}
