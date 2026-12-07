# CR-003 (đề xuất) — AI đám mây chỉ-văn-bản cho chế độ "AI chỉnh ảnh"

**Trạng thái: Proposed. Chưa quyết định. Baseline BRD, SRS, Diagrams v0.11 (APPROVED) KHÔNG bị sửa** (quy tắc 3 của CLAUDE.md, `references/change-control.md`). Tài liệu này là bước 1 đến 4 của quy trình; bước 5 (chủ dự án quyết định) chưa xảy ra. Chưa cài đặt gì ở phía đám mây.

Soạn 2026-11-20 theo yêu cầu của chủ dự án: chọn hướng **D (lai)** cho chế độ AI chỉnh ảnh (spec GĐ1d8a mục 1, 9): mặc định chạy cục bộ; **tùy chọn** gửi chỉ văn bản tới mô hình đám mây khi người dùng bật.

## CR-003 — AI đám mây chỉ-văn-bản (tùy chọn theo tài khoản)

- **Requested by:** chủ dự án (chủ doanh nghiệp, IT), qua trò chuyện ngày 2026-11-20 (hướng D); nguồn: spec GĐ1d8a, S-12 (mô hình cục bộ 4B đúng hướng 83% tiếng Anh, 92% tiếng Việt có dấu, 69% tiếng Việt không dấu, 8B không hơn 4B mà chậm 28 giây).
- **Date:** 2026-11-20
- **Reason:** mô hình cục bộ hiện tại (Qwen3-4B, 4 GB VRAM dùng chung) chưa đáp ứng chất lượng mong muốn cho lệnh mơ hồ, tiếng Việt không dấu và lệnh nhiều bước; mô hình đám mây lớn hơn hiểu tốt hơn và trả lời trong 1 đến 3 giây (chưa đo trong dự án này).
- **Source:** SRC-018 (đề xuất mới: yêu cầu của chủ dự án 2026-11-20).
- **Affected:** DEC-016 (lệnh câu chữ hiểu cục bộ, không gửi gì ra ngoài), NFR-011 (dữ liệu không rời máy chủ), FR-021, FR-022, FR-038 (mô hình cục bộ), BR-008, NFR-016 (giấy phép và hạn chế), RISK-010; thêm **FR-039 (đề xuất)** và DEC-036; sơ đồ ngữ cảnh DIA (thêm hệ thống bên ngoài tùy chọn), UC-007.

### Nội dung thay đổi đề xuất (nếu duyệt)

1. **FR-039 (mới, Could):** Khi người dùng bật "AI nâng cao (đám mây)" trong tài khoản của mình, câu lệnh ở chế độ AI chỉnh ảnh được xử lý bởi mô hình đám mây thay cho mô hình cục bộ; kết quả có cùng lược đồ (vùng, thanh, mức −3 đến +3), đi qua cùng lớp kiểm và chặn tiêm lệnh, hiển thị "hiểu là" và bảng đề xuất, chỉ áp khi xác nhận (BR-008). Mất mạng hoặc tắt công tắc thì dùng mô hình cục bộ.
2. **Dữ liệu được gửi (giới hạn cứng):** chỉ (a) văn bản câu lệnh, (b) giá trị hiện tại của 11 thanh, (c) sáu nhãn trạng thái ảnh dạng chữ (sáng tối, tương phản, cháy sáng, cháy tối, bão hòa, ám màu). **Không** gửi điểm ảnh, thumbnail, proxy, tên tệp, EXIF, mã định danh ảnh hay người dùng, đường dẫn.
3. **NFR-011 sửa thành:** "…không gửi **ảnh** hoặc **dữ liệu của ảnh** tới dịch vụ bên ngoài máy chủ. **Ngoại lệ có điều kiện (FR-039):** văn bản câu lệnh AI và các số liệu ở mục 2 chỉ được gửi khi chủ dự án đã bật tính năng ở cấu hình máy chủ **và** người dùng đã bật công tắc của tài khoản mình sau khi đọc thông báo nêu rõ dữ liệu nào được gửi". Chỉ tiêu kiểm: lưu lượng mạng ra ngoài chỉ chứa các trường ở mục 2, và không có khi công tắc tắt.
4. **DEC-016 bổ sung** (DEC-036): lệnh câu chữ **mặc định** vẫn hiểu cục bộ; ngoại lệ đám mây theo FR-039.
5. **Bật tắt hai tầng:** (i) cấu hình máy chủ do chủ dự án đặt (khóa API chỉ ở biến môi trường, không vào mã, không vào cơ sở dữ liệu, không vào nhật ký); (ii) công tắc theo tài khoản, mặc định **tắt**, ghi nhật ký kiểm toán (bật, tắt; không ghi nội dung lệnh).

### Đánh giá tác động

- **Impact — Scope:** thêm một tính năng tùy chọn; không đổi chức năng đang có. Lệnh từ khóa (d6c4) và mô hình cục bộ giữ nguyên là mặc định.
- **Impact — UX:** công tắc "Nâng cao (đám mây)" ở tài khoản kèm thông báo dữ liệu; chỉ báo nguồn xử lý ("Đang chạy trên máy này" hoặc "Đám mây") ở khung AI.
- **Impact — Architecture:** một hàm bộ gọi `complete` thứ hai (HTTPS ra ngoài) sau cùng giao diện với bộ gọi cục bộ (spec GĐ1d8a A9); máy chủ cần ra được internet (hiện máy chủ thử không cần). Thêm cấu hình khóa, mô hình, thời gian chờ, hạn mức. Không đổi engine, WASM, Recipe.
- **Impact — Security/Privacy:** **đổi lập trường riêng tư đã duyệt** (NFR-011, DEC-016). Rủi ro: văn bản lệnh có thể chứa thông tin cá nhân do người dùng gõ; nhà cung cấp nhận và có thể lưu theo điều khoản của họ (**chưa kiểm**); khóa API là bí mật mới cần quản lý; tiêm lệnh qua văn bản vẫn bị chặn bởi lớp kiểm đầu ra (mô hình chỉ trả mức, không đặt được số). Giảm thiểu: chỉ văn bản, không định danh, công tắc hai tầng, thông báo rõ, tắt mặc định.
- **Impact — Testing:** test lưu lượng mạng (chỉ trường cho phép; không gửi khi tắt), mô phỏng nhà cung cấp lỗi (hết giờ, 429, đầu ra sai khuôn → cùng mã lỗi `LLM_*`), bộ đo chất lượng giống GĐ1d8a chạy lại với đám mây để so với cục bộ; e2e bật tắt công tắc.
- **Impact — Cost:** **Chưa đánh giá** — chưa đo số token mỗi lệnh và đơn giá; cần đo trên bộ câu đo của GĐ1d8a và nhân với số lệnh dự kiến của nhóm khoảng 10 người; cần chủ dự án cho biết ngân sách chấp nhận.
- **Impact — Timeline:** khoảng một lát nhỏ sau GĐ1d8a (bộ gọi, cấu hình, công tắc, thông báo, test mạng); **Chưa đánh giá** chi tiết.
- **Điều khoản và giấy phép (NFR-016, RISK-010):** **Chưa đánh giá**. Dự án là công cụ nội bộ nghiên cứu, không thương mại (CR-001, DEC-032); dùng API đám mây của nhà cung cấp có điều khoản thương mại và chính sách dữ liệu riêng. Chưa đọc, chưa có tư vấn pháp lý: **chủ dự án cần đọc điều khoản của nhà cung cấp đã chọn trước khi duyệt**, đặc biệt về lưu trữ dữ liệu yêu cầu, dùng dữ liệu để huấn luyện, và phạm vi "nghiên cứu nội bộ". Trợ lý không kết luận thay.
- **Mô hình và nhà cung cấp:** chưa chọn. Khuyến nghị kỹ thuật (để chủ dự án cân nhắc): dùng mô hình nhỏ nhanh cho lệnh thường (độ trễ thấp), có thể nâng lên mô hình mạnh hơn nếu bộ đo cho thấy cần; cấu hình được, không ghim vào mã.

### Câu hỏi mở cho chủ dự án

- **Q-?? (P0)** Có chấp nhận ngoại lệ NFR-011 (chỉ văn bản câu lệnh và số liệu thanh rời máy chủ, tùy chọn theo tài khoản) không?
- **Q-?? (P0)** Nhà cung cấp nào, và chủ dự án đã đọc điều khoản dữ liệu và thương mại của họ chưa (RISK-010)?
- **Q-?? (P1)** Ai được bật (mọi tài khoản hay chỉ quản trị), và ngân sách hằng tháng chấp nhận được?
- **Q-?? (P2)** Câu lệnh có cần được che (ví dụ bỏ email, số điện thoại) trước khi gửi không, hay chỉ cảnh báo người dùng?

### Phương án

| Phương án | Hệ quả |
|---|---|
| **Approve** | Sửa NFR-011, DEC-016, thêm FR-039, DEC-036, SRC-018, cập nhật Diagrams và truy vết, nâng BRD, SRS, Diagrams lên v0.12 (nháp) rồi trình G5; sau đó mới cài đặt bộ gọi đám mây |
| **Approve một phần** | Chỉ cho phép khi quản trị bật cho cả hệ thống (không có công tắc theo tài khoản): đơn giản hơn nhưng kém kiểm soát riêng tư theo người |
| **Reject** | Giữ nguyên baseline; chế độ AI chạy hoàn toàn cục bộ (GĐ1d8a); chất lượng bị giới hạn như S-12; có thể thử mô hình cục bộ lớn hơn trên CPU (chậm) |
| **Defer** | Dùng chế độ AI cục bộ một thời gian, quyết định sau khi có số đo thực tế từ câu của nhóm |

- **Decision:** (để trống cho đến khi có quyết định)
- **Decided by:** (để trống)
- **Status:** Proposed
- **Resulting version:** v0.12 (nếu duyệt)
