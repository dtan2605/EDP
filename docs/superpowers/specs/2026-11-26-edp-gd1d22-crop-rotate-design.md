# GĐ1d22 — Cắt và xoay ảnh (crop, rotate, straighten): thiết kế

Ngày: 2026-11-26. Nguồn: CR-007 (SRC-024, DEC-042), FR-044 (v0.14 nháp). Chủ dự án (nguyên văn): "thêm tính năng crop ảnh và xoay độ, sắp xếp giao diện lại cho hợp lý". Chia hai lát: **d22a** (lõi Rust + áp ở xem trước và xuất) và **d22b** (thẻ Crop ở Editor).

## 1. Mô hình dữ liệu (`Recipe.geometry`, tùy chọn, mặc định vắng = không đổi)
```json
"geometry": { "rotate90": 0, "angle": 0.0, "crop": { "cx": 0.5, "cy": 0.5, "w": 1.0, "h": 1.0 } }
```
- `rotate90` ∈ {0, 1, 2, 3}: số bước xoay **theo chiều kim đồng hồ** 90° (ảnh "trực" sau bước này có kích thước `W'×H'` = `W×H` khi chẵn, `H×W` khi lẻ).
- `angle` ∈ [−45, +45] độ: **chỉnh nghiêng**: nội dung xoay quanh tâm ảnh `C = (W'/2, H'/2)`; dương là xoay theo chiều kim đồng hồ (trục y hướng xuống).
- `crop`: hình chữ nhật **song song trục** trong hệ tọa độ sau `rotate90`, chuẩn hóa theo `W'`, `H'`: tâm `(cx, cy)` và cỡ `(w, h)`, mỗi cạnh trong (0, 1]; vắng thì là toàn khung.
- Không đổi `Recipe.version` (trường tùy chọn); Recipe cũ đọc như cũ. Hợp lệ: `rotate90` nguyên 0..3, `angle` hữu hạn trong [−45, 45], `cx, cy, w, h` hữu hạn, `0 < w, h ≤ 1`, và **khung phải nằm trọn trong ảnh đã xoay nghiêng** (không có góc trống). `clamp_to_ranges` kẹp `angle` vào khoảng và **thu nhỏ khung về tâm (`fit_crop`) cho vừa** rồi dịch tâm để nằm trong ảnh; `validate` từ chối khung vẫn lòi ra ngoài.

## 2. Phép biến đổi (áp **sau khi render**, trên ảnh đã mã hóa, cuối pipeline)
Đầu ra có `ow = max(1, round(w·W'))`, `oh = max(1, round(h·H'))` điểm. Với điểm ra `(i, j)`, tâm ô `u = i + 0,5`, `v = j + 0,5`:
1. `P = (cx·W' + (u − ow/2), cy·H' + (v − oh/2))` (vị trí trong khung sau `rotate90`).
2. `S' = C + R(−θ)·(P − C)` với `R(θ) = [[cosθ, −sinθ], [sinθ, cosθ]]`, `θ = angle` đổi sang radian.
3. Đổi `S'` về tọa độ ảnh gốc `S` bằng phép ngược của `rotate90` (k bước theo chiều kim đồng hồ: `k=1`: `S = (S'.y, H − S'.x)`; `k=2`: `S = (W − S'.x, H − S'.y)`; `k=3`: `S = (W − S'.y, S'.x)`).
4. Lấy mẫu **Catmull-Rom (bicubic) tại `S − 0,5`** (tọa độ tâm ô → chỉ số), kẹp chỉ số ở biên, từng kênh, kẹp giá trị [0, 1].
**Đường nhanh (độ chính xác từng bit):** khi `angle == 0` thì không nội suy: gốc nguyên `x0 = round(cx·W' − ow/2)`, `y0 = round(cy·H' − oh/2)` (kẹp để khung nằm trong ảnh) và mỗi điểm ra là điểm nguyên của ảnh đã `rotate90` (sao chép). `rotate90` thuần là hoán vị điểm.
Bản tham chiếu độc lập: `tools/geometry/geometry_reference.py` (numpy); Rust khớp lệch tối đa ≤ 1e-6 (đường nội suy) và bằng nhau từng bit (đường nhanh).

## 3. Nơi áp dụng
- `edp-core::geometry`: `Geometry`, `Crop`, `validate`, `fit_crop`, `output_size`, `apply_geometry(&ImageBuf, &Geometry) -> ImageBuf` (CPU thuần, build được wasm32, không phụ thuộc mới).
- **Xem trước của máy chủ** (`edp-api/src/preview.rs` `render` cho `GET /v1/images/{id}/preview`): áp sau render nếu Recipe có `geometry` (không đệm sai: khóa đệm thêm băm của `geometry`). Ảnh "Trước" (`base=1`) mang theo `geometry` của Recipe đã lưu để so sánh cùng khung.
- **Xuất** (`edp-auto render`): áp sau render nguyên độ phân giải (và cho cả `.base.tif` của `.cube`); báo cáo `report.json` có `geometry` {output width, height}. Bộ nhớ: thêm một bộ đệm ảnh f32 (ảnh 51 MP khoảng 600 MB): ghi vào giới hạn.
- **Ảnh thu nhỏ** ở Thư viện: giữ như hiện tại (tạo ở nhập ảnh và auto-edit); không tạo lại khi lưu cắt (giới hạn ghi nhận).
- **Auto-edit và lô** giữ `geometry` (và `heal`) của Recipe đang có khi áp lại chủ đề: `edp-api` chép các trường "do người dùng đặt" từ revision gần nhất sang Recipe mới.
- **Editor (WASM)** **không** áp hình học: luôn hiển thị toàn khung; thẻ Crop phủ khung cắt và xoay nội dung bằng CSS; các thẻ khác hiện khung cắt mờ (viền + tối ngoài khung) để người dùng biết khung hiện có.

## 4. Giao diện (d22b): thẻ **Crop** (giữa Adjust và Regions)
- **Aspect:** Free, Original, 1:1, 4:5, 5:4, 3:2, 2:3, 16:9, 9:16 (chọn khóa tỷ lệ; nút hoán đổi dọc/ngang); mặc định Original.
- **Rotate:** nút xoay trái/phải 90°; **Straighten:** thanh −45…+45 (bước 0,1), ô nhập số, nhấp đúp về 0; có lưới 3×3 mờ khi kéo.
- Khung cắt: kéo thân để dời, kéo 8 tay nắm để đổi cỡ (giữ tỷ lệ nếu đã khóa), luôn **vừa vặn trong ảnh đã xoay** (dùng bản TS của `fit_crop`, có test đối chiếu với Rust); Esc hoàn tác cử chỉ đang kéo; bàn phím: mũi tên dời 1 điểm (Shift: 10), `[` `]` đổi nghiêng 0,1°.
- **Reset** (về toàn khung, 0°, `rotate90` 0), **Done** (thoát thẻ, lưu như mọi thao tác: một bước Undo cho một cử chỉ). Tất cả đi qua Recipe nên có lịch sử, tự lưu, Undo/Redo.
- Chú thích khi đang cắt: "Output 3200 × 4000 px".

## 5. Tiêu chí
1. `edp-core`: test đơn vị (hợp lệ/kẹp, `fit_crop`, `output_size`, hoán vị `rotate90` bằng nhau từng bit, đường nhanh = cắt nguyên), **Rust khớp numpy** (đường nội suy ≤ 1e-6) trên ≥ 6 bộ tham số (gồm nghiêng ±3°, ±30°, 45°, kết hợp `rotate90` 1 và 3, khung lệch tâm).
2. Xem trước và xuất: ảnh 6000×4000 với khung 4:5 và nghiêng 3° ra đúng kích thước tính trước (TIFF 16-bit, JPEG), `report.json` đúng; Recipe không có `geometry` cho kết quả giống từng byte như trước (hồi quy).
3. Auto-edit và lô giữ `geometry`.
4. Web: Vitest (tính khung vừa vặn khớp Rust qua fixtures, các điều khiển, Undo/Redo, i18n); Playwright thật (Chrome): đặt tỷ lệ 4:5, xoay 90° và nghiêng, tải lại giữ nguyên, Result hiện ảnh đã cắt, xuất JPEG đúng kích thước; axe 0 serious/critical ở thẻ Crop.
5. Chủ dự án duyệt bằng mắt (`PENDING_OWNER`).

## 6. Giới hạn và rủi ro
Nội suy ở không gian đã mã hóa (không tuyến tính hóa); Editor không xem trước chính xác từng điểm ảnh khi nghiêng (CSS xấp xỉ so với bicubic); ảnh thu nhỏ ở Thư viện không cập nhật theo cắt; không có lật gương (flip), không có cắt theo đường cong, không có xoay tự do quanh điểm khác tâm.

## 7. Điều chỉnh sau duyệt v0.14 (DEC-043, 2026-11-26)
Chủ dự án duyệt v0.14 và yêu cầu: (a) **ảnh xoay thật** khi chỉnh nghiêng trong Editor; (b) thêm tỷ lệ cắt cho story, bài đăng, hình nền máy tính, nền điện thoại; (c) giữ nguyên vầng sáng Dreamy.
- **Ảnh xoay thật ở thẻ Crop (d22c):** khi ở thẻ Crop, sân khấu có kích thước khung sau `rotate90` (`W'×H'`), **lớp ảnh** (canvas WebGPU và ảnh "Trước") được xoay bằng CSS `rotate(rotate90·90° + angle)` quanh tâm và **khung cắt là hình chữ nhật song song trục** vẽ trong hệ khung (đúng như công cụ cắt thông thường: ảnh xoay dưới khung cố định). Các lớp công cụ khác (vùng, cọ, núm hiệu ứng) vốn đã ẩn ở thẻ Crop nên không lệch tọa độ. Lớp ảnh **luôn bọc** canvas (không đổi cây phần tử khi đổi thẻ để không làm mất ngữ cảnh WebGPU). Ở các thẻ khác ảnh giữ nguyên hướng, khung hiện đa giác mờ như d22b.
- **Tỷ lệ** (bộ chọn có nhóm, nút đổi dọc/ngang giữ nguyên): Free, Original; **Social**: 1:1 (bài đăng vuông), 4:5 (bài đăng dọc Instagram/Facebook), 9:16 (Story/Reels Facebook, Instagram, TikTok), 1.91:1 (bài đăng ngang/liên kết); **Ảnh**: 3:2, 2:3, 4:3, 3:4, 5:4; **Màn hình và hình nền**: 16:9, 16:10, 21:9 (siêu rộng); **Nền điện thoại**: 9:16, 9:19.5 (iPhone đời mới), 9:20 (Android phổ biến).
- Tiêu chí: Vitest (tỷ lệ mới đặt đúng khung, hiển thị xoay đúng góc, `rotate90` lẻ đổi tỷ lệ sân khấu), Playwright thật: ở thẻ Crop kéo Straighten thì ảnh xoay (đọc `transform` của lớp ảnh), tỷ lệ story 9:16 cho ảnh xuất tỷ lệ 0,5625, tải lại giữ khung; axe 0 serious/critical; chủ dự án duyệt bằng mắt.
