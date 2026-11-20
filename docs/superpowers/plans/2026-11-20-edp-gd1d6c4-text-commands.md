# GĐ1d6c4 — Lệnh câu chữ trong Editor: kế hoạch thực thi

> **Cho subagent thực thi:** làm đúng từng bước, dùng đúng giá trị trong tài liệu này (không tự đổi, không nới kỳ vọng), không sửa mã hay test. Hỏng thì DỪNG, ghi nguyên văn tên test và lỗi, báo BLOCKED. Không `git init`, không commit. **Trả báo cáo trong tin nhắn trả về** (công cụ ghi tệp `.md` của subagent đã bị từ chối ở các lần trước).

**Mục tiêu:** ô **Command** trong Editor: người dùng gõ câu tiếng Anh hoặc tiếng Việt (có hoặc không dấu), bộ từ khóa **cục bộ** diễn giải thành **bảng đề xuất** (giá trị cũ → mới, sửa được, bỏ chọn được), **Recipe không đổi cho đến khi bấm Apply**, Apply là một bước Undo; câu lạ hiện câu mẫu.

**Kiến trúc:** chỉ `web/`: `editor/commands/lexicon.ts` (dữ liệu từ khóa) và `interpret.ts` (bộ diễn giải thuần), `CommandBox.tsx` (giao diện), `EditorWorkspace.tsx` (`cmdCtx`, `onCommand`, nối ô lệnh), i18n 365 khóa. Không đổi Rust, API, schema; WASM giữ 715454 byte.

**Spec:** [docs/superpowers/specs/2026-11-20-edp-gd1d6c4-text-commands-design.md](../specs/2026-11-20-edp-gd1d6c4-text-commands-design.md) (duyệt theo chỉ dẫn tự chủ 2026-11-20); từ khóa: [docs/specs/text-commands.md](../../specs/text-commands.md).

## Ràng buộc chung

- Tiếng Việt; không in tên tệp RAW; PowerShell 5.1 (`. E:\tools\edp-env.ps1`, `$env:npm_config_cache='E:\tools\npm-cache'`); không dùng `Set-Content -Encoding utf8` hay `Out-File` cho `.py`, `.md`, `.csv`, `.json`; log PowerShell `*>` là UTF-16.
- **Bộ nhớ ảo trống ≥ 3 GB** (ghi số đo trước mỗi task nặng); **không có `edp-api.exe` đang chạy** (không kill tiến trình của chủ dự án).
- `Copy-Item` giữ giờ sửa cũ: đặt `LastWriteTime` về bây giờ (hàm `Copy-Manifest` đã làm).
- e2e chạy nền (khoảng 45 phút), không chạy song song với lệnh GPU khác; không poll ngắn.

## Hàm chép và kiểm băm

Bảng băm **10 tệp** (0 trong `crates/`, 0 trong `tools/`, 10 trong `web/`) ở `docs/superpowers/plans/2026-11-20-edp-gd1d6c4-manifest.sha256`; thư mục thử `E:\tools\probe\gd1d6c4`.

```powershell
$PROBE = "E:\tools\probe\gd1d6c4"
$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-20-edp-gd1d6c4-manifest.sha256"
function Copy-Manifest([string]$Prefix) {
  foreach ($l in Get-Content -Encoding UTF8 $MANIFEST) {
    if (-not $l) { continue }
    $h, $p = $l -split '  ', 2
    if (-not $p.StartsWith($Prefix)) { continue }
    $dst = Join-Path "E:\Project\EDP" $p
    New-Item -ItemType Directory -Force (Split-Path $dst) | Out-Null
    Copy-Item (Join-Path $PROBE $p) $dst -Force
    (Get-Item $dst).LastWriteTime = Get-Date
  }
}
function Test-Manifest([string]$Prefix) {
  $ok = 0; $bad = 0
  foreach ($l in Get-Content -Encoding UTF8 $MANIFEST) {
    if (-not $l) { continue }
    $h, $p = $l -split '  ', 2
    if (-not $p.StartsWith($Prefix)) { continue }
    $f = Join-Path "E:\Project\EDP" $p
    if ((Test-Path $f) -and ((Get-FileHash $f -Algorithm SHA256).Hash.ToLower() -eq $h)) { $ok++ } else { $bad++; "KHAC: $p" }
  }
  "khop $ok, khac $bad"
}
```

## Cấu trúc tệp (10 tệp)

**Mới (6):** `web/src/editor/commands/lexicon.ts`, `web/src/editor/commands/interpret.ts`, `web/src/editor/CommandBox.tsx`, `web/tests/commands.test.ts` (69 test: bảng câu EN và VI, mức độ, kẹp biên, cộng dồn, kế thừa vùng, không hiểu), `web/tests/commandBox.test.tsx` (13 test: bảng đề xuất, Apply, Cancel, câu mẫu, khóa, không mạng, Editor giả với một bước Undo), `web/e2e/d6c4.spec.ts` (e2e thật, 1 test).

**Sửa (4):** `web/src/editor/EditorWorkspace.tsx`, `web/src/i18n/{en.json, vi.json}` (365 khóa), `web/src/styles/components.css`.

Số đo của controller (thư mục thử, đã chạy trước khi viết plan): `tsc` 0; `check:i18n` **365 khóa**; Vitest **394 passed, 24 tệp** (312 cũ + 69 + 13); `vite build`: JS **429453**, CSS **26597**, WASM **715454**; Playwright (`-Grep "nh c"`, gồm nhiều bài cũ và bài mới): Chrome và Edge **22 passed** (36,5 phút). Dòng đo của bài mới (cả hai trình duyệt, giống hệt): `d6c4 skin adjust hsl {"red":{"hue":0,"lum":0,"sat":-25},"orange":{"hue":0,"lum":0,"sat":-25}}`, `d6c4 skin local {"changed":28211,"outsideFractionOfChanged":0}`, `d6c4 background adjust {"exposure":0,"saturation":-20}`, `d6c4 wb {"mode":"manual","kelvin":6439}`, `d6c4 parity {"mean":0.686,"p95":2,"max":9}`, `d6c4 requests during commands 10, non-api 0`.

## Task 1: chép, kiểm băm

- [ ] **Bước 1:** Kiểm bộ nhớ ảo (≥ 3 GB), không có `edp-api`. Nạp môi trường; dán hai hàm.
- [ ] **Bước 2:** `Copy-Manifest "web/"`; rồi `Test-Manifest "web/"`: kỳ vọng **`khop 10, khac 0`**.

## Task 2: web (trong `web`)

- [ ] **Bước 1:** `npm run build:wasm` (thoát 0, WASM **715454**); `npx tsc --noEmit` (0); `npm run check:i18n` (**`365 khóa`**); `npx vitest run` **3 lần liên tiếp**: kỳ vọng cả ba **`Tests  394 passed (394)`** và **`Test Files  24 passed (24)`**.
- [ ] **Bước 2:** `npm run build` (thoát 0; JS khoảng **429453**, CSS **26597**, WASM **715454**); `node ..\tools\web\check_licenses.cjs` (0, runtime 11 gói, 0 ngoài nhóm thoáng); `node ..\tools\web\check_contrast.cjs` (0).

## Task 3: e2e thật trên Chrome và Edge (toàn bộ)

- [ ] **Bước 1:** Kiểm bộ nhớ ảo (≥ 3 GB), không có `edp-api`. Từ gốc dự án, sau `. E:\tools\edp-env.ps1` và `$env:npm_config_cache='E:\tools\npm-cache'`: chạy nền `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 3 -Port 18108` (khoảng 45 phút).
- [ ] **Bước 2:** Kỳ vọng `steps.txt` có `playwright exit 0` và `RC 0`; `playwright.log` cuối **`44 passed`** (22 mỗi trình duyệt: 42 cũ + 2 mới). Ghi **nguyên văn** các dòng `d6c4 ` (6 loại như trên) và `d6c3c parity`. Kỳ vọng: `d6c4 parity` mean ≤ 1 và p95 ≤ 3; `skin local` `outsideFractionOfChanged` < 0,1; `d6c4 requests during commands ... non-api 0`. Test hỏng: **ghi nguyên văn tên, trình duyệt và lỗi, KHÔNG chạy lại**, báo BLOCKED.
- [ ] **Bước 3:** Trước mọi lệnh e2e khác, sao chép `steps.txt`, `playwright.log`, `server.out` từ `target\review\g1d6a\e2e` sang `target\review\g1d6c4\` (tạo thư mục nếu chưa có). Đếm trong `server.out` (bỏ mã ANSI): `mat-khau`, `argon2`, `edp_session=` (0); đuôi RAW (0); `RAW_DECODE_LIMIT` (0); mã 5xx (0); trạng thái `/masks` và `/preview` (chỉ 200 và 304). Không chép dòng log chứa tên tệp.

## Task 4: báo cáo

Báo trong tin nhắn: trạng thái từng task, lệnh và mã thoát, so với kỳ vọng, các dòng đo nguyên văn, số đếm log, bộ nhớ ảo trống trước từng task, kích thước dist, kết quả băm 10 tệp. (Rust không đổi so với GĐ1d6c3c nên không chạy lại `cargo test --workspace`.)
