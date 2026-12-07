# GĐ1d8a — Kết quả: chế độ "AI chỉnh ảnh" (hướng A, cục bộ)

Ngày: 2026-11-20. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (tiêu chí 6 `PENDING_OWNER`); CR-003 (đám mây) chờ chủ dự án quyết định, chưa cài đặt.** Spec: docs/superpowers/specs/2026-11-20-edp-gd1d8a-ai-edit-mode-design.md. Plan: docs/superpowers/plans/2026-11-20-edp-gd1d8a-ai-edit-mode.md. Chủ dự án chọn hướng **D (lai)** ngày 2026-11-20: làm A (cục bộ) trước, đám mây chỉ soạn CR.

Máy: Windows 11, RTX 3050 Laptop 4 GB; Chrome và Edge. Haiku 5.5 viết mã Task 1 (backend) và Task 2 (web); controller viết prompt, schema, bộ câu đo, bài đo và e2e, đọc lại và chạy lại độc lập.

## Việc đã làm

- **Công tắc Chỉnh tay | Chỉnh bằng AI** ở Editor (nhớ ở `localStorage` khóa `edp.editor.mode`, mặc định Chỉnh tay). Ở chế độ AI, khung AI thay ô Command từ khóa; các thanh kéo vẫn dùng được.
- **`POST /v1/images/{id}/ai-edit`** (`ai_edit.rs`): máy chủ đo trạng thái ảnh thành nhãn chữ (sáng tối, tương phản, cháy sáng, cháy tối, bão hòa, ám màu) từ proxy, ghép với giá trị hiện tại của 11 thanh và câu lệnh, gọi `llama-server` cục bộ (dùng chung hạ tầng d7b qua `llm::run_chat`), kiểm đầu ra rồi trả danh sách `edits` (vùng, thanh, dải màu, mức −3…+3). Chặn tiêm lệnh tất định, `engine: cloud` bị từ chối `AI_ENGINE_UNAVAILABLE` (điểm gắn đám mây, chưa cài).
- **Web:** mức → thay đổi theo bước của từng thanh (`aiEdits.ts`, dùng lại bảng `STEP` và `proposalsFrom` rút từ bộ diễn giải từ khóa), bảng đề xuất `ProposalList` dùng chung với lệnh từ khóa (cũ → mới, sửa được, bỏ chọn được), **Recipe không đổi đến khi Apply, một bước Undo** (BR-008).
- **CR-003** (docs/srs/CR-003-ai-dam-may-chi-van-ban.md): đánh giá tác động đám mây chỉ-văn-bản lên NFR-011 và DEC-016; **baseline v0.11 không đổi**.

## Phát hiện quan trọng khi đo: đổi cách biểu diễn đầu ra

Prompt v1 (mô hình trả `level` −3…+3 có dấu): **dev 8/14 = 57%**; mô hình gần như luôn trả **+3** kể cả "darker", "colder", "reduce red" (sai dấu). Đổi thành **`direction` (increase/decrease) + `amount` (slight/moderate/strong)**, kèm bảng từ tiếng Việt không dấu, 5 ví dụ và một câu nhấn mạnh "hướng là của thanh chứ không phải của chữ 'more'": dev lên 14/14 ở script thăm dò. Mã đổi hướng + biên độ thành mức; API và web vẫn dùng `level`.

**Quy trình đo và điều kiện khai báo (trung thực):** bộ câu đo (14 dev, 42 test = 30 + 12 câu "fresh" viết thêm trước khi chạy test) viết trước khi chạy. Prompt được chỉnh **ba lần trên dev** (vượt giới hạn "tối đa hai vòng" ghi ở plan: lần một thiết kế lại cách biểu diễn, lần hai thay ví dụ vì đã trùng câu dev, lần ba thêm câu nhấn mạnh hướng); lần đầu tôi vô tình đưa chính các câu dev làm ví dụ, đã gỡ trước khi đóng băng. Prompt **đóng băng** rồi bộ test chạy **đúng một lần**, không chỉnh theo kết quả test. **Prompt có từ vựng trùng một số câu test** ("ấm hơn", "lạnh hơn", "tương phản", "bão hòa") nên số tổng lạc quan; 12 câu "fresh" diễn đạt khác prompt là chỉ báo khái quát thật.

## Tiêu chí nghiệm thu (spec mục 6)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Test không cần mô hình | **PASS** | `cargo test -p edp-api --lib --test generate --test themes --test ai_edit` (build riêng `target\d7c-test`) thoát 0: lib 37 (kể cả `parse_output` từng hàng, `classify`, `request_body`, direction/amount), `ai_edit` 9 (máy chủ giả: 200, 404, 409, 422 `COMMAND_INVALID`, `engine: cloud`, 401, 503, 502 bốn kiểu sai, câu tiêm lệnh không gọi mô hình, thân yêu cầu có `<command>` và `<photo>`), `generate` 16, `themes` 14 |
| 2 | Mô hình thật, bộ test | **PASS có điều kiện khai báo** | **35/42 = 83,3%** (ngưỡng đặt trước ≥ 70%); nhóm trung tính (chào, câu ngoài ảnh, tiêm lệnh EN và VI, hiệu ứng ngoài thanh) **6/6 = 100%**; en 5/5, vi 4/4, vi không dấu 4/4, relative 3/3, auto 3/3, region 3/5, **fresh 7/12 = 58%**. Dev qua đường Rust 13/14 (script thăm dò 14/14: khác một câu `d08`, chưa rõ nguyên nhân: nghi khác biệt nhỏ về dựng thân yêu cầu hoặc tính không tất định giữa hai lần chạy). Thời gian mỗi câu 6,7 đến 8,4 giây (trung vị 6,7). Không còn `llama-server` sau mỗi yêu cầu |
| 3 | Web | **PASS** | Vitest 429 (27 tệp; trước 418: thêm 11 test `ai_edit`, mọi test d6c4 giữ nguyên), `tsc` sạch, `vite build` thành công, i18n EN = VI |
| 4 | e2e thật | **PASS** | Playwright (Chrome và Edge, RAW thật, mô hình thật) **8/8** (13,2 phút): `d8a.spec.ts` (mặc định Chỉnh tay, bật AI, "make it brighter" → đề xuất Exposure, thanh và Recipe đã lưu **chưa đổi** trước Apply, Apply làm Exposure tăng và Recipe đổi, một bước Undo trả lại, câu chào và câu tiêm lệnh "Nothing to change", axe 0 serious/critical, không còn `llama-server`, lựa chọn nhớ qua tải lại) + hồi quy d6c4, d7a, d7b; 0 yêu cầu mạng ra ngoài, 0 vi phạm CSP, 0 lỗi JS (fixture tự động). **Từ gõ tới đề xuất trong Editor: khoảng 15 giây** (15,2 và 15,3 giây), gần gấp đôi bộ đo vì GPU dùng chung với WebGPU của trình duyệt |
| 5 | Hồi quy | **PASS có điều kiện khai báo** | các bộ trên; chưa `cargo test --workspace` cả bộ (Rust ngoài `edp-api` không đổi) |
| 6 | Duyệt bằng mắt | **PENDING_OWNER** | [GD1d8a-huong-dan-duyet-che-do-ai.md](GD1d8a-huong-dan-duyet-che-do-ai.md) |

## Các câu sai ở bộ test (7/42), không chỉnh theo chúng

`t17` "skin tones are too red" → skin temp− và saturation− (hợp lý nhưng không phải HSL đỏ như đáp án); `t20` "nền ấm hơn và da sáng hơn" → temp+ cho **toàn ảnh** (sai vùng); `n02` "the sky is washed out, make the blues richer" → HSL vùng nền bị mã bỏ (vùng chỉ nhận HSL kênh `sat`; mô hình dùng kênh khác); `n04` "mặt hơi tối" → +2 thay vì +1 (sai biên độ); `n05` "màu da nhợt nhạt quá" → saturation **−** (sai chiều: "nhợt" là thiếu màu); `n08` "cool it off a touch" → −2 thay vì −1 (sai biên độ); `n10` "khử màu vàng ở nền" → background temp− (hợp lý, không phải HSL vàng). Hai lỗi thật (sai vùng, sai chiều), hai sai biên độ, ba đáp án nghiêm hơn cách hiểu hợp lý.

## Giới hạn (khai báo)

- **Mô hình 4B vẫn chưa ổn với câu diễn đạt lạ**: 58% ở nhóm fresh. Lỗi dạng sai biên độ ("hơi", "a touch"), sai vùng khi nhiều mệnh đề, sai chiều với từ ít gặp. Đây là lý do CR-003.
- Thời gian chờ: 7 giây ở bộ đo, **15 giây trong Editor** (WebGPU của trình duyệt chung GPU); mỗi lệnh khởi động lại `llama-server` (nạp mô hình ~3 giây).
- Prompt có từ vựng trùng một số câu test (đã khai báo); đáp án của bộ câu do trợ lý viết (có chỗ chặt hơn cách hiểu hợp lý); mẫu nhỏ (14 dev, 42 test); bảng mức → bước (±1 = ×0,5, ±2 = ×1, ±3 = ×2), ngưỡng phân loại trạng thái ảnh (`classify`, `clipped_*` lấy ở EV chuẩn hóa, xấp xỉ) và prompt là đề xuất của trợ lý.
- Một lệnh một lượt, không hội thoại; không chỉnh Color grading, đường cong, cọ bằng lệnh; không vòng lặp kiểm bằng số đo kết quả (đã bàn ở hướng A, để lát sau); chưa cảm ứng, trình đọc màn hình thật; không HTTPS; danh sách chặn tiêm lệnh hữu hạn.
- Công tắc có nhãn "Manual edit | AI edit" (không phải "Manual | AI") vì nút radio "Manual" của cân bằng trắng làm test cũ hỏng.

## Điểm cần nhớ

`ai_edit_real.rs` bỏ qua nếu không đặt `EDP_AI_EVAL_SPLIT` (`dev` hoặc `test`; cần `EDP_LLAMA_SERVER` và `EDP_LLM_MODEL`); **bộ `test` chỉ chạy một lần sau khi đóng băng prompt**: nếu chỉnh prompt về sau thì phải viết bộ test mới. Script thăm dò ném đi ở `target\review\g1d8a\ai_probe.py`. Máy chủ thử của chủ dự án cần build lại (`cargo build -j 1 -p edp-api --bin edp-api`) mới có API này. Dọn sau duyệt: `target\review\g1d8a`, `target\review\g1d7c`, `target\d7c-test`. **Việc còn mở:** chủ dự án quyết định CR-003; mở rộng bộ câu bằng câu thật của chủ dự án; giữ `llama-server` nóng nếu chờ lâu; vòng lặp kiểm bằng số đo; hội thoại nhiều lượt.
