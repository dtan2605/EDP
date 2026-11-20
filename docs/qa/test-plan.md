# Kế hoạch kiểm thử — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp. Mọi ngưỡng ghi "Đề xuất". Bản này chưa gắn ID yêu cầu của SRS (chưa có FR/NFR được xác nhận); khi SRS xong, mỗi nhóm test dưới đây sẽ được liên kết bằng cột "Truy vết".

## 1. Phạm vi và mức kiểm thử

| Mức | Công cụ | Nội dung |
|---|---|---|
| Đơn vị | `cargo test` | Hàm thuần trong `edp-core`, `edp-analyze`, migrate Recipe, validate schema |
| Golden image (engine) | Bộ so sánh riêng + ảnh chuẩn | Render cố định → so sánh với ảnh tham chiếu theo dung sai |
| Decode RAW | `cargo test` + kho file mẫu | Mỗi model một file thật |
| Màu | Bảng màu + script đo ΔE2000 | Hiệu chuẩn, kiểm tra hồi quy |
| Xuất file | Công cụ kiểm tra định dạng + kiểm thử thủ công trên Photoshop/Affinity | Cấu trúc tệp, ICC, mở được trong phần mềm |
| API / hợp đồng | Kiểm thử dựa trên `openapi.yaml` | Mọi endpoint, mã lỗi |
| End-to-end | Playwright | Luồng tải lên → chọn chủ đề → chỉnh → xuất |
| Hiệu năng | Script đo riêng | Độ trễ, VRAM, thời gian xuất |
| Bảo mật | Quét phụ thuộc, fuzz, kiểm thử thủ công | Xem `docs/security/security-privacy.md` |
| Khả năng tiếp cận | axe + duyệt bàn phím | UI |

## 2. Kho dữ liệu kiểm thử

| Bộ | Nội dung | Ghi chú |
|---|---|---|
| RAW mẫu | Ít nhất một file thật cho mỗi model trong `raw-support-matrix.md` mức A/B | Phải có quyền dùng; ghi nguồn, giấy phép |
| Ảnh linear chuẩn | Ảnh tổng hợp (gradient, bảng màu số, dải xám) + một số ảnh thật đã decode | Dùng cho golden image, tái lập tuyệt đối |
| Bảng màu chụp | Ảnh bảng 24 patch cho từng model hiệu chuẩn | |
| Tập mask | Ảnh gán nhãn tay | `docs/ml/mask-ai.md` mục 5 |
| Recipe mẫu | Recipe thưa, đầy đủ, biên (giá trị cực), lớp cục bộ | Cho schema, migrate và render |

Ảnh người thật trong bộ test cần có sự đồng ý; không đưa ảnh khách hàng vào kho khi chưa được phép. Kho file lớn lưu ngoài git (LFS hoặc kho riêng).

## 3. Golden image

1. Với mỗi cặp (Recipe mẫu, ảnh linear chuẩn), lưu ảnh kết quả tham chiếu (dạng 16-bit) kèm phiên bản engine.
2. Test render lại và so sánh: ΔE2000 và sai khác kênh theo dung sai ở `color-pipeline.md` mục 8.
3. Chạy trên: native GPU, CPU fallback, WASM/WebGPU (trình duyệt headless có WebGPU). CPU fallback là **WARP (Microsoft Basic Render Driver, D3D12)** trên máy chủ Windows hiện có (ADR-009; adapter này đã đo ở spike S-2); lavapipe (Mesa) chỉ áp dụng nếu sau này chạy trên Linux. Cập nhật 2026-11-08 theo chủ dự án, khi lập spec GĐ1a; trước đó ghi lavapipe.
4. Thay đổi cố ý ngữ nghĩa shader phải cập nhật ảnh tham chiếu trong cùng commit, kèm giải thích; thay đổi không cố ý làm test hỏng.
5. Test tile-vs-whole: render nguyên ảnh và theo tile, kết quả phải khớp theo dung sai.

## 4. Kiểm thử màu

| Test | Tiêu chí (Đề xuất) |
|---|---|
| Hiệu chuẩn model A | ΔE2000 trung bình trên 24 patch không vượt 2 và 95% patch không vượt 4 (DEC-021). Cần bảng màu chuẩn (ASM-010) |
| Hồi quy khi nâng LibRaw | Sai khác ΔE2000 trên bộ RAW mẫu giữa hai phiên bản trong dung sai |
| Round trip không gian màu | Chuyển sRGB↔working space không mất quá dung sai |
| Bake .cube so với pipeline | ΔE2000 tối đa nhỏ hơn 1 trên lưới mẫu và ảnh thật |
| Banding | Ảnh gradient với chỉnh mạnh không xuất hiện bậc nhìn thấy sau dither |

## 5. Kiểm thử xuất file

| Test | Kiểm tra |
|---|---|
| JPEG/PNG/WebP | Mở được; kích thước, ICC đúng; kích thước tối đa WebP |
| TIFF 16-bit | 16-bit thật, ICC, nén, BigTIFF khi lớn |
| Linear DNG | Tệp hợp lệ theo bộ kiểm tra DNG; mở trong Photoshop/ACR và Affinity; so ảnh hiển thị với bản bake (S-3) |
| DNG gốc + XMP + .cube | DNG mở được và dữ liệu cảm biến không đổi; XMP đọc được trong Lightroom/ACR; các tag chuyển/xấp xỉ/bỏ qua đúng với báo cáo |
| Báo cáo xuất | Khớp thực tế từng tham số |
| Metadata | EXIF giữ nguyên, GPS xóa đúng khi chọn |

Ma trận thủ công: (phần mềm × phiên bản × định dạng) ghi rõ phiên bản thật đã thử; bất kỳ ô chưa thử phải ghi "chưa thử".

## 6. Kiểm thử API

- Sinh test từ `docs/api/openapi.yaml`: mọi endpoint, mã trạng thái, cấu trúc lỗi.
- Test hành vi: xung đột revision (409), Recipe sai schema (422), ảnh của user khác (404 hoặc 403 tùy chính sách), xóa ảnh xóa mọi dữ liệu dẫn xuất.
- Test WebSocket preview: chỉ khung `seq` mới nhất được trả; ngắt kết nối giữa chừng.

## 7. Kiểm thử hiệu năng (đo, không đoán)

| Chỉ số | Cách đo | Mục tiêu |
|---|---|---|
| Thời gian decode theo kích thước | RAW 24/45/60/100MP | Báo cáo; ngưỡng chốt sau GĐ0 |
| Render proxy mỗi lần đổi Recipe (WASM) | Trình duyệt mục tiêu, phần cứng khuyến nghị | Báo cáo; mục tiêu cảm nhận ở UX |
| Render full-res theo tile | Ảnh 100MP | Thời gian, VRAM đỉnh |
| Sinh mask | GPU và CPU | Thời gian |
| Hàng đợi | N job đồng thời | Không mất job; thời gian chờ |

Chưa đặt con số cam kết vì chưa có phần cứng mục tiêu và số đo; GĐ0 sinh ra số liệu nền.

## 8. Bảo mật và tải xấu

- Quét phụ thuộc (kiểm tra lỗ hổng và giấy phép).
- Fuzz đầu vào RAW qua `edp-raw` với giới hạn tài nguyên; xác nhận subprocess bị kill khi vượt giới hạn.
- Thử tải lên tệp không phải RAW đổi đuôi, tệp quá lớn, tệp rất nhiều tile.
- Kiểm tra quyền: người dùng không truy cập được ảnh/mask/export của người khác.

## 9. Tiêu chí vào/ra theo giai đoạn

| Giai đoạn | Tiêu chí ra |
|---|---|
| GĐ0 (spike) | Mỗi spike S-1…S-4 (mục 10) có kết quả đạt/không đạt ghi lại kèm bằng chứng |
| GĐ1 | Golden image xanh trên 3 backend; decode xanh trên bộ model ưu tiên 1; xuất JPEG/PNG/WebP/TIFF16 qua kiểm tra |
| GĐ2 | Luồng E2E tải lên → Theme → slider → xuất xanh; fallback WebSocket được test |
| GĐ3 | Mask đạt ngưỡng trên tập đánh giá; không rò da/tóc nghiêm trọng khi duyệt mắt |
| GĐ4 | Ma trận xuất RAW thủ công hoàn tất với phiên bản phần mềm thật; hiệu chuẩn màu model ưu tiên 1 đạt |
| GĐ5 | Ảnh 100MP xuất qua tile đúng; kiểm thử bảo mật và tải đạt |

## 10. Tiêu chí cho các spike GĐ0

| Spike | Câu hỏi | Đạt khi | Không đạt thì | Kết quả GĐ0 |
|---|---|---|---|---|
| S-1 | LibRaw decode được RAW mỗi hãng cần thiết? | Mỗi hãng có ít nhất một file thật decode đúng (kiểm tra mắt + metadata) | Ghi mức D cho model/định dạng; xem xét thư viện khác hoặc loại khỏi phạm vi | PASS (2026-11-08): Nikon Z 30, Sony ILCE-7M4, Canon 5D Mark II và EOS RP đều decode; chủ dự án xác nhận mắt "Ổn rồi"; chưa thử D750 và 450D (`docs/spikes/S-1-results.md`) |
| S-2 | wgpu chạy headless trên server mục tiêu và khớp WASM/WebGPU? | Ảnh render của hai backend nằm trong dung sai `color-pipeline.md` mục 8 | Điều tra khác biệt; nếu không khắc phục được, xem lại ADR-003 (quay về render server) | PASS (2026-11-08), kernel đơn giản |
| S-3 | Linear DNG mở đúng trong Affinity 3.3 (ưu tiên, DEC-030) và Photoshop/ACR (ưu tiên thấp)? | Ảnh hiển thị khớp bản bake trong dung sai, hoặc có cách nhúng profile khiến khớp | Bỏ Linear DNG; TIFF 16-bit là chế độ chính xác duy nhất | FAIL (2026-11-08, Affinity 3.3.3, thiết lập mặc định): đối chứng 0,001; DNG ΔE2000 max 16,9; `.cube` 33³ đạt (0,001 và 0,0014); tắt Tone Curve ở tab Basic thì DNG ΔE2000 mean 0,585, max 7,16 (còn 4 ô bão hòa sát biên gam màu ≥ 1), vẫn chưa đạt max < 1; nguyên nhân phần còn lại chưa xác định, DNG chưa qua trình xác thực (`docs/spikes/S-3-results.md`) |
| S-4 | Có model segmentation có giấy phép phù hợp NFR-016 (nội bộ nghiên cứu phi thương mại, từ CR-001; bản v0.9 đòi dùng thương mại được) và đạt ngưỡng sơ bộ? | Ít nhất một ứng viên rõ ràng về giấy phép và đạt ngưỡng trên mẫu nhỏ | Dùng giải pháp không-AI cho MVP (chỉ cọ) hoặc đổi nguồn model | PASS (2026-11-08, mở lại và chủ dự án chốt): 0/7 ứng viên đầu bị loại về giấy phép; MediaPipe Multiclass được chủ dự án chấp nhận (Apache 2.0 trên model card); trên 100 ảnh mặt tổng hợp FaceSynthetics skin mIoU 0,818, nhóm kém nhất 0,803, cả hai tiêu chí số đạt ngưỡng đã duyệt; CR-001 đã duyệt (v0.10), chủ dự án đã xem overlay và chốt; giới hạn: ảnh tổng hợp chưa giống RAW thật, nhóm theo độ sáng chỉ là proxy, chỉ đo CPU, ngưỡng cuối do GĐ3 chốt; rủi ro giấy phép RISK-006 và RISK-010 còn mở (`docs/spikes/S-4-mediapipe-eval.md`) |
| S-5 (bổ sung) | f16 có gây banding ở vùng tối sau chỉnh mạnh? | Không thấy bậc sau dither trong gradient thử | Chuyển f32 cho tích lũy hoặc toàn bộ | PASS (đo số, mô phỏng CPU; chưa dither, chưa kiểm tra mắt) (2026-11-08) |

Lưu ý: một số spike (S-2, S-3) cần phần cứng/phần mềm thật (GPU mục tiêu, bản Photoshop, Affinity); chưa có thông tin về những thứ này, xem câu hỏi mở trong SRS.

## 11. Báo cáo và quản lý lỗi

- Lỗi được phân loại theo nguyên nhân (sản phẩm / test / môi trường), mức nghiêm trọng, và ghi kèm bằng chứng (ảnh, log, phiên bản LibRaw/engine).
- Kết quả golden image lưu thành tệp so sánh để xem lại.
- Mỗi lần phát hành ghi phiên bản engine, LibRaw, model ONNX.
