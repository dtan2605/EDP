# GĐ1d — Xuất file: sub-project (d1) xuất chính xác (TIFF 16-bit, PNG, JPEG, WebP; đích sRGB) và lộ trình các phần còn lại

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-12 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-12); plan: `docs/superpowers/plans/2026-11-12-edp-gd1d1-export-exact.md` (đã duyệt 2026-11-12; thực thi xong, (d1) đóng 2026-11-12, kết quả: `docs/gd1/GD1d1-results.md`).** Chủ dự án chọn phạm vi (d1) "xuất chính xác, sRGB trước", metadata "EXIF tối thiểu dựng từ dữ liệu có sẵn" và phương án thư viện A, rồi yêu cầu đưa **mọi phần còn lại của (d)** vào spec (nén TIFF, BigTIFF, các không gian màu khác, `.cube`, DNG, XMP, nén ZIP cả lô, hạn 7 ngày, API, UI), ngày 2026-11-12. Nén TIFF và BigTIFF nằm trong (d1) (mục 3); các phần còn lại là sub-project (d1b) đến (d6) ở **mục 8** (phạm vi, dữ kiện, phụ thuộc, câu hỏi mở; thiết kế chi tiết bổ sung khi tới lượt) |
| Thuộc | GĐ1, sub-project (d1) của (d) (xuất file); (a), (b1), (b2), (b3a), (b3b), (c), (c2) đã đóng; GĐ2a (`edp-analyze`) đã đóng |
| Dựa trên | FR-026, FR-027, FR-030, UC-009, BR-003 (`docs/srs/srs.md`); `docs/specs/export-spec.md` mục 1 đến 4, 7, 8 (đề xuất của trợ lý, SRC-004, chưa kiểm chứng trên phần mềm thật); `docs/specs/color-pipeline.md` mục 6; `docs/architecture/architecture.md` (`edp-export`, ADR-005); `docs/spikes/S-3-results.md` (Affinity 3.3.3 đọc đúng `.cube`; TIFF 16-bit đối chứng ΔE2000 0,001); `docs/gd1/GD1b2-results.md` (gamut mapping sRGB); DEC-008, DEC-019, DEC-030, NFR-016 |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu

Tạo crate `edp-export` biến một ảnh đã render (sRGB đã mã hóa, f32 trong [0, 1]) thành tệp **TIFF 16-bit, PNG (8 hoặc 16-bit), JPEG, WebP** cho đích **sRGB**, nhúng profile ICC sRGB và metadata EXIF tối thiểu, áp đúng quy tắc GPS (BR-003), cùng hàm thu nhỏ ảnh tuyến tính (Lanczos) chạy trước khi render. TIFF 16-bit là đường chính cho Affinity (DEC-008, FR-027).

(d1) chỉ gồm **ghi tệp, nén TIFF, BigTIFF và thu nhỏ**. Các không gian màu khác sRGB, `.cube`, Linear DNG, DNG gốc kèm XMP, nén ZIP cả lô, xóa tệp sau 7 ngày, đặt tên tệp, API và UI là các sub-project sau của (d), mô tả ở mục 8.

## 2. Dữ kiện đã đo hoặc đã đọc (controller, 2026-11-12)

**Engine.** `ImageBuf` ra từ engine là sRGB đã mã hóa, f32 (`crates/edp-core/src/image.rs`); gamut mapping cho đích sRGB đã cài ở (b2). Engine không có thu nhỏ; có `RenderOpts.scale` (spec (b3a) mục 3.6): ảnh xem trước thu nhỏ được render với `scale = cạnh dài ra ÷ cạnh dài đầy đủ` để bán kính sharpen đúng. Vì vậy thu nhỏ đầu ra làm **trước** engine, trên ảnh vào tuyến tính Rec.2020 (đúng ý đồ `recipe-theme.md` bước 8b: sharpen sau resize). Ảnh ra đi qua f16 (GĐ1a): "16-bit" thực chất có độ chính xác khoảng 11 bit ở vùng sáng.

**Dữ liệu RAW.** `edp_raw::RawInfo` có `make`, `model`, `iso`, `shutter_s`, `aperture`, `focal_length_mm` (f32), `capture_time_unix: Option<i64>`, `gps: Option<Gps>` (vĩ độ, kinh độ theo độ, phút, giây dạng `[f32; 3]` cùng ký tự hướng, độ cao f32), `orientation_flip` (đã áp một lần khi giải mã). Không có số seri máy (không được ghi vào tệp xuất: CLAUDE.md quy tắc 9) và không có IPTC hay EXIF gốc nguyên khối.

**Thư viện** (đọc từ mã nguồn tải về `E:\tools\probe\exp-research`, `cargo info`):

| Thành phần | Thư viện | Giấy phép | Khả năng đã xác nhận trong mã nguồn |
|---|---|---|---|
| PNG | `png` 0.18.1 | MIT hoặc Apache-2.0 | 8 và 16-bit; ghi iCCP (`Info.icc_profile`) |
| TIFF | `tiff` 0.11.3 | MIT | `RGB16`; thẻ `IccProfile` (34675); `extra_directory` cùng `DirectoryOffset` để ghi thư mục con (`ExifDirectory`, `GpsDirectory`) |
| JPEG | `jpeg-encoder` 0.7.1 | (MIT hoặc Apache-2.0) và IJG | `add_icc_profile`, `add_app_segment`, `set_progressive`, `set_sampling_factor`; thuần Rust |
| WebP | `webp` 0.3.1 (bọc `libwebp-sys` 0.9.6, libwebp C, giấy phép BSD của Google ở `vendor/COPYING`, build bằng `cc`, không cần `cmake`) | MIT hoặc Apache-2.0 (crate) | mã hóa lossy; **không có API ICC hay EXIF** |
| ICC | `moxcms` 0.9.2 | BSD-3-Clause hoặc Apache-2.0 | `ColorProfile::new_srgb().encode()` (cũng có `new_display_p3`, `new_adobe_rgb`, `new_pro_photo_rgb`, `new_bt2020` cho (d1b)) |

Đều cho dùng nội bộ phi thương mại (NFR-016); IJG cần ghi nguồn trong thông tin giấy phép. `little_exif` 0.6.23 bị loại: chỉ nhận WebP lossless hoặc extended. `mozjpeg` (như `architecture.md`) để sau (phương án B): cần build C chưa kiểm.

**ICC sRGB của `moxcms`** (phép thử, 2026-11-12): 616 byte; phiên bản 4.3 (`byte 8 = 4`, `byte 9 = 0x30`); lớp `mntr`, không gian `RGB `, PCS `XYZ `; mô tả "sRGB IEC61966-2.1"; Pillow (`ImageCms`) đọc được; biến đổi sang profile sRGB có sẵn của Pillow trên 4096 mẫu 8-bit lệch tối đa **1 mức**. Rủi ro còn lại: ICC v4 với phần mềm chỉ hỗ trợ v2 (Affinity 3.3.3: chưa biết; phép thử Affinity ở mục 3.8 trả lời).

## 3. Thiết kế

### 3.1 Crate và API

Crate mới `crates/edp-export` (thêm vào `members`), chỉ native (không vào wasm; không phụ thuộc engine hay `edp-raw`). Phụ thuộc: `edp-core`, `png`, `tiff`, `jpeg-encoder`, `webp`, `moxcms` (phiên bản ghim đúng như bảng mục 2).

```rust
pub enum PngDepth { Eight, Sixteen }
pub enum Chroma { C444, C420 }
pub enum TiffCompression { None, Lzw, Deflate }   // LZW và Deflate dùng predictor ngang (horizontal differencing)
pub enum BigTiff { Auto, Always, Never }          // Auto: BigTIFF khi ước lượng dung lượng từ 4 GiB trở lên
pub enum Format {
    Tiff16 { compression: TiffCompression, big_tiff: BigTiff }, // mặc định None, Auto
    Png { depth: PngDepth },
    Jpeg { quality: u8, chroma: Chroma, progressive: bool }, // mặc định 92, C444, true
    Webp { quality: u8 },                                    // mặc định 90, lossy
}
#[non_exhaustive] pub enum ColorSpace { Srgb }              // (d1b) thêm các không gian khác
pub struct ExportOptions { pub format: Format, pub color_space: ColorSpace }
pub struct Gps { pub latitude: [f32; 3], pub latitude_ref: char, pub longitude: [f32; 3], pub longitude_ref: char, pub altitude: f32 }
pub struct ExportMeta { pub make: String, pub model: String, pub iso: f32, pub shutter_s: f32, pub aperture: f32, pub focal_length_mm: f32, pub capture_time_unix: Option<i64>, pub gps: Option<Gps> }
pub enum ExportError { InvalidImage, InvalidOptions(String), TooLarge { limit: String } , Encode(String) }
impl ExportError { pub fn code(&self) -> &'static str } // "EXPORT_TOO_LARGE", "EXPORT_INVALID_COLORSPACE" (dành cho (d1b)), còn lại "EXPORT_FAILED"

pub fn export(img: &edp_core::ImageBuf, meta: &ExportMeta, opts: &ExportOptions) -> Result<Vec<u8>, ExportError>;
pub fn resize_linear(img: &edp_core::ImageBuf, long_edge: u32) -> Result<edp_core::ImageBuf, ExportError>;
pub fn check_size(format: &Format, width: u32, height: u32) -> Result<(), ExportError>; // giới hạn kích thước, `export` gọi trước khi mã hóa; tách riêng để test không cấp phát
```

`export` nhận ảnh sRGB đã mã hóa (giá trị ngoài [0, 1] bị kẹp khi lượng tử hóa). Không có trạng thái ngoài hàm; một luồng.

### 3.2 Lượng tử hóa và dither

- **16-bit (TIFF, PNG-16):** `round(x · 65535)` sau khi kẹp [0, 1]; không dither.
- **8-bit (PNG-8, JPEG, WebP):** giá trị `x ≤ 0` ra đúng 0 và `x ≥ 1` ra đúng 255 (không dither, để vùng đen và trắng đúng không lốm đốm); còn lại `round(x · 255 + n)` rồi kẹp [0, 255], với `n` là nhiễu tam giác (TPDF) trong (−1, 1) mức, **không đổi theo tile và lặp lại được**: `n = u1 + u2 − 1` với `u1`, `u2` ∈ [0, 1) lấy từ hai lần băm số nguyên (cùng hằng seed cố định) của `(x, y, kênh)`. Trung bình của `n` bằng 0 nên không làm lệch độ sáng ở vùng giữa; sai lệch tuyệt đối so với `x · 255` nhỏ hơn 1,5 mức (nhiễu dưới 1 mức cộng làm tròn).

### 3.3 Thu nhỏ trong không gian tuyến tính

`resize_linear(img, long_edge)` chạy trên ảnh **tuyến tính Rec.2020** (đầu vào của engine), **trước khi render**; người gọi render ảnh kết quả với `RenderOpts.scale = long_edge ÷ cạnh dài gốc`. Lanczos3 tách trục (ngang rồi dọc), trọng số chuẩn hóa tổng bằng 1, bán kính tăng theo hệ số thu nhỏ, kẹp biên (lặp pixel biên), tích lũy f32. Kích thước ra: cạnh dài bằng `long_edge`, cạnh còn lại `round(cạnh · long_edge ÷ cạnh dài gốc)` (tối thiểu 1). `long_edge` bằng cạnh dài gốc cho bản sao nguyên; `long_edge` **lớn hơn** cạnh dài gốc trả `InvalidOptions` (không phóng to, export-spec mục 2 chỉ nói cạnh dài tối đa); bằng 0 cũng `InvalidOptions`. Kết quả kẹp không âm (thùy âm của Lanczos); giá trị trên 1 giữ nguyên.

### 3.4 ICC

Mọi tệp nhúng đúng một profile: `moxcms::ColorProfile::new_srgb().encode()` (byte giống nhau ở mọi lần gọi; test kiểm). Vị trí: TIFF thẻ 34675; PNG chunk `iCCP` (không ghi `sRGB` hay `gAMA` vì loại trừ lẫn nhau); JPEG APP2 (`add_icc_profile`); WebP chunk `ICCP`.

### 3.5 EXIF tối thiểu và quy tắc GPS

EXIF do crate tự dựng (khối TIFF little-endian), chỉ gồm các thẻ sau (số thẻ theo đặc tả EXIF của CIPA DC-008 và được kiểm lại bằng trình đọc độc lập ở mục 3.8): IFD0: `Make` 0x010F, `Model` 0x0110, `Orientation` 0x0112 = 1, `ExifIFDPointer` 0x8769, và `GPSInfoIFDPointer` 0x8825 chỉ khi được phép ghi GPS; Exif IFD: `ExposureTime` 0x829A, `FNumber` 0x829D, `ISOSpeedRatings` 0x8827, `ExifVersion` 0x9000 ("0232"), `DateTimeOriginal` 0x9003 (nếu có `capture_time_unix`), `FocalLength` 0x920A, `ColorSpace` 0xA001 = 1 (sRGB); GPS IFD: `GPSVersionID` 0x0000, `GPSLatitudeRef` 0x0001, `GPSLatitude` 0x0002, `GPSLongitudeRef` 0x0003, `GPSLongitude` 0x0004, `GPSAltitudeRef` 0x0005, `GPSAltitude` 0x0006. **Không ghi số seri máy, tên chủ sở hữu, tên ống kính, MakerNote hay IPTC.**

Quy đổi: `ExposureTime`: nếu `shutter_s` dưới 1 thì `1/round(1/shutter_s)`, ngược lại `round(shutter_s·10)/10`; `FNumber` và `FocalLength`: `round(giá trị·10)/10`; `ISOSpeedRatings`: `round(iso)` kẹp [1, 65535] (SHORT); `DateTimeOriginal`: `YYYY:MM:DD HH:MM:SS` từ `capture_time_unix` đọc như UTC (LibRaw không cho múi giờ: xem rủi ro); GPS: độ và phút là rational nguyên (mẫu 1), giây `round(giây·10000)/10000`, độ cao `round(|độ cao|·100)/100` với `GPSAltitudeRef` 0 (trên mực nước biển) hoặc 1 (dưới).

**Quy tắc GPS (BR-003, FR-030):** chỉ `Format::Tiff16` được ghi GPS, và chỉ khi `meta.gps` có mặt và hợp lệ (mọi số hữu hạn, ký tự hướng thuộc N/S và E/W, độ trong [0, 90] hoặc [0, 180], phút và giây trong [0, 60)); GPS không hợp lệ thì **bỏ qua im lặng** (không ghi, không lỗi). JPEG, PNG, WebP **không bao giờ** có GPS, kể cả khi `meta.gps` có.

Vị trí EXIF: TIFF ghi `Make`, `Model`, `Orientation` ở IFD0 và hai thư mục con bằng `extra_directory` cùng `DirectoryOffset` (con trỏ ở IFD0); PNG chunk `eXIf` (khối TIFF) ghi bằng `Writer::write_chunk`; JPEG APP1 với tiền tố `Exif\0\0` (`add_app_segment(1, ...)`); WebP chunk `EXIF` (khối TIFF, không tiền tố).

### 3.6 Từng định dạng

- **TIFF 16-bit:** RGB 3 kênh, 16-bit, không alpha, chunky; thẻ như mục 3.4 và 3.5. **Nén lossless tùy chọn** (`TiffCompression`): `None` (mặc định, vì chưa kiểm Affinity đọc), `Lzw` hoặc `Deflate` (mức mặc định của thư viện), cả hai kèm `Predictor::Horizontal` của `tiff` 0.11.3 (nếu không có predictor thì nén 16-bit không hiệu quả); không nén lossy. **BigTIFF:** `Auto` (mặc định) dùng BigTIFF khi ước lượng dung lượng `w·h·6 + 1 MiB` từ 2^32 byte trở lên, `Always` luôn dùng (để test và để chủ dự án thử Affinity trên tệp nhỏ), `Never` không dùng và trả `TooLarge` khi vượt 2^32 byte (`TiffEncoder::new_big` có sẵn trong `tiff` 0.11.3).
- **PNG:** 8 hoặc 16-bit RGB, mức nén mặc định của thư viện; iCCP và eXIf (mục 3.4, 3.5).
- **JPEG:** `quality` 1 đến 100 (mặc định 92), `Chroma` 4:4:4 hoặc 4:2:0 (mặc định 4:4:4), progressive (mặc định có); mỗi cạnh tối đa 65535 (giới hạn của định dạng), vượt thì `TooLarge`; APP2 ICC và APP1 EXIF (mục 3.4, 3.5).
- **WebP:** lossy, `quality` 1 đến 100 (mặc định 90); mỗi cạnh tối đa **16383** (giới hạn định dạng, export-spec mục 3), vượt thì `TooLarge`. libwebp trả một tệp `RIFF/WEBP` đơn giản chứa chunk `VP8 `; crate tự gói lại thành định dạng mở rộng theo đặc tả RIFF của WebP (https://developers.google.com/speed/webp/docs/riff_container; plan đọc lại đặc tả này trước khi cài): `VP8X` (cờ ICC và EXIF, kích thước canvas trừ 1 theo 24-bit) rồi `ICCP`, chunk ảnh gốc, `EXIF`; sửa kích thước RIFF cho đúng.

### 3.7 Lỗi

`ExportError::code()`: `TooLarge` là `EXPORT_TOO_LARGE` (chỉ do giới hạn định dạng; TIFF chỉ khi `BigTiff::Never`); `InvalidOptions` do không gian màu chưa hỗ trợ (khi (d1b) thêm biến thể) là `EXPORT_INVALID_COLORSPACE`; các lỗi khác `EXPORT_FAILED`. `EXPORT_OOM` thuộc lớp render ở máy chủ, ngoài phạm vi crate này. Mọi hàm trả `Result`, không `panic` trên đầu vào sai (ảnh rỗng, chiều không khớp độ dài dữ liệu, giá trị không hữu hạn: `InvalidImage`).

### 3.8 Kiểm chứng

1. **Test đơn vị** (`edp-export`): lượng tử hóa 16-bit đúng từng mức; dither: ảnh phẳng 0,5 có trung bình 127,5 trong dung sai (chỉ ra 127 hoặc 128), lặp lại từng bit, không đổi khi cắt thành tile, giá trị đúng 0 và 1 ra đúng 0 và 255; `resize_linear`: ảnh phẳng không đổi, dốc tuyến tính giữ trung bình, thu nhỏ đúng kích thước theo công thức, `long_edge` lớn hơn gốc hoặc bằng 0 là `InvalidOptions`, bằng gốc là bản sao, kết quả không âm; EXIF writer: khối TIFF đọc lại đúng (trình phân tích trong test), quy đổi shutter, khẩu độ, ISO đúng; quy tắc GPS cho cả bốn định dạng (kể cả GPS không hợp lệ); lắp WebP RIFF đúng kích thước chunk; mã lỗi.
2. **Giải mã lại bằng công cụ độc lập** (`tools/export/verify_export.py`, Python trong `spikes/.venv`: Pillow 12.3.0 có WebP và littlecms, tifffile 2026.10.15, OpenCV 5.0.0.93 với libtiff và libpng riêng; đã kiểm ngày 2026-11-12: Pillow đọc TIFF 16-bit RGB về 8-bit nên **không dùng cho so từng bit**, `tifffile` không giải LZW vì thiếu `imagecodecs`): với một ảnh tổng hợp xác định, **TIFF 16-bit (không nén, Deflate qua tifffile; LZW, Deflate và BigTIFF qua OpenCV) và PNG-16 (qua OpenCV) giống từng bit** với mảng u16 kỳ vọng; PNG-8 lệch dưới 1,5 mức so với `x·255` (dither, giá trị đúng 0 và 1 ra đúng 0 và 255); JPEG và WebP ghi ΔE2000 và PSNR so với nguồn (ghi nhận, không đặt ngưỡng chất lượng); ICC trích ra là profile sRGB (Pillow đọc được, biến đổi sang sRGB có sẵn lệch tối đa 1 mức); EXIF đọc lại đúng giá trị và **không có** số seri; GPS đúng quy tắc BR-003 ở từng định dạng (tifffile đọc GPS IFD của TIFF); kích thước ảnh và chiều ảnh đúng; **thu nhỏ**: `resize_linear` khớp `Image.resize(LANCZOS)` của Pillow (cùng định nghĩa Lanczos3 và hỗ trợ tăng theo hệ số thu nhỏ) ở phần giữa ảnh trong 2e-5 (bỏ dải biên vì Pillow co hẹp cửa sổ còn `resize_linear` lặp pixel biên) và kết quả không âm.
3. **Ví dụ `export_files`** (`crates/edp-export/examples`): sinh bộ 10 tệp (TIFF không nén, LZW, Deflate, BigTIFF `Always`, TIFF không GPS, PNG-8, PNG-16, JPEG 4:4:4, JPEG 4:2:0, WebP) từ ảnh tổng hợp xác định hoặc từ một nguồn `.f32` bất kỳ, kèm `source.f32`, `meta.json` và (với `--long-edge`) `resized.f32` cho `tools/export/verify_export.py`. **Ví dụ `export_demo`** (ở `crates/edp-engine/examples`, dev-dependency `edp-export`): ảnh vào là tệp `.f32` của `edp-raw-cli` (5 ảnh mẫu), mặc định `--long-edge 2048`, chuẩn hóa phơi sáng bằng `edp-analyze`, thu nhỏ, render bằng engine (`scale` đúng), rồi xuất 5 tệp (TIFF 16-bit, PNG-8, PNG-16, JPEG, WebP) cùng bảng thời gian. Chỉ chủ dự án xem ảnh.
4. **Phép thử Affinity 3.3.3** (cùng cách S-3, AC-FR-027-02): xuất bảng 24 màu của S-3 (`spikes/out/s3/chart_srgb16.tif` đọc ra làm nguồn) ra 8 tệp (TIFF không nén, TIFF LZW, TIFF Deflate, TIFF BigTIFF `Always`, PNG-8, PNG-16, JPEG, WebP); chủ dự án mở từng tệp (cả TIFF 16-bit không nén, LZW, Deflate và BigTIFF `Always` cỡ nhỏ) trong Affinity, xuất TIFF 16-bit (không ghi đè tệp đầu vào), tôi so ΔE2000 với nguồn bằng cách của `spikes/s3_linear_dng/compare_affinity.py`. Đối với JPEG và WebP so với nguồn sẽ gồm sai số nén (ghi nhận). `PENDING_OWNER`.
5. Build `edp-export` không `warning`; `edp-wasm` và `edp-engine` (mã chạy) không phụ thuộc `edp-export` (`cargo tree`).

## 4. Phạm vi

**Trong phạm vi (d1):** crate `edp-export` (mục 3, gồm nén TIFF và BigTIFF), script kiểm `tools/export/verify_export.py` và `tools/export/chart_to_f32.py`, ví dụ `export_files` và `export_demo`, kết quả (`docs/gd1/GD1d1-results.md`, `GD1d1.json`), cập nhật `docs/specs/export-spec.md` (ghi các điểm đã kiểm chứng, giữ nguyên nhãn Đề xuất cho phần chưa làm), `docs/architecture/architecture.md` (xác nhận cài `edp-export` phần chính xác; thư viện thực dùng thay cho `mozjpeg` và `dnglab` ở phần này), `CLAUDE.md`.

**Ngoài phạm vi (d1), có sub-project riêng ở mục 8:** Display P3, AdobeRGB, ProPhoto, Rec.2020 ((d1b)); `.cube` ((d2)); Linear DNG ((d3)); DNG gốc kèm XMP và báo cáo xuất xấp xỉ ((d4)); nén ZIP cả lô, xóa tệp sau 7 ngày, đặt tên tệp `<tên gốc>_edp.<đuôi>` và số thứ tự, job xuất, API ((d5)); hộp thoại xuất trên UI ((d6)); `EXPORT_OOM` (lớp render ở máy chủ, (d5)); xuất lớp cục bộ và mask (cùng với GĐ3). Không sửa BRD, SRS, Diagrams ở (d1) (cài đặt FR-026, FR-027, FR-030 đã duyệt; FR-026 và FR-027 chỉ đạt phần đích sRGB ở (d1)). Các sub-project ở mục 8 có thể cần Change Request (chỗ nào, ghi ở mục đó).

## 5. Rủi ro và giới hạn

1. **ICC v4.** Profile `moxcms` là ICC v4.3; phần mềm chỉ hỗ trợ v2 có thể hiểu sai. Phép thử Affinity (mục 3.8 điểm 4) cho biết với Affinity 3.3.3; nếu hỏng, đổi sang profile v2 tự dựng hoặc nhúng profile sRGB khác (phải kiểm giấy phép).
2. **Độ chính xác "16-bit".** Ảnh render qua f16 nên số mức phân biệt thực khoảng 11 bit ở vùng sáng (số liệu từ GĐ1a); TIFF 16-bit "khớp pixel với bản xem trước" ở mức này, không hơn.
3. **Múi giờ của `DateTimeOriginal`.** `capture_time_unix` đọc như UTC; LibRaw không cung cấp múi giờ, nên giờ ghi có thể lệch múi giờ so với giờ trên máy. Chưa kiểm với tệp thật (cách LibRaw tạo `timestamp` chưa tra).
4. **JPEG 4:4:4 progressive, WebP lossy, TIFF nén (LZW, Deflate) và BigTIFF** chưa thử trong Affinity và trình duyệt ngoài Pillow và OpenCV; kiểm ở mục 3.8 điểm 2 và 4. BigTIFF thật (từ 4 GiB) không thử được với ảnh của dự án; chỉ thử `Always` trên tệp nhỏ.
5. **WebP RIFF tự lắp** là mã tự viết; kiểm bằng Pillow (libwebp thật đọc lại) và test cấu trúc.
6. **Lệch f16 so với engine native:** ảnh vào `export` nhận từ engine GPU có ΔE2000 tối đa 0,11 so với CPU (GĐ1b3b); `export` không thêm sai số ngoài lượng tử hóa.
7. **Thu nhỏ** chỉ kiểm bằng ảnh tổng hợp và so với tham chiếu độc lập trên vài ảnh thật; chất lượng thẩm mỹ do chủ dự án xem ví dụ `export_demo`.
8. **Giấy phép** theo NFR-016: mọi thư viện mục 2 cho dùng nội bộ phi thương mại; chưa có tư vấn pháp lý (RISK-006, RISK-010).
9. Chỉ một tệp mỗi model RAW; ảnh thật chỉ dùng cho `export_demo` và chỉ chủ dự án xem.
10. **GPS giả trong JSON của `edp-raw-cli`.** Với tệp không có GPS (ví dụ Canon EOS R6) JSON vẫn có đối tượng `gps` toàn số 0 và ký tự hướng NUL (đã thấy ở GĐ1c2). `edp-export` bỏ GPS không hợp lệ (ký tự hướng ngoài N/S, E/W) nên không ghi GPS giả vào TIFF; nguyên nhân phía `edp-raw` (cờ `gps_present`) chưa tra, ghi nhận, không sửa ở (d1).
11. PNG-8 dùng dither nên lệch dưới 1,5 mức (không phải ±1) so với `x·255`; chỉ vùng đúng 0 hoặc 1 là chính xác.

## 6. Tiêu chí ra

Kết quả mỗi tiêu chí chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; số đo lấy từ lệnh đã chạy.

1. `cargo test --workspace` (ba biến môi trường hiện hành: `EDP_RAW_SAMPLES`, `EDP_HIGHLIGHT_F32`, `EDP_EXPOSURE_F32`) và build `wasm32` của `edp-wasm` đạt; kích thước wasm không đổi; `cargo tree` của `edp-wasm` không có `edp-export`.
2. Test đơn vị mục 3.8 điểm 1 đạt, gồm quy tắc GPS cho cả bốn định dạng.
3. `tools/export/verify_export.py` đạt: TIFF 16-bit (không nén, LZW, Deflate, BigTIFF `Always`) và PNG-16 giống từng bit; PNG-8 trong ±1 mức; ICC là sRGB; EXIF đúng và không có số seri; GPS đúng BR-003 ở từng định dạng; JPEG và WebP đọc lại được (ghi ΔE2000, PSNR).
4. Giới hạn kích thước: WebP vượt 16383 px, JPEG vượt 65535 px và TIFF `BigTiff::Never` vượt 2^32 byte trả `EXPORT_TOO_LARGE`; `BigTiff::Auto` và `Always` không trả lỗi (test `check_size` với kích thước ảo, không cấp phát thật).
5. `export_demo` chạy trên 5 ảnh mẫu, ra đủ các tệp (TIFF 16-bit, PNG-8, PNG-16, JPEG, WebP) mỗi ảnh; bảng thời gian và dung lượng ghi nhận (DEC-018).
6. **Chủ dự án chạy phép thử Affinity** (mục 3.8 điểm 4) và quyết định kết quả (ΔE2000 của TIFF 16-bit và các tệp còn lại, ICC v4 có được Affinity chấp nhận, Affinity đọc được TIFF nén và BigTIFF không; kết quả quyết định có đổi mặc định nén hay không); trước đó `PENDING_OWNER`.
7. `docs/gd1/GD1d1-results.md` và `GD1d1.json` ghi mọi số đo, khai báo điểm lệch; cập nhật `export-spec.md`, `architecture.md`, `CLAUDE.md`; không sửa BRD, SRS, Diagrams.

## 7. Việc để sau (ngoài (d))

- `mozjpeg` nếu dung lượng JPEG thành vấn đề (phương án B của mục thư viện).
- Xuất lớp cục bộ và mask (cùng GĐ3).
- Mọi phần còn lại của (d) nằm ở mục 8.

## 8. Lộ trình các sub-project còn lại của (d)

**Nguyên tắc.** Mục này **không phải thiết kế chi tiết**: chỉ ghi phạm vi, yêu cầu liên quan, dữ kiện đã có (kèm nguồn), phụ thuộc, câu hỏi mở và tiêu chí sơ bộ cho từng sub-project. Trước khi làm sub-project nào, controller brainstorm với chủ dự án, bổ sung thiết kế chi tiết (mục riêng của spec này hoặc spec mới), chủ dự án duyệt, rồi mới lập plan (CLAUDE.md quy tắc 1 và 2: không điền thay chỗ thiếu thông tin). Câu hỏi thuộc phạm vi yêu cầu sẽ ghi thành `Q-` hoặc `ASM-` trong SRS qua Change Request (skill `ba-toolkit:srs-analysis`, Phase 6) khi tới lượt.

**Thứ tự đề xuất:** (d1) → (d2) → (d1b) → (d3) và (d4) (mỗi cái cần một quyết định riêng của chủ dự án và một spike trước, vì chỉ là yêu cầu Should) → nền máy chủ (ngoài (d), chưa có spec) → (d5) → (d6). Lý do: (d2) nhỏ và đã kiểm chứng trong Affinity (S-3); (d1b) cần sửa engine; DNG và XMP phụ thuộc kiểm chứng phần mềm ngoài; (d5) và (d6) cần máy chủ và giao diện web chưa tồn tại.

### 8.1 (d1b) Các không gian màu khác sRGB

- **Phạm vi:** Display P3, AdobeRGB, ProPhoto, Rec.2020. FR-026 (sRGB, Display P3, AdobeRGB cho 8-bit), FR-027 (sRGB, AdobeRGB, ProPhoto, Rec.2020 cho TIFF 16-bit), `export-spec.md` mục 2 và 4, `EXPORT_INVALID_COLORSPACE` khi định dạng không hỗ trợ không gian đã chọn (8-bit: sRGB, P3, AdobeRGB; thêm ProPhoto, Rec.2020 cho 16-bit).
- **Dữ kiện:** gamut mapping của engine hiện chỉ cho đích sRGB (`docs/gd1/GD1b2-results.md`, Ottosson); `color-pipeline.md` mục 6 đã có bảng đích. Profile của `moxcms` 0.9.2 (đọc `defaults.rs`, 2026-11-12): Display P3 dùng TRC sRGB tham số; AdobeRGB dùng gamma thuần 2,19921875; ProPhoto dùng gamma thuần 1,8 (không có đoạn tuyến tính của ROMM RGB); Rec.2020 dùng TRC Rec.709 tham số. Hàm mã hóa trong engine phải khớp TRC của profile nhúng, nên mỗi đích cần ma trận primaries, TRC và gamut mapping riêng.
- **Phụ thuộc:** thay đổi engine (WGSL và tham chiếu CPU f64, kiểu (b2)) cần spec riêng; (d1).
- **Câu hỏi mở:** (1) không gian màu mặc định cho Affinity (cần số đo: TIFF 16-bit từng không gian mở trong Affinity 3.3.3); (2) ProPhoto dùng gamma thuần 1,8 của `moxcms` hay đoạn tuyến tính của ROMM RGB (cần profile khác hoặc tự dựng); (3) TRC của Rec.2020 (Rec.709 như `moxcms`, hay gamma 2,4); (4) cần gamut mapping cho đích rộng không, hay chỉ kẹp.
- **Tiêu chí sơ bộ:** ΔE2000 độc lập (Pillow `ImageCms`) giữa tệp xuất và nguồn ở từng đích; GPU so CPU trong dung sai `color-pipeline.md` mục 8; phép thử Affinity.

### 8.2 (d2) `.cube`

- **Phạm vi:** LUT 3D 33³ (Đề xuất, `export-spec.md` mục 6.3) bake từ phần toàn cục của Recipe, ghi `.cube` theo quy ước đã kiểm chứng ở S-3 (`spikes/s3_linear_dng/cube.py`: `TITLE`, `LUT_3D_SIZE`, `DOMAIN_MIN`, `DOMAIN_MAX`). Phần `.cube` của FR-029; `color-pipeline.md` mục 5 (LUT) và mục 8 ("Bake .cube so với pipeline đầy đủ, chỉ phần toàn cục: ΔE2000 tối đa nhỏ hơn 1").
- **Dữ kiện:** S-3 (Affinity 3.3.3): `.cube` 33³ áp đúng, LUT identity ΔE2000 0,001, LUT warm 0,0014 so với tham chiếu (`docs/spikes/S-3-results.md`). Phần toàn cục của pipeline là hàm điểm (tone, màu, HSL, color grading, gamut mapping), nên bake có thể dùng chính engine: render ảnh lưới 33³ (1089×33 pixel) với Recipe chỉ có phần toàn cục.
- **Cần quyết khi thiết kế:** ngữ nghĩa của LUT (áp lên ảnh sRGB đã mã hóa của EDP ở trạng thái nào: `base` đã áp, chưa tone?), xử lý giá trị HDR ngoài [0, 1], LUT theo Recipe hiện hành hay theo Theme, đặt tên tệp.
- **Phụ thuộc:** Recipe và engine; không cần (d1).
- **Câu hỏi mở:** kích thước LUT (33 hay 65); `.cube` dùng cho ảnh RAW dev trong Affinity hay cho TIFF đã xuất từ EDP.
- **Tiêu chí sơ bộ:** ΔE2000 tối đa nhỏ hơn 1 so với pipeline đầy đủ (phần toàn cục) trên bộ ảnh; phép thử Affinity như S-3.

### 8.3 (d3) Linear DNG đã bake

- **Phạm vi:** FR-028 (Should, có điều kiện), `export-spec.md` mục 5, AC-FR-028-01 và AC-FR-028-02, `test-plan.md` mục 10 (phương án dự phòng: bỏ Linear DNG, TIFF 16-bit là đường chính xác duy nhất).
- **Dữ kiện (`docs/spikes/S-3-results.md`):** S-3 `FAIL`. DNG của spike mở trong Affinity 3.3.3 lệch ΔE2000 tối đa 16,9 (trung bình 11,6); tắt Tone Curve ở tab Basic còn tối đa 7,16, trung bình 0,585, với 4 ô bão hòa sát biên gam màu; nguyên nhân phần còn lại chưa xác định (ba giả thuyết chưa kiểm: xử lý `ColorMatrix1` và giá trị âm, không gian làm việc của Develop, cách DNG của spike khai báo ma trận); hai DNG chưa qua trình xác thực DNG; chưa thử DNG float 32.
- **Cần trước:** spike S-3b để tìm nguyên nhân (trình xác thực DNG, `ColorMatrix1` hoặc `ForwardMatrix`, 16-bit so với float).
- **Câu hỏi mở cho chủ dự án:** (1) nếu tốt nhất vẫn phải tắt Tone Curve thủ công trong Affinity mới khớp, có chấp nhận "Linear DNG kèm hướng dẫn tắt Tone Curve" hay bỏ (AC-FR-028-01 hiện đòi mở trong Affinity hiển thị khớp; AC-FR-028-02 đã có đường bỏ)? (2) có đáng làm spike S-3b không, vì FR-028 chỉ Should và TIFF 16-bit đã là đường chính (DEC-008)? Đổi FR-028 cần Change Request.

### 8.4 (d4) DNG gốc kèm XMP (chế độ xấp xỉ) và báo cáo xuất

- **Phạm vi:** FR-029 (Should), BR-006, UXP-002, `export-spec.md` mục 6.1, 6.2 và 7, AC-FR-029-01 và AC-FR-029-02. Báo cáo xuất "đã chuyển / xấp xỉ / bỏ qua" làm cùng sub-project này (và áp cho `.cube` ở (d2) nếu có).
- **Dữ kiện:** `rawler` 0.8.0 (thư viện của dnglab; `dnglab` không phải crate) giấy phép **LGPL-2.1** (`cargo info`, 2026-11-12); tên thẻ XMP `crs:` ở `export-spec.md` chưa kiểm chứng trên phần mềm thật; chủ dự án không dùng Photoshop hay ACR (DEC-030); `export-spec.md` mục 1.1 ghi Affinity nhiều khả năng không đọc XMP kiểu Adobe (chưa kiểm chứng).
- **Cần trước:** spike S-6 (LGPL-2.1 có dùng được cho nội bộ phi thương mại, NFR-016, khi liên kết tĩnh trong Rust không; model nào của chủ dự án chuyển được sang DNG; DNG gốc có mở đúng trong Affinity) và spike S-7 (Affinity 3.3.3 có đọc XMP sidecar `crs:` không); cần một phần mềm đọc XMP (Lightroom, ACR hoặc tương đương) để kiểm tên thẻ.
- **Câu hỏi mở cho chủ dự án:** có phần mềm đọc XMP không? Nếu không, FR-029 không kiểm chứng được và giá trị thấp; cân nhắc Change Request hạ ưu tiên hoặc hoãn (FR-029 chỉ Should).

### 8.5 (d5) Lớp máy chủ: job xuất, hàng loạt, nén ZIP, hạn 7 ngày, tên tệp, API

- **Phạm vi:** FR-031, BR-005, UC-009 (luồng xuất cả lô), `export-spec.md` mục 2 (tên tệp `<tên gốc>_edp.<đuôi>`, thêm số thứ tự khi trùng), mục 7 (báo cáo) và mục 8 (`EXPORT_OOM`, `EXPORT_TOO_LARGE`, `EXPORT_INVALID_COLORSPACE`), ADR-010 (batch), `docs/api/openapi.yaml` (đề xuất: `POST /v1/images/{imageId}/exports`, trạng thái job, `GET /v1/exports/{exportId}/download`), `docs/data/data-model.md` (bảng `export`, thư mục `exports/<export_id>/` có hạn).
- **Dữ kiện:** `edp-api` (axum, tokio, sqlx) **chưa tồn tại**; chưa có crate máy chủ, worker, lưu trữ hay tài khoản; số job GPU đồng thời mặc định 1 (`architecture.md`); `zip` 9.5.1 giấy phép MIT (`cargo info`, 2026-11-12; kiểm lại khi tới lượt).
- **Phụ thuộc:** một **sub-project nền máy chủ** (edp-api, tài khoản DEC-017, lưu trữ, hàng đợi job, worker GPU) chưa có spec và phải làm trước; (d1) và các định dạng khác.
- **Câu hỏi mở:** thứ tự giữa nền máy chủ và (d2) đến (d4); cấu hình nơi lưu trữ (FR-033); cách đặt tên khi trùng.
- **Tiêu chí sơ bộ (theo AC):** lô 10 ảnh xuất JPEG ra một tệp ZIP (AC-FR-031-01); tệp quá 7 ngày báo hết hạn và cho xuất lại (AC-FR-031-02); lỗi có mã.

### 8.6 (d6) UI: hộp thoại xuất

- **Phạm vi:** UXP-002, UXP-005, `docs/ux/ui-ux.md` mục 2.4 (hộp thoại xuất: chế độ, định dạng, không gian màu, kích thước, chất lượng; nhãn "Chính xác (đã bake)" và "Chỉnh sửa tiếp (xấp xỉ)"; báo cáo xuất trước khi tải; nút "Xuất lại" khi hết hạn; thông báo hết VRAM), BR-006.
- **Dữ kiện:** giao diện web chưa tồn tại (GĐ2); giao diện tiếng Anh, chuyển được tiếng Việt (DEC-009).
- **Phụ thuộc:** (d5) và nền giao diện web.
- **Câu hỏi mở:** khi người dùng chọn "Affinity" làm ứng dụng đích, đề xuất sẵn TIFF 16-bit và ẩn XMP (`export-spec.md` mục 1.1, Đề xuất): chủ dự án xác nhận.
