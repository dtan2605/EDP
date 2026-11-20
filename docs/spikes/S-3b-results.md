# S-3b — Kết quả: các biến thể Linear DNG trong Affinity 3.3.3

Ngày chạy: 2026-11-15. Phiên bản Affinity: **3.3.3** (chủ dự án). Người xuất file: chủ dự án; so sánh: mô hình chính (`spikes/s3_linear_dng/compare_s3b.py`, bảng 24 màu tổng hợp 600×400 như S-3, ngưỡng ΔE2000 < 1 theo `color-pipeline.md` mục 8). Quy trình: [S-3b-huong-dan-thu-affinity.md](S-3b-huong-dan-thu-affinity.md). Mã tạo tệp: `spikes/s3_linear_dng/make_s3b.py` (mã ném đi). Tệp: `spikes/out/s3b/`.

**Verdict: FAIL.** Không biến thể nào đạt ΔE2000 tối đa < 1, kể cả khi tắt "Tone Curve" ở tab Basic (tốt nhất 7,14).

## Số đo (TIFF 16-bit sRGB xuất từ Affinity, không đổi kích thước)

| Tệp | Khác biệt của DNG | Tone Curve | ΔE2000 max | mean | Ô ≥ 1 |
|---|---|---|---|---|---|
| `s3b_00_control` (TIFF sRGB) | đối chứng | không áp dụng | 0,0010 | 0,0004 | không (chuỗi xuất đúng) |
| `s3b_01_ref_a` | DNG cũ: sRGB tuyến tính 16-bit, `ColorMatrix1` | mặc định (bật) | 16,91 | 11,61 | 22 ô |
| `s3b_02_forwardmatrix` | thêm `ForwardMatrix1` | bật | 16,91 | 11,61 | 22 ô |
| `s3b_03_prophoto16` | dữ liệu ProPhoto tuyến tính 16-bit | bật | 16,88 | 11,46 | 22 ô |
| `s3b_04_float32_srgb` | số thực 32-bit | bật | 16,91 | 11,61 | 22 ô |
| `s3b_05_float32_prophoto` | ProPhoto, số thực 32-bit | bật | 16,87 | 11,46 | 22 ô |
| `s3b_03_lan2_tatTC` | ProPhoto 16-bit | **tắt** | **7,14** | **0,522** | 2 ô: 8 (xanh dương), 11 (vàng) |
| `s3b_05_lan2_tatTC` | ProPhoto float 32 | tắt | 7,14 | 0,522 | 2 ô: 8, 11 |
| (S-3) `dng_a_no_tonecurve` | DNG cũ | tắt | 7,16 | 0,585 | 4 ô: 8, 9, 10, 11 |

## Điều quan sát được

1. **Tone Curve mặc định của Affinity là nguyên nhân gần như toàn bộ độ lệch** (16,9 xuống 7,1 khi tắt). **Cách khai báo trong tệp không đổi được điều đó:** `ForwardMatrix1` cho kết quả giống hệt `ColorMatrix1` từng pixel (`s3b_01` và `s3b_02` cùng 16,9118 và 11,6129); số thực 32-bit gần như không khác 16-bit (chênh dưới 0,01); ProPhoto chỉ nhích nhẹ (mean 11,46 so với 11,61). Đã loại các giả thuyết "Affinity xử lý `ColorMatrix1` khác dự kiến" và "độ chính xác 16-bit" của S-3.
2. **Khi tắt Tone Curve, không gian ProPhoto sửa được một phần:** ô cyan (9) từ ΔE 1,006 xuống 0,697, ô magenta (10) từ 2,160 xuống 0,131, ô đỏ (6) từ 0,594 xuống 0,155; số ô dưới 1 từ 20 lên **22 trong 24**; mean 0,585 xuống 0,522. Giả thuyết "cắt giá trị âm ở không gian camera sát biên" đúng một phần.
3. **Hai ô vẫn lệch và không đổi theo biến thể:** ô xanh dương (0; 0; 0,9) ra (0,195; 0,194; 0,728), ΔE 7,14; ô vàng (0,9; 0,9; 0) ra (0,896; 0,893; 0,190), ΔE 1,69. Cả hai có một kênh bị nâng khoảng 0,19 (mã hóa sRGB) và đều liên quan kênh xanh dương; không đổi giữa 16-bit và số thực 32-bit, không đổi giữa hai không gian camera đã thử. **Nguyên nhân phần này chưa xác định** (khả năng chưa kiểm: cách Affinity chuyển từ không gian Develop sang sRGB cho màu rất bão hòa ở cạnh xanh dương, như đã thấy ở `.cube` của GĐ1d2 và gamut mapping của engine).
4. Ô xám và 12 ô màu vừa (12 đến 23) khớp tốt khi tắt Tone Curve: ΔE tối đa 0,43 đến 0,44 ở bản ProPhoto.
5. LibRaw (qua `edp-raw-cli`) đọc được cả 5 DNG, kể cả hai tệp số thực 32-bit, không báo lỗi; ΔE2000 so với bảng màu 2,7 đến 2,8 tối đa (LibRaw chuẩn hóa ma trận theo D65, không phải bản tham chiếu chính xác nên chỉ dùng để xác nhận tệp đọc được).

## Giới hạn của kết luận

- Chỉ Affinity 3.3.3, bảng màu tổng hợp (không phải ảnh thật). Photoshop và ACR không thử (DEC-030).
- Hai biến thể không gian camera (sRGB, ProPhoto); chưa thử Rec.2020 hay không gian khác, chưa thử các tệp có `ProfileLookTable`, `DefaultBlackRender` hoặc thẻ camera khác, chưa thử phiên bản DNG khác 1.4.
- Chưa chạy trình xác thực DNG của Adobe (không có trong máy); tệp chỉ qua LibRaw.
- Việc tắt "Tone Curve" là thao tác thủ công mỗi lần mở trong Affinity; chưa tìm cách làm mặc định (có thể có tùy chọn ở Develop Assistant, chưa kiểm).

## Hệ quả theo tài liệu

- S-3 và S-3b đều `FAIL`: **AC-FR-028-02 áp dụng** ("Given spike không đạt, when người dùng mở hộp thoại xuất, then tùy chọn Linear DNG không xuất hiện"); FR-028 viết có điều kiện nên **không cần Change Request** chỉ để không làm. TIFF 16-bit (và PNG-16) là đường chính xác duy nhất cho Affinity (DEC-008), `.cube` cho đường chỉnh sửa tiếp.
- Nếu sau này muốn làm Linear DNG: phải chấp nhận (a) bắt người dùng tắt Tone Curve mỗi lần, (b) ΔE tối đa 7,14 ở màu xanh dương bão hòa; khi đó AC-FR-028-01 phải sửa qua Change Request.
