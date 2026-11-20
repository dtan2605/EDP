# GĐ1d5a — Kết quả: nền máy chủ `edp-api` (tài khoản, phiên, nhật ký, health)

Ngày: 2026-11-15. Spec: docs/superpowers/specs/2026-11-15-edp-gd1d5a-api-foundation-design.md (đã duyệt 2026-11-15). Plan: docs/superpowers/plans/2026-11-15-edp-gd1d5a-api-foundation.md.

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB. Rust 1.99.1 `x86_64-pc-windows-gnu`. Lệnh chạy ngày 2026-11-15 với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`. Mã được controller viết và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d5a`, rồi subagent chép vào dự án (15 tệp giống từng byte, controller kiểm lại bằng SHA-256). Task này không dùng ảnh.

Thư viện (ghim `=`): `axum` 0.8.9, `tokio` 1.54.1, `sqlx` 0.9.0 (`runtime-tokio`, `sqlite`; SQLite đóng gói sẵn), `argon2` 0.6.0, `tracing` 0.1.44, `tracing-subscriber` 0.3.23, `rpassword` 7.5.5, `time` 0.3.55, `uuid` 1.29.2, `getrandom` 0.4.3; dev: `tower` 0.5.3, `http-body-util` 0.1.5.

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Đăng nhập đúng trả `me`; mọi kiểu thất bại cùng mã và thông điệp | PASS | `cargo test -p edp-api`: `login_ok_returns_me_and_all_failures_look_the_same` (sai mật khẩu, email không có, email sai dạng: cùng `AUTH_INVALID`, cùng thông điệp); luồng HTTP thật có bước tương ứng |
| 2 | 5 lần sai trong 15 phút thì khóa kể cả đúng mật khẩu; mở lại sau 15 phút, không kéo dài khóa | PASS | `five_wrong_logins_lock_even_the_right_password_then_unlock` (đồng hồ giả: 14 phút còn khóa, 16 phút mở), `failures_outside_the_window_do_not_add_up`, `a_good_login_resets_the_failure_counter`; HTTP thật: 5 lần sai rồi đúng vẫn 401 |
| 3 | Phiên hết hạn theo cấu hình; đăng xuất, đổi mật khẩu, khóa, đặt lại thu hồi đúng phiên | PASS | `session_expires_after_idle_and_activity_keeps_it_alive`, `logout_revokes_the_session`, `changing_password_revokes_other_sessions_only`, `lock_revokes_sessions_blocks_login_and_unlock_restores`, `reset_password_forces_change_clears_lock_and_revokes_sessions`, `no_cookie_or_unknown_cookie_is_auth_required` |
| 4 | Quản trị tạo tài khoản; email trùng 409; không tự đăng ký; người thường 403; chưa đăng nhập 401 | PASS | `admin_creates_users_duplicates_conflict_and_no_self_registration` (ba đường tự đăng ký đoán được đều 404), `non_admin_gets_403_and_anonymous_gets_401_on_admin_routes`, `admin_cannot_lock_self_and_unknown_user_is_404` |
| 5 | Cổng `must_change_password`: chỉ `me`, `logout`, `password` | PASS | `temp_password_user_can_only_use_me_logout_password` |
| 6 | Thiếu `X-EDP-Request` ở yêu cầu thay đổi dữ liệu bị 403 | PASS | `state_changing_requests_need_the_csrf_header` |
| 7 | Nhật ký đúng hành động, không chứa bí mật; dọn quá hạn đúng ngưỡng | PASS | `audit_records_actions_without_secrets_and_purges_by_age` (89 ngày chưa xóa nhật ký, 91 ngày xóa; phiên không hoạt động quá 8 giờ bị xóa) |
| 8 | Không có mật khẩu, băm, mã phiên ở phản hồi và log | PASS | `responses_never_contain_password_hashes`; log máy chủ thật: 33 dòng, 0 dòng chứa `mat-khau`, `argon2`, `edp_session`, `sai-mat` |
| 9 | Chạy thật | PASS, có điều kiện khai báo (điểm lệch 7) | **Phần tương tác (chủ dự án chạy 2026-11-15):** chủ dự án báo "xong" cho hướng dẫn thử tay, không nêu ghi chú; cơ sở dữ liệu thử (`target\review\g1d5a\manual`, user_version 1) có đúng 1 tài khoản quản trị (`is_admin` 1, `must_change_password` 0), 1 dòng nhật ký `login_failed`, không có `login` thành công và không có phiên; chủ dự án xác nhận **không thử bước 5** (đăng nhập bằng mật khẩu đúng) và biên bản không ghi hai trường hợp lỗi ở bước 3 (hai mật khẩu khác nhau, mật khẩu ngắn). **Phần không tương tác:** máy chủ thật (`Start-Process`, cổng 18080) và `tools/api/e2e_auth.py`: **24/24 bước đạt**; mã thoát CLI: không tham số, `serve --them`, `create-admin` thiếu `--email` đều **64**; `EDP_BIND` sai và `EDP_SESSION_IDLE_SECONDS=-1` đều **2**; máy chủ dừng và dữ liệu thử đã xóa. Hướng dẫn thử tay: docs/gd1/GD1d5a-huong-dan-thu-create-admin.md |
| 10 | `cargo test --workspace` đạt; wasm không đổi; không có `edp-api`, `sqlx`, `axum`, `tokio`, `hyper` trong cây `edp-wasm`; giấy phép thư viện mới | PASS | **377** test (356 của GĐ1d2 cộng 21 của `edp-api`), 53 binary đều `ok`, 0 FAILED, 0 cảnh báo của crate dự án; `edp_wasm.wasm` **1827930** byte (GĐ1d2: 1827930, không đổi); `cargo tree -p edp-wasm --target wasm32-unknown-unknown`: 0 dòng khớp; giấy phép: 176 gói trong cây của `edp-api` (không tính dev), **0 gói ngoài nhóm** MIT, Apache, BSD, ISC, Unicode, Zlib, Unlicense, CC0; một gói (`r-efi`) ghi `MIT OR Apache-2.0 OR LGPL-2.1-or-later` (cho chọn MIT); `edp-api` tự ghi `UNLICENSED` (như workspace) |
| 11 | Tài liệu | PASS | `docs/api/openapi.yaml` (cookie phiên thay bearer, 11 endpoint, các schema `Me`, `UserSummary`, `AuditEntry`), `docs/data/data-model.md` (cột mới của `user`, bảng `session`, `action` của `audit_log`), `docs/ops/deployment.md` (`EDP_BIND`, `EDP_COOKIE_SECURE`), `docs/architecture/architecture.md`, `docs/security/security-privacy.md` mục 3.1, tài liệu này |

Dòng tổng: tiêu chí 1 đến 11 PASS; tiêu chí 9 có điều kiện khai báo. **GĐ1d5a đóng ngày 2026-11-15.**

## Kết quả đo

- Test `edp-api` (binary `api`): 21 passed (5,36 giây), lib và main 0 test; không cần GPU, RAW hay biến môi trường.
- Luồng HTTP thật: `tools/api/e2e_auth.py`, 24/24 bước (kiểm cả cookie `HttpOnly` và `SameSite=Strict`, `request_id` trong lỗi, 403 `PASSWORD_CHANGE_REQUIRED`, 409 `EMAIL_EXISTS`, nhật ký có đủ `login`, `login_failed`, `account_create`, `password_change`, `account_lock`, `account_unlock`).
- `cargo test --workspace`: khoảng 50 phút (lần đầu build thêm `sqlx`, `axum`).
- Baseline BRD, SRS, Diagrams v0.10 không đổi (băm giống `*-v0.10.md`).

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Không HTTPS: cookie phiên và mật khẩu đi trần nếu mở `EDP_BIND` ra mạng | chủ dự án chốt (HTTP + cấu hình) | chỉ chạy trong máy (`127.0.0.1`) đến khi có HTTPS ở d6 |
| 2 | Độ dài mật khẩu tối thiểu 10, tham số argon2 mặc định, ghi `last_seen_at` mỗi 60 giây là đề xuất của trợ lý, chưa hiệu chuẩn | spec mục 6 điểm 2 | |
| 3 | Khóa đăng nhập theo tài khoản, không theo địa chỉ IP: người khác cố ý đoán sai khóa được tài khoản 15 phút; không chống dò phân tán | FR-002 như SRS | |
| 4 | Chỉ chạy trên localhost; chưa thử từ máy khác trong mạng | spec mục 6 điểm 4 | |
| 5 | Không kiểm tải, không pentest; chưa kiểm tra đua: bộ đếm đăng nhập sai đọc rồi ghi, hai yêu cầu đồng thời có thể đếm thiếu | spec mục 6 điểm 5, 6 | |
| 6 | Không dùng `tower-http` (spec mục 4.1 có liệt kê): `request_id` và log do middleware tự viết | mã không cần | không ảnh hưởng chức năng |
| 7 | Phần nhập mật khẩu tương tác của `create-admin` không kiểm được trong môi trường không có bàn phím; chạy thật dùng ví dụ `e2e_admin` (chỉ kiểm thử, đọc mật khẩu từ biến môi trường) và hàm lõi `create_or_update_admin` đã có test. Chủ dự án chạy lệnh thật (tạo được quản trị, theo dấu vết trong cơ sở dữ liệu thử) nhưng không thử đăng nhập bằng mật khẩu đúng và không ghi hai trường hợp lỗi nhập mật khẩu | `rpassword` đọc từ bàn phím; biên bản chỉ ghi "xong" | thông báo lỗi nhập mật khẩu (khác nhau, quá ngắn) chỉ có test cho hàm lõi, chưa có ai xác nhận trên màn hình thật |
| 8 | Lỗi cú pháp JSON hoặc thiếu `Content-Type` trả phản hồi mặc định của axum, không theo định dạng `{code, message, request_id}` | không bọc bộ trích xuất | chỉ ảnh hưởng lỗi cú pháp JSON |
| 9 | `openapi.yaml` chưa kiểm bằng bộ kiểm OpenAPI chuyên dụng (không có sẵn); chỉ kiểm cú pháp YAML bằng IDE | | |
| 10 | Số gói giấy phép 176 là của workspace thật; con số 174 đo ở thư mục thử khác nhau vì gộp tính năng giữa các crate | cách đếm | không ảnh hưởng kết luận (0 gói ngoài nhóm thoáng) |

## Phát hiện

- `argon2` 0.6 đổi API băm: `Argon2::default().hash_password(&[u8])` trả `phc::PasswordHash` (không còn `SaltString`); kiểm bằng `PasswordVerifier<str>` với chuỗi PHC. Mã viết theo mã nguồn thật trong registry, không theo trí nhớ.
- `sqlx` 0.9: truy vấn nhận `&'static str` (`SqlSafeStr`); bỏ `migrate` và `macros` để khỏi kéo proc macro, migration là tệp SQL nhúng chạy theo `PRAGMA user_version`.
- Hai lỗi của test lúc viết (không phải lỗi mã): lần dọn đầu đã xóa phiên nên lần hai báo 0; Windows không xóa được thư mục khi tệp SQLite WAL còn mở. Một lỗi của script e2e: kiểm chuỗi `password` khớp nhầm khóa `must_change_password`.
- Log của `tracing` mặc định ghi ra **stdout** (không phải stderr).

## Việc còn mở sau GĐ1d5a

Thử tay phần còn thiếu của [docs/gd1/GD1d5a-huong-dan-thu-create-admin.md](GD1d5a-huong-dan-thu-create-admin.md) (hai lỗi nhập mật khẩu, đăng nhập bằng mật khẩu đúng) nếu muốn có xác nhận trên màn hình thật; d5b (tải RAW và job nhập ảnh, hàng đợi, kiểm GPU ở `/readyz`), d5c (chủ đề, auto-edit job, Recipe có version), d5d (xuất, tải có chữ ký, lô); lát quản trị (UC-013, FR-033, FR-034, FR-037); HTTPS và giao diện (d6); hiệu chuẩn tham số mật khẩu; thử từ máy khác trong mạng.
