//! JPEG (spec GĐ1d mục 3.6): ICC (APP2) và EXIF (APP1), 4:4:4 hoặc 4:2:0, progressive tùy chọn.
use crate::{Chroma, ExportError};
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};

pub(crate) fn encode_jpeg(w: u32, h: u32, rgb8: &[u8], quality: u8, chroma: Chroma, progressive: bool, icc: &[u8], exif_block: &[u8]) -> Result<Vec<u8>, ExportError> {
    let err = |e: jpeg_encoder::EncodingError| ExportError::Encode(format!("JPEG: {e}"));
    let mut out = Vec::new();
    {
        let mut enc = Encoder::new(&mut out, quality);
        enc.set_sampling_factor(match chroma {
            Chroma::C444 => SamplingFactor::F_1_1,
            Chroma::C420 => SamplingFactor::F_2_2,
        });
        enc.set_progressive(progressive);
        enc.add_icc_profile(icc).map_err(err)?;
        let mut app1 = b"Exif\0\0".to_vec();
        app1.extend_from_slice(exif_block);
        enc.add_app_segment(1, app1).map_err(err)?;
        enc.encode(rgb8, w as u16, h as u16, ColorType::Rgb).map_err(err)?;
    }
    Ok(out)
}
