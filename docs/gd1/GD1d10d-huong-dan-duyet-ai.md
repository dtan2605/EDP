# Hướng dẫn duyệt bằng mắt: chế độ AI chính xác và nhanh (GĐ1d10d)

Mục đích: xem chế độ AI có **hiểu đúng ý bạn**, **đủ nhanh**, và không làm bậy khi gặp câu hỏi hay yêu cầu ngoài khả năng không. Đây là phần quan trọng nhất cần câu thật của bạn.

## Chuẩn bị
1. Dừng `edp-api.exe` đang chạy (build bị chặn khi còn tiến trình này).
2. PowerShell tại thư mục dự án: `. E:\tools\edp-env.ps1`; dựng lại một lần: `cargo build -p edp-api --bin edp-api`, `cargo build --release -p edp-auto -p edp-raw --bin edp-auto --bin edp-raw-cli`, rồi `cd web; npm run build:wasm; npm run build`.
3. Chọn **cổng trống** (không dùng 18110, 18113, 18135, 18136, 18140, 18150 đến 18153, 18160, 18170 đến 18183): `.\tools\api\start_review_server.ps1 -Port 18184 -Name g1d10d\manual` (script đặt sẵn `EDP_LLAMA_SERVER` và `EDP_LLM_MODEL`).
4. Mở `http://127.0.0.1:18184`, đăng nhập, tải ảnh, áp một chủ đề, mở Editor (bước ③), bật **AI edit**.

## Việc cần xem

| # | Gõ | Kỳ vọng |
|---|---|---|
| 1 | Câu đơn giản bằng từ khóa: "make it brighter", "tăng độ tương phản", "thêm hào quang ấm từ bên phải" | đề xuất hiện **ngay** (dưới 1 giây), ghi "Understood by the on-device keyword matcher", nhãn **local** |
| 2 | Tiếng Việt **không dấu**: "giam do tuong phan", "tang do bao hoa", "lam anh am ap hon" | đúng thanh, **không** có đề xuất màu đỏ/cam chen vào |
| 3 | Câu diễn đạt lạ: "ảnh trông buồn quá, làm cho tươi vui lên", "the picture feels gloomy, cheer it up" | chờ vài giây (mô hình), đề xuất nhãn **AI**; thử xem có hợp lý không; **ghi lại câu mô hình hiểu sai** |
| 4 | Câu nửa từ khóa nửa lạ: "da sáng hơn và cho ảnh cảm giác mơ mộng" | có cả nhãn local và AI |
| 5 | Hiệu ứng mới: "blur the background", "xóa phông", "thêm tia sáng từ góc phải trên", "golden hour", "tông trầm", "thêm sương mù ở dưới" | đúng mẫu, đúng hướng và màu |
| 6 | Câu hỏi: "what is chromatic aberration?", "tại sao ảnh bị tối?" | báo "looks like a question", **không** đổi gì |
| 7 | Ngoài khả năng: "swap the sky", "xóa người", "cắt ảnh vuông", "thêm chữ", "make me look younger" | báo "chỉ chỉnh tông, màu, vùng, hiệu ứng ánh sáng", **không** đổi gì |
| 8 | "bỏ hào quang", "giảm bớt rò sáng" (sau khi đã thêm) | "bỏ" thì xóa hiệu ứng, "giảm bớt" thì **giảm** (không xóa) |
| 9 | Tốc độ: lần AI đầu tiên (nguội), rồi câu thứ hai ngay sau; đợi 6 phút rồi hỏi lại | nguội chậm hơn (khoảng 10 đến 25 giây), sau đó vài giây; sau 5 phút rảnh mô hình tự tắt |
| 10 | Apply, Undo, Lịch sử | như các chế độ trước |

## Đã biết (đừng tính là lỗi mới)
- Mô hình 4B có thể sai ở câu lạ; lai chỉ che lỗi màu, hướng, chiều, câu hỏi, ngoài khả năng.
- Danh sách chặn câu hỏi và ngoài khả năng hữu hạn; câu lịch sự có dấu hỏi mở đầu bằng từ để hỏi bị coi là câu hỏi.
- "quầng sáng" có thể ra Glow thay vì Halo; "bluer", "less saturated blue sky" chưa hiểu cục bộ.
- Trong lúc mô hình chạy sẵn nó giữ khoảng 3 GB VRAM; bắt đầu xuất ảnh thì nó bị tắt.

## Báo lại
Nói "ổn" hoặc nêu từng câu sai kèm điều bạn muốn (ví dụ "câu X ra Y, tôi muốn Z"). Những câu này sẽ vào bộ đo.

## Dọn dẹp
Dừng máy chủ (Ctrl+C), xóa `target\review\g1d10d\manual` nếu không cần.
