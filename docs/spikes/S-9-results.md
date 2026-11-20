# S-9 — Chi phí và độ lệch của xem trước phía máy chủ (GĐ1d6b)

Ngày: 2026-11-16. Spec: `docs/superpowers/specs/2026-11-16-edp-gd1d6b-theme-export-design.md` (mục 7 bước 2, tiêu chí 3 và 4). Mã đo (ném đi): `spikes/s9_preview/` (xem README ở đó). Số liệu gốc: `target/review/g1d6b/{bench.csv, bench.log, ablation_opt1.log, ablation_opt3.log, accuracy.log}` (không chứa tên tệp RAW; ảnh ghi bằng chỉ số `i01` đến `i06`).

**Kết quả: PASS có điều kiện khai báo.** Làm được xem trước phía máy chủ bằng engine CPU tham chiếu, đúng và gần ảnh cuối, **nhưng chậm** (9 s ở 640 px, 37 s ở 1280 px mỗi lần render đầy đủ Recipe). Chủ dự án chốt ngày 2026-11-16 "giữ đầy đủ Recipe, chấp nhận chậm" sau khi xem các số này (không bỏ khử nhiễu, không render GPU).

## Câu hỏi

Máy chủ có render được bản xem trước từ `proxy.f16` (1800 px) theo Recipe, và bản xem trước chủ đề (auto-edit chạy trên proxy thay vì ảnh đầy đủ), trong thời gian chấp nhận được và đủ gần ảnh cuối không? (Chỉ tiêu hiệu năng chính thức Q-009 vẫn hoãn: không có ngưỡng đạt hay hỏng, chỉ công bố số.)

## Phương pháp

- **Máy và cấu hình:** máy ở `CLAUDE.md` (Ryzen 5 5600H, RAM 24 GB, RTX 3050 4 GB); build **dev opt-level 1** của `edp-api` (đúng cấu hình máy chủ đang chạy); `edp-auto` và `edp-raw-cli` bản release; mô hình mặt nạ `selfie_multiclass_256x256` (tract, CPU).
- **Ảnh:** 6 RAW thật của chủ dự án (5 gốc và 1 ảnh bổ sung), từ 20,2 đến 51,2 MP; proxy dựng như `ingest` (thu nhỏ 1800 px, ghi f16 rồi đọc lại).
- **`preview_bench` (30 ca = 6 ảnh × 5 chủ đề):** đo đọc proxy, `auto_edit_with_subject` trên proxy (gồm mô hình mặt nạ), cùng việc đó trên ảnh đầy đủ, render CPU (`render_with_masks`) ở 640 và 1280 px, mã hóa JPEG 85; so lệch 8-bit giữa Recipe sinh từ proxy và từ ảnh đầy đủ (render cả hai trên **cùng** nguồn 640 px từ proxy, để chỉ đo ảnh hưởng của phân tích).
- **`render_ablation` (1 ảnh, chủ đề `neutral-muse`):** chi phí từng bước (khử nhiễu, clarity, sharpen, lớp vùng) ở 640 và 1280 px; chạy ở opt-level 1 (build dev) và opt-level 3 cho `edp-engine` (`--config profile.dev.package.edp-engine.opt-level=3`).
- **`preview_accuracy` + `spike_accuracy.py` (3 ảnh, `neutral-muse`):** ảnh đầy đủ thật từ `edp-auto` (GPU, JPEG 92) thu nhỏ bằng Lanczos về 640 và 1280 px so với xem trước CPU có và không khử nhiễu (Recipe do `edp-auto` sinh, mặt nạ tính trên proxy với EV chuẩn hóa).

## Kết quả

**Tốc độ (30 ca, trung vị, min đến max, ms):**

| Bước | Trung vị | Khoảng |
|---|---|---|
| Đọc `proxy.f16` | 14 | 13 đến 14 |
| `auto_edit_with_subject` trên **proxy** (gồm mặt nạ) | 390 | 369 đến 458 |
| cùng việc trên **ảnh đầy đủ** (không kể giải mã) | 1054 | 902 đến 1922 |
| **Render CPU đầy đủ Recipe, 640 px** | **9285** | 9122 đến 9587 |
| **Render CPU đầy đủ Recipe, 1280 px** | **37409** | 36435 đến 38234 |
| JPEG 85, 640 px / 1280 px | 25 / 99 | 24 đến 29 / 94 đến 106 |

Thời gian render gần như không phụ thuộc cỡ ảnh gốc (20 đến 51 MP): chi phí chỉ theo kích thước ảnh xem trước. Giải mã RAW đủ độ phân giải (để so) 2,0 đến 17,8 s.

Năm chủ đề xếp tuần tự ở 640 px: khoảng 48 s mỗi ảnh (tổng phân tích + render + mã hóa).

**Chi phí từng bước (1 ảnh, `neutral-muse`; Recipe có clarity 8, sharpen 55, khử nhiễu luma 15 và chroma 25, 2 lớp):**

| Biến thể | 640 px opt1 | 640 px opt3 | 1280 px opt1 | 1280 px opt3 |
|---|---|---|---|---|
| đầy đủ | 9913 | 4926 | 39285 | 19645 |
| bỏ khử nhiễu | 820 | 647 | 3281 | 2458 |
| bỏ khử nhiễu và clarity | 715 | 567 | 2686 | 2102 |
| bỏ khử nhiễu, clarity, sharpen | 604 | 498 | 2249 | 1830 |
| bỏ thêm lớp vùng | 525 | 472 | 1987 | 1687 |

(ms; cột "opt3" là `edp-engine` tối ưu mức 3.) **Khử nhiễu non-local means chiếm khoảng 92% thời gian ở opt-level 1.** Tăng mức tối ưu hóa chỉ giúp 2 lần với Recipe đầy đủ và khoảng 1,3 lần khi đã bỏ khử nhiễu.

**Độ lệch do phân tích trên proxy (30 ca; bậc 8-bit, render cùng nguồn 640 px):** trung bình 0,02 (trung vị), 0,55 (trung bình cộng), tối đa 3,44 (một ảnh); 5/30 ca trên 1 bậc; p95 theo từng ca: trung vị 0,1, tối đa 5,5. **EV chuẩn hóa giống hệt giữa proxy và ảnh đầy đủ ở cả 30 ca**; `skin_fraction` lệch tối đa 0,0001; số lớp vùng giống nhau. Theo chủ đề (trung bình): `studio-pro` 0,60, `dreamy-muse` 0,49, `neutral-muse` 0,55, `elegant` 0,59, `warm-film` 0,54.

**Độ lệch so với ảnh đầy đủ thật (3 ảnh, `neutral-muse`; bậc 8-bit trung bình):**

| Xem trước | 640 px | 1280 px |
|---|---|---|
| có khử nhiễu (đầy đủ Recipe) | 1,64 (0,70 đến 3,36) | 1,69 (0,68 đến 3,69) |
| bỏ khử nhiễu | 1,17 (0,54 đến 2,29) | 1,13 (0,67 đến 2,03) |

Bỏ khử nhiễu ở xem trước **gần ảnh cuối hơn** ở 5/6 phép đo (một phép hòa ở 1280 px). Giải thích gần đúng (chưa kiểm riêng): proxy đã thu nhỏ nên nhiễu đã giảm, trong khi khử nhiễu của engine không co theo `scale`, nên ở ảnh nhỏ nó làm mịn quá tay.

## Quyết định (chủ dự án, 2026-11-16)

Giữ **đầy đủ Recipe** ở xem trước (kể cả khử nhiễu), chấp nhận 9 s mỗi thẻ chủ đề và 37 s cho ảnh lớn lần đầu; có bộ nhớ đệm, giới hạn song song `EDP_MAX_PREVIEW_JOBS` (mặc định 2) và giao diện có trạng thái chờ dài. Phương án đã loại: bỏ khử nhiễu (0,8 s và 3,3 s, gần ảnh cuối hơn), render GPU bằng tiến trình con (chưa đo). Đổi sau này không cần đổi API.

## Giới hạn

- Độ lệch so với ảnh đầy đủ thật: chỉ 3 ảnh và một chủ đề; độ lệch do phân tích trên proxy: 6 ảnh, 5 chủ đề nhưng chỉ ảnh nền nhỏ 640 px.
- Mỗi ca đo một lần (không lặp); tốc độ phụ thuộc máy này và build dev opt-level 1; chưa đo khi nhiều yêu cầu chạy song song hay lúc máy bận.
- Chưa xem ảnh bằng mắt trong spike (số đo, không phải thẩm mỹ); không đo công bằng theo tông da.
- Render GPU cho xem trước chưa đo (không chọn).
