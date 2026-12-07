# GĐ1d16 — Thẻ Effects và Adjust gọn, dễ hiểu: kết quả

Ngày: 2026-11-26. Spec: [2026-11-26-edp-gd1d16-editor-panels-clarity-design.md](../superpowers/specs/2026-11-26-edp-gd1d16-editor-panels-clarity-design.md). Chỉ `web/`; không đổi Recipe, API, engine. **Chờ chủ dự án duyệt bằng mắt (tiêu chí 4 `PENDING_OWNER`).**

## Đã làm
- **Effects:** đầu thẻ "Effects on this photo (n/12)" + nút **+ Add effect**; danh sách hiệu ứng là **dòng gọn** (nút mắt, biểu tượng, tên, chữ phụ, mũi tên), **accordion** (một dòng mở một lúc; mục vừa thêm tự mở). **Nhóm mẫu** (Sunlight, Backlight, Leaf light, Window light, Light shafts) là **một dòng** ("3 layers"); mở ra: 8 nút hướng, Strength, **Remove group**, "Fine-tune layers" (lớp bên trong dạng dòng lồng). Hiệu ứng đơn: phần chính (Strength + tối đa 2 điều khiển vị trí/góc theo `ESSENTIAL_FIELDS`, ô màu nhỏ mở bánh xe màu), "More settings" thu gọn, chân mục (Move up/down, Reset, Delete). **Trạng thái trống**: câu hướng dẫn + 4 lối tắt (Sunlight, Backlight, Vignette, Background blur). **Bộ chọn mẫu** là ngăn phủ (`.fx-picker`, `role=dialog`): ô tìm, nhóm Light và Look, mỗi mẫu có một dòng mô tả; Esc đóng, giữ tiêu điểm. Lưới 26 ô cố định bỏ khỏi thẻ.
- **Adjust:** khung **Remove objects** ở trên cùng (tiêu đề, một dòng hướng dẫn, nút Remove); **chỉ nhóm Basic mở mặc định**, mỗi nhóm có một dòng mô tả; **Quick command chuyển về cuối thẻ Ask AI** (mục thu gọn).
- Tệp chính: `web/src/editor/EffectPicker.tsx` (mới), `EffectCard.tsx`, `EffectsPanel.tsx` (viết lại), `effectsEdit.ts` (`ESSENTIAL_FIELDS`, `lookOf`, `lookMembers`, `lookEnabled`, `setLookEnabled`), `RetouchPanel.tsx`, `ControlsPanel.tsx`, `useGroupState.ts`, `EditorWorkspace.tsx`, `components.css`, i18n EN/VI (khoảng 60 khóa).
- Sau khi xem ảnh chụp: thêm mũi tên ▸/▾ cho "Fine-tune layers" và "More settings" (trông như chữ thường); mũi tên ẩn khỏi tên truy cập (`content: '▸ ' / ''`).

## Số đo (lệnh đã chạy)
- **Vitest:** 44 tệp, **746 passed** (0 hỏng), `npx vitest run --maxWorkers=2`, chạy lại sau sửa CSS.
- **Playwright thật (Chrome, `-RawCount 3`)**, grep các bài hiệu ứng, nhóm, AI, xóa vật thể, ảnh chụp: lần đầu **22 passed, 2 failed** (27,0 phút). Hai bài hỏng là **test cũ lệch giao diện mới**: `[d14] Window light` chưa mở bộ chọn trước khi bấm mẫu; `d8a` khẳng định ô lệnh ẩn ở thẻ Ask AI (nay ô lệnh nằm ở đó theo spec 3.3). Sửa test, chạy lại nhóm `Window light|AI th`: **7 passed** (8,7 phút).
- **Tiêu chí 1 (ảnh chụp 1440×900, thêm Sunlight, Backlight, Leaf light, Window light = 12 lớp):** danh sách là **4 dòng nhóm**, dòng đang mở (Window light) hiện hướng và Strength; **toàn bộ nằm gọn trong khung thẻ, không cần cuộn** (ảnh `target/review/g1d16/shots/after-effects-many.png`, khung thẻ cao khoảng 640 px). Trước: mỗi hiệu ứng mở khoảng 15 điều khiển, phải cuộn hàng nghìn pixel (`before-*.png`).
- **axe:** `d10` đạt; bài `[ux2]` kiểm axe ở thẻ Effects trống, bộ chọn mở, 12 lớp và thẻ Adjust: **lần đầu hỏng** (`label-content-name-mismatch`: chữ mô tả nằm trong nút bộ chọn, lỗi thật); sửa (mô tả ra ngoài nút, phủ bằng CSS, `aria-describedby`); chạy lại **1/1 đạt, 0 serious/critical** (2026-11-26).

## Giới hạn
- Không có nghiên cứu người dùng; bố cục, chữ mô tả, bản dịch tiếng Việt là đề xuất của trợ lý.
- Chỉ Chrome; Edge chưa chạy lại.
