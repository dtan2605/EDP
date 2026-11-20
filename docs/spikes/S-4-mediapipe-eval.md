# S-4: đánh giá MediaPipe Multiclass Selfie Segmentation trên FaceSynthetics 100 ảnh

Đây là số đo thô từ một lần chạy trên CPU. Không có PASS/FAIL trong file này.

## Nguồn và giấy phép

- Bộ dữ liệu: https://facesyntheticspubwedata.z6.web.core.windows.net/iccv-2021/dataset_100.zip (100 ảnh, ảnh tổng hợp khuôn mặt render 512x512, không phải người thật).
- Giấy phép bộ dữ liệu: R-UDA, nghiên cứu phi thương mại. Kết quả ở đây chỉ dùng nội bộ cho spike.
- Kết quả này đo trên khuôn mặt tổng hợp, KHÔNG phải ảnh chụp như file RAW của chủ dự án.
- Mô hình: `selfie_multiclass_256x256.tflite`, sha256 `c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0`.
- Thư viện: python 3.14.7, mediapipe 1.2.2, numpy 2.5.2, pillow 12.3.0, device CPU.

## Ánh xạ nhãn (GIẢ ĐỊNH của spike)

GIẢ ĐỊNH của spike: gt skin = nhãn {1 SKIN, 2 NOSE, 7 RIGHT_EAR, 8 LEFT_EAR, 12 NECK}; dự đoán skin = lớp mô hình {2 body-skin, 3 face-skin}; gt hair = {13 HAIR}; dự đoán hair = lớp {1}; gt background = {0}; dự đoán background = lớp {0}. Pixel nhãn 255 (IGNORE) bị loại khỏi mọi IoU; các nhãn khác không thuộc lớp gt vẫn giữ trong ảnh.

## Số liệu

| Chỉ số | Giá trị |
|---|---|
| skin mIoU (trung bình theo ảnh) | 0.8181 |
| hair mIoU | 0.8099 |
| background mIoU | 0.9774 |
| Tỷ lệ pixel IGNORE (255) | 0.0056% |
| Độ trễ median (ms, CPU) | 111.85 |
| Kích thước mask quan sát | [[512, 512]] |
| Số ảnh mask phải resize về kích thước gt | 0 |
| skin mIoU nhóm yếu nhất | sang = 0.8026 |
| skin_miou_ge_0_7723 | True |
| worst_group_within_0_102 | True |

## skin mIoU theo nhóm độ sáng (PROXY)

| Nhóm | n | skin mIoU |
|---|---|---|
| toi | 34 | 0.8171 |
| vua | 33 | 0.8345 |
| sang | 33 | 0.8026 |

Lưu ý: nhóm chia theo độ sáng trung bình của pixel skin gt (Rec.709 trên sRGB 8-bit, không gamma), chia ba phần bằng nhau theo thứ tự tăng dần. Đây là proxy theo độ sáng, KHÔNG phải thang tông da. Bộ dữ liệu không có nhãn tông da nên không thể đo theo tông da.

## Overlay

12 ảnh cách đều được lưu tại `spikes/out/s4/overlay/`. Mỗi ảnh gồm ba phần: render, dự đoán theo lớp (màu cố định), gt skin/hair/background (xám là pixel không tính vào gt, trắng là IGNORE).

## Quan sát bằng mắt của mô hình chính (3 trong 12 overlay: 000063, 000099, 000081)

Ảnh là mặt tổng hợp nên không có vấn đề về sự đồng ý. Chưa có ai khác xem; chủ dự án xem 12 ảnh trong `spikes/out/s4/overlay/`.

- **000063 (ngược sáng, skin 0,41):** vùng râu và kính nằm ngoài nhãn da của dữ liệu (BEARD, GLASSES không thuộc gt) nhưng model coi là da; điểm thấp chủ yếu do ánh xạ nhãn, không phải do model bỏ sót da.
- **000099 (hair 0,0):** nhân vật đội mũ len; dữ liệu gán là HEADWEAR (không thuộc gt hair), model gán mũ là tóc; IoU 0 do gt tóc rỗng và dự đoán không rỗng. Cũng giải thích vì sao có ảnh hair 0,0 hoặc 1,0 (cả hai rỗng).
- **000081 (nền 0,80):** model gán một chiếc áo khoác treo ở nền là quần áo; đây là lỗi thật của model (rò vùng nền ra lớp "quần áo"), không phải da hay tóc. Khẩu trang (FACEWEAR) được gán lớp khác, không phải da.
- Số ảnh có skin dưới 0,60 trong 100 ảnh: 000053 (0,47), 000059 (0,58), 000063 (0,41), 000074 (0,23), 000082 (0,50), 000085 (0,57). Trung bình 0,818 che các đuôi này; chỉ 000063 nằm trong bộ overlay đã xem.

## Không biết / chưa kiểm

- Chưa đo trên ảnh RAW thật của chủ dự án; chưa có file RAW theo ASM-011.
- Chưa đo trên GPU hay trình duyệt; số độ trễ chỉ là CPU.
- Không có nhãn tông da; nhóm chỉ là proxy độ sáng.
- Chưa đánh giá các họ mô hình ứng viên khác; chưa xét giấy phép đường đi cho mask AI (CR-GD0-01).
- Chưa có verdict S-4 ở file này; verdict thuộc về quyết định của chủ dự án.
