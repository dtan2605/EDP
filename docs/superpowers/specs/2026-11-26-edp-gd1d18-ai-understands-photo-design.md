# GĐ1d18 — AI chỉnh ảnh ở máy chủ: hiểu ảnh, đổi thành Recipe, kiểm bằng số đo: thiết kế

Ngày: 2026-11-26. Nguồn: CR-006 (SRC-022, DEC-040), FR-043 (v0.13 nháp). Chủ dự án (trích): "phần promt AI phải kĩ lưỡng đầu ra đúng theo yêu cầu chỉnh ảnh phải chất lượng chứ không phải là ăn theo từ khóa, phải là hiểu ngữ cảnh, hiểu hình ảnh, hiểu yêu cầu đầu vào và đưa đúng đầu ra". Lát hai của CR-006, sau GĐ1d17; GĐ1d19 (lô) dùng lõi của lát này. Thực thi theo chỉ dẫn tự chủ và lời dặn "tự duyệt".

## 1. Hiện trạng
- Chế độ AI (GĐ1d8a → d14): trình duyệt gửi câu lệnh và 11 giá trị thanh; máy chủ đo `PhotoReport` từ proxy (độ sáng, tương phản, cháy, ám màu, tỷ lệ người, da và nền) rồi hỏi Qwen3-4B (prompt v6) → `edits` (vùng, thanh, chiều, mức) + `effects` (mẫu, thao tác, màu, hướng). **Việc đổi đầu ra thành Recipe nằm ở trình duyệt** (`aiEdits.ts`, `interpret.ts`, `effectsEdit.ts`): máy chủ không tự chỉnh được ảnh nào (lô cần việc này).
- Mô hình **không nhìn thấy ảnh**: chỉ thấy số đo. Không biết ánh sáng đến từ đâu, cảnh gì, chủ thể là ai.
- **Không kiểm kết quả**: đề xuất "da sáng hơn" không được đo lại trên ảnh đã render.

## 2. Spike S-16 (mô hình thị giác cục bộ) — kết quả dùng cho lát này
Xem `docs/spikes/S-16-results.md`. Chọn **Qwen3-VL-4B-Instruct** (Apache-2.0, GGUF chính thức của Qwen) Q4_K_M + mmproj Q8_0 qua `llama-server` b12556 (`--mmproj`): nạp khoảng 8 s, 4–5 s mỗi ảnh 768 px, VRAM khoảng 3,7/4 GB nên **không chạy cùng lúc** với Qwen3-4B; mô tả cảnh, chủ thể, hướng sáng dùng được, mục "vấn đề của ảnh" không tin cậy (để số đo làm việc này).

## 3. Thiết kế

### 3.1 Hiểu ảnh (`edp-api::vision`)
- Đầu vào: proxy render "Trước" (phơi sáng chuẩn hóa, sRGB, đúng chiều xoay của ảnh), cạnh dài 768 px, JPEG 90 — **chỉ gửi tới `llama-server` trên 127.0.0.1**.
- Đầu ra (JSON schema ép bằng `response_format`): `scene` (indoor/outdoor/studio/mixed), `time_of_day` (day/golden_hour/blue_hour/night/unknown), `main_light` (front/back/side_left/side_right/top/flat_overcast/mixed), `people` (0–20), `subject` (≤ 80 ký tự), `background` (≤ 80), `mood` (≤ 60). Không có mục "problems".
- Đệm theo ảnh: `images/<id>/cache/vision-v1.json` (ảnh không đổi thì không hỏi lại).
- Chạy như `llm.rs`: `llama-server` trong Job Object, mô hình và mmproj kiểm SHA-256 lần đầu, cấu hình `EDP_VLM_MODEL`, `EDP_VLM_MMPROJ` (tùy chọn; thiếu thì bỏ bước hiểu ảnh và ghi "không có mô tả ảnh"), cùng hàng đợi GPU với mô hình ngôn ngữ (một mô hình trong VRAM một lúc: dừng máy chủ mô hình kia trước khi nạp).
- Câu chữ của mô tả là **dữ liệu**, không phải lệnh: lọc bằng `looks_like_injection` trước khi đưa vào prompt; cắt độ dài.

### 3.2 Prompt v7
- v6 + dòng `scene:` (một dòng từ mục 3.1) đặt sau báo cáo đo; quy tắc mới: (a) hướng nắng/rim/backlight lấy theo `main_light` khi câu lệnh không nói hướng; (b) chủ thể/nền trong câu lệnh đối chiếu với `subject`/`background`; (c) không có dòng `scene:` thì hành xử như v6.
- Ngân sách: prompt ≤ ngưỡng của `prompt_v6_fits_context_budget` (ngữ cảnh 6144).
- Không đổi lược đồ đầu ra so với v6 (`reason`, `edits`, `effects`), để mọi thứ phía sau giữ nguyên. `EDP_AI_EDIT_PROMPT_VERSION` mặc định 7 khi đạt mục 5 tiêu chí 4; v6 giữ để quay lại.

### 3.3 Đổi đầu ra AI thành Recipe ở máy chủ (`edp-api::ai_apply`)
- Bảng dữ liệu dùng chung: **`themes/effect-presets.json`** chứa `presets` (20 mẫu đơn), `looks` (5 nhóm), `colors`, `steps` (bước của thanh), `sun` (điểm và góc của 8 hướng), `ai_amount_scale`. Web (`effectsEdit.ts`, `lexicon.ts`) **đọc từ tệp này** thay cho hằng số trong mã (một nguồn sự thật); Rust `include_str!`.
- `apply_ai(recipe hiện tại, Parsed, masks có/không) -> (Recipe mới, Vec<Proposal>)` cài lại đúng hành vi của `proposalsFromEdits` + `effectsFromAi` + `applyEffectProposal` + tạo lớp vùng (`regions.ts`: tìm hoặc tạo lớp Da/Nền/Người/Quần áo) của web.
- **Đối chiếu tất định với web:** Vitest sinh `crates/edp-api/tests/data/ai_apply_fixtures.json` (khoảng 40 ca: mỗi ca là Recipe vào + đầu ra AI → Recipe ra của TS); test Rust đọc và so bằng nhau (số thực sai ≤ 1e-9). Ca gồm: thanh toàn ảnh, vùng da/nền/người, HSL, temp toàn ảnh (Kelvin) và vùng, thêm/bỏ/mạnh hơn/yếu hơn hiệu ứng, 5 nhóm có hướng, đầy 12 hiệu ứng, kẹp biên.

### 3.4 Vòng kiểm bằng số đo (`edp-api::ai_verify`)
- Từ mỗi `edit` suy ra **kỳ vọng đo được** trên ảnh kết quả, theo vùng (toàn ảnh, da, nền, người — mặt nạ của mô hình hiện có): `exposure` → trung vị L của vùng; `shadows`/`blacks` → L p25; `highlights`/`whites` → L p90; `contrast` → L p95 − p05; `temp` → b trung bình (ấm là tăng); `tint` → a trung bình; `saturation`/`vibrance` → chroma trung bình; `hsl sat` → chroma của điểm thuộc dải màu; `hsl lum` → L của điểm thuộc dải. Hiệu ứng: thêm ánh sáng → L trung vị toàn ảnh hoặc vùng tăng; vignette → L viền giảm.
- Render "trước" và "sau" bằng `render_for_measure` (GĐ1d17, 512 px, có lớp vùng và hiệu ứng). Một kỳ vọng **đạt** khi đổi đúng chiều và lớn hơn ngưỡng (L: 0,01; chroma: 0,003; a/b: 0,002). Ngoài ra **canh vùng ngoài**: lệnh chỉ cho một vùng mà phần ngoài vùng đổi L trung vị quá 0,02 thì ghi cảnh báo.
- Kỳ vọng nào chưa đạt: **một vòng sửa**: nhân thay đổi của thanh đó với 2 (vẫn kẹp biên), render lại, đo lại. Kết quả mỗi kỳ vọng: `pass` / `fixed` / `fail` (kèm số đo trước/sau).

### 3.5 API
- `POST /v1/images/{id}/ai-plan` `{command, recipe}` (Recipe hiện tại của trình duyệt): trả `{understood, scene, proposals, effects, recipe_after, checks, timings}`; **không lưu**. Chặn tiêm lệnh, câu hỏi, câu ngoài khả năng như `ai-edit`.
- `ai-edit` cũ giữ nguyên (tương thích).
- Editor (chế độ Ask AI) chuyển sang `ai-plan`: hiển thị "AI thấy" (dòng cảnh), đề xuất, **kết quả kiểm** (đạt / đã sửa / chưa đạt); Apply đặt `recipe_after` trong một bước Undo (BR-008). Từ khóa cục bộ vẫn là dự phòng khi 503/504.

## 4. Bộ đo gắn ảnh (viết trước khi chỉnh prompt v7)
`crates/edp-api/tests/data/ai_img_eval.json`: khoảng 40 ca trên 10 ảnh của bộ hiệu chuẩn (mã `x..`, ảnh không vào kho), mỗi ca: `code`, `command` (EN/VI, có dấu và không dấu, cách nói lạ), `expect` (vùng, số đo, chiều), `forbid` (vùng, số đo không được đổi quá ngưỡng). Chia **dev 16 / test 24** trước khi chạy lần nào; prompt chỉ chỉnh trên dev; test chạy một lần cho số báo cáo. Ca do trợ lý viết (khai báo).

## 5. Tiêu chí
1. `ai_apply` khớp web trên mọi ca fixtures (bằng nhau, sai ≤ 1e-9).
2. `vision`: chạy trên 12 ảnh, ra JSON hợp lệ 12/12; thời gian và VRAM ghi lại; đệm hoạt động (lần hai không gọi mô hình).
3. Vòng kiểm: test đơn vị với Recipe biết trước (ví dụ exposure +1 ở vùng da → `pass`; thay đổi quá nhỏ → `fixed` sau một vòng).
4. Bộ đo gắn ảnh (test 24 ca): tỷ lệ ca đạt mọi `expect` và không dính `forbid` **của v7 + hiểu ảnh + vòng kiểm ≥ của v6 không hiểu ảnh, không vòng kiểm**, và ≥ 70%; các bộ cũ `blind2` (40) và `d14_holdout` (12) không giảm quá 2 ca so với v6.
5. Hồi quy: `edp-api` lib, `ai_edit`, `heal`, `previews`; Vitest; Playwright thật (Chrome) `d8a`, `d10c`, `d10d`, `d12`, `d14` (sau khi đổi Editor sang `ai-plan`).
6. Chủ dự án duyệt bằng mắt (`PENDING_OWNER`).

## 6. Rủi ro
- VRAM 4 GB: hai mô hình nạp lần lượt (thêm khoảng 8–10 s khi đổi mô hình). Trong lô (GĐ1d19): mô tả mọi ảnh trước với mô hình thị giác, rồi mới nạp mô hình ngôn ngữ.
- Mô hình 4B vẫn hiểu sai câu lạ; vòng kiểm chỉ sửa **biên độ**, không sửa **sai vùng** hay **sai ý** (báo `fail`).
- Đổi `effectsEdit.ts` sang đọc JSON: phải giữ nguyên mọi test hiệu ứng hiện có.
