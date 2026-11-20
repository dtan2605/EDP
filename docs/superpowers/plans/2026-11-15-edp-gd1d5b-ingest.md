# GĐ1d5b — Tải RAW lên và job nhập ảnh (ingest): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. **Mã đã được controller viết, chạy và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d5b`** (bản sao của dự án không kèm `target`; `spikes` là junction tới `E:\Project\EDP\spikes`). Nhiệm vụ của bạn ở các task mã là **chép đúng tệp từ `$PROBE` sang dự án, kiểm giống từng byte, chạy lệnh kiểm và báo số thật**, không tự viết lại mã.

**Mục tiêu:** `edp-api` nhận RAW tải lên (một hoặc nhiều tệp), xử lý nền bằng job `ingest` (giải mã trong tiến trình con, tạo proxy f16 và thumbnail WebP), cho xem danh sách và chi tiết ảnh, tải proxy và thumbnail, thử lại ảnh lỗi, xóa cứng ảnh (hủy giải mã đang chạy), có hạn mức dung lượng và cô lập giữa người dùng.

**Kiến trúc:** thêm vào `edp-raw` hàm `decode_isolated_cancellable` (và `RawError::Cancelled`); thêm vào `edp-api` migration `0002` (bảng `image`, `job`), `store_images.rs` (truy vấn), `storage.rs` (đường dẫn, kiểm đầu tệp, làm sạch tên), `proxy.rs` (định dạng `proxy.f16`), `ingest.rs` (xử lý một ảnh, chạy đồng bộ trong `spawn_blocking`), `queue.rs` (worker, khôi phục sau khởi động, sổ cờ hủy), `images.rs` (handler); `AppState` có thêm sổ hủy và `Notify`; công cụ chạy thật `tools/api/*`.

**Công nghệ:** như d5a, thêm `axum` tính năng `multipart`, `tokio` tính năng `fs` và `io-util`, phụ thuộc đường dẫn `edp-core`, `edp-raw`, `edp-export`, `edp-analyze`, `edp-engine` (chỉ hàm CPU `reference::render_with`), `half` (đã ghim ở workspace).

**Spec:** `docs/superpowers/specs/2026-11-15-edp-gd1d5b-ingest-design.md` (đã duyệt 2026-11-15). Đọc toàn bộ.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)** hoặc `Copy-Item`; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.sql`, `.py`, `.ps1`, `.md` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF. **Không dùng heredoc của bash để ghi tệp có dấu `\`.**
- **Sau mỗi `Copy-Item` phải đặt `LastWriteTime` của tệp đích về thời điểm hiện tại** (`(Get-Item <đích>).LastWriteTime = Get-Date`): `Copy-Item` giữ giờ sửa của nguồn nên cargo có thể dùng cache cũ và báo test đạt trên mã cũ.
- Mỗi phiên PowerShell trước khi chạy `cargo`: khối môi trường ở mục "Khối môi trường". **Lệnh chạy nền (`run_in_background`) không tự nạp môi trường: đặt khối môi trường ngay trong lệnh đó.** Dùng `-j 1` cho cargo khi build `edp-api` (xem điểm "bộ nhớ" bên dưới) và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn. Stderr của cargo trong PowerShell 5.1 hiện `NativeCommandError`: chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`.
- **Bộ nhớ (quan trọng):** máy này thường thiếu bộ nhớ ảo vì các ứng dụng khác của chủ dự án (đã thấy bộ nhớ ảo trống chỉ 0,4 GB). Trước mỗi bước build hoặc test nặng chạy `"{0:N1} GB" -f ((Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB)`. **Nếu dưới 4 GB: dừng và báo BLOCKED kèm con số; không đóng hay kết thúc tiến trình của người khác.** Lỗi `rustc-LLVM ERROR: out of memory` khi biên dịch `edp-api` thì chạy lại với `-j 1`; vẫn lỗi thì BLOCKED.
- **Build lâu**: chạy lệnh nền và đợi thông báo hoàn tất; không chạy lại khi chưa thấy nó kết thúc. **Không chạy hai lệnh cargo cùng lúc.**
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu có thể chứa người; chỉ chạy script và đọc số. Bạn không mở các tệp `.f32`, proxy, thumbnail, RAW. **Tên tệp RAW (kể cả trong đầu ra của test và log) không được ghi vào báo cáo hay tài liệu**; chỉ dùng mã `xNN` hoặc số thứ tự.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** hoặc từ giá trị plan ghi rõ là "của controller".
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `docs/superpowers/specs/*`, và mọi tệp ngoài danh sách của task đang làm. `Cargo.lock` do cargo tự cập nhật (**không chép** `Cargo.lock` từ thư mục thử).
- **Không xóa đệ quy bất kỳ thư mục nào ngoài thư mục bạn tự tạo cho task** (đặc biệt không đụng `E:\tools\probe\gd1d5b\target` và các junction trong thư mục thử).
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.
- Log PowerShell 5.1 ghi bằng `*>` là UTF-16; đọc bằng Python (`encoding="utf-16"`) hoặc ghi lại bằng `Out-File -Encoding utf8` cho **tệp log** (không phải tệp mã).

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
$PROBE = "E:\tools\probe\gd1d5b"
```

`EDP_RAW_CLI` trỏ tới tệp đã build ở GĐ1d2 (`target\release\edp-raw-cli.exe`); các test mới của `edp-api` cần nó (thiếu thì HỎNG).

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 3 và kết quả chép vào)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Không HTTPS: RAW và cookie đi trần nếu mở `EDP_BIND` ra mạng | chủ dự án chốt (d5a) | chỉ chạy trong máy đến khi có HTTPS ở d6 |
| 2 | Tham số là đề xuất của trợ lý, chưa hiệu chuẩn: proxy cạnh dài 1800 px, thumbnail 320 px, 2 job ingest song song, tiêu đề proxy 32 byte, cắt nguyên nhân lỗi 120 ký tự; 600 giây và 12 GiB giải mã lấy từ `edp-auto` | spec mục 6 điểm 2 | |
| 3 | Không cache nguyên độ phân giải: auto-edit và xuất (d5c, d5d) giải mã lại từ RAW (thêm khoảng 13 giây mỗi lần) | quyết định 1 của chủ dự án | |
| 4 | Quản trị không giới hạn dung lượng; chỉ chặn khi ghi lỗi hết chỗ (`STORAGE_FULL`) | quyết định 3 của chủ dự án | ổ đĩa có thể đầy |
| 5 | Lọc đầu tệp chỉ nhận họ TIFF (CR2, NEF, ARW, DNG) và CR3; RAW họ khác bị từ chối ngay | spec mục 6 điểm 5 | |
| 6 | Chưa kiểm tải, chưa thử tệp trên 100 MB (mẫu lớn nhất 82,1 MB), chưa pentest | spec mục 6 điểm 6 | |
| 7 | Sandbox chỉ là Job Object của Windows (thời gian, bộ nhớ); không chặn mạng hay quyền ghi của tiến trình con | spec mục 6 điểm 7 | |
| 8 | **Máy thiếu bộ nhớ ảo thì giải mã song song thất bại:** khi bộ nhớ ảo trống dưới khoảng 3 GB đã thấy ảnh `failed` với `RAW_DECODE_LIMIT` (2 trong 4 lần chạy 2 job song song), một lần máy chủ thử chết vì `memory allocation of 1380856 bytes failed`; khi bộ nhớ ảo trống từ 8 GB trở lên: 0 lỗi, 10/10 `ready` không cần thử lại. Ảnh lỗi thử lại được (FR-007); có thể đặt `EDP_MAX_INGEST_JOBS=1` | số đo của controller, 2026-11-15; nguyên nhân (cạn bộ nhớ cam kết do ứng dụng khác) là suy luận, chưa chứng minh | độ tin cậy trên máy này phụ thuộc bộ nhớ trống; chủ dự án quyết mặc định 1 hay 2 |
| 9 | Bổ sung so với spec: `PUT /v1/admin/users/{id}/quota` (`{quota_bytes: số hoặc null}`) để thực hiện "quản trị đổi riêng từng người" (quyết định 3); `GET /v1/admin/users` có thêm `quota_bytes`; không ghi nhật ký cho việc đặt hạn mức (bảng `audit_log` không có hành động này) | spec thiếu đường để đặt `quota_bytes` | |
| 10 | `POST /v1/images` luôn trả 202 kèm danh sách kết quả từng tệp (không có 413 cho cả yêu cầu như spec mục 4.10 nêu); lỗi cú pháp multipart trả 400 `UPLOAD_MALFORMED`, không có tệp nào trả 422 `UPLOAD_EMPTY` | thiết kế đơn giản hơn | |
| 11 | Thông điệp lỗi thumbnail kèm nguyên nhân ngắn của engine hoặc bộ mã hóa (không có đường dẫn) để dễ chẩn đoán | phát hiện khi thử | |
| 12 | Thumbnail WebP chứa EXIF tối thiểu của bộ mã hóa (ColorSpace), không có GPS, hãng, model, số seri hay thời gian chụp | `edp-export` luôn nhúng EXIF tối thiểu | |
| 13 | `result_json` của job (thời gian, bộ nhớ đỉnh) không xuất ra API; chỉ nằm trong cơ sở dữ liệu | spec mục 4.10 | công cụ kiểm tra đọc cơ sở dữ liệu |
| 14 | Chưa có chức năng tạo lại proxy hay thumbnail riêng cho ảnh `ready`; thumbnail chưa theo chủ đề | spec mục 6 điểm 8, 9 | |
| 15 | Mã mặc định của biến `EDP_DATA_DIR` là `data` tương đối theo thư mục chạy: chạy `edp-api` khi chưa đặt biến sẽ tạo `data\` ở thư mục hiện tại (đã xảy ra một lần ở gốc dự án, rỗng) | thiết kế d5a | nên đặt biến rõ ràng khi vận hành |

## Cấu trúc tệp (mọi tệp dưới đây có bản đã kiểm chứng ở `$PROBE`, cùng đường dẫn tương đối; tổng 21 tệp)

Sửa (đã có trong dự án, ghi đè bằng bản của `$PROBE`):
- `crates/edp-raw/src/lib.rs`, `crates/edp-raw/src/isolated.rs`
- `crates/edp-api/Cargo.toml`, `crates/edp-api/src/{lib.rs, config.rs, store.rs, routes.rs, main.rs}`, `crates/edp-api/tests/api.rs`

Mới:
- `crates/edp-raw/tests/cancel.rs`
- `crates/edp-api/migrations/0002_images.sql`
- `crates/edp-api/src/{images.rs, ingest.rs, proxy.rs, queue.rs, storage.rs, store_images.rs}`
- `crates/edp-api/tests/ingest.rs`
- `tools/api/{e2e_ingest.py, e2e_files.py, run_e2e_ingest.ps1}`

Không sửa: `Cargo.toml` gốc (đã có `crates/edp-api` trong `members`), `crates/edp-api/examples/e2e_admin.rs`, `crates/edp-api/migrations/0001_init.sql`, `tools/api/e2e_auth.py`. Tài liệu (Task 4, controller): `docs/gd1/GD1d5b-results.md`, `GD1d5b.json`, cập nhật `docs/api/openapi.yaml`, `docs/data/data-model.md`, `docs/ops/deployment.md`, `docs/architecture/architecture.md`, `docs/security/security-privacy.md`.

## Tiêu chí (spec mục 5) và task phụ trách

| # | Tiêu chí | Task |
|---|---|---|
| 1 | Tải nhiều RAW thật (nhiều hãng): ảnh `ready`, proxy và thumbnail đúng; tệp không phải RAW hoặc quá lớn bị từ chối riêng | 1, 2 |
| 2 | Proxy đúng định dạng và khớp giải mã độc lập rồi thu nhỏ (sai khác chỉ do làm tròn f16) | 1 |
| 3 | Thumbnail là WebP hợp lệ, cạnh dài 320 px, không GPS và EXIF cá nhân | 1, 2 |
| 4 | RAW hỏng: `failed` với `RAW_UNSUPPORTED`, thử lại, thử lại ảnh không lỗi bị 409 | 1, 2 |
| 5 | Hạn mức: người dùng thường bị chặn, quản trị không, quota riêng, đồng thời, xóa trả dung lượng | 1 |
| 6 | Cô lập: ảnh, proxy, thumbnail, job của A là 404 với B | 1, 2 |
| 7 | Xóa sạch ở mọi trạng thái kể cả đang xử lý (giải mã bị hủy, không còn `edp-raw-cli`) | 1 |
| 8 | Khởi động lại giữa chừng: job `running` về `queued` và chạy xong, `tmp/` được dọn | 1 |
| 9 | Không vượt `EDP_MAX_INGEST_JOBS`; một job lỗi không dừng job khác | 1 |
| 10 | `edp-raw` có `decode_isolated_cancellable`; test hiện có của `edp-raw` và `edp-auto` vẫn đạt | 1, 3 |
| 11 | Chạy thật: máy chủ thật, 10 ảnh RAW nhiều model, đợi `ready`, tải proxy và thumbnail, thử lại, xóa; luồng xác thực d5a không hồi quy | 2 |
| 12 | `cargo test --workspace` đạt; wasm không đổi; cây `edp-wasm` không có `edp-api`, `sqlx`, `axum`, `tokio`, `hyper`; giấy phép thư viện mới | 3 |
| 13 | Tài liệu | 4, 5 |

### Task 1: chép mã và chạy test của `edp-raw` và `edp-api`

**Giao diện:** Produces: `edp_raw::{decode_isolated_cancellable, RawError::Cancelled}`; `edp_api::{images, ingest, proxy, queue, storage, store_images}`, `AppState::new(store, config, clock)`, `Config` có `max_upload_bytes`, `user_quota_bytes`, `max_ingest_jobs`, `raw_cli`, `decode_timeout_seconds`, `decode_mem_limit_bytes`; `PUT /v1/admin/users/{id}/quota`.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB, xem ràng buộc). Chép 18 tệp của mục "Cấu trúc tệp" (trừ ba tệp ở `tools/api`) từ `$PROBE` sang dự án, tạo thư mục đích nếu thiếu; kiểm giống từng byte bằng `Get-FileHash` (SHA-256); đặt `LastWriteTime` về bây giờ. Ghi băm vào báo cáo.
- [ ] **Bước 2: Test `edp-raw` mới** (nền): `cargo test -j 1 -p edp-raw --test cancel -- --test-threads=1`. Kỳ vọng: **`test result: ok. 3 passed`** (`cancel_flag_kills_the_child_and_returns_cancelled`, `cancelled_error_round_trips_through_the_report`, `unset_flag_behaves_like_decode_isolated`), không `warning` mới ngoài cảnh báo shim C++ của `edp-raw`. Số của controller: 3 passed, 3,74 giây.
- [ ] **Bước 3: Build và test thuần của `edp-api`** (nền, lần đầu 5 đến 15 phút): `cargo test -j 1 -p edp-api --lib --test api -- --test-threads=1`. Kỳ vọng: **lib `5 passed`** (`storage` 3: `family_detects_tiff_and_cr3_and_rejects_others`, `filename_is_sanitized`, `random_names_differ_and_paths_stay_inside_the_data_dir`; `proxy` 2: `round_trip_keeps_values_within_f16_precision_and_clamps`, `bad_headers_are_rejected`), **binary `api` `21 passed`** (bộ test d5a, không hồi quy), không `warning`.
- [ ] **Bước 4: Test ingest với RAW thật** (nền, cần `EDP_RAW_SAMPLES`, `EDP_RAW_CLI`, khoảng 1 đến 3 phút): `cargo test -j 1 -p edp-api --test ingest -- --test-threads=1`. Kỳ vọng: **`test result: ok. 12 passed`**: `at_most_max_ingest_jobs_run_at_once`, `bad_files_are_rejected_individually_and_good_ones_still_go_through`, `concurrent_uploads_cannot_both_pass_the_quota`, `delete_removes_everything_in_every_state_including_processing`, `ingest_config_defaults_and_errors`, `list_paginates_newest_first`, `other_users_see_404_everywhere`, `per_user_quota_overrides_the_default_and_only_admins_can_set_it`, `proxy_matches_an_independent_decode_and_resize`, `quota_is_enforced_for_users_but_not_admins_and_delete_returns_space`, `real_raws_become_ready_with_proxy_and_thumbnail`, `running_jobs_are_requeued_after_a_restart_and_finish`. Số của controller: 11 passed trong 52,70 giây (trước khi thêm test `proxy_matches...`), test đó riêng 13,38 giây với **sai số tương đối tối đa 4,878e-4 (2⁻¹¹, làm tròn f16)**. Nếu test nào thất bại vì `RAW_DECODE_LIMIT` hoặc hết bộ nhớ: kiểm bộ nhớ ảo trống, ghi con số và báo BLOCKED (xem điểm lệch 8); không chạy lại nhiều lần để "cho qua". In dòng `test` và `test result`; **không in thông điệp panic nếu chứa tên tệp**.
- [ ] **Bước 5: Báo cáo** (băm, ba lệnh, số test mỗi binary, có warning hay không, bộ nhớ ảo trống trước từng bước, `Cargo.lock` có `multer`).

### Task 2: chạy thật (máy chủ, 10 ảnh RAW, hồi quy d5a)

**Giao diện:** Consumes: Task 1. Produces: số đo tiêu chí 11.

- [ ] **Bước 1:** Chép `tools/api/{e2e_ingest.py, e2e_files.py, run_e2e_ingest.ps1}` từ `$PROBE` sang dự án; kiểm giống từng byte; đặt `LastWriteTime`.
- [ ] **Bước 2: Mã thoát CLI mới** (không cần máy chủ chạy; build `edp-api` bản debug trước: `cargo build -j 1 -p edp-api --bin edp-api --example e2e_admin`): đặt `EDP_DATA_DIR=E:\Project\EDP\target\review\g1d5b\cli`, `EDP_RAW_CLI=E:\no\such\edp-raw-cli.exe`, chạy `target\debug\edp-api.exe serve` (nền ngắn hoặc có timeout 10 giây). Kỳ vọng: **mã thoát 2** và thông báo `không thấy công cụ giải mã edp-raw-cli` (và không tạo thư mục `data` ở thư mục hiện tại). Rồi `EDP_MAX_INGEST_JOBS=0` và `EDP_MAX_UPLOAD_BYTES=abc`: mã thoát 2 và `lỗi cấu hình`. Dọn `target\review\g1d5b\cli` (thư mục bạn vừa tạo).
- [ ] **Bước 3: Chạy trình điều phối** (nền, khoảng 3 đến 5 phút; kiểm bộ nhớ ảo trống ≥ 4 GB trước): đặt khối môi trường rồi `powershell -NoProfile -File tools\api\run_e2e_ingest.ps1` (cấu hình mặc định, 2 job; **không** truyền `-Jobs`). Nó tự build, dựng danh sách 10 RAW (5 ảnh gốc ở `manifest.csv` và `x01` đến `x05`; không in tên), tạo quản trị thử bằng ví dụ `e2e_admin`, chạy máy chủ thật ở cổng 18082, chạy `tools\api\e2e_ingest.py` và `tools\api\e2e_auth.py`, rồi dừng máy chủ. Kết quả ở `target\review\g1d5b\e2e\` (`steps.txt`, `e2e-result.log` UTF-8, `e2e-stdout.log`, `auth-stdout.log`, `server.out`). **Đọc tệp bằng Python (`encoding="utf-8-sig"`), không dựa vào đầu ra trực tiếp.** Kỳ vọng: `steps.txt` có `build exit 0`, `server up: True`, **`e2e exit 0`**, **`auth e2e exit 0`**, `server stopped: True`, `edp-raw-cli running: 0`; `e2e-result.log` dòng cuối **`22/22 bước đạt`** (0 dòng `FAIL`), có dòng "số lần phải thử lại vì RAW_DECODE_LIMIT" (kỳ vọng 0); `auth-stdout.log` có **24 dòng `PASS`**, 0 `FAIL`. Số của controller (2026-11-15, bộ nhớ ảo trống ≥ 8 GB): 22/22, 0 lần thử lại, 10 ảnh `ready` trong 72 giây, ingest mỗi ảnh **2716 đến 21990 ms** (trung vị 14320), giải mã 1724 đến 20065 ms, bộ nhớ đỉnh lớn nhất **1375 MiB**, 3 hãng (Canon, Nikon, Sony), 24/24 luồng xác thực. Nếu `e2e exit` khác 0: ghi tên các bước `FAIL` (không có tên tệp), con số bộ nhớ ảo trống và `RAW_DECODE_LIMIT` nếu có (điểm lệch 8) rồi báo BLOCKED; không chạy lại để "cho qua" quá một lần.
- [ ] **Bước 4: Kiểm log máy chủ:** đếm số dòng của `server.out` chứa `mat-khau`, `argon2`, `edp_session`, `sai-mat` (kỳ vọng **0**) và số dòng chứa `.nef`, `.arw`, `.cr2`, `.cr3` không phân biệt hoa thường (kỳ vọng **0**: tên tệp không được vào log). Số của controller: 432 dòng, 0 và 0. Ghi tổng số dòng.
- [ ] **Bước 5: Báo cáo** (lệnh, mã thoát, `22/22`, `24 PASS`, số liệu ingest, số dòng log, bộ nhớ ảo trống; không tên tệp RAW).

### Task 3: toàn workspace, wasm, giấy phép

**Giao diện:** Consumes: Task 1, 2. Produces: số đo tiêu chí 10 và 12.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB). `cargo test --workspace -j 2 -- --test-threads=1` (nền; khoảng 50 phút; **nạp đủ khối môi trường trong chính lệnh nền**), ghi vào `target\review\g1d5b\workspace_test.log` (dùng `| Out-File -Encoding utf8`). Nếu biên dịch `edp-api` báo `rustc-LLVM ERROR: out of memory`: chạy `cargo test -j 1 -p edp-api --no-run` trước rồi chạy lại lệnh workspace. Kỳ vọng: mọi binary `ok`, 0 `FAILED`; ghi **tổng số test** (cộng các dòng `test result: ok. N passed`): kỳ vọng **397** = 377 của GĐ1d5a + 5 (`edp-api` lib) + 12 (`edp-api` ingest) + 3 (`edp-raw` cancel); ghi số thật và lý do nếu khác. Ghi số warning của crate dự án (kỳ vọng 0, không tính shim C++ của `edp-raw`).
- [ ] **Bước 2: wasm:** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`; ghi kích thước `.wasm` (GĐ1d5a: 1827930 byte; kỳ vọng không đổi) và `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String "edp-api|sqlx|axum|tokio|hyper|multer"`: kỳ vọng **không có dòng nào**.
- [ ] **Bước 3: giấy phép:** `cargo metadata --format-version 1 --locked` (chuyển hướng stdout sang tệp JSON ở `target\review\g1d5b\meta.json`) rồi tóm tắt bằng script tạm `target\review\g1d5b\lic.py` (Write; không nằm trong dự án; đọc tệp JSON bằng Python, in ra tệp `.log` rồi đọc lại) các giá trị `license` của mọi gói trong cây phụ thuộc thường (không dev) của `edp-api`: in số gói theo chuỗi giấy phép và liệt kê gói nào **không** chứa `MIT`, `Apache`, `BSD`, `ISC`, `Unicode`, `Zlib`, `Unlicense` hoặc `CC0`. Kỳ vọng: danh sách ngoại lệ **rỗng**; ghi số gói thật (của controller ở GĐ1d5a: 176, trước khi thêm `multer` và các crate `edp-*`) và giấy phép của `multer` cùng các gói mới so với GĐ1d5a.
- [ ] **Bước 4: Kiểm baseline không đổi** (băm `docs/brd/brd.md`, `docs/srs/srs.md`, `docs/diagrams/diagrams.md` so với `*-v0.10.md`: phải giống) và **báo cáo.**

### Task 4 (controller): tài liệu

Controller cập nhật `docs/api/openapi.yaml` (endpoint ảnh, thumbnail, retry, job, quota; schema `Image`; mã lỗi mới), `docs/data/data-model.md` (bảng `image`, `job` thực tế; định dạng proxy 32 byte; hạn mức), `docs/ops/deployment.md` (`EDP_MAX_UPLOAD_BYTES`, `EDP_USER_QUOTA_BYTES`, `EDP_MAX_INGEST_JOBS`, `EDP_RAW_CLI`), `docs/architecture/architecture.md` (`edp-api` d5b), `docs/security/security-privacy.md` mục 3.2 (các biện pháp đã cài), rồi viết `docs/gd1/GD1d5b-results.md` và `GD1d5b.json` (mẫu `docs/gd1/GD1d5a-results.md`, `GD1d5a.json`).

### Task 5 (controller): đóng

Cập nhật `CLAUDE.md` (hàng bảng spec và đoạn trạng thái) và memory; nêu cho chủ dự án quyết định còn mở (mặc định `EDP_MAX_INGEST_JOBS` 1 hay 2, điểm lệch 8).
