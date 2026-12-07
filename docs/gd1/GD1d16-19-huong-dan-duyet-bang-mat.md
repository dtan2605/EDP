# GĐ1d16 đến GĐ1d19 — Hướng dẫn duyệt bằng mắt

Dành cho chủ dự án. Máy chủ thử đã chạy sẵn ở **http://127.0.0.1:18195** (dữ liệu `target\review\g1d11\manual`, bật cả mô hình ngôn ngữ và mô hình thị giác). Nếu cần dựng lại: dừng mọi `edp-api.exe`, rồi `. E:\tools\edp-env.ps1; tools\api\start_review_server.ps1 -Port 18195 -Name g1d11\manual`. Dùng vài ảnh RAW của bạn, **có người và nếu được một ảnh không người**. Ảnh không rời máy.

## 1. Giao diện Editor gọn hơn (GĐ1d16)
1. Mở một ảnh đã chọn chủ đề → Editor → thẻ **Effects**. Bấm **+ Add effect**: ngăn chọn có ô tìm, nhóm Light/Look, mỗi mẫu có một dòng mô tả. Thêm Sunlight, Backlight, Leaf light, Window light.
2. Kiểm: danh sách là 4 dòng gọn, bấm một dòng mở ra hướng/Strength; **không phải cuộn** để thấy cả danh sách. "Fine-tune layers" mở ra từng lớp. Có dễ hiểu hơn trước không? Chữ nào khó hiểu?
3. Thẻ **Adjust**: ô "Remove objects" ở trên cùng, chỉ nhóm Basic mở sẵn. Ô lệnh nhanh nay ở cuối thẻ **Ask AI**.

## 2. Chủ đề thích ứng theo từng ảnh (GĐ1d17)
1. Ở bước ② chọn một chủ đề cho một ảnh **tối** và một ảnh **sáng**: kiểm ảnh tối được nâng sáng nhiều hơn, ảnh sáng không bị kéo tối, ảnh ám màu được cân lại. Ảnh nào vẫn chưa ổn (còn tối, còn ám, còn nhiễu)?
2. Bảng so sánh trước/sau của trợ lý: `target\review\g1d17\sheets\*.jpg` (trái: cũ, phải: mới, mỗi hàng một chủ đề).

## 3. AI hiểu ảnh (GĐ1d18)
1. Thẻ **Ask AI**: gõ "làm da sáng hơn một chút", "warm it up like late afternoon light", "làm nền tối đi để người nổi bật", "thêm nắng từ bên trái".
2. Kiểm: có dòng **AI sees** (cảnh, ánh sáng, người), danh sách thay đổi, **kết quả kiểm ✓ ↻ ✗** kèm số đo trước → sau; chỉ đổi ảnh khi bấm **Apply**, một bước Undo. AI hiểu đúng bao nhiêu trong số câu bạn thử? Câu nào sai chiều (ví dụ "làm da bớt vàng" mà ra ấm hơn)? Ghi lại câu thật để mở rộng bộ đo.
3. Lần đầu mỗi phiên chờ khoảng 10–25 giây (nạp mô hình), các lần sau 5–10 giây.

## 4. Lô xử lý riêng từng ảnh (GĐ1d19)
1. Thư viện: chọn 3 đến 6 ảnh **khác tình trạng** (tối, sáng, ngược sáng, có/không người) → **Edit selected (N)**.
2. Thử ba kiểu: (a) chỉ chọn chủ đề; (b) chỉ gõ câu "làm da sáng hơn một chút"; (c) cả hai. Giới hạn 25 ảnh.
3. Trang lô: thanh tiến độ, từng ảnh mở rộng được: **AI sees**, **What was done**, kết quả kiểm, dấu **Needs a look**. Kiểm: ảnh có người được chỉnh da, ảnh **không người** được báo "không áp dụng được phần da" chứ không bị chỉnh toàn ảnh; mỗi ảnh có chỉnh khác nhau theo tình trạng của nó.
4. **Open** một ảnh vào Editor (Recipe là phiên bản của lô; ở History có thể khôi phục bản trước), **Re-run** một ảnh, **Export all**.
5. Thời gian ước tính khoảng 40 giây mỗi ảnh (lô 3 ảnh đo được 123 giây). Bạn thấy chờ như vậy có chấp nhận được không?

Cho trợ lý biết: phần nào ổn, phần nào chưa, câu AI nào sai, ảnh nào chủ đề chưa tốt.
