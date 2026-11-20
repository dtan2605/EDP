use half::f16;

/// Ảnh RGB float32 xen kẽ (r,g,b,r,g,b...), không alpha.
/// Dùng ở hai nơi: ảnh vào là linear Rec.2020 (ADR-005), ảnh ra là sRGB đã mã hóa, đều trong ImageBuf này.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageBuf {
    pub width: u32,
    pub height: u32,
    /// Độ dài bằng width * height * 3.
    pub data: Vec<f32>,
}

impl ImageBuf {
    pub fn new(width: u32, height: u32, data: Vec<f32>) -> Result<Self, String> {
        let expected = width as usize * height as usize * 3;
        if data.len() != expected {
            return Err(format!("độ dài dữ liệu {} khác kỳ vọng {}", data.len(), expected));
        }
        Ok(Self { width, height, data })
    }

    pub fn zeros(width: u32, height: u32) -> Self {
        Self { width, height, data: vec![0.0; width as usize * height as usize * 3] }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [f32; 3] {
        let i = (y as usize * self.width as usize + x as usize) * 3;
        [self.data[i], self.data[i + 1], self.data[i + 2]]
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, p: [f32; 3]) {
        let i = (y as usize * self.width as usize + x as usize) * 3;
        self.data[i..i + 3].copy_from_slice(&p);
    }

    /// Chuyển sang RGBA f16 (alpha = 1), trả về các bit u16 theo thứ tự r,g,b,a mỗi pixel.
    /// Đây là dạng lưu f16 của ADR-005 dùng cho texture `rgba16float`.
    pub fn to_rgba_f16_bits(&self) -> Vec<u16> {
        let n = self.width as usize * self.height as usize;
        let mut out = Vec::with_capacity(n * 4);
        for i in 0..n {
            out.push(f16::from_f32(self.data[i * 3]).to_bits());
            out.push(f16::from_f32(self.data[i * 3 + 1]).to_bits());
            out.push(f16::from_f32(self.data[i * 3 + 2]).to_bits());
            out.push(f16::from_f32(1.0).to_bits());
        }
        out
    }

    /// Ảnh sau khi lưu qua f16 rồi đọc lại: đúng những giá trị mà engine thấy sau khi tải lên texture `rgba16float`.
    pub fn quantize_f16(&self) -> ImageBuf {
        let data = self.data.iter().map(|v| f16::from_f32(*v).to_f32()).collect();
        ImageBuf { width: self.width, height: self.height, data }
    }

    /// Ngược lại của `to_rgba_f16_bits` (bỏ alpha).
    pub fn from_rgba_f16_bits(width: u32, height: u32, bits: &[u16]) -> Result<Self, String> {
        let n = width as usize * height as usize;
        if bits.len() != n * 4 {
            return Err(format!("độ dài bit {} khác kỳ vọng {}", bits.len(), n * 4));
        }
        let mut data = Vec::with_capacity(n * 3);
        for i in 0..n {
            for c in 0..3 {
                data.push(f16::from_bits(bits[i * 4 + c]).to_f32());
            }
        }
        Ok(Self { width, height, data })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_rejects_wrong_length() {
        assert!(ImageBuf::new(2, 2, vec![0.0; 11]).is_err());
        assert!(ImageBuf::new(2, 2, vec![0.0; 12]).is_ok());
    }

    #[test]
    fn f16_roundtrip_is_exact_for_f16_representable_values() {
        // 0.5, 0.25, 1.0, 2.0, 0.0, 0.125 đều biểu diễn chính xác trong f16.
        let img = ImageBuf::new(2, 1, vec![0.5, 0.25, 1.0, 2.0, 0.0, 0.125]).unwrap();
        let bits = img.to_rgba_f16_bits();
        assert_eq!(bits.len(), 8);
        assert_eq!(f16::from_bits(bits[3]).to_f32(), 1.0); // alpha
        let back = ImageBuf::from_rgba_f16_bits(2, 1, &bits).unwrap();
        assert_eq!(back, img);
    }

    #[test]
    fn f16_roundtrip_error_is_small_for_arbitrary_values() {
        let img = ImageBuf::new(1, 1, vec![0.123_456, 0.654_321, 0.999]).unwrap();
        let back = ImageBuf::from_rgba_f16_bits(1, 1, &img.to_rgba_f16_bits()).unwrap();
        for c in 0..3 {
            assert!((back.data[c] - img.data[c]).abs() < 5e-4, "kênh {c}");
        }
    }

    #[test]
    fn quantize_f16_matches_bits_roundtrip() {
        let img = ImageBuf::new(2, 1, vec![0.123_456, 2.9, -0.05, 0.001, 0.5, 100000.0]).unwrap();
        let via_bits = ImageBuf::from_rgba_f16_bits(2, 1, &img.to_rgba_f16_bits()).unwrap();
        assert_eq!(img.quantize_f16(), via_bits);
        assert_eq!(img.quantize_f16().quantize_f16(), img.quantize_f16()); // lũy đẳng
    }

    #[test]
    fn pixel_accessors() {
        let mut img = ImageBuf::zeros(3, 2);
        img.set_pixel(2, 1, [0.1, 0.2, 0.3]);
        assert_eq!(img.pixel(2, 1), [0.1, 0.2, 0.3]);
        assert_eq!(img.pixel(0, 0), [0.0, 0.0, 0.0]);
    }
}
