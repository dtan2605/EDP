# S-4 — Bổ sung ứng viên (MediaPipe, SAM 2)

Ngày xem: 2026-11-08 (lần tra cứu thứ hai, sau khi chủ dự án hỏi có cách nào tiếp tục hướng mask AI). Bổ sung cho [S-4-candidates.md](S-4-candidates.md), đáp lại phần "Phạm vi của FAIL" của tệp đó (các họ khác chưa xét). **Không đổi verdict của `S-4.json` (vẫn FAIL)**; chỉ chủ dự án quyết định có mở lại hay không (xem cuối tệp). Tôi không phải luật sư; đây là tóm tắt văn bản, không phải tư vấn pháp lý.

Cách thu thập: tác tử đọc web đọc các trang và trả trích dẫn; model card MediaPipe là PDF dạng ảnh nên mô hình chính tự dựng ảnh từng trang và đọc bằng mắt.

## 1. MediaPipe Multiclass Selfie Segmentation (Google)

| Mục | Nội dung | Nguồn |
|---|---|---|
| Việc | Phân tích người: lớp `background, hair, body-skin, face-skin, clothes, others (accessories)` (có lớp da) | https://developers.google.com/edge/mediapipe/solutions/vision/image_segmenter ; model card trang 1 và Appendix |
| Giấy phép model | Model card: "LICENSED UNDER Apache License, Version 2.0" (ngày model 10/05/2023, tác giả Google) | https://storage.googleapis.com/mediapipe-assets/Model%20Card%20Multiclass%20Segmentation.pdf (trang 1) |
| Giấy phép mã | "Apache License Version 2.0, January 2004" | https://github.com/google-ai-edge/mediapipe/blob/master/LICENSE |
| Dữ liệu huấn luyện | Model card chỉ nói: "Model is trained on thousands of samples with diverse identities (i.e. unique subjects), various blendshape combinations representing both common and random expressions and transformations (e.g. rotations)." **Không nêu nguồn hay điều khoản dữ liệu.** Bộ đánh giá: 918 ảnh, 1902 người | model card trang 2 và 3 |
| Đầu vào/ra | Hai cỡ: [256,256,3] (bản nhỏ) và [512,512,3] (bản lớn); đầu ra tensor xác suất [256×256×6] hoặc [512×512×6], lấy max theo lớp. Trang tài liệu chỉ có liên kết tải bản 256×256 (`selfie_multiclass_256x256.tflite`, float32) | model card trang 1; trang image_segmenter |
| Chất lượng công bố | mean IoU toàn bộ 81,10 (bản 512) và 77,23 (bản 256), tính trên tập 918 ảnh của Google; không nêu mIoU riêng cho lớp da | model card trang 3 và 4 |
| Hạn chế tự khai | "may not provide pixel perfect masks"; "not intended for ... applications that require pixel perfect masks"; chất lượng giảm khi ngược sáng, nhiễu, vật che lớn | model card trang 2 |
| Phạm vi không phù hợp | "Any form of surveillance or identity recognition is explicitly out of scope" | model card trang 2 |
| Định dạng | `.tflite` (không có ONNX chính thức; trang tài liệu không nhắc ONNX) | trang image_segmenter |
| Điều khoản riêng cho tệp model | Trang tài liệu Image Segmenter không có câu nào về giấy phép tệp model | đọc toàn trang |

Nhận định (của người tổng hợp, không phải nguồn): đây là ứng viên duy nhất trong tất cả đã xét mà **giấy phép model nêu rõ Apache 2.0 do chính tác giả ghi**, có lớp da và tóc, và không có điều khoản dữ liệu hạn chế nào được nêu. Điểm chưa rõ còn lại: nguồn và quyền của dữ liệu huấn luyện không được nêu (khác SAM, nơi điều khoản dữ liệu nêu rõ là "research"). Hạn chế kỹ thuật chính: độ phân giải 256 (512 chưa thấy tệp tải chính thức), tự khai không "pixel perfect" nên cần tinh chỉnh biên (guided filter, `mask-ai.md` mục 4 hàng 3) với ảnh RAW hàng chục megapixel. Chưa có phép đo nào trên ảnh của dự án.

## 2. SAM 2 (Meta)

| Mục | Nội dung | Nguồn |
|---|---|---|
| Giấy phép checkpoint, mã demo và mã huấn luyện | "The SAM 2 model checkpoints, SAM 2 demo code (front-end and back-end), and SAM 2 training code are licensed under Apache 2.0" | https://github.com/facebookresearch/sam2 (README, License) |
| Mã đánh giá | "The evaluation code is licensed under the BSD 3 license." | https://github.com/facebookresearch/sam2/blob/main/sav_dataset/README.md |
| Dữ liệu SA-V | "The videos and annotations in SA-V Dataset are released under CC BY 4.0." | cùng tệp |
| Backbone Hiera | Mã Apache 2.0; "the model weights are licensed under the Creative Commons Attribution-NonCommercial 4.0 International License". Bài báo SAM 2 ghi bộ mã hóa ảnh "is initialized from MAE pre-trained Hiera" (qua bản tóm tắt, chưa phải nguyên văn). Không trang nào đọc được nói trọng số Hiera CC BY-NC có ràng buộc checkpoint SAM 2 hay không | https://github.com/facebookresearch/hiera ; https://raw.githubusercontent.com/facebookresearch/hiera/main/LICENSE.models ; https://arxiv.org/abs/2408.00714 |
| SA-1B | Trang SA-1B vẫn ghi "Research purposes only", giấy phép "Limited; see full license language for use". Bài báo (qua bản tóm tắt) nói model công bố được huấn luyện có dùng SA-1B | https://ai.meta.com/datasets/segment-anything/ ; arXiv 2408.00714 (Appendix D.2) |
| ONNX | README, RELEASE_NOTES.md và training/README.md không nhắc ONNX; chưa kiểm INSTALL.md, `tools/`, issue | repo sam2 |

Nhận định: SAM 2 không làm rõ hơn SAM 1; hai điểm mờ nguyên vẹn (SA-1B "research" trong dữ liệu huấn luyện, trọng số Hiera CC BY-NC làm khởi tạo). Cần nhắc prompt bằng điểm hoặc hộp như SAM 1, nên không phải "chọn vùng Da" tự động.

## 3. Chưa đọc được hoặc chưa kiểm

- Phụ lục "Model card" của bài báo SAM 2 (Appendix H.1) chưa đọc.
- Tệp `LICENSE_cctorch` của SAM 2 chưa mở.
- Với MediaPipe: chưa tìm văn bản của Google về nguồn dữ liệu huấn luyện; chưa tìm trang điều khoản chung của MediaPipe áp cho tệp model; chưa kiểm cách chuyển `.tflite` sang ONNX hay cách chạy tflite/LiteRT trên Windows với RTX 3050.
- Các họ khác (SAM 3 nếu có, các model phân đoạn khác) chưa xét.

## 4. Việc cần chủ dự án quyết định

Theo `mask-ai.md` mục 4 bước 3 và NFR-016 ("Không có thành phần giấy phép chỉ cho phi thương mại hoặc không rõ"), có hai cách đọc cho MediaPipe và việc chọn là của chủ dự án, không phải của trợ lý:
1. Chấp nhận giấy phép Apache 2.0 ghi trên model card của Google là đủ cho NFR-016, rồi mở lại S-4 với MediaPipe là ứng viên thứ 8 (cần bộ `spikes/samples/masks_eval/`).
2. Giữ chuẩn nghiêm hơn đã dùng cho 7 ứng viên cũ ("dữ liệu huấn luyện không nêu" cũng bị loại) và xin xác nhận bằng văn bản từ Google hoặc tư vấn pháp lý.

Mọi thay đổi FR-018, FR-021, UC-006 vẫn qua Change Request (CR-GD0-01); tệp này chỉ là bằng chứng.

## 4b. Thăm dò chạy cục bộ (2026-11-08)

Chi tiết và số đo: [S-4-mediapipe-probe.md](S-4-mediapipe-probe.md), [S-4-mediapipe-probe.json](S-4-mediapipe-probe.json). Tóm tắt: tệp `.tflite` chính thức tải được (16 371 837 byte, SHA-256 `c6748b12…507e0e0`, đã kiểm lại độc lập), chạy được bằng `ai-edge-litert` 2.3.0 trên Python 3.14.7; đầu vào `[1,256,256,3]` float32, đầu ra `[1,256,256,6]` float32; CPU khoảng 200 ms mỗi lần trên ảnh tổng hợp. Cách chuẩn hóa đầu vào vẫn là `unknown`; chưa đo chất lượng mask, chưa chạy trên GPU.

## 4c. Tìm bộ ảnh đánh giá có sẵn (2026-11-08, theo yêu cầu của chủ dự án)

Kết quả tra cứu (WebSearch, nguồn thứ cấp, chưa đọc trang chính thức của từng bộ): không tìm được bộ ảnh chân dung kèm mask da/tóc nào **rõ ràng cho phép thương mại**.

- Microsoft FaceSynthetics (100 000 mặt tổng hợp, có lớp da và tóc): các nguồn ghi "non-commercial research"; văn bản `LICENSE.txt` chưa đọc được. https://github.com/microsoft/FaceSynthetics
- CelebAMask-HQ, LaPa: phi thương mại (theo tổng hợp trong https://arxiv.org/pdf/2211.08030).
- EasyPortrait (40 000 ảnh trong nhà, 9 lớp): các nguồn ghi giấy phép **mâu thuẫn** (CC BY-SA 4.0 trong https://arxiv.org/html/2304.13509v3; CC BY-NC-ND 4.0 ở bản khác); chưa kiểm repo chính thức; chỉ ảnh trong nhà.
- Roboflow Universe: bộ nhỏ, giấy phép từng bộ cần kiểm riêng; nguồn ảnh không rõ sự đồng ý của người trong ảnh.

Theo `mask-ai.md` mục 5, ảnh đánh giá phải có sự đồng ý của người trong ảnh và do dự án tự xây; theo NFR-016, thành phần giấy phép phi thương mại hoặc không rõ bị loại. Vì vậy trợ lý **không tải và không dùng** các bộ trên. Bộ ảnh đánh giá cần do chủ dự án cung cấp (ảnh của nhân viên hoặc người mẫu đã đồng ý).

## 4d. Ngưỡng mIoU: đề xuất, chờ chủ dự án duyệt

Tài liệu của dự án chưa có con số nào. Đề xuất sau là của trợ lý, dựa vào duy nhất nguồn đã đọc (model card Google, trang 3 và 4), **chưa phải yêu cầu**:

- mIoU lớp da (hợp `face-skin` và `body-skin`) trên bộ ảnh của dự án **không thấp hơn 77,23** (mean IoU Google công bố cho bản 256×256; bản 512 là 81,10).
- Nhóm kém nhất theo màu da hoặc điều kiện sáng (ví dụ ngược sáng) lệch xuống tối đa **một độ lệch chuẩn** (Google dùng 10,2 làm độ lệch chuẩn, theo tiêu chí công bằng của chính họ ở trang 3).
- Kèm kiểm tra mắt "không rò da/tóc nghiêm trọng" (`test-plan.md`, GĐ3).

Giới hạn của đề xuất: số của Google đo trên bộ 918 ảnh của họ, không tách theo lớp, nên chỉ là mốc tham chiếu, không so sánh trực tiếp được; ngưỡng cuối cùng cho GĐ3 do chủ dự án chốt.

**Chủ dự án đã đồng ý với đề xuất này (2026-11-08, qua hội thoại)** làm ngưỡng sơ bộ cho S-4. Chưa ghi vào SRS.

## 4e. Quyết định về dữ liệu đánh giá (2026-11-08)

Chủ dự án quyết định dùng FaceSynthetics và Roboflow làm dữ liệu đánh giá, với lý do: dự án chỉ để chủ dự án dùng nội bộ để chỉnh ảnh, không đưa ra bên khác, mục đích nghiên cứu.

Điều khoản đã đọc (tác tử đọc web, trích từ https://raw.githubusercontent.com/microsoft/FaceSynthetics/main/LICENSE.txt, "Research Use of Data Agreement v1.0"):
- "You agree that you will use the Data solely for Computational Use for non-commercial research." Cùng mục có phần cho phép: "non-commercial research undertaken by or funded via a commercial entity".
- "you may not use the Data or any Results in any commercial offering" (đoạn đầy đủ gồm cả "including as part of a product or service (or to improve any product or service)"; câu trích bị cắt ở đây).
- Mục 5.5: "Artificial intelligence models trained on Data" ... "are Results."
- Không có chữ "internal" trong văn bản giấy phép.
- Mẫu 100 ảnh nặng 34 MB, là ảnh khuôn mặt tổng hợp 512×512 (không phải người thật), nhãn gồm SKIN, HAIR, NECK, BACKGROUND và IGNORE.

**Điểm chưa giải quyết (không phải kết luận pháp lý):** NFR-016 (baseline) và BRD mô tả công cụ dùng trong hoạt động kinh doanh của doanh nghiệp, còn quyết định này mô tả mục đích nghiên cứu. Dùng số đo từ bộ dữ liệu này để chọn model đưa vào công cụ kinh doanh có thể thuộc vế "to improve any product or service" của giấy phép. Việc đó do chủ dự án (hoặc tư vấn pháp lý) đánh giá; kết quả đo ở đây được ghi kèm cảnh báo này.

Roboflow: cả hai trang (`hair-face/hair-face`, `inferenz/facial-hair`) trả HTTP 403 cho công cụ đọc web, nên giấy phép, số ảnh, nhãn và nguồn ảnh chưa kiểm được; chưa tải bộ nào. Nhãn "Hair+Face" (theo kết quả tìm kiếm) là mặt và tóc, không có da cơ thể.

## 5. Quyết định của chủ dự án (2026-11-08)

Chủ dự án chọn **cách (a)**: chấp nhận giấy phép Apache 2.0 ghi trên model card của Google cho MediaPipe Multiclass Selfie Segmentation, và mở lại S-4 với MediaPipe là ứng viên thứ 8.

- Đây là quyết định đọc NFR-016 cho ứng viên này, nhận được qua hội thoại. Nó **chưa** được ghi thành `DEC-` trong SRS (baseline v0.9 không sửa trực tiếp); ghi vào SRS qua Change Request ở Phase 6 cùng CR-GD0-01.
- Rủi ro đã nêu và được chấp nhận: nguồn và quyền của dữ liệu huấn luyện không được Google nêu.
- Verdict `S-4.json` vẫn FAIL cho đến khi có phép đo trên bộ ảnh đánh giá. Chưa có ngưỡng mIoU nào trong tài liệu (`test-plan.md` mục 10 chỉ ghi "đạt ngưỡng sơ bộ"; `mask-ai.md` mục 5 để số ảnh cụ thể cho GĐ3), nên ngưỡng phải do chủ dự án đặt, không do trợ lý điền.
