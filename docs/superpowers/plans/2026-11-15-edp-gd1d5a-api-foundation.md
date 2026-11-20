# GĐ1d5a — Nền máy chủ `edp-api`: kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. **Mã đã được controller viết, chạy và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d5a`** (một workspace nhỏ chỉ chứa crate `edp-api`). Nhiệm vụ của bạn ở các task mã là **chép đúng tệp từ `$PROBE` sang dự án, kiểm giống từng byte, chạy lệnh kiểm và báo số thật**, không tự viết lại mã.

**Mục tiêu:** có tiến trình `edp-api` (axum, SQLite) cho phép đăng nhập bằng tài khoản cục bộ do quản trị tạo, phiên có hạn, khóa tạm khi đăng nhập sai, nhật ký hoạt động, `/healthz` và `/readyz`, cùng lệnh `edp-api create-admin`.

**Kiến trúc:** crate mới `edp-api` (thư viện và tệp chạy, chỉ native, không vào `edp-wasm`, không phụ thuộc crate nào khác của workspace). `store` giữ mọi truy vấn SQLite (`sqlx`, migration là tệp SQL nhúng bằng `include_str!` chạy theo `PRAGMA user_version`); `auth` băm mật khẩu bằng argon2id; `routes` có middleware (`request_id`, CSRF), bộ trích xuất phiên và các handler.

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`; `axum` 0.8.9, `tokio` 1.54.1, `sqlx` 0.9.0 (tính năng `runtime-tokio`, `sqlite`; SQLite đóng gói sẵn, cần gcc của MSYS2 đã có), `argon2` 0.6.0, `tracing` 0.1.44, `tracing-subscriber` 0.3.23, `rpassword` 7.5.5, `time` 0.3.55, `uuid` 1.29.2, `getrandom` 0.4.3 (ghim `=` trong `Cargo.toml` của crate); dev: `tower` 0.5.3, `http-body-util` 0.1.5; Python (venv `spikes\.venv`) cho script chạy thật.

**Spec:** `docs/superpowers/specs/2026-11-15-edp-gd1d5a-api-foundation-design.md` (đã duyệt 2026-11-15). Đọc toàn bộ.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)** hoặc `Copy-Item`; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.sql`, `.py`, `.md` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF. **Không dùng heredoc của bash để ghi tệp có dấu `\`.**
- **Sau mỗi `Copy-Item` phải đặt `LastWriteTime` của tệp đích về thời điểm hiện tại** (`(Get-Item <đích>).LastWriteTime = Get-Date`): `Copy-Item` giữ giờ sửa của nguồn nên cargo có thể dùng cache cũ và báo test đạt trên mã cũ.
- Mỗi phiên PowerShell trước khi chạy `cargo`: khối môi trường ở mục "Khối môi trường". **Lệnh chạy nền (`run_in_background`) không tự nạp môi trường: đặt khối môi trường ngay trong lệnh đó** (thiếu thì tiến trình con của `edp-raw` thoát mã 3221225781). Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`.
- **Build lâu**: chạy lệnh nền và đợi thông báo hoàn tất; không chạy lại khi chưa thấy nó kết thúc. **Không chạy hai lệnh cargo cùng lúc.**
- **Không mở, không xem, không gửi ảnh ra ngoài máy** (task này không dùng ảnh).
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** hoặc từ giá trị plan ghi rõ là "của controller".
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `docs/superpowers/specs/*`, và mọi tệp ngoài danh sách của task đang làm. `Cargo.lock` do cargo tự cập nhật (**không chép** `Cargo.lock` từ thư mục thử).
- **Không dùng mật khẩu thật** ở bất kỳ đâu: mật khẩu trong test và script là chuỗi thử có sẵn trong mã. Không in mật khẩu, băm hay mã phiên ra báo cáo.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Khối môi trường (chạy đầu mỗi phiên PowerShell, từ `E:\Project\EDP`)

```powershell
. E:\tools\edp-env.ps1
$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; $env:CARGO_INCREMENTAL="0"
$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"
$env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"
$env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"
$env:EDP_SKIN_REF="E:\Project\EDP\target\review\e2\skin"
$env:EDP_SUBJECT_REF="E:\Project\EDP\target\review\g2g\subject_reference.json"
$env:EDP_RAW_CLI="E:\Project\EDP\target\release\edp-raw-cli.exe"
Set-Location E:\Project\EDP
$PROBE = "E:\tools\probe\gd1d5a"
```

Task 1 và 2 không cần các biến `EDP_*` (chỉ test toàn workspace ở Task 3 cần).

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 3 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Không HTTPS: cookie phiên và mật khẩu đi trần nếu mở `EDP_BIND` ra mạng | chủ dự án chốt (HTTP + cấu hình) | chỉ chạy nội bộ localhost đến khi có HTTPS ở d6 |
| 2 | Độ dài mật khẩu tối thiểu 10, tham số argon2 mặc định, ghi `last_seen_at` mỗi 60 giây là đề xuất của trợ lý, chưa hiệu chuẩn | spec mục 6 điểm 2 | |
| 3 | Khóa đăng nhập theo tài khoản, không theo địa chỉ IP: người khác cố ý đoán sai khóa được tài khoản 15 phút; không chống dò phân tán | FR-002 như SRS; spec mục 6 điểm 3 | |
| 4 | Chỉ chạy trên localhost; chưa thử từ máy khác trong mạng | spec mục 6 điểm 4 | |
| 5 | Không kiểm tải, không pentest; kiểm tra đua (hai lần đăng nhập sai đồng thời) chưa làm: bộ đếm sai đăng nhập đọc rồi ghi, có thể đếm thiếu khi hai yêu cầu đồng thời | spec mục 6 điểm 5, 6 | |
| 6 | Không dùng `tower-http`: spec mục 4.1 liệt kê `tower-http` 0.7.1 nhưng mã không cần nên bỏ (request_id và log do middleware tự viết) | mã đã chạy được không cần | không ảnh hưởng chức năng |
| 7 | Phần hỏi mật khẩu của `edp-api create-admin` đọc từ bàn phím (rpassword) nên **không kiểm được trong môi trường không tương tác**; chạy thật dùng ví dụ `e2e_admin` (chỉ để kiểm thử, đọc mật khẩu từ biến môi trường) và hàm lõi `create_or_update_admin` đã có test. Chủ dự án thử tay lệnh thật | không đọc được bàn phím qua đường ống | tiêu chí 9 phần tương tác: `PENDING_OWNER` |
| 8 | Phản hồi lỗi của bộ trích xuất JSON mặc định của axum (thân JSON sai, thiếu `Content-Type`) không theo định dạng `{code, message, request_id}` | không bọc bộ trích xuất | chỉ ảnh hưởng lỗi cú pháp JSON |

## Cấu trúc tệp (mọi tệp dưới đây có bản đã kiểm chứng ở `$PROBE`, cùng đường dẫn tương đối)

- `Cargo.toml` (gốc dự án, **sửa tay**: thêm `"crates/edp-api"` vào `members`)
- `crates/edp-api/Cargo.toml`, `crates/edp-api/migrations/0001_init.sql`
- `crates/edp-api/src/{lib.rs, main.rs, clock.rs, config.rs, error.rs, auth.rs, store.rs, routes.rs, tasks.rs, admin.rs}`
- `crates/edp-api/tests/api.rs`, `crates/edp-api/examples/e2e_admin.rs`
- `tools/api/e2e_auth.py`
- Tài liệu (Task 4, controller): `docs/gd1/GD1d5a-results.md`, `GD1d5a.json`, `GD1d5a-huong-dan-thu-create-admin.md`, cập nhật `docs/api/openapi.yaml`, `docs/data/data-model.md`, `docs/ops/deployment.md`, `docs/architecture/architecture.md`, `docs/security/security-privacy.md`

## Tiêu chí (spec mục 5) và task phụ trách

| # | Tiêu chí | Task |
|---|---|---|
| 1 | Đăng nhập đúng trả `me`; mọi thất bại cùng mã và thông điệp | 1 |
| 2 | Khóa tạm sau 5 lần sai trong 15 phút, kể cả đúng mật khẩu; mở lại sau 15 phút | 1, 2 |
| 3 | Phiên hết hạn theo cấu hình; đăng xuất, đổi mật khẩu, khóa, đặt lại thu hồi đúng phiên | 1, 2 |
| 4 | Quản trị tạo tài khoản; trùng email 409; không tự đăng ký; người thường 403; chưa đăng nhập 401 | 1, 2 |
| 5 | Cổng `must_change_password` | 1, 2 |
| 6 | Thiếu `X-EDP-Request` bị 403 | 1, 2 |
| 7 | Nhật ký đúng và dọn quá hạn | 1, 2 |
| 8 | Không lộ mật khẩu, băm, mã phiên ở phản hồi và log | 1, 2 |
| 9 | Chạy thật (`serve`, luồng HTTP, mã thoát CLI); phần nhập mật khẩu tương tác của `create-admin`: chủ dự án | 2, `PENDING_OWNER` |
| 10 | `cargo test --workspace` đạt; wasm không đổi; `cargo tree -p edp-wasm` không có `edp-api`, `sqlx`, `axum`, `tokio`; giấy phép thư viện mới | 3 |
| 11 | Tài liệu | 4, 5 |

### Task 1: chép crate `edp-api` và chạy test

**Giao diện:** Produces: crate `edp-api` (thư viện `edp_api`: `router`, `AppState`, `Config`, `Store`, `admin::create_or_update_admin`, `tasks::purge`, `system_clock`, `Clock`; tệp chạy `edp-api`; ví dụ `e2e_admin`).

- [ ] **Bước 1:** Sửa `Cargo.toml` gốc bằng công cụ Edit: thêm `"crates/edp-api"` vào cuối mảng `members` (sau `"crates/edp-auto"`). Không đổi gì khác.
- [ ] **Bước 2:** Chép các tệp ở mục "Cấu trúc tệp" (trừ `Cargo.toml` gốc và tài liệu) từ `$PROBE` sang dự án, tạo thư mục đích nếu thiếu (`crates\edp-api\src`, `migrations`, `tests`, `examples`, `tools\api`); kiểm giống từng byte bằng `Get-FileHash` (SHA-256); đặt `LastWriteTime` về bây giờ.
- [ ] **Bước 3: Build** (nền, lần đầu khoảng 3 đến 6 phút): `cargo build -j 2 -p edp-api`. Kỳ vọng: `Finished`, **không có dòng `warning`** từ `edp-api`. Ghi `Cargo.lock` có thêm các gói mới (không chép từ `$PROBE`; chỉ báo có hay không `axum`, `sqlx`, `argon2` trong `Cargo.lock`).
- [ ] **Bước 4: Test** (nền): `cargo test -j 2 -p edp-api -- --test-threads=1`. Kỳ vọng: **`test result: ok. 21 passed`** ở binary `api` (cùng hai binary `lib` và `main` 0 test), không `warning`. Số của controller: 21 passed, 5,36 giây. Tên 21 test: `a_good_login_resets_the_failure_counter`, `admin_cannot_lock_self_and_unknown_user_is_404`, `admin_creates_users_duplicates_conflict_and_no_self_registration`, `audit_records_actions_without_secrets_and_purges_by_age`, `changing_password_revokes_other_sessions_only`, `config_defaults_and_errors`, `cookie_secure_flag_follows_config`, `create_admin_creates_then_resets_existing_account`, `failures_outside_the_window_do_not_add_up`, `five_wrong_logins_lock_even_the_right_password_then_unlock`, `health_endpoints_and_request_id`, `lock_revokes_sessions_blocks_login_and_unlock_restores`, `login_ok_returns_me_and_all_failures_look_the_same`, `logout_revokes_the_session`, `no_cookie_or_unknown_cookie_is_auth_required`, `non_admin_gets_403_and_anonymous_gets_401_on_admin_routes`, `reset_password_forces_change_clears_lock_and_revokes_sessions`, `responses_never_contain_password_hashes`, `session_expires_after_idle_and_activity_keeps_it_alive`, `state_changing_requests_need_the_csrf_header`, `temp_password_user_can_only_use_me_logout_password`.
- [ ] **Bước 5: Báo cáo.**

### Task 2: chạy thật (máy chủ, luồng HTTP, mã thoát)

**Giao diện:** Consumes: Task 1. Produces: số đo tiêu chí 9 (phần không tương tác), kiểm tra log.

- [ ] **Bước 1: Build ví dụ** (nền): `cargo build -j 2 -p edp-api --example e2e_admin`. Kỳ vọng: `Finished`.
- [ ] **Bước 2: Mã thoát của CLI** (không cần bàn phím; **không chạy `create-admin` đầy đủ vì nó treo chờ bàn phím**). Đặt `EDP_DATA_DIR=E:\Project\EDP\target\review\g1d5a\data`, `EDP_BIND=127.0.0.1:18080`; chạy `target\debug\edp-api.exe` (không tham số), `... serve --them`, `... create-admin` (thiếu `--email`): kỳ vọng **mã thoát 64** cả ba và in `dùng:`. Chạy `serve` với `EDP_BIND=khong-hop-le`, rồi với `EDP_SESSION_IDLE_SECONDS=-1`: kỳ vọng **mã thoát 2** và thông báo `lỗi cấu hình:`. Sau khi xong, đặt lại biến.
- [ ] **Bước 3: Dựng máy chủ thử:** xóa `target\review\g1d5a\data` nếu có; đặt `EDP_E2E_ADMIN_PASSWORD=mat-khau-manh-123` rồi chạy `target\debug\examples\e2e_admin.exe admin@example.com` (kỳ vọng in `quản trị thử: <id>`, mã 0). Khởi động máy chủ bằng `Start-Process -FilePath target\debug\edp-api.exe -ArgumentList serve -RedirectStandardOutput target\review\g1d5a\server.out -RedirectStandardError target\review\g1d5a\server.err -PassThru -WindowStyle Hidden` (log của `tracing` ghi ra **stdout** nên nằm ở `server.out`), đợi `GET http://127.0.0.1:18080/healthz` trả 200 (thử tối đa 20 lần, cách 1 giây). **Không chạy `serve` ở foreground** (sẽ chặn).
- [ ] **Bước 4: Chạy luồng HTTP:** đặt `EDP_E2E_ADMIN_PASSWORD=mat-khau-manh-123` rồi `spikes\.venv\Scripts\python.exe -X utf8 tools\api\e2e_auth.py http://127.0.0.1:18080 admin@example.com *> target\review\g1d5a\e2e-result.log`; đọc tệp kết quả (không dựa vào đầu ra trực tiếp vì công cụ có thể cắt). Kỳ vọng: thoát mã 0, dòng cuối **`24/24 bước đạt`**, không dòng `FAIL`. Số của controller: 24/24.
- [ ] **Bước 5: Kiểm log máy chủ:** đếm số dòng của `server.out` có chứa một trong `mat-khau`, `argon2`, `edp_session`, `sai-mat` (kiểm không phân biệt hoa thường). Kỳ vọng: **0 dòng** (chuỗi `password` xuất hiện chỉ ở đường dẫn `/v1/auth/password`, không tính). Xem lại các dòng khớp `password` nếu có, xác nhận chỉ là đường dẫn. Số của controller: 33 dòng log, 0 dòng bí mật.
- [ ] **Bước 6:** Xóa biến `EDP_E2E_ADMIN_PASSWORD` khỏi phiên (`Remove-Item Env:EDP_E2E_ADMIN_PASSWORD`). Dừng máy chủ (`Stop-Process -Id <pid>`), xác nhận không còn tiến trình `edp-api`. Xóa `target\review\g1d5a\data` (dữ liệu thử). **Báo cáo** (lệnh, mã thoát, `24/24`, số dòng log).

### Task 3: toàn workspace, wasm, giấy phép

**Giao diện:** Consumes: Task 1, 2. Produces: số đo tiêu chí 10.

- [ ] **Bước 1:** `cargo test --workspace -j 2 -- --test-threads=1` (nền; khoảng 30 đến 40 phút; **nạp đủ khối môi trường trong chính lệnh nền**), ghi vào `target\review\g1d5a\workspace_test.log`. Kỳ vọng: mọi binary `ok`, 0 `FAILED`; ghi **tổng số test** (cộng các dòng `test result: ok. N passed`): kỳ vọng **377** = 356 của GĐ1d2 + 21 của `edp-api`; ghi số thật và lý do nếu khác. Ghi số warning của crate dự án (kỳ vọng 0, không tính shim C++ của `edp-raw`).
- [ ] **Bước 2: wasm:** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`; ghi kích thước `.wasm` (GĐ1d2: 1827930 byte; kỳ vọng không đổi vì `edp-api` không nằm trong gói) và `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String "edp-api|sqlx|axum|tokio|hyper"`: kỳ vọng **không có dòng nào**.
- [ ] **Bước 3: giấy phép:** chạy `cargo metadata --format-version 1 --locked` rồi tóm tắt bằng script tạm ở `target\review\g1d5a\lic.py` (Write; không nằm trong dự án) các giá trị `license` của mọi gói trong cây phụ thuộc thường (không dev) của `edp-api`: in số gói theo chuỗi giấy phép và liệt kê gói nào **không** chứa `MIT`, `Apache`, `BSD`, `ISC`, `Unicode`, `Zlib`, `Unlicense` hoặc `CC0`. Kỳ vọng (của controller): **174 gói**, danh sách ngoại lệ **rỗng**; một gói ghi `MIT OR Apache-2.0 OR LGPL-2.1-or-later` (cho chọn MIT, không bị ràng buộc LGPL), `edp-api` tự ghi `UNLICENSED` (như workspace). In giấy phép của `axum`, `tokio`, `sqlx`, `sqlx-sqlite`, `argon2`, `tracing`, `tracing-subscriber`, `rpassword`, `time`, `uuid`, `getrandom`, `libsqlite3-sys`. Số của controller: axum MIT, tokio MIT, sqlx và sqlx-sqlite MIT OR Apache-2.0, argon2 MIT OR Apache-2.0, rpassword Apache-2.0, libsqlite3-sys MIT.
- [ ] **Bước 4: Kiểm baseline không đổi** (băm `docs/brd/brd.md`, `docs/srs/srs.md`, `docs/diagrams/diagrams.md` so với `*-v0.10.md`: phải giống) và **báo cáo.**

### Cổng thử tay `create-admin` (controller làm, không phải task)

Controller viết `docs/gd1/GD1d5a-huong-dan-thu-create-admin.md`. Chủ dự án chạy `edp-api create-admin --email <email>` thật (nhập mật khẩu hai lần trên bàn phím), rồi `edp-api serve` và đăng nhập thử; báo kết quả cho controller (tiêu chí 9 phần tương tác).

### Task 4 (controller): tài liệu

Controller cập nhật `docs/api/openapi.yaml` (cookie phiên thay bearer, thêm các endpoint), `docs/data/data-model.md` (bảng `user`, `session`, `audit_log` mới), `docs/ops/deployment.md` (`EDP_BIND`, `EDP_COOKIE_SECURE`), `docs/architecture/architecture.md` (`edp-api` đã cài d5a), `docs/security/security-privacy.md` (xác thực và phiên), rồi viết `docs/gd1/GD1d5a-results.md` và `GD1d5a.json` (mẫu `docs/gd1/GD1d2-results.md`, `GD1d2.json`).

### Task 5 (chạy sau phép thử tay): đóng

Cập nhật kết quả tiêu chí 9 theo báo cáo của chủ dự án, `CLAUDE.md` (hàng bảng spec và đoạn trạng thái), memory.
