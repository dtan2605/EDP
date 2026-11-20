# GĐ1c2 — Kết quả: phục hồi vùng cháy khi giải mã RAW (`edp-raw`, `edp-engine` test)

Ngày: 2026-11-12. Spec: docs/superpowers/specs/2026-11-12-edp-gd1c2-highlight-recovery-design.md. Plan: docs/superpowers/plans/2026-11-12-edp-gd1c2-highlight-recovery.md.

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB. Rust 1.99.1 `x86_64-pc-windows-gnu` (MSYS2 mingw-w64 gcc trên `E:\msys64\mingw64\bin`). LibRaw 0.22.3 từ gói MSYS2 `mingw-w64-x86_64-libraw` (link động, đã cài ở GĐ1c). Phiên bản rawpy dùng cho băm tham chiếu: rawpy 0.28.0 với LibRaw 0.22.2 (`crates/edp-raw/tests/reference_highlight_hashes.json`). Các lệnh chạy ngày 2026-11-12 với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`, `EDP_RAW_SAMPLES=E:\Project\EDP\spikes\samples`, `EDP_HIGHLIGHT_F32=E:\Project\EDP\target\review\c2\rebuild9.f32` (cho test workspace và test engine).

## Tiêu chí ra (spec mục 6)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Test workspace và build wasm32 đạt | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (log `target\review\c2\workspace_test.log`): 21 dòng `test result`, tất cả `ok`, không `FAILED`/`panicked`. Số test theo binary ở mục Kết quả đo. `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`: `Finished release profile`. `cargo tree -p edp-wasm --target wasm32-unknown-unknown` có 0 dòng chứa `edp-raw`. |
| 2 | Hồi quy `Clip` giống (c); `decode_isolated` giống từng byte ở cả hai chế độ | PASS | Task 1, lệnh `cargo test -p edp-raw -j 2 -- --test-threads=1 --nocapture` (log `scratchpad\sdd\c2\task-1-test-full.log`): `decode` 3/3 đạt (gồm băm 4 tệp `Clip`, cùng băm như (c)), `isolated` 6/6 đạt (gồm `isolated_decode_is_byte_identical_to_in_process_decode` ở cả hai chế độ), `errors` 3/3, `highlight` 3/3, lib 4/4. Tổng 19 test edp-raw đạt, 0 hỏng. |
| 3 | So với rawpy: 20 băm rebuild giống từng bit (5 tệp × 4 mức) | PASS | Task 1 (test `highlight`, log trên): **20 dòng `giống từng bit`** (nef, arw, cr2, cr3, r6 × n = 3, 5, 7, 9), **0 dòng `KHÁC`**; gain khớp rawpy ở cả 20 ca. CR3 của Canon EOS RP giống từng bit ở chế độ rebuild, khác với chế độ `Clip` ở (c) (6 pixel lệch). |
| 4 | Thang đo được so với `gain` khớp dưới 1e-3 trên 5 tệp | PASS | Trung vị (rebuild9 × gain / clip, vùng giữa), Task 1: nef 0,99963 (gain 2,6308594); arw 0,99972 (gain 2,3457031); cr2 0,99986 (gain 2,2353516); cr3 0,99992 (gain 2,0078125); r6 0,99991 (gain 1,7626953). Cả 5 trong [0,999; 1,001], lệch lớn nhất 3,7e-4. |
| 5 | Bảng giả lập (ghi nhận) | Ghi nhận | Lệnh `py -3 -X utf8 tools\raw-bridge\highlight_synth.py E:\tools\tmp\arw_only` (Bước 5, mục Kết quả đo). Ở phơi dư 1 EV: sai số tương đối trung vị `clip` 0,227; `rebuild` 3, 5, 7, 9: 0,080, 0,079, 0,075, 0,072. Ở phơi dư 2 EV: `clip` 0,504; `rebuild` 3, 5, 7, 9: 0,089, 0,086, 0,082, 0,081. Rebuild có sai số trung vị thấp hơn kẹp ở cả 1 EV và 2 EV. Đây là bằng chứng mô tả trên **một ảnh ARW** (khai báo điểm 8), không phải chỉ tiêu chất lượng. |
| 6 | Engine: GPU so CPU trên cửa sổ thật vượt 1,0 | PASS | `cargo test --release -p edp-engine --test highlight_parity -j 2 -- --test-threads=1 --nocapture` (Bước 2): 1 test đạt. Cửa sổ 512×512 tại (1408, 0), 262144 pixel vượt 1,0 trên 262144, giá trị lớn nhất 1,7627. ΔE2000 tối đa và lệch 8-bit tối đa, 3 backend × 3 recipe: nvidia_vulkan / exp_-1 0,102823 (lệch 1); exp_-1_highlights_-50 0,105620 (lệch 1); exp_-2_highlights_-80 0,110848 (lệch 1). nvidia_dx12: 0,102823, 0,105620, 0,110848 (lệch 1 cả ba). warp: 0,102823, 0,105620, 0,110848 (lệch 1 cả ba). |
| 7 | Chủ dự án duyệt bằng mắt, chọn n, xác nhận mặc định | PASS | Gói ở `target\review\c2\pack` (5 PNG và README.md); hướng dẫn duyệt: `docs/gd1/GD1c2-huong-dan-duyet-vung-chay.md`. Chủ dự án chọn n = 7 ngày 2026-11-12 và xác nhận bật mặc định. **Điều kiện khai báo:** biên bản của chủ dự án chỉ ghi "n = 7 vì cột 4 (n = 7) và cột 5 (n = 9) không khác nhau mấy"; không ghi chấm chi tiết từng ảnh hay từng mục không-đạt; xem trên gói ảnh R6 một ảnh nguồn; mặc định bật cho mọi ảnh vào theo spec đã duyệt. |
| 8 | Tài liệu | PASS | Task 4: `DecodeOptions::default()` = `Rebuild(7)` (`crates/edp-raw/src/lib.rs`); cập nhật `docs/specs/color-pipeline.md` mục 3, `docs/specs/raw-support-matrix.md`, `docs/architecture/architecture.md` (ADR-004), và file này. Kiểm chứng sau Task 4: `cargo build -p edp-raw` không warning; `cargo test -p edp-raw -j 2 -- --test-threads=1`: 19 test đạt, 20 dòng `giống từng bit`, 0 `KHÁC`; CLI mặc định in `highlight_mode` = `rebuild7` trên `spikes\samples\DSC_0995.NEF`. |

Tổng: 8/8 PASS; (c2) đóng ngày 2026-11-12 (tiêu chí 7 có điều kiện khai báo ở trên).

## Kết quả đo

### Thời gian giải mã trong test `highlight` (Task 1, profile dev, `--nocapture`, máy này)

Giây (s/MP) và MP; mỗi ô là một lần chạy.

| Tệp | MP | Clip (test `decode`, không đo ở đây) | n=3 | n=5 | n=7 | n=9 |
|---|---|---|---|---|---|---|
| nef | 20,88 | — | 1,576 (0,0755) | 2,758 (0,1321) | 7,766 (0,3720) | 21,785 (1,0435) |
| arw | 32,95 | — | 2,040 (0,0619) | 3,716 (0,1128) | 10,506 (0,3189) | 32,428 (0,9843) |
| cr2 | 21,14 | — | 1,261 (0,0596) | 1,252 (0,0592) | 1,267 (0,0599) | 1,298 (0,0614) |
| cr3 | 26,18 | — | 1,721 (0,0657) | 3,239 (0,1237) | 8,537 (0,3261) | 23,529 (0,8986) |
| r6 | 20,17 | — | 1,201 (0,0595) | 1,960 (0,0972) | 4,257 (0,2111) | 6,986 (0,3463) |

Chế độ `Clip` của cùng 5 tệp: không đo lại trong test `highlight`. Số tham chiếu từ GĐ1c (`docs/gd1/GD1c-results.md`, test `decode`, cùng profile dev, 4 tệp, hai lần chạy): 1,148 đến 1,483 s mỗi tệp; R6 không có trong GĐ1c. Controller đo ở thư mục thử khoảng 1,1 s cho NEF (brief GĐ1c2, khai báo điểm 5).

### Thời gian CLI 5 chế độ trên R6 (Task 3 Bước 1, `edp-raw-cli.exe decode`)

| Chế độ | Giây | Exit |
|---|---|---|
| clip | 1,2 | 0 |
| rebuild3 | 1,7 | 0 |
| rebuild5 | 2,4 | 0 |
| rebuild7 | 4,8 | 0 |
| rebuild9 | 7,3 | 0 |

Mỗi tệp `.f32` 242043840 byte; mỗi tệp `.json` 761 đến 778 byte.

### Tiến trình con `decode_isolated` (Task 1, test `isolated`)

| Tệp và chế độ | Giây | Bộ nhớ cam kết đỉnh (MiB) |
|---|---|---|
| nef (clip) | 1,633 | 562 |
| arw (clip) | 2,149 | 885 |
| cr2 (clip) | 1,589 | 571 |
| cr3 (clip) | 1,763 | 706 |
| nef (rebuild9) | 22,226 | 562 |
| r6 (rebuild9) | 7,393 | 544 |

### Thống kê gói ảnh (Task 3 Bước 4, `spikes\.venv\Scripts\python.exe -X utf8 E:\tools\tmp\pack_stats.py target\review\c2\pack`)

Không xem ảnh; đây là kiểm tra hợp lý, không phải tiêu chí. Cột: clip = 1 (kẹp), reb3/reb5/reb7/reb9 = rebuild 3, 5, 7, 9. "Số màu" là số màu khác nhau; "luma≥250" là tỷ lệ pixel sáng.

| Ô | Chế độ | Luma TB | Lệch chuẩn | Số màu | Tỷ lệ luma≥250 |
|---|---|---|---|---|---|
| 1_phoi_sang_0 | clip | 246,3 | 9,8 | 3323 | 0,528 |
| 1_phoi_sang_0 | reb3 | 246,0 | 9,6 | 3334 | 0,526 |
| 1_phoi_sang_0 | reb5 | 246,1 | 9,7 | 3324 | 0,527 |
| 1_phoi_sang_0 | reb7 | 246,2 | 9,7 | 3307 | 0,527 |
| 1_phoi_sang_0 | reb9 | 246,1 | 9,7 | 3304 | 0,527 |
| 2_giam_1EV | clip | 181,2 | 7,5 | 1748 | 0,000 |
| 2_giam_1EV | reb3 | 187,8 | 18,4 | 3700 | 0,000 |
| 2_giam_1EV | reb5 | 188,0 | 18,5 | 4668 | 0,000 |
| 2_giam_1EV | reb7 | 188,5 | 18,8 | 4804 | 0,000 |
| 2_giam_1EV | reb9 | 188,7 | 18,9 | 4786 | 0,000 |
| 3_giam_2EV | clip | 132,1 | 5,5 | 871 | 0,000 |
| 3_giam_2EV | reb3 | 137,1 | 13,8 | 2008 | 0,000 |
| 3_giam_2EV | reb5 | 137,3 | 13,9 | 2486 | 0,000 |
| 3_giam_2EV | reb7 | 137,7 | 14,1 | 2577 | 0,000 |
| 3_giam_2EV | reb9 | 137,8 | 14,2 | 2576 | 0,000 |
| 4_giam_1EV_highlights_am60 | clip | 162,9 | 4,7 | 1058 | 0,000 |
| 4_giam_1EV_highlights_am60 | reb3 | 167,2 | 11,5 | 2237 | 0,000 |
| 4_giam_1EV_highlights_am60 | reb5 | 167,3 | 11,6 | 2771 | 0,000 |
| 4_giam_1EV_highlights_am60 | reb7 | 167,6 | 11,7 | 2827 | 0,000 |
| 4_giam_1EV_highlights_am60 | reb9 | 167,7 | 11,8 | 2814 | 0,000 |

Ô 5_zoom_x3_giam_1EV không nằm trong script thống kê (script không xử lý ô này). Đã ghi 5 ảnh và README.md; không mở tệp nào.

### Ba script đo (Task 3 Bước 5, chạy lại)

1. `highlight_clip_stats.py spikes\samples\highlights`: tệp `.cr3` (Canon EOS R6), 5496×3670, white_level 16383; hệ số WB của máy [1805,0, 1024,0, 1689,0, 1024,0]; photosite cháy (`== white`) R 0,00812, G 0,01013, B 0,01237; tỷ lệ photosite theo kênh ở ≥98% white tổng 0,24037; khối 2×2 có cháy 0,03412; sau nhân hệ số WB (G=1), photosite vượt 1,0 là 0,17030 (chưa chạm trần thô 0,16518); **hệ số WB chuẩn hóa [1,763, 1,0, 1,649]**.
2. `highlight_scale_check.py E:\tools\tmp\arw_only spikes\samples\highlights`:
   - `.arw`: hệ số WB chuẩn hóa [2,3457, 1,0, 1,6963]; 1/(max/min) = 0,4263; **thang đo được trung vị 0,4262**; pixel chạm 1,0 ở clip 0,00123; sau rebuild9 pixel > 1,0 là 0,00126, giá trị lớn nhất 1,533.
   - `.cr3` (R6): hệ số WB chuẩn hóa [1,7627, 1,0, 1,6494]; 1/(max/min) = 0,5673; **thang đo được trung vị 0,5673**; pixel chạm 1,0 ở clip **0,34808**; sau rebuild9 pixel > 1,0 là 0,35078, giá trị lớn nhất 1,763.
3. `highlight_synth.py E:\tools\tmp\arw_only`: xem bảng tiêu chí 5 ở trên (phơi dư 1 EV và 2 EV, sai số tương đối trung vị, pixel trong 10% đáp án, lệch R/G).

Lưu ý: script 2 in hai dòng `.arw` và `.cr3`; số "0,5673" và "0,4262" trùng với spec mục 2.

### Số test (Task 3 Bước 6, `cargo test --workspace`, từ `workspace_test.log`)

| Binary | Số test | Kết quả |
|---|---|---|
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
| edp_raw (lib) | 4 | ok |
| edp_raw (edp-raw-cli, binary) | 0 | ok |
| edp_raw decode | 3 | ok |
| edp_raw errors | 3 | ok |
| edp_raw highlight | 3 | ok |
| edp_raw isolated | 6 | ok |
| edp_wasm | 0 | ok |
| doc-tests (4 crate, 0 test) | 0 | ok |

Tổng 169 test đạt (cộng từ bảng trên), 0 hỏng. edp_engine lib 108 (GĐ1c2 thêm 2 test so với 106 của GĐ1c, `testutil::tests::brightest_window_*` và `edge_window_*`).

### Kích thước wasm (Task 3 Bước 6)

`edp_wasm.wasm` (release, wasm32): **1775490 byte**, bằng số đo ở GĐ1b3b (`docs/gd1/GD1b3b-results.md`), vì edp-raw nằm ngoài đồ thị wasm (`cargo tree` không có `edp-raw`).

## Khai báo giới hạn và điểm lệch

Chép nguyên bảng từ plan GĐ1c2, mục "Khai báo giới hạn và điểm lệch".

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | `HighlightMode` chỉ có `Clip` và `Rebuild(3..=9)`; không có unclip và blend | bài thử có đối chứng (spec mục 2): unclip và blend kém hẳn rebuild | không có |
| 2 | `DecodeOptions::default()` là `Clip` trong lúc thực thi Task 1 đến 3; Task 4 đã đổi thành `Rebuild(7)` sau khi chủ dự án chọn n = 7 (2026-11-12) | giữ hash của (c) không đổi trong lúc thực thi; chủ dự án muốn bật cho mọi ảnh vào | các test truyền chế độ rõ ràng nên không phụ thuộc mặc định |
| 3 | `saturated_fraction` ở chế độ rebuild đo độ chạm trần của bộ đệm 16-bit LibRaw (pixel có kênh bằng 65535), không phải độ cháy theo nghĩa kẹp | cùng định nghĩa với (c) | không dùng để so với chế độ `Clip` |
| 4 | serde_json mặc định có thể lệch 1 bit khi đọc lại số thực f64, nên test so metadata qua JSON cho phép `saturated_fraction` lệch tối đa 1e-12 (các trường khác giống hệt) | tránh đổi cấu hình serde_json của cả workspace (sẽ ảnh hưởng đọc Recipe của engine) | chỉ ở test `isolated.rs` |
| 5 | Thời gian rebuild tăng rất nhanh theo n và theo số pixel cần dựng lại (controller đo ở thư mục thử, profile dev): NEF 20,88 MP 1,6; 2,6; 6,8; 21,1 s cho n = 3, 5, 7, 9 so với khoảng 1,1 s của `Clip`; ARW 32,95 MP 2,0; 3,7; 10,4; 32,0 s; R6 20,17 MP 1,2; 1,9; 4,1; 6,8 s | tính toán của LibRaw | chỉ ghi nhận (DEC-018); chủ dự án cân nhắc khi chọn n |
| 6 | Pixel cháy hẳn cả ba kênh chỉ lên được đến trần dữ liệu thật (= `gain`, R6 1,763); ở R6 từ phân vị 90 của vùng cháy đã chạm trần | không có thông tin vượt trần cảm biến | không dựng lại vượt trần (spec mục 4) |
| 7 | Hai hàm `brightest_window`, `edge_window` thêm vào `edp_engine::testutil` (mô-đun công khai dùng cho test và ví dụ); `testutil` ghi "chỉ ảnh tổng hợp": hai hàm chỉ nhận một `ImageBuf` bất kỳ, ảnh thật chỉ đọc trong test và ví dụ qua đường dẫn bên ngoài | cần dùng chung giữa test và ví dụ | không đổi hành vi engine |
| 8 | Bài thử có đối chứng `highlight_synth.py` chỉ trên **một ảnh ARW** (`half_size`), vùng cắt giả lập | spec mục 5 điểm 1 | bằng chứng mô tả, không phải chỉ tiêu chất lượng |
| 9 | Test `highlight.rs` giải mã 20 lần ở profile dev (khoảng 4 phút); `highlight_parity` của engine cần biến `EDP_HIGHLIGHT_F32` trỏ tới tệp `.f32` rebuild (thiếu thì **hỏng**, cùng quy ước các test cần mẫu) | quy ước dự án | `cargo test --workspace` cần chuẩn bị tệp `.f32` trước (Task 3 Bước 1) |
| 10 | Gói ảnh duyệt từ ảnh R6 có thể chứa người | mẫu do chủ dự án cung cấp | chỉ chủ dự án xem; subagent không mở |

Ghi chú về điểm 5: số đo lần chạy test (Task 1, cùng máy, profile dev) là NEF rebuild9 21,785 s, ARW 32,428 s, R6 6,986 s, cao hơn số controller đo trước (21,1; 32,0; 6,8 s) tối đa 0,7 s: cùng cỡ, không khớp từng chữ số. Số của chính test trong bảng "Thời gian giải mã" là số chuẩn.

## Phát hiện

1. **Thời gian rebuild tăng nhanh theo n.** Trên NEF, 1,6 s ở n = 3 lên 21,8 s ở n = 9 (Task 1). ARW 2,0 s lên 32,4 s. R6 1,2 s lên 7,0 s (Task 1 và Task 3 Bước 1: 1,7 s lên 7,3 s ở CLI). CR2 gần như không đổi theo n (khoảng 1,25 s). Số đo, không phải chỉ tiêu (DEC-018).
2. **Rebuild 3 so với 9 ở ô giảm 1 EV.** Số màu khác nhau: clip 1748, rebuild 3 là 3700, rebuild 9 là 4786. Lệch chuẩn luma: clip 7,5, rebuild 3 là 18,4, rebuild 9 là 18,9. Rebuild 9 có nhiều màu hơn rebuild 3 nhưng khác biệt nhỏ hơn khác biệt giữa clip và rebuild. Chỉ là số thống kê, không phải đánh giá thẩm mỹ.
3. **serde_json lệch 1 bit f64** khi đọc lại metadata (khai báo điểm 4); test `isolated` cho phép lệch tối đa 1e-12 ở `saturated_fraction`, các trường khác giống hệt.
4. **Cờ lệch CR3 EOS RP ở (c) không còn ở rebuild.** Ở (c), CR3 lệch 6 pixel so với rawpy ở chế độ `Clip`. Ở rebuild 3, 5, 7, 9, băm CR3 giống rawpy từng bit (Task 1). Lệch ở `Clip` vẫn còn và chưa rõ nguyên nhân (xem `docs/gd1/GD1c-results.md`, điểm 2).
5. **Thang đo được khớp `gain` đến 4e-4 trên R6 và các tệp khác** (tiêu chí 4): hệ số phục hồi đúng về mặt tỷ lệ.

## Việc còn mở

- Hướng B và C (phương án khác của vùng cháy) chỉ làm khi cần.
- Chống cháy sáng theo chủ đề ở GĐ2.
- Thêm ảnh cháy và model khác (chỉ mẫu EOS R6 và bốn model đã thử).
- Thời gian rebuild cao (khai báo điểm 5): cân nhắc khi có yêu cầu tốc độ; hiện mặc định n = 7 (NEF 7,8 s, ARW 10,5 s, CR3 8,5 s, R6 4,3 s ở profile dev, số đo Task 1).
