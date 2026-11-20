# S-6: chạy MediaPipe selfie_multiclass_256x256 từ Rust (CPU)

Ngày: 2026-11-13. Số liệu thô: `docs/spikes/S-6.json`. Mã spike (mã ném đi): `spikes/s6_tflite_rust/`, `spikes/s6_prepare.py`, `spikes/s6_skin.py`, `spikes/s6_onnx_check.py`, `spikes/s6_compare.py`. Bằng chứng trung gian: `spikes/out/s6/`.

## Kết luận ngắn

- **Đường 1 (nạp `.tflite` trực tiếp bằng `tract-tflite` 0.23.10): BLOCKED.** Crate không có bộ thực thi `TRANSPOSE_CONV`. Chưa suy luận được lần nào.
- **Đường 2 (chuyển sang ONNX một lần, chạy bằng `tract-onnx` 0.23.10 trong Rust): PASS** cho S6-0, S6-1, S6-2, S6-3 trên 100 ảnh tổng hợp, CPU.
- Chuẩn hóa đầu vào đã chọn: **B = x/127,5 − 1** (dải [−1,1]). Chọn bằng số đo, không hỏi chủ dự án.
- Giới hạn lớn: chuyển đổi dùng `tf2onnx` 1.17.0 trên TensorFlow 2.22.0rc0 (bản ứng viên phát hành). Đường Rust chỉ là một bộ nạp, không thay thế việc đánh giá chất lượng mask trên RAW thật (chưa có).

## Nguồn và giấy phép

| Thành phần | Phiên bản | Giấy phép (từ metadata hoặc crate) |
|---|---|---|
| `tract-tflite` (crates.io) | 0.23.10 | MIT OR Apache-2.0 (`cargo info`). README ghi "unimplemented" |
| `tract-onnx` (crates.io) | 0.23.10 | MIT OR Apache-2.0 (`Cargo.toml`) |
| `tflite2onnx` (pip) | 0.4.1 | Apache License 2.0 (METADATA). Trường Requires-Python không hợp lệ, pip cảnh báo |
| `tf2onnx` (pip) | 1.17.0 | Apache-2.0 (METADATA) |
| `tensorflow` (pip) | 2.22.0rc0 | Apache 2.0 (METADATA) |
| `ai-edge-litert` (pip, `spikes\.venv`) | 2.3.0 | Apache Software License (classifier; có LICENSE). `pip show` để trống trường License |
| `onnxruntime-directml` (pip, `spikes\.venv`) | 1.24.4 | MIT (METADATA) |
| Model `selfie_multiclass_256x256.tflite` | sha256 `c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0` | Model card ghi Apache 2.0 (xem `S-4-candidates-addendum.md`). Không nêu dữ liệu huấn luyện; chưa kiểm dữ liệu huấn luyện |

Dữ liệu: 100 ảnh FaceSynthetics tổng hợp (`spikes/samples/masks_eval/facesynthetics_100_raw`), giấy phép R-UDA, nghiên cứu phi thương mại (xem S-4).

## Bước 0 và B1: chuẩn hóa đầu vào

Probe S-4 ghi chuẩn hóa là `unknown`. Thử hai cách trên cùng 100 ảnh (resize 512→256 bằng PIL bilinear, rồi chuẩn hóa), chạy LiteRT (ai-edge-litert 2.3.0, CPU), tính skin mIoU theo ánh xạ nhãn S-4 (`GT_SKIN=(1,2,7,8,12)`, `PRED_SKIN=(2,3)`, bỏ IGNORE 255), argmax trên lưới 256 rồi nội suy lên 512 bằng nearest (lặp mỗi ô 2×2):

| Cách | Công thức | skin mIoU (LiteRT) | Lệch so với 0,8181 |
|---|---|---|---|
| A | x/255 | 0,800150 | 0,01795 |
| **B (đã chọn)** | x/127,5 − 1 | **0,817070** | **0,00104** |

Cả hai lệch dưới 0,05 nên không dừng. B gần S-4 hơn. Kết quả chọn B được ghi vào `spikes/out/s6/input` và `spikes/out/s6/ref`.

## B2: chuyển ONNX

Venv riêng: `E:\tools\probe\s6_conv_venv` (Python 3.14, không cài vào `spikes\.venv`).

1. `tflite2onnx` 0.4.1: `tflite2onnx <model>.tflite spikes/out/s6/model.onnx`. **Thất bại**, lỗi nguyên văn:
   `NotImplementedError: Unsupported TFLite OP: 74 SUM!`
2. `tf2onnx` 1.17.0: `python -m tf2onnx.convert --tflite <model> --output spikes/out/s6/model.onnx`. Lần đầu lỗi `ModuleNotFoundError: No module named 'tensorflow'`. Sau khi `pip install tensorflow` (cài được, 2.22.0rc0), **chuyển thành công**: `Successfully converted TensorFlow model ... to ONNX`, opset 15, file 16 454 520 byte, đầu vào `input_29`, đầu ra `Identity`.

Kiểm bằng `onnxruntime` 1.24.4 (CPUExecutionProvider) trên 100 đầu vào. Bố cục: **NHWC cả đầu vào và đầu ra** (không cần chuyển trục). Ghi chú: ORT in cảnh báo "tf_half_pixel_for_nn deprecated" (chỉ là cảnh báo, không ảnh hưởng số liệu đo).

## B3: Rust (tract-onnx)

Binary `s6_run_onnx` (`spikes/s6_tflite_rust/src/bin/s6_run_onnx.rs`, `[[bin]]` thứ hai; binary `s6_tflite_rust` giữ nguyên). Đầu vào cố định `[1,256,256,3]`, `into_optimized()`, `into_runnable()`. Build release: `Finished release profile [optimized] in 6m 15s`, `CARGO_TARGET_DIR=E:\tools\probe\s6_target`, `-j 2`.

Lệnh: `s6_run_onnx.exe spikes\out\s6\model.onnx spikes\out\s6\input spikes\out\s6\rust_out`

Kết quả: nạp + tối ưu + runnable 212,9 ms; shape đầu ra `[1,256,256,6]` f32; 100 lần chạy; **độ trễ median 264,740 ms (CPU)**. Kích thước binary release: 40 170 613 byte (chưa strip).

## B4: so sánh và tiêu chí

Lệnh so sánh: `s6_compare.py spikes\out\s6\rust_out` (số liệu trong `spikes/out/s6/compare.json`).

| Mục | Số đo | Ngưỡng | Kết quả |
|---|---|---|---|
| S6-0: ONNX (ORT) so LiteRT, chênh tối đa | 8,958578e-05 | ≤ 1e-3 | **PASS** |
| S6-0: ORT argmax giống LiteRT, tối thiểu | 0,9999847 | (thông tin) | |
| S6-1: Rust (tract-onnx) nạp và chạy 100 ảnh không lỗi | 100/100 | 100/100 | **PASS** |
| S6-2: Rust so LiteRT, chênh tối đa | 8,460879e-05 (trung bình theo ảnh 3,834774e-05) | ≤ 1e-3 | **PASS** |
| S6-2: tỷ lệ pixel cùng argmax, tối thiểu | 0,9999847 (trung bình 0,9999997) | ≥ 99,9% | **PASS** |
| S6-3: skin mIoU Rust vs LiteRT, lệch | 0,8170695 vs 0,8170697 (lệch −1,2e-7) | ±0,01 | **PASS** |
| Đường 1: `tract-tflite` nạp `.tflite` | lỗi `TRANSPOSE_CONV` | (không đặt ngưỡng) | **BLOCKED** |

Thông tin (không PASS/FAIL):

- Skin mIoU: Rust 0,817070; LiteRT 0,817070; S-4 (MediaPipe Python) 0,8181. Lệch ~0,001 so với S-4 đến từ tiền xử lý (resize PIL, không phải pipeline MediaPipe); đây chỉ để đối chiếu.
- Tỷ lệ da dự đoán so với nhãn (100 ảnh): trung bình dự đoán 0,135411; trung bình nhãn 0,117481. Tương quan giữa tỷ lệ da dự đoán và nhãn: **0,702** (Rust và LiteRT giống nhau đến 1e-8). Sai số tuyệt đối trung bình: **0,0190**.
- Độ trễ CPU median (Rust, tract-onnx): 264,7 ms. LiteRT CPU không đo lại trong spike này; S-4 ghi ~112 ms (MediaPipe) và probe S-4 ghi ~200 ms (LiteRT trên ảnh gradient). Không so sánh trực tiếp.

## Khai báo giới hạn

- Ảnh là **tổng hợp** (FaceSynthetics), không phải RAW thật của chủ dự án. Không đánh giá chất lượng mask trên ảnh thật.
- Chỉ **CPU**. Không đo GPU hay trình duyệt.
- Một bộ 100 ảnh, một máy (AMD Ryzen 5 5600H). Độ trễ chỉ 1 vòng đo chạy 100 lần, không lặp lại nhiều đợt.
- **Chuỗi chuyển đổi phụ thuộc bản ứng viên:** TensorFlow 2.22.0rc0 (phát hành ứng viên, không phải bản ổn định) và tf2onnx 1.17.0 chỉ được thử một lần. Nếu đưa vào dự án cần chốt phiên bản ổn định và kiểm lại.
- Đường ONNX đổi định dạng model (TFLite → ONNX). Mọi đầu ra so sánh đều dùng cùng tensor đầu vào, nên đo được sai số số học, không đo được sai số mô hình.
- Chuẩn hóa B được chọn bằng skin mIoU trên chính 100 ảnh đánh giá (chọn trên tập đánh giá). Ngưỡng và cách chọn là đề xuất của controller, không phải tiêu chí đã duyệt.
- Ngưỡng S6-0 đến S6-3 là đề xuất của controller (brief), chưa được chủ dự án duyệt.
- Model card ghi Apache 2.0, không nêu dữ liệu huấn luyện; chưa kiểm dữ liệu huấn luyện (xem S-4-candidates-addendum).

## Việc còn mở

- Đường Rust thuần cho `.tflite` vẫn BLOCKED. Muốn đường này cần bộ thực thi TRANSPOSE_CONV (hoặc một runtime khác). Đây là quyết định của chủ dự án, không tự chọn.
- Đường ONNX cần chốt phiên bản TensorFlow và tf2onnx ổn định trước khi đưa vào pipeline.
- Chưa có RAW thật (ASM-011); chưa đánh giá tương quan skin_fraction trên ảnh RAW.
