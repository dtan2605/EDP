# Spike S-16 — Mô hình thị giác cục bộ cho "AI hiểu ảnh": kết quả

Ngày: 2026-11-26. Nguồn: CR-006 (FR-043). Câu hỏi: trên máy này (RTX 3050 Laptop 4 GB), có mô hình thị giác-ngôn ngữ nào **chạy cục bộ** qua `llama-server` sẵn có (llama.cpp b12556, hỗ trợ `--mmproj`), giấy phép hợp NFR-016, đủ nhanh và mô tả ảnh đủ đúng để làm ngữ cảnh cho chế độ AI? Mã ném đi: `spikes/s16_vlm/s16.py`; kết quả thô và ảnh 768 px: `target/review/s16/` (không vào kho). **Kết quả: `PASS` có điều kiện khai báo** (dùng cho mô tả cảnh, chủ thể, hướng sáng; không dùng để phát hiện lỗi ảnh).

## Ứng viên (tra Hugging Face API 2026-11-26, băm SHA-256 theo LFS, đã kiểm khớp sau khi tải)
| | Mô hình | Giấy phép | Tệp | Băm (đầu) |
|---|---|---|---|---|
| A | Qwen3-VL-4B-Instruct (GGUF chính thức của Qwen, `Qwen/Qwen3-VL-4B-Instruct-GGUF`) | apache-2.0 (thẻ mô hình) | `Qwen3VL-4B-Instruct-Q4_K_M.gguf` 2 497 281 664 B + `mmproj-Qwen3VL-4B-Instruct-Q8_0.gguf` 453 974 304 B | `66358cb1…`, `30ba2c7d…` |
| B | Qwen3.5-4B (`Qwen/Qwen3.5-4B` apache-2.0; GGUF của `unsloth/Qwen3.5-4B-GGUF`) | apache-2.0 | `Qwen3.5-4B-Q4_K_M.gguf` 2 740 937 888 B + `mmproj-F16.gguf` 672 423 616 B | `00fe7986…`, `cd88edcf…` |
Nguồn: https://huggingface.co/Qwen/Qwen3-VL-4B-Instruct-GGUF , https://huggingface.co/Qwen/Qwen3.5-4B , https://huggingface.co/unsloth/Qwen3.5-4B-GGUF . Tệp ở `E:\tools\models\s16\` (ngoài kho).

## Cách đo
`llama-server -m <gguf> --mmproj <mmproj> -ngl 99 -c 4096 -np 1` trên 127.0.0.1; ảnh: bản 768 px sRGB (JPEG 90) dựng từ ảnh hiệu chuẩn GĐ1d17 (phơi sáng gần chuẩn hóa), gửi `image_url` data URI; đầu ra ép JSON schema (`scene`, `time_of_day`, `main_light`, `people`, `subject`, `background`, `problems`, `mood`), `temperature 0`, `seed 1`, tắt "thinking". Trợ lý xem từng ảnh và chấm tay (không có nhãn chuẩn; khai báo).

## Số đo
- **A:** nạp 7,6–7,9 s; **4,1–5,0 s mỗi ảnh** (12 ảnh); VRAM khi nạp 3 691–3 799 / 4 096 MiB; **12/12 JSON hợp lệ**; chạy lại 5 ảnh cho kết quả giống hệt (tất định).
- **B:** nạp 10,3 s; 4,0–6,3 s mỗi ảnh (5 ảnh); VRAM 3 891 / 4 096 MiB; 5/5 JSON hợp lệ.
- **Chấm tay (A, 12 ảnh):** số người đúng 12/12; trong nhà/ngoài trời đúng 10/12 (2 ảnh gọi là "studio" khi nền là kiến trúc mờ); chủ thể và nền mô tả đúng 12/12 (ví dụ "couple … traditional Chinese architecture", "window, bookshelf, tatami mat"); hướng sáng chính hợp lý 9/12 (sai: ánh nắng xiên trái gọi là "front"); thời điểm hợp lý 9/12. Mục **`problems` không tin cậy**: lặp mục, mâu thuẫn ("low_contrast" cùng "harsh_contrast"), gọi nền xóa phông là "blurry".
- **B** trên cùng 5 ảnh: mô tả ngắn hơn ("woman", "lake"), `problems` mâu thuẫn hơn (5 mục trái ngược nhau), VRAM sát trần hơn.

## Kết luận và khuyến nghị
- Chọn **A (Qwen3-VL-4B-Instruct Q4_K_M + mmproj Q8_0)** cho bước hiểu ảnh của GĐ1d18: dùng `scene`, `time_of_day`, `main_light`, `people`, `subject`, `background`, `mood`; **bỏ `problems`** (lỗi ảnh lấy từ số đo `PhotoReport`).
- VRAM: A chiếm gần hết 4 GB nên **không chạy cùng lúc** với Qwen3-4B (mô hình ngôn ngữ của chế độ AI); máy chủ nạp lần lượt (thêm khoảng 8 s khi đổi). Trong lô: mô tả mọi ảnh trước, rồi nạp mô hình ngôn ngữ.
- Ảnh phải xoay đúng chiều trước khi gửi (ảnh `r6` của bộ hiệu chuẩn chưa xoay; mô hình vẫn mô tả đúng nhưng không nên dựa vào).

## Giới hạn
12 ảnh, đa số chân dung; chấm tay của trợ lý, không nhãn chuẩn; chưa đo khi máy chủ chạy cùng WebGPU của trình duyệt; chưa thử ảnh không người (sản phẩm, phong cảnh thuần) ngoài `cr2`.
