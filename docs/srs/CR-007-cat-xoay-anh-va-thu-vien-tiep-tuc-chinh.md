# CR-007 — Cắt và xoay ảnh; Thư viện có khu "Tiếp tục chỉnh sửa" và bố cục dễ dùng hơn

**Trạng thái: Approved theo yêu cầu trực tiếp của chủ dự án 2026-11-26** (nguyên văn bên dưới; chủ dự án đang dặn "tự duyệt" từ 2026-11-20). Baseline v0.13 cập nhật lên **v0.14 nháp**; câu duyệt G5 ("DUYỆT BRD+SRS v0.14") chưa có (đưa vào danh sách câu hỏi, không chặn thực thi).

Nguồn (SRC-024, nguyên văn): "thêm tính năng crop ảnh và xoay độ, sắp xếp giao diện lại cho hợp lý, thiết kế lại cả giao diện trang chủ dễ hiểu dễ thao tác hơn, thêm giúp tôi một khu vực là tiếp tục chỉnh ảnh tức là các ảnh đã có theme rồi để biết được ảnh nào đang chỉnh sửa ảnh nào là ảnh mới".

## Thay đổi
1. **FR-044 (mới, Must) — Cắt và xoay ảnh:** người dùng cắt ảnh (khung tự do hoặc theo tỷ lệ có sẵn), xoay theo bước 90° và chỉnh nghiêng theo độ (−45 đến +45); không phá ảnh gốc, lưu trong Recipe (có lịch sử, hoàn tác); xem trước ở Editor; áp ở ảnh xem trước của máy chủ, ảnh thu nhỏ, và mọi tệp xuất.
2. **FR-045 (mới, Must) — Thư viện phân biệt ảnh mới và ảnh đang chỉnh:** Thư viện có khu **Tiếp tục chỉnh sửa** (ảnh đã có Recipe: chủ đề đã dùng, lần chỉnh gần nhất, cách chỉnh gần nhất) xếp theo thời điểm chỉnh gần nhất, và khu **Ảnh mới** (chưa có chủ đề); mỗi thẻ có hành động rõ ràng; trạng thái trống có hướng dẫn.
3. **GOAL-008 (BRD, mới):** người dùng mới thao tác được ngay không cần hướng dẫn, và nhìn Thư viện biết ngay việc tiếp theo.
4. **DEC-042:** chủ dự án yêu cầu CR-007. Cùng đợt phản hồi, chủ dự án đã nhận xét chủ đề Studio, Dreamy, Neutral (chỉnh tham số `theme.json`, version mới, không phải thay đổi yêu cầu) và chấp nhận thời gian chờ lô khoảng 40 giây mỗi ảnh (câu hỏi mở của CR-006 đã trả lời).

## Đánh giá tác động
- **Scope:** thêm cắt/xoay (trước đây chưa nằm trong yêu cầu nào, chưa bị loại trừ); thêm khu "Tiếp tục chỉnh sửa".
- **Architecture:** trường mới `Recipe.geometry` (`rotate90`, `angle`, `crop {cx, cy, w, h}`); phép hình học áp **sau khi render** (cuối pipeline), nên lớp vùng, mặt nạ, xóa vật thể, hiệu ứng vẫn ở tọa độ ảnh đầy đủ; Editor chỉ phủ khung cắt và hiện kết quả ở thẻ Crop; API danh sách ảnh thêm `edited_at`, `edit_label`.
- **Security/Privacy:** không đổi.
- **Testing:** đối chiếu numpy độc lập cho phép xoay và cắt (lấy mẫu bicubic Catmull-Rom); xuất TIFF 16-bit kích thước đúng; e2e Playwright; axe.
- **Cost/Timeline:** ba lát: d20 (sửa AI cho "da", chỉnh chủ đề), d21 (Thư viện), d22 (cắt và xoay).
- **Rủi ro còn lại:** xuất ảnh lớn có xoay cần thêm một bộ đệm ảnh (bộ nhớ); lát d22 chưa làm cắt theo ý "Before/After" (ảnh "Trước" có thể chưa cắt).

## Câu hỏi cho chủ dự án (không chặn thực thi)
1. (P0) Câu duyệt G5 cho v0.14: "DUYỆT BRD+SRS v0.14".
2. (P2) Tỷ lệ cắt có sẵn: Original, 1:1, 4:5, 3:2, 16:9 (đề xuất); cần thêm tỷ lệ nào (ví dụ 2:3, 9:16 cho ảnh dọc)?
