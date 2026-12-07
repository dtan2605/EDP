# GĐ1d10b: hiệu ứng lọc không gian — plan

Spec: docs/superpowers/specs/2026-11-24-edp-gd1d10b-spatial-effects-design.md (nguồn sự thật; mục "Công thức" và "Tile và halo" bắt buộc theo đúng). Thực thi theo chỉ dẫn tự chủ 2026-11-20 và yêu cầu 2026-11-24 ("làm luôn d10b"). Code do Haiku viết, tôi duyệt và chạy lại test độc lập.

Quy ước chung: PowerShell `. E:\tools\edp-env.ps1` trước `cargo`; `-j 1`; không commit; ghi tệp bằng Write/Edit (không heredoc Bash, không `Set-Content`/`Out-File` cho .rs/.wgsl/.ts/.json/.md). Bộ nhớ ảo trống dưới 3 GB thì dừng báo BLOCKED. Test GPU chạy tuần tự (`-- --test-threads=1`).

## Task 1: `edp-core` (kiểu, mặc định, schema)
Files: `crates/edp-core/src/effects.rs`, `mask_resolve.rs` (chỉ nếu cần), `recipe.rs` (nếu có `has_paint`/`needs_ai_masks` cần xét), `docs/specs/recipe.schema.json`, `docs/api/openapi.yaml` (chỉ nếu liệt kê enum `type`).
1. `FxType` thêm `Glow, Soft, Halation, Blur, Rays, Chroma` (snake_case) và `is_spatial()`.
2. `EffectShape` và `Shape` thêm `threshold`, `length` (Option<f64> / f64; 0…100); thêm vào `shape_slots`, `filled`, `defaults` (bảng mục 2.1 của spec: glow radius 30 threshold 60; soft radius 25; halation radius 30 threshold 70; blur radius 40; rays threshold 60 length 50 x 80 y 15; chroma không trường), kiểm khoảng và kẹp, schema JSON (type enum và hai trường mới).
3. `resolve_effect_masks`: kiểu không gian có hình dạng 1,0 mọi nơi (như `Uniform`), vùng giới hạn nhân như cũ; `Effect::needs_person` không đổi; `is_active` không đổi.
4. Test: JSON qua lại từng kiểu mới và hai trường mới; kẹp; kiểm schema bằng bộ kiểm hiện có; hình dạng không gian = 1,0; `uniform` cũ không đổi; mặt nạ `blur` với `mask.type = background` ra mặt nạ nền.
Chạy: `cargo test -p edp-core -j 1` (0 hỏng); báo số test.

## Task 2: CPU tham chiếu
Files: tạo `crates/edp-engine/src/reference/spatial.rs`; sửa `reference/mod.rs` (khai báo module, `Prepared` thêm `spatial: Vec<PreparedSpatial>`, `prepare_with_masks` chia `fx` (điểm ảnh) và `spatial`, `render_image_impl`, `render_region_with(_masks)`), `reference/effects.rs` (`prepare_effects` bỏ kiểu không gian).
- `PreparedSpatial { kind, a_opacity (opacity/100), a_intensity (intensity/100), color: [f64;3] (HSV→RGB mã hóa), radius, threshold, length, x, y, mask: &Mask }`; `spatial_halo(&[PreparedSpatial], long_edge) -> u32`; `apply_spatial(list, img, origin, full_size)` theo mục 2.3 (Gaussian tách trục dùng `detail::kernel_weights` và `blur_radius`; lấy mẫu mặt nạ song tuyến tính như hiệu ứng điểm ảnh; kẹp [0,1]).
- `render_region_with(_masks)` khi có hiệu ứng không gian: render vùng mở rộng `Hf` (cắt theo biên), áp `apply_spatial` với `origin` là góc vùng mở rộng và `full_size` là cỡ ảnh đầy đủ, rồi cắt. `render_with(_masks)` = vùng là cả ảnh.
- Không có hiệu ứng không gian: đường cũ giống từng bit.
Test (trong `crates/edp-engine/tests/spatial_cpu.rs` hoặc module test): các ca của tiêu chí 2 mục 6 spec; tile bằng cắt (giống từng bit) cho cả 6 kiểu trên ảnh tổng hợp 200×140; ảnh không đổi khi `a = 0`.
Chạy: `cargo test -p edp-engine --lib -j 1` và test mới; báo số.

## Task 3: GPU
Files: `crates/edp-engine/src/shader.rs`, `render.rs`, `params.rs` (nếu cần), `tests/spatial_parity.rs` (mới, theo mẫu `tests/effects_parity.rs`).
Theo mục 3 của spec: đường mới chỉ khi có hiệu ứng không gian; không đổi shader/pipeline cũ. Kernel mới: tách sáng, Gaussian ngang, Gaussian dọc (rgba32f), trộn glow/halation, trộn soft/blur, rays, chroma. Dùng đúng cùng công thức và trọng số với CPU. Parity: GPU so CPU trên các backend native sẵn có (xem `effects_parity.rs`), ΔE2000 tối đa ≤ 0,15 và lệch 8-bit ≤ 1; tile 2048 (hoặc tile nhỏ hơn trong test) giống từng bit ảnh một lần; ảnh không có hiệu ứng không gian giống từng bit bản trước (golden `cargo test -p edp-engine --test golden`); `cargo check -p edp-wasm --target wasm32-unknown-unknown`.

## Task 4: nối và hồi quy Rust
Kiểm `edp-wasm::Editor::masks_for`, `edp-api` previews (`preview.rs`), `edp-auto render` có dựng mặt nạ cho kiểu không gian (khóa `layer:fx-<id>`) và truyền đủ; `.cube` bỏ hiệu ứng không gian (như bỏ hiệu ứng khác; sửa `Recipe::look_only`/`base_only` nếu cần). Thêm test ở `edp-api --test previews` (xem trước có `blur` đổi ảnh chỉ ngoài Người cần mô hình; ca `glow` không cần mô hình đổi ảnh) và `edp-auto` (tệp xuất có hiệu ứng). Chạy `cargo test -p edp-core -p edp-engine -p edp-theme -j 1`, `cargo test -p edp-api --test previews -j 1`, `cargo test -p edp-auto -j 1` (nếu cần biến môi trường thì theo CLAUDE.md), `cargo check -p edp-wasm --target wasm32-unknown-unknown`. Báo số.

## Task 5: web
Files: `web/src/editor/effectsEdit.ts` (kiểu mới, trường hình dạng theo kiểu, mười mẫu mục 4), `EffectCard.tsx` (ẩn Blend ở kiểu không gian; trường `threshold`, `length`), `EffectsPanel.tsx` (menu Add effect), `EffectHandle.tsx`/`effectHandleMath.ts` (núm nguồn cho `rays` như `flare`), `commands/lexicon.ts` và `interpret.ts` (cụm EN và VI), i18n en và vi (số khóa bằng nhau), `useGroupState`/`recipeEdit` nếu cần; test Vitest mới `web/tests/d10b.test.ts(x)`; không phá test cũ (Vitest 525).
Chạy từ `E:\Project\EDP\web`: `npx tsc --noEmit`, `npx vitest run --maxWorkers=2`, `npm run build:wasm` rồi `npm run build`.

## Task 6: e2e thật và xem ảnh mẫu
Tôi làm: `web/e2e/d10b.spec.ts` (theo mẫu `d10.spec.ts`), chạy Chrome và Edge; tự render 10 mẫu bằng `edp-auto render` trên RAW thật và xem ảnh; chỉnh hằng số nếu xấu; biên bản docs/gd1/GD1d10b-results.md, hướng dẫn duyệt, CLAUDE.md, bộ nhớ.
