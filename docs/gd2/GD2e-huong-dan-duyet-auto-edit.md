# GĐ2e — Hướng dẫn duyệt bằng mắt: đường auto-edit trọn gói (tiêu chí 8)

Dành cho chủ dự án. GĐ2e có chương trình `edp-auto`: đưa ảnh RAW và một chủ đề vào, ra ảnh đã chỉnh nguyên độ phân giải (JPEG, PNG, TIFF 16-bit, WebP tùy chọn), bản xem trước, Recipe JSON và báo cáo số liệu. Đây là lần đầu **toàn bộ chuỗi** (giải mã RAW, chuẩn hóa phơi sáng, cân bằng trắng, chủ đề, bảo vệ da, render, xuất) chạy trên ảnh thật nguyên độ phân giải. Đã chạy cả **42 ảnh RAW** (5 ảnh cũ và 37 ảnh bổ sung) với chủ đề `neutral-muse`.

**Controller (tôi) không mở ảnh; chỉ đọc số.** Bạn là người duy nhất xem ảnh. Ảnh bổ sung gọi bằng mã `x01` đến `x37` (ánh xạ ở `target\review\g2d\ext\mapping.csv`); ảnh cũ là `nef`, `arw`, `cr2`, `cr3`, `r6`.

## 1. Bạn cần quyết gì

1. **Ảnh sau có đẹp và hợp lý hơn ảnh trước không?** ("Trước" = chỉ chuẩn hóa phơi sáng; "sau" = chủ đề `neutral-muse` kèm cân bằng trắng tự động và bảo vệ da.) Chỉ cần nhận xét chung hoặc nêu ảnh có vấn đề: "ổn", "x30 sáng quá, nhiễu", "x34 ngả màu"...
2. **Ảnh xuất đầy đủ phóng to** (3 ảnh, mục 2): có lỗi lộ ra khi phóng to không (nhiễu, viền sáng quanh vật, vùng cháy, vùng tối bệt)?
3. **Có ảnh nào hỏng rõ ràng** (sai hướng, sai màu nặng, mất chi tiết) không?
4. Chốt kết quả: duyệt như hiện tại, hoặc nêu cách chỉnh.

## 2. Nên xem tệp nào

Thư mục `E:\Project\EDP\target\review\g2e\shortlist` (tôi chọn **theo số liệu, không theo nội dung ảnh**):

| Tệp | Vì sao chọn |
|---|---|
| `x30_truoc_sau.jpg`, `x22_truoc_sau.jpg` | nâng sáng nhiều nhất (+3,25 và +3,14 EV): dễ lộ nhiễu, vùng sáng bệt |
| `x14_truoc_sau.jpg`, `x13_truoc_sau.jpg` | hạ sáng nhiều nhất (−1,34 và −1,32 EV) |
| `x34_truoc_sau.jpg` | cân bằng trắng sửa chạm mức trần (tint +40) |
| `x25_truoc_sau.jpg` | cân bằng trắng sửa mạnh (tint −37, kelvin 5795), `skin_fraction` sát ngưỡng |
| `x08_truoc_sau.jpg`, `x07_truoc_sau.jpg`, `cr3_truoc_sau.jpg`, `nef_truoc_sau.jpg` | nhiều da nhất (luật bảo vệ da chạy) |
| `x01_truoc_sau.jpg` | ảnh lớn nhất (51 MP), chậm nhất |
| `x01_day_du.jpg`, `x30_day_du.jpg`, `x08_day_du.jpg` | **ảnh xuất đầy đủ độ phân giải** (khoảng 10 đến 14 MB mỗi ảnh) để phóng to |

Mỗi tệp `*_truoc_sau.jpg` là hai ảnh cạnh nhau: **trái là trước, phải là sau** (có nhãn `before` và `after`). Bảng đầy đủ của cả 42 ảnh: `target\review\g2e\sheets42\sheet_<tên>.neutral-muse.jpg`; ảnh xuất, Recipe và báo cáo từng ảnh: `target\review\g2e\run42`; tổng hợp: `target\review\g2e\run42\summary.csv`.

## 3. Số đo của controller

**Bộ 42 ảnh** (chủ đề `neutral-muse`, JPEG sRGB 92, bản release; máy này, GPU RTX 3050):

| Chỉ số | Giá trị |
|---|---|
| Ảnh chạy được | 42 / 42 (0 lỗi) |
| Thời gian | tổng khoảng 22 phút; mỗi ảnh trung vị 34 giây, lớn nhất 44 giây (ảnh 51 MP) |
| Các bước (trung vị) | giải mã khoảng 15 giây, phân tích và tỷ lệ da khoảng 1,4 giây, render khoảng 13 giây, xuất JPEG khoảng 4 giây, xem trước khoảng 1,2 giây |
| Bộ nhớ đỉnh khi giải mã | trung vị 1,1 GiB, lớn nhất 1,3 GiB |
| Dung lượng đầu ra | khoảng 0,3 GB (211 tệp) |
| Cân bằng trắng tự động | áp ở 25 / 42 ảnh |
| `skin_fraction` | nhỏ nhất 0,0008, trung vị 0,0209, lớn nhất 0,2064 (37 ảnh bổ sung trùng đúng số của GĐ2d) |

**Kiểm độc lập bằng Python (Pillow, tifffile)** trên cả 42 ảnh: 0 kiểm tra hỏng (kích thước đúng, hồ sơ màu ICC đúng tên, EXIF có hãng, model, ISO, không có GPS ở JPEG, PNG, WebP, không số seri). **Chạy hai lần cho kết quả giống từng byte** (ảnh xuất, bản xem trước, Recipe) ở bộ thử 2 ảnh × 4 định dạng.

## 4. Những giới hạn cần biết khi xem

- **Không có đáp án đúng về thẩm mỹ.** Các tham số chủ đề, cân bằng trắng và ngưỡng da vẫn là đề xuất chưa hiệu chỉnh trên bộ ảnh lớn; đây là lần đầu bạn thấy kết quả của cả chuỗi trên 42 ảnh.
- **Bản xem trước chỉ là xấp xỉ** của ảnh đầy đủ thu nhỏ (làm theo "thu nhỏ rồi chỉnh"): chênh lệch trung bình giữa bản xem trước và ảnh đầy đủ thu nhỏ là 0,75 đến 5,78 bậc trên thang 0 đến 255 (trung vị 1,5), lớn nhất ở ảnh nâng nhiều EV. Khi nghi ngờ, xem **ảnh xuất đầy đủ** chứ không phải bản xem trước.
- **Đã đo, không có lỗi tỷ lệ:** phần chênh đến từ việc kẹp vùng sáng và chỉnh phi tuyến, không giao hoán với thu nhỏ; sharpen có co theo kích thước, clarity và khử nhiễu không co theo (thiết kế đã có).
- Chỉ NVIDIA qua Vulkan; chưa có chỉ tiêu hiệu năng (chỉ đo và ghi thời gian).
- Nguồn gốc và giấy phép của 37 ảnh bổ sung chưa rõ; bạn đã xác nhận dùng nội bộ (spec GĐ2d D7); đầu ra chỉ ở máy này.

## 5. Tiêu chí duyệt (đề xuất, spec GĐ2e mục 7 tiêu chí 8)

1. Không ảnh nào bị hỏng rõ ràng (sai hướng, sai màu nặng, mất chi tiết).
2. Ảnh xuất đầy đủ phóng to không có lỗi lộ rõ do chuỗi (nhiễu bị nâng quá tay, viền sáng, vùng cháy bệt) nặng hơn ảnh "trước".
3. Bản xem trước không khác ảnh đầy đủ đến mức gây hiểu lầm.

## 6. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt như hiện tại | ghi kết quả (PASS, có điều kiện khai báo nếu chỉ nhận xét chung hoặc ít ảnh), cập nhật tài liệu (kiến trúc, `export-spec.md`, CLAUDE.md), đóng GĐ2e |
| Ảnh có vấn đề cụ thể (ví dụ nhiễu ở ảnh nâng nhiều EV) | điều tra theo `superpowers:systematic-debugging` ở mức tham số chủ đề, khử nhiễu, hoặc luật chủ đề; không sửa ngầm |
| Muốn chủ đề khác | chạy lại `edp-auto --theme <id>` (có 5 chủ đề: `--list-themes`) trên ảnh bạn chọn |
| Muốn định dạng khác | chạy lại với `--format jpeg,png16,tiff16,webp` và `--space` (mục 3.5 của spec) |

## 7. Cách tự chạy

Trong PowerShell, sau `. E:\tools\edp-env.ps1`: `target\release\edp-auto.exe <ảnh RAW hoặc thư mục> --theme neutral-muse --out <thư mục ra> [--format jpeg,webp] [--space srgb] [--with-baseline]` (xem `--help` bằng cách chạy không tham số để thấy lỗi kèm hướng dẫn). Không gửi gì ra ngoài máy.
