# GĐ1d24 — Hướng dẫn duyệt bằng mắt

Trạng thái: DRAFT - NOT APPROVED · PENDING_OWNER

## Chuẩn bị

1. Đăng nhập tài khoản thử nghiệm.
2. Mở /library và /library/all.
3. Nếu cần tạo lô, tải ít nhất hai ảnh RAW trong máy thử nghiệm.

## Các bước duyệt

1. Ở /library, kiểm tra thanh tab có Editing và All photos; tab hiện tại có aria-current="page".
2. Kiểm tra dải tải lên, tối đa 5 mục Continue editing, liên kết All photos (N) và Recent batch edits.
3. Sau khi tải ảnh mới, kiểm tra dòng báo ảnh mới và liên kết See all photos; đóng dòng báo không làm mất dữ liệu.
4. Sang /library/all; kiểm tra hai khu In progress và Not edited yet.
5. Tạo một lô từ hai ảnh; kiểm tra chỉ còn một thẻ lô, huy hiệu số ảnh, trạng thái lô và liên kết mở lô.
6. Chọn một phần rồi toàn bộ thẻ lô; kiểm tra hộp chọn chuyển giữa indeterminate và đã chọn.
7. Mở một ảnh trong lô từ màn hình lô; kiểm tra Back to batch (N) quay đúng về /batches/{id}.
8. Thu phóng cửa sổ 768, 1024, 1280 và 1440 px; kiểm tra không có cuộn ngang.
9. Kiểm tra axe không có lỗi serious hoặc critical ở hai tab và màn hình lô.

## Điểm chủ dự án cần xác nhận

- Đề xuất: giữ trạng thái lô và số ảnh lỗi trên thẻ lô.
- Đề xuất: hộp chọn thẻ lô chọn toàn bộ image_ids để xuất hoặc tạo lô mới.
- Đề xuất: chỉ giữ RecentBatches ở tab Editing.
- Xác nhận bằng mắt bố cục, thứ tự đại diện và câu chữ EN/VI.
