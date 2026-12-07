# GĐ1d21 — Thư viện thiết kế lại, khu "Tiếp tục chỉnh sửa": thiết kế

Ngày: 2026-11-26. Nguồn: CR-007 (SRC-024, DEC-042), FR-045 (v0.14 nháp). Chủ dự án (nguyên văn): "thiết kế lại cả giao diện trang chủ dễ hiểu dễ thao tác hơn, thêm giúp tôi một khu vực là tiếp tục chỉnh ảnh tức là các ảnh đã có theme rồi để biết được ảnh nào đang chỉnh sửa ảnh nào là ảnh mới". Chỉ `web/` và hai trường API (`edited_at`, `edit_label`, đã thêm ở `GET /v1/images`). Dùng nguyên tắc skill ui-ux-pro-max (`progressive-disclosure`, `visual-hierarchy`, `empty-data-state`, `primary-action`, `destructive-emphasis`, `avoid-mixed-patterns`).

## 1. Chẩn đoán (Thư viện hiện tại)
Một lưới phẳng mọi ảnh lẫn lộn: ảnh mới và ảnh đã chỉnh dở không phân biệt; thanh chọn tất cả luôn chiếm chỗ; vùng tải lên to chiếm đầu trang; nút hành động của từng ảnh không nói rõ việc tiếp theo.

## 2. Thiết kế
Từ trên xuống ở 1440 px:
1. **Đầu trang:** tiêu đề "Your photos" + đếm; nút chính **Upload photos** (bên phải) mở chọn tệp; vùng kéo thả **thu gọn thành một dải mảnh** (một dòng "Drag RAW files here or use Upload photos"), phình lên khi kéo tệp vào; danh sách tải lên (đang có) nằm ngay dưới.
2. **Khu "Continue editing"** (ảnh đã có Recipe, `revision ≥ 1`, trạng thái `ready`), xếp theo `edited_at` mới nhất trước. Mỗi thẻ: thumbnail (đổi khi `revision` đổi), tên tệp, **nhãn chủ đề** (tên chủ đề; ảnh chưa rõ chủ đề thì không hiện), dòng "Edited 2 hours ago · by hand|auto|batch" (`edit_label`: `auto` → "Auto", `manual` → "By hand", `batch:*` → "Batch", `restore:*` → "Restored"; thời gian tương đối bằng `Intl.RelativeTimeFormat` theo ngôn ngữ giao diện, quá 7 ngày thì ngày đầy đủ), nút chính **Open** (→ `/images/:id/result`), nút phụ **Change theme** (→ `/images/:id/theme`). Hiện tối đa 8 thẻ, nút **Show all (N)** mở hết. Trạng thái trống: "Nothing in progress yet. Choose a theme for a new photo to start."
3. **Khu "New photos"** (ảnh chưa có Recipe: `revision 0`; cả ảnh đang xử lý và ảnh lỗi): thẻ có thumbnail, tên, nhãn trạng thái (Processing… với tiến độ như hiện có, Ready, Failed kèm mã), nút chính **Choose theme** (→ `/images/:id/theme`, chỉ khi `ready`), ảnh lỗi có **Retry** và **Delete**. Trạng thái trống: "No new photos. Upload some to get started." (khi cả hai khu trống: hiện `EmptyState` hiện có).
4. **Chọn nhiều:** hộp chọn trên mỗi thẻ (hiện khi rê chuột/tiêu điểm, luôn hiện khi đã chọn ≥ 1); khi có ≥ 1 ảnh chọn, **thanh hành động dính ở đầu trang**: "N selected" · Edit selected · Export · Delete (nguy hiểm, tách riêng) · Clear. "Select all" chuyển thành nút nhỏ ở tiêu đề từng khu ("Select all in this section"). Giữ giới hạn 25 ảnh cho Edit selected.
5. **Recent batch edits** (đang có) đặt cuối trang, thu gọn mặc định (một dòng "Recent batch edits (n)").
6. Khoảng cách 16 px giữa khu, 12 px giữa thẻ; thẻ tối thiểu 220 px; không cuộn ngang ở 768–1440 px. Không đổi màu chủ đạo, phông.

## 3. Giữ nguyên để không phá e2e và truy cập
- Lớp `.card` và thuộc tính `data-status` trên mỗi thẻ ảnh (cả hai khu), `data-testid="file-input"` của ô chọn tệp, `aria-label` lưới `library.grid` ở mỗi khu (đổi tên theo khu: "Continue editing" / "New photos").
- Liên kết mở ảnh có tên truy cập bắt đầu bằng `Open ` + tên tệp (e2e dùng `getByRole('link', { name: /^Open / })`); chữ hiển thị của liên kết chứa chữ "Open" để axe `label-content-name-mismatch` không báo. Nút "Choose theme" và "Change theme": tên truy cập phải chứa chữ hiển thị (không dùng `aria-label` khác chữ).
- Cuộn trang không làm thanh hành động che nội dung (dính nhưng có khoảng đệm).

## 4. Tiêu chí
1. Vitest: toàn bộ đạt (cập nhật test cũ của Thư viện chỉ khi cấu trúc đổi, ghi lý do); thêm test chia khu (ảnh `revision ≥ 1` vào Continue editing xếp theo `edited_at`; `revision 0` vào New photos), nhãn "By hand/Auto/Batch", thời gian tương đối, Show all, thanh hành động khi chọn, trạng thái trống từng khu, ảnh lỗi có Retry/Delete.
2. Playwright thật (Chrome): bài `d6a`/`web`/`d6b` (thư viện, xóa, xuất) và `[d19]` đạt sau cập nhật cách tìm phần tử; axe 0 serious/critical ở Thư viện có cả hai khu và ở trạng thái trống; không cuộn ngang ở 768, 1024, 1280, 1440.
3. Trợ lý xem ảnh chụp 1440×900 (có ít nhất 2 ảnh ở mỗi khu) và ghi nhận xét; chủ dự án duyệt bằng mắt (`PENDING_OWNER`).
