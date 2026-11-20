//! PNG 8 hoặc 16-bit RGB với iCCP và eXIf (spec GĐ1d mục 3.6).
use crate::{ExportError, PngDepth};
use std::borrow::Cow;

pub(crate) fn encode_png(w: u32, h: u32, depth: PngDepth, samples8: Option<&[u8]>, samples16: Option<&[u16]>, icc: &[u8], exif_block: &[u8]) -> Result<Vec<u8>, ExportError> {
    let err = |e: png::EncodingError| ExportError::Encode(format!("PNG: {e}"));
    let mut info = png::Info::with_size(w, h);
    info.color_type = png::ColorType::Rgb;
    info.bit_depth = match depth {
        PngDepth::Eight => png::BitDepth::Eight,
        PngDepth::Sixteen => png::BitDepth::Sixteen,
    };
    info.icc_profile = Some(Cow::Borrowed(icc));
    let mut out = Vec::new();
    {
        let enc = png::Encoder::with_info(&mut out, info).map_err(err)?;
        let mut writer = enc.write_header().map_err(err)?;
        writer.write_chunk(png::chunk::eXIf, exif_block).map_err(err)?;
        match depth {
            PngDepth::Eight => writer.write_image_data(samples8.expect("mẫu 8-bit")).map_err(err)?,
            PngDepth::Sixteen => {
                let be: Vec<u8> = samples16.expect("mẫu 16-bit").iter().flat_map(|v| v.to_be_bytes()).collect();
                writer.write_image_data(&be).map_err(err)?;
            }
        }
        writer.finish().map_err(err)?;
    }
    Ok(out)
}
