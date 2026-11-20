# GĐ1d6c4 — Kết quả: lệnh câu chữ trong Editor

Ngày: 2026-11-20. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (tiêu chí 5 `PENDING_OWNER`).** Spec: docs/superpowers/specs/2026-11-20-edp-gd1d6c4-text-commands-design.md (duyệt theo chỉ dẫn tự chủ 2026-11-20); từ khóa: docs/specs/text-commands.md. Plan: docs/superpowers/plans/2026-11-20-edp-gd1d6c4-text-commands.md (bảng băm 10 tệp ở `...-manifest.sha256`).

Máy: Windows 11, RTX 3050 Laptop 4 GB; Chrome 157 và Edge 157. Mã do controller viết và kiểm chứng ở `E:\tools\probe\gd1d6c4`; Haiku 5.5 chép theo bảng băm (10/10 khớp) và chạy lệnh theo plan; controller đọc lại log và chạy lại độc lập (băm, `tsc`, i18n, Vitest, kích thước dist, log Playwright và máy chủ).

## Việc đã làm (chỉ `web/`; không đổi Rust, API, schema; WASM giữ 715454 byte)

Đạt **UC-007, FR-021 (AC-FR-021-01 và AC-FR-021-02), FR-022 (AC-FR-022-01 và AC-FR-022-02), BR-008, DEC-016, NFR-011**:

- **Bộ diễn giải cục bộ** (`commands/lexicon.ts` là dữ liệu: vùng, thuộc tính và chiều, màu → dải HSL, mức độ, từ nối; `commands/interpret.ts` thuần): chuẩn hóa (chữ thường, bỏ dấu tiếng Việt), tách mệnh đề ở dấu phẩy và từ nối, cụm từ dài thắng cụm ngắn, vùng kế thừa giữa mệnh đề, mức độ ×0,5, ×1, ×2, bước cơ bản (Exposure ±0,3 EV, Warmth ±15 hoặc ±400 K toàn ảnh, Saturation và Vibrance ±20, Contrast ±15, Highlights và Shadows ±20, mỗi dải HSL ∓25), kẹp biên, cộng dồn; không đoán: mệnh đề không khớp không cho thay đổi; contrast, highlights, shadows theo vùng bị đánh dấu không áp được.
- **Giao diện** (`CommandBox.tsx`, nối ở `EditorWorkspace.tsx`): ô **Command** ở đầu bảng bên phải; bảng đề xuất (hộp chọn, mô tả, giá trị cũ → mới, ô số sửa được, lý do khi dòng bị khóa), **Apply (n)** và **Cancel**; câu mẫu bấm được; **Recipe không đổi cho đến khi bấm Apply**; Apply là một thao tác `edit` (một bước Undo); mặt nạ AI tải lười khi lệnh có vùng AI.

## Tiêu chí nghiệm thu (spec mục 4)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Bộ diễn giải (bảng câu có đáp án) | **PASS** | `commands.test.ts` **69 test**: 31 câu tiếng Việt (có dấu và không dấu), 26 câu tiếng Anh, mức độ, kẹp biên và `atLimit`, cộng dồn, kế thừa vùng, thanh theo vùng chưa hỗ trợ, câu không hiểu (AC-FR-021-02), hiểu một phần, không đổi Recipe, mọi câu mẫu EN và VI đều được hiểu; gồm đúng AC-FR-021-01 ("da đỏ quá" → Skin: Red và Orange saturation −25) |
| 2 | Giao diện (Editor giả) | **PASS** | `commandBox.test.tsx` **13 test**: chưa gọi `onApply` trước khi bấm (AC-FR-022-01), Apply gửi dòng đã chọn và giá trị đã sửa, Cancel và Esc, câu mẫu theo ngôn ngữ, hiểu một phần, dòng bị khóa kèm lý do (chưa hỗ trợ, không có người, mặt nạ lỗi, đủ 16 lớp, đang tìm vùng), chỉ yêu cầu mặt nạ khi có vùng AI, **không có `fetch` nào**; Editor giả: một bước Undo (AC-FR-022-02), nhiều thay đổi một bước |
| 3 | e2e thật (Chrome và Edge, RAW thật) | **PASS** | **44/44** (42 cũ + 2 mới; 50,4 phút): "da đỏ quá" → bảng đề xuất đúng; **Recipe đã lưu và ảnh không đổi trước Apply** (chờ quá thời gian tự lưu); Apply: `hsl.red.sat` và `hsl.orange.sat` = −25 ở lớp Da, **28211** điểm ảnh đổi, **0%** ngoài vùng Da; Undo đưa Recipe và ảnh (băm canvas) về trước lệnh; "nền sáng hơn và ít bão hòa hơn": hai thay đổi; "warmer": Kelvin chuyển Manual (6039 → 6439 K); "make it pop": câu mẫu, Recipe không đổi; Editor so xem trước máy chủ (`blocks4`) mean **0,686**, p95 **2**, max 9; tải lại trang giữ nguyên; xuất JPEG 200; axe 0 serious (cả khi bảng đề xuất mở); `requests during commands 10, non-api 0` (chỉ yêu cầu tới máy chủ của ứng dụng) |
| 4 | Hồi quy | **PASS có điều kiện khai báo** | Vitest **394** (24 tệp; 312 cũ + 82 mới), `tsc` 0, i18n **365**, `vite build` JS **429453**, CSS **26597**, WASM **715454**, giấy phép runtime 11 gói 0 ngoài nhóm thoáng, tương phản thoát 0, log máy chủ 2079 dòng: mật khẩu, `argon2`, `edp_session=`, đuôi RAW, 5xx: 0; `/masks` và `/preview` chỉ 200 và 304. **`cargo test --workspace` không chạy lại** vì Rust không đổi (489 passed ở d6c3c) |
| 5 | Duyệt bằng mắt của chủ dự án | **PENDING_OWNER** | [GD1d6c4-huong-dan-duyet-lenh-cau-chu.md](GD1d6c4-huong-dan-duyet-lenh-cau-chu.md) |

## Giới hạn (khai báo)

- Bộ từ khóa **hữu hạn** (RISK-009): nhiều cách nói tự nhiên không hiểu; không nhận lỗi chính tả, viết tắt; không hội thoại nhiều lượt; không lệnh về xuất, chủ đề, lưu. Thiết kế an toàn: không đoán, luôn hiện đề xuất để xác nhận.
- Bước cơ bản, bảng từ đồng nghĩa, ánh xạ màu → dải HSL ("đỏ quá" giảm Red và Orange), cách kế thừa vùng giữa mệnh đề, mức độ ×0,5 và ×2 là **đề xuất của trợ lý**, chưa kiểm với người dùng thật; chủ dự án chưa thử câu nào.
- Contrast, Highlights, Shadows chỉ ở toàn ảnh (theo vùng chưa có engine: GĐ1d6c3c2).
- Bản dịch tiếng Việt do trợ lý viết, chưa có người bản ngữ rà; không HTTPS; không đổi chính sách riêng tư (không gửi gì ra ngoài, đã kiểm bằng test và e2e).
- Cách chọn khớp: từ ngắn không dấu như "da", "nen", "do" có thể trùng từ khác ("đã", "nên", "đó"); đã kiểm bằng bảng câu, nhưng câu dài tự do có thể bị hiểu nhầm một phần (do đó luôn có bước xác nhận).
