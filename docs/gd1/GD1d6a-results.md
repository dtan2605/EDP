# GĐ1d6a — Kết quả: giao diện web, nền, đăng nhập và Thư viện ảnh

Ngày: 2026-11-16. Spec: docs/superpowers/specs/2026-11-15-edp-gd1d6a-web-library-design.md (đã duyệt 2026-11-15). Plan: docs/superpowers/plans/2026-11-16-edp-gd1d6a-web-library.md (đã duyệt 2026-11-16; bảng băm 55 tệp ở `...-manifest.sha256`).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB, NVIDIA RTX 3050 Laptop 4 GB. Rust 1.99.1 `x86_64-pc-windows-gnu`; Node 24, npm; Chrome và Edge bản đã cài trên máy (kênh `chrome`, `msedge`, không tải trình duyệt). Mã do controller viết và kiểm chứng ở thư mục thử (`E:\tools\probe\gd1d6a`), subagent Haiku 5.5 chép đúng tệp (kiểm băm SHA-256 khớp 55/55), chạy lệnh theo plan; controller đọc lại log và `report.json` độc lập.

Thư viện mới: Rust `tower-http` 0.7.1 (MIT, `default-features = false`, `features = ["fs"]`). Web, **gói chạy thật 11** (MIT 9, ISC 1, OFL-1.1 1): `react` và `react-dom` 19.3.1, `react-router` 8.5.1, `lucide-react` 1.73.0, `@fontsource-variable/inter` 5.3.0 và gói kéo theo. **Gói dev** (không nằm trong `web/dist`): `vite` 8.3.8, `vitest` 5.1.0, `typescript` 7.0.2, `@playwright/test` 1.65.1, `@axe-core/playwright` 4.14.0, `@testing-library/*`, `jsdom`; tổng 105 gói đã cài theo `tools/web/check_licenses.cjs`.

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | `edp-api` phục vụ `web/dist` (tiêu đề an toàn, CSP, không ra ngoài thư mục, không ảnh hưởng `/v1`) | **PASS** | `cargo test -p edp-api --test web`: 6 passed (đường dẫn ứng dụng trả `index.html` kèm tiêu đề; tệp băm trong `/assets` có `immutable`; thử `..` không đọc được ngoài thư mục; `/v1` luôn JSON 404, không rơi về `index.html`; không có thư mục giao diện thì chỉ chạy API; mặc định `EDP_WEB_DIR`); Playwright 14/14 trên máy chủ thật |
| 2 | Đăng nhập đúng và sai (thông điệp chung, `role="alert"`), ép đổi mật khẩu tạm, đăng xuất | **PASS** | e2e: sai mật khẩu thì một thông điệp chung, ô mật khẩu được xóa, `aria-invalid`; mật khẩu tạm ép sang màn đổi, không vào được `/library`; mật khẩu yếu bị từ chối (422) có thông điệp theo mã; đăng xuất rồi đăng nhập lại bằng mật khẩu mới; hai người dùng khác nhau |
| 3 | Tải RAW thật có tiến độ, mỗi ảnh vào thư viện, tối đa 3 tệp song song, tệp không phải RAW bị từ chối riêng (AC-FR-005-01, -02) | **PASS** | e2e: 10 RAW thật (Canon, Nikon, Sony) cùng một tệp văn bản không phải RAW: tệp sai bị báo riêng kèm lý do, 10 ảnh nhận và đều `ready` (job giải mã 1 lúc, test mất 118 đến 125 giây); Vitest `uploadQueue` kiểm tối đa 3 tệp song song. Tệp "quá lớn" kiểm bằng Vitest, không có e2e |
| 4 | Thư viện: thumbnail đúng, trạng thái chữ và biểu tượng, làm mới chỉ ảnh đang xử lý và dừng khi hết, "Load more" | **PASS** | e2e: mọi thumbnail cạnh dài đúng 320 px, thẻ có hãng, model và kích thước; Vitest `useLibrary`: làm mới 3 giây chỉ ảnh chờ hoặc xử lý, dừng khi hết, không làm mới khi thẻ ẩn, ghép trang theo con trỏ |
| 5 | Ảnh lỗi: thông điệp theo mã, "Retry" về hàng đợi (AC-FR-007-01, -02) | **PASS** | e2e với tệp RAW cụt: trạng thái Failed kèm thông điệp "could not be read", nút Retry gọi `POST .../retry` nhận 202, ảnh lại ra Failed; Vitest: Retry đưa về `queued` |
| 6 | Xóa có hộp xác nhận (mặc định Hủy), xóa nhiều ảnh và báo kết quả (FR-032) | **PASS** | e2e: Esc là hủy và ảnh còn nguyên; xác nhận thì báo "Deleted N of N" và Thư viện trống, tải lại trang vẫn trống; xóa 10 ảnh một lượt; Vitest: ảnh xóa lỗi ở lại và vẫn được chọn |
| 7 | Ngôn ngữ: mặc định tiếng Anh, chuyển sang tiếng Việt, giữ sau đăng xuất và đăng nhập lại (AC-FR-004-01, -02); hai tệp bản dịch cùng tập khóa | **PASS** | `npm run check:i18n`: 95 khóa, `en` và `vi` khớp; e2e: mặc định `en`, `html lang`, tiêu đề trang đổi, giữ qua tải lại, đăng xuất và đăng nhập lại; trình duyệt mới về tiếng Anh |
| 8 | Hết phiên (401) về Đăng nhập rồi quay lại đúng đường dẫn; mất kết nối hiện biểu ngữ và tự thử lại | **PASS có điều kiện khai báo** | e2e: xóa cookie rồi vào `/library` về Đăng nhập, đăng nhập lại vào đúng `/library`; Vitest: 401 giữa chừng về Đăng nhập, mất kết nối bật cờ `offline` rồi tự tắt. **Biểu ngữ mất kết nối chỉ kiểm bằng Vitest, chưa có e2e ngắt mạng thật** |
| 9 | Khả năng tiếp cận: bàn phím, axe, tương phản ≥ 4,5:1 | **PASS có điều kiện khai báo** | axe (WCAG 2 A và AA, 2.1 và 2.2 AA) 0 vi phạm `serious` hoặc `critical` ở Đăng nhập, Đổi mật khẩu, Thư viện trống, Thư viện có ảnh lỗi, Thư viện có ảnh sẵn sàng và Thư viện tiếng Việt, cả hai trình duyệt; bàn phím: nhập đăng nhập bằng Tab và Enter, chọn và xóa ảnh chỉ bằng bàn phím (Tab tới hộp chọn, Space, Enter, Esc); `tools/web/check_contrast.cjs`: chữ thường nhỏ nhất 5,84:1, `--border-strong` 3,93:1 trên nền và 3,58:1 trên mặt nổi (đã nâng từ `#5a5a5a`: chỉ 2,62 và 2,39:1, dưới 3:1 của WCAG 1.4.11). **Tải lên bằng bàn phím, trình đọc màn hình thật và kiểm tay ở các trạng thái khác chưa thử** |
| 10 | Chrome và Edge; không có thanh cuộn ngang ở 768, 1024, 1280, 1440 px | **PASS** | Playwright `chrome` và `msedge`: 7 test × 2 = 14 passed; bố cục `scrollWidth - clientWidth ≤ 0` ở 4 độ rộng cho `/library` và `/change-password` |
| 11 | Thanh quy trình 4 bước (bước ① hiện tại có `aria-current`, ②③④ mờ, không bấm được, "Coming soon") | **PASS** | Vitest và e2e: `aria-current="step"` ở "Upload photos", 3 bước `aria-disabled`, 3 chữ "Coming soon", không có liên kết |
| 12 | Hồi quy: workspace đạt, wasm không đổi, bốn luồng API cũ, giấy phép npm, không yêu cầu mạng ra ngoài | **PASS** | 59 binary, **433 passed**, 0 failed, 0 warning của crate dự án (GĐ1d5d 427 + 6 test `web`); wasm **1827930 byte** (không đổi), `cargo tree -p edp-wasm` không có `edp-api`, `axum`, `tokio`, `tower`, `tract`, `zip`...; `run_e2e_ingest.ps1` bốn luồng đều thoát 0: ingest 22/22, auth 24/24, autoedit 22/22, export 23/23; giấy phép npm: gói chạy thật 11 đều MIT, ISC, OFL-1.1; mỗi test Playwright chạy qua fixture `guard`: 0 yêu cầu ra nguồn gốc khác, 0 vi phạm CSP, 0 lỗi JavaScript; log máy chủ 0 bí mật, 0 đuôi RAW, 0 `RAW_DECODE_LIMIT` |
| 13 | Tài liệu | **PASS** | `ui-ux.md` (2.1 và 7), `deployment.md` (`EDP_WEB_DIR`, build giao diện, kiểm), `architecture.md` (`web/`), `security-privacy.md` (CSP, tiêu đề, TLS hiện trạng), tài liệu này và `GD1d6a-huong-dan-duyet-giao-dien.md` |
| 14 | Duyệt bằng mắt của chủ dự án | **PASS có điều kiện khai báo** | chủ dự án chốt ngày 2026-11-16, nguyên văn: "ổn rồi" (sau hướng dẫn `GD1d6a-huong-dan-duyet-giao-dien.md`). Biên bản chỉ ghi nhận xét chung: không ghi đã xem từng mục (tải RAW, xóa, mất kết nối, bàn phím), không ghi nhận xét về bản dịch tiếng Việt hay màu; màu, cỡ chữ, bố cục và bản dịch giữ giá trị đề xuất |

## Kết quả đo

- Kiểm tĩnh và đơn vị web: `tsc --noEmit` thoát 0; `check:i18n` 95 khóa; **Vitest 48 passed ở 3 lần chạy liên tiếp** (6 tệp test và một tệp `setup.ts`; plan ghi 7 tệp là đếm cả `setup.ts`).
- Build: `npm ci` thoát 0, 0 lỗ hổng báo; `web/dist`: JS 298827 byte (gzip khoảng 95 kB), CSS 13346 byte, 7 tệp phông `woff2` 218512 byte.
- Playwright thật: **14 passed** (4,7 phút), 0 hỏng, 0 flaky; thời gian chạy một trình duyệt (Chrome, Edge): đăng nhập và đổi mật khẩu 3,1 và 3,6 giây, hết phiên 0,9 và 1,0, ngôn ngữ 2,0 và 2,0, bố cục 1,7 và 1,4, RAW cụt 8,7 và 8,4, tải 10 RAW thật 124,6 và 117,7, mật khẩu tạm 0,9 và 1,0.
- Giấy phép: Rust `tower-http` 0.7.1 MIT; **368 gói Rust bên thứ ba, 0 gói ngoài nhóm thoáng** (GĐ1d5d: 362; chênh 6 gói là `tower-http` và gói kéo theo, chưa liệt kê tên từng gói). Gói dev ngoài nhóm thoáng (không nằm trong `web/dist`): 4 gói MPL-2.0 (`@axe-core/playwright`, `axe-core`, `lightningcss`, `lightningcss-win32-x64-msvc`).
- Máy chủ thử: cấu hình `EDP_MAX_DECODE_JOBS=1`, cổng 18090, `EDP_WEB_DIR=web\dist`.

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Không HTTPS; `EDP_COOKIE_SECURE` mặc định tắt | chủ dự án xác nhận 2026-11-16 chỉ cần thử trên máy này; HTTPS ở d6d | chỉ chạy qua `127.0.0.1`; mở ra máy khác phải có HTTPS trước (cách cấp chứng chỉ chưa chốt) |
| 2 | Màu, cỡ chữ, khoảng cách là **đề xuất của trợ lý**; `--border-strong` đã đổi sau khi đo | quy tắc 1 | chủ dự án đổi được ở cổng duyệt bằng mắt |
| 3 | Bản dịch tiếng Việt do trợ lý viết, chưa có người bản ngữ rà | quy tắc 1 | chủ dự án đọc ở cổng duyệt |
| 4 | Ngôn ngữ lưu theo trình duyệt (`localStorage`), không theo tài khoản | spec mục 6 | đổi trình duyệt thì về tiếng Anh |
| 5 | Gói dev MPL-2.0 (axe, `lightningcss`) | NFR-016 áp cho gói chạy thật | không nằm trong `web/dist` |
| 6 | e2e dùng 1 job giải mã và 10 RAW | bộ nhớ ảo trống có lúc dưới 4 GB (điểm lệch 8 của d5b) | thời gian lâu hơn |
| 7 | Chỉ Chrome và Edge bản đã cài; không Firefox, Safari, điện thoại | NFR-014 | |
| 8 | Bước ②③④ chỉ là chỗ giữ | spec: d6b đến d6d | |
| 9 | Chưa kiểm: tải lên bằng bàn phím, trình đọc màn hình thật, ngắt mạng thật bằng e2e, tải nặng, nhiều tab, pentest | ngoài phạm vi d6a | |
| 10 | Lần giao Task 1 đầu tiên bị chặn vì bộ nhớ ảo trống 1,8 đến 2,2 GB (dưới ngưỡng 4 GB của plan); chạy lại ở 8,3 GB | quy tắc bộ nhớ của plan, không hạ ngưỡng | không ảnh hưởng kết quả |
| 11 | Lệch số đếm nhỏ: `npm ci` báo 106 gói thêm còn script giấy phép đếm 105 (nguyên nhân chưa tra); 368 gói Rust (plan kỳ vọng 362); plan ghi 7 tệp Vitest (thực tế 6 tệp test + `setup.ts`) | số đếm, không phải lỗi kiểm thử | |

## Phát hiện

- **Viền nút và ô nhập dưới 3:1.** `check_contrast.cjs` cho `--border-strong` `#5a5a5a` chỉ 2,62:1 (nền) và 2,39:1 (mặt nổi): axe không phát hiện vì chỉ kiểm tương phản chữ, không kiểm tương phản thành phần giao diện (WCAG 1.4.11). Đã nâng lên `#757575` rồi đo lại và chạy lại e2e 14/14.
- **PowerShell 5.1 và tên tệp.** Hai lỗi của trình điều phối đã sửa ở thư mục thử trước khi chép: `ConvertTo-Json` của mảng chuỗi đọc từ `Get-Content` thành mảng đối tượng, và `Get-Content` không có `-Encoding UTF8` đọc sai tên tệp có ký tự không phải ASCII.
- Hai lần chạy e2e đầu ở thư mục thử có test tải RAW hỏng (lần 1: 6 trên 7 test đạt trên Chrome, lần 2: 12 trên 14) đều do hai lỗi trình điều phối nói trên, không phải lỗi giao diện; từ lần sau đó 14/14 đạt.

## Việc còn mở sau GĐ1d6a

d6b (chọn chủ đề, auto-edit, xem kết quả, hộp thoại xuất và tải); d6c (Editor, xem trước bằng WASM, thanh kéo, Recipe, lịch sử); d6d (HTTPS và đóng gói triển khai: cách cấp chứng chỉ chưa chốt); giao diện quản trị tài khoản (UC-011, UC-013); chủ đề cá nhân; auto-edit hàng loạt; chỉnh vùng bằng cọ; d4 (hoãn); ngắt mạng thật bằng e2e.
