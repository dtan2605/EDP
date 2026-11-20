//! `edp-export`: xuất ảnh đã render (mã hóa theo đích màu `ColorSpace`, f32 trong [0, 1]) ra TIFF 16-bit, PNG, JPEG, WebP, nhúng ICC của đích và EXIF tối thiểu,
//! áp quy tắc GPS (BR-003); cùng hàm thu nhỏ ảnh tuyến tính chạy trước khi render. Spec: `docs/superpowers/specs/2026-11-12-edp-gd1d1-export-exact-design.md`.
//! Chỉ native, một luồng, không phụ thuộc engine.
mod exif;
mod icc;
mod jpeg_out;
mod png_out;
mod quant;
mod resize;
mod tiff_out;
mod webp_out;

pub use resize::resize_linear;

use edp_core::ImageBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PngDepth {
    Eight,
    Sixteen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chroma {
    C444,
    C420,
}

/// Nén lossless của TIFF; `Lzw` và `Deflate` dùng predictor ngang.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TiffCompression {
    #[default]
    None,
    Lzw,
    Deflate,
}

/// BigTIFF: `Auto` dùng khi ước lượng dung lượng từ 2^32 byte trở lên; `Always` luôn dùng; `Never` không dùng và trả `TooLarge` khi vượt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BigTiff {
    #[default]
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Tiff16 { compression: TiffCompression, big_tiff: BigTiff },
    Png { depth: PngDepth },
    Jpeg { quality: u8, chroma: Chroma, progressive: bool },
    Webp { quality: u8 },
}

impl Format {
    pub fn tiff16() -> Self {
        Format::Tiff16 { compression: TiffCompression::None, big_tiff: BigTiff::Auto }
    }
    pub fn png(depth: PngDepth) -> Self {
        Format::Png { depth }
    }
    /// Mặc định của `export-spec.md` mục 3: chất lượng 92, 4:4:4, progressive.
    pub fn jpeg() -> Self {
        Format::Jpeg { quality: 92, chroma: Chroma::C444, progressive: true }
    }
    /// Mặc định của `export-spec.md` mục 3: chất lượng 90, lossy.
    pub fn webp() -> Self {
        Format::Webp { quality: 90 }
    }
}

/// Không gian màu đích (spec GĐ1d1b): tên khác của `edp_core::OutputSpace`, dùng chung với engine (`RenderOpts.output`).
pub use edp_core::OutputSpace as ColorSpace;
pub use edp_core::OutputSpace;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportOptions {
    pub format: Format,
    pub color_space: ColorSpace,
}

/// Vĩ độ và kinh độ theo độ, phút, giây cùng ký tự hướng; độ cao theo mét (âm: dưới mực nước biển).
#[derive(Clone, Debug, PartialEq)]
pub struct Gps {
    pub latitude: [f32; 3],
    pub latitude_ref: char,
    pub longitude: [f32; 3],
    pub longitude_ref: char,
    pub altitude: f32,
}

/// Metadata đi kèm. Không có số seri máy hay mã định danh thiết bị (CLAUDE.md quy tắc 9).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExportMeta {
    pub make: String,
    pub model: String,
    pub iso: f32,
    pub shutter_s: f32,
    pub aperture: f32,
    pub focal_length_mm: f32,
    pub capture_time_unix: Option<i64>,
    pub gps: Option<Gps>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportError {
    InvalidImage,
    InvalidOptions(String),
    TooLarge { limit: String },
    /// Định dạng không nhận không gian màu đã chọn (PNG-8, JPEG, WebP chỉ nhận sRGB, Display P3, AdobeRGB).
    InvalidColorSpace(String),
    Encode(String),
}

impl ExportError {
    /// Mã lỗi theo `export-spec.md` mục 8.
    pub fn code(&self) -> &'static str {
        match self {
            ExportError::TooLarge { .. } => "EXPORT_TOO_LARGE",
            ExportError::InvalidColorSpace(_) => "EXPORT_INVALID_COLORSPACE",
            _ => "EXPORT_FAILED",
        }
    }
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExportError::InvalidImage => write!(f, "ảnh không hợp lệ"),
            ExportError::InvalidOptions(s) => write!(f, "tùy chọn không hợp lệ: {s}"),
            ExportError::TooLarge { limit } => write!(f, "vượt giới hạn: {limit}"),
            ExportError::InvalidColorSpace(s) => write!(f, "không gian màu không hợp lệ cho định dạng: {s}"),
            ExportError::Encode(s) => write!(f, "lỗi mã hóa: {s}"),
        }
    }
}

impl std::error::Error for ExportError {}

/// Ảnh hợp lệ: kích thước dương, độ dài dữ liệu đúng, mọi giá trị hữu hạn.
pub(crate) fn validate_image(img: &ImageBuf) -> Result<(), ExportError> {
    let n = img.width as usize * img.height as usize * 3;
    if img.width == 0 || img.height == 0 || img.data.len() != n || img.data.iter().any(|v| !v.is_finite()) {
        return Err(ExportError::InvalidImage);
    }
    Ok(())
}

const TIFF_CLASSIC_LIMIT: u64 = 1 << 32;

fn tiff_estimate(width: u32, height: u32) -> u64 {
    width as u64 * height as u64 * 6 + (1 << 20)
}

/// Giới hạn kích thước theo định dạng (WebP 16383 px mỗi cạnh, JPEG 65535 px, TIFF `BigTiff::Never` dưới 2^32 byte). Tách riêng để test không cấp phát.
pub fn check_size(format: &Format, width: u32, height: u32) -> Result<(), ExportError> {
    if width == 0 || height == 0 {
        return Err(ExportError::InvalidImage);
    }
    match format {
        Format::Webp { .. } if width > 16383 || height > 16383 => Err(ExportError::TooLarge { limit: "WebP: tối đa 16383 px mỗi cạnh".into() }),
        Format::Jpeg { .. } if width > 65535 || height > 65535 => Err(ExportError::TooLarge { limit: "JPEG: tối đa 65535 px mỗi cạnh".into() }),
        Format::Tiff16 { big_tiff: BigTiff::Never, .. } if tiff_estimate(width, height) >= TIFF_CLASSIC_LIMIT => {
            Err(ExportError::TooLarge { limit: "TIFF: vượt 4 GiB khi không dùng BigTIFF".into() })
        }
        _ => Ok(()),
    }
}

/// Hạn chế định dạng theo không gian màu (export-spec mục 2): PNG-8, JPEG, WebP chỉ nhận sRGB, Display P3, AdobeRGB; TIFF 16-bit và PNG-16 nhận mọi đích.
pub fn check_color_space(format: &Format, space: OutputSpace) -> Result<(), ExportError> {
    let eight_bit = matches!(format, Format::Png { depth: PngDepth::Eight } | Format::Jpeg { .. } | Format::Webp { .. });
    if eight_bit && !space.supports_8bit() {
        return Err(ExportError::InvalidColorSpace(format!("định dạng 8-bit không nhận {}; dùng TIFF 16-bit hoặc PNG-16", space.name())));
    }
    Ok(())
}

fn check_quality(q: u8) -> Result<(), ExportError> {
    if (1..=100).contains(&q) {
        Ok(())
    } else {
        Err(ExportError::InvalidOptions(format!("chất lượng {q} ngoài khoảng 1 đến 100")))
    }
}

/// Mã hóa ảnh sRGB đã mã hóa (giá trị ngoài [0, 1] bị kẹp) thành tệp theo `opts`. GPS chỉ có ở TIFF (BR-003, FR-030).
pub fn export(img: &ImageBuf, meta: &ExportMeta, opts: &ExportOptions) -> Result<Vec<u8>, ExportError> {
    let space = opts.color_space;
    validate_image(img)?;
    check_size(&opts.format, img.width, img.height)?;
    check_color_space(&opts.format, space)?;
    let icc = icc::icc_for(space)?;
    let (w, h) = (img.width, img.height);
    match opts.format {
        Format::Tiff16 { compression, big_tiff } => {
            let big = match big_tiff {
                BigTiff::Always => true,
                BigTiff::Never => false,
                BigTiff::Auto => tiff_estimate(w, h) >= TIFF_CLASSIC_LIMIT,
            };
            let data = quant::to_u16(img);
            tiff_out::encode_tiff(w, h, &data, &icc, &exif::exif_data(meta, true, space), compression, big)
        }
        Format::Png { depth } => {
            let block = exif::encode_block(&exif::exif_data(meta, false, space));
            match depth {
                PngDepth::Eight => png_out::encode_png(w, h, depth, Some(&quant::to_u8(img)), None, &icc, &block),
                PngDepth::Sixteen => png_out::encode_png(w, h, depth, None, Some(&quant::to_u16(img)), &icc, &block),
            }
        }
        Format::Jpeg { quality, chroma, progressive } => {
            check_quality(quality)?;
            let block = exif::encode_block(&exif::exif_data(meta, false, space));
            jpeg_out::encode_jpeg(w, h, &quant::to_u8(img), quality, chroma, progressive, &icc, &block)
        }
        Format::Webp { quality } => {
            check_quality(quality)?;
            let block = exif::encode_block(&exif::exif_data(meta, false, space));
            webp_out::encode_webp(w, h, &quant::to_u8(img), quality, &icc, &block)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exif::tests::parse;
    use std::io::Cursor;

    fn gradient(w: u32, h: u32) -> ImageBuf {
        let data = (0..w * h * 3).map(|i| ((i % 251) as f32 / 250.0).min(1.0)).collect();
        ImageBuf::new(w, h, data).unwrap()
    }

    fn meta_with_gps() -> ExportMeta {
        ExportMeta {
            make: "Canon".into(),
            model: "EOS R6".into(),
            iso: 100.0,
            shutter_s: 0.0125,
            aperture: 2.8,
            focal_length_mm: 50.0,
            capture_time_unix: Some(1_599_970_874),
            gps: Some(Gps { latitude: [10.0, 46.0, 30.5], latitude_ref: 'N', longitude: [106.0, 41.0, 59.25], longitude_ref: 'E', altitude: 12.34 }),
        }
    }

    fn opts(format: Format) -> ExportOptions {
        ExportOptions { format, color_space: ColorSpace::Srgb }
    }

    /// Lấy khối EXIF (TIFF) từ tệp PNG (chunk eXIf).
    fn png_exif(b: &[u8]) -> Option<Vec<u8>> {
        let mut pos = 8;
        while pos + 8 <= b.len() {
            let len = u32::from_be_bytes([b[pos], b[pos + 1], b[pos + 2], b[pos + 3]]) as usize;
            if &b[pos + 4..pos + 8] == b"eXIf" {
                return Some(b[pos + 8..pos + 8 + len].to_vec());
            }
            pos += 12 + len;
        }
        None
    }

    fn png_chunk(b: &[u8], name: &[u8; 4]) -> bool {
        let mut pos = 8;
        while pos + 8 <= b.len() {
            let len = u32::from_be_bytes([b[pos], b[pos + 1], b[pos + 2], b[pos + 3]]) as usize;
            if &b[pos + 4..pos + 8] == name {
                return true;
            }
            pos += 12 + len;
        }
        false
    }

    /// Lấy khối EXIF từ JPEG (APP1 "Exif\0\0") và đếm APP2 ICC.
    fn jpeg_segments(b: &[u8]) -> (Option<Vec<u8>>, usize) {
        assert_eq!(&b[0..2], &[0xFF, 0xD8]);
        let (mut pos, mut exif, mut icc) = (2, None, 0);
        while pos + 4 <= b.len() && b[pos] == 0xFF {
            let marker = b[pos + 1];
            if marker == 0xDA {
                break;
            }
            let len = u16::from_be_bytes([b[pos + 2], b[pos + 3]]) as usize;
            let payload = &b[pos + 4..pos + 2 + len];
            if marker == 0xE1 && payload.starts_with(b"Exif\0\0") {
                exif = Some(payload[6..].to_vec());
            }
            if marker == 0xE2 && payload.starts_with(b"ICC_PROFILE\0") {
                icc += 1;
            }
            pos += 2 + len;
        }
        (exif, icc)
    }

    /// Lấy chunk EXIF và ICCP từ WebP mở rộng.
    fn webp_chunks(b: &[u8]) -> (Option<Vec<u8>>, bool) {
        let (mut pos, mut exif, mut icc) = (12, None, false);
        while pos + 8 <= b.len() {
            let size = u32::from_le_bytes([b[pos + 4], b[pos + 5], b[pos + 6], b[pos + 7]]) as usize;
            match &b[pos..pos + 4] {
                b"EXIF" => exif = Some(b[pos + 8..pos + 8 + size].to_vec()),
                b"ICCP" => icc = true,
                _ => {}
            }
            pos += 8 + size + size % 2;
        }
        (exif, icc)
    }

    #[test]
    fn tiff_decodes_back_to_the_exact_u16_samples_for_every_compression_and_bigtiff() {
        let img = gradient(37, 23);
        let expected = quant::to_u16(&img);
        for compression in [TiffCompression::None, TiffCompression::Lzw, TiffCompression::Deflate] {
            for big_tiff in [BigTiff::Never, BigTiff::Always, BigTiff::Auto] {
                let bytes = export(&img, &meta_with_gps(), &opts(Format::Tiff16 { compression, big_tiff })).unwrap();
                let mut dec = tiff::decoder::Decoder::new(Cursor::new(&bytes)).unwrap();
                assert_eq!(dec.dimensions().unwrap(), (37, 23));
                match dec.read_image().unwrap() {
                    tiff::decoder::DecodingResult::U16(v) => assert_eq!(v, expected, "{compression:?} {big_tiff:?}"),
                    other => panic!("kiểu mẫu lạ: {other:?}"),
                }
                let magic = u16::from_le_bytes([bytes[2], bytes[3]]);
                assert_eq!(magic, if big_tiff == BigTiff::Always { 43 } else { 42 }, "{compression:?} {big_tiff:?}");
            }
        }
    }

    #[test]
    fn tiff_carries_icc_and_exif_and_gps() {
        let bytes = export(&gradient(8, 8), &meta_with_gps(), &opts(Format::tiff16())).unwrap();
        let mut dec = tiff::decoder::Decoder::new(Cursor::new(&bytes)).unwrap();
        let icc = dec.get_tag_u8_vec(tiff::tags::Tag::IccProfile).unwrap();
        assert_eq!(icc, icc::icc_for(ColorSpace::Srgb).unwrap());
        assert_eq!(dec.get_tag_ascii_string(tiff::tags::Tag::Make).unwrap(), "Canon");
        assert_eq!(dec.get_tag_ascii_string(tiff::tags::Tag::Model).unwrap(), "EOS R6");
        assert!(dec.get_tag(tiff::tags::Tag::ExifDirectory).is_ok());
        let gps_ptr = dec.get_tag(tiff::tags::Tag::GpsDirectory).unwrap().into_ifd_pointer().unwrap();
        let gps_dir = dec.read_directory(gps_ptr).unwrap();
        let mut tags = dec.read_directory_tags(&gps_dir);
        assert_eq!(tags.get_tag_ascii_string(tiff::tags::Tag::from_u16_exhaustive(1)).unwrap(), "N");
        assert_eq!(tags.get_tag_ascii_string(tiff::tags::Tag::from_u16_exhaustive(3)).unwrap(), "E");
    }

    #[test]
    fn tiff_without_gps_when_source_has_none() {
        let mut m = meta_with_gps();
        m.gps = None;
        let bytes = export(&gradient(8, 8), &m, &opts(Format::tiff16())).unwrap();
        let mut dec = tiff::decoder::Decoder::new(Cursor::new(&bytes)).unwrap();
        assert!(dec.get_tag(tiff::tags::Tag::GpsDirectory).is_err());
        assert!(dec.get_tag(tiff::tags::Tag::ExifDirectory).is_ok());
    }

    #[test]
    fn png_has_icc_exif_and_never_gps_and_decodes_exactly() {
        let img = gradient(19, 11);
        for depth in [PngDepth::Eight, PngDepth::Sixteen] {
            let bytes = export(&img, &meta_with_gps(), &opts(Format::png(depth))).unwrap();
            assert!(png_chunk(&bytes, b"iCCP") && !png_chunk(&bytes, b"sRGB") && !png_chunk(&bytes, b"gAMA"));
            let (ifd0, exif, gps) = parse(&png_exif(&bytes).expect("eXIf"));
            assert_eq!(ifd0[&0x010F].2, b"Canon\0");
            assert!(exif.contains_key(&0x829A));
            assert!(gps.is_none() && !ifd0.contains_key(&0x8825), "PNG không được có GPS");
            let mut reader = png::Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
            let mut buf = vec![0; reader.output_buffer_size().unwrap()];
            let info = reader.next_frame(&mut buf).unwrap();
            assert_eq!((info.width, info.height), (19, 11));
            if depth == PngDepth::Sixteen {
                let got: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                assert_eq!(got, quant::to_u16(&img));
            } else {
                assert_eq!(buf, quant::to_u8(&img));
            }
        }
    }

    #[test]
    fn jpeg_has_icc_exif_and_never_gps() {
        let bytes = export(&gradient(40, 30), &meta_with_gps(), &opts(Format::jpeg())).unwrap();
        let (exif, icc_segments) = jpeg_segments(&bytes);
        assert_eq!(icc_segments, 1);
        let (ifd0, _, gps) = parse(&exif.expect("APP1 Exif"));
        assert_eq!(ifd0[&0x0110].2, b"EOS R6\0");
        assert!(gps.is_none() && !ifd0.contains_key(&0x8825), "JPEG không được có GPS");
        for (chroma, progressive) in [(Chroma::C444, false), (Chroma::C420, true)] {
            let b = export(&gradient(40, 30), &meta_with_gps(), &opts(Format::Jpeg { quality: 80, chroma, progressive })).unwrap();
            assert_eq!(&b[0..2], &[0xFF, 0xD8]);
            assert_eq!(&b[b.len() - 2..], &[0xFF, 0xD9]);
        }
    }

    #[test]
    fn webp_has_icc_exif_and_never_gps() {
        let bytes = export(&gradient(40, 30), &meta_with_gps(), &opts(Format::webp())).unwrap();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize, bytes.len() - 8);
        let (exif, icc) = webp_chunks(&bytes);
        assert!(icc);
        let (ifd0, _, gps) = parse(&exif.expect("EXIF"));
        assert_eq!(ifd0[&0x010F].2, b"Canon\0");
        assert!(gps.is_none() && !ifd0.contains_key(&0x8825), "WebP không được có GPS");
    }

    #[test]
    fn exif_blob_of_non_tiff_formats_equals_the_no_gps_block() {
        let expected = exif::encode_block(&exif::exif_data(&meta_with_gps(), false, ColorSpace::Srgb));
        let png = export(&gradient(8, 8), &meta_with_gps(), &opts(Format::png(PngDepth::Eight))).unwrap();
        assert_eq!(png_exif(&png).unwrap(), expected);
        // khối không có GPS vẫn đọc lại được bằng trình đọc của test
        let (_, _, gps) = parse(&expected);
        assert!(gps.is_none());
    }

    #[test]
    fn check_size_limits_and_codes() {
        let webp = Format::webp();
        assert!(check_size(&webp, 16383, 16383).is_ok());
        let e = check_size(&webp, 16384, 100).unwrap_err();
        assert_eq!(e.code(), "EXPORT_TOO_LARGE");
        assert!(check_size(&Format::jpeg(), 65535, 65535).is_ok());
        assert_eq!(check_size(&Format::jpeg(), 65536, 10).unwrap_err().code(), "EXPORT_TOO_LARGE");
        let never = Format::Tiff16 { compression: TiffCompression::None, big_tiff: BigTiff::Never };
        let auto = Format::tiff16();
        // 27000 × 27000 × 6 = 4,374 GB > 2^32 = 4,295 GB; 26000 × 26000 × 6 = 4,056 GB (cộng 1 MiB) vẫn dưới 2^32
        assert_eq!(check_size(&never, 27000, 27000).unwrap_err().code(), "EXPORT_TOO_LARGE");
        assert!(check_size(&never, 26000, 26000).is_ok());
        assert!(check_size(&auto, 27000, 27000).is_ok());
        assert!(check_size(&Format::png(PngDepth::Sixteen), 60000, 60000).is_ok());
        assert!(matches!(check_size(&webp, 0, 5), Err(ExportError::InvalidImage)));
        assert_eq!(ExportError::InvalidImage.code(), "EXPORT_FAILED");
        assert_eq!(ExportError::InvalidOptions("x".into()).code(), "EXPORT_FAILED");
    }

    #[test]
    fn export_rejects_bad_images_and_bad_options() {
        let m = ExportMeta::default();
        let o = opts(Format::jpeg());
        assert_eq!(export(&ImageBuf { width: 0, height: 0, data: vec![] }, &m, &o), Err(ExportError::InvalidImage));
        assert_eq!(export(&ImageBuf { width: 2, height: 2, data: vec![0.0; 5] }, &m, &o), Err(ExportError::InvalidImage));
        let mut nan = gradient(4, 4);
        nan.data[3] = f32::NAN;
        assert_eq!(export(&nan, &m, &o), Err(ExportError::InvalidImage));
        for q in [0u8, 101] {
            assert!(matches!(export(&gradient(4, 4), &m, &opts(Format::Jpeg { quality: q, chroma: Chroma::C444, progressive: false })), Err(ExportError::InvalidOptions(_))));
            assert!(matches!(export(&gradient(4, 4), &m, &opts(Format::Webp { quality: q })), Err(ExportError::InvalidOptions(_))));
        }
    }

    #[test]
    fn out_of_range_values_are_clamped_not_rejected() {
        let img = ImageBuf::new(2, 1, vec![-0.5, 0.5, 2.0, 0.0, 1.0, 1.5]).unwrap();
        let bytes = export(&img, &ExportMeta::default(), &opts(Format::png(PngDepth::Sixteen))).unwrap();
        let mut reader = png::Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut buf).unwrap();
        let got: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        assert_eq!(got, vec![0, 32768, 65535, 0, 65535, 65535]);
    }

    fn all_formats() -> Vec<Format> {
        vec![Format::tiff16(), Format::png(PngDepth::Eight), Format::png(PngDepth::Sixteen), Format::jpeg(), Format::webp()]
    }

    #[test]
    fn eight_bit_formats_reject_prophoto_and_rec2020_with_the_colorspace_error_code() {
        for format in [Format::png(PngDepth::Eight), Format::jpeg(), Format::webp()] {
            for space in [ColorSpace::ProPhoto, ColorSpace::Rec2020] {
                let e = export(&gradient(8, 8), &ExportMeta::default(), &ExportOptions { format, color_space: space }).unwrap_err();
                assert!(matches!(e, ExportError::InvalidColorSpace(_)), "{format:?} {space:?}: {e:?}");
                assert_eq!(e.code(), "EXPORT_INVALID_COLORSPACE");
                assert_eq!(check_color_space(&format, space), Err(e));
            }
            for space in [ColorSpace::Srgb, ColorSpace::DisplayP3, ColorSpace::AdobeRgb] {
                assert!(check_color_space(&format, space).is_ok());
                assert!(export(&gradient(8, 8), &ExportMeta::default(), &ExportOptions { format, color_space: space }).is_ok(), "{format:?} {space:?}");
            }
        }
        for format in [Format::tiff16(), Format::png(PngDepth::Sixteen)] {
            for space in ColorSpace::ALL {
                assert!(check_color_space(&format, space).is_ok());
            }
        }
    }

    #[test]
    fn sixteen_bit_formats_embed_the_icc_of_every_space() {
        for space in ColorSpace::ALL {
            let want = icc::icc_for(space).unwrap();
            let tif = export(&gradient(8, 8), &ExportMeta::default(), &ExportOptions { format: Format::tiff16(), color_space: space }).unwrap();
            let mut dec = tiff::decoder::Decoder::new(Cursor::new(&tif)).unwrap();
            assert_eq!(dec.get_tag_u8_vec(tiff::tags::Tag::IccProfile).unwrap(), want, "TIFF {}", space.name());
            let png = export(&gradient(8, 8), &ExportMeta::default(), &ExportOptions { format: Format::png(PngDepth::Sixteen), color_space: space }).unwrap();
            let reader = png::Decoder::new(Cursor::new(&png)).read_info().unwrap();
            assert_eq!(reader.info().icc_profile.as_deref(), Some(want.as_slice()), "PNG-16 {}", space.name());
        }
    }

    #[test]
    fn every_allowed_format_embeds_its_destination_icc_and_exif_colorspace() {
        for space in ColorSpace::ALL {
            let want = icc::icc_for(space).unwrap();
            let want_cs: u16 = if space == ColorSpace::Srgb { 1 } else { 0xFFFF };
            for format in all_formats() {
                if check_color_space(&format, space).is_err() {
                    continue;
                }
                let bytes = export(&gradient(16, 16), &meta_with_gps(), &ExportOptions { format, color_space: space }).unwrap();
                let (exif_block, icc_bytes): (Option<Vec<u8>>, Option<Vec<u8>>) = match format {
                    Format::Png { .. } => {
                        let r = png::Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
                        (png_exif(&bytes), r.info().icc_profile.as_deref().map(|v| v.to_vec()))
                    }
                    Format::Jpeg { .. } => (jpeg_segments(&bytes).0, None),
                    Format::Webp { .. } => (webp_chunks(&bytes).0, None),
                    Format::Tiff16 { .. } => (None, None),
                };
                if let Some(b) = exif_block {
                    let (_, exif, _) = parse(&b);
                    assert_eq!(u16::from_le_bytes([exif[&0xA001].2[0], exif[&0xA001].2[1]]), want_cs, "{format:?} {space:?}");
                }
                if let Some(i) = icc_bytes {
                    assert_eq!(i, want, "{format:?} {space:?}");
                }
            }
        }
    }
}
