# GĐ1d24 — Kết quả thực thi CR-009

Trạng thái: DRAFT - NOT APPROVED · PENDING_OWNER

## Phạm vi đã triển khai

- Máy chủ: GET /v1/library, hai nhóm edited/fresh, con trỏ riêng, gộp lô và batch trong chi tiết ảnh.
- Web: /library (Editing), /library/all (All photos), thẻ lô, chọn toàn bộ image_ids, polling tại chỗ và Back to batch (N).
- Tài liệu API: OpenAPI và data-model đã ghi nhận hợp đồng đọc mới; không thêm migration.

## Kiểm tra

| Hạng mục | Kết quả |
|---|---|
| cargo test -p edp-api --lib --test library --test previews | Đạt: 88 lib + 8 library + 26 previews; chạy với target\\d12 và quyền ngoài sandbox |
| npm run typecheck | Đạt |
| npm run check:i18n | Đạt, 919 khóa EN/VI khớp |
| Vitest useLibrary | Đạt, 10/10 với một worker |
| Vitest d24.test.tsx | Đạt, 5/5 |
| npx playwright test --list | Đạt, 118 test ở Chrome/Edge; test d24 được nhận; e2e upload cũ đã chuyển sang `/library/all` khi cần ảnh chưa chỉnh |
| Vitest toàn bộ | Đạt, 837/837 test trong 51 file với một worker; còn cảnh báo `act(...)` hiện hữu ở một số test editor |
| npm test -- --run tương đương một worker | Đạt, 837/837 test trong 51 file; chạy bằng `npx vitest run --pool=threads --maxWorkers=1` |
| npm run build | Đạt sau khi nạp `E:\tools\edp-env.ps1`; WASM build và Vite production build đều hoàn tất (có cảnh báo chunk >500 kB) |
| Playwright d24 Chrome thật | Đạt, 1/1 trong 1,4 phút; build và server dùng `target\d12`; axe đạt |
| Playwright d24 Edge thật | Đạt, 1/1 trong 1,3 phút; axe đạt |
| Ảnh chụp d24 | Đạt: `target\review\g1d24\all-photos-batch.png` và `editing-tab.png` |

## Ghi chú kiểm thử

Các mock Vitest legacy đã được chuyển hoặc thay thế theo hợp đồng GĐ1d24: `GET /v1/library`, hai nhóm `In progress`/`Not edited yet`, và route `/library/all`.

## Giới hạn và chờ xác nhận

- Cổng 18195 đã được cập nhật và đang phục vụ bằng bản build GĐ1d24 mới trên `target\debug\edp-api.exe`; dữ liệu giữ nguyên ở `target\review\g1d11\manual`. Kiểm tra trực tiếp: `/healthz` trả 200, `/` trả 200, `/v1/library?limit=50` trả 401 khi không có cookie (đúng yêu cầu xác thực), không còn 404.
- Chưa đo thời gian phản hồi riêng của endpoint trên thư viện lớn; e2e d24 đã chạy với 2 ảnh RAW thật trên Chrome và Edge.
- Không gửi ảnh người dùng ra ngoài máy.

## Đề xuất

Chủ dự án duyệt bằng mắt hai tab, một thẻ lô, thao tác chọn lô và liên kết quay lại lô; sau đó đăng nhập lại trên phiên mới để kiểm tra dữ liệu ảnh hiện có.
