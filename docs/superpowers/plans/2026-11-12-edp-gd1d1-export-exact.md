# GĐ1d1 — Xuất file chính xác (`edp-export`: TIFF 16-bit, PNG, JPEG, WebP; đích sRGB): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử trong thư mục thử `E:\tools\probe\gd1d1` (edp-export: 32 test đơn vị đạt; `tools/export/verify_export.py` đạt trên bộ tệp tổng hợp và trên bảng 24 màu của S-3; `export_demo` chạy trên 5 ảnh RAW); bạn chép đúng nguyên văn, không "cải thiện".

**Mục tiêu:** tạo crate `edp-export`: `export(ảnh sRGB đã mã hóa, metadata, tùy chọn)` ra TIFF 16-bit (nén tùy chọn, BigTIFF tùy chọn), PNG 8 và 16-bit, JPEG, WebP, nhúng ICC sRGB và EXIF tối thiểu, GPS chỉ ở TIFF; `resize_linear` (Lanczos3, không gian tuyến tính, chạy trước khi render); kiểm chứng độc lập bằng Python (Pillow, tifffile, OpenCV, scikit-image); ví dụ `export_files` và `export_demo`; chuẩn bị bộ tệp để chủ dự án thử trong Affinity 3.3.3.

**Kiến trúc:** crate mới `crates/edp-export` (chỉ native, không vào wasm, không phụ thuộc engine). Ví dụ `export_demo` nằm ở `crates/edp-engine/examples` (dev-dependency `edp-export` và `edp-analyze`). **Không đổi mã chạy của engine, `edp-core`, `edp-raw`, `edp-wasm`, `edp-analyze`.**

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`; `png` 0.18.1, `tiff` 0.11.3, `jpeg-encoder` 0.7.1, `webp` 0.3.1 (libwebp C, build bằng `gcc` của MSYS2), `moxcms` 0.9.2 (ghim đúng như `Cargo.toml` gốc); Python trong `spikes/.venv` (Pillow 12.3.0, tifffile, OpenCV 5.0.0.93, scikit-image).

**Spec:** `docs/superpowers/specs/2026-11-12-edp-gd1d1-export-exact-design.md` (đã duyệt 2026-11-12). Đọc mục 1 đến 6; mục 8 chỉ là lộ trình, **không làm** các sub-project ở mục 8.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, xuống dòng LF.
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn.
- Chạy từ thư mục `E:\Project\EDP`. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`. Python: `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"` và `spikes\.venv\Scripts\python.exe -X utf8` (OpenCV có thể in dòng `WARN ... Unknown field with tag 317` ra stderr khi đọc TIFF nén có predictor: vô hại).
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu và ảnh xuất có thể chứa người; chỉ giải mã, đếm và đo số. Bạn không mở các tệp PNG, JPEG, WebP, TIFF; chỉ chạy script thống kê số mà plan ghi. Không in thời gian chụp hay GPS của ảnh thật (script plan ghi chỉ in số kích thước và trạng thái). Không chép số seri hay mã định danh thiết bị.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là "controller đo". Không chép số từ trí nhớ.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `crates/edp-core`, `crates/edp-raw`, `crates/edp-wasm`, `crates/edp-analyze`, `crates/edp-engine/src`, `docs/specs/*`, `docs/architecture/*` (Task 4 do controller giao riêng). Chỉ sửa `Cargo.toml` gốc ở Task 1 (đúng hai chỗ) và `crates/edp-engine/Cargo.toml` ở Task 2 (một dòng); `Cargo.lock` do cargo tự cập nhật.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Trạng thái có sẵn (controller đã làm trước khi viết plan, 2026-11-12)

- GĐ2a và sửa đổi r1 đã đóng; `target\debug\edp-raw-cli.exe` đã build; `target\review\e1` có `nef/arw/cr2/cr3/r6/white .f32` và `.json` (đầu vào của `export_demo`; **thiếu thì dừng và báo**, không tự sinh lại).
- Bảng màu S-3: `spikes\out\s3\chart_srgb16.tif` (TIFF 16-bit, 600×400).
- Controller đã chạy thử toàn bộ chuỗi ở thư mục thử và có số đo tham chiếu (ghi ở từng bước "Kỳ vọng" của Task 3): kích thước tệp, ΔE2000 và PSNR của JPEG, WebP, thời gian từng bước của `export_demo`.

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 3 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | (d1) chỉ đích sRGB; Display P3, AdobeRGB, ProPhoto, Rec.2020 ở (d1b); `.cube`, Linear DNG, DNG gốc kèm XMP, ZIP cả lô, hạn 7 ngày, tên tệp, API, UI ở (d2) đến (d6) | spec mục 4 và 8 | FR-026 và FR-027 mới đạt phần đích sRGB |
| 2 | ICC sRGB do `moxcms` là ICC v4.3 (616 byte); chưa biết Affinity 3.3.3 hiểu ICC v4 | spec mục 5 điểm 1 | phép thử Affinity (tiêu chí 6) trả lời |
| 3 | "16-bit" thực chất khoảng 11 bit ở vùng sáng (ảnh render qua f16, GĐ1a) | spec mục 5 điểm 2 | không hơn mức này |
| 4 | `DateTimeOriginal` đọc `capture_time_unix` như UTC; LibRaw không cho múi giờ; chưa kiểm với tệp thật | spec mục 5 điểm 3 | giờ ghi có thể lệch múi giờ |
| 5 | JPEG 4:4:4 progressive, WebP lossy, TIFF nén (LZW, Deflate) và BigTIFF chưa thử trong Affinity; BigTIFF thật (từ 4 GiB) không thử được, chỉ `Always` trên tệp nhỏ | spec mục 5 điểm 4 | phép thử Affinity |
| 6 | Đóng gói WebP (VP8X, ICCP, EXIF) là mã tự viết, kiểm bằng Pillow (libwebp thật) và test cấu trúc | spec mục 5 điểm 5 | không |
| 7 | PNG-8, JPEG, WebP dùng dither TPDF nên lệch dưới 1,5 mức (không phải ±1) so với `x·255`; giá trị đúng 0 và 1 chính xác | spec mục 3.2 và 5 điểm 11 | không |
| 8 | JSON của `edp-raw-cli` có đối tượng `gps` toàn số 0 và ký tự hướng NUL cho tệp không có GPS (đã thấy ở GĐ1c2); `edp-export` bỏ GPS không hợp lệ nên không ghi GPS giả vào TIFF; nguyên nhân phía `edp-raw` chưa tra | spec mục 5 điểm 10 | ghi nhận, không sửa ở (d1) |
| 9 | JPEG và WebP chỉ ghi ΔE2000 và PSNR (ghi nhận, không có ngưỡng chất lượng); ảnh tổng hợp có cạnh sắc nên số xấu hơn ảnh thật | spec mục 3.8 | không phải tiêu chí chất lượng |
| 10 | Chưa nén TIFF mặc định (mặc định `None` vì chưa kiểm Affinity); chưa BigTIFF thật | spec mục 3.6 | tệp TIFF 16-bit 2048 px khoảng 16 MB |
| 11 | Thu nhỏ chỉ so với Pillow `LANCZOS` ở phần giữa ảnh (Pillow co hẹp cửa sổ ở biên, `resize_linear` lặp pixel biên); chất lượng thẩm mỹ do chủ dự án xem `export_demo` | spec mục 5 điểm 7 | không |
| 12 | Từ nay `cargo test --workspace` giữ ba biến môi trường (`EDP_RAW_SAMPLES`, `EDP_HIGHLIGHT_F32`, `EDP_EXPOSURE_F32`); `edp-export` không cần biến mới. Build lần đầu của `webp` (libwebp C) cần `gcc` của MSYS2 và có thể vài phút | quy ước dự án | ghi ở `CLAUDE.md` (controller) |
| 13 | Ảnh mẫu thật chỉ dùng cho `export_demo` và chỉ chủ dự án xem; không ảnh nào có GPS hợp lệ nên chưa thử đường GPS của TIFF trên ảnh thật (đã kiểm bằng metadata thử) | CLAUDE.md quy tắc 9 | không |

## Cấu trúc tệp

| Tệp | Việc |
|---|---|
| `Cargo.toml` (gốc, sửa) | thêm thành viên `crates/edp-export` và bốn phụ thuộc ghim |
| `crates/edp-export/Cargo.toml`, `src/{lib,quant,resize,icc,exif,tiff_out,png_out,jpeg_out,webp_out}.rs` (mới) | crate và 32 test đơn vị |
| `crates/edp-export/examples/export_files.rs` (mới) | sinh bộ 10 tệp xuất |
| `tools/export/verify_export.py`, `chart_to_f32.py`, `check_demo.py` (mới) | kiểm chứng độc lập, đổi bảng màu sang f32, kiểm nhanh đầu ra `export_demo` |
| `crates/edp-engine/Cargo.toml` (sửa), `examples/export_demo.rs` (mới) | chuỗi xuất đầy đủ từ RAW |
| `docs/gd1/GD1d1-results.md`, `GD1d1.json` (mới, Task 3); cập nhật tài liệu (Task 4) | tài liệu |

---

### Task 1: crate `edp-export`

**Giao diện:** Produces: `edp_export::{Format::{Tiff16{compression,big_tiff}, Png{depth}, Jpeg{quality,chroma,progressive}, Webp{quality}} (kèm Format::tiff16(), png(depth), jpeg(), webp()), PngDepth, Chroma, TiffCompression, BigTiff, ColorSpace::Srgb, ExportOptions, Gps, ExportMeta, ExportError{InvalidImage, InvalidOptions, TooLarge, Encode}::code(), export(&ImageBuf, &ExportMeta, &ExportOptions) -> Result<Vec<u8>, ExportError>, check_size(&Format, u32, u32), resize_linear(&ImageBuf, u32) -> Result<ImageBuf, ExportError>}`. Consumes: `edp_core::ImageBuf`.

- [ ] **Bước 1: Sửa `Cargo.toml` gốc** bằng hai lần Edit (đọc tệp trước). Edit 1, `old_string`:

```
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw", "crates/edp-analyze"]
```

  `new_string`:

```
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw", "crates/edp-analyze", "crates/edp-export"]
```

  Edit 2, `old_string`:

```
png = "=0.18.1"
```

  `new_string`:

```
png = "=0.18.1"
tiff = "=0.11.3"
jpeg-encoder = "=0.7.1"
webp = "=0.3.1"
moxcms = "=0.9.2"
```

- [ ] **Bước 2: Tạo `crates/edp-export/Cargo.toml`:**

```toml
[package]
name = "edp-export"
edition.workspace = true
version.workspace = true
license.workspace = true
publish.workspace = true

[dependencies]
edp-core = { path = "../edp-core" }
png = { workspace = true }
tiff = { workspace = true }
jpeg-encoder = { workspace = true }
webp = { workspace = true }
moxcms = { workspace = true }

[dev-dependencies]
serde_json = { workspace = true }
```

- [ ] **Bước 3: Tạo `crates/edp-export/src/lib.rs`:**

```rust
//! `edp-export`: xuất ảnh đã render (sRGB đã mã hóa, f32 trong [0, 1]) ra TIFF 16-bit, PNG, JPEG, WebP cho đích sRGB, nhúng ICC sRGB và EXIF tối thiểu,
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

/// Không gian màu đích; (d1b) sẽ thêm biến thể.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColorSpace {
    Srgb,
}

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
    Encode(String),
}

impl ExportError {
    /// Mã lỗi theo `export-spec.md` mục 8. `EXPORT_INVALID_COLORSPACE` dành cho (d1b) (khi có thêm không gian màu); (d1) chỉ có sRGB nên không trả mã này.
    pub fn code(&self) -> &'static str {
        match self {
            ExportError::TooLarge { .. } => "EXPORT_TOO_LARGE",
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

fn check_quality(q: u8) -> Result<(), ExportError> {
    if (1..=100).contains(&q) {
        Ok(())
    } else {
        Err(ExportError::InvalidOptions(format!("chất lượng {q} ngoài khoảng 1 đến 100")))
    }
}

/// Mã hóa ảnh sRGB đã mã hóa (giá trị ngoài [0, 1] bị kẹp) thành tệp theo `opts`. GPS chỉ có ở TIFF (BR-003, FR-030).
pub fn export(img: &ImageBuf, meta: &ExportMeta, opts: &ExportOptions) -> Result<Vec<u8>, ExportError> {
    let ColorSpace::Srgb = opts.color_space;
    validate_image(img)?;
    check_size(&opts.format, img.width, img.height)?;
    let icc = icc::srgb_icc()?;
    let (w, h) = (img.width, img.height);
    match opts.format {
        Format::Tiff16 { compression, big_tiff } => {
            let big = match big_tiff {
                BigTiff::Always => true,
                BigTiff::Never => false,
                BigTiff::Auto => tiff_estimate(w, h) >= TIFF_CLASSIC_LIMIT,
            };
            let data = quant::to_u16(img);
            tiff_out::encode_tiff(w, h, &data, &icc, &exif::exif_data(meta, true), compression, big)
        }
        Format::Png { depth } => {
            let block = exif::encode_block(&exif::exif_data(meta, false));
            match depth {
                PngDepth::Eight => png_out::encode_png(w, h, depth, Some(&quant::to_u8(img)), None, &icc, &block),
                PngDepth::Sixteen => png_out::encode_png(w, h, depth, None, Some(&quant::to_u16(img)), &icc, &block),
            }
        }
        Format::Jpeg { quality, chroma, progressive } => {
            check_quality(quality)?;
            let block = exif::encode_block(&exif::exif_data(meta, false));
            jpeg_out::encode_jpeg(w, h, &quant::to_u8(img), quality, chroma, progressive, &icc, &block)
        }
        Format::Webp { quality } => {
            check_quality(quality)?;
            let block = exif::encode_block(&exif::exif_data(meta, false));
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
        assert_eq!(icc, icc::srgb_icc().unwrap());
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
        let expected = exif::encode_block(&exif::exif_data(&meta_with_gps(), false));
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
}
```

- [ ] **Bước 4: Tạo `crates/edp-export/src/quant.rs`:**

```rust
//! Lượng tử hóa: 16-bit làm tròn, 8-bit có dither TPDF xác định (spec GĐ1d mục 3.2).
use edp_core::ImageBuf;

const SEED: u64 = 0x5EED_ED91_0001;

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Nhiễu tam giác trong (−1, 1) mức, chỉ phụ thuộc (x, y, kênh): bất biến theo tile, lặp lại được.
pub(crate) fn dither_noise(x: u32, y: u32, c: u32) -> f32 {
    let h = mix((((y as u64) << 32) | x as u64) ^ mix(c as u64 + SEED));
    let u1 = (h >> 40) as f32 / (1u32 << 24) as f32;
    let u2 = ((h >> 16) & 0x00FF_FFFF) as f32 / (1u32 << 24) as f32;
    u1 + u2 - 1.0
}

/// 16-bit: `round(x · 65535)` sau khi kẹp [0, 1].
pub(crate) fn q16(v: f32) -> u16 {
    (v.clamp(0.0, 1.0) * 65535.0).round() as u16
}

/// 8-bit tại pixel (x, y), kênh c. Giá trị đúng 0 hoặc 1 (hoặc ngoài khoảng) giữ nguyên 0 hoặc 255, không dither.
pub(crate) fn q8(v: f32, x: u32, y: u32, c: u32) -> u8 {
    if v <= 0.0 {
        0
    } else if v >= 1.0 {
        255
    } else {
        (v * 255.0 + dither_noise(x, y, c)).round().clamp(0.0, 255.0) as u8
    }
}

pub(crate) fn to_u16(img: &ImageBuf) -> Vec<u16> {
    img.data.iter().map(|v| q16(*v)).collect()
}

pub(crate) fn to_u8(img: &ImageBuf) -> Vec<u8> {
    let w = img.width as usize;
    img.data
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let (px, c) = (i / 3, i % 3);
            q8(*v, (px % w) as u32, (px / w) as u32, c as u32)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q16_is_exact_at_the_ends_and_rounds() {
        assert_eq!((q16(0.0), q16(1.0), q16(-0.5), q16(2.0)), (0, 65535, 0, 65535));
        assert_eq!(q16(0.5), 32768); // 32767,5 làm tròn lên
        assert_eq!(q16(1.0 / 65535.0), 1);
    }

    #[test]
    fn q8_keeps_black_and_white_exact() {
        for (x, y) in [(0, 0), (5, 9), (1000, 3)] {
            assert_eq!((q8(0.0, x, y, 0), q8(1.0, x, y, 1), q8(1.5, x, y, 2)), (0, 255, 255));
        }
    }

    #[test]
    fn dither_noise_is_deterministic_bounded_and_zero_mean() {
        let mut sum = 0f64;
        let mut n = 0u32;
        for y in 0..200 {
            for x in 0..200 {
                for c in 0..3 {
                    let a = dither_noise(x, y, c);
                    assert_eq!(a, dither_noise(x, y, c));
                    assert!(a > -1.0 && a < 1.0);
                    sum += a as f64;
                    n += 1;
                }
            }
        }
        assert!((sum / n as f64).abs() < 0.005, "trung bình {}", sum / n as f64);
    }

    #[test]
    fn flat_mid_gray_keeps_its_mean_and_stays_within_one_level() {
        let img = ImageBuf::new(256, 256, vec![0.5; 256 * 256 * 3]).unwrap();
        let out = to_u8(&img);
        let mean = out.iter().map(|v| *v as f64).sum::<f64>() / out.len() as f64;
        assert!((mean - 127.5).abs() < 0.05, "trung bình {mean}");
        assert!(out.iter().all(|v| *v == 127 || *v == 128));
    }

    #[test]
    fn dither_does_not_depend_on_tiling() {
        // cùng (x, y, kênh) cho cùng kết quả dù ảnh cắt hay nguyên
        let full = ImageBuf::new(8, 8, (0..8 * 8 * 3).map(|i| (i as f32 * 0.37).fract()).collect()).unwrap();
        let a = to_u8(&full);
        let mut b = vec![0u8; a.len()];
        for y in 0..8u32 {
            for x in 0..8u32 {
                for c in 0..3u32 {
                    let i = ((y * 8 + x) * 3 + c) as usize;
                    b[i] = q8(full.data[i], x, y, c);
                }
            }
        }
        assert_eq!(a, b);
    }
}
```

- [ ] **Bước 5: Tạo `crates/edp-export/src/resize.rs`:**

```rust
//! Thu nhỏ Lanczos3 tách trục trong không gian tuyến tính (spec GĐ1d mục 3.3).
use crate::{validate_image, ExportError};
use edp_core::ImageBuf;

fn lanczos3(x: f64) -> f64 {
    let ax = x.abs();
    if ax >= 3.0 {
        0.0
    } else if ax < 1e-12 {
        1.0
    } else {
        let px = std::f64::consts::PI * x;
        3.0 * px.sin() * (px / 3.0).sin() / (px * px)
    }
}

/// Với mỗi tọa độ đích: (chỉ số nguồn đầu tiên, trọng số chuẩn hóa tổng bằng 1). Chỉ số ngoài biên được kẹp khi dùng.
fn weights(src: usize, dst: usize) -> Vec<(isize, Vec<f32>)> {
    let scale = src as f64 / dst as f64; // >= 1
    let filter = scale.max(1.0);
    let support = 3.0 * filter;
    (0..dst)
        .map(|d| {
            let center = (d as f64 + 0.5) * scale - 0.5;
            let first = (center - support).floor() as isize + 1;
            let last = (center + support).floor() as isize;
            let mut w: Vec<f64> = (first..=last).map(|i| lanczos3((i as f64 - center) / filter)).collect();
            let sum: f64 = w.iter().sum();
            for v in &mut w {
                *v /= sum;
            }
            (first, w.into_iter().map(|v| v as f32).collect())
        })
        .collect()
}

fn dst_size(w: u32, h: u32, long_edge: u32) -> (u32, u32) {
    if w >= h {
        (long_edge, ((h as f64 * long_edge as f64 / w as f64).round() as u32).max(1))
    } else {
        (((w as f64 * long_edge as f64 / h as f64).round() as u32).max(1), long_edge)
    }
}

/// Thu nhỏ ảnh tuyến tính sao cho cạnh dài bằng `long_edge`. Lỗi `InvalidOptions` nếu `long_edge` bằng 0 hoặc lớn hơn cạnh dài gốc.
/// Kết quả kẹp không âm (thùy âm của Lanczos); giá trị trên 1 giữ nguyên.
pub fn resize_linear(img: &ImageBuf, long_edge: u32) -> Result<ImageBuf, ExportError> {
    validate_image(img)?;
    let (w, h) = (img.width, img.height);
    if long_edge == 0 {
        return Err(ExportError::InvalidOptions("cạnh dài đầu ra phải lớn hơn 0".into()));
    }
    if long_edge > w.max(h) {
        return Err(ExportError::InvalidOptions(format!("cạnh dài đầu ra {long_edge} lớn hơn cạnh dài gốc {}: không phóng to", w.max(h))));
    }
    if long_edge == w.max(h) {
        return Ok(img.clone());
    }
    let (dw, dh) = dst_size(w, h, long_edge);
    let (wu, hu, dwu, dhu) = (w as usize, h as usize, dw as usize, dh as usize);
    let wx = weights(wu, dwu);
    let wy = weights(hu, dhu);
    // ngang: (dw × h)
    let mut mid = vec![0f32; dwu * hu * 3];
    for y in 0..hu {
        let row = &img.data[y * wu * 3..(y + 1) * wu * 3];
        for (x, (first, ws)) in wx.iter().enumerate() {
            let mut acc = [0f32; 3];
            for (k, wt) in ws.iter().enumerate() {
                let sx = (*first + k as isize).clamp(0, wu as isize - 1) as usize;
                for c in 0..3 {
                    acc[c] += wt * row[sx * 3 + c];
                }
            }
            mid[(y * dwu + x) * 3..(y * dwu + x) * 3 + 3].copy_from_slice(&acc);
        }
    }
    // dọc: (dw × dh)
    let mut out = vec![0f32; dwu * dhu * 3];
    for (y, (first, ws)) in wy.iter().enumerate() {
        for x in 0..dwu {
            let mut acc = [0f32; 3];
            for (k, wt) in ws.iter().enumerate() {
                let sy = (*first + k as isize).clamp(0, hu as isize - 1) as usize;
                for c in 0..3 {
                    acc[c] += wt * mid[(sy * dwu + x) * 3 + c];
                }
            }
            for c in 0..3 {
                out[(y * dwu + x) * 3 + c] = acc[c].max(0.0);
            }
        }
    }
    ImageBuf::new(dw, dh, out).map_err(ExportError::Encode)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(w: u32, h: u32, v: f32) -> ImageBuf {
        ImageBuf::new(w, h, vec![v; (w * h * 3) as usize]).unwrap()
    }

    #[test]
    fn output_size_follows_the_long_edge_rule() {
        assert_eq!(dst_size(6000, 4000, 2000), (2000, 1333));
        assert_eq!(dst_size(4000, 6000, 2000), (1333, 2000));
        assert_eq!(dst_size(100, 1, 10), (10, 1));
        let r = resize_linear(&flat(60, 40, 0.3), 20).unwrap();
        assert_eq!((r.width, r.height), (20, 13));
    }

    #[test]
    fn flat_image_stays_flat() {
        let r = resize_linear(&flat(64, 48, 0.25), 20).unwrap();
        assert!(r.data.iter().all(|v| (v - 0.25).abs() < 1e-6));
        let hdr = resize_linear(&flat(64, 48, 3.0), 16).unwrap();
        assert!(hdr.data.iter().all(|v| (v - 3.0).abs() < 1e-5));
    }

    #[test]
    fn weights_sum_to_one() {
        for (src, dst) in [(100, 10), (100, 99), (7, 3), (1000, 333)] {
            for (_, w) in weights(src, dst) {
                let s: f32 = w.iter().sum();
                assert!((s - 1.0).abs() < 1e-5, "{src}->{dst}: {s}");
            }
        }
    }

    #[test]
    fn linear_ramp_keeps_its_mean() {
        let w = 120u32;
        let data: Vec<f32> = (0..w).flat_map(|x| [x as f32 / (w - 1) as f32; 3]).collect();
        let img = ImageBuf::new(w, 1, data).unwrap();
        let r = resize_linear(&img, 30).unwrap();
        let mean = r.data.iter().sum::<f32>() / r.data.len() as f32;
        assert!((mean - 0.5).abs() < 0.01, "trung bình {mean}");
        // đơn điệu (không đảo chiều) ở phần giữa của dốc
        let mid: Vec<f32> = (5..25).map(|x| r.data[x * 3]).collect();
        assert!(mid.windows(2).all(|p| p[1] >= p[0] - 1e-4));
    }

    #[test]
    fn bad_long_edge_is_invalid_options_and_equal_is_a_copy() {
        let img = flat(40, 30, 0.5);
        assert!(matches!(resize_linear(&img, 0), Err(ExportError::InvalidOptions(_))));
        assert!(matches!(resize_linear(&img, 41), Err(ExportError::InvalidOptions(_))));
        assert_eq!(resize_linear(&img, 40).unwrap(), img);
    }

    #[test]
    fn result_is_never_negative() {
        // cạnh sắc trắng-đen: thùy âm của Lanczos phải bị kẹp
        let w = 64u32;
        let data: Vec<f32> = (0..w).flat_map(|x| [if x < 32 { 0.0 } else { 1.0 }; 3]).collect();
        let r = resize_linear(&ImageBuf::new(w, 1, data).unwrap(), 16).unwrap();
        assert!(r.data.iter().all(|v| *v >= 0.0));
    }

    #[test]
    fn invalid_image_is_rejected() {
        let bad = ImageBuf { width: 4, height: 4, data: vec![0.0; 5] };
        assert!(matches!(resize_linear(&bad, 2), Err(ExportError::InvalidImage)));
    }
}
```

- [ ] **Bước 6: Tạo `crates/edp-export/src/icc.rs`:**

```rust
//! Profile ICC sRGB do `moxcms` tạo (spec GĐ1d mục 3.4). Đo ngày 2026-11-12: 616 byte, ICC v4.3, mô tả "sRGB IEC61966-2.1".
use crate::ExportError;

pub(crate) fn srgb_icc() -> Result<Vec<u8>, ExportError> {
    moxcms::ColorProfile::new_srgb().encode().map_err(|e| ExportError::Encode(format!("ICC sRGB: {e:?}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_profile_is_stable_and_well_formed() {
        let a = srgb_icc().unwrap();
        assert_eq!(a, srgb_icc().unwrap());
        assert_eq!(a.len() as u32, u32::from_be_bytes([a[0], a[1], a[2], a[3]]), "kích thước ghi trong tiêu đề phải bằng độ dài thật");
        assert_eq!(&a[12..16], b"mntr");
        assert_eq!(&a[16..20], b"RGB ");
        assert_eq!(&a[20..24], b"XYZ ");
        assert_eq!(&a[36..40], b"acsp");
    }
}
```

- [ ] **Bước 7: Tạo `crates/edp-export/src/exif.rs`:**

```rust
//! EXIF tối thiểu và quy tắc GPS (spec GĐ1d mục 3.5). Số thẻ theo đặc tả EXIF của CIPA DC-008; kiểm lại bằng trình đọc độc lập ở `tools/export/verify_export.py`.
//! Không ghi số seri máy, tên chủ sở hữu, tên ống kính, MakerNote hay IPTC.
use crate::{ExportMeta, Gps};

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

/// Dựng dữ liệu EXIF từ metadata. GPS chỉ có khi `include_gps` và `meta.gps` hợp lệ (spec mục 3.5; không hợp lệ thì bỏ qua im lặng).
pub(crate) fn exif_data(meta: &ExportMeta, include_gps: bool) -> ExifData {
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
    exif.push(short(0xA001, 1));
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
        let d = exif_data(&meta(), true);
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
        assert!(exif_data(&meta(), false).gps.is_none());
        let (ifd0, _, gps) = parse(&encode_block(&exif_data(&meta(), false)));
        assert!(gps.is_none() && !ifd0.contains_key(&TAG_GPS_IFD));
        let mut m = meta();
        m.gps.as_mut().unwrap().latitude_ref = 'X';
        assert!(exif_data(&m, true).gps.is_none());
        m = meta();
        m.gps.as_mut().unwrap().longitude[2] = f32::NAN;
        assert!(exif_data(&m, true).gps.is_none());
        m = meta();
        m.gps.as_mut().unwrap().latitude[0] = 91.0;
        assert!(exif_data(&m, true).gps.is_none());
        m = meta();
        m.gps = None;
        assert!(exif_data(&m, true).gps.is_none());
    }

    #[test]
    fn negative_altitude_sets_below_sea_level_ref() {
        let mut m = meta();
        m.gps.as_mut().unwrap().altitude = -5.5;
        let (_, _, gps) = parse(&encode_block(&exif_data(&m, true)));
        let gps = gps.unwrap();
        assert_eq!(gps[&0x0005].2, vec![1]);
        assert_eq!(rat(&gps[&0x0006].2, 0), (550, 100));
    }

    #[test]
    fn missing_or_invalid_fields_are_omitted_and_non_ascii_is_replaced() {
        let m = ExportMeta { make: "Cänon".into(), model: String::new(), iso: 0.0, shutter_s: 0.0, aperture: f32::NAN, focal_length_mm: -1.0, capture_time_unix: None, gps: None };
        let (ifd0, exif, _) = parse(&encode_block(&exif_data(&m, true)));
        assert_eq!(ifd0[&0x010F].2, b"C?non\0");
        assert!(!ifd0.contains_key(&0x0110));
        for t in [0x829Au16, 0x829D, 0x8827, 0x9003, 0x920A] {
            assert!(!exif.contains_key(&t), "thẻ {t:#x} không được có");
        }
        assert!(exif.contains_key(&0x9000) && exif.contains_key(&0xA001));
    }

    #[test]
    fn block_never_contains_serial_owner_or_lens_tags() {
        let (ifd0, exif, gps) = parse(&encode_block(&exif_data(&meta(), true)));
        // BodySerialNumber 0xA431, CameraOwnerName 0xA430, LensModel 0xA434, LensSerialNumber 0xA435, MakerNote 0x927C, Artist 0x013B
        for t in [0xA431u16, 0xA430, 0xA434, 0xA435, 0x927C, 0x013B] {
            assert!(!ifd0.contains_key(&t) && !exif.contains_key(&t));
        }
        assert!(gps.is_some());
    }
}
```

- [ ] **Bước 8: Tạo `crates/edp-export/src/tiff_out.rs`:**

```rust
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
```

- [ ] **Bước 9: Tạo `crates/edp-export/src/png_out.rs`:**

```rust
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
```

- [ ] **Bước 10: Tạo `crates/edp-export/src/jpeg_out.rs`:**

```rust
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
```

- [ ] **Bước 11: Tạo `crates/edp-export/src/webp_out.rs`:**

```rust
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
```

- [ ] **Bước 12: Build và test.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo build -p edp-export -j 2` (lần đầu kéo và biên dịch các thư viện, kể cả libwebp bằng `gcc`: có thể vài phút, timeout 1800000; kỳ vọng `Finished`, không dòng `warning`); `cargo test -p edp-export -j 2 -- --test-threads=1`. Kỳ vọng: `test result: ok. 32 passed; 0 failed` (nhóm: `quant` 5, `resize` 7, `icc` 1, `exif` 7, `webp_out` 2, mức crate `lib.rs` 10). Ghi đầu ra.

- [ ] **Bước 13: Báo cáo** vào tệp báo cáo: tệp đã tạo hoặc sửa, lệnh và kết quả thật (số test, dòng `Finished`). `Cargo.lock` thay đổi do cargo tự cập nhật (thêm `edp-export` và các thư viện): ghi nhận, không sửa tay.

---

### Task 2: ví dụ, script kiểm chứng và `export_demo`

**Giao diện:** Consumes: `edp_export::*` (Task 1), `edp_engine::{Renderer, gpu::AdapterSelector, reference::RenderOpts}`, `edp_analyze::{analyze, NormalizeParams}`. Produces: ví dụ `export_files <thư mục đích> [<nguồn không đuôi>] [--long-edge N]`; ví dụ `export_demo <thư mục đích> <thư mục .f32> [--names a,b] [--long-edge N]`; script `tools/export/verify_export.py <thư mục>`, `chart_to_f32.py <tif> <thư mục> <tên>`, `check_demo.py <thư mục> [tên,...]`.

- [ ] **Bước 1: Tạo `crates/edp-export/examples/export_files.rs`:**

```rust
//! Sinh bộ tệp xuất để kiểm chứng độc lập (`tools/export/verify_export.py`) và để chủ dự án thử trong Affinity (spec GĐ1d mục 3.8).
//! Dùng: cargo run --release -p edp-export --example export_files -- <thư mục đích> [<đường dẫn nguồn không đuôi>] [--long-edge N]
//! Không có nguồn: dùng ảnh tổng hợp xác định. Có nguồn: đọc `<nguồn>.f32` (sRGB đã mã hóa, f32 xen kẽ RGB) và `<nguồn>.json` (width, height).
//! Ghi `source.f32`, `source.json`, `meta.json` và các tệp xuất vào thư mục đích. Metadata thử có GPS để kiểm quy tắc BR-003.
//! Với `--long-edge N`: coi nguồn như ảnh tuyến tính, ghi thêm `resized.f32` và `resized.json` (kết quả `resize_linear`) để so với Pillow.
use edp_core::ImageBuf;
use edp_export::*;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn synthetic() -> ImageBuf {
    let (w, h) = (256u32, 160u32);
    let mut data = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h {
        for x in 0..w {
            let (r, g, b) = if x < 16 && y < 16 {
                (0.0, 0.0, 0.0) // ô đen đúng
            } else if x >= w - 16 && y < 16 {
                (1.0, 1.0, 1.0) // ô trắng đúng
            } else {
                (x as f32 / (w - 1) as f32, y as f32 / (h - 1) as f32, ((x + y) % 64) as f32 / 63.0)
            };
            data.extend_from_slice(&[r, g, b]);
        }
    }
    ImageBuf::new(w, h, data).unwrap()
}

fn read_source(base: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(base.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(base.with_extension("f32")).expect("thiếu .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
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

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    std::fs::create_dir_all(&out).unwrap();
    let mut source: Option<String> = None;
    let mut long_edge: Option<u32> = None;
    while let Some(a) = args.next() {
        if a == "--long-edge" {
            long_edge = Some(args.next().expect("thiếu số sau --long-edge").parse().expect("--long-edge phải là số"));
        } else {
            source = Some(a);
        }
    }
    let img = match source {
        Some(b) => read_source(Path::new(&b)),
        None => synthetic(),
    };
    let m = meta();
    let mut no_gps = m.clone();
    no_gps.gps = None;
    let bytes: Vec<u8> = img.data.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(out.join("source.f32"), bytes).unwrap();
    std::fs::write(out.join("source.json"), format!("{{\"width\":{},\"height\":{}}}", img.width, img.height)).unwrap();
    let g = m.gps.as_ref().unwrap();
    std::fs::write(
        out.join("meta.json"),
        format!(
            "{{\"make\":\"{}\",\"model\":\"{}\",\"iso\":{},\"shutter_s\":{},\"aperture\":{},\"focal_length_mm\":{},\"capture_time_unix\":{},\"gps\":{{\"latitude\":{:?},\"latitude_ref\":\"{}\",\"longitude\":{:?},\"longitude_ref\":\"{}\",\"altitude\":{}}}}}",
            m.make, m.model, m.iso, m.shutter_s, m.aperture, m.focal_length_mm, m.capture_time_unix.unwrap(), g.latitude, g.latitude_ref, g.longitude, g.longitude_ref, g.altitude
        ),
    )
    .unwrap();
    let tiff = |compression, big_tiff| Format::Tiff16 { compression, big_tiff };
    let files: Vec<(&str, Format, &ExportMeta)> = vec![
        ("tiff_none.tif", tiff(TiffCompression::None, BigTiff::Never), &m),
        ("tiff_lzw.tif", tiff(TiffCompression::Lzw, BigTiff::Never), &m),
        ("tiff_deflate.tif", tiff(TiffCompression::Deflate, BigTiff::Never), &m),
        ("tiff_big.tif", tiff(TiffCompression::None, BigTiff::Always), &m),
        ("tiff_nogps.tif", tiff(TiffCompression::None, BigTiff::Never), &no_gps),
        ("png8.png", Format::png(PngDepth::Eight), &m),
        ("png16.png", Format::png(PngDepth::Sixteen), &m),
        ("jpeg444.jpg", Format::jpeg(), &m),
        ("jpeg420.jpg", Format::Jpeg { quality: 92, chroma: Chroma::C420, progressive: true }, &m),
        ("webp.webp", Format::webp(), &m),
    ];
    println!("ảnh {}x{}", img.width, img.height);
    if let Some(l) = long_edge {
        let r = resize_linear(&img, l).expect("resize_linear");
        let rb: Vec<u8> = r.data.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(out.join("resized.f32"), rb).unwrap();
        std::fs::write(out.join("resized.json"), format!("{{\"width\":{},\"height\":{}}}", r.width, r.height)).unwrap();
        println!("resized: {}x{}", r.width, r.height);
    }
    for (name, format, meta) in files {
        let t = Instant::now();
        let data = export(&img, meta, &ExportOptions { format, color_space: ColorSpace::Srgb }).unwrap_or_else(|e| panic!("{name}: {e}"));
        std::fs::write(out.join(name), &data).unwrap();
        println!("{name}: {} byte, {:.1} ms", data.len(), t.elapsed().as_secs_f64() * 1000.0);
    }
}
```

- [ ] **Bước 2: Tạo `tools/export/verify_export.py`** (thư mục `tools/export` chưa có; công cụ Write tự tạo):

```python
"""Kiểm chứng độc lập các tệp do `edp-export` sinh ra (spec GĐ1d mục 3.8 điểm 2). Không dùng mã Rust để đọc lại.
Dùng: py -3 -X utf8 tools/export/verify_export.py <thư mục do `cargo run --release -p edp-export --example export_files` ghi>
Với `--long-edge N` ở bước sinh tệp, kiểm thêm phép thu nhỏ. Công cụ độc lập: tifffile (TIFF không nén và Deflate, thẻ ICC), OpenCV (libtiff, libpng riêng: LZW, BigTIFF, PNG 16-bit), Pillow (ICC, EXIF, JPEG, WebP),
scikit-image (ΔE2000). Pillow đọc TIFF 16-bit RGB về 8-bit nên KHÔNG dùng để so từng bit.
Thoát 0 nếu mọi kiểm tra bắt buộc đạt; JPEG và WebP chỉ ghi ΔE2000 và PSNR (ghi nhận, không có ngưỡng)."""
import io
import json
import sys
from pathlib import Path

import cv2
import numpy as np
import tifffile
from PIL import Image, ImageCms
from skimage.color import deltaE_ciede2000, rgb2lab

FAILS = []


def check(name, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + name + (f"  [{detail}]" if detail else ""))
    if not ok:
        FAILS.append(name)


def load_source(d):
    meta = json.loads((d / "source.json").read_text(encoding="utf-8"))
    a = np.fromfile(d / "source.f32", dtype="<f4").reshape(meta["height"], meta["width"], 3)
    return a


def expected16(src):
    """round(clamp(x) * 65535) với phép nhân f32 như Rust, làm tròn nửa lên (x >= 0)."""
    p = np.clip(src, 0.0, 1.0).astype(np.float32) * np.float32(65535.0)
    return np.floor(p.astype(np.float64) + 0.5).astype(np.uint16)


def cv_read(path):
    img = cv2.imread(str(path), cv2.IMREAD_UNCHANGED | cv2.IMREAD_ANYDEPTH)
    assert img is not None, f"OpenCV không đọc được {path}"
    return img[..., ::-1]  # BGR sang RGB


def icc_of(path):
    p = Path(path)
    if p.suffix == ".tif":
        with tifffile.TiffFile(p) as tf:
            return bytes(tf.pages[0].tags[34675].value)
    return Image.open(p).info.get("icc_profile")


def exif_of(path):
    e = Image.open(path).getexif()
    return e, e.get_ifd(0x8769), e.get_ifd(0x8825)


def f(v):
    return float(v)


def main(d):
    d = Path(d)
    src = load_source(d)
    h, w, _ = src.shape
    meta = json.loads((d / "meta.json").read_text(encoding="utf-8"))
    exp16 = expected16(src)
    print(f"nguồn {w}x{h}")

    # 1. TIFF 16-bit và PNG-16: giống từng bit
    for name in ("tiff_none", "tiff_deflate", "tiff_nogps"):
        got = tifffile.imread(d / f"{name}.tif")
        check(f"{name}: 16-bit giống từng bit (tifffile)", got.dtype == np.uint16 and np.array_equal(got, exp16))
    for name in ("tiff_none", "tiff_lzw", "tiff_deflate", "tiff_big"):
        got = cv_read(d / f"{name}.tif")
        check(f"{name}: 16-bit giống từng bit (OpenCV/libtiff)", got.dtype == np.uint16 and np.array_equal(got, exp16))
    got = cv_read(d / "png16.png")
    check("png16: 16-bit giống từng bit (OpenCV/libpng)", got.dtype == np.uint16 and np.array_equal(got, exp16))
    with tifffile.TiffFile(d / "tiff_big.tif") as tf:
        check("tiff_big: là BigTIFF", tf.is_bigtiff)
    with tifffile.TiffFile(d / "tiff_none.tif") as tf:
        check("tiff_none: không phải BigTIFF", not tf.is_bigtiff)

    # 2. PNG-8: lệch tuyệt đối dưới 1,5 mức so với x*255 (dither TPDF cộng làm tròn); đúng 0 và 255 ở giá trị 0 và 1
    got8 = cv_read(d / "png8.png").astype(np.float64)
    ref8 = np.clip(src, 0.0, 1.0).astype(np.float64) * 255.0
    dev = np.abs(got8 - ref8).max()
    check("png8: lệch tối đa dưới 1,5 mức", dev < 1.5, f"{dev:.3f}")
    check("png8: giá trị 0 và 1 giữ nguyên 0 và 255", np.all(got8[src <= 0.0] == 0) and np.all(got8[src >= 1.0] == 255))

    # 3. ICC
    icc_all = {n: icc_of(d / n) for n in ("tiff_none.tif", "png8.png", "jpeg444.jpg", "webp.webp")}
    ref_icc = icc_all["tiff_none.tif"]
    check("ICC: bốn định dạng nhúng cùng một profile", all(v == ref_icc for v in icc_all.values()), str({k: (len(v) if v else None) for k, v in icc_all.items()}))
    prof = ImageCms.ImageCmsProfile(io.BytesIO(ref_icc))
    desc = ImageCms.getProfileDescription(prof).strip()
    check("ICC: mô tả là sRGB", "sRGB" in desc, desc)
    ramp = np.zeros((1, 4096, 3), dtype=np.uint8)
    for i in range(4096):
        ramp[0, i] = [(i * 7) % 256, (i * 13) % 256, (i * 29) % 256]
    t = ImageCms.buildTransform(prof, ImageCms.createProfile("sRGB"), "RGB", "RGB", renderingIntent=ImageCms.Intent.RELATIVE_COLORIMETRIC)
    out = np.asarray(ImageCms.applyTransform(Image.fromarray(ramp), t)).astype(int)
    md = int(np.abs(out - ramp.astype(int)).max())
    check("ICC: biến đổi sang sRGB của Pillow lệch tối đa 1 mức", md <= 1, str(md))

    # 4. EXIF và GPS
    banned = {0xA431, 0xA430, 0xA434, 0xA435, 0x927C, 0x013B}
    for name in ("tiff_none.tif", "tiff_nogps.tif", "png8.png", "png16.png", "jpeg444.jpg", "jpeg420.jpg", "webp.webp"):
        e0, ex, gps = exif_of(d / name)
        ok = e0.get(271) == meta["make"] and e0.get(272) == meta["model"] and e0.get(274) == 1
        check(f"{name}: Make, Model, Orientation=1", ok, f"{e0.get(271)!r} {e0.get(272)!r} {e0.get(274)!r}")
        ok = (
            abs(f(ex.get(33434, 0)) - meta["shutter_s"]) < 1e-9
            and abs(f(ex.get(33437, 0)) - meta["aperture"]) < 1e-6
            and ex.get(34855) == meta["iso"]
            and abs(f(ex.get(37386, 0)) - meta["focal_length_mm"]) < 1e-6
            and ex.get(40961) == 1
            and ex.get(36867) == "2020:09:13 04:21:14"
        )
        check(f"{name}: thẻ Exif (phơi sáng, khẩu độ, ISO, tiêu cự, ColorSpace, ngày giờ)", ok, str({k: ex.get(k) for k in (33434, 33437, 34855, 37386, 40961, 36867)}))
        check(f"{name}: không có số seri, chủ sở hữu, ống kính, MakerNote, Artist", not (banned & (set(e0.keys()) | set(ex.keys()))))
        if name in ("tiff_none.tif",):
            g = meta["gps"]
            ok = (
                gps.get(1) == g["latitude_ref"]
                and gps.get(3) == g["longitude_ref"]
                and all(abs(f(a) - b) < 1e-3 for a, b in zip(gps.get(2, ()), g["latitude"]))
                and all(abs(f(a) - b) < 1e-3 for a, b in zip(gps.get(4, ()), g["longitude"]))
                and abs(f(gps.get(6, 0)) - g["altitude"]) < 0.01
            )
            check(f"{name}: có GPS đúng giá trị (BR-003, FR-030)", ok, str(gps))
        else:
            check(f"{name}: không có GPS", len(gps) == 0, str(gps))

    # 5. Đọc lại JPEG và WebP: kích thước và ghi nhận ΔE2000, PSNR
    ref_lab = rgb2lab(np.clip(src, 0.0, 1.0).astype(np.float64))
    for name in ("jpeg444.jpg", "jpeg420.jpg", "webp.webp"):
        im = Image.open(d / name)
        check(f"{name}: kích thước {w}x{h}", im.size == (w, h), str(im.size))
        a = np.asarray(im.convert("RGB")).astype(np.float64)
        de = deltaE_ciede2000(ref_lab, rgb2lab(a / 255.0))
        mse = float(np.mean((a - ref8) ** 2))
        psnr = 10 * np.log10(255.0 * 255.0 / mse) if mse > 0 else float("inf")
        print(f"INFO {name}: ΔE2000 trung bình {de.mean():.3f}, p99 {np.percentile(de, 99):.3f}, tối đa {de.max():.3f}; PSNR {psnr:.2f} dB (ghi nhận)")

    # 6. Thu nhỏ (nếu có resized.f32): so với Image.resize(LANCZOS) của Pillow (cùng định nghĩa Lanczos3, hỗ trợ tăng theo hệ số thu nhỏ) ở phần giữa ảnh
    if (d / "resized.f32").exists():
        rm = json.loads((d / "resized.json").read_text(encoding="utf-8"))
        dw, dh = rm["width"], rm["height"]
        ours = np.fromfile(d / "resized.f32", dtype="<f4").reshape(dh, dw, 3)
        ref = np.stack([np.asarray(Image.fromarray(src[..., c].astype(np.float32), mode="F").resize((dw, dh), Image.LANCZOS)) for c in range(3)], axis=-1)
        m = 4  # bỏ dải biên: Pillow co hẹp cửa sổ ở biên còn chúng tôi lặp pixel biên
        a, b = ours[m:-m, m:-m], ref[m:-m, m:-m]
        ok_region = np.minimum(a, b) >= 0  # Pillow không kẹp thùy âm
        diff = np.abs(a - b)[ok_region].max()
        check(f"thu nhỏ {w}x{h} sang {dw}x{dh}: khớp Pillow LANCZOS ở phần giữa", dw >= 2 * m and diff < 2e-5, f"lệch tối đa {diff:.2e}")
        check("thu nhỏ: kết quả không âm", float(ours.min()) >= 0.0)

    print("-" * 40)
    print(f"kết quả: {len(FAILS)} kiểm tra hỏng")
    return 1 if FAILS else 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1]))
```

- [ ] **Bước 3: Tạo `tools/export/chart_to_f32.py`:**

```python
"""Đổi một TIFF 16-bit RGB (sRGB đã mã hóa) thành `<tên>.f32` và `<tên>.json` (width, height) để `export_files` dùng làm nguồn (spec GĐ1d mục 3.8 điểm 4).
Dùng: py -3 -X utf8 tools/export/chart_to_f32.py <tệp .tif> <thư mục đích> <tên>
Giá trị f32 là `u16 / 65535` (sRGB đã mã hóa, trong [0, 1]), xen kẽ RGB, little-endian, cùng định dạng các tệp `.f32` khác của dự án. Chỉ in số."""
import json
import sys
from pathlib import Path

import numpy as np
import tifffile


def main(tif, out, name):
    a = tifffile.imread(tif)
    if a.dtype != np.uint16 or a.ndim != 3 or a.shape[2] != 3:
        print(f"cần TIFF 16-bit RGB, nhận dtype {a.dtype}, shape {a.shape}")
        return 2
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    (a.astype(np.float32) / np.float32(65535.0)).astype("<f4").tofile(out / f"{name}.f32")
    (out / f"{name}.json").write_text(json.dumps({"width": int(a.shape[1]), "height": int(a.shape[0])}), encoding="utf-8")
    print(f"{name}: {a.shape[1]}x{a.shape[0]}, giá trị u16 nhỏ nhất {int(a.min())}, lớn nhất {int(a.max())}")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(*sys.argv[1:]))
```

- [ ] **Bước 4: Tạo `tools/export/check_demo.py`:**

```python
"""Kiểm nhanh (chỉ số, không xem ảnh) đầu ra của ví dụ `export_demo` (spec GĐ1d mục 3.8 điểm 3).
Dùng: py -3 -X utf8 tools/export/check_demo.py <thư mục đích của export_demo> [tên1,tên2,...]   (mặc định nef,arw,cr2,cr3,r6)
Với mỗi ảnh: out.tif phải là uint16 (h, w, 3) và các tệp còn lại cùng kích thước (w, h); mọi tệp nhúng ICC sRGB của `edp-export`;
EXIF có Make và Orientation=1; **không tệp nào có GPS giả** (JPEG, PNG, WebP không bao giờ có GPS; TIFF chỉ có khi nguồn có GPS hợp lệ, ở 5 ảnh mẫu thì không)."""
import io
import sys
from pathlib import Path

import numpy as np
import tifffile
from PIL import Image, ImageCms

FAILS = []


def check(name, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + name + (f"  [{detail}]" if detail else ""))
    if not ok:
        FAILS.append(name)


def main(d, names):
    d = Path(d)
    for name in names:
        p = d / name
        t = tifffile.imread(p / "out.tif")
        h, w = t.shape[0], t.shape[1]
        check(f"{name}: out.tif là uint16 (h, w, 3)", t.dtype == np.uint16 and t.ndim == 3 and t.shape[2] == 3, f"{t.dtype} {t.shape}")
        for f in ("out8.png", "out16.png", "out.jpg", "out.webp"):
            im = Image.open(p / f)
            check(f"{name}/{f}: kích thước {w}x{h}", im.size == (w, h), str(im.size))
            icc = im.info.get("icc_profile")
            ok = icc is not None and "sRGB" in ImageCms.getProfileDescription(ImageCms.ImageCmsProfile(io.BytesIO(icc)))
            check(f"{name}/{f}: có ICC sRGB", ok)
            e = im.getexif()
            check(f"{name}/{f}: Make có và Orientation=1, không GPS", bool(e.get(271)) and e.get(274) == 1 and len(e.get_ifd(0x8825)) == 0, f"{e.get(271)!r}")
        with tifffile.TiffFile(p / "out.tif") as tf:
            icc = bytes(tf.pages[0].tags[34675].value)
        check(f"{name}/out.tif: có ICC sRGB", "sRGB" in ImageCms.getProfileDescription(ImageCms.ImageCmsProfile(io.BytesIO(icc))))
        e = Image.open(p / "out.tif").getexif()
        check(f"{name}/out.tif: Make có, GPS đúng như nguồn (không có GPS hợp lệ ở ảnh mẫu)", bool(e.get(271)) and len(e.get_ifd(0x8825)) == 0)
        print(f"INFO {name}: {w}x{h}; out.tif {(p / 'out.tif').stat().st_size} byte; out.jpg {(p / 'out.jpg').stat().st_size} byte; out.webp {(p / 'out.webp').stat().st_size} byte")
    print("-" * 40)
    print(f"kết quả: {len(FAILS)} kiểm tra hỏng")
    return 1 if FAILS else 0


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3):
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1], sys.argv[2].split(",") if len(sys.argv) == 3 else ["nef", "arw", "cr2", "cr3", "r6"]))
```

- [ ] **Bước 5: Sửa `crates/edp-engine/Cargo.toml`** bằng một lần Edit (đọc tệp trước). `old_string` là hai dòng cuối của khối dev-dependency:

```
png = { workspace = true }
edp-analyze = { path = "../edp-analyze" }
```

  `new_string`:

```
png = { workspace = true }
edp-analyze = { path = "../edp-analyze" }
edp-export = { path = "../edp-export" }
```

- [ ] **Bước 6: Tạo `crates/edp-engine/examples/export_demo.rs`:**

```rust
//! Chuỗi xuất đầy đủ từ ảnh RAW đã giải mã (spec GĐ1d mục 3.8 điểm 3): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → chuẩn hóa phơi sáng (`edp-analyze`)
//! → thu nhỏ trong không gian tuyến tính (`edp_export::resize_linear`) → render bằng engine với `RenderOpts.scale` → xuất TIFF 16-bit, PNG-8, PNG-16, JPEG, WebP.
//! Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example export_demo -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> [--names nef,arw,cr2,cr3,r6] [--long-edge 2048]
//! `.json` là tệp của `edp-raw-cli` (make, model, iso, shutter_s, aperture, focal_length_mm, capture_time_unix, gps); thiếu trường thì để trống.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use std::path::PathBuf;
use std::time::Instant;

fn read_f32(path: &std::path::Path) -> (ImageBuf, serde_json::Value) {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    (ImageBuf::new(w, h, data).unwrap(), meta)
}

fn f(v: &serde_json::Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

fn dms(v: &serde_json::Value) -> [f32; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn ch(v: &serde_json::Value) -> char {
    v.as_str().and_then(|s| s.chars().next()).unwrap_or('\0')
}

/// Metadata từ JSON của `edp-raw-cli`. GPS giữ nguyên như trong JSON; `edp-export` tự bỏ GPS không hợp lệ (ví dụ ký tự hướng NUL của tệp không có GPS).
fn export_meta(j: &serde_json::Value) -> ExportMeta {
    let gps = j.get("gps").filter(|g| g.is_object()).map(|g| Gps {
        latitude: dms(&g["latitude"]),
        latitude_ref: ch(&g["latitude_ref"]),
        longitude: dms(&g["longitude"]),
        longitude_ref: ch(&g["longitude_ref"]),
        altitude: f(&g["altitude"]),
    });
    ExportMeta {
        make: j["make"].as_str().unwrap_or("").to_string(),
        model: j["model"].as_str().unwrap_or("").to_string(),
        iso: f(&j["iso"]),
        shutter_s: f(&j["shutter_s"]),
        aperture: f(&j["aperture"]),
        focal_length_mm: f(&j["focal_length_mm"]),
        capture_time_unix: j["capture_time_unix"].as_i64(),
        gps,
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6"].iter().map(|s| s.to_string()).collect();
    let mut long_edge = 2048u32;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = args.next().expect("thiếu danh sách tên").split(',').map(|s| s.to_string()).collect(),
            "--long-edge" => long_edge = args.next().expect("thiếu số").parse().expect("--long-edge phải là số"),
            other => panic!("tham số lạ: {other}"),
        }
    }
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    for name in &names {
        let dst = out.join(name);
        std::fs::create_dir_all(&dst).unwrap();
        let (img, j) = read_f32(&dir.join(format!("{name}.f32")));
        let meta = export_meta(&j);
        let t = Instant::now();
        let ev = analyze(&img, &NormalizeParams::default()).expect("analyze").exposure_ev;
        let t_an = t.elapsed().as_secs_f64();
        let long = img.width.max(img.height);
        let target = long_edge.min(long);
        let t = Instant::now();
        let small = resize_linear(&img, target).expect("resize_linear");
        let t_rs = t.elapsed().as_secs_f64();
        let (iw, ih) = (img.width, img.height);
        drop(img);
        let recipe = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev}}}}}"#)).unwrap();
        let t = Instant::now();
        let rendered = pollster::block_on(r.render_with(&recipe, None, &small, RenderOpts { scale: target as f64 / long as f64 })).expect("render");
        let t_rd = t.elapsed().as_secs_f64();
        println!("{name}: nguồn {iw}x{ih} → {}x{}; EV {ev:+.4}; analyze {t_an:.2} s, resize {t_rs:.2} s, render {t_rd:.2} s; GPS trong metadata: {}", rendered.width, rendered.height, meta.gps.as_ref().is_some_and(|g| matches!(g.latitude_ref, 'N' | 'S')));
        let files: [(&str, Format); 5] = [
            ("out.tif", Format::tiff16()),
            ("out8.png", Format::png(PngDepth::Eight)),
            ("out16.png", Format::png(PngDepth::Sixteen)),
            ("out.jpg", Format::jpeg()),
            ("out.webp", Format::webp()),
        ];
        for (file, format) in files {
            let t = Instant::now();
            let bytes = export(&rendered, &meta, &ExportOptions { format, color_space: ColorSpace::Srgb }).unwrap_or_else(|e| panic!("{name}/{file}: {e}"));
            std::fs::write(dst.join(file), &bytes).unwrap();
            println!("  {file}: {} byte, {:.2} s", bytes.len(), t.elapsed().as_secs_f64());
        }
    }
}
```

- [ ] **Bước 7: Build (chưa chạy).** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo build -p edp-export --examples --release -j 2` (kỳ vọng `Finished`, không `warning`); `cargo build -p edp-engine --examples --release -j 2` (lần đầu có thể vài phút, timeout 1800000; kỳ vọng `Finished`, không `warning`); kiểm cú pháp Python: `py -3 -c "import ast;[ast.parse(open(f,encoding='utf-8').read()) for f in ('tools/export/verify_export.py','tools/export/chart_to_f32.py','tools/export/check_demo.py')];print('ok')"` (kỳ vọng `ok`; không dùng `py_compile`).

- [ ] **Bước 8: Báo cáo** vào tệp báo cáo: tệp đã tạo hoặc sửa, lệnh và kết quả thật.

---

### Task 3: sinh tệp, kiểm chứng độc lập, chạy chuỗi xuất đầy đủ và kết quả

**Giao diện:** Consumes: Task 1 và 2. Produces: `target\review\d1\synthetic` (10 tệp xuất, `source.f32/json`, `meta.json`, `resized.f32/json`), `target\review\d1\chart_src\chart.f32/json`, `target\review\d1\affinity` (10 tệp từ bảng màu S-3, cho phép thử Affinity), `target\review\d1\<nef|arw|cr2|cr3|r6>` (5 tệp mỗi ảnh), `docs/gd1/GD1d1-results.md`, `docs/gd1/GD1d1.json`.

- [ ] **Bước 1: Bộ tệp tổng hợp.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo run --release -p edp-export --example export_files -j 2 -- target\review\d1\synthetic --long-edge 61`. Kỳ vọng: `ảnh 256x160`, `resized: 61x38`, rồi 10 dòng `<tệp>: <n> byte, <t> ms`. Số byte controller đo (phải giống hệt): tiff_none 246955; tiff_lzw 10208; tiff_deflate 4119; tiff_big 247188; tiff_nogps 246795; png8 35978; png16 2967; jpeg444 14619; jpeg420 9741; webp 4756. Khác: **dừng và báo** (có thể do phiên bản thư viện).

- [ ] **Bước 2: Kiểm chứng độc lập.** `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\export\verify_export.py target\review\d1\synthetic`. Kỳ vọng: mọi dòng `PASS`, không dòng `FAIL`, cuối cùng `kết quả: 0 kiểm tra hỏng`. Các dòng `INFO` (controller đo): jpeg444 ΔE2000 trung bình 0.471, p99 2.808, tối đa 10.451, PSNR 43.49 dB; jpeg420 1.499, 19.870, 54.416, 28.36 dB; webp 1.431, 23.756, 45.306, 28.27 dB; dòng thu nhỏ `lệch tối đa 2.98e-07`; png8 `lệch tối đa dưới 1,5 mức [1.476]`. Ghi **toàn bộ** đầu ra.

- [ ] **Bước 3: Bảng màu S-3 cho phép thử Affinity.** `spikes\.venv\Scripts\python.exe -X utf8 tools\export\chart_to_f32.py spikes\out\s3\chart_srgb16.tif target\review\d1\chart_src chart` (kỳ vọng `chart: 600x400, giá trị u16 nhỏ nhất 0, lớn nhất 65535`); rồi `cargo run --release -p edp-export --example export_files -j 2 -- target\review\d1\affinity target\review\d1\chart_src\chart` (kỳ vọng 10 dòng; số byte controller đo: tiff_none 1441211; tiff_lzw 8667; tiff_deflate 7849; tiff_big 1441460; tiff_nogps 1441051; png8 154908; png16 3009; jpeg444 25447; jpeg420 18572; webp 2628); rồi `verify_export.py target\review\d1\affinity` (kỳ vọng `kết quả: 0 kiểm tra hỏng`; INFO controller đo: jpeg444 ΔE2000 trung bình 0.176, p99 0.871, tối đa 9.927, PSNR 52.54 dB; jpeg420 0.433, 9.387, 25.197, 34.69 dB; webp 0.421, 9.433, 24.817, 34.74 dB). Ghi đầu ra. **Không mở các tệp.** Thư mục `affinity` là bộ tệp cho chủ dự án thử Affinity ở bước sau (controller).

- [ ] **Bước 4: Chuỗi xuất đầy đủ từ 5 ảnh RAW.** `cargo run --release -p edp-engine --example export_demo -j 2 -- target\review\d1 target\review\e1` (lần đầu biên dịch có thể vài phút; mặc định `--long-edge 2048`, tên `nef,arw,cr2,cr3,r6`). Kỳ vọng: 5 khối, mỗi khối một dòng `<tên>: nguồn ... → ...; EV ...; analyze ... s, resize ... s, render ... s; GPS trong metadata: false` rồi 5 dòng `  <tệp>: <byte> byte, <s> s`. Số controller đo để đối chiếu (kích thước ra và EV): nef 2048x1363, EV +2.1671; arw 1366x2048, EV +0.9125; cr2 2048x1364, EV +0.2687; cr3 1367x2048, EV +0.3462; r6 2048x1368, EV −0.8202; dung lượng `out.tif` mỗi ảnh khoảng 16,7 đến 16,8 MB, `out.jpg` từ 361 KB (cr2) đến 1,86 MB (nef). Ghi **toàn bộ** đầu ra (thời gian mỗi bước và mỗi định dạng). **Không mở các tệp ảnh.**

- [ ] **Bước 5: Kiểm nhanh đầu ra `export_demo` (số, không xem ảnh).** `spikes\.venv\Scripts\python.exe -X utf8 tools\export\check_demo.py target\review\d1`. Kỳ vọng: mọi dòng `PASS`, cuối cùng `kết quả: 0 kiểm tra hỏng`, năm dòng `INFO` có kích thước ảnh và dung lượng như Bước 4. Ghi toàn bộ đầu ra.

- [ ] **Bước 6: Toàn workspace và wasm** (có thể mất 15 phút; timeout 900000 hoặc chạy nền và đợi bằng kiểm tra tệp log). `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test --workspace -j 2 -- --test-threads=1`. Kỳ vọng: mọi binary `test result: ok`; tổng **214** test (182 trước đó cộng 32 của `edp-export`); ghi số test từng binary (gồm `edp_export` 32). Sau đó: `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String "edp-export|webp|tiff|moxcms|jpeg-encoder"` (kỳ vọng không có dòng); `(Get-Item target\wasm32-unknown-unknown\release\edp_wasm.wasm).Length` (kỳ vọng 1775490).

- [ ] **Bước 7: Viết `docs/gd1/GD1d1-results.md`** (tiếng Việt, UTF-8 không BOM, công cụ Write), cùng khung với `docs/gd2/GD2a-results.md` (đọc tệp đó để theo cấu trúc). Nội dung:
  - Đầu: ngày 2026-11-12; spec; plan; máy; phiên bản thư viện (`png` 0.18.1, `tiff` 0.11.3, `jpeg-encoder` 0.7.1, `webp` 0.3.1, `moxcms` 0.9.2) và giấy phép (bảng spec mục 2).
  - **Bảng tiêu chí ra** (spec mục 6), cột `# | Tiêu chí | Kết quả | Bằng chứng`:
    1. test workspace (ba biến môi trường) và build wasm32 đạt; wasm không đổi; `cargo tree` của `edp-wasm` không có `edp-export` — PASS nếu Bước 6 như kỳ vọng.
    2. test đơn vị 32 đạt, gồm quy tắc GPS cho bốn định dạng và các bất biến — PASS nếu Task 1 Bước 12 như kỳ vọng.
    3. `verify_export.py` đạt (TIFF 16-bit không nén, LZW, Deflate, BigTIFF và PNG-16 giống từng bit; PNG-8 dưới 1,5 mức; ICC là sRGB; EXIF đúng, không số seri; GPS đúng BR-003 từng định dạng; thu nhỏ khớp Pillow) — PASS nếu Bước 2 và 3 đạt; ghi ΔE2000 và PSNR của JPEG, WebP (ghi nhận).
    4. giới hạn kích thước (`EXPORT_TOO_LARGE`) — PASS nếu test `check_size_limits_and_codes` của Task 1 đạt (WebP 16384, JPEG 65536, TIFF `BigTiff::Never` vượt 2^32).
    5. `export_demo` chạy trên 5 ảnh, đủ 5 tệp mỗi ảnh; `check_demo.py` đạt — PASS nếu Bước 4 và 5 đạt; ghi bảng thời gian và dung lượng (ghi nhận, DEC-018).
    6. Chủ dự án chạy phép thử Affinity — **PENDING_OWNER** (bộ tệp ở `target\review\d1\affinity`; hướng dẫn `docs/gd1/GD1d1-huong-dan-thu-affinity.md` do controller viết).
    7. Tài liệu — "chờ Task 4".
    Dòng tổng theo kết quả thật (đếm lại).
  - Mục **Kết quả đo**: kích thước 10 tệp tổng hợp và 10 tệp bảng màu (Bước 1 và 3); `INFO` của `verify_export.py` (Bước 2 và 3); bảng thời gian và dung lượng của `export_demo` (Bước 4); số test từng binary (Bước 6); kích thước wasm.
  - Mục **Khai báo giới hạn và điểm lệch**: chép nguyên bảng 13 điểm của plan.
  - Mục **Phát hiện**: (1) mọi tệp 16-bit giống từng bit qua ba bộ giải mã (tifffile, OpenCV libtiff, OpenCV libpng); (2) Pillow đọc TIFF 16-bit RGB về 8-bit và `tifffile` không giải LZW nên script chọn công cụ theo khả năng; (3) JSON `edp-raw-cli` có `gps` giả toàn số 0 cho tệp không có GPS (khai báo điểm 8; dòng `GPS trong metadata: false` ở Bước 4 cho thấy `edp-export` đã loại); (4) chi phí thời gian từng bước (từ Bước 4).
  - Mục **Việc chờ chủ dự án**: chạy phép thử Affinity (hướng dẫn do controller viết) và quyết định kết quả.

- [ ] **Bước 8: Viết `docs/gd1/GD1d1.json`** (UTF-8 không BOM, Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd1/GD1d1.json',encoding='utf-8'))"`): khóa `phase` ("GD1d1"), `date`, `criteria` (c1 đến c7; c5 là `"PASS"` hoặc theo kết quả, c6 là `"PENDING_OWNER"`, c7 là `"PENDING"`), `criteria_notes`, `numbers` (số test theo binary; kích thước tệp; ΔE2000 và PSNR; thời gian `export_demo`; wasm byte), `findings`, `pending_owner` (mảng: thử Affinity).

- [ ] **Bước 9: Kiểm baseline không đổi.** `py -3 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo (kỳ vọng `brd.md` bằng `brd-v0.10.md`, tương tự `srs`, `diagrams`).

- [ ] **Bước 10: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.

---

## Cổng duyệt của chủ dự án (controller làm, không giao cho subagent)

Sau Task 3, controller kiểm lại độc lập, viết `docs/gd1/GD1d1-huong-dan-thu-affinity.md` và công cụ so ΔE2000 `tools/export/affinity_compare.py`, mời chủ dự án mở các tệp ở `target\review\d1\affinity` trong Affinity 3.3.3, xuất lại từng tệp thành TIFF 16-bit (không ghi đè đầu vào) vào một thư mục (ví dụ `spikes\out\d1`), rồi so ΔE2000 với bảng màu gốc theo cách S-3. Task 4 chỉ chạy sau khi có kết quả; controller điền kết quả vào brief Task 4.

---

### Task 4 (chạy sau khi chủ dự án chạy phép thử Affinity): ghi kết quả và đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 3 và kết quả Affinity do controller cho trong brief. Produces: `GD1d1-results.md` và `GD1d1.json` cập nhật (tiêu chí 6, 7); `docs/specs/export-spec.md`, `docs/architecture/architecture.md` cập nhật. Không đổi mã.

- [ ] **Bước 1:** Cập nhật `docs/gd1/GD1d1-results.md` và `GD1d1.json`: tiêu chí 6 theo kết quả controller ghi trong brief (số ΔE2000 từng tệp Affinity, ICC v4 có được chấp nhận không, Affinity đọc TIFF nén và BigTIFF không; kèm điều kiện khai báo nếu có); tiêu chí 7 `PASS`; dòng tổng; bỏ mục "Việc chờ" và ghi "Việc còn mở" (các sub-project (d1b) đến (d6) ở spec mục 8; nén TIFF mặc định chờ kết quả Affinity; JSON `gps` giả của `edp-raw`; thử trên ảnh thật có GPS).
- [ ] **Bước 2:** Cập nhật `docs/specs/export-spec.md`: đọc tệp rồi thêm **trước** mục `## 8. Lỗi và giới hạn` một đoạn `Cập nhật 2026-11-12 theo GĐ1d1 (docs/gd1/GD1d1-results.md):` (không sửa các bảng cũ), nêu: đã cài và kiểm chứng độc lập (TIFF 16-bit, PNG, JPEG, WebP cho đích sRGB, ICC sRGB của `moxcms`, EXIF tối thiểu và quy tắc GPS, thu nhỏ Lanczos3 tuyến tính, nén TIFF LZW và Deflate, BigTIFF), kết quả Affinity do controller ghi, và phần chưa làm (các không gian màu khác, `.cube`, DNG, XMP, ZIP, hạn 7 ngày, API, UI).
- [ ] **Bước 3:** Cập nhật `docs/architecture/architecture.md`: đọc tệp rồi dùng Edit thay dòng bảng của `edp-export` (dòng bắt đầu bằng ``| `edp-export` | JPEG/PNG/WebP/TIFF16, Linear DNG, DNG gốc, XMP, .cube | mozjpeg, libwebp, tiff, dnglab |``) bằng cùng dòng có thêm ở cuối ô thứ ba (danh sách thư viện): ` (GĐ1d1 đã cài phần xuất chính xác sRGB bằng `png`, `tiff`, `jpeg-encoder`, `webp` (libwebp) và `moxcms` thay cho `mozjpeg`; phần còn lại chưa cài, `docs/gd1/GD1d1-results.md`)`.
- [ ] **Bước 4:** Kiểm baseline không đổi (lệnh Task 3 Bước 9) và **báo cáo** vào tệp báo cáo.
