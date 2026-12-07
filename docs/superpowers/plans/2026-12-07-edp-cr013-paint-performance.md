# CR-013 — Implementation Plan

> Tài liệu thực thi working, `DRAFT - NOT APPROVED`. Không commit. Không sửa baseline v0.15.

**Mục tiêu:** Làm mượt thao tác Paint trong tab Regions bằng cách giảm cập nhật trung gian, gom pointer event và giữ preview tạm đủ nét nhưng nhẹ hơn kết quả cuối.

**Spec:** `docs/superpowers/specs/2026-12-07-edp-cr013-paint-performance-design.md`

## Task 1 — Baseline và đo phân đoạn

- [ ] Xác định bài đo local được phép dùng và Recipe có Paint/Feather/Expand/Halo.
- [ ] Đo riêng thời gian từ pointer event đến dispatch, serialize Recipe, dựng mask và render canvas.
- [ ] Ghi cấu hình đo thật vào kết quả CR-013; không tự điền ngưỡng.

## Task 2 — Gom pointer event

- [x] Giữ coalesced events và thứ tự điểm.
- [x] Gom cập nhật stroke theo `requestAnimationFrame` hoặc cơ chế tương đương.
- [x] Bảo đảm pointer up/cancel luôn gửi điểm cuối và kết thúc stroke.
- [x] Test không mất điểm và không tạo thêm bước Undo.

## Task 3 — Tách preview stroke khỏi Recipe trung gian

- [x] Rà `EditorWorkspace` và state reducer để không tạo bước Recipe/Undo cho từng pointer event.
- [ ] Nếu cần, thêm trạng thái stroke tạm chỉ dùng cho preview.
- [x] Chỉ ghi stroke hoàn chỉnh vào Recipe khi commit.
- [ ] Giữ Add/Erase, hardness, size, smart và sensitivity.

## Task 4 — Tối ưu render loop

- [x] Bảo đảm chỉ render yêu cầu preview mới nhất.
- [x] Không để kết quả render cũ ghi đè canvas mới.
- [ ] Giảm serialize toàn bộ Recipe trong lúc kéo nếu không cần thiết.
- [ ] Giữ đường render đầy đủ sau khi thả hoặc hết idle.

## Task 5 — Tối ưu WASM mask preview

- [x] Thêm canvas preview nét cọ độc lập để đường mask đi theo pointer trong lúc WASM đang dựng frame.
- [ ] Kiểm tra API `layer_mask`, `render`, `masks_for` và cache hiện có.
- [ ] Giữ lưới 256 cho preview và lưới đầy đủ cho commit.
- [ ] Bảo đảm cọ thông minh không ép full resolve trên từng frame kéo.
- [ ] Không thay đổi kết quả `fast=false`.

## Task 6 — Hiệu ứng vùng và các mask liên quan

- [ ] Kiểm tra cache hiệu ứng khi Paint thay đổi.
- [ ] Không dựng lại hiệu ứng nếu recipe effects không đổi.
- [ ] Nếu hiệu ứng phải dựng lại trong preview, dùng chính sách lưới tạm và kiểm tra độ nét.
- [ ] Đo lại Halo, Feather và Expand trên bài đo có thật.

## Task 7 — Kiểm thử

- [x] Vitest cho BrushLayer, state/commit và render loop.
- [ ] Rust tests cho mask preview, smart brush và kết quả full resolve.
- [ ] Test hồi quy khi có Halo/region effect.
- [x] Typecheck và build WASM/web.
- [ ] Không chạy e2e ảnh người dùng nếu chưa có xác nhận dữ liệu và thời lượng.

## Task 8 — Kết quả và bàn giao

- [ ] Ghi số liệu thực vào `docs/gd1/CR-013-results.md`.
- [ ] Cập nhật hướng dẫn duyệt bằng mắt bằng ảnh local được cho phép.
- [ ] Cập nhật `CLAUDE.md` sau khi implementation khớp spec.
- [ ] Báo chủ dự án kiểm tra trực tiếp Paint với ảnh có Halo và ảnh có nhiều lớp vùng.
- [ ] Giữ trạng thái `PENDING_OWNER` cho các kiểm tra chưa thực hiện bằng mắt.

## Rollback

- Giữ thay đổi trong working tree, không commit.
- Có thể tắt đường preview tối ưu bằng cờ nội bộ nếu test cho thấy kết quả cuối thay đổi.
- Không xóa database, ảnh, cache hoặc tài khoản local.
