//! EXIF tối thiểu và quy tắc GPS (spec GĐ1d mục 3.5). Số thẻ theo đặc tả EXIF của CIPA DC-008; kiểm lại bằng trình đọc độc lập ở `tools/export/verify_export.py`.
//! Không ghi số seri máy, tên chủ sở hữu, tên ống kính, MakerNote hay IPTC.
use crate::{ExportMeta, Gps};
use edp_core::OutputSpace;

pub(crate) const TYPE_BYTE: u16 = 1;
pub(crate) const TYPE_ASCII: u16 = 2;
pub(crate) const TYPE_SHORT: u16 = 3;
pub(crate) const TYPE_LONG: u16 = 4;
pub(crate) const TYPE_RATIONAL: u16 = 5;
pub(crate) const TYPE_UNDEFINED: u16 = 7;

pub(crate) const TAG_EXIF_IFD: u16 = 0x8769;
pub(crate) const TAG_GPS_IFD: u16 = 0x8825;

/// Một thẻ: loại TIFF (1 BYTE, 2 ASCII, 3 SHORT, 4 LONG, 5 RATIONAL, 7 UNDEFINED), số phần tử và byte little-endian.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Field {
    pub tag: u16,
    pub ty: u16,
    pub count: u32,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ExifData {
    /// Make, Model, Orientation (không gồm hai con trỏ thư mục con).
    pub ifd0: Vec<Field>,
    pub exif: Vec<Field>,
    pub gps: Option<Vec<Field>>,
}

fn ascii(tag: u16, s: &str) -> Field {
    let mut bytes: Vec<u8> = s.chars().map(|c| if c.is_ascii() && c != '\0' { c as u8 } else { b'?' }).collect();
    bytes.push(0);
    Field { tag, ty: TYPE_ASCII, count: bytes.len() as u32, bytes }
}

fn short(tag: u16, v: u16) -> Field {
    Field { tag, ty: TYPE_SHORT, count: 1, bytes: v.to_le_bytes().to_vec() }
}

fn rationals(tag: u16, rs: &[(u32, u32)]) -> Field {
    let mut bytes = Vec::with_capacity(rs.len() * 8);
    for (n, d) in rs {
        bytes.extend_from_slice(&n.to_le_bytes());
        bytes.extend_from_slice(&d.to_le_bytes());
    }
    Field { tag, ty: TYPE_RATIONAL, count: rs.len() as u32, bytes }
}

fn bytes_field(tag: u16, ty: u16, b: &[u8]) -> Field {
    Field { tag, ty, count: b.len() as u32, bytes: b.to_vec() }
}

/// Thời gian phơi sáng: dưới 1 giây thì 1/round(1/s), ngược lại round(s·10)/10.
pub(crate) fn exposure_rational(s: f32) -> (u32, u32) {
    if s < 1.0 {
        (1, ((1.0 / s as f64).round() as u32).max(1))
    } else {
        ((s as f64 * 10.0).round() as u32, 10)
    }
}

/// round(v·10)/10 (khẩu độ, tiêu cự).
pub(crate) fn tenths(v: f32) -> (u32, u32) {
    ((v as f64 * 10.0).round() as u32, 10)
}

/// Ngày giờ UTC `YYYY:MM:DD HH:MM:SS` từ giây Unix (thuật toán civil-from-days).
pub(crate) fn utc_datetime(unix: i64) -> String {
    let days = unix.div_euclid(86_400);
    let secs = unix.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}:{m:02}:{d:02} {:02}:{:02}:{:02}", secs / 3600, secs % 3600 / 60, secs % 60)
}

/// GPS hợp lệ: mọi số hữu hạn, ký tự hướng đúng, độ trong [0, 90] (vĩ) hoặc [0, 180] (kinh), phút và giây trong [0, 60).
pub(crate) fn gps_valid(g: &Gps) -> bool {
    let dms_ok = |v: &[f32; 3], max_deg: f32| {
        v.iter().all(|x| x.is_finite())
            && v[0] >= 0.0
            && v[0] <= max_deg
            && (0.0..60.0).contains(&v[1])
            && (0.0..60.0).contains(&v[2])
            && !(v[0] == max_deg && (v[1] > 0.0 || v[2] > 0.0))
    };
    matches!(g.latitude_ref, 'N' | 'S') && matches!(g.longitude_ref, 'E' | 'W') && dms_ok(&g.latitude, 90.0) && dms_ok(&g.longitude, 180.0) && g.altitude.is_finite()
}

fn dms_rationals(v: &[f32; 3]) -> [(u32, u32); 3] {
    [(v[0].round() as u32, 1), (v[1].round() as u32, 1), ((v[2] as f64 * 10_000.0).round() as u32, 10_000)]
}

fn gps_fields(g: &Gps) -> Vec<Field> {
    let alt = g.altitude as f64;
    vec![
        bytes_field(0x0000, TYPE_BYTE, &[2, 3, 0, 0]),
        ascii(0x0001, &g.latitude_ref.to_string()),
        rationals(0x0002, &dms_rationals(&g.latitude)),
        ascii(0x0003, &g.longitude_ref.to_string()),
        rationals(0x0004, &dms_rationals(&g.longitude)),
        bytes_field(0x0005, TYPE_BYTE, &[if alt < 0.0 { 1 } else { 0 }]),
        rationals(0x0006, &[((alt.abs() * 100.0).round() as u32, 100)]),
    ]
}

/// Dựng dữ liệu EXIF từ metadata và đích màu. GPS chỉ có khi `include_gps` và `meta.gps` hợp lệ (spec mục 3.5; không hợp lệ thì bỏ qua im lặng).
pub(crate) fn exif_data(meta: &ExportMeta, include_gps: bool, space: OutputSpace) -> ExifData {
    let mut ifd0 = Vec::new();
    if !meta.make.is_empty() {
        ifd0.push(ascii(0x010F, &meta.make));
    }
    if !meta.model.is_empty() {
        ifd0.push(ascii(0x0110, &meta.model));
    }
    ifd0.push(short(0x0112, 1));
    let mut exif = Vec::new();
    if meta.shutter_s.is_finite() && meta.shutter_s > 0.0 {
        exif.push(rationals(0x829A, &[exposure_rational(meta.shutter_s)]));
    }
    if meta.aperture.is_finite() && meta.aperture > 0.0 {
        exif.push(rationals(0x829D, &[tenths(meta.aperture)]));
    }
    if meta.iso.is_finite() && meta.iso >= 0.5 {
        exif.push(short(0x8827, meta.iso.round().clamp(1.0, 65535.0) as u16));
    }
    exif.push(bytes_field(0x9000, TYPE_UNDEFINED, b"0232"));
    if let Some(t) = meta.capture_time_unix {
        exif.push(ascii(0x9003, &utc_datetime(t)));
    }
    if meta.focal_length_mm.is_finite() && meta.focal_length_mm > 0.0 {
        exif.push(rationals(0x920A, &[tenths(meta.focal_length_mm)]));
    }
    // ColorSpace: 1 = sRGB; 0xFFFF = không hiệu chuẩn (đặc tả EXIF): màu thật do profile ICC nhúng mang (spec GĐ1d1b mục 3.5)
    exif.push(short(0xA001, if space == OutputSpace::Srgb { 1 } else { 0xFFFF }));
    let gps = if include_gps { meta.gps.as_ref().filter(|g| gps_valid(g)).map(gps_fields) } else { None };
    ExifData { ifd0, exif, gps }
}

/// Một thư mục IFD đứng riêng: 2 byte số thẻ, 12 byte mỗi thẻ, 4 byte con trỏ IFD kế (0), rồi dữ liệu ngoài dòng.
/// `start` là vị trí tuyệt đối (so với đầu khối TIFF) nơi thư mục được đặt; `extra` là các thẻ con trỏ LONG thêm vào (đã sắp theo thẻ).
fn ifd_bytes(fields: &[Field], extra: &[(u16, u32)], start: u32) -> Vec<u8> {
    let mut all: Vec<(u16, u16, u32, Vec<u8>)> = fields.iter().map(|f| (f.tag, f.ty, f.count, f.bytes.clone())).collect();
    for (tag, off) in extra {
        all.push((*tag, TYPE_LONG, 1, off.to_le_bytes().to_vec()));
    }
    all.sort_by_key(|f| f.0);
    let n = all.len();
    let table_len = 2 + 12 * n + 4;
    let mut table = Vec::with_capacity(table_len);
    let mut data: Vec<u8> = Vec::new();
    table.extend_from_slice(&(n as u16).to_le_bytes());
    for (tag, ty, count, bytes) in &all {
        table.extend_from_slice(&tag.to_le_bytes());
        table.extend_from_slice(&ty.to_le_bytes());
        table.extend_from_slice(&count.to_le_bytes());
        if bytes.len() <= 4 {
            let mut v = bytes.clone();
            v.resize(4, 0);
            table.extend_from_slice(&v);
        } else {
            let off = start + table_len as u32 + data.len() as u32;
            table.extend_from_slice(&off.to_le_bytes());
            data.extend_from_slice(bytes);
            if data.len() % 2 == 1 {
                data.push(0);
            }
        }
    }
    table.extend_from_slice(&0u32.to_le_bytes());
    table.extend_from_slice(&data);
    table
}

/// Khối EXIF dạng TIFF little-endian đứng riêng: `II*\0`, IFD0 tại 8, rồi Exif IFD, rồi GPS IFD (nếu có).
/// Dùng cho PNG (`eXIf`), JPEG (APP1, thêm tiền tố `Exif\0\0`) và WebP (`EXIF`).
pub(crate) fn encode_block(d: &ExifData) -> Vec<u8> {
    // độ dài IFD0 chỉ phụ thuộc số thẻ và dữ liệu, không phụ thuộc giá trị con trỏ (LONG nằm trong dòng)
    let ptrs = |exif_off: u32, gps_off: Option<u32>| -> Vec<(u16, u32)> {
        let mut v = vec![(TAG_EXIF_IFD, exif_off)];
        if let Some(g) = gps_off {
            v.push((TAG_GPS_IFD, g));
        }
        v
    };
    let len0 = ifd_bytes(&d.ifd0, &ptrs(0, d.gps.as_ref().map(|_| 0)), 8).len() as u32;
    let exif_off = 8 + len0;
    let len_exif = ifd_bytes(&d.exif, &[], exif_off).len() as u32;
    let gps_off = d.gps.as_ref().map(|_| exif_off + len_exif);
    let mut out = Vec::new();
    out.extend_from_slice(b"II*\0");
    out.extend_from_slice(&8u32.to_le_bytes());
    out.extend_from_slice(&ifd_bytes(&d.ifd0, &ptrs(exif_off, gps_off), 8));
    out.extend_from_slice(&ifd_bytes(&d.exif, &[], exif_off));
    if let (Some(g), Some(off)) = (&d.gps, gps_off) {
        out.extend_from_slice(&ifd_bytes(g, &[], off));
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// Trình đọc khối EXIF viết riêng cho test: tag → (loại, số phần tử, byte).
    pub(crate) type Ifd = BTreeMap<u16, (u16, u32, Vec<u8>)>;

    fn u16le(b: &[u8], o: usize) -> u16 {
        u16::from_le_bytes([b[o], b[o + 1]])
    }
    fn u32le(b: &[u8], o: usize) -> u32 {
        u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
    }

    pub(crate) fn read_ifd(block: &[u8], off: usize) -> Ifd {
        let n = u16le(block, off) as usize;
        let mut m = Ifd::new();
        for i in 0..n {
            let e = off + 2 + 12 * i;
            let (tag, ty, count) = (u16le(block, e), u16le(block, e + 2), u32le(block, e + 4));
            let size = match ty {
                1 | 2 | 7 => 1,
                3 => 2,
                4 => 4,
                5 => 8,
                _ => panic!("loại {ty}"),
            } * count as usize;
            let bytes = if size <= 4 { block[e + 8..e + 8 + size].to_vec() } else { let o = u32le(block, e + 8) as usize; block[o..o + size].to_vec() };
            m.insert(tag, (ty, count, bytes));
        }
        m
    }

    pub(crate) fn parse(block: &[u8]) -> (Ifd, Ifd, Option<Ifd>) {
        assert_eq!(&block[0..4], b"II*\0");
        assert_eq!(u32le(block, 4), 8);
        let ifd0 = read_ifd(block, 8);
        let exif = read_ifd(block, u32le(&ifd0[&TAG_EXIF_IFD].2, 0) as usize);
        let gps = ifd0.get(&TAG_GPS_IFD).map(|v| read_ifd(block, u32le(&v.2, 0) as usize));
        (ifd0, exif, gps)
    }

    fn rat(b: &[u8], i: usize) -> (u32, u32) {
        (u32le(b, i * 8), u32le(b, i * 8 + 4))
    }

    fn meta() -> ExportMeta {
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

    #[test]
    fn rational_rules() {
        assert_eq!(exposure_rational(0.0125), (1, 80));
        assert_eq!(exposure_rational(1.0 / 4000.0), (1, 4000));
        assert_eq!(exposure_rational(2.5), (25, 10));
        assert_eq!(exposure_rational(1.0), (10, 10));
        assert_eq!(tenths(2.8), (28, 10));
        assert_eq!(tenths(50.0), (500, 10));
    }

    #[test]
    fn utc_datetime_matches_known_instants() {
        assert_eq!(utc_datetime(0), "1970:01:01 00:00:00");
        assert_eq!(utc_datetime(1_599_970_874), "2020:09:13 04:21:14");
        assert_eq!(utc_datetime(951_782_400), "2000:02:29 00:00:00"); // năm nhuận
        assert_eq!(utc_datetime(-1), "1969:12:31 23:59:59");
    }

    #[test]
    fn block_roundtrips_with_gps() {
        let d = exif_data(&meta(), true, OutputSpace::Srgb);
        let (ifd0, exif, gps) = parse(&encode_block(&d));
        assert_eq!(ifd0[&0x010F].2, b"Canon\0");
        assert_eq!(ifd0[&0x0110].2, b"EOS R6\0");
        assert_eq!(u16le(&ifd0[&0x0112].2, 0), 1);
        assert_eq!(rat(&exif[&0x829A].2, 0), (1, 80));
        assert_eq!(rat(&exif[&0x829D].2, 0), (28, 10));
        assert_eq!(u16le(&exif[&0x8827].2, 0), 100);
        assert_eq!(exif[&0x9000].2, b"0232");
        assert_eq!(exif[&0x9003].2, b"2020:09:13 04:21:14\0");
        assert_eq!(rat(&exif[&0x920A].2, 0), (500, 10));
        assert_eq!(u16le(&exif[&0xA001].2, 0), 1);
        let gps = gps.expect("có GPS");
        assert_eq!(gps[&0x0000].2, vec![2, 3, 0, 0]);
        assert_eq!(gps[&0x0001].2, b"N\0");
        assert_eq!((rat(&gps[&0x0002].2, 0), rat(&gps[&0x0002].2, 1), rat(&gps[&0x0002].2, 2)), ((10, 1), (46, 1), (305_000, 10_000)));
        assert_eq!(gps[&0x0003].2, b"E\0");
        assert_eq!(rat(&gps[&0x0004].2, 2), (592_500, 10_000));
        assert_eq!(gps[&0x0005].2, vec![0]);
        assert_eq!(rat(&gps[&0x0006].2, 0), (1234, 100));
    }

    #[test]
    fn no_gps_when_not_allowed_or_invalid_or_absent() {
        assert!(exif_data(&meta(), false, OutputSpace::Srgb).gps.is_none());
        let (ifd0, _, gps) = parse(&encode_block(&exif_data(&meta(), false, OutputSpace::Srgb)));
        assert!(gps.is_none() && !ifd0.contains_key(&TAG_GPS_IFD));
        let mut m = meta();
        m.gps.as_mut().unwrap().latitude_ref = 'X';
        assert!(exif_data(&m, true, OutputSpace::Srgb).gps.is_none());
        m = meta();
        m.gps.as_mut().unwrap().longitude[2] = f32::NAN;
        assert!(exif_data(&m, true, OutputSpace::Srgb).gps.is_none());
        m = meta();
        m.gps.as_mut().unwrap().latitude[0] = 91.0;
        assert!(exif_data(&m, true, OutputSpace::Srgb).gps.is_none());
        m = meta();
        m.gps = None;
        assert!(exif_data(&m, true, OutputSpace::Srgb).gps.is_none());
    }

    #[test]
    fn negative_altitude_sets_below_sea_level_ref() {
        let mut m = meta();
        m.gps.as_mut().unwrap().altitude = -5.5;
        let (_, _, gps) = parse(&encode_block(&exif_data(&m, true, OutputSpace::Srgb)));
        let gps = gps.unwrap();
        assert_eq!(gps[&0x0005].2, vec![1]);
        assert_eq!(rat(&gps[&0x0006].2, 0), (550, 100));
    }

    #[test]
    fn missing_or_invalid_fields_are_omitted_and_non_ascii_is_replaced() {
        let m = ExportMeta { make: "Cänon".into(), model: String::new(), iso: 0.0, shutter_s: 0.0, aperture: f32::NAN, focal_length_mm: -1.0, capture_time_unix: None, gps: None };
        let (ifd0, exif, _) = parse(&encode_block(&exif_data(&m, true, OutputSpace::Srgb)));
        assert_eq!(ifd0[&0x010F].2, b"C?non\0");
        assert!(!ifd0.contains_key(&0x0110));
        for t in [0x829Au16, 0x829D, 0x8827, 0x9003, 0x920A] {
            assert!(!exif.contains_key(&t), "thẻ {t:#x} không được có");
        }
        assert!(exif.contains_key(&0x9000) && exif.contains_key(&0xA001));
    }

    #[test]
    fn block_never_contains_serial_owner_or_lens_tags() {
        let (ifd0, exif, gps) = parse(&encode_block(&exif_data(&meta(), true, OutputSpace::Srgb)));
        // BodySerialNumber 0xA431, CameraOwnerName 0xA430, LensModel 0xA434, LensSerialNumber 0xA435, MakerNote 0x927C, Artist 0x013B
        for t in [0xA431u16, 0xA430, 0xA434, 0xA435, 0x927C, 0x013B] {
            assert!(!ifd0.contains_key(&t) && !exif.contains_key(&t));
        }
        assert!(gps.is_some());
    }
}
