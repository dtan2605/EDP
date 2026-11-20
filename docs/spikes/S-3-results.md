# S-3 — Kết quả: Linear DNG và LUT trong Affinity 3.3

Ngày chạy: 2026-11-08. Phiên bản Affinity: **3.3.3** (chủ dự án báo). Người xuất file: chủ dự án; người chạy so sánh: mô hình chính (`compare_affinity`, bảng 24 màu tổng hợp 600×400, ngưỡng ΔE2000 < 1 theo `color-pipeline.md` mục 8). Dữ liệu thô: `S-3.json`.

**Verdict: FAIL** (theo quy tắc của `compare_affinity.py`: đối chứng đạt, cả hai DNG đều ≥ 1). Phạm vi của FAIL ở mục "Giới hạn" bên dưới.

## Số đo

| Tệp xuất từ Affinity | Đối chiếu với | ΔE2000 max | ΔE2000 mean | Đạt (< 1) |
|---|---|---|---|---|
| `control.tif` (từ `chart_srgb16.tif`) | bảng màu gốc | 0,00100 | 0,00041 | có |
| `dng_a.tif` (từ `chart_linear_A.dng`) | bảng màu gốc | 16,911 | 11,613 | không |
| `dng_b.tif` (từ `chart_linear_B_tonecurve.dng`) | bảng màu gốc | 16,911 | 11,613 | không |
| `lut_identity_33.cube.tiff` (LUT identity) | bảng màu gốc | 0,00100 | 0,00041 | có |
| `lut_warm_33.cube.tiff` (LUT warm) | bảng màu đã áp `warm_lut` bằng mã của spike | 0,00136 | 0,00065 | có |

## Điều quan sát được (từ chính các tệp xuất)

1. **Chuỗi đo hợp lệ:** đối chứng lệch 0,001, nên số đo ở các dòng khác không do cách xuất hay hồ sơ màu.
2. **`.cube` 33³ chạy đúng trong Affinity 3.3.3:** LUT identity không đổi gì (0,001); LUT warm cho trung bình kênh R tăng và B giảm (R 34 570, G 32 767, B 30 802 trên thang 16-bit, so với 32 767 của đối chứng) và khớp ảnh tham chiếu đã áp LUT trong 0,0014.
3. **DNG bị Affinity render khác hẳn bản bake:** ô xám 0,2 → 0,225; 0,4 → 0,568; 0,6 → 0,815; 0,8 → 0,943; các ô màu bão hòa bị đổi sắc và cắt ngưỡng (ví dụ ô (0,9; 0; 0) thành (1,0; 0,085; 0); ô (0; 0,9; 0) thành (0,656; 1,0; 0,287)). Các ô xám vẫn trung tính (R = G = B), nên không thấy lệch cân bằng trắng.
4. **`dng_a.tif` và `dng_b.tif` giống hệt nhau từng pixel** (`np.array_equal` đúng), dù tệp B có thẻ `ProfileToneCurve` (50940) và tệp A thì khác. Nghĩa là trong lần xuất này Affinity không phản ứng với khác biệt đó.

## Lần thử thứ hai: tắt "Tone Curve" ở tab Basic (2026-11-08)

Chủ dự án mở lại `chart_linear_A.dng` trong Affinity 3.3.3 Develop, **tắt mục "Tone Curve" của tab Basic**, xuất `dng_a_no_tonecurve.tif` (TIFF 16-bit, 600×400, cùng cách xuất như các tệp trước). Tính bằng đúng các hàm của `compare_affinity` (không ghi đè số `dng_a`):

| Tệp | ΔE2000 max | ΔE2000 mean | Ô ≥ 1 |
|---|---|---|---|
| `dng_a.tif` (mặc định, Tone Curve bật) | 16,911 | 11,613 | nhiều ô |
| `dng_a_no_tonecurve.tif` | **7,162** | **0,585** | 4 ô: 8, 9, 10, 11 |

- Ô xám khớp: 0,2 ra 0,2; 0,4 ra 0,4; 0,6 ra 0,601/0,6/0,6; 0,8 ra 0,8 (ΔE 0,001 đến 0,126). Các ô màu trung gian 12 đến 23 đều dưới 1 (danh sách ô ≥ 1 chỉ có 8, 9, 10, 11); ba ô đã in chi tiết (12, 16, 20) có ΔE 0,022, 0,012 và 0,013.
- Ô đỏ (0,9; 0; 0) ra (0,898; 0,024; 0,024), ΔE 0,594; ô xanh lá ra (0,021; 0,9; 0,022), ΔE 0,103.
- **Còn lệch:** ô xanh dương (0; 0; 0,9) ra (0,196; 0,196; 0,731), ΔE 7,162; ô 9, 10, 11 (cyan, magenta, vàng, đều có một kênh bằng 0) cũng ≥ 1. Đây là các màu bão hòa sát biên gam màu sRGB.
- Kết luận có bằng chứng: **Tone Curve mặc định bật trong Develop là nguyên nhân chính** của độ lệch lớn ở lần xuất đầu (max 16,9 và mean 11,6 giảm còn 7,16 và 0,585 khi tắt). Nguyên nhân phần còn lại (4 ô bão hòa sát biên) **chưa xác định**; các khả năng: cách Affinity xử lý `ColorMatrix1` và cắt giá trị âm, không gian làm việc của Develop khác sRGB khi xuất, hoặc cách DNG của spike khai báo ma trận. Không khả năng nào được kiểm chứng.
- Theo quy tắc `compare_affinity` (verdict chỉ xét `dng_a` và `dng_b`, ngưỡng max < 1) và theo `color-pipeline.md` mục 8 (ΔE2000 max < 1), kết quả này **vẫn chưa đạt**; verdict S-3 giữ **FAIL**. Lần thử này chưa làm cho tệp B (có `ProfileToneCurve`).

## Giới hạn của kết luận

- Đây là kết quả với thiết lập mặc định lúc chủ dự án mở DNG. Chủ dự án báo Affinity mở DNG ở **giao diện Develop** và gửi một ảnh chụp màn hình (2026-11-08, `chart_linear_A.dng` ở 171%). Những gì đọc được từ ảnh chụp: thanh trên ghi "RAW ISO --- ƒ/0 0mm 0s"; ô "Output" là "RAW Layer (Embedded)"; dòng thông tin "600 × 400px, 0.24MP, RGBA/32 (HDR) - RAW" và "No Camera Data"; tab đang mở là "Tones" (các mục Selective Color, Color Balance, Black & White, Split Toning, Channel Inversion đều chưa bật); biểu đồ có Min 0, Max 1, Mean 172,33, Median 189; ảnh hiển thị đã sáng và bão hòa hơn bản gốc (ô xám thứ hai trông sáng hơn 0,2). Ảnh chụp thứ hai (cùng ngày; chủ dự án mô tả là trạng thái develop cơ bản): tab "Tones" mở mục "Curves" với ô chọn chưa bật và đường cong là đường chéo thẳng; bảng History chỉ có một dòng "Initial develop state" (chưa có chỉnh sửa nào); tiêu đề tệp là "chart_linear_A.dng @ 171%*". Nghĩa là đường cong của người dùng không được áp, và độ sáng/bão hòa tăng đã có ngay ở trạng thái khởi đầu của Develop. Ảnh chụp thứ ba (tab "Basic", `chart_linear_A.dng @ 163%`): mục "Exposure" có ô chọn **đã bật**, với Exposure 0, Blackpoint 0 %, Brightness 0 %; ngay bên dưới có mục **"Tone Curve" với ô chọn đã bật** (nội dung mục này không hiện trong ảnh chụp). Ghi nhận: ở trạng thái khởi đầu của Develop, mục Tone Curve của tab Basic đang bật. **Đây chỉ là một giả thuyết, chưa kiểm chứng:** Tone Curve mặc định có thể là nguồn của việc xám 0,4 thành 0,568 và màu bão hòa đổi sắc; kiểm bằng cách tắt mục này, xuất lại TIFF 16-bit sRGB (ví dụ `dng_a_no_tonecurve.tif`) rồi chạy `compare_affinity`. Chưa làm. Các thiết lập phơi sáng và cân bằng trắng khác ngoài ba thanh trên **chưa được chụp**, nên các thiết lập tông, hồ sơ, phơi sáng, cân bằng trắng mà `S-3-protocol.md` mục B yêu cầu vẫn chưa ghi được. **Nguyên nhân chưa được xác định.** Các khả năng còn mở: Affinity tự áp đường cong tông hoặc phơi sáng mặc định; Affinity xử lý `ColorMatrix1` khác dự kiến; Affinity bỏ qua `ProfileToneCurve`; hoặc DNG do spike viết có lỗi. Không khả năng nào được kiểm chứng.
- Hai tệp DNG của spike chưa từng được kiểm bằng trình xác thực DNG, nên chưa loại trừ lỗi ở phía tệp.
- Chỉ thử Affinity 3.3.3. Photoshop/ACR không thử (ưu tiên thấp, DEC-030).
- Bảng màu là tổng hợp, không phải ảnh thật.

## Hệ quả theo tài liệu

- `test-plan.md` mục 10: phương án dự phòng khi S-3 FAIL là "bỏ Linear DNG; TIFF 16-bit là chế độ chính xác duy nhất"; FR-028 đã được viết có điều kiện ("nếu giai đoạn 0 xác nhận phần mềm đích mở đúng"). Mọi thay đổi FR-028 vẫn qua Change Request, chưa tạo.
- Kết quả ủng hộ hướng dùng `.cube` cho đường "chỉnh sửa tiếp" trong Affinity: LUT được áp đúng.
