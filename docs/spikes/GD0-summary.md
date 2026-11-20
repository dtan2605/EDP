# Tổng hợp GĐ0

Ngày tổng hợp: 2026-11-08. Nguồn duy nhất của mọi con số: các tệp trong `docs/spikes/` (`S-n.json`; tệp kết quả hiện có chỉ là `S-2-results.md`, `S-2-native-results.md`, `S-5-results.md`, `S-2-native.json`; S-1, S-3, S-4 chưa có tệp kết quả: S-4 có `S-4-candidates.md`, S-3 có `S-3-protocol.md`; và `00-environment.md`) và bản ghi thăm dò `00-amd-vulkan-oom-probe.md` (thăm dò ngoài plan, không phải spike). Máy chạy: AMD Ryzen 5 5600H, NVIDIA RTX 3050 Laptop 4 GB (driver 610.60) và AMD Radeon tích hợp, Windows 11; Chrome 156.0.8078.80, Edge 157.0.4341.42 (`00-environment.md`).

**Cập nhật cùng ngày (sau khi chủ dự án bổ sung đầu vào):** các dòng S-1 BLOCKED và S-3 PENDING_OWNER bên dưới là trạng thái lúc tổng hợp ban đầu.
- **S-1 nay PASS:** 4 file thật (Nikon Z 30, Sony ILCE-7M4, Canon EOS 5D Mark II, Canon EOS RP) decode được, chủ dự án xác nhận mắt "Ổn rồi" (`S-1.json`, `S-1-results.md`). Chưa thử D750 và 450D. `raw-support-matrix.md` đã cập nhật mức B cho 4 model.
- **S-3 nay FAIL:** Affinity 3.3.3, thiết lập mặc định. Đối chứng 0,001; DNG ΔE2000 max 16,9 (A và B giống hệt nhau từng pixel); `.cube` 33³ đạt (0,001 và 0,0014). Lần thử thứ hai, tắt "Tone Curve" ở tab Basic: DNG ΔE2000 mean 11,6 giảm còn 0,585 và max 16,9 giảm còn 7,16; xám và màu trung gian khớp, còn 4 ô bão hòa sát biên gam màu ≥ 1 (nguyên nhân chưa xác định); verdict giữ FAIL vì max chưa dưới 1. DNG chưa qua trình xác thực (`S-3-results.md`).
- **S-4 nay PASS (chủ dự án chốt, có giới hạn):** mở lại với MediaPipe Multiclass 256×256 (`S-4-candidates-addendum.md`, `S-4-mediapipe-probe.md`, `S-4-mediapipe-eval.md`); đạt ngưỡng sơ bộ đã duyệt trên 100 ảnh mặt tổng hợp FaceSynthetics (skin mIoU 0,818; nhóm kém nhất 0,803), chủ dự án đã xem overlay. Giới hạn: ảnh tổng hợp chưa giống RAW thật, nhóm theo độ sáng chỉ là proxy, ánh xạ nhãn là giả định, chỉ đo CPU, 6/100 ảnh có skin dưới 0,60; ngưỡng cuối do GĐ3 chốt; RISK-006 và RISK-010 còn mở.
- **CR-001 (từ đề xuất 03) đã duyệt và thành baseline v0.10 APPROVED** (DEC-032, DEC-033). Đề xuất thay đổi số 01 (FR-018, FR-021, UC-006) vẫn chưa quyết định.
- Tiêu chí ra GĐ0 ở `test-plan.md` mục 10 (S-1…S-4 có kết quả kèm bằng chứng) về chữ nghĩa đã đạt: S-1 PASS, S-2 PASS, S-3 FAIL (nguyên nhân chưa xác định, có giả thuyết Tone Curve mặc định trong `S-3-results.md`), S-4 PASS, S-5 PASS. Việc tuyên bố đóng GĐ0 thuộc chủ dự án.

**GĐ0 ĐÃ ĐÓNG (chủ dự án xác nhận "Có", 2026-11-08).** Tiêu chí ra ở `test-plan.md` mục 10 ("mỗi spike S-1…S-4 có kết quả đạt/không đạt kèm bằng chứng") đã đạt: S-1 PASS, S-2 PASS, S-3 FAIL (kèm bằng chứng và hướng khắc phục một phần: tắt Tone Curve), S-4 PASS, S-5 PASS. Đóng GĐ0 không có nghĩa các giới hạn đã được giải quyết: xem mục "Chưa kiểm chứng ở GĐ0" bên dưới, chuyển thành việc của các giai đoạn sau. (Đoạn ngay dưới đây là nội dung gốc lúc tổng hợp, khi GĐ0 còn mở.)

~~Nội dung gốc: GĐ0 vẫn chưa đóng vì S-1 đang BLOCKED và S-3 đang PENDING_OWNER.~~

## Kết quả các spike

| Spike | Kết quả | Ngày | Bằng chứng |
|---|---|---|---|
| S-1 | BLOCKED | 2026-11-08 | (chưa có; `S-1.json` ghi lý do: thiếu `spikes/samples/manifest.csv`, cần file RAW thật của chủ dự án, ASM-011) |
| S-2 | PASS | 2026-11-08 | docs/spikes/S-2-results.md, docs/spikes/S-2-native-results.md |
| S-3 | PENDING_OWNER | 2026-11-08 | docs/spikes/S-3-protocol.md |
| S-4 | FAIL | 2026-11-08 | docs/spikes/S-4-candidates.md |
| S-5 | PASS | 2026-11-08 | docs/spikes/S-5-results.md |

Tóm tắt từng spike:

- **S-1 (RAW):** BLOCKED, không phải FAIL. Chưa có file RAW nào để decode nên chưa kết luận gì về LibRaw. Không sửa `raw-support-matrix.md`.
- **S-2 (wgpu native và WebGPU):** PASS với kernel thử đơn giản (nhân hệ số, kẹp, hàm truyền sRGB trên float32).
  - Chrome 156 và Edge 157 (WebGPU, adapter nvidia/ampere) so với native NVIDIA Vulkan: sai khác 8-bit tối đa 0, ΔE2000 tối đa 2.5e-05 (dung sai: nhỏ hơn 1 và 1 bậc).
  - Native giữa 5 adapter, so với NVIDIA Vulkan: NVIDIA D3D12 giống hệt (ΔE2000 0, 8-bit 0); AMD Vulkan, AMD D3D12 và Microsoft Basic Render Driver lệch tối đa 1 bậc 8-bit, ΔE2000 tối đa lần lượt 4.0e-05, 4.0e-05 và 4.2e-05. Cả 5 đều trong dung sai.
- **S-3 (Linear DNG, LUT trong Affinity 3.3):** PENDING_OWNER. Đã sinh 5 tệp thử và quy trình `S-3-protocol.md`; chỉ chủ dự án chạy được Affinity. Chưa có kết quả.
- **S-4 (model mask):** FAIL theo quy tắc "không rõ giấy phép thì coi là không dùng được" (mask-ai.md mục 4, NFR-016). Đã kiểm tra 7 ứng viên, còn lại 0 (`S-4.json`). Chưa đo mIoU vì thiếu bộ mẫu `spikes/samples/masks_eval`. Chi tiết và trích dẫn nguồn giấy phép: `S-4-candidates.md`.
- **S-5 (f16 ở vùng tối):** PASS. Sai khác 8-bit tối đa giữa f32 và f16 mô phỏng là 1 bậc ở cả hai biến thể (plus3ev: 1; plus6ev: 1), bằng ngưỡng 1 bậc.

## Số đo nền cho Q-009 (chỉ dữ liệu đầu vào, chưa phải chỉ tiêu)

| Số đo | Giá trị | Nguồn |
|---|---|---|
| Thời gian đọc RAW trung vị mỗi megapixel | chưa đo (spike BLOCKED) | S-1 |
| Thời gian kernel thử 26 MP × 3 kênh float32 trên NVIDIA RTX 3050 Vulkan (gồm ghi 312 MB lên GPU và đọc lại; suy ra: 26 MP × 3 kênh × 4 byte) | trung vị 357.44 ms (5 lần: 455.56, 357.44, 369.04, 341.75, 321.69 ms) | S-2 (`S-2-native.json`) |
| Như trên, NVIDIA RTX 3050 D3D12 | trung vị 493.76 ms (5 lần: 613.21, 561.55, 493.76, 426.86, 430.17 ms) | S-2 (`S-2-native.json`) |
| Độ trễ sinh mask trung vị | chưa đo (spike FAIL, không chạy suy luận) | S-4 |
| VRAM tăng khi chạy model mask | chưa đo (spike FAIL, không chạy suy luận) | S-4 |

Hạn chế của các số trên: kernel thử chỉ có nhân, kẹp và hàm truyền sRGB (không có HSL, đường cong, LUT); thời gian gồm chuyển dữ liệu host-GPU nên không phải thời gian tính thuần; dao động giữa các lần khá lớn (Vulkan 321.69 đến 455.56 ms, D3D12 426.86 đến 613.21 ms). Chưa có số nào về render theo tile, xem trước khi kéo thanh, hay xuất ảnh.

## Ảnh hưởng đến quyết định đã duyệt

Theo hệ quả đã ghi trong `test-plan.md` mục 10, cho từng spike không PASS:

- **S-4 FAIL (đã xảy ra):** theo `test-plan.md` mục 10, hệ quả là chỉ cọ hoặc đổi nguồn model; chủ dự án chọn qua CR-GD0-01. FAIL này chỉ bao phủ 7 ứng viên đã kiểm tra (các họ model nêu ở `mask-ai.md` mục 4); các họ khác (ví dụ phiên bản SAM mới hơn, bộ phân đoạn của MediaPipe) chưa được xem xét, nên không kết luận giấy phép của chúng rõ hay không rõ. Ảnh hưởng FR-018 (Tạo vùng tự động), FR-021 (Diễn giải lệnh câu chữ, ví dụ AC-FR-021-01 cần lớp da) và UC-006 (Chỉnh vùng da, nền, chủ thể). Đường mở lại: SAM là ứng viên gần đạt nhất (mã và trọng số Apache 2.0; điểm mờ duy nhất là dữ liệu SA-1B ghi "Research purposes only" và văn bản "SA-1B Dataset Research License" chưa đọc được); S-4 chỉ chuyển lại khỏi FAIL nếu có xác nhận bằng văn bản của Meta hoặc tư vấn pháp lý rằng trọng số SAM không bị ràng buộc bởi giấy phép dữ liệu, và vẫn cần đo mIoU trên bộ mẫu của chủ dự án. SAM cần điểm hoặc hộp nhắc, không tự động tách chủ thể, và chỉ bộ giải mã có ONNX chính thức (`S-4-candidates.md`).
- **S-1 BLOCKED (chưa phải FAIL):** chưa có hệ quả. Hệ quả khi FAIL sẽ là model/định dạng bị loại khỏi phạm vi (ảnh hưởng FR-008). Trong khi chưa có mẫu, AC-FR-008-01 (file RAW thật của từng model) chưa kiểm chứng được.
- **S-3 PENDING_OWNER (chưa phải FAIL):** chưa có hệ quả. Hệ quả khi FAIL sẽ là bỏ FR-028 (Linear DNG), TIFF 16-bit là chế độ chính xác duy nhất. FR-028 đã được viết có điều kiện ("nếu giai đoạn 0 xác nhận phần mềm đích mở đúng").
- **S-2 và S-5 PASS:** không phát sinh hệ quả bất lợi; ADR-003, ADR-005 và ADR-009 đã ghi kiểm chứng kèm giới hạn (xem mục "Tài liệu kỹ thuật đã cập nhật").

## Đề xuất Change Request (chưa tạo; chờ chủ dự án quyết định)

Chỉ là đề xuất bằng văn bản. Không có CR nào được tạo trong SRS; baseline `docs/brd`, `docs/srs`, `docs/diagrams` (v0.9 APPROVED) không bị sửa.

### CR-GD0-01 (đề xuất): FR-018, FR-021, UC-006 sau khi S-4 FAIL

- **Yêu cầu bị ảnh hưởng:** FR-018 (mask tự động cho da, nền, chủ thể; AC-FR-018-01 lớp phủ vùng da), UC-006 (luồng chính bước 2 "Hệ thống tạo mặt nạ"), FR-021 (câu lệnh theo vùng như "da đỏ quá" dựa vào lớp da), và liên quan GOAL-003.
- **Lý do và bằng chứng:** `S-4.json`: 7 ứng viên đã kiểm tra, 0 còn lại. RMBG-1.4, RMBG-2.0, jonathandinu/face-parsing, mattmdjaga/segformer_b2_clothes bị loại vì giấy phép phi thương mại; U²-Net, MODNet bị loại vì giấy phép trọng số hoặc dữ liệu huấn luyện không rõ; SAM bị loại tạm vì điều khoản dữ liệu huấn luyện không rõ (`S-4-candidates.md`).
- **Phương án:**
  1. MVP không dùng AI: FR-018 và UC-006 chỉ còn cọ (thêm, bớt, làm mờ biên); FR-021 chỉ áp dụng cho toàn ảnh hoặc vùng do cọ vẽ, AC-FR-021-01 cần viết lại. Không phụ thuộc bên thứ ba.
  2. Giữ FR-018 và chờ xác nhận về SAM: xin xác nhận bằng văn bản của Meta hoặc tư vấn pháp lý về SA-1B; nếu được thì mở lại S-4 với bộ mẫu của chủ dự án. Lưu ý SAM cần điểm hoặc hộp nhắc nên AC-FR-018-01 ("chọn vùng Da") phải đổi thao tác, và chưa có đo chất lượng hay VRAM.
  3. Đổi nguồn model: ký thỏa thuận thương mại với BRIA (thẻ RMBG-1.4 và RMBG-2.0 ghi "Commercial use is subject to a commercial agreement with BRIA"; `S-4-candidates.md` ghi việc của hai model này là "Tách nền"; nhận định của người tổng hợp, chưa kiểm chứng: không thấy lớp da nào được nêu), hoặc model huấn luyện trên dữ liệu có bản quyền rõ ràng (chưa tra cứu ở GĐ0).
- **Phạm vi của kết luận FAIL:** chỉ 7 ứng viên đã kiểm tra (các họ nêu ở `mask-ai.md` mục 4). Các họ khác, ví dụ phiên bản SAM mới hơn hoặc bộ phân đoạn của MediaPipe, chưa được xem xét ở GĐ0; không khẳng định giấy phép của chúng rõ hay không rõ.
- **Việc chủ dự án quyết định:** chọn phương án, hoặc yêu cầu tra cứu tiếp.
- **Quyết định (2026-11-08):** chủ dự án giao trợ lý chọn "phương án phù hợp nhất". Lựa chọn của trợ lý: **không cần Change Request, đề xuất này được rút lại.** Lý do (đã kiểm chứng trong SRS v0.10): FR-018, FR-021 và UC-006 không gắn với model nào; AC-FR-018-02 đã quy định "ảnh không có người, chọn Da hoặc Chủ thể thì báo không tìm thấy và gợi ý dùng cọ", khớp với MediaPipe Multiclass (chỉ tách người: nền, tóc, da mặt, da thân, quần áo, phụ kiện); AC-FR-021-01 ("da đỏ quá" trên lớp da) làm được với lớp da của MediaPipe. S-4 PASS và CR-001 đã mở lại ứng viên. Đề xuất này chưa từng được tạo trong SRS nên không có Status CR cần đổi.
- **Khoảng trống còn lại (không phải thay đổi yêu cầu):** MediaPipe không tách "chủ thể" không phải người (ảnh sản phẩm, phụ kiện; Q-004 nêu chủ đề cho "studio sản phẩm thời trang/accessories"). Hiện chỉ có đường cọ theo AC-FR-018-02. Nếu cần tách chủ thể không phải người tự động, đánh giá thêm ứng viên (ví dụ RMBG-2.0, SAM, nay không còn bị loại vì phi thương mại theo CR-001) ở GĐ3; chưa làm. `S-4` không bao phủ trường hợp này.

### CR-GD0-03 (đề xuất, 2026-11-08): đổi tuyên bố mục đích sử dụng sang "nội bộ nghiên cứu, không thương mại"

- **Requested by:** Chủ dự án (chủ doanh nghiệp, IT), qua hội thoại 2026-11-08: "không dùng mục đích thương mại, chỉ dùng nội bộ nghiên cứu"; lý do nêu trước đó: dự án chỉ để chủ dự án dùng chỉnh ảnh nội bộ, không đưa ra bên khác. **Chưa ai đánh giá pháp lý** (trợ lý không phải luật sư).
- **Điều baseline đang ghi (ngược với yêu cầu mới):** BRD mục ràng buộc (dòng 137): "Dùng nội bộ trong một doanh nghiệp vẫn có thể bị coi là mục đích thương mại với giấy phép chỉ cho phi thương mại (SRC-003, SRC-005)"; RISK-006; Q-012 (trả lời "Dùng nội bộ (DEC-006)" kèm lưu ý trên); NFR-016 (Statement: "...phải có giấy phép cho phép dùng trong hoạt động kinh doanh của doanh nghiệp, kể cả khi chỉ dùng nội bộ"; Target: "Không có thành phần giấy phép chỉ cho phi thương mại hoặc không rõ").
- **Affected (baseline):** NFR-016, RISK-006, Q-012, DEC-006 (giữ nguyên, thêm DEC mới), BRD mục bối cảnh (dòng 41, "chủ một doanh nghiệp startup khoảng 10 người") và bảng Stakeholders (dòng 93, 95: người dùng cuối là nhóm startup), BRD ràng buộc (dòng 137), SRS Elicitation Coverage "Giấy phép và mục đích thương mại"; có thể GOAL-006 nếu tên chủ đề "Chuyên nghiệp studio" hàm ý ảnh dùng cho kinh doanh. Cùng gói với CR-GD0-01 (FR-018, FR-021, UC-006) vì cả hai cùng thay đổi tập ứng viên mask AI.
- **Affected (tài liệu kỹ thuật, SRC-004, sửa sau khi CR được duyệt để không mâu thuẫn với SRS):** `mask-ai.md` mục 4 bước 3 ("Loại ứng viên không rõ ràng về thương mại"), `S-4-candidates.md` (quy tắc đầu tệp), `test-plan.md` mục 10 (S-4), `security-privacy.md` và `architecture.md` nếu có nhắc giấy phép, `CLAUDE.md` mục quyết định then chốt.
- **Impact — Scope:** nới bộ lọc giấy phép: các ứng viên bị loại chỉ vì phi thương mại (RMBG-1.4, RMBG-2.0, jonathandinu/face-parsing, mattmdjaga/segformer_b2_clothes) và các ứng viên bị loại vì dữ liệu "research only" (SAM, MODNet, U²-Net) có thể được xét lại; đổi lại, công cụ không được bán, cung cấp cho bên khác hay dùng "trong sản phẩm thương mại" theo từng giấy phép.
- **Impact — UX:** không đổi.
- **Impact — Architecture:** nếu sau này thương mại hóa, mọi thành phần phi thương mại phải thay thế; nên cô lập model mask sau một giao diện (đã là hướng của ADR hiện có, chưa kiểm). Chưa đánh giá kỹ — cần chủ dự án quyết định trước.
- **Impact — Security/Privacy:** không đổi (ảnh vẫn không rời máy, NFR-011).
- **Impact — Testing:** S-4 có thể dùng tập đánh giá công khai phi thương mại (FaceSynthetics, R-UDA) thay vì chỉ ảnh có đồng ý; bộ ảnh đánh giá vẫn cần ảnh gần với ảnh RAW thật.
- **Impact — Cost/Timeline:** Chưa đánh giá — cần biết các ứng viên mở lại (độ trễ, VRAM) và quyết định pháp lý.
- **Rủi ro mới cần ghi nếu duyệt:** nếu công cụ hoặc ảnh đầu ra được dùng cho công việc kinh doanh (ví dụ ảnh sản phẩm, ảnh khách hàng của startup; BRD mô tả người dùng cuối là nhóm startup và chủ đề đầu tiên là "Chuyên nghiệp studio" của GOAL-006), tuyên bố "không thương mại" có thể không khớp thực tế và không tự làm giấy phép phi thương mại hợp lệ (đúng điều RISK-006 đã cảnh báo). FaceSynthetics (R-UDA) cấm dùng dữ liệu hoặc "Results" trong sản phẩm thương mại, "including ... to improve any product or service".
- **Options:**
  1. **Approve toàn bộ:** sửa NFR-016 thành "thành phần phải cho phép dùng nội bộ cho nghiên cứu phi thương mại; ghi rõ hạn chế của từng thành phần"; cập nhật BRD (ràng buộc, bối cảnh, stakeholders), RISK-006, thêm DEC mới và RISK mới (thương mại hóa sau này); nâng version đồng bộ 3 file. Hệ quả: mở rộng ứng viên mask AI; phải giữ đúng cam kết không thương mại và không đưa ra bên khác.
  2. **Approve một phần (tôi nghiêng về phương án này nếu ảnh đầu ra vẫn phục vụ công việc kinh doanh):** chỉ cho phép thành phần phi thương mại dùng để **đánh giá/nghiên cứu** (spike, đo), còn thành phần chạy trong công cụ vẫn theo NFR-016 hiện tại. Hệ quả: ít rủi ro hơn, nhưng ứng viên phi thương mại vẫn không được đưa vào công cụ.
  3. **Reject/Defer:** giữ baseline; S-4 tiếp tục chỉ với ứng viên đã được chấp nhận (MediaPipe) và dữ liệu có đồng ý.
- **Decision:** Approve toàn bộ (phương án 1), chủ dự án, hội thoại 2026-11-08.
- **Status:** Approved và đã thực hiện ở bản nháp v0.10: nay là CR-001 trong SRS (DEC-032, SRC-013); BRD, SRS, Diagrams v0.10 `DRAFT — NOT APPROVED`, chờ chủ dự án trình G5 (`DUYỆT BRD+SRS v0.10`). Bản chụp `*-v0.9.md` không bị sửa. CR-GD0-01 không nằm trong CR này và vẫn là đề xuất chưa quyết định.

### CR-GD0-02 (đề xuất, có điều kiện): chỉ tiêu NFR-002 đến NFR-005 và Q-009

- **Yêu cầu bị ảnh hưởng:** NFR-002 (độ mượt khi kéo thanh), NFR-003 (thông lượng lô), NFR-004 (thời gian xuất), NFR-005 (số đồng thời); Q-009 (Deferred, DEC-018).
- **Bằng chứng hiện có:** chỉ có hai số của S-2 ở bảng Q-009 phía trên (kernel thử 26 MP, 357.44 ms Vulkan, 493.76 ms D3D12, có chuyển dữ liệu). Không có số nào đo pipeline thật, render tile, xem trước hay xuất.
- **Đề xuất:** không đặt chỉ tiêu số nào cho NFR-002 đến NFR-005 từ dữ liệu GĐ0, vì số đo chưa đủ để suy ra. Giữ Q-009 ở trạng thái Deferred và đo lại bằng pipeline thật ở GĐ1. Nếu chủ dự án vẫn muốn chốt sớm, cần một vòng đo bổ sung trước (đo pipeline thật), không dựa vào bảng này.
- **Nhận định rút ra từ số đo (không phải chỉ tiêu, đề xuất xem xét):** một lượt kernel thử trên ảnh 26 MP đầy đủ mất hơn 300 ms, nhưng thời gian này chủ yếu là chuyển 312 MB lên GPU rồi đọc lại (như đã ghi ở bảng Q-009), không phải tính toán trên GPU chậm. Vì vậy chuyển cả ảnh đầy đủ qua đường này mỗi lần kéo thanh khó đạt cảm giác mượt; thiết kế xem trước trên ảnh proxy khoảng 2 MP giữ sẵn trên GPU (`docs/architecture/architecture.md` mục 4.3). Cần xác nhận lại bằng phép đo ở GĐ1.

### Không đề xuất CR cho S-1, S-3, S-2, S-5

- S-1 và S-3 chưa có kết quả; không thay đổi yêu cầu nào cho đến khi có.
- S-2 và S-5 PASS; không cần đổi yêu cầu. Kiểm chứng đã ghi vào ADR (không phải baseline đã duyệt).

## Việc cần từ chủ dự án

| # | Việc | Mở khóa |
|---|---|---|
| 1 | Cung cấp file RAW thật của Canon, Nikon, Sony (kể cả model Sony cụ thể, ASM-011) và điền `spikes/samples/manifest.csv` theo mẫu `manifest.template.csv`; ảnh mẫu cần sự đồng ý của người trong ảnh | S-1 và số đo "thời gian đọc RAW mỗi megapixel" cho Q-009 |
| 2 | Chạy quy trình `docs/spikes/S-3-protocol.md` trong Affinity 3.3. Trước khi xuất, tạo thư mục `spikes\out\s3\affinity_export` (nơi lưu các tệp Affinity xuất ra). Ghi lại đúng tên menu thực tế, kết quả vào `docs/spikes/S-3-results.md` | S-3, FR-028 |
| 3 | S-4: quyết định đường giấy phép trước (CR-GD0-01: bỏ AI cho MVP, xác nhận SAM với Meta/luật sư, thỏa thuận thương mại, hoặc nguồn model khác). Chỉ khi có ứng viên đủ điều kiện mới cần bộ mẫu đánh giá `spikes/samples/masks_eval/` (khoảng 10 ảnh chân dung có đồng ý của người trong ảnh, kèm mask vẽ tay) | S-4, FR-018, FR-021, UC-006 |
| 4 | Cho biết có bảng màu chuẩn (ví dụ ColorChecker) để hiệu chuẩn hay không (ASM-010) | hiệu chuẩn màu, chỉ tiêu NFR-001 |

## Chưa kiểm chứng ở GĐ0

- Build Rust sang `wasm32` (Rust chưa cài trên máy; làm đầu GĐ1). S-2 chỉ chạy WGSL qua wgpu-py native và WebGPU của Chrome/Edge. (GĐ1a 2026-11-08: build wasm32 của edp-wasm PASS, 1673118 byte; build native cùng workspace PASS, xem docs/gd1/GD1a-results.md)
- Render theo tile (ADR-009 yêu cầu do VRAM 4 GB). (GĐ1a 2026-11-08: tile khớp nguyên ảnh từng bit trên 3 native backend với 3 cỡ tile; trình duyệt chưa thử tile, xem docs/gd1/GD1a-results.md)
- Chất lượng màu sau hiệu chuẩn (cần bảng màu chuẩn, ASM-010).
- Photoshop/ACR (ưu tiên thấp, DEC-030; chủ dự án chưa dùng).
- Decode RAW thật (`decode()` và `preview()` chưa chạy trên file RAW thật).
- Hành vi float16 trong shader trên GPU thật (S-5 là mô phỏng CPU). (GĐ1a 2026-11-08: cờ STORAGE_BINDING cho rgba16float báo trên 6 adapter, ghi thật đã chạy trên NVIDIA Vulkan, NVIDIA D3D12, WARP, Chrome và Edge; khi tham chiếu nhận ảnh vào qua f16, GPU lệch ΔE2000 tối đa 0.099952 và 1 bậc; khi tham chiếu giữ ảnh vào f32 (chỉ ghi nhận), lệch ΔE2000 tối đa 0.703840 và 8 bậc, ca đầu tiên nvidia_vulkan / exp_plus5 / noise_hdr; xem docs/gd1/GD1a-results.md)
- Các phép toán phức tạp hơn kernel thử: HSL, đường cong, LUT. (GĐ1a 2026-11-08: đường cong và LUT 3D đã có trong shader và khớp tham chiếu trên 3 native backend; HSL vẫn chưa, xem docs/gd1/GD1a-results.md)
- Mask: chưa chạy model nào, chưa đo mIoU, độ trễ, VRAM.
- Các tệp DNG của S-3 chưa từng được kiểm bằng trình xác thực DNG. Nếu Affinity đọc sai, cần xác thực tệp trước khi kết luận FAIL.

## Ghi chú và hạn chế

Từ các vòng rà soát của từng task.

- **Môi trường (`00-environment.md`):** cột "Max storage buffer binding" là giới hạn API do wgpu báo (2147483644 trên mọi adapter, kể cả GPU tích hợp và CPU), không phải dung lượng cấp phát thực đo được. shader-f16 là "có" trên Vulkan nhưng "không" trên D3D12 (cả NVIDIA và AMD), nên mọi thử nghiệm f16 trên GPU phải ghim backend Vulkan. `tests/test_env.py` gắn với máy này theo thiết kế.
- **Thăm dò AMD Vulkan (xem `docs/spikes/00-amd-vulkan-oom-probe.md`; thăm dò ngoài plan, không phải spike, ngày 2026-11-08):** khi cấp phát buffer 312 MB (78.000.000 phần tử float32) chỉ AMD Radeon qua Vulkan báo "Not enough memory left"; AMD qua D3D12 và cả hai backend NVIDIA chạy được. Đây không phải phép đo dung lượng tối đa của GPU AMD, chỉ cho biết sự cố ở kích thước buffer đó trên máy này. Spike S-2a chạy parity với buffer nhỏ hơn (3 × 1024 × 1024 phần tử) nên AMD Vulkan vẫn chạy được; hai kết quả không mâu thuẫn. Mã thăm dò gốc nằm ngoài dự án, tệp ghi lại chỉ là bản chép lại.
- **S-5:** kết luận dựa trên số (sai khác 8-bit tối đa); các ảnh dải `spikes/out/s5/ramp_*.png` chưa được mắt người kiểm tra. Ở biến thể plus6ev (gain 64) tín hiệu bão hòa từ khoảng x = 0.0156 (suy ra từ gain 64: 1/64 = 0.015625, không có trong `S-5-results.md`) nên phần trên của dải phẳng theo thiết kế (nhận định từ ghi chú rà soát Task 2). Chưa áp dither; so sánh là lượng tử hóa trực tiếp.
- **S-2 số liệu:** bảng Markdown làm tròn ΔE2000 tới 4 chữ số nên hiện 0.0000 cho AMD và CPU, trong khi JSON ghi khoảng 4e-05 (chênh 1 bậc 8-bit do float32 gần ranh giới làm tròn); bản tổng hợp này trích từ JSON. Tiêu đề "Thời gian kernel 26 MP" đo cả ghi 312 MB lên GPU và đọc lại. Dao động giữa các lần đo lớn (xem trên). Kernel thử không có HSL, đường cong, LUT.
- **S-2 máy chủ thử:** `serve_and_run.py` là máy chủ loopback chỉ để thử, POST không giới hạn Content-Length; không dùng ngoài spike.
- **S-1:** thông báo lỗi decode nay được ghi vào `S-1.json` và cột "Lỗi" của báo cáo; `FILE_MISSING` không còn tính là thất bại (hãng chỉ có tệp thiếu là "no_sample", tệp thiếu được liệt kê trong báo cáo); `decode()` và `preview()` chưa chạy trên RAW thật.
- **S-3:** nếu bước đối chứng lệch (ΔE2000 >= 1), `compare_affinity.py` giữ PENDING_OWNER kèm ghi chú thay vì FAIL, vì lỗi nằm ở chuỗi xuất chứ chưa phải DNG.
- **S-3:** quy trình không kiểm tra thẻ sRGB trên tệp Affinity xuất (bước đối chứng bao phủ phần này). Lưu ý tạo thư mục `affinity_export` (đã thêm vào giao thức).
- **S-4:** nhãn "ONNX" trên thẻ model chưa được xác minh là bản chính thức; `S-4.json` không có cờ nói SAM chỉ bị loại tạm và có thể mở lại (thông tin nằm ở `numbers.closest` và `S-4-candidates.md`); các trích dẫn giấy phép lấy qua công cụ tóm tắt trang web, theo nhật ký rà soát, người đánh giá đã tải lại trang SAM, RMBG-2.0 và MODNet và xác nhận (không có trong tệp spike), nhưng cần người đọc lại nguyên văn SA-1B và MODNet trước khi dựa vào chúng để ra ADR; không phải tư vấn pháp lý; bảng có thêm một dòng không có nhãn da cho segformer_b2_clothes (vô hại).

## Tài liệu kỹ thuật đã cập nhật

Chỉ theo bằng chứng PASS/FAIL:

- `docs/architecture/architecture.md`: ADR-003 (S-2), ADR-005 (S-5), ADR-009 (S-2a, adapter).
- `docs/qa/test-plan.md` mục 10: thêm cột "Kết quả GĐ0".
- `docs/spikes/S-3-protocol.md`: thêm câu nhắc tạo thư mục `affinity_export`.

Không sửa: `docs/specs/raw-support-matrix.md` (S-1 BLOCKED), `docs/specs/export-spec.md` (S-3 PENDING_OWNER), `docs/ml/mask-ai.md`, và mọi tệp trong `docs/brd`, `docs/srs`, `docs/diagrams`.
