# Hướng dẫn duyệt bằng mắt: vùng Tóc (GĐ1d9b)

> **ĐÃ GỠ 2026-11-24 theo yêu cầu của chủ dự án ("bỏ phần tóc"), thực hiện ở GĐ1d10 Task 1.** Tài liệu giữ lại để lưu lịch sử; mã đã hoàn tác về trạng thái sau GĐ1d9a (`EDPMASKS` version 2).

Mục đích: xem vùng **Tóc** có bắt đúng tóc trên ảnh thật của bạn không, và chỉnh vùng đó có ổn không.

## Chuẩn bị

1. Nếu đang có `edp-api.exe` chạy thì dừng nó (build bị chặn khi còn tiến trình này).
2. Trong PowerShell tại thư mục dự án:
   - `. E:\tools\edp-env.ps1`
   - dựng lại (một lần): `cargo build -p edp-api --bin edp-api`, `cargo build --release -p edp-auto -p edp-raw --bin edp-auto --bin edp-raw-cli`; `cd web; npm run build:wasm; npm run build`
   - chọn **cổng trống** (không dùng 18110, 18113, 18135, 18136): `.\tools\api\start_review_server.ps1 -Port 18140 -Name g1d9b\manual`
3. Mở `http://127.0.0.1:18140`, đăng nhập, tải ảnh **có người, thấy rõ tóc**, áp một chủ đề, mở Editor (bước ③).

## Việc cần xem

| # | Làm | Kỳ vọng |
|---|---|---|
| 1 | Ở "Area to adjust" thấy 6 nút: Whole photo, Skin, Background, Subject, Clothes, **Hair** | đủ 6 nút |
| 2 | Chọn **Hair** (lần đầu mất vài chục giây để tìm vùng) | lớp phủ teal bao đúng tóc; không tràn nhiều sang nền hay da |
| 3 | Kéo **Exposure** lên/xuống | chỉ tóc sáng/tối đi, phần còn lại giữ nguyên |
| 4 | Thử tóc mảnh, tóc bay, tóc sát nền; ảnh có mũ hoặc khăn | ghi chỗ bắt sai (đã biết IoU 0,81) |
| 5 | Dùng cọ **Erase/Add** và **Feather** sửa mép tóc | sửa được |
| 6 | Gõ ở ô Command: "tóc tối hơn" hoặc "make the hair darker", bấm Apply | đề xuất vùng Tóc, Exposure giảm; Undo một bước |
| 7 | Áp lại chủ đề | **không** có lớp Tóc tự động (chỉ Skin, Background, Clothes); Tóc chỉ có khi bạn chọn |

## Báo lại

Chỉ cần nói "ổn" hoặc nêu chỗ chưa ổn (ví dụ "tóc bị lẹm vào nền ở ảnh X", "muốn Tóc có sẵn mỗi lần áp chủ đề như Quần áo").

## Dọn dẹp

Dừng máy chủ (Ctrl+C hoặc đóng cửa sổ), xóa `target\review\g1d9b\manual` nếu không cần.
