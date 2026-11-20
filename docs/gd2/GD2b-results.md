# GĐ2b — Kết quả: áp Theme và sinh Recipe (`edp-theme`)

Ngày thực thi: 2026-11-13. Spec: docs/superpowers/specs/2026-11-13-edp-gd2b-theme-apply-design.md (đã duyệt 2026-11-13, kèm "Điều chỉnh 2026-11-13"). Plan: docs/superpowers/plans/2026-11-13-edp-gd2b-theme-apply.md (Task 1 đến 6 thực thi).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB. Rust 1.99.1 `x86_64-pc-windows-gnu`, target `wasm32-unknown-unknown`. Python venv `spikes\.venv`: numpy, `jsonschema` 4.26.0 (đã kiểm: `import jsonschema` trả 4.26.0). Các lệnh chạy với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`.

Biến môi trường cho `cargo test --workspace`: `EDP_RAW_SAMPLES=E:\Project\EDP\spikes\samples`, `EDP_HIGHLIGHT_F32=E:\Project\EDP\target\review\c2\rebuild9.f32`, `EDP_EXPOSURE_F32=E:\Project\EDP\target\review\e1`.

Trạng thái: GĐ2b **đóng ngày 2026-11-13**: tiêu chí 1, 2, 3, 5 `PASS`; tiêu chí 4 `PASS` có điều kiện khai báo (điểm 11).

## Tiêu chí ra (spec mục 7)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Test workspace (ba biến môi trường), `edp-theme` build wasm32, kích thước wasm | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (log `scratchpad\sdd\gd2b\task-5-test_workspace.log`, thoát 0): mọi binary `test result: ok`, không `FAILED`/`panicked`; tổng **259** test (xem mục Kết quả đo). `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`: `Finished`. `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2`: `Finished`. `edp_wasm.wasm` = **1788274** byte. Cộng thêm: Task 1 (`edp-core` 23 test đạt, `cargo check` edp-engine và edp-wasm `Finished`), Task 2 (lib 18 đạt, `metrics_reference` đạt), Task 3 (`edp-theme` 13 test đạt, build wasm32 `Finished`). |
| 2 | Ba số liệu khớp numpy | PASS | `cargo test --release -p edp-analyze --test metrics_reference` (Task 2 Bước 6): đạt; chênh tối đa `clipped_shadows` 4,337e-19 (dung sai 1e-12), `mean_saturation` 5,538e-14 (dung sai 1e-9), `mean_hue_warmth` 2,876e-12 (dung sai 1e-9). Nguồn số chênh: báo cáo Task 2 (đầu ra lệnh). Test `metrics_reference` đạt lại trong lần chạy workspace của Task 5 (`1 passed`). |
| 3 | 30 Recipe hợp lệ theo schema, render được, tỷ lệ kẹp, bảng quy tắc | PASS | Task 4 Bước 5: `theme_review` chạy 5 chủ đề × 6 ảnh, 0 trường bị kẹp, EV chuẩn hóa khớp. Task 4 Bước 6: `check_recipes.py` (`spikes\.venv\Scripts\python.exe -X utf8 tools\themes\check_recipes.py target\review\g2b docs\specs\recipe.schema.json themes`): `PASS 30 Recipe được kiểm`, `kết quả: 0 kiểm tra hỏng`; mọi chủ đề tỷ lệ ảnh có trường bị kẹp 0/6. Bảng quy tắc và EV từng ảnh: mục Kết quả đo. |
| 4 | Chủ dự án duyệt bằng mắt | PASS có điều kiện khai báo | Bảng ghép `target\review\g2b\contact_<tên>.png` (6 tệp: nef, arw, cr2, cr3, r6, white); hướng dẫn `docs/gd2/GD2b-huong-dan-duyet-theme.md`. Ngày 2026-11-13 chủ dự án trả lời "chốt": không chỉnh tham số nào, `version` của cả 5 chủ đề vẫn 1 (đã kiểm `themes/*/theme.json`). Điều kiện (a) đến (e) ở khai báo điểm 11. |
| 5 | Tài liệu cập nhật (Task 6) | PASS | Task 6 cập nhật `docs/specs/themes.md`, `recipe-theme.md`, `color-pipeline.md`, `docs/architecture/architecture.md` (bước 2 đến 5 của plan Task 6, báo cáo `scratchpad\sdd\gd2b\task-6-report.md`); kiểm baseline không đổi ở bước 6 của Task 6. |

Dòng tổng: tiêu chí 1, 2, 3 và 5 PASS; tiêu chí 4 PASS có điều kiện khai báo. GĐ2b đóng ngày 2026-11-13.

## Kết quả đo

### Số test theo binary (`cargo test --workspace`, log của Task 5)

| Binary | Số test | Kết quả |
|---|---|---|
| edp_analyze (lib) | 18 | ok |
| metrics_reference | 1 | ok |
| real_samples | 1 | ok |
| edp_core (lib) | 23 | ok |
| edp_engine (lib) | 118 | ok |
| b1_parity | 4 | ok |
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
| edp_theme (lib) | 13 | ok |
| edp_wasm | 0 | ok |
| doc-tests | 0 | ok |

Tổng **259** test đạt, 0 hỏng. Khớp kỳ vọng của plan (259 = 235 trước đó + 4 `edp-core` + 7 `edp-analyze` + 13 `edp-theme`). Chi tiết khác so với `GD2a-results.md` xem mục Khai báo (điểm 9).

Thời gian chạy `highlight` (edp_raw) 261 giây, `isolated` 72 giây; không phải chỉ tiêu.

### Kích thước wasm (Task 5 Bước 2)

`edp_wasm.wasm` (release, wasm32): **1788274 byte** (đo ngày 2026-11-13). Khác 1775490 của GĐ2a và 1783628 của (d1b) là do `Recipe` đổi (điều chỉnh 7 của spec, khai báo điểm 7).

### Chênh so với numpy (Task 2 Bước 6)

| Số liệu | Chênh tối đa | Dung sai |
|---|---|---|
| `clipped_shadows` | 4,337e-19 | 1e-12 |
| `mean_saturation` | 5,538e-14 | 1e-9 |
| `mean_hue_warmth` | 2,876e-12 | 1e-9 |

### Số liệu ảnh sau chuẩn hóa (6 ảnh)

Nguồn: `target\review\g2b\report.json`, khóa `analysis` (giống nhau ở mọi chủ đề, chỉ `exposure` khác theo chủ đề). `EV` là EV chuẩn hóa (`baseline_ev`); giới hạn là `limited_by`.

| Ảnh | mean_luma | luma_p05 | luma_p95 | clipped_highlights | clipped_shadows | mean_saturation | mean_hue_warmth | EV | Giới hạn |
|---|---|---|---|---|---|---|---|---|---|
| nef | 0,14330 | 0,01103 | 0,63596 | 0,04955 | 0,000124 | 0,05348 | 0,35927 | +2,1671 | Highlights |
| arw | 0,16664 | 0,01315 | 0,81985 | 0,04979 | 0,0 | 0,02970 | 0,83987 | +0,9125 | Highlights |
| cr2 | 0,16880 | 0,07824 | 0,22941 | 2,8e-7 | 2,8e-7 | 0,01734 | 0,08248 | +0,2687 | None |
| cr3 | 0,22394 | 0,00974 | 0,61821 | 0,00660 | 0,0 | 0,01219 | 0,65098 | +0,3462 | None |
| r6 | 0,35558 | 0,00557 | 0,99558 | 0,0 | 0,0 | 0,01702 | 0,79662 | −0,8202 | Highlights |
| white | 0,90919 | 0,83203 | 0,96484 | 0,0 | 1,6e-6 | 0,00264 | 0,00028 | 0,0000 | NoDarken |

### Bảng quy tắc (Task 4 Bước 6, `check_recipes.py`)

Số ảnh: áp / không khớp / bị bỏ qua (trên 6 ảnh).

| Chủ đề / quy tắc | Áp | Không khớp | Bị bỏ qua |
|---|---|---|---|
| dreamy-muse / dont-lift-blacks-on-bright | 1 | 5 | 0 |
| dreamy-muse / protect-highlights | 2 | 4 | 0 |
| dreamy-muse / protect-skin | 0 | 0 | 6 |
| elegant / protect-skin | 0 | 0 | 6 |
| elegant / recover-crushed-shadows | 0 | 6 | 0 |
| neutral-muse / already-warm | 3 | 3 | 0 |
| neutral-muse / protect-skin | 0 | 0 | 6 |
| studio-pro / low-saturation-no-boost | 4 | 2 | 0 |
| studio-pro / protect-highlights | 2 | 4 | 0 |
| warm-film / already-warm | 3 | 3 | 0 |
| warm-film / protect-skin | 0 | 0 | 6 |

EV cuối (EV chuẩn hóa + `exposure_offset` của chủ đề) từng ảnh, nguồn `report.json` và đầu ra `theme_review` (Task 4 Bước 5):

| Ảnh | Studio Pro | Dreamy Muse | Neutral Muse | Elegant | Warm Film |
|---|---|---|---|---|---|
| nef | +2,267 | +2,467 | +2,367 | +2,067 | +2,167 |
| arw | +1,013 | +1,213 | +1,113 | +0,813 | +0,913 |
| cr2 | +0,369 | +0,569 | +0,469 | +0,169 | +0,269 |
| cr3 | +0,446 | +0,646 | +0,546 | +0,246 | +0,346 |
| r6 | −0,720 | −0,520 | −0,620 | −0,920 | −0,820 |
| white | +0,100 | +0,300 | +0,200 | −0,100 | +0,000 |

Trường bị kẹp: 0 ở mọi Recipe (30/30). Recipe không chứa `null` (điều chỉnh 7).

### Khớp EV trong Recipe (không so với numpy)

Task 4 Bước 6: `base.exposure` của 30 Recipe bằng EV chuẩn hóa + `exposure_offset` đến từng bit trong đầu ra in ra (ví dụ nef/dreamy-muse 2,467109985835258 so với 2,467109985835258). Mọi `base.wb.mode` là `as_shot`.

## Khai báo giới hạn và điểm lệch

Chép từ plan GĐ2b (bảng 8 điểm, đã biết trước khi thực thi):

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | **FR-010 mới đạt một phần**: chưa có cân bằng trắng tự động (`normalize.wb: "auto"` hoạt động như `as_shot`, ghi chú trong kết quả) và chưa có mask da | spec mục 1 | SRS vẫn đúng; phần còn lại ở sub-project sau |
| 2 | Quy tắc dùng `skin_fraction` hoặc `dominant_hue` được đọc nhưng **bị bỏ qua và ghi lại** (mọi chủ đề trừ `studio-pro` có luật `protect-skin`); bốn chủ đề mất lớp bảo vệ da | spec mục 1, 6 điểm 2 | chân dung có thể bị giảm bão hòa cam; chủ dự án để ý khi xem |
| 3 | Công thức `clipped_shadows`, `mean_saturation` và `mean_hue_warmth` là **đề xuất của trợ lý** (chủ dự án duyệt cùng spec); ngưỡng 2^-10, hue ấm 60°, mẫu mỗi 4 pixel, ngưỡng "không có màu" 1e-3 | spec mục 3.4 | có thể chỉnh sau lần xem đầu |
| 4 | Ngưỡng `mean_saturation < 0,08` của `studio-pro` luôn đúng trên 6 ảnh mẫu (0,0026 đến 0,0535) nên đổi thành `< 0,02`; các ngưỡng khác giữ nguyên (`mean_luma > 0,55` tách được ảnh nền trắng 0,909 khỏi 0,143 đến 0,356) | spec mục 3.7 | `studio-pro` là chủ đề duy nhất khác `themes.md` (một con số) |
| 5 | Mọi tham số thẩm mỹ của 5 chủ đề là **đề xuất chưa thử trên ảnh thật** (`themes.md`); duyệt bằng mắt (tiêu chí 4) dự kiến cần ít nhất một lần chỉnh | spec mục 6 điểm 7 | tăng `version` chủ đề sau chỉnh |
| 6 | Duyệt trên 6 ảnh (5 RAW và 1 JPG nền trắng, của chủ dự án), chưa đạt cỡ chuẩn khoảng 20 ảnh mỗi chủ đề của `themes.md` mục 4 | spec mục 5 điểm 4 | chạy lại công cụ khi có thêm ảnh |
| 7 | `Recipe` không còn xuất khóa `lut` và `tone.curve` khi vắng mặt (trước đây xuất `null`, không hợp lệ theo schema); kích thước wasm đổi | spec mục 3.6 | không đổi nghĩa; ghi số wasm mới (1788274) |
| 8 | Chrome và Edge không chạy lại (không đổi engine, shader hay golden) | — | không |

Khai báo bổ sung từ báo cáo Task 3 và Task 4 (không có trong bảng 8 điểm của plan):

| # | Điểm | Nguồn | Ảnh hưởng |
|---|---|---|---|
| 9 | Số test theo binary khác `GD2a-results.md` ở một số dòng: `edp_core` 23 (GĐ2a ghi 17; báo cáo Task 1 cho thấy 19 trước khi thêm 4 test), `edp_engine` 118 (GĐ2a ghi 108), `edp_export` 38 (GĐ1d1 ghi 33), và có `dest_parity` 3 không có trong `GD2a-results.md`. Tổng 259 khớp kỳ vọng của plan; các chênh theo binary không được đối chiếu lại với bản ghi cũ trong lần này | log Task 5 so với `GD2a-results.md` | chỉ là đối chiếu hồ sơ; không ảnh hưởng PASS |
| 10 | Báo cáo Task 3 ghi nhầm rằng tệp mới có kết thúc dòng CRLF. Controller đã kiểm: các tệp mới (`themes/*/theme.json`, `crates/edp-theme/src/*.rs`, `GD2b-results.md`, `GD2b.json`) là **LF**, 0 ký tự CR; `themes/*/theme.json` kết thúc bằng đúng một ký tự xuống dòng sau khi controller chuẩn hóa. Lệnh kiểm (Task 6, Python đếm byte `0x0D`): 0 ở mọi tệp trên. | báo cáo Task 3 (Lo ngại 1, 2), kiểm lại ở Task 6 | không ảnh hưởng số liệu |
| 11 | Điều kiện của tiêu chí 4 (duyệt bằng mắt, `PASS` có điều kiện): (a) biên bản chỉ ghi "chốt", không ghi đã xem từng ảnh hay nhận xét từng chủ đề; (b) chỉ trên 6 ảnh (5 RAW, 1 JPG nền trắng), chưa đạt cỡ chuẩn khoảng 20 ảnh mỗi chủ đề (`themes.md` mục 4); (c) bốn chủ đề (trừ `studio-pro`) chạy không có luật `protect-skin` (bị bỏ qua vì chưa có mask da); (d) chưa có cân bằng trắng tự động; (e) tham số thẩm mỹ giữ giá trị đề xuất ban đầu (trừ ngưỡng `mean_saturation` của `studio-pro`, điểm 4) | biên bản duyệt của chủ dự án (2026-11-13) | chủ dự án chọn chấp nhận; tăng `version` khi chỉnh sau này |

## Phát hiện

1. Ngưỡng `mean_saturation < 0,08` của `studio-pro` luôn đúng trên 6 ảnh (0,0026 đến 0,0535), nên đổi thành `< 0,02` (điểm 4).
2. `Recipe` xuất `null` cho `lut` và `tone.curve` khi vắng mặt, không hợp lệ theo schema: đã sửa ở Task 1 (điểm 7). Test `absent_lut_and_curve_are_not_serialized_as_null` đạt.
3. Oklab của xám có chroma khoảng 7e-5 nên `mean_hue_warmth` dùng ngưỡng "không có màu" 1e-3 (báo cáo Task 3 và Task 2: `white` có `mean_hue_warmth` 0,00028).
4. Mọi Recipe sinh ra hợp lệ theo schema, không trường nào bị kẹp (30/30).
5. Chênh giữa Rust và numpy ở các số liệu mới nằm trong dung sai (mục Chênh so với numpy).
6. Chủ dự án chốt các tham số ban đầu của 5 chủ đề, không cần vòng chỉnh (trái với dự kiến ở khai báo điểm 5).

## Quyết định của chủ dự án và việc còn mở

- Quyết định (2026-11-13): chủ dự án xem 6 bảng ghép `target\review\g2b\contact_<tên>.png` theo `docs/gd2/GD2b-huong-dan-duyet-theme.md` và trả lời "chốt". Không chỉnh tham số; `version` của cả 5 chủ đề giữ 1.
- Việc còn mở, để sub-project sau: cân bằng trắng tự động; `skin_fraction` và mask da (4 chủ đề đang thiếu `protect-skin`); chủ đề cá nhân (UC-008); chạy hàng loạt (FR-011, FR-012: cần máy chủ); ảnh xem trước chủ đề; xem thêm ảnh mẫu (cỡ chuẩn khoảng 20 ảnh mỗi chủ đề).
