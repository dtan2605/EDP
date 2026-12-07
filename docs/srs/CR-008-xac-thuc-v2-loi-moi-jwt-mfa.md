# CR-008 — Xác thực v2: lời mời, JWT cho client ngoài, MFA, rate limit

**Trạng thái: Approved (2026-12-02). Baseline BRD, SRS, Diagrams v0.14 (APPROVED, DEC-043) chưa bị sửa tại thời điểm này; việc cập nhật lên v0.15 là bước kế tiếp** (quy tắc 3 của CLAUDE.md, `references/change-control.md`). Chưa cài đặt gì.

Soạn 2026-12-02 theo yêu cầu của chủ dự án: "tính năng đăng ký đăng nhập hoàn chỉnh, với đầy đủ log audit, rate limit, jwt và cả multifactor". Bốn quyết định và các câu hỏi Q-028 đến Q-032 đã được chủ dự án chốt trong cùng ngày (xem mục "Quyết định đã chốt").

## CR-008 — Xác thực v2

- **Requested by:** chủ dự án (chủ doanh nghiệp, IT), qua trò chuyện ngày 2026-12-02.
- **Date:** 2026-12-02
- **Reason:** nền xác thực hiện có (GĐ1d5a) mới đủ cho công cụ nội bộ: tài khoản do quản trị tạo, cookie phiên, khóa đăng nhập sai, nhật ký. Yêu cầu mới cần thêm đường tự đặt mật khẩu có kiểm soát, xác thực hai lớp cho tài khoản quyền cao, đường xác thực cho client ngoài trình duyệt, và giới hạn tần suất cho toàn bộ API (hiện chỉ có bộ đếm đăng nhập sai).
- **Source:** SRC-026 (đề xuất mới: yêu cầu của chủ dự án 2026-12-02).
- **Affected:** FR-001, FR-002, FR-003, FR-035, FR-036; BR-004; UC-001, UC-011; DEC-017, DEC-029; `docs/security/security-privacy.md` mục 3.1; `docs/api/openapi.yaml`; `docs/data/data-model.md`; `docs/ops/deployment.md`; thêm **FR-046, FR-047, FR-048** và **DEC-044, DEC-045, DEC-046**; nâng baseline lên v0.15.

### Quyết định đã chốt (chủ dự án, 2026-12-02)

| # | Quyết định | Hệ quả |
|---|---|---|
| D1 | "Đăng ký" = **lời mời một lần do quản trị phát**; hệ thống **gửi liên kết qua email (SMTP)** và **luôn hiển thị liên kết để quản trị sao chép gửi riêng**; không mở đăng ký công khai | Sửa FR-003, BR-004; thêm FR-046; thêm phụ thuộc SMTP và cấu hình `EDP_SMTP_*`; rà NFR-011 (địa chỉ email và liên kết rời máy chủ) |
| D2 | **Cookie phiên cho web** (giữ nguyên) + **JWT access/refresh cho client ngoài** | Thêm FR-048; không viết lại luồng web hiện có; web vẫn dùng `edp_session` |
| D3 | **MFA TOTP bắt buộc cho quản trị, tùy chọn cho người dùng** | Thêm FR-047; thêm dữ liệu secret/recovery; cần quy trình admin reset |
| D4 | Làm ngay trên `127.0.0.1`; **từ chối bật MFA hoặc cấp JWT khi bind ra mạng mà chưa có TLS** | Thêm cổng kiểm tra giao thông an toàn ở endpoint; HTTPS (d6d) vẫn là việc riêng |

### Nội dung thay đổi (đã duyệt)

1. **FR-003 sửa:** "Hệ thống phải cho quản trị tạo, khóa, mở khóa tài khoản, đặt lại mật khẩu, **và phát lời mời một lần để người dùng tự đặt mật khẩu**; người dùng không tự đăng ký khi không có lời mời hợp lệ."
2. **BR-004 sửa:** "Hệ thống chỉ cho phép quản trị tạo tài khoản hoặc phát lời mời; người dùng không tự đăng ký ngoài đường lời mời."
3. **FR-046 (mới, Must): Lời mời tài khoản.** Quản trị phát lời mời theo email; hệ thống gửi liên kết qua SMTP khi đã cấu hình, **và luôn trả liên kết trong phản hồi để quản trị sao chép gửi riêng**. Lời mời dùng một lần, có hạn 7 ngày, thu hồi được; người nhận mở liên kết, đặt mật khẩu theo chính sách hiện có, tài khoản hoạt động ngay. Mã lời mời chỉ lưu dạng băm và đặt trong phần `#` của liên kết để không lọt vào log truy cập; lỗi trả chung, không cho dò email. Ghi nhật ký `invite_create`, `invite_email_sent`, `invite_email_failed`, `invite_revoke`, `invite_accept`.
4. **FR-047 (mới, Must): Xác thực hai lớp (TOTP).** Quản trị bắt buộc bật ở lần đăng nhập kế tiếp; người dùng thường tùy chọn. TOTP theo RFC 6238 (30 giây, 6 chữ số, cửa sổ ±1 bước), secret mã hóa khi lưu, chống dùng lại mã trong cùng bước; 10 mã khôi phục dùng một lần; quản trị đặt lại MFA có ghi nhật ký. Đăng nhập đúng mật khẩu nhưng chưa qua MFA chỉ nhận vé tạm, chưa có phiên.
5. **FR-048 (mới, Should): JWT cho client ngoài.** `POST /v1/auth/token` cấp access token ngắn hạn và refresh token xoay vòng; thu hồi khi đăng xuất, đổi mật khẩu, khóa, đặt lại mật khẩu; phát hiện dùng lại refresh token thì thu hồi cả họ token. Web không đổi (vẫn cookie).
6. **FR-002 mở rộng:** giữ nguyên ngưỡng 5 lần sai/15 phút/khóa 15 phút theo tài khoản; thêm **giới hạn tần suất nhiều lớp** (theo địa chỉ IP và theo endpoint) cho đăng nhập, lời mời, MFA, tải lên, tạo job, xuất, AI; trả 429 kèm `Retry-After`. Ngưỡng đã chốt: đăng nhập/lời mời/MFA **20/phút/IP**, thao tác ghi **50/phút/người dùng**, AI **10/phút**, xuất **6/phút**.
7. **FR-035 mở rộng:** thêm các hành động `invite_*`, `mfa_*`, `token_*`, `rate_limited`; vẫn giữ 90 ngày và không ghi bí mật, mã, token hay nội dung ảnh.
8. **DEC-044:** lời mời một lần thay cho đăng ký công khai (bổ sung DEC-017).
9. **DEC-045:** MFA TOTP bắt buộc cho quản trị, tùy chọn cho người dùng.
10. **DEC-046:** JWT chỉ cho client ngoài; web giữ cookie phiên; chỉ cấp JWT khi giao thông an toàn.

### Thiết kế kèm theo (tóm tắt; chi tiết ở spec)

- **Dữ liệu (migration `0008_auth_v2.sql`):** `user` thêm `token_version`, `mfa_enabled`, `mfa_secret_enc`, `mfa_confirmed_at`, `mfa_last_step`, `mfa_failed_count`, `mfa_locked_until`; bảng `mfa_recovery_code`, `refresh_token` (băm, họ token, hết hạn, thu hồi), `registration_invite` (băm, email, người phát, hạn, dùng, thu hồi).
- **API:** `POST /v1/admin/invites` (trả `{id, link, email_sent}`), `GET /v1/admin/invites`, `DELETE /v1/admin/invites/{id}`, `POST /v1/auth/register`; `POST /v1/auth/mfa/enroll`, `.../enroll/confirm`, `.../verify`, `.../disable`, `POST /v1/admin/users/{id}/mfa-reset`; `POST /v1/auth/token`, `.../token/refresh`, `.../token/revoke`; middleware nhận **cookie hoặc Bearer**.
- **Cấu hình mới:** `EDP_JWT_KEY` (32 byte, base64), `EDP_JWT_ACCESS_SECONDS` (900), `EDP_JWT_REFRESH_DAYS` (30), `EDP_MFA_KEY` (32 byte, base64), `EDP_MFA_TICKET_SECONDS` (300), `EDP_INVITE_TTL_HOURS` (168), `EDP_RATE_*`, `EDP_PUBLIC_BASE_URL` (gốc liên kết lời mời, không lấy từ tiêu đề `Host`), `EDP_SMTP_URL` (bí mật, chỉ ở biến môi trường), `EDP_SMTP_FROM`, `EDP_SMTP_TIMEOUT_SECONDS` (10). Thiếu `EDP_SMTP_URL` thì lời mời vẫn tạo được với `email_sent: false`; thiếu khóa JWT/MFA thì endpoint tương ứng trả 503, web vẫn chạy.
- **Web:** màn hình đăng ký bằng lời mời (đọc mã từ phần `#` của liên kết), bước nhập mã MFA khi đăng nhập, trang bảo mật tài khoản (bật/tắt MFA, mã khôi phục), trang quản trị lời mời có nút **Copy link** và trạng thái gửi email.
- **Cổng giao thông an toàn (D4):** nếu `EDP_BIND` không phải loopback và chưa bật TLS thì `token`, `mfa/enroll`, `mfa/verify` trả 503 `AUTH_INSECURE_TRANSPORT`.

### Đánh giá tác động

- **Impact — Scope:** thêm ba tính năng (lời mời, MFA, JWT) và mở rộng hai tính năng (rate limit, audit). Không đổi engine, Recipe, WASM, xuất file.
- **Impact — UX:** thêm 4 màn hình/bước; đăng nhập của quản trị có thêm bước mã; người dùng thường không bị ép. Bản dịch EN/VI phải bổ sung.
- **Impact — Architecture:** `edp-api` thêm module `ratelimit.rs`, `auth_token.rs`, `mfa.rs`, `invite.rs`, `store_auth.rs`; middleware xác thực đổi từ "chỉ cookie" sang "cookie hoặc Bearer"; một migration; không thêm tiến trình.
- **Impact — Security/Privacy:** tăng bảo mật tài khoản quyền cao và chống dò mật khẩu phân tán. Rủi ro mới: khóa ký JWT và khóa mã hóa secret là bí mật vận hành; mã khôi phục là đường vòng; lời mời có thể bị chuyển tiếp. **Ngoại lệ NFR-011 (D1):** khi gửi email, **địa chỉ email người nhận và liên kết lời mời rời máy chủ tới máy chủ SMTP**; đây không phải dữ liệu ảnh và chỉ xảy ra khi quản trị phát lời mời. Giảm thiểu: khóa ngoài repo, không ghi log, vé MFA ngắn hạn dùng một lần, lời mời một lần có hạn, thu hồi được, rate limit, liên kết đặt mã trong phần `#`, SMTP dùng TLS. **Chưa có TLS** cho HTTP nên chỉ chạy trong máy (D4).
- **Impact — Ops:** thêm biến môi trường, quy trình cấp khóa, quy trình admin reset MFA, sao lưu bảng mới; **cấu hình SMTP** (`EDP_SMTP_URL` chứa bí mật, `EDP_SMTP_FROM`, `EDP_PUBLIC_BASE_URL`) và theo dõi gửi thất bại; khi SMTP chưa có, quản trị dùng liên kết sao chép. Nhật ký giữ 90 ngày như cũ.
- **Impact — Testing:** phải giữ nguyên 24 bước `tools/api/e2e_auth.py` và toàn bộ e2e web hiện có; thêm test vé MFA, replay TOTP, xoay vòng/thu hồi refresh, lời mời hết hạn/dùng lại, 429, **SMTP giả lập (gửi thành công, gửi lỗi, thiếu cấu hình)**, và kiểm không lộ bí mật/mã lời mời trong log/phản hồi.
- **Impact — License (NFR-016):** **Chưa chọn thư viện.** Ứng viên JWT/TOTP/SMTP (ví dụ `lettre` cho SMTP) phải tra phiên bản thật bằng `cargo search` và kiểm giấy phép trước khi thêm; không dùng gói ngoài nhóm giấy phép thoáng đã chốt.
- **Impact — Timeline:** đề xuất 5 lát (rate limit + audit; JWT; MFA; lời mời kèm SMTP; web/e2e/tài liệu), ước lượng thô 14 ngày làm việc, chưa đo.
- **Impact — Cost:** không thêm dịch vụ trả tiền trong mã; SMTP dùng máy chủ sẵn có hoặc dịch vụ nội bộ do chủ dự án cấu hình (chưa chọn).

### Rủi ro và giảm thiểu

| Rủi ro | Giảm thiểu |
|---|---|
| Chưa có HTTPS, TOTP/JWT bị nghe trộm nếu bind ra mạng | Cổng D4 trả 503; chỉ loopback đến khi d6d xong |
| Quản trị mất thiết bị MFA, không vào được | 10 mã khôi phục bắt buộc khi bật; quản trị khác reset có nhật ký |
| Lời mời bị chuyển tiếp cho người ngoài | Dùng một lần, hạn 7 ngày, thu hồi, gắn email, rate limit, nhật ký |
| JWT bị thu hồi chậm | Access 15 phút; claim `ver`; refresh xoay vòng, phát hiện dùng lại |
| Rate limit chặn nhầm người dùng thật | Ngưỡng theo lớp, 429 có `Retry-After`, chỉ đếm theo IP/endpoint, không thay FR-002 |
| Nhật ký bị ngập bởi `rate_limited` | Lấy mẫu 1 bản ghi mỗi khóa mỗi cửa sổ |
| SMTP chưa cấu hình hoặc gửi lỗi | Lời mời vẫn được tạo; phản hồi có `email_sent: false` và liên kết để quản trị sao chép; ghi `invite_email_failed` |
| Nhà cung cấp SMTP thấy địa chỉ email và liên kết | Chỉ gửi khi quản trị phát lời mời; hạn 7 ngày, dùng một lần, thu hồi được; SMTP dùng TLS; không gửi nội dung ảnh |
| Liên kết lời mời lọt vào log truy cập | Mã đặt trong phần `#` của liên kết, không gửi lên máy chủ khi mở; không ghi mã vào nhật ký |

### Câu hỏi đã chốt (2026-12-02)

| Câu hỏi | Quyết định |
|---|---|
| **Q-028** Ngưỡng rate limit | Chấp nhận, **nâng thao tác ghi lên 50/phút/người dùng**: auth 20/phút/IP, ghi **50/phút**, AI 10/phút, xuất 6/phút |
| **Q-029** Hạn lời mời và số lời mời chờ | Chấp nhận: hạn 7 ngày, tối đa 20 lời mời chờ mỗi quản trị |
| **Q-030** Thời hạn JWT | Chấp nhận: access 15 phút, refresh 30 ngày, xoay vòng mỗi lần dùng |
| **Q-031** MFA cho quản trị | Chấp nhận: bắt buộc ngay lần đăng nhập kế tiếp, không có thời gian ân hạn |
| **Q-032** IP và user-agent trong nhật ký | **Không lưu IP và user-agent** (giảm dữ liệu cá nhân); chỉ lưu người dùng, hành động, thời điểm, `request_id`, kết quả. Nếu chủ dự án muốn đổi, ghi rõ khi duyệt spec |

### Phương án

| Phương án | Hệ quả |
|---|---|
| **Approve** | Sửa FR-002, FR-003, FR-035, BR-004; thêm FR-046, FR-047, FR-048, DEC-044 đến DEC-046, SRC-026; cập nhật UC-001, UC-011 và truy vết; nâng baseline lên v0.15; sau đó viết spec, plan và cài đặt |
| **Approve một phần** | Ví dụ chỉ lời mời + rate limit + audit (không JWT/MFA), hoặc MFA chỉ cho quản trị mà không có JWT; giảm phạm vi, vẫn cần CR cho phần được chọn |
| **Reject** | Giữ nguyên baseline v0.14; tiếp tục tài khoản do quản trị tạo, cookie phiên, khóa đăng nhập sai; không có MFA/JWT/lời mời |
| **Defer** | Chỉ làm rate limit + audit (không đổi yêu cầu nghiệp vụ) trước; lời mời, JWT, MFA quyết định sau |

- **Decision:** **Approve** (D1 có SMTP và liên kết sao chép; Q-028 ghi 50/phút; Q-029 đến Q-032 chấp nhận như bảng trên).
- **Decided by:** chủ dự án (chủ doanh nghiệp, IT), 2026-12-02.
- **Status:** Approved
- **Resulting version:** v0.15 (bước kế tiếp: cập nhật BRD, SRS, Diagrams)
