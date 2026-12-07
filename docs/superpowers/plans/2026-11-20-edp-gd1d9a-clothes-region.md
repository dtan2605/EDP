# GĐ1d9a Vùng Quần áo — Implementation Plan

> **For agentic workers:** superpowers:subagent-driven-development; mã do Haiku 5.5 viết, controller duyệt và chạy lại (CLAUDE.md quy tắc 5).

**Goal:** thêm vùng "Quần áo" (lớp 4 của model mặt nạ hiện có) đi đúng đường của Da và Nền: Rust, nhị phân mặt nạ, WASM, giao diện.

**Spec:** docs/superpowers/specs/2026-11-20-edp-gd1d9a-clothes-region-design.md (C1 đến C7, mục 2, 3). **Số đo nền:** docs/spikes/S-13-results.md.

## Global Constraints

- Không thêm gói (Cargo.lock, package.json không đổi). Không git. Chú thích tiếng Việt, tên mã tiếng Anh. Chỉ lớp 4 của model (không lớp 5, không tóc). Không đổi prompt, schema, bộ đo của chế độ AI (d8a); `ai_edit.rs` và `AiEdit` **không** thêm `clothes`.
- Máy chủ thử của chủ dự án (`edp-api.exe`) có thể đang chạy: **không dừng**, **không build vào `target\debug`**. Mọi `cargo` trong PowerShell: `. E:\tools\edp-env.ps1; $env:CARGO_TARGET_DIR='E:\Project\EDP\target\d7c-test'; Set-Location E:\Project\EDP`, dùng `-j 2`, chuyển đầu ra vào tệp rồi đọc (stderr cargo làm PowerShell báo lỗi giả). `npm` và `vitest` chạy từ `E:\Project\EDP\web` viết hoa, `$env:npm_config_cache='E:\tools\npm-cache'`.
- Test cần GPU (`edp-engine` ca GPU) hoặc RAW/mô hình có thể bị bỏ qua hay đòi biến môi trường: chỉ chạy các bộ nêu trong task; không chạy `cargo test --workspace`.
- Bộ nhớ ảo trống dưới 4 GB thì dừng và báo BLOCKED.
- Ghi tệp bằng Write/Edit.

---

### Task 1: Rust

**Files (đọc kỹ trước khi sửa; dùng `grep` tìm mọi nơi dựng `SubjectMasks`, `MaskType`, `decode_masks`, `encode_masks`, `layer_masks`):**
- `crates/edp-mask/src/lib.rs` (`soft_masks`, thêm trường `clothes`), `crates/edp-core/src/layers.rs` (`SubjectMasks`, `MaskType::Clothes`, `mask_key`, `needs_ai_mask`), `crates/edp-core/src/mask_resolve.rs` (ánh xạ kiểu → khóa), `docs/specs/recipe.schema.json` (enum `mask.type`), `crates/edp-api/src/preview.rs` (`layer_masks`, `encode_masks`, `decode_masks`), `crates/edp-api/src/previews.rs` (khóa đệm `/masks`), `crates/edp-auto/src/*` (nơi dựng mặt nạ lớp khi render), `crates/edp-wasm/src/editor.rs` (`set_masks`), `docs/api/openapi.yaml` (mô tả định dạng `EDPMASKS`), cùng mọi test và ví dụ dựng `SubjectMasks`.

**Yêu cầu:**
1. `SubjectMasks { skin, person, clothes }`; `soft_masks` thêm `clothes` = softmax p(lớp 4), cùng kiểu và kẹp như `skin`/`person`.
2. `MaskType::Clothes` (JSON `clothes`); `Layer::mask_key()` trả `"clothes"`; mọi chỗ coi Skin/Background/Subject là mặt nạ AI (`needs_ai_mask`, `mask_resolve` khóa nền, `edp-auto`, `edp-wasm`, `previews`) coi cả `Clothes` là mặt nạ AI; schema `recipe.schema.json` thêm `clothes`.
3. `encode_masks` ghi **version 2**, `count = 3`, thứ tự `skin`, `person`, `clothes`; `decode_masks` chỉ nhận version 2 và trả cả ba mặt phẳng (đổi kiểu trả về thành struct hoặc bộ ba mặt phẳng; cập nhật mọi nơi dùng, gồm test). `/masks`: khóa đệm `masks-v2-ev<mask_ev>` (không dùng tệp đệm cũ).
4. `layer_masks` (api) và nơi tương ứng ở `edp-auto`, `edp-wasm`: thêm khóa `"clothes"` (mặt nạ trực tiếp, không đảo). `Editor::set_masks` nhận thêm mặt phẳng `clothes` (đọc chữ ký hiện tại và mở rộng; giữ thứ tự tham số nhất quán: skin, person, clothes; cập nhật `web/src/wasm/pkg` KHÔNG làm ở task này: báo trong báo cáo chữ ký mới).
5. **Test:** (a) `soft_masks` trên logit tổng hợp: ô thuộc lớp 4 → `clothes` > 0,99 và `skin`, `person` đúng như cũ (person ≈ 1); ô lớp 0 → `clothes` ≈ 0; (b) `MaskType::Clothes` khứ hồi JSON, `mask_key`, `needs_ai_mask`; (c) schema chấp nhận `"type": "clothes"` (nếu có test schema hiện có); (d) `encode`/`decode` version 2 khứ hồi ba mặt phẳng, version 1 hoặc `count` 2 bị từ chối; (e) test `/masks` hiện có cập nhật theo định dạng mới (header version 2, ba mặt phẳng); (f) engine CPU tham chiếu: Recipe có lớp `Clothes` (adjust.exposure) với `LayerMasks` khóa `"clothes"` đổi điểm ảnh đúng trong vùng (mẫu: test `reference/layers.rs` hiện có).
6. Chạy: `cargo test -j 2 -p edp-mask -p edp-core -p edp-api --lib` cộng `--test previews --test ai_edit --test generate --test themes` của edp-api, và `cargo test -j 2 -p edp-engine --lib` (chỉ bộ `lib`; nếu bộ nào đòi biến môi trường hoặc GPU thì báo rõ và bỏ qua), và `cargo build -j 2 -p edp-auto -p edp-wasm` (kiểm biên dịch; `edp-wasm` có thể chỉ build cho `wasm32-unknown-unknown`: nếu không build được bằng lệnh này thì dùng `cargo check -p edp-wasm --target wasm32-unknown-unknown`).

- [ ] Làm theo thứ tự: edp-mask + edp-core (+ test) → edp-api (+ test) → edp-auto, edp-wasm → openapi.

### Task 1b: Chủ đề tự thêm lớp `auto-clothes` (spec C7; làm sau Task 1, cùng subagent)

**Files:** `crates/edp-theme/src/apply.rs` (`apply_subject` quanh các dòng thêm `auto-skin` và `auto-background`; `SubjectInfo`), `crates/edp-theme/src/tests.rs`, `crates/edp-api/src/autoedit.rs` (JSON `subject` của kết quả), `crates/edp-auto/src/report.rs` và `summary.csv` (nếu có cột `layers`), cùng mọi test đếm số lớp.

1. Khi `person_fraction ≥ min_person_fraction` (đã qua cổng hiện có), luôn thêm `layer("auto-clothes", "Quần áo (tự động)", MaskType::Clothes, LayerAdjust::default())` vào `layers` (sau `auto-skin` và `auto-background`) và `result.masks.insert("clothes", masks.clothes.clone())`. Không thêm tham số `subject` mới, không đổi `theme.json`, không đổi `version` chủ đề.
2. `SubjectInfo` thêm `clothes_layer: bool` (true khi đã thêm); báo cáo JSON `subject` (api `autoedit.rs`, `edp-auto` `report.rs`) có `clothes_layer`; cập nhật mọi nơi dựng `SubjectInfo`.
3. Test: ảnh có người (mặt nạ tổng hợp) → Recipe có `auto-clothes` đúng kiểu, `adjust` toàn 0, mặt nạ `clothes` trong kết quả; ảnh dưới ngưỡng người → không có lớp; chủ đề không có `subject` → không có lớp; chủ đề cá nhân (qua `personal_theme`) → có; **render CPU tham chiếu có và không có lớp trung tính cho cùng ảnh giống từng bit**; cập nhật mọi test hiện có đang khẳng định số lớp hoặc thứ tự lớp (đọc kỹ từng test hỏng, chỉ đổi con số kỳ vọng, không nới điều kiện khác).
4. Chạy lại: `cargo test -j 2 -p edp-theme -p edp-core -p edp-mask --lib` và `cargo test -j 2 -p edp-api --lib --test themes --test previews`; kiểm biên dịch `edp-auto`.

### Task 2: Web (làm sau Task 1; controller dựng lại WASM trước)

**Files:** `web/src/editor/regions.ts`, `RegionOverlay.tsx`, `ScopeBar.tsx`, `RegionPanel.tsx` (nếu có chuỗi riêng), `EditorWorkspace.tsx`, `useEditorSession.ts` (nạp mặt nạ), `engine.tsx`, `f16.ts` (bộ giải `EDPMASKS` version 2, 3 mặt phẳng), `web/src/editor/commands/lexicon.ts` và `interpret.ts` (`CmdScope`, `CmdRegion`), `web/src/i18n/en.json` + `vi.json`, `web/src/styles/components.css` (màu lớp phủ), test trong `web/tests/`.

**Yêu cầu:** (đọc `regions.ts`, `ScopeBar.tsx`, `RegionOverlay.tsx`, `f16.ts`, `engine.tsx`, `useEditorSession.ts`; vùng Quần áo đi **y hệt** Da và Nền)
1. `REGIONS = ['skin', 'background', 'subject', 'clothes']`; mã lớp tạo mới cho vùng (theo mẫu của `skin`: ví dụ `auto-skin` → dùng mã tương ứng `region-clothes` nếu mẫu đang dùng tiền tố khác thì theo mẫu), kiểu mặt nạ `clothes`, lấy mặt nạ từ mặt phẳng `clothes`; khóa khi ảnh không có người như Da; `needsAiMasks`/`aiNeeded` tính cả vùng Clothes.
2. Bộ chọn phạm vi có **Clothes** (VI **Quần áo**); lớp phủ có màu riêng đạt tương phản như các màu hiện có.
3. Bộ giải `EDPMASKS`: chỉ version 2, ba mặt phẳng `skin`, `person`, `clothes`; chuyển `clothes` vào `Editor.set_masks` theo chữ ký mới (đọc `web/src/wasm/pkg/edp_wasm.d.ts` sau khi controller dựng lại WASM).
4. Lệnh từ khóa: thêm cụm vùng `clothes` (không dấu, chuẩn hóa): `ao`, `quan ao`, `trang phuc`, `clothes`, `clothing`, `shirt`, `outfit`, `garment`, `dress`; `CmdScope` và `CmdRegion` thêm `clothes`; `ai_edit`/`AiEdit` GIỮ NGUYÊN (không có `clothes`). Ví dụ "áo sáng hơn" → vùng Quần áo, Exposure +.
5. i18n EN và VI đủ cặp (tên vùng, mô tả, lý do khóa dùng lại khóa hiện có).
6. **Test (Vitest):** bộ giải version 2 (ba mặt phẳng; version 1 bị từ chối), bộ chọn phạm vi có 5 mục và chọn Clothes tạo lớp `clothes` đúng (Recipe nhận `mask.type = clothes`) và Undo, khóa khi không có người, lệnh từ khóa "áo sáng hơn" và "make the shirt brighter" → scope `clothes`, i18n EN = VI; **mọi test cũ vẫn đạt** (ghi số test trước và sau); `npx tsc --noEmit`, `npm test`, `npx vite build`.

- [ ] Làm theo thứ tự: bộ giải + engine → regions/ScopeBar/overlay → lexicon → i18n → test.

### Task 3 (controller): dựng lại WASM, e2e, tài liệu

- [ ] `npm run build:wasm` (sinh `web/src/wasm/pkg`), chạy Task 2.
- [ ] `web/e2e/d9a.spec.ts` (RAW thật có người): chọn Clothes, lớp phủ hiện, chỉnh Exposure, độ phủ ngoài vùng ≤ 10% (như d6c3a), Undo, tải lại, khớp xem trước máy chủ; hồi quy d6c3a, d6c3b, d6c3c, d6c4 (build riêng `target\d7c-test`, xem cách d8a).
- [ ] `GD1d9a-results.md`, `GD1d9a-huong-dan-duyet-quan-ao.md`, `docs/specs/text-commands.md` (từ khóa mới), `docs/ml/mask-ai.md` (lớp 4), `models/MODEL.md` (ghi lớp 4 đang dùng), CLAUDE.md, bộ nhớ.
