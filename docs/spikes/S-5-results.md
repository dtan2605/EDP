# S-5 — Banding của float16 ở vùng tối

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

## Kết quả

| Biến thể | Gain | Sai khác 8-bit tối đa | Sai khác trung bình | Số mức khác nhau (f32) | Số mức khác nhau (f16) |
|---|---|---|---|---|---|
| plus3ev | 8.0 | 1 | 0.0259 | 170 | 170 |
| plus6ev | 64.0 | 1 | 0.0085 | 187 | 187 |

Ngưỡng: sai khác 8-bit tối đa 1 bậc (color-pipeline.md mục 8). Kết luận: **ĐẠT**.

Ảnh dải để mắt kiểm tra bậc nhìn thấy: `spikes/out/s5/ramp_*.png` (mỗi ảnh là một dải 4096 điểm lặp 64 hàng).

## Giới hạn

Mô phỏng float16 bằng numpy trên CPU. Không chứng minh hành vi số học float16 trong shader trên GPU. Chưa áp dither; so sánh là lượng tử hóa trực tiếp, nên là phép thử khắt khe hơn trường hợp có dither.
