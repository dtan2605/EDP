# Quy trình chạy lại dự án sau mỗi lần thay đổi

Tài liệu này dành cho môi trường thử nghiệm local trên Windows PowerShell 5.1.

> **Quan trọng về tài khoản:** quy trình chạy lại dùng cố định `-Name 'g1d11\manual'`, nên luôn dùng lại dữ liệu tại `target\review\g1d11\manual`. Build và khởi động máy chủ không xóa tài khoản cũ. Không đổi `-Name`, không xóa thư mục dữ liệu và không chạy `create-admin` thủ công nếu chưa được yêu cầu.

## 1. Dừng máy chủ cũ

Mở PowerShell tại `E:\Project\EDP`:

```powershell
$exePath = 'E:\Project\EDP\target\debug\edp-api.exe'
Get-CimInstance Win32_Process -Filter "Name = 'edp-api.exe'" |
  Where-Object { $_.ExecutablePath -eq $exePath } |
  ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
```

Kiểm tra cổng thử đã được giải phóng:

```powershell
Get-NetTCPConnection -LocalPort 18195 -State Listen -ErrorAction SilentlyContinue
```

Kết quả không có dòng nào là đúng.

## 2. Build backend

```powershell
Set-Location E:\Project\EDP
. E:\tools\edp-env.ps1
cargo build -j 1 -p edp-api --bin edp-api
```

Nếu cần tránh khóa hoặc xung đột thư mục target hiện tại:

```powershell
$env:CARGO_TARGET_DIR = 'E:\Project\EDP\target\d12'
cargo build -j 1 -p edp-api --bin edp-api
```

## 3. Build web

Mở PowerShell mới hoặc tiếp tục shell đã nạp môi trường:

```powershell
Set-Location E:\Project\EDP\web
$env:npm_config_cache = 'E:\tools\npm-cache'
. E:\tools\edp-env.ps1
npm run build
```

Lệnh này build WASM, kiểm tra TypeScript và tạo `web\dist`.

## 4. Chạy máy chủ thử cổng 18195

Mở một PowerShell riêng, chạy từ thư mục gốc:

```powershell
Set-Location E:\Project\EDP
.\tools\api\start_review_server.ps1 -Port 18195 -Name 'g1d11\manual' -AdminEmail ban@example.com
```

`-AdminEmail` chỉ được dùng nếu thư mục dữ liệu chưa tồn tại. Khi `target\review\g1d11\manual` đã có database, script không tạo database mới và không tạo lại tài khoản.

Giữ cửa sổ này mở. Máy chủ phục vụ tại:

```text
http://127.0.0.1:18195/
```

Kiểm tra nhanh từ PowerShell khác:

```powershell
Invoke-WebRequest http://127.0.0.1:18195/healthz
Invoke-WebRequest http://127.0.0.1:18195/
```

Truy cập `/v1/library` khi chưa đăng nhập trả `401 AUTH_REQUIRED` là đúng; sau khi đăng nhập mới kiểm tra thư viện.

## 5. Kiểm tra sau thay đổi

Web:

```powershell
Set-Location E:\Project\EDP\web
npm run typecheck
npm test -- --pool=threads --maxWorkers=1
npm run check:i18n
```

Backend:

```powershell
Set-Location E:\Project\EDP
. E:\tools\edp-env.ps1
cargo test -p edp-api --lib
```

Trước khi bàn giao:

```powershell
git diff --check
npx --prefix web playwright test --list
```

Không chạy Playwright toàn bộ nếu chưa chuẩn bị dữ liệu/mô hình và chưa xác nhận thời lượng chạy.

## 6. Dừng máy chủ sau khi kiểm tra

Nhấn `Ctrl+C` ở cửa sổ đang chạy `start_review_server.ps1`. Nếu cửa sổ đã đóng nhưng process còn lại, dùng lại lệnh dừng ở mục 1.

Không xóa `target\review\g1d11\manual` nếu chưa có yêu cầu rõ ràng, vì thư mục này chứa dữ liệu thử nghiệm local.

## Lưu ý

- Không commit trong quy trình này.
- Không sửa các file baseline `*-v0.15.md`.
- Không dùng `Set-Content -Encoding utf8`, `Out-File` hoặc `Add-Content` để ghi các file mã nguồn/tài liệu của dự án.
- Không gửi ảnh người dùng ra ngoài máy.

## Bảo vệ tài khoản cũ

- Không dùng `-Name` khác, ví dụ `-Name new-test`, nếu mục tiêu là đăng nhập bằng tài khoản cũ; mỗi tên là một thư mục dữ liệu riêng.
- Không xóa `target\review\g1d11\manual` nếu chưa có yêu cầu rõ ràng.
- Nếu cần sao lưu, chỉ sao chép database sau khi đã dừng máy chủ để tránh sao chép SQLite đang ghi WAL.
