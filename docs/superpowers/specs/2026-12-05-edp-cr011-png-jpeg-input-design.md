# CR-011 — Mở rộng pipeline nhập PNG và JPEG

> Trạng thái: `DRAFT - NOT APPROVED`. Tài liệu làm việc, chưa phải yêu cầu đã duyệt. Không sửa baseline v0.15 và không commit.

## 1. Mục tiêu

Mở rộng pipeline nhập ảnh của EDP để người dùng có thể tải PNG và JPEG cùng với RAW hiện có. Ảnh nhập từ PNG/JPEG phải đi qua cùng các bước xử lý phía sau: lưu ảnh gốc, tạo proxy/thumbnail, áp Theme, chỉnh tay, chỉnh theo vùng, AI, Crop/Rotate và xuất ảnh.

## 2. Phạm vi

### 2.1 Trong phạm vi

- Nhận diện PNG/JPEG bằng nội dung tệp, không chỉ tin vào phần mở rộng hoặc MIME do trình duyệt gửi.
- Lưu tệp gốc không thay đổi cùng metadata cần cho thư viện và xử lý.
- Giải mã PNG/JPEG sang biểu diễn nội bộ mà pipeline hiện tại sử dụng, không đi qua LibRaw.
- Tạo proxy, thumbnail và trạng thái `ready`/`failed` theo cùng hợp đồng ingest hiện có.
- Cho phép PNG/JPEG dùng trong các luồng đang có: Library, Theme, Editor, AI, Crop/Rotate, Batch và Export.
- Giữ nguyên hành vi upload RAW, giới hạn lưu trữ, phân quyền theo người dùng, retry và delete.
- Cập nhật bộ lọc chọn tệp, thông báo lỗi, API/schema working docs và test.

### 2.2 Ngoài phạm vi

- Không thay đổi pipeline giải mã RAW hoặc ma trận model RAW.
- Không thay đổi baseline BRD/SRS/Diagrams v0.15 trực tiếp.
- Không tự thêm FR/DEC mới vào baseline.
- Không gửi ảnh ra ngoài máy.
- Không thay đổi định dạng xuất đã có.

## 3. Quy tắc đầu vào

- PNG và JPEG hợp lệ được nhận dù tên tệp có phần mở rộng viết hoa hay viết thường.
- Kiểm tra nội dung tệp là bắt buộc; phần mở rộng chỉ dùng cho tên hiển thị và gợi ý bộ chọn tệp.
- Tệp có phần mở rộng PNG/JPEG nhưng nội dung không hợp lệ phải bị từ chối hoặc chuyển `failed` với mã lỗi riêng, không được đưa vào LibRaw.
- Tệp có nội dung PNG/JPEG nhưng phần mở rộng khác phải tuân theo chính sách kiểm tra nội dung hiện hành; nếu được nhận thì tên gốc phải được giữ chính xác.
- JPEG bao gồm các biến thể hợp lệ mà bộ giải mã được chọn hỗ trợ, bao gồm ảnh màu và ảnh xám.
- PNG bao gồm các biến thể hợp lệ mà bộ giải mã được chọn hỗ trợ, bao gồm ảnh xám, RGB, có alpha và độ sâu màu mà biểu diễn nội bộ có thể tiếp nhận.
- Nếu một biến thể hợp lệ không thể biểu diễn mà không mất dữ liệu quan trọng, hệ thống phải báo lỗi rõ ràng; không được âm thầm gán sai màu hoặc dùng đường RAW.

## 4. Màu, alpha và metadata

- Đầu vào PNG/JPEG được chuyển đổi ICC về sRGB rồi đưa vào color pipeline hiện có; không có ICC dùng fallback sRGB.
- JPEG không có ICC profile phải dùng fallback đã được pipeline hiện tại quy định; không được tự thêm profile mới trong CR-011 nếu chưa được chốt.
- PNG có alpha phải được kiểm tra xuyên suốt từ decode đến proxy, thumbnail, preview và export.
- PNG có alpha được flatten trên nền trắng `#FFFFFF` trong dữ liệu dẫn xuất; file PNG gốc vẫn được giữ nguyên byte.
- Metadata orientation, kích thước và thời gian tạo được đọc an toàn; orientation được áp một lần khi decode. GPS và metadata nhạy cảm không được gửi ra ngoài máy.
- Ảnh gốc phải giữ nguyên byte; mọi chuyển đổi chỉ áp dụng cho dữ liệu dẫn xuất.

## 5. Hợp đồng xử lý

- `POST /v1/images` tiếp nhận RAW, PNG và JPEG trong cùng endpoint.
- Job ingest chọn decoder theo nội dung đã xác thực:
  - RAW → đường LibRaw hiện có.
  - PNG/JPEG → adapter decoder ảnh raster mới.
- Kết quả thành công phải có kích thước, orientation, trạng thái `ready`, proxy và thumbnail như ảnh RAW.
- Lỗi decode phải giữ ảnh ở `failed`, trả mã lỗi có thể hiển thị và cho phép retry theo hành vi hiện có.
- `GET /v1/images`, Library, Batch và các endpoint ảnh không được phân biệt sai loại nguồn.
- Dữ liệu nguồn phải cho phép hệ thống biết ảnh là RAW, PNG hay JPEG để chọn đường xử lý khi retry, preview, export hoặc delete.

## 6. Giao diện

- Bộ chọn tệp và vùng kéo-thả phải hiển thị PNG/JPEG cùng các đuôi RAW đang có.
- Thông báo định dạng phải nói rõ các nhóm định dạng được hỗ trợ.
- Không thay đổi hành vi chọn nhiều tệp, theo dõi upload, retry, xóa, Library hai tab và gộp lô CR-009.
- Không tạo một giao diện riêng cho PNG/JPEG nếu cùng trạng thái và thao tác với RAW.

## 7. An toàn và tương thích

- Giữ giới hạn kích thước tệp và hạn mức lưu trữ hiện hành; không tự nới số liệu trong CR-011.
- Decoder phải chạy trong job ingest bị giới hạn và không làm sập tiến trình khi gặp tệp lỗi.
- Kiểm tra tệp nén độc hại, kích thước ảnh bất thường, số kênh và tràn số phải dùng guard hiện có hoặc guard mới được test.
- Không tin MIME từ client; không thực thi nội dung tệp.
- Ảnh người dùng chỉ được xử lý local theo chính sách hiện hành.

## 8. Tiêu chí chấp nhận dự kiến

- AC-CR011-01: Upload PNG hợp lệ → ảnh xuất hiện trong Library và đạt `ready`.
- AC-CR011-02: Upload JPEG hợp lệ → ảnh xuất hiện trong Library và đạt `ready`.
- AC-CR011-03: PNG/JPEG được mở ở Theme, Editor, AI, Crop/Rotate, Batch và Export như ảnh RAW.
- AC-CR011-04: PNG/JPEG lỗi hoặc giả mạo → bị từ chối/`failed` với lỗi dễ hiểu, không làm hỏng các tệp khác trong cùng lượt upload.
- AC-CR011-05: Retry và delete PNG/JPEG xóa đúng nguồn và dữ liệu dẫn xuất theo hành vi hiện có.
- AC-CR011-06: Orientation, kích thước, profile màu và thumbnail không bị sai trong các mẫu được kiểm thử.
- AC-CR011-07: Tệp nguồn được giữ nguyên byte và không gửi ra ngoài máy.
- AC-CR011-08: Các test RAW hiện có vẫn đạt.

## 9. Điểm cần chốt

- Đã chốt: PNG có alpha flatten trên nền trắng `#FFFFFF`; không giữ alpha trong `ImageBuf`.
- `PENDING_OWNER`: danh sách đầy đủ biến thể PNG/JPEG cần chứng minh bằng bộ mẫu local trước khi tuyên bố hỗ trợ đầy đủ.

## Đề xuất

Đề xuất thực hiện adapter raster độc lập với LibRaw, dùng bộ mẫu PNG/JPEG local đại diện cho các biến thể cần hỗ trợ, rồi mới chuyển CR-011 khỏi `DRAFT - NOT APPROVED` sau khi hoàn tất ICC, orientation và duyệt kết quả bằng mắt.
