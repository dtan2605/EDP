# Model tỷ lệ da: `selfie_multiclass_256x256.onnx`

Dùng bởi crate `edp-mask` (spec GĐ2d: `docs/superpowers/specs/2026-11-14-edp-gd2d-skin-fraction-design.md`). Chỉ chạy cục bộ, không gửi ảnh ra ngoài (NFR-011). Bảng giấy phép theo NFR-016.

| Mục | Giá trị |
|---|---|
| Tệp | `models/selfie_multiclass_256x256.onnx`, 16 454 520 byte |
| SHA-256 (ghim trong `edp_mask::MODEL_SHA256`) | `794ff87ff8288bdccf1e3469edb6575328b7c6a3d91b85d065ec9c960aed0470` |
| Nguồn gốc | MediaPipe Multiclass Selfie Segmentation, bản `float32`, `selfie_multiclass_256x256.tflite`, tải từ URL chính thức `https://storage.googleapis.com/mediapipe-models/image_segmenter/selfie_multiclass_256x256/float32/latest/selfie_multiclass_256x256.tflite` (spike S-4, `docs/spikes/S-4-mediapipe-probe.md`) |
| SHA-256 của `.tflite` | `c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0` (16 371 837 byte) |
| Chuyển đổi | `tf2onnx` 1.17.0 (`python -m tf2onnx.convert --tflite <tflite> --output <onnx>`), TensorFlow 2.22.0rc0 (**bản ứng viên**), opset 15; kiểm bằng spike S-6 (`docs/spikes/S-6-results.md`). Tái tạo: `tools/mask/convert_tflite_to_onnx.py` (venv riêng) |
| Đầu vào | `[1, 256, 256, 3]` f32 NHWC, giá trị `x/127,5 − 1` (dải −1 đến 1); chuẩn bị ảnh theo spec GĐ2d mục 3.2 |
| Đầu ra | `[1, 256, 256, 6]` f32 NHWC; lớp 0 nền, 1 tóc, 2 da thân, 3 da mặt, 4 quần áo, 5 khác. `skin_fraction` tính trên lớp 2 và 3 |
| Chạy bằng | `tract-onnx` 0.23.10 (thuần Rust, CPU), `docs/architecture/architecture.md` ADR-012 |

## Giấy phép (NFR-016, công cụ nội bộ nghiên cứu, không thương mại: CR-001, DEC-032)

| Thành phần | Giấy phép ghi trên nguồn | Điều chưa biết |
|---|---|---|
| Model MediaPipe Multiclass Selfie Segmentation | Apache 2.0 theo model card của Google (`docs/spikes/S-4-candidates-addendum.md`) | Dữ liệu huấn luyện không được nêu; chưa tìm điều khoản chung của MediaPipe áp cho tệp model; chưa có tư vấn pháp lý (RISK-006, RISK-010) |
| `tract-onnx`, `tract-tflite` (crates.io) | MIT hoặc Apache-2.0 (`cargo info`) | |
| `tf2onnx` 1.17.0, TensorFlow 2.22.0rc0 (chỉ công cụ chuyển đổi, không nằm trong sản phẩm) | Apache-2.0 (metadata gói) | TensorFlow là bản ứng viên, chỉ thử một lần |
| Dữ liệu đo (FaceSynthetics, ảnh tổng hợp) | R-UDA, nghiên cứu phi thương mại (`docs/spikes/S-4-mediapipe-eval.md`) | Chỉ dùng nội bộ cho đo; không phân phối |

## Giới hạn đã biết

- Đo trên ảnh mặt tổng hợp, mọi ảnh là chân dung; chưa đo trên RAW thật hay nhóm tông da (bộ dữ liệu không có nhãn tông da).
- Model nhầm ở một số ca (râu, kính, mũ bị coi là da hoặc tóc; áo treo coi là quần áo): `docs/spikes/S-4-mediapipe-eval.md`.
- Đổi model là đổi băm và phiên bản; mask cũ giữ `model_id` (`docs/ml/mask-ai.md` mục 6).

## Kiểm tái tạo (controller, 2026-11-14)

Chạy lại `tools/mask/convert_tflite_to_onnx.py` trong venv của S-6 cho tệp 16 454 560 byte, SHA-256 `5366a1ff987db452c63e2be4c146e041de88b2b28cb0fcff689b1e9af6cdbe28`: **khác băm đã ghim** (lệch 40 byte, chưa tra nguyên nhân). Đầu ra của hai tệp trên 10 ảnh đầu vào (onnxruntime CPU) giống nhau, chênh tối đa 0. Vì vậy `MODEL_SHA256` giữ băm của tệp đã kiểm chứng ở S-6; dựng lại không cho băm giống, chỉ cho kết quả số học giống.
