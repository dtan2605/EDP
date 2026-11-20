//! WebP lossy (libwebp qua crate `webp`) gói lại thành định dạng mở rộng có ICC và EXIF (spec GĐ1d mục 3.6).
//! Cấu trúc theo đặc tả RIFF của WebP (https://developers.google.com/speed/webp/docs/riff_container): `RIFF`, kích thước, `WEBP`,
//! chunk `VP8X` (cờ ICC 0x20 và EXIF 0x08, kích thước canvas trừ 1 theo 24-bit little-endian), `ICCP`, chunk ảnh của libwebp, `EXIF`.
use crate::ExportError;

fn chunk(out: &mut Vec<u8>, fourcc: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(fourcc);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    if payload.len() % 2 == 1 {
        out.push(0);
    }
}

fn le24(v: u32) -> [u8; 3] {
    [v as u8, (v >> 8) as u8, (v >> 16) as u8]
}

/// Lắp tệp WebP mở rộng từ tệp WebP đơn giản của libwebp (`simple` bắt đầu bằng `RIFF....WEBP` rồi các chunk ảnh).
pub(crate) fn assemble(simple: &[u8], w: u32, h: u32, icc: &[u8], exif_block: &[u8]) -> Result<Vec<u8>, ExportError> {
    if simple.len() < 20 || &simple[0..4] != b"RIFF" || &simple[8..12] != b"WEBP" || &simple[12..16] != b"VP8 " {
        return Err(ExportError::Encode("WebP: libwebp không trả tệp WebP lossy đơn giản".into()));
    }
    let image_chunks = &simple[12..];
    let mut vp8x = Vec::with_capacity(10);
    vp8x.push(0x20 | 0x08);
    vp8x.extend_from_slice(&[0, 0, 0]);
    vp8x.extend_from_slice(&le24(w - 1));
    vp8x.extend_from_slice(&le24(h - 1));
    let mut body = Vec::new();
    body.extend_from_slice(b"WEBP");
    chunk(&mut body, b"VP8X", &vp8x);
    chunk(&mut body, b"ICCP", icc);
    body.extend_from_slice(image_chunks);
    chunk(&mut body, b"EXIF", exif_block);
    let mut out = Vec::with_capacity(body.len() + 8);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&body);
    Ok(out)
}

pub(crate) fn encode_webp(w: u32, h: u32, rgb8: &[u8], quality: u8, icc: &[u8], exif_block: &[u8]) -> Result<Vec<u8>, ExportError> {
    let mem = webp::Encoder::from_rgb(rgb8, w, h).encode(quality as f32);
    assemble(&mem, w, h, icc, exif_block)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tệp WebP đơn giản giả: RIFF, WEBP, chunk `VP8 ` có 5 byte (lẻ, cần đệm).
    fn fake_simple() -> Vec<u8> {
        let mut body = b"WEBP".to_vec();
        chunk(&mut body, b"VP8 ", &[1, 2, 3, 4, 5]);
        let mut v = b"RIFF".to_vec();
        v.extend_from_slice(&(body.len() as u32).to_le_bytes());
        v.extend_from_slice(&body);
        v
    }

    #[test]
    fn assembled_file_has_correct_riff_structure() {
        let out = assemble(&fake_simple(), 300, 200, &[9; 7], &[8; 6]).unwrap();
        assert_eq!(&out[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([out[4], out[5], out[6], out[7]]) as usize, out.len() - 8, "kích thước RIFF phải bằng độ dài thật trừ 8");
        assert_eq!(&out[8..12], b"WEBP");
        // duyệt chunk
        let mut pos = 12;
        let mut names = Vec::new();
        let mut vp8x = Vec::new();
        while pos < out.len() {
            let name = std::str::from_utf8(&out[pos..pos + 4]).unwrap().to_string();
            let size = u32::from_le_bytes([out[pos + 4], out[pos + 5], out[pos + 6], out[pos + 7]]) as usize;
            if name == "VP8X" {
                vp8x = out[pos + 8..pos + 8 + size].to_vec();
            }
            names.push((name, size));
            pos += 8 + size + size % 2;
        }
        assert_eq!(pos, out.len());
        assert_eq!(names, vec![("VP8X".to_string(), 10), ("ICCP".to_string(), 7), ("VP8 ".to_string(), 5), ("EXIF".to_string(), 6)]);
        assert_eq!(vp8x[0], 0x28);
        assert_eq!(&vp8x[4..7], &[43, 1, 0]); // 300 − 1 = 299 = 0x12B
        assert_eq!(&vp8x[7..10], &[199, 0, 0]);
    }

    #[test]
    fn non_webp_input_is_rejected() {
        assert!(assemble(b"not a webp file at all....", 1, 1, &[], &[]).is_err());
    }
}
