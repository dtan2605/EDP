# GĐ1d24 Thư viện hai tab và gộp ảnh theo lô — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:subagent-driven-development. Steps dùng `- [ ]`.

**Goal:** Cài CR-009 trên baseline v0.16 nháp: Thư viện hai tab (`/library` Chỉnh ảnh, `/library/all` Tất cả ảnh), gộp ảnh cùng lô thành một thẻ ở máy chủ, thẻ lô có số ảnh và mở được danh sách ảnh của lô, quay lại lô từ màn kết quả.

**Architecture:** `edp-api` thêm module đọc `library` (một endpoint `GET /v1/library` gộp lô, hai nhóm, con trỏ riêng) và một trường `batch` trong `GET /v1/images/{id}`. `web/` thêm hai đường dẫn, thanh tab, thẻ lô và liên kết quay lại lô. Không đổi engine, Recipe, WASM, `edp-auto`, migration hay định dạng xuất.

**Tech Stack:** Rust (axum 0.8.9, sqlx 0.9 SQLite), React 19 + TypeScript, Vitest, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-04-edp-gd1d24-library-tabs-design.md`

**Trạng thái thực thi:** Task 1–2 và máy chủ đã đạt; web Task 3–5 đã triển khai; Vitest CR-009 và kiểm tra máy chủ đã đạt. Task 6 cập nhật e2e cũ, Task 7 chạy Playwright thật và Task 8 xác nhận bằng máy chủ thử còn PENDING_OWNER.

## Global Constraints

- Không git, không commit. Dùng công cụ Write/Edit (không `Set-Content -Encoding utf8`/`Out-File` cho `.md`, `.py`, `.csv`).
- Mọi lệnh cargo: `. E:\tools\edp-env.ps1` trước. Nếu `edp-api.exe` của chủ dự án đang chạy (máy chủ thử), đặt `CARGO_TARGET_DIR=E:\Project\EDP\target\d12` hoặc dừng tiến trình đó sau khi xin phép.
- Không thêm gói phụ thuộc mới (NFR-016 không đổi).
- Test máy chủ không cần GPU/RAW; e2e thật cần `EDP_RAW_CLI`, `EDP_AUTO_CLI`, mô hình, RAW mẫu như các lượt trước.
- Nhãn `GĐ1d24` trong chú thích mã và tài liệu.
- Chỉ đọc dữ liệu của người dùng đang đăng nhập (DEC-022).

---

## Task 1 — Máy chủ: truy vấn gộp lô và `GET /v1/library`

**Files:** `crates/edp-api/src/store_library.rs` (mới), `crates/edp-api/src/library.rs` (mới), `crates/edp-api/src/lib.rs`, `crates/edp-api/src/routes.rs`, `crates/edp-api/tests/library.rs` (mới).

- [x] 1.1 `store_library.rs`: thêm kiểu `LibraryItemRow { kind: "image"|"batch", image: ImageRow, image_ids: Vec<String>, batch: Option<LibraryBatch> }`, `LibraryBatch { id, total, done, failed, status, created_at }`, `LibraryPage { total_images, total_items, items, next_cursor }`.
- [x] 1.2 Viết hàm `list_library(user_id, group: "edited"|"fresh", cursor: Option<(&str,&str)>, limit) -> Vec<(group_key, sort, image_id)>` theo đúng spec mục 2.3 và 2.4: CTE `member` (ảnh + `revision` + `edited_at` + `group_key` lấy lô mới nhất theo `batch.created_at DESC, batch.rowid DESC`), `grp` (gom, `edited = MAX(revision>=1)`, `sort_edited = MAX(edited_at)` với ảnh `revision>=1`, `sort_fresh = MAX(created_at)`, `n_images`), `rep` (`ROW_NUMBER()` chọn ảnh đại diện: ưu tiên `revision>=1`, rồi `COALESCE(edited_at, created_at) DESC`, `id DESC`). Lọc nhóm, con trỏ `<` theo `(sort, group_key)`, `ORDER BY sort DESC, group_key DESC`, `LIMIT limit+1`.
- [x] 1.3 Hai hàm đếm cho mỗi nhóm: `total_items` (`COUNT(DISTINCT group_key)`) và `total_images` (`COUNT(*)`).
- [x] 1.4 Lấy dữ liệu hiển thị: một truy vấn `SELECT img_cols!() FROM image WHERE id IN (…)` cho các ảnh đại diện (giữ thứ tự theo danh sách id trong Rust); một truy vấn cho `image_ids` của các lô (`SELECT batch_id, image_id FROM batch_item WHERE batch_id IN (…) ORDER BY batch_id, position`); một truy vấn cho thông tin lô (`batch` + `COUNT`/`SUM(status='done')`/`SUM(status='failed')` từ `batch_item`, đếm lại theo spec).
- [x] 1.5 Con trỏ: hàm `parse_cursor(s) -> Option<(String, String)>` tách tại `_` đầu tiên, kiểm `sort` parse được bằng `crate::clock::parse` và `group_key` bắt đầu `b:` hoặc `i:`; sai → `ApiError::bad_request("BAD_QUERY", …)`. `next_cursor` chỉ trả khi còn mục.
- [x] 1.6 `library.rs`: handler `get_library(State, ActiveUser, Query) -> Json<Value>`; `limit` mặc định 50, kẹp 1…100; đọc `edited_cursor`, `fresh_cursor`; trả đúng JSON spec 2.4 (mục lô có `batch`, mục ảnh lẻ `batch: null`). Đăng ký route `GET /v1/library` trong `routes.rs`; thêm module vào `lib.rs`.
- [x] 1.7 Test `tests/library.rs` theo spec mục 5.1: dùng helper tạo người dùng/ảnh/lô như `tests/previews.rs` (ảnh giả `status=ready`, `recipe_revision` bằng SQL); ca gộp lô, nhóm `edited` khi một ảnh có Recipe, ảnh đại diện, thứ tự, con trỏ (đặt lô vắt qua trang với `limit=1`), nhiều lô, xóa ảnh, lọc người dùng, con trỏ sai 422 (`BAD_QUERY`, theo quy ước API hiện có).
- [x] 1.8 `cargo test -p edp-api --lib --test library` đạt.

## Task 2 — Máy chủ: `batch` trong chi tiết ảnh

**Files:** `crates/edp-api/src/store_batches.rs`, `crates/edp-api/src/images.rs`, `crates/edp-api/tests/library.rs`.

- [x] 2.1 `store_batches.rs`: `latest_batch_of_image(user_id, image_id) -> Option<LibraryBatch>` (lô mới nhất chứa ảnh; `total/done/failed` đếm lại từ `batch_item`).
- [x] 2.2 `images.rs::get_one`: sau `image_json`, chèn `"batch": … | null`. Không đổi `image_json`, không đổi `GET /v1/images`.
- [x] 2.3 Test trong `tests/library.rs`: ảnh trong lô → `batch.id` đúng và `total`; ảnh không thuộc lô → `null`; ảnh người khác → 404.

## Task 3 — Web: kiểu dữ liệu, API client, hook Thư viện

**Files:** `web/src/api/library.ts` (mới), `web/src/api/images.ts`, `web/src/state/useLibrary.ts`, `web/src/state/uploadQueue.ts` (nếu cần), `web/tests/d24.test.tsx` (mới).

- [ ] 3.1 `api/library.ts`: kiểu `LibraryItem`, `LibraryBatch`, `LibraryPage`, `LibraryResponse`; `getLibrary({ limit, editedCursor, freshCursor })` gọi `GET /v1/library` (mã hóa con trỏ). Thêm `batch?: { id, total, status } | null` vào `ImageItem`.
- [ ] 3.2 `useLibrary` phiên bản mới: giữ `selected`, `offline`, `remove`, `retry`; thay `items/cursor/hasMore` bằng `edited/fresh` (mỗi nhóm `items`, `nextCursor`, `totalImages`, `totalItems`), `reload()`, `loadMore('edited'|'fresh')`, `status`, `loadError`, `toggleBatch(item)`, `toggleAll(ids)`.
- [ ] 3.3 **Theo dõi tiến trình tại chỗ (không tải lại cả trang):** mỗi 3 giây, với mục ảnh `status` là `queued`/`processing` gọi `getImage(id)` và thay `image`; với mục lô `batch.status` là `queued`/`running` gọi `getBatch(id)` và thay `batch`. Dừng khi không còn mục chờ. Không đụng thứ tự hay phân trang đã tải.
- [ ] 3.4 Đếm ảnh tải lên trong phiên: `useLibrary` giữ `uploaded: number` và `dismissNotice()`; `LibraryScreen` tăng khi `UploadQueue` nhận ảnh (202) và gọi `reload()` để cập nhật `fresh`; dòng báo hiện khi `uploaded > 0`.
- [ ] 3.5 Giữ `PAGE_SIZE = 50`; xóa `addImage`/`isContinue`/`CONTINUE_LIMIT` nếu không còn dùng (rà `web/src` trước khi xóa).
- [ ] 3.6 Vitest cho hook/API client bằng `fetch` giả: hai nhóm + con trỏ riêng, `loadMore` chỉ nối nhóm được gọi, toggle lô thêm/xóa toàn bộ `image_ids`, poll cập nhật tại chỗ.

## Task 4 — Web: thanh tab, tab Chỉnh ảnh, tab Tất cả ảnh

**Files:** `web/src/screens/LibraryScreen.tsx`, `web/src/library/LibraryTabs.tsx` (mới), `web/src/library/EditingTab.tsx` (mới), `web/src/library/AllPhotosTab.tsx` (mới), `web/src/library/BatchCard.tsx` (mới), `web/src/library/MergedCard.tsx` (mới), `web/src/library/ContinueSection.tsx`, `web/src/library/NewPhotosSection.tsx`, `web/src/library/RecentBatches.tsx`, `web/src/components/ImageCard.tsx`, `web/src/App.tsx`, `web/src/i18n/en.json`, `web/src/i18n/vi.json`, `web/src/styles.css`.

- [ ] 4.1 `App.tsx`: hai route cùng `RequireAuth`: `/library` → `<LibraryScreen tab="editing" />`, `/library/all` → `<LibraryScreen tab="all" />`. Route `*` vẫn về `/library`.
- [ ] 4.2 `LibraryTabs`: nav `aria-label="Library sections"` (VI: "Các mục Thư viện"), hai liên kết `Editing` / `All photos` (VI: `Chỉnh ảnh` / `Tất cả ảnh`), `aria-current="page"` cho tab đang mở. Không phải tabpanel.
- [ ] 4.3 `LibraryScreen`: đầu trang chung (tiêu đề, đếm `edited.totalImages + fresh.totalImages`), `LibraryTabs`, rồi `EditingTab` hoặc `AllPhotosTab`; `ConfirmDialog` xóa, `SelectionBar`, `BatchDialog` dùng chung; `RecentBatches` chỉ ở tab Chỉnh ảnh (spec 3.2 mục 6, đề xuất).
- [ ] 4.4 `EditingTab`: `UploadZone` + `UploadList`; dòng báo ảnh mới (`banner`, liên kết `/library/all`, nút đóng); `Continue editing` tối đa 5 thẻ gộp (không còn "Show all"); liên kết lớn "All photos (N)" → `/library/all`; trạng thái trống giữ câu cũ. Vẫn dùng `data-testid="file-input"` và `region` tên "Continue editing".
- [ ] 4.5 `AllPhotosTab`: hai khu `In progress` (`continue.title`) và `Not edited yet` (khóa mới), mỗi khu lưới `MergedCard`, "Select all in this section", "Load more" khi `nextCursor`; khu trống câu ngắn; cả hai trống `EmptyState`.
- [ ] 4.6 `MergedCard`: `kind=image` → `ImageCard` hiện có (ảnh đã chỉnh dùng biến thể Continue: Open/Change theme; ảnh chưa chỉnh: Choose theme/Retry/Delete). `kind=batch` → `BatchCard`.
- [ ] 4.7 `BatchCard`: thumbnail ảnh đại diện (`?r=revision`), huy hiệu `{n} photos`, dòng "Batch · {ngày}" và tên chủ đề nếu có, dòng trạng thái lô (Queued / Processing x/y / Finished / Finished · n failed / Cancelled), liên kết phủ toàn thẻ tới `/batches/:id` với tên truy cập "Open batch of {n} photos"; hộp chọn trên lớp phủ chọn cả lô (đủ/một phần/`indeterminate`); `data-kind="batch"`, `data-batch-id`, `data-status` theo ảnh đại diện; giữ lớp `.card`.
- [ ] 4.8 i18n EN + VI cho mọi khóa mới (tab, khu, thẻ lô, dòng báo, nút); VI do trợ lý viết, ghi trong kết quả.
- [ ] 4.9 CSS: thanh tab, huy hiệu số ảnh, liên kết phủ (stretched link), lưới hai khu; không cuộn ngang 768/1024/1280/1440; thanh chọn vẫn dính.
- [ ] 4.10 Rà mọi chỗ dùng `useLibrary` (`LibraryScreen`, `BatchDialog`, `SelectionBar`, test) và cập nhật.

## Task 5 — Web: quay lại lô từ màn kết quả

**Files:** `web/src/components/BatchBackLink.tsx` (mới), `web/src/components/ServerPreview.tsx`, `web/src/editor/EditorWorkspace.tsx`, `web/src/screens/ResultScreen.tsx`, `web/src/i18n/{en,vi}.json`.

- [ ] 5.1 `BatchBackLink`: khi `image.batch` khác null, hiện `Link` "Back to batch (N)" → `/batches/:id` (icon `Images` hoặc `Layers`); `null` thì không render gì.
- [ ] 5.2 `EditorWorkspace`: đặt cạnh liên kết "Change theme" trong dòng chủ đề (thẻ Ask AI) — luôn thấy khi mở ảnh thuộc lô.
- [ ] 5.3 `ServerPreview`: đặt trong `side-actions` cạnh "Change theme" để bản không WebGPU cũng có.
- [ ] 5.4 Không thêm vào `ThemeScreen` (spec 3.5).
- [ ] 5.5 Vitest: ảnh có `batch` hiện liên kết đúng URL; không có thì không hiện.

## Task 6 — Cập nhật e2e cũ

**Files:** `web/e2e/helpers.ts`, các `web/e2e/*.spec.ts` có `setInputFiles` và đếm `.card`/bấm "Choose theme" ở `/library`.

- [x] 6.1 Thêm helper `openAllPhotos` cho luồng cần danh sách đầy đủ.
- [x] 6.2 Các e2e upload cũ đã chuyển sang `/library/all` trước khi đếm thẻ hoặc mở ảnh; `/library` vẫn được giữ cho ô tải lên và tab Editing.
- [x] 6.3 Ở `d6b`, luồng quay lại thư viện dùng `/library/all` khi cần thấy ảnh chưa chỉnh.
- [x] 6.4 Ghi nhận lý do chuyển tab trong kết quả thực thi; các tệp e2e đã sửa giữ cùng quy tắc chuyển tab.
- [x] 6.5 `npx playwright test --list` đạt 118 test ở Chrome/Edge.

## Task 7 — E2E mới `d24.spec.ts` và axe

**Files:** `web/e2e/d24.spec.ts` (mới).

- [x] 7.1 Bài d24: tải 2 RAW, tạo một lô, mở lô, mở Editor và kiểm tra `Back to batch (2)`; Chrome và Edge đều đạt, axe không có serious/critical.
- [x] 7.2 Tab Editing được kiểm tra trong cùng bài; ảnh chụp và axe đạt sau khi quay lại `/library`.
- [x] 7.3 Dùng `page.setDefaultTimeout(60_000)` và tag `[d24]`.
- [x] 7.4 Ảnh chụp hai tab có batch đã ghi vào `target/review/g1d24/`.

## Task 8 — Chạy kiểm thử và tài liệu

**Files:** `docs/api/openapi.yaml`, `docs/data/data-model.md`, `docs/gd1/GD1d24-results.md`, `docs/gd1/GD1d24-huong-dan-duyet-thu-vien-hai-tab.md`, `CLAUDE.md`.

- [x] 8.1 `cargo test -p edp-api --lib --test library --test previews` đạt: 88 lib + 8 library + 26 previews.
- [x] 8.2 `npm run typecheck`, Vitest 837/837, build web, d24 Chrome 1/1 và Edge 1/1; axe nằm trong bài.
- [ ] 8.3 Chạy bộ e2e web đầy đủ một lần nếu thời gian cho phép: `tools\web\run_e2e_web.ps1 -RawCount 3` (Chrome và Edge), ghi số bài đạt vào kết quả.
- [x] 8.4 `docs/api/openapi.yaml` đã ghi path `GET /v1/library` và trường `batch`.
- [x] 8.5 `docs/data/data-model.md` đã ghi chú GĐ1d24, không đổi bảng.
- [x] 8.6 `GD1d24-results.md` đã ghi số test, số ảnh/lô e2e, lỗi tìm được và giới hạn.
- [x] 8.7 Hướng dẫn duyệt bằng mắt tiếng Việt đã được viết, gồm các điểm PENDING_OWNER.
- [x] 8.8 `CLAUDE.md` đã cập nhật bản đồ GĐ1d24 và liên kết tài liệu.

---

## Ghi chú cho người thực thi

- Thẻ lô phải chọn được cả lô nhưng hộp chọn không kích hoạt liên kết phủ: dùng `position: relative` cho thẻ, liên kết `::after` phủ, hộp chọn `position: relative; z-index: 1`.
- Poll tại chỗ (Task 3.3) không được ghi đè `nextCursor`/danh sách đã "Load more".
- `GET /v1/library` không thuộc lớp rate limit `write`/`ai`/`export`; không thêm vào `X-EDP-Request` (chỉ đọc).
- Nếu `GET /v1/library` chậm trên thư viện mẫu (đo ở Task 8.6), ghi số thật, không tự thêm bảng đệm trong lát này.
- Mọi thay đổi giao diện phải giữ `.card`, `data-status`, `data-testid="file-input"`, tên truy cập `Open ` + tên tệp.
