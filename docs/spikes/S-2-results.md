# S-2 — wgpu native và WebGPU: parity

Ngày chạy: 2026-11-08

| Thành phần | Phiên bản |
|---|---|
| python | 3.14.7 |
| os | Windows-11-10.0.26200-SP0 |
| numpy | 2.5.2 |
| rawpy | 0.28.0 |
| tifffile | 2026.10.15 |
| scikit-image | 0.26.0 |
| wgpu | 0.33.0 |
| onnxruntime-directml | 1.24.4 |
| playwright | 1.64.1 |
| pillow | 12.3.0 |

## Trình duyệt (WebGPU) so với native NVIDIA Vulkan

| Trình duyệt | Phiên bản | Adapter | Trạng thái | ΔE2000 tối đa | Sai khác 8-bit tối đa | Khớp |
|---|---|---|---|---|---|---|
| chrome | 156.0.8078.80 | {'vendor': 'nvidia', 'architecture': 'ampere', 'f16': True} | ok | 0.0000 | 0 | có |
| msedge | 157.0.4341.42 | {'vendor': 'nvidia', 'architecture': 'ampere', 'f16': True} | ok | 0.0000 | 0 | có |

Dung sai: ΔE2000 tối đa nhỏ hơn 1 và sai khác 8-bit tối đa 1 bậc (color-pipeline.md mục 8). Native giữa các adapter: khớp.

## Giới hạn

Kernel thử chỉ gồm nhân hệ số, kẹp và hàm truyền sRGB trên float32, chưa gồm HSL, đường cong, LUT. Chưa kiểm chứng: build Rust sang `wasm32` (Rust chưa cài trên máy, làm đầu GĐ1) và render theo tile.
