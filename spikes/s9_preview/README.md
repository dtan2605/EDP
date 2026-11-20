# S-9 — Chi phí và độ lệch của xem trước phía máy chủ (mã ném đi của GĐ1d6b)

Mã thăm dò, **không phải mã sản phẩm** và không nằm trong workspace Cargo. Kết quả và số đo: [docs/spikes/S-9-results.md](../../docs/spikes/S-9-results.md).

| Tệp | Việc làm |
|---|---|
| `preview_bench.rs` | Ví dụ của `edp-api` (đặt vào `crates/edp-api/examples/`): với từng ảnh RAW và 5 chủ đề, đo thời gian đọc proxy, auto-edit trên proxy (gồm mô hình mặt nạ) và trên ảnh đầy đủ, render CPU 640 và 1280 px, mã hóa JPEG; so lệch 8-bit giữa Recipe sinh từ proxy và từ ảnh đầy đủ (render cùng nguồn 640 px). |
| `render_ablation.rs` | Ví dụ của `edp-api`: chi phí từng bước (khử nhiễu, clarity, sharpen, lớp vùng) ở 640 và 1280 px trên một ảnh. |
| `preview_accuracy.rs` | Ví dụ của `edp-api`: ghi các biến thể xem trước CPU (có và không khử nhiễu) của một Recipe có sẵn thành PNG 8-bit. |
| `spike_accuracy.py` | Điều phối: chạy `edp-auto` (ảnh đầy đủ, GPU) rồi `preview_accuracy`, so xem trước với ảnh đầy đủ thu nhỏ (Lanczos) bằng Pillow và numpy. |

Cần `crates/edp-api/src/preview.rs` (mã sản phẩm của GĐ1d6b), `EDP_RAW_CLI`, `edp-auto` bản release và mô hình mặt nạ. Không in tên tệp RAW (chỉ chỉ số ảnh).
