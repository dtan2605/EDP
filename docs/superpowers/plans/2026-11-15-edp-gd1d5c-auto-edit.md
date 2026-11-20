# GĐ1d5c — Chủ đề, job auto-edit và Recipe có revision: kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. **Mã đã được controller viết, chạy và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d5c`** (bản sao của dự án sau GĐ1d5b, không kèm `target` và ảnh mẫu; `spikes` là junction tới `E:\Project\EDP\spikes`; `docs\specs\recipe.schema.json` được chép sẵn). Nhiệm vụ của bạn ở các task mã là **chép đúng tệp từ `$PROBE` sang dự án, kiểm giống từng byte, chạy lệnh kiểm và báo số thật**, không tự viết lại mã.

**Mục tiêu:** `edp-api` có danh sách 5 chủ đề, job `auto_edit` (giải mã lại RAW, `auto_edit_with_subject` với mô hình mặt nạ, tạo lại thumbnail theo Recipe), Recipe có revision (xem, lưu với `base_revision` và 409, lịch sử, khôi phục), cảnh báo khi áp lại chủ đề lên ảnh đã chỉnh tay, nhóm worker dùng chung cho `ingest` và `auto_edit`.

**Kiến trúc:** migration `0003` (`recipe_revision`); `store_images.rs` thêm truy vấn revision và job `auto_edit` (giao dịch `BEGIN IMMEDIATE`); `autoedit.rs` xử lý một job (dùng lại các hàm của `ingest.rs`); `recipes.rs` chứa handler; `queue.rs` điều phối theo `kind`; `AppState` có `themes` (nhúng) và `skin` (mô hình dùng chung); `edp-api serve` thoát mã 2 nếu không nạp được mô hình; `ApiError` có `extra`; biến `EDP_MAX_INGEST_JOBS` đổi thành `EDP_MAX_DECODE_JOBS`, thêm `EDP_MODEL_DIR`.

**Công nghệ:** như d5a, d5b; thêm phụ thuộc đường dẫn `edp-theme` và `edp-mask` (`tract-onnx`, chỉ dev profile).

**Spec:** `docs/superpowers/specs/2026-11-15-edp-gd1d5c-auto-edit-design.md` (đã duyệt 2026-11-15). Đọc toàn bộ.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)** hoặc `Copy-Item`; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.sql`, `.py`, `.ps1`, `.md` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF. **Không dùng heredoc của bash để ghi tệp có dấu `\`.**
- **Sau mỗi `Copy-Item` phải đặt `LastWriteTime` của tệp đích về thời điểm hiện tại** (`(Get-Item <đích>).LastWriteTime = Get-Date`): `Copy-Item` giữ giờ sửa của nguồn nên cargo có thể dùng cache cũ.
- Mỗi phiên PowerShell trước khi chạy `cargo`: khối môi trường ở mục "Khối môi trường". **Lệnh chạy nền (`run_in_background`) không tự nạp môi trường: đặt khối môi trường ngay trong lệnh đó.** Dùng `-j 1` cho cargo khi build `edp-api` và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn. Stderr của cargo trong PowerShell 5.1 hiện `NativeCommandError`: chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`.
- **Bộ nhớ (quan trọng):** máy này thường thiếu bộ nhớ ảo vì ứng dụng khác của chủ dự án (đã thấy trống chỉ 0,4 GB). Trước mỗi bước build hoặc test nặng chạy `"{0:N1} GB" -f ((Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB)`. **Nếu dưới 4 GB: dừng và báo BLOCKED kèm con số; không đóng hay kết thúc tiến trình của người khác.** Lỗi `rustc-LLVM ERROR: out of memory` thì chạy lại với `-j 1`; vẫn lỗi thì BLOCKED. **Không build bản release của `edp-api` hay `tract`** (đã từng hết bộ nhớ ở GĐ2d): chỉ dev profile.
- **Build lâu**: chạy lệnh nền và đợi thông báo hoàn tất; không chạy lại khi chưa thấy nó kết thúc. **Không chạy hai lệnh cargo cùng lúc.**
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu có thể chứa người; chỉ chạy script và đọc số. **Tên tệp RAW (kể cả trong đầu ra của test và log) không được ghi vào báo cáo hay tài liệu**; chỉ dùng mã `xNN` hoặc số thứ tự.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** hoặc từ giá trị plan ghi rõ là "của controller".
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `docs/superpowers/specs/*`, và mọi tệp ngoài danh sách của task đang làm. `Cargo.lock` do cargo tự cập nhật (**không chép** `Cargo.lock` từ thư mục thử).
- **Không xóa đệ quy bất kỳ thư mục nào ngoài thư mục bạn tự tạo cho task** (đặc biệt không đụng `target` của thư mục thử và các junction `spikes`).
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.
- Log PowerShell 5.1 ghi bằng `*>` là UTF-16; đọc **tệp kết quả của trình điều phối** bằng Python `encoding="utf-8-sig"`; đầu ra trực tiếp của công cụ có thể làm hỏng hiển thị tiếng Việt.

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
$env:EDP_E2E_MAPPING="E:\Project\EDP\target\review\g2d\ext\mapping.csv"
Set-Location E:\Project\EDP
$PROBE = "E:\tools\probe\gd1d5c"
```

Mô hình mặt nạ nằm ở `E:\Project\EDP\models\selfie_multiclass_256x256.onnx` (test dùng `crates/edp-api/../../models`; trình điều phối dùng `<gốc dự án>\models`).

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 3 và kết quả chép vào)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Không HTTPS | chủ dự án chốt (d5a) | chỉ chạy trong máy đến khi có HTTPS ở d6 |
| 2 | Mỗi auto-edit khoảng 6 đến 24 giây (giải mã lại cộng mô hình mặt nạ; trung vị 17,5 giây), bộ nhớ đỉnh 1375 MiB; máy thiếu bộ nhớ ảo thì `RAW_DECODE_LIMIT` có thể lặp lại (điểm lệch 8 của d5b) | quyết định 2 của chủ dự án (giải mã lại ảnh đủ) | người dùng chạy lại |
| 3 | Thumbnail chỉ tạo lại khi auto-edit; `PUT` Recipe và `restore` chưa đổi thumbnail | spec mục 6 điểm 3 | thuộc d6 |
| 4 | Mặt nạ lớp vùng không lưu: tính lại từ RAW khi xuất (d5d) | spec mục 6 điểm 4 | |
| 5 | Tham số chủ đề (mức đích da, `background_ev`, luật tông) là đề xuất đã duyệt ở GĐ2f, GĐ2g trên ít ảnh | spec mục 6 điểm 5 | |
| 6 | `PUT` kẹp giá trị ngoài biên âm thầm (báo trong `clamped`); bản lưu khác bản gửi | spec mục 6 điểm 6, FR-014 | |
| 7 | Chưa có `preview_url` của chủ đề, chủ đề cá nhân, quản trị chủ đề | spec mục 1 | lát sau |
| 8 | Job `auto_edit` ghi revision mới nhất ngay cả khi người dùng vừa lưu `manual` trong lúc job chạy (bản `manual` còn trong lịch sử) | spec mục 6 điểm 8 | |
| 9 | `POST .../auto-edit` trả 503 `MODEL_UNAVAILABLE` ngay lúc yêu cầu nếu `AppState.skin` rỗng (chỉ xảy ra khi dùng thư viện không qua `main`, ví dụ test); spec chỉ nêu lỗi trong job | thiết kế | `serve` luôn có mô hình hoặc thoát mã 2 |
| 10 | `GET /v1/jobs/{id}` nay có `result` cho mọi loại job (đảo điểm lệch 13 của d5b) | spec mục 4.7 | |
| 11 | `PUT` chấp nhận `recipe.theme` do người gọi gửi mà không kiểm chủ đề có tồn tại | không có lợi ích kiểm | chỉ để truy vết |
| 12 | Bản release của `edp-api` chưa build (tract hết bộ nhớ ở GĐ2d): chỉ dev profile | spec mục 6 điểm 10 | |
| 13 | Test mới cần RAW thật, mô hình thật và `EDP_RAW_CLI`; thiếu thì HỎNG; `autoedit` chạy khoảng 2 phút | spec mục 6 điểm 9 | |
| 14 | `EDP_MAX_INGEST_JOBS` bị đổi tên thành `EDP_MAX_DECODE_JOBS` (tên cũ không còn tác dụng) | quyết định 4 của chủ dự án | |

## Cấu trúc tệp (mọi tệp dưới đây có bản đã kiểm chứng ở `$PROBE`, cùng đường dẫn tương đối; tổng 18 tệp: 16 mã và test, 2 công cụ)

Sửa (đã có trong dự án, ghi đè bằng bản của `$PROBE`):
- `crates/edp-api/Cargo.toml`
- `crates/edp-api/src/{lib.rs, config.rs, error.rs, store.rs, store_images.rs, queue.rs, images.rs, ingest.rs, routes.rs, main.rs}`
- `crates/edp-api/tests/ingest.rs`
- `tools/api/run_e2e_ingest.ps1` (trình điều phối mới: chạy ba luồng, không bao giờ báo đạt khi thiếu tệp kết quả)

Mới:
- `crates/edp-api/migrations/0003_recipes.sql`
- `crates/edp-api/src/{autoedit.rs, recipes.rs}`
- `crates/edp-api/tests/autoedit.rs`
- `tools/api/e2e_autoedit.py`

Không sửa: `Cargo.toml` gốc, `crates/edp-api/tests/api.rs`, `tools/api/{e2e_ingest.py, e2e_files.py, e2e_auth.py}`, `crates/edp-raw`. Tài liệu (Task 4, controller): `docs/gd1/GD1d5c-results.md`, `GD1d5c.json`, cập nhật `docs/api/openapi.yaml`, `docs/data/data-model.md`, `docs/ops/deployment.md`, `docs/architecture/architecture.md`, `docs/security/security-privacy.md`.

## Tiêu chí (spec mục 5) và task phụ trách

| # | Tiêu chí | Task |
|---|---|---|
| 1 | `GET /v1/themes` đúng 5 chủ đề khớp dữ liệu nhúng; cần đăng nhập | 1, 2 |
| 2 | Recipe của job bằng đúng Recipe tính độc lập (≥ 2 chủ đề, ≥ 2 ảnh); revision 1, nhãn `auto`, chủ đề và phiên bản đúng | 1, 2 |
| 3 | FR-012: cảnh báo, `force`, `auto` mới nhất thì không cảnh báo | 1, 2 |
| 4 | Revision: `PUT`, 409 kèm bản mới nhất, kẹp và báo, 422, `restore`, hai `PUT` đồng thời | 1, 2 |
| 5 | Thumbnail sau auto-edit: WebP hợp lệ, 320 px, khác bản ingest, không GPS hay hãng, model | 1, 2 |
| 6 | Cô lập giữa người dùng | 1, 2 |
| 7 | Xóa ảnh đang `auto_edit` chạy: hủy giải mã, không còn tiến trình, bản ghi, tệp | 1 |
| 8 | Một job `auto_edit` mỗi ảnh; ingest cộng auto_edit không vượt `EDP_MAX_DECODE_JOBS` | 1, 2 |
| 9 | Khởi động lại giữa chừng: job `auto_edit` chạy xong | 1 |
| 10 | `serve` thoát mã 2 thiếu mô hình hoặc sai băm; `EDP_MODEL_DIR`; tên cũ không còn tác dụng | 1 |
| 11 | Chạy thật 10 ảnh RAW: ingest, auto-edit (5 chủ đề), Recipe hợp lệ theo JSON Schema; hồi quy d5a và d5b | 2 |
| 12 | `cargo test --workspace`; wasm không đổi; cây `edp-wasm` không có `edp-api`, `sqlx`, `axum`, `tokio`, `hyper`, `multer`, `tract`; giấy phép | 3 |
| 13 | Tài liệu | 4, 5 |

### Task 1: chép mã và chạy test của `edp-api`

**Giao diện:** Produces: `edp_api::autoedit::{process, MODEL_FILE}`, `edp_api::recipes::*`, `AppState::{new, with_skin}` (có `themes`, `skin`), `ApiError::with_extra`, `Config.{max_decode_jobs, model_dir}`.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB). Chép **16 tệp mã và test** của mục "Cấu trúc tệp" (1 `Cargo.toml`; 10 tệp sửa ở `src` cộng 2 tệp mới `autoedit.rs`, `recipes.rs`; `tests/ingest.rs` sửa và `tests/autoedit.rs` mới; migration `0003_recipes.sql`; không chép 2 tệp `tools/api`, để Task 2) từ `$PROBE` sang dự án, tạo thư mục đích nếu thiếu; kiểm giống từng byte bằng `Get-FileHash` (SHA-256); đặt `LastWriteTime` về bây giờ. Ghi băm vào báo cáo.
- [ ] **Bước 2: Build và test thuần** (nền, lần đầu 5 đến 20 phút vì kéo cây `tract`): `cargo test -j 1 -p edp-api --lib --test api -- --test-threads=1`. Kỳ vọng: **lib `5 passed`**, **`api` `21 passed`**, không `warning`.
- [ ] **Bước 3: Test ingest (d5b, không hồi quy)** (nền, khoảng 1 phút): `cargo test -j 1 -p edp-api --test ingest -- --test-threads=1`. Kỳ vọng: **`12 passed`** (test cũ `at_most_max_ingest_jobs_run_at_once` nay tên `at_most_max_decode_jobs_run_at_once`).
- [ ] **Bước 4: Test auto-edit** (nền, cần `EDP_RAW_SAMPLES`, `EDP_RAW_CLI`, mô hình ở `models`; khoảng 2 phút): `cargo test -j 1 -p edp-api --test autoedit -- --test-threads=1`. Kỳ vọng: **`test result: ok. 9 passed`**: `a_running_auto_edit_job_is_requeued_after_a_restart_and_finishes`, `auto_edit_recipe_equals_an_independent_computation_and_the_thumbnail_changes`, `delete_cancels_a_running_auto_edit_and_removes_everything`, `one_auto_edit_per_image_and_request_checks`, `other_users_see_404_for_recipes_history_restore_auto_edit_and_jobs`, `revisions_conflicts_fr012_restore_and_clamping`, `serve_exits_2_without_the_model_or_with_a_wrong_hash_and_config_defaults`, `the_decode_job_cap_is_shared_by_ingest_and_auto_edit`, `themes_list_matches_the_builtin_themes_and_needs_a_session`. Số của controller: 9 passed, 112 đến 115 giây. Nếu test nào thất bại vì `RAW_DECODE_LIMIT` hoặc hết bộ nhớ: kiểm bộ nhớ ảo trống, ghi con số và báo BLOCKED; không chạy lại nhiều lần để "cho qua". **Không in thông điệp panic nếu chứa tên tệp.**
- [ ] **Bước 5: Báo cáo** (băm, ba lệnh, số test mỗi binary, có warning hay không, bộ nhớ ảo trống trước từng bước).

### Task 2: chạy thật (máy chủ, 10 ảnh RAW, hồi quy d5a và d5b)

**Giao diện:** Consumes: Task 1. Produces: số đo tiêu chí 11.

- [ ] **Bước 1:** Chép `tools/api/run_e2e_ingest.ps1` và `tools/api/e2e_autoedit.py` từ `$PROBE` sang dự án; kiểm giống từng byte; đặt `LastWriteTime`.
- [ ] **Bước 2: Chạy trình điều phối** (nền, khoảng 6 đến 12 phút; kiểm bộ nhớ ảo trống ≥ 4 GB trước; đặt khối môi trường ngay trong lệnh): `powershell -NoProfile -File tools\api\run_e2e_ingest.ps1` (cấu hình mặc định, 2 job; **không** truyền `-Jobs`). Nó tự build, dựng danh sách 10 RAW, tạo quản trị thử bằng `e2e_admin`, chạy máy chủ thật ở cổng 18082 (cần mô hình ở `models`), chạy ba script (`e2e_ingest.py`, `e2e_auth.py`, `e2e_autoedit.py`), rồi dừng máy chủ. Kết quả ở `target\review\g1d5b\e2e\`. **Đọc `steps.txt` và các tệp kết quả bằng Python `encoding="utf-8-sig"`.** Kỳ vọng: `steps.txt` có `build exit 0`, `server up: True`, `ingest e2e exit 0`, `auth e2e exit 0`, `autoedit e2e exit 0`, `server stopped: True`, `edp-raw-cli running: 0`, **`RC 0`**; `e2e-result.log` dòng cuối **`22/22 bước đạt`**; `auth-stdout.log` **24 dòng `PASS`**, 0 `FAIL`; `autoedit-result.log` dòng cuối **`22/22 bước đạt`**, 0 `FAIL`, có dòng "số chủ đề đã dùng: 5". Số của controller (2026-11-15, bộ nhớ ảo trống ≥ 8 GB, chạy hai lần như nhau): ingest 22/22 (10 ảnh `ready` trong 69 giây, ingest 2898 đến 20753 ms, trung vị 14092), auth 24/24, **autoedit 22/22**: 0 lần thử lại cả ingest lẫn auto-edit, 10 ảnh xong auto-edit trong 152 giây, mỗi job **5893 đến 24339 ms (trung vị 17505)**, giải mã 1877 đến 18496 ms, **bộ nhớ đỉnh lớn nhất 1375 MiB**, luật đã áp 0 đến 4 mỗi ảnh. **Trình điều phối ghi `RC 0` chỉ khi cả ba script có tệp kết quả và thoát 0**; nếu thiếu tệp kết quả sẽ ghi mã 97: báo BLOCKED, không coi là đạt. Nếu một bước `FAIL`: ghi tên bước (không có tên tệp), bộ nhớ ảo trống và `RAW_DECODE_LIMIT` nếu có (điểm lệch 2), báo BLOCKED; chạy lại tối đa một lần.
- [ ] **Bước 3: Kiểm log máy chủ:** trong `server.out` đếm dòng chứa `mat-khau`, `argon2`, `edp_session`, `sai-mat` (kỳ vọng **0**) và dòng chứa `.nef`, `.arw`, `.cr2`, `.cr3` không phân biệt hoa thường (kỳ vọng **0**). Số của controller: 712 dòng, 0 và 0.
- [ ] **Bước 4: Báo cáo** (lệnh, mã thoát, `22/22`, `24 PASS`, `22/22`, số liệu auto-edit, số dòng log, bộ nhớ ảo trống; không tên tệp RAW).

### Task 3: toàn workspace, wasm, giấy phép

**Giao diện:** Consumes: Task 1, 2. Produces: số đo tiêu chí 12.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB). `cargo test --workspace -j 2 -- --test-threads=1` (nền; khoảng 55 phút; **nạp đủ khối môi trường trong chính lệnh nền**), ghi vào `target\review\g1d5c\workspace_test.log` (dùng `| Out-File -Encoding utf8`). Nếu biên dịch `edp-api` báo `rustc-LLVM ERROR: out of memory`: chạy `cargo test -j 1 -p edp-api --no-run` trước rồi chạy lại lệnh workspace. Kỳ vọng: mọi binary `ok`, 0 `FAILED`; ghi **tổng số test** (cộng các dòng `test result: ok. N passed`): kỳ vọng **406** = 397 của GĐ1d5b + 9 của `edp-api --test autoedit`; ghi số thật và lý do nếu khác. Ghi số warning của crate dự án (kỳ vọng 0, không tính shim C++ của `edp-raw`).
- [ ] **Bước 2: wasm:** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`; ghi kích thước `.wasm` (GĐ1d5b: 1827930 byte; kỳ vọng không đổi) và `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String "edp-api|sqlx|axum|tokio|hyper|multer|tract"`: kỳ vọng **không có dòng nào**.
- [ ] **Bước 3: giấy phép:** `cargo metadata --format-version 1 --locked` (chuyển hướng stdout sang tệp JSON ở `target\review\g1d5c\meta.json`) rồi tóm tắt bằng script tạm `target\review\g1d5c\lic.py` (Write; không nằm trong dự án; đọc JSON bằng Python, in ra tệp `.log` rồi đọc lại) các giá trị `license` của mọi gói trong cây phụ thuộc thường (không dev) của `edp-api`: số gói theo chuỗi giấy phép và liệt kê gói nào **không** chứa `MIT`, `Apache`, `BSD`, `ISC`, `Unicode`, `Zlib`, `Unlicense`, `CC0`, `0BSD` hoặc `IJG`. Kỳ vọng: danh sách ngoại lệ chỉ gồm các crate nội bộ của dự án (`UNLICENSED`: `edp-api` và các `edp-*`), **không có gói bên thứ ba**; ghi số gói thật (GĐ1d5b: 282 nút) và giấy phép của các gói mới so với GĐ1d5b (đặc biệt cây `tract`).
- [ ] **Bước 4: Kiểm baseline không đổi** (băm `docs/brd/brd.md`, `docs/srs/srs.md`, `docs/diagrams/diagrams.md` so với `*-v0.10.md`: phải giống) và **báo cáo.**

### Task 4 (controller): tài liệu

Controller cập nhật `docs/api/openapi.yaml` (auto-edit 202, `themes`, `recipe` và `recipe/history`, `recipe/restore`, schema, mã lỗi), `docs/data/data-model.md` (bảng `recipe_revision`, nhãn, revision 0), `docs/ops/deployment.md` (`EDP_MAX_DECODE_JOBS`, `EDP_MODEL_DIR`), `docs/architecture/architecture.md`, `docs/security/security-privacy.md`, rồi viết `docs/gd1/GD1d5c-results.md` và `GD1d5c.json` (mẫu `docs/gd1/GD1d5b-results.md`, `GD1d5b.json`).

### Task 5 (controller): đóng

Cập nhật `CLAUDE.md` (hàng bảng spec và đoạn trạng thái) và memory; nêu cho chủ dự án các việc còn mở (chủ đề cá nhân và quản trị chủ đề, d5d xuất, HTTPS, giao diện, kiểm GPU ở `/readyz`).
