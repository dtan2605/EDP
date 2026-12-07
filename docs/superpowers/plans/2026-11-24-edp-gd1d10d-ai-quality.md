# GĐ1d10d: chế độ AI chính xác và nhanh — plan

Spec: docs/superpowers/specs/2026-11-24-edp-gd1d10d-ai-quality-design.md. Làm **sau** d10b (cần các mẫu mới trong prompt v3 và lexicon). Code do Haiku viết, tôi duyệt và chạy lại độc lập. Bộ đo mù `crates/edp-api/tests/data/ai_edit_eval_v3_blind.json` đã viết **trước** mọi chỉnh sửa và chỉ chạy một lần mỗi cấu hình đóng băng.

Quy ước chung như plan d10b (PowerShell nạp `E:\tools\edp-env.ps1`, `-j 1`, không commit, ghi tệp bằng Write/Edit, bộ nhớ ảo dưới 3 GB thì dừng).

## Task 1: S-14 (ghi số đo)
Tôi làm: docs/spikes/S-14-results.md từ số đo `llama-server` riêng (khởi động 3,7 s; nạp prompt 2425 token 9,4–10,2 s; sinh 85 token 3,4 s; `cache_prompt` bật, máy chủ nóng: tổng 3,4 s). Mã ném đi ở thư mục scratchpad.

## Task 2: máy chủ mô hình chạy sẵn (Rust, `edp-api`)
Files: `crates/edp-api/src/llm.rs`, `config.rs` (`EDP_LLM_IDLE_SECONDS` mặc định 300), `lib.rs`/`state` (trạng thái `Resident`), `queue.rs` (dừng khi job export bắt đầu), `ai_edit.rs` và nơi sinh chủ đề (`cache_prompt: true`), `tests/ai_edit.rs`/`tests/generate.rs` (máy chủ giả), docs/ops/deployment.md, docs/api/openapi.yaml.
Theo mục 2.1 của spec: thay `complete_via_spawn` bằng tiến trình chạy sẵn trong Job Object (khởi động ở yêu cầu đầu, dùng lại, tự dừng sau thời gian rỗi và khi `edp-api` thoát; dừng khi job `export` bắt đầu; kiểm băm như cũ; cổng ngẫu nhiên; vẫn chờ `wait_gpu_idle`). Chế độ `Base` (test) không đổi. Test: yêu cầu thứ hai dùng lại tiến trình (đếm số lần khởi động bằng máy chủ giả có lệnh chạy được), tự dừng sau rỗi (đặt thời gian rỗi 1–2 giây), dừng khi export, tắt `edp-api` không để lại `llama-server.exe`. Kiểm thật: một lượt bằng mô hình thật (`ai_edit_fx_real` hoặc e2e) xác nhận tổng thời gian câu thứ hai giảm.

## Task 3: prompt v3 và schema v3 (Rust tài nguyên)
Files: `crates/edp-api/resources/ai_edit_prompt_v3.txt`, `ai_edit_schema_v3.json` (enum `preset` thêm `glow, soft, halation, bgblur, rays, chroma, mist, goldenhour, moody, bluehour`), `ai_edit.rs` (`PRESETS`, phiên bản 3, mặc định 3), `config.rs`. v1 và v2 đóng băng. Prompt ngắn gọn (≤ 2000 token) giữ hợp đồng đầu ra. Chỉnh prompt **chỉ trên bộ dev** (`ai_edit_eval_v2.json` split dev; thêm vài câu dev cho mẫu d10b vào một tệp dev riêng nếu cần), tối đa hai vòng; bộ mù không dùng để chỉnh.

## Task 4: lai từ khóa + mô hình (web)
Files: `web/src/editor/commands/hybrid.ts` (mới), `aiEdits.ts`, `lexicon.ts` (mở rộng từ đồng nghĩa: dựa trên câu dev), `AiPanel.tsx` (gọi lai; nhãn nguồn "local"/"AI"; "Understood locally" khi không gọi mô hình), i18n en/vi, test Vitest `web/tests/hybrid.test.ts(x)`.
Theo mục 2.2 của spec. Hàm thuần `planHybrid(command, ctx)` → `{ local: Interpretation, remainder: string[] }`; `mergeHybrid(local, ai, commandText)` → đề xuất cuối (từ khóa thắng khi trùng; neo màu, hướng, động từ của hiệu ứng AI bằng bộ từ khóa).

## Task 5: bộ chạy bộ đo mù ba cấu hình
Files: `web/tests-eval/hybrid.eval.ts` (vitest cấu hình riêng không chạy trong `npm test`), `tools/web/run_ai_eval.ps1` (dựng máy chủ thử, tải một ảnh, chạy). Cấu hình L (chỉ `interpret`), M (chỉ mô hình v3: gọi `/ai-edit` với toàn câu), H (lai). Chấm theo cùng luật `ai_edit_fx_real.rs` (thanh: scope, param, dấu, min/max; hiệu ứng: preset, action, color, from; trung tính). Ghi `target\review\d10d\eval_blind_<cfg>.json`. **Tôi** chạy bộ mù một lần mỗi cấu hình và báo số thật.

## Task 6: e2e thật và tài liệu
Tôi làm: `web/e2e/d10d.spec.ts` (câu tiếng Anh, Việt có dấu, không dấu; thanh và hiệu ứng; Apply; Undo; câu từ khóa hiểu hết không gọi `/ai-edit`), chạy Chrome và Edge, hồi quy d8a, d10c; biên bản docs/gd1/GD1d10d-results.md, hướng dẫn duyệt, CLAUDE.md, bộ nhớ.
