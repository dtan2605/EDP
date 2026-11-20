# GĐ1d1 — Hướng dẫn thử trong Affinity 3.3.3 (phép thử tiêu chí 6)

Dành cho chủ dự án. Chỉ bạn làm được bước này (cần Affinity thật). Làm giống cách S-3 (`docs/spikes/S-3-protocol.md`): mở tệp, xuất lại, rồi tôi so màu bằng số.

## 1. Mục đích

Trả lời bốn câu hỏi còn mở của (d1):

1. Affinity 3.3.3 có hiểu **profile ICC sRGB** do `edp-export` nhúng không (profile là ICC v4.3, dùng cho cả bốn định dạng)?
2. **TIFF 16-bit** (đường chính cho Affinity, DEC-008) có mở đúng màu không?
3. **TIFF nén (LZW, Deflate)** và **BigTIFF** (dạng tệp lớn, ở đây thử bằng một tệp nhỏ) có mở được không? Kết quả quyết định có đổi mặc định "không nén" hay không.
4. **PNG 8 và 16-bit, JPEG, WebP** có mở đúng màu không?

## 2. Tệp cần thử

Thư mục `E:\Project\EDP\target\review\d1\affinity` (do tôi sinh bằng mã cuối của (d1)). Ảnh là **bảng 24 màu tổng hợp 600×400**, đúng ảnh dùng ở S-3 (không phải ảnh của bạn hay ảnh có người).

| Tệp | Nội dung | Bắt buộc |
|---|---|---|
| `tiff_none.tif` | TIFF 16-bit không nén | có |
| `tiff_lzw.tif` | TIFF 16-bit nén LZW | có |
| `tiff_deflate.tif` | TIFF 16-bit nén Deflate | có |
| `tiff_big.tif` | TIFF 16-bit không nén, ghi dạng BigTIFF | có |
| `png8.png` | PNG 8-bit | có |
| `png16.png` | PNG 16-bit | có |
| `jpeg444.jpg` | JPEG chất lượng 92, 4:4:4, progressive | có |
| `webp.webp` | WebP lossy chất lượng 90 | có |
| `jpeg420.jpg` | JPEG 4:2:0 | tùy chọn |
| `tiff_nogps.tif` | TIFF không có GPS | tùy chọn |

Tệp `source.f32`, `source.json`, `meta.json` trong thư mục là dữ liệu nguồn cho script, không mở trong Affinity.

## 3. Cách làm

1. Tạo thư mục `E:\Project\EDP\spikes\out\d1\affinity_export` để lưu các tệp xuất.
2. Với **từng tệp** ở bảng trên: mở trong Affinity 3.3.3, rồi **xuất thành TIFF 16-bit, hồ sơ màu sRGB, không đổi kích thước** (đúng như bước đối chứng của S-3), lưu vào `affinity_export` với **tên tệp gốc nhưng đuôi `.tif`**. Ví dụ `png8.png` thành `png8.tif`, `jpeg444.jpg` thành `jpeg444.tif`, `webp.webp` thành `webp.tif`, `tiff_none.tif` thành `tiff_none.tif`. Đừng ghi đè tệp trong thư mục `target\review\d1\affinity`.
3. Ghi lại khi làm (một dòng cho mỗi điều gặp):
   - tệp nào **không mở được** hoặc báo lỗi (đặc biệt `tiff_lzw`, `tiff_deflate`, `tiff_big`, `webp`);
   - Affinity có **hỏi hoặc báo về hồ sơ màu** khi mở không (ví dụ "hồ sơ nhúng khác hồ sơ tài liệu", đề nghị chuyển đổi hay gán), và bạn chọn gì;
   - **tên menu và tùy chọn thực tế** bạn dùng để xuất (như ở S-3).
4. Xong thì báo tôi ("xong" cùng các ghi chú trên). Tôi chạy `tools/export/affinity_compare.py` để so ΔE2000.

## 4. Cách tôi đọc kết quả

Với mỗi tệp tôi in hai số ΔE2000 (từng pixel; tối đa, trung bình, phân vị 99, số pixel từ 1 trở lên):

- **so với nguồn:** so với bảng màu gốc; JPEG và WebP có thêm sai số nén của chính định dạng;
- **so với bản giải mã tệp:** so với tệp thử được giải mã độc lập; số này chỉ đo cách Affinity xử lý profile và định dạng, không lẫn sai số nén.

Ngưỡng tham chiếu: ΔE2000 tối đa nhỏ hơn 1 (`color-pipeline.md` mục 8); bước đối chứng của S-3 cho 0,001. Cách hiểu:

| Kết quả | Ý nghĩa |
|---|---|
| `tiff_none` và `png16` gần 0 (dưới 1) | Affinity hiểu ICC v4 và TIFF/PNG 16-bit: đường chính hoạt động |
| `tiff_none` lệch rõ | ICC v4 chưa được hiểu hoặc xử lý khác sRGB: cần đổi profile (spec mục 5 điểm 1) |
| `tiff_lzw` hoặc `tiff_deflate` không mở hoặc lệch | giữ "không nén" làm mặc định và ghi giới hạn |
| `tiff_big` không mở | ghi giới hạn (BigTIFF thật chỉ cần từ 4 GiB, ảnh của dự án không tới) |
| `jpeg444`, `webp` gần nguồn (sai số nén nhỏ) và gần bản giải mã (gần 0) | đạt |

## 5. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| mọi tệp bắt buộc mở và màu đạt | Task 4: ghi kết quả vào tài liệu, cập nhật `export-spec.md` và `architecture.md`, đóng (d1) |
| ICC v4 bị hiểu sai | sửa profile (ICC v2 tự dựng hoặc profile khác phải kiểm giấy phép), sinh lại bộ tệp, bạn thử lại |
| tệp nén hoặc BigTIFF không mở | ghi vào kết quả, mặc định vẫn không nén; (d1) đóng với giới hạn đã khai báo |
