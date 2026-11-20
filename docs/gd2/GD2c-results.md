# GĐ2c — Kết quả: cân bằng trắng tự động (`edp-analyze`, `edp-theme`, `edp-engine`)

Ngày thực thi: 2026-11-13. Spec: docs/superpowers/specs/2026-11-13-edp-gd2c-auto-wb-design.md (đã duyệt 2026-11-13, kèm "Điều chỉnh 2026-11-13" ở mục 3.1, 3.2, 3.6, 6). Plan: docs/superpowers/plans/2026-11-13-edp-gd2c-auto-wb.md (Task 1 đến 7 thực thi).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB. Rust 1.99.1 `x86_64-pc-windows-gnu`, target `wasm32-unknown-unknown`. Python venv `spikes\.venv`: numpy, `jsonschema` 4.26.0. Các lệnh chạy với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`.

Biến môi trường cho `cargo test --workspace`: `EDP_RAW_SAMPLES=E:\Project\EDP\spikes\samples`, `EDP_HIGHLIGHT_F32=E:\Project\EDP\target\review\c2\rebuild9.f32`, `EDP_EXPOSURE_F32=E:\Project\EDP\target\review\e1`.

Trạng thái: GĐ2c **đã đóng ngày 2026-11-13**: tiêu chí 1 đến 5 `PASS`; tiêu chí 6 `PASS` có điều kiện khai báo (chủ dự án chốt).

## Tiêu chí ra (spec mục 7)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Test (mục 3.8 điểm 1, 3, 4), `cargo test --workspace` (ba biến môi trường), `edp-analyze` và `edp-theme` build wasm32, kích thước wasm | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (log `scratchpad\sdd\gd2c\task-6-test_workspace.log`, thoát 0): mọi binary `test result: ok`, 0 `FAILED`, 0 `panicked`, 0 dòng `warning`; tổng **278** test (xem mục Kết quả đo). `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`: `Finished`. `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2`: `Finished`. `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2`: `Finished`. `edp_wasm.wasm` = **1788272** byte. Cộng thêm: Task 1 Bước 4 (`edp-analyze` lib 21 đạt gồm 3 test `wb::tests`; `wb_estimate` 11 đạt), Task 3 Bước 3 (engine `auto` lib 1 đạt; `b1_parity` 5 đạt), Task 4 Bước 3 (`edp-theme` 15 đạt; build wasm32 của `edp-analyze` và `edp-theme` `Finished`). |
| 2 | Rust khớp numpy độc lập trên 6 ảnh | PASS | Task 2 Bước 3 và 4: `tools\analyze\wb_reference.py` (numpy) ghi `target\review\e1\wb_reference.json`; `cargo test --release -p edp-analyze --test wb_reference` đạt (`1 passed`) trên **18** trường hợp (6 ảnh × 3 mức EV: −1, 0, +1,5). Chênh tối đa thật: tỷ lệ điểm trung tính 1,110e-16; mired 2,728e-12; tint 1,342e-12; cast_mired 2,728e-12 (đều dưới 1e-6). Hồi quy Task 2 Bước 5: `real_samples` và `metrics_reference` đạt. |
| 3 | Ảnh tổng hợp: tìm lại lệch đã biết, ca không đủ điểm và vùng chết giữ `as_shot` | PASS | Task 1 Bước 4: `cargo test -p edp-analyze --release --test wb_estimate` đạt 11/11, gồm `an_uncast_image_is_inside_the_dead_zone`, `a_known_cast_within_the_cap_is_recovered`, `warm_and_cool_casts_have_opposite_signs`, `a_cast_beyond_the_cap_is_clamped`, `a_strong_cast_makes_the_grays_too_colorful_to_be_neutral_points`, `a_small_cast_stays_as_shot`, `an_image_of_saturated_colors_has_too_few_neutrals`, `clipped_and_dark_pixels_are_not_neutral_points`, `too_few_samples_is_not_enough_even_if_all_are_neutral`, `analyze_carries_the_estimate_at_its_own_exposure`, `bad_input_is_reported`. Lib 21 đạt gồm 3 test `wb::tests`. |
| 4 | 30 Recipe hợp lệ theo schema, `base.wb` khớp `analysis.wb`, engine coi `auto` giống `manual` (CPU và GPU 3 backend) | PASS | Task 5 Bước 7: `check_recipes.py` (`spikes\.venv\Scripts\python.exe -X utf8 tools\themes\check_recipes.py target\review\g2c\themes docs\specs\recipe.schema.json themes`): `PASS 30 Recipe được kiểm (5 chủ đề × 6 ảnh)`, `kết quả: 0 kiểm tra hỏng`; `base.wb` là `auto` khớp `analysis.wb` ở 15 Recipe (nef, arw, cr2 × 5 chủ đề), `as_shot` ở 15 Recipe (cr3, r6, white × 5 chủ đề). Task 3 Bước 3: `b1_auto_white_balance_is_bit_identical_to_manual_and_matches_the_cpu_reference` đạt trên `nvidia_vulkan`, `nvidia_dx12`, `warp` (`auto` giống `manual` từng bit; khớp tham chiếu CPU). Task 5 Bước 6: `theme_review` 6 ảnh × 5 chủ đề, 0 trường bị kẹp. |
| 5 | Tài liệu cập nhật (Task 7) | PASS | Ba tệp tài liệu đã cập nhật (`docs/specs/color-pipeline.md` mục 7, `docs/specs/recipe-theme.md` mục 3 và 5.3, `docs/architecture/architecture.md`) sau Bước 2 đến 4 của Task 7. |
| 6 | Chủ dự án duyệt bằng mắt bảng ghép `as_shot` và tự động | PASS có điều kiện khai báo | Chủ dự án xem bảng ghép `target\review\g2c\wb\contact_<tên>.png` (6 tệp: nef, arw, cr2, cr3, r6, white) theo `docs/gd2/GD2c-huong-dan-duyet-can-bang-trang.md` và chốt ngày 2026-11-13, nguyên văn "hiện tại các ảnh đều ổn bất ngờ nên chốt". Không chỉnh ngưỡng nào. Điều kiện khai báo: biên bản chỉ ghi nhận xét chung "các ảnh đều ổn", không chấm từng ảnh, không nêu nhận xét riêng về màu da hay tông ấm chủ ý; chỉ 6 ảnh (5 RAW, 1 JPG nền trắng đã tone); không có đáp án đúng (ASM-010). |

Dòng tổng: tiêu chí 1 đến 5 PASS; tiêu chí 6 PASS có điều kiện khai báo. GĐ2c đã đóng.

## Kết quả đo

### Số test theo binary (`cargo test --workspace`, log `scratchpad\sdd\gd2c\task-6-test_workspace.log`)

| Binary | Số test | Kết quả |
|---|---|---|
| edp_analyze (lib) | 21 | ok (gồm 3 `wb::tests`) |
| metrics_reference | 1 | ok |
| real_samples | 1 | ok |
| wb_estimate | 11 | ok |
| wb_reference | 1 | ok |
| edp_core (lib) | 23 | ok |
| edp_engine (lib) | 119 | ok (gồm 1 test `auto`) |
| b1_parity | 5 | ok (gồm 1 test `b1_auto`) |
| b2_parity | 5 | ok |
| b3_parity | 4 | ok |
| b3b_parity | 4 | ok |
| dest_parity | 3 | ok |
| gamut_parity | 1 | ok |
| golden | 3 | ok |
| gpu_parity | 3 | ok |
| highlight_parity | 1 | ok |
| edp_export (lib) | 38 | ok |
| edp_raw (lib) | 4 | ok |
| edp_raw (edp-raw-cli) | 0 | ok |
| edp_raw decode | 3 | ok |
| edp_raw errors | 3 | ok |
| edp_raw highlight | 3 | ok |
| edp_raw isolated | 6 | ok |
| edp_theme (lib) | 15 | ok (gồm 2 test mới) |
| edp_wasm | 0 | ok |
| doc-tests (mỗi crate) | 0 | ok |

Tổng **278** test đạt, 0 hỏng. Khớp kỳ vọng: 259 của GĐ2b, cộng 3 `wb::tests`, 11 `wb_estimate`, 1 `wb_reference`, 1 test engine lib, 1 test `b1_parity`, 2 test `edp-theme` = 278. Thời gian: `highlight` (edp_raw) 223,8 giây, `isolated` 65,4 giây, không phải chỉ tiêu.

### Kích thước wasm (Bước 2)

`edp_wasm.wasm` (release, wasm32): **1788272 byte** (đo ngày 2026-11-13, khớp số của controller ở thư mục thử). GĐ2b là 1788274; chênh −2 byte, do engine và `edp-analyze` đổi mã.

### Chênh so với numpy (Task 2 Bước 4)

| Số liệu | Chênh tối đa |
|---|---|
| tỷ lệ điểm trung tính | 1,110e-16 |
| mired | 2,728e-12 |
| tint | 1,342e-12 |
| cast_mired | 2,728e-12 |

### Ước lượng cân bằng trắng của 6 ảnh

Nguồn: `target\review\g2c\wb\report.json` (đọc bằng Python, không mở ảnh). Ghi vào Recipe ở chủ đề `neutral-muse` (chủ đề giữ nguyên ở mọi ảnh trong báo cáo này; giá trị ghi không đổi theo chủ đề). "Ghi vào Recipe" là `base.wb` nếu áp dụng, ngược lại `as_shot` 6500 K, tint 0. `clamped` là `false` ở mọi ảnh.

| Ảnh | EV chuẩn hóa | Điểm trung tính (tỷ lệ) | Lý do | Nghiệm kelvin / tint | cast_mired | Ghi vào Recipe | clamped |
|---|---|---|---|---|---|---|---|
| nef | +2,1671 | 77994 (5,98%) | Applied | 6247,91 / −34,016 | +6,207 | auto: 6248 / −34,0 | false |
| arw | +0,9125 | 392521 (19,06%) | Applied | 6371,73 / +11,492 | +3,097 | auto: 6372 / +11,5 | false |
| cr2 | +0,2687 | 860728 (65,13%) | Applied | 7111,90 / +4,316 | −13,237 | auto: 7112 / +4,3 | false |
| cr3 | +0,3462 | 995835 (60,85%) | WithinDeadZone | 6762,24 / +4,100 | −5,966 | as_shot: 6500 / 0 | false |
| r6 | −0,8202 | 505984 (40,12%) | WithinDeadZone | 6642,31 / −3,611 | −3,296 | as_shot: 6500 / 0 | false |
| white | 0,0000 | 161018 (21,13%) | WithinDeadZone | 6592,34 / −3,791 | −2,155 | as_shot: 6500 / 0 | false |

Ghi chú theo lý do `theme_notes` trong `report.json`: nef "lệch ước lượng +6,2 mired"; arw "+3,1 mired"; cr2 "−13,2 mired"; cr3 "trong vùng chết: −6,0 mired, tint +4,1"; r6 "trong vùng chết: −3,3 mired, tint −3,6"; white "trong vùng chết: −2,2 mired, tint −3,8".

## Khai báo giới hạn và điểm lệch

Chép từ plan GĐ2c (bảng 8 điểm, đã biết trước khi thực thi):

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | **Không có đáp án đúng** (không bảng xám, ASM-010): "đúng" chỉ là Rust khớp numpy, tìm lại lệch đã biết trên ảnh tổng hợp và chủ dự án thấy ổn | spec mục 1, 6 điểm 1 | không tuyên bố độ chính xác tuyệt đối |
| 2 | Thuật toán (hướng A) và mọi ngưỡng là **đề xuất của trợ lý**; ngưỡng chroma của điểm gần trung tính đổi từ 0,05 xuống **0,02** theo số đo: với 0,05 ước lượng của `nef` đổi tint −34 đến −127 theo ngưỡng (không ổn định) | spec mục 3.6 | có thể chỉnh sau lần xem đầu |
| 3 | **Ám nặng không sửa được**: lệch từ khoảng 35 mired trở lên làm chroma của xám vượt 0,02 nên không đủ điểm, giữ `as_shot`; mức trần 60 mired gần như không chạm tới (trần tint 40 chạm được) | spec mục 3.6, 6 điểm 3 | đúng tinh thần thận trọng, nhưng nằm ngoài khả năng sửa |
| 4 | Ước lượng **phụ thuộc EV chuẩn hóa** (EV đổi tập pixel không cháy và không quá tối được chọn): đo tại EV chuẩn hóa thật của ảnh, chưa cộng `exposure_offset` | spec mục 3.6, 6 | ước lượng đã ghi không đổi khi chủ đề đổi offset |
| 5 | Engine coi `auto` như `manual` theo giá trị đã lưu (đổi một điều kiện ở `reference/mod.rs`; không đổi shader) | spec mục 3.4 | Recipe cũ không đổi kết quả |
| 6 | Duyệt trên 6 ảnh (5 RAW và 1 JPG nền trắng đã tone, của chủ dự án), chưa đạt cỡ khoảng 20 ảnh | spec mục 6 | chạy lại công cụ khi có thêm ảnh |
| 7 | wasm đổi kích thước (engine và `edp-analyze` đổi mã); Chrome và Edge không chạy lại (shader, golden không đổi) | — | ghi số wasm mới (1788272) |
| 8 | FR-010 phần cân bằng trắng đạt ở chế độ thận trọng; **phần mask da** (luật `protect-skin`) vẫn mở (GĐ2d) | spec mục 1 | SRS vẫn đúng, không cần CR |

## Phát hiện

1. Với ngưỡng chroma 0,05, ước lượng không ổn định theo ngưỡng (`nef`: tint −34, −66, −127 ở 0,02, 0,03, 0,05; số của controller theo plan, không chạy lại trong Task 6), nên đổi xuống 0,02 (điểm 2).
2. Ước lượng phụ thuộc EV. Số liệu `wb_reference` (Task 2 Bước 3, chạy trong lần này) cho `nef` ở EV −1, 0, +1,5: "TooFewNeutrals", "TooFewNeutrals", "Applied" với tint 0,000, 0,000, −42,691. Ảnh `cr3` đổi từ vùng chết ở EV −1, 0, +1,5 (cast −5,760, −6,267, −2,263). Ảnh `arw` vẫn "Applied" ở cả ba EV (cast −9,846, −0,427, +4,591).
3. Ám nặng không đủ điểm trung tính: lệch từ khoảng 35 mired trở lên đẩy chroma của xám vượt 0,02, nên không đủ điểm và giữ `as_shot` (điểm 3). Mức trần 60 mired gần như không chạm tới trong các ảnh đã đo.
4. Mọi Recipe hợp lệ theo schema và không trường nào bị kẹp (30/30).
5. Rust khớp numpy trong dung sai ở mọi số liệu (mục Chênh so với numpy).

## Việc còn mở sau GĐ2c

- Mask da (GĐ2d): `skin_fraction`, `dominant_hue`, luật `protect-skin`, cân bằng trắng theo da.
- Thêm ảnh mẫu để duyệt lại ngưỡng cân bằng trắng (cỡ chuẩn khoảng 20 ảnh, nên có ảnh ám màu nặng và ảnh nền trắng RAW).
- Đáp án đúng cho cân bằng trắng nếu có bảng xám (ASM-010).
- Chạy lại `wb_review` khi có ảnh mới.
