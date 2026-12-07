# CR-011 — Plan mở rộng pipeline nhập PNG và JPEG

> Trạng thái: `DRAFT - NOT APPROVED`. Không commit. Không sửa baseline v0.15.

**Mục tiêu:** Cho phép nhập PNG/JPEG vào cùng pipeline EDP đang nhận RAW, bảo toàn nguồn và dùng được toàn bộ luồng Library, Theme, Editor, AI, Crop/Rotate, Batch và Export.

**Spec:** `docs/superpowers/specs/2026-12-05-edp-cr011-png-jpeg-input-design.md`

## Task 1 — Rà soát và chốt kiến trúc

- [x] Đọc toàn bộ đường upload, storage, ingest job, decode, proxy, thumbnail, metadata, preview, mask, export và schema ảnh.
- [x] Xác định biểu diễn raster nội bộ, color profile, orientation và giới hạn hiện hành; không tự nới giới hạn.
- [x] Lập bảng decoder/biến thể PNG/JPEG cần kiểm chứng bằng mẫu local.
- [x] Chốt alpha: flatten nền trắng `#FFFFFF`, giữ nguyên nguồn PNG.

## Task 2 — Adapter decoder PNG/JPEG

- [x] Chọn adapter native phù hợp với dependency và giấy phép hiện hành sau khi rà soát, không đưa ảnh ra ngoài máy.
- [x] Decode PNG/JPEG hợp lệ sang biểu diễn nội bộ dùng chung với RAW.
- [x] Đọc orientation, kích thước và ICC profile an toàn; áp orientation và chuyển ICC về sRGB trước khi đưa vào pipeline.
- [x] Guard ảnh lỗi, kích thước bất thường, số kênh, độ sâu màu và lỗi giải mã.
- [ ] Test unit theo từng nhóm biến thể đã chốt; ghi mẫu nào `PASS`, `FAIL` hoặc `PENDING_OWNER`.

## Task 3 — Nối vào ingest/storage

- [x] Nhận diện nội dung PNG/JPEG trước khi chọn LibRaw.
- [x] Lưu nguồn nguyên byte, lưu loại nguồn qua suffix nội bộ, và chọn decoder đúng khi retry.
- [x] Tạo proxy/thumbnail và cập nhật metadata giống hợp đồng ảnh RAW.
- [ ] Giữ đúng trạng thái, rate limit, quota, retry, delete và cách ly dữ liệu theo user.
- [ ] Bổ sung test API upload một tệp, nhiều tệp, tệp trộn RAW/PNG/JPEG, tệp giả mạo và tệp hỏng.

## Task 4 — Web/API và thông báo

- [ ] Cập nhật `accept` và thông báo định dạng ở UploadZone bằng khóa i18n EN/VI.
- [ ] Cập nhật OpenAPI và data model trong working docs, không sửa snapshot v0.15.
- [ ] Kiểm tra Library, Continue editing/All photos, Batch và route mở ảnh không phụ thuộc loại nguồn.
- [ ] Kiểm tra lỗi hiển thị, retry, delete và progress cho PNG/JPEG.

## Task 5 — Alpha, màu và metadata

- [x] Triển khai flatten alpha nền trắng; test decoder và đường proxy/thumbnail.
- [x] Kiểm tra ICC profile, orientation và ảnh không có profile bằng mẫu local; mẫu tích hợp đầy đủ còn `PENDING_OWNER`.
- [ ] Xác nhận ảnh nguồn không bị thay đổi byte và metadata nhạy cảm không rời máy.

## Task 6 — Kiểm thử tích hợp và hồi quy

- [ ] Vitest: UploadZone, lỗi định dạng, progress, Library và retry/delete.
- [ ] Rust: decoder adapter, ingest, storage, metadata, proxy/thumbnail và API.
- [ ] Playwright Chrome/Edge: upload PNG/JPEG, mở Theme, Editor, AI, Crop/Rotate, Batch, Export và delete.
- [ ] Axe 0 lỗi serious/critical ở các màn hình có thay đổi.
- [ ] Chạy lại test RAW hiện có và ghi số liệu thật.

## Task 7 — Tài liệu và bàn giao

- [ ] Tạo báo cáo kết quả CR-011, chỉ ghi kết quả từ lệnh đã chạy.
- [ ] Cập nhật `CLAUDE.md` với trạng thái CR-011 và liên kết spec/plan/kết quả.
- [ ] Chạy validator tài liệu nếu working docs thay đổi.
- [ ] Chạy `git diff --check`, xác nhận không chạm `*-v0.15.md`, không commit.
- [ ] Hướng dẫn duyệt bằng mắt và chờ `PENDING_OWNER` chuyển trạng thái.

## Thứ tự thực hiện

1. Task 1.
2. Task 2 và Task 3.
3. Task 4 và Task 5 sau khi alpha được chốt.
4. Task 6.
5. Task 7.

## Trạng thái

- Spec: `DRAFT - NOT APPROVED`.
- Plan: `DRAFT - NOT APPROVED`.
- Đã hoàn tất rà soát Task 1; chưa sửa pipeline vì chính sách alpha vẫn `PENDING_OWNER`.
- Alpha đã được chủ dự án duyệt: flatten nền trắng `#FFFFFF`.
- Còn `PENDING_OWNER`: kiểm thử tích hợp upload/ingest và bộ mẫu ảnh thực tế trên server thật.
