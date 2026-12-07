# Spike S-14: thời gian một yêu cầu LLM cục bộ (khởi động, nạp prompt, sinh)

Ngày 2026-11-24. Trạng thái: **PASS** (đã đo; kết luận dùng cho spec d10d). Liên quan: GĐ1d10c (chế độ AI chậm hơn d8a), spec [d10d](../superpowers/specs/2026-11-24-edp-gd1d10d-ai-quality-design.md).

## Câu hỏi
Vì sao chế độ AI v2 mất 35 đến 154 giây trong Editor (e2e d10c, d8a), và cái nào đáng sửa?

## Cách đo
`llama-server` (llama.cpp b12556, CUDA, `-ngl 99`, `-c 4096`) chạy riêng trên RTX 3050 4 GB, chưa có trình duyệt hay `edp-api`; prompt hệ thống v2 thật (8,9 KB) và schema v2 thật; yêu cầu "add a warm sunlight from the right", `temperature 0`, `seed 1`. Ghi `timings` của phản hồi. Mã ném đi (thư mục scratchpad của phiên, `s14_latency.py`).

## Kết quả (một lần chạy, 4 yêu cầu liên tiếp trên cùng tiến trình)

| `cache_prompt` | Tổng | Nạp prompt | Sinh |
|---|---|---|---|
| false (lần 1) | 12,9 s | 2425 token, 9,4 s | 85 token, 3,4 s |
| false (lần 2) | 13,6 s | 2425 token, 10,2 s | 85 token, 3,4 s |
| true (lần 3) | 3,4 s | 1 token, 0,0 s | 85 token, 3,3 s |
| true (lần 4) | 3,4 s | 1 token, 0,1 s | 85 token, 3,3 s |

Khởi động tiến trình tới `/health` sẵn sàng: **3,7 s**.

## Kết luận
- Nạp prompt chiếm khoảng 75% thời gian một yêu cầu khi tắt đệm; sinh chỉ 3,4 s.
- Hiện mỗi yêu cầu khởi động lại tiến trình và tắt đệm nên trả đủ khoảng 13 s ở điều kiện sạch; trong Editor (WebGPU dùng chung GPU) đo được 35 đến 154 s.
- Hai thứ đáng làm: giữ tiến trình chạy sẵn và bật đệm prompt (còn khoảng 3,4 s ở điều kiện sạch), và rút ngắn prompt.

## Giới hạn
Một lần chạy một câu một máy; chưa đo khi GPU bận với WebGPU; chưa đo tính lặp lại của đầu ra khi bật đệm (bộ đo của d10d làm việc này); số trên là điều kiện sạch, không phải số trong Editor.
