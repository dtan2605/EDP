# GĐ1b3b — Hướng dẫn duyệt bằng mắt: khử nhiễu màu (chroma)

Dành cho chủ dự án khi xem gói ảnh `review_denoise` (tiêu chí 5 của (b3b)). Phần này chỉ nói về thanh **chroma**; luma có hướng dẫn riêng khi tới lượt.

## 1. Thanh chroma làm gì

Nhiễu màu là các đốm hoặc vệt màu ngẫu nhiên (xanh lá, đỏ, tím) rải trên vùng phẳng và vùng tối, không có trong cảnh thật. Thanh chroma làm mịn **chỉ phần màu** của ảnh (độ sáng giữ nguyên) bằng cách lấy trung bình màu của các điểm có cấu trúc sáng tối giống nhau. Chroma càng cao thì lấy trung bình càng rộng, nên đốm màu mất đi nhiều hơn, nhưng cũng dễ làm màu thật bị trộn lẫn.

Hai thứ phải cân nhau: **bớt đốm màu** (tốt) và **mất màu thật** (xấu).

## 2. Nên xem tệp nào

Gói ảnh gồm các tệp PNG trong thư mục tôi gửi, mỗi tệp một hàng ô cắt từ cùng một vùng ảnh ở độ phân giải gốc:

| Tệp | Nội dung | Dùng để |
|---|---|---|
| `2_chroma.png` | chroma 0 (gốc), 20, 40, 70, 100; luma 0 | chấm chính |
| `3_chu_de_va_ket_hop.png` | gốc, (luma 10, chroma 20), (20, 25), (50, 50), (100, 100) | xem mức các chủ đề dùng (chroma 20 đến 25) |
| `4_zoom_x3_...png` | vùng giữa phóng 3 lần, có cột chroma 70 | soi kỹ đốm màu và viền |

Xem ở kích thước 100% (không thu nhỏ) và so từng cột với cột đầu (gốc) ngay cạnh nó.

## 3. Cần thấy (đạt)

1. **Đốm màu giảm rõ** ở vùng phẳng và vùng tối (tường, nền, bóng đổ, vùng da tối): các chấm xanh, đỏ, tím mờ dần khi đi từ cột 0 sang cột 40, 70.
2. **Màu của vùng lớn vẫn đúng**: da vẫn là da, nền vẫn giữ màu nền; không đổi sắc chung của cả vùng.
3. Ở mức chủ đề (cột 20 và 25), thay đổi **nhẹ nhưng nhìn ra được** khi so với gốc ở vùng tối.

## 4. Không được thấy (không đạt)

1. **Màu tràn qua cạnh:** viền môi, vật đỏ hoặc xanh rực trên nền khác màu bị "nhòe" sang nền, hoặc nền bên cạnh bị ám màu của vật.
2. **Màu nhạt đi:** vật thể sặc sỡ (áo đỏ, biển xanh, đèn màu) ngả xám hoặc kém tươi hơn so với gốc, dù cạnh vẫn nét.
3. **Chi tiết màu nhỏ biến mất:** đồng tử và mống mắt, hoa văn mảnh, đốm sáng màu nhỏ (đèn LED), sợi tóc ánh màu bị mất màu.
4. **Chuyển màu bị mờ:** chỗ da sang môi, hoặc hai màu giáp nhau, mất ranh giới.
5. **Vệt hoặc dải màu mới** xuất hiện ở vùng chuyển nhẹ (trời, tường có dải sáng).

## 5. Số đo máy đã có (để đối chiếu cảm nhận)

Trên cạnh giữa hai màu đối nhau cực mạnh (độ chênh a của Oklab là 0,16, cùng độ sáng), độ chênh màu còn lại sau khử nhiễu chỉ phần màu: ở chroma 50 còn khoảng 93% (0,0742 trên 0,08); ở chroma 100 còn khoảng 43% (0,034 trên 0,08). Nghĩa là **từ khoảng 50 trở lên, màu bắt đầu bị trộn qua cạnh rõ rệt**; cạnh màu ngoài đời thường nhẹ hơn mức cực đoan này, nên bị trộn nhiều hơn ở cùng thanh kéo. Đó là lý do cần bạn xem bằng mắt để chốt mức tối đa.

## 6. Cách chấm: theo cột trên hàng `2_chroma.png`

Với mỗi ảnh (NEF và ARW), chọn **cột mạnh nhất còn thỏa mục 3 mà không vi phạm mục 4**. Gửi tôi theo mẫu:

- "Chroma dùng được tối đa: cột X" (0, 20, 40, 70 hoặc 100).
- Vi phạm đầu tiên thấy ở cột nào, và thuộc mục nào trong mục 4 (ví dụ "cột 70: viền môi bị tràn màu, mục 4.1").
- Ở cột chủ đề (20 và 25): "chưa thấy tác dụng", "vừa đủ", hoặc "đã hơi nhạt màu".

## 7. Tôi sẽ chỉnh tham số như thế nào theo câu trả lời

Thanh chroma 100 ứng với `DN_H_CHROMA_MAX = 0,08` hiện tại; các cột khác tỉ lệ theo thanh kéo.

| Bạn thấy | Việc tôi làm |
|---|---|
| Cột 100 vẫn sạch, không vi phạm | giữ nguyên `DN_H_CHROMA_MAX` |
| Cột 70 hoặc 100 bắt đầu tràn màu hay nhạt màu, cột 40 ổn | giảm `DN_H_CHROMA_MAX` (ví dụ còn 0,05) để thanh 100 an toàn hơn |
| Cột 40 và 70 vẫn còn đốm màu rõ | tăng `DN_H_CHROMA_MAX` hoặc tăng cửa sổ tìm, rồi gửi lại gói mới |
| Cột 20 và 25 (mức chủ đề) không thấy tác dụng | tăng `DN_H_CHROMA_MAX` để mức thấp có hiệu lực, hoặc báo là cần đổi giá trị khử nhiễu của chủ đề trong `docs/specs/themes.md` (việc riêng, bạn quyết định) |
| Đốm màu to, vệt nhòe diện rộng vẫn còn ở cột 100 dù không tràn màu | ghi nhận giới hạn "chroma một lượt chưa xử lý vệt màu to" (spec mục 3.5, 6), không làm thêm lượt trong (b3b) |

Sau mỗi lần chỉnh tham số, tôi chạy lại toàn bộ test và ghi vào kết quả trước khi gửi gói mới.

## 8. Kết quả chấm gói thử ngày 2026-11-12 (gói NEF, tham số khởi đầu)

- `1_luma.png`: cột 4 (luma 70) ổn; cột 5 (luma 100) quá mạnh.
- `2_chroma.png`: cột 5 (chroma 100) vẫn ổn.
- `3_chu_de_va_ket_hop.png`: cột 4 (luma 50, chroma 50) ổn; cột 5 (100, 100) quá mạnh.
- `4_zoom_x3_...png`: chọn cột 4 (chroma 70).
- `5_cung_clarity_sharpen.png`: cột 3 (có khử nhiễu 20, 25) ổn.

Xử lý: `DN_H_LUMA_MAX` hạ từ 0,05 xuống 0,035 để thanh luma 100 bằng mức cột 4 cũ; `DN_H_CHROMA_MAX` giữ 0,08. Gói mới với tham số này dùng để chốt lần cuối.
