//! Capability registry cho prompt AI (CR-012).
//!
//! Prompt chỉ chọn capability đã đăng ký; implementation cụ thể nằm sau
//! adapter. Thêm công cụ mới cần thêm một entry và adapter contract, không
//! nhân bản toàn bộ parser prompt.

use crate::intent;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapabilityKind {
    WholeEdit,
    RegionMask,
    ObjectMask,
    Inpaint,
    CropRotate,
    Effect,
    Theme,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capability {
    pub id: &'static str,
    pub kind: CapabilityKind,
    pub aliases: &'static [&'static str],
    pub available: bool,
}

/// Danh mục capability nền tảng. `available` chỉ mô tả adapter đã sẵn sàng;
/// không được coi capability chưa sẵn sàng là đã áp dụng.
pub const BUILTIN: &[Capability] = &[
    Capability { id: "edit.whole", kind: CapabilityKind::WholeEdit, aliases: &["anh", "toan", "overall", "whole", "photo", "picture"], available: true },
    Capability { id: "mask.region", kind: CapabilityKind::RegionMask, aliases: &["da", "skin", "mat", "face", "nguoi", "subject", "nen", "background", "toc", "hair", "ao", "quan", "clothes"], available: true },
    Capability { id: "mask.object", kind: CapabilityKind::ObjectMask, aliases: &["mask", "layer", "lop", "vat", "object"], available: false },
    Capability { id: "object.inpaint", kind: CapabilityKind::Inpaint, aliases: &["xoa", "remove", "erase", "inpaint"], available: true },
    Capability { id: "geometry.crop-rotate", kind: CapabilityKind::CropRotate, aliases: &["crop", "cat", "xoay", "rotate", "resize", "lat"], available: true },
    Capability { id: "effect.light-look", kind: CapabilityKind::Effect, aliases: &["look", "style", "mood", "vignette", "glow", "goldenhour", "sunlight"], available: true },
    Capability { id: "theme.apply", kind: CapabilityKind::Theme, aliases: &["theme", "chu de", "preset"], available: true },
];

fn words(command: &str) -> Vec<String> {
    command
        .to_lowercase()
        .split(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
        .filter(|w| !w.is_empty())
        .map(intent::fold)
        .collect()
}

fn has_create_mask(words: &[String]) -> bool {
    let create = ["them", "tao", "add", "create", "new", "moi", "sinh"];
    let mask = ["mask", "layer", "lop", "mat", "na"];
    words.iter().any(|w| create.contains(&w.as_str())) && words.iter().any(|w| mask.contains(&w.as_str()))
}

/// Chọn các capability có liên quan tối thiểu đến prompt. Đây là lớp định
/// tuyến tất định trước khi gọi LLM; LLM vẫn lập kế hoạch chi tiết bên trong
/// capability đã chọn.
pub fn resolve(command: &str) -> Vec<&'static Capability> {
    let w = words(command);
    if has_create_mask(&w) {
        return BUILTIN.iter().filter(|c| c.kind == CapabilityKind::ObjectMask).collect();
    }
    let mut out = Vec::new();
    for cap in BUILTIN {
        if cap.kind == CapabilityKind::WholeEdit || cap.aliases.iter().any(|a| w.iter().any(|x| x == a)) {
            out.push(cap);
        }
    }
    out
}

pub fn object_mask_requested(command: &str) -> bool {
    resolve(command).iter().any(|c| c.kind == CapabilityKind::ObjectMask)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_mask_prompt_routes_only_to_object_mask() {
        let ids: Vec<_> = resolve("thêm một lớp mask bằng tốt nghiệp celebratory").iter().map(|c| c.id).collect();
        assert_eq!(ids, vec!["mask.object"]);
        assert!(!BUILTIN.iter().find(|c| c.id == "mask.object").unwrap().available);
    }

    #[test]
    fn future_capability_is_added_to_registry_not_parser_branches() {
        let ids: Vec<_> = resolve("make the photo warmer").iter().map(|c| c.id).collect();
        assert!(ids.contains(&"edit.whole"));
    }
}
