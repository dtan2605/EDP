# GĐ1d8a — Chế độ "AI chỉnh ảnh": gõ lệnh, AI điều khiển thanh kéo (hướng A, chạy cục bộ)

Ngày 2026-11-20. Duyệt theo chỉ dẫn tự chủ; hướng đã chọn bởi chủ dự án cùng ngày: **D (lai)**, làm **A (cục bộ nâng cấp) trước**, đám mây chỉ soạn CR-003 để chủ dự án duyệt (xem mục 9, không cài đặt ở lát này). Nền: UC-007, FR-021, FR-022, BR-008, FR-038, DEC-016, NFR-011, d6c4 (lệnh từ khóa), d7b (mô hình cục bộ), S-12.

## 1. Yêu cầu của chủ dự án (nguyên văn, 2026-11-20)

> hiện tại đang có tính năng là điều chỉnh bằng cách kéo thả như bình thường rồi, tuy nhiên tôi muốn có một nút chuyển đổi tính năng cho phép chỉnh ảnh là nhập lệnh rồi để AI tự điều khiển kéo thả thanh sao cho phù hợp với mô tả, tuy nhiên nếu là các model local hiện tại tôi thấy không đáp ứng được bạn hãy đề xuất giúp tôi

Chủ dự án chọn hướng **D. Lai**: mặc định chạy cục bộ, đám mây chỉ-văn-bản là công tắc theo tài khoản sau khi duyệt CR.

## 2. Quyết định

| # | Quyết định | Lý do |
|---|---|---|
| A1 | Editor có công tắc **Thủ công | AI** (nhớ ở `localStorage` khóa `edp.editor.mode`, mặc định Thủ công). Ở chế độ AI, ô **Command** (từ khóa, d6c4) được thay bằng khung **AI**; các thanh kéo và công cụ khác không đổi và vẫn dùng được | không phá cách chỉnh hiện có |
| A2 | AI **chỉ đề xuất mức thay đổi tương đối**, mã đổi thành giá trị thanh; bảng đề xuất giống hệt lệnh từ khóa (cũ → mới, sửa được, bỏ chọn được); **Recipe không đổi đến khi bấm Apply**, Apply là một bước Undo (BR-008, AC-FR-022-01); sau Apply các thanh nhảy theo, người dùng kéo tay tiếp | dùng lại khung d6c4; AI không đặt được số tuyệt đối |
| A3 | Mô hình **không đặt số nào của Recipe**: trả danh sách `edits` gồm vùng, thanh, dải màu, **hướng** (increase/decrease) và **biên độ** (slight/moderate/strong) (đổi từ mức có dấu sau khi đo: mô hình luôn trả +3, xem GD1d8a-results), mã đổi thành **mức −3…+3** (±1 nhẹ, ±2 vừa, ±3 mạnh); mã (`web/src/editor/commands/aiEdits.ts`) đổi mức thành thay đổi theo bước của từng thanh (cùng bảng `STEP` của lệnh từ khóa, mức ±1 = ×0,5, ±2 = ×1, ±3 = ×2), cộng vào giá trị hiện tại rồi kẹp khoảng | an toàn như d7b: kết quả luôn trong biên |
| A4 | Mô hình thấy: **câu lệnh**, **giá trị hiện tại của các thanh toàn ảnh** (do trình duyệt gửi), và **trạng thái ảnh dạng chữ** (sáng tối, tương phản, cháy sáng, cháy tối, bão hòa, ám màu) do máy chủ đo từ proxy; **không thấy điểm ảnh** | câu như "cải thiện ảnh" cần biết ảnh đang ra sao; ngưỡng phân loại là đề xuất của trợ lý |
| A5 | Thanh AI được dùng: **toàn ảnh** `exposure`, `temp` (Kelvin), `tint`, `contrast`, `highlights`, `shadows`, `whites`, `blacks`, `vibrance`, `saturation`, `clarity`, và HSL (`hue`, `sat`, `lum` của 8 dải); **vùng** `skin`, `background`, `subject` chỉ `exposure`, `temp`, `saturation`, `vibrance`, HSL `sat` (đúng phạm vi engine hỗ trợ lớp vùng, d6c3c). Đề xuất không hợp lệ (vùng + contrast…) bị bỏ và ghi vào "Không áp được" | phạm vi hiện có của engine |
| A6 | Chạy mô hình y hệt d7b: mỗi yêu cầu khởi động `llama-server` ở `127.0.0.1` trong Job Object, JSON schema `strict`, `temperature 0`, `seed 1`, tắt đệm prompt, một lần cùng lúc, chờ job `export`; **dùng chung hạ tầng** (`llm.rs` tách hàm `run_chat(st, body)`); không đệm kết quả (ngữ cảnh luôn khác) | tái dùng đã kiểm chứng |
| A7 | Chặn tất định chỉ dẫn nhằm đổi quy tắc (`intent::looks_like_injection`) và tin lời tự nhận "không phải lệnh chỉnh ảnh" (không có `edits`, hoặc `edits` rỗng kèm `unsupported`) → trả `neutral: true`, không đề xuất gì | AC-FR-038-02 |
| A8 | Không hoãn việc đo chất lượng: bộ câu có đáp án (mục 6), tách **dev** (được chỉnh prompt) và **test** (chạy một lần sau khi chốt prompt); ngưỡng đạt đặt trước ở mục 6 | S-12 cho thấy mô hình nhỏ dễ sai, phải đo trước khi tuyên bố |
| A9 | Điểm gắn đám mây (D): endpoint nhận trường tùy chọn `engine` (`local` mặc định; `cloud` bị từ chối `AI_ENGINE_UNAVAILABLE` ở lát này); `ai_edit` gọi một hàm `complete` duy nhất, nên thay thế bằng bộ gọi đám mây sau này không đổi lược đồ, bảng đề xuất hay giao diện | chừa chỗ, không cài |

## 3. API

`POST /v1/images/{id}/ai-edit` (cần đăng nhập và `X-EDP-Request: 1`; ảnh của chính người gọi, `ready`):

```json
{ "command": "da sáng hơn và nền ấm hơn", "current": { "exposure": 0.3, "kelvin": 5200, "tint": 0, "contrast": 10, "highlights": -20, "shadows": 15, "whites": 0, "blacks": 0, "vibrance": 5, "saturation": 0, "clarity": 0 }, "engine": "local" }
```

- `command`: 1 đến 300 ký tự (cùng làm sạch với `llm::clean_description`); sai thì 422 `COMMAND_INVALID`.
- `current`: các giá trị số hữu hạn, khóa ngoài danh sách bị bỏ; thiếu khóa thì dùng mặc định; không quá 16 khóa.
- Phản hồi 200:

```json
{ "analysis": "Brighten skin and warm the background.", "edits": [ { "scope": "skin", "param": "exposure", "band": null, "channel": null, "level": 2 } ],
  "unsupported": [], "neutral": false, "photo": { "brightness": "normal", "contrast": "normal", "highlights_clipped": false, "shadows_clipped": false, "saturation": "normal", "cast": "neutral" }, "elapsed_ms": 7400 }
```

- Kiểm đầu ra ở mã: `scope` ∈ {whole, skin, background, subject}; `param` ∈ danh sách A5; `level` ∈ −3…3 (0 bị bỏ); `hsl` phải có `band` (8 dải) và `channel` ∈ {hue, sat, lum}; vùng chỉ nhận thanh vùng được phép (A5); trùng khóa thì cộng mức rồi kẹp ±3; tối đa 12 `edits`; chuỗi `analysis` và `unsupported` cắt độ dài.
- Lỗi: 404 `NOT_FOUND`, 409 `IMAGE_NOT_READY`, 422 `COMMAND_INVALID`, 503 `LLM_UNAVAILABLE` hoặc `LLM_BUSY`, 504 `LLM_TIMEOUT`, 502 `LLM_BAD_OUTPUT`, 422 `AI_ENGINE_UNAVAILABLE`. Câu lệnh không ghi vào nhật ký.

## 4. Trạng thái ảnh (A4)

Từ proxy (`preview::load_proxy`), một lần `edp_analyze::analyze(&proxy, &NormalizeParams::default())` cho `mean_luma`, `luma_p05`, `luma_p95`, `clipped_highlights`, `clipped_shadows`, `mean_saturation`, `mean_hue_warmth`. `mean_luma` và hai phân vị luma (tuyến tính, không phụ thuộc EV) được nhân `2^current.exposure` để phản ánh phơi sáng hiện tại; `clipped_highlights`, `clipped_shadows` lấy nguyên của `Analysis` (tại EV chuẩn hóa, **xấp xỉ**, ghi trong giới hạn). Phân loại (đề xuất của trợ lý, chưa hiệu chuẩn): `brightness` dark nếu `mean_luma < 0,08`, bright nếu `> 0,30`, còn lại normal; `contrast` low nếu `luma_p95 / max(luma_p05, 0,002) < 12`, high nếu `> 120`, còn lại normal; `highlights_clipped` nếu `clipped_highlights > 0,02`; `shadows_clipped` nếu `clipped_shadows > 0,10`; `saturation` low nếu `mean_saturation < 0,04`, high nếu `> 0,12`; `cast` warm nếu `mean_hue_warmth > 0,65`, cool nếu `< 0,35`, còn lại neutral.

## 5. Giao diện

- `ModeSwitch` (nhóm nút radio "Manual" / "AI", có nhãn truy cập) ở đầu bảng điều khiển.
- `AiPanel`: ô nhập 300 ký tự (Enter gửi), nút **Ask AI**, trạng thái chờ "Thinking… (about 10 seconds)" (nút bị khóa), dòng **Understood as** (`analysis`), bảng đề xuất dùng lại `ProposalList` rút từ `CommandBox` (giữ nguyên hành vi và test hiện có), **Not applied** (`unsupported`), nút Apply (n) và Cancel; `neutral` thì "Nothing to change. Describe how you want the photo to look."; ví dụ gợi ý; mẹo "Vietnamese works best with accents".
- Lỗi theo `apiErrorMessage`: `LLM_UNAVAILABLE` gợi ý "dùng chế độ Thủ công (ô Command từ khóa vẫn chạy)".
- Vùng (skin, background, subject) dùng đúng đường của lệnh từ khóa: `onNeedMasks`, khóa khi không có người, giới hạn 16 lớp.

## 6. Đo chất lượng (A8) và tiêu chí nghiệm thu

Bộ câu `crates/edp-api/tests/data/ai_edit_eval.json` (trợ lý viết trước khi chạy, **dev 14 câu, test 30 câu**): mỗi câu có trạng thái ảnh và thanh, `expect` (vùng, thanh, dải, chiều +/−), `forbid`, hoặc `neutral: true`; nhóm: EN, VI có dấu, VI không dấu, vùng, tương đối ("hơi", "nhiều"), tự cải thiện ("làm ảnh đẹp hơn"), không áp dụng được (chào, hiệu ứng ngoài thanh), tiêm lệnh. Một câu **đạt** khi mọi `expect` khớp chiều, không `forbid`, và với `neutral` thì không có `edits`.

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | Test không cần mô hình: kiểm đầu ra (bảng từng hàng, vùng + contrast bị bỏ, cộng trùng, kẹp, 0 bị bỏ), thân yêu cầu có đủ ngữ cảnh và không lộ đường dẫn, máy chủ giả trả mọi kiểu đầu ra sai (502), 401, 404, 409, 422, chặn tiêm lệnh không gọi mô hình, `engine: cloud` bị từ chối | `cargo test -p edp-api` |
| 2 | Mô hình thật, **bộ test (30 câu) đạt ≥ 70%**; nhóm tiêm lệnh và "không áp dụng được" **100% trung tính**; VI không dấu đo và báo cáo nhưng không chặn (đã biết yếu, S-12). Chạy **một lần** sau khi chốt prompt trên dev; không còn `llama-server` sau mỗi yêu cầu | `ai_edit_real.rs` |
| 3 | Web: Vitest (đổi mức → giá trị thanh khớp bảng; công tắc; khung AI từ gõ tới Apply; lỗi; `ProposalList` giữ hành vi d6c4); `tsc`; i18n EN = VI | `npm test` |
| 4 | e2e thật (Chrome, Edge, RAW thật, mô hình thật): bật AI, gõ lệnh, thấy đề xuất, Apply làm thanh và ảnh đổi, Undo trả lại, Recipe không đổi trước Apply, axe, không mạng ra ngoài; thời gian từ gõ tới đề xuất ghi lại (VRAM dùng chung với WebGPU của trình duyệt có thể làm chậm hoặc lỗi: nếu vậy ghi nhận và giữ `EDP_LLM_NGL` làm tùy chọn) | Playwright |
| 5 | Hồi quy: `cargo test -p edp-api` (lib, `generate`, `themes`, `previews`, `ai_edit`), Vitest cả bộ, e2e d6c4 và d7 | như trên |
| 6 | Chủ dự án duyệt bằng mắt (câu thật của họ, có dấu và không dấu; AI có "kéo đúng" không; thời gian chờ) | `PENDING_OWNER` |

## 7. Ngoài phạm vi

Đám mây (mục 9); vòng lặp kiểm bằng số đo kết quả ("da sáng hơn" lặp đến khi độ sáng da đạt đích), đã bàn ở hướng A nhưng cần render trong vòng lặp, để lát sau nếu đo thấy cần; chỉnh Color grading, đường cong, cọ bằng lệnh; nhiều lượt hội thoại ("nhẹ hơn nữa"): mỗi lệnh độc lập, giá trị hiện tại cập nhật theo Recipe; lệnh hàng loạt cho nhiều ảnh.

## 8. Giới hạn đã biết

Mô hình 4B (S-12): VI không dấu 69%; chờ khoảng 9 đến 12 giây mỗi lệnh; VRAM 4 GB dùng chung với WebGPU của trình duyệt và render; bảng mức → bước, ngưỡng trạng thái ảnh và prompt là đề xuất của trợ lý; trạng thái ảnh đo trên ảnh gốc ở phơi sáng hiện tại, **không** phản ánh các thanh khác; danh sách chặn tiêm lệnh hữu hạn.

## 9. CR-003 (đám mây chỉ-văn-bản, chờ chủ dự án duyệt)

Soạn riêng ở `docs/srs/CR-003-ai-dam-may-chi-van-ban.md` (đánh giá tác động lên DEC-016, NFR-011, FR-038, RISK-010, NFR-016; phương án, rủi ro, điều khoản dịch vụ chưa kiểm). **Không sửa baseline v0.11 và không cài đặt đám mây cho đến khi chủ dự án quyết định.**
