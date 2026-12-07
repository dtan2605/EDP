# GĐ1d10d: chế độ AI chính xác và nhanh (lai từ khóa + mô hình, máy chủ mô hình chạy sẵn) — thiết kế

Ngày 2026-11-24. Theo yêu cầu của chủ dự án: "tôi muốn AI phải có tác dụng, phải là tác dụng tốt thật sự". Tiếp nối d8a (chế độ AI) và d10c (AI hiểu hiệu ứng). Không đổi baseline SRS (DEC-016, NFR-011: vẫn **cục bộ, không gửi gì ra ngoài**; CR-003 đám mây vẫn chờ chủ dự án). Mọi hằng số là đề xuất của trợ lý.

## 1. Vấn đề đo được (không phải phỏng đoán)

- **Chậm:** spike S-14 (`llama-server` chạy riêng, prompt v2 thật, RTX 3050): khởi động 3,7 s; **nạp prompt 2425 token mất 9,4 đến 10,2 s**; sinh 85 token 3,4 s; với `cache_prompt: true` trên máy chủ đã nóng: tổng **3,4 s** (nạp 0 s). Trong Editor (GPU dùng chung với WebGPU) cùng yêu cầu mất 35 đến 154 s (e2e d10c, d8a). Hiện mỗi yêu cầu khởi động lại `llama-server` và tắt đệm prompt nên **phải nạp lại toàn bộ prompt mỗi lần**.
- **Kém chính xác:** bộ đo test d10c: câu hiệu ứng mới 10/16; sai kiểu mất màu, tiếng Việt không dấu, "giảm/yếu hơn" bị hiểu thành xóa. Đây là loại việc mà bộ từ khóa cục bộ (đã có, tất định) làm đúng.

## 2. Thiết kế

### 2.1. Máy chủ mô hình chạy sẵn (`edp-api`, `llm.rs`)
- Thay chế độ Spawn "mỗi yêu cầu một tiến trình" bằng **tiến trình chạy sẵn** trong Job Object: khởi động ở yêu cầu đầu, dùng lại cho các yêu cầu sau, **tự dừng sau `EDP_LLM_IDLE_SECONDS` (mặc định 300) không dùng** và khi máy chủ `edp-api` thoát. Cổng ngẫu nhiên trên `127.0.0.1` như cũ; kiểm băm mô hình như cũ.
- **Dừng khi job `export` bắt đầu** (VRAM 4 GB dùng chung với render GPU); yêu cầu AI đến khi export đang chạy vẫn chờ tối đa 60 giây như hiện nay rồi khởi động lại.
- Bật `cache_prompt: true` cho `ai-edit` và sinh chủ đề (cả hai có phần tiền tố cố định rất dài). Yêu cầu vẫn `temperature 0` và `seed 1`. Kiểm bằng bộ đo rằng độ chính xác không tụt (S-12 từng ghi tắt đệm cho lặp lại tuyệt đối).
- Chế độ `EDP_LLM_BASE_URL` (test) giữ nguyên. Còn một lượt sinh cùng lúc (semaphore) như cũ.
- Tiến trình chạy sẵn **không có đường mạng ra ngoài** (chỉ nghe `127.0.0.1`), như d7b.

### 2.2. Lai: từ khóa trước, mô hình bù (`web/src/editor/commands/hybrid.ts`)
Trong chế độ AI, khi người dùng gửi câu:
1. Chạy `interpret` cục bộ trên cả câu (thuần, tức thì).
2. Mệnh đề nào bộ từ khóa **hiểu hết** thì dùng kết quả đó luôn (không gọi mô hình). Mọi mệnh đề đều hiểu → **không gọi mô hình**: bảng đề xuất hiện ngay, ghi "Understood locally".
3. Các mệnh đề `unrecognized` mới gửi cho mô hình (chỉ phần đó, câu ngắn hơn), rồi gộp: đề xuất từ khóa + đề xuất từ mô hình; trùng khóa (cùng thanh hoặc cùng mẫu hiệu ứng) thì **từ khóa thắng**.
4. **Neo kết quả mô hình bằng từ khóa:** với mỗi hiệu ứng mô hình trả về, nếu mệnh đề gốc chứa màu, hướng, hoặc động từ (thêm, bỏ, mạnh hơn, yếu hơn, nhẹ) mà bộ từ khóa nhận ra thì **giá trị của từ khóa thay giá trị mô hình** (sửa lỗi mất màu, sai chiều, "giảm" thành xóa).
5. Vẫn chỉ áp khi bấm Apply, một bước Undo; nhãn từng dòng ghi nguồn ("local" hoặc "AI") để người dùng biết.
Bộ từ khóa được mở rộng cho 10 mẫu d10b (spec d10b mục 5) và thêm từ đồng nghĩa phổ biến cho các thanh (dựa trên các câu **dev**, không trên câu test).

### 2.3. Prompt v3 và schema v3
- Thêm các `preset` d10b (`glow`, `soft`, `halation`, `bgblur` → `blur`, `rays`, `chroma`, `mist`, `goldenhour`, `moody`, `bluehour`) vào enum, prompt ngắn gọn hơn (mục tiêu ≤ 2000 token; bỏ ví dụ trùng); giữ nguyên hợp đồng đầu ra (`edits`, `effects`, `unsupported`, `analysis` ≤ 120 ký tự).
- `EDP_AI_EDIT_PROMPT_VERSION` nhận 3 (mặc định 3). v1 và v2 đóng băng.
- Chặn tiêm lệnh tất định giữ nguyên và chạy **trước** cả đường từ khóa phía máy chủ không cần (đường từ khóa ở trình duyệt không nhận lệnh đổi quy tắc vì chỉ áp thanh).

### 2.4. Bộ đo mù (blind set) và cách báo
- **`ai_edit_eval_v3.json` (bộ đo mù)**: 60 câu mới do tôi viết **trước khi chỉnh bất cứ thứ gì**, không trùng nguyên văn bộ cũ (56 + 28 câu): 20 câu thanh (Anh, Việt có dấu, Việt không dấu), 20 câu hiệu ứng (kể cả 10 mẫu d10b), 10 câu hỗn hợp, 10 câu trung tính hoặc ngoài khả năng (chào, tiêm lệnh, "bỏ nền", "ghép ảnh"…). Mỗi câu có kỳ vọng ghi rõ (thanh, dấu, vùng; mẫu và hành động). Chỉ chạy **một lần** cho mỗi cấu hình đã đóng băng.
- Ba cấu hình trên cùng bộ đo: **L** từ khóa một mình, **M** mô hình một mình (prompt v3), **H** lai. Báo từng cấu hình theo nhóm. Câu đúng = đủ mọi thành phần kỳ vọng, không có thành phần thừa gây hại (đổi sai thanh hoặc sai vùng), trung tính đúng khi kỳ vọng trung tính.
- Bộ cũ (56 câu d8a, test split) vẫn chạy làm hồi quy: bộ cũ ≥ 35/42 với kỳ vọng gốc.
- Số đo thời gian: yêu cầu nóng và nguội, ở bộ đo độc lập và trong Editor (e2e).

## 3. Tiêu chí đạt
1. S-14 ghi vào docs/spikes/S-14-results.md (số đo như mục 1).
2. `llm.rs` chạy sẵn: test Rust (máy chủ giả): dùng lại tiến trình cho yêu cầu thứ hai (một lần khởi động), tự dừng sau thời gian rỗi, dừng khi job export bắt đầu, `edp-api` thoát thì tiến trình thoát (không còn `llama-server.exe` sau khi tắt máy chủ).
3. Lai: Vitest cho `hybrid.ts` (câu hiểu hết không gọi mô hình; mệnh đề lạ đi qua mô hình đã mock; từ khóa thắng khi trùng; neo màu, hướng, động từ).
4. **Chất lượng (số đo thật, bộ đo mù):** báo L, M, H. Mục tiêu **H ≥ 85% tổng và ≥ 80% mỗi nhóm**, không câu tiêm lệnh nào được thực hiện; bộ cũ ≥ 35/42. Nếu H không đạt: báo số thật, không chỉnh trên bộ mù; chỉnh được trên dev rồi chỉ chạy lại bộ mù khi ghi rõ.
5. **Tốc độ:** câu từ khóa hiểu hết < 200 ms; câu qua mô hình khi máy chủ nóng ở Editor (e2e, GPU dùng chung) trung vị ≤ 15 s; nguội ≤ 45 s (số đo, không phải mục tiêu cứng; báo thật).
6. e2e thật (Chrome và Edge): câu tiếng Anh, Việt có dấu, không dấu cho cả thanh và hiệu ứng; Apply và Undo; d8a, d10c vẫn đạt.
7. Duyệt bằng mắt của chủ dự án (`PENDING_OWNER`): AI có làm đúng ý và đủ nhanh không.

## 4. Giới hạn đã biết
- Mô hình 4B vẫn có thể sai ở câu diễn đạt lạ; lai chỉ che các loại lỗi đã đo (màu, hướng, chiều, động từ).
- Máy chủ mô hình chạy sẵn giữ khoảng 2,8 GB VRAM trong thời gian rỗi tối đa 5 phút; khi export bắt đầu nó bị dừng, lần AI kế tiếp khởi động lại (khoảng 4 s + nạp prompt lại).
- Bộ đo mù do chính trợ lý viết nên có thể thiên về cách diễn đạt của trợ lý; chủ dự án thêm câu thật của mình vào thì bộ đo tốt hơn.
