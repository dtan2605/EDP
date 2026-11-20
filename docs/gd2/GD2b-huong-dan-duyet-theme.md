# GĐ2b — Hướng dẫn duyệt bằng mắt: 5 chủ đề tone màu áp tự động (tiêu chí 4)

Dành cho chủ dự án khi xem bảng ghép ở `E:\Project\EDP\target\review\g2b`. Đây là lần đầu hệ thống **tự chỉnh ảnh theo chủ đề** từ đầu đến cuối: chuẩn hóa phơi sáng, áp chủ đề, kẹp giá trị, rồi render. Mọi tham số của 5 chủ đề là **đề xuất ban đầu chưa thử trên ảnh thật** (`docs/specs/themes.md`), nên rất có thể bạn sẽ muốn chỉnh; đó là việc bình thường của bước này.

## 1. Bạn cần quyết gì

1. Ảnh của từng chủ đề **có đúng ý** "chủ đề đó" chưa, và chỗ nào cần chỉnh (ví dụ: "Dreamy Muse chưa đủ sáng và mềm", "Elegant tối quá", "Warm Film ám vàng da").
2. Có ảnh nào **bị hỏng** do chủ đề không (da khó chịu, màu sản phẩm bị đổi, cháy hay đen bệt)?
3. Chốt kết quả: duyệt như hiện tại, hoặc nêu tham số cần chỉnh để tôi sinh lại bảng (một lần chỉnh dự kiến, giống các đợt trước).

## 2. Nên xem tệp nào

Sáu tệp bảng ghép, mỗi ảnh một tệp: `contact_nef.png`, `contact_arw.png`, `contact_cr2.png`, `contact_cr3.png`, `contact_r6.png`, `contact_white.png`. Mỗi tệp là lưới **3 cột × 2 hàng**, mỗi ô là cả khung ảnh thu nhỏ (cạnh dài 640 px). Thứ tự các ô:

| | Cột 1 | Cột 2 | Cột 3 |
|---|---|---|---|
| **Hàng 1** | **Mốc**: chỉ chuẩn hóa phơi sáng (chưa tone, chưa màu) | Studio Professional | Dreamy Muse |
| **Hàng 2** | Neutral Muse | Elegant | Warm Film |

Muốn xem kỹ hơn: thư mục từng ảnh (`nef`, `arw`, `cr2`, `cr3`, `r6`, `white`) có ảnh đơn cạnh dài 1280 px: `baseline.png`, `studio-pro.png`, `dreamy-muse.png`, `neutral-muse.png`, `elegant.png`, `warm-film.png`.

Các ảnh: `nef` Nikon Z 30, `arw` Sony ILCE-7M4, `cr2` Canon EOS 5D Mark II, `cr3` Canon EOS RP, `r6` Canon EOS R6, `white` ảnh JPG sản phẩm nền trắng của bạn (là ảnh đã tone màu, chỉ là phép thử gần đúng cho ảnh sản phẩm).

## 3. Mỗi chủ đề được tự chỉnh thế nào (số đo của controller, `report.json`)

Mỗi chủ đề cộng thêm độ sáng riêng của nó lên mức chuẩn hóa (Studio Professional +0,10 EV; Dreamy Muse +0,30; Neutral Muse +0,20; Elegant −0,10; Warm Film 0). Các quy tắc thích ứng đã chạy ở mỗi ảnh:

| Ảnh | EV chuẩn hóa | Studio Professional | Dreamy Muse | Neutral Muse | Elegant | Warm Film |
|---|---|---|---|---|---|---|
| nef | +2,17 | giữ vùng sáng | giữ vùng sáng | không | không | không |
| arw | +0,91 | giữ vùng sáng | giữ vùng sáng | giảm ấm | không | giảm ấm |
| cr2 | +0,27 | không thêm vibrance | không | không | không | không |
| cr3 | +0,35 | không thêm vibrance | không | giảm ấm | không | giảm ấm |
| r6 | −0,82 | không thêm vibrance | không | giảm ấm | không | giảm ấm |
| white | +0,00 | không thêm vibrance | không nâng đen | không | không | không |

"Giữ vùng sáng" là luật `protect-highlights` (ảnh đã gần ngưỡng cháy); "giảm ấm" là luật `already-warm` (ảnh vốn đã ấm nên giảm độ ấm của grading); "không thêm vibrance" là luật `low-saturation-no-boost` (ảnh ít màu); "không nâng đen" là luật `dont-lift-blacks-on-bright` (ảnh sáng sẵn). Mọi Recipe sinh ra đều hợp lệ và **không trường nào bị kẹp**.

## 4. Những giới hạn cần biết khi xem

- **Chưa có cân bằng trắng tự động**: ảnh lệch màu (ám vàng, ám xanh) vẫn lệch như lúc chụp; đây không phải lỗi chủ đề.
- **Chưa có luật bảo vệ da**: bốn chủ đề (trừ Studio Professional) vốn có luật `protect-skin` nhưng hiện bị bỏ qua vì chưa có nhận diện da. Nếu ảnh có người, hãy nhìn màu da: Dreamy Muse, Neutral Muse, Elegant và Warm Film đều **giảm bão hòa cam** (da có thể nhạt đi).
- **Ngưỡng một luật đã đổi**: `low-saturation-no-boost` của Studio Professional ban đầu là "độ bão hòa trung bình dưới 0,08" nhưng thang đo thật của ảnh chỉ từ 0,003 đến 0,054 nên luật luôn đúng; tôi đổi thành dưới 0,02 (đúng cho `cr2`, `cr3`, `r6`, `white`, sai cho `arw` và `nef`). Bạn có thể đổi.
- Chủ đề dùng ảnh mẫu của bạn nên chủ yếu thấy hiệu ứng chung; chưa đủ cỡ chuẩn khoảng 20 ảnh mỗi chủ đề (`themes.md` mục 4).

## 5. Tiêu chí duyệt (đề xuất, `themes.md` mục 4)

1. Không ảnh nào bị biến đổi màu da khó chịu.
2. Ảnh sản phẩm (`white`) ở Studio Professional **không đổi hue** màu sản phẩm.
3. Không ảnh nào bị cháy trắng hoặc đen bệt do chủ đề.

## 6. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt như hiện tại | ghi kết quả (PASS có điều kiện khai báo: biên bản ghi nhận xét của bạn), cập nhật tài liệu, đóng GĐ2b |
| Cần chỉnh tham số (ví dụ "Dreamy Muse sáng thêm", "Elegant bớt tối") | chỉnh `themes/<id>/theme.json`, tăng `version` chủ đề, sinh lại bảng, bạn xem lại |
| Hỏng nặng (da, màu sản phẩm) | điều tra theo `superpowers:systematic-debugging` rồi mới chỉnh |

Nhận xét ngắn gọn từng chủ đề là đủ: "ổn", "tối quá", "ám vàng", "chưa đủ mềm"...
