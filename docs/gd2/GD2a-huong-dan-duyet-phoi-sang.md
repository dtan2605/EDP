# GĐ2a — Hướng dẫn duyệt bằng mắt: chuẩn hóa phơi sáng tự động

Dành cho chủ dự án khi xem gói ảnh ở `target\review\e1\pack` (tiêu chí 6 của GĐ2a). Bạn cần chọn hai tham số của bước chuẩn hóa phơi sáng và quyết định cách xử lý ảnh sản phẩm nền trắng.

## 1. Bước này làm gì

Ảnh RAW giải mã ra còn tối (chưa có tone). Bước chuẩn hóa tự tìm một mức tăng hoặc giảm sáng (đơn vị EV, mỗi 1 EV là gấp đôi hay một nửa ánh sáng) cho từng ảnh, theo hai việc:

1. **Đưa độ sáng giữa của ảnh về mức xám trung bình** (trung vị độ sáng tuyến tính về 0,18).
2. **Giữ vùng sáng, không để quá nhiều pixel cháy trắng.** Nếu việc 1 làm hơn **L%** số pixel vượt trắng, bước chuẩn hóa tự hạ bớt sáng.

Hai tham số bạn cần chốt:

| Tham số | Ý nghĩa | Giá trị đề xuất ban đầu |
|---|---|---|
| **L** (`clip_limit`) | Tỷ lệ pixel tối đa được phép vượt trắng sau khi chỉnh. L nhỏ thì giữ vùng sáng kỹ hơn nhưng ảnh tối sáng lên ít hơn | 5% |
| **Giới hạn EV** (`max_abs_ev`) | Mức tăng hoặc giảm tối đa mỗi chiều | ±2 EV |

Gói ảnh chỉ có phơi sáng, **không có tone hay màu**: nên thấy ảnh phẳng và nhạt hơn ảnh sau khi áp chủ đề. Chủ đề còn tự cộng/trừ thêm độ sáng riêng (`exposure_offset`), không thuộc phần này.

## 2. Nên xem tệp nào

Mỗi tệp PNG là một hàng 4 cột, mỗi cột là **cả khung ảnh** thu nhỏ (khoảng 800 px rộng), từ trái sang phải:

| Cột | Nội dung |
|---|---|
| 1 | **EV 0**: không chỉnh |
| 2 | tự động, **L 2%**, giới hạn ±2 EV |
| 3 | tự động, **L 5%**, giới hạn ±2 EV |
| 4 | tự động, **L 5%**, giới hạn ±4 EV |

EV mà bước chuẩn hóa chọn ở mỗi cột (số đo từ `docs/gd2/GD2a-results.md`):

| Tệp | Máy | Cột 2 | Cột 3 | Cột 4 | Tỷ lệ pixel cháy sau (cột 2, 3, 4) |
|---|---|---|---|---|---|
| `1_nef.png` | Nikon Z 30 | +1,54 | +2,00 | +2,17 | 1,97%; 4,09%; 4,96% |
| `2_arw.png` | Sony ILCE-7M4 | +0,42 | +0,91 | +0,91 | 1,97%; 4,98%; 4,98% |
| `3_cr2.png` | Canon EOS 5D Mark II | +0,27 | +0,27 | +0,27 | 0% |
| `4_cr3.png` | Canon EOS RP | +0,35 | +0,35 | +0,35 | 0,66% |
| `5_r6.png` | Canon EOS R6 (ảnh có vùng cháy bạn thêm) | −0,82 | −0,82 | −0,82 | 0% |

Ba ảnh cuối có ba cột tự động giống nhau vì bước chuẩn hóa không bị ràng buộc bởi L hay giới hạn EV; chỉ cần xem một cột.

Xem ở kích thước thật, so cột 2 đến 4 với cột 1 (EV 0) ngay cạnh.

## 3. Cần thấy (đạt)

1. **Ảnh đủ sáng để làm việc**: không còn tối đến mức khó nhìn chi tiết (đặc biệt `1_nef` và `2_arw`).
2. **Vùng sáng còn chi tiết**: da, bầu trời, đèn, vải sáng chưa bị bệt thành mảng trắng.
3. **Ảnh có sẵn vùng cháy (`5_r6`)**: cột 2 đến 4 hạ sáng xuống để vùng cháy trắng dịu lại, không thành xám đục.

## 4. Không được thấy (không đạt)

1. **Ảnh vẫn quá tối** ở cột bạn định chọn, đặc biệt `1_nef`: nghĩa là L hoặc giới hạn EV đang quá chặt.
2. **Mảng trắng lớn bị bệt** (mất chi tiết da, mây, vải) ở cột tăng sáng nhiều: nghĩa là L đang quá lỏng.
3. **Ảnh bị hạ sáng mà trông xám, đục** (`5_r6`): chuẩn hóa hạ quá tay.

Số đo giúp hiểu nhưng **không thay mắt bạn**: ở `1_nef` cột 4 chỉ thêm khoảng 0,17 EV so với cột 3 (chống cháy chặn lại), nên cột 3 và 4 sẽ gần giống nhau. Ở `2_arw` cột 3 và 4 giống hệt nhau.

## 5. Hai lưu ý khi đọc kết quả

1. **"Cháy" trong bảng nghĩa là vượt trắng (lớn hơn 1,0)**; pixel đúng bằng trắng hoàn toàn không tính. Ở `5_r6` sau chỉnh vẫn còn khoảng 12% pixel gần trắng trong ảnh dù bảng ghi 0% cháy. Đừng đọc "0% cháy" là "không có vùng trắng".
2. **Ảnh sản phẩm nền trắng chưa được thử.** Với ảnh có nền trắng chiếm phần lớn, độ sáng giữa của cả ảnh rất cao nên bước chuẩn hóa sẽ hạ sáng mạnh, kéo nền trắng thành xám (tối đa bằng giới hạn EV). Vì chống cháy chỉ hạ sáng, nó không sửa được điều này. Tài liệu đề xuất lấy vùng khuôn mặt làm chuẩn, nhưng ảnh sản phẩm không có mặt và chưa có mask trong Rust.

## 6. Cách trả lời

Gửi tôi theo mẫu:

- "**Chọn L = 2%** / **5%** / giá trị khác (ví dụ 3% hoặc 10%)", kèm lý do ngắn.
- "**Giới hạn EV: ±2** / **±4** / giá trị khác".
- Có thấy vi phạm nào ở mục 4 không, ở tệp nào.
- "**Ảnh sản phẩm nền trắng: có** (tôi sẽ thêm 1 đến 2 tệp RAW vào `spikes/samples`) **/ không** (ghi là giới hạn đã biết)".

## 7. Tôi sẽ làm gì theo câu trả lời

| Bạn chọn | Việc tôi làm |
|---|---|
| L và giới hạn EV trong số đã có ở gói ảnh | Task 4: đổi `NormalizeParams::default()` thành giá trị bạn chọn, cập nhật `color-pipeline.md` mục 7, `recipe-theme.md` mục 5.3, `architecture.md` và kết quả, rồi đóng GĐ2a |
| Một giá trị L khác (ví dụ 3% hoặc 10%) chưa có trong gói | sinh gói ảnh mới với cột bạn muốn (chỉ đổi tham số của ví dụ) rồi mời bạn xem lại trước khi đóng |
| Có ảnh sản phẩm nền trắng | bạn thêm tệp RAW vào `spikes/samples`; tôi sinh gói ảnh cho ảnh đó và quyết định xử lý (vùng quan trọng, hay giới hạn EV riêng) cùng bạn; việc này có thể cần Change Request nếu đổi yêu cầu |
| Không có ảnh nền trắng | ghi nhận là giới hạn đã biết, đóng GĐ2a |

## 8. Sửa đổi r1: xem `6_white.png` (ảnh nền trắng)

Sau khi bạn chọn tham số, ảnh JPG nền trắng bạn đưa cho thấy bản đầu kéo nền trắng xuống xám (EV −2,35). Đã sửa để **trung vị chỉ được tăng sáng**. Gói ảnh mới ở `target\review\e1\pack` có thêm `6_white.png` (và 5 tệp cũ sinh lại).

Cần xem:

1. **`6_white.png`:** cả 4 cột phải **giống nhau** và nền vẫn **trắng** như cột 1 (EV 0). Số đo: cả bốn cột EV 0, luma trung bình 244,4, 9,65% pixel gần trắng. Nếu thấy nền xám hay ảnh đổi so với cột 1 thì báo tôi.
2. **`1_nef.png` đến `5_r6.png`:** phải **không đổi** so với gói trước (EV từng cột giữ nguyên, ví dụ NEF +1,54; +2,00; +2,17 và R6 −0,82).

Ảnh này là JPG nên chỉ là phép thử gần đúng; ảnh RAW nền trắng thật chưa thử. Bạn xem xong báo "đạt" hoặc chỗ chưa đạt, tôi ghi tiêu chí r1.6 vào kết quả.

