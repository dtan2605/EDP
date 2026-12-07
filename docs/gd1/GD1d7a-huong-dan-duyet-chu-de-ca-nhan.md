# GĐ1d7a — Hướng dẫn duyệt chủ đề cá nhân bằng mắt (tiêu chí 8)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **bạn thấy tính năng có dễ dùng, tên và thông báo có tự nhiên, chủ đề lưu ra có cho kết quả giống ý bạn trên ảnh khác** là việc cảm nhận. Các kiểm tra tự động (API, quyền riêng từng người, giới hạn 50, trùng tên, Recipe không đổi khi xóa chủ đề, Chrome và Edge với RAW thật, axe) đã chạy riêng, xem `GD1d7a-results.md`.

Dùng **thư mục dữ liệu thử riêng** và **2 ảnh RAW** (ảnh A để chỉnh và lưu chủ đề, ảnh B để thử áp chủ đề). Ảnh chỉ xử lý trên máy này. Editor cần Chrome hoặc Edge có WebGPU.

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

**Lưu ý (sau d7b, d7c):** nút lưu trong Editor nay tên **+ Theme** (VI **+ Chủ đề**). Để khối "Describe a theme" ở bước ② tạo được chủ đề mới, máy chủ cần thêm `EDP_LLAMA_SERVER` và `EDP_LLM_MODEL` (đoạn lệnh dưới **không** đặt, nên bạn gặp "The theme describer is not available on the server"). Dùng `.\tools\api\start_review_server.ps1 -Port 18107 -Name g1d7a\manual` để đặt đủ.

1. **Dừng mọi `edp-api.exe` đang chạy** (Ctrl+C). Giao diện đã dựng sẵn ở `web\dist`.
2. Đặt môi trường:
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d7a\manual"
   $env:EDP_BIND = "127.0.0.1:18107"
   $env:EDP_WEB_DIR = "E:\Project\EDP\web\dist"
   $env:EDP_RAW_CLI = "E:\Project\EDP\target\release\edp-raw-cli.exe"
   $env:EDP_AUTO_CLI = "E:\Project\EDP\target\release\edp-auto.exe"
   $env:EDP_MODEL_DIR = "E:\Project\EDP\models"
   $env:EDP_MAX_DECODE_JOBS = "1"
   ```
3. Tạo quản trị (gõ mật khẩu hai lần), rồi chạy máy chủ (để cửa sổ mở):
   ```powershell
   target\debug\edp-api.exe create-admin --email ban@example.com
   target\debug\edp-api.exe serve
   ```
   Nếu `target\debug\edp-api.exe` chưa có hoặc cũ: `cargo build -j 1 -p edp-api --bin edp-api`.
4. Mở **Chrome** (rồi Edge nếu muốn) tại `http://127.0.0.1:18107/`, đăng nhập.

## 2. Thử (làm lần lượt)

**Lưu chủ đề từ Editor.** Tải 2 ảnh RAW. Mở ảnh A: chọn một chủ đề, **Apply theme**, sang bước ③ (Editor). Chỉnh vài thanh theo ý bạn (ví dụ Contrast, Saturation, Highlights, một chút Color grading hoặc đường cong). Bấm **Save as my theme** (cạnh liên kết đổi chủ đề). Gõ một tên, ví dụ "Phim ấm", bấm **Save**:
- có thông báo "Saved «Phim ấm». You can pick it at the theme step."? Có dòng "Not included (these belong to this photo only): …" nói rõ phần **không** được lưu (phơi sáng, cân bằng trắng, vùng, LUT) có dễ hiểu không?
- Lưu lần nữa **cùng tên** (hoặc đổi hoa thường): báo tên đã có? Tên rỗng hoặc chỉ dấu cách: báo lỗi?

**Dùng trên ảnh khác.** Quay về Thư viện, mở ảnh B, vào bước ② (chọn chủ đề):
- Có nhóm **My themes** với "Phim ấm" dưới 5 thẻ có sẵn? Thẻ **chưa** tự render xem trước (khác 5 thẻ có sẵn); bấm **Preview** mới tải ảnh: chờ bao lâu, có chấp nhận được không?
- Chọn "Phim ấm", **Apply theme**, sang bước ③: ảnh B có mang cái "chất" bạn đã chỉnh ở ảnh A không? Phơi sáng và cân bằng trắng của B vẫn tự động theo ảnh B (không bị chép từ A)? Có lớp Da và Nền tự động như các chủ đề có sẵn không (nếu ảnh có người)?

**Cập nhật chủ đề.** Quay lại ảnh B (đã áp "Phim ấm"), Editor, chỉnh thêm, bấm **Save as my theme**: có lựa chọn **Update «Phim ấm»** bên cạnh **Save as a new theme**? Chọn Update, lưu. Ảnh khác áp lại chủ đề: có đổi theo bản mới?

**Đổi tên và xóa.** Ở bước ②, nhóm My themes: **Rename** (gõ tên mới, Enter), **Delete** (hộp xác nhận): thông báo "Photos already edited with it keep their edits." đúng không: ảnh B đã áp chủ đề rồi xóa chủ đề, ảnh B **không đổi**?

**Riêng từng người (tùy chọn).** Tạo tài khoản người dùng thứ hai (Admin) và đăng nhập: **không thấy** chủ đề của bạn?

**Giới hạn 50.** Không cần thử tay (đã có test tự động); nếu thấy phiền ở chỗ nào (ví dụ 50 là ít hay nhiều), ghi lại.

**Ngôn ngữ.** Bấm **VI**: "Lưu thành chủ đề của tôi" và các thông báo có tự nhiên không? (Bản dịch do trợ lý viết, **cần bạn đọc**.)

**Chung.** Bàn phím (Tab, Enter, Esc) dùng được trong hộp Save, đổi tên, xóa? Chủ đề cá nhân có đúng nghĩa bạn mong ("cùng một phong cách cho nhiều ảnh") hay bạn muốn lưu cả phơi sáng hoặc vùng?

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử**:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d7a\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): phần nào dễ dùng hay rối, chủ đề lưu có cho kết quả như ý, chữ nào chưa tự nhiên, thiếu gì (ví dụ muốn lưu thêm phơi sáng, chia sẻ cho người khác, nhập xuất tệp). Cuối cùng chọn một: **duyệt**, **duyệt có điều kiện**, hoặc **chưa đạt**.

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 8 PASS, đóng GĐ1d7a, tiếp tục d7b (sinh chủ đề từ mô tả) |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn |
| Muốn lưu thêm phơi sáng, vùng | đổi quy tắc R3 của spec (cần cân nhắc: chủ đề dùng cho nhiều ảnh) |
| Muốn đổi bốn luật bảo vệ hoặc bỏ lớp da tự động | sửa `themes/personal-defaults.json` (ảnh hưởng mọi chủ đề cá nhân), ghi nhận |
| Muốn chia sẻ, nhập, xuất chủ đề | mở việc riêng (ngoài phạm vi BR-007 hiện tại) |
