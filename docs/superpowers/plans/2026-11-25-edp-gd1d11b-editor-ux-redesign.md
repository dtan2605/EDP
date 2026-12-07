# GĐ1d11b — thiết kế lại bố cục Editor: plan thực thi

Spec: [2026-11-25-edp-gd1d11b-editor-ux-redesign-design.md](../specs/2026-11-25-edp-gd1d11b-editor-ux-redesign-design.md). Chỉ sửa `web/`; không đổi Rust, API, Recipe, engine, hành vi chỉnh sửa. Người thực hiện: Haiku theo từng task, trợ lý duyệt và chạy e2e.

## Ràng buộc chung
- Giữ mọi tên truy cập được (aria-label, tên vai trò) đang được e2e dùng trừ khi task nói đổi; điều hướng giữa các thẻ không được làm mất trạng thái chỉnh sửa (các thành phần của thẻ ẩn vẫn gắn trong DOM hoặc trạng thái nằm ở `EditorWorkspace`, không ở thẻ).
- Mọi chuỗi mới có khóa i18n EN và VI cùng lúc; tương phản ≥ 4,5:1 (token ở `styles/tokens.css`, kiểm bằng `tools/web/check_contrast.cjs`); đích bấm ≥ 40 px (44 px ở `pointer: coarse`); vòng tiêu điểm rõ; `prefers-reduced-motion` tôn trọng.
- Không thêm gói npm.

## Task 1: khung Editor toàn màn hình
- Ở trang Editor (bước ③ `/images/:id/result`) vỏ trang không chiếm chỗ: đầu trang và thanh quy trình thu thành một **thanh trên** cao ~48 px duy nhất chứa: liên kết "← Library", tên ảnh, nút **Before/After** (bật giữ, `aria-pressed`, phím `\` vẫn hoạt động), Undo, Redo, trạng thái lưu ("Saved · revision N"), nút Export (liên kết sang bước ④). Giữ khả năng quay lại các bước ①②④ (menu nhỏ hoặc liên kết "Steps").
- Bố cục lưới: `grid-template-columns: minmax(0,1fr) 380px` (≥ 1280 px), 340 px (1024–1279), dưới 1024 px bảng thành ngăn dưới ảnh. Khung ảnh cao `100dvh − thanh trên`, ảnh chiếm ≥ 60% diện tích khung nhìn ở 1440×900. Bảng phải có cuộn riêng; trang không cuộn.
- Thanh phóng và dải trạng thái nổi trên ảnh: thanh phóng giữ ở góc dưới trái; thêm chip "Editing: Whole photo / Skin / ..." ở góc trên trái ảnh.

## Task 2: bảng bên phải dạng 5 thẻ
- Thành phần mới `InspectorTabs` (`role="tablist"`, mũi tên trái/phải, Home/End, `Alt+1..5` chuyển thẻ): **Ask AI**, **Adjust**, **Regions**, **Effects**, **History** (EN; VI: "Hỏi AI", "Chỉnh", "Vùng", "Hiệu ứng", "Lịch sử"). Thẻ mặc định khi mở: Ask AI; thẻ cuối dùng được nhớ trong `localStorage` (try/catch). Mỗi thẻ có `role="tabpanel"`, cuộn riêng; thẻ không chọn ẩn bằng `hidden` nhưng vẫn gắn (giữ trạng thái).
- Phân bổ nội dung hiện có (không viết lại thành phần, chỉ sắp xếp lại):
  - **Ask AI**: `ModeSwitch` (đổi nhãn thành "Ask AI" | "Manual command"), dòng "Theme: X · Change" (liên kết sang bước ②), `AiPanel` hoặc `CommandBox`; thêm hàng **gợi ý một chạm** (chip) dưới ô nhập (xem Task 3).
  - **Adjust**: `ControlsPanel` trừ khối Effects; nhóm **Essentials** luôn mở gồm Exposure, Contrast, Highlights, Shadows, Temp, Vibrance, Saturation (nhóm/ thanh hiện có Basic, Tone, Color: sắp lại cho khớp, giữ tên khóa recipe), nhóm nâng cao đóng sẵn dưới tiêu đề "More": Tone curve, Color mixer (HSL), Color grading, Detail; dòng hướng dẫn "Start with Essentials. Everything else is under More."
  - **Regions**: `ScopeBar` (thẻ chọn lớn, biểu tượng lucide có sẵn trong dự án, chữ rõ), nút "Show region", `RegionPanel`, `MaskTools`, các gợi ý/ cảnh báo vùng hiện có.
  - **Effects**: `EffectsPanel`. Lưới mẫu theo hai nhóm "Light" và "Look" (dùng `EFFECT_PRESETS[].group`), thẻ chọn mẫu rõ; thẻ hiệu ứng hiện có hiển thị bên dưới.
  - **History**: `HistoryPanel` (luôn gắn; nút Lịch sử cũ trên thanh công cụ chuyển sang chọn thẻ này).
- Chuyển thẻ khi người dùng chọn vùng ở bất kỳ nơi nào: chọn phạm vi khác "Whole" ở thẻ nào đó không tự đổi thẻ; nhưng khi áp đề xuất AI có `scope` khác whole thì không đổi thẻ (giữ nguyên).

## Task 3: ô Ask AI nổi dưới ảnh và gợi ý
- Ô nhập "What do you want to change?" nổi ở giữa dưới ảnh (cùng trạng thái với `AiPanel`: gõ ở đây hay ở thẻ đều được; gửi bằng Enter), chỉ hiện khi chế độ Ask AI và Editor sẵn sàng; không che thanh phóng.
- Hàng chip gợi ý (tối đa 5): chọn từ danh sách cố định theo **báo cáo ảnh** nếu có (`AiEditResult.report` chưa có trước khi gọi, nên chip chỉ dựa trên nhãn có sẵn ở trình duyệt: ví dụ đọc `Recipe` hiện tại và `estimate`; nếu không có dữ liệu thì dùng bộ mặc định): mặc định "Brighten", "Warmer", "Make skin glow", "Blur the background", "Cinematic look". Bấm chip = điền vào ô và gửi (một chạm). Chip là câu mẫu gửi cho AI như câu người dùng gõ, không phải hành động cố định.

## Task 4: kiểu dáng và cỡ chữ
- `tokens.css`: `--fs-sm` 14px giữ cho chú thích; nhãn thanh và nội dung 15px; tiêu đề nhóm 14px đậm vừa chữ hoa nhỏ; hàng thanh cao ≥ 40px; khoảng cách giữa nhóm 12–16px; viền nhóm nhẹ; giữ nền xám trung tính và một màu nhấn. Không đổi giá trị tương phản đã đạt.
- Mô tả bằng ảnh chụp trước/sau (`target\review\g1d11\shots`, do trợ lý chụp).

## Task 5: kiểm thử
- Vitest: `InspectorTabs` (chọn thẻ, mũi tên, Home/End, Alt+số, nhớ thẻ, trạng thái giữ khi đổi thẻ), logic gợi ý chip, `Editing:` chip, thanh trên (Before/After `aria-pressed`, Undo/Redo). Toàn bộ Vitest cũ phải đạt (sửa test chỉ khi bố cục đổi, ghi lý do).
- `npx tsc --noEmit -p .` sạch; `npm run build` sạch.

## Task 6 (lượt riêng): sửa e2e
- Thêm helper `openTab(page, name)` ở `web/e2e/helpers.ts` và cập nhật các spec Editor (`d6c1`, `d6c2a`, `d6c2b`, `d6c3a`, `d6c3b`, `d6c3b2`, `d6c3c`, `d6c4`, `d7a`, `d7b`, `d8a`, `d9a`, `d10`, `d10d`) chỉ ở chỗ cần chuyển thẻ hoặc đổi cách chọn điều khiển; KHÔNG sửa khẳng định số đo. Trợ lý chạy e2e.

## Tiêu chí hoàn thành
Vitest, tsc, build sạch; e2e Editor cũ đạt (Chrome và Edge, RAW thật); axe 0 lỗi nghiêm trọng ở cả năm thẻ; không cuộn ngang ở 1024, 1280, 1440, 1920; ảnh chiếm ≥ 60% khung nhìn ở 1440×900; duyệt bằng mắt của trợ lý (ảnh chụp) và chủ dự án (`PENDING_OWNER`).
