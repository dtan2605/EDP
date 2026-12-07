# Business Requirement Document — EDP (công cụ auto-edit ảnh RAW)

| Field | Value |
|---|---|
| Project | EDP — công cụ auto-edit ảnh RAW theo chủ đề tone màu |
| Document type | BRD |
| Document version | 0.16 |
| Status | DRAFT - NOT APPROVED |
| Current phase | Phase 6 — Thay đổi theo CR-009 |
| Last gate passed | G5 (v0.15) |
| Related documents | docs/srs/srs.md, docs/diagrams/diagrams.md |
| Domain | Not confirmed |
| Business owner | Chủ dự án (người dùng, kiêm IT phát triển và chủ doanh nghiệp) |
| Approver | Chủ dự án (giả định, ASM-007) |
| Language | vi |
| Skill version | srs-analysis 2.1.0 |

### Revision History

| Version | Date | Author (role) | Changes |
|---|---|---|---|
| 0.1 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Khởi tạo từ brief và các lựa chọn trong phiên brainstorming |
| 0.2 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Cập nhật theo câu trả lời của chủ dự án (SRC-005): bên liên quan, ưu tiên hãng máy, xử lý hàng loạt, lệnh câu chữ, 5 chủ đề, giao diện đa ngôn ngữ, rủi ro phần cứng |
| 0.3 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Qua G0; ghi máy chủ là máy hiện có, đăng nhập cục bộ, lệnh câu chữ cục bộ (SRC-006); thêm ASM-008 |
| 0.4 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Ghi chỉ tiêu màu, lưu giữ RAW, GPS, riêng tư theo người dùng (SRC-007); thêm ASM-009 đến ASM-011; hoãn chỉ tiêu hiệu năng (DEC-018) |
| 0.5 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Qua G1; thêm Theme cá nhân (DEC-024, SRC-008), ASM-012; cập nhật quy trình mức cao theo DIA-003 |
| 0.6 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Qua G2 (DEC-025); ASM-009 và ASM-012 chuyển Confirmed |
| 0.7 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 4 tự rà soát: sửa văn bản cũ ở mục 1, gắn Q-025 cho GOAL-004 |
| 0.8 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Ghi lựa chọn ổ lưu trữ và sao lưu, trình duyệt, nhật ký và phiên, dữ liệu người rời nhóm (SRC-010); thêm ASM-013 |
| 0.9 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Ghi Affinity 3.3 là phiên bản đích (DEC-030); chuẩn bị trình G5 |
| 0.9 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-031): Status APPROVED; GOAL chuyển Approved |
| 0.10 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-001 (DEC-032, SRC-013): mục đích nội bộ nghiên cứu, không thương mại; sửa Business Context, Non-goals, Constraints, RISK-006; thêm RISK-010; Status DRAFT — NOT APPROVED, chờ G5 |
| 0.10 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-033): Status APPROVED |
| 0.11 | 2026-11-20 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-002 (DEC-034, SRC-015): thêm mục In scope về tạo chủ đề từ câu mô tả bằng mô hình ngôn ngữ cục bộ; làm rõ Non-goal AI học style; cập nhật RISK-009; thêm RISK-011; Status DRAFT — NOT APPROVED, chờ G5 |
| 0.11 | 2026-11-20 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-035): Status APPROVED |
| 0.12 | 2026-11-25 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-004 (DEC-037, SRC-019): GOAL-005 chuyển Rejected, bỏ mục In scope và thuật ngữ về xử lý hàng loạt; CR-005 (DEC-038, SRC-019, SRC-020): thêm mục In scope xóa vật thể và bù nền, RISK-012; Status DRAFT — NOT APPROVED, chờ G5 |
| 0.12 | 2026-11-25 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-039, SRC-021): Status APPROVED |
| 0.13 | 2026-11-26 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-006 (DEC-040, SRC-022): thêm GOAL-007, mục In scope chỉnh hàng loạt xử lý riêng từng ảnh và AI hiểu ảnh, sửa Non-goals, thêm RISK-013; Status DRAFT — NOT APPROVED, chờ G5 |
| 0.13 | 2026-11-26 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-041, SRC-023): Status APPROVED; GOAL-007 chuyển Approved; giới hạn lô 25 ảnh (DEC-041) ghi ở SRS; CR-006 giữ Approved; thêm dòng Approval Record cho v0.13 |
| 0.14 | 2026-11-26 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-007 (DEC-042, SRC-024): thêm GOAL-008, mục In scope cắt/xoay ảnh và Thư viện tiếp tục chỉnh sửa; Status DRAFT — NOT APPROVED, chờ G5 |
| 0.14 | 2026-11-26 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-043, SRC-025): Status APPROVED; GOAL-008 chuyển Approved; CR-007 giữ Approved; thêm dòng Approval Record cho v0.14 |
| 0.15 | 2026-12-02 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-008 (SRC-026): thêm GOAL-009 (bảo vệ tài khoản quản trị và chống dò mật khẩu phân tán); mục In scope thêm lời mời có email, MFA, JWT cho client ngoài và giới hạn tần suất; Non-goals ghi không mở đăng ký công khai; Dependencies thêm máy chủ SMTP; thêm RISK-014 (SMTP) và RISK-015 (mất thiết bị MFA, quản lý khóa); Status DRAFT — NOT APPROVED, chờ G5 |
| 0.15 | 2026-12-02 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-047, SRC-026): Status APPROVED; GOAL-009 chuyển Approved; CR-008 giữ Approved; thêm dòng Approval Record cho v0.15 |
| 0.16 | 2026-12-04 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-009 (DEC-048, SRC-027): Thư viện dạng hai tab (Chỉnh ảnh / Tất cả ảnh) và gộp ảnh cùng lô thành một thẻ; sửa mục In scope về Thư viện; Status DRAFT - NOT APPROVED, chờ G5 |

## 1. Introduction — Giới thiệu

Tài liệu này mô tả yêu cầu nghiệp vụ mức cao của EDP, một công cụ web cho phép tự động chỉnh sửa ảnh RAW theo chủ đề tone màu mà người dùng chọn. Đối tượng đọc: chủ dự án, người quản lý sản phẩm, BA và đội phát triển. Tài liệu đi cùng `docs/srs/srs.md` (đặc tả yêu cầu phần mềm) và `docs/diagrams/diagrams.md` (sơ đồ). Thuật ngữ nghiệp vụ nằm ở mục 6.

Đây là **bản đã phê duyệt v0.15** ở Gate G5 (DEC-047). Chỉ tiêu hiệu năng được hoãn (Q-009, DEC-018) nên còn `TBD`.

## 2. Business Context and Problem Statement — Bối cảnh và vấn đề nghiệp vụ

Chủ dự án là người làm IT kiêm chủ một doanh nghiệp startup khoảng 10 người (SRC-005). Nhóm chụp ảnh RAW bằng nhiều dòng máy Canon, Nikon, Sony (SRC-005) và muốn mở rộng sang các hãng khác như Fuji, Lumix, Leica, Hasselblad về sau (SRC-001). Người dùng trong nhóm có khoảng 1 đến 2 năm kinh nghiệm và hiện chỉnh ảnh bằng Affinity hoặc Photoshop (SRC-005). Từ v0.10 (CR-001, DEC-032): chủ dự án tuyên bố hệ thống là công cụ nội bộ phục vụ nghiên cứu, không dùng mục đích thương mại và không đưa ra bên khác (SRC-013); chưa có tư vấn pháp lý (RISK-010).

Họ muốn một công cụ nhận ảnh RAW, tự chỉnh theo chủ đề tone màu đã chọn, sau đó cho phép tinh chỉnh các phần nhỏ như màu da và nền bằng thanh kéo hoặc bằng lệnh câu chữ (SRC-001, SRC-005). Kết quả xuất ra WebP, PNG, JPEG hoặc giữ ở dạng RAW để tiếp tục làm việc trong phần mềm khác, ưu tiên Affinity (SRC-001, SRC-005).

Thời gian bỏ ra chỉnh mỗi ảnh hiện tại chưa được cung cấp, nên tài liệu chưa nêu được mức cải thiện định lượng; chỉ số thành công ở mục 3 còn `TBD`.

Kết quả mong muốn: người dùng, kể cả người ít kinh nghiệm, nhận được ảnh đạt tone màu nhất quán của chủ đề với ít thao tác, và vẫn kiểm soát được các chi tiết quan trọng (Đề xuất: dựa trên SRC-001 và SRC-005; chờ xác nhận).

## 3. Goals and Success Metrics — Mục tiêu và chỉ số thành công

| ID | Goal | Success metric | Baseline | Target | Source | Status |
|---|---|---|---|---|---|---|
| GOAL-001 | Tự động chỉnh ảnh RAW theo chủ đề tone màu người dùng chọn | TBD (Q-009) | Chưa có số đo (Q-002) | TBD (Q-009) | SRC-001 | Approved |
| GOAL-002 | Làm việc được với file RAW của máy ảnh, trước tiên Canon, Nikon, Sony | Số model được hỗ trợ và kiểm chứng; ΔE2000 trung bình không vượt 2 và 95% patch không vượt 4 sau hiệu chuẩn (DEC-021) | Chưa có | Các model đã nêu: Canon 5D II, 450D, RP; Nikon D750, Z30; model Sony chưa nêu (ASM-011) | SRC-001, SRC-005, SRC-007 | Approved |
| GOAL-003 | Cho phép tinh chỉnh vùng nhỏ (màu da, nền) bằng thanh kéo, chọn vùng và lệnh câu chữ | TBD (Q-009) | Chưa có | TBD (Q-009) | SRC-001, SRC-005 | Approved |
| GOAL-004 | Xuất ra WebP, PNG, JPEG hoặc giữ RAW để dùng tiếp, tối ưu cho Affinity | Các định dạng xuất mở đúng trong Affinity; mở được trong Photoshop | Chưa có | Affinity 3.3 mở đúng (DEC-030) | SRC-001, SRC-005 | Approved |
| GOAL-005 | Xử lý hàng loạt nhiều ảnh cùng chủ đề, rồi chọn từ danh sách ảnh đã chỉnh để tinh chỉnh (bỏ khỏi phạm vi bởi CR-004, DEC-037) | TBD (Q-009) | Chưa có | TBD (Q-009) | SRC-005, SRC-019 | Rejected |
| GOAL-006 | Có bộ 5 chủ đề tone màu ban đầu: Chuyên nghiệp studio, Thơ mộng, Thơ neutral, Elegant và một chủ đề đề xuất | Chủ dự án duyệt bằng mắt trên ảnh mẫu | Chưa có | 5 chủ đề | SRC-005 | Approved |
| GOAL-007 | Chỉnh hàng loạt theo chủ đề và câu yêu cầu, mỗi ảnh được phân tích và xử lý riêng để đạt yêu cầu của chính ảnh đó (CR-006) | TBD (Q-009) | Chưa có | TBD (Q-009) | SRC-022 | Approved |
| GOAL-008 | Người dùng mới thao tác được ngay không cần hướng dẫn; nhìn Thư viện biết ngay ảnh nào đang chỉnh dở và ảnh nào mới (CR-007, CR-009) | TBD (Q-009) | Chưa có | TBD (Q-009) | SRC-024, SRC-027 | Approved |
| GOAL-009 | Bảo vệ tài khoản quản trị và chống dò mật khẩu phân tán khi hệ thống mở cho khoảng 10 người (CR-008) | Tỷ lệ đăng nhập thành công của tài khoản quản trị có MFA; số yêu cầu vượt ngưỡng bị chặn; không có sự cố lộ mật khẩu trong nhật ký | Chưa có | 100% quản trị bật MFA; 0 sự cố lộ mật khẩu đã biết | SRC-026 | Approved |

## 4. Scope — Phạm vi

Phạm vi dưới đây là **đề xuất** để xác nhận ở G0; nguồn là SRC-001, SRC-002 và SRC-005.

### In scope
- Ứng dụng web có backend xử lý (SRC-002).
- Nhập ảnh RAW; ưu tiên Canon, Nikon, Sony (SRC-005).
- Tự động chỉnh theo chủ đề tone màu dựa trên preset và phân tích ảnh (SRC-002), với bộ 5 chủ đề ban đầu (SRC-005).
- Xóa vật thể nhỏ không mong muốn và bù nền từ xung quanh, chạy cục bộ, không phá ảnh gốc (CR-005, SRC-019).
- Cắt (khung tự do hoặc theo tỷ lệ) và xoay ảnh (bước 90° và chỉnh nghiêng theo độ), không phá ảnh gốc (CR-007, SRC-024).
- Thư viện dạng hai tab: tab Chỉnh ảnh (dải tải lên và tối đa 5 mục đang chỉnh gần nhất) và tab Tất cả ảnh chia nhóm Đang chỉnh / Chưa chỉnh; ảnh cùng một lô hiện một thẻ kèm số ảnh và bấm vào mở được danh sách ảnh của lô (CR-007, CR-009, SRC-024, SRC-027).
- Chỉnh hàng loạt theo chủ đề và/hoặc câu yêu cầu, mỗi ảnh được phân tích và xử lý riêng; chủ đề là đích kết quả thích ứng theo tình trạng ảnh; câu yêu cầu được hiểu cùng nội dung và số đo của ảnh, kết quả được kiểm bằng số đo; mọi mô hình chạy cục bộ (CR-006, SRC-022).
- Tinh chỉnh toàn cục bằng thanh kéo; chỉnh vùng nhỏ như màu da và nền bằng chọn vùng kèm thanh kéo và bằng lệnh câu chữ (SRC-001, SRC-005).
- Xuất JPEG, PNG, WebP; xuất giữ RAW theo chế độ chính xác (đã bake: TIFF 16-bit, Linear DNG) và chế độ chỉnh sửa tiếp, xấp xỉ (DNG gốc kèm XMP và .cube); tối ưu cho Affinity (SRC-001, SRC-002, SRC-005).
- Giao diện tiếng Anh là chính, chuyển được sang tiếng Việt (SRC-005).
- Quy mô khoảng 10 người dùng, dùng nội bộ (SRC-002, SRC-005).
- Đăng nhập bằng tài khoản cục bộ do quản trị tạo; lệnh câu chữ hiểu bằng bộ từ khóa cục bộ; máy chủ là máy hiện có chạy liên tục (SRC-006).
- Mỗi người dùng chỉ thấy ảnh của mình; mọi người dùng tạo được chủ đề cá nhân từ Recipe đã chỉnh (SRC-007, SRC-008).
- Tạo chủ đề cá nhân từ câu mô tả phong cách tự do (tiếng Anh hoặc tiếng Việt) bằng mô hình ngôn ngữ chạy cục bộ trên máy chủ, không gửi gì ra ngoài máy; mô hình chỉ chọn ý định phong cách, tham số cuối do hệ thống đổi và kẹp biên; xem trước và chỉ áp khi người dùng xác nhận (CR-002, DEC-034, SRC-015).
- Quản trị chọn được ổ đĩa lưu trữ và sao lưu; có nhật ký hoạt động giữ 90 ngày; phiên hết hạn sau 8 giờ; xóa dữ liệu của tài khoản đã khóa khi chủ dự án yêu cầu (SRC-010).
- Đăng ký bằng lời mời một lần do quản trị phát: gửi liên kết qua email (SMTP) khi đã cấu hình và luôn có liên kết để quản trị sao chép; người nhận tự đặt mật khẩu (CR-008, SRC-026).
- Xác thực hai lớp TOTP bắt buộc cho quản trị, tùy chọn cho người dùng; JWT access/refresh cho client ngoài trình duyệt trong khi web giữ cookie phiên; giới hạn tần suất nhiều lớp cho toàn bộ API (CR-008, SRC-026).

### Non-goals
- AI học style từ dữ liệu ảnh mẫu trong giai đoạn đầu (SRC-002). Mô hình ngôn ngữ ở CR-002 không học từ ảnh và không xem ảnh; nó chỉ đổi câu chữ thành ý định phong cách.
- Dịch vụ công khai nhiều khách hàng với thanh toán và autoscale (SRC-002, SRC-005).
- Bán, cho thuê, cung cấp hệ thống hoặc kết quả xử lý của nó cho bên khác, hoặc dùng trong sản phẩm hay dịch vụ thương mại (CR-001, DEC-032, SRC-013).
- Ứng dụng desktop (SRC-002).
- Áp cùng một bộ thông số tính từ một ảnh cho cả lô (CR-004 bỏ cách hàng loạt cũ; CR-006 đưa lại hàng loạt nhưng xử lý riêng từng ảnh).
- Cộng tác và chia sẻ giữa người dùng (SRC-005).
- Hỗ trợ RAW của Fuji, Lumix, Leica, Hasselblad ở giai đoạn đầu; làm sau Canon, Nikon, Sony (SRC-005).
- Ảnh nhiều lần chụp ghép (pixel-shift), Dual Pixel RAW, Foveon, video RAW (Đề xuất, chờ xác nhận).
- Cho người dùng tải LUT (.cube) tự do lên ở giai đoạn đầu (Đề xuất, ASM-012): tránh phải xử lý tệp không tin cậy và giữ chủ đề cá nhân đơn giản.
- Mở đăng ký công khai cho bất kỳ ai có email; chỉ quản trị phát lời mời (CR-008, DEC-044).

### Release boundaries
- Giai đoạn 0 đến 5 theo spec `docs/superpowers/specs/2026-11-08-edp-auto-edit-design.md` (SRC-003): kiểm chứng kỹ thuật, lõi xử lý, Theme và giao diện, chỉnh vùng, xuất RAW và hiệu chuẩn màu, hoàn thiện. Lệnh câu chữ là phần mới so với spec, chưa xếp vào giai đoạn nào (xử lý hàng loạt đã bỏ bởi CR-004); ranh giới "MVP" gồm gì được hoãn đến khi có số đo thật từ giai đoạn 0 (Q-009, DEC-018).

## 5. Stakeholders and Users — Các bên liên quan và người dùng

| Stakeholder / Role | Responsibility | Decision authority | Characteristics |
|---|---|---|---|
| Chủ dự án (chủ doanh nghiệp, IT) | Quyết định phạm vi, ưu tiên, duyệt chủ đề tone màu | Có (SRC-005) | Làm IT và phát triển dự án |
| Người phê duyệt | Phê duyệt BRD và SRS ở G5 | Giả định là chủ dự án (ASM-007) | Chưa xác nhận |
| Người dùng cuối (nhóm startup) | Tải ảnh, chọn chủ đề, tinh chỉnh, xuất | Không | Khoảng 10 người; kinh nghiệm 1 đến 2 năm; dùng Affinity hoặc Photoshop (SRC-005) |
| Người thiết kế Theme | Tạo và duyệt chủ đề tone màu | Chủ dự án duyệt (DEC-012) | Bộ đầu tiên do trợ lý thiết kế |
| Quản trị hệ thống | Vận hành máy chủ, tạo tài khoản, sao lưu, nâng cấp | Giả định là chủ dự án (ASM-008) | Máy chủ là máy hiện có, chạy liên tục (DEC-015) |
| Đội phát triển | Xây dựng hệ thống | Không | Chủ dự án làm IT; quy mô đội chưa rõ |

## 6. Glossary — Thuật ngữ nghiệp vụ

| Term | Definition | Source |
|---|---|---|
| RAW | Tệp ảnh gần như nguyên dữ liệu cảm biến của máy ảnh, mỗi hãng có định dạng riêng | SRC-001 |
| Chủ đề tone màu (Theme) | Một phong cách màu (ví dụ thơ mộng, elegant) dùng để tự động chỉnh ảnh | SRC-001 |
| Recipe | Bộ thông số mô tả toàn bộ phép chỉnh của một ảnh | SRC-003 |
| LUT | Bảng tra màu 3D dùng để áp một phong cách màu | SRC-003 |
| Mask / vùng | Vùng chọn trên ảnh (ví dụ da, nền) để chỉnh riêng | SRC-001 |
| Xử lý hàng loạt | Áp một chủ đề cho nhiều ảnh cùng lúc, rồi xem danh sách ảnh đã chỉnh (bỏ khỏi phạm vi bởi CR-004) | SRC-005, SRC-019 |
| Xóa vật thể và bù nền | Thay vùng người dùng tô (vật thể nhỏ không mong muốn) bằng nội dung suy ra từ xung quanh | SRC-019 |
| Lệnh câu chữ | Yêu cầu chỉnh bằng câu thường, ví dụ "da đỏ quá" | SRC-005 |
| DNG | Định dạng RAW mở của Adobe, Photoshop và nhiều phần mềm đọc được | SRC-003 |
| XMP | Tệp mô tả thông số chỉnh sửa kèm RAW, đọc được bởi Adobe Camera Raw và Lightroom | SRC-003 |
| Linear DNG đã bake | DNG đã demosaic, đã áp các phép chỉnh, mở được như RAW trong phần mềm hỗ trợ | SRC-003 |
| TIFF 16-bit | Ảnh 16-bit mỗi kênh, giữ dải màu rộng, mở được ở hầu hết phần mềm | SRC-003 |

## 7. Assumptions, Constraints and Dependencies — Giả định, ràng buộc và phụ thuộc

### Assumptions

| ID | Assumption | Source | Confirm with | Status |
|---|---|---|---|---|
| ASM-001 | Người dùng chấp nhận tải file RAW (thường vài chục MB mỗi file với các máy đã nêu) lên máy chủ và mạng nội bộ đủ nhanh | SRC-002 | Chủ dự án | Open |
| ASM-002 | Máy chủ mục tiêu có GPU hỗ trợ Vulkan hoặc DirectX 12 (máy hiện có có RTX 3050 4GB); nếu không, chạy CPU chậm hơn | SRC-005 | Chủ dự án | Open |
| ASM-003 | Người dùng dùng trình duyệt hiện đại; trình duyệt không có WebGPU dùng chế độ dự phòng chậm hơn | SRC-003 | Chủ dự án | Open |
| ASM-004 | Chủ đề tone màu ban đầu do trợ lý thiết kế và chủ dự án duyệt bằng mắt trên ảnh thật | SRC-005 | Chủ dự án | Open |
| ASM-005 | Người dùng có quyền sử dụng ảnh họ tải lên, kể cả ảnh có khuôn mặt của người khác | SRC-001 | Chủ dự án | Open |
| ASM-006 | Hệ thống dùng nội bộ, chưa bán dịch vụ cho công chúng | SRC-005 | Chủ dự án | Confirmed |
| ASM-007 | Người phê duyệt BRD và SRS là chủ dự án | SRC-005 | Chủ dự án | Open |
| ASM-008 | Quản trị hệ thống (vận hành máy chủ, tạo tài khoản) do chủ dự án đảm nhiệm | SRC-006 | Chủ dự án | Open |
| ASM-009 | Tệp xuất tự xóa sau 7 ngày; hạn mức dung lượng mỗi người dùng cấu hình được, giá trị mặc định chốt ở Phase 3 dựa trên dung lượng đĩa | SRC-007 | Chủ dự án | Confirmed |
| ASM-010 | Chủ dự án chuẩn bị được một bảng màu 24 patch chuẩn (ví dụ ColorChecker) để hiệu chuẩn; nếu chưa có thì phải mua hoặc mượn, vì không có bảng màu thì không đo được chỉ tiêu ΔE | SRC-007 | Chủ dự án | Open |
| ASM-011 | Khi bắt đầu hỗ trợ Sony, chủ dự án cung cấp file RAW thật từ các máy Sony đang dùng; model cụ thể chưa nêu | SRC-007 | Chủ dự án | Open |
| ASM-012 | Bộ 5 chủ đề có sẵn chỉ quản trị được sửa; người dùng thường chỉ tạo chủ đề cá nhân (chỉ mình thấy) và chưa được tải LUT tự do lên | SRC-008 | Chủ dự án | Confirmed |
| ASM-013 | Hệ thống chạy trong giờ làm việc, sao lưu hằng ngày sang ổ do quản trị chọn, chấp nhận mất tối đa 1 ngày dữ liệu | SRC-010 | Chủ dự án | Open |

### Constraints
- Thư viện bên thứ ba (đọc RAW, model AI) phải cho phép dùng nội bộ cho mục đích nghiên cứu phi thương mại; hạn chế của từng giấy phép được ghi rõ trong bảng giấy phép (NFR-016, CR-001, DEC-032, SRC-013). Bản v0.9 ghi rằng dùng nội bộ trong một doanh nghiệp vẫn có thể bị coi là mục đích thương mại với giấy phép chỉ cho phi thương mại (SRC-003, SRC-005); điểm này nay là rủi ro còn lại (RISK-006, RISK-010), chưa có tư vấn pháp lý.
- Xuất RAW sang phần mềm khác không thể khớp tuyệt đối với kết quả trong hệ thống ở chế độ "chỉnh sửa tiếp"; chỉ chế độ "đã bake" khớp pixel (SRC-003).
- Phần cứng hiện có: GPU 4GB VRAM, RAM 24GB, ổ trong 238GB đã dùng 204GB (còn khoảng 34GB), thêm ổ ngoài hơn 250GB (SRC-005).
- Quy mô khoảng 10 người dùng (SRC-002, SRC-005).

### Dependencies
- Thư viện đọc RAW (LibRaw) phải hỗ trợ các model đã nêu (SRC-003).
- Model AI tách vùng da, nền phải có giấy phép dùng được (SRC-003).
- Affinity (ưu tiên) và Photoshop quyết định khả năng mở các định dạng xuất; phiên bản cần tương thích chưa rõ (Q-008).
- Máy chủ SMTP nội bộ hoặc dịch vụ gửi email do chủ dự án cấu hình để gửi liên kết lời mời; chưa chọn máy chủ, cổng, TLS và địa chỉ gửi (CR-008). Khi chưa có, quản trị dùng liên kết sao chép thủ công.

## 8. High-Level Business Processes — Quy trình nghiệp vụ mức cao

Luồng chính (Đề xuất, SRC-001, SRC-002, SRC-005): người dùng tải một hoặc nhiều ảnh RAW lên; chọn chủ đề tone màu; hệ thống tự chỉnh; người dùng xem danh sách ảnh đã chỉnh, chọn ảnh cần tinh chỉnh; tinh chỉnh bằng thanh kéo, chọn vùng, hoặc lệnh câu chữ; cuối cùng xuất ra định dạng mong muốn. Sơ đồ: ngữ cảnh (DIA-001), use case (DIA-002), quy trình (DIA-003), trạng thái (DIA-004, DIA-005), mô hình dữ liệu (DIA-006) trong `docs/diagrams/diagrams.md`. Use case chi tiết UC-001 đến UC-012 và quy tắc nghiệp vụ BR-001 đến BR-010 nằm ở SRS, đang chờ xác nhận ở G2.

## 9. Risks — Rủi ro

| ID | Risk | Impact | Likelihood | Mitigation | Owner | Status |
|---|---|---|---|---|---|---|
| RISK-001 | File xuất ở chế độ chỉnh sửa tiếp (XMP) không khớp kết quả trong hệ thống; Affinity không đọc XMP chỉnh sửa | Cao: chế độ này ít giá trị với Affinity | Chắc chắn xảy ra ở mức xấp xỉ | Ưu tiên chế độ đã bake (TIFF 16-bit, Linear DNG) cho Affinity; gắn nhãn rõ; kiểm chứng với Affinity thật | Chủ dự án | Open |
| RISK-002 | Model máy ảnh mới hoặc chế độ nén đặc biệt chưa đọc được | Trung bình đến cao | Trung bình | Quy trình cập nhật thư viện; ma trận hỗ trợ; báo lỗi rõ | Chủ dự án | Open |
| RISK-003 | Màu sau khi đọc RAW khác Lightroom do thiếu profile màu của Adobe | Cao | Cao | Hiệu chuẩn theo từng model bằng bảng màu | Chủ dự án | Open |
| RISK-004 | GPU 4GB VRAM và máy xách tay làm máy chủ: dễ hết bộ nhớ đồ họa, nóng, ngủ máy, mất điện | Trung bình đến cao | Trung bình | Xử lý theo tile; hàng đợi một job GPU; máy này là máy chủ (DEC-015): cắm điện, tắt chế độ ngủ, có kế hoạch sao lưu; chuyển sang máy cố định khi tải tăng | Chủ dự án | Open |
| RISK-005 | Ổ trong chỉ còn khoảng 34GB trống, nhiều ảnh RAW và dữ liệu trung gian nhanh đầy | Cao | Cao | Đặt dữ liệu gốc trên ổ ngoài, cache giới hạn theo LRU, hạn mức mỗi người | Chủ dự án | Open |
| RISK-006 | Thành phần có giấy phép hạn chế (phi thương mại, chỉ nghiên cứu) bị dùng ngoài phạm vi nội bộ nghiên cứu, hoặc hệ thống bị đưa ra bên khác hay thương mại hóa về sau (đã điều chỉnh theo CR-001) | Cao | Trung bình | Bảng giấy phép ghi hạn chế từng thành phần (NFR-016); không đưa ra bên khác; nếu thương mại hóa thì mở CR và thay mọi thành phần phi thương mại; loại bỏ lựa chọn giấy phép không rõ | Chủ dự án | Open |
| RISK-007 | Lộ hoặc giữ ảnh cá nhân, ảnh khách hàng ngoài ý muốn | Cao | Thấp đến trung bình | Chính sách lưu giữ và xóa; kiểm soát truy cập; tư vấn pháp lý | Chủ dự án | Open |
| RISK-008 | Chất lượng tự động chỉnh kém ở ảnh khó (ngược sáng, ánh sáng hỗn hợp) | Trung bình | Trung bình | Quy tắc thích ứng; luôn cho phép tinh chỉnh thủ công | Chủ dự án | Open |
| RISK-009 | Lệnh câu chữ dùng bộ từ khóa cục bộ (DEC-016) chỉ hiểu một tập câu giới hạn, người dùng có thể thất vọng khi câu không được hiểu | Trung bình | Cao | Hiển thị gợi ý câu mẫu; luôn hiện lại thay đổi để xác nhận và hoàn tác; mở rộng bộ từ khóa theo câu người dùng hay gõ; mô hình ngôn ngữ cục bộ chỉ dùng cho mô tả chủ đề (CR-002, RISK-011), ô lệnh giữ bộ từ khóa | Chủ dự án | Open |
| RISK-010 | Tuyên bố "nội bộ nghiên cứu, không thương mại" (CR-001) không khớp thực tế nếu công cụ hoặc ảnh đầu ra phục vụ công việc kinh doanh của nhóm (BRD mô tả người dùng cuối là nhóm startup); giấy phép phi thương mại hoặc chỉ nghiên cứu (ví dụ R-UDA của FaceSynthetics cấm dùng dữ liệu hoặc "Results" trong sản phẩm thương mại, kể cả "to improve any product or service") không tự trở nên hợp lệ vì tuyên bố này | Cao | Chưa đánh giá (chưa có tư vấn pháp lý) | Tư vấn pháp lý trước khi dùng kết quả của thành phần phi thương mại cho công việc kinh doanh; cô lập model mask sau một giao diện để thay được; ghi hạn chế từng thành phần trong bảng giấy phép (NFR-016) | Chủ dự án | Open |
| RISK-011 | Mô hình ngôn ngữ cục bộ hiểu sai câu mô tả chủ đề, nhất là tiếng Việt không dấu (S-12: đúng hướng 67% đến 69%, dưới ngưỡng 70%), hoặc làm lệch kết quả (câu chỉnh riêng một vùng bị áp lên toàn ảnh; chỉ dẫn phá quy tắc) | Trung bình | Cao | Mô hình chỉ chọn mức ý định, hệ thống đổi và kẹp biên, luật bảo vệ cố định; hiển thị phần "hiểu là" và tham số, chỉ áp khi xác nhận; gợi ý gõ tiếng Việt có dấu; kiểm yêu cầu theo vùng bằng bộ từ khóa cục bộ; mở rộng ví dụ mẫu; GPU 4GB dùng chung với render nên xếp hàng (RISK-004) | Chủ dự án | Open |
| RISK-012 | Xóa vật thể (FR-040) để lại vệt, đường nối hoặc chi tiết sai ở chỗ khó (tóc, tay, mặt, chữ in), hoặc điều khoản dữ liệu huấn luyện của mô hình vá ảnh (Places2) không phù hợp mục đích sử dụng | Trung bình | Trung bình | Chỉ nhắm vật thể nhỏ; chọn tự động Telea cho vùng phẳng, LaMa cho vùng có cấu trúc; chỉ dán trong vùng tô; Undo; chủ dự án duyệt bằng mắt; ghi rõ hạn chế giấy phép (NFR-016); tư vấn pháp lý chung với RISK-010 | Chủ dự án | Open |
| RISK-013 | Chỉnh hàng loạt có mô hình chậm và tốn tài nguyên (giải mã khoảng 13 s, mô hình thị giác và ngôn ngữ hàng chục giây mỗi ảnh, VRAM 4 GB dùng chung); mô hình nhỏ hiểu sai câu lạ hoặc nội dung ảnh | Trung bình | Trung bình | Xử lý tuần tự có hàng đợi; vòng kiểm bằng số đo; hiển thị phần đã hiểu; cho chạy lại từng ảnh; spike S-16 trước khi dùng mô hình thị giác | Chủ dự án | Open |
| RISK-014 | Phụ thuộc máy chủ SMTP để gửi lời mời: chưa cấu hình, sai TLS hoặc thư vào spam làm người nhận không mở được liên kết; địa chỉ email và liên kết rời máy chủ | Thấp đến trung bình | Trung bình | Luôn trả liên kết để quản trị sao chép gửi riêng; ghi `invite_email_failed`; SMTP dùng TLS; không gửi nội dung ảnh; hạn lời mời 7 ngày và thu hồi được | Chủ dự án | Open |
| RISK-015 | Quản trị mất thiết bị MFA hoặc mất khóa mã hóa secret, không đăng nhập được; khóa JWT bị lộ cho phép giả token | Cao | Thấp | 10 mã khôi phục dùng một lần; quản trị khác đặt lại MFA có nhật ký; khóa ngoài repo, xoay được; access token 15 phút, refresh xoay vòng và phát hiện dùng lại; chỉ cấp token khi giao thông an toàn | Chủ dự án | Open |

## 10. Approval Record — Phê duyệt

Phê duyệt BRD diễn ra đồng thời với SRS ở Gate G5 — xem Approval Record đầy đủ trong `docs/srs/srs.md`. Dòng dưới đây chỉ ghi lại tham chiếu sau khi duyệt:

| Version | Decision | Approver (role, as stated) | Date | Notes |
|---|---|---|---|---|
| 0.9 | APPROVE | Chủ dự án (chủ doanh nghiệp, IT) | 2026-11-08 | Duyệt đồng thời với SRS và Diagrams v0.9; xem Approval Record đầy đủ trong SRS |
| 0.10 | APPROVE | Chủ dự án (chủ doanh nghiệp, IT) | 2026-11-08 | Duyệt đồng thời với SRS và Diagrams v0.10 (gồm CR-001); xem Approval Record đầy đủ trong SRS |
| 0.11 | APPROVE | Chủ dự án (chủ doanh nghiệp, IT) | 2026-11-20 | Duyệt đồng thời với SRS và Diagrams v0.11 (gồm CR-002); xem Approval Record đầy đủ trong SRS |
| 0.12 | APPROVE | Chủ dự án (chủ doanh nghiệp, IT) | 2026-11-25 | Duyệt đồng thời với SRS và Diagrams v0.12 (gồm CR-004, CR-005); xem Approval Record đầy đủ trong SRS |
| 0.13 | APPROVE | Chủ dự án (chủ doanh nghiệp, IT) | 2026-11-26 | Duyệt đồng thời với SRS và Diagrams v0.13 (gồm CR-006); xem Approval Record đầy đủ trong SRS |
| 0.14 | APPROVE | Chủ dự án (chủ doanh nghiệp, IT) | 2026-11-26 | Duyệt đồng thời với SRS và Diagrams v0.14 (gồm CR-007); xem Approval Record đầy đủ trong SRS |
| 0.15 | APPROVE | Chủ dự án (chủ doanh nghiệp, IT) | 2026-12-02 | Duyệt đồng thời với SRS và Diagrams v0.15 (gồm CR-008); xem Approval Record đầy đủ trong SRS |
