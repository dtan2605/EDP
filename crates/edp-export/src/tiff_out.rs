//! TIFF 16-bit RGB (spec GĐ1d mục 3.6): ICC, EXIF ở IFD0 và thư mục con, nén tùy chọn, BigTIFF tùy chọn.
use crate::exif::{ExifData, Field, TAG_EXIF_IFD, TAG_GPS_IFD, TYPE_UNDEFINED};
use crate::{ExportError, TiffCompression};
use std::io::{Cursor, Seek, Write};
use tiff::encoder::colortype::RGB16;
use tiff::encoder::{Compression, DeflateLevel, DirectoryEncoder, TiffEncoder, TiffKind, TiffKindBig, TiffKindStandard};
use tiff::tags::{Predictor, Tag, Type};
use tiff::{Directory, TiffResult};

fn put<W: Write + Seek, K: TiffKind>(d: &mut DirectoryEncoder<'_, W, K>, tag: u16, ty: u16, bytes: &[u8]) -> TiffResult<()> {
    let ty = Type::from_u16(ty).expect("loại TIFF hợp lệ");
    let entry = d.write_entry_bytes(ty, bytes)?;
    let mut dir = Directory::empty();
    dir.extend([(Tag::from_u16_exhaustive(tag), entry)]);
    d.extend_from(&dir);
    Ok(())
}

fn put_fields<W: Write + Seek, K: TiffKind>(d: &mut DirectoryEncoder<'_, W, K>, fields: &[Field]) -> TiffResult<()> {
    for f in fields {
        put(d, f.tag, f.ty, &f.bytes)?;
    }
    Ok(())
}

fn write_all<K: TiffKind>(mut enc: TiffEncoder<&mut Cursor<Vec<u8>>, K>, w: u32, h: u32, data: &[u16], icc: &[u8], exif: &ExifData) -> TiffResult<()> {
    let exif_off = {
        let mut d = enc.extra_directory()?;
        put_fields(&mut d, &exif.exif)?;
        d.finish_with_offsets()?
    };
    let gps_off = match &exif.gps {
        Some(g) => {
            let mut d = enc.extra_directory()?;
            put_fields(&mut d, g)?;
            Some(d.finish_with_offsets()?)
        }
        None => None,
    };
    let mut img = enc.new_image::<RGB16>(w, h)?;
    {
        let d = img.encoder();
        put(d, 34675, TYPE_UNDEFINED, icc)?; // IccProfile
        put_fields(d, &exif.ifd0)?;
        d.write_tag(Tag::from_u16_exhaustive(TAG_EXIF_IFD), exif_off.offset)?;
        if let Some(g) = gps_off {
            d.write_tag(Tag::from_u16_exhaustive(TAG_GPS_IFD), g.offset)?;
        }
    }
    img.write_data(data)
}

fn run<K: TiffKind>(mut enc: TiffEncoder<&mut Cursor<Vec<u8>>, K>, compression: TiffCompression) -> TiffResult<TiffEncoder<&mut Cursor<Vec<u8>>, K>> {
    match compression {
        TiffCompression::None => {}
        TiffCompression::Lzw => enc = enc.with_compression(Compression::Lzw).with_predictor(Predictor::Horizontal),
        TiffCompression::Deflate => enc = enc.with_compression(Compression::Deflate(DeflateLevel::default())).with_predictor(Predictor::Horizontal),
    }
    Ok(enc)
}

pub(crate) fn encode_tiff(w: u32, h: u32, data: &[u16], icc: &[u8], exif: &ExifData, compression: TiffCompression, big: bool) -> Result<Vec<u8>, ExportError> {
    let mut cur = Cursor::new(Vec::new());
    let res: TiffResult<()> = if big {
        TiffEncoder::<_, TiffKindBig>::new_big(&mut cur).and_then(|e| run(e, compression)).and_then(|e| write_all(e, w, h, data, icc, exif))
    } else {
        TiffEncoder::<_, TiffKindStandard>::new(&mut cur).and_then(|e| run(e, compression)).and_then(|e| write_all(e, w, h, data, icc, exif))
    };
    res.map_err(|e| ExportError::Encode(format!("TIFF: {e}")))?;
    Ok(cur.into_inner())
}
