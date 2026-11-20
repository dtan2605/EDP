# GĐ1d6a — Giao diện web: nền, đăng nhập, thư viện ảnh: kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. **Mã đã được controller viết, chạy và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d6a`**; việc của bạn là chép đúng tệp, kiểm băm, chạy lệnh và báo số thật. Không tự viết hay sửa mã.

**Mục tiêu:** `edp-api` phục vụ ứng dụng React ở `web/` cùng nguồn gốc (tệp tĩnh, `index.html` cho đường dẫn ứng dụng, CSP và tiêu đề an toàn) và ứng dụng có đăng nhập, ép đổi mật khẩu tạm, thư viện ảnh (tải nhiều RAW có tiến độ, lưới thumbnail, thử lại, xóa có xác nhận, tải thêm, làm mới ảnh đang xử lý), thanh quy trình 4 bước, chuyển tiếng Anh và tiếng Việt, đạt khả năng tiếp cận cơ bản, chạy trên Chrome và Edge.

**Kiến trúc:** `web/` (React 19, TypeScript, Vite, `react-router`) build ra `web/dist`; `edp-api` đọc `EDP_WEB_DIR` (mặc định `web/dist`; không có `index.html` thì chỉ chạy API) bằng `tower-http` `ServeDir`; `/v1/{*rest}` không khớp trả JSON 404. Không đổi API, không đổi cơ sở dữ liệu, không đổi engine.

**Công nghệ:** như d5d; thêm vào `edp-api`: `tower-http =0.7.1` (`default-features = false`, `features = ["fs"]`). Web: Node 24, npm; gói runtime `react`, `react-dom`, `react-router`, `lucide-react`, `@fontsource-variable/inter`; gói dev `vite`, `vitest`, `typescript`, `@testing-library/*`, `jsdom`, `@playwright/test`, `@axe-core/playwright` (phiên bản ghim ở `web/package.json`, khóa ở `web/package-lock.json`).

**Spec:** `docs/superpowers/specs/2026-11-15-edp-gd1d6a-web-library-design.md` (đã duyệt 2026-11-15). Đọc toàn bộ, nhất là mục 4 (thiết kế) và mục 5 (14 tiêu chí ra).

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)** hoặc `Copy-Item`; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.ts`, `.tsx`, `.json`, `.css`, `.ps1`, `.cjs`, `.md` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng như bản nguồn.
- **Sau mỗi `Copy-Item` phải đặt `LastWriteTime` của tệp đích về thời điểm hiện tại**: `Copy-Item` giữ giờ sửa của nguồn nên cargo (và vite) có thể dùng cache cũ. Hàm chép ở mục "Hàm chép và kiểm băm" đã làm việc này.
- Mỗi phiên PowerShell trước khi chạy `cargo` hoặc `npm`: khối môi trường ở mục "Khối môi trường". **Lệnh chạy nền (`run_in_background`) không tự nạp môi trường: đặt khối môi trường ngay trong lệnh đó.** Dùng `-j 1` cho `edp-api`.
- **Bộ nhớ (quan trọng):** máy này có lúc thiếu bộ nhớ ảo vì ứng dụng khác của chủ dự án. Trước mỗi bước build hoặc test nặng chạy `"{0:N1} GB" -f ((Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB)`. **Dưới 4 GB: dừng và báo controller** (không tự hạ tiêu chuẩn).
- **Build lâu**: chạy lệnh nền và đợi thông báo hoàn tất; không chạy lại khi chưa thấy nó kết thúc. **Không chạy hai lệnh cargo cùng lúc.**
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu có thể chứa người; chỉ chạy script và đọc số. **Tên tệp RAW (kể cả trong đầu ra của test, ảnh chụp lỗi và log Playwright) không được ghi vào báo cáo hay tài liệu.** Playwright ghi ảnh chụp màn hình khi test hỏng: **không mở ảnh đó**, chỉ ghi số.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** hoặc từ giá trị plan ghi rõ là "của controller".
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `docs/superpowers/specs/*`, và mọi tệp ngoài danh sách của task đang làm. `Cargo.lock` do cargo tự cập nhật (**không chép** `Cargo.lock` từ thư mục thử).
- **Không xóa đệ quy thư mục nào ngoài `web\node_modules`, `web\dist`, `web\test-results` của dự án** (thư mục sinh ra bởi lệnh trong plan) và thư mục bạn tự tạo cho task.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.
- Log PowerShell 5.1 ghi bằng `*>` là UTF-16; đọc tệp kết quả của trình điều phối bằng Python `encoding="utf-8-sig"`. PowerShell 5.1 đọc tệp UTF-8 bằng `Get-Content` phải có `-Encoding UTF8` (tên tệp mẫu có ký tự không phải ASCII).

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
$PROBE = "E:\tools\probe\gd1d6a"
```

`EDP_AUTO_CLI` và `EDP_RAW_CLI` là bản release đã build ở GĐ1d5d (`target\release`); nếu thiếu, **dừng và báo controller**.

## Hàm chép và kiểm băm

Bảng băm đầy đủ (SHA-256) của **55 tệp** nằm ở `docs/superpowers/plans/2026-11-16-edp-gd1d6a-manifest.sha256` (mỗi dòng `<băm>  <đường dẫn tương đối>`). Dán hai hàm này vào phiên (chỉ định nghĩa, không chép `Cargo.lock`, `package-lock.json` có trong bảng và **được** chép):

```powershell
$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-16-edp-gd1d6a-manifest.sha256"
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

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 4 và kết quả chép vào)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Không HTTPS; `EDP_COOKIE_SECURE` mặc định tắt | chủ dự án chốt (d5a): HTTPS ở d6 (lát sau) | chỉ chạy trong máy hoặc mạng tin cậy đến khi có HTTPS |
| 2 | Màu, cỡ chữ, khoảng cách là **đề xuất của trợ lý** (spec 4.4); tương phản đã đo (`tools/web/check_contrast.cjs`: mọi cặp đạt; `--border-strong` đã nâng từ `#5a5a5a` lên `#757575` vì chỉ đạt 2,4 đến 2,6:1) | quy tắc 1 | chủ dự án có thể đổi ở cổng duyệt bằng mắt |
| 3 | Bản dịch tiếng Việt do trợ lý viết, chưa có người bản ngữ rà | quy tắc 1 | chủ dự án đọc ở cổng duyệt |
| 4 | Ngôn ngữ lưu theo trình duyệt (`localStorage` khóa `edp.lang`), không theo tài khoản | spec mục 6; AC-FR-004-02 vẫn đạt trong cùng trình duyệt | đổi trình duyệt thì về tiếng Anh |
| 5 | `@axe-core/playwright` và `axe-core` (MPL-2.0) và `lightningcss` (MPL-2.0, do vite kéo theo) chỉ là **gói dev**, không nằm trong `web/dist` | NFR-016 nhóm thoáng áp cho gói chạy thật | liệt kê khi báo giấy phép |
| 6 | e2e chạy 10 ảnh RAW thật nhưng **một** job giải mã (`EDP_MAX_DECODE_JOBS=1`) vì bộ nhớ ảo trống có lúc dưới 4 GB | điểm lệch 8 của d5b | thời gian lâu hơn, không đổi kết quả |
| 7 | Chỉ Chrome và Edge bản đã cài (kênh `chrome`, `msedge`), không Firefox, không Safari, không điện thoại | NFR-014 | |
| 8 | Bước ②③④ của thanh quy trình chỉ là chỗ giữ (mờ, "Coming soon") | spec: d6b đến d6d | |
| 9 | Chưa kiểm tải, pentest, nhiều tab, trình đọc màn hình thật (chỉ axe và bàn phím) | ngoài phạm vi d6a | |

## Cấu trúc tệp

**Rust (6 tệp):** `crates/edp-api/Cargo.toml` (+ `tower-http`), `src/web.rs` (mới), `src/config.rs` (+ `web_dir`, `EDP_WEB_DIR`), `src/routes.rs` (gắn `static_router`, `/v1/{*rest}` JSON 404), `src/lib.rs` (+ `pub mod web`), `tests/web.rs` (mới, 6 test).

**Web (`web/`, 46 tệp):** `package.json`, `package-lock.json`, `tsconfig.json`, `vite.config.ts`, `playwright.config.ts`, `index.html`, `scripts/check-i18n.mjs`, `src/` (`main.tsx`, `App.tsx`, `api/`, `components/`, `i18n/`, `screens/`, `state/`, `styles/`), `tests/` (Vitest, 7 tệp), `e2e/` (`helpers.ts`, `web.spec.ts`).

**Công cụ (`tools/web/`, 3 tệp):** `run_e2e_web.ps1` (trình điều phối e2e thật), `check_licenses.cjs`, `check_contrast.cjs`.

---

### Task 1: `edp-api` phục vụ tệp tĩnh (Rust)

**Giao diện:** Produces: `edp_api::web::static_router(dir: &Path) -> Option<Router>`, `Config.web_dir: PathBuf` (`EDP_WEB_DIR`, mặc định `web/dist`), `/v1/{*rest}` không khớp trả `404` JSON `{"code":"NOT_FOUND",...}` (và `405` giữ nguyên với phương thức sai trên đường dẫn có thật), đường dẫn khác `/v1`, `/healthz`, `/readyz` trả `index.html` kèm CSP `default-src 'self'; img-src 'self' data: blob:; style-src 'self'; script-src 'self'; connect-src 'self'; font-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`; `/assets/*` có `Cache-Control: public, max-age=31536000, immutable`; `index.html` có `no-cache`.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB). Chạy `Copy-Manifest "crates/"` rồi `Test-Manifest "crates/"`. Kỳ vọng: **`khop 6, khac 0`**. Ghi băm vào báo cáo.
- [ ] **Bước 2: Test mới** (nền; lần đầu biên dịch lại `edp-api` khoảng 5 đến 25 phút vì `target\debug` đã được dọn): `cargo test -j 1 -p edp-api --test web -- --test-threads=1`. Kỳ vọng: **`6 passed`** (`app_paths_get_index_html_with_security_headers`, `hashed_assets_are_immutable`, `path_traversal_is_blocked`, `unknown_v1_paths_are_json_404_and_wrong_methods_stay_405`, `without_a_web_dir_the_server_is_api_only`, `config_defaults_web_dir`; tên có thể khác, ghi tên thật) và không `warning` của crate dự án.
- [ ] **Bước 3: Hồi quy API** (nền): `cargo test -j 1 -p edp-api --lib --test api -- --test-threads=1`. Kỳ vọng: **lib `7 passed`**, **`api` `21 passed`**.
- [ ] **Bước 4: Báo cáo** (băm, lệnh, số test mỗi binary, tên 6 test, warning, bộ nhớ ảo trống trước từng bước).

### Task 2: ứng dụng web (build, kiểm kiểu, Vitest, giấy phép, tương phản)

**Giao diện:** Consumes: không (độc lập với Task 1 về mã). Produces: `web/dist` (build), 48 test Vitest, tiêu chí 7, 9 (một phần), 11, 12 (giấy phép).

- [ ] **Bước 1:** Chạy `Copy-Manifest "web/"` rồi `Copy-Manifest "tools/web/"`, rồi `Test-Manifest "web/"` và `Test-Manifest "tools/web/"`. Kỳ vọng: `web/` **`khop 46, khac 0`**, `tools/web/` **`khop 3, khac 0`**. Ghi băm.
- [ ] **Bước 2: Cài gói** (cần mạng hoặc cache npm `E:\tools\npm-cache`): `Set-Location web; npm ci` (nền; 1 đến 5 phút). Kỳ vọng: thoát 0, không `ERESOLVE`. Ghi số gói báo và cảnh báo `npm audit` nếu có (**không** chạy `npm audit fix`, không đổi gói; chỉ ghi số).
- [ ] **Bước 3: Kiểm kiểu, i18n, Vitest:** `npm run typecheck`, `npm run check:i18n`, `npm test`. Kỳ vọng: typecheck không lỗi; `check:i18n` báo hai tệp `en.json` và `vi.json` cùng tập khóa (thoát 0); **Vitest `48 passed`** (7 tệp). **Chạy Vitest 3 lần liên tiếp** (có test dùng đồng hồ giả): cả 3 lần `48 passed`; nếu có lần hỏng, ghi lần nào, test nào và dừng báo controller.
- [ ] **Bước 4: Build:** `npm run build`. Kỳ vọng: thoát 0, có `web/dist/index.html`, `web/dist/assets/*.js` và `*.css`, và phông Inter ở `web/dist/assets/*.woff2`. Ghi kích thước từng loại (JS, CSS, phông).
- [ ] **Bước 5: Giấy phép và tương phản** (từ gốc dự án): `node tools\web\check_licenses.cjs` rồi `node tools\web\check_contrast.cjs`. Kỳ vọng: giấy phép thoát 0, **runtime 11 gói** (`MIT` 9, `ISC` 1, `OFL-1.1` 1), dòng "runtime ngoài nhóm thoáng: khong co", dev ngoài nhóm thoáng đúng 4 gói MPL-2.0 (`@axe-core/playwright`, `axe-core`, `lightningcss`, `lightningcss-win32-x64-msvc`) (số của controller: tổng 105 gói đã cài); tương phản thoát 0, "tat ca cap dat" (số của controller: chữ thường ≥ 5,84:1; `--border-strong` 3,93:1 trên nền và 3,58:1 trên mặt nổi).
- [ ] **Bước 6: Báo cáo** (băm, số gói, kết quả từng lệnh, 3 lần Vitest, kích thước build, giấy phép, tương phản, cảnh báo).

### Task 3: chạy thật trên máy chủ thật (Chrome và Edge)

**Giao diện:** Consumes: Task 1, 2. Produces: số đo tiêu chí 1 đến 11 và 12 (không có yêu cầu mạng ra ngoài).

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB; **nếu dưới 3 GB dừng và báo controller**: giải mã có thể `RAW_DECODE_LIMIT`). Nạp khối môi trường ngay trong lệnh nền.
- [ ] **Bước 2: Chạy trình điều phối** (nền, khoảng 6 đến 12 phút; đặt khối môi trường trong lệnh): `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 10`. Nó tự: build web, build `edp-api` và ví dụ `e2e_admin`, dựng danh sách RAW, tạo quản trị thử, chạy máy chủ thật ở cổng 18090 với `EDP_WEB_DIR=<gốc>\web\dist`, `EDP_MAX_DECODE_JOBS=1`, chạy `npx playwright test` trên **Chrome và Edge** (7 test mỗi trình duyệt), rồi dừng máy chủ. Kết quả ở `target\review\g1d6a\e2e\` (`steps.txt`, `playwright.log`, `report.json`, `server.out`). **Đọc `steps.txt` bằng Python `encoding="utf-8-sig"`.** Kỳ vọng: `steps.txt` có `web build exit 0`, `build exit 0`, `server up: True`, `playwright exit 0`, `server stopped: True`, `edp-raw-cli running: 0`, `RC 0`; `playwright.log` cuối: **`14 passed`**.
- [ ] **Bước 3: Chi tiết:** đọc `target\review\g1d6a\e2e\report.json` (JSON của Playwright) bằng Python và ghi bảng: mỗi test (7), mỗi trình duyệt (2): `passed`/`failed`, thời gian. Test mỗi trình duyệt: (1) đăng nhập sai, ép đổi mật khẩu, mật khẩu yếu, đăng xuất, đăng nhập lại; (2) hết phiên quay lại đúng đường dẫn; (3) ngôn ngữ; (4) bố cục 768, 1024, 1280, 1440 px; (5) RAW cụt, thử lại, xóa bằng bàn phím; (6) tải 10 RAW thật và một tệp không phải RAW, thumbnail 320 px, xóa có xác nhận; (7) mật khẩu tạm. Mỗi test đều chạy qua fixture `guard`: **không yêu cầu mạng ra nguồn gốc khác, không vi phạm CSP, không lỗi JavaScript chưa bắt**, và axe (WCAG 2 A/AA/2.1/2.2 AA) báo 0 vi phạm `serious` hoặc `critical` ở các màn hình đã quét. **Không mở ảnh chụp lỗi nếu có.**
- [ ] **Bước 4: Kiểm log máy chủ:** trong `server.out` đếm dòng chứa `mat-khau`, `argon2`, `edp_session` ở dạng **giá trị** (kỳ vọng **0**; dòng ghi đường dẫn `/v1/auth/password` không tính vì là tên đường dẫn) và dòng chứa `.nef`, `.arw`, `.cr2`, `.cr3` không phân biệt hoa thường (kỳ vọng **0**); đếm `RAW_DECODE_LIMIT` (kỳ vọng 0; nếu khác 0 ghi số và dừng báo controller). Số của controller: 0 bí mật, 0 đuôi RAW, 0 `RAW_DECODE_LIMIT`.
- [ ] **Bước 5: Báo cáo** (lệnh, mã thoát, `14 passed`, bảng 14 dòng, thời gian test (6), số dòng log, bộ nhớ ảo trống trước bước; không tên tệp RAW).

### Task 4: hồi quy toàn workspace, wasm, API bốn luồng

**Giao diện:** Consumes: Task 1 đến 3. Produces: số đo tiêu chí 12.

- [ ] **Bước 1: Bốn luồng API cũ** (nền, khoảng 8 đến 14 phút; kiểm bộ nhớ ảo trống ≥ 4 GB; khối môi trường trong lệnh): `powershell -NoProfile -File tools\api\run_e2e_ingest.ps1` (mặc định, không `-Jobs`). Kỳ vọng: `steps.txt` ở `target\review\g1d5b\e2e\` có `ingest e2e exit 0`, `auth e2e exit 0`, `autoedit e2e exit 0`, `export e2e exit 0`, `RC 0` (số của GĐ1d5d: 22/22, 24/24, 22/22, 23/23).
- [ ] **Bước 2: Toàn workspace** (nền; khoảng 60 phút; **nạp đủ khối môi trường trong chính lệnh nền**): `cargo test --workspace -j 2 -- --test-threads=1 | Out-File -Encoding utf8 target\review\g1d6a\workspace_test.log`. Nếu biên dịch `edp-api` báo `rustc-LLVM ERROR: out of memory`: chạy `cargo test -j 1 -p edp-api --no-run` trước rồi chạy lại. Kỳ vọng: mọi binary `ok`, 0 `FAILED`; ghi **tổng số test** (cộng các dòng `test result: ok. N passed`): kỳ vọng **433** = 427 của GĐ1d5d + 6 (`edp-api --test web`); ghi số thật và lý do nếu khác. Ghi số warning của crate dự án (kỳ vọng 0, không tính shim C++ của `edp-raw`).
- [ ] **Bước 3: wasm:** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`; ghi kích thước `.wasm` (GĐ1d5d: 1827930 byte; kỳ vọng không đổi) và `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String "edp-api|edp-auto|sqlx|axum|tokio|hyper|tower|multer|tract|zip"`: kỳ vọng **không có dòng nào**.
- [ ] **Bước 4: giấy phép Rust:** chỉ gói mới `tower-http` và các gói kéo theo (`cargo tree -p edp-api -i tower-http`; `cargo metadata --format-version 1 --locked` chuyển stdout sang `target\review\g1d6a\meta.json`, rồi tóm tắt bằng script tạm `target\review\g1d6a\lic.py` (Write; không nằm trong dự án) giấy phép của `tower-http`, kỳ vọng `MIT`) và liệt kê gói bên thứ ba **không** chứa `MIT`, `Apache`, `BSD`, `ISC`, `Unicode`, `Zlib`, `Unlicense`, `CC0`, `0BSD` hoặc `IJG` (kỳ vọng: không có; GĐ1d5d: 362 gói bên thứ ba).
- [ ] **Bước 5: Kiểm baseline không đổi** (băm `docs/brd/brd.md`, `docs/srs/srs.md`, `docs/diagrams/diagrams.md` so với `*-v0.10.md`: phải giống) và **báo cáo.**

### Task 5 (controller): tài liệu

Controller cập nhật `docs/ux/ui-ux.md` (đánh dấu phần d6a đã cài, quy trình 4 bước, hệ thiết kế, hai ngôn ngữ), `docs/ops/deployment.md` (`EDP_WEB_DIR`, build giao diện bằng `npm ci` và `npm run build`, kiểm bằng `tools/web/run_e2e_web.ps1`), `docs/architecture/architecture.md` (`web/`, phục vụ cùng nguồn gốc), `docs/security/security-privacy.md` (CSP, tiêu đề, cookie, không yêu cầu mạng ra ngoài), rồi viết `docs/gd1/GD1d6a-results.md` và `GD1d6a.json` (mẫu `GD1d5d-results.md`, `GD1d5d.json`) và `docs/gd1/GD1d6a-huong-dan-duyet-giao-dien.md` (hướng dẫn chủ dự án duyệt bằng mắt, tiêu chí 14).

### Task 6 (controller): đóng

Chủ dự án duyệt bằng mắt (tiêu chí 14); controller ghi nhận xét nguyên văn và kết quả (PASS, PASS có điều kiện khai báo hoặc FAIL); cập nhật `CLAUDE.md` (hàng bảng spec d6a, đoạn trạng thái, ghi d4 hoãn) và memory; nêu các việc còn mở (d6b chủ đề và áp dụng, d6c chỉnh sửa và so sánh, d6d xuất và HTTPS, chủ đề cá nhân, lát quản trị, auto-edit hàng loạt, d3 và d4, thử từ máy khác).

---

## Tự rà soát (controller, đã làm)

- **Phủ spec mục 5:** 1 → Task 1 và Task 3; 2, 8 → Task 3 (test 1, 2) và Vitest (Task 2); 3, 4, 5, 6 → Task 3 (test 5, 6) và Vitest; 7 → Task 2 (`check:i18n`, Vitest) và Task 3 (test 3); 9 → Task 2 (tương phản) và Task 3 (axe, bàn phím); 10 → Task 3 (test 4, hai trình duyệt); 11 → Vitest và Task 3 (test 1); 12 → Task 2 (giấy phép npm), Task 3 (mạng ra ngoài), Task 4; 13 → Task 5; 14 → Task 6.
- **Mất kết nối (tiêu chí 8, nửa sau):** biểu ngữ và tự thử lại được kiểm bằng Vitest (`useLibrary`, `app`); chưa có e2e ngắt mạng thật (khai báo ở kết quả).
- **Số lượng tệp (đã đếm):** bảng băm 55 dòng = 46 (`web/`) + 6 (`crates/`) + 3 (`tools/web/`).
