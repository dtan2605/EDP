# CR-011 — Kết quả thực thi

> Trạng thái: `DRAFT - NOT APPROVED`; chưa commit.

## Đã thực hiện

- Nhận diện PNG/JPEG bằng magic bytes trước khi chọn đường LibRaw.
- Giữ nguyên file nguồn; suffix lưu trữ nội bộ ghi nhận `png` hoặc `jpg` để retry chọn đúng decoder.
- Decoder PNG hỗ trợ grayscale, RGB, RGBA, grayscale-alpha, 8-bit và 16-bit.
- Decoder JPEG hỗ trợ grayscale và RGB.
- PNG alpha được flatten trên nền trắng `#FFFFFF`; `ImageBuf` tiếp tục là RGB linear Rec.2020.
- Tạo proxy và thumbnail bằng cùng pipeline ingest hiện có.
- API ảnh trả thêm `source` (`png`, `jpg` hoặc loại RAW nội bộ).
- Bộ chọn tệp và thông báo EN/VI đã gồm PNG/JPEG.
- Corrective auto-edit: đã sửa đường decode theo input family; ảnh JPEG người dùng đã ingest `ready` và auto-edit tạo `revision=1` trên máy chủ thử, không còn `RAW_UNSUPPORTED`.

## Kiểm tra đã chạy

- `cargo check -p edp-api`: PASS.
- `cargo test -p edp-api raster::tests`: PASS, 3/3.
- `npm run typecheck`: PASS.
- `npm run test -- --run`: PASS, 51 files / 842 tests.

## Còn lại

- API integration upload/ingest PNG/JPEG, Playwright, Axe và kiểm tra trực tiếp trên server thật chưa chạy: `PENDING_OWNER`.
- Test RAW hiện có cần chạy lại đầy đủ với biến môi trường của dự án (`EDP_RAW_SAMPLES`, `EDP_RAW_CLI`).

## Đề xuất

Tiếp tục bằng test API upload/ingest thật và bộ mẫu local PNG/JPEG đa dạng trước khi chuyển CR-011 khỏi `DRAFT - NOT APPROVED`.
- Corrective auto-edit: đã sửa đường decode theo input family; JPEG `DSC_2704.JPG` ingest `ready` và auto-edit tạo `revision=1` trong máy chủ thử `18195`, không còn `RAW_UNSUPPORTED`.
