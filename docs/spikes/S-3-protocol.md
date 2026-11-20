# S-3 — Quy trình thủ công với Affinity 3.3

Mục đích: đo xem Affinity 3.3 mở các tệp do hệ thống sinh ra có đúng màu không (test-plan.md mục 10, S-3). Đây là bước chỉ chủ dự án làm được. Ghi lại **đúng tên menu và tùy chọn thực tế** bạn dùng, vì plan không giả định giao diện của Affinity.

Tệp nằm trong `E:\Project\EDP\spikes\out\s3\` (do `make_files.py` sinh). Ảnh là bảng 24 màu tổng hợp, 600×400 px.

## A. Đối chứng (kiểm tra chuỗi đo)

Trước khi xuất lần đầu, tạo thư mục `spikes\out\s3\affinity_export` để lưu các tệp xuất ở các bước dưới.

1. Mở `chart_srgb16.tif` trong Affinity 3.3.
2. Xuất lại thành TIFF 16-bit, hồ sơ màu sRGB, **không đổi kích thước**. Lưu vào `spikes\out\s3\affinity_export\control.tif`.
3. Chạy (PowerShell, thư mục `spikes`):
   `.\.venv\Scripts\python.exe -m s3_linear_dng.compare_affinity --name control --file out\s3\affinity_export\control.tif`

Mục đích: nếu bước này lệch, nguyên nhân là cách xuất/hồ sơ màu, không phải DNG; sửa cách xuất trước khi đọc kết quả DNG.

## B. Linear DNG

Với từng tệp `chart_linear_A.dng` và `chart_linear_B_tonecurve.dng`:
1. Mở trong Affinity 3.3. Ghi lại: Affinity mở bằng giao diện nào (có phải giai đoạn "develop" cho RAW không), và các thiết lập mặc định hiển thị (đường cong tông, hồ sơ, phơi sáng, cân bằng trắng).
2. Không chỉnh gì thêm. Áp dụng/hoàn tất phần develop nếu cần, rồi xuất TIFF 16-bit sRGB không đổi kích thước vào `affinity_export\dng_a.tif` hoặc `dng_b.tif`.
3. Chạy `compare_affinity --name dng_a --file ...` hoặc `--name dng_b --file ...`.

## C. LUT (.cube)

1. Mở `chart_srgb16.tif`, thêm lớp điều chỉnh LUT trong Affinity 3.3 và nạp `identity_33.cube`. Xuất và chạy `--name cube_identity`.
2. Lặp lại với `warm_33.cube`, chạy `--name cube_warm`.
3. Ghi lại: Affinity có chấp nhận định dạng `.cube` 33³ không, có thông báo lỗi hay giới hạn nào không.

## D. Ghi lại

Điền vào `docs/spikes/S-3-results.md` (tạo mới): phiên bản Affinity chính xác (Trợ giúp, Giới thiệu), các thiết lập đã thấy, từng kết quả ΔE2000 in ra, ảnh chụp màn hình nếu muốn. Kết quả `docs/spikes/S-3.json` tự cập nhật sau mỗi lần chạy `compare_affinity`; verdict `PASS` chỉ khi đối chứng và ít nhất một bản DNG đều dưới ΔE2000 = 1.

Photoshop (ưu tiên thấp, DEC-030): chỉ thử nếu bạn cài được một bản; ghi kết quả vào `S-3-results.md`, không ảnh hưởng verdict.
