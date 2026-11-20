# GĐ1d5a — Hướng dẫn thử tay `edp-api create-admin` và đăng nhập

Dành cho chủ dự án. Chỉ bạn làm được bước này vì lệnh hỏi mật khẩu **trực tiếp từ bàn phím** (đúng thiết kế đã chốt: không nhận mật khẩu qua tham số hay biến môi trường), nên môi trường tự động không gõ được.

## 1. Mục đích

Kiểm phần tương tác của `edp-api create-admin` (nhập mật khẩu hai lần, không hiện ký tự) và xác nhận bạn đăng nhập được bằng tài khoản vừa tạo trên một máy chủ thử. Dùng một thư mục dữ liệu **thử riêng** (không phải dữ liệu thật), nên xóa đi được.

## 2. Cách làm (PowerShell, từ `E:\Project\EDP`)

Dùng mật khẩu thử bất kỳ từ 10 ký tự trở lên (đừng dùng mật khẩu thật của bạn).

1. Nạp môi trường và đặt thư mục dữ liệu thử:
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d5a\manual"
   $env:EDP_BIND = "127.0.0.1:18081"
   ```
2. Tạo quản trị (gõ mật khẩu hai lần, màn hình không hiện ký tự):
   ```powershell
   target\debug\edp-api.exe create-admin --email ban@example.com
   ```
   Kỳ vọng: dòng `đã tạo hoặc cập nhật quản trị: ban@example.com`.
3. Thử các trường hợp lỗi (mỗi lần chạy lại lệnh ở bước 2):
   - gõ hai mật khẩu **khác nhau**: kỳ vọng `hai lần nhập mật khẩu không giống nhau`;
   - gõ mật khẩu **dưới 10 ký tự**: kỳ vọng `mật khẩu phải từ 10 đến 128 ký tự`.
4. Chạy máy chủ ở một cửa sổ PowerShell (cũng nạp môi trường và đặt hai biến như bước 1):
   ```powershell
   target\debug\edp-api.exe serve
   ```
5. Ở cửa sổ PowerShell khác, đăng nhập thử (thay mật khẩu bằng mật khẩu bạn vừa đặt):
   ```powershell
   $h = @{ "X-EDP-Request" = "1" }
   $body = @{ email = "ban@example.com"; password = "<mật khẩu bạn vừa đặt>" } | ConvertTo-Json
   Invoke-RestMethod -Method Post -Uri http://127.0.0.1:18081/v1/auth/login -Headers $h -ContentType "application/json" -Body $body -SessionVariable s
   Invoke-RestMethod -Uri http://127.0.0.1:18081/v1/auth/me -WebSession $s
   ```
   Kỳ vọng: lần đầu trả người dùng có `is_admin: True` và `must_change_password: False`; lần hai (`me`) trả đúng người đó. Đăng nhập với mật khẩu sai phải báo lỗi 401.
6. Dừng máy chủ (Ctrl+C ở cửa sổ chạy `serve`), rồi xóa dữ liệu thử:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d5a\manual
   ```

## 3. Báo tôi

Gửi "xong" cùng các ghi chú: lệnh `create-admin` có hiện/ẩn ký tự mật khẩu đúng không, hai lỗi ở bước 3 có đúng thông báo không, đăng nhập (bước 5) có đúng không, và có điều gì bất ngờ (thông báo lạ, lỗi) không.

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Tất cả đúng | ghi tiêu chí 9 phần tương tác PASS, đóng GĐ1d5a |
| Có lỗi hay thông báo lạ | điều tra nguyên nhân và báo bạn trước khi sửa hay khai báo giới hạn |
