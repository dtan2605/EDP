# CR-011 corrective — Implementation Plan

> Trạng thái: `DRAFT - NOT APPROVED`; chưa commit.

## Task 1 — Rà soát đường decode hiện tại

- [ ] Đối chiếu `autoedit.rs`, `ingest.rs`, `raster.rs` và `storage::input_family`.
- [ ] Xác định helper chung cho việc đọc nguồn RAW/raster mà không đổi hợp đồng hiện có.
- [ ] Ghi rõ các mã lỗi hiện có trước khi sửa.

## Task 2 — Tách decoder theo input family

- [x] Tạo helper nội bộ `decode_source` cạnh ingest cho auto-edit, trả cùng biểu diễn `ImageBuf` và peak memory cần thiết.
- [x] Nhánh RAW giữ `decode_isolated_cancellable` và giới hạn hiện tại.
- [x] Nhánh PNG/JPEG dùng decoder raster CR-011, không gọi LibRaw.
- [x] Bảo đảm temporary files/guard/cancel/memory limit vẫn được xử lý đúng.

## Task 3 — Nối auto-edit và giữ hành vi cũ

- [x] Thay call site trong `autoedit::process` bằng helper chọn decoder.
- [x] Giữ nguyên adaptive theme, SkinModel, render thumbnail, report và ghi revision.
- [x] Phân biệt lỗi raster decode, thiếu model và lỗi RAW; không đổi mã lỗi ngoài phạm vi.

## Task 4 — Kiểm thử Rust/API

- [x] Unit/decoder path dùng chung được kiểm tra qua test raster và ingest hiện có.
- [x] Test auto-edit raster local với dependency được cấu hình trên ảnh JPEG người dùng; tạo `revision=1`.
- [x] Chạy test hồi quy API: `cargo test -p edp-api --lib` đạt `99/99`.
- [x] Kiểm tra `git diff --check` và không chạm baseline/snapshot.

## Task 5 — Kiểm tra tích hợp CR-012

- [ ] Build web/server từ source hiện tại.
- [x] Chạy ảnh `E:\Gradua\Jpeg\DSC_2704.JPG` qua upload → ready → Theme → Editor; auto-edit tạo `revision=1`.
- [ ] Chạy prompt object-segmentation, xác nhận trạng thái sinh/tái sử dụng mask.
- [ ] Chạy Axe trong Chrome và Edge; ghi kết quả thật.
- [ ] Chụp ảnh review chỉ trong `target\review\g1cr12`, không đưa ảnh ra ngoài máy.

## Task 6 — Tài liệu và bàn giao

- [ ] Cập nhật `docs/gd1/CR-011-results.md` bằng số liệu thực tế.
- [ ] Cập nhật `docs/gd1/CR-012-results.md` và `CLAUDE.md` sau khi kiểm tra xong.
- [ ] Giữ trạng thái `PENDING_OWNER` nếu chưa có bằng chứng chạy thật hoặc duyệt bằng mắt.
- [ ] Không commit.

## Phụ thuộc và chặn

- Phụ thuộc model SkinModel, runtime server thử và model SAM3/LLM hiện có.
- Không được đánh dấu CR-012 hoàn tất chỉ vì unit test; phải qua Theme → Editor và kiểm tra preview bằng ảnh người dùng.

## Thứ tự thực hiện

1. Task 1.
2. Task 2–3.
3. Task 4.
4. Task 5.
5. Task 6.
