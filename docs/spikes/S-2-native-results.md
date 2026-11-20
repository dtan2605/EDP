# S-2a — wgpu native: parity giữa adapter và thời gian 26 MP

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

## So sánh native giữa các adapter

| Adapter | Backend | Trạng thái | Khớp với nvidia_vulkan | ΔE2000 tối đa | Sai khác 8-bit tối đa |
|---|---|---|---|---|---|
| NVIDIA GeForce RTX 3050 Laptop GPU | Vulkan | ok | có | 0.0000 | 0 |
| AMD Radeon(TM) Graphics | Vulkan | ok | có | 0.0000 | 1 |
| NVIDIA GeForce RTX 3050 Laptop GPU | D3D12 | ok | có | 0.0000 | 0 |
| AMD Radeon(TM) Graphics | D3D12 | ok | có | 0.0000 | 1 |
| Microsoft Basic Render Driver | D3D12 | ok | có | 0.0000 | 1 |

## Thời gian kernel 26 MP × 3 kênh float32 (gồm ghi và đọc lại buffer)

- nvidia_vulkan: trung vị 357.44 ms (các lần: [455.56, 357.44, 369.04, 341.75, 321.69])
- nvidia_d3d12: trung vị 493.76 ms (các lần: [613.21, 561.55, 493.76, 426.86, 430.17])
