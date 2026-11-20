//! Lõi xem trước phía máy chủ (spec GĐ1d6b mục 4.2): đọc `proxy.f16`, thu nhỏ, render Recipe bằng engine CPU tham chiếu, mã hóa JPEG.
//! CPU thuần, đồng bộ (gọi trong `spawn_blocking`), không GPU, không ghi cơ sở dữ liệu. Không để đường dẫn tệp lọt vào thông điệp lỗi.
use crate::ingest::shrink;
use crate::proxy;
use edp_core::mask_resolve::resolve_layer_masks;
use edp_core::{needs_ai_masks, ImageBuf, LayerMasks, OutputSpace, Recipe, SubjectMasks};
use edp_engine::reference::{render_with_masks, RenderOpts};
use edp_export::{export, Chroma, ColorSpace, ExportMeta, ExportOptions, Format};
use edp_mask::SkinModel;
use edp_theme::{auto_edit_with_subject, Theme, ThemeResult};
use std::path::Path;

/// Định dạng mặt nạ cho Editor (spec GĐ1d6c1 mục 4.3): tiêu đề 32 byte little-endian (magic `EDPMASKS`, version u32 = 1, width u32, height u32, số mặt nạ u32 = 2,
/// dtype u32 = 1 (f16), dành sẵn u32 = 0), rồi `skin` và `person` (f16, hàng trước, mỗi mặt nạ `width × height` giá trị).
pub const MASKS_MAGIC: &[u8; 8] = b"EDPMASKS";
pub const MASKS_HEADER_BYTES: usize = 32;

/// Mã hóa hai mặt nạ mềm (cùng kích thước) của mô hình thành nhị phân f16; giá trị ngoài [0, 1] bị kẹp.
pub fn encode_masks(m: &SubjectMasks) -> Result<Vec<u8>, String> {
    if (m.skin.width, m.skin.height) != (m.person.width, m.person.height) {
        return Err("hai mặt nạ khác kích thước".into());
    }
    let mut out = Vec::with_capacity(MASKS_HEADER_BYTES + 2 * m.skin.data.len() * 2);
    out.extend_from_slice(MASKS_MAGIC);
    for v in [1u32, m.skin.width, m.skin.height, 2, 1, 0] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for plane in [&m.skin.data, &m.person.data] {
        for &v in plane.iter() {
            out.extend_from_slice(&half::f16::from_f32(v.clamp(0.0, 1.0)).to_le_bytes());
        }
    }
    Ok(out)
}

/// Đọc lại nhị phân của `encode_masks` thành (width, height, skin, person) f32 (cho test và công cụ kiểm tra).
pub fn decode_masks(bytes: &[u8]) -> Option<(u32, u32, Vec<f32>, Vec<f32>)> {
    if bytes.len() < MASKS_HEADER_BYTES || &bytes[..8] != MASKS_MAGIC {
        return None;
    }
    let u = |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    let (version, w, h, count, dtype) = (u(8), u(12), u(16), u(20), u(24));
    let n = w as usize * h as usize;
    if version != 1 || count != 2 || dtype != 1 || bytes.len() != MASKS_HEADER_BYTES + 2 * n * 2 {
        return None;
    }
    let plane = |start: usize| -> Vec<f32> { bytes[start..start + n * 2].chunks_exact(2).map(|c| half::f16::from_le_bytes([c[0], c[1]]).to_f32()).collect() };
    Some((w, h, plane(MASKS_HEADER_BYTES), plane(MASKS_HEADER_BYTES + n * 2)))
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

/// Mặt nạ `skin`, `background`, `person` từ mặt nạ mềm của mô hình (cùng phép ánh xạ với `edp-auto render` và `edp-theme`).
pub fn layer_masks(m: SubjectMasks) -> LayerMasks {
    let mut v = LayerMasks::new();
    v.insert("background".to_string(), m.person.inverted());
    v.insert("skin".to_string(), m.skin);
    v.insert("person".to_string(), m.person);
    v
}

/// Mặt nạ cho Recipe đã lưu (GĐ1d6c3b): rỗng khi Recipe không có lớp; mặt nạ AI chỉ khi có lớp **bật** cần AI (chạy mô hình trên proxy với EV `mask_ev`; `skin` phải có),
/// rồi mặt nạ cuối của các lớp có chỉnh sửa (nét cọ, Expand, Feather, vùng tự vẽ) do `resolve_layer_masks` dựng trên lưới theo kích thước ảnh gốc `full_w × full_h`.
pub fn masks_for(skin: Option<&SkinModel>, proxy: &ImageBuf, recipe: &Recipe, mask_ev: f64, full_w: u32, full_h: u32) -> Result<LayerMasks, String> {
    if recipe.layers.is_empty() {
        return Ok(LayerMasks::new());
    }
    let base = match skin {
        Some(m) if needs_ai_masks(&recipe.layers) => {
            let (_, sm) = m.estimate_masks(proxy, mask_ev).map_err(|e| e.to_string())?;
            layer_masks(sm)
        }
        _ => LayerMasks::new(),
    };
    // cọ thông minh: ảnh dẫn đường dựng từ proxy trên lưới theo kích thước ảnh gốc (chỉ khi có nét `snap > 0` ở lớp bật)
    let guide = if edp_core::needs_guide(&recipe.layers) {
        let (gw, gh) = edp_core::mask_resolve::grid_size(full_w, full_h);
        Some(edp_core::Guide::from_image(proxy, gw, gh))
    } else {
        None
    };
    resolve_layer_masks(recipe, &base, guide.as_ref(), full_w, full_h)
}

/// Render `recipe` trên bản thu nhỏ của `proxy` (cạnh dài `size`, không phóng to). `full_long_edge` là cạnh dài của ảnh gốc: `RenderOpts.scale`
/// là tỷ lệ so với ảnh gốc (chỉ sharpen co theo `scale`, như thumbnail ở `autoedit.rs`).
pub fn render(recipe: &Recipe, masks: &LayerMasks, proxy: &ImageBuf, full_long_edge: u32, size: u32) -> Result<ImageBuf, String> {
    let src = shrink(proxy, size).map_err(|_| "không thu nhỏ được ảnh".to_string())?;
    let scale = src.width.max(src.height) as f64 / full_long_edge.max(1) as f64;
    render_with_masks(recipe, None, &src, RenderOpts { scale, output: OutputSpace::Srgb }, masks)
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
    auto_edit_with_subject(proxy, theme, |img, ev| skin.estimate_masks(img, ev).map(|(e, masks)| (e.skin_fraction, masks)).map_err(|e| e.to_string())).map_err(|e| e.to_string())
}
