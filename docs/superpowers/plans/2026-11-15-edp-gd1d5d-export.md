# GĐ1d5d — Xuất file, tải về, xuất cả lô và kiểm GPU: kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. **Mã đã được controller viết, chạy và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d5d`** (bản sao của dự án sau GĐ1d5c, không kèm `target` và ảnh mẫu; `spikes` là junction tới `E:\Project\EDP\spikes`). Nhiệm vụ của bạn ở các task mã là **chép đúng tệp từ `$PROBE` sang dự án, kiểm giống từng byte, chạy lệnh kiểm và báo số thật**, không tự viết lại mã.

**Mục tiêu:** `edp-api` nhận yêu cầu xuất một hoặc nhiều ảnh (JPEG, PNG-8, PNG-16, WebP, TIFF 16-bit; 5 không gian màu; `max_long_edge`, `quality`, `.cube` kèm ảnh nền), chạy job `export` bằng tiến trình con `edp-auto render` trên GPU, đóng gói ZIP khi cần, cho tải bằng cookie phiên, xóa tệp quá 7 ngày, xóa gói khi xóa ảnh, và báo GPU ở `/readyz`.

**Kiến trúc:** `edp-raw::run_supervised` (Job Object, hủy, hết giờ, kill cả cây); `edp-auto` thêm lệnh con `render` (Recipe có sẵn, mặt nạ tính lại với `--mask-ev`) và `probe`; migration `0004` (`recipe_revision.mask_ev`, `export`, `export_item`); `store_exports.rs`, `export.rs`, `exports.rs`, `gpu.rs`; `queue.rs` thêm job `export` (giới hạn `EDP_MAX_GPU_JOBS`, đóng gói, sổ cờ hủy theo `job_id`); `tasks.rs` dọn gói quá hạn.

**Công nghệ:** như d5a đến d5c; thêm `zip` =9.5.1 (MIT, `default-features = false`) và `tokio-stream` =0.1.19 vào `edp-api`.

**Spec:** `docs/superpowers/specs/2026-11-15-edp-gd1d5d-export-design.md` (đã duyệt 2026-11-15; **mục 9 và 10 là các điều chỉnh sau thăm dò và thắng khi mâu thuẫn**). Đọc toàn bộ.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)** hoặc `Copy-Item`; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.sql`, `.py`, `.ps1`, `.md` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF. **Không dùng heredoc của bash để ghi tệp có dấu `\`.**
- **Sau mỗi `Copy-Item` phải đặt `LastWriteTime` của tệp đích về thời điểm hiện tại** (`(Get-Item <đích>).LastWriteTime = Get-Date`): `Copy-Item` giữ giờ sửa của nguồn nên cargo có thể dùng cache cũ.
- Mỗi phiên PowerShell trước khi chạy `cargo`: khối môi trường ở mục "Khối môi trường". **Lệnh chạy nền (`run_in_background`) không tự nạp môi trường: đặt khối môi trường ngay trong lệnh đó.** Dùng `-j 1` cho cargo khi build `edp-api` và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn. Stderr của cargo trong PowerShell 5.1 hiện `NativeCommandError`: chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`.
- **Bộ nhớ (quan trọng):** máy này có lúc thiếu bộ nhớ ảo vì ứng dụng khác của chủ dự án. Trước mỗi bước build hoặc test nặng chạy `"{0:N1} GB" -f ((Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB)`. **Nếu dưới 4 GB: dừng và báo BLOCKED kèm con số; không đóng hay kết thúc tiến trình của người khác.** Lỗi `rustc-LLVM ERROR: out of memory` thì chạy lại với `-j 1`; vẫn lỗi thì BLOCKED. **Không build bản release của `edp-api` hay `tract`**: `edp-api` chỉ dev profile; **bản release chỉ cho `edp-auto` và `edp-raw-cli`** (đã build được ở GĐ2e).
- **Build lâu**: chạy lệnh nền và đợi thông báo hoàn tất; không chạy lại khi chưa thấy nó kết thúc. **Không chạy hai lệnh cargo cùng lúc.**
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu có thể chứa người; chỉ chạy script và đọc số. **Tên tệp RAW (kể cả trong đầu ra của test và log) không được ghi vào báo cáo hay tài liệu**; chỉ dùng mã `xNN` hoặc số thứ tự. Test `export` thật và `edp-auto` in dòng `[1/1] <tên>: ok` có tên tệp RAW: **không chép dòng đó vào báo cáo**.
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
$env:EDP_AUTO_CLI="E:\Project\EDP\target\release\edp-auto.exe"
$env:EDP_E2E_MAPPING="E:\Project\EDP\target\review\g2d\ext\mapping.csv"
Set-Location E:\Project\EDP
$PROBE = "E:\tools\probe\gd1d5d"
```

Mô hình mặt nạ ở `E:\Project\EDP\models\selfie_multiclass_256x256.onnx`. **`EDP_AUTO_CLI` phải là bản release vừa build ở Task 1** (test `real_*` và trình điều phối chạy thật dùng nó).

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 4 và kết quả chép vào)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Không HTTPS | chủ dự án chốt (d5a) | chỉ chạy trong máy đến khi có HTTPS ở d6 |
| 2 | Tải bằng cookie phiên, không URL ký (đổi so với `openapi.yaml`, `architecture.md`, `security-privacy.md` T3 cũ; bỏ `EDP_URL_SIGNING_KEY`) | quyết định 3 của chủ dự án | chỉ chủ gói đang đăng nhập tải được |
| 3 | Xóa một ảnh xóa cả gói chứa nó (kể cả các ảnh khác trong gói) | FR-032: ZIP có thể chứa ảnh đó | mất công xuất lại |
| 4 | Mặt nạ lớp vùng tính lại khi xuất bằng `mask_ev` của revision; Recipe `manual` không đổi `mask_ev` (vẫn từ EV chuẩn hóa của lần auto-edit gần nhất); Recipe chưa từng qua auto-edit dùng `base.exposure` | spec mục 9 điểm 1; đo thật: dùng `base.exposure` làm 22% điểm ảnh khác `edp-auto` | JPEG, TIFF, `.cube`, ảnh nền giống từng byte `edp-auto` với Recipe `auto` |
| 5 | Một job xuất chiếm một chỗ giải mã và một chỗ GPU (`EDP_MAX_GPU_JOBS` mặc định 1); tham số đề xuất của trợ lý chưa hiệu chuẩn: tối đa 100 ảnh một gói, timeout 900 giây, bộ nhớ 12 GiB, thăm dò GPU mỗi 300 giây, tên ZIP | spec mục 4.3, 6 | |
| 6 | Máy thiếu bộ nhớ ảo thì giải mã (cả khi xuất) có thể `RAW_DECODE_LIMIT` (điểm lệch 8 của d5b); xuất thêm khoảng 2,8 GiB đỉnh của tiến trình `edp-auto` | spec mục 6 điểm 6 | hạ `EDP_MAX_DECODE_JOBS` về 1 |
| 7 | VRAM 4 GB: ảnh rất lớn có thể `EXPORT_OOM`; `edp-auto` chưa tự giảm tile | spec mục 6 điểm 7 | báo lỗi, người dùng giảm kích thước |
| 8 | ZIP64 (tệp từ 4 GiB) chưa được thử; chỉ nén kiểu `Stored` | spec mục 9 điểm 5 | |
| 9 | Linear DNG, DNG kèm XMP, chế độ xấp xỉ (d3, d4) từ chối `EXPORT_FORMAT_UNSUPPORTED`; không chọn revision cũ; không có auto-edit hàng loạt (`/v1/batches`) | phạm vi | |
| 10 | Không kiểm tải, không pentest, không thử từ máy khác | | |
| 11 | Thiếu GPU: `/readyz` 503 và xuất 503 `GPU_UNAVAILABLE`, ingest và auto-edit vẫn chạy | quyết định 4(b) của chủ dự án | |
| 12 | Test mới cần RAW thật, mô hình thật, `EDP_RAW_CLI`, `EDP_AUTO_CLI` (bản release) và GPU NVIDIA (nhóm `real_`); thiếu thì HỎNG; test `export` mất khoảng 80 giây | spec mục 6 điểm 11 | |
| 13 | `serve` thoát mã 2 nếu không thấy `EDP_AUTO_CLI` (sau khi nạp mô hình) | spec mục 9 điểm 4 | |
| 14 | `edp-api` vẫn chỉ dev profile (`tract`); bản release chỉ `edp-auto` và `edp-raw-cli` | | |

## Cấu trúc tệp (mọi tệp có bản đã kiểm chứng ở `$PROBE`, cùng đường dẫn tương đối; tổng 27 tệp: 25 mã và test, 2 công cụ)

Sửa (đã có trong dự án, ghi đè bằng bản của `$PROBE`):
- `crates/edp-raw/src/{isolated.rs, lib.rs}`
- `crates/edp-auto/src/{lib.rs, main.rs, session.rs}`
- `crates/edp-api/Cargo.toml`
- `crates/edp-api/src/{config.rs, images.rs, lib.rs, main.rs, queue.rs, recipes.rs, routes.rs, storage.rs, store.rs, store_images.rs, tasks.rs}`
- `tools/api/run_e2e_ingest.ps1` (nay chạy bốn luồng)

Mới:
- `crates/edp-raw/tests/supervised.rs`
- `crates/edp-auto/src/render.rs`
- `crates/edp-api/migrations/0004_exports.sql`
- `crates/edp-api/src/{export.rs, exports.rs, gpu.rs, store_exports.rs}`
- `crates/edp-api/tests/export.rs`
- `tools/api/e2e_export.py`

Không sửa: `Cargo.toml` gốc, các test cũ của `edp-api` (`api.rs`, `ingest.rs`, `autoedit.rs`) và `edp-auto` (`tests/*`), `tools/api/{e2e_ingest.py, e2e_autoedit.py, e2e_files.py, e2e_auth.py}`. Tài liệu (Task 5, controller): `docs/gd1/GD1d5d-results.md`, `GD1d5d.json`, cập nhật `docs/api/openapi.yaml`, `docs/data/data-model.md`, `docs/ops/deployment.md`, `docs/architecture/architecture.md`, `docs/security/security-privacy.md`, `docs/specs/export-spec.md`.

## Tiêu chí (spec mục 5) và task phụ trách

| # | Tiêu chí | Task |
|---|---|---|
| 1 | Xuất từ Recipe `auto` lưu giống từng byte với `edp-auto` (JPEG, TIFF 16-bit, `.cube`, ảnh nền; có lớp vùng) | 1, 2 |
| 2 | Xuất từ Recipe `manual` đúng bản đã lưu | 2 |
| 3 | Định dạng, không gian màu, ICC, không GPS, tổ hợp sai bị từ chối | 2, 3 |
| 4 | `max_long_edge`, `quality`, `.cube` + ảnh nền | 1, 2, 3 |
| 5 | Lô 10 ảnh JPEG → ZIP đúng tên; một ảnh không ZIP; có `.cube` thì ZIP | 2, 3 |
| 6 | Lô có ảnh lỗi (`partial`), mọi ảnh lỗi (`failed`), từ chối cả yêu cầu, hết giờ | 2 |
| 7 | Hết hạn: 410, dọn tệp, `expired`, cho xuất lại | 2 |
| 8 | Cô lập giữa người dùng; không URL ký | 2, 3 |
| 9 | Xóa ảnh có gói (kể cả đang chạy) | 2 |
| 10 | `EDP_MAX_GPU_JOBS` và `EDP_MAX_DECODE_JOBS`; export không chặn job khác | 2 |
| 11 | Khởi động lại giữa chừng | 2 |
| 12 | GPU: `probe`, `serve` thiếu `EDP_AUTO_CLI` thoát 2, `/readyz` 503 khi thiếu GPU | 1, 2, 3 |
| 13 | Chạy thật 10 ảnh RAW; hồi quy d5a, d5b, d5c | 3 |
| 14 | `cargo test --workspace`; wasm không đổi; cây `edp-wasm`; giấy phép; `run_supervised` | 1, 4 |
| 15 | Tài liệu | 5, 6 |

### Task 1: `edp-raw::run_supervised` và `edp-auto render` / `probe`

**Giao diện:** Produces: `edp_raw::{run_supervised, Supervised, SupervisedError}`; `edp_auto::{parse_render_args, run_render, run_probe, resolve_raw_cli, RenderCli, RENDER_USAGE}`; lệnh `edp-auto probe` và `edp-auto render <raw> --recipe <tệp> --out <thư mục> --format <f> [--space ...] [--max-long-edge N] [--mask-ev X] [--jpeg-quality N] [--webp-quality N] [--cube [--cube-size N]] [--models <thư mục>] ...`; tệp đầu ra `out.<đuôi>`, `out.cube`, `out.base.tif`, `report.json`.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB). Chép **7 tệp** (`crates/edp-raw/src/isolated.rs`, `crates/edp-raw/src/lib.rs`, `crates/edp-raw/tests/supervised.rs`, `crates/edp-auto/src/lib.rs`, `crates/edp-auto/src/main.rs`, `crates/edp-auto/src/session.rs`, `crates/edp-auto/src/render.rs`) từ `$PROBE` sang dự án, tạo thư mục đích nếu thiếu; kiểm giống từng byte bằng `Get-FileHash` (SHA-256); đặt `LastWriteTime` về bây giờ. Ghi băm vào báo cáo.
- [ ] **Bước 2: Test `edp-raw`** (nền, khoảng 1 đến 3 phút): `cargo test -j 1 -p edp-raw --test supervised --test cancel -- --test-threads=1`. Kỳ vọng: **`supervised` `5 passed`** (`captures_stdout_stderr_and_exit_status`, `success_has_zero_status`, `timeout_kills_the_child`, `cancel_flag_kills_the_child`, `missing_program_is_an_io_error`; hai test hết giờ và hủy mỗi cái dưới 2 giây: nếu mất khoảng 29 giây nghĩa là kill chưa giết cả cây, báo BLOCKED) và **`cancel` `3 passed`**, không `warning` của crate dự án (cảnh báo `strncpy` của shim C++ `edp-raw` là có sẵn, không tính).
- [ ] **Bước 3: Test `edp-auto` (không hồi quy)** (nền, khoảng 2 đến 4 phút; cần GPU, `EDP_RAW_SAMPLES`, `EDP_RAW_CLI`): `cargo test -j 1 -p edp-auto -- --test-threads=1`. Kỳ vọng: **24 passed** (`cli` 5, `cube` 3, `discover` 2, `options` 5, `planned` 2, `report` 3, `session` 4; `session` khoảng 110 giây), 0 `FAILED`.
- [ ] **Bước 4: Build release** (nền; `edp-auto` khoảng 1 đến 10 phút): `cargo build -j 1 --release -p edp-auto` rồi `cargo build -j 1 --release -p edp-raw --bin edp-raw-cli`. Kỳ vọng: `Finished`; sinh `target\release\edp-auto.exe` và `target\release\edp-raw-cli.exe`. **Đây là bản `EDP_AUTO_CLI` dùng ở các task sau.**
- [ ] **Bước 5: Kiểm lệnh thật** (`edp-auto render` trên GPU; mỗi lần khoảng 20 đến 30 giây). Tạo thư mục `target\review\g1d5d\cli`, chép `spikes\samples\DSC_0995.NEF` thành `target\review\g1d5d\cli\a.nef` (tên ASCII để không lộ tên mẫu trong đầu ra). Rồi (từ `E:\Project\EDP`, sau khối môi trường):
  1. `.\target\release\edp-auto.exe probe`: kỳ vọng **mã thoát 0** và một dòng JSON `{"adapter":"NVIDIA GeForce RTX 3050 Laptop GPU","backend":"Vulkan","ok":true}` (tên adapter có thể khác nhưng chứa `NVIDIA`).
  2. `.\target\release\edp-auto.exe target\review\g1d5d\cli\a.nef --theme neutral-muse --format jpeg,tiff16 --cube --no-preview --models models --out target\review\g1d5d\cli\auto`: kỳ vọng `[1/1] a: ok`, mã thoát 0; sinh `a.neutral-muse.{jpg,tif,cube,base.tif,recipe.json,report.json}`.
  3. Đọc EV chuẩn hóa: `$ev = ([double](Get-Content target\review\g1d5d\cli\auto\a.neutral-muse.report.json -Raw | ConvertFrom-Json).analysis.exposure_ev).ToString('R',[cultureinfo]::InvariantCulture)` (số của controller: `2`; phải ép `[double]` vì PowerShell 5.1 đọc số JSON nguyên thành `Decimal`; nếu `$ev` rỗng thì `--mask-ev` nuốt `--models` và lệnh thoát 64). Chạy lệnh `edp-auto.exe` trực tiếp cần PATH của `. E:\tools\edp-env.ps1` (thiếu thì thoát `-1073741515`, DLL LibRaw không thấy).
  4. `.\target\release\edp-auto.exe render target\review\g1d5d\cli\a.nef --recipe target\review\g1d5d\cli\auto\a.neutral-muse.recipe.json --out target\review\g1d5d\cli\r-jpeg --format jpeg --mask-ev $ev --models models` rồi cùng lệnh với `--format tiff16 --cube` và `--out ...\r-tiff`. Kỳ vọng: mã thoát 0 cả hai; `report.json` có `"status": "ok"`, `"masks_computed": true`, `layers` gồm `auto-skin`, `auto-background`.
  5. So SHA-256 (`Get-FileHash`, không dùng `Get-History`/alias `H`): `auto\a.neutral-muse.jpg` với `r-jpeg\out.jpg`; `auto\a.neutral-muse.tif` với `r-tiff\out.tif`; `.cube` với `out.cube`; `.base.tif` với `out.base.tif`. Kỳ vọng: **cả bốn cặp giống từng byte** (số của controller: 4/4 giống, hai ảnh). Chạy lại bước 4 **không** có `--mask-ev` cho JPEG: kỳ vọng **khác** `a.neutral-muse.jpg` (đo của controller: khoảng 22% điểm ảnh khác): đây là bằng chứng vì sao cần `--mask-ev` (điểm lệch 4).
  6. Lỗi có cấu trúc: (a) `--format jpeg --space prophoto`: mã thoát **64**, in "không gian màu không hợp lệ cho định dạng"; (b) tệp Recipe có `{"version":1,"base":{"exposure":99}}`: mã thoát **1**, `report.json` có `"status": "failed"` và `error.code` `EXPORT_RECIPE_INVALID`; (c) `--models` trỏ thư mục không có mô hình, Recipe có lớp (dùng `a.neutral-muse.recipe.json`): mã thoát **2**, `error.code` `MODEL_UNAVAILABLE`; (d) `--max-long-edge 1600 --format webp --space display-p3`: `report.json` `width` 1600, mã thoát 0.
- [ ] **Bước 6: Báo cáo** (băm, các lệnh, số test mỗi binary, thời gian hai test hết giờ và hủy, kết quả 4 cặp băm, các mã thoát, warning, bộ nhớ ảo trống trước từng bước; **không** có tên tệp RAW).

### Task 2: `edp-api` (mã và test)

**Giao diện:** Consumes: Task 1 (`edp-auto.exe` release, `run_supervised`). Produces: `edp_api::{export, exports, gpu, store_exports}`, migration `0004`, `Config.{auto_cli, max_gpu_jobs, export_ttl_seconds, export_timeout_seconds, export_mem_limit_bytes}`, `AppState.{gpu_state, set_gpu}`, `Store::{claim_job_capped, start_export, finish_export_item, try_begin_pack, finish_pack, recover_exports, get_export, list_exports, export_items, expired_exports, mark_expired, exports_of_image, export_job_ids, delete_export}`, `store_images::RevisionRow.mask_ev`, `put_revision(..., mask_ev, now)`, `queue::{maybe_pack, cancel_and_wait}`, `tasks::sweep_exports`, `storage::{export_dir, export_item_dir, export_zip_path, export_stem, unique_stems}`; API `POST|GET /v1/exports`, `GET /v1/exports/{id}`, `GET /v1/exports/{id}/download`; `/readyz` có `gpu`.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB). Chép **18 tệp**: `crates/edp-api/Cargo.toml`; 11 tệp sửa ở `crates/edp-api/src` (`config.rs`, `images.rs`, `lib.rs`, `main.rs`, `queue.rs`, `recipes.rs`, `routes.rs`, `storage.rs`, `store.rs`, `store_images.rs`, `tasks.rs`); 4 tệp mới ở `src` (`export.rs`, `exports.rs`, `gpu.rs`, `store_exports.rs`); `migrations/0004_exports.sql`; `tests/export.rs`; từ `$PROBE` sang dự án; kiểm giống từng byte (SHA-256); đặt `LastWriteTime`. **Không chép `Cargo.lock`** (cargo tự thêm `zip` và `tokio-stream`; cần mạng hoặc đã có trong `E:\tools\cargo\registry`: nếu cargo báo không tải được gói, báo BLOCKED).
- [ ] **Bước 2: Build và test thuần** (nền; lần đầu 5 đến 20 phút): `cargo test -j 1 -p edp-api --lib --test api -- --test-threads=1`. Kỳ vọng: **lib `7 passed`** (5 cũ và 2 mới `export_stems_are_clean_and_unique`, `export_paths_stay_inside_the_data_dir`), **`api` `21 passed`**, không `warning`.
- [ ] **Bước 3: Hồi quy d5b và d5c** (nền; ingest khoảng 1 phút, autoedit khoảng 2 phút): `cargo test -j 1 -p edp-api --test ingest --test autoedit -- --test-threads=1`. Kỳ vọng: **`ingest` `12 passed`** và **`autoedit` `9 passed`**.
- [ ] **Bước 4: Test xuất, nhóm giả lập** (nền, không cần GPU hay RAW; khoảng 15 giây): `cargo test -j 1 -p edp-api --test export -- --test-threads=1 --skip real_`. Kỳ vọng: **`12 passed`**: `a_slow_render_times_out_with_a_code`, `an_export_whose_items_are_all_done_is_packed_after_a_restart`, `at_most_max_gpu_jobs_export_at_the_same_time`, `deleting_an_image_removes_exports_containing_it_even_while_running`, `expired_exports_cannot_be_downloaded_and_the_sweep_removes_the_files`, `export_jobs_respect_the_gpu_cap_and_do_not_block_other_jobs`, `partial_and_failed_exports_report_each_image_without_leaking_paths`, `requests_are_validated_and_gated`, `running_export_jobs_and_unpacked_exports_finish_after_a_restart`, `serve_exits_2_without_edp_auto_and_config_defaults`, `single_batch_zip_names_download_and_isolation`, `the_gpu_probe_reports_the_fake_adapter_and_a_missing_tool_as_unavailable`. **Chạy lệnh này 3 lần liên tiếp**: kỳ vọng cả 3 lần 12 passed (controller đã thấy chập chờn ở các bản đầu và đã sửa; nếu còn thấy lỗi, ghi tên test và thông điệp, báo BLOCKED, **đừng chạy lại cho đến khi qua**). Nếu lỗi `out of memory` (SQLite hoặc tiến trình): kiểm bộ nhớ ảo, ghi con số, BLOCKED.
- [ ] **Bước 5: Test xuất, nhóm thật** (nền; cần GPU NVIDIA, `EDP_RAW_SAMPLES`, `EDP_RAW_CLI`, `EDP_AUTO_CLI` là bản release của Task 1, mô hình; khoảng 70 giây): `cargo test -j 1 -p edp-api --test export -- --test-threads=1 real_`. Kỳ vọng: **`2 passed`**: `real_gpu_probe_finds_the_nvidia_adapter` và `real_export_equals_edp_auto_for_the_saved_auto_recipe_and_follows_manual_edits` (xuất qua API từ Recipe `auto` lưu cho JPEG, TIFF 16-bit, `.cube` và ảnh nền **giống từng byte** với `edp-auto`; xuất lại sau khi chỉnh tay `tone.contrast` và thu nhỏ `max_long_edge` 1200 đúng). Số của controller: 66 giây. **Không chép dòng `[1/1] <tên>: ok` do `edp-auto` in vào báo cáo.**
- [ ] **Bước 6: Báo cáo** (băm, các lệnh, số test mỗi binary, 3 lần chạy nhóm giả lập, warning, bộ nhớ ảo trống trước từng bước).

### Task 3: chạy thật (máy chủ, 10 ảnh RAW, hồi quy d5a, d5b, d5c)

**Giao diện:** Consumes: Task 1, 2. Produces: số đo tiêu chí 13.

- [ ] **Bước 1:** Chép `tools/api/run_e2e_ingest.ps1` và `tools/api/e2e_export.py` từ `$PROBE` sang dự án; kiểm giống từng byte; đặt `LastWriteTime`.
- [ ] **Bước 2: Chạy trình điều phối** (nền, khoảng 8 đến 14 phút; kiểm bộ nhớ ảo trống ≥ 4 GB trước; đặt khối môi trường ngay trong lệnh): `powershell -NoProfile -File tools\api\run_e2e_ingest.ps1` (cấu hình mặc định, 2 job decode, 1 job GPU; **không** truyền `-Jobs`). Nó tự build, dựng danh sách 10 RAW, tạo quản trị thử bằng `e2e_admin`, chạy máy chủ thật ở cổng 18082 (cần mô hình ở `models`, `EDP_AUTO_CLI` bản release, GPU), chạy **bốn** script (`e2e_ingest.py`, `e2e_auth.py`, `e2e_autoedit.py`, `e2e_export.py`), rồi dừng máy chủ. Kết quả ở `target\review\g1d5b\e2e\`. **Đọc `steps.txt` và các tệp kết quả bằng Python `encoding="utf-8-sig"`.** Kỳ vọng: `steps.txt` có `build exit 0`, `server up: True`, `ingest e2e exit 0`, `auth e2e exit 0`, `autoedit e2e exit 0`, **`export e2e exit 0`**, `server stopped: True`, `edp-raw-cli running: 0`, **`RC 0`**; `e2e-result.log` dòng cuối `22/22 bước đạt`; `auth-stdout.log` 24 dòng `PASS`, 0 `FAIL`; `autoedit-result.log` dòng cuối `22/22 bước đạt`; **`export-result.log` dòng cuối `23/23 bước đạt`**, 0 `FAIL`, gồm dòng "readyz 200, GPU sẵn sàng", "lô 10 ảnh JPEG", "ZIP lô: 10 JPEG hợp lệ", "TIFF 16-bit ProPhoto kèm .cube", "WebP Display P3 thu nhỏ". **Trình điều phối ghi `RC 0` chỉ khi cả bốn script có tệp kết quả và thoát 0**; nếu thiếu tệp kết quả sẽ ghi mã 97: báo BLOCKED. Số của controller (2026-11-15, bộ nhớ ảo trống ≥ 5 GB): ingest 22/22; auth 24/24; autoedit 22/22 (mỗi job 5942 đến 25063 ms, trung vị 17754); **export 23/23**: xuất một ảnh JPEG nguyên độ phân giải **17 giây**, lô 10 ảnh JPEG **254 giây** (ZIP 68,2 MiB), lô 2 ảnh TIFF 16-bit ProPhoto kèm `.cube` **45 giây**, job xuất **10370 đến 40447 ms (trung vị 22768)**, giải mã 1896 đến 18669 ms, render 463 đến 15816 ms, **bộ nhớ đỉnh của tiến trình xuất lớn nhất 2824 MiB**. Nếu một bước `FAIL`: ghi tên bước (không có tên tệp), bộ nhớ ảo trống và `RAW_DECODE_LIMIT` hay `EXPORT_OOM` nếu có, báo BLOCKED; chạy lại tối đa một lần.
- [ ] **Bước 3: Kiểm log máy chủ:** trong `server.out` đếm dòng chứa `mat-khau`, `argon2`, `edp_session` ở dạng **giá trị** (kỳ vọng **0**: dòng ghi đường dẫn `/v1/auth/password` thì không tính vì là tên đường dẫn, không phải bí mật) và dòng chứa `.nef`, `.arw`, `.cr2`, `.cr3` không phân biệt hoa thường (kỳ vọng **0**). Số của controller: 1386 dòng, 0 bí mật, 0 đuôi RAW.
- [ ] **Bước 4: Báo cáo** (lệnh, mã thoát, `22/22`, `24 PASS`, `22/22`, `23/23`, số liệu thời gian và bộ nhớ, số dòng log, bộ nhớ ảo trống; không tên tệp RAW).

### Task 4: toàn workspace, wasm, giấy phép

**Giao diện:** Consumes: Task 1 đến 3. Produces: số đo tiêu chí 14.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB). `cargo test --workspace -j 2 -- --test-threads=1` (nền; khoảng 60 phút; **nạp đủ khối môi trường trong chính lệnh nền**), ghi vào `target\review\g1d5d\workspace_test.log` (dùng `| Out-File -Encoding utf8`). Nếu biên dịch `edp-api` báo `rustc-LLVM ERROR: out of memory`: chạy `cargo test -j 1 -p edp-api --no-run` trước rồi chạy lại lệnh workspace. Kỳ vọng: mọi binary `ok`, 0 `FAILED`; ghi **tổng số test** (cộng các dòng `test result: ok. N passed`): kỳ vọng **427** = 406 của GĐ1d5c + 2 (lib `edp-api`) + 14 (`export`) + 5 (`edp-raw --test supervised`); ghi số thật và lý do nếu khác. Ghi số warning của crate dự án (kỳ vọng 0, không tính shim C++ của `edp-raw`).
- [ ] **Bước 2: wasm:** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`; ghi kích thước `.wasm` (GĐ1d5c: 1827930 byte; kỳ vọng không đổi) và `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String "edp-api|edp-auto|sqlx|axum|tokio|hyper|multer|tract|zip"`: kỳ vọng **không có dòng nào**.
- [ ] **Bước 3: giấy phép:** `cargo metadata --format-version 1 --locked` (chuyển hướng stdout sang `target\review\g1d5d\meta.json`) rồi tóm tắt bằng script tạm `target\review\g1d5d\lic.py` (Write; không nằm trong dự án; in ra tệp `.log` rồi đọc lại) các giá trị `license` của mọi gói trong cây phụ thuộc thường (không dev) của `edp-api`: liệt kê gói **không** chứa `MIT`, `Apache`, `BSD`, `ISC`, `Unicode`, `Zlib`, `Unlicense`, `CC0`, `0BSD` hoặc `IJG`. Kỳ vọng: ngoại lệ chỉ gồm các crate nội bộ (`UNLICENSED`), **không có gói bên thứ ba**; ghi số gói (GĐ1d5c: 363) và giấy phép của gói mới (`zip` 9.5.1 và các gói kéo theo, `tokio-stream` 0.1.19).
- [ ] **Bước 4: Kiểm baseline không đổi** (băm `docs/brd/brd.md`, `docs/srs/srs.md`, `docs/diagrams/diagrams.md` so với `*-v0.10.md`: phải giống) và **báo cáo.**

### Task 5 (controller): tài liệu

Controller cập nhật `docs/api/openapi.yaml` (`POST|GET /v1/exports`, `GET /v1/exports/{id}`, `.../download`; bỏ `/v1/images/{id}/exports`, `/v1/exports/{id}/download` cũ có URL ký; `ExportRequest`, `readyz`, mã lỗi), `docs/data/data-model.md` (`recipe_revision.mask_ev`, bảng `export` và `export_item`, bố cục `users/<user>/exports/<id>/`, bỏ "URL có chữ ký"), `docs/ops/deployment.md` (`EDP_AUTO_CLI`, `EDP_MAX_GPU_JOBS`, `EDP_EXPORT_TTL_SECONDS`, `EDP_EXPORT_TIMEOUT_SECONDS`, `EDP_EXPORT_MEM_LIMIT_BYTES`; bỏ `EDP_URL_SIGNING_KEY`), `docs/architecture/architecture.md` (luồng 4.4, `edp-api` d5d), `docs/security/security-privacy.md` (T3 đổi sang cookie, tệp xuất), `docs/specs/export-spec.md` (cập nhật d5d), rồi viết `docs/gd1/GD1d5d-results.md` và `GD1d5d.json` (mẫu `GD1d5c-results.md`, `GD1d5c.json`).

### Task 6 (controller): đóng

Cập nhật `CLAUDE.md` (hàng bảng spec và đoạn trạng thái) và memory; nêu cho chủ dự án các việc còn mở (chủ đề cá nhân và quản trị chủ đề, lát quản trị, auto-edit hàng loạt `/v1/batches`, d3 Linear DNG, d4 DNG kèm XMP, HTTPS và giao diện d6, ZIP64, thử từ máy khác).
