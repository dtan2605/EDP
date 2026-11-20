# GĐ2e — Đường auto-edit trọn gói (`edp-auto`): thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-14 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-14: "duyệt", gồm yêu cầu chọn nhiều định dạng xuất).** Khi brainstorm (2026-11-14) chủ dự án chọn: hướng "đường auto-edit trọn gói" (trước máy chủ, giao diện, chỉnh cục bộ, xuất `.cube`); đầu ra mỗi ảnh gồm ảnh xuất đầy đủ độ phân giải, Recipe JSON kèm báo cáo số liệu và bản xem trước thu nhỏ; mỗi lần chạy một chủ đề (không chạy cả 5 chủ đề cùng lúc); duyệt thiết kế 6 phần ("duyệt") |
| Thuộc | GĐ2 (tự động chỉnh); nối GĐ1 (engine, xuất, giải mã RAW) với GĐ2a đến GĐ2d (phân tích, Theme, cân bằng trắng, tỷ lệ da) |
| Dựa trên | FR-006, FR-007, FR-010, FR-026, FR-027, FR-030, NFR-010, NFR-011, NFR-015 (`docs/srs/srs.md`); ADR-003, ADR-005, ADR-006, ADR-009, ADR-012 (`docs/architecture/architecture.md`); `docs/specs/export-spec.md`; spec và kết quả GĐ1c, GĐ1d1, GĐ1d1b, GĐ2a đến GĐ2d |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu và phạm vi

Có một chương trình dòng lệnh `edp-auto` nhận ảnh RAW (một tệp hoặc cả thư mục) và **một chủ đề**, rồi cho ra với mỗi ảnh: ảnh đã chỉnh **đầy đủ độ phân giải**, một **bản xem trước** thu nhỏ, **Recipe JSON** (nguồn sự thật, ADR-006) và **báo cáo số liệu**. Đây là lần đầu các phần đã làm riêng lẻ (giải mã, phân tích, Theme, cân bằng trắng, tỷ lệ da, render, xuất) chạy thành một chuỗi duy nhất trên ảnh thật nguyên độ phân giải.

**Trong phạm vi:**
- crate `edp-auto` (chỉ native): thư viện (`Session`, xử lý từng ảnh) và chương trình `edp-auto`;
- giải mã trong tiến trình con có giới hạn (`decode_isolated`), phân tích và áp chủ đề trên ảnh đầy đủ (có `skin_fraction` nếu có model), render nguyên độ phân giải theo tile, xuất JPEG (mặc định), PNG (8 hoặc 16-bit), TIFF 16-bit, WebP ở các không gian màu `edp-export` cho phép, **một hoặc nhiều định dạng trong cùng một lần chạy** (chủ dự án yêu cầu 2026-11-14: render một lần, xuất từng định dạng đã chọn) kèm chất lượng JPEG và WebP chỉnh được;
- bản xem trước; tùy chọn bản "trước" (chỉ chuẩn hóa phơi sáng) để so sánh;
- chạy cả thư mục tuần tự, ảnh lỗi không dừng cả lô, `summary.csv`;
- công cụ kiểm độc lập bằng Python (Pillow) và chạy thử trên **42 ảnh RAW** (5 RAW cũ: `nef`, `arw`, `cr2`, `cr3`, `r6`, và 37 ảnh bổ sung, spec GĐ2d D7); ảnh `white` là JPG (đã tone màu) nên không thuộc phạm vi (`edp-raw` chỉ giải mã RAW).

**Ngoài phạm vi:**
- máy chủ, tài khoản, hàng đợi, API, giao diện (FR-001 đến FR-005, FR-011 đến FR-013 phần máy chủ), xem trước trên trình duyệt (WASM);
- chạy song song nhiều ảnh, nhiều GPU, quota;
- chủ đề cá nhân, đọc chủ đề từ tệp ngoài (chỉ 5 chủ đề có sẵn), lệnh câu chữ;
- xuất `.cube`, Linear DNG, DNG kèm XMP (FR-028, FR-029), mask vùng và lớp (FR-018);
- đặt chỉ tiêu hiệu năng (Q-009 vẫn hoãn; chỉ **đo và ghi** thời gian);
- đánh giá **thẩm mỹ** (không có đáp án đúng; chỉ chủ dự án xem).

Hệ quả: FR-010 (tự động chỉnh theo chủ đề) lần đầu chạy được từ đầu đến cuối trên ảnh thật; SRS vẫn đúng, không cần Change Request.

## 2. Dữ kiện đã có (controller, 2026-11-14)

- **Các khối đã có** (chữ ký đọc từ mã): `edp_raw::decode_isolated(cli, raw, out_dir, &DecodeOptions, &Limits) -> Result<Isolated, RawError>` (`Isolated { info: RawInfo, f32_path, json_path, elapsed, ... }`, `Limits { timeout, max_memory }`); `edp_analyze::analyze`; `edp_theme::{builtin_themes, auto_edit, auto_edit_with_skin}`; `edp_mask::SkinModel::{load, estimate}`; `edp_engine::Renderer::{new(&AdapterSelector), render_tiled_with(recipe, lut, image, tile_w, tile_h, RenderOpts { scale, output })}`; `edp_export::{resize_linear, export(&ImageBuf, &ExportMeta, &ExportOptions), Format::{jpeg, png, tiff16, webp}, check_color_space}`.
- **Ảnh sau giải mã đã được xoay** (`RawInfo.orientation_flip`: hướng của tệp "đã áp một lần khi giải mã"; `width` và `height` là sau khi xoay); `ExportMeta` không có trường hướng nên EXIF hướng là mặc định.
- `ExportMeta` có `make`, `model`, `iso`, `shutter_s`, `aperture`, `focal_length_mm`, `capture_time_unix`, `gps`; **không có số seri** (CLAUDE.md quy tắc 9); GPS chỉ vào TIFF và chỉ khi hợp lệ (FR-030, GĐ1d1). `RawInfo.gps` và `ExportMeta.gps` là hai kiểu `Gps` khác nhau (cần chuyển đổi); ghi chú GĐ1d1: JSON của `edp-raw-cli` có `gps` toàn số 0 cho tệp không có GPS, `edp-export` loại GPS không hợp lệ.
- **Đo khả thi (controller, 2026-11-14, thư mục thử `E:\tools\probe\gd2d`, mã ném đi `fullres_probe.rs`):** ảnh `x01` (Canon EOS 5DS R, 8736 × 5856 = 51,2 MP, f32 585 MB) render **nguyên độ phân giải** bằng `render_tiled_with` trên NVIDIA RTX 3050 (Vulkan): tile 1024 mất 22,98 giây, tile 2048 mất 18,78 giây; xuất JPEG (92, 4:4:4) 5,16 đến 6,06 giây, 14,2 MB; `auto_edit` không có `skin_fraction` 1,06 đến 1,32 giây; khởi tạo GPU 0,4 đến 0,5 giây; giải mã `Rebuild(7)` bằng `edp-raw-cli` bản debug 19,5 giây. Chưa đo chuỗi hoàn chỉnh. Đây là bằng chứng rằng render nguyên độ phân giải không vượt bộ nhớ GPU 4 GB ở ảnh lớn nhất của bộ ảnh hiện có.
- **Đo ở GĐ2d:** `skin_fraction` (CPU) khoảng 5 giây cho ảnh 40 đến 60 MP (gồm chuẩn bị ảnh); nạp model khoảng 0,2 giây; bộ ảnh mở rộng 37 RAW (26 ARW ILCE-7RM3, 8 ARW ILCE-7M4, 2 CR2 EOS 5D Mark IV, 1 CR2 EOS 5DS R) chạy được qua `tools/mask/skin_extended.py`.
- `RenderOpts.scale` đã có cho ảnh thu nhỏ trước khi render (các tác vụ chi tiết như clarity, sharpen, khử nhiễu co theo tỷ lệ; GĐ1d1), và `resize_linear` Lanczos3 trong không gian tuyến tính.
- Ổ C chỉ còn khoảng 4,7 GB trống (CLAUDE.md); tệp `.f32` tạm của một ảnh 50 MP khoảng 0,6 GB.

## 3. Thiết kế

### 3.1 Crate `edp-auto` (chỉ native, không vào `edp-wasm`)

Phụ thuộc: `edp-core`, `edp-raw`, `edp-analyze`, `edp-theme`, `edp-mask`, `edp-engine`, `edp-export`, `serde_json`, `pollster` (chặn đợi hàm async của engine). Tên chương trình `edp-auto`. Không thêm thuật toán ảnh mới: chỉ nối.

```rust
pub struct SessionOptions { pub raw_cli: PathBuf, pub models_dir: Option<PathBuf> /* None = không dùng model da */, pub tmp_dir: PathBuf }
pub struct Session { /* Renderer (NVIDIA Vulkan), Option<SkinModel>, đường dẫn raw_cli, tmp_dir */ }
pub struct Job {
    pub theme: Theme, pub out_dir: PathBuf, pub formats: Vec<Format> /* đuôi tệp khác nhau, ít nhất một */, pub space: ColorSpace,
    pub preview_long_edge: Option<u32> /* None = không xuất bản xem trước */, pub with_baseline: bool,
    pub overwrite: bool, pub use_skin: bool, pub highlight: HighlightMode, pub tile: u32, pub limits: Limits,
}
pub enum Status { Ok, SkippedExists, Failed }
pub struct Outcome { pub status: Status, pub stem: String, pub report: serde_json::Value /* nội dung report.json */ , pub files: Vec<PathBuf> }
impl Session {
    pub fn new(o: &SessionOptions) -> Result<Session, AutoError>;       // nạp GPU và model một lần
    pub fn process(&mut self, input: &Path, job: &Job) -> Outcome;       // không panic: lỗi từng ảnh thành Status::Failed kèm mã
}
```

`Session::new` thất bại nếu không có adapter NVIDIA Vulkan (ADR-009: chuẩn so sánh; không tự lùi sang adapter khác). Thiếu model da (không đặt `models_dir`, hoặc tệp thiếu, hoặc băm sai) **không** làm hỏng phiên: chạy tiếp không có `skin_fraction` và mỗi báo cáo ghi lý do (luật `protect-skin` bị bỏ qua như GĐ2d); nếu chủ dự án truyền `--models` tường minh mà nạp lỗi thì báo lỗi và dừng (không lùi im lặng).

### 3.2 Luồng cho mỗi ảnh (`Session::process`)

1. **Kiểm tên đầu ra:** nếu **ít nhất một** tệp đầu ra (`<stem>.<chủ đề>.<đuôi>` của bất kỳ định dạng đã chọn, Recipe hoặc báo cáo) đã có và không `overwrite` thì `SkippedExists`, không làm gì (không ghi đè im lặng). Nếu hai đầu vào trong một lô trùng `stem` (khác thư mục) thì ảnh sau `Failed` với mã `AUTO_OUTPUT_COLLISION` (không ghi đè im lặng).
2. **Giải mã** bằng `decode_isolated` (mặc định `Rebuild(7)`, GĐ1c2) vào `tmp_dir`; `Limits` mặc định timeout 600 giây và `max_memory` 12 GiB (đề xuất; chỉnh được); đọc `.f32` và `.json`; **xóa `.f32` và `.json` tạm ngay sau khi nạp vào bộ nhớ (kể cả khi lỗi)**.
3. **Phân tích và Recipe:** `auto_edit_with_skin` với hàm gọi `SkinModel::estimate` (nếu có model) trên ảnh đầy đủ; kết quả `ThemeResult { recipe, analysis, rules, clamped, notes }`.
4. **Render đầy đủ:** `render_tiled_with(&recipe, None, &image, tile, tile, RenderOpts { scale: 1.0, output: space })`, mặc định `tile = 2048`.
5. **Xuất** bằng `edp_export::export` **cho từng định dạng trong `formats`** (cùng một ảnh đã render, nên thêm định dạng chỉ tốn thêm thời gian mã hóa), với `ExportMeta` lấy từ `RawInfo` (hãng, model, ISO, tốc độ, khẩu độ, tiêu cự, thời điểm chụp, GPS đã chuyển kiểu) và `ExportOptions { format, color_space }`; kiểm **mọi** tổ hợp (định dạng, không gian màu) bằng `check_color_space` và chất lượng JPEG, WebP bằng kiểm tra của `edp-export` **trước khi giải mã** (ở bước kiểm tùy chọn). Một định dạng xuất lỗi thì ảnh đó `Failed` (các tệp đã ghi được giữ, ghi mã lỗi), ảnh sau vẫn chạy.
6. **Bản xem trước** (nếu bật): `resize_linear(&image, long_edge)` rồi render với `RenderOpts { scale: long_edge / cạnh dài gốc, output: Srgb }` và xuất JPEG sRGB (chất lượng 85, 4:4:4, không progressive; đề xuất). Bản xem trước luôn là sRGB bất kể `--space` của ảnh xuất.
7. **Bản "trước"** (nếu `with_baseline`): Recipe `{"base":{"exposure": EV chuẩn hóa}}` (như `theme_review`), cùng cỡ và cách xuất của bản xem trước: `<stem>.<chủ đề>.baseline.preview.jpg`.
8. **Ghi** Recipe JSON (`serde_json::to_string_pretty`) và báo cáo; giải phóng bộ nhớ ảnh trước khi sang ảnh sau.

Mọi bước tính giờ riêng (giải mã, phân tích gồm tỷ lệ da, render, xuất, xem trước); bộ nhớ đỉnh của tiến trình giải mã lấy từ `Isolated`.

### 3.3 Tệp đầu ra và báo cáo

Trong `--out`, với mỗi ảnh có `stem` (tên tệp bỏ đuôi) và chủ đề `T`:

| Tệp | Nội dung |
|---|---|
| `<stem>.<T>.jpg`, `.png`, `.tif`, `.webp` (mỗi định dạng đã chọn một tệp) | ảnh đã chỉnh, độ phân giải bằng ảnh giải mã; `png8` và `png16` cùng đuôi `.png` nên **không chọn cả hai trong một lần chạy** |
| `<stem>.<T>.preview.jpg` | bản xem trước sRGB, cạnh dài `--preview-long-edge` (mặc định 1280) |
| `<stem>.<T>.baseline.preview.jpg` | (chỉ với `--with-baseline`) bản "trước" |
| `<stem>.<T>.recipe.json` | Recipe cuối (đã kẹp, có `theme {id, version}`) |
| `<stem>.<T>.report.json` | báo cáo: `status`, `theme {id, version}`, `source {make, model, width, height}` (**không** số seri, **không** GPS), `decode {highlight_mode, highlight_gain, seconds, peak_memory_bytes}`, `analysis {exposure_ev, wb {...}, skin_fraction}`, `rules [{id, status}]`, `notes`, `clamped`, `outputs [{format, color_space, width, height, bytes, file}]` (mỗi định dạng một phần tử), `timings_seconds {decode, analyze, render, export, preview, total}`, `error {code, detail}` khi lỗi |
| `summary.csv` (một tệp cho cả lô) | `stem, status, error_code, formats, width, height, skin_fraction, exposure_ev, wb_applied, total_seconds` (`formats` nối bằng dấu chấm phẩy, ví dụ `jpeg;webp`) |

Báo cáo và `summary.csv` ghi `stem` (tên tệp) vì ở đây là công cụ cục bộ; **tài liệu của dự án** (kết quả GĐ2e) chỉ dùng mã `xNN` cho ảnh bổ sung (spec GĐ2d D7).

### 3.4 Chạy cả lô và lỗi

- Đầu vào: một hoặc nhiều đường dẫn; thư mục được quét **không đệ quy**, lấy tệp có đuôi `.nef`, `.arw`, `.cr2`, `.cr3` (không phân biệt hoa thường; các hãng ưu tiên, DEC-007; không `.dng` vì chưa kiểm), sắp theo tên.
- Xử lý **tuần tự**, một ảnh một lúc (một `.f32` tạm một lúc). Ảnh lỗi (`RAW_UNSUPPORTED`, `RAW_DECODE_LIMIT`, lỗi render, lỗi xuất, `AUTO_OUTPUT_COLLISION`) ghi `Failed` với mã và đi tiếp; lỗi đọc đầu vào nói chung (không có đường dẫn) thoát ngay.
- Mã thoát: 0 nếu không ảnh nào `Failed` (`SkippedExists` tính là đạt); 1 nếu có ảnh `Failed`; 64 nếu sai tham số (như `edp-raw-cli`).
- Tùy chọn chưa hợp lệ (định dạng với không gian màu không cho phép, chủ đề không có, `--tile` bằng 0, thư mục ra không tạo được) bị phát hiện **trước khi xử lý ảnh đầu tiên**, in lý do và thoát 64.

### 3.5 Dòng lệnh

`edp-auto <đầu vào>... --theme <id> --out <thư mục>` và tùy chọn (mọi giá trị mặc định là đề xuất của trợ lý):

| Tùy chọn | Mặc định | Ý nghĩa |
|---|---|---|
| `--theme <id>` | **bắt buộc** | một trong 5 chủ đề có sẵn; `--list-themes` in danh sách |
| `--format <danh sách>` | `jpeg` | một hoặc nhiều giá trị `jpeg`, `png8`, `png16`, `tiff16`, `webp`, ngăn bằng dấu phẩy (ví dụ `--format jpeg,webp,tiff16`); đuôi tệp phải khác nhau (không `png8` cùng `png16`); `jpeg` = 4:4:4, progressive |
| `--jpeg-quality N` | 92 | chất lượng JPEG (khoảng cho phép theo `edp-export`) |
| `--webp-quality N` | 90 | chất lượng WebP lossy (khoảng cho phép theo `edp-export`) |
| `--space srgb\|display-p3\|adobergb\|prophoto\|rec2020` | `srgb` | một không gian màu cho mọi định dạng của lần chạy; ràng buộc theo `check_color_space` (PNG 8-bit, JPEG, WebP chỉ sRGB, Display P3, AdobeRGB; TIFF 16-bit và PNG 16-bit mọi đích): chọn tổ hợp không hợp lệ thì thoát 64 trước khi xử lý |
| `--preview-long-edge N` / `--no-preview` | 1280 / bật | cạnh dài bản xem trước |
| `--with-baseline` | tắt | thêm bản "trước" |
| `--no-skin` | tắt | không dùng model da |
| `--models <thư mục>` | `models` (cạnh thư mục làm việc) | thư mục có `selfie_multiclass_256x256.onnx` |
| `--raw-cli <đường dẫn>` | `EDP_RAW_CLI` rồi `edp-raw-cli.exe` cạnh `edp-auto.exe` | chương trình giải mã |
| `--highlight clip\|rebuild3..rebuild9` | `rebuild7` | như GĐ1c2 |
| `--tile N` | 2048 | cạnh tile render |
| `--timeout-s N`, `--max-memory-gb N` | 600, 12 | giới hạn giải mã |
| `--tmp <thư mục>` | `<out>/.edp-tmp` | nơi đặt `.f32` tạm (không đặt ở ổ C: còn ít chỗ) |
| `--overwrite` | tắt | ghi đè đầu ra đã có |

Cần `E:\msys64\mingw64\bin` trong PATH để `edp-raw-cli` nạp LibRaw (`. E:\tools\edp-env.ps1`); tài liệu hướng dẫn ghi rõ.

### 3.6 Kiểm chứng

1. **Test đơn vị `edp-auto`** (không cần GPU hay RAW): quét thư mục (đuôi, không đệ quy, sắp xếp), đặt tên đầu ra và va chạm tên, kiểm tùy chọn (danh sách định dạng: tách dấu phẩy, giá trị lạ, trùng đuôi như `png8,png16`, tổ hợp định dạng và không gian màu không hợp lệ, chất lượng ngoài khoảng, chủ đề không có), logic bỏ qua khi đã có đầu ra, định dạng `summary.csv` và `report.json` (khóa bắt buộc, không có seri hay GPS), mã thoát.
2. **Test tích hợp** (cần GPU và `EDP_RAW_SAMPLES`; thiếu thì test HỎNG, không bỏ qua): chạy `Session::process` trên một mẫu `.nef` nhỏ nhất (mẫu có sẵn của S-1) với một chủ đề **và bốn định dạng cùng lúc** (`jpeg`, `png16`, `tiff16`, `webp`; sRGB): có đủ tệp đầu ra cho từng định dạng; kích thước ảnh xuất bằng kích thước giải mã ở mọi định dạng; chạy thêm `png8` riêng để kiểm PNG 8-bit; `Recipe` đọc lại được và hợp lệ theo `recipe.schema.json`; tệp tạm `.f32` đã bị xóa.
3. **Kiểm độc lập bằng Python** (`tools/auto/check_outputs.py`, Pillow, không dùng mã Rust): với mọi ảnh đầu ra (mọi định dạng đã chọn; Pillow mở được JPEG, PNG, WebP, TIFF 16-bit): mở được; kích thước khớp `report.json`; có hồ sơ ICC đúng tên của không gian màu; EXIF có hãng, model, ISO; **không có GPS ở JPEG, PNG, WebP**; không có số seri; bản xem trước đúng cạnh dài.
4. **Nhất quán độ phân giải** (cùng script; **điều chỉnh 2026-11-14 theo số đo khi dựng thử, mục 3.7**): thu nhỏ ảnh xuất đầy đủ 8-bit sRGB về cỡ bản xem trước (BOX, trong ánh sáng tuyến tính, giống cách bản xem trước được làm) rồi so với bản xem trước: in sai khác tuyệt đối trung bình và phân vị 99 theo từng ảnh, kèm số khi thu nhỏ thẳng trên giá trị sRGB để so sánh. Bản xem trước là **xấp xỉ** (thu nhỏ rồi chỉnh), nên đây là phép **đo và ghi nhận**; tiêu chí thô để bắt lỗi nặng (sai hướng, sai phơi sáng, sai chủ đề, lệch vị trí): trung bình ≤ 10 bậc 8-bit cho mọi ảnh. Ngưỡng 3 bậc của bản đầu bị bỏ (mục 3.7).
5. **Tất định:** chạy hai lần trên cùng ảnh và cùng chủ đề (hai thư mục ra): Recipe JSON giống từng byte và ảnh xuất giống từng byte (cùng adapter).
6. **Bộ 42 ảnh RAW:** chạy `edp-auto` cho 5 RAW cũ và 37 ảnh bổ sung với chủ đề `neutral-muse` và `--with-baseline`: 42 trên 42 `Ok`, `check_outputs.py` 0 kiểm tra hỏng; ghi thời gian từng bước (trung vị, lớn nhất), bộ nhớ đỉnh giải mã và tổng dung lượng đầu ra; nhận xét về ảnh nào chậm nhất.
7. **wasm:** `edp_wasm.wasm` giữ nguyên 1788272 byte (`edp-auto` không vào `edp-wasm`); `edp-analyze` và `edp-theme` vẫn build `wasm32`.
8. **Duyệt bằng mắt:** chủ dự án xem bản xem trước và bản "trước" của một danh sách ngắn do controller chọn theo số (không theo nội dung), và một vài ảnh xuất đầy đủ phóng to.

### 3.7 Điều chỉnh khi dựng thử (2026-11-14)

Khi chạy `check_outputs.py` trên đầu ra thật (`DSC_0995` 24 MP, nâng +2,17 EV; `r6` 20 MP, hạ −0,82 EV; JPEG 92 so với bản xem trước JPEG 85): trung bình **5,76** và **1,43** bậc 8-bit (p99 lớn nhất 26): ngưỡng 3 bậc của bản đầu không đạt ở `DSC_0995`. Thu nhỏ trong ánh sáng tuyến tính hay trên giá trị sRGB gần như không đổi (5,76 so với 6,01), nên nguyên nhân không phải cách so. Controller tách từng thành phần của Recipe bằng thăm dò (mã ném đi `consistency_probe.rs`, render f32 không qua JPEG, thang 0 đến 255): đầy đủ **3,55** (p99 19,0); không tác vụ chi tiết 2,24; chỉ `base` (phơi sáng và cân bằng trắng) **2,26** (p99 17,8); chỉ sharpen 2,48; chỉ clarity 2,32; chỉ khử nhiễu 3,28. Đối chứng cố tình sai `scale` (1,0): sharpen 3,02 (so với 2,48 khi đúng), nên `scale` **có tác dụng** với sharpen; clarity và khử nhiễu **không đổi** theo `scale` (đúng thiết kế đã có). Kết luận: không có lỗi tỷ lệ; sai khác là do bản chất của phép so (chỉnh phi tuyến, kẹp vùng sáng ở +2,17 EV, không giao hoán với thu nhỏ); khoảng 1 bậc đến từ khử nhiễu chạy trên ảnh đầy đủ khác ảnh đã thu nhỏ. Vì vậy tiêu chí 3 bậc bị thay bằng đo và ghi nhận, kèm ngưỡng thô 10 bậc để bắt lỗi nặng; mọi số ở bộ 42 ảnh được ghi vào kết quả.

## 4. Phạm vi triển khai (task dự kiến, chốt ở plan)

1. Crate `edp-auto`: tùy chọn, quét đầu vào, đặt tên đầu ra, báo cáo, `summary.csv` và test đơn vị.
2. `Session` và `process` (giải mã, phân tích, render, xuất, xem trước) và test tích hợp.
3. Chương trình `edp-auto` (tham số, mã thoát).
4. `tools/auto/check_outputs.py` và chạy thử bộ 6 ảnh cũ.
5. Chạy bộ 42 ảnh RAW (5 cũ và 37 bổ sung), thống kê và kiểm tất định.
6. Toàn workspace, wasm, kết quả `docs/gd2/GD2e-results.md`; hướng dẫn duyệt; cập nhật tài liệu (kiến trúc: thành phần `edp-auto`; `export-spec.md`, CLAUDE.md).

## 5. Câu hỏi mở và quyết định

| # | Điều | Trạng thái |
|---|---|---|
| D1 | Hướng "đường auto-edit trọn gói" trước máy chủ và giao diện | **Đã quyết (chủ dự án)** |
| D2 | Đầu ra: ảnh xuất đầy đủ, Recipe JSON và báo cáo, bản xem trước; một chủ đề mỗi lần; **chọn một hoặc nhiều định dạng xuất (JPEG, PNG, TIFF 16-bit, WebP) trong cùng một lần chạy, chất lượng JPEG và WebP chỉnh được (chủ dự án thêm 2026-11-14)** | **Đã quyết (chủ dự án)** |
| D3 | Mặc định: JPEG sRGB 92, 4:4:4, `Rebuild(7)`, tile 2048, xem trước 1280, `--theme` bắt buộc, bỏ qua tệp đã có, giới hạn giải mã 600 giây và 12 GiB | Đề xuất của trợ lý, đã trình bày (chủ dự án duyệt thiết kế, chưa duyệt riêng từng số) |
| D4 | Tiêu chí nhất quán độ phân giải | Đề xuất ban đầu ≤ 3 bậc bị **thay** bằng đo và ghi nhận kèm ngưỡng thô ≤ 10 bậc (mục 3.7), theo số đo khi dựng thử |
| D5 | Xử lý `.dng` và định dạng khác | Để sau (chưa kiểm; DEC-007) |
| D6 | Tên chương trình `edp-auto` và vị trí `crates/edp-auto` | Đề xuất của trợ lý |

## 6. Rủi ro và giới hạn (khai báo trước)

1. **Chưa có chỉ tiêu hiệu năng** (Q-009): chỉ đo và ghi. Ảnh 50 MP ước tính khoảng 1 phút (giải mã 20 giây, render 19 giây, xuất 5 giây, tỷ lệ da 5 giây, cộng xem trước); bản `edp-raw-cli` debug chậm hơn release (chưa đo release).
2. **Bộ nhớ:** ảnh giải mã f32 (khoảng 0,6 GB ở 51 MP) cộng ảnh render f32 cùng cỡ cộng bộ đệm xuất; cộng tiến trình con giải mã (giới hạn 12 GiB). Chưa đo bộ nhớ đỉnh của cả chuỗi; máy có 24 GB RAM.
3. **Ổ đĩa:** `.f32` tạm khoảng 0,5 đến 0,7 GB mỗi ảnh (xóa ngay); đặt tạm ở ổ E (mặc định `<out>/.edp-tmp`), không ở ổ C (còn khoảng 4,7 GB). Đầu ra 42 ảnh JPEG đầy đủ khoảng 14 MB mỗi ảnh ở ảnh lớn nhất (đo một ảnh).
4. **Chỉ NVIDIA qua Vulkan** (ADR-009): máy khác hoặc không có GPU thì `edp-auto` không chạy (không tự lùi sang WARP, vì kết quả chuẩn so sánh); chưa kiểm adapter khác với ảnh nguyên độ phân giải.
5. **Bản xem trước là xấp xỉ của ảnh đầy đủ** (mục 3.7): `RenderOpts.scale` chỉ dùng cho bán kính sharpen (spec GĐ1b3a mục 3.6, GĐ1d1); clarity và khử nhiễu không co theo `scale` (thiết kế đã có); phần lớn sai khác đến từ việc kẹp vùng sáng và chỉnh phi tuyến không giao hoán với thu nhỏ. Mức khác phụ thuộc ảnh (ảnh nâng nhiều EV khác nhiều hơn).
6. **Không có đáp án đúng về thẩm mỹ:** chỉ chủ dự án xem; các tham số chủ đề, cân bằng trắng và ngưỡng da vẫn là đề xuất chưa hiệu chỉnh trên bộ ảnh lớn (GĐ2b, GĐ2c, GĐ2d).
7. **Ảnh bổ sung có nguồn gốc không rõ** (spec GĐ2d D7): đầu ra chỉ ở máy này; kết quả và tài liệu chỉ dùng mã `xNN`.
8. **GPS và siêu dữ liệu:** GPS chỉ vào TIFF và chỉ khi hợp lệ (FR-030); JPEG, PNG, WebP không có GPS; không có số seri.
9. Tất cả ngưỡng tiêu chí và mặc định là **đề xuất của trợ lý**.

## 7. Tiêu chí ra

| # | Tiêu chí | Cách chứng minh |
|---|---|---|
| 1 | Test đạt, wasm không đổi | `cargo test --workspace` (bốn biến môi trường); `edp-analyze`, `edp-theme` build wasm32; `edp_wasm.wasm` 1788272 byte |
| 2 | Test đơn vị và tích hợp của `edp-auto` (gồm xuất nhiều định dạng cùng lúc) | 3.6 điểm 1 và 2 |
| 3 | Kiểm độc lập bằng Python: 0 kiểm tra hỏng, ảnh xuất ở mọi định dạng đúng kích thước, ICC, EXIF, không GPS ở JPEG, PNG, WebP | 3.6 điểm 3 |
| 4 | Nhất quán độ phân giải: đo và ghi nhận phân bố; mọi ảnh trung bình ≤ 10 bậc 8-bit (ngưỡng thô bắt lỗi nặng) | 3.6 điểm 4, 3.7 |
| 5 | Tất định (Recipe và ảnh giống từng byte) | 3.6 điểm 5 |
| 6 | Bộ 42 ảnh RAW chạy hết: 42 / 42 `Ok`; thời gian và bộ nhớ ghi lại | 3.6 điểm 6 |
| 7 | Tài liệu cập nhật (kiến trúc, `export-spec.md`, CLAUDE.md, hướng dẫn dùng) | kiểm tệp |
| 8 | Chủ dự án duyệt bằng mắt bản xem trước, bản "trước" và ảnh xuất | `PASS` nếu duyệt, có điều kiện khai báo nếu chỉ nhận xét chung hoặc ít ảnh |

Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`.

## 8. Việc để sau

- Nền máy chủ (`edp-api`), tài khoản, hàng đợi, xử lý hàng loạt trên máy chủ (FR-011, FR-012, FR-031), giao diện và xem trước WASM.
- Chạy song song, hàng đợi nhiều ảnh, chỉ tiêu hiệu năng (Q-009) khi có số đo đủ.
- Chủ đề cá nhân, tùy chọn tham số chủ đề trên dòng lệnh, đọc chủ đề từ tệp.
- Chỉnh cục bộ (mask vùng, lớp, làm mịn mép), xuất `.cube`, Linear DNG, DNG kèm XMP.
- Hỗ trợ `.dng` và model máy khác; kiểm adapter ngoài NVIDIA Vulkan với ảnh nguyên độ phân giải.
