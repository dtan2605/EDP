# GĐ1c — Kết quả: giải mã RAW trong Rust (`edp-raw`)

Ngày: 2026-11-12. Spec: docs/superpowers/specs/2026-11-12-edp-gd1c-raw-decode-design.md. Plan: docs/superpowers/plans/2026-11-12-edp-gd1c-raw-decode.md.

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB. Rust 1.99.1 `x86_64-pc-windows-gnu` (MSYS2 mingw-w64 gcc trên `E:\msys64\mingw64\bin`). LibRaw 0.22.3 từ gói MSYS2 `mingw-w64-x86_64-libraw` phiên bản `0.22.3-1`, giấy phép `spdx:LGPL-2.1 OR CDDL-1.0` (lệnh `pacman -Qi`, Bước 4). Phiên bản rawpy dùng cho băm tham chiếu: rawpy 0.28.0 với LibRaw 0.22.2 (theo `crates/edp-raw/tests/reference_hashes.json`). Các lệnh chạy ngày 2026-11-12 với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`, `EDP_RAW_SAMPLES=E:\Project\EDP\spikes\samples`.

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | `cargo test --workspace` và build wasm32 đạt | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (Bước 1): mọi binary `test result: ok`, 0 lỗi; edp_core 17, edp_engine lib 106, b1_parity 4, b2_parity 5, b3_parity 4, b3b_parity 4, gamut_parity 1, golden 3, gpu_parity 3, edp_raw 10 (decode 3, errors 3, isolated 4; lib và edp-raw-cli 0), edp_wasm 0. Build wasm32: `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (Bước 2) `Finished release profile`. `cargo tree -p edp-wasm --target wasm32-unknown-unknown` không có dòng `edp-raw`. |
| 2 | Cả 4 tệp thật giải mã được, hãng, model, kích thước đúng | PASS | Test `decode` `four_samples_decode_and_match_the_rawpy_reference_bit_for_bit` đạt (Bước 3). Hãng, model, kích thước ở bảng Kết quả đo. |
| 3 | So với rawpy | PASS có điều kiện khai báo | NEF, ARW, CR2 giống băm rawpy từng bit (test `decode` đạt). CR3 lệch **6 pixel trên 26183520**, chênh tối đa 209 trên thang 65535, hộp bao x 1596..1704, y 4621..4952 (controller đo bằng `E:\tools\tmp\diff_cr3.py`). Chủ dự án chấp nhận 2026-11-12. Test CR3 dùng băm hồi quy của chính edp-raw (LibRaw 0.22.3), không so với rawpy. |
| 4 | Lỗi có cấu trúc | PASS | Test `errors` 3/3 đạt (cắt cụt, văn bản, rỗng → `RAW_UNSUPPORTED`). Test `isolated`: `tiny_timeout_returns_decode_limit` (timeout 1 ms → `RAW_DECODE_LIMIT`), `tiny_memory_limit_returns_decode_limit` (48 MiB → `RAW_DECODE_LIMIT`), `isolated_unreadable_file_returns_structured_error` (thiếu tệp → lỗi đọc tệp) đều đạt (Bước 3). |
| 5 | `decode_isolated` giống từng byte với `decode_file` | PASS | Test `isolated_decode_is_byte_identical_to_in_process_decode` đạt cho cả 4 tệp (Bước 3). |
| 6 | Giấy phép và phụ thuộc | PASS | Bước 4 đúng như kỳ vọng: LibRaw `0.22.3-1`, `spdx:LGPL-2.1 OR CDDL-1.0`; không có chuỗi `GPL2|GPL3|DEMOSAIC_PACK` trong tiêu đề LibRaw và trong `libraw-25.dll`; `edp-raw-cli.exe` import `libraw-25.dll` (link động). Phụ thuộc: `cc` 1.11.1 (`MIT OR Apache-2.0`), `windows-sys` 0.61.2 (`MIT OR Apache-2.0`), `sha2` 0.11.1 (`MIT OR Apache-2.0`, chỉ dev). Lớp keo C++ là mã của dự án (workspace `license = "UNLICENSED"`). Nghĩa vụ theo NFR-016 (thành phần bên thứ ba cho phép dùng nội bộ nghiên cứu phi thương mại và ghi rõ hạn chế) cần chủ dự án xem xét; kết luận pháp lý chưa có (RISK-010). |
| 7 | Số đo ghi nhận | Ghi nhận (không PASS/FAIL) | Bảng Kết quả đo (Bước 3, hai lần chạy). |
| 8 | Tài liệu | PASS | Tệp này, `docs/gd1/GD1c.json`, `docs/specs/raw-support-matrix.md` và ADR-004 trong `docs/architecture/architecture.md` đã cập nhật (Bước 5 đến 8). |

Tổng: 8/8 (tiêu chí 3 có điều kiện khai báo). **(c) đóng ngày 2026-11-12.** Controller kiểm lại độc lập: `check 1` và `check 2` = 0 khác, 10 test của edp-raw đạt, `cargo test --workspace` đạt, kích thước wasm 1775490 byte, baseline BRD, SRS, Diagrams giống bản chụp v0.10.

## Kết quả đo

Lệnh: `cargo test -p edp-raw --test decode --test isolated -j 2 -- --test-threads=1 --nocapture`, chạy hai lần (Bước 3). Số giây giải mã (test `decode`) và giây tiến trình con (test `isolated`) lấy từ đầu ra của hai lần chạy. "Bộ nhớ cam kết đỉnh" là giá trị test `isolated` in ra (commit peak của tiến trình con), giống nhau ở cả hai lần chạy.

| Tệp | Hãng | Model | Kích thước | MP | Giây lần 1 | Giây lần 2 | s/MP lần 1 | s/MP lần 2 | Tỷ lệ bão hòa | Decoder (LibRaw) | Tiến trình con giây lần 1 / lần 2 | Bộ nhớ cam kết đỉnh tiến trình con (MiB) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| .nef | Nikon | Z 30 | 5600×3728 | 20.88 | 1.233 | 1.226 | 0.0591 | 0.0587 | 0.00202 | `nikon_load_raw()` | 1.710 / 1.718 | 562 |
| .arw | Sony | ILCE-7M4 | 4688×7028 | 32.95 | 1.445 | 1.483 | 0.0439 | 0.0450 | 0.00123 | `unpacked_load_raw()` | 2.214 / 2.207 | 885 |
| .cr2 | Canon | EOS 5D Mark II | 5634×3752 | 21.14 | 1.239 | 1.297 | 0.0586 | 0.0613 | 0.00000 | `lossless_jpeg_load_raw()` | 1.752 / 1.750 | 571 |
| .cr3 | Canon | EOS RP | 4180×6264 | 26.18 | 1.148 | 1.165 | 0.0439 | 0.0445 | 0.00027 | `crxLoadRaw()` | 1.811 / 1.906 | 706 |

Ghi chú về số đo:
- So sánh với S-1: trung vị 0,064 giây mỗi megapixel qua rawpy trên 4 tệp (`docs/spikes/S-1-results.md`, dòng 35). **Không so trực tiếp** (điểm 8 khai báo): S-1 đo một lần đọc bằng rawpy, còn số ở đây đo trong profile `dev` của workspace (`opt-level = 1`), hai lần chạy. Cả 4 tệp có số đo (0,0439 đến 0,0613 s/MP) thấp hơn trung vị S-1 (0,064), nhưng vì điều kiện đo khác nhau nên chưa đủ để kết luận edp-raw nhanh hơn rawpy.
- Số trong bảng là số đo, không phải chỉ tiêu (Q-009, DEC-018).
- Tiến trình con chậm hơn giải mã trong tiến trình: chênh lần 1 là NEF 0,48 giây (1,710 so 1,233), ARW 0,77 giây (2,214 so 1,445), CR2 0,51 giây (1,752 so 1,239), CR3 0,66 giây (1,811 so 1,148). Phần chênh này gồm khởi động tiến trình và đường ống dữ liệu, chưa đo riêng từng phần.

Kích thước wasm (Bước 2, `ls` tệp `target/wasm32-unknown-unknown/release/edp_wasm.wasm`): 1775490 byte, bằng số đo ở GĐ1b3b (1775490 trong `docs/gd1/GD1b3b-results.md`), vì edp-raw nằm ngoài đồ thị wasm (kết quả `cargo tree` ở Bước 2).

Bảng số test theo binary (Bước 1, `cargo test --workspace`, profile debug): xem tiêu chí 1 ở trên.

## Khai báo giới hạn và điểm lệch

Chép nguyên bảng từ plan GĐ1c, mục "Khai báo giới hạn và điểm lệch".

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Vùng cháy bị kẹp ở 1,0 (`highlight=clip`, 16-bit), trái với color-pipeline mục 3 ("không clip khi decode"; mục đó là đề xuất SRC-004) | giữ kiểm chứng giống từng bit với bản rawpy đã duyệt; phục hồi vùng cháy là (c2), spec riêng | ảnh cháy không phục hồi được chi tiết cho đến (c2); RAW gốc được giữ (BR-002) nên chạy lại ingest sau (c2); `RawInfo.decode_params` ghi `highlight=clip` |
| 2 | CR3 (Canon EOS RP) khác rawpy ở **6 pixel trên 26183520**, chênh tối đa 209 trên thang 65535, hộp bao x 1596..1704, y 4621..4952 (controller đo bằng `E:\tools\tmp\diff_cr3.py` so tệp f32 của CLI với `target/review/c-ref/cr3.f32`); NEF, ARW, CR2 giống từng bit | nguyên nhân chưa xác định (nghi LibRaw 0.22.3 so với 0.22.2; changelog chính thức tra ngày 2026-11-12 không có mục cho 0.22.2 hoặc 0.22.3); chủ dự án chấp nhận | test CR3 so với **băm hồi quy của chính edp-raw** (0.22.3), không so với rawpy; tiêu chí 3 ghi "PASS có điều kiện khai báo" |
| 3 | Bản LibRaw của MSYS2 không bật cờ `LIBRAW_CAPS_UNICODEPATHS` trong `libraw_capabilities()`, nhưng `libraw_open_wfile` hoạt động | kiểm bằng tệp thật: CR2 và CR3 mẫu có tên chứa ký tự ngoài ASCII và giải mã đúng; test `unicode_file_names_open` copy NEF sang tên Unicode | lớp keo không có hàm hỏi cờ khả năng |
| 4 | Lỗi LibRaw `-100007` (UNSUFFICIENT_MEMORY), `-100012` (TOO_BIG), `-100013` (MEMPOOL_OVERFLOW) ánh xạ sang `RAW_DECODE_LIMIT` | dưới giới hạn bộ nhớ của Job Object LibRaw trả `-100013` (đo ở test `tiny_memory_limit_returns_decode_limit`) | các lỗi khác ánh xạ `RAW_UNSUPPORTED` |
| 5 | Tiến trình con được gán vào Job Object ngay sau khi tạo (không tạm dừng khi khởi động) | `std::process` không có cờ `CREATE_SUSPENDED` | giới hạn bộ nhớ áp cho phần cấp phát sau lúc gán |
| 6 | `RawInfo.decoder` là tên hàm unpack của LibRaw (ví dụ `nikon_load_raw()`), không phải chế độ nén | spec "kiểu nén nếu LibRaw báo": chưa đọc trường nén riêng từng hãng | ma trận hỗ trợ RAW chỉ ghi tên bộ giải mã |
| 7 | Chưa đặt giá trị mặc định timeout và giới hạn bộ nhớ (NFR-010 "chốt ở thiết kế") | spec mục 3.5: ghi số đo để chủ dự án chốt khi làm job ingest | `Limits` do nơi gọi chọn |
| 8 | Thời gian đo ở profile `dev` của workspace (`opt-level = 1`); phần giải mã chạy trong LibRaw (mã đã biên dịch sẵn) nên ít chịu ảnh hưởng | số chỉ để ghi nhận (DEC-018) | không so trực tiếp với S-1 (rawpy, một lần đọc) |
| 9 | Chạy `edp-raw-cli.exe` hoặc test cần `E:\msys64\mingw64\bin` trong PATH (`libraw-25.dll` và các DLL phụ thuộc) | link động theo ADR-004 | runbook triển khai cần ghi (việc để sau) |
| 10 | Chỉ Windows; 4 tệp, 4 model, một tệp mỗi model | spec mục 4 | xem spec |

## Phát hiện

1. **CR3 lệch 6 pixel so với rawpy.** Số liệu: 6 pixel trên 26183520, chênh tối đa 209 trên 65535, hộp bao x 1596..1704, y 4621..4952. Nguyên nhân chưa rõ; nghi khác phiên bản LibRaw (0.22.3 so với 0.22.2), chưa kiểm chứng. Changelog chính thức tra ngày 2026-11-12 không có mục cho 0.22.2 hoặc 0.22.3.
2. **Cờ `LIBRAW_CAPS_UNICODEPATHS` không được bật, nhưng mở được tên Unicode.** Bản LibRaw của MSYS2 không báo cờ này, còn `libraw_open_wfile` mở được tệp có tên ngoài ASCII (CR2, CR3 mẫu và test `unicode_file_names_open`).
3. **LibRaw trả `-100013` (MEMPOOL_OVERFLOW) khi bị giới hạn bộ nhớ.** Test `tiny_memory_limit_returns_decode_limit` (48 MiB) ghi nhận mã này, nên ánh xạ sang `RAW_DECODE_LIMIT` (điểm 4).
4. **Bộ nhớ cam kết đỉnh của tiến trình con** (Bước 3, giống nhau ở hai lần chạy): NEF 562 MiB, ARW 885 MiB, CR2 571 MiB, CR3 706 MiB. Đây là số để chủ dự án chốt NFR-010 khi làm job ingest; chưa đặt ngưỡng.

## Việc còn mở

- (c2): phục hồi vùng cháy (spec riêng; điểm 1).
- Giá trị mặc định timeout và giới hạn bộ nhớ khi làm job ingest (điểm 7, NFR-010).
- Ghi DLL phụ thuộc (`E:\msys64\mingw64\bin`) vào runbook triển khai (điểm 9).
- Proxy, thumbnail, cache f16, `edp-api`.
- Nikon D750 và Canon 450D chưa có tệp thử.
- Linux: Job Object chỉ có trên Windows; chưa làm.
- Xác định nguyên nhân lệch CR3, nếu cần bit-giống-hệt với rawpy: biên dịch LibRaw 0.22.2 từ mã nguồn để so.
- Giấy phép: rà soát NFR-016 và RISK-010 với LibRaw (LGPL-2.1 OR CDDL-1.0) cho mục đích nội bộ nghiên cứu; chưa có tư vấn pháp lý.
