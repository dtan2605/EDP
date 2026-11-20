# Thăm dò: GPU AMD Vulkan hết bộ nhớ ở buffer 312 MB

Ngày chạy: 2026-11-08. Người chạy: mô hình chính, trong bước thăm dò trước khi viết plan GĐ0 (không phải một spike của plan). Số đo này là bằng chứng cho ADR-009 ("chọn đúng GPU NVIDIA") và cho ràng buộc "Phần cứng thật" trong plan.

## Điều đã chạy

- Môi trường: venv tạm ngoài dự án, `wgpu` 0.33.0, `numpy`, Python 3.14.7, máy hiện có (RTX 3050 Laptop 4GB và Radeon tích hợp).
- Kernel WGSL nhân hệ số trên mảng `float32`, đầu vào ngẫu nhiên 78.000.000 phần tử (khoảng 26 megapixel × 3 kênh), tức mỗi buffer lưu trữ 312.000.000 byte. Hai buffer lưu trữ (đầu vào và đầu ra) cộng một buffer uniform nhỏ.
- Mỗi adapter không phải CPU và không phải OpenGL chạy một lần; so kết quả với `numpy`.

## Kết quả nguyên văn

Lần chạy đầu (không bắt lỗi theo từng adapter) dừng với:

```
wgpu._classes.GPUValidationError: Validation Error
Caused by:
  In wgpuDeviceCreateBuffer
    Not enough memory left.
```

Lần chạy sau (bắt lỗi theo từng adapter):

```
NVIDIA GeForce RTX 3050 Laptop GPU Vulkan OK max_abs_diff= 0.0 time_s= 0.2276
AMD Radeon(TM) Graphics Vulkan FAILED: Not enough memory left.
NVIDIA GeForce RTX 3050 Laptop GPU D3D12 OK max_abs_diff= 0.0 time_s= 0.288
AMD Radeon(TM) Graphics D3D12 OK max_abs_diff= 0.0 time_s= 0.4319
```

## Diễn giải và giới hạn

- Chỉ **AMD Radeon qua Vulkan** thất bại ở bước cấp phát buffer 312 MB. AMD qua D3D12 và cả hai backend của NVIDIA chạy được.
- Số đo này chỉ chứng minh sự cố ở kích thước buffer đó trên máy này, ở thời điểm đó. Nó không phải một phép đo dung lượng tối đa của GPU AMD.
- Spike S-2a (`S-2-native-results.md`) chạy parity ở kích thước nhỏ hơn (3 × 1024 × 1024 phần tử) nên AMD Vulkan vẫn chạy được ở đó; hai kết quả không mâu thuẫn nhau.
- Mã thăm dò và đầu ra gốc nằm trong thư mục scratchpad của phiên làm việc, không nằm trong dự án; tệp này là bản ghi lại. Muốn kiểm chứng độc lập, chạy lại kernel của `spikes/s2_gpu_parity/gpu_native.py` (`KernelRunner`) với `n = 78_000_000` trên adapter AMD Vulkan.
