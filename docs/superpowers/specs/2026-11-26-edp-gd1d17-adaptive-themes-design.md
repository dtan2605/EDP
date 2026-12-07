# GĐ1d17 — Chủ đề thích ứng theo tình trạng từng ảnh: thiết kế

Ngày: 2026-11-26. Nguồn: CR-006 (SRC-022, DEC-040), AC-FR-010-03 (v0.13 nháp). Chủ dự án (nguyên văn, trích): "hiện tại các theme có sẵn cũng là áp sẵn thông số, cập nhật giúp tôi là khi chọn thì phải dựa trên tình trạng ảnh, chất lượng hình ảnh đang đọc để chỉnh ảnh đầu ra theo đúng theme đó, chất lượng phải tốt". Thực thi theo chỉ dẫn tự chủ (2026-11-20) và lời dặn "tự duyệt" của yêu cầu này. Lát đầu của CR-006; GĐ1d18 (AI máy chủ hiểu ảnh, có vòng kiểm) và GĐ1d19 (lô) theo sau.

## 1. Hiện trạng (đọc mã)
`edp-theme::auto_edit_with_subject` (crates/edp-theme/src/apply.rs) đã phân tích ảnh: chuẩn hóa phơi sáng (GĐ2a, GĐ2f), cân bằng trắng tự động (GĐ2c), lớp da và nền (GĐ2g). Nhưng phần "look" là **thông số cố định**: `base_recipe` (ví dụ `neutral-muse`: contrast 6, vibrance 8, denoise luma 15) cộng vài luật `when/then` cộng một lượng cố định (`tame-bright-areas`: highlights −25). Không có bước nào **nhìn ảnh kết quả**: ảnh vốn phẳng và ảnh vốn gắt nhận cùng contrast +6; ảnh ISO cao và ảnh sạch nhận cùng khử nhiễu.

## 2. Ý tưởng
Chủ đề được mô tả thêm bằng **đích kết quả** (`target`): các khoảng số đo mà ảnh **sau khi chỉnh** phải nằm trong. Sau bước hiện có, hệ thống **render thử** Recipe trên bản nhỏ của chính ảnh đó, **đo** ảnh kết quả, rồi **chỉnh** vài thông số cho tới khi số đo vào khoảng đích (tối đa 3 vòng). Mỗi ảnh nhận Recipe riêng theo tình trạng của nó; chủ đề giữ "tính cách" qua `base_recipe` (màu, grading, HSL) và khoảng đích.

Thêm một bước theo **chất lượng ảnh**: ước lượng mức nhiễu của chính ảnh (sau khi đã nâng phơi sáng) để đặt khử nhiễu và làm nét.

## 3. Thiết kế

### 3.1 Số đo ảnh kết quả (`edp-analyze::output_metrics`)
Đầu vào: ảnh ra của engine (sRGB đã mã hóa, 0..1). Mỗi điểm đổi sang Oklab (giải mã sRGB → tuyến tính sRGB → Oklab, công thức Ottosson như `edp-analyze` đang dùng cho cân bằng trắng). Trả:
- `l_median`: trung vị Oklab L.
- `l_spread`: L p95 − L p05.
- `chroma_mean`: trung bình `sqrt(a² + b²)`.
- `warmth`: trung bình b của các điểm "gần trung tính" (chroma < 0,08 và 0,2 ≤ L ≤ 0,95); `None` khi các điểm này dưới 2% số điểm.
- `clip_hi`: tỷ lệ điểm có `max(R,G,B) ≥ 0,995`; `clip_lo`: tỷ lệ điểm có `max(R,G,B) ≤ 0,005`.
Bách phân vị dùng histogram 4096 ngăn trên [0, 1] (tất định, giống cách `edp-analyze` đang làm). Có bản tham chiếu numpy độc lập `tools/themes/output_metrics_reference.py`.

### 3.2 Mức nhiễu (`edp-analyze::noise_sigma`)
Ước lượng độ lệch chuẩn nhiễu của luma tuyến tính **sau khi nhân 2^EV chuẩn hóa** bằng phương pháp Immerkær (1996, "Fast Noise Variance Estimation", tích chập với mặt nạ Laplace 3×3 `[1 −2 1; −2 4 −2; 1 −2 1]`, `σ = sqrt(π/2) · Σ|I*N| / (6 (W−2)(H−2))`) trên ảnh thu về cạnh dài 1024 px, chỉ tính các điểm có gradient nhỏ (bỏ 10% điểm có `|I*N|` lớn nhất để bớt ảnh hưởng của cạnh). Trả `σ` (thang luma tuyến tính 0..1). Có bản tham chiếu numpy.

### 3.3 Mục `target` trong `theme.json` (chủ đề `version` 4)
```json
"target": {
  "l_median": [lo, hi],
  "l_spread": [lo, hi],
  "chroma_mean": [lo, hi],
  "warmth": [lo, hi],
  "clip_hi_max": 0.01,
  "noise": { "sigma_lo": s0, "sigma_hi": s1, "denoise_luma_max": 40, "denoise_chroma_max": 50, "sharpen_min": 25 }
}
```
Mọi trường tùy chọn; chủ đề không có `target` thì không đổi gì (giống từng bit như trước). Giá trị khoảng **lấy từ số đo** (mục 4), không đặt tay. Chủ đề cá nhân (GĐ1d7a) chưa có `target` ở lát này (ghi ở mục 7).

### 3.4 Vòng thích ứng (`edp-theme::adapt`)
Chữ ký: `adapt(result: &mut ThemeResult, theme: &Theme, img: &ImageBuf, masks: Option<&SubjectMasks>, render: impl FnMut(&Recipe, &LayerMasks) -> Result<ImageBuf, String>) -> AdaptReport`. `edp-theme` vẫn CPU thuần, không phụ thuộc engine: nơi gọi truyền hàm render (mẫu tiêm hàm như `auto_edit_with_subject`).

Trình tự:
1. **Nhiễu** (một lần, trước vòng): nếu có `target.noise`: `σ = noise_sigma(img, base.exposure)`; `t = clamp((σ − s0)/(s1 − s0), 0, 1)`; `denoise.luma = max(theme, lerp(theme, denoise_luma_max, t))`, tương tự chroma; `sharpen.amount = min(theme, lerp(theme, sharpen_min, t))`.
2. **Vòng** (tối đa 3): render (hàm của nơi gọi), đo `output_metrics`. Nếu mọi số đo trong khoảng (hoặc không có đích) thì dừng. Ngược lại chỉnh **đồng thời**:
   - **Phơi sáng** (`base.exposure`): `clip_hi > clip_hi_max` → giảm, **nhưng chỉ rút lại phần chính vòng này đã nâng** (tổng ΔEV không xuống dưới 0; cháy có sẵn từ chuẩn hóa GĐ2a/GĐ2f, vốn cho phép tới 15% điểm chạm trần để giữ chủ thể ngược sáng, không bị hạ thêm; điều chỉnh của trợ lý khi rà mã Task 2); ngược lại `l_median < lo` → tăng tới giữa khoảng, ước lượng `ΔEV = 3·log2(đích/L)` (L của Oklab xấp xỉ căn bậc ba của độ sáng). **Không bao giờ giảm phơi sáng chỉ vì `l_median > hi`** (giữ quyết định r1 của GĐ2a: ảnh sáng chưa cháy, ví dụ nền trắng, không bị kéo về xám). Mỗi vòng |ΔEV| ≤ 1, tổng ≤ 1,5. Sau khi đổi phơi sáng, **tính lại lớp da** (gọi lại bước `subject` với phơi sáng mới) để da vẫn về mức đích của chủ đề.
   - **Tương phản** (`tone.contrast`): ngoài khoảng `l_spread` → `Δ = k_c·(đích − spread)`; vòng sau dùng độ dốc đo được (secant); mỗi vòng |Δ| ≤ 20, tổng so với `base_recipe` ≤ 30.
   - **Độ rực** (`color.vibrance`, giữ da): ngoài khoảng `chroma_mean` → tương tự, |Δ| ≤ 20 mỗi vòng, tổng ≤ 30.
   - **Ấm lạnh** (`base.wb`): ngoài khoảng `warmth` → dịch mired `Δm = −k_w·(đích − warmth)` (giảm mired là ấm hơn), |Δm| ≤ 15 mỗi vòng, tổng ≤ 25; `as_shot` thì chuyển `manual` với kelvin tương ứng (6500 là không đổi, `edp-core` recipe.rs). `warmth = None` thì bỏ qua.
   Hằng số khởi đầu `k_c`, `k_w`, `k_v` lấy từ hiệu chuẩn (mục 4).
3. Kẹp bằng `Recipe::clamp_to_ranges`, `validate`. `AdaptReport`: số đo từng vòng, thay đổi đã áp, số đo nào vẫn ngoài khoảng (kèm lý do, ví dụ "đã chạm giới hạn tổng"), σ nhiễu và khử nhiễu đã đặt.

Tất định (render CPU tham chiếu tất định); không có `target` thì trả ngay, Recipe giống từng bit.

### 3.5 Render để đo (`edp-engine::reference::render_for_measure`)
Render đầy đủ Recipe **trừ chi tiết** (khử nhiễu, clarity, sharpen đặt 0: không đổi đáng kể các số đo toàn ảnh, và là phần chậm nhất theo S-9) trên ảnh thu về **cạnh dài 512 px**, đích sRGB, có lớp vùng (mặt nạ). Một hàm dùng chung cho `edp-api`, `edp-auto`, công cụ hiệu chuẩn.

### 3.6 Nơi gọi
- `edp-api` job `auto_edit` (autoedit.rs): sau `auto_edit_with_subject` gọi `adapt`; báo cáo job thêm mục `adapt`.
- `edp-api` xem trước chủ đề (preview.rs `theme_result`): gọi `adapt` trên proxy để thẻ chủ đề khớp kết quả áp thật. Khóa đệm đã theo `version` chủ đề nên tự làm mới.
- `edp-auto` đường auto-edit (`edp-auto <RAW> --theme`): gọi `adapt`; thêm cờ `--no-adapt`; `report.json` có `adapt`.
- Giao diện: không đổi ở lát này (GĐ1d19 hiện "đã làm gì" trong danh sách lô).

## 4. Hiệu chuẩn bằng số đo (không đặt tay)
Bộ ảnh: 42 RAW của các giai đoạn trước (5 trong `manifest.csv` và 37 ảnh bổ sung `x01`…`x37`, ánh xạ ở `target/review/g2d/ext/mapping.csv`), giải mã một lần (mặc định `Rebuild(7)`), thu về cạnh dài 1024 px, lưu ở `target/review/g1d17/cal/` (không vào kho).
1. Chạy 5 chủ đề **hiện tại** (version 3) trên 42 ảnh, đo `output_metrics` của ảnh kết quả, và `noise_sigma`.
2. Chia ảnh thành **nửa hiệu chuẩn** (mã thứ tự lẻ) và **nửa kiểm** (chẵn). Khoảng đích mỗi chủ đề, mỗi số đo = **[P25, P75] trên nửa hiệu chuẩn** (look trung tâm mà chủ dự án đã duyệt ở GĐ2b–GĐ2g; ảnh lệch xa bị kéo về). `clip_hi_max` = P75 của `clip_hi` trên nửa hiệu chuẩn, không dưới 0,005. Ngưỡng nhiễu `s0`, `s1` = P50 và P90 của σ (chung cho 5 chủ đề).
3. Hằng số `k_c`, `k_v`, `k_w`: đo độ dốc bằng sai phân (render lại với contrast +10, vibrance +10, −10 mired) trên nửa hiệu chuẩn, lấy trung vị.

## 5. Tiêu chí
1. `output_metrics` và `noise_sigma` khớp numpy độc lập (chênh ≤ 1e-6 tương đối trên 6 ảnh `target/review/e1` và ảnh tổng hợp).
2. Test đơn vị `adapt`: hàm render giả (độ sáng theo EV đã biết) hội tụ trong 3 vòng; không có `target` thì Recipe giống từng bit; ảnh sáng không cháy (`l_median > hi`, `clip_hi` thấp) **không** bị giảm phơi sáng; ảnh cháy bị giảm; giới hạn tổng được tôn trọng; tất định.
3. Trên **nửa kiểm** (21 ảnh × 5 chủ đề): tỷ lệ cặp (ảnh, chủ đề) có **mọi** số đo trong khoảng tăng so với version 3, và độ phân tán (IQR) của `l_median`, `l_spread`, `chroma_mean` giữa các ảnh giảm; ghi số trước/sau (không đặt ngưỡng cứng trước vì đây là lần đo đầu; nếu không tăng thì `FAIL` và không đổi chủ đề).
4. AC-FR-010-03: một cặp ảnh tối và sáng, một cặp ám ấm và ám lạnh cùng chủ đề: Recipe khác nhau và số đo kết quả trong khoảng (hoặc ghi lý do khi chạm giới hạn).
5. Trợ lý xem bảng so sánh trước/sau (ít nhất 12 ảnh × 5 chủ đề, gồm 4 ảnh có vấn đề cũ `x04`, `x07`, `x13`, `x30`, `nef`) bằng mắt và ghi nhận xét; không thay duyệt của chủ dự án.
6. Hồi quy: `cargo test -p edp-analyze -p edp-theme`, `edp-api --test previews` và test auto-edit, `edp-auto` (auto và render) đạt; Playwright thật (Chrome) bài d6b (chọn chủ đề, xem trước) và d6c1 đạt.
7. Thời gian thêm mỗi ảnh (job auto-edit, bản release): đo và ghi (dự kiến vài giây; không chặn).
8. Chủ dự án duyệt bằng mắt (`PENDING_OWNER`).

## 6. Không làm ở lát này
Đích theo vùng (da, nền) ngoài lớp da hiện có; nhận dạng cảnh (đêm, ngược sáng) để đổi khoảng đích (cần mô hình thị giác: spike S-16, GĐ1d18); chủ đề cá nhân có `target` (đề xuất: lấy số đo ảnh gốc khi lưu chủ đề); giao diện chỉnh khoảng đích.

## 7. Rủi ro và giới hạn
- Khoảng đích từ 21 ảnh, đa số chân dung: có thể kéo ảnh có ý đồ tối (low-key) sáng lên. Giảm: không bao giờ hạ ảnh sáng; khoảng là [P25, P75] chứ không phải một điểm; giới hạn tổng ΔEV 1,5.
- Số đo trên ảnh 512 px không chi tiết: lệch nhỏ so với ảnh cuối (khử nhiễu, làm nét đổi rất ít các trung bình toàn ảnh).
- Thời gian: thêm tối đa 4 lần render 512 px mỗi ảnh.
- Hằng số và cách đo là đề xuất của trợ lý, hiệu chuẩn trên dữ liệu.
