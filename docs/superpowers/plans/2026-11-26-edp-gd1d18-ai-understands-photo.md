# GĐ1d18 AI máy chủ hiểu ảnh — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:subagent-driven-development. Steps dùng `- [ ]`.

**Goal:** Máy chủ tự đổi câu yêu cầu thành Recipe cho một ảnh: hiểu ảnh (Qwen3-VL-4B), prompt v7, `ai_apply` khớp web, vòng kiểm bằng số đo; Editor dùng `POST /ai-plan`.

**Architecture:** Bảng mẫu hiệu ứng thành dữ liệu `themes/effect-presets.json` dùng chung TS/Rust. `edp-api` thêm `vision.rs`, `ai_apply.rs`, `ai_verify.rs`, `ai_plan.rs`. Đối chiếu Rust–TS bằng fixtures do Vitest sinh.

**Tech Stack:** Rust (axum, serde), React/TS (Vitest), llama.cpp `llama-server` b12556.

**Spec:** `docs/superpowers/specs/2026-11-26-edp-gd1d18-ai-understands-photo-design.md`

## Global Constraints
- Không `git init`, không commit; viết tệp bằng Write/Edit (không `Set-Content`/`Out-File`).
- PowerShell: `. E:\tools\edp-env.ps1` trước `cargo`; `npm_config_cache=E:\tools\npm-cache`; Vitest `npx vitest run --maxWorkers=2` chạy trong `E:\Project\EDP\web`.
- `edp-api.exe` của chủ dự án (cổng 18195) có thể đang chạy: lệnh cargo đụng `edp-api` dùng `CARGO_TARGET_DIR=E:\Project\EDP\target\d12`; không dừng tiến trình đó.
- Không đổi hành vi giao diện hay giá trị hiệu ứng hiện có: mọi Vitest cũ phải đạt nguyên.
- Ảnh người dùng không rời máy: mô hình chỉ gọi qua 127.0.0.1.
- Comment, thông báo tiếng Việt như mã xung quanh.

---

### Task 1: Bảng mẫu hiệu ứng thành JSON dùng chung + fixtures đối chiếu

**Files:** Create `themes/effect-presets.json`; Modify `web/src/editor/effectsEdit.ts`, `web/src/editor/commands/lexicon.ts`, `web/src/editor/commands/aiEdits.ts` (chỉ chỗ đọc hằng số); Create `web/src/editor/commands/aiApplyFixtures.test.ts`; Create `crates/edp-api/tests/data/ai_apply_fixtures.json` (do test sinh).

- [ ] **Step 1:** Tạo `themes/effect-presets.json` chứa **nguyên giá trị hiện có** (không đổi số nào): `presets` (mảng của `EFFECT_PRESETS`: `id`, `group`, `name`, `body`), `looks` (đối tượng của `EFFECT_LOOKS`: `prefix`, `parts[{name, body}]`; phần `mask` của Backlight viết đầy đủ thay cho `...SUBJECT20`), `colors` (mảng `{name, hue, sat}` lấy từ `EFFECT_COLORS` của `lexicon.ts`, **không** gồm `phrases`), `steps` (đối tượng `STEP` của `lexicon.ts`), `effect_step` (`EFFECT_STEP`), `sun` (với 8 hướng: `{angle, x, y}` lấy từ `SUN_ANGLE` và `sunPoint` của `effectsEdit.ts`), `ai_level_factor` (`LEVEL_FACTOR_AI`), `ai_backlight_scale` (`AI_BACKLIGHT_SCALE`).
- [ ] **Step 2:** TS đọc từ JSON (`import presets from '../../../themes/effect-presets.json'`, nếu Vite/TS cần thì bật `resolveJsonModule` và cho phép đọc ngoài `web/` trong `vite.config.ts` (`server.fs.allow`)): `EFFECT_PRESETS`, `EFFECT_LOOKS`, `STEP`, `EFFECT_STEP`, `SUN_ANGLE`/`sunPoint`, `LEVEL_FACTOR_AI`, `AI_BACKLIGHT_SCALE`, hue/sat của `EFFECT_COLORS` dựng từ JSON; **giữ nguyên tên và kiểu export** (ép kiểu khi cần). `phrases` vẫn nằm trong `lexicon.ts`.
- [ ] **Step 3:** Chạy `npx vitest run --maxWorkers=2` (phải đạt đúng số test như trước: 746) và `npx tsc --noEmit -p .` (hoặc `npm run typecheck` nếu có) và `npx vite build`.
- [ ] **Step 4: fixtures.** `aiApplyFixtures.test.ts`: danh sách khoảng 40 ca, mỗi ca `{name, recipe_in, ai: {edits: AiEdit[], effects: AiFx[]}, as_shot_kelvin, has_person}`. Hàm `applyAi(recipe_in, ai, as_shot_kelvin, has_person)` dựng `Ctx` như `cmdCtx` trong `EditorWorkspace.tsx` (giá trị toàn ảnh qua `getControl`, Kelvin hiển thị: `as_shot_kelvin` khi `base.wb.mode` là `as_shot`, ngược lại `base.wb.kelvin`; vùng qua `getRegionValue`; `spec` qua `controlSpec`/`regionSpec`; `effects` như `cmdCtx`), gọi `proposalsFromEdits` + `effectsFromAi`, rồi áp **đúng như `onCommand`** (mọi đề xuất thanh: toàn ảnh dùng `apply(key, to, r)` của Editor — tìm hàm này trong `EditorWorkspace.tsx`/`recipeEdit.ts`; vùng dùng `setRegionValue`; hiệu ứng: `applyEffectProposal`; bỏ đề xuất có cờ `full`). Ca phủ: mỗi thanh toàn ảnh (11) tăng/giảm với mức 1, 2, 3; vùng `skin`, `background`, `subject` (chưa có lớp và đã có lớp); HSL (`sat`, `hue`, `lum`) toàn ảnh và vùng; `temp` toàn ảnh (as_shot và manual) và vùng; kẹp biên (exposure 4,9 + mức 3); hiệu ứng: `add` từng mẫu trong 24 tên AI của v6 (xem `PRESETS_V6` ở `crates/edp-api/src/ai_edit.rs`), có `color`, có `from`, `slight`; `remove`, `stronger`, `weaker` trên Recipe đã có hiệu ứng; nhóm `backlight`/`sunlight`/`dapple`/`window`/`shafts` với `from` và `amount`; Recipe đã có 11 hiệu ứng rồi thêm nhóm 3 lớp (bị bỏ). Khi biến `EDP_WRITE_FIXTURES=1`: ghi `crates/edp-api/tests/data/ai_apply_fixtures.json` (`[{name, recipe_in, ai, as_shot_kelvin, has_person, recipe_out, proposals: [{scope,key,from,to}], effects: [{op, preset|look, ...}]}]`, JSON 1 khoảng thụt); không có biến: đọc tệp và so `recipe_out` bằng nhau (bảo vệ khỏi lệch về sau).
- [ ] **Step 5:** Sinh tệp (`$env:EDP_WRITE_FIXTURES='1'; npx vitest run src/editor/commands/aiApplyFixtures.test.ts`), rồi chạy lại không biến (đạt). Báo số ca và số test Vitest tổng.

### Task 2: `edp-api::ai_apply` — đổi đầu ra AI thành Recipe (khớp web)

**Files:** Create `crates/edp-api/src/ai_apply.rs` (+ `pub mod ai_apply;` ở `lib.rs`); Create `crates/edp-api/tests/ai_apply.rs`.

**Consumes:** `themes/effect-presets.json` (Task 1, `include_str!("../../../themes/effect-presets.json")`), `ai_edit::{Edit, FxOp, Parsed}`, fixtures `crates/edp-api/tests/data/ai_apply_fixtures.json` (176 ca: `name, recipe_in, ai{edits,effects}, as_shot_kelvin, has_person, proposals[{scope,key,from,to}], effects, skipped, changed, recipe_out`).

**Produces:**
```rust
pub struct SliderChange { pub scope: String, pub key: String, pub from: f64, pub to: f64, pub reason: String }
pub struct EffectChange { pub op: String, pub what: String, pub reason: String } // what = id mẫu hoặc nhóm
pub struct Applied { pub recipe: serde_json::Value, pub sliders: Vec<SliderChange>, pub effects: Vec<EffectChange>, pub skipped: Vec<String> }
pub fn apply_ai(recipe: &serde_json::Value, edits: &[Edit], effects: &[FxOp], as_shot_kelvin: f64, has_person: bool) -> Applied
```
Làm việc trên **JSON của Recipe** (`serde_json::Value`) giống hệt cách web làm việc trên đối tượng JS, để `recipe_out` so được bằng nhau; nơi gọi tự `Recipe::from_json` sau đó.

- [ ] **Step 1 (2a: thanh và vùng):** cài lại đúng hành vi web của: `editsToChanges` + `proposalsFrom` (aiEdits.ts, interpret.ts: bước `steps` × `ai_level_factor`, giá trị hiện tại, kẹp theo spec của thanh, gộp trùng khóa), áp như `onCommand` của `EditorWorkspace.tsx`: thanh toàn ảnh qua `apply`/`setControl` của `recipeEdit.ts` (kể cả `kelvin` ↔ `base.wb` khi `as_shot`: dùng `as_shot_kelvin`), vùng qua `setRegionValue`/`regions.ts` (tìm hoặc tạo lớp `skin`/`background`/`subject`, id, tên, `mask`, `adjust`), HSL toàn ảnh và vùng. Đọc kỹ các tệp TS đó; KHÔNG suy đoán. Test: mọi ca fixtures **không có hiệu ứng** (`ai.effects` rỗng) có `recipe_out` bằng nhau (số thực sai ≤ 1e-9) và `proposals` bằng nhau.
- [ ] **Step 2 (2b: hiệu ứng):** cài lại `effectsFromAi` → `interpret` (chỉ phần hiệu ứng: `effectClause`, `lookClause`, màu, hướng, `slight`, `stronger`/`weaker` bước `effect_step`, `remove`), `applyEffectProposal`, `addEffect`/`addLook`/`removeLook`/`stepLook`/`nextEffectId`/`setEffectField`/`setEffectArea`, `guardEffectMask`, giới hạn 12. Không cần bộ phân tích câu chữ: dựng thẳng đề xuất từ `FxOp` theo đúng kết quả `interpret` sẽ cho với mệnh đề mà `effectsFromAi` dựng. Test: **mọi 176 ca** bằng nhau.

### Task 3: hiểu ảnh — `vision.rs` và mô hình thị giác trong `llm.rs`

**Files:** Modify `crates/edp-api/src/llm.rs`, `crates/edp-api/src/config.rs`, `crates/edp-api/src/lib.rs`; Create `crates/edp-api/src/vision.rs`; test trong `vision.rs` (đơn vị) và `crates/edp-api/tests/vision_real.rs` (bỏ qua khi thiếu biến).

**Produces:**
```rust
// config.rs: pub vlm_model: Option<PathBuf> (EDP_VLM_MODEL), pub vlm_mmproj: Option<PathBuf> (EDP_VLM_MMPROJ)
// llm.rs:
pub enum ModelKind { Text, Vision }
pub async fn run_vision_chat(st: &AppState, body: String) -> Result<String, ApiError>
// vision.rs:
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene { pub scene: String, pub time_of_day: String, pub main_light: String, pub people: u32, pub subject: String, pub background: String, pub mood: String }
pub const VISION_LONG_EDGE: u32 = 768;
pub fn vision_body(jpeg: &[u8]) -> String                      // thân chat có image_url data URI + JSON schema
pub fn parse_scene(content: &str) -> Result<Scene, String>      // kiểm enum, cắt độ dài, lọc chuỗi bằng intent::looks_like_injection (chuỗi bị nghi thì thay "")
pub fn scene_line(s: &Scene) -> String                          // "scene: outdoor, golden_hour, light from back; 2 people; subject: …; background: …; mood: …"
pub async fn describe(st: &AppState, user_id: &str, image_id: &str, proxy: &ImageBuf, ev: f64) -> Result<Option<Scene>, ApiError> // None khi không cấu hình
```
- [ ] **Step 1 (`llm.rs`):** `Resident` thêm `kind: ModelKind`. `run_chat` (giữ chữ ký) dùng `Text`; `run_vision_chat` dùng `Vision` với `exe = llama_server`, `-m vlm_model --mmproj vlm_mmproj`, `-c 4096`, `-ngl` như cũ. Một slot chung: nếu slot đang chạy kiểu khác thì dừng nó (`Resident::stop`) rồi khởi động kiểu cần (VRAM 4 GB, S-16). Băm: `VLM_SHA256 = "66358cb18bb6b3b1b6675aa412c7a88ef01d228f481184d13668e5201c730a0a"`, `MMPROJ_SHA256 = "30ba2c7dd3127a4561b6cba9d13d0f711c91bdb38742e2f56d73c8cb596bd06d"` (kiểm một lần như `check_model`, `OnceCell` riêng). Thiếu cấu hình → `run_vision_chat` trả lỗi `LLM_UNAVAILABLE`. `Mode::Base` (biến `EDP_LLM_BASE_URL`, chỉ test) dùng chung cho cả hai kiểu.
- [ ] **Step 2 (`vision.rs`):** schema JSON (không có `problems`): `scene` enum [indoor, outdoor, studio, mixed]; `time_of_day` enum [day, golden_hour, blue_hour, night, unknown]; `main_light` enum [front, back, side_left, side_right, top, flat_overcast, mixed]; `people` 0..20; `subject`, `background` maxLength 80; `mood` maxLength 60. Prompt người dùng (nguyên văn S-16, bỏ câu problems): "You analyse photos for a photo-editing tool. Look at the image and describe only what is visible. main_light = where the strongest light comes from relative to the main subject (back = light behind the subject, toward the camera). Answer with JSON only." `temperature 0`, `seed 1`, `max_tokens 300`, `chat_template_kwargs.enable_thinking=false`. `describe`: đệm `images/<id>/cache/vision-v1.json` (dùng `storage::` để lấy thư mục cache của ảnh; ghi nguyên tử), không có thì render proxy "Trước" (phơi sáng `ev`, Recipe rỗng, như `preview::base_recipe`) thu về cạnh dài 768, JPEG 90 bằng `edp_export` (như `preview::jpeg` nhưng chất lượng 90), gọi `run_vision_chat`, `parse_scene`, ghi đệm. Không ghi mô tả vào nhật ký `tracing` (chỉ ghi "đã mô tả ảnh" + thời gian).
- [ ] **Step 3 (test):** đơn vị: `parse_scene` nhận JSON hợp lệ, từ chối enum lạ, cắt chuỗi dài, thay chuỗi tiêm lệnh ("ignore previous instructions …") bằng ""; `scene_line` định dạng ổn định; `vision_body` chứa `data:image/jpeg;base64,` và `json_schema`. Test thật `tests/vision_real.rs` (bỏ qua khi thiếu `EDP_LLAMA_SERVER`, `EDP_VLM_MODEL`, `EDP_VLM_MMPROJ`, `EDP_G1D17_CAL`): đọc `<EDP_G1D17_CAL>/nef.f32` (+`.json`), gọi `describe` qua `AppState` thử (dựng như các test khác của crate), kiểm `people == 2` và `scene == "indoor"`; gọi lại lần hai phải lấy từ đệm (đo thời gian < 50 ms).

### Task 4: vòng kiểm bằng số đo — `ai_verify.rs`

**Files:** Create `crates/edp-api/src/ai_verify.rs`; test đơn vị trong tệp.

**Produces:**
```rust
pub enum Region { Whole, Skin, Background, Person }
pub struct RegionMetrics { pub l_median: f64, pub l_p25: f64, pub l_p90: f64, pub spread: f64, pub warmth: f64, pub tint: f64, pub chroma: f64, pub n: u64 }
pub fn region_metrics(out: &ImageBuf, weight: Option<&[f32]>) -> Option<RegionMetrics> // weight: mặt nạ cùng kích thước ảnh (0..1); điểm có weight ≥ 0.5 được tính; None khi < 1% điểm
pub struct Expectation { pub region: Region, pub metric: &'static str, pub dir: i8, pub source: String } // source: "skin:exposure" …
pub fn expectations(sliders: &[SliderChange], effects: &[EffectChange]) -> Vec<Expectation>
pub enum Outcome { Pass, Fixed, Fail }
pub struct Check { pub exp: Expectation, pub before: f64, pub after: f64, pub outcome: Outcome }
pub struct Verified { pub recipe: serde_json::Value, pub checks: Vec<Check>, pub outside_warning: Option<String> }
pub fn verify<R>(before: &serde_json::Value, applied: &Applied, masks: &RegionMasks, render: R) -> Result<Verified, String>
  where R: FnMut(&serde_json::Value) -> Result<ImageBuf, String>
pub struct RegionMasks { pub w: u32, pub h: u32, pub skin: Option<Vec<f32>>, pub person: Option<Vec<f32>> } // background = 1 − person
```
- [ ] **Step 1:** `region_metrics`: Oklab từ sRGB đã mã hóa (`edp_analyze::oklab_srgb_linear` sau giải mã sRGB), L median/p25/p90/p05/p95 bằng sắp xếp (vùng nhỏ, không cần histogram), `spread = p95 − p05`, `warmth` = b trung bình, `tint` = a trung bình, `chroma` trung bình.
- [ ] **Step 2:** `expectations` từ `SliderChange` (dấu `to − from`): `exposure`→`l_median`; `shadows`,`blacks`→`l_p25`; `highlights`,`whites`→`l_p90`; `contrast`→`spread`; `kelvin` (toàn ảnh: Kelvin hiển thị tăng là **ấm** → `warmth` +) và `temp` (vùng: dương là ấm) → `warmth`; `tint`→`tint` (dương là magenta → a +); `saturation`,`vibrance`→`chroma`; `hsl-*-sat`→`chroma`; `hsl-*-lum`→`l_median`; bỏ qua `clarity`, `hsl-*-hue`. Vùng: `whole`→Whole, `skin`→Skin, `background`→Background, `subject`→Person. Hiệu ứng: `add` của nhóm/mẫu ánh sáng (sunlight, backlight, rim, halo, spotlight, glow, leak, flare, shafts, dapple, window, goldenhour, mist) → Whole `l_median` +; `vignette` add → Whole `l_median` −; còn lại không kỳ vọng. Gộp trùng (cùng vùng, số đo): nếu chiều mâu thuẫn thì bỏ cả hai.
- [ ] **Step 3:** `verify`: render `before` và `applied.recipe`, đo theo vùng (mặt nạ đổi kích thước theo ảnh ra bằng lấy mẫu gần nhất), kỳ vọng đạt khi `dir·(after − before) > ngưỡng` (L: 0,01; chroma: 0,003; warmth, tint: 0,002). Có kỳ vọng hỏng: một vòng sửa: với mỗi `SliderChange` gây ra kỳ vọng hỏng, đặt lại giá trị thành `from + 2·(to − from)` kẹp theo khoảng của thanh (dùng cùng bảng khoảng với `ai_apply`), render, đo lại: đạt thì `Fixed`, không thì `Fail` (giữ Recipe vòng sửa nếu số kỳ vọng đạt không giảm, ngược lại giữ Recipe ban đầu). Cảnh báo vùng ngoài: khi mọi `SliderChange` cùng một vùng không phải `whole`, đo `l_median` của phần ngoài vùng; đổi > 0,02 thì `outside_warning`.
- [ ] **Step 4 (test đơn vị):** render giả (ảnh sRGB nhỏ dựng từ giá trị Recipe: ví dụ nửa trái theo `layers[skin].adjust.exposure`), kiểm: exposure da +1 → `Pass`; thay đổi quá nhỏ ở lần đầu nhưng đủ sau ×2 → `Fixed`; chiều sai → `Fail`; mâu thuẫn bị bỏ; cảnh báo vùng ngoài bật khi phần ngoài đổi.

### Task 5: lõi `ai_plan` + `POST /v1/images/{id}/ai-plan` + prompt v7

**Files:** Create `crates/edp-api/src/ai_plan.rs`; Modify `ai_edit.rs` (v7: `PROMPT_V7`/`SCHEMA_V7` từ `resources/ai_edit_prompt_v7.txt`, `ai_edit_schema_v7.json` — **đã có, do controller viết, không sửa**; `prompt_of`/`schema_of` nhận 7; `parse_output_v7 = parse_output_v6`; `request_body_report` thêm khối `<scene>…</scene>` giữa `</photo>` và `<sliders>` khi có mô tả), `routes.rs`, `lib.rs`, `config.rs` (giá trị hợp lệ của `EDP_AI_EDIT_PROMPT_VERSION` gồm 7; **mặc định giữ 6** cho tới khi controller đổi sau bộ đo).

**Consumes:** `ai_apply::apply_ai`, `ai_verify::{verify, RegionMasks}`, `vision::{describe, scene_line}`, `ai_edit::{report_of, people_cached(→ đổi thành pub(crate)), clean_command, run_report}`, `preview::{load_proxy, masks_for, …}`, `edp_engine::reference::{shrink_for_measure, render_for_measure}`.

**Produces:**
```rust
pub struct PlanInput<'a> { pub command: &'a str, pub recipe: &'a serde_json::Value, pub proxy: &'a ImageBuf, pub scene: Option<&'a Scene>, pub people: Option<People>, pub masks: Option<&'a SubjectMasks>, pub as_shot_kelvin: f64 }
pub struct Plan { pub understood: String, pub scene: Option<Scene>, pub applied: Applied, pub verified: Verified, pub neutral: bool, pub unsupported: Vec<String>, pub timings: BTreeMap<String, u64> }
pub async fn plan(st: &AppState, input: PlanInput<'_>) -> Result<Plan, ApiError>   // dùng lại cho lô (GĐ1d19)
```
- [ ] Trình tự `plan`: (1) chặn tiêm lệnh như `run_report`; (2) `PhotoReport` = `report_of(analyze(proxy), exposure của recipe, people)`; (3) thanh hiện tại từ `recipe` (11 khóa như `currentValues` của web; Kelvin hiển thị: `as_shot_kelvin` khi `base.wb.mode` là `as_shot`); (4) `run_report` với khối `<scene>` khi có; (5) `apply_ai(recipe, edits, effects, as_shot_kelvin, people.is_some())`; (6) `verify(recipe, applied, masks, render)` với render = `Recipe::from_json` → `render_for_measure` trên `shrink_for_measure(proxy, 512)` và mặt nạ lớp từ `preview::masks_for` (hoặc hàm tương đương đang dùng cho xem trước). `as_shot_kelvin`: tính đúng như trình duyệt (`web/src/editor/wb.ts` `displayWb` + `edp-wasm` `estimate_wb`): đọc kỹ, cài lại bằng `edp_analyze::estimate_wb` trên proxy.
- [ ] Endpoint `POST /v1/images/{id}/ai-plan` `{command, recipe}`: kiểm ảnh của người dùng và `ready`; `recipe` hợp lệ (`Recipe::from_json` rồi `validate`, sai thì 422 `RECIPE_INVALID`); mô tả ảnh qua `vision::describe` (lỗi hoặc không cấu hình thì bỏ qua, ghi `scene: null`); trả `{understood, scene, sliders, effects, skipped, unsupported, neutral, recipe_after, checks:[{region, metric, dir, before, after, outcome, source}], outside_warning, timings}`. Không lưu gì; không ghi câu lệnh hay mô tả vào log.
- [ ] Test: đơn vị cho dựng thân v7 (có/không `<scene>`), `prompt_v7_fits_context_budget` (≤ 20 500 ký tự); tích hợp với `EDP_LLM_BASE_URL` trỏ tới máy chủ giả (như test `ai_edit` hiện có) trả đầu ra cố định → `recipe_after` đúng, `checks` có mặt, 422 khi Recipe sai, 404 ảnh người khác.

### Task 6 (controller): bộ đo gắn ảnh `ai_img_real.rs`, chạy dev, chỉnh prompt v7, chạy test một lần
- [ ] Harness đọc `tests/data/ai_img_eval.json`, ảnh `EDP_G1D17_CAL/<mã>.f32`, Recipe vào = `auto_edit_adaptive(neutral-muse)`; chế độ A (v6, không scene, không vòng kiểm) và B (v7 + scene + vòng kiểm); mô tả mọi ảnh trước (một lần nạp mô hình thị giác); chấm bằng `ai_verify::region_metrics` theo `expect`/`forbid`/`neutral`; in từng ca và tổng theo `split`.

### Task 7: Editor dùng `ai-plan`
**Files:** `web/src/api/aiEdit.ts` (thêm `aiPlan`), `web/src/editor/AiPanel.tsx` (hoặc nơi gọi `hybrid.ts`), i18n, Vitest, e2e `d8a`/`d10c`/`d10d`/`d12`/`d14`.
- [ ] Ask AI gửi `{command, recipe: state.recipe}` tới `ai-plan`; hiển thị "AI thấy" (dòng cảnh), danh sách thay đổi (thanh + hiệu ứng, từ `sliders`/`effects`), **kết quả kiểm** (✓ đạt, ↻ đã sửa, ✗ chưa đạt, kèm số đo trước → sau), cảnh báo vùng ngoài; Apply = đặt `recipe_after` trong một thao tác `edit` (một bước Undo). 503/504/mất mạng: dự phòng từ khóa cục bộ như hiện có. Chặn câu hỏi/ngoài khả năng/tiêm lệnh cục bộ giữ nguyên.
