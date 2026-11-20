# S-10 — Độ trễ và độ khớp của Editor chạy WASM/WebGPU trong trình duyệt (GĐ1d6c1)

Ngày: 2026-11-16. Spec: `docs/superpowers/specs/2026-11-16-edp-gd1d6c1-editor-basic-design.md` (mục 7 bước 2, tiêu chí 3 và 4). Mã đo (ném đi): `spikes/s10_editor/` (`spike_assets.rs`, `index.html`, `run_spike.py`). `Editor` trong `crates/edp-wasm` (thư mục thử `E:\tools\probe\gd1d6c1`) là mã sản phẩm dự kiến. Số liệu gốc: `target/review/g1d6c1/{results_chrome.json, results_msedge.json}` (không chứa tên tệp RAW; ảnh ghi bằng chỉ số 0 đến 5).

**Kết quả: PASS.** Render trong trình duyệt nhanh đủ cho xem trước realtime khi kéo ở 900 px, và **khớp ảnh `preview` của server tới 1 bậc 8-bit** (kể cả lớp da và nền). Chủ dự án chốt (2026-11-16): **kéo thì đầy đủ Recipe ở 900 px, thả thì đầy đủ Recipe ở 1800 px.**

## Câu hỏi

Chạy engine WGSL trong trình duyệt qua `wasm-bindgen`, với một đối tượng giữ ảnh đã upload (`Editor`), có đủ nhanh để kéo thanh trượt thấy ảnh đổi ngay không, và có khớp ảnh server (engine CPU tham chiếu) không? (Chỉ tiêu hiệu năng chính thức Q-009 vẫn hoãn: không có ngưỡng đạt hay hỏng, chỉ công bố số.)

## Phương pháp

- **Máy:** `CLAUDE.md` (Ryzen 5 5600H, RAM 24 GB, RTX 3050 Laptop 4 GB; adapter trình duyệt chỉ báo `BrowserWebGpu`, **không xác nhận GPU nào được chọn**); **Chrome 157.0.8103.78** và **Edge 157.0.4341.60** đã cài, chạy bằng Playwright (Python, `headless=True`, kênh `chrome` và `msedge`), WebGPU thật (không SwiftShader: không kiểm riêng).
- **Dữ liệu (`spike_assets`):** 6 RAW thật của chủ dự án (5 gốc và 1 ảnh bổ sung; 20 đến 51 MP); proxy dựng như `ingest` (1800 px, qua f16), bản 1280 px và 900 px (Lanczos của native); Recipe và mặt nạ của chủ đề `neutral-muse` (`auto_edit_with_subject` trên proxy: 5/6 ảnh có 2 lớp `auto-skin` và `auto-background`, 1 ảnh không có lớp); ảnh tham chiếu CPU 1280 px đúng như `GET /preview?size=1280` của server (`edp_engine::reference::render_with_masks`, đầy đủ Recipe).
- **Trang đo:** tải `.wasm` và `Editor`, tạo thiết bị, tải proxy f16 bằng `fetch` và đổi sang f32 bằng bảng tra, `set_image`, `set_masks`, rồi mỗi kịch bản render 20 lần liên tiếp (lần đầu tách riêng vì biên dịch shader; Recipe khác nhau mỗi lần bằng cách đổi `exposure` 0,02 stop, như kéo thanh trượt; ngân sách 25 giây mỗi kịch bản), mỗi lần vẽ canvas 2D bằng `putImageData`. Bốn kịch bản: đầy đủ Recipe ở 1800 px, bỏ phép chi tiết (clarity, sharpen, khử nhiễu = 0) ở 1800 px, đầy đủ Recipe ở 900 px, bỏ phép chi tiết ở 900 px.
- **Độ khớp:** `Editor` nạp proxy 1280 px, render Recipe của chủ đề với `scale` như server, so RGBA8 với ảnh tham chiếu CPU (độ lệch 8-bit theo kênh: trung bình, p95, p99, tối đa, tỷ lệ lệch hơn 1 và hơn 2 bậc). `estimate_wb` của trình duyệt so với `edp_analyze::estimate_wb` native trên cùng proxy 1800 px.

## Kết quả

**Độ trễ render (ms; trung vị theo ảnh của p50 và p95 của 19 lần sau lần đầu; Chrome / Edge):**

| Kịch bản | p50 | p95 (trung vị, tối đa) | Lần đầu (trung vị, tối đa) | Tương đương |
|---|---|---|---|---|
| Đầy đủ Recipe, 1800 px | 220 / 218 | 352, 381 / 393, 449 | 247, 452 / 218, 597 | khoảng 4,5 fps |
| Bỏ phép chi tiết, 1800 px | 56 / 58 | 122, 143 / 89, 96 | 55, 144 / 136, 237 | khoảng 17 fps |
| Đầy đủ Recipe, 900 px | 57 / 57 | 93, 99 / 73, 89 | 64, 76 / 76, 79 | khoảng 17 fps |
| Bỏ phép chi tiết, 900 px | 16 / 16 | 19, 20 / 62, 84 | 17, 17 / 16, 18 | khoảng 60 fps |

p50 theo từng ảnh (Chrome, đầy đủ Recipe 1800 px): 228, 221, 215, 216, 219, 220 ms (khoảng p95 338 đến 381 ms): ổn định giữa các ảnh, không phụ thuộc có lớp vùng hay không. Vẽ canvas 2D: 0 đến 1 ms.

**Chi phí thiết lập (ms, trung vị; tối đa):** nhập mô-đun 10 đến 24; khởi tạo WASM 12 đến 18; **tạo thiết bị WebGPU 166 (Chrome) và 205 (Edge), một lần cho cả phiên**; tải proxy f16 qua `fetch` (localhost, 13 MB) 43 đến 53 (tối đa 65); đổi f16 sang f32 10 (tối đa 46); `set_image` 1800 px 23 đến 24 (tối đa 46); `set_image` 900 px 5; `set_masks` 0 đến 1; `estimate_wb` 25 (tối đa 31). Đổi float32 sang RGBA8 thêm khoảng 14 ms (bỏ phép chi tiết 1800 px: 39 ms so với 53 ms).

**Độ khớp (6 ảnh × 2 trình duyệt = 12 phép đo, tất cả giống nhau giữa Chrome và Edge):** độ lệch 8-bit trung bình 0,028 đến 0,051; **p95, p99 và tối đa đều 1 bậc; tỷ lệ điểm lệch hơn 1 bậc: 0**, kể cả 5 ảnh có lớp da và nền (mặt nạ 256×256 f32 dùng chung). **`estimate_wb` của trình duyệt giống hệt native** (Kelvin, tint, số điểm trung tính, lý do) ở cả 6 ảnh (một số ảnh rơi vào vùng chết 10 mired nên giữ `as_shot`: kết quả vẫn giống).

**Kích thước wasm** (bản `--release` của `edp-wasm`, thêm `Editor` và `edp-analyze`): 1880503 byte (trước: 1827930; +52573 byte, +2,9%); sau `wasm-bindgen --target web`: `edp_wasm_bg.wasm` 659405 byte, JS keo 58869 byte.

## Quyết định (chủ dự án, 2026-11-16)

Khi kéo: **đầy đủ Recipe ở 900 px** (khoảng 57 ms, 17 fps, cùng vẻ với ảnh khi thả); khi thả: đầy đủ Recipe ở 1800 px (khoảng 220 ms). Các phương án đã loại: 900 px bỏ phép chi tiết (khoảng 16 ms, 60 fps nhưng ảnh "nhảy" khi các phép chi tiết bật lại), 1800 px bỏ phép chi tiết (56 ms), luôn đầy đủ 1800 px (220 ms, giật rõ).

## Phát hiện

- **Lỗi của dữ liệu thử, đã sửa:** lần đo độ khớp đầu cho lệch trung bình tới 12,8 bậc ở các ảnh có lớp. Nguyên nhân là chương trình sinh dữ liệu giả định `edp-theme` trả mặt nạ `person` nên khi thiếu thì ghi toàn số 0; thực tế `auto_edit_with_subject` chỉ trả `skin` và `background` (`person` = 1 − `background`). Sửa xong thì lệch tối đa 1 bậc. Bài học cho `GET /masks`: API mặt nạ trả `skin` và `person` (từ `estimate_masks`) và client dựng `background` = 1 − `person`, **đúng như `edp-auto render`**, không dùng mặt nạ của `edp-theme` trực tiếp.
- Máy chủ thử `edp-api.exe` của chủ dự án còn chạy trong lúc spike (khóa tệp): build ví dụ chỉ cần thư viện nên không đụng tệp đó; test tích hợp thì cần (xem `CLAUDE.md`).

## Giới hạn

- Playwright headless trên một máy; GPU mà trình duyệt chọn không xác nhận (có RTX 3050 và Radeon tích hợp); máy yếu hơn có thể chậm hơn; mỗi ca 19 lần đo (sau lần đầu).
- Chỉ đo nhóm Cơ bản, Tông, Màu (Recipe của chủ đề `neutral-muse`); chưa có HSL, color grading, đường cong, LUT; chưa đo nhiều thanh trượt thay đổi cùng lúc ngoài `exposure`.
- Độ khớp đo ở 1280 px (không phải 1800 px, vì tham chiếu CPU 1800 px mất khoảng một phút mỗi ảnh); bản thu nhỏ 900 px của spike dùng Lanczos của native (sản phẩm sẽ dùng trung bình vùng 2×2).
- Chưa kiểm khi trình duyệt có tab nền hoặc GPU bận; chưa đo bộ nhớ GPU và WASM.
- Tải proxy đo trên localhost: qua mạng LAN sẽ lâu hơn (13 MB mỗi ảnh).
