# GĐ1a — Thông tin thiết bị (đo bằng `gpu_info`)

Ngày chạy: 2026-11-08. Lệnh: `cargo run -p edp-engine --example gpu_info`. wgpu 30.0.1.

| Adapter | Backend | Loại | tex2d_max | buffer_max | storage_binding_max | rgba16float ghi storage | rgba32float ghi storage |
|---|---|---|---|---|---|---|---|
| NVIDIA GeForce RTX 3050 Laptop GPU | Vulkan | DiscreteGpu | 32768 | 4294967295 | 2147483644 | true | true |
| AMD Radeon(TM) Graphics | Vulkan | IntegratedGpu | 16384 | 2147483648 | 2147483644 | true | true |
| NVIDIA GeForce RTX 3050 Laptop GPU | Dx12 | DiscreteGpu | 16384 | 2147483647 | 2147483644 | true | true |
| AMD Radeon(TM) Graphics | Dx12 | IntegratedGpu | 16384 | 2147483647 | 2147483644 | true | true |
| Microsoft Basic Render Driver | Dx12 | Cpu | 16384 | 2147483647 | 2147483644 | true | true |
| NVIDIA GeForce RTX 3050 Laptop GPU/PCIe/SSE2 | Gl | Other | 32768 | 2147483647 | 2147483644 | true | true |

Ghi chú: lệnh tìm thấy 6 adapter, khớp số lượng kỳ vọng trong brief. Adapter NVIDIA Vulkan, NVIDIA Dx12 và Microsoft Basic Render Driver đều có mặt; cả 6 báo `rgba16float_storage_write=true`. Số liệu `buffer_max` và `tex2d_max` khác nhau theo backend, chỉ ghi nhận như đo được.
