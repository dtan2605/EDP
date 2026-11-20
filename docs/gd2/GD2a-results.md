# GĐ2a — Kết quả: chuẩn hóa phơi sáng tự động (`edp-analyze`)

Ngày: 2026-11-12. Spec: docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md. Plan GĐ2a: Task 1 và 2 do controller kiểm; Task 3 đo số liệu; Task 4 đổi tham số mặc định và đóng tài liệu (cùng ngày).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB. Rust 1.99.1 `x86_64-pc-windows-gnu`. Các lệnh chạy ngày 2026-11-12 với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`. Cho test workspace: `EDP_RAW_SAMPLES=E:\Project\EDP\spikes\samples`, `EDP_HIGHLIGHT_F32=E:\Project\EDP\target\review\c2\rebuild9.f32`, `EDP_EXPOSURE_F32=E:\Project\EDP\target\review\e1`.

Trạng thái: `NormalizeParams::default()` = (0,18; 4,0; 0,05), đã đổi ở Task 4 theo lựa chọn của chủ dự án ngày 2026-11-12. GĐ2a đã đóng.

## Tiêu chí ra (spec mục 6)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Test workspace (ba biến môi trường) và build wasm32 đạt | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (log `scratchpad\sdd\gd2a\task3-workspace.log`, thoát 0): mọi binary `test result: ok`, không `FAILED`/`panicked`; tổng 181 test (xem mục Kết quả đo). `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`: `Finished`. `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2`: `Finished`. `cargo tree -p edp-wasm --target wasm32-unknown-unknown` có 0 dòng chứa `edp-analyze`. `edp_wasm.wasm` = 1775490 byte. |
| 2 | Test đơn vị mục 3.4 điểm 1 đạt (gồm bất biến nhân `2^k`, lật, xoay) | PASS | `cargo test -p edp-analyze -j 2 -- --test-threads=1 --nocapture`: lib `11 passed; 0 failed`, gồm `scaling_by_a_power_of_two_shifts_the_evs_exactly`, `flips_and_rotation_do_not_change_the_result`, `analysis_is_repeatable`, `highlight_cap_lowers_ev_and_keeps_clipped_fraction_within_the_limit`. |
| 3 | Ba EV của Rust chênh numpy trong giới hạn (0,0125 EV cho trung vị và EV kẹp; 0,025 EV cho trần chống cháy) trên 5 ảnh | PASS | `real_samples`: 1 test đạt, 15 dòng so sánh (bảng dưới). Chênh lớn nhất quan sát được (từ 15 dòng): EV cuối **0,0113** (NEF, `l2_ev2`); trung vị sau luma về 0,18 **0,0069** (CR2); cột trần chống cháy **0,0147** (CR3, `l2_ev2`, 0,6424 so với 0,6571). Tỷ lệ pixel cháy sau chuẩn hóa chênh tối đa **0,0004**. |
| 4 | Script numpy tham chiếu nằm trong `tools/analyze/` và chạy lại được; so bảng spec mục 2 | PASS | `spikes\.venv\Scripts\python.exe -X utf8 tools\analyze\exposure_reference.py target\review\e1` chạy được, ghi `target\review\e1\reference.json`. So với bảng spec mục 2: xem mục "So với bảng spec mục 2" bên dưới. |
| 5 | Bảng số trên 5 ảnh | Ghi nhận | Bảng 15 dòng và thống kê gói ảnh ở mục Kết quả đo. |
| 6 | Chủ dự án duyệt bằng mắt, chọn `max_abs_ev` và `clip_limit` | PASS (có điều kiện khai báo) | Chủ dự án duyệt gói ảnh ngày 2026-11-12 và chọn cột 4 (L 5%, giới hạn ±4 EV): "từ ảnh 1 đến 4 tới cột 4 vẫn ổn, vẫn có sự khác biệt; ảnh 5 thì cột 3 và 4 không thay đổi nhiều". Ở ảnh 5 cả ba cột tự động có cùng EV −0,8202 (chống cháy quyết định, không phải giới hạn EV), nên chọn cột 4 không đổi kết quả ảnh 5. Tham số toàn cục, không đặt riêng từng ảnh. Điều kiện khai báo: biên bản chỉ ghi nhận xét tổng quát theo cột trên 5 ảnh, không chấm chi tiết từng ảnh hay từng mục không-đạt; xem trên gói ảnh của 5 ảnh (5 model, mỗi model một ảnh); **không có ảnh sản phẩm nền trắng** (khai báo điểm 7 vẫn là giới hạn đã biết, chưa thử); giới hạn ±4 EV có thể khuếch đại nhiễu ở ảnh tối ISO cao (chưa đo, vì NEF ở cột 4 chỉ lên +2,17 EV nhờ chống cháy chặn); tham số toàn cục, chưa có ghi đè theo Theme. Hướng dẫn duyệt: `docs/gd2/GD2a-huong-dan-duyet-phoi-sang.md`; gói ảnh `target\review\e1\pack`. |
| 7 | Tài liệu cập nhật (Task 4) | PASS | `NormalizeParams::default()` = (0,18; 4,0; 0,05); test `defaults_are_the_values_chosen_by_the_owner` đạt (`cargo test -p edp-analyze -j 2 -- --test-threads=1`: lib 11 passed, `real_samples` 1 passed, thoát 0; `cargo build -p edp-analyze -j 2` không `warning`). Cập nhật: `docs/specs/color-pipeline.md` mục 7, `docs/specs/recipe-theme.md` mục 5.3, `docs/architecture/architecture.md` (bảng thành phần). Baseline: xem mục "Kiểm baseline" bên dưới. |

Dòng tổng: tiêu chí 1 đến 4 PASS; tiêu chí 5 ghi nhận; tiêu chí 6 PASS có điều kiện khai báo; tiêu chí 7 PASS. GĐ2a đã đóng (chủ dự án chọn tham số 2026-11-12).

## Kết quả đo

### Giải mã 5 tệp `.f32` (Bước 1, `edp-raw-cli decode`, mặc định `Rebuild(7)`)

| Tệp | Giây | Thoát | Kích thước `.f32` (byte) |
|---|---|---|---|
| nef | 7,6 | 0 | 250521600 |
| arw | 11,4 | 0 | 395367168 |
| cr2 | 1,8 | 0 | 253665216 |
| cr3 | 9,3 | 0 | 314202240 |
| r6 | 4,7 | 0 | 242043840 |

Kích thước khớp đúng kỳ vọng ở mọi tệp (cùng 5 tệp `.json` và `reference.json`).

### Tham chiếu numpy (Bước 2, `exposure_reference.py`)

| Ảnh | Trung vị Y | EV→0,18 | Trần L2% | Trần L5% | Cuối l2_ev2 | Cuối l5_ev2 | Cuối l5_ev4 | Trung vị sau l5_ev2 | Cháy sau l5_ev2 |
|---|---|---|---|---|---|---|---|---|---|
| nef | 0.01100 | +4.0329 | +1.5519 | +2.1758 | +1.5519 | +2.0000 | +2.1758 | 0.0440 | 0.0409 |
| arw | 0.03978 | +2.1780 | +0.4212 | +0.9186 | +0.4212 | +0.9186 | +0.9186 | 0.0752 | 0.0500 |
| cr2 | 0.14870 | +0.2756 | +2.0038 | +2.0376 | +0.2756 | +0.2756 | +0.2756 | 0.1800 | 0.0000 |
| cr3 | 0.14097 | +0.3526 | +0.6571 | +0.9596 | +0.3526 | +0.3526 | +0.3526 | 0.1800 | 0.0068 |
| r6 | 0.23067 | -0.3578 | -0.8178 | -0.8178 | -0.8178 | -0.8178 | -0.8178 | 0.1309 | 0.0000 |

Bảng này khớp với số controller đo ghi trong brief ở mọi chữ số đã nêu.

### So sánh Rust với numpy trên 5 ảnh thật (Bước 3, `cargo test -p edp-analyze ... real_samples`)

Mỗi dòng: EV cuối (Rust, numpy); trung vị sau khi đưa về 0,18 (Rust, numpy); trần chống cháy (Rust, numpy); giới hạn; tỷ lệ cháy sau chuẩn hóa (Rust, numpy); trung bình luma; p05; p95; thời gian.

| Ảnh / bộ | EV Rust | EV numpy | Trung vị Rust | Trung vị numpy | Trần Rust | Trần numpy | Giới hạn | Cháy Rust | Cháy numpy | TB | p05 | p95 | Giây |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| nef / l2_ev2 | +1,5406 | +1,5519 | +4,0262 | +4,0329 | +1,5406 | +1,5519 | Highlights | 0,0197 | 0,0200 | 0,0928 | 0,00715 | 0,41193 | 0,13 |
| nef / l5_ev2 | +2,0000 | +2,0000 | +4,0262 | +4,0329 | +2,1671 | +2,1758 | MaxEv | 0,0409 | 0,0409 | 0,1276 | 0,00983 | 0,56641 | 0,13 |
| nef / l5_ev4 | +2,1671 | +2,1758 | +4,0262 | +4,0329 | +2,1671 | +2,1758 | Highlights | 0,0496 | 0,0500 | 0,1433 | 0,01103 | 0,63596 | 0,13 |
| arw / l2_ev2 | +0,4150 | +0,4212 | +2,1773 | +2,1780 | +0,4150 | +0,4212 | Highlights | 0,0197 | 0,0200 | 0,1180 | 0,00932 | 0,58073 | 0,20 |
| arw / l5_ev2 | +0,9125 | +0,9186 | +2,1773 | +2,1780 | +0,9125 | +0,9186 | Highlights | 0,0498 | 0,0500 | 0,1666 | 0,01315 | 0,81985 | 0,21 |
| arw / l5_ev4 | +0,9125 | +0,9186 | +2,1773 | +2,1780 | +0,9125 | +0,9186 | Highlights | 0,0498 | 0,0500 | 0,1666 | 0,01315 | 0,81985 | 0,20 |
| cr2 / l2_ev2 | +0,2687 | +0,2756 | +0,2687 | +0,2756 | +2,0000 | +2,0038 | None | 0,0000 | 0,0000 | 0,1688 | 0,07824 | 0,22941 | 0,13 |
| cr2 / l5_ev2 | +0,2687 | +0,2756 | +0,2687 | +0,2756 | +2,0342 | +2,0376 | None | 0,0000 | 0,0000 | 0,1688 | 0,07824 | 0,22941 | 0,13 |
| cr2 / l5_ev4 | +0,2687 | +0,2756 | +0,2687 | +0,2756 | +2,0342 | +2,0376 | None | 0,0000 | 0,0000 | 0,1688 | 0,07824 | 0,22941 | 0,13 |
| cr3 / l2_ev2 | +0,3462 | +0,3526 | +0,3462 | +0,3526 | +0,6424 | +0,6571 | None | 0,0066 | 0,0068 | 0,2239 | 0,00974 | 0,61821 | 0,16 |
| cr3 / l5_ev2 | +0,3462 | +0,3526 | +0,3462 | +0,3526 | +0,9556 | +0,9596 | None | 0,0066 | 0,0068 | 0,2239 | 0,00974 | 0,61821 | 0,16 |
| cr3 / l5_ev4 | +0,3462 | +0,3526 | +0,3462 | +0,3526 | +0,9556 | +0,9596 | None | 0,0066 | 0,0068 | 0,2239 | 0,00974 | 0,61821 | 0,16 |
| r6 / l2_ev2 | -0,8202 | -0,8178 | -0,3627 | -0,3578 | -0,8202 | -0,8178 | Highlights | 0,0000 | 0,0000 | 0,3556 | 0,00557 | 0,99558 | 0,13 |
| r6 / l5_ev2 | -0,8202 | -0,8178 | -0,3627 | -0,3578 | -0,8202 | -0,8178 | Highlights | 0,0000 | 0,0000 | 0,3556 | 0,00557 | 0,99558 | 0,12 |
| r6 / l5_ev4 | -0,8202 | -0,8178 | -0,3627 | -0,3578 | -0,8202 | -0,8178 | Highlights | 0,0000 | 0,0000 | 0,3556 | 0,00557 | 0,99558 | 0,12 |

Chênh lệch (Rust trừ numpy): EV cuối tối đa 0,0113 (nef `l2_ev2`), tối đa về trung vị 0,0069 (cr2), cột trần chống cháy tối đa 0,0147 (cr3 `l2_ev2`); cả ba trong dung sai. Tỷ lệ cháy sau chuẩn hóa tối đa chênh 0,0004.

Thời gian `analyze` (hai lượt đọc, một luồng, profile test `dev` của `cargo test`): 0,12 đến 0,21 giây mỗi ảnh (21 đến 33 MP). Ghi nhận, không phải chỉ tiêu (DEC-018).

### So với bảng spec mục 2

Bảng spec mục 2 đo ở chế độ `Clip` cho NEF, ARW, CR2, CR3 và `Rebuild(7)` cho R6. Bảng số ở đây đo lại trên `Rebuild(7)` cho cả 5 ảnh, theo đúng yêu cầu của spec mục 2. Đối chiếu ở độ chính xác hiển thị của spec (2 chữ số thập phân, trung vị Y 4 chữ số):

- Trung vị Y, EV trung vị, trần L=2%, trần L=5%, cuối L=2%, cuối L=5%, trung vị sau L=5% khớp ở mọi ô cho cả 5 ảnh (ví dụ NEF +4,03; +1,55; +2,18; +2,00; 0,044; ARW +2,18; +0,42; +0,92; 0,075; CR2 +0,28; +2,00; +2,04; 0,180; CR3 +0,35; +0,66; +0,96; 0,180; R6 −0,36; −0,82; 0,131).
- **Chỗ khác:** cột "Pixel có kênh ≥ 0,999 ở EV 0" (0,20%; 0,13%; 0%; 0,03%; 34,9%) **không** được script numpy tạo ra, nên chưa kiểm chứng lại trong lần chạy này.
- **Chỗ khác:** chế độ giải mã của NEF, ARW, CR2, CR3 đổi từ `Clip` (bảng spec) sang `Rebuild(7)` (bảng này). Ở độ chính xác hiển thị, số không đổi; không ghi nhận chênh lệch nào do chế độ.

### Thống kê gói ảnh (Bước 5, `exposure_pack_stats.py`, không xem ảnh)

Cột: EV 0 là ô 1; "L2%,±2" là ô 2; "L5%,±2" là ô 3; "L5%,±4" là ô 4. "TB" là luma trung bình (thang 0 đến 255); "≥250" và "≤5" là tỷ lệ pixel gần trắng và gần đen.

| Ảnh | Ô | Luma TB | Tỷ lệ ≥250 | Tỷ lệ ≤5 |
|---|---|---|---|---|
| 1_nef | EV 0 | 36,2 | 0,0001 | 0,0017 |
| 1_nef | L2%,±2 | 63,7 | 0,0097 | 0,0000 |
| 1_nef | L5%,±2 | 74,2 | 0,0139 | 0,0000 |
| 1_nef | L5%,±4 | 78,3 | 0,0164 | 0,0000 |
| 2_arw | EV 0 | 67,3 | 0,0000 | 0,0002 |
| 2_arw | L2%,±2 | 77,6 | 0,0043 | 0,0000 |
| 2_arw | L5%,±2 | 90,9 | 0,0281 | 0,0000 |
| 2_arw | L5%,±4 | 90,9 | 0,0281 | 0,0000 |
| 3_cr2 | EV 0 | 102,9 | 0,0000 | 0,0000 |
| 3_cr2 | L2%,±2 | 112,3 | 0,0000 | 0,0000 |
| 3_cr2 | L5%,±2 | 112,3 | 0,0000 | 0,0000 |
| 3_cr2 | L5%,±4 | 112,3 | 0,0000 | 0,0000 |
| 4_cr3 | EV 0 | 102,0 | 0,0000 | 0,0000 |
| 4_cr3 | L2%,±2 | 114,1 | 0,0007 | 0,0000 |
| 4_cr3 | L5%,±2 | 114,1 | 0,0007 | 0,0000 |
| 4_cr3 | L5%,±4 | 114,1 | 0,0007 | 0,0000 |
| 5_r6 | EV 0 | 155,6 | 0,3542 | 0,0000 |
| 5_r6 | L2%,±2 | 131,8 | 0,1220 | 0,0000 |
| 5_r6 | L5%,±2 | 131,8 | 0,1220 | 0,0000 |
| 5_r6 | L5%,±4 | 131,8 | 0,1220 | 0,0000 |

Kiểm hợp lý: luma trung bình cột 2 đến 4 lớn hơn cột 1 ở NEF, ARW, CR2, CR3; nhỏ hơn ở R6. Đạt. Kích thước ảnh: 1_nef 3230×544 (ô 800×532); 2_arw 3154×1183; 3_cr2 2846×481; 4_cr3 2814×1056; 5_r6 3170×536.

Ghi chú: R6 có 35,4% pixel gần trắng ở EV 0 (≥250) theo thống kê này; con số ở bảng numpy "pixel cháy" (`max(R,G,B) × 2^EV > 1,0`) là 0% sau chuẩn hóa. Hai định nghĩa khác nhau, xem khai báo điểm 9.

### Số test (Bước 6, `cargo test --workspace`)

| Binary | Số test | Kết quả |
|---|---|---|
| edp_analyze (lib) | 11 | ok |
| edp_analyze real_samples | 1 | ok |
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
| doc-tests (không có test) | 0 | ok |

Tổng 181 test đạt, 0 hỏng (169 của GĐ1c2 cộng 11 của `edp-analyze` lib và 1 của `real_samples`).

### Kích thước wasm (Bước 6)

`edp_wasm.wasm` (release, wasm32): **1775490 byte**, bằng số đo ở GĐ1c2 (không đổi, vì `edp-analyze` không nằm trong đồ thị wasm: `cargo tree` 0 dòng).

## Kiểm baseline (Task 4 Bước 7)

Lệnh: `py -3 -c "import hashlib,glob;..."` (băm SHA-256 12 ký tự các tệp `docs/brd`, `docs/srs`, `docs/diagrams`). Kết quả: `brd.md` = `brd-v0.10.md` (7cc3bcc02058); `srs.md` = `srs-v0.10.md` (69e320ade56f); `diagrams.md` = `diagrams-v0.10.md` (9520d8b41284). Baseline không đổi; bản v0.9 không sửa.

## Khai báo giới hạn và điểm lệch

Chép nguyên bảng từ plan GĐ2a (mục "Khai báo giới hạn và điểm lệch").

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Chỉ phần phơi sáng và chống cháy sáng; cân bằng trắng tự động, vùng khuôn mặt, các số liệu còn lại của `recipe-theme.md` 5.3 (`clipped_shadows`, `mean_hue_warmth`, `mean_saturation`, `skin_fraction`, `dominant_hue`), quy tắc Theme và sinh Recipe để sau | spec mục 4 | FR-010 chưa hoàn tất; không sửa BRD, SRS, Diagrams |
| 2 | `NormalizeParams::default()` ban đầu = (0,18; 2,0; 0,05) là **Đề xuất**; chủ dự án chốt (2026-11-12) `max_abs_ev` = 4,0 và `clip_limit` = 0,05 bằng mắt ở gói ảnh; mặc định đã đổi ở Task 4 | spec mục 3.3 | `clip_limit` 0,05 là đề xuất của spec, được chủ dự án giữ |
| 3 | Histogram thô (64 ô mỗi lũy thừa 2): sai số trung vị, p05, p95 tối đa 0,0112 EV; `ev_highlight_cap` thấp hơn giá trị chính xác một phía tối đa 0,0224 EV; so với numpy dung sai 0,0125 và 0,025 EV | spec mục 3.2 điểm 2 | chuẩn hóa mịn hơn 0,03 EV không cần thiết cho mục đích này |
| 4 | Luma là **tuyến tính** Rec.2020 (Y = 0,2627 R + 0,6780 G + 0,0593 B); các ngưỡng trong `docs/specs/themes.md` (ví dụ `mean_luma > 0,55`) đọc như giá trị mã hóa và chưa được chỉnh | spec mục 5 điểm 3 | phải chỉnh lại khi áp Theme (giai đoạn sau) |
| 5 | Số liệu Theme tính trên ảnh **sau** chuẩn hóa là cách hiểu của spec | `recipe-theme.md` 5.2 không nói rõ | ghi ở `recipe-theme.md` 5.3 (Task 4) |
| 6 | `mean_luma` là tổng f64 theo thứ tự quét nên khi lật hay xoay ảnh chỉ bằng nhau đến 1e-12 tương đối (các trường khác bằng từng bit) | số học f64 | chỉ ở test bất biến |
| 7 | Chỉ 5 ảnh, 5 model; **chưa có ảnh sản phẩm nền trắng**: trung vị của cả ảnh sẽ rất cao nên EV kẹp ở −`max_abs_ev` và nền trắng bị kéo xám; chống cháy không cứu được (chỉ hạ EV) | spec mục 5 điểm 1 | chủ dự án thêm mẫu hoặc ghi nhận giới hạn (tiêu chí 6) |
| 8 | Chỉ kiểm **build** wasm32, chưa chạy `analyze` trên wasm32 để so số với native; `clipped_highlights` dùng `exp2` f64 có thể lệch 1 ulp giữa nền tảng | spec mục 5 điểm 7 | pixel ngay ở ngưỡng có thể đếm khác một hai điểm |
| 9 | "Pixel cháy" của số liệu là `max(R,G,B) × 2^EV > 1,0`; pixel đúng bằng 1,0 (trắng hoàn toàn) không tính. Ví dụ R6: sau chuẩn hóa 0% "cháy" nhưng trong gói ảnh có khoảng 12% pixel gần trắng (luma mã hóa ≥ 250; controller đo) | định nghĩa của spec | khi duyệt, đừng đọc "0% cháy" là "không có vùng trắng" |
| 10 | Test ảnh thật `real_samples` cần biến `EDP_EXPOSURE_F32` (thư mục có `nef/arw/cr2/cr3/r6 .f32`, `.json` và `reference.json`); thiếu thì **hỏng**. Từ nay `cargo test --workspace` cần **ba** biến: `EDP_RAW_SAMPLES`, `EDP_HIGHLIGHT_F32`, `EDP_EXPOSURE_F32` | quy ước dự án | ghi ở `CLAUDE.md` (controller) |
| 11 | Thời gian `analyze` (hai lượt đọc, một luồng) chỉ ghi nhận (DEC-018): controller đo 0,12 đến 0,24 giây mỗi ảnh (21 đến 33 MP) ở profile dev | spec mục 5 điểm 8 | không có chỉ tiêu |
| 12 | Gói ảnh duyệt từ ảnh thật có thể chứa người | mẫu do chủ dự án cung cấp | chỉ chủ dự án xem; subagent không mở |

Ghi chú cho điểm 11: lần chạy của subagent đo 0,12 đến 0,21 giây mỗi ảnh (bảng trên), nằm trong khoảng controller đã đo.

## Phát hiện

1. **Chống cháy sáng là ràng buộc chính ở NEF và ARW.** NEF: trung vị đưa về 0,18 cần +4,03 EV; với L = 2% chỉ được +1,54 EV (`limited_by` = Highlights); với L = 5% và kẹp ±4 được +2,17 EV (Highlights). ARW: trung vị cần +2,18 EV; L = 2% chỉ được +0,42 EV, L = 5% được +0,91 EV (Highlights).
2. **R6 bị hạ về −0,82 EV**, đúng `−log2(1,763)` (numpy −0,8178; Rust −0,8202, chênh 0,0024 do histogram). Đây là trần dữ liệu của (c2): pixel cháy hẳn chỉ lên tới 1,763 lần.
3. **CR2 và CR3 không bị ràng buộc chống cháy**: `limited_by` = None; EV bằng đúng EV trung vị (CR2 +0,27; CR3 +0,35).
4. **NEF ±4 EV chỉ thêm khoảng 0,17 EV so với ±2 EV**: EV ±2 là 2,0000 (giới hạn MaxEv), ±4 là 2,1671 (giới hạn Highlights); chống cháy chặn phần còn lại.

## Sửa đổi r1 (trung vị chỉ được tăng sáng)

Bối cảnh: chủ dự án có ảnh JPG sản phẩm nền trắng (`spikes/samples/pexels-felipepelaquim-10234879.jpg`, 3024×4032) nhưng không có RAW nền trắng. Qua cầu nối `tools/analyze/jpg_to_f32.py` (Bước 1), trung vị luma tuyến tính là 0,9143 (trung bình 0,9092). Trước sửa, trung vị đòi EV −2,34 (numpy), nên nền bị kéo xám; spec mục 8 (sửa đổi r1, chủ dự án chọn hướng này 2026-11-12) đổi thành: trung vị chỉ được tăng sáng, chỉ chống cháy mới được hạ. Tham chiếu numpy chạy lại cho 6 ảnh (Bước 2): 5 ảnh RAW giống hệt bảng "Tham chiếu numpy" cũ; dòng `white`: trung vị Y 0,91433, EV→0,18 −2,3447, trần L2% +0,0156, trần L5% +0,0388, EV cuối +0,0000 ở cả ba bộ, trung vị sau 0,9143, cháy sau 0,0000.

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| r1.1 | 12 test đơn vị `edp-analyze` (lib) đạt, gồm `bright_image_without_clipping_is_not_darkened_by_the_median` | PASS | `cargo test -p edp-analyze -j 2 -- --test-threads=1 --nocapture` (Bước 3): lib `12 passed; 0 failed`; `defaults_are_the_values_chosen_by_the_owner` đạt. |
| r1.2 | `real_samples` đạt; 18 dòng so numpy; chênh lớn nhất của EV cuối là 0,0113 (dung sai 0,025) | PASS | Bước 3: `real_samples` `1 passed`, 18 dòng in ra (bảng dưới). Chênh EV cuối tối đa: nef / l2_ev2, +1,5406 so +1,5519 = 0,0113. |
| r1.3 | EV của 15 dòng RAW giữ nguyên so với bảng "So sánh Rust với numpy" cũ | PASS | nef 1,5406 / 2,0000 / 2,1671; arw 0,4150 / 0,9125 / 0,9125; cr2 0,2687 ×3; cr3 0,3462 ×3; r6 −0,8202 ×3. Trùng từng chữ số với bảng cũ. |
| r1.4 | `white`: EV 0,0000 và giới hạn `NoDarken` ở cả ba bộ | PASS | Bước 3: 3 dòng `white` đều `ev +0.0000 (numpy +0.0000)`, `giới hạn NoDarken`, cháy sau 0,0000. |
| r1.5 | Workspace 182 test đạt (0 hỏng); wasm32 build đạt; `edp-analyze` không vào đồ thị wasm | PASS | Bước 5 (xem mục Kết quả r1). |
| r1.6 | Chủ dự án xem `6_white.png`: nền trắng giữ trắng, năm ảnh còn lại không đổi | PASS (có điều kiện khai báo) | Chủ dự án xem gói ảnh mới ngày 2026-11-12 và báo "đạt". Điều kiện khai báo: biên bản chỉ ghi "đạt", không chấm chi tiết từng ảnh; ảnh nền trắng là JPG (phép thử gần đúng), chưa có RAW nền trắng thật. Số thống kê ở Bước 4 bên dưới. |
| r1.7 | Tài liệu cập nhật (GD2a-results.md, GD2a.json, color-pipeline.md mục 7) | PASS | Bước 6, 7, 8 của plan (r1). |

### Kết quả r1: `white` và gói ảnh

Bước 3, ba dòng `white` (Rust; numpy trong ngoặc):

| Bộ | EV Rust | EV numpy | Trung vị → 0,18 | Trần chống cháy | Giới hạn | Cháy sau |
|---|---|---|---|---|---|---|
| l2_ev2 | +0,0000 | +0,0000 | −2,3504 (−2,3447) | +0,0113 (+0,0156) | NoDarken | 0,0000 |
| l5_ev2 | +0,0000 | +0,0000 | −2,3504 (−2,3447) | +0,0342 (+0,0388) | NoDarken | 0,0000 |
| l5_ev4 | +0,0000 | +0,0000 | −2,3504 (−2,3447) | +0,0342 (+0,0388) | NoDarken | 0,0000 |

Trung bình luma của `white` là 0,9092; p05 0,83203; p95 0,96484 (Rust).

Bước 4, `exposure_pack_stats.py` trên `target\review\e1\pack` (không mở PNG). Cột 1 là EV 0; các cột 2 đến 4 là `L2%,±2`, `L5%,±2`, `L5%,±4`. Số lấy từ đầu ra lệnh:

| Ảnh | Ô | Luma TB | Tỷ lệ ≥250 | Tỷ lệ ≤5 |
|---|---|---|---|---|
| 6_white | EV 0 | 244,4 | 0,0965 | 0,0000 |
| 6_white | L2%,±2 | 244,4 | 0,0965 | 0,0000 |
| 6_white | L5%,±2 | 244,4 | 0,0965 | 0,0000 |
| 6_white | L5%,±4 | 244,4 | 0,0965 | 0,0000 |

Bốn cột của `6_white.png` bằng nhau (EV bằng 0 nên không đổi). Năm ảnh còn lại (1 đến 5) có cùng số như mục "Thống kê gói ảnh" cũ (đã kiểm từng dòng). Gói ảnh: `target\review\e1\pack` gồm `1_nef.png` đến `6_white.png` và `README.md`.

Bước 5, lệnh và kết quả: `cargo test --workspace -j 2 -- --test-threads=1` (ba biến môi trường đặt; log `scratchpad\sdd\gd2a_r1\task2-ws.log`, thoát 0): tổng 182 test (181 của GĐ2a cộng 1 test lib mới của `edp-analyze`), mọi binary `test result: ok`, không `FAILED`/`panicked`. `edp-analyze` lib 12 (trước 11), `real_samples` 1, các binary còn lại không đổi. `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`: `Finished`. `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2`: `Finished`. `cargo tree -p edp-wasm --target wasm32-unknown-unknown` có 0 dòng chứa `edp-analyze`. `edp_wasm.wasm` = 1775490 byte (không đổi so với GĐ2a).

### Khai báo giới hạn và điểm lệch (r1)

Chép nguyên từ plan r1.

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| r1.1 | Mẫu `white` là **JPG** (giả định sRGB, không ICC), đổi sang tuyến tính Rec.2020 bằng ma trận tính từ các màu cơ bản chuẩn; JPG đã qua tone màu của máy hoặc phần mềm | chủ dự án không có RAW nền trắng | phép thử gần đúng, không thay RAW thật |
| r1.2 | Ảnh sáng nhưng chưa cháy (trung vị cao) không còn bị hạ về xám trung bình; muốn hạ phải dùng thanh kéo hoặc `exposure_offset` của Theme | hướng "trung vị chỉ được tăng sáng" do chủ dự án chọn | rủi ro spec mục 5 điểm 2 giảm; điểm 1 giảm cho nền trắng |
| r1.3 | Không có tham số mới: sàn 0 EV của phần trung vị là hằng số trong mã | YAGNI | đổi sàn (ví dụ −0,5 EV) cần sửa mã và gói ảnh mới |
| r1.4 | `cargo test --workspace` giờ cần `white.f32`, `white.json` và `reference.json` (6 ảnh) trong thư mục `EDP_EXPOSURE_F32` (`target/review/e1`); thiếu thì **hỏng** | quy ước dự án | Task 2 Bước 1 và 2 sinh |
| r1.5 | Các điểm 1 đến 12 của `GD2a-results.md` giữ nguyên, trừ điểm 7 (ảnh nền trắng) nay có phép thử gần đúng bằng JPG | spec mục 8 | ghi ở kết quả |

Ghi chú: điểm 7 của bảng "Khai báo giới hạn và điểm lệch" vẫn đúng với GĐ2a gốc; sửa đổi r1 đã có phép thử gần đúng bằng JPG (r1.1).

### Dòng tổng r1

Tiêu chí r1.1 đến r1.7: PASS (r1.6 có điều kiện khai báo). Sửa đổi r1 đã đóng ngày 2026-11-12.

## Việc còn mở

- Cân bằng trắng tự động (chưa cài trong GĐ2a).
- Vùng khuôn mặt hoặc mask (chưa có mask trong Rust).
- Các số liệu Theme còn lại trong `recipe-theme.md` 5.3 (`clipped_shadows`, `mean_hue_warmth`, `mean_saturation`, `skin_fraction`, `dominant_hue`).
- Quy tắc Theme và sinh Recipe.
- Chỉnh lại ngưỡng `docs/specs/themes.md` theo luma tuyến tính (khai báo điểm 4).
- Ảnh sản phẩm nền trắng: đã có phép thử gần đúng bằng JPG (sửa đổi r1, mục "Sửa đổi r1"); chưa có RAW nền trắng thật.
- Chạy `analyze` trên wasm32 để so số với native (khai báo điểm 8).

GĐ2a đã đóng; sửa đổi r1 đã đóng ngày 2026-11-12 (chủ dự án xem 6_white.png và báo "đạt").
