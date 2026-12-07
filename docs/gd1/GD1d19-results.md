# GĐ1d19 — Chỉnh hàng loạt xử lý riêng từng ảnh: kết quả

Ngày: 2026-11-26. Spec: [2026-11-26-edp-gd1d19-per-image-batch-design.md](../superpowers/specs/2026-11-26-edp-gd1d19-per-image-batch-design.md); plan: [2026-11-26-edp-gd1d19-per-image-batch.md](../superpowers/plans/2026-11-26-edp-gd1d19-per-image-batch.md). Nguồn: CR-006, FR-041, FR-042 (v0.13 đã duyệt, **lô tối đa 25 ảnh**, DEC-041). **Chờ chủ dự án duyệt bằng mắt (`PENDING_OWNER`).**

## Đã làm
- **Dữ liệu và API** (migration `0007_batches.sql`; `store_batches.rs`, `batches.rs`): `POST /v1/batches` (1 đến 25 ảnh `ready` của người dùng, cần `theme_id` và/hoặc `command`; mọi lỗi gom trong 422 `BATCH_INVALID` kèm `problems`), `GET /v1/batches`, `GET /v1/batches/{id}`, `POST .../cancel`, `POST .../items/{image_id}/retry`. Xóa ảnh xóa mục theo (khóa ngoại).
- **Bộ chạy lô** (`batch_run.rs`): một lô một lúc, thăm dò 2 giây, khôi phục sau khi khởi động (lô/mục `running` → `queued`). **Ba pha** để mỗi mô hình chỉ nạp một lần trên VRAM 4 GB: (1) từng ảnh: giải mã lại RAW và chủ đề thích ứng (GĐ1d17), hoặc Recipe đã lưu khi không chọn chủ đề; (2) mô tả từng ảnh bằng Qwen3-VL (GĐ1d18) rồi nhường VRAM; (3) từng ảnh: câu yêu cầu được mô hình đọc **cùng số đo và mô tả của chính ảnh đó**, đổi thành Recipe, kiểm bằng số đo. Ghi revision `batch:<id>` (khôi phục được ở History) và tạo lại thumbnail; một ảnh lỗi không dừng lô; hủy dừng giữa các ảnh.
- **Báo cáo mỗi ảnh** (`report`): `theme` (chỉnh thích ứng), `vision` (mô tả), `ai` (đã hiểu, thay đổi, kết quả kiểm, cảnh báo vùng ngoài), `attention` (lý do cần xem: kiểm `fail`, số đo chủ đề ngoài khoảng, câu nhắc da/người mà ảnh không có người, thiếu mô tả ảnh, câu không phải lệnh chỉnh ảnh).
- **Cổng chặn câu hỏi ở máy chủ** (kết quả đo GĐ1d18: câu hỏi lọt qua mô hình làm đổi ảnh): `is_question` ở `ai_plan.rs`, đồng bộ với `isQuestion` của web; mở rộng cho "bạn có thể làm gì với ảnh này?" ở cả hai nơi.
- **Giao diện**: Thư viện: nút **Edit selected (N)** (tối đa 25), hộp thoại (chủ đề có sẵn / My themes / giữ nguyên, câu yêu cầu ≤ 300 ký tự, ước tính thời gian, cảnh báo ảnh đã chỉnh tay), danh sách lô gần đây; trang `/batches/:id`: tiến độ n/N (`aria-live`), Cancel, Export all, từng ảnh một dòng mở rộng (AI thấy, đã làm, kết quả kiểm ✓ ↻ ✗ kèm số đo, Needs a look, Open, Re-run).

## Số đo (lệnh đã chạy)
- `edp-api`: lib **67**, `batches` 6, `ai_plan` 3, `batch_run` **5** (RAW thật, mô hình mặt nạ, máy chủ ngôn ngữ giả): lô 2 ảnh có chủ đề cho 2 revision `batch:` với Recipe khác nhau và thumbnail đổi; lô có câu (máy chủ giả trả "tăng sáng da"); hủy giữa lô; khởi động lại giữa lô tiếp tục; câu hỏi và lô 26 ảnh bị từ chối; `autoedit` 9 (một luồng).
- Vitest **760** (46 tệp), i18n 742 khóa EN = VI, `tsc` và `vite build` sạch.
- **Playwright thật (Chrome, `-RawCount 3`, mô hình ngôn ngữ và thị giác thật)**: lần đầu chạy nhóm `d19|ux2|d12|d14|AI thật` **8 đạt, 1 hỏng** (`[ux2]`: axe `label-content-name-mismatch` ở bộ chọn hiệu ứng, lỗi thật của GĐ1d16: chữ mô tả nằm trong nút); sửa (mô tả ra ngoài nút, phủ bằng CSS), chạy lại **`[ux2]` 1/1 đạt** (axe 0 serious/critical ở thẻ Effects trống, bộ chọn mở, 12 lớp và thẻ Adjust); `[d19]` đạt (4,9 phút: tải 3 RAW, chọn cả 3, câu "làm da sáng hơn một chút", theo dõi tới xong, mở một ảnh vào Editor, Re-run một ảnh, Export all; axe sạch ở hộp thoại và trang lô).
- **Thời gian thật** (RTX 3050 4 GB, bản debug của `edp-api`, giải mã lại RAW 13 giây, hai mô hình nạp lần lượt): **lô 3 ảnh có câu yêu cầu: 123 giây (~41 giây mỗi ảnh)**; Re-run 1 ảnh: 61 giây (phải nạp lại hai mô hình). Khớp ước tính 30–60 giây mỗi ảnh. Lô 25 ảnh ước tính khoảng 17 phút (chưa chạy).

## Giới hạn
- Chưa chạy lô 25 ảnh và chưa chạy AC-FR-041-01 ở quy mô sáu ảnh nhiều tình trạng (tối, sáng, ám ấm, ám lạnh, ngược sáng, không người); chưa chạy AC-FR-041-02 (da sáng hơn) bằng số đo trên ảnh thật qua lô (e2e chỉ kiểm luồng); các bộ ảnh hiệu chuẩn có `x30` ngược sáng và `x04` nhưng chưa có ảnh không người được xác nhận.
- Chất lượng hiểu câu của mô hình 4B giới hạn như GĐ1d18 (67% trên bộ đo 24 ca).
- Bộ chạy lô **không chiếm "chỗ giải mã" chung** với hàng đợi tải ảnh: lô chạy cùng lúc với tải RAW có thể vượt số giải mã song song, dễ thiếu bộ nhớ ảo trên máy này.
- "Đã chỉnh tay" ở hộp thoại tính gần đúng (revision ≥ 1); Re-run chạy lô mới 1 ảnh; `total` là số ảnh lúc tạo lô.
- Lô chạy trong tác vụ nền riêng: không giới hạn số lô đồng thời ngoài "một lô một lúc".
