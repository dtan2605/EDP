# Hướng dẫn duyệt bằng mắt: bộ hiệu ứng ánh sáng và sáng tạo (GĐ1d10a)

Mục đích: xem các hiệu ứng có **trông tự nhiên**, **đủ để sáng tạo** không, và thiếu công cụ nào. Vùng Tóc đã được gỡ theo yêu cầu của bạn.

## Chuẩn bị

1. Nếu đang có `edp-api.exe` chạy thì dừng nó (build bị chặn khi còn tiến trình này).
2. Trong PowerShell tại thư mục dự án:
   - `. E:\tools\edp-env.ps1`
   - dựng lại (một lần): `cargo build -p edp-api --bin edp-api`, `cargo build --release -p edp-auto -p edp-raw --bin edp-auto --bin edp-raw-cli`; `cd web; npm run build:wasm; npm run build`
   - chọn **cổng trống** (không dùng 18110, 18113, 18135, 18136, 18140, 18150 đến 18153): `.\tools\api\start_review_server.ps1 -Port 18160 -Name g1d10\manual`
3. Mở `http://127.0.0.1:18160`, đăng nhập, tải ảnh **có người** (và một ảnh không có người), áp một chủ đề, mở Editor (bước ③).

## Việc cần xem (nhóm **Effects** ở cột bên phải, bấm "+ Add effect")

| # | Làm | Kỳ vọng |
|---|---|---|
| 1 | Thêm **Sunlight** (Light), kéo Angle 0 → 360 | nắng chéo mềm từ phía nguồn sáng, đổi bên theo góc |
| 2 | Thêm **Rim light** (ảnh có người) | viền sáng ở mép người phía nguồn sáng; thử Width, Spread, Angle, Feather ở Area; ghi chỗ viền lem sang nền |
| 3 | Thêm **Halo** | quầng sáng quanh người, thiên về phía nguồn sáng, ít phủ lên mặt |
| 4 | Thêm **Spotlight**; kéo núm tròn trên ảnh | đĩa sáng mềm, núm đổi X, Y; thử Radius, Softness |
| 5 | Thêm **Light leak**, **Lens flare** | rò sáng màu ở mép; chói + vệt + bóng ma; kéo núm nguồn |
| 6 | Thêm **Vignette**, **Fade**, **Color gradient**, **Grain** | tối góc; phai matte; chuyển màu; hạt phim (nhìn ở 100% mới rõ) |
| 7 | Đổi **Blend** (add, screen, normal, multiply), **Color** (đĩa hue/sat + Value), **Opacity**, **Intensity** | đổi kiểu hòa trộn và màu đúng ý |
| 8 | Đổi **Area** (Skin, Background, Subject, Clothes), Invert, Feather | hiệu ứng chỉ nằm trong vùng đã chọn (lần đầu mất khoảng 25 giây để tìm vùng) |
| 9 | Xếp chồng nhiều hiệu ứng; Move up/down; xóa; tắt/bật | thứ tự áp đúng; Undo/Redo từng bước |
| 10 | Ô **Command**: "thêm hào quang ấm từ bên phải", "viền sáng mạnh hơn", "bỏ ánh nắng", "tối góc nhẹ", "thêm hạt phim", "lens flare from top right", "thêm rò sáng màu hồng" | bảng đề xuất đúng, chỉ áp khi bấm Apply, một bước Undo |
| 11 | Xuất ảnh JPEG (bước ④) | ảnh xuất có hiệu ứng, khớp những gì thấy ở Editor |

## Đã biết (đừng tính là lỗi mới)

- Mặt nạ Người 256×256 nên viền Rim có thể lem sang nền ở tóc mảnh.
- Hạt phim tính theo ô tương đối; ở xem trước nhỏ khó thấy.
- `.cube` **không** chứa hiệu ứng (như lớp vùng); chủ đề cá nhân không lưu hiệu ứng; áp lại chủ đề lên ảnh đã chỉnh sẽ cảnh báo và có thể xóa hiệu ứng.
- Chưa có: hiệu ứng làm mờ (Glow, Soft focus, Làm mờ nền, sắc sai, sương, tia sáng: lát d10b) và chế độ AI hiểu hiệu ứng (lát d10c). Lệnh hiệu ứng hiện chạy bằng bộ từ khóa cục bộ ở ô Command.
- Recipe nào đã có lớp Tóc (tạo lúc thử d9b) sẽ không còn đọc được; báo tôi nếu ảnh nào lỗi vì việc này.

## Báo lại

Nói "ổn" hoặc nêu chỗ chưa ổn (ví dụ "rim bị lem vào nền ở ảnh X", "thiếu công cụ làm mờ nền", "muốn thêm mẫu …").

## Dọn dẹp

Dừng máy chủ (Ctrl+C), xóa `target\review\g1d10\manual` nếu không cần.
