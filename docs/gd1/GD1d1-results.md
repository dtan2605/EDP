# GĐ1d1 — Kết quả: xuất file chính xác (`edp-export`, đích sRGB)

Ngày: 2026-11-12. Spec: docs/superpowers/specs/2026-11-12-edp-gd1d1-export-exact-design.md (đã duyệt 2026-11-12). Plan: docs/superpowers/plans/2026-11-12-edp-gd1d1-export-exact.md (tên tệp đúng; brief ghi `edp-gd1d1` không khớp). Kết quả Task 3 (đo số liệu) ghi ở tài liệu này; Task 4 (đóng tài liệu, tiêu chí 6 và 7) ghi sau khi có kết quả thử Affinity.

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB. Rust 1.99.1 `x86_64-pc-windows-gnu`. Các lệnh chạy ngày 2026-11-12 với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`. Cho test workspace: `EDP_RAW_SAMPLES=E:\Project\EDP\spikes\samples`, `EDP_HIGHLIGHT_F32=E:\Project\EDP\target\review\c2\rebuild9.f32`, `EDP_EXPOSURE_F32=E:\Project\EDP\target\review\e1`.

Phiên bản thư viện (`Cargo.toml` gốc, ghim): `png` 0.18.1, `tiff` 0.11.3, `jpeg-encoder` 0.7.1, `webp` 0.3.1 (libwebp C, build bằng `gcc` của MSYS2), `moxcms` 0.9.2.

Giấy phép (spec mục 2, đều cho dùng nội bộ phi thương mại theo NFR-016):

| Thành phần | Thư viện | Giấy phép |
|---|---|---|
| PNG | `png` 0.18.1 | MIT hoặc Apache-2.0 |
| TIFF | `tiff` 0.11.3 | MIT |
| JPEG | `jpeg-encoder` 0.7.1 | (MIT hoặc Apache-2.0) và IJG (cần ghi nguồn) |
| WebP | `webp` 0.3.1 (bọc `libwebp-sys` 0.9.6, libwebp C) | MIT hoặc Apache-2.0 (crate); libwebp: BSD của Google |
| ICC | `moxcms` 0.9.2 | BSD-3-Clause hoặc Apache-2.0 |

## Tiêu chí ra (spec mục 6)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Test workspace (ba biến môi trường) và build wasm32 đạt; wasm không đổi; `cargo tree` của `edp-wasm` không có `edp-export` | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (log `target\review\d1\test_workspace.log`, dòng `EXIT=0`): mọi binary `test result: ok`, không `FAILED`/`panicked`; tổng **214** test (xem Kết quả đo). `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`: `Finished`. `cargo tree -p edp-wasm --target wasm32-unknown-unknown`: 111 dòng, 0 dòng khớp `edp-export|webp|tiff|moxcms|jpeg-encoder`. `edp_wasm.wasm` = 1775490 byte (không đổi). |
| 2 | Test đơn vị 33 đạt, gồm quy tắc GPS cho bốn định dạng và các bất biến | PASS | Lần chạy của Task 3: 32 test đạt (log workspace). Sau khi controller sửa ICC (mục "Cập nhật sau sửa ICC"), thêm test `creation_date_is_fixed_so_exports_are_reproducible`: `cargo test -p edp-export -j 2 -- --test-threads=1`: `test result: ok. 33 passed; 0 failed`. |
| 3 | `verify_export.py` đạt (TIFF 16-bit không nén, LZW, Deflate, BigTIFF và PNG-16 giống từng bit; PNG-8 dưới 1,5 mức; ICC là sRGB; EXIF đúng, không số seri; GPS đúng BR-003; thu nhỏ khớp Pillow) | PASS (kèm lo ngại, xem Phát hiện 4) | Bước 2 (`verify_export.py target\review\d1\synthetic`): `kết quả: 0 kiểm tra hỏng`, mọi dòng `PASS`. Bước 3 (`verify_export.py target\review\d1\affinity`): `kết quả: 0 kiểm tra hỏng`. ΔE2000 và PSNR (ghi nhận): xem mục Kết quả đo. |
| 4 | Giới hạn kích thước (`EXPORT_TOO_LARGE`) | PASS | Test `check_size_limits_and_codes` đạt (trong số test ở tiêu chí 2): WebP 16383, JPEG 65535, TIFF `BigTiff::Never` từ 2^32 byte. |
| 5 | `export_demo` chạy trên 5 ảnh, đủ 5 tệp mỗi ảnh; `check_demo.py` đạt | PASS | Bước 4: 5 khối, mỗi khối đủ `out.tif`, `out8.png`, `out16.png`, `out.jpg`, `out.webp`; EV khớp controller đo (xem bảng dưới). Bước 5 (`check_demo.py target\review\d1`): `kết quả: 0 kiểm tra hỏng`. Bảng thời gian và dung lượng: ghi nhận (DEC-018). |
| 6 | Chủ dự án chạy phép thử Affinity 3.3.3 | PASS (có điều kiện khai báo) | Bộ tệp ở `target\review\d1\affinity` (10 tệp từ bảng màu S-3), xuất lại thành `spikes\out\d1\affinity_export` (đủ 10 tệp). Lệnh đo: `py -3 -X utf8 tools\export\affinity_compare.py target\review\d1\affinity spikes\out\d1\affinity_export`. Bảng số và diễn giải ở mục "Phép thử Affinity 3.3.3" dưới đây. Điều kiện: biên bản chỉ ghi "đã chạy xong", không ghi tên menu thực tế hay cảnh báo hồ sơ màu. |
| 7 | Tài liệu | PASS | `docs/specs/export-spec.md` (đoạn "Cập nhật 2026-11-12 theo GĐ1d1" trước mục 8) và `docs/architecture/architecture.md` (dòng `edp-export`) đã cập nhật ở Task 4. |

Dòng tổng: tiêu chí 1 đến 7 PASS. Tiêu chí 3 có lo ngại ghi ở Phát hiện 4 (đã xử lý ở mục "Cập nhật sau sửa ICC"). Tiêu chí 6 PASS có điều kiện khai báo: phép thử Affinity chỉ với nguồn sRGB, chưa phân biệt được cách Affinity xử lý ICC v4 (xem mục "Phép thử Affinity 3.3.3").

## Kết quả đo

### Bước 1: bộ tệp tổng hợp (`export_files`, `target\review\d1\synthetic`, cạnh dài 61)

Ảnh 256x160, thu nhỏ `resized: 61x38`.

| Tệp | Byte (Task 3 đo) | Byte (controller đo) | ms |
|---|---|---|---|
| tiff_none.tif | 246955 | 246955 | 1.3 |
| tiff_lzw.tif | 10208 | 10208 | 3.1 |
| tiff_deflate.tif | 4119 | 4119 | 2.1 |
| tiff_big.tif | 247188 | 247188 | 1.1 |
| tiff_nogps.tif | 246795 | 246795 | 1.2 |
| png8.png | **35979** | 35978 | 15.4 |
| png16.png | 2968 | 2968 | 2.6 |
| jpeg444.jpg | 14619 | 14619 | 4.2 |
| jpeg420.jpg | 9741 | 9741 | 3.5 |
| webp.webp | 4756 | 4756 | 6.6 |

Chạy lại lần 2 (thư mục `target\review\d1\synthetic2`): png8 vẫn 35979 byte nhưng nội dung khác lần 1 (xem Phát hiện 4).

### Bước 2: `verify_export.py target\review\d1\synthetic` (toàn bộ đầu ra, số INFO)

Cuối đầu ra: `kết quả: 0 kiểm tra hỏng`; không có dòng FAIL. Các dòng đáng chú ý:

- `PASS tiff_none: 16-bit giống từng bit (tifffile)`; `tiff_deflate`, `tiff_nogps` cùng; `PASS tiff_none/tiff_lzw/tiff_deflate/tiff_big: 16-bit giống từng bit (OpenCV/libtiff)`; `PASS png16: 16-bit giống từng bit (OpenCV/libpng)`.
- `PASS tiff_big: là BigTIFF`; `PASS tiff_none: không phải BigTIFF`.
- `PASS png8: lệch tối đa dưới 1,5 mức  [1.476]`; `PASS png8: giá trị 0 và 1 giữ nguyên 0 và 255`.
- `PASS ICC: bốn định dạng nhúng cùng một profile  [616 byte mỗi định dạng]`; `PASS ICC: mô tả là sRGB  [sRGB IEC61966-2.1]`; `PASS ICC: biến đổi sang sRGB của Pillow lệch tối đa 1 mức  [1]`.
- EXIF: `Make`, `Model`, `Orientation=1` đúng; thẻ Exif (phơi sáng, khẩu độ, ISO, tiêu cự, ColorSpace, ngày giờ) có; không số seri, chủ sở hữu, ống kính, MakerNote, Artist ở cả 5 định dạng.
- GPS: `PASS tiff_none.tif: có GPS đúng giá trị (BR-003, FR-030)` (N, E, vĩ độ, kinh độ, độ cao 12,34); `PASS tiff_nogps.tif: không có GPS`; `png8`, `png16`, `jpeg444`, `jpeg420`, `webp`: không có GPS.
- `PASS jpeg444.jpg: kích thước 256x160`; `PASS jpeg420.jpg`, `PASS webp.webp` cùng kích thước.
- `INFO jpeg444.jpg: ΔE2000 trung bình 0.471, p99 2.808, tối đa 10.451; PSNR 43.49 dB (ghi nhận)`
- `INFO jpeg420.jpg: ΔE2000 trung bình 1.499, p99 19.870, tối đa 54.416; PSNR 28.36 dB (ghi nhận)`
- `INFO webp.webp: ΔE2000 trung bình 1.431, p99 23.756, tối đa 45.306; PSNR 28.27 dB (ghi nhận)`
- `PASS thu nhỏ 256x160 sang 61x38: khớp Pillow LANCZOS ở phần giữa  [lệch tối đa 2.98e-07]`; `PASS thu nhỏ: kết quả không âm`.

### Bước 3: bảng màu S-3 (`target\review\d1\affinity`, 600x400)

`chart_to_f32.py spikes\out\s3\chart_srgb16.tif`: `chart: 600x400, giá trị u16 nhỏ nhất 0, lớn nhất 65535`.

| Tệp | Byte |
|---|---|
| tiff_none.tif | 1441211 |
| tiff_lzw.tif | 8667 |
| tiff_deflate.tif | 7849 |
| tiff_big.tif | 1441460 |
| tiff_nogps.tif | 1441051 |
| png8.png | 154908 |
| png16.png | 3009 |
| jpeg444.jpg | 25447 |
| jpeg420.jpg | 18572 |
| webp.webp | 2628 |

Tất cả khớp kỳ vọng. `verify_export.py target\review\d1\affinity`: mọi dòng PASS (gồm png8 lệch tối đa 1,249 mức, 16-bit giống từng bit, ICC sRGB, EXIF và GPS như Bước 2), cuối `kết quả: 0 kiểm tra hỏng`. Số INFO:

- jpeg444: ΔE2000 trung bình 0.176, p99 0.871, tối đa 9.927; PSNR 52.54 dB (ghi nhận)
- jpeg420: ΔE2000 trung bình 0.433, p99 9.387, tối đa 25.197; PSNR 34.69 dB (ghi nhận)
- webp: ΔE2000 trung bình 0.421, p99 9.433, tối đa 24.817; PSNR 34.74 dB (ghi nhận)

### Bước 4: `export_demo` trên 5 ảnh RAW (`target\review\d1`, mặc định cạnh dài 2048)

| Ảnh | Kích thước ra | EV | analyze / resize / render (s) | Ghi chú |
|---|---|---|---|---|
| nef | 2048x1363 | +2.1671 | 0.11 / 0.33 / 0.07 | GPS trong metadata: false |
| arw | 1366x2048 | +0.9125 | 0.17 / 0.41 / 0.09 | GPS trong metadata: false |
| cr2 | 2048x1364 | +0.2687 | 0.11 / 0.32 / 0.11 | GPS trong metadata: false |
| cr3 | 1367x2048 | +0.3462 | 0.14 / 0.32 / 0.07 | GPS trong metadata: false |
| r6 | 2048x1368 | −0.8202 | 0.12 / 0.34 / 0.13 | GPS trong metadata: false |

Thời gian và dung lượng từng định dạng (giây; byte):

| Ảnh | out.tif | out8.png | out16.png | out.jpg | out.webp |
|---|---|---|---|---|---|
| nef | 0.06 s; 16749713 | 0.45 s; 6001064 | 0.99 s; 13871218 | 0.28 s; 1857731 | 0.53 s; 969902 |
| arw | 0.06 s; 16786580 | 1.11 s; 3719645 | 2.17 s; 10891223 | 0.24 s; 609405 | 0.39 s; 234114 |
| cr2 | 0.06 s; 16762011 | 1.15 s; 3035621 | 3.13 s; 9150177 | 0.28 s; 360993 | 0.38 s; 74082 |
| cr3 | 0.06 s; 16798867 | 1.25 s; 3786581 | 2.62 s; 10503971 | 0.25 s; 549362 | 0.40 s; 164228 |
| r6 | 0.06 s; 16811155 | 1.05 s; 3603022 | 2.20 s; 9695782 | 0.25 s; 608380 | 0.40 s; 254604 |

EV và kích thước khớp controller đo ở mọi ảnh. Dung lượng `out.tif` 16,7 đến 16,8 MB, `out.jpg` từ 361 KB (cr2) đến 1,86 MB (nef): khớp kỳ vọng.

### Bước 5: `check_demo.py target\review\d1`

Mọi dòng PASS (uint16 `(h, w, 3)`, kích thước PNG/JPEG/WebP khớp `out.tif`, có ICC sRGB, Make có, Orientation=1, không GPS ở các định dạng không phải TIFF; TIFF có Make và GPS đúng như nguồn, không có GPS hợp lệ ở ảnh mẫu). Cuối: `kết quả: 0 kiểm tra hỏng`. 5 dòng INFO khớp Bước 4.

### Bước 6: test và wasm

- `cargo test --workspace -j 2 -- --test-threads=1` (ba biến môi trường đặt như trên): thoát 0 (`EXIT=0`). Số test theo binary:

| Binary | Số test | Kết quả |
|---|---|---|
| edp_analyze (lib) | 12 | ok |
| real_samples | 1 | ok |
| edp_core (lib) | 17 | ok |
| edp_engine (lib) | 108 | ok |
| b1_parity | 4 | ok |
| b2_parity | 5 | ok |
| b3_parity | 4 | ok |
| b3b_parity | 4 | ok |
| gamut_parity | 1 | ok |
| golden | 3 | ok |
| gpu_parity | 3 | ok |
| highlight_parity | 1 | ok |
| **edp_export (lib)** | **32** | ok |
| edp_raw (lib) | 4 | ok |
| edp_raw_cli | 0 | ok |
| decode | 3 | ok |
| errors | 3 | ok |
| highlight | 3 | ok (236,5 s) |
| isolated | 6 | ok |
| edp_wasm (lib và tích hợp) | 0 | ok |

Tổng: **214** test (182 trước đó cộng 32 của `edp-export`), khớp kỳ vọng.

- `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`: `Finished` (thoát 0).
- `cargo tree -p edp-wasm --target wasm32-unknown-unknown`: 0 dòng khớp `edp-export|webp|tiff|moxcms|jpeg-encoder`.
- `edp_wasm.wasm` = **1775490** byte (không đổi).

### Baseline (Bước 9)

SHA-256 (12 ký tự đầu): `brd.md` = `brd-v0.10.md` = 7cc3bcc02058; `srs.md` = `srs-v0.10.md` = 69e320ade56f; `diagrams.md` = `diagrams-v0.10.md` = 9520d8b41284. Ba tệp hiện hành trùng từng cặp với bản `v0.10` (so sánh trong cùng lệnh). Baseline không đổi.

## Cập nhật sau sửa ICC (controller, 2026-11-12)

**Phát hiện của Task 3 và nguyên nhân.** Hai lần chạy cùng mã cho tệp khác nội dung. Controller đọc tiêu đề ICC trong các tệp: byte 24 đến 35 (`dateTimeNumber`, ngày giờ tạo) khác nhau giữa các lần chạy (ví dụ 2026-11-12 16:09:31 và 15:47:59): `moxcms` ghi thời điểm hiện tại. Trường Profile ID (byte 84 đến 99) bằng 0, nên đổi ngày không làm hỏng chữ ký. Hệ quả phụ: test `srgb_profile_is_stable_and_well_formed` có thể chập chờn nếu hai lần gọi nằm ở hai giây khác nhau.

**Sửa.** `srgb_icc()` ghi đè byte 24 đến 35 bằng ngày cố định 2026-11-12 00:00:00; thêm test `creation_date_is_fixed_so_exports_are_reproducible` (kiểm ngày cố định và Profile ID bằng 0). Mã ở dự án và thư mục thử giống nhau.

**Đo lại sau sửa (controller):**
- `cargo test -p edp-export -j 2 -- --test-threads=1`: `33 passed; 0 failed`, không warning. Tổng workspace: 215 test (182 trước đó cộng 33); các binary khác không đổi so với lần chạy của Task 3.
- **Tất định:** chạy `export_files` hai lần cách nhau 2 giây vào hai thư mục; SHA-256 của 9 tệp (tiff_none, tiff_lzw, tiff_deflate, tiff_big, png8, png16, jpeg444, jpeg420, webp) giống hệt nhau giữa hai lần chạy.
- `verify_export.py` trên bộ tổng hợp và bộ bảng màu S-3 sinh lại: `kết quả: 0 kiểm tra hỏng`; số INFO của JPEG và WebP không đổi (ΔE2000 và PSNR như ở Bước 2 và 3); thu nhỏ khớp Pillow, lệch tối đa 2,98e-07.
- `check_demo.py target\review\d1` sau khi chạy lại `export_demo`: `kết quả: 0 kiểm tra hỏng`.

Kích thước sau sửa (chỉ các tệp PNG đổi vì nén; mọi tệp còn lại giữ nguyên số ở bảng Bước 1 và Bước 3): bộ tổng hợp png8 35976, png16 2965; bộ bảng màu (`target\review\d1\affinity`, bộ gửi chủ dự án thử Affinity) png8 154905, png16 3006.

`export_demo` chạy lại (giây; byte), EV và kích thước ảnh không đổi so với Bước 4:

| Ảnh | analyze / resize / render | out.tif | out8.png | out16.png | out.jpg | out.webp |
|---|---|---|---|---|---|---|
| nef | 0.10 / 0.34 / 0.08 | 0.06 s; 16749713 | 0.44 s; 6001062 | 0.92 s; 13871216 | 0.26 s; 1857731 | 0.50 s; 969902 |
| arw | 0.16 / 0.39 / 0.11 | 0.06 s; 16786580 | 1.09 s; 3719643 | 2.15 s; 10891221 | 0.24 s; 609405 | 0.39 s; 234114 |
| cr2 | 0.10 / 0.32 / 0.09 | 0.05 s; 16762011 | 1.12 s; 3035619 | 2.92 s; 9150175 | 0.24 s; 360993 | 0.35 s; 74082 |
| cr3 | 0.13 / 0.31 / 0.11 | 0.06 s; 16798867 | 1.19 s; 3786579 | 2.40 s; 10503969 | 0.24 s; 549362 | 0.37 s; 164228 |
| r6 | 0.10 / 0.31 / 0.10 | 0.06 s; 16811155 | 1.04 s; 3603020 | 2.04 s; 9695780 | 0.24 s; 608380 | 0.39 s; 254604 |

Các bảng ở Bước 1, 3, 4 và 6 phía trên là số của lần chạy Task 3 (trước sửa ICC); khi số khác nhau, số ở mục này là số cuối.

## Khai báo giới hạn và điểm lệch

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

## Phát hiện

1. Mọi tệp 16-bit giống từng bit qua ba bộ giải mã (tifffile, OpenCV libtiff, OpenCV libpng) ở bộ tổng hợp và bảng màu S-3 (`verify_export.py`: mọi dòng `16-bit giống từng bit` là PASS).
2. Pillow đọc TIFF 16-bit RGB về 8-bit và `tifffile` không giải LZW nên script chọn công cụ theo khả năng (xem `tools/export/verify_export.py`).
3. JSON `edp-raw-cli` có `gps` giả toàn số 0 cho tệp không có GPS (khai báo điểm 8). Dòng `GPS trong metadata: false` ở Bước 4 cho thấy `edp-export` đã loại; `check_demo.py` xác nhận không có GPS ở các định dạng không phải TIFF.
4. **Lo ngại ở Bước 1 và tính tất định của đầu ra.** (a) `png8.png` của bộ tổng hợp: 35979 byte, kỳ vọng 35978 (chênh 1 byte); mọi lần chạy khác ở Bước 1 khớp đúng. (b) Hai lần chạy `export_files` cùng mã, cùng máy cho cùng kích thước nhưng **nội dung khác nhau**: `tiff_none.tif` khác 1 byte (offset 343), `tiff_lzw.tif` và `jpeg444.jpg` và `webp.webp` khác 1 byte, `png16.png` và `png8.png` khác 257 byte. Vị trí khác nằm gần đầu tệp, nơi có profile ICC. Trong cùng một tiến trình, `srgb_profile_is_stable_and_well_formed` xác nhận ICC ổn định, nên nguyên nhân có thể là giữa các tiến trình (ví dụ profile của `moxcms` có trường biến đổi theo lần chạy). Chưa tra nguyên nhân (Task 3 không sửa mã). Các kiểm chứng độc lập (Bước 2, 3, 5) vẫn đạt. **Đã xử lý (controller, 2026-11-12):** nguyên nhân là `moxcms` ghi ngày giờ hiện tại vào tiêu đề ICC (byte 24 đến 35); đã đặt ngày cố định (2026-11-12 00:00:00) trong `crates/edp-export/src/icc.rs`; Profile ID bằng 0 nên chữ ký không bị ảnh hưởng. Chi tiết và số đo sau sửa ở mục "Cập nhật sau sửa ICC".
5. Chi phí thời gian (Bước 4): ghi nhận, không có ngưỡng (DEC-018). Chậm nhất là PNG-16 (tối đa 3,13 s ở cr2). TIFF không nén chỉ mất khoảng 0,06 s cho 16 MB. Thu nhỏ Lanczos3 khoảng 0,3 đến 0,4 s.
6. Thu nhỏ khớp Pillow LANCZOS ở phần giữa với lệch tối đa 2,98e-07 (Bước 2); ảnh biên khác theo khai báo điểm 11.

## Phép thử Affinity 3.3.3 (tiêu chí 6)

Chủ dự án chạy ngày 2026-11-12: mở 10 tệp ở `target\review\d1\affinity` (bảng 24 màu tổng hợp 600×400 của S-3), xuất lại thành TIFF 16-bit vào `spikes\out\d1\affinity_export` (tên gốc, đuôi `.tiff`: `tiff_none.tiff`, `tiff_lzw.tiff`, `tiff_deflate.tiff`, `tiff_big.tiff`, `tiff_nogps.tiff`, `png8.tiff`, `png16.tiff`, `jpeg444.tiff`, `jpeg420.tiff`, `webp.tiff`). Đủ 10 tệp xuất được. Biên bản của chủ dự án chỉ ghi "đã chạy xong": không có ghi chú nào về lỗi mở tệp, cảnh báo hồ sơ màu hay tên menu thực tế (khai báo điều kiện cho tiêu chí 6). Controller chạy `py -3 -X utf8 tools\export\affinity_compare.py target\review\d1\affinity spikes\out\d1\affinity_export`. Số đo (ΔE2000, từng pixel; "nguồn" là bảng màu gốc; "bản giải mã" là tệp thử giải mã độc lập, chỉ đo cách Affinity xử lý profile và định dạng):

| Tệp | so với nguồn (max; trung bình; p99; pixel ≥ 1) | so với bản giải mã tệp |
|---|---|---|
| tiff_none | 0,0000; 0,0000; 0,0000; 0 | 0,0000 (cả bốn số) |
| tiff_lzw | 0,0000; 0,0000; 0,0000; 0 | 0,0000 |
| tiff_deflate | 0,0000; 0,0000; 0,0000; 0 | 0,0000 |
| tiff_big | 0,0000; 0,0000; 0,0000; 0 | 0,0000 |
| tiff_nogps | 0,0000; 0,0000; 0,0000; 0 | 0,0000 |
| png8 | 2,1250; 0,2240; 1,1113; 5476 | 0,0000 |
| png16 | 0,0000; 0,0000; 0,0000; 0 | 0,0000 |
| jpeg444 | 9,9273; 0,1761; 0,8710; 2055 | 0,0000 |
| jpeg420 | 26,5433; 0,6820; 11,3395; 31844 | 26,7465; 0,4004; 6,2518; 27781 |
| webp | 24,8168; 0,4213; 9,4327; 8265 | 0,0000 |

Diễn giải của controller (ghi nguyên văn, không thêm):

1. Mọi TIFF (không nén, LZW, Deflate, BigTIFF `Always`, không GPS) và PNG-16 qua Affinity giống nguồn từng pixel (ΔE2000 0,0000): Affinity mở được cả TIFF nén và BigTIFF và không đổi màu.
2. PNG-8 lệch 2,125 tối đa so với nguồn chỉ vì lượng tử 8-bit (dither), giống bản giải mã tệp (0,0000).
3. JPEG 4:4:4 và WebP: Affinity giải mã giống bản giải mã độc lập của Pillow (0,0000); số so với nguồn bằng đúng số `verify_export.py` đo (jpeg444 trung bình 0,176 tối đa 9,927; webp 0,421 và 24,817 ở bảng màu) nên phần lệch là sai số nén, không phải Affinity.
4. **JPEG 4:2:0 là ngoại lệ**: Affinity lệch bản giải mã của Pillow (tối đa 26,7; 27781 pixel từ 1 trở lên; trung bình so với nguồn 0,682 so với 0,433 của Pillow), nhiều khả năng do khác cách nội suy chroma khi giải mã 4:2:0 (chưa kiểm chứng nguyên nhân); mặc định 4:4:4 của `edp-export` không bị; ghi giới hạn.
5. **Kết quả không phân biệt được "Affinity hiểu ICC v4" với "Affinity bỏ qua ICC và coi là sRGB"**: cả hai cho cùng kết quả khi nguồn là sRGB; chỉ phép thử với không gian màu khác sRGB ở (d1b) phân biệt được; ghi giới hạn.
6. Affinity lưu TIFF xuất có dung lượng khác nhau (ví dụ tiff_none.tiff 17684 byte so với tệp gốc 1441211 byte): Affinity nén khi xuất; không liên quan tiêu chí.

Điều kiện khai báo cho tiêu chí 6: biên bản chỉ ghi "đã chạy xong", không ghi tên menu thực tế hay cảnh báo hồ sơ màu.

## Việc còn mở

- Phép thử ICC với không gian màu khác sRGB ((d1b)) để phân biệt cách Affinity xử lý ICC v4 (xem diễn giải 5).
- JPEG 4:2:0 trong Affinity: nguyên nhân chưa kiểm chứng (xem diễn giải 4).
- Nén TIFF làm mặc định: chủ dự án quyết định sau; hiện mặc định không nén.
- `docs/specs/export-spec.md` mục 1 chưa đổi nhãn.
- Các sub-project (d1b) đến (d6) ở spec mục 8 (không gian màu khác, `.cube`, Linear DNG, DNG gốc kèm XMP, ZIP cả lô, hạn 7 ngày, tên tệp, API, UI).
- JSON `gps` giả của `edp-raw` chưa tra (khai báo điểm 8).
- Thử trên ảnh thật có GPS hợp lệ chưa làm.


