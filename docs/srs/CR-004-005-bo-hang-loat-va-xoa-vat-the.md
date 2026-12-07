# CR-004 và CR-005 — Bỏ chỉnh hàng loạt; thêm xóa vật thể và bù nền

**Trạng thái: Approved (chủ dự án 2026-11-25: "giữ tract và duyệt CR-004 và CR-005"); BRD, SRS, Diagrams v0.12 đã duyệt ở G5 ngày 2026-11-25 (DEC-039).** Trước quyết định: baseline v0.11 không bị sửa (quy tắc 3 của CLAUDE.md, `references/change-control.md`). Tài liệu này là bước 1 đến 4; bước 5 là quyết định của chủ dự án. Hai CR độc lập, có thể duyệt riêng; nếu cùng duyệt thì gộp vào **v0.12**. Số ID mới (FR, DEC, SRC) là đề xuất, chốt khi cập nhật baseline (CR-003 đang Proposed cũng đề xuất FR-039 và DEC-036, nên ở đây dùng số sau đó).

Nguồn: tin nhắn của chủ dự án ngày 2026-11-25 (nguyên văn): "bỏ hoàn toàn chỉnh hàng loạt giúp tôi, tiếp theo làm phần xóa vật thể và bù lại phần xóa đó chẳng hạn như ở hình này ở chân váy bên phải đang có con ruồi là chấm đen thì tôi muốn xóa đảm bảo không ảnh hưởng tới ảnh, xử lý theo hướng làm sao ở các vị trí khó xử lý như tóc, tay, mặt cũng không bị lỗi ảnh" (đề xuất SRC-019).

## CR-004 — Bỏ hoàn toàn xử lý hàng loạt

- **Requested by:** chủ dự án (chủ doanh nghiệp, IT)
- **Date:** 2026-11-25
- **Reason:** chủ dự án không cần áp một chủ đề cho nhiều ảnh trong một thao tác và danh sách kết quả lô.
- **Source:** SRC-019 (đề xuất)
- **Affected:**
  - SRS: FR-011 (Xử lý hàng loạt, Must, Approved) và FR-013 (Danh sách ảnh đã chỉnh, Must, Approved) → `Rejected` (bỏ khỏi phạm vi; giữ ID, không tái sử dụng); AC-FR-011-01, AC-FR-011-02, AC-FR-013-01, AC-FR-013-02; UC-003 sửa thành auto edit **một ảnh** (bỏ "một hoặc nhiều ảnh", bỏ bước 3 "hiển thị danh sách ảnh đã chỉnh (UC-004)"); UC-004 (Xem danh sách ảnh đã chỉnh) → `Rejected`; DEC-010 (có xử lý hàng loạt) → `Superseded` bởi DEC mới; Q-015 ghi chú bị thay; bảng chức năng (dòng "Hàng loạt"); ma trận truy vết (GOAL-005 với FR-011, FR-013; dòng BR-010).
  - BRD: GOAL-005 → `Rejected` hoặc sửa (xem câu hỏi); phạm vi (dòng "Xử lý hàng loạt", mục giai đoạn).
  - Diagrams: DIA-002 (bỏ UC-004, sửa nhãn UC-003), DIA-003 (luồng chính bỏ "Danh sách ảnh đã chỉnh" và "xuất cả lô").
  - **Giữ nguyên** (giả định của trợ lý, chờ xác nhận): BR-010 (cô lập lỗi: vẫn dùng khi tải nhiều tệp, UC-002); **FR-031 xuất nhiều ảnh đã chọn thành ZIP** (đây là xuất, không phải chỉnh hàng loạt; đã có từ GĐ1d5d/d6b).
- **Impact — Scope:** giảm phạm vi; không có mã nào phải gỡ vì chỉnh hàng loạt **chưa từng được cài đặt** (CLAUDE.md ghi "auto-edit hàng loạt" là việc còn mở). Thư viện vẫn chọn nhiều ảnh để xuất hoặc xóa.
- **Impact — UX:** không đổi giao diện hiện có.
- **Impact — Architecture:** không đổi (job `auto_edit` từng ảnh giữ nguyên).
- **Impact — Security/Privacy:** không đổi.
- **Impact — Testing:** không có test nào kiểm hàng loạt; chỉ cập nhật truy vết.
- **Impact — Cost / Timeline:** giảm việc phải làm ở GĐ5.
- **Options:** **Approve** (sửa như trên, v0.12); **Approve một phần** (giữ FR-013 dạng "lọc ảnh đã chỉnh trong Thư viện" nhưng bỏ FR-011); **Reject** (giữ baseline, hàng loạt vẫn là việc còn mở); **Defer** (để `Deferred`, không làm nhưng giữ trong tài liệu).
- **Decision:** Approve, giữ FR-031 (DEC-037)
- **Decided by:** chủ dự án (chủ doanh nghiệp, IT), 2026-11-25
- **Status:** Approved
- **Resulting version:** v0.12 (đã duyệt ở G5, DEC-039)

## CR-005 — Xóa vật thể và bù nền (inpainting cục bộ)

- **Requested by:** chủ dự án (chủ doanh nghiệp, IT)
- **Date:** 2026-11-25
- **Reason:** xóa vật thể nhỏ không mong muốn (ví dụ con ruồi trên chân váy) mà vùng xung quanh không bị ảnh hưởng; vẫn phải ổn ở chỗ khó (tóc, tay, mặt).
- **Source:** SRC-019 (đề xuất)
- **Affected:** thêm **FR-040 (đề xuất)** "Xóa vật thể và bù nền"; liên quan UC-005 (tinh chỉnh một ảnh), FR-019 (cọ), FR-020 (chỉnh vùng), BR-008 (chỉ áp khi xác nhận), NFR-011 (không gửi ảnh ra ngoài), NFR-016 (giấy phép thành phần bên thứ ba), DR (Recipe lưu nét xóa), FR-026 và FR-027 (xuất phải có phần đã xóa), FR-029 (`.cube` không chứa được phần xóa: báo "bỏ qua"); thêm spike **S-15**; RISK mới (chất lượng ở chỗ khó, giấy phép dữ liệu huấn luyện).
- **Nội dung đề xuất của FR-040:** Người dùng tô (bằng cọ) lên vật thể cần xóa; hệ thống thay vùng đó bằng nội dung suy ra từ xung quanh, chạy hoàn toàn cục bộ. Thao tác lưu trong Recipe (không phá ảnh gốc), có Undo, và cho kết quả giống nhau ở xem trước Editor và ở tệp xuất.
- **Acceptance criteria đề xuất (ngưỡng số chốt sau spike S-15):**
  - AC-FR-040-01: Given vật thể nhỏ trên vùng đồng nhất hoặc có vân (vải, đường, cỏ), when người dùng tô và áp, then vật thể biến mất, không thấy đường nối (chủ dự án duyệt bằng mắt) và sai lệch trong vùng so với ảnh "sạch" dưới ngưỡng do S-15 đặt.
  - AC-FR-040-02: Given đã xóa, when so điểm ảnh ngoài vùng tô (trừ dải mép làm mềm), then không đổi (lệch tối đa 1 bậc 8-bit).
  - AC-FR-040-03: Given vật thể nhỏ nằm trên hoặc sát tóc, tay, mặt, when xóa, then không tạo vệt nhòe, lặp mẫu hay méo đường nét thấy được (chủ dự án duyệt bằng mắt trên bộ ảnh thử của S-15).
  - AC-FR-040-04: Given Recipe có thao tác xóa, when xuất JPEG, TIFF 16-bit, PNG, WebP nguyên độ phân giải, then phần đã xóa giống xem trước; Undo bỏ được thao tác.
  - AC-FR-040-05: Không có dữ liệu ảnh nào rời máy chủ (NFR-011); mô hình (nếu dùng) có giấy phép cho phép dùng nội bộ nghiên cứu và được ghi rõ hạn chế (NFR-016).
- **Giới hạn khai báo trước:** không phương pháp nào **dựng lại chính xác** phần bị che lớn của khuôn mặt hay bàn tay (ví dụ xóa cả một ngón tay hay con mắt); FR-040 nhắm vật thể **nhỏ** (đốm, côn trùng, rác, dây, mụn nhỏ). Ngưỡng "nhỏ" chốt sau S-15.
- **Phương án kỹ thuật (đánh giá ở S-15):**
  - (a) **Thuật toán không mô hình** (vá theo mẫu PatchMatch hoặc theo Criminisi), tự viết trong Rust: không vướng giấy phép, tất định; tốt trên vân lặp (vải, đường), yếu ở cấu trúc (mép tóc, ngón tay).
  - (b) **MI-GAN** (Picsart AI Research, ICCV 2023): mã **MIT** ([LICENSE](https://raw.githubusercontent.com/Picsart-AI-Research/MI-GAN/main/LICENSE)), trọng số **MIT** ([LICENSE-WEIGHTS](https://raw.githubusercontent.com/Picsart-AI-Research/MI-GAN/main/LICENSE-WEIGHTS)); có ONNX sẵn (MI-GAN-512-Places2, ảnh 512×512, mặt nạ 255 = giữ, 0 = lỗ; [README](https://raw.githubusercontent.com/Picsart-AI-Research/MI-GAN/main/README.md)); nhỏ, nhắm thiết bị di động. Dữ liệu huấn luyện Places2 và FFHQ: repo không nêu điều khoản.
  - (c) **LaMa** (big-lama, Samsung Research): mã **Apache-2.0** ([LICENSE](https://raw.githubusercontent.com/advimman/lama/main/LICENSE)); README **không nêu** điều khoản riêng cho trọng số và dữ liệu Places2/CelebA-HQ; dùng tích chập Fourier (cần thử runtime: `tract-onnx` có chạy được phép DFT không).
  - Không xét mô hình khuếch tán (diffusion): quá nặng với VRAM 4 GB và CPU.
- **Impact — Scope:** thêm một công cụ trong Editor; không đổi chức năng cũ.
- **Impact — UX:** công cụ "Remove" trong Editor: tô vùng (dùng lại cọ của d6c3b), xem trước, Undo; chỉ áp khi người dùng xác nhận (BR-008).
- **Impact — Architecture:** Recipe thêm danh sách thao tác xóa (nét cọ dạng vector như `mask.strokes`); máy chủ tính phần bù (mô hình chỉ chạy native như `edp-mask`; WASM không chạy mô hình) trên vùng cắt quanh nét, đệm theo băm nét; Editor nhận phần bù đã tính; xuất nguyên độ phân giải chạy lại trên vùng cắt ở độ phân giải đầy đủ. Nếu dùng mô hình: tệp ở `models/` ghim SHA-256 như mặt nạ (ADR mới). Chi tiết chốt trong spec sau S-15.
- **Impact — Security/Privacy:** không đổi nguyên tắc: chạy cục bộ, không gửi ảnh ra ngoài; tải trọng số một lần từ nguồn chính thức, kiểm băm.
- **Impact — Testing:** bộ thử có "đáp án" (che một vùng còn nguyên trên ảnh thật rồi vá, so với ảnh gốc) ở vải, nền, tóc, tay, mặt; kiểm điểm ảnh ngoài vùng không đổi; parity xem trước và xuất; e2e Editor.
- **Impact — Cost:** không tốn tiền (mô hình miễn phí); thời gian xử lý mỗi lần xóa **chưa đánh giá** (đo ở S-15).
- **Impact — Timeline:** S-15 (spike) rồi spec, plan, thực thi; **chưa đánh giá** chi tiết.
- **Giấy phép dữ liệu huấn luyện (NFR-016, RISK-010):** Places2, FFHQ, CelebA-HQ có điều khoản riêng mà repo không nêu; dự án là công cụ nội bộ nghiên cứu, không thương mại (CR-001, DEC-032); **chưa có tư vấn pháp lý**; trợ lý không kết luận thay.
- **Options:** **Approve** (thêm FR-040, chạy S-15, sau đó spec và cài đặt; v0.12); **Approve chỉ thuật toán không mô hình** (tránh câu hỏi giấy phép dữ liệu, chất lượng ở tóc/tay/mặt kém hơn); **Reject**; **Defer**.
- **Decision:** Approve với mô hình LaMa + Telea, giữ `tract-onnx` (không thêm onnxruntime) (DEC-038); số FR là FR-040
- **Decided by:** chủ dự án (chủ doanh nghiệp, IT), 2026-11-25
- **Status:** Approved
- **Resulting version:** v0.12 (đã duyệt ở G5, DEC-039)

## Câu hỏi cho chủ dự án

1. (P0) Duyệt CR-004 (bỏ FR-011, FR-013, UC-004; UC-003 còn một ảnh) và **giữ** xuất nhiều ảnh đã chọn thành ZIP (FR-031)?
2. (P0) Duyệt CR-005 với mô hình (MI-GAN hoặc LaMa, chọn sau S-15) hay chỉ thuật toán không mô hình?
3. (P1) Mức ưu tiên của FR-040: Must hay Should?
