# S-10 — Độ trễ và độ khớp của Editor WASM/WebGPU (mã ném đi của GĐ1d6c1)

Mã thăm dò, **không phải mã sản phẩm**, không nằm trong workspace Cargo. Kết quả và số đo: [docs/spikes/S-10-results.md](../../docs/spikes/S-10-results.md).

| Tệp | Việc làm |
|---|---|
| `spike_assets.rs` | Ví dụ của `edp-api` (đặt vào `crates/edp-api/examples/`): từ RAW thật sinh proxy f16 ở 1800, 1280 và 900 px, Recipe và mặt nạ của chủ đề, ảnh tham chiếu CPU 1280 px, ước lượng cân bằng trắng native. |
| `index.html` | Trang đo (module ES): nạp `pkg/` của `wasm-bindgen --target web`, đo thiết lập, 4 kịch bản render, độ khớp với tham chiếu CPU, `estimate_wb`. |
| `run_spike.py` | Chạy trang đo trên Chrome và Edge bằng Playwright (Python, venv của `spikes`), ghi `results_<tên>.json`. |

Cần `Editor` của `crates/edp-wasm` (mã sản phẩm của GĐ1d6c1), `crates/edp-api/src/preview.rs`, `EDP_RAW_CLI` và mô hình mặt nạ. Không in tên tệp RAW (chỉ chỉ số ảnh).
