# GĐ2d — Kết quả: tỷ lệ da `skin_fraction` bằng model (`edp-mask`, `edp-analyze`, `edp-theme`)

Ngày thực thi: 2026-11-14. Spec: docs/superpowers/specs/2026-11-14-edp-gd2d-skin-fraction-design.md (đã duyệt 2026-11-14). Plan: docs/superpowers/plans/2026-11-14-edp-gd2d-skin-fraction.md (Task 1 đến 7 thực thi; GĐ2d đóng ngày 2026-11-14).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB. Rust 1.99.1 `x86_64-pc-windows-gnu`, target `wasm32-unknown-unknown`. Python venv `spikes\.venv`: numpy, Pillow, `onnxruntime` (CPUExecutionProvider). Các lệnh chạy với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`. Mô hình: `models/selfie_multiclass_256x256.onnx` (SHA-256 `794ff87f…aed0470`, khớp), chạy bằng `tract-onnx` 0,23,10 (CPU, native).

Biến môi trường cho `cargo test --workspace`: `EDP_RAW_SAMPLES=E:\Project\EDP\spikes\samples`, `EDP_HIGHLIGHT_F32=E:\Project\EDP\target\review\c2\rebuild9.f32`, `EDP_EXPOSURE_F32=E:\Project\EDP\target\review\e1`, `EDP_SKIN_REF=E:\Project\EDP\target\review\e2\skin`.

Trạng thái: GĐ2d **đóng ngày 2026-11-14**. Tiêu chí 1 đến 6 **PASS**; tiêu chí 7 **PASS có điều kiện khai báo** (chủ dự án duyệt bằng mắt, xem mục "Duyệt bằng mắt").

Ghi chú thực thi: lần chạy đầu của `cargo test --workspace` thoát 101 ở `edp-raw` (binary `decode`): test đòi đúng một tệp `.arw` ở gốc `spikes\samples` nhưng thấy 11, do ảnh bổ sung ngày 2026-11-14 (xem điểm lệch 11). Controller sửa tối thiểu `crates/edp-raw/tests/common/mod.rs`; lần chạy lại toàn bộ (không `--no-fail-fast`) đạt hết. Số dưới đây là của lần chạy lại.

## Tiêu chí ra (spec mục 7)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Test đạt, wasm không đổi | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (log `scratchpad\sdd\gd2d\task-6-test2.log`, thoát 0): mọi binary `test result: ok`, 0 `failed`, tổng **288** test (xem mục Kết quả đo). Gồm: Task 1 Bước 6 (`edp-analyze` lib 21; `edp-theme` 18, kể tên 3 test mới: `skin_fraction_present_drives_the_rule_and_absent_skips_it`, `auto_edit_with_skin_passes_the_normalized_ev_and_records_errors`, `builtin_themes_apply_protect_skin_when_skin_fraction_is_high`); Task 2 Bước 8 (`edp-mask` `mask` 6 test: `estimate_is_deterministic_and_in_range`, `invalid_input_is_rejected`, `matrix_matches_engine`, `prepare_input_averages_by_area`, `prepare_input_gray_is_exact_and_normalizes_any_size`, `wrong_hash_missing_file_are_rejected`). Wasm: `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`, `edp-analyze` và `edp-theme` cùng target: đều `Finished`. `edp_wasm.wasm` = **1788272** byte, không đổi so với GĐ2c. |
| 2 | Rust khớp numpy độc lập trên 100 ảnh (chênh ≤ 1e-3) | PASS | Task 3 Bước 3 và 4: `tools\mask\skin_reference.py` (numpy, ghi `target\review\e2\skin\reference.json`), `cargo test -p edp-mask --test skin_reference` đạt. **Chênh tối đa 0,000e0** (trên 100 ảnh). |
| 3 | Tương quan `skin_fraction` với nhãn ≥ 0,65 | PASS | Cùng lệnh Task 3 Bước 4 (số đo tại chỗ): **tương quan 0,7085**; **MAE 0,0186**; **bias +0,0176**; **trùng quyết định ngưỡng 0,05: 100/100**. Dữ liệu là ảnh tổng hợp FaceSynthetics (khai báo điểm 1). |
| 4 | Luật `protect-skin` chạy đúng và `auto_edit` không đổi | PASS | Task 1 Bước 6: 3 test mới đạt (tên ở tiêu chí 1), cộng test cũ của `edp-theme` đạt. Task 4 Bước 7: `protect-skin` được áp ở `nef`, `arw`, `cr3` cho bốn chủ đề có luật (`dreamy-muse`, `neutral-muse`, `elegant`, `warm-film`); `studio-pro` không có luật; không áp ở `cr2`, `r6`, `white`. Khớp kỳ vọng. |
| 5 | 30 Recipe hợp lệ, `white` gần 0, 6 ảnh có số, bộ mở rộng 37 ảnh chạy hết không lỗi | PASS | Task 4 Bước 8: `check_recipes.py` (`tools\themes\check_recipes.py target\review\g2d\themes docs\specs\recipe.schema.json themes`): `30 Recipe được kiểm (5 chủ đề × 6 ảnh)`, `kết quả: 0 kiểm tra hỏng`; mọi dòng PASS, gồm kiểm luật `skin_fraction`. Task 4 Bước 6: `skin_review` 6 ảnh có số; `white` `skin_fraction` **0,0000** (`< 0,02`). Task 4 Bước 7: `theme_review` 6 ảnh × 5 chủ đề, **0 trường bị kẹp**. Task 5 Bước 3: **37 / 37** ảnh bổ sung chạy được, lỗi: không (xem mục Bộ ảnh mở rộng). |
| 6 | Tài liệu (ADR-012, `architecture.md`, `mask-ai.md`, `themes.md`, `recipe-theme.md`, `models/MODEL.md`) | PASS | Task 7 Bước 2 đến 5: ADR-012 thêm cuối `docs/architecture/architecture.md`, sửa dòng `edp-mask` ở sơ đồ và bảng crate; `docs/ml/mask-ai.md` mục 3 bước 2 và mục "Kết quả S-4"; `docs/specs/themes.md` mục 4; `docs/specs/recipe-theme.md` (bảng metric và `Cập nhật GĐ2d`). `models/MODEL.md` đã có từ Task 2. Baseline (Task 7 Bước 6, `py -3` băm `docs/brd`, `docs/srs`, `docs/diagrams`): `brd.md` = `brd-v0.10.md` (`7cc3bcc02058`), `srs.md` = `srs-v0.10.md` (`69e320ade56f`), `diagrams.md` = `diagrams-v0.10.md` (`9520d8b41284`); không đổi. |
| 7 | Chủ dự án duyệt bằng mắt bảng ghép (`target\review\g2d\skin\contact_<tên>.png`, 6 ảnh) và danh sách ngắn của bộ mở rộng (`target\review\g2d\ext\<mã>\contact_<mã>.png`) | PASS có điều kiện khai báo | Chủ dự án xem bảng ghép 6 ảnh (nhận xét riêng về `cr3`) và chốt 2026-11-14: "vậy ổn chốt duyệt tiếp theo giúp tôi". Điều kiện: xem mục "Duyệt bằng mắt". Hướng dẫn: `docs/gd2/GD2d-huong-dan-duyet-vung-da.md`. |

Dòng tổng: GĐ2d đóng ngày 2026-11-14. Tiêu chí 1 đến 6 PASS; tiêu chí 7 PASS có điều kiện khai báo.

## Duyệt bằng mắt (tiêu chí 7)

- Chủ dự án xem bảng ghép của 6 ảnh cũ. Nhận xét về `cr3`: vùng da tô hồng **dính một mảng nhỏ ở giữa hai ngón tay** (mép trên, giữa hai bàn tay, vùng tóc và khe hở). Vùng da tô ở mặt, cổ, hai tay và cánh tay đúng.
- Ước lượng của controller (từ hình chủ dự án gửi, **không phải số đo**): mảng dính khoảng vài chục ô, dưới 0,2% diện tích ảnh, làm `skin_fraction` của `cr3` (0,1746) lệch chưa tới 0,002.
- Chốt chung: "vậy ổn chốt duyệt tiếp theo giúp tôi". Ngưỡng `0,05` giữ nguyên; không sửa mã; `version` của 5 chủ đề giữ nguyên.
- Biên bản **không** chấm chi tiết từng ảnh còn lại (5 ảnh cũ khác và danh sách ngắn của bộ mở rộng không có nhận xét riêng). Vì vậy tiêu chí 7 là PASS có điều kiện khai báo: nhận xét chung kèm một nhận xét riêng về `cr3`; không có nhận xét riêng cho ảnh khác; giới hạn đã khai báo (ảnh tổng hợp có nhãn, bộ mở rộng không nhãn, ngưỡng 0,05 chưa hiệu chỉnh trên ảnh thật, mép vùng da bậc thang do lưới 256 × 256).

## Bộ ảnh mở rộng

Nguồn: Task 5 Bước 3 (`summary.csv`, log không ghi tên tệp). Chỉ dùng mã `xNN`. **Không có nhãn da, không kết luận độ chính xác.**

- Số ảnh: **37**. Theo định dạng và model máy: 26 ARW ILCE-7RM3; 8 ARW ILCE-7M4; 2 CR2 EOS 5D Mark IV; 1 CR2 EOS 5DS R.
- Số ảnh chạy được: **37 / 37**; lỗi: không.
- `skin_fraction`: nhỏ nhất **0,0008** (x34), trung vị **0,0155**, lớn nhất **0,2064** (x08).
- Nhóm: `< 0,02`: **20** ảnh; `0,02` đến `0,05`: **12** ảnh; `> 0,05`: **5** ảnh, mã x07, x08, x14, x25, x35 (đều `protect-skin` applied).
- Thời gian (CPU, native): giải mã trung vị **13,3 s** (nhiều nhất 18,7 s); `skin_review` (nạp và suy luận, không kể giải mã) trung vị **5,0 s** (nhiều nhất 6,1 s).
- Tệp `target\review\g2d\ext` 187 tệp, không có `.f32`, tổng khoảng 55 MB.

## Kết quả đo

### Số test theo binary (`cargo test --workspace`, log `task-6-test2.log`)

| Binary | Số test | Kết quả |
|---|---|---|
| edp_analyze (lib) | 21 | ok |
| metrics_reference | 1 | ok |
| real_samples | 1 | ok |
| wb_estimate | 11 | ok |
| wb_reference | 1 | ok |
| edp_core (lib) | 23 | ok |
| edp_engine (lib) | 119 | ok |
| b1_parity | 5 | ok |
| b2_parity | 5 | ok |
| b3_parity | 4 | ok |
| b3b_parity | 4 | ok |
| dest_parity | 3 | ok |
| gamut_parity | 1 | ok |
| golden | 3 | ok |
| gpu_parity | 3 | ok |
| highlight_parity | 1 | ok |
| edp_export (lib) | 38 | ok |
| edp_mask (lib) | 0 | ok |
| mask (edp-mask) | 6 | ok |
| skin_reference (edp-mask) | 1 | ok |
| edp_raw (lib) | 4 | ok |
| edp_raw (edp-raw-cli) | 0 | ok |
| edp_raw decode | 3 | ok |
| edp_raw errors | 3 | ok |
| edp_raw highlight | 3 | ok |
| edp_raw isolated | 6 | ok |
| edp_theme (lib) | 18 | ok (gồm 3 test mới) |
| 9 mục còn lại | 0 | ok |

Tổng **288** test đạt, 0 hỏng, 0 `panicked`. Khớp kỳ vọng: 278 của GĐ2c, cộng 3 test `edp-theme` mới, 6 `mask` và 1 `skin_reference` = 288.

### Kích thước wasm (Bước 2)

`edp_wasm.wasm` (release, wasm32): **1788272** byte, không đổi so với GĐ2c (1788272). `edp-analyze` và `edp-theme` build wasm32 `Finished`.

### Bảng `skin_fraction` của 6 ảnh (`target\review\g2d\skin\report.json`)

| Ảnh | `skin_fraction` | `protect-skin` | `orange.sat` không skin / có skin | Thời gian suy luận (s) |
|---|---|---|---|---|
| nef | 0,1491 | applied | -6,0 / -6,0 | 0,80 |
| arw | 0,0673 | applied | -6,0 / -6,0 | 1,13 |
| cr2 | 0,0017 | not_matched | -6,0 / -6,0 | 0,82 |
| cr3 | 0,1746 | applied | -6,0 / -6,0 | 0,96 |
| r6 | 0,0437 | not_matched | -6,0 / -6,0 | 0,81 |
| white | 0,0000 | not_matched | -6,0 / -6,0 | 0,58 |

Thời gian nạp model khoảng 0,21 s (một lần). Cột "thời gian suy luận" là `estimate_seconds` (gồm tách và suy luận) trong `report.json`. Như dự kiến (điểm lệch 5), `orange.sat` không đổi ở cả 6 ảnh.

### Chênh so với numpy và tương quan (Task 3)

| Số liệu | Giá trị |
|---|---|
| Chênh tối đa Rust so numpy (100 ảnh) | 0,000e0 |
| Tương quan so nhãn | 0,7085 |
| MAE | 0,0186 |
| Bias | +0,0176 |
| Trùng quyết định ngưỡng 0,05 | 100 / 100 |

## Khai báo giới hạn và điểm lệch

Chép từ plan GĐ2d (bảng 10 điểm), cộng điểm 11 do controller bổ sung sau lần chạy đầu.

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | **Dữ liệu đo là ảnh tổng hợp** (FaceSynthetics), cả 100 ảnh đều là chân dung nên không kiểm được ca "không có người" trên nhãn; ca đó chỉ kiểm trên `white` | spec mục 6 điểm 1 | chưa có bằng chứng trên RAW có nhãn (ASM-011) |
| 2 | **Luật màu đã bị số đo loại** (thăm dò của controller: IoU 0,46, tương quan 0,05 đến 0,15) nên dùng model; đây là thăm dò, không phải mã của dự án | spec mục 2 | chủ dự án chọn model sau spike S-6 |
| 3 | Chuỗi chuyển đổi `.tflite` → ONNX dùng TensorFlow 2.22.0rc0 (bản ứng viên), một lần; dựng lại cho tệp khác băm 40 byte nhưng đầu ra giống (chênh 0 trên 10 ảnh) | spec mục 6 điểm 4; `models/MODEL.md` | chỉ ảnh hưởng công cụ tái tạo |
| 4 | Model card ghi Apache 2.0, không nêu dữ liệu huấn luyện; chưa có tư vấn pháp lý (RISK-006, RISK-010); chưa đo công bằng theo tông da | spec mục 6 điểm 3 | khai báo ở `models/MODEL.md` |
| 5 | Ngưỡng `skin_fraction > 0,05` của luật giữ nguyên, chưa hiệu chỉnh trên ảnh thật; **trên 6 ảnh luật được áp nhưng không đổi Recipe** (giá trị `orange.sat` của chủ đề đã nằm trong biên của luật) nên bảng ghép chủ đề không có và có `skin_fraction` giống nhau | spec mục 6 điểm 5 và 6 | tiêu chí duyệt của chủ dự án là "không làm xấu" và vùng da tô đúng |
| 6 | Bước chuẩn bị ảnh (spec 3.2) khác bước của S-6 (PIL bilinear); tương quan đo lại (tham chiếu numpy độc lập 0,7085 so với 0,702 của S-6) | spec mục 6 điểm 8 | số S-6 là về model |
| 7 | Chỉ CPU, chỉ native: nạp khoảng 0,2 giây (một lần), suy luận khoảng 0,27 giây cho 256 × 256 (chưa gồm chuẩn bị ảnh lớn: tổng khoảng 0,6 đến 1,1 giây mỗi ảnh thật 20 MP) | spec mục 6 điểm 7 | chưa đo hàng loạt |
| 8 | `Metric::available()` bị bỏ (số liệu vắng xét theo từng ảnh); `dominant_hue` vẫn chưa có; `check_recipes.py` mở rộng kiểm luật `skin_fraction` | spec mục 3.3, 3.5 | không đổi hành vi của `auto_edit` |
| 9 | `edp_wasm.wasm` không đổi (1788272 byte); Chrome và Edge không chạy lại | — | không |
| 10 | **Bộ ảnh mở rộng (37 RAW do chủ dự án bổ sung 2026-11-14) không có nhãn da**: chỉ cho biết phân bố `skin_fraction` và chuỗi chạy ổn trên ảnh lớn (khoảng 40 đến 60 MP), không đo độ chính xác; nguồn gốc và giấy phép của ảnh chưa rõ (nhiều tệp "stock suu tam"), chủ dự án xác nhận dùng nội bộ (spec D7); tài liệu chỉ dùng mã `x01` đến `x37` | spec mục 3.9, 6 điểm 10 | không kết luận từng nhóm ảnh; không điều chỉnh ngưỡng |
| 11 | Ảnh bổ sung ở gốc `spikes/samples` làm hỏng test GĐ1c của `edp-raw` (đòi đúng một tệp mỗi đuôi); controller sửa tối thiểu `crates/edp-raw/tests/common/mod.rs`: test chỉ coi tệp được liệt kê trong `manifest.csv` là mẫu; ý nghĩa test không đổi (bốn mẫu S-1 giống rawpy từng bit); không ghi ảnh bổ sung vào `manifest.csv` | phát hiện ở lần chạy đầu của Bước 1 | ngoài danh sách "Cấu trúc tệp" của Task 6; controller duyệt |

## Phát hiện

1. **Luật màu Oklab bị loại bằng số đo** (spec mục 2): thăm dò cho IoU 0,46 và tương quan 0,05 đến 0,15, nên chọn model.
2. **Tham chiếu numpy độc lập** cho tương quan 0,7085 với bước chuẩn bị của spec 3.2 (S-6: 0,702); chênh so với Rust là 0,000e0.
3. **Trên 6 ảnh, luật `protect-skin` được áp ở `nef`, `arw`, `cr3`** nhưng không đổi Recipe, vì `orange.sat` của chủ đề nằm sẵn trong biên của luật (`-6,0` cả hai trường hợp).
4. **`white` cho `skin_fraction` 0,0000**, luật không áp, đúng kỳ vọng (`< 0,02`).
5. **Trên bộ mở rộng chỉ 5 trong 37 ảnh vượt ngưỡng 0,05** (x07, x08, x14, x25, x35), và 12 ảnh nằm trong khoảng 0,02 đến 0,05. Ngưỡng 0,05 chỉ bắt các ảnh có da chiếm phần lớn khung hình. Chưa biết (không có nhãn; controller không mở ảnh) bao nhiêu ảnh trong 12 ảnh đó thực sự có người. Chưa điều chỉnh ngưỡng; ghi nhận để chủ dự án quyết định ở bước sau.
6. **Mép vùng da bậc thang và dính ở khe hẹp** (ví dụ giữa hai ngón tay ở `cr3`) do lưới 256 × 256; không ảnh hưởng `skin_fraction` đáng kể; làm mịn mép bằng ảnh độ phân giải cao (guided filter, `docs/ml/mask-ai.md` mục 3 và 4) là việc của GĐ3 khi vùng da dùng để chỉnh ảnh.

## Việc còn mở sau GĐ2d

- Lớp mask trong Recipe và engine; mask da dùng chỉnh riêng vùng da.
- Cân bằng trắng theo da.
- `dominant_hue`.
- Hiệu chỉnh ngưỡng `skin_fraction` trên bộ ảnh thật có người và không có người, đo theo tông da.
- Làm mịn mép mask da (guided filter) khi dùng mask vùng (GĐ3).
- GPU hoặc trình duyệt cho model mask (ADR-012).
- Chốt phiên bản TensorFlow và `tf2onnx` ổn định (công cụ tái tạo model).
- Tư vấn pháp lý cho RISK-006 và RISK-010.
