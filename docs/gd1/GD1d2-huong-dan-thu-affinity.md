# GĐ1d2 — Hướng dẫn thử trong Affinity 3.3.3 (phép thử tiêu chí 7: `.cube` có chạy đúng trong Affinity không)

Dành cho chủ dự án. Chỉ bạn làm được bước này (cần Affinity thật). Cách làm giống (d1) và (d1b): mở tệp, xuất lại, rồi tôi so màu bằng số.

## 1. Mục đích

`edp-auto --cube` xuất mỗi ảnh thành hai tệp đi cặp: **ảnh nền** `.base.tif` (TIFF 16-bit sRGB, chỉ phơi sáng và cân bằng trắng) và **LUT** `.cube` (phần "look": tông, màu, gamut mapping, bake bằng chính engine). Phép thử này trả lời:

1. Affinity 3.3.3 có **nạp được `.cube` 33³** (do hệ thống ghi) vào một lớp LUT không?
2. Kết quả Affinity tính (ảnh nền + LUT) có **giống** kết quả của phép áp LUT chuẩn (tôi tính độc lập bằng Python) không? Nếu giống, người dùng chỉnh tiếp trong Affinity sẽ thấy đúng "look" của hệ thống.

Ảnh thử là **ảnh RAW của chính bạn** trong bộ mẫu (đã xử lý trên máy, không gửi đi đâu). Tôi chỉ đọc số, không mở ảnh.

## 2. Tệp cần thử

Thư mục `E:\Project\EDP\target\review\g1d2\affinity`. Có hai ca (làm ca 1 trước; ca 2 là tùy chọn, cho thấy giới hạn ở ảnh có vùng sáng bị kẹp):

| Ca | Ảnh nền | LUT | Ghi chú |
|---|---|---|---|
| 1 | `cr2.neutral-muse.base.tif` | `cr2.neutral-muse.cube` | không có điểm bị kẹp (0%) |
| 2 (tùy chọn) | `r6.neutral-muse.base.tif` | `r6.neutral-muse.cube` | khoảng 20,8% điểm bị kẹp (vùng sáng) |

Tệp `*.ref.tif` là kết quả pipeline đầy đủ của hệ thống để **tôi** đối chiếu; bạn không cần mở.

## 3. Cách làm (với từng ca)

1. Tạo thư mục `E:\Project\EDP\spikes\out\g1d2\affinity_export`.
2. Mở `<ca>.base.tif` trong Affinity 3.3.3. Nếu Affinity hỏi về hồ sơ màu thì **giữ hồ sơ nhúng** (sRGB); không hỏi thì để mặc định.
3. Thêm một **lớp LUT** (Adjustment → LUT, hoặc tên tương đương trong bản 3.3.3 của bạn) và **nạp `<ca>.cube`** làm LUT. Không thêm lớp nào khác, không chỉnh gì thêm. Nếu có tùy chọn nội suy hay "giới hạn dải" thì để mặc định.
4. **Xuất thành TIFF 16-bit, hồ sơ màu sRGB, không đổi kích thước**, lưu vào `affinity_export` với tên `<ca>.affinity.tif` (ví dụ `cr2.neutral-muse.affinity.tif`).
5. Ghi lại (một dòng cho mỗi điều gặp):
   - `.cube` có **nạp được** không, có cảnh báo hay lỗi gì không;
   - Affinity có hỏi hoặc báo về hồ sơ màu khi mở `.base.tif` không, bạn chọn gì;
   - **tên menu và tùy chọn thực tế** bạn dùng (lớp LUT nằm ở đâu, bạn chọn gì để xuất);
   - nếu bạn nhìn thấy ảnh sau khi thêm LUT khác rõ với ảnh nền: ghi một câu cảm nhận (không bắt buộc).
6. Xong thì báo tôi ("xong" cùng các ghi chú trên). Tôi chạy `tools/export/verify_cube.py --affinity ...` để so ΔE2000.

## 4. Cách tôi đọc kết quả

Với mỗi ca tôi so tệp Affinity xuất với: (a) Python áp cùng `.cube` lên cùng `.base.tif` (tetrahedral và tam tuyến), (b) `ref.tif` của hệ thống (chỉ báo). Chia theo điểm **không bị kẹp** và **bị kẹp** (kênh lớn nhất của ảnh nền ≥ 0,999).

Tiêu chí 7 `PASS` khi, ở điểm không bị kẹp, Affinity so với Python (tetrahedral) có **ΔE2000 trung bình < 0,25 và p99 < 1** (cùng ngưỡng với tiêu chí 3; ngưỡng là đề xuất của trợ lý).

| Kết quả | Ý nghĩa |
|---|---|
| Đạt ở cả hai ca (hoặc ca 1) | Affinity nạp và áp đúng `.cube` của hệ thống; luồng "ảnh nền + LUT" dùng được |
| Lệch đều khắp ảnh (trung bình cao) | Affinity hiểu `.cube` khác (ví dụ khác nội suy hoặc dải vào/ra); tôi tìm hiểu nguyên nhân và ghi giới hạn trước khi đóng |
| Không nạp được | ghi vào kết quả; tiêu chí 7 `FAIL` hoặc `BLOCKED`; kiểm định dạng `.cube` trước khi kết luận |
| Chỉ ca 2 lệch ở vùng sáng | đúng như giới hạn đã khai báo (vùng bị kẹp), không tính là lỗi của LUT |

## 5. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Đạt | ghi vào `GD1d2-results.md`, đóng GĐ1d2 (Task 6) |
| Lệch hoặc không nạp được | điều tra từng nguyên nhân (định dạng `.cube`, nội suy, dải) và báo bạn trước khi quyết định sửa hay khai báo giới hạn |
