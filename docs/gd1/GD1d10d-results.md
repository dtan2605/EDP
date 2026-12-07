# GĐ1d10d — chế độ AI chính xác và nhanh: kết quả

Ngày: 2026-11-24. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (tiêu chí 7 `PENDING_OWNER`).** Spec: docs/superpowers/specs/2026-11-24-edp-gd1d10d-ai-quality-design.md; plan: docs/superpowers/plans/2026-11-24-edp-gd1d10d-ai-quality.md; spike: [S-14](../spikes/S-14-results.md); hướng dẫn duyệt: [GD1d10d-huong-dan-duyet-ai.md](GD1d10d-huong-dan-duyet-ai.md). Yêu cầu của chủ dự án: "tôi muốn AI phải có tác dụng, phải là tác dụng tốt thật sự".

## Vấn đề ban đầu (số đo)

- Chậm: mỗi yêu cầu khởi động lại mô hình và nạp lại prompt 2425 token (S-14: nạp 9,4–10,2 s, sinh 3,4 s); trong Editor 35 đến 154 s.
- Kém: bộ đo d10c câu hiệu ứng mới 10/16; còn lỗi bộ từ khóa chưa ai đo ("độ" đọc thành "đỏ", v.v.).

## Đã làm

1. **Mô hình chạy sẵn** (`edp-api` `llm.rs`): tiến trình `llama-server` giữ giữa các yêu cầu trong Job Object, tự dừng sau `EDP_LLM_IDLE_SECONDS` (300) rỗi và khi job `export` bắt đầu, và khi `edp-api` thoát; `cache_prompt: true` cho prompt v3 (v1, v2 đóng băng, sinh chủ đề giữ `false`).
2. **Prompt v3 và schema v3**: 20 mẫu hiệu ứng (10 mới của d10b), quy tắc `action`, `color`, `from`, `amount`, tiếng Việt có và không dấu, ngoài khả năng; mặc định v3 (`EDP_AI_EDIT_PROMPT_VERSION`).
3. **Chế độ lai ở web** (`commands/hybrid.ts`): bộ từ khóa cục bộ chạy trước; câu mà **mọi từ nội dung đều được từ khóa phủ** thì không gọi mô hình (đề xuất tức thì, nhãn "local"); câu còn từ lạ đi tới mô hình **cả câu** và kết quả gộp (từ khóa thắng khi trùng), hiệu ứng của mô hình được **neo** bằng từ khóa (màu, hướng, động từ: "giảm" luôn là yếu hơn, không phải xóa); câu hỏi ("what is …?") và yêu cầu ngoài khả năng (thay bầu trời, xóa người, cắt ảnh, thêm chữ, làm trẻ/gầy, tiêm lệnh) bị **chặn cục bộ** và báo rõ, không gọi mô hình.
4. **Sửa lỗi bộ từ khóa tìm được nhờ bộ đo mù**: "độ tương phản/độ bão hòa/độ sáng" (có và không dấu) không còn thành màu đỏ (trước đây tự thêm đề xuất HSL Red/Orange); hướng đảo thứ tự ("góc phải trên") và danh từ cạnh ("left edge", "rìa trái"); "soft glow" không còn thêm cả Soft focus; "darken the corners" = vignette, không giảm phơi sáng; gộp hai hiệu ứng `add` trùng mẫu.
5. **Bộ chạy đo ba (bốn) cấu hình** qua máy chủ thật: `web/tests-eval/`, `tools/web/run_ai_eval.ps1`: L từ khóa một mình, M mô hình một mình, H lai, G mô hình trước (guard + mô hình + neo); cùng hàm chấm (không chấm biên độ `min_abs`/`max_abs`; thành phần thừa là sai).

## Số đo chất lượng (bộ đo mù)

Hai bộ do tôi viết: `ai_edit_eval_v3_blind.json` (60 câu, viết trước mọi chỉnh sửa) và `ai_edit_eval_v3_blind2.json` (45 câu, viết sau lần chạy bộ 1 và trước khi sửa lỗi chung). Haiku (người viết mã) **không được xem** cả hai; chỉ chạy trên bộ dev của chính nó.

| Cấu hình | Bộ mù 1 (60), trước sửa | Bộ mù 2 (45), trước sửa | **Bộ mù 2, sau sửa** |
|---|---|---|---|
| L từ khóa một mình | 45 (75%) | 30 (67%) | 36 (80%) |
| M mô hình một mình | 50 (83%) | 41 (91%) | 41 (91%) |
| H lai | 46 (77%) | 38 (84%) | **43 (95,6%)** |
| G mô hình trước | — | — | 41 (91%) |

- **Kết luận: mục tiêu H ≥ 85% đạt trên bộ mù 2 sau sửa (95,6%); nhóm: thanh EN 6/6, VI 5/5, VI không dấu 5/5, hiệu ứng EN 7/8, VI 3/4, VI không dấu 3/3, hỗn hợp 5/5, trung tính 9/9** (mục tiêu mỗi nhóm ≥ 80% đạt). Còn sai 2: "a color gradient, blue at the top" (thiếu màu) và "tạo quầng sáng ấm phía sau người" (ra Glow thay Halo: "quầng sáng" nhập nhằng).
- **Lưu ý về độ tin của số:** bộ mù 1 đã dùng để chẩn đoán lỗi nên **không còn là ước lượng sạch**; bộ mù 2 được viết trước khi sửa và Haiku không thấy nó, nhưng **tôi đã thấy kết quả bộ 2 trước sửa** và các nhóm lỗi tôi giao Haiku (độ/đỏ, hướng, câu hỏi, ngoài khả năng) trùng loại với lỗi có trong bộ 2; cấu hình **H được chọn sau khi so với G trên chính bộ mù 2**. Hai bộ đều do chính trợ lý viết nên có thể thiên về cách diễn đạt của trợ lý. Chủ dự án thêm câu thật của mình vào bộ đo thì đáng tin hơn.
- Ca "bỏ hiệu ứng khi chưa có hiệu ứng" không chấm được trên ảnh mới (bộ dev có 5 ca như vậy, ba cấu hình trượt); bộ mù không chứa loại ca này.
- Mã đóng băng (băm SHA-256 đầu 16 ký tự): bộ mù 1: `hybrid.ts` 61875D79…, `lexicon.ts` C229D84D…, `interpret.ts` 3A8D683F…, prompt v3 8D5C7C53…; bộ mù 2 sau sửa: `hybrid.ts` 93098997…, `lexicon.ts` CE90FDA6…, `interpret.ts` 27FEE127… (tệp `target\review\d10d\blind2_postfix_hashes.txt`, `blind_frozen_hashes.txt`).
- Bộ dev (không phải bộ mù; Haiku được chỉnh trên đó): H 48/56 (85,7%); v3 dev 26/30, v2 dev 22/26.

## Tốc độ (số đo)

- Câu từ khóa hiểu hết: **66 ms và 68 ms** trong Editor (e2e, Chrome và Edge), không gọi mô hình (đo ở bộ đo: 19 trong 45 câu bộ mù 2).
- Câu qua mô hình (máy chủ nóng, bộ đo, không có Editor): trung vị 2,2 s (H) với 26 lần gọi trên 45 câu.
- Câu qua mô hình **trong Editor** (e2e, GPU dùng chung): 7,1 s và 9,1 s (d10d), 10,7 s (Chrome) và 25,1 s (Edge, **lần đầu, nguội: gồm khởi động và nạp prompt**) (d8a). Trước đó 35 đến 154 s.
- Không còn `llama-server.exe` hay `edp-api.exe` sau khi máy chủ thử dừng (kiểm bằng `Get-Process`, cả sau các lượt e2e).

## Tiêu chí

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | S-14 | **PASS** | [S-14-results.md](../spikes/S-14-results.md) |
| 2 | Mô hình chạy sẵn | **PASS** | `edp-api` lib 46, `llm_resident` 5 (một lần khởi động cho hai yêu cầu; tự dừng khi rỗi; dừng khi gọi `stop_resident`; lỗi chat thì dừng; không còn tiến trình sau dừng), `ai_edit` 13, `generate` 16 |
| 3 | Lai | **PASS** | Vitest **668** đạt (38 tệp): `hybrid.test.tsx` 37, `guards.test.ts` 71 (câu do Haiku tự viết) |
| 4 | Chất lượng bộ mù | **PASS có điều kiện khai báo** | bảng trên; điều kiện: độ tin của số (mục "Lưu ý") |
| 5 | Tốc độ | **PASS (ghi số)** | mục "Tốc độ" |
| 6 | e2e thật (Chrome và Edge, RAW thật) | **PASS** | `d10d` (câu từ khóa 66 ms, không gọi mô hình; "giam do tuong phan" chỉ ra Contrast, không ra đỏ/cam; câu hỏi và "swap the sky" chặn cục bộ, Recipe không đổi; câu qua mô hình 1 lần, nhãn AI, Apply, Undo), `d8a` (đã chỉnh cho lai: mô hình có thể chọn thanh khác Exposure), `d10c` (Chrome và Edge đạt) |
| 6b | Hồi quy e2e đầy đủ (Chrome và Edge, RAW thật, 82 bài) | **PASS** | lần chạy đầy đủ (1,4 giờ) 79 đạt, 3 lỗi do **bài test cũ lỗi thời, không phải lỗi sản phẩm**: `d6c1` (bộ chọn `Manual` trùng ô "Manual edit" của d8a; đổi sang khớp đúng chữ; hỏng ở cả Chrome và Edge) và `d7b` (khẳng định "không còn llama-server.exe sau bài" đã lỗi thời vì mô hình chạy sẵn); chạy lại riêng 4/4 đạt; sau mọi lượt không còn tiến trình `edp-api` hay `llama-server` |
| 7 | Duyệt bằng mắt | **PENDING_OWNER** | [GD1d10d-huong-dan-duyet-ai.md](GD1d10d-huong-dan-duyet-ai.md) |

## Giới hạn

- Mô hình 4B vẫn sai ở câu diễn đạt lạ (lai chỉ che các loại lỗi đã đo); danh sách chặn câu hỏi và ngoài khả năng là **đề xuất của trợ lý**, hữu hạn, và có thể chặn nhầm (ví dụ câu hỏi lịch sự có dấu hỏi và từ để hỏi đầu câu).
- Máy chủ mô hình chạy sẵn giữ khoảng 3 GB VRAM đến 5 phút sau lượt cuối; bị dừng khi export bắt đầu; lần AI kế tiếp phải khởi động lại (vài giây cộng nạp prompt). **Cửa sổ race**: một yêu cầu AI vừa qua bước chờ GPU ngay trước lúc export bắt đầu có thể khởi động mô hình giữa lúc export (chưa chặn). `run_supervised` gom stdout/stderr của tiến trình chạy sẵn trong bộ nhớ không giới hạn (log tăng theo thời gian chạy; chưa đo).
- Bộ từ khóa đã mở rộng nhiều (từ đồng nghĩa) nên có nguy cơ khớp ngoài ý (`phong`, `dim`, `richer`, `include`, `haze`, `mo mo`); có test chống nhầm cho ca chính, không đảm bảo hết.
- `AI_MODE` là hằng (`hybrid`); `planModelFirst` có sẵn nhưng không dùng.
- "bluer" và thứ tự "thuộc tính + màu" ("less saturated blue sky") chưa được hiểu cục bộ.
- Prompt v3 chỉnh hai vòng trên dev; bộ test `test` của d8a không chạy lại cho v3.
- Thêm gói dev `@types/node` 24.19.2 (cho bộ đo TypeScript); không vào bản build.
- Chưa chạy `cargo test --workspace`.

## Việc còn mở

Câu thật của chủ dự án để mở rộng bộ đo (đáng tin hơn bộ do trợ lý viết); chặn cửa sổ race export; dọn `target\review\d10c`, `d10d\data`, `E:\tools\probe`; CR-003 (đám mây chỉ-văn-bản) vẫn chờ quyết định; cọ riêng cho hiệu ứng; hiệu ứng trong chủ đề.
