# GĐ1d9b Vùng Tóc — Implementation Plan

> **ĐÃ GỠ 2026-11-24 theo yêu cầu của chủ dự án ("bỏ phần tóc"), thực hiện ở GĐ1d10 Task 1.** Tài liệu giữ lại để lưu lịch sử; mã đã hoàn tác về trạng thái sau GĐ1d9a (`EDPMASKS` version 2).

> **For agentic workers:** superpowers:subagent-driven-development; mã do Haiku 5.5 viết, controller duyệt và chạy lại (CLAUDE.md quy tắc 5).

**Goal:** thêm vùng "Tóc" (lớp 1 của model mặt nạ hiện có) đi **y hệt** vùng Quần áo của GĐ1d9a.

**Spec:** docs/superpowers/specs/2026-11-23-edp-gd1d9b-hair-region-design.md (H1 đến H7). **Mẫu để làm theo:** mọi chỗ đã có `clothes` / `Clothes` (grep không phân biệt hoa thường trên `crates`, `web/src`, `web/tests`, `web/e2e`, `docs/api`, `docs/specs`); trừ lớp `auto-clothes` do chủ đề thêm (**Tóc không có `auto-hair`**) và `ai_edit` (không đổi).

## Global Constraints

- Không thêm gói. Không git. Chú thích tiếng Việt, tên mã tiếng Anh. Không đổi prompt, schema, bộ đo của chế độ AI (d8a).
- Không có máy chủ thử đang chạy: build vào `target` mặc định được. Mọi `cargo` trong PowerShell: `. E:\tools\edp-env.ps1; Set-Location E:\Project\EDP`, dùng `-j 2`, chuyển đầu ra vào tệp rồi đọc. `npm` và `vitest` chạy từ `E:\Project\EDP\web` viết hoa, `$env:npm_config_cache='E:\tools\npm-cache'`.
- Chỉ chạy các bộ test nêu trong task; không chạy `cargo test --workspace`. Bộ nhớ ảo trống dưới 4 GB thì dừng và báo BLOCKED.
- Ghi tệp bằng Write/Edit.

---

### Task 1: Rust

**Files:** `crates/edp-mask/src/lib.rs` (+ `tests/mask.rs`), `crates/edp-core/src/layers.rs`, `crates/edp-core/src/mask_resolve.rs`, `docs/specs/recipe.schema.json`, `crates/edp-api/src/preview.rs`, `crates/edp-api/src/previews.rs` (+ `tests/previews.rs`), `crates/edp-auto/src/render.rs`, `crates/edp-wasm/src/editor.rs`, `docs/api/openapi.yaml`, `crates/edp-engine/src/reference/layers.rs` (test), `crates/edp-theme` (chỉ nơi dựng `SubjectMasks`/`MaskSet` cần thêm trường `hair`; **không** thêm lớp `auto-hair`).

1. `SubjectMasks` thêm `hair` = softmax p(lớp 1), cùng kiểu và kẹp như `clothes`.
2. `MaskType::Hair` (JSON `hair`), `mask_key` `"hair"`, `needs_ai_mask`, `mask_resolve`, schema enum.
3. `encode_masks` ghi **version 3**, `count = 4`, thứ tự `skin`, `person`, `clothes`, `hair`; `decode_masks` chỉ nhận version 3 và trả cả bốn mặt phẳng; khóa đệm `masks-v3-ev<mask_ev>`.
4. `layer_masks` (api) và nơi tương ứng ở `edp-auto`, `edp-wasm`: thêm khóa `"hair"` (trực tiếp, không đảo). `Editor::set_masks(width, height, skin, person, clothes, hair)`. Không dựng WASM ở task này; báo chữ ký mới.
5. Test: (a) `soft_masks` logit tổng hợp: ô lớp 1 → `hair` > 0,99, `clothes` ≈ 0, `skin`/`person` như cũ; (b) `MaskType::Hair` khứ hồi JSON, `mask_key`, `needs_ai_mask`; (c) schema chấp nhận `"hair"`; (d) encode/decode version 3 khứ hồi bốn mặt phẳng, version 2 bị từ chối; (e) test `/masks` cập nhật (header version 3, bốn mặt phẳng); (f) engine CPU tham chiếu: lớp `Hair` + `adjust.exposure` đổi điểm ảnh đúng trong vùng.
6. Chạy: `cargo test -j 2 -p edp-mask -p edp-core -p edp-theme --lib`, `cargo test -j 2 -p edp-mask --test mask`, `cargo test -j 2 -p edp-api --lib --test previews --test themes --test ai_edit --test generate`, `cargo test -j 2 -p edp-engine --lib` (bộ nào đòi biến môi trường thì báo rõ), `cargo build -j 2 -p edp-auto` và `cargo check -j 2 -p edp-wasm --target wasm32-unknown-unknown`.

### Task 2: Web (sau khi controller dựng lại WASM)

**Files:** `web/src/editor/regions.ts`, `RegionOverlay.tsx`, `ScopeBar.tsx` (nếu có), `EditorWorkspace.tsx`, `useEditorSession.ts`, `engine.tsx`, `f16.ts`, `commands/lexicon.ts`, `commands/interpret.ts`, `web/src/i18n/{en,vi}.json`, `web/src/styles/components.css`, test trong `web/tests/`, `web/e2e/d6c3a.spec.ts` (số nút phạm vi 5 → 6), `web/e2e/d9a.spec.ts` (nếu khẳng định số nút).

1. `REGIONS` thêm `hair`: đi y hệt `clothes` (mã lớp tạo mới, kiểu mặt nạ `hair`, lấy từ mặt phẳng `hair`, khóa khi không có người, `needsAiMasks`).
2. Bộ chọn phạm vi 6 nút; **Hair** (VI **Tóc**); lớp phủ màu riêng khác bốn màu hiện có, đạt tương phản như các màu cũ.
3. Bộ giải `EDPMASKS`: chỉ version 3, bốn mặt phẳng; chuyển `hair` vào `Editor.set_masks` theo chữ ký mới (đọc `web/src/wasm/pkg/edp_wasm.d.ts`).
4. Lệnh từ khóa: cụm vùng `hair` (không dấu, chuẩn hóa): `toc`, `mai toc`, `kieu toc`, `hair`, `hairstyle`; `CmdScope`/`CmdRegion` thêm `hair`; `AiEdit`/`ai_edit` GIỮ NGUYÊN. Ví dụ "tóc tối hơn", "make the hair darker" → vùng Tóc, Exposure −.
5. i18n EN và VI đủ cặp, kể cả chuỗi "không có người" nếu liệt kê tên vùng.
6. Test Vitest: bộ giải version 3 (version 2 bị từ chối), 6 nút và chọn Hair tạo lớp `hair` + Undo, khóa khi không có người, lệnh "tóc tối hơn" và "make the hair darker", i18n EN = VI; mọi test cũ đạt (ghi số trước và sau; cập nhật test cũ đang khẳng định 5 nút: chỉ đổi con số); `npx tsc --noEmit`, `npm test`, `npx vite build`.

### Task 3 (controller): WASM, e2e, tài liệu

- [ ] `npm run build:wasm`; chạy Task 2; dựng `edp-auto` release; `web/e2e/d9b.spec.ts`; hồi quy d6c3a, d6c3b, d9a; kiểm cổng trống trước khi chạy.
- [ ] `GD1d9b-results.md`, `GD1d9b-huong-dan-duyet-toc.md`, `docs/specs/text-commands.md`, `docs/ml/mask-ai.md`, `models/MODEL.md`, CLAUDE.md, bộ nhớ.
