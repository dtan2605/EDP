# GĐ1d5a — Nền máy chủ `edp-api`: tài khoản, phiên, nhật ký, health

Ngày: 2026-11-15. Trạng thái: **đã duyệt 2026-11-15** (thiết kế duyệt từng phần trong phiên brainstorm, rồi chủ dự án duyệt bản viết thành tài liệu này).

Đây là lát đầu của sub-project (d5) "lớp máy chủ" ở lộ trình `docs/superpowers/specs/2026-11-12-edp-gd1d1-export-exact-design.md` mục 8. (d5) chia thành bốn lát theo lớp, mỗi lát có spec, plan và cổng duyệt riêng: **d5a nền (tài liệu này)**, d5b tải RAW lên và job nhập ảnh, d5c chủ đề, auto-edit job và Recipe có version, d5d xuất, tải có chữ ký và lô.

## 1. Mục tiêu và phạm vi

**Mục tiêu:** có một tiến trình `edp-api` chạy được, chỉ cho người đã đăng nhập bằng tài khoản cục bộ do quản trị tạo (DEC-017, BR-004, FR-001 đến FR-003), với phiên có hạn (DEC-029), khóa tạm khi đăng nhập sai (FR-002), nhật ký hoạt động (DEC-029), và `/healthz`, `/readyz`. Các lát sau chỉ việc thêm endpoint trên nền này.

**Trong phạm vi:**
- crate `edp-api` (chỉ native, không vào `edp-wasm`; d5a chưa phụ thuộc `edp-engine`, `edp-raw`);
- migration SQLite `0001`: bảng `user`, `session`, `audit_log`;
- API: `POST /v1/auth/login`, `POST /v1/auth/logout`, `GET /v1/auth/me`, `POST /v1/auth/password`; quản trị: `GET` và `POST /v1/admin/users`, `POST /v1/admin/users/{id}/lock`, `/unlock`, `/reset-password`, `GET /v1/admin/audit`; `GET /healthz`, `GET /readyz`;
- lệnh `edp-api serve` và `edp-api create-admin --email <email>`;
- tác vụ nền mỗi giờ xóa phiên hết hạn và nhật ký quá hạn;
- cập nhật tài liệu kỹ thuật: `docs/api/openapi.yaml`, `docs/data/data-model.md`, `docs/ops/deployment.md`, `docs/architecture/architecture.md`, `docs/security/security-privacy.md`.

**Ngoài phạm vi (lát sau hoặc việc khác):** tải ảnh, job, hàng đợi (d5b); chủ đề, Recipe (d5c); xuất, lô (d5d); giao diện cấu hình ổ lưu trữ (UC-013, FR-033, FR-034) và xóa dữ liệu tài khoản theo yêu cầu (FR-037, UC-011 nhánh xóa); ngôn ngữ giao diện (FR-036, thuộc d6); HTTPS; xem trước WebSocket; mask; lệnh câu chữ; giao diện web.

## 2. Căn cứ (tài liệu đã duyệt)

| ID | Nội dung dùng |
|---|---|
| DEC-004, DEC-006, DEC-015 | 1 đến 20 người, nội bộ, máy hiện có chạy liên tục là máy chủ |
| DEC-017, BR-004, FR-003 | tài khoản cục bộ do quản trị tạo; không tự đăng ký |
| DEC-022, FR-001 | mỗi người chỉ thấy ảnh của mình (nền cho các lát sau: mọi truy vấn dữ liệu của người dùng đều theo `user_id` của phiên) |
| FR-002 | 5 lần sai liên tiếp trong 15 phút thì khóa 15 phút, kể cả khi mật khẩu đúng (Đề xuất trong SRS) |
| DEC-029 | nhật ký đăng nhập, tải lên, xuất, xóa (không ghi nội dung ảnh) giữ 90 ngày; phiên hết hạn sau 8 giờ không hoạt động |
| UC-011, AC-FR-003-04 | quản trị tạo, khóa, mở khóa, đặt lại mật khẩu; mật khẩu tạm, người dùng phải đổi ở lần đăng nhập đầu (Đề xuất) |
| ADR-008 | SQLite, hàng đợi trong tiến trình, lưu tệp cục bộ (Proposed; chủ dự án chốt giữ SQLite 2026-11-15) |
| ADR-009 | chạy native trên Windows |
| `docs/security/security-privacy.md` mục 3.1 | băm mật khẩu bằng thuật toán chuyên dụng (argon2), giới hạn đăng nhập sai, đổi mật khẩu, thu hồi phiên |

Tài liệu kỹ thuật (kiến trúc, OpenAPI, mô hình dữ liệu) là đề xuất của trợ lý (SRC-004), được cập nhật theo spec này; SRS không đổi, không cần CR.

## 3. Quyết định của chủ dự án trong phiên brainstorm (2026-11-15)

1. Chia (d5) thành bốn lát theo lớp (d5a đến d5d).
2. Cơ sở dữ liệu giữ **SQLite** (không dùng MSSQL; dịch vụ SQL Server Express có sẵn trên máy không dùng cho EDP).
3. **HTTP, cấu hình được** ở d5a: cờ `Secure` của cookie bật hoặc tắt bằng cấu hình; cách cấp HTTPS (proxy ngược, chứng chỉ nội bộ hay tên miền) chốt ở d6 khi cần WebGPU từ máy khác.
4. Quản trị đầu tiên tạo bằng **lệnh dòng lệnh** `edp-api create-admin`, hỏi mật khẩu trên màn hình, không nhận mật khẩu qua tham số hay biến môi trường.
5. **Cookie phiên** thay cho bearer token của bản nháp OpenAPI.
6. Phạm vi d5a như mục 1 (UC-013, FR-033, FR-034, FR-037 để lát quản trị sau).
7. Nhật ký **thêm** các hành động ngoài DEC-029.

## 4. Thiết kế

### 4.1 Thư viện (phiên bản lấy từ `cargo search` ngày 2026-11-15; plan ghim `=` đúng bản đã kiểm như phần còn lại của workspace)

`axum` 0.8.9, `tokio` 1.54.1, `sqlx` 0.9.0 (SQLite, truy vấn kiểm tra lúc chạy, migration nhúng), `argon2` 0.6.0 (tham số mặc định của thư viện, argon2id), `tower-http` 0.7.1, `tracing` 0.1.44, `tracing-subscriber` 0.3.23, `rpassword` 7.5.5, `time` 0.3.55, `uuid` 1.29.2; đã có trong workspace: `sha2` 0.11.1, `serde`, `serde_json`; `getrandom` 0.4.3 (đã nằm trong Cargo.lock) để sinh mã phiên. Mỗi thư viện mới phải kiểm giấy phép cho phép dùng nội bộ phi thương mại (NFR-016) trước khi ghim.

### 4.2 Cấu trúc crate

Một crate `edp-api` gồm thư viện và tệp chạy `edp-api`. Mô-đun: `config` (đọc biến `EDP_*`), `store` (mọi truy vấn SQLite; không nơi nào khác chạm DB, để sau này đổi sang cơ sở dữ liệu khác chỉ sửa ở đây, ADR-008), `auth` (băm mật khẩu, mã phiên, giới hạn đăng nhập), `audit`, `routes`, `error`. Quy tắc phụ thuộc của kiến trúc giữ nguyên: không crate nào khác phụ thuộc `edp-api`.

### 4.3 Cấu hình

| Biến | Mặc định | Ghi chú |
|---|---|---|
| `EDP_BIND` | `127.0.0.1:8080` | **mới**; mở ra mạng bằng cách đặt `0.0.0.0:<cổng>` rõ ràng |
| `EDP_COOKIE_SECURE` | `false` | **mới**; đặt `true` khi có HTTPS |
| `EDP_DB_PATH` | `<EDP_DATA_DIR>/edp.sqlite` | |
| `EDP_DATA_DIR` | `data` | thư mục dữ liệu (bố cục `data-model.md` mục 3; d5a chỉ tạo thư mục gốc) |
| `EDP_SESSION_IDLE_SECONDS` | 28800 | DEC-029 |
| `EDP_AUDIT_RETENTION_DAYS` | 90 | DEC-029 |
| `EDP_LOG_LEVEL` | `info` | |

Giá trị sai (số âm, đường dẫn không ghi được) làm tiến trình thoát mã 2 kèm thông báo rõ.

### 4.4 Lược đồ (migration `0001`)

- `user`: các cột của `data-model.md` mục 2, cộng `must_change_password INTEGER NOT NULL DEFAULT 1`, `failed_count INTEGER NOT NULL DEFAULT 0`, `first_failed_at TEXT`, `locked_until TEXT`. Email lưu chữ thường, duy nhất.
- `session`: `id` (SHA-256 của mã phiên, dạng hex), `user_id` (khóa ngoại, xóa theo), `created_at`, `last_seen_at`, `revoked_at`.
- `audit_log`: như `data-model.md` mục 2.0b nhưng `action` thêm `login_failed`, `logout`, `account_create`, `account_lock`, `account_unlock`, `password_reset`, `password_change` (ngoài `login`, `upload`, `export`, `delete`, `account_data_delete` có sẵn). Không ghi mật khẩu, băm, địa chỉ ảnh hay nội dung ảnh.

`data-model.md` được cập nhật khớp.

### 4.5 Phiên

Mã phiên 256 bit ngẫu nhiên từ hệ điều hành, gửi bằng cookie `edp_session` (`HttpOnly`, `SameSite=Strict`, `Path=/`, `Secure` theo `EDP_COOKIE_SECURE`); chỉ bản băm SHA-256 nằm trong DB. Phiên hết hạn khi `now − last_seen_at` vượt `EDP_SESSION_IDLE_SECONDS` hoặc bị thu hồi. `last_seen_at` chỉ ghi lại khi đã quá 60 giây kể từ lần ghi trước. Đăng nhập tạo phiên mới; đổi mật khẩu thu hồi mọi phiên khác của người đó; khóa tài khoản và đặt lại mật khẩu thu hồi mọi phiên của người đó.

### 4.6 Chống CSRF

Mọi phương thức khác `GET`, `HEAD`, `OPTIONS` bắt buộc tiêu đề `X-EDP-Request: 1` (thiếu thì 403 `CSRF_HEADER_REQUIRED`), cộng cookie `SameSite=Strict`. Một trang khác nguồn không đặt được tiêu đề tùy ý nếu không qua kiểm tra CORS, và d5a không bật CORS.

### 4.7 Đăng nhập và khóa tạm

`POST /v1/auth/login` nhận `{email, password}`. Mọi thất bại (không có tài khoản, sai mật khẩu, đang khóa tạm, tài khoản bị khóa) đều trả **cùng một** `401 AUTH_INVALID` với cùng thông điệp (AC-FR-001-02), và luôn thực hiện một phép băm mật khẩu (băm giả khi không có tài khoản) để thời gian trả lời không lộ email nào tồn tại. Đếm sai theo tài khoản: nếu `first_failed_at` cách quá 15 phút thì đếm lại từ 1; lần sai thứ 5 trong cửa sổ đặt `locked_until = now + 15 phút`; khi đang khóa, kể cả mật khẩu đúng cũng bị từ chối và không kéo dài khóa; đăng nhập đúng đặt `failed_count` về 0. Các số 5, 15, 15 là Đề xuất của SRS (FR-002), đặt thành hằng số có tên, không phải biến môi trường.

### 4.8 Mật khẩu

Băm bằng argon2id với tham số mặc định của thư viện. Độ dài tối thiểu **10 ký tự** (Đề xuất của trợ lý, chưa có trong SRS), tối đa 128; không bắt buộc ký tự đặc biệt. `POST /v1/auth/password` nhận `{current, new}`; đúng thì ghi băm mới, đặt `must_change_password = 0`, thu hồi các phiên khác. Người dùng có `must_change_password = 1` chỉ gọi được `me`, `logout`, `password`; các lệnh khác trả `403 PASSWORD_CHANGE_REQUIRED` (AC-FR-003-04). Mật khẩu quản trị tạo cho người khác luôn là mật khẩu tạm (`must_change_password = 1`); `create-admin` đặt `must_change_password = 0` vì người chạy lệnh chính là chủ mật khẩu.

### 4.9 API

Lỗi theo định dạng sẵn có `{code, message, request_id}` (`docs/api/openapi.yaml`); `request_id` sinh cho mỗi yêu cầu và có trong log.

| Endpoint | Quyền | Kết quả chính |
|---|---|---|
| `POST /v1/auth/login` | công khai | 200 `{user}` và cookie; 401 `AUTH_INVALID` |
| `POST /v1/auth/logout` | phiên | 204, thu hồi phiên, xóa cookie |
| `GET /v1/auth/me` | phiên | `{id, email, is_admin, must_change_password}` |
| `POST /v1/auth/password` | phiên | 204; 401 `AUTH_INVALID` nếu sai mật khẩu hiện tại; 422 `PASSWORD_TOO_WEAK` |
| `GET /v1/admin/users` | quản trị | danh sách `{id, email, is_admin, disabled_at, created_at}` |
| `POST /v1/admin/users` | quản trị | `{email, temp_password}` tạo tài khoản; 409 `EMAIL_EXISTS` (AC-FR-003-02); không có tự đăng ký |
| `POST /v1/admin/users/{id}/lock`, `/unlock` | quản trị | đặt hoặc xóa `disabled_at`; khóa thu hồi mọi phiên (AC-FR-003-03); quản trị không tự khóa mình (409 `CANNOT_LOCK_SELF`) |
| `POST /v1/admin/users/{id}/reset-password` | quản trị | `{temp_password}`; đặt `must_change_password = 1`, xóa khóa tạm, thu hồi mọi phiên |
| `GET /v1/admin/audit` | quản trị | `?from=&to=&limit=`, mới nhất trước |
| `GET /healthz` | công khai | 200 khi tiến trình sống |
| `GET /readyz` | công khai | 200 khi mở được DB và thư mục dữ liệu ghi được; 503 kèm thành phần hỏng (không lộ đường dẫn) |

Người không phải quản trị gọi `/v1/admin/*` nhận 403 `FORBIDDEN`; chưa đăng nhập nhận 401 `AUTH_REQUIRED`.

### 4.10 Lệnh dòng lệnh

`edp-api serve` chạy máy chủ (tự áp migration khi khởi động). `edp-api create-admin --email <email>` đọc mật khẩu hai lần từ bàn phím (`rpassword`, không hiện ký tự), tạo quản trị; nếu email đã có thì cập nhật mật khẩu và đặt `is_admin = 1` (dùng khi quên mật khẩu quản trị). Mã thoát: 0 đạt, 2 lỗi cấu hình hoặc môi trường, 64 sai tham số.

### 4.11 Tác vụ nền

Mỗi giờ (và một lần khi khởi động) xóa phiên đã thu hồi hoặc quá hạn, và `audit_log` quá `EDP_AUDIT_RETENTION_DAYS` ngày.

### 4.12 Ghi log

`tracing` có cấu trúc, `request_id` xuyên suốt; không log mật khẩu, băm, mã phiên hay thân yêu cầu của `/v1/auth/*` và `/v1/admin/users`.

## 5. Tiêu chí ra

| # | Tiêu chí | Kiểm bằng |
|---|---|---|
| 1 | Đăng nhập đúng trả `me` đúng người; mọi kiểu đăng nhập thất bại trả cùng mã và thông điệp | test tích hợp (SQLite tạm, `tower`, không mở cổng) |
| 2 | 5 lần sai trong 15 phút thì khóa kể cả mật khẩu đúng; sau 15 phút mở lại; không kéo dài khóa khi đang khóa | test với đồng hồ giả hoặc hằng số rút ngắn trong test |
| 3 | Phiên hết hạn theo `EDP_SESSION_IDLE_SECONDS`; đăng xuất, đổi mật khẩu, khóa, đặt lại mật khẩu thu hồi đúng các phiên | test |
| 4 | Quản trị tạo được tài khoản, email trùng bị 409, không có đường tự đăng ký; người thường nhận 403 ở `/v1/admin/*`; chưa đăng nhập nhận 401 | test |
| 5 | Cổng `must_change_password`: chỉ `me`, `logout`, `password` gọi được | test |
| 6 | Thiếu `X-EDP-Request` ở yêu cầu thay đổi dữ liệu bị 403 | test |
| 7 | Nhật ký ghi đúng hành động và không ghi mật khẩu hay băm; dọn quá hạn đúng ngưỡng | test |
| 8 | Không có mật khẩu, băm hay mã phiên trong phản hồi và log | test quét phản hồi và log bắt được |
| 9 | `create-admin` và `serve` chạy thật; luồng đầu cuối bằng `curl` (đăng nhập, tạo người dùng, đổi mật khẩu, khóa, khóa tạm) | controller chạy tiến trình thật, ghi lệnh và kết quả |
| 10 | `cargo test --workspace` đạt, wasm không đổi, `cargo tree -p edp-wasm` không có `edp-api`, `sqlx`, `axum`, `tokio` | lệnh |
| 11 | Tài liệu: `openapi.yaml`, `data-model.md`, `deployment.md`, `architecture.md`, `security-privacy.md`, `GD1d5a-results.md` | đọc lại |

Mốc kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`.

## 6. Rủi ro và giới hạn khai báo trước

1. **Không HTTPS** ở d5a (chủ dự án chốt): mật khẩu và cookie đi trần trên mạng nội bộ nếu mở `EDP_BIND` ra ngoài localhost; phải có HTTPS trước khi nhóm dùng thật (d6). Cờ `Secure` mặc định tắt.
2. **Tham số không hiệu chuẩn:** độ dài mật khẩu tối thiểu 10, tham số argon2 mặc định, cửa sổ ghi `last_seen_at` 60 giây là đề xuất của trợ lý; chưa đo thời gian băm trên máy chủ thật (có thể chậm trên CPU yếu).
3. **Giới hạn đăng nhập theo tài khoản**, không theo địa chỉ IP: kẻ tấn công cố ý đoán sai có thể khóa tài khoản của người khác (tự khóa 15 phút). Đây là hệ quả của FR-002 như SRS ghi; không chống được dò mật khẩu phân tán nhiều tài khoản.
4. **Chưa thử từ máy khác** trong mạng; chỉ localhost.
5. **SQLite một người ghi:** đủ cho quy mô này (ADR-008); không kiểm tải.
6. **Không kiểm thử bảo mật chuyên sâu** (không pentest); chỉ test hành vi ở mục 5.
7. **Quản trị duy nhất có thể tự khóa** chính mình bị chặn (`CANNOT_LOCK_SELF`), nhưng quản trị cuối cùng có thể bị quản trị khác khóa; `create-admin` luôn khôi phục được.

## 7. Cách làm

Theo quy trình dự án: plan viết từ mã đã chạy thử ở thư mục thử (`E:\tools\probe\gd1d5a`), subagent Haiku 5.5 chép và kiểm, controller xác minh bằng chạy lại và chạy thật; không commit, không `git init`. Test tích hợp không cần GPU hay RAW nên `cargo test --workspace` không thêm biến môi trường.
