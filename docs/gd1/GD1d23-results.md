# GĐ1d23 — Xác thực v2 (CR-008): kết quả thực thi

Ngày thực thi: 2026-12-04. Baseline: BRD/SRS/Diagrams **v0.15 APPROVED** (DEC-047, CR-008). Spec: `docs/superpowers/specs/2026-12-02-edp-gd1d23-auth-v2-design.md`; plan: `docs/superpowers/plans/2026-12-02-edp-gd1d23-auth-v2.md`.

Trạng thái: **chờ chủ dự án duyệt bằng mắt** (hướng dẫn: `docs/gd1/GD1d23-huong-dan-duyet-xac-thuc.md`). Không có tiêu chí nào `FAIL`; các điểm lệch và giới hạn ở mục 6 và 7.

## 1. Đã cài gì

- **Lời mời một lần (FR-046):** bảng `registration_invite` (chỉ lưu SHA-256 của mã), `POST /v1/admin/invites` (201, trả `link` dạng `{EDP_PUBLIC_BASE_URL}/register#<mã 43 ký tự>`), `GET /v1/admin/invites`, `DELETE /v1/admin/invites/{id}`; `POST /v1/auth/register` nhận lời mời, tạo người dùng thường và mở phiên. SMTP tùy chọn (`EDP_SMTP_URL` + `EDP_SMTP_FROM`); thiếu hoặc gửi hỏng thì `email_sent: false` và liên kết vẫn trả về. `lettre` 0.11.24.
- **MFA TOTP (FR-047):** `crates/edp-api/src/mfa.rs`; TOTP SHA-1 6 chữ số bước 30 giây, lệch ±1; bước phải tăng đơn điệu (`mfa_last_step`); mã khôi phục `XXXXX-XXXXX` (bảng chữ bỏ `0O1I`), 10 mã, dùng một lần, chỉ lưu băm; secret mã hóa `chacha20poly1305` bằng `EDP_MFA_KEY`; vé tạm 300 giây dùng một lần; bắt buộc với quản trị, tùy chọn với người dùng; 5 lần sai trong 15 phút khóa MFA 15 phút; quản trị `POST /v1/admin/users/{id}/mfa-reset` (không tự đặt lại của mình: 409 `CANNOT_RESET_SELF_MFA`).
- **JWT cho client ngoài (FR-048):** `crates/edp-api/src/tokens.rs`; HS256 (`jsonwebtoken` 12.0.0, feature `rust_crypto`), access 15 phút, refresh 30 ngày xoay vòng, refresh đục lưu SHA-256 theo họ, dùng lại refresh đã dùng → thu hồi cả họ + tăng `token_version` (401 `TOKEN_REUSED`); access mang `ver` so với `user.token_version`; `POST /v1/auth/token`, `/token/refresh`, `/token/revoke` (luôn 204). Cookie `edp_session` giữ nguyên cho web; Bearer hợp lệ miễn `X-EDP-Request`.
- **Rate limit (Q-028):** `crates/edp-api/src/ratelimit.rs`, cửa sổ cố định 60 giây trong bộ nhớ, bốn lớp `auth` 20/phút theo IP, `write` 50/phút theo người dùng (trừ `PUT /v1/images/{id}/recipe`), `ai` 10/phút, `export` 6/phút; 429 kèm `Retry-After`; một dòng `rate_limited` mỗi khóa mỗi cửa sổ; `EDP_RATE_LIMIT_DISABLED=1` chỉ cho test (cảnh báo lúc khởi động).
- **Cổng giao thông (D4):** chưa có HTTPS nên MFA/JWT chỉ bật khi bind loopback; bind ra mạng trả 503 `AUTH_INSECURE_TRANSPORT` và **không ép** MFA (spec mục 12.1).
- **Nhật ký:** `audit_log` dựng lại có `request_id`, `result` và 14 action mới (`invite_*`, `mfa_*`, `token_*`, `rate_limited`); không ghi IP, user-agent, mã lời mời, OTP, secret, mã khôi phục, refresh token hay mật khẩu.
- **Web:** `web/src/api/auth.ts`, `api/admin.ts`, `state/mfaTicket.ts`; bốn màn hình `MfaScreen` (bật MFA có khóa bí mật, `otpauth://`, 10 mã khôi phục, tải/sao chép), `RegisterScreen` (mã trong `location.hash`), `AccountScreen` (bật/tắt MFA), `AdminScreen` (người dùng có cột MFA, đặt lại MFA, khu lời mời có liên kết sao chép, thu hồi); menu người dùng thêm Account và Administration; i18n EN/VI (896 khóa).
- **Công cụ kiểm thử:** `tools/api/totp.py` (TOTP stdlib), `tools/api/auth_client.py` (đăng nhập quản trị tự enroll MFA), `tools/api/e2e_auth_v2.py`, `web/e2e/totp.ts`, `web/e2e/global-setup.ts` (đăng nhập quản trị một lần, ghi `storageState`), `web/e2e/authV2.spec.ts`.

## 2. Test Rust

| Lệnh | Kết quả |
|---|---|
| `cargo test -p edp-api --lib --test api --test auth_v2` (target `target\d12`) | **88 + 21 + 12 đạt, 0 hỏng** |

`tests/auth_v2.rs` có 12 test, phủ: rate limit auth 21 lần → 429 kèm `Retry-After`; enroll → confirm → đăng nhập lại trả `mfa_required`; dùng lại mã cùng bước bị từ chối; 5 mã sai → khóa 15 phút rồi mã khôi phục mở được; mã khôi phục dùng một lần; quản trị bắt buộc enroll và không tự đặt lại MFA; JWT cấp/xoay/thu hồi và `TOKEN_REUSED`; lời mời tạo/nhận/dùng lại/quá hạn/thu hồi/giới hạn 20; SMTP giả lập đặt `email_sent` và ghi `invite_email_failed` khi lỗi; bind không loopback trả 503 và không ép MFA; `audit_log` có `request_id`/`result`.

Không chạy lại toàn bộ `cargo test --workspace` (khoảng 50 phút, cần RAW, GPU và 5 biến môi trường); các crate khác không bị sửa trong lát này. Các test cũ của `edp-api` (`--test api`) vẫn đạt sau khi sửa giả định cũ (purge 3 phần tử; register với token sai trả 422).

## 3. Web

| Hạng mục | Kết quả |
|---|---|
| `npm run typecheck` | sạch |
| Vitest | **50 tệp / 841 test đạt** (gồm `web/tests/authV2.test.tsx` 12 test: logic vé MFA, đăng ký bằng lời mời, bật/tắt MFA, trang quản trị) |
| `npm run build` | thành công |
| Playwright `-Grep d23` (Chrome + Edge) | **6/6 đạt** |
| Playwright toàn bộ (Chrome + Edge) | xem mục 4 |

Ba bài `authV2.spec.ts`: (1) người dùng thường bật MFA ở Account, đăng xuất, đăng nhập lại bằng mã; (2) nhận lời mời qua liên kết `#` và vào Thư viện; (3) quản trị đăng nhập bằng mã, tạo và thu hồi lời mời.

## 4. E2E API thật và hồi quy

`tools/api/run_e2e_ingest.ps1 -Jobs 1 -Port 18082` (target `target\d12`), **RC 0**, cả 5 luồng đạt:

| Luồng | Kết quả | Ghi chú |
|---|---|---|
| `e2e_ingest.py` | **22/22** | 10 RAW thật; ingest 3349..15292..23622 ms (nhỏ nhất/trung vị/lớn nhất); bộ nhớ đỉnh 1375 MiB |
| `e2e_auth.py` (hồi quy d5a) | **25/25** | đăng nhập quản trị nay qua MFA |
| `e2e_autoedit.py` | **22/22** | 10 ảnh × auto-edit 305 giây; mỗi job 7171..19291..26140 ms; 5 chủ đề |
| `e2e_export.py` | **23/23** | 1 JPEG nguyên độ phân giải 17 giây; lô 10 JPEG 283 giây (ZIP 64,1 MiB); 2 TIFF 16-bit ProPhoto kèm `.cube` 56 giây; job export (14) 10653..26730..42711 ms, giải mã 2045..12504..20204 ms, render 602..10682..22683 ms, bộ nhớ đỉnh tiến trình xuất 3688 MiB |
| `e2e_auth_v2.py` | **42/42** | lời mời + nhận lời mời + dùng lại/thu hồi; JWT cấp/xoay/dùng lại/thu hồi; MFA bật/xác minh/mã khôi phục/đặt lại; 20 lần auth 401 rồi lần 21 trả 429; nhật ký không có mật khẩu/secret/mã/token/IP |

Playwright toàn bộ (`tools/web/run_e2e_web.ps1 -RawCount 3 -Port 18091`, Chrome + Edge): **115 đạt / 1 hỏng** trong 159,6 phút (mã thoát 1), nhật ký `target\review\g1d23\playwright-full-20261204.log`. Bài hỏng duy nhất: `d10d.spec.ts:48` trên Chrome — `Apply (\d+)` không hiện trong `ASK_TIMEOUT` 240 s vì mô hình cục bộ chậm bất thường ở lượt đó (câu từ khóa mất 173,9 s, câu qua mô hình 42,7 s). **Chạy lại riêng `d10d` Chrome: 1/1 đạt trong 4,0 phút** (log `target\review\g1d6a\e2e\playwright.log`, RC 0) → coi là **lỗi chập chờn do thời gian mô hình**, không phải lỗi sản phẩm; tính theo bài thì **116/116 đạt**. Bộ e2e web đặt `EDP_RATE_AUTH_PER_MINUTE=300` vì đăng nhập nhiều lần; trần thật 20/phút được kiểm riêng ở `e2e_auth_v2.py`.

## 5. Tài liệu đã cập nhật

- `docs/api/openapi.yaml`: thêm 10 đường auth/admin (`register`, `mfa/enroll`, `mfa/enroll/confirm`, `mfa/verify`, `mfa/disable`, `token`, `token/refresh`, `token/revoke`, `admin/users/{id}/mfa-reset`, `admin/invites` GET/POST, `admin/invites/{id}`), `bearerAuth`, schema `MfaChallenge`, `TokenPair`, `Invite`, `Me.mfa_enabled`, `UserSummary.mfa_enabled`, `AuditEntry.request_id/result` và 26 action; login rẽ nhánh MFA. Kiểm bằng `py -3` (PyYAML): 51 path, 17 schema, 61 thao tác, **20 `$ref` đều phân giải được**.
- `docs/data/data-model.md`: cột mới của `user` (`token_version`, `mfa_*`) và mục 2.2 với 4 bảng `mfa_recovery_code`, `mfa_ticket`, `refresh_token`, `registration_invite` + `audit_log` dựng lại.
- `docs/ops/deployment.md`: 12 biến môi trường mới và mục cổng giao thông an toàn.
- `docs/security/security-privacy.md`: mục 3.1b xác thực v2 (lời mời, MFA, JWT, rate limit, nhật ký) và cập nhật mục kiểm thử.
- `CLAUDE.md`: baseline v0.15, dòng CR-008 và GĐ1d23, trạng thái.

## 6. Lệch so với spec (đã ghi trong spec mục 12)

1. **Bearer hỏng trả 401 `TOKEN_INVALID`**, spec mục 4.5 viết `AUTH_REQUIRED`. Đổi để client ngoài phân biệt được "chưa đăng nhập" với "token hỏng/hết hạn"; đã ghi trong `openapi.yaml` và `security-privacy.md`. Cần chủ dự án xác nhận hoặc trả lại `AUTH_REQUIRED`.
2. **D4 khi bind ra mạng:** không ép MFA (spec 12.1), chờ chủ dự án xác nhận.
3. **Đăng xuất JWT tăng `token_version`** nên thu hồi mọi access token của người dùng, không chỉ token hiện tại (spec 12.2).
4. **Mã khôi phục phát ở bước `enroll`**, không phải `confirm` (spec 12.3).
5. **Không làm:** gửi lại email lời mời, đổi email lời mời, xem lịch sử đăng nhập theo người dùng, khóa theo IP, HTTPS (d6d), đăng ký công khai (spec 12.4).
6. **`POST /v1/auth/token/revoke` nằm ở lớp `write`** (50/phút theo người dùng), không phải lớp `auth`: bảng spec mục 5 chỉ liệt kê `POST /v1/auth/token` và `/v1/auth/token/refresh` cho lớp `auth`, nên đây là đúng bảng đã duyệt, không phải lệch. Đường này luôn trả 204 và không cần đăng nhập.

## 7. Giới hạn

- **Chưa có HTTPS.** MFA và JWT chỉ dùng trên `127.0.0.1`; bind ra mạng thì hai nhóm này trả 503 và quản trị không bị ép MFA. Phải làm d6d trước khi mở ra mạng.
- **Chưa có SMTP thật** của chủ dự án; mọi phép thử dùng máy chủ SMTP giả lập cục bộ. Khi có `EDP_SMTP_URL`/`EDP_SMTP_FROM` phải thử gửi một lời mời thật.
- **Rate limit trong bộ nhớ:** khởi động lại xóa bộ đếm; nhiều tiến trình đếm riêng (hiện chỉ một).
- **Bước TOTP tăng đơn điệu toàn cục:** đăng nhập hai lần trong cùng bước 30 giây bị `MFA_INVALID` (kể cả khi mã đúng); phải đợi bước kế tiếp. Đây là chống dùng lại mã; đã ghi trong hướng dẫn duyệt.
- **Mã khôi phục chỉ hiện một lần** ở bước enroll; không confirm thì mã tồn tại nhưng vô dụng và bị xóa ở lần enroll sau.
- **Mất `EDP_MFA_KEY`** thì mọi secret đang lưu không giải mã được → phải đặt lại MFA cho từng người.
- **Chưa pentest, chưa kiểm tải**, chưa thử Firefox hay trình đọc màn hình thật cho bốn màn hình mới (axe chạy trong bộ e2e web).
- **Thông số đề xuất của trợ lý:** ngưỡng 20/50/10/6 (Q-028 do chủ dự án chốt), 15 phút/30 ngày, 300 giây vé, 7 ngày lời mời, 20 lời mời chờ, mã khôi phục 10 mã và bảng chữ — đã được chủ dự án chốt trong Q-028 đến Q-031, trừ bảng chữ và 300 giây vé là đề xuất.

## 8. Cách chạy lại

```powershell
. E:\tools\edp-env.ps1
cd E:\Project\EDP
$env:CARGO_TARGET_DIR = "E:\Project\EDP\target\d12"   # tránh edp-api.exe đang chạy khóa target\debug
cargo test -p edp-api --lib --test api --test auth_v2
powershell -NoProfile -ExecutionPolicy Bypass -File tools\api\run_e2e_ingest.ps1 -Jobs 1 -Port 18082
powershell -NoProfile -ExecutionPolicy Bypass -File tools\web\run_e2e_web.ps1 -RawCount 3 -Port 18091
```

`run_e2e_ingest.ps1` cần `EDP_RAW_CLI`, `EDP_AUTO_CLI` bản release, mô hình ở `models\`, GPU NVIDIA; nó tự đặt `EDP_JWT_KEY`/`EDP_MFA_KEY`/`EDP_PUBLIC_BASE_URL`/`EDP_E2E_TOTP_FILE` cho luồng auth v2. Hai script đều xóa thư mục kết quả cũ trước khi chạy (DB mới, quản trị đầu tiên luôn phải enroll MFA).

## 9. Chưa làm (mở tiếp)

- HTTPS/TLS (d6d) để gỡ cổng loopback và bật MFA/JWT ra mạng.
- Gửi lại email lời mời; quản trị màn hình xem nhật ký đầy đủ (hiện chỉ API `/v1/admin/audit`).
- Đăng ký công khai vẫn **không** làm (BR-004).
- `docs/gd1/GD1d23-huong-dan-duyet-xac-thuc.md` chờ chủ dự án đi qua và chốt.
