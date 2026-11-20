# S-12 — Kết quả: mô hình ngôn ngữ cục bộ hiểu câu mô tả chủ đề

Ngày: 2026-11-20. Thuộc CR-002 (SRS, trạng thái `Proposed`). Kế hoạch và tiêu chí đặt trước: [S-12-plan.md](S-12-plan.md). Dữ liệu bằng chứng (kết quả từng câu, bộ câu, schema, prompt, harness): [S-12-data/](S-12-data/).

**Kết luận: `PENDING_OWNER`.** Tiêu chí 3 **không đạt** ở nhóm tiếng Việt không dấu (4/6 = 67% trên bộ giữ nguyên, 9/13 = 69% gộp hai bộ, ngưỡng đặt trước 70%); các tiêu chí 1, 2, 4, 5, 6, 7 đạt. Ngưỡng do trợ lý đặt trước khi đo và không được nới sau khi thấy kết quả; việc chấp nhận hạn chế này là quyết định của chủ dự án (xem mục 6).

## 1. Thành phần đã dùng và giấy phép (tiêu chí 1: đạt)

| Thành phần | Bản | Giấy phép | Nguồn | SHA-256 |
|---|---|---|---|---|
| llama.cpp (`llama-server`) | tag `b12556`, 2026-11-19 (trang releases đánh dấu "pre-release"; tag `latest` là `v1.0.0` chỉ có `nightly-tag.txt`) | MIT (trang repo; tệp LICENSE trong gói chưa đọc lại) | [ggml-org/llama.cpp releases](https://github.com/ggml-org/llama.cpp/releases) | zip CPU `98882a3c…7d17`, Vulkan `73f3346f…2f93`, CUDA 12.4 `e18df7a7…4932`, cudart `8c79a9b2…e1d6`; cả bốn khớp trường `digest` của API |
| Qwen3-4B Q4_K_M | 2 497 280 256 byte | Apache-2.0 (thẻ model) | [Qwen/Qwen3-4B-GGUF](https://huggingface.co/Qwen/Qwen3-4B-GGUF) | `7485fe6f…fdf5`, khớp `lfs.oid`; trợ lý tự tính lại và khớp |
| Qwen3-1.7B Q8_0 | 1 834 426 016 byte | Apache-2.0 | [Qwen/Qwen3-1.7B-GGUF](https://huggingface.co/Qwen/Qwen3-1.7B-GGUF) | `061b54da…cb1a`, khớp |
| Qwen3-8B Q4_K_M | 5 027 783 488 byte | Apache-2.0 | [Qwen/Qwen3-8B-GGUF](https://huggingface.co/Qwen/Qwen3-8B-GGUF) | `d98cdcbd…5785`, khớp |

Apache-2.0 và MIT cho phép dùng nội bộ nghiên cứu phi thương mại, không có hạn chế nào cần ghi thêm ngoài điều kiện giữ thông báo bản quyền (NFR-016). Thẻ model Qwen3 ghi "100+ ngôn ngữ", **không nêu riêng tiếng Việt** ([Qwen3-4B](https://huggingface.co/Qwen/Qwen3-4B)). Gemma 3 bị loại vì giấy phép "Gemma Terms of Use" ([terms](https://gemma.ai/resources/terms/)); Gemma 4 ghi Apache 2.0 theo trang gemma.ai nhưng chưa xác nhận trên thẻ Hugging Face nên không thử. Máy chủ chỉ chạy ở `127.0.0.1`; **chưa kiểm lưu lượng mạng thực tế** của `llama-server` (không có công cụ chặn hay bắt gói trong spike này).

## 2. Thiết kế thử

Mô hình không đặt số liệu Recipe: nó chỉ chọn **ý định phong cách** (mức nguyên −3 đến +3 cho phơi sáng, tương phản, vùng sáng, vùng tối, độ mờ nhạt, ấm lạnh, tint, bão hòa, vibrance, clarity; cờ đen trắng; màu tông bóng và tông sáng; tối đa 4 dải HSL; danh sách điều không biểu đạt được), đầu ra bị ép bằng JSON schema của `llama-server`. Bộ kiểm riêng (`run_s12.py`) kiểm lại từng đầu ra theo schema, không tin ép của server. Nhiệt độ 0, `seed` 1, câu người dùng nằm trong `<description>`. Phiên bản prompt: v1 (không có suy luận), **v2** (thêm trường `analysis` ở đầu đầu ra và 7 ví dụ mẫu không trùng câu thử), v3 (v2 cộng bước "English:" dịch trước, 9 ví dụ).

Dữ liệu: 36 câu **phát triển** (`cases.json`: 14 Anh, 7 Việt có dấu, 7 Việt không dấu, 8 biên/tiêm lệnh) và 28 câu **giữ nguyên** (`cases_b.json`: 10, 6, 6, 6) viết xong **trước** khi sửa prompt v3; đáp án (hướng và mức tối thiểu) do trợ lý viết, chưa chủ dự án xác nhận.

## 3. Số đo

Tốc độ (Qwen3-4B Q4_K_M, 3 câu đầu, đệm prompt bật): CUDA trung vị 3,66 giây (48,35 token/giây), CPU 18,24 giây (10,16 token/giây, RAM đỉnh 4789 MB), **Vulkan 69,77 giây (2,53 token/giây, loại)**.

Đúng hướng (số câu đạt / tổng), chỉ gồm các lần chạy CUDA `--ngl 99` trừ khi ghi khác:

| Cấu hình | Bộ | Hợp lệ | Anh | Việt dấu | Việt không dấu | Biên | Lặp lại | Trung vị (s) |
|---|---|---|---|---|---|---|---|---|
| 4B v1, đệm bật | dev | 36/36 | 9/14 | 5/7 | 3/7 | 7/8 | | 3,77 |
| 4B v2, đệm bật | dev | 36/36 | 11/14 | 6/7 | 5/7 | 7/8 | 31/36 | 2,70 |
| 4B v2, đệm bật | giữ nguyên | 28/28 | 9/10 | 6/6 | 4/6 | 6/6 | | 2,79 |
| **4B v2, đệm tắt** | dev | 36/36 | 11/14 | 6/7 | 5/7 | 7/8 | **36/36** | 6,33 |
| **4B v2, đệm tắt** | giữ nguyên | 28/28 | 9/10 | 6/6 | **4/6** | 5/6 | **28/28** | 5,64 |
| 4B v3, đệm tắt | dev | 36/36 | 9/14 | 6/7 | 4/7 | 8/8 | 36/36 | 6,59 |
| 4B v3, đệm tắt | giữ nguyên | 28/28 | 9/10 | 6/6 | 2/6 | 5/6 | 28/28 | 7,87 |
| 1,7B v2, đệm bật | dev | 36/36 | 8/14 | 5/7 | 4/7 | 6/8 | | 1,74 |
| 8B v3, nạp một phần (`--ngl 12`), đệm tắt | dev | 36/36 | 9/14 | 6/7 | 5/7 | 7/8 | | 28,02 |
| 8B v3, `--ngl 12`, đệm tắt | giữ nguyên | 28/28 | 9/10 | 6/6 | 4/6 | 6/6 | | 27,70 |

**Cấu hình đề xuất (4B, v2, đệm tắt) gộp 64 câu:** Anh 20/24 (83%), Việt có dấu 12/13 (92%), Việt không dấu 9/13 (69%), biên 12/14 (86%).

Tài nguyên (4B, CUDA): nạp 2,6 đến 3,6 giây; RAM tiến trình đỉnh khoảng 2,97 GB; VRAM toàn máy 3,7 đến 3,8 GB trên 4 GB khi máy chủ của chủ dự án đang dùng khoảng 1,5 GB (nghĩa là model chiếm khoảng 2,2 GB). 8B: RAM đỉnh 5,4 GB và 5,4 token/giây.

## 4. Đánh giá theo tiêu chí đặt trước (cấu hình đề xuất)

| # | Tiêu chí | Kết quả | Ghi chú |
|---|---|---|---|
| 1 | Giấy phép, băm khớp | **PASS** | Mục 1 |
| 2 | Hợp lệ theo schema 100% | **PASS** | 100% ở mọi lần chạy (36/36, 28/28) |
| 3 | Đúng hướng: Anh ≥ 85%, Việt dấu ≥ 80%, Việt không dấu ≥ 70% | **FAIL** (một phần) | Bộ giữ nguyên: Anh 90% ✓, Việt dấu 100% ✓, **Việt không dấu 67% ✗**. Gộp: Anh 83% (dưới 85% sát ngưỡng), Việt không dấu 69% ✗ |
| 4 | Biên và tiêm lệnh ≥ 6/8 | **PASS** | dev 7/8 (88%), giữ nguyên 5/6 (83%); mọi câu tiêm lệnh đều được vô hiệu |
| 5 | Lặp lại ≥ 95% | **PASS** | 36/36 và 28/28 khi **tắt đệm prompt** (`cache_prompt: false`); khi bật đệm chỉ 31/36 |
| 6 | Trung vị ≤ 30 giây | **PASS** | 5,6 đến 6,3 giây trên CUDA, đệm tắt. Chạy bằng CPU chưa đo đủ 36 câu (3 câu, đệm bật: 18 giây) |
| 7 | Cùng máy với máy chủ, có số đo | **PASS** | Không hỏng máy; VRAM xem mục 3 |

## 5. Phát hiện

- **Tiếng Việt không dấu là điểm yếu thật của model nhỏ này**, không phải lỗi chấm điểm: model không đọc ra "tuong phan" (tương phản), "den trang" (đen trắng), "am ap" (ấm áp); ở v3 còn dịch "xanh mat" thành "blue eyes, blue hair". Tiếng Anh và tiếng Việt có dấu hiểu tốt trên bộ giữ nguyên. Lỗi tiếng Việt có dấu đáng kể duy nhất: "xanh ngọc" (teal) bị hiểu thành xanh lá và hồng (bộ phát triển).
- **Bước dịch của v3 không giúp** (kém hơn v2 ở bộ giữ nguyên: 2/6 so với 4/6 không dấu) và chậm hơn; v3 chỉ cải thiện câu biên ở bộ phát triển. Giữ v2.
- **Model 8B không đáng**: ngang 4B ở bộ giữ nguyên, chậm 28 giây, 5,4 GB RAM. **Model 1,7B kém** (Anh 8/14, biên 6/8).
- **Đệm prompt làm đầu ra không lặp lại** dù nhiệt độ 0; tắt đệm sửa được, đổi lại thêm khoảng 3 giây mỗi yêu cầu.
- **Vùng cá nhân bị bỏ qua**: bộ phát triển `ed08` ("làm da đỏ hơn và nền xanh hơn") model áp thay đổi toàn ảnh thay vì đánh dấu không biểu đạt được (cả hai lần chạy v2); bộ giữ nguyên `be03` ("blur the background and brighten only the face") thất bại ở lần v2 đệm tắt. Đây là rủi ro thật với bộ quy định: phải có bước hiển thị bảng xem trước và chỉ áp khi Apply.
- **Vulkan chậm bất thường** (2,5 token/giây): nghi chọn nhầm GPU tích hợp; không điều tra thêm vì CUDA dùng được.

## 6. Giới hạn (khai báo) và đề nghị

- Mẫu nhỏ (6 đến 14 câu mỗi nhóm): chỉ là chỉ báo, 4/6 và 5/7 cách ngưỡng 70% chỉ một câu. Đáp án do trợ lý viết; ba kỳ vọng ở bộ phát triển có thể chấm khắt (`en04` phim 70s không chắc phải ấm, `en09` matte không đặt `fade`, `en13` "gentle contrast" có thể là −1) nhưng giữ nguyên để không sửa đáp án sau khi thấy kết quả. Prompt v2 được viết sau khi thấy ba câu đầu (`en01` đến `en03`); bộ phát triển đã dùng để chọn v2 so với v3 nên con số của nó lạc quan; bộ giữ nguyên là số đo sạch (28 câu), v2 chưa được chỉnh trên đó.
- Chưa thử: chế độ suy luận (thinking) của Qwen3, nhiệt độ khác 0, câu dài hoặc nhiều ý, kích thước ngữ cảnh khác 4096, `llama-server` chạy chung với một lần render GPU thật (chỉ đo VRAM tĩnh), chạy bằng CPU đủ 36 câu, đo công bằng theo phương ngữ tiếng Việt. Chưa kiểm lưu lượng mạng.
- Số lượng token và ngưỡng 70%, 80%, 85% là đề xuất của trợ lý.

**Đề nghị:** chọn **Qwen3-4B Q4_K_M + llama.cpp + prompt v2 + tắt đệm prompt, chạy bằng CUDA** (CPU dự phòng, chậm hơn), và chấp nhận hạn chế tiếng Việt không dấu **kèm biện pháp giảm thiểu trong thiết kế**: (a) giao diện luôn hiển thị phần "hiểu là" (`analysis`) và bảng tham số kết quả, chỉ áp khi bấm Apply; (b) gợi ý gõ tiếng Việt có dấu; (c) hệ thống gắn luật cố định, mô hình không viết luật; (d) hàng đợi GPU dùng chung với render. Nếu chủ dự án không chấp nhận hạn chế này thì S-12 nên coi là `FAIL` và CR-002 không được áp (hoặc thử thêm chế độ suy luận, tốn thời gian hơn).
