# GĐ1d18 — AI máy chủ hiểu ảnh, đổi thành Recipe, kiểm bằng số đo: kết quả

Ngày: 2026-11-26. Spec: [2026-11-26-edp-gd1d18-ai-understands-photo-design.md](../superpowers/specs/2026-11-26-edp-gd1d18-ai-understands-photo-design.md); plan: [2026-11-26-edp-gd1d18-ai-understands-photo.md](../superpowers/plans/2026-11-26-edp-gd1d18-ai-understands-photo.md); spike [S-16](../spikes/S-16-results.md). Nguồn: CR-006, FR-043 (v0.13 đã duyệt). **Chờ chủ dự án duyệt bằng mắt (`PENDING_OWNER`).**

## Đã làm
- **Bảng mẫu hiệu ứng dùng chung** `themes/effect-presets.json` (24 mẫu, 5 nhóm, màu, bước thanh, 8 hướng nắng): web đọc từ tệp này (tên export giữ nguyên), Rust `include_str!`.
- **`ai_apply`** (Rust): đổi đầu ra AI (`edits`, `effects`) thành Recipe, cài lại hành vi web (bước thanh, kẹp biên, kelvin As shot, lớp vùng, hiệu ứng, 5 nhóm, giới hạn 12). Đối chiếu với **176 ca fixtures do web sinh** (`crates/edp-api/tests/data/ai_apply_fixtures.json`, `web/src/editor/commands/aiApplyFixtures.test.ts`): **176/176 khớp**, sai số thực ≤ 1e-9 (làm tròn kiểu JS `toFixed` cài riêng).
- **`vision`**: Qwen3-VL-4B-Instruct Q4_K_M + mmproj Q8_0 qua `llama-server --mmproj` (băm SHA-256 kiểm lần đầu), ảnh 768 px, đệm `images/<id>/cache/vision-v1.json`, chia sẻ một chỗ VRAM với Qwen3-4B (dừng cái này trước khi nạp cái kia). Cấu hình `EDP_VLM_MODEL`, `EDP_VLM_MMPROJ`. Test thật: 9,4 s lần đầu, 0 ms lần hai (đệm), không còn `llama-server` sót. Lỗi tìm được: test kết thúc khi `llama-server` còn sống làm runtime treo 26 phút (nay gọi `stop_resident`).
- **Prompt v7** (`ai_edit_prompt_v7.txt`, schema v7 = v6): thêm khối `<scene>` và quy tắc dùng cảnh (hướng sáng mặc định theo `main_light`, đối chiếu chủ thể/nền, ngược sáng thì nâng chủ thể không nâng cả ảnh); 5352 token (v6: 5372) nên không phải tăng ngữ cảnh 6144. `ai-plan` **luôn dùng v7**; `EDP_AI_EDIT_PROMPT_VERSION` (mặc định 6) chỉ còn cho `ai-edit` cũ.
- **`ai_verify`** (vòng kiểm bằng số đo): từ mỗi thay đổi suy ra kỳ vọng đo được theo vùng (toàn ảnh, da, nền, người; `exposure`→L trung vị, `shadows`→L p25, `highlights`→L p90, `contrast`→L p95−p05, `temp`/`kelvin`→b, `tint`→a, `saturation`/`vibrance`→chroma, hiệu ứng ánh sáng→L toàn ảnh); render trước/sau bản 512 px (`render_for_measure`); chưa đạt thì **một vòng** nhân đôi mức rồi đo lại (`pass`/`fixed`/`fail`); cảnh báo khi vùng ngoài vùng đích đổi > 0,02 L.
- **`POST /v1/images/{id}/ai-plan`** `{command, recipe}` → `{understood, scene, sliders, effects, skipped, unsupported, neutral, recipe_after, checks, outside_warning, timings}`; không lưu. Editor (thẻ Ask AI) dùng endpoint này: hiện "AI sees", danh sách thay đổi, kết quả kiểm ✓ ↻ ✗ kèm số đo trước → sau, Apply đặt `recipe_after` trong một bước Undo; dự phòng từ khóa khi 503/504.

## Số đo (lệnh đã chạy)
- `edp-api` lib **64**, `ai_apply` 176/176, `ai_plan` 3 (máy chủ mô hình giả), `ai_edit` 18, `vision_real` 1 (mô hình thật), `batches` 6; Vitest **752** (45 tệp), i18n 686 khóa EN = VI; wasm không đổi.
- **Bộ đo gắn ảnh** (`crates/edp-api/tests/data/ai_img_eval.json`: 40 ca do trợ lý viết **trước** khi chỉnh prompt, 10 ảnh RAW thật bộ hiệu chuẩn, Recipe vào = auto-edit `neutral-muse`; chấm bằng số đo trên ảnh render, không chấm bằng chiều thanh kéo; chia dev 16 / test 24 trước lần chạy đầu; prompt v7 chỉ chỉnh về độ dài, không chỉnh theo kết quả dev; test chạy **một lần**):

| | v6, không nhìn ảnh, không kiểm (A) | v7 + mô tả ảnh + vòng kiểm (B) |
|---|---|---|
| dev (16) | đạt 9, trượt 6, hỏng 1 | đạt 8, trượt 7, hỏng 1 |
| **test (24)** | **đạt 13 (54%)**, trượt 9, hỏng 2 | **đạt 16 (67%)**, trượt 6, hỏng 2 |

"Hỏng" là ca không đo được (vùng da dưới 1% điểm ảnh): lỗi của bộ đo, không phải của mô hình (3 ca trong 40). Ngưỡng đặt trước ≥ 70%: **chưa đạt** (67%); B hơn A 3 ca trên test nhưng kém 1 ca trên dev: chênh nhỏ, ít ca, không kết luận chắc.

## Phân tích ca trượt của B (test)
- `t06` (da vàng → trung tính) và `d06`: mô hình chọn **sai chiều** nhiệt độ (làm ấm thêm). Vòng kiểm không bắt được vì kỳ vọng suy từ chính thay đổi, không suy từ câu lệnh.
- `t11`, `t21`, `d15`: không có thay đổi nào dù câu rõ ràng (màu tường vàng, màu xanh): mô hình trả rỗng.
- `t14`, `t18`: đổi đúng loại nhưng sai chiều đo ("sáng sủa" làm giảm L trung vị 0,014; "ấm và sáng" làm lạnh đi).
- `t09` (câu hỏi "bạn có thể làm gì với ảnh này?"): mô hình vẫn sửa; web chặn câu hỏi cục bộ nên trong Editor không đến máy chủ; **máy chủ thiếu cổng này** → thêm ở GĐ1d19 (lô và `ai-plan`).
- Vòng kiểm hiệu quả hạn chế khi mức đổi nhỏ so với ngưỡng (ví dụ `shadows` +20 chỉ đổi L p25 0,004).

## Kết luận
Hướng "mô hình nhìn ảnh + máy chủ tự đổi thành Recipe + kiểm bằng số đo" chạy được từ đầu đến cuối và cho kết quả minh bạch (người dùng thấy AI hiểu gì, đổi gì, đo được gì), nhưng **độ đúng của mô hình 4B với câu diễn đạt tự do vẫn là giới hạn** (67% trên 24 ca, ngưỡng 70%). Nâng thêm cần mô hình ngôn ngữ lớn hơn (đám mây chỉ-văn-bản, CR-003, đang Proposed) hoặc vòng sửa có hỏi lại mô hình; chưa làm.

## Giới hạn
- Bộ đo do trợ lý viết, 10 ảnh đa số chân dung; hai nửa dev/test nhỏ; số đo "đạt" là ngưỡng đặt trước (L 0,01; chroma 0,003; ấm/tint 0,002).
- Bộ cũ `blind2` (40) và `d14_holdout` (12) **chưa chạy với v7** (harness cũ hỗ trợ v3–v6; v7 chỉ dùng ở `ai-plan`, `ai-edit` cũ vẫn v6).
- `hsl-*-sat` đo chroma cả vùng, chưa giới hạn theo dải màu; `plan()` chạy phần CPU trực tiếp trong tác vụ async.
- Playwright thật (Chrome) sau khi Editor đổi sang `ai-plan`: nhóm `d12|d14|AI thật|d19|ux2` 8 đạt, 1 hỏng (axe của GĐ1d16, đã sửa và chạy lại đạt); chưa chạy Edge và các bài `d7b`, `d6c4` cũ.
