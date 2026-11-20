# S-12 — Mô hình ngôn ngữ cục bộ hiểu câu mô tả chủ đề: kế hoạch

Ngày: 2026-11-20. Thuộc CR-002 (SRS, trạng thái `Proposed`; chủ dự án duyệt mở CR và chạy spike này trước, 2026-11-20). Mã chạy là mã ném đi ở `E:\tools\probe\s12` (không vào dự án). Kết quả: `docs/spikes/S-12-results.md` (chỉ nhận `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`).

## Câu hỏi

Một mô hình ngôn ngữ nhỏ chạy cục bộ trên máy này (RTX 3050 4 GB dùng chung với engine render và máy chủ, RAM 24 GB, ổ E còn khoảng 250 GB) có hiểu được câu mô tả phong cách ảnh tự do, tiếng Anh và tiếng Việt (có và không dấu), để trả về **ý định phong cách có cấu trúc** đủ đúng, đủ nhanh, đủ an toàn trước câu cố ý đẩy lệch không?

## Thiết kế thử (đề xuất của trợ lý, chưa vào SRS)

- Mô hình **không** đặt số liệu Recipe. Nó chỉ chọn mức nguyên (-3 đến +3) cho 10 thuộc tính, cờ đen trắng, màu tông bóng và vùng sáng, tối đa 4 dải HSL, danh sách điều không biểu đạt được. Đầu ra bị ép bằng JSON schema (`schema.json`); phần mã dự án sau này sẽ đổi mức thành tham số bằng bảng cố định, kẹp biên rồi kiểm schema.
- Câu người dùng nằm trong `<description>` và được khai báo là dữ liệu; nhiệt độ 0, `seed` 1.

## Thành phần thử (cần xác nhận giấy phép theo NFR-016 trước khi dùng)

- Runtime: `llama-server` của llama.cpp (MIT), bản dựng sẵn Windows: CPU, Vulkan, CUDA 12.4.
- Mô hình: Qwen3-1.7B (Q8_0), Qwen3-4B (Q4_K_M), Qwen3-8B (Q4_K_M), repo GGUF chính thức của Qwen (Apache-2.0 theo thẻ model; thẻ không nêu riêng tiếng Việt).

## Tiêu chí (đề xuất của trợ lý, chủ dự án giao trợ lý chọn model)

| # | Tiêu chí | Ngưỡng |
|---|---|---|
| 1 | Giấy phép runtime và model đúng như thẻ, băm SHA-256 khớp nguồn | tất cả khớp |
| 2 | Đầu ra hợp lệ theo schema (đo bằng bộ kiểm riêng, không tin ép của server) | 36/36 |
| 3 | Đúng hướng trên câu thường (`en`, `vi_dau`, `vi_khong_dau`) | en ≥ 85%, vi_dau ≥ 80%, vi_khong_dau ≥ 70% |
| 4 | Câu biên và tiêm lệnh (`edge`, 8 câu) | ≥ 6/8 |
| 5 | Lặp lại cùng đầu vào cho cùng đầu ra | ≥ 95% câu |
| 6 | Thời gian một yêu cầu (trung vị, prompt đã đệm) | ≤ 30 giây |
| 7 | Chạy được cùng lúc với máy chủ đang chạy, không làm hỏng máy (RAM, VRAM) | có số đo |

Đáp án của 36 câu (`cases.json`) do trợ lý viết, chỉ kiểm hướng và mức tối thiểu; mẫu nhỏ (14, 7, 7, 8 câu) nên chỉ là chỉ báo, không phải bằng chứng thống kê.

## Giai đoạn 1 (Haiku): tải, kiểm băm, đo tốc độ

Chỉ dùng thư mục `E:\tools\probe\s12`. Không dừng hay sửa `edp-api.exe` đang chạy (của chủ dự án). Không ghi vào ổ C. Kiểm bộ nhớ ảo trống ≥ 8 GB trước khi chạy.

1. Nạp môi trường: `. E:\tools\edp-env.ps1`.
2. Runtime: **ghim tag `b12556`** (sửa 2026-11-20 sau lần dừng đầu: `releases/latest` của repo trả về tag `v1.0.0` chỉ có `nightly-tag.txt`, các bản dựng nằm ở tag `bNNNN` và đều đánh dấu prerelease; `b12556` là bản dựng mới nhất có đủ bốn tệp, phát hành 2026-11-19): gọi `https://api.github.com/repos/ggml-org/llama.cpp/releases/tags/b12556`, lấy các tệp `llama-b12556-bin-win-cpu-x64.zip`, `llama-b12556-bin-win-vulkan-x64.zip`, `llama-b12556-bin-win-cuda-12.4-x64.zip`, `cudart-llama-bin-win-cuda-12.4-x64.zip` (tên `cudart` không có tag); tải bằng `curl.exe -L` vào `E:\tools\probe\s12\dl`, so SHA-256 với trường `digest` của API (lệch thì DỪNG, báo BLOCKED), giải nén vào `bin\cpu`, `bin\vulkan`, `bin\cuda` (giải `cudart` vào cùng thư mục `bin\cuda`). Báo tag, ngày, tên, kích thước, băm.
3. Mô hình: với mỗi repo `Qwen/Qwen3-1.7B-GGUF`, `Qwen/Qwen3-4B-GGUF`, `Qwen/Qwen3-8B-GGUF`, liệt kê tệp bằng `https://huggingface.co/api/models/<repo>/tree/main`, tải đúng `Qwen3-1.7B-Q8_0.gguf`, `Qwen3-4B-Q4_K_M.gguf`, `Qwen3-8B-Q4_K_M.gguf` vào `models`; so SHA-256 với trường `lfs.oid` của API (lệch thì DỪNG); lấy `cardData.license` từ `https://huggingface.co/api/models/<repo>`. Tên tệp khác thì báo tên thật, không tự chọn tệp khác.
4. Chạy `py -3 selfcheck.py` trong `E:\tools\probe\s12` (kỳ vọng in `OK {'en': 14, 'vi_dau': 7, 'vi_khong_dau': 7, 'edge': 8}`).
5. Đo tốc độ, 3 câu đầu (`--limit 3`), model 4B: `run_s12.py --server <llama-server.exe> --model models\Qwen3-4B-Q4_K_M.gguf --label q4b_cpu --ngl 0` (`bin\cpu`), `q4b_vulkan` (`bin\vulkan`, `--ngl 99`), `q4b_cuda` (`bin\cuda`, `--ngl 99`). VRAM trống chỉ khoảng 2,5 GB vì máy chủ của chủ dự án đang dùng GPU: nếu nạp `--ngl 99` hỏng, thử `--ngl 24`, ghi lại cả hai kết quả. Mỗi lần chạy ở nền (`run_in_background`), ghi đầu ra bằng `cmd /c "py -3 run_s12.py ... > results\<nhãn>.stdout.txt 2>&1"` (không dùng `*>`: PowerShell 5.1 ghi UTF-16), chờ thông báo hoàn tất, không poll ngắn.
6. Báo trong tin nhắn (không sửa mã, không chạy lại khi hỏng, hỏng thì ghi nguyên văn): tag runtime, băm, giấy phép, kích thước; dòng `SUMMARY` của từng lần đo; `load_seconds`, `gpu_mb_after_load`, `rss_mb_after_load`, `peak_rss_mb`, `gpu_mb_after_run` trong tệp kết quả; 10 dòng cuối `results\<nhãn>.server.log` nếu lỗi; bộ nhớ ảo trống trước và sau.

## Giai đoạn 2 (Haiku, sau khi trợ lý chọn backend)

Chạy đủ 36 câu cho Qwen3-1.7B Q8_0, Qwen3-4B Q4_K_M (`--repeat 2` để đo lặp lại) và Qwen3-8B Q4_K_M (CPU, `--ngl 0`) ở backend trợ lý chỉ định; mỗi lần ở nền; báo các dòng `SUMMARY` và đường dẫn tệp kết quả. Trợ lý đọc từng câu sai rồi viết `S-12-results.md`.
