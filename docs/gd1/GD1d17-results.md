# GĐ1d17 — Chủ đề thích ứng theo tình trạng từng ảnh: kết quả

Ngày: 2026-11-26. Spec: [2026-11-26-edp-gd1d17-adaptive-themes-design.md](../superpowers/specs/2026-11-26-edp-gd1d17-adaptive-themes-design.md); plan: [2026-11-26-edp-gd1d17-adaptive-themes.md](../superpowers/plans/2026-11-26-edp-gd1d17-adaptive-themes.md). Nguồn: CR-006, AC-FR-010-03 (v0.13 nháp). **Chờ chủ dự án duyệt bằng mắt (tiêu chí 8 `PENDING_OWNER`).**

## Đã làm
- `edp-analyze`: `output_metrics` (số đo ảnh **kết quả**: L trung vị, L p95 − p05, chroma trung bình, ấm lạnh của điểm gần trung tính, tỷ lệ cháy/bít) và `noise_sigma` (Immerkær 1996 trên lưới lấy mẫu cách điểm, bỏ 10% |Laplace| lớn nhất; ước lượng thấp hơn σ thật khoảng 18% — một thang đo nhất quán, ngưỡng hiệu chuẩn cùng thang).
- `edp-theme`: mục `target` trong `theme.json` và `adapt`/`auto_edit_adaptive`: render thử bản 512 px (không chi tiết), đo, chỉnh **phơi sáng, contrast, vibrance, ấm lạnh** tối đa 3 vòng (độ dốc cập nhật theo số đo), tính lại lớp da khi phơi sáng đổi; khử nhiễu và làm nét theo mức nhiễu đo được. Không bao giờ hạ ảnh sáng chưa cháy (giữ quyết định r1 của GĐ2a).
- `edp-engine::reference`: `shrink_for_measure`, `render_for_measure`, `MEASURE_LONG_EDGE` 512; ví dụ hiệu chuẩn `adapt_calibrate`.
- Nối vào: job auto-edit và xem trước chủ đề của `edp-api` (báo cáo job thêm `adapt`, `adapt_ms`), `edp-auto` (cờ `--no-adapt`, `report.json` có `adapt`).
- 5 chủ đề lên **version 4** với `target` tính từ số đo.
- Công cụ: `tools/themes/prepare_calibration.py`, `derive_targets.py`, `evaluate_adapt.py`, `adapt_sheets.py`, `output_metrics_reference.py` (numpy độc lập).

## Hai lỗi thiết kế tìm được và đã sửa (trước khi hiệu chuẩn)
1. Trợ lý (khi rà mã): vòng thích ứng sẽ hạ phơi sáng ảnh ngược sáng có vùng cháy thêm tới 1,5 EV, ngược quyết định GĐ2f (cho phép tới 15% điểm cháy để giữ chủ thể). Sửa: chỉ rút lại phần chính vòng này đã nâng.
2. Haiku (khi chạy thử): ảnh vốn đã cháy quá giới hạn từ chuẩn hóa thì vòng nâng rồi lại rút hết, ảnh tối vẫn tối. Sửa: giới hạn cháy tính theo mức cháy ban đầu của chính ảnh (`clip0 + cap`); test mới giữ hành vi.

## Hiệu chuẩn (mục 4 của spec; lệnh đã chạy)
- 42 RAW (5 trong manifest + `x01`…`x37`) giải mã một lần, thu về cạnh dài ≤ 1024 (`target/review/g1d17/cal`, không vào kho), thêm bản lấy mẫu cách điểm để đo nhiễu đúng thang của ảnh đầy đủ.
- **Nửa hiệu chuẩn** (21 ảnh, vị trí lẻ) × 5 chủ đề version 3: khoảng đích = [P25, P75], ví dụ `neutral-muse`: `l_median` [0,529; 0,569], `l_spread` [0,536; 0,690], `chroma_mean` [0,032; 0,061], `warmth` [0,015; 0,046], `clip_hi_max` 0,099; nhiễu chung `sigma_lo` 0,00411 (P50), `sigma_hi` 0,00840 (P90). Độ dốc (trung vị 105 cặp): 0,00146 spread/đơn vị contrast, 0,000288 chroma/đơn vị vibrance, −0,0003 b/mired.
- Rust khớp numpy: `noise_sigma` trên 84 ảnh thật đạt (sai tương đối ≤ 1e-6, test `EDP_OUTPUT_REF`); `output_metrics` trên ảnh tổng hợp.

## Tiêu chí
| # | Tiêu chí | Kết quả |
|---|---|---|
| 1 | Khớp numpy | **PASS** (noise_sigma 84 ảnh thật; output_metrics ảnh tổng hợp) |
| 2 | Test đơn vị `adapt` | **PASS**: `edp-theme` 47 passed (gồm 10 test vòng thích ứng: hội tụ, không hạ ảnh sáng, rút phần đã nâng khi cháy, ảnh vốn cháy vẫn được nâng, giới hạn tổng, tất định, nhiễu → khử nhiễu, kiểm `target` sai) |
| 3 | Nửa kiểm (21 ảnh × 5 chủ đề, ảnh **không** dùng để tính khoảng) | **PASS**: cặp có **mọi** số đo trong khoảng **20,0% → 55,2%**; từng số đo: l_median 73,3 → 98,1%, l_spread 75,2 → 85,7%, chroma_mean 44,8 → 86,7%, warmth 55,2 → 96,2%, clip_hi 80,0 → 73,3% (giảm: nâng sáng làm cháy thêm trong giới hạn `clip0 + cap`); IQR giữa các ảnh giảm ở 14/15 ô (tăng: `warm-film` l_spread 0,114 → 0,122). ΔEV thêm: trung vị 0, lớn nhất +1,0 |
| 4 | AC-FR-010-03 | **PASS có điều kiện** (`neutral-muse`, cùng chủ đề): ảnh tối `nef` EV 2,20 → 3,70 (chạm trần +1,5), L 0,359 → 0,502, ấm thêm 25 mired (trần), vẫn ngoài khoảng `l_median` và `warmth` (ghi ở `out_of_range`); ảnh mềm `x22` EV 2,20 → 2,98, contrast 6 → 36 (trần +30), `l_spread` 0,49 vẫn dưới 0,54; ảnh sáng `cr3` giữ EV 0,55 (không hạ), chỉ ấm thêm và vào khoảng. Recipe khác nhau theo ảnh. Ảnh lệch xa chỉ được kéo **về phía** khoảng trong giới hạn tổng |
| 5 | Trợ lý xem bằng mắt | 17 bảng trước/sau × 5 chủ đề (`target/review/g1d17/sheets`): `nef` (vấn đề cũ "da tối, ảnh tối") sáng rõ hơn ở cả 5 chủ đề; `x30` (ngược sáng) sáng và rõ hơn; `x04`, `r6` thêm tương phản và màu; `x07` ổn; không thấy ảnh hỏng. Ám hồng ở cửa sổ cháy của `r6` có từ trước. Không thay duyệt của chủ dự án |
| 6 | Hồi quy | **PASS**: `edp-analyze` lib 30 + `output_reference`; `edp-theme` 47; `edp-engine --lib reference` 132; `edp-api` lib 52, previews 25, autoedit 9 (chạy một luồng; một test so tiến trình đếm `edp-raw-cli` toàn máy nên chập chờn khi chạy song song), ai_apply 1; `edp-auto` toàn bộ (session 5 sau khi cập nhật 3 test giả định chủ đề version 3). Playwright chạy cùng GĐ1d19 |
| 7 | Thời gian thêm | Hiệu chuẩn (ảnh 1024 px, bản release, 5 chủ đề, gồm mặt nạ): 6–9 s mỗi ảnh cho cả 5 chủ đề; trong job (ảnh đầy đủ) đo ở e2e GĐ1d19 |
| 8 | Chủ dự án duyệt | `PENDING_OWNER` |

## Test đã sửa vì hành vi đổi có chủ đích
- `edp-theme`: version chủ đề 3 → 4 và có `target`.
- `edp-api --test autoedit`: phép tính độc lập dùng `auto_edit_adaptive` cùng cách đo như job.
- `edp-auto --test session`: tiêu đề `.cube` "v4"; test `--no-adapt` đổi thành "có `adapt.rounds` / `--no-adapt` thì null" (chủ đề nay có `target`).

## Giới hạn
- Khoảng đích từ 21 ảnh, đa số chân dung; ảnh có ý đồ tối (low-key) có thể bị nâng (giới hạn tổng +1,5 EV).
- Nhiễu: ngưỡng P50/P90 và mức khử nhiễu tối đa 40/50 là đề xuất; chưa duyệt bằng mắt riêng phần nhiễu.
- Chủ đề cá nhân chưa có `target` (không thích ứng).
