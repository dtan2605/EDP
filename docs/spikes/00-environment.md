# ENV — Môi trường chạy spike GĐ0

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

## GPU (wgpu)

| Thiết bị | Backend | Loại | shader-f16 | Max storage buffer binding (bytes) |
|---|---|---|---|---|
| NVIDIA GeForce RTX 3050 Laptop GPU | Vulkan | DiscreteGPU | có | 2147483644 |
| AMD Radeon(TM) Graphics | Vulkan | IntegratedGPU | có | 2147483644 |
| NVIDIA GeForce RTX 3050 Laptop GPU | D3D12 | DiscreteGPU | không | 2147483644 |
| AMD Radeon(TM) Graphics | D3D12 | IntegratedGPU | không | 2147483644 |
| Microsoft Basic Render Driver | D3D12 | CPU | không | 2147483644 |
| NVIDIA GeForce RTX 3050 Laptop GPU/PCIe/SSE2 | OpenGL | Unknown | không | 2147483644 |

## nvidia-smi

~~~
name, driver_version, memory.total [MiB]
NVIDIA GeForce RTX 3050 Laptop GPU, 610.60, 4096 MiB
~~~

## Trình duyệt

| Trình duyệt | Phiên bản |
|---|---|
| Chrome | 156.0.8078.80 |
| Edge | 157.0.4341.42 |
