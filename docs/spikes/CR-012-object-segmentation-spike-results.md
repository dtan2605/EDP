# CR-012 — Spike object-segmentation theo prompt

> Ngày: 2026-12-06  
> Trạng thái: `PASS` cho hướng kỹ thuật; runtime/checkpoint thực tế còn phải kiểm tra  
> Phạm vi: đánh giá đường kỹ thuật và giấy phép; chưa tải model, chưa chạy trên ảnh người dùng, chưa tích hợp code.

## 1. Mục tiêu spike

Xác định đường object-segmentation local có thể nhận mục tiêu từ prompt chữ, trả mask đối tượng và tích hợp qua adapter vào capability registry của CR-012.

## 2. Hiện trạng trong repo

- `edp-mask` hiện có MediaPipe Multiclass Selfie Segmentation, phục vụ các lớp người/da/tóc/quần áo theo tài liệu hiện có.
- `edp-inpaint` hiện có LaMa để lấp vùng đã chọn khi xóa vật thể; LaMa không phải model sinh mask đối tượng nên không dùng thay object-segmentation.
- Thư mục `models` hiện có `selfie_multiclass_256x256.onnx` và `lama_fp32.onnx`; chưa có checkpoint object-segmentation theo prompt chữ.
- Pipeline Rust hiện dùng `tract-onnx`; chưa có adapter SAM hoặc capability registry chung.
- Không có ảnh người dùng nào được gửi ra ngoài hoặc dùng trong spike này.

## 3. Ứng viên

### 3.1 SAM 2

- Nguồn chính thức: `https://github.com/facebookresearch/sam2`
- SAM 2 là promptable visual segmentation cho ảnh và video.
- Repo chính thức hướng dẫn cài bằng Python/PyTorch; trên Windows khuyến nghị WSL.
- Checkpoint và code được nêu là Apache-2.0; cần kiểm tra riêng các thành phần phụ trước khi phân phối.
- Luồng prompt chính thức phù hợp với điểm, hộp và visual prompt; chưa đủ bằng chứng để coi đây là đường text-to-object mask trực tiếp cho yêu cầu CR-012.
- Kết luận spike: `PENDING_OWNER`, không chọn làm đường mặc định cho prompt chữ.

### 3.2 SAM 3

- Nguồn chính thức: `https://github.com/facebookresearch/sam3`
- Repo chính thức có `set_text_prompt` và trả `masks`, `boxes`, `scores`; phù hợp trực tiếp với mục tiêu prompt chữ.
- Repo ghi model có 848M parameters và yêu cầu Python 3.12+, PyTorch 2.7+ và GPU CUDA tương thích CUDA 12.6+.
- Checkpoint cần xin quyền truy cập trên Hugging Face; chưa được tải trong môi trường dự án.
- Repo dùng SAM License riêng, không phải Apache-2.0. Điều khoản cấp quyền, phân phối, thay đổi license và trách nhiệm pháp lý phải được chủ dự án/pháp lý chốt trước khi dùng.
- Kết luận spike: ứng viên chức năng phù hợp nhất hiện được phát hiện, nhưng `PENDING_OWNER` về license, checkpoint, tài nguyên và adapter runtime.

## 4. Kết luận

SAM 3 được chủ dự án chốt làm ứng viên/adapter object-segmentation local của CR-012. Việc tích hợp vẫn phải giữ adapter độc lập và chỉ dùng checkpoint/runtime đã kiểm tra.

Đề xuất kỹ thuật để tiếp tục CR-012:

1. Dùng SAM 3 cho text prompt, chỉ trong môi trường local và tuân thủ SAM License.
2. Tách adapter object-segmentation khỏi capability registry; registry không phụ thuộc trực tiếp vào SAM 3 để có thể thay model sau này.
3. Chỉ tải checkpoint qua quyền truy cập hợp lệ và ghi nhận checksum/runtime trước khi chạy sản phẩm.
4. Nếu kiểm tra runtime không đạt, giữ capability ở trạng thái không khả dụng; không dùng SAM 2 như một thay thế chức năng tương đương nếu chưa có text-prompt adapter.

## 5. Điểm cần chốt

- Runtime local và checkpoint SAM 3 cần được kiểm tra trong Task 3; các số đo chỉ ghi sau khi chạy thật.

## 6. Bằng chứng

- SAM 2 README và license: `https://github.com/facebookresearch/sam2`
- SAM 3 README: `https://github.com/facebookresearch/sam3`
- SAM 3 license: `https://github.com/facebookresearch/sam3/blob/main/LICENSE`
- Tài liệu nội bộ: `docs/ml/mask-ai.md`, `models/MODEL.md`, `crates/edp-mask/src/lib.rs`, `crates/edp-inpaint/src/lib.rs`.

## 7. Cập nhật quyết định 2026-12-06

- Chủ dự án đã chốt dùng **SAM 3** làm đường chính của CR-012.
- Giữ capability registry và adapter contract độc lập với SAM 3 để có thể thay model trong tương lai.
- Đã xác nhận repo `facebook/sam3` có `sam3.pt`; quyền Hugging Face đã được xác thực trên máy.
- Checkpoint và inference smoke test local đã chạy; chưa coi đó là kết quả chất lượng trên ảnh người dùng.
- Chỉ dùng worker và checkpoint SAM 3 chính thức trong đường triển khai CR-012.

## 8. Trạng thái môi trường 2026-12-06

- Mã nguồn SAM 3 và môi trường Python 3.12/PyTorch CUDA đã có tại `E:\tools\sam3-src` và `E:\tools\sam3-venv`.
- Tài khoản đã được grant quyền và CLI đã đăng nhập; checkpoint đã tải thành công.
- `mask.object` đã nối vào Recipe, cache và server preview/verify; capability registry vẫn có thể báo unavailable nếu thiếu cấu hình runtime.

## 9. Kiểm tra runtime sau khi đăng nhập

- Đã tải checkpoint `sam3.pt` chính thức vào `E:\tools\sam3-checkpoints\sam3.pt` (3.450.062.241 byte).
- Đã chạy worker SAM3 trên `cuda:0` bằng ảnh tổng hợp local và prompt `red rectangle`.
- Kết quả thật của smoke test: `ok=true`, 1 mask, score `0.80859375`, bounding box `[80.3394, 49.9933, 240.7412, 200.7392]` trên ảnh tổng hợp 320×240.
- Kết quả này chỉ xác nhận đường runtime/API mask hoạt động; chưa phải đánh giá chất lượng trên ảnh người dùng.
