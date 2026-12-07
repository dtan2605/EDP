# CR-010 — Kết quả thực thi

Trạng thái: `PENDING_OWNER`.

CR-010 đã được chủ dự án duyệt để bắt đầu thực hiện. Baseline v0.15 không sửa; spec và plan CR-010 vẫn là `DRAFT - NOT APPROVED`; chưa commit.

## Đã triển khai

- Crop: kéo góc giữ tỷ lệ đang chọn; kéo cạnh là freeform; sau khi thả kéo và không thao tác tiếp trong 2 giây, geometry mới được commit và phần ngoài khung bị clip.
- Before: dùng cùng geometry với After và không dùng `object-fit: fill`, tránh kéo dãn ngang sau crop.
- AI: phân tích mục tiêu vùng được nêu trong prompt; dò layer semantic hiện có theo loại mask và tên; nếu không có layer phù hợp thì tạo layer mới với tên vùng; nhiều vùng được áp độc lập; prompt toàn ảnh không tạo layer vùng.

## Kiểm tra đã chạy

- `npm run typecheck`: PASS.
- `npx vitest run --pool=threads --maxWorkers=1 tests/d22b.test.tsx tests/beforeStall.test.tsx`: PASS, 2 files / 27 tests.
- `npm test -- --pool=threads --maxWorkers=1`: PASS, 51 files / 840 tests.
- `npm run check:i18n`: PASS, 919 khóa EN/VI khớp nhau.
- `. E:\tools\edp-env.ps1; npm run build`: PASS; WASM và Vite production build hoàn tất.
- `cargo test -p edp-api ai_plan::tests --lib`: PASS, 11 tests.
- `cargo test -p edp-api ai_apply::tests --lib`: PASS, 2 tests.
- `cargo test -p edp-api --lib`: PASS, 90 tests.
- `npx playwright test --list`: PASS, 118 tests được liệt kê trên Chrome/Edge; chưa chạy test thật.
- `cargo test --workspace`: `BLOCKED` bởi linker môi trường `x86_64-w64-mingw32-gcc` thiếu `collect2.exe` khi build test `edp-wasm`; không phải lỗi test CR-010 đã quan sát được.
- `git diff --check`: không phát hiện lỗi whitespace trong thay đổi; Git chỉ cảnh báo chuyển đổi LF/CRLF của working tree.

## Chưa xác nhận

- Playwright thật trên Chrome/Edge và axe chưa chạy.
- Build phát hành web: PASS. Kiểm tra toàn workspace chưa chạy.
- Chưa duyệt bằng mắt trên máy chủ thử cổng 18195.
- Tóc đã bị gỡ khỏi bộ mask hiện hành ở GĐ1d10; prompt tóc không được gán nhầm sang mask khác và cần bổ sung đường sinh mask riêng trước khi hỗ trợ đầy đủ.

## Sửa bổ sung sau kiểm tra bằng ảnh

- Khi rời tab Crop, không còn hiển thị overlay khung crop như trạng thái đang chỉnh.
- Geometry đã commit được áp dụng ở các tab khác; phần ngoài crop bị clip theo đa giác đúng với `rotate90` và `straighten`.
- Test bổ sung Crop/Before: typecheck PASS; 54 test web liên quan PASS.

## Đề xuất

Chủ dự án duyệt bằng mắt các luồng crop corner/edge, Before/After và prompt có một/nhiều vùng; sau đó mới chuyển trạng thái CR-010 khỏi `PENDING_OWNER` và chạy bộ Playwright/axe đầy đủ.
