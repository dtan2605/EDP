# GĐ1c2 — Hướng dẫn duyệt bằng mắt: phục hồi vùng cháy

Dành cho chủ dự án khi xem gói ảnh ở `target\review\c2\pack` (tiêu chí 7 của (c2)). Bạn cần chọn **mức rebuild n** (3, 5, 7 hoặc 9) và xác nhận bật phục hồi vùng cháy cho mọi ảnh đưa vào.

## 1. Vùng cháy và việc (c2) làm

Khi chụp quá sáng, nhiều điểm ảnh của cảm biến đầy hẳn nên bị cắt ở mức trắng. Trước (c2), chương trình giữ nguyên mức cắt này (chế độ **Clip**): hạ sáng sau đó, vùng cháy chỉ hiện thành mảng xám phẳng, không có độ chuyển sắc.

(c2) dùng chế độ **rebuild** của LibRaw: ở điểm mà một số kênh màu còn chưa đầy, nó ước lượng lại các kênh đã đầy, nên còn một ít thông tin để hiện lại khi hạ sáng. Số **n** (3 đến 9) là mức nó cố dựng lại: n càng cao thì càng tốn thời gian (bảng mục 4). Điểm cháy hẳn cả ba kênh không có thông tin nào, nên không dựng lại được hơn mức trần của cảm biến.

## 2. Nên xem tệp nào

Mỗi tệp PNG là một hàng 5 ô, từ trái sang phải: **Clip** (cột 1), **Rebuild 3, 5, 7, 9** (cột 2 đến 5). Mọi ô cắt cùng một vùng 400×300 có biên giữa vùng cháy và vùng không cháy.

| Tệp | Nội dung | Dùng để |
|---|---|---|
| `1_phoi_sang_0.png` | không hạ sáng | kiểm 5 ô gần như giống nhau (màn hình chỉ hiện tới 1,0) |
| `2_giam_1EV.png` | hạ 1 EV | chấm chính |
| `3_giam_2EV.png` | hạ 2 EV | thử mạnh hơn |
| `4_giam_1EV_highlights_am60.png` | hạ 1 EV và highlights −60 | xem phối hợp với thanh highlights |
| `5_zoom_x3_giam_1EV.png` | vùng giữa phóng 3 lần | soi viền, ám màu, vệt |

Xem ở kích thước 100% và so từng cột với cột 1 (Clip) cạnh nó. Ảnh nguồn là ảnh Canon EOS R6 bạn cung cấp và có thể chứa người: chỉ bạn xem.

## 3. Cần thấy (đạt)

1. **Vùng cháy hiện lại độ chuyển sắc** ở cột Rebuild (hạ 1 EV, 2 EV): mảng xám phẳng của cột Clip có sắc độ, gần với chi tiết thật của vật.
2. **Màu không ám** ở chỗ vừa hiện lại: vùng trắng, da sáng, áo sáng không ngả hồng, vàng hay tím.
3. **Cột 1 của ô không hạ sáng giống các cột khác**: phục hồi không làm đổi ảnh khi chưa hạ sáng.

## 4. Không được thấy (không đạt) và cái giá

1. **Ám màu:** vùng gần cháy ngả hồng, tím hoặc xanh lá khác màu vật thật.
2. **Viền hoặc vệt:** quầng sáng, đường ranh sắc giữa vùng được dựng lại và vùng còn nguyên; răng cưa, ô vuông.
3. **Mất độ chuyển sắc ở một mức:** nếu cột 3 và cột 5 không khác gì nhau thì chọn mức thấp hơn là đủ.

Thời gian giải mã một ảnh, đo ở profile dev (số của test `highlight`, chỉ để ghi nhận theo DEC-018):

| Ảnh | Clip (xấp xỉ) | n = 3 | n = 5 | n = 7 | n = 9 |
|---|---|---|---|---|---|
| NEF 20,88 MP | khoảng 1,1 s | 1,6 s | 2,8 s | 7,8 s | 21,8 s |
| ARW 32,95 MP | 1,4 s | 2,0 s | 3,7 s | 10,5 s | 32,4 s |
| CR3 EOS RP 26,18 MP | 1,1 s | 1,7 s | 3,2 s | 8,5 s | 23,5 s |
| CR3 EOS R6 20,17 MP | 1,2 s | 1,2 s | 2,0 s | 4,3 s | 7,0 s |

Thống kê số (không phải đánh giá thẩm mỹ), ô hạ 1 EV: số màu khác nhau clip 1748, rebuild 3 là 3700, rebuild 5 là 4668, rebuild 7 là 4804, rebuild 9 là 4786. Từ n = 7 đến n = 9 gần như không tăng nữa, mà thời gian vẫn tăng mạnh.

## 5. Cách chấm

Gửi tôi theo mẫu:

- "Chọn n = X" (3, 5, 7 hoặc 9), kèm lý do ngắn (ví dụ "cột 3 đã đủ, cột 4 không khác").
- Có thấy vi phạm nào ở mục 4 không, ở tệp và cột nào.
- "Bật mặc định cho mọi ảnh vào: có / không". Nếu không, mặc định giữ Clip và (c2) vẫn có chế độ rebuild để gọi rõ ràng.

## 6. Tôi sẽ làm gì theo câu trả lời

| Bạn chọn | Việc tôi làm (Task 4 của plan) |
|---|---|
| n = X và bật mặc định | đổi `DecodeOptions::default()` thành `Rebuild(X)`, cập nhật `color-pipeline.md`, ma trận RAW, ADR-004 và kết quả (c2), đóng (c2) |
| Không bật mặc định | giữ `Clip` là mặc định, ghi quyết định vào kết quả; (c2) đóng với tiêu chí 7 theo lựa chọn của bạn |
| Thấy ám màu hoặc viền ở mọi n | ghi nhận giới hạn, không đổi mặc định; bàn hướng khác (spec mục 7) |
