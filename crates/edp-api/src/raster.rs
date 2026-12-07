//! Giải mã PNG/JPEG local thành ImageBuf linear Rec.2020.
//! PNG có alpha được flatten trên nền trắng sRGB trước khi đổi sang tuyến tính.
use edp_core::ImageBuf;
use edp_engine::reference::color::{mat_vec, srgb_decode, srgb_to_rec2020};
use jpeg_decoder::{Decoder, PixelFormat};
use moxcms::{ColorProfile, Layout, TransformOptions};
use std::io::Cursor;

const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

pub fn family(head: &[u8]) -> Option<&'static str> {
    if head.starts_with(PNG_MAGIC) { Some("png") }
    else if head.len() >= 3 && head[..3] == [0xff, 0xd8, 0xff] { Some("jpg") }
    else { None }
}

fn channel(v: f32) -> f64 { v.clamp(0.0, 1.0) as f64 }

fn srgb_pixel(rgb: [f32; 3], alpha: f32) -> [f32; 3] {
    let a = channel(alpha);
    let enc = [
        channel(rgb[0]) * a + (1.0 - a),
        channel(rgb[1]) * a + (1.0 - a),
        channel(rgb[2]) * a + (1.0 - a),
    ];
    let lin = [srgb_decode(enc[0]), srgb_decode(enc[1]), srgb_decode(enc[2])];
    let out = mat_vec(&srgb_to_rec2020(), &lin);
    [out[0].max(0.0) as f32, out[1].max(0.0) as f32, out[2].max(0.0) as f32]
}

fn from_pixels(w: u32, h: u32, mut pixels: Vec<([f32; 3], f32)>, icc: Option<&[u8]>, exif: Option<&[u8]>) -> Result<ImageBuf, String> {
    if let Some(profile) = icc {
        let src = ColorProfile::new_from_slice(profile).map_err(|_| "ICC profile không hợp lệ".to_string())?;
        let dst = ColorProfile::new_srgb();
        let transform = src.create_transform_f32(Layout::Rgb, &dst, Layout::Rgb, TransformOptions::default()).map_err(|_| "ICC profile không thể chuyển đổi".to_string())?;
        let mut encoded = pixels.iter().flat_map(|(rgb, _)| rgb.iter().copied()).collect::<Vec<_>>();
        let mut converted = vec![0.0; encoded.len()];
        transform.transform(&encoded, &mut converted).map_err(|_| "ICC profile không thể chuyển đổi".to_string())?;
        for (i, (rgb, _)) in pixels.iter_mut().enumerate() { *rgb = [converted[i * 3], converted[i * 3 + 1], converted[i * 3 + 2]]; }
        encoded.clear();
    }
    let mut data = Vec::with_capacity(w as usize * h as usize * 3);
    for (rgb, a) in pixels { data.extend_from_slice(&srgb_pixel(rgb, a)); }
    orient(ImageBuf::new(w, h, data)?, exif_orientation(exif.unwrap_or_default()))
}

fn exif_orientation(exif: &[u8]) -> u16 {
    let exif = exif.strip_prefix(b"Exif\0\0").unwrap_or(exif);
    if exif.len() < 8 { return 1; }
    let le = &exif[..2] == b"II";
    let u16_at = |p: usize| -> Option<u16> { if p + 2 > exif.len() { None } else { Some(if le { u16::from_le_bytes([exif[p], exif[p + 1]]) } else { u16::from_be_bytes([exif[p], exif[p + 1]]) }) } };
    let u32_at = |p: usize| -> Option<u32> { if p + 4 > exif.len() { None } else { Some(if le { u32::from_le_bytes([exif[p], exif[p + 1], exif[p + 2], exif[p + 3]]) } else { u32::from_be_bytes([exif[p], exif[p + 1], exif[p + 2], exif[p + 3]]) }) } };
    if !(le || &exif[..2] == b"MM") || u16_at(2) != Some(42) { return 1; }
    let Some(ifd) = u32_at(4).map(|v| v as usize) else { return 1 };
    let Some(count) = u16_at(ifd).map(usize::from) else { return 1 };
    for n in 0..count {
        let p = ifd + 2 + n * 12;
        if u16_at(p) == Some(0x0112) && u16_at(p + 2) == Some(3) { return u16_at(p + 8).unwrap_or(1); }
    }
    1
}

fn orient(src: ImageBuf, o: u16) -> Result<ImageBuf, String> {
    if o <= 1 || o > 8 { return Ok(src); }
    let swap = matches!(o, 5 | 6 | 7 | 8);
    let (w, h) = (src.width, src.height);
    let (dw, dh) = if swap { (h, w) } else { (w, h) };
    let mut out = ImageBuf::zeros(dw, dh);
    for y in 0..dh { for x in 0..dw {
        let (sx, sy) = match o { 2 => (w - 1 - x, y), 3 => (w - 1 - x, h - 1 - y), 4 => (x, h - 1 - y), 5 => (y, x), 6 => (y, h - 1 - x), 7 => (w - 1 - y, h - 1 - x), 8 => (w - 1 - y, x), _ => (x, y) };
        out.set_pixel(x, y, src.pixel(sx, sy));
    }}
    Ok(out)
}

pub fn decode(bytes: &[u8], max_memory: u64) -> Result<ImageBuf, String> {
    match family(bytes.get(..12).unwrap_or(bytes)) {
        Some("png") => decode_png(bytes, max_memory),
        Some("jpg") => decode_jpeg(bytes, max_memory),
        _ => Err("định dạng raster không được nhận diện".into()),
    }
}

fn check_size(w: u32, h: u32, channels: u64, max_memory: u64) -> Result<(), String> {
    let bytes = u64::from(w).checked_mul(u64::from(h)).and_then(|n| n.checked_mul(channels)).and_then(|n| n.checked_mul(4)).ok_or_else(|| "kích thước ảnh vượt giới hạn".to_string())?;
    if w == 0 || h == 0 || bytes > max_memory { Err("kích thước ảnh vượt giới hạn giải mã".into()) } else { Ok(()) }
}

fn decode_png(bytes: &[u8], max_memory: u64) -> Result<ImageBuf, String> {
    let decoder = png::Decoder::new(Cursor::new(bytes));
    let mut reader = decoder.read_info().map_err(|e| format!("PNG không hợp lệ: {e}"))?;
    let info = reader.info().clone();
    check_size(info.width, info.height, 4, max_memory)?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or_else(|| "PNG thiếu kích thước output".to_string())?];
    let frame = reader.next_frame(&mut buf).map_err(|e| format!("PNG không giải mã được: {e}"))?;
    let data = &buf[..frame.buffer_size()];
    let max = if frame.bit_depth == png::BitDepth::Sixteen { 65535.0 } else { 255.0 };
    let sample = |i: usize| if frame.bit_depth == png::BitDepth::Sixteen { u16::from_be_bytes([data[i], data[i + 1]]) as f32 / max } else { data[i] as f32 / max };
    let step = if frame.bit_depth == png::BitDepth::Sixteen { 2 } else { 1 };
    let pixels = match frame.color_type {
        png::ColorType::Rgb => (0..(info.width as usize * info.height as usize)).map(|p| { let i = p * 3 * step; ([sample(i), sample(i + step), sample(i + 2 * step)], 1.0) }).collect(),
        png::ColorType::Rgba => (0..(info.width as usize * info.height as usize)).map(|p| { let i = p * 4 * step; ([sample(i), sample(i + step), sample(i + 2 * step)], sample(i + 3 * step)) }).collect(),
        png::ColorType::Grayscale => (0..(info.width as usize * info.height as usize)).map(|p| { let v = sample(p * step); ([v, v, v], 1.0) }).collect(),
        png::ColorType::GrayscaleAlpha => (0..(info.width as usize * info.height as usize)).map(|p| { let i = p * 2 * step; let v = sample(i); ([v, v, v], sample(i + step)) }).collect(),
        other => return Err(format!("PNG color type không hỗ trợ: {other:?}")),
    };
    from_pixels(info.width, info.height, pixels, info.icc_profile.as_deref(), info.exif_metadata.as_deref())
}

fn decode_jpeg(bytes: &[u8], max_memory: u64) -> Result<ImageBuf, String> {
    let mut decoder = Decoder::new(Cursor::new(bytes));
    let pixels = decoder.decode().map_err(|e| format!("JPEG không giải mã được: {e}"))?;
    let info = decoder.info().ok_or_else(|| "JPEG thiếu thông tin kích thước".to_string())?;
    check_size(u32::from(info.width), u32::from(info.height), 4, max_memory)?;
    let icc = decoder.icc_profile();
    let exif = decoder.exif_data().map(|x| x.to_vec());
    match info.pixel_format {
        PixelFormat::L8 => from_pixels(u32::from(info.width), u32::from(info.height), pixels.into_iter().map(|v| { let x = v as f32 / 255.0; ([x, x, x], 1.0) }).collect(), icc.as_deref(), exif.as_deref()),
        PixelFormat::RGB24 => from_pixels(u32::from(info.width), u32::from(info.height), pixels.chunks_exact(3).map(|p| ([p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0], 1.0)).collect(), icc.as_deref(), exif.as_deref()),
        other => Err(format!("JPEG pixel format không hỗ trợ: {other:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use edp_export::{export, ColorSpace, ExportMeta, ExportOptions, Format};

    #[test]
    fn recognizes_raster_signatures() {
        assert_eq!(family(PNG_MAGIC), Some("png"));
        assert_eq!(family(&[0xff, 0xd8, 0xff]), Some("jpg"));
        assert_eq!(family(b"not-an-image"), None);
    }

    #[test]
    fn decodes_exported_jpeg() {
        let img = ImageBuf::new(2, 1, vec![0.1, 0.2, 0.3, 0.8, 0.7, 0.6]).unwrap();
        let bytes = export(&img, &ExportMeta::default(), &ExportOptions { format: Format::jpeg(), color_space: ColorSpace::Srgb }).unwrap();
        let decoded = decode(&bytes, 1024 * 1024).unwrap();
        assert_eq!((decoded.width, decoded.height), (2, 1));
    }

    #[test]
    fn png_alpha_is_flattened_on_white() {
        let mut bytes = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut bytes, 2, 1);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut writer = enc.write_header().unwrap();
            writer.write_image_data(&[255, 0, 0, 255, 0, 0, 0, 0]).unwrap();
        }
        let decoded = decode(&bytes, 1024 * 1024).unwrap();
        assert_eq!((decoded.width, decoded.height), (2, 1));
        let white = decoded.pixel(1, 0);
        assert!(white.iter().all(|v| *v > 0.95));
    }

    #[test]
    fn exif_orientation_rotates_dimensions() {
        let img = ImageBuf::new(2, 1, vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0]).unwrap();
        let rotated = orient(img, 6).unwrap();
        assert_eq!((rotated.width, rotated.height), (1, 2));
    }
}
