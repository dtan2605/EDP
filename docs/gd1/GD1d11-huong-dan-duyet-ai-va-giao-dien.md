# Hướng dẫn duyệt bằng mắt: AI hiểu ngữ cảnh (GĐ1d11a) và giao diện Editor mới (GĐ1d11b)

## Chuẩn bị
1. Dừng `edp-api.exe` đang chạy (build bị chặn khi còn tiến trình này).
2. PowerShell tại thư mục dự án: `. E:\tools\edp-env.ps1`; dựng lại: `cargo build -p edp-api --bin edp-api`, `cargo build --release -p edp-auto -p edp-raw --bin edp-auto --bin edp-raw-cli`, rồi `cd web; npm run build:wasm; npm run build`.
3. Chọn **cổng trống** (không dùng 18110, 18113, 18135, 18136, 18140, 18150 đến 18153, 18160, 18170 đến 18194): `.\tools\api\start_review_server.ps1 -Port 18195 -Name g1d11\manual`.
4. Mở `http://127.0.0.1:18195`, đăng nhập, tải một ảnh có người, áp một chủ đề, vào bước ③.

## A. Giao diện Editor mới
| # | Xem | Kỳ vọng |
|---|---|---|
| 1 | Bố cục lúc mở | Ảnh lớn chiếm gần hết màn hình; bên phải 5 thẻ: **Ask AI, Adjust, Regions, Effects, History**; thanh trên một hàng: tên ảnh, Undo, Redo, Before, Reset to auto, trạng thái lưu, Export |
| 2 | Thẻ **Ask AI** | Dòng chủ đề (Change theme, + Theme), ô nhập, nút Ask AI, các chip gợi ý (Brighten, Warmer...); không còn công tắc chế độ |
| 3 | Thẻ **Adjust** | Các thanh cơ bản ở đầu; mục "Quick command" (lệnh từ khóa) thu gọn; nâng cao (đường cong, HSL, color grading, chi tiết) ở dưới tiêu đề "More" |
| 4 | Thẻ **Regions** | Thẻ lớn có biểu tượng: Whole photo, Skin, Background, Person, Clothes, New area |
| 5 | Thẻ **Effects** | Lưới 20 hiệu ứng chia nhóm Light và Look, bấm là thêm |
| 6 | Thẻ **History** | Danh sách các lần lưu, khôi phục được |
| 7 | Ô nổi dưới ảnh | Chỉ hiện khi đang ở thẻ khác Ask AI; gõ rồi Enter là hỏi AI |
| 8 | Phím tắt | `Alt+1` đến `Alt+5` chuyển thẻ; `\` giữ Before; `+ - 0 1` phóng ảnh |
| 9 | Thu nhỏ cửa sổ | 1280 và 1024 px: không có thanh cuộn của trang, các nút gọn thành biểu tượng |
| 10 | Tiếng Việt | Bật VI: mọi nhãn mới đều có bản dịch |

Điều cần cho biết: có thấy dễ hiểu hơn không, thẻ nào còn rối, muốn đổi tên thẻ hoặc vị trí công cụ nào.

## B. AI hiểu ngữ cảnh
Dùng thẻ **Ask AI**. Thử trên ảnh tối, ảnh có người, ảnh ngược sáng:
| # | Gõ | Kỳ vọng |
|---|---|---|
| 1 | "sửa ảnh này" / "make it look better" | AI tự chọn 1 đến 3 việc lớn nhất theo ảnh (ảnh tối thì tăng sáng...), kèm **lý do** từng bước và dòng "What the AI saw" |
| 2 | "ảnh tối quá", "her face is too dark", "nền gây xao nhãng" | Chọn đúng thanh và đúng vùng (da/nền) theo thông tin ảnh |
| 3 | "make it brighter" trên ảnh đã sáng | Vẫn **tăng** (lệnh tường minh thắng báo cáo) |
| 4 | "làm cho ảnh hoài cổ", "cinematic" | Chọn tông và hiệu ứng hợp tâm trạng |
| 5 | "what is chromatic aberration?", "swap the sky" | Không đổi gì, báo không làm được |
| 6 | Tắt mô hình (không cần) | Nếu AI không sẵn sàng sẽ có thông báo và dùng bộ từ khóa |
| 7 | Tốc độ | Mọi câu qua mô hình: vài giây; lần đầu có thể 10 đến 25 giây |
| 8 | Apply, Undo, Lịch sử | như trước (một bước Undo) |

**Quan trọng nhất:** ghi lại **câu thật của bạn mà AI hiểu sai** kèm điều bạn muốn ("câu X ra Y, tôi muốn Z"); những câu này sẽ vào bộ đo. Số đo hiện tại trên bộ mù của trợ lý: 33/40 (82,5%), ngang với prompt cũ; mô hình 4B vẫn sai ở một số cách diễn đạt lạ.

## Đã biết (đừng tính là lỗi mới)
- Không có ảnh chụp "trước" của thiết kế để so; ảnh chụp thử ở `target\review\g1d11\shots`.
- Ở cửa sổ rất hẹp (< 1024 px) bảng thành khối dưới ảnh và trang cuộn.
- Màu, cỡ chữ, tên thẻ, chip gợi ý là đề xuất của trợ lý.
- Hiệu ứng, vùng, cọ... giữ nguyên chức năng; chỉ đổi vị trí.

## Dọn dẹp
Dừng máy chủ (Ctrl+C), xóa `target\review\g1d11\manual` nếu không cần.
