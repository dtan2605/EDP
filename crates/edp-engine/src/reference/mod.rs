//! Bản tham chiếu CPU f64 của chuỗi phép GĐ1a, GĐ1b1, GĐ1b2, GĐ1b3a và GĐ1b3b. Viết độc lập với shader để có kiểm tra tuyệt đối.
//! Thứ tự theo docs/specs/recipe-theme.md mục 2: cân bằng trắng -> phơi sáng -> khử nhiễu -> vùng tông -> contrast và đường cong
//! -> clarity -> saturation, vibrance, HSL, grading -> gamut mapping (đích sRGB) -> LUT 3D -> sharpen -> biến đổi đầu ra.
//! Khử nhiễu, clarity và sharpen cần hàng xóm nên chỉ được định nghĩa trên cả ảnh (`render_image`); render một vùng là cắt từ ảnh nguyên.
pub mod color;
pub mod coloradj;
pub mod curve;
pub mod denoise;
pub mod detail;
pub mod effects;
pub mod gamut;
pub mod layers;
pub mod lut;
pub mod spatial;
pub mod tone;
pub mod wb;

use crate::params::WB_REFERENCE_KELVIN;
use color::*;
use coloradj::{ColorOps, Grade, HslBand, Wheel};
use edp_core::recipe::WbMode;
use edp_core::OutputSpace;
use edp_core::{ImageBuf, LayerMasks, Recipe};
use lut::Lut3D;
use tone::Zones;

/// Dữ liệu đã chuẩn bị từ Recipe: ma trận cân bằng trắng, bảng đường cong, LUT. Dùng chung cho CPU và GPU.
/// Mỗi phép chỉ có mặt (Some) khi nó thật sự đổi ảnh, để Recipe mặc định cho kết quả giống hệt GĐ1a.
pub struct Prepared<'a> {
    pub wb: Option<Mat3>,
    pub exposure_ev: f64,
    pub zones: Option<Zones>,
    pub contrast_g: Option<f64>,
    pub curve_table: Option<Vec<f64>>,
    pub color: Option<ColorOps>,
    /// Clarity = slider/100 (None khi 0).
    pub clarity: Option<f64>,
    pub sharpen: Option<SharpenOp>,
    /// Khử nhiễu (None khi luma và chroma đều 0).
    pub denoise: Option<DenoiseOp>,
    pub lut: Option<(&'a Lut3D, f64)>, // (LUT, intensity 0..1)
    /// Lớp vùng đã chuẩn bị (GĐ2g); rỗng thì mọi hàm cho kết quả như trước.
    pub layers: Vec<layers::PreparedLayer<'a>>,
    /// Hiệu ứng đang hoạt động (GĐ1d10a); rỗng thì không đổi gì. Áp sau `layers`.
    pub fx: Vec<effects::PreparedFx<'a>>,
    /// Hiệu ứng lọc không gian đang hoạt động (GĐ1d10b), theo thứ tự mảng; áp sau khi render xong (`render_image_impl`).
    pub spatial: Vec<spatial::PreparedSpatial<'a>>,
    /// Đích màu của đầu ra (mặc định sRGB); `render_with` đặt theo `RenderOpts.output`.
    pub output: OutputSpace,
}

/// Sharpen đã chia thang: amount = slider/100, radius (px của ảnh đầu ra), masking = slider/100.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SharpenOp {
    pub amount: f64,
    pub radius: f64,
    pub masking: f64,
}

/// Khử nhiễu đã chia thang: luma và chroma = slider/100.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DenoiseOp {
    pub luma: f64,
    pub chroma: f64,
}

/// Tùy chọn của một lần render. `scale` là tỉ lệ cạnh dài của ảnh đang render so với ảnh đầu ra đầy đủ (mặc định 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderOpts {
    pub scale: f64,
    /// Đích màu của ảnh ra (spec GĐ1d1b); mặc định sRGB, giữ kết quả như các giai đoạn trước.
    pub output: OutputSpace,
}

impl Default for RenderOpts {
    fn default() -> Self {
        RenderOpts { scale: 1.0, output: OutputSpace::Srgb }
    }
}

static NO_MASKS: LayerMasks = LayerMasks::new();

/// Như `prepare_with_masks` không có mặt nạ: Recipe có lớp bật thì lỗi `LAYER_MASK_MISSING`.
pub fn prepare<'a>(recipe: &Recipe, lut: Option<&'a Lut3D>) -> Result<Prepared<'a>, String> {
    prepare_with_masks(recipe, lut, &NO_MASKS)
}

pub fn prepare_with_masks<'a>(recipe: &Recipe, lut: Option<&'a Lut3D>, masks: &'a LayerMasks) -> Result<Prepared<'a>, String> {
    recipe.validate()?;
    let layers = layers::prepare_layers(recipe, masks)?;
    let fx = effects::prepare_effects(recipe, masks)?;
    let spatial = spatial::prepare_spatial(recipe, masks)?;
    let curve_table = recipe.tone.curve.as_ref().map(|c| curve::build_table(&c.points));
    let lut = match (&recipe.lut, lut) {
        (Some(l), Some(t)) => Some((t, l.intensity / 100.0)),
        (Some(_), None) => return Err("Recipe có lut nhưng không có dữ liệu LUT".into()),
        (None, _) => None,
    };
    let w = &recipe.base.wb;
    // `auto` (giá trị do `edp-analyze::estimate_wb` ước lượng và `edp-theme` ghi vào Recipe, spec GĐ2c mục 3.4) hoạt động như `manual` theo kelvin và tint đã lưu.
    let wb = if matches!(w.mode, WbMode::Manual | WbMode::Auto) && (w.kelvin != WB_REFERENCE_KELVIN || w.tint != 0.0) {
        Some(wb::wb_matrix(w.kelvin, w.tint))
    } else {
        None
    };
    let t = &recipe.tone;
    let zones = Zones { shadows: t.shadows / 100.0, highlights: t.highlights / 100.0, whites: t.whites / 100.0, blacks: t.blacks / 100.0 };
    let zones = if zones.is_zero() { None } else { Some(zones) };
    let contrast_g = if t.contrast != 0.0 { Some(tone::contrast_gain(t.contrast)) } else { None };
    let d = &recipe.detail;
    let clarity = if d.clarity != 0.0 { Some(d.clarity / 100.0) } else { None };
    let sharpen = if d.sharpen.amount != 0.0 { Some(SharpenOp { amount: d.sharpen.amount / 100.0, radius: d.sharpen.radius, masking: d.sharpen.masking / 100.0 }) } else { None };
    let denoise = if d.denoise.luma != 0.0 || d.denoise.chroma != 0.0 { Some(DenoiseOp { luma: d.denoise.luma / 100.0, chroma: d.denoise.chroma / 100.0 }) } else { None };
    Ok(Prepared { wb, exposure_ev: recipe.base.exposure, zones, contrast_g, curve_table, color: color_ops(recipe), clarity, sharpen, denoise, lut, layers, fx, spatial, output: OutputSpace::Srgb })
}

/// Tám dải HSL (slider chia 100); `None` khi mọi giá trị bằng 0. Dùng chung cho Recipe toàn cục và lớp vùng (GĐ1d6c3c).
pub fn hsl_ops(h: &edp_core::recipe::Hsl) -> Option<[HslBand; 8]> {
    let bands: Vec<HslBand> = h.bands().iter().map(|(_, b)| HslBand { hue: b.hue / 100.0, sat: b.sat / 100.0, lum: b.lum / 100.0 }).collect();
    let hsl: [HslBand; 8] = bands.try_into().expect("8 dải");
    if hsl.iter().all(|b| *b == HslBand::default()) {
        None
    } else {
        Some(hsl)
    }
}

/// Các phép màu của Recipe (slider chia 100); `None` khi không có phép nào tác động.
pub fn color_ops(recipe: &Recipe) -> Option<ColorOps> {
    let c = &recipe.color;
    let hsl = hsl_ops(&c.hsl);
    let wheel = |w: &edp_core::recipe::GradeWheel| Wheel { hue_deg: w.hue, sat: w.sat / 100.0, lum: w.lum / 100.0 };
    let g = &c.grade;
    let grade = Grade { shadows: wheel(&g.shadows), midtones: wheel(&g.midtones), highlights: wheel(&g.highlights), blending: g.blending / 100.0, balance: g.balance / 100.0 };
    let ops = ColorOps { saturation: c.saturation / 100.0, vibrance: c.vibrance / 100.0, hsl, grade: if grade.is_zero() { None } else { Some(grade) } };
    if ops.is_identity() {
        None
    } else {
        Some(ops)
    }
}

/// Render một pixel: đầu vào linear Rec.2020, đầu ra sRGB mã hóa đã cắt về [0,1]. Chỉ dùng được khi Recipe không có
/// phép cần hàng xóm (clarity, sharpen); dùng `render_image` cho các phép đó.
pub fn render_pixel(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    render_pixel_impl(p, rgb_in, true)
}

/// Như `render_pixel` nhưng thay gamut mapping bằng cắt từng kênh (cách của GĐ1a và GĐ1b1), chỉ để so sánh trong gói ảnh duyệt.
pub fn render_pixel_old_clip(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    render_pixel_impl(p, rgb_in, false)
}

fn render_pixel_impl(p: &Prepared, rgb_in: [f32; 3], gamut_map: bool) -> [f64; 3] {
    assert!(p.clarity.is_none() && p.sharpen.is_none() && p.denoise.is_none(), "khử nhiễu, clarity và sharpen cần hàng xóm: dùng render_image");
    let tone = pixel_pre(p, rgb_in);
    let mid = pixel_mid(p, tone, None, gamut_map);
    pixel_post(p, mid, None)
}

/// Cân bằng trắng và phơi sáng của một pixel (trước khử nhiễu). Không có tọa độ nên chỉ dùng khi Recipe không có lớp vùng.
pub fn pixel_base(p: &Prepared, rgb_in: [f32; 3]) -> Vec3 {
    assert!(p.layers.is_empty() && p.fx.is_empty(), "lớp vùng và hiệu ứng cần tọa độ pixel: dùng pixel_base_at");
    pixel_base_at(p, rgb_in, 0.0, 0.0, (1.0, 1.0))
}

/// Như `pixel_base` kèm tọa độ chuẩn hóa (u, v) toàn ảnh của pixel để áp lớp vùng (spec GĐ2g mục 3.3) và hiệu ứng (GĐ1d10a).
/// `aspect` = (W/max(W,H), H/max(W,H)) của ảnh đầy đủ (chỉ hạt dùng).
pub fn pixel_base_at(p: &Prepared, rgb_in: [f32; 3], u: f64, v: f64, aspect: (f64, f64)) -> Vec3 {
    let mut rgb: Vec3 = [rgb_in[0] as f64, rgb_in[1] as f64, rgb_in[2] as f64];
    // 1. cân bằng trắng
    if let Some(m) = &p.wb {
        rgb = mat_vec(m, &rgb);
    }
    // 2. phơi sáng
    if p.exposure_ev != 0.0 {
        let k = 2f64.powf(p.exposure_ev);
        rgb = [rgb[0] * k, rgb[1] * k, rgb[2] * k];
    }
    // 2c. lớp vùng (GĐ2g): ngay sau cân bằng trắng và phơi sáng toàn cục
    if !p.layers.is_empty() {
        rgb = layers::apply_layers(&p.layers, rgb, u, v);
    }
    // 2d. hiệu ứng ánh sáng (GĐ1d10a): sau các lớp vùng, trước vùng tông
    if !p.fx.is_empty() {
        rgb = effects::apply_effects(&p.fx, rgb, u, v, aspect);
    }
    rgb
}

/// Vùng tông, contrast và đường cong của một pixel (sau khử nhiễu).
pub fn pixel_tone(p: &Prepared, rgb_in: Vec3) -> Vec3 {
    let mut rgb = rgb_in;
    // 3. vùng tông
    if let Some(z) = &p.zones {
        rgb = tone::apply_zones(rgb, z);
    }
    // 4. contrast rồi đường cong (chỉ kênh L của Oklab)
    tone::apply_tone(rgb, p.contrast_g, p.curve_table.as_deref())
}

/// Lượt tiền xử lý của một pixel khi không có khử nhiễu: cân bằng trắng, phơi sáng, vùng tông, contrast và đường cong.
pub fn pixel_pre(p: &Prepared, rgb_in: [f32; 3]) -> Vec3 {
    pixel_tone(p, pixel_base(p, rgb_in))
}

/// Như `pixel_pre` kèm tọa độ chuẩn hóa (u, v) và tỷ lệ khung của pixel (lớp vùng, hiệu ứng).
pub fn pixel_pre_at(p: &Prepared, rgb_in: [f32; 3], u: f64, v: f64, aspect: (f64, f64)) -> Vec3 {
    pixel_tone(p, pixel_base_at(p, rgb_in, u, v, aspect))
}

/// Lượt giữa của một pixel: clarity (cần L đã làm mờ `clarity_blur`), phép màu, gamut mapping, LUT.
pub fn pixel_mid(p: &Prepared, tone_rgb: Vec3, clarity_blur: Option<f64>, gamut_map: bool) -> Vec3 {
    let mut rgb = tone_rgb;
    // 4b. clarity: chỉ kênh L của Oklab, a và b giữ nguyên
    if let (Some(c), Some(b)) = (p.clarity, clarity_blur) {
        let mut lab = rec2020_to_oklab(rgb);
        lab[0] = detail::apply_clarity(lab[0], b, c);
        rgb = oklab_to_rec2020(lab);
    }
    // 5. phép màu trong OkLCh: saturation, vibrance, HSL, grading
    if let Some(c) = &p.color {
        rgb = coloradj::apply_color(rgb, c);
    }
    // 6b. gamut mapping về trong gam, giữ hue (Ottosson adaptive L0); luôn bật; pixel trong gam không đổi. Gam sRGB khi đích là sRGB hoặc khi có LUT
    // (LUT làm việc trong miền sRGB mã hóa [0, 1]); ngược lại gam của đích (spec GĐ1d1b mục 3.3).
    if gamut_map {
        rgb = if p.lut.is_some() || p.output == OutputSpace::Srgb { gamut::map_rec2020_to_srgb_gamut(rgb) } else { gamut::map_rec2020_to_dest_gamut(rgb, p.output) };
    }
    // 7. LUT 3D trong không gian sRGB mã hóa; cắt từng kênh về [0,1] trước khi tra chỉ còn là bảo vệ sai số làm tròn
    if let Some((lut, k)) = &p.lut {
        let s = mat_vec(&rec2020_to_srgb(), &rgb);
        let enc = [srgb_encode(s[0].clamp(0.0, 1.0)), srgb_encode(s[1].clamp(0.0, 1.0)), srgb_encode(s[2].clamp(0.0, 1.0))];
        let l = lut.sample_tetra(enc);
        let mixed = [enc[0] * (1.0 - k) + l[0] * k, enc[1] * (1.0 - k) + l[1] * k, enc[2] * (1.0 - k) + l[2] * k];
        let lin = [srgb_decode(mixed[0]), srgb_decode(mixed[1]), srgb_decode(mixed[2])];
        rgb = mat_vec(&srgb_to_rec2020(), &lin);
    }
    rgb
}

/// Lượt cuối của một pixel: sharpen (cần L đã làm mờ `sharpen_blur`) rồi biến đổi đầu ra (sRGB mã hóa, cắt về [0,1]).
pub fn pixel_post(p: &Prepared, mid_rgb: Vec3, sharpen_blur: Option<f64>) -> [f64; 3] {
    let mut rgb = mid_rgb;
    // 8b. sharpen: chỉ kênh L của Oklab
    if let (Some(sh), Some(b)) = (&p.sharpen, sharpen_blur) {
        let mut lab = rec2020_to_oklab(rgb);
        lab[0] = detail::apply_sharpen(lab[0], b, sh.amount, sh.masking);
        rgb = oklab_to_rec2020(lab);
    }
    // 9. biến đổi đầu ra: sang RGB của đích, mã hóa theo đích, cắt
    let s = mat_vec(&rec2020_to_dest(p.output), &rgb);
    [dest_encode(p.output, s[0]).clamp(0.0, 1.0), dest_encode(p.output, s[1]).clamp(0.0, 1.0), dest_encode(p.output, s[2]).clamp(0.0, 1.0)]
}

fn l_plane(px: &[Vec3]) -> Vec<f64> {
    px.iter().map(|c| rec2020_to_oklab(*c)[0]).collect()
}

/// Render cả ảnh theo các lượt, chưa có hiệu ứng không gian: tiền xử lý, (blur L và) giữa, (blur L và) cuối. `gamut_map` = false chỉ để so sánh cắt từng kênh cũ.
fn render_image_pre(p: &Prepared, image: &ImageBuf, opts: RenderOpts, gamut_map: bool) -> ImageBuf {
    let (w, h) = (image.width as usize, image.height as usize);
    let long_edge = w.max(h) as f64;
    // tọa độ chuẩn hóa của tâm pixel i trong toàn ảnh (lớp vùng)
    let uv = |i: usize| (((i % w) as f64 + 0.5) / w as f64, ((i / w) as f64 + 0.5) / h as f64);
    let asp = (w as f64 / long_edge, h as f64 / long_edge);
    let a: Vec<Vec3> = if let Some(dn) = &p.denoise {
        // 2b. khử nhiễu trên Oklab của ảnh sau cân bằng trắng, phơi sáng và lớp vùng, rồi vùng tông và các phép sau
        let lab: Vec<Vec3> = (0..w * h)
            .map(|i| {
                let (u, v) = uv(i);
                rec2020_to_oklab(pixel_base_at(p, image.pixel((i % w) as u32, (i / w) as u32), u, v, asp))
            })
            .collect();
        denoise::denoise_lab(&lab, w, h, dn.luma, dn.chroma).iter().map(|l| pixel_tone(p, oklab_to_rec2020(*l))).collect()
    } else {
        (0..w * h)
            .map(|i| {
                let (u, v) = uv(i);
                pixel_pre_at(p, image.pixel((i % w) as u32, (i / w) as u32), u, v, asp)
            })
            .collect()
    };
    let blur1 = p.clarity.map(|_| detail::gaussian_blur(&l_plane(&a), w, h, detail::clarity_sigma(long_edge)));
    let c: Vec<Vec3> = (0..w * h).map(|i| pixel_mid(p, a[i], blur1.as_ref().map(|b| b[i]), gamut_map)).collect();
    let blur2 = p.sharpen.map(|sh| detail::gaussian_blur(&l_plane(&c), w, h, detail::sharpen_sigma(sh.radius, opts.scale)));
    let mut out = ImageBuf::zeros(image.width, image.height);
    for i in 0..w * h {
        let o = pixel_post(p, c[i], blur2.as_ref().map(|b| b[i]));
        out.set_pixel((i % w) as u32, (i / w) as u32, [o[0] as f32, o[1] as f32, o[2] as f32]);
    }
    out
}

/// Render cả ảnh theo các lượt, kể cả hiệu ứng không gian (GĐ1d10b) áp sau cùng trên ảnh đã mã hóa.
pub fn render_image_impl(p: &Prepared, image: &ImageBuf, opts: RenderOpts, gamut_map: bool) -> ImageBuf {
    let mut out = render_image_pre(p, image, opts, gamut_map);
    spatial::apply_spatial(&p.spatial, &mut out, (0, 0), (image.width, image.height));
    out
}

/// Cắt vùng (x, y, w, h) của ảnh (tọa độ điểm ảnh, đã kiểm trong biên).
fn crop(img: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> ImageBuf {
    let mut out = ImageBuf::zeros(w, h);
    for j in 0..h {
        for i in 0..w {
            out.set_pixel(i, j, img.pixel(x + i, y + j));
        }
    }
    out
}

/// Render cả ảnh với tùy chọn (hệ số `scale`).
pub fn render_with(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, opts: RenderOpts) -> Result<ImageBuf, String> {
    render_with_masks(recipe, lut, image, opts, &LayerMasks::new())
}

/// Như `render_with` kèm mặt nạ cho lớp vùng (GĐ2g).
pub fn render_with_masks(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, opts: RenderOpts, masks: &LayerMasks) -> Result<ImageBuf, String> {
    let mut prep = prepare_with_masks(recipe, lut, masks)?;
    prep.output = opts.output;
    Ok(render_image_impl(&prep, image, opts, true))
}

/// Render cả vùng (x, y, w, h) của ảnh với tùy chọn; kết quả là phần cắt của ảnh nguyên (định nghĩa của phép có hàng xóm).
#[allow(clippy::too_many_arguments)]
pub fn render_region_with(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32, opts: RenderOpts) -> Result<ImageBuf, String> {
    render_region_with_masks(recipe, lut, image, x, y, w, h, opts, &LayerMasks::new())
}

/// Như `render_region_with` kèm mặt nạ cho lớp vùng; tọa độ mặt nạ theo ảnh nguyên.
#[allow(clippy::too_many_arguments)]
pub fn render_region_with_masks(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32, opts: RenderOpts, masks: &LayerMasks) -> Result<ImageBuf, String> {
    if x + w > image.width || y + h > image.height {
        return Err(format!("vùng ({x},{y},{w},{h}) vượt ảnh {}x{}", image.width, image.height));
    }
    let mut prep = prepare_with_masks(recipe, lut, masks)?;
    prep.output = opts.output;
    if prep.spatial.is_empty() {
        return Ok(crop(&render_image_impl(&prep, image, opts, true), x, y, w, h));
    }
    // Hiệu ứng không gian (GĐ1d10b mục 2.4): lấy vùng mở rộng `halo` mỗi phía từ ảnh đã render (chưa có hiệu ứng), áp hiệu ứng, rồi cắt.
    let pre = render_image_pre(&prep, image, opts, true);
    let halo = spatial::spatial_halo(&prep.spatial, image.width.max(image.height) as f64);
    let (x0, y0) = (x.saturating_sub(halo), y.saturating_sub(halo));
    let (x1, y1) = ((x + w + halo).min(image.width), (y + h + halo).min(image.height));
    let mut ext = crop(&pre, x0, y0, x1 - x0, y1 - y0);
    spatial::apply_spatial(&prep.spatial, &mut ext, (x0, y0), (image.width, image.height));
    Ok(crop(&ext, x - x0, y - y0, w, h))
}

/// Render cả vùng (x, y, w, h) của ảnh; đầu ra là ImageBuf kích thước (w, h) với sRGB mã hóa.
pub fn render_region(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
    render_region_with(recipe, lut, image, x, y, w, h, RenderOpts::default())
}

/// Như `render` nhưng dùng cắt từng kênh thay gamut mapping (chỉ để so sánh trong gói ảnh duyệt).
pub fn render_old_clip(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
    let prep = prepare(recipe, lut)?;
    Ok(render_image_impl(&prep, image, RenderOpts::default(), false))
}

pub fn render(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
    render_region(recipe, lut, image, 0, 0, image.width, image.height)
}

/// Cạnh dài của ảnh render thử khi đo thích ứng (GĐ1d17 mục 3.3).
pub const MEASURE_LONG_EDGE: u32 = 512;

/// Thu nhỏ bằng trung bình khối k×k nguyên, k = ceil(cạnh dài / long_edge); k = 1 thì trả bản sao.
pub fn shrink_for_measure(img: &ImageBuf, long_edge: u32) -> ImageBuf {
    let long = img.width.max(img.height);
    let k = long.div_ceil(long_edge.max(1)).max(1);
    if k == 1 {
        return img.clone();
    }
    let (w, h) = (img.width / k, img.height / k);
    let mut out = ImageBuf::zeros(w, h);
    let inv = 1.0 / (k * k) as f32;
    for j in 0..h {
        for i in 0..w {
            let mut acc = [0f32; 3];
            for dy in 0..k {
                for dx in 0..k {
                    let p = img.pixel(i * k + dx, j * k + dy);
                    acc[0] += p[0];
                    acc[1] += p[1];
                    acc[2] += p[2];
                }
            }
            out.set_pixel(i, j, [acc[0] * inv, acc[1] * inv, acc[2] * inv]);
        }
    }
    out
}

/// Render thử ảnh đã thu nhỏ `small` (cạnh dài = `MEASURE_LONG_EDGE`) để đo: tắt khử nhiễu, clarity và sharpen
/// (các bước này phụ thuộc độ phân giải, không đo được trên ảnh nhỏ). `full_long_edge` là cạnh dài của ảnh đầy đủ.
pub fn render_for_measure(recipe: &Recipe, small: &ImageBuf, full_long_edge: u32, masks: &LayerMasks) -> Result<ImageBuf, String> {
    let mut r = recipe.clone();
    r.detail.denoise.luma = 0.0;
    r.detail.denoise.chroma = 0.0;
    r.detail.clarity = 0.0;
    r.detail.sharpen.amount = 0.0;
    let scale = small.width.max(small.height) as f64 / full_long_edge.max(1) as f64;
    render_with_masks(&r, None, small, RenderOpts { scale, output: OutputSpace::Srgb }, masks)
}

#[cfg(test)]
mod measure_tests {
    use super::*;

    #[test]
    fn shrink_averages_blocks() {
        let mut img = ImageBuf::zeros(1024, 512);
        img.set_pixel(0, 0, [0.0, 0.0, 0.0]);
        img.set_pixel(1, 0, [0.2, 0.2, 0.2]);
        img.set_pixel(0, 1, [0.4, 0.4, 0.4]);
        img.set_pixel(1, 1, [0.6, 0.6, 0.6]);
        let s = shrink_for_measure(&img, 512);
        assert_eq!((s.width, s.height), (512, 256));
        assert!((s.pixel(0, 0)[0] - 0.3).abs() < 1e-6);
        // k = 1 trả bản sao nguyên vẹn
        assert_eq!(shrink_for_measure(&img, 2048), img);
    }

    #[test]
    fn render_for_measure_keeps_size_and_is_finite() {
        let img = ImageBuf::new(64, 32, vec![0.18; 64 * 32 * 3]).unwrap();
        let recipe = Recipe::from_json("{}").unwrap();
        let out = render_for_measure(&recipe, &img, 128, &LayerMasks::new()).unwrap();
        assert_eq!((out.width, out.height), (64, 32));
        assert!(out.data.iter().all(|v| v.is_finite()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(json: &str) -> Recipe {
        Recipe::from_json(json).unwrap()
    }

    #[test]
    fn neutral_recipe_is_srgb_encode_of_converted_input() {
        let img = ImageBuf::new(1, 1, vec![0.18, 0.18, 0.18]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        // xám trung tính Rec.2020 -> xám sRGB: mỗi kênh = encode(0.18)
        let e = srgb_encode(0.18) as f32;
        for c in 0..3 {
            assert!((o.data[c] - e).abs() < 1e-6, "{:?}", o.data);
        }
    }

    #[test]
    fn auto_white_balance_behaves_like_manual_with_the_stored_kelvin_and_tint() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.9, 0.3]).unwrap();
        let manual = render(&r(r#"{"base":{"wb":{"mode":"manual","kelvin":5200,"tint":12}}}"#), None, &img).unwrap();
        let auto = render(&r(r#"{"base":{"wb":{"mode":"auto","kelvin":5200,"tint":12}}}"#), None, &img).unwrap();
        let plain = render(&r("{}"), None, &img).unwrap();
        assert_eq!(auto.data, manual.data);
        assert_ne!(auto.data, plain.data);
        // `auto` ở kelvin 6500 và tint 0 (không áp ước lượng) và `as_shot` đều không đổi ảnh
        for j in [r#"{"base":{"wb":{"mode":"auto"}}}"#, r#"{"base":{"wb":{"mode":"as_shot","kelvin":5200,"tint":12}}}"#] {
            assert_eq!(render(&r(j), None, &img).unwrap().data, plain.data, "{j}");
        }
    }

    #[test]
    fn exposure_plus_one_stop_doubles_linear_value() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        let o = render(&r(r#"{"base":{"exposure":1}}"#), None, &img).unwrap();
        assert!((o.data[0] as f64 - srgb_encode(0.2)).abs() < 1e-6);
    }

    #[test]
    fn diagonal_curve_does_not_change_result() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.9, 0.3]).unwrap();
        let a = render(&r("{}"), None, &img).unwrap();
        let b = render(&r(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}}}"#), None, &img).unwrap();
        for i in 0..a.data.len() {
            assert!((a.data[i] - b.data[i]).abs() < 1e-5, "i={i}");
        }
    }

    #[test]
    fn identity_lut_at_any_intensity_does_not_change_in_gamut_result() {
        let lut = Lut3D::identity(33);
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.3, 0.3]).unwrap();
        let base = render(&r("{}"), None, &img).unwrap();
        for k in [0, 50, 100] {
            let j = format!(r#"{{"lut":{{"id":"id.cube","intensity":{k}}}}}"#);
            let o = render(&r(&j), Some(&lut), &img).unwrap();
            for i in 0..base.data.len() {
                assert!((base.data[i] - o.data[i]).abs() < 1e-5, "k={k} i={i}: {} vs {}", base.data[i], o.data[i]);
            }
        }
    }

    #[test]
    fn lut_intensity_zero_equals_no_lut_and_hundred_equals_full() {
        // LUT đảo kênh (r<->b) để thấy khác biệt rõ.
        let size = 5;
        let mut lut = Lut3D::identity(size);
        for b in 0..size {
            for g in 0..size {
                for rr in 0..size {
                    let s = (size - 1) as f64;
                    let i = ((b * size + g) * size + rr) * 3;
                    lut.data[i..i + 3].copy_from_slice(&[b as f64 / s, g as f64 / s, rr as f64 / s]);
                }
            }
        }
        let img = ImageBuf::new(1, 1, vec![0.3, 0.2, 0.1]).unwrap();
        let none = render(&r("{}"), None, &img).unwrap();
        let z = render(&r(r#"{"lut":{"id":"x","intensity":0}}"#), Some(&lut), &img).unwrap();
        let full = render(&r(r#"{"lut":{"id":"x","intensity":100}}"#), Some(&lut), &img).unwrap();
        let half = render(&r(r#"{"lut":{"id":"x","intensity":50}}"#), Some(&lut), &img).unwrap();
        for c in 0..3 {
            assert!((none.data[c] - z.data[c]).abs() < 1e-5);
        }
        assert!((full.data[0] - none.data[2]).abs() < 0.02 && (full.data[2] - none.data[0]).abs() < 0.02, "{:?} {:?}", full.data, none.data);
        assert!(half.data[0] > full.data[0].min(none.data[0]) - 1e-3 && half.data[0] < full.data[0].max(none.data[0]) + 1e-3);
    }

    #[test]
    fn output_is_clamped_to_unit_interval() {
        let img = ImageBuf::new(1, 1, vec![5.0, -0.3, 0.2]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        for c in 0..3 {
            assert!((0.0..=1.0).contains(&o.data[c]), "{:?}", o.data);
        }
    }

    #[test]
    fn region_render_equals_slice_of_full_render() {
        let mut data = Vec::new();
        for i in 0..(7 * 5) {
            let v = (i as f32) / 35.0;
            data.extend_from_slice(&[v, 1.0 - v, (v * 3.0).fract()]);
        }
        let img = ImageBuf::new(7, 5, data).unwrap();
        let rc = r(r#"{"base":{"exposure":0.5},"tone":{"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 2, 1, 4, 3).unwrap();
        for j in 0..3 {
            for i in 0..4 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 2, j + 1));
            }
        }
        assert!(render_region(&rc, None, &img, 5, 0, 4, 1).is_err());
    }

    fn pattern(w: u32, h: u32) -> ImageBuf {
        let mut data = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let u = x as f32 / w as f32;
                let v = y as f32 / h as f32;
                let edge = if x > w / 2 { 0.25 } else { 0.0 };
                data.extend_from_slice(&[0.05 + 0.1 * (6.0 * u).sin().abs() + edge, 0.08 + 0.1 * v + edge, 0.06 + 0.05 * ((u + v) * 9.0).cos().abs() + edge]);
            }
        }
        ImageBuf::new(w, h, data).unwrap()
    }

    #[test]
    fn zero_detail_recipes_are_bit_identical_to_plain() {
        let img = pattern(40, 30);
        let plain = render(&r("{}"), None, &img).unwrap();
        let zero = render(&r(r#"{"detail":{"clarity":0,"sharpen":{"amount":0,"radius":2.5,"masking":80}}}"#), None, &img).unwrap();
        assert_eq!(plain.data, zero.data);
    }

    #[test]
    fn flat_image_is_unchanged_by_clarity_and_sharpen() {
        let img = ImageBuf::new(20, 12, vec![0.18; 20 * 12 * 3]).unwrap();
        let plain = render(&r("{}"), None, &img).unwrap();
        let d = render(&r(r#"{"detail":{"clarity":100,"sharpen":{"amount":150,"radius":3,"masking":0}}}"#), None, &img).unwrap();
        for i in 0..plain.data.len() {
            assert!((plain.data[i] - d.data[i]).abs() < 1e-6, "i={i}");
        }
    }

    #[test]
    fn sharpen_and_clarity_increase_local_contrast_across_an_edge() {
        let img = pattern(64, 32);
        let plain = render(&r("{}"), None, &img).unwrap();
        let sharp = render(&r(r#"{"detail":{"sharpen":{"amount":150,"radius":2,"masking":0}}}"#), None, &img).unwrap();
        let clar = render(&r(r#"{"detail":{"clarity":100}}"#), None, &img).unwrap();
        let (x0, y) = (32, 10);
        let jump = |o: &ImageBuf| (o.pixel(x0 + 1, y)[1] - o.pixel(x0 - 1, y)[1]).abs();
        assert!(jump(&sharp) > jump(&plain), "{} vs {}", jump(&sharp), jump(&plain));
        assert!(jump(&clar) > jump(&plain), "{} vs {}", jump(&clar), jump(&plain));
        let neg = render(&r(r#"{"detail":{"clarity":-100}}"#), None, &img).unwrap();
        assert!(jump(&neg) < jump(&plain), "{} vs {}", jump(&neg), jump(&plain));
    }

    #[test]
    fn region_render_with_detail_is_the_slice_of_the_whole_image_render() {
        let img = pattern(48, 36);
        let rc = r(r#"{"detail":{"clarity":60,"sharpen":{"amount":80,"radius":1.5,"masking":20}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 10, 7, 20, 13).unwrap();
        for j in 0..13 {
            for i in 0..20 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 10, j + 7));
            }
        }
    }

    #[test]
    fn scale_makes_a_downscaled_render_close_to_the_downscaled_full_render() {
        // ảnh đầy đủ 128x96 và bản thu nhỏ một nửa bằng trung bình khối 2x2 (trong ánh sáng tuyến tính)
        let big = pattern(128, 96);
        let mut small_data = Vec::new();
        for y in 0..48 {
            for x in 0..64 {
                for c in 0..3 {
                    let mut s = 0.0;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        s += big.pixel(2 * x + dx, 2 * y + dy)[c];
                    }
                    small_data.push(s / 4.0);
                }
            }
        }
        let small = ImageBuf::new(64, 48, small_data).unwrap();
        let rc = r(r#"{"detail":{"sharpen":{"amount":100,"radius":2,"masking":0}}}"#);
        let full_out = render(&rc, None, &big).unwrap();
        let right = render_with(&rc, None, &small, RenderOpts { scale: 0.5, ..Default::default() }).unwrap();
        let wrong = render_with(&rc, None, &small, RenderOpts { scale: 1.0, ..Default::default() }).unwrap();
        let err = |small_out: &ImageBuf| -> f64 {
            let mut sum = 0.0;
            for y in 0..48 {
                for x in 0..64 {
                    for c in 0..3 {
                        let mut s = 0.0;
                        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            s += full_out.pixel(2 * x + dx, 2 * y + dy)[c] as f64;
                        }
                        sum += (s / 4.0 - small_out.pixel(x, y)[c] as f64).abs();
                    }
                }
            }
            sum / (64.0 * 48.0 * 3.0)
        };
        let (er, ew) = (err(&right), err(&wrong));
        println!("sai khác trung bình khi thu nhỏ: scale đúng {er:.6}, scale sai {ew:.6}");
        assert!(er < ew, "{er} {ew}");
    }

    #[test]
    fn zero_denoise_recipes_are_bit_identical_to_plain() {
        let img = pattern(40, 30);
        let plain = render(&r("{}"), None, &img).unwrap();
        let zero = render(&r(r#"{"detail":{"denoise":{"luma":0,"chroma":0}}}"#), None, &img).unwrap();
        assert_eq!(plain.data, zero.data);
    }

    #[test]
    fn denoise_happens_before_the_tone_ops_and_matches_manual_composition() {
        // khử nhiễu rồi vùng tông: kết quả của pipeline phải bằng ghép tay base -> Lab -> khử nhiễu -> tone -> sau
        let img = crate::testutil::denoise_image(24, 20);
        let rc = r(r#"{"base":{"exposure":1},"tone":{"shadows":40},"detail":{"denoise":{"luma":50,"chroma":50}}}"#);
        let prep = prepare(&rc, None).unwrap();
        let (w, h) = (24usize, 20usize);
        let lab: Vec<Vec3> = (0..w * h).map(|i| rec2020_to_oklab(pixel_base(&prep, img.pixel((i % w) as u32, (i / w) as u32)))).collect();
        let den = denoise::denoise_lab(&lab, w, h, 0.5, 0.5);
        let out = render(&rc, None, &img).unwrap();
        for i in 0..w * h {
            let tone = pixel_tone(&prep, oklab_to_rec2020(den[i]));
            let mid = pixel_mid(&prep, tone, None, true);
            let o = pixel_post(&prep, mid, None);
            let p = out.pixel((i % w) as u32, (i / w) as u32);
            for c in 0..3 {
                assert_eq!(p[c], o[c] as f32, "i={i} c={c}");
            }
        }
        // và thật sự khác ảnh không khử nhiễu
        let plain = render(&r(r#"{"base":{"exposure":1},"tone":{"shadows":40}}"#), None, &img).unwrap();
        assert_ne!(plain.data, out.data);
    }

    #[test]
    fn region_render_with_denoise_is_the_slice_of_the_whole_image_render() {
        let img = crate::testutil::denoise_image(40, 30);
        let rc = r(r#"{"detail":{"clarity":40,"sharpen":{"amount":60,"radius":1,"masking":20},"denoise":{"luma":40,"chroma":40}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 9, 6, 17, 11).unwrap();
        for j in 0..11 {
            for i in 0..17 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 9, j + 6));
            }
        }
    }

    #[test]
    fn lut_required_when_recipe_has_lut() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        assert!(render(&r(r#"{"lut":{"id":"x"}}"#), None, &img).is_err());
    }

    fn render_px(rgb2020: [f32; 3], space: OutputSpace) -> [f64; 3] {
        let img = ImageBuf::new(1, 1, rgb2020.to_vec()).unwrap();
        let o = render_with(&r("{}"), None, &img, RenderOpts { output: space, ..Default::default() }).unwrap();
        [o.data[0] as f64, o.data[1] as f64, o.data[2] as f64]
    }

    /// linear Rec.2020 của một màu cho bằng linear RGB của đích.
    fn from_dest(space: OutputSpace, lin: [f64; 3]) -> [f32; 3] {
        let o = mat_vec(&dest_to_rec2020(space), &lin);
        [o[0] as f32, o[1] as f32, o[2] as f32]
    }

    #[test]
    fn default_output_is_srgb_and_matches_the_explicit_srgb_render() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 1.3, 0.3]).unwrap();
        let a = render(&r(r#"{"color":{"saturation":40}}"#), None, &img).unwrap();
        let b = render_with(&r(r#"{"color":{"saturation":40}}"#), None, &img, RenderOpts { output: OutputSpace::Srgb, ..Default::default() }).unwrap();
        assert_eq!(a.data, b.data);
    }

    #[test]
    fn neutral_gray_encodes_with_the_destination_function() {
        for space in OutputSpace::ALL {
            let o = render_px([0.18, 0.18, 0.18], space);
            let e = dest_encode(space, 0.18) as f32 as f64;
            for c in o {
                assert!((c - e).abs() < 1e-6, "{}: {o:?} vs {e}", space.name());
            }
        }
    }

    #[test]
    fn colors_inside_a_wide_gamut_but_outside_srgb_are_kept_not_clipped() {
        // đỏ thuần của đích ở độ sáng tuyến tính 0,5: nằm trong gam đích, ngoài gam sRGB (đỏ P3, xanh lá AdobeRGB, đỏ và xanh lá ProPhoto)
        for (space, lin) in [
            (OutputSpace::DisplayP3, [0.5, 0.0, 0.0]),
            (OutputSpace::AdobeRgb, [0.0, 0.5, 0.0]),
            (OutputSpace::ProPhoto, [0.5, 0.0, 0.0]),
            (OutputSpace::ProPhoto, [0.0, 0.5, 0.0]),
            (OutputSpace::Rec2020, [0.0, 0.5, 0.0]),
        ] {
            let o = render_px(from_dest(space, lin), space);
            for c in 0..3 {
                // so trong miền tuyến tính: ảnh vào f32 làm tròn nên kênh bằng 0 có thể lệch cỡ 1e-8, mã hóa gamma phóng đại sai lệch gần 0
                assert!((dest_decode(space, o[c]) - lin[c]).abs() < 2e-6, "{} {lin:?}: {o:?}", space.name());
            }
            // và quả thật ngoài gam sRGB (nên đích sRGB phải đổi màu này)
            let s = mat_vec(&rec2020_to_srgb(), &mat_vec(&dest_to_rec2020(space), &lin));
            assert!(s.iter().any(|v| *v < -1e-3 || *v > 1.0 + 1e-3), "{} {lin:?} phải ngoài gam sRGB: {s:?}", space.name());
        }
    }

    #[test]
    fn colors_outside_the_destination_gamut_are_mapped_inside_and_keep_hue() {
        // xanh lá thuần của Rec.2020 nằm ngoài gam P3, AdobeRGB và sRGB
        let g = [0.0f32, 0.6, 0.0];
        for space in [OutputSpace::DisplayP3, OutputSpace::AdobeRgb, OutputSpace::Srgb] {
            let o = render_px(g, space);
            assert!(o.iter().all(|v| (0.0..=1.0).contains(v)), "{}: {o:?}", space.name());
            // đưa kết quả về Rec.2020 tuyến tính, so hue Oklab với đầu vào
            let lin = [dest_decode(space, o[0]), dest_decode(space, o[1]), dest_decode(space, o[2])];
            let back = mat_vec(&dest_to_rec2020(space), &lin);
            let (hin, hout) = (rec2020_to_oklab([0.0, 0.6, 0.0]), rec2020_to_oklab(back));
            let (ain, aout) = (hin[2].atan2(hin[1]), hout[2].atan2(hout[1]));
            assert!((ain - aout).abs() < 5e-3, "{}: hue {ain} so với {aout}", space.name());
        }
        // Rec.2020 là gam của không gian làm việc: cùng màu đó nằm trọn trong gam, giữ nguyên
        let o = render_px(g, OutputSpace::Rec2020);
        assert!((o[1] - dest_encode(OutputSpace::Rec2020, 0.6)).abs() < 2e-6 && o[0].abs() < 1e-6 && o[2].abs() < 1e-6, "{o:?}");
    }

    #[test]
    fn lut_keeps_the_srgb_gamut_before_the_lut_on_wide_destinations() {
        // Recipe có LUT: gamut mapping về sRGB trước LUT (spec GĐ1d1b mục 3.3), nên màu ngoài gam sRGB bị đưa vào gam sRGB dù đích là P3
        let lut = Lut3D::identity(33);
        let rc = r(r#"{"lut":{"id":"id.cube","intensity":100}}"#);
        let img = ImageBuf::new(1, 1, from_dest(OutputSpace::DisplayP3, [0.5, 0.0, 0.0]).to_vec()).unwrap();
        let with_lut = render_with(&rc, Some(&lut), &img, RenderOpts { output: OutputSpace::DisplayP3, ..Default::default() }).unwrap();
        let no_lut = render_with(&r("{}"), None, &img, RenderOpts { output: OutputSpace::DisplayP3, ..Default::default() }).unwrap();
        // không LUT: đỏ P3 giữ đúng (R mã hóa của 0,5, G và B bằng 0); có LUT: đã bị kẹp vào gam sRGB nên R nhỏ hơn
        assert!((no_lut.data[0] as f64 - dest_encode(OutputSpace::DisplayP3, 0.5)).abs() < 2e-6);
        assert!(with_lut.data[0] < no_lut.data[0] - 1e-3, "{:?} vs {:?}", with_lut.data, no_lut.data);
    }
}
