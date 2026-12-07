//! Bake phần "look" của Recipe thành LUT 3D bằng chính `Renderer` (spec GĐ1d2 mục 3.2, `docs/superpowers/specs/2026-11-15-edp-gd1d2-cube-export-design.md`).
//! LUT nhận sRGB mã hóa trong [0, 1] và trả về cùng không gian (`docs/specs/recipe-theme.md` mục 6).
use crate::reference::color::{mat_vec, srgb_decode, srgb_to_rec2020};
use crate::reference::lut::Lut3D;
use crate::reference::RenderOpts;
use crate::render::Renderer;
use edp_core::recipe::Detail;
use edp_core::{ImageBuf, OutputSpace, Recipe};

pub const MIN_LUT_SIZE: usize = 2;
pub const MAX_LUT_SIZE: usize = 65;

/// Ảnh lưới `size²` × `size` điểm đầu vào của bake: điểm `(x, y)` với `x = b·size + r`, `y = g` có giá trị sRGB mã hóa `(r, g, b)/(size − 1)`,
/// đổi sang Rec.2020 tuyến tính (đầu vào của engine).
pub fn identity_grid(size: usize) -> Result<ImageBuf, String> {
    if !(MIN_LUT_SIZE..=MAX_LUT_SIZE).contains(&size) {
        return Err(format!("kích thước LUT {size} ngoài [{MIN_LUT_SIZE}, {MAX_LUT_SIZE}]"));
    }
    let m = srgb_to_rec2020();
    let s = (size - 1) as f64;
    let mut img = ImageBuf::zeros((size * size) as u32, size as u32);
    for g in 0..size {
        for b in 0..size {
            for r in 0..size {
                let lin = [srgb_decode(r as f64 / s), srgb_decode(g as f64 / s), srgb_decode(b as f64 / s)];
                let p = mat_vec(&m, &lin);
                img.set_pixel((b * size + r) as u32, g as u32, [p[0] as f32, p[1] as f32, p[2] as f32]);
            }
        }
    }
    Ok(img)
}

/// Xếp ảnh ra của `identity_grid` thành LUT (R chạy nhanh nhất), kẹp về [0, 1].
pub fn lut_from_output(out: &ImageBuf, size: usize) -> Result<Lut3D, String> {
    if out.width as usize != size * size || out.height as usize != size {
        return Err(format!("ảnh ra {}x{} không phải lưới LUT {size}", out.width, out.height));
    }
    let mut data = Vec::with_capacity(size * size * size * 3);
    for b in 0..size {
        for g in 0..size {
            for r in 0..size {
                let p = out.pixel((b * size + r) as u32, g as u32);
                data.extend(p.iter().map(|v| (*v as f64).clamp(0.0, 1.0)));
            }
        }
    }
    Ok(Lut3D { size, data })
}

/// Bake `look` (dùng `Recipe::look_only`) thành LUT `size`³. `lut` là LUT của Recipe (nếu `look.lut` có), như `Renderer::render_with`.
/// Từ chối Recipe còn `detail` hoặc `layers`: chúng phụ thuộc lân cận hoặc vị trí, không đại diện được bằng LUT.
pub async fn bake_lut(renderer: &mut Renderer, look: &Recipe, lut: Option<&Lut3D>, size: usize) -> Result<Lut3D, String> {
    if look.detail != Detail::default() || look.has_paint() {
        return Err("bake_lut: Recipe còn detail, layers hoặc effects; dùng Recipe::look_only".to_string());
    }
    let grid = identity_grid(size)?;
    let out = renderer.render_with(look, lut, &grid, RenderOpts { scale: 1.0, output: OutputSpace::Srgb }).await?;
    lut_from_output(&out, size)
}
