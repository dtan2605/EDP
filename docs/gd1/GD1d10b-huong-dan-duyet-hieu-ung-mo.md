# Hướng dẫn duyệt bằng mắt: hiệu ứng làm mờ và phát sáng (GĐ1d10b)

Mục đích: xem 10 mẫu mới có **trông tự nhiên và dùng được** không, và còn thiếu công cụ nào.

## Chuẩn bị
1. Dừng `edp-api.exe` đang chạy (build bị chặn khi còn tiến trình này).
2. PowerShell tại thư mục dự án: `. E:\tools\edp-env.ps1`; dựng lại một lần: `cargo build -p edp-api --bin edp-api`, `cargo build --release -p edp-auto -p edp-raw --bin edp-auto --bin edp-raw-cli`, rồi `cd web; npm run build:wasm; npm run build`.
3. Chọn **cổng trống** (không dùng 18110, 18113, 18135, 18136, 18140, 18150 đến 18153, 18160, 18170 đến 18172): `.\tools\api\start_review_server.ps1 -Port 18173 -Name g1d10b\manual`.
4. Mở `http://127.0.0.1:18173`, đăng nhập, tải một ảnh **có người** và một ảnh **ngược sáng hoặc có vùng sáng**, áp một chủ đề, mở Editor (bước ③), nhóm **Effects** → "+ Add effect".

## Việc cần xem

| # | Làm | Kỳ vọng |
|---|---|---|
| 1 | **Glow** (ảnh có vùng sáng); kéo Radius, Threshold, Intensity | quầng sáng mềm quanh vùng sáng, không phủ lên vùng tối |
| 2 | **Soft focus**; hạ Intensity | ảnh mềm, mơ; lưu ý nó làm sáng ảnh |
| 3 | **Halation** | quầng đỏ cam quanh vùng cháy (như phim); đổi màu ở đĩa Color |
| 4 | **Background blur** (ảnh có người); thử Radius, đổi Area | nền mờ, người rõ; ghi chỗ mờ nhầm (bàn, đồ vật gần người) hoặc quầng ở viền tóc |
| 5 | **Light rays**; kéo núm nguồn lên mặt trời hoặc nguồn sáng, thử Length, Threshold | tia sáng tỏa từ nguồn, chỉ phần sáng |
| 6 | **Chromatic aberration**; Intensity | viền màu ở mép khung, mạnh dần ra góc, tâm không đổi |
| 7 | **Mist**, **Golden hour**, **Moody tint**, **Blue hour** | sương mờ phía dưới; ánh vàng cam một bên; tông trầm; sắc xanh lúc hoàng hôn |
| 8 | Xếp chồng (Glow + Halation + Rays), Move up/down, tắt/bật, Undo/Redo | thứ tự áp đúng |
| 9 | Ô **Command**: "thêm phát sáng", "blur the background", "xóa phông", "thêm tia sáng từ bên phải", "golden hour", "tông trầm", "bỏ glow" | bảng đề xuất đúng, chỉ áp khi bấm Apply |
| 10 | Xuất JPEG (bước ④) cả ảnh có hiệu ứng mờ | ảnh xuất khớp Editor; ghi thời gian chờ |

## Đã biết (đừng tính là lỗi mới)
- Background blur dùng mặt nạ Người thô: mờ cả vật gần người, viền tóc có quầng nhẹ.
- Light rays cần kéo núm nguồn đúng chỗ mới rõ.
- Soft focus làm sáng ảnh; Glow, Halation chỉ thấy khi ảnh có vùng sáng.
- Hiệu ứng làm trên không gian mã hóa (xấp xỉ khi xuất Display P3, AdobeRGB, ProPhoto, Rec.2020).
- `.cube`, chủ đề và chủ đề cá nhân không chứa hiệu ứng.
- Chế độ AI hiểu các mẫu mới ở lát d10d.

## Báo lại
"Ổn" hoặc nêu chỗ chưa ổn (ví dụ "glow còn yếu", "mist quá trắng", "thiếu mờ ống kính dạng đĩa").

## Dọn dẹp
Dừng máy chủ (Ctrl+C), xóa `target\review\g1d10b\manual` nếu không cần.
