# CR-010 — Implementation Plan

> Tài liệu thực thi working, `DRAFT - NOT APPROVED`. Không commit. Không sửa baseline v0.15.

**Goal:** Sửa Crop/Before trong Editor và làm cho AI chọn hoặc sinh mask theo đúng vùng được nêu trong prompt, không mặc định chỉ xử lý da.

**Spec:** `docs/superpowers/specs/2026-12-05-edp-cr010-crop-before-prompt-masks-design.md`

**Phạm vi không đổi:** RAW gốc, các loại mask/model đang có, hợp đồng xác thực CR-008, thư viện CR-009, baseline v0.15.

## Task 1 — Rà soát và chốt điểm nối hiện có

- [ ] Đọc lại `geometry`, `Recipe`, đường render Before/After, `useRenderLoop`, `EditorWorkspace`, `ZoomStage` và các test Crop/Before.
- [ ] Đọc lại `ai_edit`, `ai_apply`, `ai_verify`, `previews`, `edp-mask`, `recipe-theme` và các test vùng/mask.
  - [ ] Lập cơ chế dò prompt → mục tiêu ngữ nghĩa → mask/lớp hiện có; không chỉ so sánh `mask.type` và không tự thêm loại vùng/model mới nếu chưa được duyệt.
- [ ] Ghi mọi điểm không khớp spec hiện tại thành ghi chú trong kết quả, không tự thay đổi yêu cầu.

## Task 2 — Crop: cử chỉ góc/cạnh và áp sau 2 giây

**Dự kiến file:** `web/src/editor/`, `web/tests/`, có thể `crates/edp-core`/`web/src/wasm` nếu lỗi nằm ở đường geometry.

- [ ] Tách rõ `corner-resize` và `edge-resize` trong hit-test và reducer cử chỉ.
- [ ] Kéo góc giữ tỷ lệ của khung tại thời điểm bắt đầu; kéo cạnh đặt aspect về `Free`.
- [ ] Giữ điểm neo, giới hạn khung bằng `fit_crop`, xử lý rotate90/straighten và Escape như spec GĐ1d22.
- [ ] Thêm debounce 2 giây sau khi kết thúc kéo; hủy timer khi có cử chỉ mới hoặc rời trạng thái Crop.
- [ ] Sau timer, render geometry hiện tại sao cho vùng ngoài khung không còn hiển thị; không áp từng trạng thái trung gian.
- [ ] Bảo đảm tự lưu/Undo chỉ ghi trạng thái đã commit theo quy tắc Editor hiện có.

## Task 3 — Before/After không kéo dãn sau Crop

- [ ] Kiểm tra đường tạo ảnh Before và lớp bọc canvas, giữ chung kích thước output geometry với After.
- [ ] Sửa CSS/layout nếu `object-fit`, transform hoặc kích thước intrinsic khiến Before bị kéo dãn ngang.
- [ ] Khi geometry đổi, buộc Before và After dùng cùng crop/rotate/straighten và cùng viewport transform.
- [ ] Thêm test cho crop không vuông, rotate90 lẻ, straighten và chuyển Before/After.

## Task 4 — AI dò hoặc tạo mask/lớp theo prompt

**Dự kiến file:** `crates/edp-api/src/ai_edit.rs`, `ai_apply.rs`, `ai_verify.rs`, `previews.rs`, `web/src/` phần Ask AI và các module mask liên quan.

- [ ] Phân tích prompt thành mục tiêu ngữ nghĩa và dò mask/lớp hiện có bằng mục tiêu, tên lớp và metadata ngữ nghĩa; không để đường mặc định ép mọi yêu cầu thành `skin`.
- [ ] Hỗ trợ các loại vùng hiện có: `whole`, `skin`, `subject`, `background`, `hair`, `clothes` khi prompt chỉ rõ, nhưng không coi loại vùng là điều kiện duy nhất để tái sử dụng.
- [ ] Nếu tìm thấy mask/lớp phù hợp, tái sử dụng đúng lớp đó; nếu không tìm thấy, tạo một mask/lớp hoàn toàn mới cho mục tiêu.
- [ ] Đặt tên mới theo nội dung prompt để người dùng phân biệt được mục tiêu, không dùng một tên loại chung cho mọi prompt.
- [ ] Với prompt nhiều vùng, dò/tạo từng mask/lớp độc lập và cập nhật đúng lớp tương ứng.
- [ ] Chỉ dùng đường sinh mask phù hợp; nếu mục tiêu chưa có đường sinh, ghi rõ phần implementation cần bổ sung hoặc `PENDING_OWNER`, không gán nhầm mask gần giống.
- [ ] Không tạo mask vùng cho prompt toàn ảnh; không sửa/xóa lớp cũ khi mục tiêu mới không tạo được.
- [ ] Truyền đúng mask vào `ai_verify`, đo Before/After theo vùng được yêu cầu và giữ cảnh báo ngoài vùng.
- [ ] Hiển thị trạng thái đang sinh mask/lỗi không tìm thấy vùng bằng khóa i18n EN/VI hiện có hoặc khóa mới được kiểm tra đầy đủ.

## Task 5 — Test unit/API/web

- [ ] Rust/core: geometry corner/edge, aspect, fit, debounce state nếu có logic thuần, Before cùng output geometry.
- [ ] API/AI: prompt toàn ảnh, từng vùng, nhiều vùng, dò thấy mask cũ, không dò thấy và tạo mask/lớp mới có tên theo prompt, mask không sinh được.
- [ ] Vitest: Crop gesture, 2-second idle behavior, Before không stretch, dò prompt với lớp hiện có, tạo lớp mới có tên phù hợp và không tạo mask cho `whole`.
- [ ] Playwright Chrome/Edge: kéo góc, kéo cạnh, chờ áp Crop, Before/After, prompt vùng và trạng thái sinh mask; axe 0 serious/critical.
- [ ] Không gửi ảnh ra ngoài; giữ guard/CSP/network checks hiện có.

## Task 6 — Tài liệu và kiểm tra cuối

- [ ] Nếu hợp đồng Recipe/API/schema thay đổi, cập nhật working docs v0.16 hoặc bản working tiếp theo, không sửa snapshot v0.15.
- [ ] Cập nhật `docs/ml/mask-ai.md`, `docs/ux/ui-ux.md` và `CLAUDE.md` sau khi code đã khớp spec; ghi rõ `CR-010` và trạng thái `DRAFT - NOT APPROVED`.
- [ ] Chạy validator tài liệu; ghi số thật, không bịa số đo.
- [ ] Chạy typecheck, i18n, Vitest, build, test server liên quan và Playwright thật; ghi kết quả vào tài liệu kết quả CR-010.
- [ ] Rà `git diff --check`, xác nhận không chạm `*-v0.15.md`, không commit.

## Thứ tự thực hiện

1. Task 1.
2. Task 2 và Task 3.
3. Task 4.
4. Task 5.
5. Task 6.

## Trạng thái

- Spec: `DRAFT - NOT APPROVED`.
- Plan: `DRAFT - NOT APPROVED`.
- Chưa bắt đầu code cho CR-010.
- Chờ chủ dự án duyệt spec/plan trước khi thực thi.

## Cập nhật thực thi 2026-12-05

- Đã triển khai Crop/Before: kéo góc giữ tỷ lệ, kéo cạnh tự do, commit sau 2 giây không thao tác, clip phần ngoài khung sau commit, và Before dùng `object-fit: contain`.
- Đã triển khai AI dò mục tiêu semantic từ prompt; ưu tiên layer cùng `mask.type` và tên phù hợp, nếu chưa có thì tạo layer mới có tên vùng; prompt nhiều vùng được tách độc lập.
- Đã thêm test cho crop corner/edge, commit 2 giây, clip crop, dò layer hiện có và tạo layer mới có tên.
- Typecheck web và test Vitest liên quan đã đạt; test Rust `ai_plan` và `ai_apply` liên quan đã đạt.
- Các kiểm tra Playwright thật, axe, build phát hành và xác nhận bằng mắt chưa chạy: `PENDING_OWNER`.
