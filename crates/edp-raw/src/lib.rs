//! `edp-raw`: giải mã RAW bằng LibRaw (qua lớp keo C++, link động; ADR-004) thành ảnh tuyến tính Rec.2020 f32 (ADR-005)
//! cùng metadata. Tham số giải mã cố định, giống S-1 (spec GĐ1c mục 3.2), trừ chế độ vùng cháy (spec GĐ1c2 mục 3.1): `Clip` kẹp ở 1,0
//! như (c); `Rebuild(n)` dùng chế độ rebuild n của LibRaw rồi chia lại hệ số để vùng không cháy giữ độ sáng như `Clip`, giá trị ra có thể
//! lớn hơn 1,0 (tới `highlight_gain`).
//! Chỉ hỗ trợ Windows (mở tệp bằng đường dẫn rộng để đọc được tên tệp Unicode).
#[cfg(not(windows))]
compile_error!("edp-raw hiện chỉ hỗ trợ Windows (đường dẫn rộng cho tên tệp Unicode); thêm đường dẫn UTF-8 khi cần Linux");

mod ffi;
mod isolated;

use edp_core::ImageBuf;
use serde::{Deserialize, Serialize};
use std::ffi::CStr;
use std::os::raw::c_char;
use std::path::{Path, PathBuf};
use std::str::FromStr;

pub use isolated::{decode_isolated, decode_isolated_cancellable, run_supervised, Isolated, Limits, Supervised, SupervisedError};

/// Mức rebuild của LibRaw: 3 đến 9 (spec GĐ1c2 mục 3.1). Không tạo được giá trị ngoài khoảng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebuildLevel(u8);

impl RebuildLevel {
    pub fn new(n: u8) -> Option<Self> {
        if (3..=9).contains(&n) {
            Some(RebuildLevel(n))
        } else {
            None
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

/// Chế độ vùng cháy khi giải mã.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightMode {
    /// Kẹp ở 1,0 (như (c)).
    Clip,
    /// Rebuild n của LibRaw rồi chia lại hệ số; giá trị ra có thể vượt 1,0.
    Rebuild(RebuildLevel),
}

impl HighlightMode {
    /// `Rebuild(n)` nếu n trong 3..=9.
    pub fn rebuild(n: u8) -> Option<Self> {
        RebuildLevel::new(n).map(HighlightMode::Rebuild)
    }

    /// Tên dùng trong `RawInfo`, `decode_params` và đối số CLI: `clip` hoặc `rebuild3` đến `rebuild9`.
    pub fn name(self) -> String {
        match self {
            HighlightMode::Clip => "clip".to_string(),
            HighlightMode::Rebuild(l) => format!("rebuild{}", l.get()),
        }
    }

    fn libraw_value(self) -> i32 {
        match self {
            HighlightMode::Clip => 0,
            HighlightMode::Rebuild(l) => l.get() as i32,
        }
    }
}

impl std::fmt::Display for HighlightMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

impl FromStr for HighlightMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        if s == "clip" {
            return Ok(HighlightMode::Clip);
        }
        if let Some(n) = s.strip_prefix("rebuild").and_then(|d| d.parse::<u8>().ok()) {
            if let Some(m) = HighlightMode::rebuild(n) {
                return Ok(m);
            }
        }
        Err(format!("chế độ vùng cháy không hợp lệ: {s:?} (dùng clip hoặc rebuild3 đến rebuild9)"))
    }
}

/// Hệ số chia lại: `max(R, G, B) / min(R, G, B)` của hệ số cân bằng trắng của máy (f32) ở chế độ rebuild, 1 ở chế độ `Clip`
/// (spec GĐ1c2 mục 3.2). `None` nếu hệ số không hợp lệ (không dương hoặc không hữu hạn).
pub fn highlight_gain(cam_mul: [f32; 4], mode: HighlightMode) -> Option<f32> {
    match mode {
        HighlightMode::Clip => Some(1.0),
        HighlightMode::Rebuild(_) => {
            let m = [cam_mul[0], cam_mul[1], cam_mul[2]];
            if !m.iter().all(|x| x.is_finite() && *x > 0.0) {
                return None;
            }
            let lo = m.iter().cloned().fold(f32::INFINITY, f32::min);
            let hi = m.iter().cloned().fold(0.0f32, f32::max);
            Some(hi / lo)
        }
    }
}

/// Chuỗi tham số giải mã ghi vào `RawInfo.decode_params`, để biết ảnh nào cần giải mã lại khi đổi chế độ.
pub fn decode_params(mode: HighlightMode) -> String {
    format!("wb=camera;bps=16;color=rec2020;gamma=linear;demosaic=ahd;highlight={};flip=file", mode.name())
}

/// Tùy chọn giải mã. Mặc định là `Rebuild(7)` (chủ dự án chọn bằng mắt ở gói ảnh GĐ1c2, bật cho mọi ảnh vào); truyền `Clip` rõ ràng để giữ kết quả như (c).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct DecodeOptions {
    pub highlight: HighlightMode,
}

impl Default for DecodeOptions {
    fn default() -> Self {
        DecodeOptions { highlight: HighlightMode::rebuild(7).expect("mức rebuild hợp lệ") }
    }
}

impl DecodeOptions {
    pub fn with_highlight(mut self, highlight: HighlightMode) -> Self {
        self.highlight = highlight;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gps {
    /// độ, phút, giây
    pub latitude: [f32; 3],
    pub latitude_ref: char,
    pub longitude: [f32; 3],
    pub longitude_ref: char,
    pub altitude: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawInfo {
    pub make: String,
    pub model: String,
    pub iso: f32,
    pub shutter_s: f32,
    pub aperture: f32,
    pub focal_length_mm: f32,
    /// giây Unix; `None` nếu tệp không có
    pub capture_time_unix: Option<i64>,
    pub gps: Option<Gps>,
    /// kích thước ảnh đầu ra, sau khi xoay
    pub width: u32,
    pub height: u32,
    /// `sizes.flip` của LibRaw: hướng của tệp, đã áp một lần khi giải mã
    pub orientation_flip: i32,
    /// hệ số cân bằng trắng của máy (4 kênh)
    pub wb_camera_mul: [f32; 4],
    pub black_level: u32,
    pub white_level_data_max: u32,
    pub white_level_max: u32,
    /// `cam_xyz` của LibRaw (4×3), giữ nguyên như LibRaw báo
    pub cam_xyz: [[f32; 3]; 4],
    /// tên hàm unpack của LibRaw
    pub decoder: String,
    pub libraw_version: String,
    /// tỷ lệ pixel có ít nhất một kênh bằng 65535 trong ảnh 16-bit của LibRaw (cùng định nghĩa S-1). Ở chế độ rebuild đây là độ chạm
    /// trần của bộ đệm LibRaw, không phải độ cháy theo nghĩa kẹp.
    pub saturated_fraction: f64,
    pub decode_params: String,
    /// `clip` hoặc `rebuild3` đến `rebuild9`
    pub highlight_mode: String,
    /// hệ số đã nhân vào ảnh ra (1 ở chế độ `clip`)
    pub highlight_gain: f32,
}

pub struct Decoded {
    /// tuyến tính Rec.2020, f32; trong [0, 1] ở chế độ `Clip`, có thể tới `highlight_gain` ở chế độ rebuild
    pub image: ImageBuf,
    pub info: RawInfo,
}

/// Lỗi giải mã. `code()` là mã của API (kiến trúc mục 7).
#[derive(Debug)]
pub enum RawError {
    /// RAW_UNSUPPORTED: không đọc được (định dạng chưa hỗ trợ, tệp hỏng, không phải RAW), kèm hãng và model nếu đọc được (FR-007).
    Unsupported { make: Option<String>, model: Option<String>, detail: String },
    /// RAW_DECODE_LIMIT: vượt thời gian hoặc bộ nhớ.
    Limit { detail: String },
    /// Lỗi đọc tệp (không tồn tại, không có quyền…), không phải mã của API.
    Io(std::io::Error),
    /// RAW_CANCELLED: nơi gọi đặt cờ hủy của `decode_isolated_cancellable`; tiến trình con đã bị kill. Không phải lỗi của người dùng (GĐ1d5b).
    Cancelled,
}

impl RawError {
    pub fn code(&self) -> Option<&'static str> {
        match self {
            RawError::Unsupported { .. } => Some("RAW_UNSUPPORTED"),
            RawError::Limit { .. } => Some("RAW_DECODE_LIMIT"),
            RawError::Io(_) => None,
            RawError::Cancelled => Some("RAW_CANCELLED"),
        }
    }
}

impl std::fmt::Display for RawError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RawError::Unsupported { make, model, detail } => {
                write!(f, "RAW_UNSUPPORTED ({} {}): {detail}", make.as_deref().unwrap_or("?"), model.as_deref().unwrap_or("?"))
            }
            RawError::Limit { detail } => write!(f, "RAW_DECODE_LIMIT: {detail}"),
            RawError::Io(e) => write!(f, "lỗi đọc tệp: {e}"),
            RawError::Cancelled => write!(f, "RAW_CANCELLED"),
        }
    }
}

impl std::error::Error for RawError {}

/// Dạng JSON của lỗi mà CLI in ra stderr và `decode_isolated` đọc lại.
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorReport {
    /// "RAW_UNSUPPORTED", "RAW_DECODE_LIMIT" hoặc "IO"
    pub code: String,
    pub make: Option<String>,
    pub model: Option<String>,
    pub detail: String,
}

impl RawError {
    pub fn to_report(&self) -> ErrorReport {
        match self {
            RawError::Unsupported { make, model, detail } => ErrorReport {
                code: "RAW_UNSUPPORTED".into(),
                make: make.clone(),
                model: model.clone(),
                detail: detail.clone(),
            },
            RawError::Limit { detail } => ErrorReport { code: "RAW_DECODE_LIMIT".into(), make: None, model: None, detail: detail.clone() },
            RawError::Io(e) => ErrorReport { code: "IO".into(), make: None, model: None, detail: e.to_string() },
            RawError::Cancelled => ErrorReport { code: "RAW_CANCELLED".into(), make: None, model: None, detail: "bị hủy".into() },
        }
    }

    pub fn from_report(r: ErrorReport) -> RawError {
        match r.code.as_str() {
            "RAW_UNSUPPORTED" => RawError::Unsupported { make: r.make, model: r.model, detail: r.detail },
            "RAW_DECODE_LIMIT" => RawError::Limit { detail: r.detail },
            "RAW_CANCELLED" => RawError::Cancelled,
            _ => RawError::Io(std::io::Error::new(std::io::ErrorKind::Other, r.detail)),
        }
    }
}

fn cstr(buf: &[c_char]) -> String {
    let bytes: Vec<u8> = buf.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).trim().to_string()
}

fn non_empty(s: String) -> Option<String> {
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Phiên bản LibRaw đang link (ví dụ "0.22.3").
pub fn libraw_version() -> String {
    unsafe { CStr::from_ptr(ffi::edp_libraw_version()) }.to_string_lossy().into_owned()
}

/// Mã lỗi LibRaw thuộc nhóm giới hạn tài nguyên (libraw_const.h): `LIBRAW_UNSUFFICIENT_MEMORY` (-100007), `LIBRAW_TOO_BIG` (-100012)
/// và `LIBRAW_MEMPOOL_OVERFLOW` (-100013, LibRaw trả khi cấp phát thất bại dưới giới hạn bộ nhớ). Ánh xạ sang RAW_DECODE_LIMIT.
fn is_limit_error(status: i32) -> bool {
    matches!(status, -100007 | -100012 | -100013)
}

struct OutGuard(Box<ffi::EdpOut>);

impl Drop for OutGuard {
    fn drop(&mut self) {
        unsafe { ffi::edp_free(&mut *self.0) };
    }
}

/// Giải mã một tệp RAW trong tiến trình hiện tại. Tham số cố định theo spec GĐ1c mục 3.2; chế độ vùng cháy theo `options`.
pub fn decode_file(path: &Path, options: &DecodeOptions) -> Result<Decoded, RawError> {
    use std::os::windows::ffi::OsStrExt;
    // lỗi đọc tệp (không tồn tại, không quyền) trả riêng, không lẫn với RAW_UNSUPPORTED
    std::fs::metadata(path).map_err(RawError::Io)?;
    assert_eq!(unsafe { ffi::edp_out_size() }, std::mem::size_of::<ffi::EdpOut>(), "EdpOut của Rust lệch lớp keo C++");
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY: EdpOut chỉ gồm số, mảng và con trỏ thô; mọi bit 0 hợp lệ. edp_decode_file tự memset rồi điền.
    let mut out = OutGuard(Box::new(unsafe { std::mem::zeroed() }));
    unsafe { ffi::edp_decode_file(wide.as_ptr(), options.highlight.libraw_value(), &mut *out.0) };
    let o = &*out.0;
    if o.status != 0 {
        let detail = format!("{} (LibRaw {}, bước {})", cstr(&o.error), o.status, o.stage);
        if is_limit_error(o.status) {
            return Err(RawError::Limit { detail });
        }
        return Err(RawError::Unsupported { make: non_empty(cstr(&o.make)), model: non_empty(cstr(&o.model)), detail });
    }
    let (w, h) = (o.width as usize, o.height as usize);
    let unexpected = |what: &str| RawError::Unsupported {
        make: non_empty(cstr(&o.make)),
        model: non_empty(cstr(&o.model)),
        detail: format!("ảnh LibRaw trả về không như dự kiến: {what}"),
    };
    if o.colors != 3 || o.bits != 16 || o.data.is_null() || o.data_size != w * h * 3 * 2 {
        return Err(unexpected(&format!("colors={}, bits={}, data_size={}, {}x{}", o.colors, o.bits, o.data_size, w, h)));
    }
    let gain = highlight_gain(o.cam_mul, options.highlight).ok_or_else(|| unexpected(&format!("hệ số cân bằng trắng không hợp lệ {:?}", o.cam_mul)))?;
    // SAFETY: data trỏ vào bộ nhớ LibRaw giữ đến edp_free, dài data_size byte (đã kiểm ở trên).
    let bytes = unsafe { std::slice::from_raw_parts(o.data, o.data_size) };
    let mut data = Vec::with_capacity(w * h * 3);
    let mut saturated = 0u64;
    for px in bytes.chunks_exact(6) {
        let v = [u16::from_le_bytes([px[0], px[1]]), u16::from_le_bytes([px[2], px[3]]), u16::from_le_bytes([px[4], px[5]])];
        if v.iter().any(|&c| c == 65535) {
            saturated += 1;
        }
        for c in v {
            // thứ tự cố định (chia rồi nhân) để giống từng bit với tham chiếu rawpy (spec GĐ1c2 mục 3.2)
            data.push(c as f32 / 65535.0 * gain);
        }
    }
    let image = ImageBuf::new(w as u32, h as u32, data).map_err(|e| unexpected(&e))?;
    let gps = if o.gps_present != 0 {
        Some(Gps {
            latitude: o.gps_latitude,
            latitude_ref: char::from_u32(o.gps_latref as u32).unwrap_or('?'),
            longitude: o.gps_longitude,
            longitude_ref: char::from_u32(o.gps_longref as u32).unwrap_or('?'),
            altitude: o.gps_altitude,
        })
    } else {
        None
    };
    let info = RawInfo {
        make: cstr(&o.make),
        model: cstr(&o.model),
        iso: o.iso,
        shutter_s: o.shutter,
        aperture: o.aperture,
        focal_length_mm: o.focal_len,
        capture_time_unix: if o.timestamp > 0 { Some(o.timestamp) } else { None },
        gps,
        width: w as u32,
        height: h as u32,
        orientation_flip: o.flip,
        wb_camera_mul: o.cam_mul,
        black_level: o.black,
        white_level_data_max: o.data_maximum,
        white_level_max: o.maximum,
        cam_xyz: o.cam_xyz,
        decoder: cstr(&o.decoder),
        libraw_version: libraw_version(),
        saturated_fraction: saturated as f64 / (w * h) as f64,
        decode_params: decode_params(options.highlight),
        highlight_mode: options.highlight.name(),
        highlight_gain: gain,
    };
    Ok(Decoded { image, info })
}

/// Ghi `<stem>.f32` (RGB f32 little-endian xen kẽ) và `<stem>.json` (`RawInfo`, có `width`, `height`) vào `out_dir`,
/// cùng định dạng cầu nối Python `tools/raw-bridge/raw_to_f32.py`. Trả (đường dẫn .f32, đường dẫn .json).
pub fn write_decoded(out_dir: &Path, stem: &str, d: &Decoded) -> std::io::Result<(PathBuf, PathBuf)> {
    std::fs::create_dir_all(out_dir)?;
    let f32_path = out_dir.join(format!("{stem}.f32"));
    let json_path = out_dir.join(format!("{stem}.json"));
    std::fs::write(&f32_path, bytemuck::cast_slice::<f32, u8>(&d.image.data))?;
    let json = serde_json::to_string(&d.info).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    std::fs::write(&json_path, json)?;
    Ok((f32_path, json_path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebuild_level_accepts_only_3_to_9() {
        for n in 0..=255u8 {
            assert_eq!(RebuildLevel::new(n).is_some(), (3..=9).contains(&n), "n={n}");
        }
        assert_eq!(HighlightMode::rebuild(9).unwrap().name(), "rebuild9");
        assert!(HighlightMode::rebuild(2).is_none() && HighlightMode::rebuild(10).is_none());
    }

    #[test]
    fn highlight_mode_parses_and_prints_round_trip() {
        assert_eq!("clip".parse::<HighlightMode>().unwrap(), HighlightMode::Clip);
        for n in 3..=9u8 {
            let m = HighlightMode::rebuild(n).unwrap();
            assert_eq!(m.to_string().parse::<HighlightMode>().unwrap(), m);
        }
        for bad in ["", "Clip", "rebuild", "rebuild2", "rebuild10", "rebuild3x", "unclip", "blend"] {
            assert!(bad.parse::<HighlightMode>().is_err(), "{bad:?} phải bị từ chối");
        }
    }

    #[test]
    fn gain_is_one_for_clip_and_max_over_min_for_rebuild() {
        let cam = [1805.0, 1024.0, 1689.0, 1024.0];
        assert_eq!(highlight_gain(cam, HighlightMode::Clip), Some(1.0));
        assert_eq!(highlight_gain(cam, HighlightMode::rebuild(9).unwrap()), Some(1805.0 / 1024.0));
        // kênh G2 (chỉ số 3) không tham gia
        assert_eq!(highlight_gain([2.0, 1.0, 1.5, 9.0], HighlightMode::rebuild(5).unwrap()), Some(2.0));
        for bad in [[0.0, 1.0, 1.0, 1.0], [1.0, -1.0, 1.0, 1.0], [f32::NAN, 1.0, 1.0, 1.0], [f32::INFINITY, 1.0, 1.0, 1.0]] {
            assert_eq!(highlight_gain(bad, HighlightMode::rebuild(5).unwrap()), None, "{bad:?}");
        }
    }

    #[test]
    fn decode_params_names_the_mode_and_default_is_the_chosen_rebuild() {
        assert!(decode_params(HighlightMode::Clip).contains("highlight=clip"));
        assert!(decode_params(HighlightMode::rebuild(7).unwrap()).contains("highlight=rebuild7"));
        assert_eq!(DecodeOptions::default().highlight, HighlightMode::rebuild(7).unwrap());
        assert_eq!(DecodeOptions::default().with_highlight(HighlightMode::rebuild(3).unwrap()).highlight.name(), "rebuild3");
    }
}
