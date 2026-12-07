# GĐ1d19 Lô xử lý riêng từng ảnh — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:subagent-driven-development. Steps dùng `- [ ]`.

**Goal:** `POST /v1/batches` chạy chủ đề thích ứng và/hoặc câu yêu cầu cho từng ảnh riêng (ba pha), lưu revision `batch:<id>`, trang tiến độ và danh sách kết quả ở web.

**Architecture:** Bảng `batch`, `batch_item` (migration `0007`); một tác vụ nền `batch_runner` (một lô một lúc) đọc lô `queued/running` khi khởi động; pha 1 dùng lại `autoedit::process`, pha 2 `vision::describe`, pha 3 `ai_plan::plan`; ghi revision bằng hàm store mới nhận nhãn. Web: hộp thoại ở Thư viện, trang `/batches/:id`.

**Tech Stack:** Rust (axum, sqlx SQLite), React/TS.

**Spec:** `docs/superpowers/specs/2026-11-26-edp-gd1d19-per-image-batch-design.md`

## Global Constraints
- Không git; Write/Edit; PowerShell `. E:\tools\edp-env.ps1`; `CARGO_TARGET_DIR=E:\Project\EDP\target\d12` khi `edp-api.exe` của chủ dự án đang chạy.
- sqlx 0.9 chỉ nhận SQL tĩnh; mọi truy vấn ở tệp `store_*.rs`.
- Không gửi ảnh ra ngoài máy; không ghi câu lệnh, mô tả ảnh vào log.
- Giới hạn 25 ảnh mỗi lô (DEC-041), câu ≤ 300 ký tự (`clean_command`).
- Mọi test cũ đạt.

---

### Task 1: dữ liệu và API lô
**Files:** Create `crates/edp-api/migrations/0007_batches.sql`, `crates/edp-api/src/store_batches.rs`, `crates/edp-api/src/batches.rs`; Modify `routes.rs`, `lib.rs`, `store_images.rs` (xóa ảnh xóa `batch_item` theo khóa ngoại `ON DELETE CASCADE`), `store` (hàm ghi revision với nhãn tùy ý, như `finish_auto_edit_ok` nhưng nhãn `batch:<id>`).
- [ ] Bảng theo spec mục 3 (khóa ngoại tới `user`, `image`; chỉ mục theo `user_id`, `batch_id`).
- [ ] `POST /v1/batches` (422 `BATCH_INVALID` khi 0 hoặc > 25 ảnh, trùng ảnh, ảnh không phải của người dùng hoặc chưa `ready`, không có cả `theme_id` và `command`, chủ đề không tồn tại (`resolve_theme`), câu sai/tiêm lệnh), 202 `{batch_id}`; `GET /v1/batches` (20 gần nhất), `GET /v1/batches/{id}` (404 nếu của người khác), `POST /v1/batches/{id}/cancel`, `POST /v1/batches/{id}/items/{image_id}/retry` (tạo lô mới 1 ảnh cùng chủ đề và câu, trả `{batch_id}`). Mọi yêu cầu thay đổi cần `X-EDP-Request: 1` như các route khác.
- [ ] Test `tests/batches.rs` (không cần GPU): các nhánh 422/404/202, hủy, xóa ảnh xóa mục.

### Task 2: `batch_runner`
**Files:** Create `crates/edp-api/src/batch_run.rs`; Modify `lib.rs`/`main.rs` (khởi động tác vụ), `tasks.rs` nếu cần.
- [ ] Vòng: lấy lô `queued` cũ nhất (hoặc `running` khi khởi động lại) → `running`; **pha 1** mỗi mục chưa xong: nếu có chủ đề: `autoedit::process` (giải mã lại, chủ đề thích ứng, thumbnail) → Recipe A; không có: Recipe đã lưu (hoặc `preview::base_recipe(proxy)`); lưu Recipe A tạm trong `report_json.theme`; **pha 2** (có câu và có mô hình thị giác): `vision::describe` cho mọi mục; **pha 3** (có câu): mỗi mục `ai_plan::plan` với proxy, Recipe A, mô tả, người (`people_cached`), mặt nạ → Recipe B; **ghi** revision `batch:<id>` (Recipe cuối), thumbnail mới (CPU, như `autoedit.rs`), `report_json` theo spec mục 3 (`theme`, `adapt`, `vision`, `ai` {understood, sliders, effects, checks, outside_warning}, `attention`). Lỗi một mục: `failed` + mã, đi tiếp. Hủy: cờ kiểm giữa các mục và truyền vào `autoedit::process`. Chiếm một chỗ giải mã của hàng đợi (dùng chung semaphore giải mã hiện có) trong pha 1.
- [ ] `attention` gồm: `checks` có `fail`; `adapt.out_of_range` không rỗng; `outside_warning`; câu nói tới da/người mà ảnh không có người ("không áp dụng được phần da"); thiếu mô hình thị giác.
- [ ] Test (cần RAW, mô hình mặt nạ, `EDP_RAW_CLI`; mô hình ngôn ngữ giả qua `EDP_LLM_BASE_URL`): lô 2 ảnh có chủ đề → 2 revision `batch:`, Recipe khác nhau; lô có câu (máy chủ giả trả "skin exposure increase") → ảnh có người có lớp da tăng, ảnh không người có `attention`; khởi động lại giữa lô tiếp tục; hủy.

### Task 3: giao diện
**Files:** `web/src/api/batches.ts`, `web/src/library/BatchDialog.tsx`, `web/src/batch/BatchScreen.tsx` (+ route), `LibraryScreen` (nút **Edit selected (N)**, danh sách lô gần đây), i18n EN/VI, Vitest, e2e `web/e2e/d19.spec.ts` (tag `[d19]`).
- [ ] Theo spec mục 5; trạng thái lô hỏi lại mỗi 2 s (`usePolled`); mỗi mục là dòng gọn mở rộng được (theo GĐ1d16); Export all dùng `/v1/exports`.
- [ ] e2e: 3 ảnh, câu "làm da sáng hơn một chút", chờ xong, mở một ảnh vào Editor (Recipe là revision của lô), Re-run một ảnh, Export all ra ZIP; axe 0 serious/critical.

### Task 4 (controller): AC-FR-041-01/02 trên ảnh thật, thời gian mỗi ảnh, tài liệu.
