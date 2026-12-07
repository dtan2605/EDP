//! Lõi xem trước phía máy chủ (spec GĐ1d6b mục 4.2): đọc `proxy.f16`, thu nhỏ, render Recipe bằng engine CPU tham chiếu, mã hóa JPEG.
//! CPU thuần, đồng bộ (gọi trong `spawn_blocking`), không GPU, không ghi cơ sở dữ liệu. Không để đường dẫn tệp lọt vào thông điệp lỗi.
use crate::ingest::shrink;
use crate::proxy;
use edp_core::mask_resolve::resolve_layer_masks;
use edp_core::{ImageBuf, LayerMasks, OutputSpace, Recipe, SubjectMasks};
use edp_engine::reference::{render_for_measure, render_with_masks, shrink_for_measure, RenderOpts, MEASURE_LONG_EDGE};
use edp_export::{export, Chroma, ColorSpace, ExportMeta, ExportOptions, Format};
use edp_mask::SkinModel;
use edp_theme::{auto_edit_adaptive, Theme, ThemeResult};
use std::path::Path;

/// Định dạng mặt nạ cho Editor (spec GĐ1d6c1 mục 4.3, version 2 từ GĐ1d9a): tiêu đề 32 byte little-endian (magic `EDPMASKS`, version u32 = 2, width u32, height u32,
/// số mặt nạ u32 = 3, dtype u32 = 1 (f16), dành sẵn u32 = 0), rồi `skin`, `person`, `clothes` (f16, hàng trước, mỗi mặt nạ `width × height` giá trị).
pub const MASKS_MAGIC: &[u8; 8] = b"EDPMASKS";
pub const MASKS_HEADER_BYTES: usize = 32;
pub const OBJECT_MASK_MAGIC: &[u8; 8] = b"EDPOBJMS";

/// Mặt nạ mềm đã giải mã: (width, height, skin, person, clothes).
pub type DecodedMasks = (u32, u32, Vec<f32>, Vec<f32>, Vec<f32>);

/// Mã hóa ba mặt nạ mềm (cùng kích thước) của mô hình thành nhị phân f16; giá trị ngoài [0, 1] bị kẹp.
pub fn encode_masks(m: &SubjectMasks) -> Result<Vec<u8>, String> {
    let dims = (m.skin.width, m.skin.height);
    if dims != (m.person.width, m.person.height) || dims != (m.clothes.width, m.clothes.height) {
        return Err("các mặt nạ khác kích thước".into());
    }
    let mut out = Vec::with_capacity(MASKS_HEADER_BYTES + 3 * m.skin.data.len() * 2);
    out.extend_from_slice(MASKS_MAGIC);
    for v in [2u32, m.skin.width, m.skin.height, 3, 1, 0] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for plane in [&m.skin.data, &m.person.data, &m.clothes.data] {
        for &v in plane.iter() {
            out.extend_from_slice(&half::f16::from_f32(v.clamp(0.0, 1.0)).to_le_bytes());
        }
    }
    Ok(out)
}

/// Đọc lại nhị phân của `encode_masks` (version 2 duy nhất) thành (width, height, skin, person, clothes) f32 (cho test và công cụ kiểm tra).
pub fn decode_masks(bytes: &[u8]) -> Option<DecodedMasks> {
    if bytes.len() < MASKS_HEADER_BYTES || &bytes[..8] != MASKS_MAGIC {
        return None;
    }
    let u = |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    let (version, w, h, count, dtype) = (u(8), u(12), u(16), u(20), u(24));
    let n = w as usize * h as usize;
    if version != 2 || count != 3 || dtype != 1 || bytes.len() != MASKS_HEADER_BYTES + 3 * n * 2 {
        return None;
    }
    let plane = |start: usize| -> Vec<f32> { bytes[start..start + n * 2].chunks_exact(2).map(|c| half::f16::from_le_bytes([c[0], c[1]]).to_f32()).collect() };
    let base = MASKS_HEADER_BYTES;
    Some((w, h, plane(base), plane(base + n * 2), plane(base + 2 * n * 2)))
}

/// Mã hóa một object mask đã sinh theo semantic. Semantic truyền qua query nên
/// không cần lặp lại trong payload; payload chỉ chứa một mặt phẳng f16.
pub fn encode_object_mask(mask: &edp_core::Mask) -> Result<Vec<u8>, String> {
    let n = mask.width as usize * mask.height as usize;
    if mask.data.len() != n { return Err("object mask có kích thước không khớp".into()); }
    let mut out = Vec::with_capacity(MASKS_HEADER_BYTES + n * 2);
    out.extend_from_slice(OBJECT_MASK_MAGIC);
    for v in [1u32, mask.width, mask.height, 1, 1, 0] { out.extend_from_slice(&v.to_le_bytes()); }
    for &v in &mask.data { out.extend_from_slice(&half::f16::from_f32(v.clamp(0.0, 1.0)).to_le_bytes()); }
    Ok(out)
}

/// Chất lượng JPEG của ảnh xem trước (spec: JPEG 85, sRGB).
pub const JPEG_QUALITY: u8 = 85;
/// Giới hạn `size` (cạnh dài) của ảnh xem trước: [MIN_SIZE, proxy].
pub const MIN_SIZE: u32 = 64;

/// Đọc `proxy.f16` thành ảnh linear Rec.2020 f32.
pub fn load_proxy(path: &Path) -> Result<ImageBuf, String> {
    let bytes = std::fs::read(path).map_err(|_| "không đọc được proxy".to_string())?;
    let (h, px) = proxy::decode_pixels(&bytes).ok_or_else(|| "proxy không hợp lệ".to_string())?;
    ImageBuf::new(h.width, h.height, px).map_err(|_| "proxy có kích thước không khớp".to_string())
}

/// Mặt nạ `skin`, `background`, `person`, `clothes` từ mặt nạ mềm của mô hình (cùng phép ánh xạ với `edp-auto render` và `edp-theme`).
pub fn layer_masks(m: SubjectMasks) -> LayerMasks {
    let mut v = LayerMasks::new();
    v.insert("background".to_string(), m.person.inverted());
    v.insert("skin".to_string(), m.skin);
    v.insert("person".to_string(), m.person);
    v.insert("clothes".to_string(), m.clothes);
    v
}

/// Mặt nạ cho Recipe đã lưu (GĐ1d6c3b): rỗng khi Recipe không có lớp; mặt nạ AI chỉ khi có lớp **bật** cần AI (chạy mô hình trên proxy với EV `mask_ev`; `skin` phải có),
/// rồi mặt nạ cuối của các lớp có chỉnh sửa (nét cọ, Expand, Feather, vùng tự vẽ) do `resolve_layer_masks` dựng trên lưới theo kích thước ảnh gốc `full_w × full_h`.
pub fn masks_for(skin: Option<&SkinModel>, proxy: &ImageBuf, recipe: &Recipe, mask_ev: f64, full_w: u32, full_h: u32) -> Result<LayerMasks, String> {
    if !recipe.has_paint() {
        return Ok(LayerMasks::new());
    }
    let needs_builtin = recipe.layers.iter().any(|l| l.enabled && matches!(l.mask.kind, edp_core::MaskType::Skin | edp_core::MaskType::Background | edp_core::MaskType::Subject | edp_core::MaskType::Clothes));
    let base = match skin {
        Some(m) if needs_builtin => {
            let (_, sm) = m.estimate_masks(proxy, mask_ev).map_err(|e| e.to_string())?;
            layer_masks(sm)
        }
        _ => LayerMasks::new(),
    };
    resolve_masks(recipe, &base, proxy, full_w, full_h)
}

/// Mặt nạ cuối của Recipe từ mặt nạ nền `base` (cọ, Expand, Feather, cọ thông minh). Tách khỏi `masks_for` để dùng lại khi đã có mặt nạ (GĐ1d18 Task 5).
/// Cọ thông minh: ảnh dẫn đường dựng từ proxy trên lưới theo kích thước ảnh gốc (chỉ khi có nét `snap > 0` ở lớp bật).
pub fn resolve_masks(recipe: &Recipe, base: &LayerMasks, proxy: &ImageBuf, full_w: u32, full_h: u32) -> Result<LayerMasks, String> {
    let guide = if edp_core::needs_guide(&recipe.layers) {
        let (gw, gh) = edp_core::mask_resolve::grid_size(full_w, full_h);
        Some(edp_core::Guide::from_image(proxy, gw, gh))
    } else {
        None
    };
    resolve_layer_masks(recipe, base, guide.as_ref(), full_w, full_h)
}

/// Thêm object masks đã sinh bởi SAM3 vào base của preview server. Các lớp hiện có
/// và đường built-in không đổi; thiếu cache trả lỗi để không render nhầm vùng.
pub fn add_cached_object_masks(config: &crate::config::Config, user_id: &str, image_id: &str, recipe: &Recipe, masks: &mut LayerMasks) -> Result<(), String> {
    for layer in recipe.layers.iter().filter(|l| l.enabled && l.mask.kind == edp_core::MaskType::Object) {
        let semantic = layer.mask.semantic.as_deref().ok_or_else(|| format!("OBJECT_MASK_SEMANTIC_MISSING: {}", layer.id))?;
        let mask = crate::sam3::cached_mask(config, user_id, image_id, semantic)?.ok_or_else(|| format!("OBJECT_MASK_CACHE_MISSING: {}", layer.id))?;
        masks.insert(layer.mask_key(), mask);
    }
    Ok(())
}

/// Render `recipe` trên bản thu nhỏ của `proxy` (cạnh dài `size`, không phóng to). `full_long_edge` là cạnh dài của ảnh gốc: `RenderOpts.scale`
/// là tỷ lệ so với ảnh gốc (chỉ sharpen co theo `scale`, như thumbnail ở `autoedit.rs`).
pub fn render(recipe: &Recipe, masks: &LayerMasks, proxy: &ImageBuf, full_long_edge: u32, size: u32) -> Result<ImageBuf, String> {
    let src = shrink(proxy, size).map_err(|_| "không thu nhỏ được ảnh".to_string())?;
    let scale = src.width.max(src.height) as f64 / full_long_edge.max(1) as f64;
    let img = render_with_masks(recipe, None, &src, RenderOpts { scale, output: OutputSpace::Srgb }, masks)?;
    // cắt và xoay (GĐ1d22) sau render, như xuất file
    Ok(edp_core::geometry::apply_recipe_geometry(img, recipe.geometry.as_ref()))
}

/// JPEG 85, 4:4:4, sRGB, không tiến trình.
pub fn jpeg(img: &ImageBuf) -> Result<Vec<u8>, String> {
    let fmt = Format::Jpeg { quality: JPEG_QUALITY, chroma: Chroma::C444, progressive: false };
    export(img, &ExportMeta::default(), &ExportOptions { format: fmt, color_space: ColorSpace::Srgb }).map_err(|e| format!("không mã hóa được JPEG: {e:?}"))
}

/// Recipe "Trước": Recipe rỗng với phơi sáng chuẩn hóa tự động, giống thumbnail lúc nhập ảnh (`ingest.rs`).
pub fn base_recipe(proxy: &ImageBuf) -> Result<Recipe, String> {
    let ev = edp_analyze::analyze(proxy, &edp_analyze::NormalizeParams::default()).map_err(|e| format!("{e:?}"))?.exposure_ev;
    let mut r = Recipe::from_json("{}").map_err(|e| e.to_string())?;
    r.base.exposure = ev;
    Ok(r)
}

/// Auto-edit của một chủ đề trên **proxy** (không lưu): phân tích, luật, mặt nạ da và nền, như `autoedit.rs` nhưng không giải mã lại RAW.
pub fn theme_result(proxy: &ImageBuf, theme: &Theme, skin: &SkinModel) -> Result<ThemeResult, String> {
    // chỉnh thích ứng (GĐ1d17) đo trên bản thu nhỏ của proxy; chủ đề không có `target` cho Recipe như trước
    let small = shrink_for_measure(proxy, MEASURE_LONG_EDGE);
    let long = proxy.width.max(proxy.height);
    let mut measure = |r: &Recipe, m: &LayerMasks| render_for_measure(r, &small, long, m);
    auto_edit_adaptive(proxy, theme, |img, ev| skin.estimate_masks(img, ev).map(|(e, masks)| (e.skin_fraction, masks)).map_err(|e| e.to_string()), &mut measure)
        .map(|(tr, _)| tr)
        .map_err(|e| e.to_string())
}
