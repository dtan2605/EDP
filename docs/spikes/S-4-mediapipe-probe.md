# S-4 — Probe MediaPipe Multiclass Selfie Segmentation (bằng LiteRT, CPU)

Ngày chạy: 2026-11-08. Dữ liệu thô: `docs/spikes/S-4-mediapipe-probe.json`. Mã probe: `spikes/s4_mask_model/probe_mediapipe.py` (mã ném đi).

## Mục tiêu

Xác định bằng dữ kiện: mô hình chính thức `selfie_multiclass_256x256.tflite` có chạy được cục bộ trên máy này không, và ghi lại những gì chính file mô hình khai báo về I/O. Giá trị không đọc được từ file mô hình được ghi là `unknown`.

## Đã chạy

1. `pip install ai-edge-litert` vào venv `spikes\.venv` (Python 3.14.7). Thành công, phiên bản `ai-edge-litert==2.3.0`. Chưa thử `mediapipe` vì bước đầu đã thành công. Các gói phụ thuộc được kéo theo (`backports.strenum`, `ml_dtypes`, `tqdm`) không phải gói top-level nên không thêm vào `spikes/requirements.txt`.
2. Tải mô hình từ URL chính thức (`https://storage.googleapis.com/mediapipe-models/image_segmenter/selfie_multiclass_256x256/float32/latest/selfie_multiclass_256x256.tflite`) vào `spikes/s4_mask_model/models/`.
3. Chạy `probe_mediapipe.py`: nạp mô hình bằng LiteRT Interpreter (CPU, XNNPACK delegate), đọc tensor I/O, đọc metadata zip đính kèm, chạy 1 lần khởi động và 20 lần đo thời gian trên ảnh tổng hợp.
4. Test `spikes/tests/test_probe_mediapipe.py` kiểm tra JSON tồn tại, đủ khóa, và sha256 đúng 64 ký tự hex. Chạy `python -m pytest -q` trong `spikes`: **44 passed**.

## Số liệu

| Mục | Giá trị (đo được) |
|---|---|
| Kích thước file | 16 371 837 bytes |
| SHA-256 | `c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0` |
| Input | tên `input_29`, shape `[1, 256, 256, 3]`, dtype float32, không lượng tử hóa |
| Output | tên `Identity`, shape `[1, 256, 256, 6]`, dtype float32, không lượng tử hóa |
| Số kênh output quan sát được | 6 (khớp kỳ vọng) |
| Độ trễ CPU, median 20 lần (sau 1 lần khởi động) | 199.977 ms |
| Runtime | ai-edge-litert 2.3.0, Python 3.14.7 |

## Metadata

- Có zip đính kèm, chỉ chứa một file: `labels.txt` với nội dung `background, hair, body-skin, face-skin, clothes, others` (mỗi dòng một nhãn).
- File cũng chứa chuỗi `TFLITE_METADATA`, nghĩa là có metadata dạng flatbuffer, nhưng probe này **không giải mã** phần đó.
- **Không tìm thấy** thông tin normalization (mean/std) hay cách tiền xử lý nào trong phần đọc được. Vì vậy: `unknown`.
- Ngưỡng hay hệ số nào khác của mô hình: `unknown`.

## Những điều `unknown`

- Cách chuẩn hóa đầu vào đúng (mean/std, dải [0,1] hay [-1,1]): `unknown`. Probe dùng [0,1] **chỉ** làm placeholder để đo thời gian chạy; đầu ra từ lần chạy đó không có ý nghĩa.
- Ý nghĩa đúng của các kênh output theo thứ tự: chỉ có tên nhãn từ `labels.txt`; thứ tự kênh khớp với nhãn đó là giả định chưa kiểm chứng.
- Chất lượng mask trên ảnh RAW thật: `unknown`. Chưa chạy trên ảnh thật (đúng ràng buộc của spike này).

## Giới hạn của số đo

- Độ trễ là **CPU** trên **ảnh tổng hợp** (gradient 1024x768 RGB, thu nhỏ về 256x256). Đây **không phải** số đo chất lượng mask, và **không** phải số đo trên GPU.
- Chỉ 20 lần đo, một máy (AMD Ryzen 5 5600H). Không đại diện cho mọi điều kiện.

## Kết luận có bằng chứng

- Mô hình tải được, sha256 ghi lại, chạy được bằng LiteRT trên CPU với Python 3.14.7, output đúng 6 kênh như kỳ vọng.
- Độ trễ CPU ~200 ms cho một lần suy luận trên ảnh tổng hợp (chưa đánh giá chất lượng).
- Chưa đủ để kết luận về chất lượng mask hoặc tiền xử lý đúng; các mục `unknown` ở trên vẫn mở.
