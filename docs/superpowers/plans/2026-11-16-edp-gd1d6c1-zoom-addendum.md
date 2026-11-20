# GĐ1d6c1 — Phụ lục plan: điều chỉnh sau duyệt bằng mắt (ảnh vừa khung, zoom riêng ảnh, kéo mượt)

> **Cho subagent thực thi:** làm đúng từng bước, dùng đúng giá trị trong tài liệu này, không sửa mã hay test, không nới kỳ vọng. Hỏng thì DỪNG, ghi nguyên văn và báo BLOCKED.

**Spec:** [docs/superpowers/specs/2026-11-16-edp-gd1d6c1-editor-basic-design.md](../specs/2026-11-16-edp-gd1d6c1-editor-basic-design.md) mục 8 (chủ dự án chọn phương án ở 8.1 ngày 2026-11-16 và duyệt điều chỉnh).
**Plan gốc:** [2026-11-16-edp-gd1d6c1-editor-basic.md](2026-11-16-edp-gd1d6c1-editor-basic.md) (môi trường, hai hàm `Copy-Manifest` và `Test-Manifest` ở mục "Bảng băm").
**Bảng băm đã cập nhật:** `docs/superpowers/plans/2026-11-16-edp-gd1d6c1-manifest.sha256` nay **44 dòng** = 9 (`crates/`) + 1 (`tools/`) + **34** (`web/`).

## Tệp thay đổi (chỉ `web/`, không đổi Rust, API hay Recipe)

Mới: `web/src/editor/zoom.ts`, `web/src/editor/typingIn.ts`, `web/src/editor/ZoomStage.tsx`, `web/tests/zoom.test.tsx`.
Sửa: `web/src/editor/useRenderLoop.ts` (kéo bỏ `detail`; **bản tạm luôn được vẽ khi xong**; canvas chỉ đặt lại kích thước khi đổi), `web/src/editor/EditorWorkspace.tsx` (dùng `ZoomStage`), `web/src/i18n/en.json` và `vi.json` (264 khóa, thêm 7), `web/src/styles/components.css`, `web/tests/editorUi.test.tsx`, `web/e2e/d6c1.spec.ts`.

Số đo của controller (thư mục thử): `tsc` 0; `check:i18n` 264; Vitest **144 passed (12 tệp)** (chạy một lần sau bản sửa ảnh nhảy cỡ; trước đó 143 đạt 10 lần liên tiếp); Playwright Chrome (`-Grep "Editor thật"`) 1 passed, dòng `d6c1 drag {"draws":18,"seconds":0.69,"medianGapMs":27.5}`.

## Task A: chép, kiểm băm, kiểm tra tĩnh và Vitest

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB; dưới 3 GB dừng báo controller) và **không có tiến trình `edp-api` nào đang chạy** (nếu có, DỪNG và báo; không kill). Nạp `. E:\tools\edp-env.ps1`, đặt `$env:npm_config_cache='E:\tools\npm-cache'`. Dán `Copy-Manifest` và `Test-Manifest` từ plan gốc.
- [ ] **Bước 2:** `Copy-Manifest "web/"`, rồi `Test-Manifest "web/"` (kỳ vọng **`khop 34, khac 0`**) và `Test-Manifest "tools/"` (`khop 1, khac 0`) và `Test-Manifest "crates/"` (`khop 9, khac 0`). Ghi băm 11 tệp liệt kê ở trên. **Sau khi chép, đặt `LastWriteTime` của 11 tệp về bây giờ** (`Copy-Item` giữ giờ sửa cũ).
- [ ] **Bước 3:** Trong `web`: `npx tsc -b` (thoát 0), `npm run check:i18n` (kỳ vọng `264 khóa`), `npx vitest run` **3 lần liên tiếp**: kỳ vọng cả ba **`Tests  144 passed (144)`, `Test Files  12 passed (12)`**.
- [ ] **Bước 4:** `npm run build` (thoát 0; ghi kích thước JS, CSS, WASM trong `web\dist`), `node ..\tools\web\check_licenses.cjs` (thoát 0, runtime 11 gói, 0 ngoài nhóm thoáng), `node ..\tools\web\check_contrast.cjs` (thoát 0, mọi cặp đạt).

## Task B: e2e thật trên Chrome và Edge

- [ ] **Bước 1:** Kiểm lại bộ nhớ ảo (≥ 4 GB) và không có `edp-api` đang chạy. Từ gốc dự án, sau `. E:\tools\edp-env.ps1` và `$env:npm_config_cache='E:\tools\npm-cache'`: chạy nền `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 2` (khoảng 15 phút, 1 job giải mã).
- [ ] **Bước 2:** Kỳ vọng `steps.txt` ở `target\review\g1d6a\e2e\` có `playwright exit 0`, `RC 0`; `playwright.log` cuối **`26 passed`** (13 mỗi trình duyệt); ghi **nguyên văn** hai dòng `d6c1 parity` (kỳ vọng `blocks4` mean 0,704, p95 2, max 9, như trước) và hai dòng **`d6c1 drag`** (mỗi trình duyệt một dòng, dạng `{"sizeSpreadPx":0,"draws":N,"seconds":S,"medianGapMs":G}`; test hỏng nếu `sizeSpreadPx` ≥ 1; test hỏng nếu `draws` < 5; kỳ vọng của controller: Chrome `draws` khoảng 18, Edge khoảng 10). Không chép tên tệp RAW.
- [ ] **Bước 3:** Kiểm `server.out` như Task 3 của plan gốc: số dòng chứa `mat-khau`, `argon2`, `edp_session=` ở dạng giá trị (kỳ vọng 0), đuôi `.nef`, `.arw`, `.cr2`, `.cr3` (0), `RAW_DECODE_LIMIT` (0); `status=` của các yêu cầu `/masks` (toàn `200`) và `/preview` hay `theme-preview` (toàn `200`).
- [ ] **Bước 4: Báo cáo** ghi vào `target\review\g1d6c1\addendum-report.md` (lệnh, mã thoát, các số trên, bộ nhớ ảo trống trước từng task, kích thước dist). Trả về: trạng thái, kết quả từng bước, đường dẫn báo cáo.

Không chạy `cargo test --workspace` (không đổi Rust; controller đã chạy ở Task 4 gốc: 447 passed). Wasm không đổi: 1876784 byte.
