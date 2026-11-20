# GĐ2f — Kết quả: phơi sáng cho ảnh tương phản cao và ngược sáng

Ngày thực thi: 2026-11-14. Spec: docs/superpowers/specs/2026-11-14-edp-gd2f-exposure-contrast-design.md (đã duyệt 2026-11-14). Plan: docs/superpowers/plans/2026-11-14-edp-gd2f-exposure-contrast.md.

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB, NVIDIA RTX 3050 Laptop qua Vulkan. Rust 1.99.1 `x86_64-pc-windows-gnu`, target `wasm32-unknown-unknown`. Python venv `spikes\.venv`. Các lệnh chạy với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`.

Trạng thái: **GĐ2f đóng ngày 2026-11-14, có điều kiện.** Tiêu chí 1 đến 6 **PASS**; tiêu chí 7 **PASS có điều kiện khai báo** (chủ dự án chốt đóng, giữ biến thể E nguyên văn; bốn ảnh còn vấn đề chuyển sang GĐ2g, xem điểm lệch 9).

## Tiêu chí ra (spec mục 7)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Test đạt, wasm không đổi | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (log `scratchpad\sdd\gd2f\task5-test.log`, thoát 0): mọi binary `test result: ok`, 0 `failed`, 0 `panicked`, tổng **308** test (306 của GĐ2e cộng 2 test mới của `edp-theme`). `cargo build -p edp-wasm`, `edp-analyze`, `edp-theme` cùng `--target wasm32-unknown-unknown --release -j 2`: đều `Finished` (log `scratchpad\sdd\gd2f\task5-wasm.log`). `edp_wasm.wasm` = **1788272** byte, không đổi. |
| 2 | Mặc định mới và luật tông có test; Rust khớp numpy ở bộ tham số mới | PASS | Task 1 Bước 4: `cargo test -p edp-analyze --lib`: 21 passed (gồm `defaults_are_the_values_chosen_by_the_owner` với `max_abs_ev` 2,0 và `clip_limit` 0,15). Task 1 Bước 6: `real_samples` 1 passed; bộ `l15_ev2` Rust khớp numpy, chênh tối đa 0,0064 EV (cr2). Task 1 Bước 7: `wb_estimate` 11 passed. Task 2 Bước 7: `cargo test -p edp-theme`: 20 passed, gồm `tone_rules_apply_to_all_five_themes_on_a_high_contrast_analysis` và `tone_rules_stay_quiet_on_a_balanced_or_boundary_analysis_and_every_theme_is_version_2`. |
| 3 | 5 chủ đề hợp lệ, `version` 2; 30 Recipe hợp lệ | PASS | Task 3 Bước 7: `theme_review.exe` exit 0, mọi chủ đề `trường bị kẹp 0`; `check_recipes.py` `PASS 30 Recipe được kiểm (5 chủ đề × 6 ảnh)`, `kết quả: 0 kiểm tra hỏng` (log `target\review\g2f\check.log`). Luật `lift-deep-shadows` và `tame-bright-areas` áp 3/3 ở cả 5 chủ đề; `tame-clipping` áp 3/3 ở 4 chủ đề (không có ở `studio-pro`). |
| 4 | So sánh cũ và mới (12 ảnh × 5 chủ đề) | PASS | Task 3 Bước 5 và 6: `exposure_compare.exe` exit 0, 120 JPEG (12 × 5 × cu/moi) ở `target\review\g2f\cmp`; `compare_sheets.py` ghi 12 bảng ghép (exit 0). EV của `neutral-muse` khớp đúng kỳ vọng của Task 3 Bước 5 ở 12 / 12 ảnh (bảng dưới). |
| 5 | Bộ 42 ảnh chạy hết (42 / 42 `ok`), 0 kiểm tra hỏng, bảng EV cũ và mới | PASS | Task 4 Bước 3: `edp-auto` (bản release) `--theme neutral-muse --with-baseline`, `xong: 42 ảnh, 0 lỗi` (log `target\review\g2f\run42.log`, thoát 0). Bước 4: `check_outputs.py target\review\g2f\run42`: `42 báo cáo: 42 ok, 0 lỗi; 42 tệp ảnh xuất đã kiểm`, `kết quả: 0 kiểm tra hỏng`. Bước 5: `compare_runs.py` ghép 42 / 42, 25 ảnh đổi EV hơn 0,25 (bảng ở mục Kết quả đo). Bước 6: 211 tệp, không còn `.f32`. |
| 6 | Tài liệu: `docs/specs/themes.md`, `recipe-theme.md`, `color-pipeline.md` và hướng dẫn duyệt cập nhật theo GĐ2f | PASS | Task 6 Bước 2 đến 4 (chỉ sửa văn bản; kiểm bằng tìm chuỗi sau khi sửa và `grep` `"version": 2` cùng ba id luật trong 5 `themes/<id>/theme.json`, xem báo cáo Task 6). |
| 7 | Chủ dự án duyệt bằng mắt bảng so sánh (12 ảnh × 5 chủ đề) | PASS có điều kiện khai báo | Chủ dự án xem 12 bảng `target\review\g2f\sheets\<mã>_so_sanh.jpg` và chốt đóng 2026-11-14 ("Đóng GĐ2f như hiện tại", không đổi tham số, `version` giữ 2). Nhận xét: `x13` bản cũ làm da tối, bản mới tốt hơn; `x22` bản cũ cháy sáng và mờ, bản mới tốt hơn; `x08` tốt cả hai; `x28` khá tốt; `x32` quá tốt; `x04` bản mới màu tươi hơn nhưng còn cháy sáng khá nhiều; `nef` còn da tối, ảnh tối chưa đẹp; `x07` muốn da người trắng và nền giữ tông vàng nắng; `x30` muốn vùng người sáng hơn, nền tối đi để nổi người. Không nêu vấn đề riêng cho chủ đề nào; không chấm `x14`, `x01`, `arw`. Bốn ảnh còn vấn đề (`nef`, `x04`, `x07`, `x30`) chưa xử lý, chuyển sang GĐ2g. Bằng chứng: bảng `target\review\g2f\sheets\<mã>_so_sanh.jpg`; hướng dẫn `docs/gd2/GD2f-huong-dan-duyet-phoi-sang.md` (mục 7). |

Dòng tổng: GĐ2f — tiêu chí 1 đến 7 PASS (tiêu chí 7 có điều kiện khai báo); GĐ2f đóng 2026-11-14 có điều kiện; việc còn mở chuyển sang GĐ2g.

## Kết quả đo

### Số test theo binary (`cargo test --workspace`, log `task5-test.log`, thoát 0)

| Binary | Số test | Kết quả |
|---|---|---|
| edp_analyze (lib) | 21 | ok |
| edp_analyze: metrics_reference / real_samples / wb_estimate / wb_reference | 1 / 1 / 11 / 1 | ok |
| edp_auto: cli 4, discover 2, options 5, planned 1, report 3, session 3 | 18 | ok |
| edp_core (lib) | 23 | ok |
| edp_engine (lib) | 119 | ok |
| b1_parity / b2_parity / b3_parity / b3b_parity | 5 / 5 / 4 / 4 | ok |
| dest_parity / gamut_parity / golden / gpu_parity / highlight_parity | 3 / 1 / 3 / 3 / 1 | ok |
| edp_export (lib) | 38 | ok |
| edp_mask: mask / skin_reference | 6 / 1 | ok |
| edp_raw (lib) / decode / errors / highlight / isolated | 4 / 3 / 3 / 3 / 6 | ok |
| edp_theme (lib) | **20** (GĐ2e: 18) | ok |
| Binary không có test (CLI, wasm, ...) | 0 | ok |

Tổng **308** test đạt, 0 hỏng, 0 `panicked`. Khớp kỳ vọng: 306 của GĐ2e cộng 2 test mới của `edp-theme`.

### Kích thước wasm (Bước 2)

`edp_wasm.wasm` (release, wasm32): **1788272** byte, không đổi so với GĐ2e. `edp-analyze` và `edp-theme` build wasm32 `Finished`.

### Bảng EV cũ → mới, 12 ảnh (`neutral-muse`, từ `target\review\g2f\compare.log`)

Cột "cũ" là `max_abs_ev` 4,0 và `clip_limit` 0,05; cột "mới" là 2,0 và 0,15. Ràng buộc là `limited_by`. Chạm trần là tỷ lệ điểm ảnh chạm trần sau EV. `mean_luma` là trung bình luma tuyến tính sau EV. Tone là giá trị do luật tông đặt trong Recipe (không phải đo đầu ra).

| Mã | EV cũ (ràng buộc) | EV mới (ràng buộc) | Chạm trần cũ → mới | mean_luma cũ → mới | Tone shadows/highlights cũ → mới |
|---|---|---|---|---|---|
| x13 | −1,32 (Highlights) | −0,48 (Highlights) | 0,0494 → 0,1488 | 0,194 → 0,348 | +12/−10 → +37/−50 |
| x14 | −1,34 (Highlights) | −0,71 (Highlights) | 0,0466 → 0,1491 | 0,218 → 0,337 | +12/−10 → +37/−50 |
| x22 | +3,14 (None) | +2,00 (MaxEv) | 0,0284 → 0,0124 | 0,248 → 0,113 | +12/−10 → +12/−10 |
| x30 | +3,25 (None) | +2,00 (MaxEv) | 0,0438 → 0,0237 | 0,435 → 0,183 | +12/−10 → +12/−25 |
| x01 | +1,26 (Highlights) | +1,37 (None) | 0,0493 → 0,0602 | 0,262 → 0,282 | +12/−10 → +12/−25 |
| x07 | −0,09 (Highlights) | +1,39 (Highlights) | 0,0495 → 0,1486 | 0,178 → 0,493 | +12/−10 → +12/−50 |
| x08 | −0,75 (Highlights) | −0,07 (Highlights) | 0,0498 → 0,1470 | 0,232 → 0,373 | +12/−10 → +12/−50 |
| nef | +2,17 (Highlights) | +2,00 (MaxEv) | 0,0496 → 0,0409 | 0,143 → 0,128 | +12/−10 → +37/−25 |
| x28 | −1,09 (Highlights) | +1,01 (None) | 0,0474 → 0,1114 | 0,136 → 0,584 | +12/−10 → +12/−50 |
| x32 | −0,29 (Highlights) | +1,29 (Highlights) | 0,0499 → 0,1493 | 0,177 → 0,525 | +12/−10 → +12/−50 |
| x04 | +0,77 (Highlights) | +2,00 (MaxEv) | 0,0498 → 0,1131 | 0,190 → 0,444 | +12/−10 → +12/−50 |
| arw | +0,91 (Highlights) | +2,00 (MaxEv) | 0,0498 → 0,0994 | 0,167 → 0,354 | +12/−10 → +12/−50 |

Ghi chú: EV, ràng buộc, chạm trần và `mean_luma` giống nhau ở cả 5 chủ đề (tính trước khi áp luật). Tone của bốn chủ đề còn lại khác `neutral-muse` theo luật riêng (ví dụ `elegant` có `tone.shadows` −5 ở cả cũ và mới; `studio-pro` `highlights` −52 đến −60 ở bản mới), số đầy đủ ở `compare.log`.

### Bộ 42 ảnh RAW (Task 4, `target\review\g2f\run42`)

- Kết quả: 42 / 42 `ok`, 0 lỗi, thoát 0. Lệnh: `target\release\edp-auto.exe`, `--theme neutral-muse --with-baseline`, định dạng mặc định (JPEG 92 4:4:4).
- Thời gian: tổng **1317 s**, trung vị **34,8 s**, lớn nhất **47,3 s** (kỳ vọng của controller: 1265 s, 33,5 s, 44,8 s; chênh do máy, không ảnh hưởng kết quả).
- Dung lượng: 211 tệp, không còn tệp `.f32`.
- Độ phân giải (thu nhỏ tuyến tính, `check_outputs.py`): trung bình chênh nhỏ nhất **0,753**, trung vị **1,583**, lớn nhất **5,641**; p99 lớn nhất **34,0**. Đây là đo xấp xỉ, không phải đảm bảo (xem điểm lệch 2).
- Ràng buộc EV: cũ `Highlights` 31, `None` 11; mới `None` 18, `MaxEv` 14, `Highlights` 10.
- EV đổi: **25 / 42 ảnh đổi hơn 0,25**; đổi trung bình **+0,366**, trung vị **+0,310**. Giảm nhiều nhất: x30 +3,25 → +2,00; x22 +3,14 → +2,00; x31 +2,73 → +2,00; cu01 +2,17 → +2,00; x37 +2,09 → +2,00. Tăng nhiều nhất: x28 −1,09 → +1,01; x32 −0,29 → +1,29; x07 −0,09 → +1,39; x04 +0,77 → +2,00; cu02 +0,91 → +2,00. EV mới lớn nhất 2,0; nhỏ nhất −0,714.

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | **Thay đổi toàn cục và thay quyết định đã chốt ở GĐ2a** (`max_abs_ev` 4,0 và `clip_limit` 0,05, chủ dự án chốt trên 5 ảnh): 25 trên 42 ảnh đổi EV hơn 0,25 ở lần chạy thử | spec mục 6 điểm 1 | ảnh đã quen kết quả cũ đổi EV |
| 2 | Ngưỡng và mức cộng của ba luật tông suy từ 4 ảnh lỗi (nguy cơ khớp quá mức); 4 ảnh đối chiếu chỉ kiểm hồi quy sơ bộ | spec mục 6 điểm 2 | chủ dự án duyệt trên 12 ảnh |
| 3 | Chỉ `neutral-muse` đã được chủ dự án xem với biến thể E; bốn chủ đề còn lại chưa xem (đặc biệt `elegant` cố ý hạ bóng và tương phản cao; `studio-pro` nền trắng) | spec mục 6 điểm 3 | duyệt bằng mắt (tiêu chí 7) |
| 4 | **Cho chạm trần 15% là rủi ro lớn nhất**: ở lần chạy thử `x28`, `x32`, `x07` sáng hơn nhiều (độ sáng trung bình mới 0,5 đến 0,58, p95 đến 4,19) và 14 ảnh chạm giới hạn nâng 2 EV; chủ dự án chưa xem các ảnh này | spec mục 6 điểm 4 | 12 ảnh so sánh gồm cả các ảnh đó |
| 5 | Ảnh cần nâng hơn +2 EV (như `x22`, `x30`) chỉ được nâng +2 nên tối hơn mức trung vị 0,18 | spec mục 6 điểm 5 | chủ dự án thấy tốt ở biến thể E |
| 6 | Chưa kiểm trên ảnh nền trắng RAW thật; chưa đo ngoài bộ 42 ảnh | spec mục 6 điểm 6 | |
| 7 | Không có đáp án đúng về thẩm mỹ; mọi tham số là đề xuất; chỉ chủ dự án xem ảnh | spec mục 6 điểm 7 | |
| 8 | `studio-pro` không thêm `tame-clipping` (đã có `protect-highlights` giống hệt, spec D4); `elegant` nhận cả `lift-deep-shadows` dù cố ý hạ bóng (spec D5) | spec mục 5 | chủ dự án xem và nêu chỗ chỉnh |
| 9 | Tiêu chí 7 đóng có điều kiện: bốn ảnh còn vấn đề chủ dự án nêu (`nef` da tối; `x04` cháy sáng; `x07` muốn da trắng và nền giữ tông nắng; `x30` muốn người sáng hơn, nền tối đi) chưa xử lý trong GĐ2f | nguyên nhân là phơi sáng một EV chung và cắt cứng ở 1,0, không sửa được bằng tham số toàn ảnh (số đo `ev_sweep`, Phát hiện 5) | chuyển sang GĐ2g |

## Phát hiện

1. **Siết giới hạn cháy xuống 1% làm mọi ảnh tối hẳn** (thử nghiệm của controller: `nef` +2,17 → +0,96 EV, `x30` +3,25 → −0,17 EV). Vì vậy chọn cho chạm trần 15% và nén vùng sáng bằng luật tông.
2. **Ảnh sáng lên nhiều nhất ở bộ 42**: `x28` (mean_luma mới 0,584, p95 4,19), `x32` (0,525), `x07` (0,493). **14 ảnh chạm giới hạn nâng 2 EV** (`MaxEv`). Đây là điểm lệch 4; chủ dự án cần xem các ảnh này trước khi duyệt.
3. **Bất thường khi chạy**:
   - Task 1 Bước 5: hai lần đầu lỗi `_ArrayMemoryError` ở `arw` do RAM trống chỉ khoảng 1 GB (tiến trình khác giữ khoảng 8 GB). Lần thứ ba, khi RAM trống 7,92 GB, chạy thành công. Không sửa script.
   - Task 3: RAM trống xuống khoảng 0,5 đến 1 GB trong lúc chạy; không có lỗi bộ nhớ, không phải chạy lại.
   - `cargo test --workspace`: test `highlight` chạy khoảng 238 s, `session` khoảng 77 s; không lỗi.
   - Build release `edp-auto` có 15 cảnh báo từ crate `edp-raw` (lớp keo C++ cũ, `strncpy`); không có cảnh báo từ `edp-auto`, `edp-analyze`, `edp-theme`.
   - Không có tệp RAW nào bị lỗi giải mã; không có số liệu bất thường.
4. **Chưa đo tông đầu ra thật**: bảng tone của mục Kết quả đo là giá trị luật đặt trong Recipe, không phải đo trên ảnh đã xuất. Việc đo tông đầu ra (nếu cần) để sau.
5. **Tham số toàn ảnh không sửa được `x04`** (số đo của controller bằng lệnh `ev_sweep`, mã thử ở `E:\tools\probe\gd2f\crates\edp-engine\examples\ev_sweep.rs`, không nằm trong dự án; không chạy lại trong Task 6). EV mới của `neutral-muse`; "chạm trần" là tỷ lệ điểm ảnh vượt 1,0 sau chuẩn hóa:

| Phương án | `x04` | `x07` | `x32` | `x28` | `nef` | `arw` |
|---|---|---|---|---|---|---|
| Hiện tại (`clip_limit` 0,15, nâng tối đa 2 EV) | +2,00 (MaxEv), 11,3% | +1,39 | +1,29 | +1,01 | +2,00 | +2,00 |
| `clip_limit` 0,10 | +1,77 | +0,81 | +0,71 | +0,75 | +2,00 | +2,00 |
| `clip_limit` 0,08 | +1,46 | +0,51 | +0,45 | −0,69 | +2,00 | +1,64 |
| `clip_limit` 0,06 | +1,06 | +0,17 | +0,02 | −1,02 | +2,00 | +1,22 |
| nâng tối đa 1,5 EV | +1,50 | +1,39 | +1,29 | +1,01 | +1,50 | +1,50 |

Kết luận: không tham số toàn ảnh nào (`clip_limit` hay `max_abs_ev`) sửa `x04` mà không hạ `x07`, `x32`, `x28` (đã được khen; tỷ lệ chạm trần của chúng 11,1 đến 14,9% không thấp hơn `x04` 11,3%) hoặc làm `nef` tối hơn (`nef` ở +2 EV vẫn mean_luma 0,128 vì bị `MaxEv` cắt). Luật tông `highlights` và `whites` chỉ kéo xuống tối đa khoảng 1,5 và 0,6 EV ở vùng rất sáng (`params.rs`: `HIGHLIGHTS.range_ev` 1,5; `WHITES.range_ev` 0,6), không kéo vùng p95 1,85 về dưới 1,0. **Giả thuyết của controller (chưa kiểm):** cần đường cong nén vùng sáng mềm (roll-off) ở bước render và phơi sáng theo vùng da hoặc chủ thể.

## Việc còn mở sau GĐ2f

Mở GĐ2g, cần brainstorm, spec và plan riêng trước khi code:

- (a) `nef`, `x07`, `x30`: phơi sáng theo vùng da và chủ thể (da sáng hơn; nền giữ tông vàng nắng hoặc tối đi để nổi bật người; liên quan FR-018, UC-006, mask lớp ở GĐ3; `edp-mask` đã có `class_map` da).
- (b) `x04`: nén vùng sáng mềm (roll-off) thay vì cắt cứng ở 1,0 (đổi shader và golden).
- (c) tham số chuẩn hóa theo từng chủ đề (spec D6); hiệu chỉnh tinh luật tông từng chủ đề theo nhận xét của chủ dự án.
- (d) thuật toán mới nếu luật tông không đủ; bộ ảnh đánh giá lớn hơn có ảnh nền trắng RAW (chưa kiểm trên ảnh nền trắng RAW thật).
- (e) nền máy chủ `edp-api`, giao diện, chỉnh cục bộ GĐ3, xuất `.cube`, Linear DNG, DNG kèm XMP.
