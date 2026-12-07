# Hướng dẫn duyệt bằng mắt — GĐ1d23 xác thực v2 (CR-008)

Ngày viết: 2026-12-04. Tài liệu này chỉ để chủ dự án duyệt bằng mắt; không phải yêu cầu đã duyệt.

## 1. Cần duyệt điều gì

CR-008 (baseline v0.15 APPROVED, DEC-047) đã được cài trong GĐ1d23:

- **FR-046 — lời mời một lần:** quản trị phát lời mời theo email; người được mời mở liên kết, đặt mật khẩu, có tài khoản. Không có đăng ký công khai.
- **FR-047 — MFA TOTP:** quản trị **bắt buộc** bật ở lần đăng nhập đầu; người dùng thường tùy chọn; có 10 mã khôi phục dùng một lần; quản trị đặt lại MFA của người khác được.
- **FR-048 — JWT cho client ngoài:** access token 15 phút, refresh token 30 ngày xoay vòng. Giao diện web **vẫn dùng cookie** như trước.
- **Rate limit bốn lớp** (Q-028) và nhật ký hoạt động mở rộng.

Cần xem: luồng có dễ hiểu không, chữ tiếng Anh/tiếng Việt có ổn không, có chỗ nào bắt người dùng làm thừa không.

## 2. Chuẩn bị

Máy chủ thử phải build lại vì `edp-api` đổi nhiều:

```powershell
. E:\tools\edp-env.ps1
cd E:\Project\EDP
# Dừng edp-api.exe đang chạy (nếu có) — nó khóa tệp khi build
Get-Process edp-api -ErrorAction SilentlyContinue | Stop-Process -Force
cargo build -j 1 -p edp-api --bin edp-api
cd web
$env:npm_config_cache = "E:\tools\npm-cache"
npm run build        # cần . E:\tools\edp-env.ps1 trước (wasm-bindgen)
```

Xóa dữ liệu thử cũ để bắt đầu sạch:

```powershell
Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d23 -ErrorAction SilentlyContinue
```

Chạy máy chủ thử:

```powershell
cd E:\Project\EDP
.\tools\api\start_review_server.ps1 -Port 18210 -Name g1d23 -AdminEmail ban@example.com
```

Script đã đặt `EDP_JWT_KEY`, `EDP_MFA_KEY`, `EDP_PUBLIC_BASE_URL` (khóa cố định **chỉ để thử**). Lần đầu nó hỏi mật khẩu quản trị (gõ hai lần, tối thiểu 10 ký tự). Mở `http://127.0.0.1:18210/`.

> Nếu đã có `EDP_SMTP_URL` + `EDP_SMTP_FROM` trong môi trường thì thư mời được gửi thật; chưa có thì giao diện vẫn hiện liên kết để sao chép (đúng thiết kế, không phải lỗi).

## 3. Kịch bản 1 — quản trị đăng nhập lần đầu, bắt buộc bật MFA

1. Đăng nhập bằng email quản trị và mật khẩu vừa tạo.
2. **Kỳ vọng:** không vào Thư viện ngay mà chuyển tới màn hình bật MFA. Trang hiện khóa bí mật (secret), liên kết `otpauth://` và **10 mã khôi phục**. Có nút sao chép khóa, sao chép mã, tải mã.
3. Mở ứng dụng xác thực trên điện thoại (Google Authenticator, Microsoft Authenticator, Authy…), thêm tài khoản bằng cách quét/nhập liên kết `otpauth://` hoặc nhập tay khóa bí mật.
4. Nhập mã 6 chữ số đang hiện, bấm xác nhận.
5. **Kỳ vọng:** vào Thư viện. Vào **Account** (menu người dùng) thấy MFA = On và ghi chú "bắt buộc với quản trị".

Điều cần để ý: mã khôi phục có đọc và cất được không; có chỗ nào làm mất mã khôi phục mà không cảnh báo không.

## 4. Kịch bản 2 — đăng nhập lại bằng mã

1. Đăng xuất.
2. Đăng nhập lại bằng email + mật khẩu.
3. **Kỳ vọng:** màn hình nhập mã MFA (không phải màn hình bật MFA). Nhập mã hiện tại → vào Thư viện.

**Lưu ý khi thử:** mã TOTP gắn với bước 30 giây và hệ thống **không nhận lại một bước đã dùng**. Nếu vừa đăng nhập xong mà đăng xuất rồi đăng nhập lại ngay trong cùng 30 giây, hãy đợi sang bước kế tiếp (hoặc dùng mã của bước kế tiếp) thay vì kết luận là lỗi. Đây là chống dùng lại mã (replay) theo thiết kế.

4. Thử nhập sai mã một lần: **kỳ vọng** báo mã không đúng, vẫn ở màn hình MFA, nhập lại được.

## 5. Kịch bản 3 — phát lời mời và nhận lời mời

1. Vào **Administration** (menu người dùng).
2. **Kỳ vọng:** thấy bảng người dùng có cột MFA, và khu "Invitations".
3. Nhập một email mới (ví dụ `thu@example.com`), bấm mời.
4. **Kỳ vọng:** dòng xác nhận có email, ghi rõ đã gửi thư hay chưa, và **liên kết đầy đủ** kèm nút sao chép. Dòng lời mời mới xuất hiện trong danh sách với trạng thái "pending" và hạn 7 ngày.
5. Sao chép liên kết, mở trong cửa sổ ẩn danh (Ctrl+Shift+N). Liên kết dạng `http://127.0.0.1:18210/register#<mã>`.
6. **Kỳ vọng:** màn hình đặt mật khẩu, không hỏi mã lời mời (mã nằm trong phần `#` của liên kết nên không lên máy chủ).
7. Đặt mật khẩu (tối thiểu 10 ký tự). **Kỳ vọng:** tạo tài khoản và vào Thư viện luôn; đây là người dùng thường, không bị ép MFA.
8. Mở lại đúng liên kết đó ở cửa sổ khác: **kỳ vọng** báo lời mời không hợp lệ hoặc đã dùng (không tạo thêm tài khoản).

## 6. Kịch bản 4 — người dùng thường tự bật rồi tắt MFA

1. Đang đăng nhập bằng tài khoản vừa nhận lời mời, vào **Account**.
2. **Kỳ vọng:** MFA = Off, có nút bật. Bật → làm như kịch bản 1 (bước 2 đến 5).
3. Đăng xuất, đăng nhập lại: **kỳ vọng** phải qua bước mã MFA.
4. Vào Account, tắt MFA: cần nhập **mật khẩu và mã TOTP**. **Kỳ vọng:** tắt xong, đăng nhập lại không hỏi mã nữa.

## 7. Kịch bản 5 — quản trị đặt lại MFA và thu hồi lời mời

1. Đăng nhập lại bằng tài khoản quản trị (nhớ bước TOTP).
2. Vào Administration, ở dòng của người dùng thường bấm **đặt lại MFA**.
3. **Kỳ vọng:** có hộp xác nhận; xong thì cột MFA của người đó chuyển Off.
4. Ở dòng của chính quản trị, nút đặt lại MFA **không cho dùng** (không tự đặt lại của mình).
5. Tạo một lời mời mới rồi bấm thu hồi. **Kỳ vọng:** trạng thái chuyển "revoked"; mở liên kết đó thì bị từ chối.

## 8. Kịch bản 6 (tùy chọn) — JWT cho client ngoài

Chỉ để xem có hoạt động; giao diện web không dùng JWT.

```powershell
$body = @{ email = "thu@example.com"; password = "<mat khau>" } | ConvertTo-Json
$tok = Invoke-RestMethod -Method Post -Uri http://127.0.0.1:18210/v1/auth/token -ContentType "application/json" -Body $body
$tok | ConvertTo-Json -Depth 3     # co access_token, refresh_token, expires_in
Invoke-RestMethod -Uri http://127.0.0.1:18210/v1/auth/me -Headers @{ Authorization = "Bearer $($tok.access_token)" }
```

**Kỳ vọng:** lấy được `/v1/auth/me` bằng Bearer mà không cần cookie. Nếu tài khoản có MFA, lệnh `/v1/auth/token` đầu tiên trả vé (`mfa_required`, `ticket`) và phải gọi lại với `{ticket, otp}`.

## 9. Kịch bản 7 (tùy chọn) — rate limit

Không cần thử nếu thấy phiền: bộ e2e thật đã kiểm 21 lần đăng nhập liên tiếp → lần thứ 21 trả 429 và tiêu đề `Retry-After`. Nếu muốn tự thấy, gõ sai mật khẩu hơn 20 lần trong một phút từ cùng một máy; **kỳ vọng** từ lần vượt trần trở đi trả lỗi "quá nhiều yêu cầu, thử lại sau". Cửa sổ reset sau tối đa 60 giây. **Đừng đặt `EDP_RATE_LIMIT_DISABLED`** khi thử việc này.

## 10. Điều cần ghi nhận

- Luồng bật MFA có dễ hiểu với người chưa dùng ứng dụng xác thực bao giờ không.
- Lời mời: quản trị có biết cần gửi liên kết bằng cách nào khi chưa có SMTP không.
- Chữ tiếng Anh và tiếng Việt (đổi ngôn ngữ ở menu): có câu nào tối nghĩa hoặc dịch sai không.
- Có bước nào bắt làm thừa, hoặc thiếu lối thoát (ví dụ quên mã khôi phục) không.
- Giao diện Administration có đủ gọn để dùng với khoảng 10 người không.

## 11. Dọn dẹp sau khi duyệt

```powershell
Get-Process edp-api -ErrorAction SilentlyContinue | Stop-Process -Force
Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d23 -ErrorAction SilentlyContinue
```

Ghi chú: khóa `EDP_JWT_KEY`/`EDP_MFA_KEY` trong `start_review_server.ps1` là khóa cố định **chỉ cho máy chủ thử trên máy này**; khi vận hành thật phải tạo khóa mới và giữ bí mật (xem `docs/ops/deployment.md`).
