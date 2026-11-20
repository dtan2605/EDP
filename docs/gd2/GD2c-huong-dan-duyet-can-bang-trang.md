# GĐ2c — Hướng dẫn duyệt bằng mắt: cân bằng trắng tự động (tiêu chí 6)

Dành cho chủ dự án khi xem bảng ghép ở `E:\Project\EDP\target\review\g2c\wb`. Đây là lần đầu hệ thống **tự sửa phần lệch màu còn lại** của ảnh (sau khi camera đã cân bằng trắng lúc chụp). Mức can thiệp là **thận trọng** theo lựa chọn của bạn: ảnh nào ước lượng không đủ tin cậy, hoặc lệch nhỏ, thì giữ nguyên màu của camera (`as_shot`). Thuật toán và mọi ngưỡng là **đề xuất của trợ lý chưa thử trên ảnh thật** (spec GĐ2c mục 5), nên rất có thể bạn sẽ muốn chỉnh.

## 1. Bạn cần quyết gì

1. Với ba ảnh được áp (`nef`, `arw`, `cr2`): cột **tự động** có đẹp hơn, giống nhau, hay xấu hơn cột `as_shot`? Có ám màu nặng hơn không?
2. Ảnh có tông ấm hoặc lạnh **chủ ý** có bị mất tông không (ví dụ ánh vàng hoàng hôn)?
3. Với ba ảnh không được áp (`cr3`, `r6`, `white`): có ảnh nào mắt bạn thấy lệch màu mà hệ thống đã bỏ qua không? (Đó là giới hạn đã khai báo ở mục 4, không phải lỗi.)
4. Chốt kết quả: duyệt như hiện tại, hoặc nêu cách chỉnh (ví dụ "nef bị xanh quá", "bỏ qua ảnh lệch nhỏ nhiều hơn") để tôi chỉnh ngưỡng và sinh lại bảng.

## 2. Nên xem tệp nào

Sáu tệp bảng ghép: `contact_nef.png`, `contact_arw.png`, `contact_cr2.png`, `contact_cr3.png`, `contact_r6.png`, `contact_white.png`. Mỗi tệp là lưới **2 cột × 2 hàng**, mỗi ô là cả khung ảnh thu nhỏ (cạnh dài 640 px):

| | Cột trái: `as_shot` (màu camera) | Cột phải: cân bằng trắng tự động |
|---|---|---|
| **Hàng trên** | **Mốc**: chỉ chuẩn hóa phơi sáng | **Mốc** + cân bằng trắng tự động |
| **Hàng dưới** | Chủ đề Neutral Muse, `as_shot` | Chủ đề Neutral Muse + cân bằng trắng tự động |

Khi hệ thống **không áp** cân bằng trắng (`cr3`, `r6`, `white`), hai cột **giống hệt nhau**; đó là kết quả đúng.

Muốn xem kỹ hơn: thư mục từng ảnh (`nef`, `arw`, `cr2`, `cr3`, `r6`, `white`) có ảnh đơn cạnh dài 1280 px: `baseline_as_shot.png`, `baseline_auto.png`, `neutral-muse_as_shot.png`, `neutral-muse_auto.png`, cùng hai Recipe `neutral-muse_as_shot.recipe.json` và `neutral-muse_auto.recipe.json`.

Các ảnh: `nef` Nikon Z 30, `arw` Sony ILCE-7M4, `cr2` Canon EOS 5D Mark II, `cr3` Canon EOS RP, `r6` Canon EOS R6, `white` ảnh JPG sản phẩm nền trắng của bạn (đã tone màu, chỉ là phép thử gần đúng).

## 3. Hệ thống đã quyết gì ở từng ảnh (số đo của controller, `target\review\g2c\wb\report.json`)

| Ảnh | Quyết định | Điểm gần trung tính | Nghiệm ước lượng | Ghi vào Recipe |
|---|---|---|---|---|
| nef | **Áp** | 77994 (5,98% số mẫu) | kelvin 6248, tint −34,0 (lệch +6,2 mired) | kelvin 6248, tint −34,0 |
| arw | **Áp** | 392521 (19,06%) | kelvin 6372, tint +11,5 (lệch +3,1 mired) | kelvin 6372, tint +11,5 |
| cr2 | **Áp** | 860728 (65,13%) | kelvin 7112, tint +4,3 (lệch −13,2 mired) | kelvin 7112, tint +4,3 |
| cr3 | Giữ `as_shot` (lệch nhỏ, trong vùng chết) | 995835 (60,85%) | kelvin 6762, tint +4,1 (−6,0 mired) | 6500, 0 |
| r6 | Giữ `as_shot` (lệch nhỏ) | 505984 (40,12%) | kelvin 6642, tint −3,6 (−3,3 mired) | 6500, 0 |
| white | Giữ `as_shot` (lệch nhỏ) | 161018 (21,13%) | kelvin 6592, tint −3,8 (−2,2 mired) | 6500, 0 |

Cách đọc: **mired** là thang lệch nhiệt độ màu (dương: ảnh ngả ấm, cam vàng; âm: ngả lạnh, xanh). **Tint** dương: ngả xanh lá; âm: ngả magenta. Hệ thống sửa ngược lại với lệch đo được. Vùng chết: lệch dưới 10 mired **và** tint dưới 5 thì không sửa. Mức trần: sửa tối đa 60 mired và tint 40 (chưa ảnh nào chạm trần).

## 4. Những giới hạn cần biết khi xem

- **Không có đáp án đúng:** không có bảng xám hay ảnh chuẩn (ASM-010), nên tôi chỉ chứng minh được "Rust khớp bản numpy độc lập" và "tìm lại được lệch đã biết trên ảnh tổng hợp", không chứng minh được "màu đúng". Kết luận cuối là của mắt bạn.
- **Ngưỡng đã đổi theo số đo:** đề xuất đầu là chọn điểm có chroma Oklab ≤ 0,05; tôi đổi thành **0,02** vì với 0,05 ước lượng của `nef` đổi từ tint −34 sang −127 tùy ngưỡng (không ổn định). Chi tiết ở spec mục 3.6.
- **Ám nặng không sửa được:** nếu ảnh ám màu đủ nặng (từ khoảng 35 mired) thì vật trung tính cũng đủ màu để vượt ngưỡng, hệ thống không tìm đủ điểm trung tính và giữ `as_shot`. Vì vậy mức trần 60 mired gần như không chạm tới.
- **Ước lượng phụ thuộc phơi sáng:** đổi EV làm đổi tập pixel được chọn (không cháy, không quá tối), nên ước lượng đo ở EV chuẩn hóa của từng ảnh.
- **Chưa dùng vùng da hay mặt:** cân bằng trắng theo da cần mask da (GĐ2d, làm sau). Nếu ảnh có người, hãy nhìn màu da ở cột tự động.
- Chỉ 6 ảnh của bạn (5 RAW, 1 JPG đã tone), chưa đạt cỡ chuẩn khoảng 20 ảnh.

## 5. Tiêu chí duyệt (đề xuất, spec GĐ2c mục 7 tiêu chí 6)

1. Không ảnh nào bị ám màu nặng hơn sau khi tự động.
2. Ảnh có tông ấm hoặc lạnh chủ ý không mất hẳn tông.
3. Màu da (nếu có người) không khó chịu hơn.

## 6. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt như hiện tại | ghi kết quả (PASS có điều kiện khai báo: biên bản ghi nhận xét của bạn), cập nhật tài liệu, đóng GĐ2c |
| Cần chỉnh (ví dụ "nef sửa quá tay", "nên bỏ qua lệch dưới 20 mired") | chỉnh ngưỡng (vùng chết, mức trần, ngưỡng chọn điểm), chạy lại công cụ, sinh lại bảng cho bạn xem |
| Hỏng nặng (ám màu, da) | điều tra theo `superpowers:systematic-debugging` rồi mới chỉnh |

Nhận xét ngắn gọn từng ảnh là đủ: "ổn", "nef xanh quá", "cr2 mất tông ấm"...
