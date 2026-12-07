# GĐ1d10 — Gỡ Tóc và thêm hiệu ứng ánh sáng: kế hoạch thực thi

> **Cho người thực thi:** làm từng Task theo thứ tự, mỗi Task do một subagent Haiku 5.5 làm, mô hình chính kiểm lại độc lập bằng cách chạy lại test. Bước dùng ô `- [ ]`.

**Mục tiêu:** gỡ vùng Tóc (hoàn tác d9b), thêm ngăn xếp hiệu ứng `Recipe.effects` (rim, halo, linear, radial, flare, uniform, grain; bốn kiểu hòa trộn; màu; vùng giới hạn; mẫu dựng sẵn) chỉnh bằng giao diện và lệnh câu chữ (lát d10a).
**Spec:** docs/superpowers/specs/2026-11-24-edp-gd1d10-light-effects-design.md (đọc trước, là nguồn sự thật; mọi hằng số lấy nguyên văn từ đó).

## Ràng buộc chung

- Mỗi phiên PowerShell chạy `. E:\tools\edp-env.ps1` trước `cargo`. Dùng `cargo ... -j 1` khi bộ nhớ ảo dưới 8 GB. **Dừng và báo BLOCKED nếu bộ nhớ ảo trống dưới 3 GB.**
- Không `git init`, không commit. Không chạy `git checkout`, `git stash`, `git reset` (thư mục có nhiều thay đổi chưa commit của dự án).
- Tệp `.rs`, `.ts`, `.tsx`, `.json`, `.md`, `.wgsl`, `.py` ghi bằng công cụ Write hoặc Edit; **không** dùng `Set-Content`, `Out-File`, heredoc có nháy.
- Vitest và npm chạy từ `E:\Project\EDP\web` (chữ E hoa) với `$env:npm_config_cache='E:\tools\npm-cache'`.
- Số liệu trong báo cáo chỉ lấy từ lệnh đã chạy. Không tự thêm yêu cầu ngoài spec; thiếu thông tin thì báo NEEDS_CONTEXT.
- Trước khi chạy e2e hoặc dựng máy chủ thử: kiểm cổng trống (`Get-NetTCPConnection -LocalPort <cổng>`), không dùng 18110, 18113, 18135, 18136, 18140.
- Sau khi đổi mã Rust của Recipe hoặc engine: dựng lại `edp-auto` bản release (`cargo build --release -p edp-auto -p edp-raw --bin edp-auto --bin edp-raw-cli`) và `cd web; npm run build:wasm` trước e2e.
- `Copy-Item` giữ giờ sửa cũ: không dùng để chép mã vào dự án.

---

### Task 1: Gỡ vùng Tóc (hoàn tác GĐ1d9b)

Tài liệu tham chiếu để biết d9b đã đổi gì: docs/superpowers/plans/2026-11-23-edp-gd1d9b-hair-region.md và docs/gd1/GD1d9b-results.md. Trạng thái đích: đúng như sau GĐ1d9a (Quần áo), chỉ không còn Tóc.

**Tệp phải sửa (đã biết):**
- `crates/edp-mask/src/lib.rs`, `crates/edp-mask/tests/mask.rs`: bỏ `hair` khỏi `soft_masks` (p của lớp 1).
- `crates/edp-core/src/layers.rs`: bỏ `SubjectMasks.hair`, `MaskType::Hair`, nhánh `"hair"` trong `mask_key`, `needs_ai_mask`; `crates/edp-core/src/mask_resolve.rs` (`ai_key`); `docs/specs/recipe.schema.json` (bỏ `hair` khỏi enum loại mặt nạ).
- `crates/edp-api/src/preview.rs` (mã hóa và giải mã `EDPMASKS` **version 2, ba mặt phẳng**; `decode_masks` trả bộ 5 như trước d9b), `crates/edp-api/src/previews.rs` (khóa đệm `masks-v2-ev<mask_ev>`), `crates/edp-api/tests/previews.rs`, `docs/api/openapi.yaml`.
- `crates/edp-auto/src/render.rs`, `crates/edp-wasm/src/editor.rs` (`set_masks(width, height, skin, person, clothes)`), `crates/edp-theme/src/tests.rs`, `crates/edp-engine/src/reference/layers.rs` (bỏ test Hair).
- `web/src/editor/{regions.ts, f16.ts, engine.tsx, useEditorSession.ts, RegionOverlay.tsx, commands/lexicon.ts, commands/interpret.ts}`, `web/src/i18n/{en,vi}.json` (bỏ `editor.scope.hair`; câu `noPerson` và `failed` về lại "Skin, Background, Person and Clothes"), `web/tests/*` (bỏ `d9b.test.tsx`; sửa các test đếm nút phạm vi từ 6 về 5), `web/e2e/d9b.spec.ts` (xóa), `web/e2e/d6c3a.spec.ts:188` và `web/e2e/d9a.spec.ts:151` (`toHaveCount(6)` → `toHaveCount(5)`), `web/e2e/d6c3a.spec.ts` và `d6c3b.spec.ts` (regex chuỗi lỗi về như d9a).
- Tìm sót: `grep -rniE "hair|\btóc\b|\btoc\b" crates web/src web/tests web/e2e docs/specs docs/api docs/ml models` rồi xử lý từng kết quả (ghi chú lịch sử về d9b trong tài liệu thì giữ).

- [ ] **Bước 1:** làm các sửa trên.
- [ ] **Bước 2:** chạy `cargo test -p edp-core --lib -j 1`, `cargo test -p edp-mask --test mask -j 1` (cần `EDP_*` như CLAUDE.md nếu test đòi), `cargo test -p edp-theme -j 1`, `cargo test -p edp-engine --lib reference::layers -j 1`, `cargo test -p edp-api --test previews -j 1`, `cargo check -p edp-wasm --target wasm32-unknown-unknown`, `cargo build --release -p edp-auto`.
- [ ] **Bước 3:** `cd web; npm run build:wasm; npx tsc --noEmit; npx vitest run`.
- [ ] **Bước 4:** `grep` lại như trên, báo các dòng còn lại. Báo cáo: danh sách tệp đổi, số test đạt và hỏng từng lệnh.

**Cổng của mô hình chính:** chạy lại độc lập các lệnh ở Bước 2 và 3, và e2e vùng (`tools\web\run_e2e_web.ps1 -Port <trống> -RawCount 3 -Grep "Vùng thật|Cọ thật|Vùng Quần áo|Chỉnh màu theo vùng"`).

---

### Task 2: `edp-core`: Recipe.effects và mặt nạ hình dạng

Đọc spec mục 2, 3, 4. **Tạo** `crates/edp-core/src/effects.rs` (`pub mod effects;` ở `lib.rs`, xuất lại kiểu):

```rust
pub const MAX_EFFECTS: usize = 12;
pub const LIGHT_GAIN: f64 = 0.5;
pub enum FxType { Rim, Halo, Linear, Radial, Flare, Uniform, Grain }      // serde snake_case
pub enum Blend { Add, Screen, Normal, Multiply }                          // serde snake_case, mặc định Add
pub struct EffectColor { pub hue: f64 /*0..360, 35*/, pub sat: f64 /*0..100, 50*/, pub value: f64 /*0..100, 100*/ }
pub struct EffectShape { angle, width, spread, size, directional, reach, x, y, radius, softness, streak, ghosts, amount: f64, invert: bool }  // mọi trường #[serde(default)] với mặc định riêng theo bảng spec mục 3; không xuất trường bằng mặc định chung
pub struct EffectMask { pub kind: MaskType /*serde "type"*/, invert: bool, feather: f64, expand: f64 }  // Tóc không còn; kind ∈ skin, background, subject, clothes, brush
pub struct Effect { pub id: String, pub name: Option<String>, pub enabled: bool /*true*/, pub kind: FxType /*serde "type"*/, pub opacity: f64 /*100*/, pub intensity: f64 /*50*/, pub blend: Blend, pub color: EffectColor, pub shape: EffectShape, pub mask: Option<EffectMask> }
impl Effect { pub fn is_active(&self) -> bool /* enabled && opacity>0 && (intensity>0 || grain amount>0) */; pub fn mask_key(&self) -> String /* "layer:fx-<id>" */; pub fn needs_person(&self) -> bool /* rim|halo hoặc mask AI */ }
pub fn clamp_effects(&mut Vec<Effect>, &mut Vec<ClampedField>);  pub fn validate_effects(&[Effect]) -> Result<(), String>;  // id 1..32 ký tự [A-Za-z0-9_-], duy nhất, tối đa 12, khoảng mọi trường
pub fn effect_color_linear(c: &EffectColor) -> [f64; 3];   // HSV(hue, sat, value/100) sRGB -> tuyến tính Rec.2020 bằng hàm chuyển màu có sẵn của edp-core/engine (tìm; nếu hàm nằm ở edp-engine thì đặt hàm này ở edp-engine/reference/effects.rs và bỏ khỏi core)
```

`Recipe` thêm `#[serde(default, skip_serializing_if = "Vec::is_empty")] pub effects: Vec<Effect>`, `Recipe::needs_ai_masks(&self) -> bool` (lớp AI hoặc `effects.iter().any(|e| e.is_active() && e.needs_person())`), `Recipe::has_paint(&self) -> bool` (`!layers.is_empty() || effects.iter().any(is_active)`); gọi `clamp_effects` ở `clamp_to_ranges` và `validate_effects` ở `validate` (cạnh `clamp_layers`, `validate_layers`). Cập nhật `docs/specs/recipe.schema.json` (`effects`, `effect`, `effectColor`, `effectShape`, `effectMask`, tối đa 12).

**Sửa** `mask_resolve.rs`: `resolve_effect_masks(effects: &[Effect], base: &LayerMasks, guide: Option<&Guide>, gw: u32, gh: u32) -> Result<Vec<(String, Mask)>, String>` dựng mặt nạ cuối từng hiệu ứng **active** (trừ `grain`: hình dạng bằng 1 mọi ô) = hình dạng spec mục 3.1 đến 3.5 (`uniform` = 1) × mặt nạ vùng giới hạn nếu có (dựng bằng đúng đường của `resolve_layer_mask_on_grid` qua một `Layer` tạm cùng `mask`, rồi `invert` xử lý ở đây vì engine không biết `invert` của hiệu ứng) và khóa `layer:fx-<id>`; thiếu `person` thì `LAYER_MASK_MISSING: fx-<id>`. `resolve_layer_masks` gọi nó và chèn kết quả. Chỉ dùng `+ − × /`, so sánh, `sqrt`.

- [ ] **Bước 1 (test trước, viết rồi chạy thấy hỏng):** (a) JSON `effects` đọc-ghi giống nhau; Recipe cũ không xuất khóa; (b) kẹp 150 → 100 có `ClampedField`; id trùng, id sai ký tự, 13 hiệu ứng bị từ chối; (c) hình học trên người thử = hình chữ nhật 40% giữa lưới 128×96 (mặt nạ cơ sở 32×24): rim < 5% khối lượng ngoài hình chữ nhật mở 6 ô, giá trị ∈ [0,1], tất định (hai lần giống từng bit), `angle` 180° đổi dấu độ lệch khối tâm theo trục hướng; halo ≥ 80% ngoài; linear `angle` 90 thì cột phải > cột trái và `angle` 0 thì hàng trên > hàng dưới; radial đỉnh = 1 ở tâm (x50,y50,softness nhỏ) và `invert` cho 1 − s; flare cực đại gần nguồn, ∈ [0,1]; uniform = 1; (d) mặt nạ vùng giới hạn nhân đúng (`subject` + `invert`); (e) thiếu `person` → lỗi; (f) không hiệu ứng → `resolve_layer_masks` giống từng bit bản cũ.
- [ ] **Bước 2:** cài đặt; **Bước 3:** `cargo test -p edp-core -j 1` đạt toàn bộ.
- [ ] **Bước 4:** viết `tools/mask/effects_reference.py` (numpy độc lập, `py -3`) tính rim, halo, linear, radial, flare từ cùng một mặt nạ cơ sở và tham số, so với Rust (Rust ghi JSON bằng một test `#[ignore]` hoặc ví dụ vào `target\review\g1d10`); báo chênh tối đa mỗi hình dạng (kỳ vọng < 1e-5).

---

### Task 3: `edp-engine`: ngăn xếp hiệu ứng (CPU và WGSL)

Đọc spec mục 2 (cách sơn), 3.6 (hạt), 4. **Tạo** `reference/effects.rs`: `PreparedFx { kind_flag, a, color: Vec3, grain_n, grain_amount, mask: Option<&Mask> }`, `prepare_effects(recipe, masks) -> Result<Vec<PreparedFx>, String>` (hiệu ứng active, thiếu mặt nạ `LAYER_MASK_MISSING`), `apply_effects(&[PreparedFx], rgb, u, v, aspect) -> Vec3` theo bảng cách sơn; `grain_noise(xi: i64, yi: i64, seed: u32) -> f64` dùng hàm băm số nguyên u32 (đặt `xorshift-multiply` kiểu `lowbias32`: `x ^= x >> 16; x *= 0x7feb352d; x ^= x >> 15; x *= 0x846ca68b; x ^= x >> 16;` trên `x = xi*73856093 ^ yi*19349663 ^ seed*83492791` bằng số học u32 quấn, `n = (x & 0xFFFF) as f64 / 32767.5 − 1`), cài **giống hệt** ở WGSL. Gọi `apply_effects` ngay sau `apply_layers` ở `pixel_base_at` (`reference/mod.rs`). `Prepared` giữ `fx` cạnh `layers`; các nơi `p.layers.is_empty()` coi cả `fx`.

**Sửa** `shader.rs`/`render.rs`: uniform `fx_par: array<vec4<f32>, 12>` (x loại 0 add, 1 screen, 2 normal, 3 multiply, 4 grain; y `a`; z `amount`/`N` của hạt; w chỉ số lớp mặt nạ), `fx_color: array<vec4<f32>, 12>`, `fx_n`; nâng texture mặt nạ lên 28 lớp (các lớp vùng 0…15, hiệu ứng nối sau; sửa mọi chỗ giới hạn 16: `grep -n "16" crates/edp-engine/src/{shader,render}.rs`); `OpSig.layers` thành true khi có lớp hoặc hiệu ứng; vòng lặp hiệu ứng sau vòng lớp. Ngăn xếp rỗng thì giống từng bit bản cũ (cả CPU và GPU: viết test).

- [ ] Test: bốn kiểu hòa trộn khớp tay tính tại một điểm (`w` 0,5, màu thử); `normal` với `a = 1` và `w = 1` ra đúng màu; grain: cùng `(xi, yi)` cho cùng giá trị, trung bình `n` trên 10⁵ ô trong ±0,01 và phương sai > 0; `bake` bỏ qua hiệu ứng như bỏ lớp vùng (`bake.rs`: `look.layers.is_empty()` → `!look.has_paint()`); **GPU so CPU** (theo mẫu test lớp trong `testutil`) ca có đủ rim, halo, linear, radial, flare, uniform, grain và ba kiểu hòa trộn, trên ảnh thử: ΔE2000 tối đa ≤ 0,15, lệch 8-bit ≤ 1, 3 backend native (`-- --test-threads=1`).
- [ ] `cargo test -p edp-engine -j 1 -- --test-threads=1` (test nào cần `EDP_HIGHLIGHT_F32`: đặt theo CLAUDE.md), `cargo check -p edp-wasm --target wasm32-unknown-unknown`; báo kích thước wasm.

---

### Task 4: Nối vào `edp-api`, `edp-auto`, `edp-wasm`

Mọi chỗ quyết định "có lớp không / cần mặt nạ AI / cần guide / dựng mặt nạ" dùng `recipe.has_paint()` và `recipe.needs_ai_masks()`: `crates/edp-api/src/preview.rs` (khoảng dòng 82, 86, 93), `previews.rs` (156, 160, 184: `/masks` trả 204 chỉ khi không lớp **và** không hiệu ứng cần mặt nạ AI; `?force=1` như cũ), `crates/edp-auto/src/render.rs` (203, 207, 230, 243, 250; `report.json` ghi `effects` là danh sách id), `cube.rs` (36: `.cube` bỏ hiệu ứng như bỏ lớp vùng, cùng cờ báo), `crates/edp-wasm/src/editor.rs` (đường render qua `resolve_layer_masks` đã có hiệu ứng; xác nhận bằng test), `edp-theme` (không đặt `effects`; xác nhận `personal_theme` bỏ `effects` như bỏ `layers`). Cập nhật `docs/api/openapi.yaml`.
- Test: `edp-api --test previews`: Recipe chỉ có `radial` bật → ảnh xem trước khác không có; có `rim` thiếu mô hình → lỗi rõ như lớp AI; `/masks` 200 khi chỉ có `rim`; `edp-auto render` Recipe có hiệu ứng ra ảnh khác ảnh không có.
- [ ] Chạy test từng crate (`-j 1`), dựng lại `edp-auto` release và wasm (`npm run build:wasm`).

---

### Task 5: Giao diện nhóm **Effects**

Làm theo mẫu nhóm **Color grading**/**Tone** (d6c2b) và `RegionPanel`: `web/src/editor/recipeEdit.ts` (đọc/ghi `effects`, thêm/xóa/đổi thứ tự/sửa, `groupModified` khóa `effects`), `effectsPresets.ts` (bảng mẫu spec mục 5.1 là **dữ liệu**), `EffectsPanel.tsx` + `EffectCard.tsx` (thanh `SliderSpec`, `Blend` chọn, bộ chọn màu dùng lại `gradeDisc.ts`/đĩa màu của Color grading, `Area` chọn), `EffectHandle.tsx` (núm kéo `x,y` trên `ZoomStage`; núm xoay `angle` ở thẻ), `EditorWorkspace.tsx` (nối nhóm; khóa Rim, Halo và Area AI khi ảnh không có người theo cách d6c3a; tải mặt nạ lười `?force=1` khi cần), `useRenderLoop` (đổi `effects` render lại, giữ `withoutDetail`), i18n `en.json`, `vi.json` (nhãn, tên mẫu: "Ánh nắng", "Viền sáng (rim light)", "Hào quang", "Đèn rọi", "Rò sáng", "Lóa ống kính", "Tối góc", "Phai màu", "Chuyển màu", "Hạt phim"), kiểu `Recipe` ở `web/src/api/`.
- Vitest: thêm từng mẫu ghi đúng JSON mặc định (so bảng 5.1); sửa thanh; đổi blend/màu/Area; xóa; lên/xuống; một bước Undo mỗi thao tác; tối đa 12 (nút Add khóa); khóa khi không có người; i18n đủ khóa hai ngôn ngữ.
- e2e `web/e2e/d10.spec.ts` (mẫu `d9a.spec.ts`; `page.setDefaultTimeout(60_000)`; ảnh RAW có người): Rim → ≥ 90% điểm ảnh đổi nằm trong dải 15% cạnh dài quanh người (mặt nạ Người từ `GET /masks`); Sunlight đổi theo hướng; Vignette làm góc tối hơn tâm; Grain đổi ảnh nhưng trung bình độ sáng lệch < 1 bậc; Undo trả ảnh giống từng điểm; đổi Area sang Background chỉ đổi ngoài người; kéo núm radial đổi `x,y`; tải lại giữ nguyên; axe 0 serious/critical; Editor khớp xem trước máy chủ (`blocks4` trung bình < 1,0, p95 ≤ 2).
- [ ] `npx tsc --noEmit`, `npx vitest run`, `npm run build`, e2e `-Grep "Hiệu ứng"` Chrome và Edge.

---

### Task 6: Lệnh câu chữ cho hiệu ứng

`web/src/editor/commands/lexicon.ts` (dữ liệu) và `interpret.ts` theo cách lệnh vùng hiện có và spec mục 6 (đầu tiên); đề xuất vào bảng `CommandBox`, chỉ áp khi Apply, một bước Undo; cập nhật `docs/specs/text-commands.md`. Vitest ≥ 30 câu EN và VI ("thêm hào quang ấm từ bên phải", "make the rim light stronger", "bỏ ánh nắng", "ngược sáng", "tối góc nhẹ", "thêm hạt phim", "đèn rọi lên mặt", câu lạ → câu mẫu); e2e: gõ "thêm hào quang ấm từ bên phải" → đề xuất halo, `angle` 90, màu ấm; Apply đổi ảnh; Undo trả.

---

### Task 7: Tài liệu và đóng d10a

docs/gd1/GD1d10-results.md (tiêu chí 1 đến 6 của spec, số đo thật, giới hạn), docs/gd1/GD1d10-huong-dan-duyet-hieu-ung.md (dựng máy chủ thử cổng trống bằng `tools\api\start_review_server.ps1 -Port <trống> -Name g1d10\manual`; bảng việc cần xem theo từng mẫu), đánh dấu d9b "ĐÃ GỠ" (results, spec, plan), cập nhật CLAUDE.md (bảng, mục trạng thái), `docs/specs/recipe-theme.md` (mục `effects`), `docs/ux/ui-ux.md`, bộ nhớ dự án.

---

### Sau d10a (mỗi lát có spec, plan riêng khi làm)

- **d10b** hiệu ứng lọc không gian (spec mục 8).
- **d10c** chế độ AI hiểu hiệu ứng (spec mục 6) và cọ cho hiệu ứng.
