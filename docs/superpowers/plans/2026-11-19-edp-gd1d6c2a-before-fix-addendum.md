# GĐ1d6c2a — Phụ lục plan: sửa "kéo thanh không đổi ảnh" (Before che ảnh) và cảnh báo render treo

> **Cho subagent thực thi:** làm đúng từng bước, dùng đúng giá trị trong tài liệu này, không sửa mã hay test, không nới kỳ vọng, không `git init`, không commit. Hỏng thì DỪNG, ghi nguyên văn tên test và lỗi, báo BLOCKED.

**Spec:** [docs/superpowers/specs/2026-11-17-edp-gd1d6c2a-detail-hsl-design.md](../specs/2026-11-17-edp-gd1d6c2a-detail-hsl-design.md) (mục 9 là điều chỉnh này). **Plan gốc:** [2026-11-17-edp-gd1d6c2a-detail-hsl.md](2026-11-17-edp-gd1d6c2a-detail-hsl.md) (môi trường, hai hàm `Copy-Manifest` và `Test-Manifest`).
**Bảng băm đã cập nhật:** `docs/superpowers/plans/2026-11-17-edp-gd1d6c2a-manifest.sha256` nay **13 tệp** `web/` (thêm `web/tests/beforeStall.test.tsx`). Thư mục thử: `E:\tools\probe\gd1d6c2a`.

## Điều chỉnh (chỉ `web/`, không đổi Rust, API, Recipe)

Chủ dự án báo (2026-11-19): sau Undo với Lịch sử, kéo thanh nào cũng không đổi ảnh (thanh vẫn di chuyển, không có thông báo). Không tái hiện được bằng kịch bản tự động (Chrome và Edge, tốc độ chậm và nhanh, Undo, Redo, Ctrl+Z, Lịch sử, Restore, Reset to auto). **Nguyên nhân khả dĩ nhất trong mã (chưa chứng minh):** nút **Before** là nút bật/tắt; khi bật, ảnh Trước phủ lên canvas nên chỉnh trông như không có tác dụng. Đã loại trừ: trình duyệt chọn card AMD (Chrome và Edge đều chọn NVIDIA Ampere).

Sửa: (1) mọi thao tác chỉnh của người dùng (kéo, nhập số, nhấp đúp, đổi chế độ cân bằng trắng, Undo, Redo, Ctrl+Z, Restore, Reset) tắt Before (`userDispatch`); tự lưu không tắt; (2) nhãn **"Showing the original photo"** phủ trên ảnh khi đang xem ảnh Trước; (3) mất focus cửa sổ khi đang giữ `\` thì thả (`blur`); (4) một lần render quá `STALL_MS` = 8000 ms thì hiện cảnh báo `role="alert"` ("The preview is taking too long to draw. Your edits are saved. If it does not recover, reload the page.") và `console.warn`; hết khi vẽ được ảnh kế tiếp.

Tệp thay đổi so với dự án: **mới** `web/tests/beforeStall.test.tsx` (6 test); **sửa** `web/src/editor/EditorWorkspace.tsx`, `web/src/editor/useRenderLoop.ts`, `web/src/i18n/en.json` và `vi.json` (290 khóa, thêm 2), `web/src/styles/components.css`, `web/e2e/d6c2a.spec.ts` (thêm bước: bật Before rồi kéo Whites phải về ảnh đã chỉnh). Các tệp còn lại trong bảng băm không đổi so với dự án.

Số đo của controller (thư mục thử): `tsc` 0; `check:i18n` **290**; Vitest **170 passed, 14 tệp, 5 lần liên tiếp đều đạt** (164 cũ + 6 mới); mỗi hành vi mới có test hỏng khi tạm bỏ mã (đã kiểm: bỏ `setBefore(false)`, bỏ `blur`, bỏ `onStall`); Playwright Chrome (`-Grep "HSL và Chi tiết thật"`) 1 passed (2,2 phút), `d6c2a parity` blocks4 mean 0,711, p95 2, max 8.

## Task A: chép, kiểm băm, kiểm tra tĩnh, Vitest, build

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 3 GB) và **không có tiến trình `edp-api` nào đang chạy** (có thì DỪNG, báo BLOCKED; không kill). Nạp `. E:\tools\edp-env.ps1`, `$env:npm_config_cache='E:\tools\npm-cache'`; dán `Copy-Manifest` và `Test-Manifest` từ plan gốc (`$PROBE = "E:\tools\probe\gd1d6c2a"`, `$MANIFEST` là bảng băm 13 tệp ở trên).
- [ ] **Bước 2:** `Copy-Manifest "web/"`, rồi `Test-Manifest "web/"`: kỳ vọng **`khop 13, khac 0`**. Ghi băm 13 tệp. Kiểm `crates/` và `tools/` không đổi bằng bảng băm d6c1 (`$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-16-edp-gd1d6c1-manifest.sha256"`): `Test-Manifest "crates/"` **`khop 9, khac 0`**, `Test-Manifest "tools/"` **`khop 1, khac 0`**; rồi đặt lại `$MANIFEST` về bảng d6c2a.
- [ ] **Bước 3:** Trong `web`: `npx tsc -b` (thoát 0); `npm run check:i18n` (kỳ vọng **`290 khóa`**); `npx vitest run` **3 lần liên tiếp**: kỳ vọng cả ba **`Tests  170 passed (170)`** và **`Test Files  14 passed (14)`**.
- [ ] **Bước 4:** `npm run build` (thoát 0; ghi kích thước JS, CSS, WASM trong `web\dist\assets`; kỳ vọng WASM **655383 byte, không đổi**); `node ..\tools\web\check_licenses.cjs` (thoát 0, runtime 11 gói, 0 ngoài nhóm thoáng); `node ..\tools\web\check_contrast.cjs` (thoát 0, mọi cặp đạt).

## Task B: e2e thật trên Chrome và Edge

- [ ] **Bước 1:** Kiểm lại bộ nhớ ảo (≥ 3 GB) và không có `edp-api`. Từ gốc dự án (`E:\Project\EDP`), sau `. E:\tools\edp-env.ps1` và `$env:npm_config_cache='E:\tools\npm-cache'`: chạy nền `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 2` (khoảng 25 phút, 1 job giải mã; kết quả ở `target\review\g1d6a\e2e\`).
- [ ] **Bước 2:** Kỳ vọng `steps.txt` có `playwright exit 0` và `RC 0`; `playwright.log` cuối **`28 passed`** (14 mỗi trình duyệt, số test không đổi). Ghi **nguyên văn** các dòng `d6c2a ` (`drag hsl`, `drag clarity`, `drag denoise`, `parity`) và `d6c1 parity`, `d6c1 drag` cho từng trình duyệt. Kỳ vọng: `sizeSpreadPx` 0 ở mọi dòng; `d6c2a parity` `blocks4` mean khoảng 0,71, p95 2, max 8 (test hỏng nếu mean ≥ 4 hoặc max ≥ 40); `d6c1 parity` blocks4 mean 0,704, p95 2, max 9. Không chép tên tệp RAW.
- [ ] **Bước 3: Kiểm log máy chủ** (`server.out`): dòng chứa `mat-khau`, `argon2`, `edp_session=` ở dạng giá trị (**0**); đuôi `.nef`, `.arw`, `.cr2`, `.cr3` không phân biệt hoa thường (**0**); `RAW_DECODE_LIMIT` (**0**); `status=` của các yêu cầu `/masks`, `/preview`, `theme-preview`: **chỉ `200` hoặc `304`**, không có mã khác. Không chép dòng log nào chứa tên tệp.
- [ ] **Bước 4: Báo cáo** ghi vào `target\review\g1d6c2a\report-before-fix.md` (lệnh, mã thoát, các số trên, bộ nhớ ảo trống trước từng task, kích thước dist, băm 13 tệp). Trả về: trạng thái, kết quả từng bước, các dòng `d6c2a ` nguyên văn, số đếm log máy chủ, đường dẫn báo cáo.

Không chạy `cargo test --workspace` (không đổi Rust). Controller kiểm độc lập sau khi Haiku báo xong.
