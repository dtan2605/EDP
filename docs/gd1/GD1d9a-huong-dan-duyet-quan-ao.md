# GĐ1d9a — Hướng dẫn duyệt vùng "Quần áo" bằng mắt (tiêu chí 5)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **mặt nạ có bắt đúng quần áo của người trong ảnh thật của bạn không** (áo cổ cao, áo không tay, áo cùng màu da, ảnh toàn thân, ảnh nhiều người) là việc cảm nhận. Các kiểm tra tự động (Rust, giao diện, Chrome và Edge với RAW thật) xem `GD1d9a-results.md`.

Mặt nạ lấy từ **lớp "quần áo" (lớp 4) của model mặt nạ đang dùng** (cùng lần chạy với Da và Người, không thêm model). Đo trên 100 ảnh tổng hợp chân dung: IoU 0,916 (docs/spikes/S-13-results.md); **chưa đo trên RAW thật của bạn**.

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. **Dừng `edp-api.exe` đang chạy** (Ctrl+C ở cửa sổ máy chủ thử cũ; nó khóa tệp nên không build được).
2. Build máy chủ mới (đổi định dạng mặt nạ, thêm vùng và lớp tự động): `. E:\tools\edp-env.ps1; cargo build -j 1 -p edp-api --bin edp-api` và bản xuất file `cargo build --release -p edp-auto` (bản cũ không biết lớp `clothes`, xuất file sẽ lỗi).
3. Chạy: `.\tools\api\start_review_server.ps1 -Port 18125 -Name g1d9a\manual` (lần đầu hỏi tạo quản trị). Cổng 18113 và 18110 có thể đang bận do các lần duyệt trước nên dùng cổng khác. Mở `http://127.0.0.1:18125/` bằng Chrome hoặc Edge, đăng nhập, tải vài ảnh RAW có người (nên có cả ảnh cận mặt, ảnh toàn thân, ảnh áo sát màu da, ảnh nhiều người) và **ít nhất một ảnh không có người**.

## 2. Thử

**Lớp tự động sau mỗi lần áp chủ đề.** Mở một ảnh có người, chọn chủ đề, **Apply theme**, vào Editor (bước ③). Bộ chọn phạm vi có **năm** nút: Whole photo, Skin, Background, Person, **Clothes**. Thử cả 5 chủ đề (Studio Pro, Dreamy Muse, Neutral Muse, Elegant, Warm Film) và một chủ đề cá nhân: mỗi lần áp, nút **Clothes** có sẵn ngay (không phải tạo mới)? Ảnh không có người: Clothes cũng bị khóa như Skin, Background, Person, kèm thông báo rõ?

**Vùng có đúng quần áo không.** Chọn **Clothes**: lớp phủ tím hiện trên ảnh (bật "Show region" nếu chưa). Lớp phủ có phủ **áo, quần, váy, khăn, áo khoác** và **không** phủ da, mặt, tay? Phần **tóc** không nằm trong vùng này (model có lớp tóc riêng, chưa dùng). Ghi lại các ca sai: áo cổ cao hoặc không tay lẫn vào da, đồ trùng màu da, đồ chồng nhiều lớp, balo, mũ, kính, tay cầm đồ, ảnh nhiều người.

**Chỉnh theo vùng.** Với Clothes chọn: kéo **Exposure**, **Warmth**, **Saturation**, **Vibrance**, **HSL** và **Opacity**: chỉ quần áo đổi, da và nền giữ nguyên? Một bước **Undo** trả lại? Thử **Brush** (Add, Erase) để sửa chỗ model sai, rồi **Feather**, **Expand**, **Invert**.

**Lệnh câu chữ.** Ô Command ở chế độ Chỉnh tay: gõ "áo sáng hơn", "make the shirt brighter", "quần áo bớt bão hòa": bảng đề xuất ghi vùng **Clothes** (VI **Quần áo**), bấm Apply thì chỉ lớp quần áo đổi? (Chế độ AI chưa có vùng này.)

**Lớp tự động trung tính.** Ngay sau khi áp chủ đề, **ảnh có đổi gì không** so với trước khi có lớp Quần áo? Không: lớp chỉ có mặt nạ, chưa chỉnh gì (chủ đề chưa có mức chỉnh quần áo riêng).

**Xuất file.** Xuất JPEG một ảnh đã chỉnh vùng Clothes: ảnh tải về có đúng như thấy trong Editor?

**Ngôn ngữ.** Bấm **VI**: "Quần áo", thông báo "không có người", lệnh gõ tiếng Việt có tự nhiên?

**Chung.** Màu lớp phủ Quần áo (tím) có phân biệt được với Da, Nền, Người? Lần đầu chọn vùng chờ bao lâu (mô hình chạy CPU, như Da)?

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử:** `Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d9a\manual`

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): ảnh nào bắt đúng, ảnh nào sai, và mặt nạ **Tóc** có cần làm tiếp không; có muốn **mức chỉnh mặc định cho quần áo trong từng chủ đề** không (hiện lớp trung tính); có muốn **vùng này ở chế độ AI** không. Cuối cùng chọn **duyệt**, **duyệt có điều kiện** hoặc **chưa đạt**.

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 5 PASS, đóng GĐ1d9a |
| Vùng sai ở vài kiểu ảnh | đo lại trên ảnh đó, thử gộp lớp 5 hoặc làm mịn mép, hoặc để cọ sửa |
| Muốn mặc định chỉnh quần áo theo chủ đề | mở việc riêng (thêm mục `clothes` vào `subject` của `theme.json`, đổi `version`, so sánh bằng mắt) |
| Muốn Tóc | thêm mặt phẳng thứ tư và vùng Hair (S-13: IoU 0,81) |
| Muốn Quần áo ở chế độ AI | đổi prompt và schema d8a, làm bộ đo mới |
