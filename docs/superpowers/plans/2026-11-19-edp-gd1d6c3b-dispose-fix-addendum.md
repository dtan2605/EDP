# GĐ1d6c3b — Phụ lục: sửa giải phóng động cơ WASM và độ chắc của test d6c1

> **Cho subagent thực thi:** làm đúng từng bước, dùng đúng giá trị trong tài liệu này, không sửa mã hay test. Hỏng thì DỪNG, ghi nguyên văn tên test và lỗi, báo BLOCKED. Không `git init`, không commit. **Trả báo cáo trong tin nhắn trả về.** Mọi ràng buộc chung và hai hàm `Copy-Manifest`, `Test-Manifest` giữ nguyên như plan chính [2026-11-19-edp-gd1d6c3b-brush.md](2026-11-19-edp-gd1d6c3b-brush.md) (bảng băm dùng hai khoảng trắng).

## Vì sao có phụ lục

Lần chạy đầu của plan chính: Task 1 đến 3 đạt đúng kỳ vọng (băm 37/37, Vitest 253 ba lần, `cargo test --workspace` 470 passed 0 failed, test cọ đạt cả hai trình duyệt); Task 4 có **35 passed, 1 failed**: test cũ `d6c1.spec.ts` trên Chrome. Controller chạy lại riêng test này nhiều lần và gặp **ba kiểu hỏng khác nhau** của cùng một test (đọc mức Fit ngay sau khi đổi cỡ cửa sổ: 40% so với 55%; đọc chiều cao ảnh ngay sau khi đổi cỡ cửa sổ: 660 so với 481; và lỗi JavaScript thật `attempted to take ownership of Rust value while it was borrowed` khi rời Editor đúng lúc đang vẽ). Đo trực tiếp cho thấy Editor không bận khi rảnh (0 thay đổi DOM, 0 tác vụ dài, 0 lần vẽ trong 3 giây) và bố cục cập nhật sau khi đổi cỡ cửa sổ trong khoảng 0,5 ms, nên không phải vòng lặp hay chậm do mã cọ. Sửa:

1. **Lỗi thật (có từ d6c1):** `web/src/editor/engine.tsx`: `wrapEditor` thay cho vỏ bọc cũ; `dispose` **chờ mọi lần `render` đang chạy xong** rồi mới `free()` (wasm-bindgen giữ mượn đối tượng Rust suốt hàm async `&self`); `render` sau `dispose` bị từ chối `ENGINE_DISPOSED`. Test mới `web/tests/engineDispose.test.ts` (5 test).
2. **Test d6c1 chạy đua:** `web/e2e/d6c1.spec.ts`: chờ bố cục ổn định trước khi đọc mức Fit; phần kiểm "ảnh vừa khung, khung không tràn đáy màn hình" chờ tối đa 10 giây (poll) thay vì đọc ngay một lần; vẫn kiểm đúng cùng tính chất.

Bảng băm nay **39 tệp** (13 trong `crates/`, 1 trong `tools/`, 25 trong `web/`): thêm `web/e2e/d6c1.spec.ts` và `web/tests/engineDispose.test.ts`; `web/src/editor/engine.tsx` đổi băm. **Rust không đổi** (băm 14 tệp `crates/` và `tools/` giữ nguyên) nên **không chạy lại Task 3** (`cargo test`).

Số đo của controller (thư mục thử): Vitest **258 passed, 18 tệp**; `tsc` 0; i18n 324; `vite build`: JS **399791**, CSS **23503**, WASM **695085**; Playwright `-Grep "Editor thật"` (d6c1): Chrome **ok** (2,8 phút) và Edge **ok** (2,8 phút).

## Task A: chép, kiểm băm, Vitest, build

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 3 GB) và không có tiến trình `edp-api` (nếu có: DỪNG, báo). Nạp môi trường; dán hai hàm.
- [ ] **Bước 2:** `Copy-Manifest "crates/"`, `Copy-Manifest "tools/"`, `Copy-Manifest "web/"`, rồi `Test-Manifest` cho từng tiền tố: kỳ vọng **`khop 13, khac 0`**, **`khop 1, khac 0`**, **`khop 25, khac 0`**.
- [ ] **Bước 3:** Trong `web`: `npm run build:wasm` (thoát 0, WASM **695085**); `npx tsc --noEmit` (thoát 0); `npm run check:i18n` (**`324 khóa`**); `npx vitest run` **3 lần liên tiếp**: kỳ vọng cả ba **`Tests  258 passed (258)`** và **`Test Files  18 passed (18)`**.
- [ ] **Bước 4:** `npm run build` (thoát 0; JS khoảng **399791**, CSS **23503**, WASM **695085**); `node ..\tools\web\check_licenses.cjs` (thoát 0, runtime 11 gói, 0 ngoài nhóm thoáng); `node ..\tools\web\check_contrast.cjs` (thoát 0).
- [ ] **Bước 5:** Cần bản `edp-auto` release khớp mã: `cargo build -j 2 --release -p edp-auto` (thoát 0, không cần chạy test Rust).

## Task B: e2e thật trên Chrome và Edge (toàn bộ)

- [ ] **Bước 1:** Kiểm lại bộ nhớ ảo (≥ 3 GB) và không có `edp-api`. Từ gốc dự án, sau `. E:\tools\edp-env.ps1` và `$env:npm_config_cache='E:\tools\npm-cache'`: **trước khi chạy** sao lưu `target\review\g1d6a\e2e` nếu có (đổi tên thành `e2e_cu`), rồi chạy nền `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 3` (khoảng 35 đến 50 phút).
- [ ] **Bước 2:** Kỳ vọng `steps.txt` có `playwright exit 0` và `RC 0`; `playwright.log` cuối **`36 passed`** (18 mỗi trình duyệt). Ghi **nguyên văn** các dòng `d6c3b `, `d6c3a `, `d6c2a parity`, `d6c1 parity`, `d6c1 drag`. Kỳ vọng như plan chính: `d6c3b local` `{"changed":29868,"outsideFractionOfChanged":0.0019,"insideMeanDelta":37.993,"insideFraction":0.0455}`; `d6c3b parity` mean 0,709, p95 2, max 9; `d6c3b local-noperson` `{"changed":32057,"outsideFractionOfChanged":0,"insideMeanDelta":67.729,"insideFraction":0.0479}`; `sizeSpreadPx` **0** ở mọi dòng kéo và vẽ; tốc độ (`draws`, `medianGapMs`) chỉ ghi nhận. Nếu có test hỏng: **ghi nguyên văn tên test, trình duyệt và lỗi, KHÔNG chạy lại để làm đẹp kết quả**, rồi báo BLOCKED (controller quyết định).
- [ ] **Bước 3: Kiểm log máy chủ** (`server.out`), sao chép `server.out` và `playwright.log` sang `target\review\g1d6c3b\` trước khi chạy bất kỳ lệnh e2e nào khác (chạy lại sẽ xóa): đếm `mat-khau`, `argon2`, `edp_session=` ở dạng giá trị (kỳ vọng **0**); đuôi RAW (**0**); `RAW_DECODE_LIMIT` (**0**); mã `5xx` (**0**); `status=` của các yêu cầu `/masks`, `/preview`, `theme-preview` (chỉ `200` và `304`). **Không chép dòng log nào chứa tên tệp.**
- [ ] **Bước 4: Báo cáo** trong tin nhắn: trạng thái, lệnh và mã thoát từng bước, so với kỳ vọng, các dòng đo nguyên văn, số đếm log, bộ nhớ ảo trống trước từng task, kích thước dist, băm 39 tệp.
