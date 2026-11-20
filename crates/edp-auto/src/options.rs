//! Định dạng xuất, không gian màu và tên tệp đầu ra (spec GĐ2e mục 3.3 đến 3.5). Thuần: không GPU, không I/O.
use edp_export::{check_color_space, Chroma, ColorSpace, Format, PngDepth};
use std::path::{Path, PathBuf};

pub const DEFAULT_JPEG_QUALITY: u8 = 92;
pub const DEFAULT_WEBP_QUALITY: u8 = 90;

/// Tên định dạng người dùng gõ: `jpeg`, `png8`, `png16`, `tiff16`, `webp`.
pub fn format_name(f: &Format) -> &'static str {
    match f {
        Format::Jpeg { .. } => "jpeg",
        Format::Png { depth: PngDepth::Eight } => "png8",
        Format::Png { depth: PngDepth::Sixteen } => "png16",
        Format::Tiff16 { .. } => "tiff16",
        Format::Webp { .. } => "webp",
    }
}

/// Đuôi tệp (không có dấu chấm).
pub fn extension(f: &Format) -> &'static str {
    match f {
        Format::Jpeg { .. } => "jpg",
        Format::Png { .. } => "png",
        Format::Tiff16 { .. } => "tif",
        Format::Webp { .. } => "webp",
    }
}

fn check_quality(name: &str, q: u32) -> Result<u8, String> {
    if (1..=100).contains(&q) {
        Ok(q as u8)
    } else {
        Err(format!("{name} {q} ngoài khoảng 1 đến 100"))
    }
}

/// Danh sách định dạng ngăn bằng dấu phẩy (ví dụ `jpeg,webp,tiff16`). Lỗi nếu rỗng, tên lạ, trùng tên, hoặc trùng đuôi tệp (`png8` với `png16`).
/// Chất lượng JPEG và WebP phải trong 1 đến 100 (như `edp-export`).
pub fn parse_formats(list: &str, jpeg_quality: u32, webp_quality: u32) -> Result<Vec<Format>, String> {
    let jq = check_quality("--jpeg-quality", jpeg_quality)?;
    let wq = check_quality("--webp-quality", webp_quality)?;
    let mut out: Vec<Format> = Vec::new();
    for raw in list.split(',') {
        let name = raw.trim();
        if name.is_empty() {
            return Err(format!("danh sách định dạng \"{list}\" có phần tử rỗng"));
        }
        let f = match name {
            "jpeg" => Format::Jpeg { quality: jq, chroma: Chroma::C444, progressive: true },
            "png8" => Format::png(PngDepth::Eight),
            "png16" => Format::png(PngDepth::Sixteen),
            "tiff16" => Format::tiff16(),
            "webp" => Format::Webp { quality: wq },
            other => return Err(format!("định dạng \"{other}\" không có (chọn: jpeg, png8, png16, tiff16, webp)")),
        };
        if out.iter().any(|g| format_name(g) == name) {
            return Err(format!("định dạng \"{name}\" bị chọn hai lần"));
        }
        if let Some(g) = out.iter().find(|g| extension(g) == extension(&f)) {
            return Err(format!("{} và {name} cùng đuôi .{}: không chọn cả hai trong một lần chạy", format_name(g), extension(&f)));
        }
        out.push(f);
    }
    Ok(out)
}

/// `srgb`, `display-p3` (hoặc `p3`), `adobergb` (hoặc `adobe-rgb`), `prophoto`, `rec2020`.
pub fn parse_space(s: &str) -> Result<ColorSpace, String> {
    ColorSpace::parse(s).ok_or_else(|| format!("không gian màu \"{s}\" không có (chọn: srgb, display-p3, adobergb, prophoto, rec2020)"))
}

/// Mọi định dạng phải nhận không gian màu đã chọn (PNG 8-bit, JPEG, WebP chỉ nhận sRGB, Display P3, AdobeRGB).
pub fn check_combo(formats: &[Format], space: ColorSpace) -> Result<(), String> {
    for f in formats {
        check_color_space(f, space).map_err(|e| format!("{} với {}: {e}", format_name(f), space.name()))?;
    }
    Ok(())
}

/// Tên tệp bỏ đuôi.
pub fn stem_of(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into())
}

/// `<out>/<stem>.<chủ đề>.<hậu tố>`; hậu tố ví dụ `jpg`, `preview.jpg`, `baseline.preview.jpg`, `recipe.json`, `report.json`.
pub fn output_path(out_dir: &Path, stem: &str, theme: &str, suffix: &str) -> PathBuf {
    out_dir.join(format!("{stem}.{theme}.{suffix}"))
}

/// Chỉ số các đầu vào có `stem` trùng với một đầu vào đứng trước (không phân biệt hoa thường, vì Windows): các ảnh đó bị `AUTO_OUTPUT_COLLISION`.
pub fn stem_collisions(inputs: &[PathBuf]) -> Vec<usize> {
    let mut seen = std::collections::HashSet::new();
    let mut dup = Vec::new();
    for (i, p) in inputs.iter().enumerate() {
        if !seen.insert(stem_of(p).to_lowercase()) {
            dup.push(i);
        }
    }
    dup
}
