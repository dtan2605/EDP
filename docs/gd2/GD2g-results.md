# GĐ2g — Kết quả: lớp vùng trong engine và chỉnh tự động theo da, nền

Ngày thực thi: 2026-11-14. Spec: docs/superpowers/specs/2026-11-14-edp-gd2g-subject-layers-design.md (đã duyệt 2026-11-14; dùng mục 1 đến 7 và mục 9). Plan: do controller giữ (brief Task 1 đến 8).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB, NVIDIA RTX 3050 Laptop qua Vulkan. Rust 1.99.1 `x86_64-pc-windows-gnu`, target `wasm32-unknown-unknown`. Python venv `spikes\.venv`. Lệnh cargo chạy với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`.

Trạng thái: **Task 1 đến 8 hoàn tất; tiêu chí 1 đến 7 PASS; tiêu chí 8 không chạy (khai báo, giới hạn 6); tiêu chí 9 PASS có điều kiện khai báo (chủ dự án duyệt 2026-11-14); tiêu chí 10 PASS. Không còn việc chờ chủ dự án; GĐ2g đóng có điều kiện.**

## Tiêu chí ra (spec mục 7)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Spike S-7 đạt; `cargo test --workspace` không hỏng; wasm build được | PASS | S-7: PASS có giới hạn (docs/spikes/S-7-results.md). `cargo test --workspace -j 2 -- --test-threads=1` (log `target\review\g2g\task7_test.log`, thoát 0): 47 binary đều `test result: ok`, 0 `failed`, 0 `panicked`, tổng **343** test (GĐ2f: 308, tăng 35). `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (log `target\review\g2g\task7_wasm.log`, thoát 0). |
| 2 | Không có lớp thì giống từng bit với trước GĐ2g | PASS | `layers_parity::zero_weight_layers_equal_no_layers_bit_for_bit` trong `cargo test -p edp-engine --test layers_parity` (6 passed, Task 5). |
| 3 | GPU so CPU với lớp vùng | PASS | `layers_parity` (Task 5, `-- --nocapture`): nvidia_vulkan, nvidia_dx12, warp, mỗi backend 11 ca × 3 ảnh, ΔE2000 tối đa 0,109465, lệch 8-bit tối đa 1. |
| 4 | Rust khớp numpy trên chỉ số vùng | PASS | Task 3: `tools/mask/subject_reference.py` trên 100 ảnh mặt tổng hợp; `cargo test -p edp-mask --test subject_reference` (1 passed): chênh `person_fraction` 0,000e0, `skin_luma` tương đối 1,488e-16, số điểm da tương đối 0,000e0. |
| 5 | Recipe có `layers` hợp lệ theo schema | PASS | Task 6 Bước 5 (`check_layers.py`, Draft 2020-12): 42 Recipe, 40 có lớp, 0 vi phạm schema. Lớp: `auto-background` 40, `auto-skin` 35. |
| 6 | 42 ảnh chạy hết; kiểm đầu ra; tất định | PASS | Task 6 Bước 4: `edp-auto` (release) `--theme neutral-muse --with-baseline`, `xong: 42 ảnh, 0 lỗi`; `check_outputs.py`: 0 kiểm tra hỏng. Tất định: chạy lại 17 ảnh gốc cho 68 tệp (51 `.jpg`, 17 `.recipe.json`), giống từng byte 68/68 (xem điểm lệch 8). |
| 7 | Wasm không vào `edp-mask`; kích thước wasm | PASS | `edp_wasm.wasm` (release) = **1827984** byte (GĐ2f: 1788272; đổi vì engine đổi mã). `cargo tree -p edp-wasm --target wasm32-unknown-unknown` không có dòng `edp-mask` (0 dòng). |
| 8 | Trình duyệt (Chrome, Edge) | Không chạy | Theo spec mục 9 R8 (giới hạn 6). Shader chỉ kiểm bằng naga và GPU native trên 3 backend. |
| 9 | Chủ dự án duyệt bằng mắt lớp da và lớp nền | PASS có điều kiện khai báo | Chủ dự án xem 11 bảng `target\review\g2g\sheets` (trái GĐ2f, phải GĐ2g) theo `docs/gd2/GD2g-huong-dan-duyet-lop-vung.md`, nhận xét về `nef` và chốt "hiện tại đã ổn" (2026-11-14, xem mục "Kết quả duyệt" bên dưới). Điều kiện: biên bản chỉ ghi nhận xét về `nef`; không chấm từng ảnh khác (`x07`, `x30`, `x13`, `x28`, `x32`, `x08`, `x01`, `arw`, `x04`, `x22`) và không chấm từng chủ đề; chưa xác nhận bằng mắt việc `x07` có da trắng hơn và nền giữ tông nắng, `x30` có người nổi hơn nền; chưa có nhận xét về viền mặt nạ. Không đổi tham số, `version` của 5 chủ đề giữ 3. |
| 10 | Tài liệu cập nhật theo GĐ2g | PASS | Task 8: `docs/specs/recipe-theme.md` (bảng thứ tự có giai đoạn 2a, dòng 8, đoạn `Cập nhật GĐ2g`), `docs/specs/themes.md` (đoạn `Cập nhật 2026-11-14 theo GĐ2g` với bảng `subject` đọc từ `themes/<id>/theme.json`, `version` 3), `docs/ml/mask-ai.md` (đoạn `Cập nhật GĐ2g`), tệp này và `GD2g.json`. Kiểm: xem Bước 5 của Task 8 bên dưới. |

## Kết quả đo thật (Task 1 đến 7)

### Task 1: spike S-7 (`docs/spikes/S-7-results.md`)
- Đầu ra của model là logit; softmax (f64) cho tổng mỗi ô từ 0,9999999999999994 đến 1,0000000000000007.
- 100 ảnh tổng hợp có nhãn: IoU ở ngưỡng 0,5 trung bình **0,828** cho da (trung vị 0,863) và **0,965** cho người (trung vị 0,984).
- 42 ảnh RAW: diện tích người (≥ 0,5) trung vị 0,233, nhỏ nhất 0,007 (`cr2`); diện tích da (≥ 0,5) có 1 ảnh dưới 0,0025 (`cr2` 0,0015).
- Chốt ngưỡng: `person_fraction` là tỷ lệ ô có xác suất người ≥ 0,5 (không dùng trung bình mềm vì nền nhiễu khoảng 0,08); `min_person_fraction` 0,05; `SKIN_MIN_FRACTION` 0,0025.

### Task 2 đến 5: lõi và engine
- `cargo test -p edp-core`: 33 passed (Task 2).
- `cargo test -p edp-analyze -p edp-mask`: edp-analyze lib 24 passed; `mask` 9 passed; `subject_reference` 1 passed (Task 3).
- `cargo test -p edp-theme`: 26 passed, 0 warning (Task 4).
- `cargo test -p edp-engine`: 160 test, 160 passed (Task 5); `layers_parity` ΔE2000 tối đa 0,109465 trên 3 backend native.

### Task 6: edp-auto và chạy 42 ảnh
- `cargo test -p edp-auto`: mọi binary ok, 0 hỏng (Task 6 Bước 2).
- 42 Recipe, 40 có lớp; hai ảnh không có lớp là `cr2` (người 0,007) và `x22` (người 0,033), đúng kỳ vọng S-7 (người dưới 0,05).
- Thời gian mỗi ảnh lên tới khoảng 40,5 giây (bản release, RTX 3050).
- Nhất quán độ phân giải (thu nhỏ tuyến tính, 42 ảnh): trung bình nhỏ nhất 0,754; trung vị 1,557; lớn nhất 5,508; p99 lớn nhất 35,0 (tham khảo, không phải tiêu chí; GĐ2f: 34,0).
- Bảng so sánh `neutral-muse` (11 ảnh, `compare.log`): 10 ảnh có lớp, `x22` không có lớp. `bg_ev` là −0,30 cho mọi ảnh có lớp nền. Các giá trị `skin_ev` và `skin_temp` theo ảnh nằm ở `target\review\g2g\compare.log`:

| Mã | EV | person | skin_luma | skin_ev | skin_temp | Ghi chú |
|---|---|---|---|---|---|---|
| nef | +2,00 | 0,3883 | 0,1712 | +0,71 | −10,6 | |
| x07 | +1,39 | 0,4050 | 0,4118 | bỏ qua | −73,0 | độ sáng da đã trên mức đích |
| x30 | +2,00 | 0,1274 | 0,2012 | +0,48 | −46,6 | |
| x13 | −0,48 | 0,3834 | 0,0813 | +1,50 | — | |
| x28 | +1,01 | 0,0947 | 0,5050 | bỏ qua | −20,1 | |
| x32 | +1,29 | 0,3500 | 0,1320 | +1,08 | — | |
| x08 | −0,07 | 0,7336 | 0,1757 | +0,67 | — | |
| x01 | +1,37 | 0,3418 | 0,1180 | +1,25 | −11,8 | |
| x22 | +2,00 | 0,0333 | — | — | — | không có lớp |
| x04 | +2,00 | 0,0985 | 0,4348 | bỏ qua | −20,2 | |
| arw | +2,00 | 0,2821 | 0,4237 | bỏ qua | −9,3 | |

(`x07` có `skin_temp` −73,0 là số đo của luật; cần chủ dự án xem khi duyệt.)

### Task 7: tổng hợp
- Số test theo binary đủ để kiểm: edp-analyze 24 (GĐ2f 21), edp-mask `mask` 9 (6), edp-theme 26 (20), edp-engine lib 125 (119), `layers_parity` 6 (mới). Tổng 343 (GĐ2f 308).

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Mức đích sáng da, `background_ev`, ngưỡng và `skin_ev_range` của 5 chủ đề là đề xuất của trợ lý, hiệu chỉnh trên ít ảnh (nguy cơ khớp quá mức) | spec mục 6 điểm 7, mục 9 R3 | chủ dự án chỉnh theo mắt |
| 2 | `x30`: model thấy người (12,7% diện tích) nhưng da chỉ 0,25%; lớp da có thể rất nhỏ, lớp nền là lớp chính | S-7 | duyệt bằng mắt |
| 3 | Mặt nạ 256 × 256 thô, có thể viền sáng hoặc tối quanh người | spec mục 6 điểm 2 | duyệt bằng mắt |
| 4 | Model chưa đo công bằng theo tông da; 100 ảnh có nhãn là ảnh tổng hợp | spec mục 6 điểm 3 và 10 | |
| 5 | Mức đích đo trước vùng tông; da sáng có thể chạm trần; `skin_wb: skin_only` chưa sửa tint | spec mục 6 điểm 4 đến 6 | |
| 6 | Chrome và Edge không chạy lại (tiêu chí 8 ghi "không chạy") | spec mục 9 R8 | shader chỉ kiểm bằng naga trên 3 backend native |
| 7 | Mặt nạ khác kích thước giữa các lớp chỉ là xấp xỉ (GĐ2g dùng cùng 256 × 256) | spec mục 9 R7 | |
| 8 | Tính tất định kiểm trên 17 ảnh trong thư mục phẳng `spikes\samples` (68 tệp, giống từng byte 68/68), không phải cả 42 ảnh (mỗi lần chạy 42 ảnh khoảng 30 phút). Brief ghi "5 ảnh" là sai; lần quét thực tế xử lý 17 ảnh, 0 lỗi | giảm thời gian | |
| 9 | `x04` (nén vùng sáng mềm) không thuộc GĐ2g; lớp vùng không sửa được cháy sáng của nó | spec mục 1 | |

## Phát hiện

1. `x30` có người (diện tích 12,7%) dù da chỉ 0,25%: lớp nền là lớp chính, lớp da rất nhỏ.
2. `person_fraction` đo bằng diện tích ô có xác suất người ≥ 0,5. Trung bình mềm không dùng được vì nền nhiễu khoảng 0,08.
3. Bản thử với `skin_ev_range` có giới hạn dưới âm làm hạ da ở ảnh da đã sáng; đã đổi thành [0, cao] (không hạ da).
4. Bất thường khi chạy: Task 5 gặp lỗi biên dịch `layers_parity` (thiếu hàm đã có trong mã); nguyên nhân khả dĩ là rlib cache cũ, chưa xác nhận. Đã chạy `cargo clean -p edp-engine` (báo xóa 2655 tệp, 27,7 GiB; build lại không lỗi). Dữ liệu thử `target\review\*` không bị ảnh hưởng.
5. Build release `edp-auto` và `edp-raw` có 14 cảnh báo từ build script C++ của `edp-raw` (`strncpy`), có sẵn từ trước, không do GĐ2g.
6. Task 6: `compare.log` ghi bằng `Out-File` nên có BOM; nội dung không ảnh hưởng số liệu.

## Kết quả duyệt (2026-11-14)

- Chủ dự án xem 11 bảng so sánh GĐ2g (trái GĐ2f, phải GĐ2g) và nhận xét về `nef`: bên GĐ2f da còn tối. Controller trả lời: đó là vấn đề GĐ2g sửa (độ sáng da đo 0,171 so với mức đích 0,28; lớp da nâng +0,71 EV; lớp nền −0,3 EV; `temp` lớp da −10,6), và hỏi bên GĐ2g đã đủ sáng chưa.
- Chủ dự án chốt: "vậy hiện tại đã ổn rồi duyệt bước tiếp theo giúp tôi".
- Quyết định: giữ nguyên giá trị hiện tại của 5 chủ đề, không đổi tham số, `version` giữ 3. Tiêu chí 9 PASS có điều kiện khai báo (xem bảng tiêu chí, dòng 9).

## Việc còn mở sau GĐ2g

> Cập nhật 2026-11-14: mục `x04` (nén vùng sáng mềm) đã **hủy**: controller thử 3 biến thể roll-off trên `x04`, `arw`, `x07`, `x28` và chủ dự án chọn giữ bản hiện tại (không nén); xem `CLAUDE.md`.

- Theo spec mục 8: giao diện cọ và tinh chỉnh biên (FR-019); các thanh còn lại của `layerAdjust`; nén vùng sáng mềm cho `x04`; tham số chuẩn hóa theo chủ đề; sửa tint cho da (`skin_wb: skin_only` chưa sửa tint); phân biệt từng người; đo công bằng theo tông da; nền máy chủ; giao diện; xuất `.cube` và DNG.
- Theo chủ dự án (2026-11-14):
  - (a) hiệu chỉnh lại mức đích sáng da, `background_ev` và `skin_wb` theo nhận xét chi tiết của chủ dự án trên nhiều ảnh hơn (kể cả ảnh không có người);
  - (b) chất lượng mép mặt nạ (guided filter) nếu thấy viền;
  - (c) `x04` (nén vùng sáng mềm ở bước render) vẫn mở từ GĐ2f;
  - (d) Chrome và Edge chạy lại cho shader mới.
- Nếu chủ dự án muốn chỉnh giá trị của chủ đề (`skin_target_luma`, `background_ev`, `skin_ev_range`, `skin_wb`): controller chỉnh `themes/<id>/theme.json` (tăng `version`), chạy lại Task 6 Bước 7 và Task 4 Bước 2 rồi trình lại.
