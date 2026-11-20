//! Định dạng proxy `proxy.f16` (spec GĐ1d5b mục 4.7; đề xuất của trợ lý theo data-model.md mục 4).
//! Tiêu đề 32 byte little-endian: magic `EDPPROXY` (8), version u32 = 1, width u32, height u32, channels u32 = 3, dtype u32 = 1 (f16),
//! working_space_id u32 = 1 (linear Rec.2020); rồi RGB xen kẽ theo hàng từ trên xuống, mỗi giá trị 2 byte (f16). Giá trị ngoài phạm vi
//! biểu diễn của f16 được kẹp ở giá trị hữu hạn lớn nhất; NaN thành 0.
use edp_core::ImageBuf;
use half::f16;

pub const MAGIC: &[u8; 8] = b"EDPPROXY";
pub const VERSION: u32 = 1;
pub const DTYPE_F16: u32 = 1;
pub const WORKING_SPACE_LINEAR_REC2020: u32 = 1;
pub const HEADER_BYTES: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub version: u32,
    pub width: u32,
    pub height: u32,
    pub channels: u32,
    pub dtype: u32,
    pub working_space_id: u32,
}

pub fn encode(img: &ImageBuf) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_BYTES + img.data.len() * 2);
    out.extend_from_slice(MAGIC);
    for v in [VERSION, img.width, img.height, 3, DTYPE_F16, WORKING_SPACE_LINEAR_REC2020] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for &v in &img.data {
        let v = if v.is_nan() { 0.0 } else { v.clamp(-f16::MAX.to_f32(), f16::MAX.to_f32()) };
        out.extend_from_slice(&f16::from_f32(v).to_le_bytes());
    }
    out
}

pub fn parse_header(bytes: &[u8]) -> Option<Header> {
    if bytes.len() < HEADER_BYTES || &bytes[..8] != MAGIC {
        return None;
    }
    let u = |i: usize| u32::from_le_bytes([bytes[8 + i * 4], bytes[9 + i * 4], bytes[10 + i * 4], bytes[11 + i * 4]]);
    Some(Header { version: u(0), width: u(1), height: u(2), channels: u(3), dtype: u(4), working_space_id: u(5) })
}

/// Đọc lại điểm ảnh thành f32 (cho test và công cụ kiểm tra); `None` nếu tiêu đề hay độ dài không khớp.
pub fn decode_pixels(bytes: &[u8]) -> Option<(Header, Vec<f32>)> {
    let h = parse_header(bytes)?;
    let n = (h.width as usize) * (h.height as usize) * (h.channels as usize);
    if h.dtype != DTYPE_F16 || bytes.len() != HEADER_BYTES + n * 2 {
        return None;
    }
    let px = bytes[HEADER_BYTES..].chunks_exact(2).map(|c| f16::from_le_bytes([c[0], c[1]]).to_f32()).collect();
    Some((h, px))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_values_within_f16_precision_and_clamps() {
        let mut img = ImageBuf::zeros(3, 2);
        let vals = [0.0f32, 0.18, 1.0, 1.7633, 0.000123, 5.0, 70000.0, f32::NAN, -0.25];
        for (i, v) in vals.iter().enumerate() {
            img.data[i] = *v;
        }
        let bytes = encode(&img);
        assert_eq!(bytes.len(), HEADER_BYTES + 3 * 2 * 3 * 2);
        let (h, px) = decode_pixels(&bytes).unwrap();
        assert_eq!(h, Header { version: 1, width: 3, height: 2, channels: 3, dtype: 1, working_space_id: 1 });
        for (i, (&a, &b)) in vals.iter().zip(&px).enumerate() {
            let want = if a.is_nan() { 0.0 } else { a.clamp(-65504.0, 65504.0) };
            assert!((b - want).abs() <= want.abs() * 1e-3 + 1e-7, "{i}: {a} -> {b}");
        }
        assert_eq!(px[6], 65504.0, "70000 kẹp ở giá trị hữu hạn lớn nhất của f16");
        assert_eq!(&bytes[..8], b"EDPPROXY");
    }

    #[test]
    fn bad_headers_are_rejected() {
        assert!(parse_header(b"short").is_none());
        let mut bytes = encode(&ImageBuf::zeros(1, 1));
        assert!(decode_pixels(&bytes).is_some());
        bytes[0] = b'X';
        assert!(parse_header(&bytes).is_none());
        let good = encode(&ImageBuf::zeros(2, 2));
        assert!(decode_pixels(&good[..good.len() - 1]).is_none(), "thiếu một byte");
    }
}
