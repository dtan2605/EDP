# S-1 — LibRaw đọc RAW từng hãng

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

## Kết quả từng tệp (rawpy, LibRaw, demosaic AHD, cân bằng trắng của máy, Rec.2020 tuyến tính 16-bit)

| Hãng | Model | Tệp | Trạng thái | Giây | MP | Pixel bão hòa | Xem trước | Kiểm tra mắt | Lỗi |
|---|---|---|---|---|---|---|---|---|---|
| Nikon | Z 30 | DSC_0995.NEF | ok | 1.615 | 20.88 | 0.00202 | spikes\out\s1\DSC_0995.png | ổn (chủ dự án báo) |  |
| Sony | ILCE-7M4 | KIM09957 BANG LANG TIM.arw | ok | 1.672 | 32.95 | 0.00123 | spikes\out\s1\KIM09957 BANG LANG TIM.png | ổn (chủ dự án báo) |  |
| Canon | EOS 5D Mark II | RAW原片 stock suu tam.cr2 | ok | 1.514 | 21.14 | 0.0 | spikes\out\s1\RAW原片 stock suu tam.png | ổn (chủ dự án báo) |  |
| Canon | EOS RP | RYN STUDIO - stock concept nữ sinh cấp 3 by Phạm Duy Đức ( nhớ ghi nguồn và không được dùng để thương mại ạ ) IMG_1560_HoangPhucPhoto_HP0848.cr3 | ok | 1.462 | 26.18 | 0.00027 | spikes\out\s1\RYN STUDIO - stock concept nữ sinh cấp 3 by Phạm Duy Đức ( nhớ ghi nguồn và không được dùng để thương mại ạ ) IMG_1560_HoangPhucPhoto_HP0848.png | ổn (chủ dự án báo) |  |

## Theo hãng cần thiết

- Canon: ok
- Nikon: ok
- Sony: ok

## Thời gian đọc

Trung vị 0.064 giây mỗi megapixel trên 4 tệp (máy hiện có, 1 lần đọc mỗi tệp; số này là một dữ liệu đầu vào cho Q-009, chưa phải chỉ tiêu).

## Còn lại

Tiêu chí cần cả kiểm tra mắt (`test-plan.md` mục 10). Chủ dự án xem ảnh trong `spikes/out/s1/` và báo "Ổn rồi" (2026-11-08, qua hội thoại; tôi hiểu là xác nhận màu, hướng, không viền hay vệt cho cả 4 tệp, chưa có ghi chú riêng từng tệp). Với xác nhận đó, verdict là `PASS` (ghi tay vào `S-1.json`; chạy lại `s1_raw_decode.py` sẽ ghi lại `PENDING_OWNER`). Phạm vi: 4 tệp, 4 model (Nikon Z 30, Sony ILCE-7M4, Canon EOS 5D Mark II, Canon EOS RP). Chưa thử Nikon D750 và Canon 450D. Đọc được không đồng nghĩa màu đúng: hiệu chuẩn màu là việc của GĐ4.
