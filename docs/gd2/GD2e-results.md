# GĐ2e — Kết quả: đường auto-edit trọn gói (`edp-auto`)

Ngày thực thi: 2026-11-14. Spec: docs/superpowers/specs/2026-11-14-edp-gd2e-auto-edit-cli-design.md (đã duyệt 2026-11-14, kèm mục 3.7 "Điều chỉnh khi dựng thử"). Plan: docs/superpowers/plans/2026-11-14-edp-gd2e-auto-edit-cli.md.

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB, NVIDIA RTX 3050 Laptop qua Vulkan. Rust 1.99.1 `x86_64-pc-windows-gnu`, target `wasm32-unknown-unknown`. Python venv `spikes\.venv`. Các lệnh chạy với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`.

Trạng thái: GĐ2e Task 1 đến 6 đã thực thi. Tiêu chí 1 đến 7 **PASS**; tiêu chí 8 **FAIL**, chủ dự án chấp nhận khai báo (duyệt bằng mắt ngày 2026-11-14). **GĐ2e đóng ngày 2026-11-14 có điều kiện**: đường chạy trọn gói đạt; cải thiện phơi sáng cho ảnh tương phản cao và ngược sáng chuyển sang GĐ2f.

## Tiêu chí ra (spec mục 7)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Test đạt, wasm không đổi | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (log `scratchpad\sdd\gd2e\task-5-test-workspace.log`, thoát 0): mọi binary `test result: ok`, 0 `failed`, tổng **306** test (288 của GĐ2d cộng 15 test thuần và 3 test tích hợp của `edp-auto`). `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`, `edp-analyze` và `edp-theme` cùng target: đều `Finished`. `edp_wasm.wasm` = **1788272** byte, không đổi. |
| 2 | Test đơn vị và tích hợp của `edp-auto` (gồm xuất nhiều định dạng cùng lúc) | PASS | Task 1 Bước 15: 15 test thuần đạt: `cli` 4 (`defaults_match_the_spec`, `every_option_is_read`, `invalid_command_lines_are_rejected_with_a_reason`, `list_themes_and_theme_validation`); `discover` 2 (`directory_scan_is_flat_filtered_by_extension_and_sorted`, `explicit_files_are_kept_and_errors_are_reported`); `options` 5 (gồm `several_formats_keep_order_and_qualities`, `stems_output_paths_and_collisions`); `planned` 1 (`planned_outputs_follow_the_selected_formats_and_previews`); `report` 3 (`ok_report_has_every_key_and_no_gps_or_serial`, `failed_report_carries_the_error_and_tolerates_missing_parts`, `summary_csv_has_header_rows_and_quoting`). Task 2 Bước 3: 3 test tích hợp đạt, gồm `four_formats_preview_baseline_recipe_and_report_are_written` (xuất jpeg, png16, tiff16, webp cùng lúc), `unsupported_input_fails_cleanly_with_a_report_and_no_temp_files`, `missing_required_model_is_an_environment_error_and_optional_one_is_not`. |
| 3 | Kiểm độc lập bằng Python: 0 kiểm tra hỏng ở bộ 2 ảnh và bộ 42 ảnh | PASS | Bộ 2 ảnh: Task 3 Bước 5, `tools\auto\check_outputs.py target\review\g2e\run2a`: `2 báo cáo: 2 ok, 0 lỗi; 8 tệp ảnh xuất đã kiểm`, `kết quả: 0 kiểm tra hỏng`. Bộ 42 ảnh: Task 4 Bước 3, cùng lệnh trên `target\review\g2e\run42`: `42 báo cáo: 42 ok, 0 lỗi; 42 tệp ảnh xuất đã kiểm`, `kết quả: 0 kiểm tra hỏng`. Chạy lại ở Task 5: `check_outputs.py target\review\g2e\run42` cho cùng kết quả (`0 kiểm tra hỏng`). |
| 4 | Nhất quán độ phân giải (xấp xỉ, không phải đảm bảo) | PASS | `check_outputs.py` trên bộ 42 ảnh (chạy lại Task 5), thu nhỏ tuyến tính: trung bình chênh nhỏ nhất **0,753**, trung vị **1,522**, lớn nhất **5,776** (ngưỡng thô 10 bậc 8-bit, spec 3.7); p99 lớn nhất **40,0**. Mọi ảnh dưới 10 bậc. Đây là đo xấp xỉ bản xem trước và ảnh đầy đủ, không phải đảm bảo (xem điểm lệch 2). |
| 5 | Tất định (Recipe và ảnh giống từng byte) | PASS | Task 3 Bước 6: chạy lại cùng lệnh 2 ảnh vào `run2b`; so SHA-256 từng tệp (loại `summary.csv` và `*.report.json` vì có thời gian): 14 tệp, danh sách khác nhau: rỗng. |
| 6 | Bộ 42 ảnh RAW chạy hết; `skin_fraction` khớp GĐ2d ở 37 ảnh; thời gian và dung lượng ghi lại | PASS | Task 4 Bước 2 đến 6: `edp-auto` (bản release) với `--theme neutral-muse --with-baseline`: 42 dòng `ok`, 0 `failed`, thoát 0. Đối chiếu `skin_fraction` (từ `summary.csv` của run42 và `target\review\g2d\ext\summary.csv`, Task 5, lệnh `task5_skin_compare.py`): ghép đủ 37 / 37, chênh lớn nhất **4,86e-7** (x05), 0 ảnh chênh > 1e-6. Năm ảnh cũ so với `target\review\g2d\skin\report.json`: chênh lớn nhất **3,7e-7**. Thời gian và dung lượng: xem mục Kết quả đo. |
| 7 | Tài liệu (kiến trúc, `export-spec.md`, hướng dẫn dùng) | PASS | `docs/architecture/architecture.md` (dòng sơ đồ và hàng bảng của `edp-auto`) và `docs/specs/export-spec.md` (mục 9) cập nhật ở Task 6 Bước 2 và 3. CLAUDE.md không sửa trong Task 6 (ngoài danh sách tệp của Task 6). |
| 8 | Chủ dự án duyệt bằng mắt bản xem trước, bản "trước" và ảnh xuất | FAIL (chủ dự án chấp nhận khai báo) | Bảng ghép `target\review\g2e\sheets42\sheet_<tên>.jpg` (42 tệp, `make_sheets.py`, Task 4 Bước 7); hướng dẫn `docs/gd2/GD2e-huong-dan-duyet-auto-edit.md`. Trong danh sách ngắn, chủ dự án nêu 4 ảnh có lỗi phơi sáng rõ: `x22` cháy sáng, `x13` và `x14` còn tối, `x30` cháy sáng và mất ý đồ tối (Phát hiện 4 và 5). |

Dòng tổng: GĐ2e — tiêu chí 1 đến 7 PASS; tiêu chí 8 FAIL (chủ dự án chấp nhận khai báo, chuyển GĐ2f). GĐ2e đóng 2026-11-14 có điều kiện.

## Kết quả đo

### Số test theo binary (`cargo test --workspace`, log `task-5-test-workspace.log`, thoát 0)

| Binary | Số test | Kết quả |
|---|---|---|
| edp_analyze (lib) | 21 | ok |
| edp_analyze: metrics_reference / real_samples / wb_reference | 1 / 1 / 1 | ok |
| edp_analyze: wb_estimate | 11 | ok |
| edp_core (lib) | 23 | ok |
| edp_engine (lib) | 119 | ok |
| b1_parity / b2_parity / b3_parity / b3b_parity | 5 / 5 / 4 / 4 | ok |
| dest_parity / gamut_parity / golden / gpu_parity / highlight_parity | 3 / 1 / 3 / 3 / 1 | ok |
| edp_export (lib) | 38 | ok |
| edp_mask: mask / skin_reference | 6 / 1 | ok |
| edp_raw (lib) / decode / errors / highlight / isolated | 4 / 3 / 3 / 3 / 6 | ok |
| edp_theme (lib) | 18 | ok |
| **edp_auto**: cli 4, discover 2, options 5, planned 1, report 3, session 3 | **18** | ok |
| Binary không có test (edp_auto lib/main, edp_raw CLI, edp_mask lib, edp_wasm, ...) | 0 | ok |

Tổng **306** test đạt, 0 hỏng, 0 `panicked`. Khớp kỳ vọng: 288 của GĐ2d cộng 15 + 3 của `edp-auto`.

### Kích thước wasm (Bước 2)

`edp_wasm.wasm` (release, wasm32): **1788272** byte, không đổi so với GĐ2d. `edp-analyze` và `edp-theme` build wasm32 `Finished`.

### Bộ 42 ảnh RAW (Task 4 và thống kê của Task 5 từ `report.json` và `summary.csv` của `target\review\g2e\run42`)

- Kết quả: 42 / 42 `ok`, 0 lỗi. Lệnh: `target\release\edp-auto.exe` (bản release), `--theme neutral-muse --with-baseline`, định dạng mặc định (JPEG 92 4:4:4). Đầu ra: 42 ảnh JPEG, không có PNG, TIFF hay WebP trong bộ này (các định dạng khác đã kiểm ở Task 2 và Task 3).
- Thời gian (giây; trung vị / lớn nhất / tổng):

| Bước | Trung vị | Lớn nhất | Tổng |
|---|---|---|---|
| Giải mã (decode) | 14,54 | 20,04 | 545,8 |
| Phân tích (analyze) | 1,40 | 1,66 | 55,7 |
| Render | 12,72 | 15,77 | 492,8 |
| Xuất (export) | 4,00 | 5,06 | 156,4 |
| Xem trước (preview) | 1,19 | 1,36 | 48,6 |
| Tổng mỗi ảnh | 34,10 | 43,72 | **1300,3** |

- Bộ nhớ đỉnh của tiến trình giải mã (Job Object): trung vị **1 193 230 336 byte** (≈ 1,11 GiB), lớn nhất **1 441 992 704 byte** (≈ 1,34 GiB), nhỏ nhất 570 667 008 byte. Đây chỉ là bộ nhớ của tiến trình giải mã, không phải của cả chuỗi (điểm lệch 4).
- Chế độ giải mã: `rebuild7` cho mọi ảnh (mặc định `Rebuild(7)`).
- Số ảnh theo định dạng đầu ra: JPEG 42. Theo model máy: Sony ILCE-7RM3 26; Sony ILCE-7M4 9; Canon EOS 5D Mark IV 2; Canon EOS 5DS R 1; Canon EOS 5D Mark II 1; Canon EOS RP 1; Canon EOS R6 1; Nikon Z 30 1.
- Dung lượng: 211 tệp, tổng **294 982 518 byte** (≈ 0,295 GB thập phân; ≈ 0,275 GiB). Số này khớp với số đo của Task 4 Bước 6 (0,275 GB theo đơn vị GiB hiển thị) và số tham chiếu 0,295 GB của controller. Không có tệp `.f32`, không có `.edp-tmp`.
- Quyết định áp dụng theo luật: `protect-skin` applied 8, not_matched 34; `already-warm` applied 39, not_matched 3.

### So sánh `skin_fraction` với GĐ2d

| Nhóm | Số ảnh | Chênh lớn nhất | Ảnh > 1e-6 |
|---|---|---|---|
| 37 ảnh bổ sung | 37 / 37 ghép được | 4,86e-7 (mã x05) | 0 |
| 5 ảnh cũ (nef, arw, cr2, cr3, r6) | 5 / 5 | 3,7e-7 | 0 |

Giá trị run42 có 6 chữ số thập phân (ghi trong `summary.csv`), nên chênh ở mức làm tròn. Phân bố `skin_fraction` của 42 ảnh (Task 4 Bước 4): nhỏ nhất 0,0008, trung vị 0,0209, lớn nhất 0,2064.

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | **Chưa có chỉ tiêu hiệu năng** (Q-009): chỉ đo và ghi thời gian từng bước | spec mục 1, 6 | không tuyên bố đạt hay không đạt về tốc độ |
| 2 | **Bản xem trước là xấp xỉ** của ảnh đầy đủ thu nhỏ: `RenderOpts.scale` chỉ dùng cho bán kính sharpen; clarity và khử nhiễu không co theo `scale` (thiết kế GĐ1b3a, GĐ1d1); ảnh nâng nhiều EV khác nhiều hơn. Thăm dò của controller trên một ảnh (nâng +2,17 EV): chênh trung bình 3,55 bậc 8-bit (chỉ `base` 2,26) | spec mục 3.7 | tiêu chí 3 bậc của spec bản đầu bị thay bằng đo và ghi nhận, kèm ngưỡng thô 10 bậc |
| 3 | Chỉ NVIDIA qua Vulkan (ADR-009); không có GPU thì `edp-auto` thoát mã 2 (không tự lùi sang adapter khác) | spec mục 6 điểm 4 | chưa kiểm adapter khác với ảnh nguyên độ phân giải |
| 4 | Chưa đo bộ nhớ đỉnh của cả chuỗi (chỉ bộ nhớ đỉnh của tiến trình giải mã từ Job Object); máy có 24 GB RAM | spec mục 6 điểm 2 | ghi số đo của tiến trình giải mã |
| 5 | Ảnh `white` (JPG đã tone) không thuộc phạm vi (`edp-raw` chỉ giải mã RAW); bộ ảnh thật là **42 RAW** (5 cũ và 37 bổ sung, không nhãn thẩm mỹ) | spec mục 1 | thay cho "43 ảnh" của bản nháp |
| 6 | Không có đáp án đúng về thẩm mỹ; mọi tham số chủ đề, cân bằng trắng và ngưỡng da vẫn là đề xuất chưa hiệu chỉnh trên bộ ảnh lớn; chỉ chủ dự án xem ảnh | spec mục 6 điểm 6 | duyệt bằng mắt là tiêu chí 8 |
| 7 | Nguồn gốc và giấy phép của 37 ảnh bổ sung chưa rõ; đầu ra chỉ ở máy này; tài liệu chỉ dùng mã `xNN` | spec GĐ2d D7 | không đưa tên tệp hay ảnh vào `docs` |
| 8 | Mọi mặc định (JPEG 92 4:4:4, tile 2048, xem trước 1280, `Rebuild(7)`, giới hạn giải mã 600 giây và 12 GiB, bỏ qua tệp đã có) và ngưỡng là đề xuất của trợ lý | spec mục 5 D3 | chỉnh được bằng tùy chọn |
| 9 | Bước 5 của Task 4 so `skin_fraction` với GĐ2d theo chênh tuyệt đối ≤ 1e-6 thay cho "đến 4 chữ số thập phân", vì `summary.csv` ghi 6 chữ số: chênh lớn nhất 4,86e-7, 0/37 ảnh khác. (Lần so ở 4 chữ số cho 1 ảnh lệch do làm tròn: 0,03775 và 0,0377502.) | phát hiện ở Task 4 Bước 5, controller phán quyết | tiêu chí 6 đo theo ngưỡng 1e-6 |

## Phát hiện

1. **Bản xem trước là xấp xỉ** (điểm lệch 2). Số đo thăm dò của controller (chỉ là thăm dò, không phải số của bộ 42 ảnh): đầy đủ 3,55; chỉ `base` 2,26; chỉ sharpen 2,48; chỉ clarity 2,32; chỉ khử nhiễu 3,28; sharpen cố tình sai `scale` 3,02. Ngưỡng 3 bậc của spec bản đầu bị thay bằng đo và ghi nhận, kèm ngưỡng thô 10 bậc (spec 3.7).
2. **Ảnh `white` là JPG**, không thuộc phạm vi (điểm lệch 5).
3. **Bất thường khi chạy**: không có lỗi chạy nào trong 42 ảnh. Tên tệp của ảnh bổ sung in trong đầu ra của `edp-auto` và `summary.csv` (không đưa vào tài liệu). Thời gian chạy bản release thực tế 1300 s, không khớp số tham chiếu 1332 s của controller (brief ghi thời gian có thể khác; ghi số thật).
4. **Chênh giữa các số làm tròn**: `skin_fraction` trong `summary.csv` ghi 6 chữ số, nên so sánh ở 4 chữ số cho một chênh giả 2,4e-7 (điểm lệch 9).
5. **Bốn ảnh lỗi phơi sáng** (chủ dự án duyệt 2026-11-14; số từ controller, chạy lại `analyze` và `theme_review` trên bốn ảnh; chỉ mã `xNN`). `x13`: EV chuẩn hóa −1,3219, bị chặn bởi giới hạn vùng sáng (`limited_by` = `Highlights`), `luma_p05` 0,0045, `luma_p95` 0,944, 4,94% điểm ảnh chạm trần; `x14`: −1,3399, bị chặn bởi vùng sáng, p05 0,0059, p95 0,944, 4,66% chạm trần; `x22`: +3,1424, không bị chặn, `mean_luma` 0,248, p95 0,591, 2,84% chạm trần; `x30`: +3,2499, không bị chặn, `mean_luma` 0,435, p95 0,804, 4,38% chạm trần. Giải thích là **giả thuyết của controller** (chưa xem ảnh): (a) giới hạn chống cháy chỉ đếm tỷ lệ điểm ảnh chạm trần (tối đa 5%), nên một vùng cháy nhỏ nhưng dễ thấy vẫn được cho qua (`x22`, `x30`); (b) một EV chung cho cả ảnh không xử lý được cảnh có vùng sáng lớn và chủ thể tối: `x13` và `x14` bị hạ EV nên chủ thể còn tối, còn `x22` và `x30` bị nâng gần +3 EV; (c) chủ đề `neutral-muse` chưa có luật nâng bóng hay hạ vùng sáng, trong khi `studio-pro` và `dreamy-muse` có `protect-highlights`. Chuẩn hóa phơi sáng GĐ2a chốt trên 5 ảnh; GĐ2e là lần đầu kiểm trên 42 ảnh.
6. **Vibe bị phá ở ảnh tối chủ ý**: chủ dự án nhận xét `x30` "không ra được vibe truyền thống" sau khi nâng. Nâng trung vị về 0,18 có thể phá ý đồ tối của ảnh (giả thuyết, chưa kiểm).

## Việc còn mở sau GĐ2e

- **GĐ2f**: cải thiện phơi sáng cho ảnh tương phản cao và ngược sáng (bốn ảnh `x13`, `x14`, `x22`, `x30` làm bộ đánh giá khởi đầu); chuẩn hóa phơi sáng GĐ2a, luật chủ đề `protect-highlights` và nâng bóng. Cần brainstorm, spec và plan riêng.
- Nền máy chủ `edp-api`, tài khoản, hàng đợi, giao diện và xem trước WASM; chạy song song.
- Chỉ tiêu hiệu năng (Q-009) khi có số đo.
- Chủ đề cá nhân; chỉnh cục bộ (GĐ3).
- Xuất `.cube`, Linear DNG, DNG kèm XMP.
- `.dng` và model máy khác; adapter ngoài NVIDIA Vulkan.
