# GĐ1d11a — chế độ AI hiểu ngữ cảnh và hình ảnh: kết quả

Ngày: 2026-11-25. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (`PENDING_OWNER`).** Spec: [2026-11-25-edp-gd1d11a-ai-context-design.md](../superpowers/specs/2026-11-25-edp-gd1d11a-ai-context-design.md). Yêu cầu của chủ dự án (2026-11-25): AI phải hiểu ngữ cảnh và hình ảnh, đưa ra hướng xử lý, và **mô hình sinh hành động**, không tra bộ hành động cố định theo từ khóa.

## Đã làm

- **Báo cáo ảnh `PhotoReport` v1** (máy chủ đo từ proxy, cục bộ): độ sáng theo stop, tương phản, % cháy sáng/bít tối, bão hòa, ám màu và độ mạnh, và nếu có người (từ mô hình mặt nạ sẵn có, đệm `images/<id>/cache/ai-people.json`): % khung là người, da sáng/tối hơn khung bao nhiêu stop, nền sáng/tối hơn khung bao nhiêu stop. Kèm dòng `issues:` do mã suy từ báo cáo (không từ câu lệnh). Phản hồi `ai-edit` thêm `report`.
- **Prompt và schema v4**: mô hình là "người chỉnh ảnh" suy luận từ báo cáo + lệnh; lệnh có chiều tường minh thắng báo cáo; hiệu ứng chỉ khi lệnh xin hiệu ứng, phong cách hoặc tâm trạng; 12 ví dụ few-shot; mỗi sửa và hiệu ứng có `reason` (≤ 60 ký tự); `analysis` là chẩn đoán. v1 đến v3 đóng băng; `EDP_AI_EDIT_PROMPT_VERSION` mặc định 4. **`EDP_LLM_CTX` mặc định 4096 → 6144** (prompt v4 ~4,3k token vượt 4096: llama-server trả 400, mọi yêu cầu lỗi; 8192 cho VRAM đỉnh 3945/4096 MiB nên chọn 6144, đo 3812 MiB, phần lớn do ứng dụng khác của máy).
- **Web: mô hình trước.** Bỏ định tuyến "từ khóa hiểu hết thì khỏi gọi mô hình" và bỏ neo hành động của mô hình bằng bộ từ khóa (`planHybrid`, `groundFx`, `mergeHybrid`). Mọi câu đi qua mô hình; chỉ còn chặn cục bộ không sinh hành động (câu hỏi, ngoài khả năng, tiêm lệnh). Khi mô hình không dùng được (503, 504, mất mạng) thì dự phòng bằng bộ từ khóa kèm thông báo rõ. Bảng đề xuất hiện `reason` từng bước và dòng "AI thấy" tóm tắt báo cáo.

## Số đo chất lượng (bộ đo ngữ cảnh, mô hình thật Qwen3-4B Q4_K_M, temp 0, seed 1)

Nhóm ca có báo cáo ảnh, thanh hiện tại, lệnh; chấm theo chiều thanh, vùng, hiệu ứng (`any`, `forbid`, `neutral`, `no_effects`, `max_items`); sửa thừa không nằm trong `forbid` không làm hỏng ca (bộ chấm dễ dãi với biên độ).

| Bộ | Ghi chú | v3 (prompt cũ, nhãn ảnh cũ) | v4 |
|---|---|---|---|
| dev 14 ca (tôi viết) | Haiku được chỉnh prompt trên đó | 11/14 | 14/14 |
| dev2 18 ca (Haiku viết) | chỉnh prompt trên đó | 16/18 | 17/18 (đo lại với ngữ cảnh 6144: 16/18) |
| mù 1, 36 ca (tôi viết, băm `53ae923d…`) | v4 vòng đầu chưa có few-shot; **đã dùng để chẩn đoán nên không còn sạch** | 28/36 (78%) | **25/36 (69%)**: thua v3 |
| **mù 2, 40 ca (tôi viết sau khi chỉnh, băm `932ce547…`)** | v4 và v3 chạy một lần cho cấu hình đóng băng (prompt v4 băm `0636D1AB…`) | **33/40 (82,5%)** | **33/40 (82,5%)** |

- **Kết luận trung thực:** v4 đạt mục tiêu ≥ 80% trên bộ mù 2 nhưng **không vượt v3** (hòa). Điểm dev cao hơn là do chỉnh trên đó. Mức khác biệt thật của v4 so với v3 nằm ở khả năng **dùng thông tin ảnh** (người, da và nền so với khung) và **lý do** từng bước, mà bộ đo chấm theo chiều/vùng không đo hết.
- v4 trên bộ mù 2 (nhóm): explicit 6/6, goal 4/4, neutral 3/3, simple 2/2, vi 4/4, region 5/6, effect 3/4, mood 2/3, problem 2/4, vi_noaccent 2/4. Ca sai: "her skin is blown out" (chọn `subject` thay `skin`), "bright and airy" (thêm hiệu ứng nắng), "remove the glow" (không có glow nên không làm gì: không chấm được ở bộ dễ dãi), "lam anh am ap hon" (ra moody thay vì ấm hơn), "them hieu ung nang chieu..." (ra rim), "shadows too crushed" (contrast thay vì shadows), "whites dull" (vibrance thay vì whites/exposure/contrast).
- v3 trên cùng bộ: lỗi khác (nostalgic/hoài cổ, "màu sắc quá chói", orange tint → hsl orange); tức cả hai đều còn lỗi ở cách diễn đạt lạ. **Mô hình 4B chưa đủ ổn cho lệnh diễn đạt lạ**: chiều "make it brighter" từng bị đảo ở v4 vòng đầu (đã sửa bằng quy tắc "lệnh thắng báo cáo"), nhưng "warmer" cho vùng quần áo vẫn thành saturation.
- Bộ mù 1 và 2 đã được tôi xem kết quả; mọi chỉnh về sau trên chúng sẽ không còn mù: cần bộ mới (hoặc câu thật của chủ dự án).

## Kiểm chứng

`cargo test -p edp-api --lib` 50, `--test ai_edit` 13, `--test generate` 16 đạt (tôi chạy lại); `npx vitest run` toàn bộ và `tsc` sạch (tôi chạy lại: 664 đạt trước đợt thiết kế lại Editor); không còn `llama-server` hay `edp-api` sau các lượt chạy. Chưa chạy: e2e thật cho chế độ AI mô hình-trước (`d10d`, `d8a`), `report` và `people` trên ảnh RAW thật qua handler (chỉ test đơn vị với số đo tổng hợp), đo thời gian trong Editor, VRAM khi Editor WebGPU và mô hình chạy cùng lúc.

## Giới hạn

- Mô hình chữ không thấy điểm ảnh: báo cáo là thống kê, không biết nội dung (bầu trời, thức ăn, cảnh).
- Mọi câu đều qua mô hình nên chậm hơn đường từ khóa cũ (66 ms): khoảng 2 đến 7 giây mỗi câu ở bộ đo (máy chủ nóng), Editor chung GPU chậm hơn.
- Ngưỡng nhãn báo cáo, `cast_strength`, prompt, ví dụ few-shot, ngữ cảnh 6144 là đề xuất của trợ lý; `people` phụ thuộc mô hình mặt nạ 256×256 và có thể là `null`.
- Bộ chấm dễ dãi với biên độ và sửa thừa; bộ đo do trợ lý và Haiku viết.
- Dự phòng từ khóa coi `TypeError` là mất mạng (giả định, chưa kiểm trong trình duyệt).

## Việc còn mở

Câu lệnh thật của chủ dự án đưa vào bộ đo; e2e thật; cân nhắc mô hình lớn hơn hoặc mô hình thị giác (cần quyết định giấy phép và VRAM) và CR-003 (đám mây chỉ văn bản); vòng lặp tự kiểm bằng số đo sau khi áp.
