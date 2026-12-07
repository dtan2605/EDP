# GĐ1d7c — Kết quả: dò chủ đề có sẵn trước khi tạo mới, nút "+ Theme"

Ngày: 2026-11-20. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (tiêu chí 4 `PENDING_OWNER`).** Spec: docs/superpowers/specs/2026-11-20-edp-gd1d7c-match-and-add-theme-design.md (từ yêu cầu trực tiếp của chủ dự án 2026-11-20). Nền: FR-023, FR-024, FR-038, UC-008. Viết tay bởi controller (việc nhỏ, đúng quy tắc 5 của CLAUDE.md).

## Việc đã làm

- **Lỗi "The theme describer is not available on the server" (nguyên nhân đã xác định):** máy chủ thử theo hướng dẫn d7a không đặt `EDP_LLAMA_SERVER` và `EDP_LLM_MODEL`, nên `generate` trả 503 `LLM_UNAVAILABLE` theo thiết kế tùy chọn (d7b L15). Sửa: `tools/api/start_review_server.ps1` đặt đủ biến; thông báo lỗi nói rõ "chưa cài mô hình, chủ đề có sẵn vẫn dùng được"; hai hướng dẫn duyệt d7a và d7b trỏ tới script.
- **Dò trước, tạo sau:** `POST /v1/themes/match` (`theme_match.rs`, tất định, không mô hình, chạy được khi chưa cấu hình LLM); từ khóa chủ đề có sẵn ở `themes/theme-keywords.json` (đề xuất của trợ lý), chủ đề cá nhân khớp theo tên; khớp khi chủ đề giải thích ≥ 3/4 số từ có nghĩa; hòa thì không đoán; chủ đề của người dùng thắng chủ đề có sẵn khi ngang. Giao diện: Generate dò trước; khớp thì **Dùng chủ đề này** (chọn sẵn thẻ, chưa áp) hoặc **Tạo chủ đề mới** (đi tiếp sang sinh); dò lỗi (ví dụ máy chủ cũ) thì bỏ qua và sinh mới.
- **Nút "+ Theme":** nút lưu ở thanh công cụ Editor đổi nhãn thành "+ Theme" (VI "+ Chủ đề") kèm gợi ý; hộp thoại và hành vi lưu của d7a không đổi.

## Tiêu chí nghiệm thu (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Rust | **PASS** | `cargo test -p edp-api --lib --test themes --test generate` (thư mục build riêng `target\d7c-test`, vì `edp-api.exe` của chủ dự án đang chạy khóa tệp) thoát 0: lib 24 (có 5 test `theme_match`: "nắng chiều vàng ấm" có và không dấu, theo tên, câu riêng, lẫn hai chiều, hòa, từ đệm, cá nhân ưu tiên, mọi chủ đề có từ khóa), `generate` 16, `themes` 14 (có `match_finds_builtin_and_own_themes_without_a_model`: chạy không cần mô hình, cô lập theo người dùng, 401, 422) |
| 2 | Vitest | **PASS** | 418 passed (26 tệp; trước 414): khớp thì không gọi `generate`; "Use this theme" gọi `onUseExisting` và xóa ô; "Create a new theme instead" mới gọi `generate`; dò lỗi 404 thì vẫn sinh, không hiện lỗi; thông báo VI; `tsc` sạch; i18n EN = VI |
| 3 | e2e thật | **PASS** | Playwright thật (Chrome và Edge, RAW thật, mô hình thật) `d7a.spec.ts` và `d7b.spec.ts`: **4/4** (5,6 phút; d7a dùng nút "+ Theme"; d7b có bước dò "nắng chiều vàng ấm" → "Your description matches the existing theme “Warm Film”" trong **37 và 40 ms**, axe 0 serious/critical ở trạng thái khớp, "Use this theme" chọn sẵn thẻ Warm Film và xóa ô); 0 yêu cầu mạng ra ngoài, 0 vi phạm CSP, 0 lỗi JS (fixture tự động); log máy chủ không chứa câu mô tả; không còn `llama-server.exe` |
| 4 | Duyệt bằng mắt | **PENDING_OWNER** | [GD1d7c-huong-dan-duyet-do-chu-de-va-nut-chu-de.md](GD1d7c-huong-dan-duyet-do-chu-de-va-nut-chu-de.md) |

## Phát hiện và bài học

- **Giao diện mới + máy chủ cũ cho lỗi sai ngữ nghĩa:** `web/dist` gọi `/v1/themes/match`, máy chủ build cũ rơi vào `/v1/{*rest}` trả `NOT_FOUND`, và bản dịch chung của `NOT_FOUND` là "This photo no longer exists." Chủ dự án gặp đúng tình huống này sau khi dựng lại giao diện mà chưa build lại máy chủ. Đã sửa phía giao diện (dò lỗi thì bỏ qua). Điểm yếu còn lại: mọi 404 không phải ảnh vẫn hiện "This photo no longer exists." (chưa đổi).
- Build `edp-api` bị khóa khi máy chủ thử của chủ dự án đang chạy: dùng `CARGO_TARGET_DIR=E:\Project\EDP\target\d7c-test` (build lại toàn bộ, vài chục phút) cho test; e2e chạy bằng script ở thư mục tạm của phiên.
- `npx vitest` và `npm test` cần chạy từ đường dẫn viết hoa `E:\...` (Git Bash hoặc thư mục làm việc viết thường làm Vitest báo "failed to find the current suite").

## Giới hạn (khai báo)

- Từ khóa, danh sách từ đệm và ngưỡng 3/4 là **đề xuất của trợ lý**, chưa thử với câu thật của chủ dự án ngoài câu ví dụ; khớp từ vựng, không hiểu nghĩa; chủ đề cá nhân chỉ khớp theo tên; có thể khớp nhầm (giảm nhẹ bằng nút "Tạo chủ đề mới") hoặc bỏ sót (rơi sang tạo mới).
- "+ Theme" chỉ là đổi nhãn nút đã có (chủ dự án chưa xác nhận đây đúng là ý "nút + theme"; nếu muốn luồng khác, ví dụ nút ở bước chọn chủ đề, cần brainstorm riêng). Vẫn không lưu phơi sáng, cân bằng trắng, vùng, LUT (R3 của d7a).
- Chỉ trên 3 ảnh RAW, một người dùng; chưa `cargo test --workspace` cả bộ (chỉ `edp-api`; Rust ngoài `edp-api` không đổi); chưa kiểm tải; không HTTPS.

## Điểm cần nhớ

Máy chủ thử của chủ dự án (cổng 18110, `target\review\g1d7c\manual`) đang chạy bản build cũ: cần dừng, `cargo build -j 1 -p edp-api --bin edp-api`, rồi chạy lại bằng `tools\api\start_review_server.ps1`. Dọn sau duyệt: `target\review\g1d7a\manual`, `g1d7b\manual` (nếu còn), `g1d7c\manual`, `g1d7c\e2e`, `target\d7c-test`. Việc còn mở: hiệu chuẩn từ khóa theo câu thật; có thể dò bằng mô hình nếu từ khóa không đủ; chủ đề cá nhân chia sẻ, nhập, xuất.
