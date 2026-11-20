# Đặc tả color pipeline — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp. Mọi ngưỡng và lựa chọn ghi "Đề xuất" cần kiểm chứng ở GĐ0/GĐ1. Công thức shader cụ thể chưa được chốt ở tài liệu này; chúng được thiết kế và đối chiếu ở GĐ1 rồi bổ sung vào mục 5.

## 1. Nguyên tắc

1. Mọi biến đổi màu nằm trong `edp-engine`. Không crate nào khác tự chuyển màu.
2. Xử lý trong không gian **linear, scene-referred** cho các phép chỉnh theo ánh sáng (cân bằng trắng, phơi sáng), và trong không gian **perceptual** cho các phép chỉnh theo cảm nhận (contrast, HSL, grading). Ranh giới chuyển đổi nêu rõ ở mục 5.
3. Dữ liệu không bị cắt (clip) giữa các giai đoạn; chỉ cắt ở bước biến đổi đầu ra.
4. Cùng đầu vào, cùng Recipe thì cùng kết quả giữa native GPU, WASM/WebGPU và CPU fallback trong dung sai ở mục 8.

## 2. Working space

| Hạng mục | Lựa chọn (Đề xuất, ADR-005) |
|---|---|
| Primaries | Rec.2020, điểm trắng D65 |
| Truyền tải | Linear |
| Kiểu lưu | f16 trong bộ nhớ/đĩa; tính toán f32 trong shader khi cần độ chính xác |
| Lý do | Gam rộng đủ cho ảnh máy ảnh; không có primaries ảo như ProPhoto; LibRaw có thể xuất trực tiếp |

Điều cần kiểm chứng ở GĐ0: lỗi lượng tử hóa của f16 ở vùng tối sau các phép chỉnh mạnh (banding). Nếu không đạt, chuyển lưu f32 hoặc dùng f16 cho tile và f32 cho tích lũy.

## 3. Decode và demosaic

| Hạng mục | Quyết định |
|---|---|
| Thư viện | LibRaw |
| Demosaic mặc định | Do LibRaw cung cấp trong bản không GPL (ví dụ AHD, DHT; Fuji X-Trans dùng thuật toán X-Trans của LibRaw). Tên và chất lượng cần so sánh ở GĐ0 |
| Không dùng | Thuật toán demosaic nằm trong gói GPL3 của LibRaw, vì khóa giấy phép dự án |
| Đầu ra | Linear, camera → working space bằng ma trận từ metadata của LibRaw/DNG |
| Highlight | Đã cài ở GĐ1c2 (spec `docs/superpowers/specs/2026-11-12-edp-gd1c2-highlight-recovery-design.md`): chế độ rebuild n của LibRaw (mặc định n = 7, chủ dự án chọn) rồi chia lại hệ số `max ÷ min` của hệ số cân bằng trắng; giá trị ra có thể vượt 1,0 (trần = hệ số đó, ví dụ 1,763 ở EOS R6); chế độ `Clip` (kẹp ở 1,0) vẫn có |
| Black level, white level, vùng crop | Theo metadata LibRaw; không hardcode theo hãng |
| Hướng ảnh (orientation) | Áp một lần ở ingest, lưu ảnh linear đã xoay |

## 4. Màu của camera

Vấn đề: không có profile màu của Adobe, màu sau decode có thể khác Lightroom.

Phương án (Đề xuất):
1. **Mức 1 — ma trận tiêu chuẩn:** dùng ma trận màu camera→XYZ (D65) mà LibRaw cung cấp cho từng model.
2. **Mức 2 — hiệu chuẩn theo model:** chụp bảng màu (ví dụ 24-patch) dưới ánh sáng chuẩn, đo sai lệch sau Mức 1, tính ma trận 3×3 hiệu chỉnh cho model đó, lưu thành bảng tra theo `make+model`.
3. **Mức 3 — look table (tùy chọn):** bảng 3D nhỏ bù sai lệch còn lại, chỉ làm cho các model quan trọng nếu Mức 2 chưa đạt.

Tiêu chí chấp nhận (đã chốt, DEC-021, xem `docs/qa/test-plan.md`): sau hiệu chuẩn, ΔE2000 trung bình trên 24 patch không vượt 2 và 95% patch không vượt 4, so với giá trị tham chiếu của bảng màu (không so với Lightroom). Cần bảng màu chuẩn (ASM-010).

## 5. Các giai đoạn và công thức

Phần này mô tả cấu trúc. Công thức chi tiết cho từng slider được thiết kế ở GĐ1, đối chiếu bằng mắt và bằng số, rồi ghi vào bảng.

| Giai đoạn | Mô tả | Công thức |
|---|---|---|
| Cân bằng trắng | Nhân kênh trong camera RGB trước khi sang working space, hoặc chuyển thích ứng sắc độ (Bradford) trong working space | Chốt ở GĐ1 |
| Phơi sáng | Nhân `2^ev` trên linear | `rgb' = rgb · 2^ev` |
| Highlights/Shadows/Whites/Blacks | Đường cong theo độ sáng (luminance) tác động mềm, không làm lệch hue | Chốt ở GĐ1 |
| Contrast | Sigmoid hoặc đường cong S quanh điểm xám trung bình trong không gian perceptual | Chốt ở GĐ1 |
| Perceptual space | Đề xuất dùng Oklab/OkLCh cho HSL, vibrance, grading, vì hue ổn định hơn HSV/HSL trực tiếp | Chuyển đổi Oklab chuẩn |
| HSL 8 dải | Trọng số mềm theo hue (kernel trơn), tác động hue/sat/lum | Chốt ở GĐ1 |
| Vibrance | Tăng bão hòa tỷ lệ nghịch với bão hòa hiện có, giảm tác động quanh dải hue của da | Chốt ở GĐ1 |
| Color grading | Ba bánh xe có trọng số theo độ sáng, `blending/balance` điều khiển chồng lấn | Chốt ở GĐ1 |
| LUT | Chuyển sang display-referred sRGB-encoded, áp LUT tetrahedral, chuyển về | Nội suy tetrahedral chuẩn |

## 6. Biến đổi đầu ra

| Đích | Xử lý |
|---|---|
| sRGB / Display P3 / AdobeRGB | Gamut mapping, mã hóa truyền tải, nhúng ICC tương ứng |
| TIFF 16-bit (ProPhoto hoặc Rec.2020) | Nhúng ICC, không lượng tử hóa xuống 8-bit |
| 8-bit (JPEG/WebP/PNG-8) | Dither nhẹ trước lượng tử hóa để tránh banding |
| Linear DNG đã bake | Xem `docs/specs/export-spec.md` |

Gamut mapping khi ra ngoài gam đích: Đề xuất dùng cắt chroma giữ hue (không cắt từng kênh RGB) để tránh lệch hue. Tên thuật toán cụ thể chốt khi cài đặt.

Cập nhật 2026-11-13 theo GĐ1d1b (docs/gd1/GD1d1b-results.md): engine nhận `RenderOpts.output` (kiểu `OutputSpace` dùng chung, đích sRGB, Display P3, AdobeRGB, ProPhoto, Rec.2020). Gamut mapping Ottosson được tổng quát theo ma trận của đích, và ảnh được mã hóa theo đích trước khi ra. Recipe có LUT chạy trong miền sRGB mã hóa nên chỉ giữ gam sRGB ở mọi đích (mất màu ngoài gam sRGB khi có LUT). Hằng số của đích (primaries, điểm trắng, ma trận) lấy từ nguồn chính thức và đối chiếu độc lập với W3C CSS Color 4. Đường cong truyền của ProPhoto (gamma thuần 1,8) và Rec.2020 (hàm Rec.709 α = 1,09929682680944, β = 0,018053968510807) theo profile ICC của `moxcms`, khác W3C CSS Color 4 (ProPhoto có đoạn tuyến tính ở đáy 16/512; Rec.2020 gamma 2,4); file xuất mang đúng profile nhúng nên phần mềm đọc ICC giải mã nhất quán với engine.

## 7. Tự động chuẩn hóa (ảnh hưởng `edp-analyze`)

| Bước | Phương pháp (Đề xuất) | Ghi chú |
|---|---|---|
| Phơi sáng | Đã cài ở GĐ2a (`docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`, `edp-analyze`): đưa trung vị luma tuyến tính Rec.2020 của cả ảnh về `mid_gray_luma` (0,18) chỉ theo chiều **tăng sáng** (sửa đổi r1, mục 8 của spec: trung vị không hạ sáng; chỉ chống cháy mới hạ), kẹp trong ±2 EV (GĐ2f, 2026-11-14: trước đó ±4; `docs/superpowers/specs/2026-11-14-edp-gd2f-exposure-contrast-design.md`) | Chưa có vùng khuôn mặt (chưa có mask trong Rust): dùng cả ảnh; ảnh nền trắng giữ trắng ở phép thử JPG (RAW nền trắng thật chưa thử), xem `docs/gd2/GD2a-results.md` |
| WB | Bắt đầu từ `as_shot`; chỉ dùng `auto` khi ước lượng đủ tin cậy | Ước lượng kém thì quay về `as_shot`. Chủ đề đặt `normalize.wb: auto` (GĐ2c, `docs/gd2/GD2c-results.md`): `edp-analyze::estimate_wb` ước lượng từ điểm gần trung tính (chroma Oklab ≤ 0,02, không cháy, không quá tối); chỉ áp khi đủ điểm, độ lệch vượt vùng chết (10 mired hoặc tint 5) và kẹp ở mức trần (60 mired, tint 40); ngược lại giữ `as_shot`, ghi lý do trong kết quả áp chủ đề. |
| Chống cháy sáng | Đã cài ở GĐ2a: EV không vượt mức để tỷ lệ pixel có `max(R,G,B) × 2^EV > 1,0` quá 15% (GĐ2f; trước đó 5%) | Ngưỡng 5% do chủ dự án chốt bằng mắt trên 5 ảnh mẫu ở GĐ2a; đổi thành 15% ở GĐ2f sau khi xem biến thể E trên ảnh tương phản cao và ngược sáng; vùng sáng chạm trần được nén bằng luật tông `tame-bright-areas` và `tame-clipping` của chủ đề (`docs/gd2/GD2f-results.md`) |

## 8. Dung sai và kiểm chứng

| So sánh | Dung sai (Đề xuất) |
|---|---|
| Native GPU ↔ WASM/WebGPU | ΔE2000 tối đa nhỏ hơn 1 trên toàn ảnh chuẩn; sai khác từng kênh 8-bit tối đa 1 bậc |
| GPU ↔ CPU fallback (WARP, Microsoft Basic Render Driver, trên Windows; lavapipe nếu chạy Linux) | Như trên |
| Render nguyên ảnh ↔ theo tile | Giống từng bit hoặc trong dung sai trên |
| Bake .cube ↔ pipeline đầy đủ (chỉ phần toàn cục) | ΔE2000 tối đa nhỏ hơn 1 |

Các dung sai là điểm xuất phát; nếu GPU khác nhau cho kết quả lệch lớn hơn, phải điều tra nguyên nhân (thứ tự phép tính, `pow`/`exp` khác nhau, độ chính xác f16) thay vì nới dung sai.

## 9. Rủi ro riêng của color pipeline

1. Banding f16 (mục 2).
2. WebGPU và driver khác nhau cho kết quả hơi khác nhau (mục 8).
3. Hiệu chuẩn theo model tốn công; dùng thứ tự ưu tiên model phổ biến của người dùng (xem `docs/specs/raw-support-matrix.md`).
4. Gamut mapping cho màu rực làm đổi cảm nhận so với Lightroom/ACR; cần so sánh mắt trên ảnh mẫu.
