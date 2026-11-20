# S-3b — Hướng dẫn thử Linear DNG trong Affinity 3.3.3 (việc chỉ chủ dự án làm được)

Mục đích: tìm nguyên nhân Affinity lệch màu khi mở Linear DNG (kết quả S-3: tối đa ΔE2000 16,9; tắt Tone Curve còn 7,16 với 4 ô bão hòa sát biên gam) và xem biến thể nào của tệp DNG đạt ΔE2000 tối đa < 1. Tệp nằm trong `E:\Project\EDP\spikes\out\s3b\` (do `make_s3b.py` sinh). Ảnh là bảng 24 màu tổng hợp 600×400 px, giống S-3.

Trước khi bắt đầu, tạo thư mục `spikes\out\s3b\affinity_export`.

## Tệp và ý nghĩa

| Tệp | Khác biệt |
|---|---|
| `s3b_00_control_srgb16.tif` | đối chứng (TIFF 16-bit sRGB), kiểm chuỗi xuất của Affinity |
| `s3b_01_ref_a.dng` | DNG cũ của S-3 (sRGB tuyến tính 16-bit, `ColorMatrix1`) |
| `s3b_02_forwardmatrix.dng` | như 01, thêm `ForwardMatrix1` |
| `s3b_03_prophoto16.dng` | dữ liệu ProPhoto tuyến tính 16-bit (màu bão hòa của sRGB nằm xa biên gam hơn) |
| `s3b_04_float32_srgb.dng` | như 01 nhưng số thực 32-bit |
| `s3b_05_float32_prophoto.dng` | như 03 nhưng số thực 32-bit |

Tất cả 5 DNG đã đọc được bằng LibRaw (chạy bằng `edp-raw-cli`, kể cả hai tệp float 32), không báo lỗi. LibRaw không phải bản tham chiếu màu chính xác nên đây chỉ xác nhận tệp đọc được.

## Lượt 1 (làm trước, không chỉnh gì)

1. **Đối chứng:** mở `s3b_00_control_srgb16.tif` trong Affinity, xuất lại thành TIFF 16-bit, hồ sơ màu sRGB, **không đổi kích thước**, lưu `spikes\out\s3b\affinity_export\s3b_00_control.tif`.
2. **Với từng tệp `s3b_01` đến `s3b_05`:** mở trong Affinity (sẽ vào giao diện Develop như lần S-3). **Không chỉnh gì**, hoàn tất phần Develop nếu cần, xuất TIFF 16-bit sRGB không đổi kích thước vào `spikes\out\s3b\affinity_export\s3b_0N_lan1.tif` (N là số của tệp, ví dụ `s3b_03_lan1.tif`).
3. Nói với tôi khi xong (hoặc tôi tự chạy so sánh): `.\.venv\Scripts\python.exe -X utf8 -m s3_linear_dng.compare_s3b` ở thư mục `spikes`.

## Lượt 2 (chỉ khi lượt 1 chưa có tệp nào đạt)

Tôi sẽ chỉ định 2 tệp tốt nhất của lượt 1. Với mỗi tệp: mở, **tắt mục "Tone Curve" ở tab Basic** (như lần S-3), xuất TIFF 16-bit sRGB vào `s3b_0N_lan2_tatTC.tif`.

## Ghi lại

Nếu thấy khác lần S-3 (ví dụ Affinity hỏi gì khi mở, hoặc hiển thị "Camera Data" khác nhau giữa các tệp), chụp màn hình hoặc ghi lại. Không cần chụp nếu giống lần trước.
