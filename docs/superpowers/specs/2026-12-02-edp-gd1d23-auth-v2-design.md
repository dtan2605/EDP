# GĐ1d23 — Xác thực v2 (lời mời, JWT, MFA, rate limit): thiết kế

Ngày: 2026-12-02. Nguồn: **CR-008 (Approved 2026-12-02)**, baseline BRD/SRS/Diagrams **v0.15 APPROVED (DEC-047)**; FR-001, FR-002, FR-003, FR-035, FR-036, **FR-046, FR-047, FR-048**; BR-004; DEC-017, DEC-029, **DEC-044, DEC-045, DEC-046**; SRC-026. Yêu cầu của chủ dự án (trích): "tính năng đăng ký đăng nhập hoàn chỉnh, với đầy đủ log audit, rate limit, jwt và cả multifactor".

Lát này chỉ đụng `crates/edp-api`, `web/`, `tools/api`, tài liệu. **Không đổi** engine, Recipe, WASM, `edp-auto`, định dạng xuất.

## 1. Nguyên tắc

1. **Web giữ cookie phiên `edp_session`** (DEC-046); JWT chỉ là đường thứ hai cho client ngoài trình duyệt. Mọi bộ trích xuất (`SessionUser`, `ActiveUser`, `AdminUser`) nhận **cookie hoặc Bearer**, nên handler cũ không phải sửa.
2. **Không mở đăng ký công khai** (BR-004, DEC-044). Chỉ có lời mời một lần do quản trị phát; mã nằm trong phần `#` của liên kết.
3. **Không đổi luồng người dùng thường khi chưa bật MFA**: đăng nhập đúng mật khẩu vẫn mở phiên như hiện nay.
4. **Mọi giới hạn tần suất đặt ở một middleware**, không rải trong handler, để không bỏ sót endpoint mới.
5. **Nhật ký không lưu IP, user-agent, mã, token hay nội dung ảnh** (Q-032, FR-035).
6. **Không thêm tiến trình**; rate limiter và vé MFA sống trong bộ nhớ/tiến trình `edp-api`, dữ liệu bền ở SQLite.

## 2. Quyết định kỹ thuật

| # | Quyết định | Lý do / giới hạn |
|---|---|---|
| K1 | `jsonwebtoken` **=12.0.0** (MIT), HS256, feature `rust_crypto` | Đã tra `cargo info`; không cần OpenSSL. Khóa 32 byte từ `EDP_JWT_KEY` (base64). |
| K2 | `totp-rs` **=6.0.0** (MIT), feature `otpauth` + `gen_secret` | RFC 6238; 30 giây, 6 chữ số, cửa sổ ±1. |
| K3 | `chacha20poly1305` **=0.11.0** (Apache-2.0 OR MIT) | Mã hóa secret TOTP khi lưu; khóa 32 byte `EDP_MFA_KEY`; nonce 12 byte ngẫu nhiên cho mỗi lần mã hóa. |
| K4 | `lettre` **=0.11.24** (MIT), feature `tokio1`, `tokio1-rustls-tls`, `builder`, `smtp-transport` | Gửi lời mời qua SMTP; TLS do URL quyết định (`smtps://`). |
| K5 | Rate limiter **tự viết** trong `ratelimit.rs` (cửa sổ cố định, `HashMap` sau `Mutex`) | Không thêm phụ thuộc; 10 người dùng nên đủ; dễ test bằng `Clock`. Không dùng `tower_governor`. |
| K6 | Refresh token **đục** (32 byte ngẫu nhiên), lưu SHA-256; access token JWT | Xoay vòng và phát hiện dùng lại cần trạng thái ở máy chủ; JWT một mình không thu hồi được. |
| K7 | Vé MFA (ticket) là token ngẫu nhiên 32 byte, lưu băm, dùng một lần, 300 giây | Không đặt secret/trạng thái MFA trong vé; vé không phải phiên. |
| K8 | Mã khôi phục: 10 mã, mỗi mã 10 ký tự base32 (bỏ `0O1I`), lưu SHA-256 | Đủ dài để không dò; hiển thị một lần. |
| K9 | Secret TOTP mã hóa `nonce(12) || ciphertext`, base64 | Không lưu plaintext; khóa ngoài DB. |
| K10 | Đăng xuất bằng JWT: tăng `user.token_version` | Thỏa AC-FR-048-04 (token cũ bị từ chối ngay); hệ quả: đăng xuất một client thu hồi mọi access token của người đó (≤15 phút vốn đã ngắn). Ghi rõ ở mục 12. |
| K11 | Cổng giao thông an toàn = **địa chỉ bind là loopback** | Chưa có TLS (d6d). Xem mục 10.2 về hệ quả bắt buộc. |

## 3. Dữ liệu — migration `0008_auth_v2.sql`

`user` thêm cột (đều có mặc định để hàng cũ hợp lệ):

| Cột | Kiểu | Ý nghĩa |
|---|---|---|
| `token_version` | INTEGER NOT NULL DEFAULT 0 | Claim `ver`; tăng khi cần thu hồi mọi JWT. |
| `mfa_enabled` | INTEGER NOT NULL DEFAULT 0 | Đã xác nhận TOTP. |
| `mfa_secret_enc` | TEXT | Secret đã mã hóa (K9). |
| `mfa_confirmed_at` | TEXT | Thời điểm bật. |
| `mfa_last_step` | INTEGER | Bước TOTP đã nhận gần nhất (chống dùng lại). |
| `mfa_failed_count` | INTEGER NOT NULL DEFAULT 0 | Đếm mã sai. |
| `mfa_locked_until` | TEXT | Khóa tạm sau 5 mã sai. |

Bảng mới:

- `mfa_recovery_code(id INTEGER PK AUTOINCREMENT, user_id TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE, code_hash TEXT NOT NULL, created_at TEXT NOT NULL, used_at TEXT, UNIQUE(user_id, code_hash))`.
- `mfa_ticket(id TEXT PK, user_id TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE, purpose TEXT NOT NULL CHECK (purpose IN ('verify','enroll')), created_at TEXT NOT NULL, expires_at TEXT NOT NULL, used_at TEXT)` + index `mfa_ticket_user`.
- `refresh_token(id TEXT PK, user_id TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE, family_id TEXT NOT NULL, token_hash TEXT NOT NULL UNIQUE, created_at TEXT NOT NULL, expires_at TEXT NOT NULL, used_at TEXT, revoked_at TEXT, replaced_by TEXT)` + index `refresh_user`.
- `registration_invite(id TEXT PK, email TEXT NOT NULL, token_hash TEXT NOT NULL UNIQUE, created_by TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE, created_at TEXT NOT NULL, expires_at TEXT NOT NULL, used_at TEXT, revoked_at TEXT, email_sent INTEGER NOT NULL DEFAULT 0)` + index `invite_created_by`.

**Dựng lại `audit_log`** (vì `CHECK (action IN …)` không sửa được tại chỗ) và thêm `request_id TEXT`, `result TEXT NOT NULL DEFAULT 'ok'`. Danh sách hành động mới đầy đủ = danh sách cũ (`login`, `login_failed`, `logout`, `account_create`, `account_lock`, `account_unlock`, `password_reset`, `password_change`, `upload`, `export`, `delete`, `account_data_delete`) cộng `invite_create`, `invite_email_sent`, `invite_email_failed`, `invite_revoke`, `invite_accept`, `mfa_enroll_start`, `mfa_enroll`, `mfa_verify_failed`, `mfa_disable`, `mfa_reset`, `token_issue`, `token_refresh`, `token_revoke`, `rate_limited`. Chép dữ liệu cũ sang, `request_id` NULL, `result` `'ok'`.

`migrate()` thêm `if v < 8 { … }` và migration tự đặt `PRAGMA user_version = 8`.

`UserRow` thêm `token_version: i64`, `mfa_enabled: bool`, `mfa_secret_enc: Option<String>`, `mfa_last_step: Option<i64>`, `mfa_failed_count: i64`, `mfa_locked_until: Option<String>` (không đưa secret ra ngoài `store_auth.rs`).

## 4. Luồng

### 4.1 Đăng nhập (web, cookie)

`POST /v1/auth/login {email, password}`:

1. Rate limit lớp `auth` theo IP (20/phút).
2. Kiểm mật khẩu và khóa đăng nhập sai **như hiện nay** (5 lần/15 phút/khóa 15 phút, FR-002).
3. Giao thông **không an toàn** (bind không loopback): bỏ qua MFA, mở phiên, ghi cảnh báo `MFA_SKIPPED_INSECURE` (mục 10.2).
4. `mfa_enabled = 1` → trả **200** `{"mfa_required": true, "ticket": "…", "expires_in": 300}`; **không** đặt cookie, **không** ghi `login` (chỉ `login` khi mở phiên).
5. `is_admin = 1` và `mfa_enabled = 0` → trả **200** `{"mfa_setup_required": true, "ticket": "…", "expires_in": 300}` (vé `enroll`).
6. Còn lại: tạo phiên như hiện nay, ghi `login`, trả `Me` (thêm `mfa_enabled`).

### 4.2 Bật MFA (vé `enroll`)

- `POST /v1/auth/mfa/enroll {ticket}` → kiểm vé `enroll` (còn hạn, chưa dùng, người dùng chưa bật), sinh secret + 10 mã khôi phục, **xóa mã khôi phục cũ chưa dùng**, lưu secret mã hóa (chưa bật), trả `{secret, otpauth_url, recovery_codes}` một lần. Ghi `mfa_enroll_start`. Vé **chưa** bị tiêu ở bước này (còn dùng cho confirm).
- `POST /v1/auth/mfa/enroll/confirm {ticket, otp}` → kiểm vé `enroll` + TOTP hợp lệ + chưa dùng lại bước → đặt `mfa_enabled = 1`, `mfa_confirmed_at`, tiêu vé, **mở phiên** (cookie) và trả `Me`. Ghi `mfa_enroll`.

### 4.3 Đăng nhập có MFA (vé `verify`)

- `POST /v1/auth/mfa/verify {ticket, otp}` → kiểm vé `verify` (còn hạn, chưa dùng, `mfa_enabled = 1`).
  - `otp` 6 chữ số: TOTP cửa sổ ±1; bước phải **lớn hơn** `mfa_last_step`; đúng thì lưu bước, tiêu vé, mở phiên, ghi `login`.
  - `otp` dạng mã khôi phục: so SHA-256 với mã chưa dùng; đúng thì đánh dấu dùng, tiêu vé, mở phiên, ghi `login` (kèm `result = 'recovery'`).
  - Sai: tăng `mfa_failed_count`; từ 5 lần trong 15 phút khóa MFA 15 phút (`mfa_locked_until`) trả `AUTH_INVALID`; ghi `mfa_verify_failed`.
- Vé hết hạn/dùng rồi/sai người: `MFA_TICKET_INVALID` (401).

### 4.4 Tắt MFA và đặt lại

- `POST /v1/auth/mfa/disable {password, otp}` (phiên hợp lệ): quản trị bị từ chối `MFA_REQUIRED_FOR_ADMIN` (403); người dùng thường phải đúng mật khẩu **và** TOTP; xóa secret/mã khôi phục, `mfa_enabled = 0`, tăng `token_version`, ghi `mfa_disable`.
- `POST /v1/admin/users/{id}/mfa-reset` (quản trị): xóa secret/mã khôi phục, `mfa_enabled = 0`, tăng `token_version`, thu hồi phiên, ghi `mfa_reset`. Không cho tự đặt lại chính mình (409 `CANNOT_RESET_SELF_MFA`) — tránh tự khóa.

### 4.5 JWT cho client ngoài

- `POST /v1/auth/token {email?, password?, ticket?, otp?}`:
  - Có `ticket` + `otp`: kiểm vé `verify` như 4.3 rồi cấp token (không đặt cookie).
  - Không có vé: kiểm email/mật khẩu + khóa đăng nhập sai; nếu cần MFA trả **200** `{"mfa_required": true, "ticket"}` (hoặc `mfa_setup_required`); nếu không, cấp token.
  - Trả `{access_token, token_type: "Bearer", expires_in, refresh_token, refresh_expires_in}`.
- `POST /v1/auth/token/refresh {refresh_token}`: tra băm.
  - Không thấy/đã thu hồi/hết hạn → 401 `TOKEN_INVALID`.
  - `used_at` khác NULL (dùng lại) → thu hồi **cả họ** `family_id`, ghi `token_refresh` `result = 'reuse_detected'`, trả 401 `TOKEN_REUSED`.
  - Hợp lệ → đánh dấu dùng, tạo refresh mới cùng họ, trả cặp mới. Ghi `token_refresh`.
- `POST /v1/auth/token/revoke {refresh_token}`: thu hồi cả họ, tăng `token_version`, ghi `token_revoke`. Trả 204 kể cả khi token không tồn tại (không dò).
- Access token: HS256, claim `sub`, `ver` (= `user.token_version`), `typ = "access"`, `jti`, `iat`, `exp` (900 giây). Sai chữ ký/hết hạn/`ver` lệch/tài khoản khóa → 401 `AUTH_REQUIRED`.
- Tăng `token_version` khi: đổi mật khẩu, đặt lại mật khẩu, khóa tài khoản, đặt lại MFA, tắt MFA, `token/revoke`.

### 4.6 Lời mời

- `POST /v1/admin/invites {email}` (quản trị, lớp `auth` theo IP):
  - Email sai định dạng → 422 `EMAIL_INVALID`; email đã có tài khoản → 409 `EMAIL_EXISTS` (chỉ quản trị gọi được nên không lộ cho người ngoài).
  - Đã có ≥ `EDP_INVITE_MAX_PENDING` (20) lời mời chờ của chính quản trị đó → 409 `INVITE_LIMIT`.
  - Tạo token 32 byte base64url, lưu băm, hạn `EDP_INVITE_TTL_HOURS` (168). Liên kết `{EDP_PUBLIC_BASE_URL}/register#{token}`.
  - Có `EDP_SMTP_URL` → gửi thư (tiêu đề + thân EN/VI ngắn, **không** kèm thông tin ảnh); thành công ghi `invite_email_sent`, lỗi ghi `invite_email_failed`; phản hồi luôn có `email_sent` và `link`.
  - Ghi `invite_create` (target = id lời mời).
- `GET /v1/admin/invites` → `{items:[{id,email,created_at,expires_at,status,email_sent}]}`, `status` ∈ `pending|used|revoked|expired`.
- `DELETE /v1/admin/invites/{id}` → thu hồi nếu còn chờ; ghi `invite_revoke`.
- `POST /v1/auth/register {token, password}` (lớp `auth` theo IP):
  - Token không thấy/đã dùng/thu hồi/hết hạn → 422 `INVITE_INVALID` (một thông báo chung).
  - Mật khẩu sai chính sách → 422 `PASSWORD_TOO_WEAK` (10…128).
  - Tạo người dùng `is_admin = 0`, `must_change_password = 0`, đánh dấu lời mời dùng, ghi `invite_accept`, **mở phiên** và trả `Me`. Email đã tồn tại (đua) → 422 `INVITE_INVALID`.

## 5. Rate limit

Middleware `rate_limit` (đặt sau `request_context`, trước `csrf`) phân lớp theo **phương thức + đường dẫn**:

| Lớp | Khóa | Ngưỡng/phút | Endpoint |
|---|---|---|---|
| `auth` | IP | 20 | `POST /v1/auth/login`, `/v1/auth/register`, `/v1/auth/mfa/verify`, `/v1/auth/mfa/enroll`, `/v1/auth/mfa/enroll/confirm`, `/v1/auth/token`, `/v1/auth/token/refresh`, `POST /v1/admin/invites` |
| `ai` | người dùng | 10 | `POST /v1/images/{id}/ai-edit`, `/ai-plan`, `POST /v1/themes/generate` |
| `export` | người dùng | 6 | `POST /v1/exports` |
| `write` | người dùng | 50 | Mọi `POST/PUT/DELETE` khác dưới `/v1/` **trừ** `PUT /v1/images/{id}/recipe` (tự lưu, FR-002 không liệt kê) và các đường của lớp trên |

- Khóa người dùng lấy từ Bearer hợp lệ hoặc cookie phiên; không xác định được thì dùng IP (yêu cầu đó sẽ 401 ở handler, nhưng vẫn bị đếm).
- Cửa sổ cố định 60 giây theo `Clock`; hết hạn thì đếm lại. Dọn mục cũ khi bản đồ vượt 4096 khóa.
- Vượt ngưỡng: **429** `RATE_LIMITED`, tiêu đề `Retry-After` (giây còn lại), thân có `retry_after`. Ghi `rate_limited` **một lần cho mỗi khóa mỗi cửa sổ** (lấy mẫu).
- Tắt được bằng `EDP_RATE_LIMIT_DISABLED=1` (chỉ dùng cho test; ghi cảnh báo lúc khởi động).

## 6. Nhật ký

`audit()` lấy `request_id` từ task-local `REQUEST_ID` và nhận thêm `result` (`ok`, `denied`, `recovery`, `reuse_detected`). `GET /v1/admin/audit` trả thêm `request_id`, `result`. Không ghi: IP, user-agent, email người nhận lời mời (target là id lời mời), mã/token/secret.

## 7. Cấu hình mới

| Biến | Mặc định | Ghi chú |
|---|---|---|
| `EDP_JWT_KEY` | — | base64 32 byte; thiếu → endpoint `token*` trả 503 `AUTH_NOT_CONFIGURED`, phần còn lại chạy. |
| `EDP_JWT_ACCESS_SECONDS` | 900 | |
| `EDP_JWT_REFRESH_DAYS` | 30 | |
| `EDP_MFA_KEY` | — | base64 32 byte; thiếu → endpoint MFA trả 503 `AUTH_NOT_CONFIGURED`. |
| `EDP_MFA_TICKET_SECONDS` | 300 | |
| `EDP_INVITE_TTL_HOURS` | 168 | |
| `EDP_INVITE_MAX_PENDING` | 20 | |
| `EDP_PUBLIC_BASE_URL` | `http://127.0.0.1:8080` | Gốc liên kết; **không** lấy từ tiêu đề `Host`. |
| `EDP_SMTP_URL` | — | bí mật, chỉ ở biến môi trường; thiếu → `email_sent: false`. |
| `EDP_SMTP_FROM` | — | ví dụ `EDP <no-reply@example.com>`; thiếu thì dùng `EDP_SMTP_URL` không có? **Bắt buộc đi cùng** `EDP_SMTP_URL`. |
| `EDP_SMTP_TIMEOUT_SECONDS` | 10 | |
| `EDP_RATE_AUTH_PER_MINUTE` | 20 | |
| `EDP_RATE_WRITE_PER_MINUTE` | 50 | |
| `EDP_RATE_AI_PER_MINUTE` | 10 | |
| `EDP_RATE_EXPORT_PER_MINUTE` | 6 | |
| `EDP_RATE_LIMIT_DISABLED` | false | chỉ test. |

Khóa sai độ dài/không phải base64 → `Config` trả lỗi, `serve` thoát mã 2 (không chạy với khóa nửa vời).

## 8. API

Thêm (chi tiết ở `docs/api/openapi.yaml`):

| Phương thức | Đường dẫn | Quyền |
|---|---|---|
| POST | `/v1/auth/register` | công khai + token lời mời |
| POST | `/v1/auth/mfa/enroll` | vé `enroll` |
| POST | `/v1/auth/mfa/enroll/confirm` | vé `enroll` |
| POST | `/v1/auth/mfa/verify` | vé `verify` |
| POST | `/v1/auth/mfa/disable` | phiên |
| POST | `/v1/admin/users/{id}/mfa-reset` | quản trị |
| POST | `/v1/auth/token` | công khai |
| POST | `/v1/auth/token/refresh` | công khai |
| POST | `/v1/auth/token/revoke` | công khai (token trong thân) |
| POST/GET | `/v1/admin/invites` | quản trị |
| DELETE | `/v1/admin/invites/{id}` | quản trị |

Mã lỗi mới: `RATE_LIMITED` (429), `AUTH_NOT_CONFIGURED` (503), `AUTH_INSECURE_TRANSPORT` (503), `MFA_REQUIRED` (401), `MFA_TICKET_INVALID` (401), `MFA_INVALID` (401), `MFA_REQUIRED_FOR_ADMIN` (403), `MFA_LOCKED` (401), `TOKEN_INVALID` (401), `TOKEN_REUSED` (401), `INVITE_INVALID` (422), `INVITE_LIMIT` (409), `EMAIL_EXISTS` (409, đã có).

`/v1/auth/me` thêm `mfa_enabled`; `/v1/admin/users` thêm `mfa_enabled`.

## 9. Web

- `LoginScreen`: xử lý 200 có `mfa_required` hoặc `mfa_setup_required` → chuyển sang `/mfa` (truyền vé qua `sessionStorage`, không lên URL).
- `MfaScreen` (`/mfa`): nhập 6 chữ số hoặc mã khôi phục; nếu `enroll` thì hiện secret, liên kết `otpauth://`, 10 mã khôi phục (nút Copy/Download `.txt`), ô xác nhận; xong vào `/`.
- `RegisterScreen` (`/register`): đọc token từ `window.location.hash`, nhập mật khẩu hai lần; thành công vào `/`. Mã không hợp lệ hiện một thông báo chung.
- `AccountScreen` (`/account`): trạng thái MFA, bật (dùng chung luồng enroll), tắt (mật khẩu + mã); quản trị thấy ghi chú "bắt buộc".
- `AdminScreen` (`/admin`): danh sách người dùng + nút Reset MFA; danh sách lời mời + form phát lời mời, hiện liên kết, nút **Copy link**, nhãn gửi email, thu hồi. Chỉ quản trị; liên kết điều hướng chỉ hiện với quản trị.
- `AuthContext`: `signIn` trả `{kind:'ok', user} | {kind:'mfa', ticket, setup}`; thêm `verifyMfa`, `enrollMfa`, `confirmMfa`, `register`.
- i18n EN/VI cho toàn bộ chuỗi mới; giữ bố cục hiện có.

## 10. Bảo mật và riêng tư

1. **Bí mật**: `EDP_JWT_KEY`, `EDP_MFA_KEY`, `EDP_SMTP_URL` chỉ đọc từ biến môi trường, không ghi log, không vào repo; `config` in ra chỉ tên biến, không giá trị.
2. **Cổng giao thông an toàn (D4)**: nếu `bind.ip()` không phải loopback → `token`, `mfa/enroll*`, `mfa/verify` trả 503 `AUTH_INSECURE_TRANSPORT`. **Hệ quả bắt buộc:** ở chế độ này MFA **không được ép** và không được kiểm khi đăng nhập (nếu ép, quản trị tự khóa mình vì không thể enroll/verify); ghi cảnh báo `MFA_SKIPPED_INSECURE` mỗi lần khởi động và mỗi lần đăng nhập của quản trị. Khi d6d bật TLS, cổng này thay bằng cờ TLS thật. **Điểm cần chủ dự án xác nhận** (mục 12).
3. **Chống dò**: lời mời/đăng nhập/MFA trả lỗi chung; email đã tồn tại chỉ lộ cho quản trị; token/refresh không tồn tại vẫn 204 khi revoke.
4. **Liên kết lời mời**: mã trong `#`, không gửi lên máy chủ, không ghi log; phản hồi API có `link` (quản trị đã đăng nhập).
5. **MFA chống dùng lại**: bước TOTP tăng đơn điệu; vé một lần; mã khôi phục một lần.
6. **Ngoại lệ NFR-011** (đã ghi trong CR-008): khi gửi email, địa chỉ người nhận và liên kết rời máy chủ tới SMTP; không phải dữ liệu ảnh; chỉ khi quản trị phát lời mời; SMTP dùng TLS khi URL là `smtps://`.
7. **Rate limit** không thay FR-002 (khóa đăng nhập sai vẫn theo tài khoản).

## 11. Kiểm thử

- **Rust unit/integration** (`crates/edp-api/tests/auth_v2.rs`, không cần GPU/RAW):
  - Rate limit: 20 lần đăng nhập sai liên tiếp → lần 21 trả 429 có `Retry-After`; `write` 50; `ai` 10; `export` 6; `PUT /recipe` không bị đếm; tắt bằng biến.
  - Lời mời: tạo → link đúng dạng `…/register#<token>`; nhận lời mời tạo người dùng và mở phiên; dùng lại/hết hạn/thu hồi → 422; quá 20 lời mời chờ → 409; email đã có → 409; **không** có mã trong `audit_log`/log.
  - SMTP: máy chủ giả lập (TCP nhận `EHLO/MAIL/RCPT/DATA`) → `email_sent: true`; SMTP trả lỗi → `email_sent: false` + `invite_email_failed`; thiếu cấu hình → `email_sent: false`.
  - MFA: enroll → confirm bằng mã tính trong test → phiên; đăng nhập lại trả `mfa_required`; mã đúng mở phiên; mã cùng bước lần hai bị từ chối; mã khôi phục dùng một lần; 5 mã sai → khóa; quản trị bắt buộc enroll; `mfa-reset` buộc bật lại; bind `0.0.0.0` → 503.
  - JWT: cấp cặp token; gọi `/v1/auth/me` bằng Bearer; access hết hạn → 401; refresh xoay vòng; dùng lại refresh cũ → thu hồi họ; revoke → access cũ 401; đổi mật khẩu → token cũ 401.
  - Audit: mọi hành động mới có mặt; `request_id` khớp tiêu đề `x-request-id`; không có IP/user-agent.
- **Python e2e thật** (`tools/api/`): helper chung `auth_client.py` (đăng nhập quản trị tự enroll MFA lần đầu, tính TOTP bằng stdlib), cập nhật 4 script hiện có; script mới `e2e_auth_v2.py` chạy lời mời (không SMTP), MFA, JWT, 429.
- **Web**: Vitest cho logic vé/MFA/đăng ký; Playwright thật (Chrome, Edge) cho đăng nhập quản trị qua MFA, nhận lời mời, trang bảo mật, trang quản trị; giữ 0 yêu cầu ra ngoài, 0 vi phạm CSP, axe 0 serious/critical.
- **Hồi quy**: `tools/api/run_e2e_ingest.ps1` (4 luồng) và `tools/web/run_e2e_web.ps1` phải đạt sau khi cập nhật helper.

## 12. Lệch so với CR, giới hạn và điểm cần chủ dự án xác nhận

1. **Cổng D4 khi bind ra mạng**: CR nói "từ chối bật MFA hoặc cấp JWT"; spec bổ sung "**không ép MFA**" ở chế độ đó để không tự khóa tài khoản quản trị. Cần chủ dự án xác nhận; nếu muốn ép, phải làm d6d (TLS) trước.
2. **Đăng xuất JWT tăng `token_version`** → thu hồi mọi access token của người dùng, không chỉ token hiện tại. Đây là cách duy nhất thỏa AC-FR-048-04 mà không thêm bảng thu hồi theo `jti`.
3. **Mã khôi phục phát ở bước `enroll`**, không phải lúc `confirm`; nếu người dùng không confirm thì mã tồn tại nhưng vô dụng (secret chưa bật) và bị xóa ở lần enroll sau.
4. **Không làm**: gửi lại email lời mời (chỉ thu hồi rồi phát lại), đổi email lời mời, xem lịch sử đăng nhập theo người dùng, khóa theo IP (FR-002 giữ theo tài khoản), WebSocket, HTTPS (d6d), đăng ký công khai.
5. **Chưa có thông tin SMTP thật** của chủ dự án; mọi phép thử dùng máy chủ giả lập cục bộ. Khi có `EDP_SMTP_URL`/`EDP_SMTP_FROM` thật phải thử gửi một lời mời thật.
6. **Rate limit trong bộ nhớ**: khởi động lại máy chủ xóa bộ đếm; nhiều tiến trình sẽ đếm riêng (hiện chỉ một tiến trình).
7. `EDP_RATE_LIMIT_DISABLED` là cửa hậu cho test; tài liệu vận hành phải nói rõ **không đặt** khi chạy thật.
8. Vé MFA và refresh token hết hạn được dọn bởi tác vụ định kỳ hiện có (`tasks::spawn_purge`) — thêm một lượt xóa.

## 13. Tiêu chí nghiệm thu của lát này

1. `cargo test -p edp-api` (và các test mới) đạt; không đổi kết quả các crate khác.
2. 4 luồng e2e Python cũ đạt sau khi cập nhật helper; `e2e_auth_v2.py` đạt toàn bộ bước.
3. Web: Vitest + Playwright (Chrome, Edge) đạt; axe 0 serious/critical ở 4 màn hình mới.
4. Không có mã lời mời, secret TOTP, mật khẩu, JWT hay refresh token trong `audit_log`, log máy chủ, phản hồi lỗi.
5. Rate limit đúng bảng mục 5; `Retry-After` đúng; `rate_limited` lấy mẫu một lần mỗi khóa mỗi cửa sổ.
6. Bind `127.0.0.1` (mặc định) chạy đủ MFA/JWT/lời mời; bind `0.0.0.0` trả 503 ở ba nhóm endpoint và không ép MFA.
7. Tài liệu `docs/api/openapi.yaml`, `docs/data/data-model.md`, `docs/ops/deployment.md`, `docs/security/security-privacy.md` khớp mã.
8. Kết quả ghi ở `docs/gd1/GD1d23-results.md` kèm hướng dẫn duyệt bằng mắt; mọi số liệu lấy từ lệnh đã chạy.
