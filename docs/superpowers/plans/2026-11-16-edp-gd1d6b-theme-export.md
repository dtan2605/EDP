# GĐ1d6b — Giao diện: chọn chủ đề, xem kết quả, xuất và tải: kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. **Mã đã được controller viết, chạy và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d6b`**; việc của bạn là chép đúng tệp, kiểm băm, chạy lệnh và báo số thật. Không tự viết hay sửa mã.

**Mục tiêu:** người dùng đi hết quy trình 4 bước cho một ảnh bằng giao diện: xem trước 5 chủ đề trên chính ảnh (máy chủ render CPU, không lưu), áp một chủ đề (auto-edit), xem kết quả lớn có Trước/Sau, xuất (một ảnh hoặc nhiều ảnh đã chọn) và tải về.

**Kiến trúc:** `edp-api` thêm `preview.rs` (lõi: đọc proxy, render bằng `edp_engine::reference::render_with_masks`, JPEG 85) và `previews.rs` (hai endpoint `GET /v1/images/{id}/preview` và `GET /v1/images/{id}/theme-preview/{theme_id}`, bộ nhớ đệm ở `images/<id>/cache/`, semaphore `EDP_MAX_PREVIEW_JOBS`); `web/` thêm ba màn hình (`/images/:id/theme`, `/images/:id/result`, `/export`), thanh quy trình có liên kết, liên kết Open và nút Export (N) ở Thư viện. Không đổi cơ sở dữ liệu, migration, schema Recipe, engine, shader, `Cargo.toml`, `package.json`.

**Công nghệ:** như d6a; **không thêm gói Rust hay npm nào**.

**Spec:** `docs/superpowers/specs/2026-11-16-edp-gd1d6b-theme-export-design.md` (đã duyệt 2026-11-16; mục 3 điểm 6 là quyết định sau spike). Đọc toàn bộ.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)** hoặc `Copy-Item`; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.ts`, `.tsx`, `.json`, `.css`, `.ps1`, `.md` (chèn BOM; CLAUDE.md quy tắc 8).
- **Sau mỗi `Copy-Item` phải đặt `LastWriteTime` của tệp đích về thời điểm hiện tại** (cargo và vite có thể dùng cache cũ). Hàm chép ở mục "Hàm chép và kiểm băm" đã làm việc này.
- Mỗi phiên PowerShell trước khi chạy `cargo` hoặc `npm`: khối môi trường ở mục "Khối môi trường". **Lệnh chạy nền (`run_in_background`) không tự nạp môi trường: đặt khối môi trường ngay trong lệnh đó.** Dùng `-j 1` cho `edp-api`.
- **Bộ nhớ (quan trọng):** máy này có lúc thiếu bộ nhớ ảo vì ứng dụng khác của chủ dự án. Trước mỗi bước build hoặc test nặng chạy `"{0:N1} GB" -f ((Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB)`. **Dưới 4 GB: dừng và báo controller** (không tự hạ tiêu chuẩn, không tự đóng ứng dụng của chủ dự án).
- **Tiến trình `edp-api.exe` đang chạy giữ tệp và chặn build** (cổng 18091 hoặc khác): nếu cargo báo `failed to remove file ...edp-api.exe: Access is denied`, **dừng và báo controller**; không tự dừng tiến trình.
- **Build lâu**: chạy lệnh nền và đợi thông báo hoàn tất; không chạy lại khi chưa thấy nó kết thúc. **Không chạy hai lệnh cargo cùng lúc.**
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu có thể chứa người; chỉ chạy script và đọc số. **Tên tệp RAW (kể cả trong đầu ra của test, log Playwright, thông điệp lỗi) không được ghi vào báo cáo hay tài liệu** (lỗi của Playwright có thể in tên thật khi một kiểm tra hỏng: không chép dòng đó). Playwright ghi ảnh chụp màn hình khi test hỏng: **không mở ảnh đó**.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** hoặc từ giá trị plan ghi rõ là "của controller".
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `docs/superpowers/specs/*`, và mọi tệp ngoài danh sách của task đang làm. `Cargo.lock` do cargo tự cập nhật (**không chép** `Cargo.lock`).
- **Không xóa đệ quy thư mục nào ngoài `web\dist`, `web\test-results` của dự án** và thư mục bạn tự tạo cho task.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.
- Log PowerShell 5.1 ghi bằng `*>` là UTF-16; đọc tệp kết quả của trình điều phối bằng Python `encoding="utf-8-sig"`. `Get-Content` tệp UTF-8 phải có `-Encoding UTF8`.

## Khối môi trường (chạy đầu mỗi phiên PowerShell, từ `E:\Project\EDP`)

```powershell
. E:\tools\edp-env.ps1
$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; $env:CARGO_INCREMENTAL="0"
$env:npm_config_cache="E:\tools\npm-cache"
$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"
$env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"
$env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"
$env:EDP_SKIN_REF="E:\Project\EDP\target\review\e2\skin"
$env:EDP_SUBJECT_REF="E:\Project\EDP\target\review\g2g\subject_reference.json"
$env:EDP_RAW_CLI="E:\Project\EDP\target\release\edp-raw-cli.exe"
$env:EDP_AUTO_CLI="E:\Project\EDP\target\release\edp-auto.exe"
$env:EDP_E2E_MAPPING="E:\Project\EDP\target\review\g2d\ext\mapping.csv"
$env:EDP_MODEL_DIR="E:\Project\EDP\models"
Set-Location E:\Project\EDP
$PROBE = "E:\tools\probe\gd1d6b"
```

`EDP_AUTO_CLI` và `EDP_RAW_CLI` là bản release đã build ở GĐ1d5d (`target\release`); nếu thiếu, **dừng và báo controller**.

## Hàm chép và kiểm băm

Bảng băm đầy đủ (SHA-256) của **35 tệp** ở `docs/superpowers/plans/2026-11-16-edp-gd1d6b-manifest.sha256` (mỗi dòng `<băm>  <đường dẫn tương đối>`; 7 tệp `crates/` và 28 tệp `web/`). Dán hai hàm này vào phiên:

```powershell
$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-16-edp-gd1d6b-manifest.sha256"
function Copy-Manifest([string]$Prefix) {   # chép các tệp trong bảng có đường dẫn bắt đầu bằng $Prefix từ $PROBE sang dự án, đặt LastWriteTime
  foreach ($l in Get-Content -Encoding UTF8 $MANIFEST) {
    $h, $p = $l -split '  ', 2
    if (-not $p.StartsWith($Prefix)) { continue }
    $dst = Join-Path "E:\Project\EDP" $p
    New-Item -ItemType Directory -Force (Split-Path $dst) | Out-Null
    Copy-Item (Join-Path $PROBE $p) $dst -Force
    (Get-Item $dst).LastWriteTime = Get-Date
  }
}
function Test-Manifest([string]$Prefix) {   # in số tệp khớp và số tệp khác của các dòng có đường dẫn bắt đầu bằng $Prefix
  $ok = 0; $bad = 0
  foreach ($l in Get-Content -Encoding UTF8 $MANIFEST) {
    $h, $p = $l -split '  ', 2
    if (-not $p.StartsWith($Prefix)) { continue }
    $f = Join-Path "E:\Project\EDP" $p
    if ((Test-Path $f) -and ((Get-FileHash $f -Algorithm SHA256).Hash.ToLower() -eq $h)) { $ok++ } else { $bad++; "KHAC: $p" }
  }
  "khop $ok, khac $bad"
}
```

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 3 và kết quả chép vào)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Xem trước chạy **đầy đủ Recipe, kể cả khử nhiễu**: 9,3 s ở 640 px và 37,4 s ở 1280 px mỗi lần render (trung vị 30 ca, build dev opt-level 1); bỏ khử nhiễu còn 0,8 s và 3,3 s và gần ảnh cuối hơn (lệch 1,13 đến 1,17 so với 1,64 đến 1,69 bậc 8-bit, 3 ảnh) | chủ dự án chọn "giữ đầy đủ Recipe, chấp nhận chậm" (2026-11-16) | giao diện có trạng thái chờ dài; có thể đổi sau mà không đổi API |
| 2 | Xem trước chủ đề là xấp xỉ: phân tích trên proxy 1800 px; lệch trung vị 0,02 bậc (tối đa 3,44), EV giống hệt ở 30/30 ca | spec mục 6 điểm 1 | ghi "Preview" trên giao diện |
| 3 | Bộ nhớ đệm xem trước không tính hạn mức, chưa dọn theo tuổi | spec mục 4.2 | có thể đầy ổ nếu rất nhiều ảnh |
| 4 | `EDP_MAX_PREVIEW_JOBS` mặc định 2 và kích thước 640, 1280 px là đề xuất của trợ lý | quy tắc 1 | chưa hiệu chuẩn |
| 5 | Mặc định xuất `jpeg` `srgb` là đề xuất của trợ lý (DEC-008 ưu tiên Affinity: `tiff16`) | quy tắc 1 | chủ dự án đổi được |
| 6 | Xuất cần GPU NVIDIA (503 `GPU_UNAVAILABLE` nếu thiếu); xem trước, chọn chủ đề, auto-edit không cần GPU | d5d | |
| 7 | Không HTTPS; màu và bản dịch tiếng Việt cho chuỗi mới là đề xuất của trợ lý; chưa trình đọc màn hình thật | như d6a | |
| 8 | e2e dùng 1 job giải mã (`EDP_MAX_DECODE_JOBS=1`), 2 ảnh RAW cho luồng d6b | bộ nhớ ảo có lúc dưới 4 GB | thời gian lâu hơn |
| 9 | Chưa kiểm tải, nhiều người cùng xem trước, hủy yêu cầu khi rời trang trong trình duyệt thật (chỉ test semaphore ở Rust) | ngoài phạm vi | |

## Cấu trúc tệp

**Rust (7 tệp):** `crates/edp-api/src/{preview,previews}.rs` (mới), `src/{config,lib,routes,storage}.rs` (sửa: `max_preview_jobs`, `pub mod`, `AppState.preview_sem`, hai route, `storage::cache_dir`), `tests/previews.rs` (mới, 9 test).

**Web (28 tệp):** mới: `src/api/{exports,jobs,previews,recipes,themes}.ts`, `src/lib/exportOptions.ts`, `src/state/{useImage,usePolled,useThemes}.ts`, `src/components/ThemeCard.tsx`, `src/screens/{ThemeScreen,ResultScreen,ExportScreen}.tsx`, `tests/{d6b.test.tsx,exportOptions.test.ts,usePolled.test.tsx}`, `e2e/d6b.spec.ts`; sửa: `src/App.tsx`, `src/api/errors.ts`, `src/components/{AppShell,ImageCard,WorkflowBar}.tsx`, `src/screens/LibraryScreen.tsx`, `src/i18n/{en,vi}.json`, `src/styles/components.css`, `tests/components.test.tsx`, `e2e/web.spec.ts`.

**Mã ném đi (controller tự chép, không phải việc của subagent):** `spikes/s9_preview/` (ba ví dụ đo và một script Python).

---

### Task 1: `edp-api` xem trước (Rust)

**Giao diện:** Produces: `edp_api::preview::{load_proxy, layer_masks, masks_for, render, jpeg, base_recipe, theme_result, JPEG_QUALITY, MIN_SIZE}`; `edp_api::previews::{image_preview, theme_preview}`; `Config.max_preview_jobs` (`EDP_MAX_PREVIEW_JOBS`, mặc định 2, ≥ 1); `AppState.preview_sem`; `storage::cache_dir`; `GET /v1/images/{id}/preview?size=&base=` (JPEG, mặc định 1280, `size` trong [64, 1800] nếu không 422 `PREVIEW_SIZE_INVALID`; 409 `NO_RECIPE` khi chưa có Recipe và không `base=1`; 409 `IMAGE_NOT_READY`; 404; 401), `GET /v1/images/{id}/theme-preview/{theme_id}?size=` (JPEG, mặc định 640; 404 `THEME_NOT_FOUND`; 503 `MODEL_UNAVAILABLE` khi chưa nạp mô hình); `ETag` theo khóa đệm, `If-None-Match` khớp thì 304.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB). Chạy `Copy-Manifest "crates/"` rồi `Test-Manifest "crates/"`. Kỳ vọng: **`khop 7, khac 0`**. Ghi băm vào báo cáo.
- [ ] **Bước 2: Test mới** (nền; lần đầu biên dịch lại `edp-api` khoảng 5 đến 25 phút): `cargo test -j 1 -p edp-api --test previews -- --test-threads=1`. Kỳ vọng: **`9 passed`** (`a_new_revision_changes_the_key_and_the_picture`, `at_most_max_preview_jobs_render_at_the_same_time`, `bad_sizes_unknown_and_foreign_images_and_unfinished_images_are_rejected`, `before_image_needs_no_recipe_and_the_saved_preview_does`, `config_default_and_validation_of_max_preview_jobs`, `deleting_the_image_removes_the_cache_and_isolated_users_do_not_share_it`, `the_saved_recipe_preview_is_a_jpeg_of_the_requested_size_and_is_cached`, `theme_preview_needs_the_mask_model`, `theme_preview_renders_every_theme_and_saves_nothing`; số của controller: khoảng 10 giây) và không `warning` của crate dự án.
- [ ] **Bước 3: Hồi quy `edp-api`** (nền): `cargo test -j 1 -p edp-api --lib --test api --test web -- --test-threads=1`. Kỳ vọng: lib **`7 passed`**, `api` **`21 passed`**, `web` **`6 passed`**.
- [ ] **Bước 4: Báo cáo** (băm, lệnh, số test mỗi binary, tên 9 test, warning, bộ nhớ ảo trống trước từng bước).

### Task 2: giao diện web (kiểm kiểu, Vitest, build, giấy phép, tương phản)

**Giao diện:** Consumes: không. Produces: `web/dist` (build), 82 test Vitest.

- [ ] **Bước 1:** Chạy `Copy-Manifest "web/"` rồi `Test-Manifest "web/"`. Kỳ vọng: **`khop 28, khac 0`**. Ghi băm. (`web\node_modules` đã có từ d6a; nếu thiếu thì chạy `Set-Location web; npm ci`.)
- [ ] **Bước 2: Kiểm kiểu, i18n, Vitest** (từ `web`): `npm run typecheck`, `npm run check:i18n`, `npm test`. Kỳ vọng: typecheck không lỗi; `check:i18n` báo cùng tập khóa (thoát 0; số của controller: 199 khóa); **Vitest `82 passed`** (9 tệp test; d6a: 48). **Chạy Vitest 3 lần liên tiếp**: cả 3 lần `82 passed`; nếu có lần hỏng, ghi lần nào, test nào và dừng báo controller.
- [ ] **Bước 3: Build:** `npm run build`. Kỳ vọng: thoát 0, có `web/dist/index.html`, `web/dist/assets/*.js`, `*.css`, `*.woff2`. Ghi kích thước từng loại (d6a: JS 298827 byte, CSS 13346 byte, phông 218512 byte).
- [ ] **Bước 4: Giấy phép và tương phản** (từ gốc dự án): `node tools\web\check_licenses.cjs` rồi `node tools\web\check_contrast.cjs`. Kỳ vọng: cả hai thoát 0; **runtime 11 gói** (như d6a), 4 gói dev MPL-2.0 như d6a; tương phản "tat ca cap dat" (không đổi màu).
- [ ] **Bước 5: Báo cáo** (băm, kết quả từng lệnh, 3 lần Vitest, kích thước build, giấy phép, tương phản, cảnh báo).

### Task 3: chạy thật trên máy chủ thật (Chrome và Edge)

**Giao diện:** Consumes: Task 1, 2. Produces: số đo tiêu chí 5 đến 9, 11, 12.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB; **dưới 3 GB dừng và báo controller**). Không có tiến trình `edp-api` nào đang chạy (`Get-Process edp-api`); nếu có, dừng và báo controller.
- [ ] **Bước 2: Chạy trình điều phối** (nền, khoảng 10 đến 20 phút; khối môi trường trong lệnh): `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 2`. Nó dựng web, `edp-api`, mở máy chủ thật ở cổng 18090 (`EDP_MAX_DECODE_JOBS=1`, `EDP_MAX_PREVIEW_JOBS` mặc định 2), chạy Playwright trên **Chrome và Edge** (10 test mỗi trình duyệt: 7 của d6a và 3 của d6b), rồi dừng máy chủ. Kết quả ở `target\review\g1d6a\e2e\` (`steps.txt`, `playwright.log`, `report.json`, `server.out`; **thư mục này dùng chung tên với d6a, bị xóa và tạo lại**). Đọc `steps.txt` bằng Python `encoding="utf-8-sig"`. Kỳ vọng: `steps.txt` có `server up: True`, `playwright exit 0`, `server stopped: True`, `edp-raw-cli running: 0`, `RC 0`; `playwright.log` cuối: **`20 passed`**.
- [ ] **Bước 3: Chi tiết:** đọc `report.json` bằng Python (`PYTHONIOENCODING=utf-8`) và ghi bảng: mỗi test (10) × trình duyệt (2): `passed`/`failed` và thời gian. Test d6b: (1) quy trình trọn vẹn với RAW thật: Thư viện → chọn chủ đề (5 bản xem trước thật, cạnh dài 640 px) → áp bằng bàn phím → kết quả (ảnh lớn 1280 px, Trước/Sau) → xuất JPEG và tải về (kiểm tệp là JPEG) → ảnh thứ hai chưa có chủ đề bị loại khỏi xuất kèm lý do → áp chủ đề → xuất cả hai thành ZIP (TIFF 16-bit, ProPhoto, `.cube`) kiểm ZIP; (2) trang xuất và kết quả với ảnh không tồn tại, tiếng Việt, axe; (3) bố cục 768, 1024, 1280 và 1440 px cho `/export`. Mỗi test chạy qua fixture `guard`: **0 yêu cầu mạng ra nguồn gốc khác, 0 vi phạm CSP, 0 lỗi JavaScript**, và axe 0 vi phạm `serious` hoặc `critical` ở Chọn chủ đề, Xem kết quả, Xuất, Xuất rỗng.
- [ ] **Bước 4: Kiểm log máy chủ** (`server.out`): đếm dòng chứa `mat-khau`, `argon2`, `edp_session=` ở dạng **giá trị** (kỳ vọng **0**) và dòng chứa `.nef`, `.arw`, `.cr2`, `.cr3` không phân biệt hoa thường (kỳ vọng **0**), `RAW_DECODE_LIMIT` (kỳ vọng 0), và đếm `status=` của các yêu cầu có `theme-preview` hoặc `/preview` (kỳ vọng: toàn `200`; số của controller: 24 dòng, tất cả `200`). **Không chép dòng log nào chứa tên tệp.**
- [ ] **Bước 5: Báo cáo** (lệnh, mã thoát, `20 passed`, bảng 20 dòng, số dòng log, bộ nhớ ảo trống trước bước; không tên tệp RAW).

### Task 4: hồi quy toàn workspace, wasm, API bốn luồng

**Giao diện:** Consumes: Task 1 đến 3. Produces: số đo tiêu chí 13.

- [ ] **Bước 1: Bốn luồng API cũ** (nền, khoảng 8 đến 14 phút; kiểm bộ nhớ ảo ≥ 4 GB; khối môi trường trong lệnh): `powershell -NoProfile -File tools\api\run_e2e_ingest.ps1` (mặc định). Kỳ vọng: `steps.txt` ở `target\review\g1d5b\e2e\` có `ingest e2e exit 0`, `auth e2e exit 0`, `autoedit e2e exit 0`, `export e2e exit 0`, `RC 0` (số của d6a: 22/22, 24/24, 22/22, 23/23; đọc dòng cuối từng tệp kết quả bằng Python `utf-8-sig`).
- [ ] **Bước 2: Toàn workspace** (nền; khoảng 60 phút; **nạp đủ khối môi trường trong chính lệnh nền**): `cargo test --workspace -j 2 -- --test-threads=1 | Out-File -Encoding utf8 target\review\g1d6b\workspace_test.log` (tạo thư mục trước). Nếu biên dịch `edp-api` báo `rustc-LLVM ERROR: out of memory`: chạy `cargo test -j 1 -p edp-api --no-run` trước rồi chạy lại. Kỳ vọng: mọi binary `ok`, 0 `FAILED`; ghi **tổng số test** (cộng các dòng `test result: ok. N passed`): kỳ vọng **442** = 433 của GĐ1d6a + 9 (`edp-api --test previews`); ghi số thật và lý do nếu khác. Ghi số warning của crate dự án (kỳ vọng 0). Đọc log bằng Python `encoding="utf-16"` hoặc kiểm BOM trước.
- [ ] **Bước 3: wasm:** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`; ghi kích thước `.wasm` (d6a: 1827930 byte; kỳ vọng không đổi) và `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String "edp-api|edp-auto|sqlx|axum|tokio|hyper|tower|multer|tract|zip"`: kỳ vọng **không có dòng nào**.
- [ ] **Bước 4: giấy phép Rust:** không thêm gói; xác nhận `Cargo.lock` không đổi số gói: số gói bên thứ ba bằng d6a (**368**, 0 ngoài nhóm thoáng) bằng cách chạy lại script tóm tắt giấy phép của d6a nếu còn (`target\review\g1d6a\lic.py` và `meta.json` từ `cargo metadata --format-version 1 --locked`); nếu thiếu script thì viết lại bằng công cụ Write (đếm gói không phải thành viên workspace và liệt kê gói không chứa `MIT`, `Apache`, `BSD`, `ISC`, `Unicode`, `Zlib`, `Unlicense`, `CC0`, `0BSD`, `IJG`).
- [ ] **Bước 5: Kiểm baseline không đổi** (băm `docs/brd/brd.md`, `docs/srs/srs.md`, `docs/diagrams/diagrams.md` so với `*-v0.10.md`: phải giống) và **báo cáo.**

### Task 5 (controller): tài liệu

Controller cập nhật `docs/api/openapi.yaml` (hai endpoint xem trước), `docs/ops/deployment.md` (`EDP_MAX_PREVIEW_JOBS`), `docs/architecture/architecture.md` (`preview.rs`, `previews.rs`, màn hình d6b), `docs/security/security-privacy.md` (bộ nhớ đệm xem trước), `docs/data/data-model.md` (thư mục `cache/`), `docs/ux/ui-ux.md` (2.2, 2.3 một phần, 2.4), `docs/spikes/S-9-results.md` (số đo spike), rồi viết `docs/gd1/GD1d6b-results.md` và `GD1d6b.json` (mẫu `GD1d6a-results.md`, `GD1d6a.json`) và `docs/gd1/GD1d6b-huong-dan-duyet-giao-dien.md` (tiêu chí 15).

### Task 6 (controller): đóng

Chủ dự án duyệt bằng mắt (tiêu chí 15); controller ghi nhận xét nguyên văn và kết quả (PASS, PASS có điều kiện khai báo hoặc FAIL); cập nhật `CLAUDE.md` (hàng bảng spec d6b, đoạn trạng thái) và memory; nêu việc còn mở (d6c Editor và WASM, d6d HTTPS, auto-edit hàng loạt, chủ đề cá nhân, lát quản trị, d4 hoãn, tốc độ xem trước nếu muốn đổi).

---

## Tự rà soát (controller, đã làm)

- **Phủ spec mục 5:** 1, 2 → Task 1; 3, 4 → số đo spike (`S-9-results.md`, Task 5; tốc độ qua HTTP: log của Task 3); 5 đến 9 → Task 2 (Vitest) và Task 3 (e2e); 10 → Task 2 (`check:i18n`); 11 → Task 3 (axe, bàn phím áp chủ đề và xuất); 12 → Task 3 (Chrome, Edge, bố cục, guard); 13 → Task 4 và Task 2 (giấy phép); 14 → Task 5; 15 → Task 6.
- **Số lượng tệp (đã đếm):** bảng băm 35 dòng = 7 (`crates/`) + 28 (`web/`).
- **Số test dự kiến:** Rust 9 (`previews`) → workspace 442; Vitest 82; Playwright 20 (10 × 2).
- **Khác spec:** Recipe "Trước" là Recipe rỗng với phơi sáng chuẩn hóa tự động (đã sửa spec 4.2 cho khớp thumbnail lúc nhập ảnh); `size` không hợp lệ trả 422 `PREVIEW_SIZE_INVALID` (cả giá trị không phải số); bản xem trước của proxy nhỏ hơn `size` không phóng to.
