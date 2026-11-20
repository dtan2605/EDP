//! Không gian màu đích của ảnh xuất (spec GĐ1d1b mục 3.1). Dùng chung cho engine (render ra đích nào) và `edp-export` (nhúng ICC nào).

/// Không gian màu đích. `Srgb` là mặc định và giữ kết quả như các giai đoạn trước.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OutputSpace {
    #[default]
    Srgb,
    DisplayP3,
    AdobeRgb,
    ProPhoto,
    Rec2020,
}

impl OutputSpace {
    /// Mọi đích, theo thứ tự cố định.
    pub const ALL: [OutputSpace; 5] = [OutputSpace::Srgb, OutputSpace::DisplayP3, OutputSpace::AdobeRgb, OutputSpace::ProPhoto, OutputSpace::Rec2020];

    pub fn name(self) -> &'static str {
        match self {
            OutputSpace::Srgb => "srgb",
            OutputSpace::DisplayP3 => "display-p3",
            OutputSpace::AdobeRgb => "adobe-rgb",
            OutputSpace::ProPhoto => "prophoto",
            OutputSpace::Rec2020 => "rec2020",
        }
    }

    /// Định dạng 8-bit (PNG-8, JPEG, WebP) chỉ nhận sRGB, Display P3, AdobeRGB (export-spec mục 2); ProPhoto và Rec.2020 chỉ cho 16-bit.
    pub fn supports_8bit(self) -> bool {
        matches!(self, OutputSpace::Srgb | OutputSpace::DisplayP3 | OutputSpace::AdobeRgb)
    }

    /// Phân tích tên (không phân biệt hoa thường): `srgb`, `p3` hoặc `display-p3`, `adobe` hoặc `adobe-rgb`, `prophoto`, `rec2020`.
    pub fn parse(s: &str) -> Option<OutputSpace> {
        match s.to_ascii_lowercase().as_str() {
            "srgb" => Some(OutputSpace::Srgb),
            "p3" | "display-p3" | "displayp3" => Some(OutputSpace::DisplayP3),
            "adobe" | "adobe-rgb" | "adobergb" => Some(OutputSpace::AdobeRgb),
            "prophoto" | "pro-photo" => Some(OutputSpace::ProPhoto),
            "rec2020" | "bt2020" => Some(OutputSpace::Rec2020),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_srgb_and_names_roundtrip_through_parse() {
        assert_eq!(OutputSpace::default(), OutputSpace::Srgb);
        for s in OutputSpace::ALL {
            assert_eq!(OutputSpace::parse(s.name()), Some(s));
        }
        assert_eq!(OutputSpace::parse("P3"), Some(OutputSpace::DisplayP3));
        assert_eq!(OutputSpace::parse("xyz"), None);
    }

    #[test]
    fn only_three_spaces_allow_8bit_formats() {
        let ok: Vec<_> = OutputSpace::ALL.iter().filter(|s| s.supports_8bit()).map(|s| s.name()).collect();
        assert_eq!(ok, vec!["srgb", "display-p3", "adobe-rgb"]);
    }
}
