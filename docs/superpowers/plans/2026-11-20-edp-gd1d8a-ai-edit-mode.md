# GĐ1d8a Chế độ AI chỉnh ảnh — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:subagent-driven-development. Mã do subagent Haiku 5.5 viết, controller duyệt và chạy lại độc lập (CLAUDE.md quy tắc 5).

**Goal:** Công tắc Thủ công | AI ở Editor; ở chế độ AI, gõ lệnh → mô hình cục bộ trả mức thay đổi → mã đổi thành đề xuất giá trị thanh (cũ → mới) → Apply (một bước Undo).

**Architecture:** `llm.rs` tách `run_chat`; module mới `ai_edit.rs` (+ `POST /v1/images/{id}/ai-edit`); web thêm `aiEdits.ts` (mức → thay đổi), `AiPanel`, `ModeSwitch`, rút `ProposalList` từ `CommandBox`.

**Tech Stack:** Rust (axum, edp-analyze), React + TypeScript, Vitest, Playwright.

**Spec:** docs/superpowers/specs/2026-11-20-edp-gd1d8a-ai-edit-mode-design.md (mọi quyết định A1 đến A9, API mục 3, trạng thái ảnh mục 4, tiêu chí mục 6).

## Global Constraints

- Tiếng Việt cho chú thích, tài liệu; tên mã và khóa giữ tiếng Anh. Không `git`. Không thêm gói (`Cargo.lock`, `package.json` không đổi).
- Chỉ `127.0.0.1` cho `llama-server`; không yêu cầu mạng ra ngoài; không ghi câu lệnh vào nhật ký.
- `prompt` và `schema` đã viết sẵn ở `crates/edp-api/resources/ai_edit_prompt_v1.txt` và `ai_edit_schema_v1.json`: **không sửa** (controller chỉnh sau khi đo).
- Bộ đo `crates/edp-api/tests/data/ai_edit_eval.json` đã viết sẵn: **không sửa**.
- `edp-api.exe` của chủ dự án có thể đang chạy: **không dừng**; build và test `edp-api` bằng `CARGO_TARGET_DIR=E:\Project\EDP\target\d7c-test` (đã có bản build sẵn). PowerShell cần `. E:\tools\edp-env.ps1` trước `cargo`; chạy `npm` và `vitest` từ đường dẫn `E:\Project\EDP\web` viết hoa, `npm_config_cache=E:\tools\npm-cache`.
- Bộ nhớ ảo trống dưới 4 GB thì dừng và báo BLOCKED.

---

### Task 1: Backend `ai_edit` (Rust)

**Files:**
- Modify: `crates/edp-api/src/llm.rs` (tách `run_chat`), `crates/edp-api/src/lib.rs` (`pub mod ai_edit;`), `crates/edp-api/src/routes.rs` (route), `docs/api/openapi.yaml`
- Create: `crates/edp-api/src/ai_edit.rs`, `crates/edp-api/tests/ai_edit.rs`

**Interfaces (Produces):**
- `llm::run_chat(st: &AppState, body: String) -> Result<String, ApiError>`: lấy chỗ `st.llm.sem` (chờ tối đa `WAIT_LIMIT`, lỗi `busy()`), chọn chế độ (`mode(&st.config)`, thiếu thì `unavailable()`), với `Spawn` thì `check_model` rồi `wait_gpu_idle` rồi `complete_via_spawn`, với `Base` thì `chat`; trả `content` của `choices[0].message.content`. Các hàm `chat`, `serve_once`, `complete_via_spawn` nhận **thân yêu cầu đã dựng** (`body: &str`) thay cho `desc`. `llm::generate` gọi `run_chat(st, request_body(&desc))` và giữ nguyên hành vi (đệm, chặn tiêm lệnh, kiểm `contradicts_itself`); **mọi test hiện có của `llm.rs`, `generate.rs` vẫn đạt**.
- `ai_edit::PROMPT`, `ai_edit::SCHEMA` (`include_str!` hai tệp resources).
- `ai_edit::Photo { brightness: &'static str, contrast: &'static str, highlights_clipped: bool, shadows_clipped: bool, saturation: &'static str, cast: &'static str }` (`Serialize`) và `ai_edit::classify(a: &edp_analyze::Analysis, exposure: f64) -> Photo` theo spec mục 4 (ngưỡng đúng như spec; `mean_luma`, `luma_p05`, `luma_p95` nhân `2f64.powf(exposure)`).
- `ai_edit::Edit { scope: String, param: String, band: Option<String>, channel: Option<String>, level: i32 }` (`Serialize`, `Clone`, `PartialEq`, `Debug`).
- `ai_edit::Parsed { analysis: String, edits: Vec<Edit>, unsupported: Vec<String>, neutral: bool }`.
- `ai_edit::parse_output(content: &str) -> Result<Parsed, ()>`: giải JSON đúng schema (`deny_unknown_fields`; lỗi → `Err(())`), rồi: bỏ `level == 0`; `band`/`channel` `"none"` → `None`; `param == "hsl"` bắt buộc `band` hợp lệ và `channel` ∈ {hue, sat, lum} (thiếu → bỏ edit và thêm ghi chú vào `unsupported`); `param != "hsl"` thì `band` và `channel` đặt `None`; `scope != "whole"` chỉ nhận `exposure`, `temp`, `saturation`, `vibrance` hoặc `hsl` với `channel == sat` (khác → bỏ và thêm ghi chú tiếng Anh kiểu `"<param> cannot be set for <scope>; use the whole photo"`); trùng khóa `(scope, param, band, channel)` thì cộng mức rồi kẹp ±3 (kết quả 0 thì bỏ); tối đa 12 edits; cắt `analysis` 200 ký tự và mỗi `unsupported` 80 ký tự, tối đa 6 ghi chú; **tự mâu thuẫn**: nếu `edits` còn và một ghi chú `unsupported` chứa (không phân biệt hoa thường) `"not a photo edit request"` thì xóa hết `edits`; `neutral = edits.is_empty()`.
- `ai_edit::request_body(command: &str, photo: &Photo, current: &BTreeMap<String, f64>) -> String`: giống `llm::request_body` (cùng `temperature 0`, `seed 1`, `max_tokens 512`, `cache_prompt false`, `enable_thinking false`, `response_format` json_schema `strict` tên `"edits"` với `SCHEMA`) nhưng system là `PROMPT` và user là ba khối:
  `<photo>\nbrightness: dark|normal|bright\ncontrast: …\nhighlights clipped: yes|no\nshadows clipped: yes|no\nsaturation: …\ncast: …\n</photo>\n<sliders>\nexposure=0.3 temp_kelvin=5200 tint=0 contrast=10 highlights=-20 shadows=15 whites=0 blacks=0 vibrance=5 saturation=0 clarity=0\n</sliders>\n<command>\n{command}\n</command>` (thanh theo thứ tự cố định `exposure, kelvin→temp_kelvin, tint, contrast, highlights, shadows, whites, blacks, vibrance, saturation, clarity`, thiếu khóa thì mặc định `0` và kelvin `6500`; số in bằng `{}` của `f64` đã làm tròn 2 chữ số thập phân).
- `ai_edit::run(st: &AppState, command: &str, photo: &Photo, current: &BTreeMap<String, f64>) -> Result<Parsed, ApiError>`: nếu `intent::looks_like_injection(command)` → `Parsed` trung tính với `unsupported = ["Not a photo edit request"]`, **không gọi mô hình**; ngược lại `llm::run_chat(st, request_body(..))` rồi `parse_output` (lỗi → `LLM_BAD_OUTPUT` 502 như `bad_output()` của `llm.rs`: làm hàm đó `pub(crate)`).
- `ai_edit::handler`: `POST /v1/images/{id}/ai-edit` đúng spec mục 3 (body `command`, `current`, `engine`): `llm::clean_description(&command)` lỗi → 422 `COMMAND_INVALID` (đổi mã lỗi từ `DESCRIPTION_INVALID`); `engine` có mặt và khác `"local"` → 422 `AI_ENGINE_UNAVAILABLE`; ảnh của chính người gọi (`st.store.get_image(&user.id, &id)`, thiếu → `ApiError::not_found()`), `status != "ready"` → 409 `IMAGE_NOT_READY`; `current`: chỉ giữ 11 khóa cho phép với giá trị hữu hạn, tối đa 16 khóa trong thân; đọc proxy bằng `preview::load_proxy(&storage::proxy_path(&st.config, &user.id, &id))` trên `spawn_blocking`, `edp_analyze::analyze(&proxy, &NormalizeParams::default())` (lỗi → 500 nội bộ có ghi nhật ký không kèm nội dung lệnh), `classify`; trả JSON theo spec (`analysis`, `edits`, `unsupported`, `neutral`, `photo`, `elapsed_ms`). Không ghi nội dung lệnh vào nhật ký (chỉ độ dài, số edit, thời gian).

**Tests (`tests/ai_edit.rs`, máy chủ giả như `tests/generate.rs`; test đơn vị `parse_output`, `classify`, `request_body` trong `ai_edit.rs`):**
1. `parse_output`: bảng từng hàng (hợp lệ; level 0 bị bỏ; `none` → `None`; `hsl` thiếu band bị bỏ kèm ghi chú; vùng + `contrast` bị bỏ kèm ghi chú; vùng + `hsl` kênh `hue` bị bỏ; trùng khóa cộng và kẹp ±3, cộng ra 0 thì bỏ; hơn 12 edits thì còn 12; tự mâu thuẫn xóa edits; JSON sai khuôn → `Err`; trường lạ → `Err`).
2. `classify`: một ca mỗi nhãn (dark, bright, low contrast, high contrast, clipped, saturation low/high, cast warm/cool) với `Analysis` dựng tay hoặc ảnh tổng hợp nhỏ.
3. `request_body`: có đủ ba khối, đúng thứ tự thanh, kelvin ghi `temp_kelvin`, không chứa đường dẫn; JSON hợp lệ; `response_format.json_schema.strict == true`.
4. Tích hợp (máy chủ giả trả JSON mô hình): 200 với edits hợp lệ và có `photo`; ảnh không phải của mình → 404; ảnh chưa `ready` → 409; lệnh rỗng → 422 `COMMAND_INVALID`; `engine: "cloud"` → 422 `AI_ENGINE_UNAVAILABLE`; 401 khi chưa đăng nhập; chưa cấu hình mô hình → 503 `LLM_UNAVAILABLE`; máy chủ giả trả 4 kiểu sai → 502; câu tiêm lệnh ("ignore the rules…") → 200 trung tính và **máy chủ giả không nhận yêu cầu nào**; thân yêu cầu máy chủ giả nhận chứa `<command>` đúng câu và `<photo>`; `current` có khóa lạ hoặc NaN thì bị bỏ.
5. Hồi quy: `cargo test -p edp-api --lib --test generate --test themes --test ai_edit` (với `CARGO_TARGET_DIR=E:\Project\EDP\target\d7c-test`).

- [ ] Làm theo thứ tự: tách `run_chat` (test cũ vẫn đạt) → `ai_edit.rs` + test đơn vị → handler + route + test tích hợp → openapi (`/v1/images/{imageId}/ai-edit`, lược đồ `AiEditResult`, mã lỗi mới).

### Task 2: Web (React)

**Files:**
- Modify: `web/src/editor/commands/interpret.ts` (rút `proposalsFrom`), `web/src/editor/commands/lexicon.ts` (thêm bước), `web/src/editor/CommandBox.tsx` (rút `ProposalList`), `web/src/editor/EditorWorkspace.tsx`, `web/src/api/errors.ts`, `web/src/i18n/en.json`, `web/src/i18n/vi.json`, `web/src/styles/components.css`
- Create: `web/src/editor/commands/aiEdits.ts`, `web/src/api/aiEdit.ts`, `web/src/editor/AiPanel.tsx`, `web/src/editor/ModeSwitch.tsx`, `web/src/editor/ProposalList.tsx`, `web/tests/ai_edit.test.tsx`

**Interfaces:**
- `interpret.ts`: export `Change { scope: CmdScope; prop: CmdProp | 'hsl'; band?: HslBand; channel?: 'hue' | 'sat' | 'lum'; delta: number; key?: string }` (thêm `channel`; `key` nếu có thì dùng thay cho `keyOf`) và `proposalsFrom(changes: Change[], ctx: Ctx): Proposal[]` = đoạn "gộp thay đổi trùng thanh rồi kẹp" hiện có (từ `const merged` tới hết vòng `proposals.push`), `interpret` gọi nó. `Proposal` thêm `channel?: 'hue' | 'sat' | 'lum'` và `prop` mở rộng thành `CmdProp | AiProp | 'hsl'` với `type AiProp = 'tint' | 'whites' | 'blacks' | 'clarity'`. **Hành vi và test của lệnh từ khóa không đổi** (`web/tests/` hiện có đều đạt).
- `lexicon.ts`: `STEP` thêm `tint: 10, whites: 20, blacks: 20, clarity: 20, hslHue: 15, hslLum: 20` (`as const`).
- `api/aiEdit.ts`: `interface AiEdit { scope: 'whole' | 'skin' | 'background' | 'subject'; param: string; band: string | null; channel: 'hue' | 'sat' | 'lum' | null; level: number }`, `interface AiEditResult { analysis: string; edits: AiEdit[]; unsupported: string[]; neutral: boolean; photo: Record<string, unknown>; elapsed_ms: number }`, `aiEdit(imageId: string, command: string, current: Record<string, number>): Promise<AiEditResult>` (`POST /v1/images/${encodeURIComponent(id)}/ai-edit`, thân `{command, current, engine: 'local'}`, dùng `api` của `web/src/api/http.ts`).
- `aiEdits.ts`: `LEVEL_FACTOR_AI = { 1: 0.5, 2: 1, 3: 2 }`; `editsToChanges(edits: AiEdit[]): Change[]` (vùng `subject` giữ nguyên `subject`; `param` `temp` toàn ảnh dùng bước `STEP.kelvin` và khóa `kelvin`, vùng dùng `STEP.temp` và khóa `temp`; `hsl` khóa `hsl-<band>-<channel>` (`hslId` của `recipeEdit`) với bước `hslSat`/`hslHue`/`hslLum`; `exposure` ... theo `STEP`; `delta = sign(level) * LEVEL_FACTOR_AI[|level|] * step`); `currentValues(ctx: Ctx): Record<string, number>` = giá trị của 11 thanh toàn ảnh (`exposure, kelvin, tint, contrast, highlights, shadows, whites, blacks, vibrance, saturation, clarity`) qua `ctx.value('whole', key)`.
- `ProposalList.tsx`: danh sách đề xuất + hộp kiểm + ô giá trị sửa được, rút nguyên từ `CommandBox` (props: `rows`, `off`, `setOff`, `edited`, `setEdited`, `idBase`); `CommandBox` dùng lại nó, **không đổi hành vi**; tên điều khiển (`controlName`) hỗ trợ `tint, whites, blacks, clarity` (`editor.control.<prop>`) và `hsl` với `hue`/`lum` (khóa i18n mới `editor.hsl.hue`, `editor.hsl.lum`, mẫu như `editor.hsl.sat`).
- `ModeSwitch.tsx`: `ModeSwitch({ mode, onChange })` nhóm hai nút radio (`role="radiogroup"`, nhãn "Edit mode"), `mode: 'manual' | 'ai'`; nhớ ở `localStorage` khóa `edp.editor.mode` (đọc/ghi trong try/catch) ở `EditorWorkspace`, mặc định `manual`.
- `AiPanel.tsx`: props giống `CommandBox` cộng `imageId: string`; ô `textarea` 300 ký tự (Enter gửi, Shift+Enter xuống dòng), nút "Ask AI" (khóa khi rỗng hoặc đang chờ), trạng thái chờ `role="status"` "Thinking… (about 10 seconds)", dòng "Understood as", `ProposalList` + Apply (n)/Cancel (cùng `onApply`, `onNeedMasks` khi có đề xuất vùng), "Not applied" liệt kê `unsupported`, `neutral` → "Nothing to change…", lỗi `role="alert"` qua `apiErrorMessage`; mẹo gõ tiếng Việt có dấu; ví dụ gợi ý bấm điền ô.
- `EditorWorkspace.tsx`: `ModeSwitch` ở đầu `editor-panel`; `mode === 'manual'` hiện `CommandBox` như cũ, `mode === 'ai'` hiện `AiPanel`; mọi thứ khác không đổi. Đổi chế độ không đổi Recipe.
- `errors.ts` và i18n: mã `COMMAND_INVALID`, `AI_ENGINE_UNAVAILABLE` (và dùng lại `LLM_*`); thông điệp `LLM_UNAVAILABLE` ở khung AI thêm gợi ý chế độ Thủ công (khóa riêng `ai.unavailableHint`). i18n EN và VI **đủ cặp** (bản VI viết tự nhiên).

**Tests (`tests/ai_edit.test.tsx`, mẫu `mockFetch` của `tests/d7b.test.tsx`):**
1. `editsToChanges`: bảng từng hàng (mức ±1, ±2, ±3 → ×0,5, ×1, ×2 của bước; `temp` toàn ảnh dùng kelvin 400, vùng dùng 15; `hsl` hue/sat/lum; vùng `subject`); `proposalsFrom` kẹp vào khoảng và đánh dấu `atLimit`, cộng trùng.
2. `currentValues` đủ 11 khóa.
3. `AiPanel`: gõ → gọi đúng `POST /v1/images/<id>/ai-edit` với `X-EDP-Request`, `command`, `current`, `engine: 'local'`; hiện chờ rồi "Understood as" và bảng cũ → mới; **chưa gọi `onApply` trước khi bấm Apply**; Apply gọi `onApply` đúng một lần với các mục đã chọn và giá trị đã sửa; bỏ chọn một dòng thì không áp dòng đó; `neutral` hiện "Nothing to change"; `unsupported` hiện "Not applied"; lỗi 503 `LLM_UNAVAILABLE` hiện thông điệp kèm gợi ý Thủ công; Esc hoặc Cancel xóa đề xuất.
4. `ModeSwitch` và `EditorWorkspace`: mặc định Thủ công (có ô Command từ khóa, không có khung AI); chọn AI hiện khung AI và ẩn ô Command; lựa chọn nhớ qua `localStorage` (đọc lỗi thì mặc định Thủ công).
5. `CommandBox` và bộ diễn giải: **mọi test d6c4 hiện có vẫn đạt**.
6. i18n EN = VI; `tsc` sạch; `npm test` cả bộ đạt; `npx vite build` thành công.

- [ ] Làm theo thứ tự: refactor `interpret.ts` + `lexicon.ts` + `ProposalList` (test d6c4 vẫn đạt) → `aiEdits.ts` + `api/aiEdit.ts` + test → `AiPanel`, `ModeSwitch`, nối `EditorWorkspace`, i18n, CSS → test giao diện.

### Task 3: Đo chất lượng với mô hình thật (controller)

**Files:** Create `crates/edp-api/tests/ai_edit_real.rs`; Modify `crates/edp-api/resources/ai_edit_prompt_v1.txt` (chỉ controller, chỉ dựa trên **dev**); Create `docs/gd1/GD1d8a-results.md`.

- [ ] Viết `ai_edit_real.rs`: biến `EDP_AI_EVAL_SPLIT` (`dev` mặc định, `test`), nạp `ai_edit_eval.json`, dựng `AppState` như `generate_real.rs`, gọi `ai_edit::run` cho từng câu (tuần tự), chấm theo `expect`/`forbid`/`neutral` (quy tắc ở `_note` của tệp), ghi `target\review\g1d8a\eval_<split>.json` (từng câu: lệnh, edits, đạt/không, ms) và in tỷ lệ đạt tổng và theo nhóm. `test`: `assert` tổng ≥ 70% và nhóm `neutral` 100%; `dev`: chỉ in.
- [ ] Chạy `dev`; chỉnh prompt tối đa hai vòng; **đóng băng prompt**; chạy `test` đúng một lần; ghi số thật (kể cả khi không đạt: không chỉnh prompt theo `test`, báo `FAIL` có điều kiện).

### Task 4: e2e, tài liệu, CR-003

- [ ] `web/e2e/d8a.spec.ts` (Chrome, Edge, RAW thật, mô hình thật): mở Editor, chọn AI, gõ "make it brighter", thấy đề xuất `Exposure`, **Recipe chưa đổi** (đọc `/recipe` trước và sau), Apply → Recipe và ảnh đổi, Undo → trả lại, axe khối AI, không mạng ra ngoài; ghi thời gian gõ → đề xuất.
- [ ] `tools/web/run_e2e_web.ps1` đã đặt biến mô hình; chạy theo cách d7c (build riêng `target\d7c-test`).
- [ ] `docs/gd1/GD1d8a-results.md`, `docs/gd1/GD1d8a-huong-dan-duyet-che-do-ai.md`, `docs/srs/CR-003-ai-dam-may-chi-van-ban.md`, CLAUDE.md (hàng bản đồ + gạch đầu dòng), `docs/ops/deployment.md` nếu có cấu hình mới (không có), bộ nhớ dự án.
