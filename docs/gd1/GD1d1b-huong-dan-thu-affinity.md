# GĐ1d1b — Hướng dẫn thử trong Affinity 3.3.3 (phép thử tiêu chí 7: Affinity có hiểu profile ICC của từng không gian màu không)

Dành cho chủ dự án. Chỉ bạn làm được bước này (cần Affinity thật). Cách làm giống (d1): mở tệp, xuất lại, rồi tôi so màu bằng số.

## 1. Mục đích

Hệ thống đã xuất được TIFF 16-bit ở năm không gian màu (sRGB, Display P3, AdobeRGB, ProPhoto, Rec.2020), mỗi tệp nhúng đúng profile ICC của không gian đó. Phép thử này trả lời:

1. Affinity 3.3.3 có **hiểu profile ICC nhúng** (kể cả ICC v4.3 do `moxcms` tạo) và đổi sang sRGB đúng không, hay **bỏ qua profile** và coi giá trị tệp là sRGB?
2. Từ đó: khi bạn muốn tự chỉnh trong Affinity, nên để hệ thống xuất ở không gian nào (câu hỏi "đích mặc định cho Affinity" ở spec mục 5, quyết ở (d6)).

Ảnh là **bảng 24 màu tổng hợp 600×400** (đúng ảnh dùng ở S-3 và (d1)); không phải ảnh của bạn hay ảnh có người. Mọi màu của bảng nằm trong gam sRGB, nên nếu Affinity hiểu ICC thì cả năm tệp phải ra **cùng một màu** sau khi xuất sang sRGB; nếu bỏ qua ICC thì AdobeRGB, ProPhoto, Rec.2020 (và Display P3 ở mức nhẹ hơn) lệch rõ.

## 2. Tệp cần thử

Thư mục `E:\Project\EDP\target\review\d1b\chart`. Mở **năm tệp** sau (các tệp khác trong thư mục là PNG, không cần):

| Tệp | Không gian màu nhúng |
|---|---|
| `srgb_tiff16.tif` | sRGB (tệp đối chứng) |
| `display-p3_tiff16.tif` | Display P3 |
| `adobe-rgb_tiff16.tif` | AdobeRGB (1998) |
| `prophoto_tiff16.tif` | ProPhoto RGB |
| `rec2020_tiff16.tif` | Rec.2020 |

## 3. Cách làm

1. Tạo thư mục `E:\Project\EDP\spikes\out\d1b\affinity_export`.
2. Với **từng tệp**: mở trong Affinity 3.3.3, rồi **xuất thành TIFF 16-bit, hồ sơ màu sRGB, không đổi kích thước** (đúng như bước đối chứng của S-3 và (d1)), lưu vào `affinity_export` với **đúng tên tệp gốc** (`srgb_tiff16.tif`, `display-p3_tiff16.tif`, ...).
3. Khi làm, ghi lại (một dòng cho mỗi điều gặp):
   - Affinity có **hỏi hoặc báo về hồ sơ màu** khi mở từng tệp không (ví dụ "hồ sơ nhúng khác hồ sơ tài liệu", đề nghị chuyển đổi, gán hay giữ nguyên), và bạn chọn gì (**chọn "giữ/dùng hồ sơ nhúng" nếu có; nếu Affinity không hỏi gì thì cứ để mặc định**);
   - tệp nào **không mở được** hoặc báo lỗi;
   - Affinity hiển thị tên hồ sơ của tài liệu là gì sau khi mở từng tệp (nếu xem được ở thông tin tài liệu hoặc hộp thoại xuất);
   - **tên menu và tùy chọn thực tế** bạn dùng để xuất.
4. Xong thì báo tôi ("xong" cùng các ghi chú trên). Tôi chạy `tools/export/affinity_compare_spaces.py` để so ΔE2000.

## 4. Cách tôi đọc kết quả

Với mỗi không gian màu tôi in ba số ΔE2000 (từng pixel; tối đa, trung bình, phân vị 99):

- **Affinity so với bảng màu gốc:** gần 0 nghĩa là Affinity đưa màu về đúng sRGB;
- **Affinity so với bản sRGB đúng của (d1b):** so với tệp `srgb_tiff16.tif`;
- **nếu bỏ qua ICC:** số lệch sẽ có nếu Affinity coi giá trị thô của tệp là sRGB (đo sẵn từ tệp thử: Display P3 khoảng 4, AdobeRGB khoảng 7, ProPhoto khoảng 14, Rec.2020 khoảng 9 ở mức tối đa).

| Kết quả | Ý nghĩa |
|---|---|
| Cả năm tệp: "so với bảng màu gốc" dưới 1 | Affinity hiểu ICC (kể cả ICC v4.3); mọi không gian màu dùng được; có thể xuất ở không gian rộng khi chỉnh tay |
| `srgb` đạt nhưng AdobeRGB, ProPhoto, Rec.2020 gần số "nếu bỏ qua ICC" | Affinity **bỏ qua** ICC khi mở TIFF: chỉ nên xuất sRGB cho Affinity (hoặc gán hồ sơ thủ công khi mở) |
| Một vài tệp đạt, vài tệp lệch (ví dụ P3, AdobeRGB đạt, ProPhoto và Rec.2020 lệch) | Affinity chỉ hiểu một số profile; ghi rõ không gian nào dùng được |
| `srgb` cũng lệch | không do d1b (đã kiểm ở (d1)); báo tôi để xem lại |

## 5. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Affinity hiểu ICC | ghi kết quả, đóng (d1b); đích mặc định cho Affinity vẫn quyết ở (d6) (khuyến nghị tôi sẽ nêu lúc đó) |
| Affinity bỏ qua ICC hoặc chỉ hiểu một phần | ghi giới hạn vào `export-spec.md`; (d6) mặc định xuất sRGB cho Affinity và chỉ cho không gian rộng khi đích là Photoshop hoặc khi bạn chọn |
| Không mở được tệp | ghi vào kết quả; (d1b) đóng với giới hạn đã khai báo |
