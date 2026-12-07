# CR-011 corrective — Auto-edit dùng được PNG/JPEG

> Trạng thái: `DRAFT - NOT APPROVED`; working document, chưa commit.

## 1. Bối cảnh

CR-011 đã bổ sung decoder và ingest cho PNG/JPEG. Kiểm tra thực tế bằng ảnh `E:\Gradua\Jpeg\DSC_2704.JPG` cho thấy ingest đạt `ready`, nhưng job `auto-edit` khi áp Theme thất bại với mã `RAW_UNSUPPORTED`. Nguyên nhân trực tiếp là `crates/edp-api/src/autoedit.rs` hiện gọi đường giải mã RAW/LibRaw mà không xét loại nguồn.

Lỗi này chặn các luồng đã có trong CR-011, trong đó có Theme → Editor, và gián tiếp chặn kiểm tra ảnh người dùng của CR-012.

## 2. Mục tiêu và phạm vi

### Đề xuất

Sửa đường `auto-edit` để chọn decoder theo nguồn ảnh đã lưu:

- RAW tiếp tục dùng đường giải mã RAW hiện có.
- PNG/JPEG dùng adapter raster hiện có của CR-011.
- Phần còn lại của auto-edit dùng cùng biểu diễn nội bộ, cùng SkinModel, adaptive theme, render thumbnail và ghi Recipe/revision.
- Không thay đổi hợp đồng API hiện có của Theme/auto-edit.
- Không thay đổi hành vi hoặc giới hạn decoder RAW.

Ngoài phạm vi:

- Không thêm định dạng ảnh mới.
- Không đổi chính sách alpha, ICC, orientation hoặc export đã chốt trong CR-011.
- Không sửa baseline v0.15 hoặc các snapshot `*-v0.15.md`.
- Không đưa ảnh người dùng vào repository hay ra ngoài máy.

## 3. Hợp đồng hành vi

1. Ảnh PNG/JPEG ở trạng thái `ready` có thể gọi `POST /v1/images/{id}/auto-edit` và job không bị trả `RAW_UNSUPPORTED` chỉ vì nguồn không phải RAW.
2. Auto-edit dùng dữ liệu đã decode từ pipeline nguồn tương ứng; không gọi LibRaw cho PNG/JPEG.
3. Khi auto-edit thành công, hệ thống ghi Recipe/revision và thumbnail theo hành vi hiện có của RAW.
4. Khi decoder raster lỗi, trả mã lỗi decode hiện có của CR-011; không chuyển lỗi thành `RAW_UNSUPPORTED`.
5. Khi RAW lỗi, mã lỗi và đường xử lý RAW hiện có không đổi.
6. Job thất bại vẫn giữ ảnh nguồn ở trạng thái `ready` theo quy ước job auto-edit hiện có.

## 4. Tiêu chí chấp nhận

- AC-CR011-AE-01: JPEG hợp lệ đã ingest gọi auto-edit và tạo được revision khi các dependency auto-edit sẵn sàng.
- AC-CR011-AE-02: PNG hợp lệ đã ingest gọi auto-edit và tạo được revision khi các dependency auto-edit sẵn sàng.
- AC-CR011-AE-03: RAW vẫn đi qua đường RAW hiện tại.
- AC-CR011-AE-04: auto-edit không gọi LibRaw cho PNG/JPEG.
- AC-CR011-AE-05: lỗi decoder raster được ghi nhận bằng mã lỗi phù hợp và không làm mất ảnh nguồn.
- AC-CR011-AE-06: luồng Theme → Editor của ảnh JPEG người dùng đã chỉ định đi qua được bước auto-edit để CR-012 có thể kiểm tra tiếp SAM3/Axe.

## 5. Kiểm thử và bằng chứng

- Unit/contract test cho việc chọn decoder theo `stored_name`/input family.
- Test auto-edit với fixture raster local tối thiểu đã có trong test, không thêm ảnh người dùng vào repository.
- Test hồi quy RAW hiện có.
- Playwright Chrome/Edge với ảnh người dùng chỉ chạy khi máy chủ thử và model được cấu hình; ảnh chỉ ở máy local.
- Axe chạy trong luồng CR-012 sau khi Theme → Editor qua được.

## 6. Rủi ro và điểm cần giữ

- Auto-edit hiện phụ thuộc `SkinModel`; thiếu model phải trả lỗi model hiện có, không quy thành lỗi định dạng.
- Không sao chép logic decode nếu có thể tách helper dùng chung với ingest, để retry/auto-edit không lệch hành vi.
- Nếu cần thay đổi API hoặc schema ngoài phạm vi trên, phải dừng và cập nhật spec/plan trước.

## 7. Truy vết

- CR-011: `docs/superpowers/specs/2026-12-05-edp-cr011-png-jpeg-input-design.md`.
- CR-011 plan: `docs/superpowers/plans/2026-12-05-edp-cr011-png-jpeg-input.md`.
- CR-012 bị chặn ở Theme → Editor: `docs/gd1/CR-012-results.md`.

## 8. Trạng thái

- Proposal corrective: đã được chủ dự án duyệt.
- Spec corrective: `DRAFT - NOT APPROVED`, chờ G5/duyệt spec theo quy trình.
