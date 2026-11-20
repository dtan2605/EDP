# Ma trận hỗ trợ RAW — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp.

**Quan trọng:** mọi ô "Trạng thái kiểm chứng" hiện là **Chưa kiểm chứng**. Phần "Ghi chú" là hiểu biết chung về định dạng, cần xác minh với phiên bản LibRaw thực tế được chọn trong GĐ0. Không ô nào được đổi thành "Đạt" nếu chưa decode thành công một file thật của đúng model đó.

## 1. Định dạng theo hãng

| Hãng | Phần mở rộng thường gặp | Ghi chú cần xác minh | Kiểm chứng |
|---|---|---|---|
| Canon | `.CR2`, `.CR3`, `.CRW` | CR3 và C-RAW (nén có mất mát) phụ thuộc phiên bản LibRaw; R5/R6 II… cần thử | Chưa kiểm chứng |
| Nikon | `.NEF`, `.NRW` | Chế độ High Efficiency / High Efficiency\* (Z8/Z9) có thể chưa được hỗ trợ; xác minh sớm | Chưa kiểm chứng |
| Sony | `.ARW`, `.SR2`, `.SRF` | ARW nén lossless/lossy; ảnh Sony đời mới có thể cần LibRaw mới | Chưa kiểm chứng |
| Fujifilm | `.RAF` | Cảm biến X-Trans (không phải Bayer) cần demosaic riêng; GFX (medium format) | Chưa kiểm chứng |
| Panasonic (Lumix) | `.RW2` | Chế độ nhiều độ phân giải/pixel-shift có thể không hỗ trợ | Chưa kiểm chứng |
| Leica | `.DNG`, `.RWL` | Nhiều model xuất DNG tiêu chuẩn; M11 có DNG độ phân giải giảm | Chưa kiểm chứng |
| Hasselblad | `.3FR`, `.FFF`, `.DNG` | X2D/907X và dòng H; ảnh nhiều lần chụp (multi-shot) có thể không hỗ trợ | Chưa kiểm chứng |
| Olympus / OM System | `.ORF` | High Res Shot cần kiểm tra | Chưa kiểm chứng |
| Pentax | `.PEF`, `.DNG` | | Chưa kiểm chứng |
| Phase One | `.IIQ` | | Chưa kiểm chứng |
| DNG chung (Apple ProRAW, drone, điện thoại) | `.DNG` | ProRAW và DNG đã xử lý có thể cần xử lý riêng (đã demosaic, đã áp tone) | Chưa kiểm chứng |

Ngoài phạm vi MVP (ghi rõ để quản lý kỳ vọng): ảnh multi-shot/pixel-shift ghép, Dual Pixel RAW, Foveon (Sigma `.X3F`), định dạng video RAW.

## 2. Mức hỗ trợ (định nghĩa)

| Mức | Nghĩa |
|---|---|
| A | Decode thành công, màu đã hiệu chuẩn, nằm trong bộ test tự động |
| B | Decode thành công với ma trận chuẩn của LibRaw, chưa hiệu chuẩn |
| C | Decode được nhưng có lỗi đã biết (ghi rõ) |
| D | Không decode được |
| — | Chưa thử |

Cập nhật 2026-11-08 theo spike S-1 (`docs/spikes/S-1-results.md`, LibRaw 0.22.2 qua rawpy 0.28.0, một tệp mỗi model, chủ dự án xác nhận bằng mắt): **mức B** cho Nikon Z 30, Sony ILCE-7M4, Canon EOS 5D Mark II (CR2) và Canon EOS RP (CR3). Chưa ghi chế độ nén của từng tệp (lossless/lossy/C-RAW), nên mức B chỉ đúng cho đúng 4 tệp đã thử. Các model còn lại vẫn ở mức "—".

Cập nhật 2026-11-12 theo GĐ1c (`docs/gd1/GD1c-results.md`): giải mã lại 4 tệp đó bằng crate edp-raw (LibRaw 0.22.3 qua FFI). Nikon Z 30, Sony ILCE-7M4 và Canon EOS 5D Mark II giống bản rawpy (LibRaw 0.22.2) từng bit; Canon EOS RP (CR3) lệch 6 pixel trên 26183520 (chủ dự án chấp nhận). Bộ giải mã LibRaw báo: Nikon Z 30 `nikon_load_raw()`, Sony ILCE-7M4 `unpacked_load_raw()`, Canon EOS 5D Mark II `lossless_jpeg_load_raw()`, Canon EOS RP `crxLoadRaw()`; chưa đọc riêng chế độ nén. Mức vẫn là B, vẫn chỉ đúng cho đúng 4 tệp.

Cập nhật 2026-11-12 theo GĐ1c2 (`docs/gd1/GD1c2-results.md`): thêm mẫu vùng cháy Canon EOS R6 (`spikes/samples/highlights/`, 1 tệp, bộ giải mã `crxLoadRaw()`) giải mã được bằng edp-raw ở mức B; chế độ vùng cháy rebuild (mặc định n = 7) giống rawpy từng bit trên 5 tệp (4 model đã có cộng EOS R6) ở mọi mức 3, 5, 7, 9. Mức vẫn chỉ đúng cho đúng các tệp đã thử.

## 3. Bộ model mục tiêu và thứ tự ưu tiên

Chủ dự án đã nêu các model ưu tiên đầu tiên (SRC-005, DEC-007); Sony chưa có model cụ thể (Q-019). Cách xếp ưu tiên:

| Ưu tiên | Tiêu chí | Hành động |
|---|---|---|
| 1 | Model mà người dùng đầu tiên đang sở hữu/dùng | Có file mẫu thật, hiệu chuẩn, đưa vào test tự động (mức A) |
| 2 | Model phổ biến cùng hãng | Mức B, có ít nhất một file thật |
| 3 | Các model còn lại | Hỗ trợ theo khả năng của LibRaw, ghi mức "—" cho đến khi có file thật |

### Model ưu tiên 1 (do chủ dự án nêu)

| Hãng | Model | Định dạng thường gặp | Điều cần xác minh | Kiểm chứng |
|---|---|---|---|---|
| Canon | EOS 5D Mark II | `.CR2` | Máy đời cũ, nhiễu cao ở ISO lớn; cần hiệu chuẩn màu | Mức B (S-1, 2026-11-08; 1 tệp) |
| Canon | EOS 450D | `.CR2` | Như trên, cảm biến nhỏ hơn | Chưa kiểm chứng |
| Canon | EOS RP | `.CR3` | Định dạng CR3; kiểm tra thêm chế độ C-RAW nếu có dùng | Mức B (S-1, 2026-11-08; 1 tệp, chưa ghi chế độ nén) |
| Canon | Các bản mirrorless và DSLR khác | `.CR2`, `.CR3` | Danh sách cụ thể chưa nêu | — |
| Nikon | D750 | `.NEF` | Nén NEF (lossless hay nén mất mát) | Chưa kiểm chứng |
| Nikon | Z30 (metadata ghi "NIKON Z 30") | `.NEF` | Chế độ nén của dòng Z | Mức B (S-1, 2026-11-08; 1 tệp, chưa ghi chế độ nén) |
| Nikon | Các bản Z khác | `.NEF` | Nhớ kiểm tra chế độ High Efficiency (có thể chưa hỗ trợ) | — |
| Sony | ILCE-7M4 (đọc từ metadata của tệp mẫu chủ dự án cung cấp) | `.ARW` | Chế độ nén ARW chưa ghi | Mức B (S-1, 2026-11-08; 1 tệp) |
| Sony | Các model khác (danh sách chưa nêu, ASM-011) | `.ARW` | Chờ danh sách và file mẫu thật | — |

**Việc cần từ chủ dự án:** với mỗi model có thật trong nhóm, cung cấp ít nhất **một file RAW thật** (có quyền dùng) và, nếu có bảng màu chuẩn, một ảnh chụp bảng màu cho việc hiệu chuẩn (Q-017). Không có file thật thì model vẫn ở mức "—".

## 4. Mẫu bản ghi một model

| Trường | Giá trị |
|---|---|
| Make / Model | Theo EXIF (ví dụ chuỗi `Make` và `Model` của file mẫu) |
| Định dạng | Phần mở rộng, nén, bit depth |
| Phiên bản LibRaw đã thử | |
| Kết quả decode | Thành công / lỗi (kèm thông điệp) |
| Mức hỗ trợ | A–D |
| Hiệu chuẩn màu | Chưa / đã có (ngày, nguồn bảng màu, ΔE2000 trung bình) |
| File mẫu | Đường dẫn trong kho test, kích thước, giấy phép sử dụng |
| Ghi chú | |

## 5. Quy trình bổ sung model mới

1. Có ít nhất một file RAW thật của model (người dùng cung cấp, đã đồng ý dùng làm test).
2. Chạy decode bằng `edp-raw`; ghi bản ghi mục 4.
3. Nếu lỗi: kiểm tra phiên bản LibRaw mới hơn; nếu vẫn lỗi, ghi mức D và báo cho người dùng.
4. Nếu thành công: kiểm tra mắt (không méo màu, không viền, không đường kẻ), so với ảnh JPEG nhúng trong RAW nếu có, rồi gán mức B.
5. Nếu cần hiệu chuẩn: chụp bảng màu, thực hiện theo `color-pipeline.md` mục 4, nâng lên mức A.
6. Thêm file mẫu vào bộ test (xem `docs/qa/test-plan.md`).

## 6. Quy trình cập nhật LibRaw

1. Theo dõi bản phát hành LibRaw (ghi nhận kênh theo dõi trong runbook triển khai).
2. Cập nhật trên nhánh riêng, chạy toàn bộ bộ test decode.
3. So sánh ảnh decode giữa phiên bản cũ và mới trên bộ mẫu; sai khác màu/độ sáng ngoài dung sai phải được xem xét trước khi nâng cấp, vì có thể đổi ngoại hình ảnh người dùng đã chỉnh.
4. Ghi phiên bản LibRaw vào metadata của ảnh đã decode để truy vết.
