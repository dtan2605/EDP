# GĐ1d6a — Giao diện web: nền, đăng nhập và Thư viện ảnh

Ngày: 2026-11-15. Trạng thái: **chờ chủ dự án duyệt** (thiết kế đã duyệt trong phiên brainstorm 2026-11-15; tài liệu này là bản viết thành văn).

Lát đầu của (d6) giao diện web và HTTPS. (d6) chia: **d6a nền giao diện, đăng nhập, Thư viện (tài liệu này)**; d6b chọn chủ đề, auto-edit, xem kết quả, hộp thoại xuất và tải; d6c Editor (xem trước bằng WASM, thanh kéo, Recipe, lịch sử); d6d HTTPS và đóng gói triển khai; sau đó giao diện quản trị, chủ đề cá nhân, auto-edit hàng loạt, chỉnh vùng bằng cọ. (d4 DNG kèm XMP được chủ dự án hoãn ngày 2026-11-15.)

## 1. Mục tiêu và phạm vi

**Mục tiêu:** người dùng mở một địa chỉ, đăng nhập, tải nhiều ảnh RAW với tiến độ từng tệp, thấy thư viện thumbnail và trạng thái xử lý, thử lại ảnh lỗi, xóa ảnh có xác nhận, đổi ngôn ngữ giao diện; giao diện thể hiện rõ quy trình 4 bước để người mới biết mình đang ở đâu và bước kế tiếp.

**Trong phạm vi:**
- ứng dụng web `web/` (React + TypeScript + Vite) do `edp-api` phục vụ cùng cổng;
- màn hình: **Đăng nhập**, **Đổi mật khẩu bắt buộc**, **Thư viện**; menu người dùng (đổi mật khẩu, đăng xuất); chuyển ngôn ngữ en/vi (FR-001, FR-002, FR-004, FR-005, FR-007, FR-032, FR-036, UC-001, UC-002, UC-010);
- thanh quy trình 4 bước (bước ① hoạt động; ② ③ ④ hiện mờ "Sắp có");
- hệ thiết kế (biến màu, cỡ chữ, khoảng cách) tối, nền xám trung tính;
- kiểm thử thành phần (Vitest) và đầu-cuối (Playwright, Chrome và Edge); quét khả năng tiếp cận tự động (axe-core).

**Ngoài phạm vi:** chọn chủ đề, auto-edit, xem hay chỉnh ảnh, xuất file (d6b, d6c); giao diện quản trị tài khoản (UC-011), chủ đề cá nhân; HTTPS (d6d); WASM; điện thoại và máy tính bảng; theo dõi dung lượng đã dùng (API chưa có).

## 2. Căn cứ (tài liệu đã duyệt)

| ID | Nội dung dùng |
|---|---|
| UC-001, FR-001, FR-002, FR-036 | đăng nhập, khóa tạm 5 lần sai, phiên hết sau 8 giờ không hoạt động |
| FR-003, AC-FR-003-04 | mật khẩu tạm phải đổi trước khi dùng (API trả 403 `PASSWORD_CHANGE_REQUIRED`) |
| FR-004, AC-FR-004-01, AC-FR-004-02 | mặc định tiếng Anh, chuyển sang tiếng Việt và vẫn giữ khi đăng nhập lại; UXP-003, NFR-012 |
| UC-002, FR-005, FR-006, FR-007 | tải nhiều RAW, mỗi tệp xử lý độc lập, ảnh `ready`, lỗi kèm hãng và model, thử lại |
| UC-010, FR-032 | xóa ảnh sau khi người dùng xác nhận |
| NFR-013 | khả năng tiếp cận: thao tác bằng bàn phím, ARIA, tương phản AA |
| NFR-014, DEC-027 | Chrome và Edge bản hiện hành là ưu tiên |
| NFR-016 | giấy phép thành phần (thư viện web phải cho dùng nội bộ phi thương mại) |
| `docs/ux/ui-ux.md` mục 1, 2.1, 6, 7, 8 | luồng, Thư viện, trạng thái và lỗi, tiếp cận và ngôn ngữ, thiết bị |
| `docs/architecture/architecture.md` | `web/` là React + TypeScript + Vite (đề xuất SRC-004; chủ dự án duyệt trong spec này) |
| `docs/api/openapi.yaml`, d5a đến d5d | API dùng: `auth`, `images`, `thumbnail` |

Tài liệu kỹ thuật là đề xuất của trợ lý (SRC-004); SRS không đổi, không cần CR.

## 3. Quyết định của chủ dự án trong phiên brainstorm (2026-11-15)

1. Bắt đầu d6 bằng **d6a** (nền giao diện + Thư viện), không gộp d6b, không làm HTTPS trước.
2. Công nghệ: **React + TypeScript + Vite**.
3. Phong cách: **tối mặc định, nền xám trung tính**; font hệ thống hoặc Inter, không logo.
4. Điều hướng: **thanh quy trình 4 bước ở trên cùng**, mỗi bước một màn hình riêng; bước chưa có làm mờ và ghi "Sắp có".
5. **Dùng skill thiết kế UI/UX** (`ui-ux-pro-max` 2.13.0): chủ dự án yêu cầu giao diện cơ bản, dễ dùng, theo quy trình rõ ràng, sắp đặt có chủ ý. Kết quả tra cứu: mẫu **Minimalism & Swiss** và font **Inter** được dùng; **bảng màu tím và xanh navy do skill đề xuất cho "Photo Editor" bị thay** bằng xám trung tính (đánh giá màu ảnh cần nền không ngả màu) và một màu nhấn; mẫu trang đích "Product Demo" không áp dụng cho ứng dụng.

## 4. Thiết kế

### 4.1 Cấu trúc `web/`

```
web/
  package.json, package-lock.json, tsconfig.json, vite.config.ts, index.html
  src/
    main.tsx, App.tsx, routes.tsx
    api/        # client có kiểu: http.ts (X-EDP-Request, lỗi), auth.ts, images.ts, errors.ts
    state/      # AuthContext, LibraryStore (danh sách, chọn, polling), UploadQueue
    screens/    # LoginScreen, ChangePasswordScreen, LibraryScreen
    components/ # AppShell, WorkflowBar, LanguageSwitch, UserMenu, UploadZone, UploadList, ImageCard, ConfirmDialog, Toast, EmptyState
    i18n/       # en.json, vi.json, index.ts
    styles/     # tokens.css, base.css, components.css
  tests/        # Vitest (thành phần) và e2e/ (Playwright)
```

Phụ thuộc chạy: `react`, `react-dom`, `react-router` (điều hướng, giữ liên kết sâu), `lucide-react` (biểu tượng SVG, ISC), `@fontsource-variable/inter` (font Inter OFL, **chứa trong gói**, không tải từ nguồn ngoài: NFR-011). Phụ thuộc phát triển: `vite`, `typescript`, `vitest`, `@testing-library/react`, `jsdom`, `@playwright/test`, `@axe-core/playwright`. **Phiên bản ghim đúng** (không dùng `^`), `package-lock.json` được giữ; kiểm giấy phép bằng `license-checker` hoặc tương đương: chỉ MIT, ISC, Apache, BSD, OFL (NFR-016).

### 4.2 Phục vụ bởi `edp-api`

- Biến mới **`EDP_WEB_DIR`** (mặc định `web/dist` tương đối thư mục chạy). Nếu thư mục tồn tại, `edp-api` phục vụ tệp tĩnh bằng `tower-http` (`ServeDir`, MIT; đường dẫn do thư viện chuẩn hóa, chống `..`), phiên bản ghim lúc làm thăm dò. Nếu không tồn tại: ghi cảnh báo, chỉ chạy API (không thoát; các test API cũ không đổi).
- Đường dẫn **không** bắt đầu bằng `/v1`, `/healthz`, `/readyz` và không khớp tệp: trả `index.html` (điều hướng trong ứng dụng). `/v1/...` không khớp trả JSON 404 như hiện nay.
- Tiêu đề: `index.html` `Cache-Control: no-cache`; `/assets/*` (tên có băm) `public, max-age=31536000, immutable`; mọi phản hồi tĩnh thêm `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `X-Frame-Options: DENY` và **`Content-Security-Policy: default-src 'self'; img-src 'self' data: blob:; style-src 'self'; script-src 'self'; connect-src 'self'; frame-ancestors 'none'`** (T6, `security-privacy.md`).
- Phát triển: `npm run dev` (Vite) có proxy `/v1`, `/healthz`, `/readyz` tới `127.0.0.1:8080`; đóng gói: `npm run build`.

### 4.3 Màn hình và quy trình

**Khung (AppShell):** thanh trên cùng gồm tên ứng dụng, **thanh quy trình** `① Tải ảnh › ② Chọn chủ đề › ③ Xem & chỉnh › ④ Xuất` (bước hiện tại tô sáng và có `aria-current="step"`; bước chưa có làm mờ, `aria-disabled`, kèm chữ "Sắp có"), chuyển `EN | VI`, menu người dùng (email; Đổi mật khẩu; Đăng xuất). Khung chỉ xuất hiện khi đã đăng nhập.

**Đăng nhập (`/login`):** email, mật khẩu (nhãn hiển thị rõ, không chỉ placeholder), nút "Sign in" có trạng thái đang xử lý; lỗi `AUTH_INVALID` hiện **gần ô nhập** bằng `role="alert"`, một thông điệp chung (đúng `AUTH_INVALID` của API: không tiết lộ tài khoản có tồn tại hay đang bị khóa); chuyển ngôn ngữ có sẵn ở góc. Đã đăng nhập thì chuyển về Thư viện.

**Đổi mật khẩu bắt buộc (`/change-password`):** hiện khi `must_change_password` hoặc API trả `PASSWORD_CHANGE_REQUIRED`; mật khẩu hiện tại, mật khẩu mới (hướng dẫn "10 đến 128 ký tự" ngay dưới ô, lỗi `PASSWORD_TOO_WEAK` cạnh ô), nhập lại; xong thì vào Thư viện. Không vào được màn khác trước khi đổi.

**Thư viện (`/library`, cũng là `/`):**
1. Đầu trang: tiêu đề "Library", số ảnh, vùng tải lên **"Drag RAW photos here or [Choose files]"** (nút thật; kéo thả chỉ là thêm lựa chọn, WCAG 2.2) nhận Canon, Nikon, Sony và các tệp họ TIFF và CR3 (API lọc theo nội dung).
2. **Danh sách tải lên** (hiện khi đang tải): mỗi tệp một dòng với tên, kích thước, thanh tiến độ, trạng thái (đang tải / đã nhận / lỗi); lỗi từng tệp hiện **cạnh tệp đó** (quá 200 MiB, không phải RAW, hết hạn mức, ổ đầy, bị ngắt) và các tệp khác vẫn tiếp tục (AC-FR-005-02); nút "Dismiss" cho dòng đã xong.
3. **Lưới ảnh** (cột tự co giãn, ô tối thiểu 200 px): ô có thumbnail (tải lười, giữ chỗ để không nhảy bố cục), tên tệp (cắt giữa, đủ chỗ xem đầy đủ khi trỏ chuột hay focus), hãng và model, kích thước ảnh, **trạng thái bằng chữ và biểu tượng** (Queued, Processing, Ready, Failed; không chỉ bằng màu), hộp tick chọn. Ảnh `failed`: thông điệp theo mã lỗi (`RAW_UNSUPPORTED` nêu hãng và model nếu có, `RAW_DECODE_LIMIT`, `INGEST_IO`) và nút **"Retry"** (FR-007, AC-FR-007-02). Ảnh đã có chủ đề (revision ≥ 1) hiện nhãn tên chủ đề.
4. **Chọn và xóa:** hộp "Select all"; khi có ảnh chọn hiện thanh thao tác **"Delete (N)"**; mở **hộp xác nhận** nêu số ảnh và "This cannot be undone", nút hủy là nút mặc định, nút xóa dùng màu cảnh báo; xóa từng ảnh, báo kết quả tổng ("Deleted 8 of 9; 1 failed") và giữ ảnh lỗi trong vùng chọn.
5. **Trạng thái trống:** "No photos yet" kèm hướng dẫn và nút "Choose files" (không để màn hình trống).
6. **Tải thêm:** "Load more" khi còn `next_cursor` (50 ảnh mỗi lần).
7. **Mất kết nối hoặc hết phiên:** biểu ngữ không chặn "Connection lost, retrying…" tự thử lại; 401 thì về Đăng nhập, **ghi nhớ đường dẫn đang mở** để quay lại sau khi đăng nhập (ui-ux.md mục 6).

**Quy trình (thanh 4 bước) ở d6a:** chỉ bước ① có nội dung; ②, ③, ④ vô hiệu hóa cho đến d6b và d6c. Thanh này là nơi duy nhất điều hướng giữa các bước; không có đường tắt rải rác ở nơi khác.

### 4.4 Hệ thiết kế (đề xuất của trợ lý, kiểm bằng công cụ trước khi chốt)

Theo skill: Minimalism & Swiss, Inter, **biến ngữ nghĩa** (không dùng giá trị màu thô trong thành phần).

| Biến | Giá trị đề xuất | Dùng cho |
|---|---|---|
| `--bg` | `#161616` | nền trang (xám trung tính, R=G=B) |
| `--surface`, `--surface-2` | `#1f1f1f`, `#282828` | thẻ, hộp thoại, vùng nhập |
| `--border` | `#3a3a3a` | đường viền |
| `--text`, `--text-muted` | `#ededed`, `#a3a3a3` | chữ chính, chữ phụ (tương phản ≥ 4,5:1 trên `--surface`) |
| `--accent`, `--on-accent` | `#5aa9e6`, `#0b0b0b` | nút chính, chọn, bước hiện tại, vòng focus |
| `--danger`, `--success`, `--warning` | `#ef6b6b`, `#5ec08a`, `#e5b04a` | xóa và lỗi, xong, cảnh báo |

Chữ: Inter, cỡ gốc 16 px, dòng 1,5; bậc 14/16/20/28. Khoảng cách theo lưới 4 px; bo góc 8 px; mật độ trung bình (dải khoảng cách 16 đến 64 px theo skill, mật độ 7/10). Chuyển động ngắn (150 đến 250 ms), chỉ trên độ mờ và dịch chuyển, tắt khi `prefers-reduced-motion`. Mục tiêu bấm tối thiểu 44 × 44 px; vòng focus luôn hiện; biểu tượng là SVG (lucide) kèm nhãn chữ hoặc `aria-label`, **không dùng emoji làm biểu tượng**.

### 4.5 Dữ liệu và lớp API

- `http.ts`: một hàm gọi chung, tự thêm `X-EDP-Request: 1` cho phương thức thay đổi dữ liệu, `credentials: 'same-origin'`, đọc lỗi `{code, message, request_id}` thành `ApiError(code, status)`; 401 `AUTH_REQUIRED` phát sự kiện "hết phiên"; 403 `PASSWORD_CHANGE_REQUIRED` phát sự kiện "phải đổi mật khẩu".
- **Thông điệp hiển thị lấy theo `code` từ bản dịch** (thông điệp của API là tiếng Việt cố định, không dùng trực tiếp ở giao diện); mã lạ thì dùng thông điệp chung "Something went wrong (code …, request …)" kèm `request_id` để báo lỗi.
- `AuthContext`: nạp `GET /v1/auth/me` khi mở; không đăng nhập thì chuyển `/login`.
- `LibraryStore`: trang đầu `GET /v1/images?limit=50`; ghép trang tiếp theo `next_cursor`; **làm mới mỗi 3 giây chỉ khi có ảnh `queued` hoặc `processing`** (và dừng khi tab ẩn); tải lên xong thêm ảnh mới vào đầu danh sách; chọn nhiều; xóa theo tuần tự có giới hạn song song 3.
- **Tải lên:** `XMLHttpRequest` (để có tiến độ byte), **một yêu cầu cho mỗi tệp** (`multipart/form-data`, trường `file`), tối đa **3 tệp song song**; đọc kết quả `items[0]` (`image` hoặc `error`); tệp quá 200 MiB bị chặn ngay ở trình duyệt với thông điệp rõ (vẫn dựa vào kiểm của máy chủ làm nguồn chính).
- Thumbnail: `<img src="/v1/images/{id}/thumbnail" loading="lazy" width height>` (cùng nguồn gốc nên cookie đi kèm); ảnh chưa `ready` hiện khung giữ chỗ.

### 4.6 Ngôn ngữ (FR-004, NFR-012)

Tệp `en.json` và `vi.json` chứa **mọi chuỗi chữ** (không viết cứng trong thành phần); hàm `t(key, params)` đơn giản tự viết (không thêm thư viện i18n), có kiểm tra khi build rằng hai tệp có **cùng tập khóa**. Mặc định `en`; lựa chọn lưu trong `localStorage` (`edp.lang`) nên giữ qua đăng xuất và đăng nhập lại trên cùng trình duyệt (AC-FR-004-02); `<html lang>` đổi theo; ngày giờ và kích thước tệp định dạng theo ngôn ngữ (`Intl`). **Giới hạn:** lựa chọn gắn với trình duyệt chứ chưa gắn với tài khoản (API chưa có trường ngôn ngữ); đăng nhập từ trình duyệt khác thì quay về tiếng Anh.

### 4.7 Khả năng tiếp cận (NFR-013) và nhãn

Mọi chức năng thao tác được bằng bàn phím (Tab, Enter, Space, Esc); thứ tự Tab theo thứ tự đọc; hộp thoại bẫy focus và trả focus; thông báo trạng thái động (tải xong, xóa xong, lỗi) qua vùng `aria-live`; lỗi biểu mẫu bằng `role="alert"` kèm liên kết `aria-describedby` tới ô; nhãn ô nhập luôn hiển thị; tên trang (`<title>`) đổi theo màn hình; bước hiện tại của thanh quy trình có `aria-current`. Quét `axe-core` ở từng màn hình: 0 vi phạm mức serious hoặc critical.

### 4.8 Kiểm thử

- **Vitest và Testing Library:** `t()` và đủ khóa hai ngôn ngữ; ánh xạ mã lỗi; hàng đợi tải lên (giới hạn 3 song song, lỗi một tệp không dừng tệp khác); `LibraryStore` (chọn, polling chỉ khi cần, ghép trang); `ConfirmDialog` (focus, Esc, nút mặc định); `WorkflowBar` (`aria-current`, bước mờ).
- **Playwright (Chrome `channel: 'chrome'` và Edge `channel: 'msedge'` đã cài sẵn, không tải trình duyệt):** đăng nhập sai, đăng nhập đúng, ép đổi mật khẩu tạm, tải RAW thật có tiến độ, tệp không phải RAW bị từ chối riêng, thumbnail và trạng thái, thử lại, xóa có xác nhận, đổi ngôn ngữ và giữ sau đăng nhập lại, hết phiên quay về Đăng nhập rồi trở lại đúng đường dẫn, chỉ dùng bàn phím, quét axe. Chạy trên **máy chủ thật** (`edp-api` với `EDP_WEB_DIR=web/dist`) và RAW thật; trình điều phối `tools/web/run_e2e_web.ps1`.

## 5. Tiêu chí ra

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | `edp-api` phục vụ `web/dist` (tệp tĩnh, `index.html` cho đường dẫn ứng dụng, tiêu đề an toàn và CSP, không phục vụ ngoài thư mục, không ảnh hưởng `/v1`) | test Rust (có thư mục thử và không có thư mục) và Playwright |
| 2 | Đăng nhập đúng và sai (thông điệp chung, `role="alert"`), khóa tạm vẫn là thông điệp chung, ép đổi mật khẩu tạm, đăng xuất | Playwright |
| 3 | Tải 10 RAW thật: tiến độ từng tệp, mỗi ảnh vào thư viện, tối đa 3 tệp song song, tệp không phải RAW hoặc quá lớn bị từ chối riêng và tệp khác vẫn nhận (AC-FR-005-01, AC-FR-005-02) | Playwright và Vitest |
| 4 | Thư viện: thumbnail đúng, trạng thái bằng chữ và biểu tượng, polling dừng khi hết ảnh đang xử lý, "Load more" | Playwright, Vitest |
| 5 | Ảnh lỗi hiện thông điệp theo mã, "Retry" đưa về hàng đợi (AC-FR-007-01, AC-FR-007-02) | Playwright |
| 6 | Xóa có hộp xác nhận (nút mặc định là hủy), xóa nhiều ảnh và báo kết quả, ảnh biến mất (FR-032) | Playwright |
| 7 | Ngôn ngữ: mặc định tiếng Anh, chuyển sang tiếng Việt, giữ sau đăng xuất và đăng nhập lại (AC-FR-004-01, AC-FR-004-02); hai tệp bản dịch cùng tập khóa; không có chuỗi chữ viết cứng trong thành phần | Vitest, Playwright |
| 8 | Hết phiên (401) về Đăng nhập rồi quay lại đúng đường dẫn; mất kết nối hiện biểu ngữ và tự thử lại | Playwright |
| 9 | Khả năng tiếp cận: thao tác chỉ bằng bàn phím trọn luồng; axe 0 vi phạm serious hoặc critical ở mọi màn hình; tương phản chữ ≥ 4,5:1 ở biến màu đã chọn | Playwright, script đo tương phản |
| 10 | Chạy được trên Chrome và Edge bản hiện hành (NFR-014); bố cục không có thanh cuộn ngang ở 1024, 1280, 1440 px và 768 px | Playwright |
| 11 | Quy trình 4 bước: bước ① hiện tại có `aria-current`; ②, ③, ④ mờ, không bấm được, ghi "Sắp có" | Vitest, Playwright |
| 12 | Hồi quy: `cargo test --workspace` đạt, wasm không đổi, `run_e2e_ingest.ps1` bốn luồng API vẫn đạt; giấy phép web (`npm`) chỉ MIT, ISC, Apache, BSD, OFL; không có yêu cầu mạng ra ngoài khi chạy (kiểm bằng log mạng của Playwright) | lệnh |
| 13 | Tài liệu: `ui-ux.md` (d6a đã cài), `deployment.md` (`EDP_WEB_DIR`, build giao diện), `architecture.md`, `security-privacy.md` (CSP, tiêu đề), `GD1d6a-results.md`, hướng dẫn duyệt bằng mắt | đọc lại |
| 14 | Duyệt bằng mắt của chủ dự án: giao diện dễ dùng, quy trình rõ, bố cục có chủ ý (ghi nhận xét nguyên văn; kết quả PASS, PASS có điều kiện khai báo hoặc FAIL) | chủ dự án chạy theo hướng dẫn |

## 6. Rủi ro và giới hạn khai báo trước

1. **Không HTTPS** (d6d): mật khẩu và cookie đi trần nếu mở `EDP_BIND` ra mạng; d6a chỉ nên chạy trong máy (`127.0.0.1`).
2. Bảng màu, cỡ chữ, khoảng cách là **đề xuất của trợ lý** chưa qua màn hình hiệu chuẩn; chưa có logo; không có chế độ sáng.
3. Chưa có Editor: bấm vào ảnh chưa mở được; bước ②, ③, ④ chưa dùng được.
4. Ngôn ngữ gắn với trình duyệt, chưa gắn với tài khoản (4.6).
5. Làm mới bằng thăm dò 3 giây (không WebSocket); với 10 người dùng là đủ, chưa đo tải.
6. `npm` cần mạng khi cài phụ thuộc; kết quả build ghim theo `package-lock.json`; node_modules không đưa vào gói (chỉ `web/dist`).
7. CSP chặt (`script-src 'self'`): d6c sẽ cần nới cho WASM (`'wasm-unsafe-eval'`) và phải sửa có chủ ý.
8. Playwright dùng Chrome và Edge đã cài trên máy; trình duyệt khác không thử.
9. Giao diện tiếng Việt do trợ lý dịch, chưa qua người đọc bản ngữ rà soát.
10. `thumbnail` trả `Cache-Control: private, no-store` nên trình duyệt tải lại thumbnail mỗi lần hiển thị; chấp nhận ở d6a.
11. Thông điệp lỗi của API là tiếng Việt cố định; giao diện không dùng chúng, mã lạ chỉ hiện thông điệp chung.

## 7. Cách làm

Như các lát trước, thêm bước thiết kế: tra cứu skill `ui-ux-pro-max` đã làm (mục 3.5) và checklist trước khi giao của skill dùng làm tiêu chí duyệt. Controller dựng khung và các màn hình ở thư mục thử `E:\tools\probe\gd1d6a` (bản sao dự án; `npm install` ở đó; kiểm bằng Playwright thật trên máy chủ thật), viết plan từ mã đã kiểm chứng, subagent Haiku 5.5 chép đúng tệp và chạy lệnh, controller kiểm lại độc lập, rồi chủ dự án duyệt bằng mắt (tiêu chí 14). Cổng duyệt: spec (tài liệu này) → plan → kết quả → duyệt bằng mắt.
