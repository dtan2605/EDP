# GĐ1d7c — Hướng dẫn duyệt "dò chủ đề có sẵn" và nút "+ Theme" bằng mắt

Dành cho chủ dự án. Chỉ bạn làm được bước này: **câu bạn hay gõ có khớp đúng chủ đề không, có khớp nhầm không, nút "+ Theme" có dễ thấy và đúng ý bạn không** là việc cảm nhận. Kiểm tra tự động (khớp, không khớp, cô lập theo người dùng, chạy khi chưa có mô hình, Chrome và Edge) xem `GD1d7c-results.md`.

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. **Dừng `edp-api.exe` cũ** (Ctrl+C ở cửa sổ đang chạy máy chủ thử d7a; nó khóa tệp nên không build được khi còn chạy). Giao diện đã dựng sẵn ở `web\dist`.
2. Build máy chủ mới (cần vì có API `POST /v1/themes/match`): `. E:\tools\edp-env.ps1; cargo build -j 1 -p edp-api --bin edp-api`
3. Chạy bằng script (đặt đủ biến, kể cả mô hình tạo chủ đề; lần đầu hỏi tạo quản trị, gõ mật khẩu hai lần):
   ```powershell
   .\tools\api\start_review_server.ps1 -Port 18110 -Name g1d7c\manual
   ```
4. Mở **Chrome** hoặc **Edge** tại `http://127.0.0.1:18110/`, đăng nhập, tải 1 đến 2 ảnh RAW.

## 2. Thử

**Dò chủ đề có sẵn (bước ② chọn chủ đề → khối Describe a theme).** Gõ rồi bấm **Generate**:
- "nắng chiều vàng ấm", "nang chieu vang am", "warm golden hour", "ảnh phim ấm áp" → hiện "Mô tả của bạn khớp với chủ đề có sẵn «Warm Film/Phim ấm»" **ngay lập tức** (không chờ mô hình)? Bấm **Dùng chủ đề này**: thẻ Warm Film được chọn sẵn (chưa áp), ô nhập được xóa?
- Bấm **Tạo chủ đề mới** thay vì dùng: hệ thống sinh chủ đề mới theo câu của bạn (chờ khoảng 10 giây như d7b)?
- Câu riêng của bạn ("đen trắng tương phản cao", "u ám mưa chiều, lạnh và trầm", "soft and sunny summer day"): **không** khớp, đi thẳng sang tạo mới?
- Ghi lại **câu nào khớp nhầm** (khớp một chủ đề không đúng ý) hoặc **nên khớp mà không khớp**. Từ khóa nằm ở `themes\theme-keywords.json` (sửa được, tôi chỉnh theo nhận xét của bạn).
- Chủ đề **cá nhân** của bạn: gõ đúng tên (ví dụ "cà phê sáng") → khớp chủ đề đó? (Chủ đề cá nhân chỉ khớp theo tên.)

**Nút "+ Theme" ở Editor (bước ③).** Mở một ảnh đã áp chủ đề, vào Editor, kéo các thanh tông, màu, chi tiết theo ý, bấm **+ Theme** ở thanh công cụ (cạnh "Change theme"): hộp thoại đặt tên, lưu thành chủ đề cá nhân → sang bước ② thấy nó trong My themes → áp cho ảnh khác. Nút có **dễ thấy** và đúng ý "kéo thanh rồi thêm theme"? Vị trí và tên "+ Theme" hợp chưa, hay bạn muốn nút ở chỗ khác (ví dụ ngay ở bước chọn chủ đề)?

**Ngôn ngữ.** Bấm **VI**: "Dùng chủ đề này", "Tạo chủ đề mới", "+ Chủ đề", thông báo có tự nhiên? (Bản dịch do trợ lý viết, cần bạn đọc.)

**Lỗi cũ.** Tắt máy chủ, chạy lại **không** dùng script (thiếu mô hình) rồi gõ một câu không khớp: thông báo có nói rõ "chưa cài mô hình, chủ đề có sẵn vẫn dùng được" và câu như "nắng chiều vàng ấm" vẫn dùng được nhờ dò?

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử:** `Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d7c`

## 3. Báo tôi

Gửi nhận xét bằng lời của bạn (tôi ghi nguyên văn): câu nào khớp đúng, khớp nhầm, bỏ sót; nút "+ Theme" ổn hay muốn đổi; chữ nào chưa tự nhiên. Cuối cùng chọn **duyệt**, **duyệt có điều kiện** hoặc **chưa đạt**.

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 4 PASS, đóng GĐ1d7c |
| Khớp nhầm hoặc bỏ sót | sửa `themes\theme-keywords.json` hoặc ngưỡng 3/4, thêm test cho câu đó |
| Muốn dò bằng mô hình thay vì từ khóa | mở việc riêng (cần đo như S-12, chậm hơn 10 giây) |
| Muốn nút "+ Theme" ở chỗ khác hoặc luồng "tạo rồi kéo" ngay từ bước chọn chủ đề | brainstorm riêng (cần quyết định luồng) |
