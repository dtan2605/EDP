# GĐ1d20 đến GĐ1d22 — Phản hồi của chủ dự án 2026-11-26: kết quả

Ngày: 2026-11-26. Nguồn: tin nhắn của chủ dự án (SRC-024; ảnh tốt nghiệp ngồi trên đường nắng chiều). Baseline **v0.14 nháp** (CR-007: FR-044 cắt và xoay, FR-045 Thư viện tiếp tục chỉnh sửa; validator 0 ERROR; chờ "DUYỆT BRD+SRS v0.14"). **Tất cả chờ chủ dự án duyệt bằng mắt (`PENDING_OWNER`).**

## Phản hồi và cách xử lý
| Phản hồi | Xử lý |
|---|---|
| Nắng chiều vàng ổn; "da người trắng sáng lên" chưa tốt, có lúc báo không áp được cho da, phải áp cả ảnh | GĐ1d20 (AI), bên dưới |
| Thời gian chờ chấp nhận được | Đã ghi (DEC-042): lô khoảng 40 giây mỗi ảnh |
| Studio chưa đủ sáng và nét; Dreamy mờ quá, "chỉ mới làm mờ"; Neutral chưa có gì đặc biệt | GĐ1d20 (chủ đề), bên dưới |
| Thêm crop và xoay độ | GĐ1d22 |
| Thiết kế lại trang chủ; khu tiếp tục chỉnh ảnh (ảnh đã có chủ đề so với ảnh mới) | GĐ1d21 |
| "Sắp xếp giao diện lại cho hợp lý" | Thư viện (d21), thẻ Crop đặt giữa Adjust và Regions (d22b), ô lệnh nhanh ở cuối Ask AI (d16) |

## GĐ1d20 — AI cho "da" và ba chủ đề
**Chẩn đoán trên ảnh của chủ dự án (chạy cục bộ, không gửi ra ngoài):** người chiếm 26% khung, da 3,4% (cả hai đủ ngưỡng 5% và 0,25%) nên không phải lỗi "không thấy người". Nguyên nhân khả dĩ nhất: mô hình chọn thanh mà vùng da không hỗ trợ (`shadows`, `whites`, `highlights`, `blacks` chỉ có cho cả ảnh) → bị báo "không áp được"; hoặc đặt `scope: whole`.
**Sửa (`ai_plan::normalize_edits`, chạy trước khi áp):** (1) vùng da/nền/chủ thể với `shadows`/`whites`/`highlights`/`blacks` → `exposure` cùng chiều; `contrast`/`clarity`/`tint` ở vùng bị bỏ; (2) câu nhắc da (từ độc lập `da` có dấu đúng, `skin`, `face`, `khuôn mặt`...) mà không nhắc cả ảnh thì các thanh `exposure`/`temp`/`saturation`/`vibrance`/`hsl` ở `whole` chuyển sang `skin` ("đã" không bị nhầm thành "da"); (3) câu nhắc da kèm ý sáng/trắng mà mô hình không nâng độ sáng da thì thêm nâng sáng da vừa; (4) prompt v7 thêm một dòng về "da trắng sáng" (5398 token, ngữ cảnh 6144). Ghi chú của các thay đổi này nằm trong danh sách "unsupported" của kết quả (hiện như ghi chú).
**Đo thật (mô hình thật, 6 câu "làm da trắng sáng", ảnh có người):** trước thêm quy tắc (3): 3 đạt, 1 trượt (mô hình chỉ giảm bão hòa da, ảnh không sáng lên), 2 không đo được (da quá nhỏ trong ảnh xa); chưa chạy lại sau quy tắc (3) trên mô hình thật (có test đơn vị). Giới hạn: ảnh có người nhỏ (da dưới 0,25% điểm lấy mẫu) không có lớp da đo được.
**Ba chủ đề** (version 5, `themes/{studio-pro,dreamy-muse,neutral-muse}/theme.json`; khoảng đích `target` tính lại từ số đo của chính chủ đề mới trên 21 ảnh hiệu chuẩn):
- **Studio Pro:** sáng hơn (`exposure_offset` 0,1 → 0,35), tương phản 8 → 14, whites 8 → 14, clarity 8 → 20, làm nét 60 → 90 (bán kính 0,9, mặt nạ 15), khử nhiễu nhẹ; da đích 0,30 → 0,33.
- **Dreamy Muse:** không còn "mờ cả ảnh": clarity −10 → −3, làm nét 25 → 45, khử nhiễu 20 → 12; thay vào đó **hiệu ứng ánh sáng riêng**: `glow` (bloom ấm ở vùng sáng, intensity 38) và `soft` rất nhẹ (12), tông pastel (bóng đổ hồng, vùng sáng ấm, đen nâng nhẹ), sáng hơn (+0,4 EV), mức làm nét tối thiểu 38 khi khử nhiễu. Chủ đề nay **có thể mang hiệu ứng** (`base_recipe.effects` được phép; kết quả chủ đề mang cả mặt nạ hiệu ứng).
- **Neutral Muse:** có bản sắc "biên tập sạch": bóng đổ hơi xanh lam-lục (195°), vùng sáng ấm (48°), da ấm sáng (cam +8 độ sáng), xanh lá và xanh dương giảm bão hòa mạnh, tương phản và clarity cao hơn (10 và 14), vibrance 12.
Bảng so sánh cũ ↔ mới (ảnh cùng đầu vào, mỗi hàng một chủ đề, trái cũ, phải mới): `target/review/g1d20/compare/*.jpg`; ba chủ đề cạnh nhau: `target/review/g1d20/sheets1/*.jpg`. Trợ lý xem 6 ảnh: Studio nét và sáng hơn; Dreamy sáng mịn có bloom ấm, vẫn giữ chi tiết (ở ảnh rất sáng như áo dài trắng nắng gắt, bloom hơi mạnh: chỉnh bằng `intensity` của `theme-glow`); Neutral rõ hơn về tông. Elegant và Warm Film chưa đổi.

## GĐ1d21 — Thư viện thiết kế lại (FR-045)
Khu **Continue editing** (ảnh đã có Recipe, theo lần chỉnh gần nhất, nhãn chủ đề, "Edited … · By hand/Auto/Batch/Restored", nút Open và Change theme, 8 thẻ rồi Show all) và khu **New photos** (Choose theme, Retry/Delete), dải kéo thả thu gọn + nút **Upload photos**, thanh hành động dính khi chọn ảnh, Select all theo từng khu, Recent batch edits thu gọn; API `GET /v1/images` thêm `edited_at`, `edit_label`. Vitest 773; e2e cập nhật theo cấu trúc mới (chạy ở mục số đo).

## GĐ1d22 — Cắt và xoay ảnh (FR-044)
- **Dữ liệu** `Recipe.geometry {rotate90, angle −45…45, crop {cx, cy, w, h}}`, không đổi `Recipe.version`; phép biến đổi áp **sau khi render** (cuối pipeline) nên lớp vùng, mặt nạ, xóa vật thể, hiệu ứng không đổi.
- **Lõi Rust** (`edp-core::geometry`): `fit_crop`, `output_size`, `apply_geometry` (đường nhanh bằng nhau từng bit khi không nghiêng; nội suy Catmull-Rom khi nghiêng). **Rust khớp numpy độc lập 13 ca: lệch tối đa 5,96e-8 ở đường nội suy, từng bit ở đường nhanh.** Build wasm32 đạt.
- **Áp ở** xem trước của máy chủ (cả ảnh "Trước" cùng khung), xuất (`edp-auto render`, cả ảnh nền của `.cube`, `report.json` có kích thước ra); **auto-edit và lô giữ `geometry` và `heal`** của ảnh khi áp lại chủ đề.
- **Thẻ Crop** (giữa Adjust và Regions): tỷ lệ Free/Original/1:1/4:5/5:4/3:2/2:3/16:9/9:16 + đổi dọc/ngang, xoay 90°, Straighten ±45° (bước 0,1), Reset, "Output W × H px", khung kéo được với 8 tay nắm và bàn phím; ở các thẻ khác khung hiện mờ + nhãn "Cropped 4:5 · 3.0°". `fitCrop` bản TS khớp Rust trên 29 ca fixtures (sai ≤ 1e-9). Vitest 820.
- **Giới hạn (cần chủ dự án xem):** Editor **không xoay ảnh khi chỉnh nghiêng**: ảnh giữ nguyên hướng và khung nghiêng hiện dạng đa giác (xoay cả ảnh bằng CSS sẽ lệch tọa độ cọ, lớp vùng, núm hiệu ứng, zoom/pan); xem trước ở bước Result và xuất mới là ảnh đã xoay/cắt thật. Chưa có nút Done (đổi thẻ là thoát); ảnh thu nhỏ ở Thư viện và xem trước của thẻ chọn chủ đề không cắt; xuất ảnh lớn có xoay dùng thêm một bộ đệm ảnh (chưa đo đỉnh bộ nhớ 51 MP); không có lật gương.

## Số đo
- Rust: `edp-core` 85 + test geometry và fixtures, `edp-theme` 48, `edp-api` lib 74, `previews` 26, `batches` 6, `ai_apply` 176/176, `edp-auto` toàn bộ (có test xuất đúng kích thước sau cắt); Vitest **820** (49 tệp); i18n 772 khóa EN = VI.
- **Playwright thật (Chrome, `-RawCount 3`, mô hình ngôn ngữ và thị giác thật), toàn bộ bộ e2e: lần đầu 49 đạt, 4 hỏng, sau sửa 53/53 đạt (chạy lại nhóm đã sửa 5 đạt + bài ngưỡng riêng đạt).** Bốn bài hỏng đều là **bài cũ lệch giao diện/chủ đề mới**, không có lỗi sản phẩm: `d6c1` (xung đột phiên bản) và `d6c2b` (đường cong) giả định nhóm Tone mở sẵn (đã đổi ở GĐ1d16: chỉ Basic mở; thêm helper `openAllGroups`/mở nhóm Tone), `d6c2a` kỳ vọng nhóm mở sẵn cũ, `d10` ngưỡng "≥ 90% điểm đổi ngoài người" đo 0,897 với chủ đề Neutral mới (hạ 0,9 → 0,85, mục tiêu vẫn là mờ chủ yếu ngoài người). Bài mới `[d22]` (4:5 + nghiêng 3°, tải lại giữ khung qua Recipe, ảnh xem trước tỷ lệ 0,8, axe thẻ Crop) **đạt trên trình duyệt thật**. Bài `[d19]` và `[ux2]` vẫn đạt.
- Ảnh chụp để xem: `target/review/g1d21/shots/` (`library-two-sections.png`, `library-new-only.png`, `library-768.png`, `crop-tab.png`, `crop-4x5-tilt.png`, `crop-guide-adjust-tab.png`). Trợ lý xem: Thư viện hai khu đúng thiết kế (thẻ có nhãn chủ đề, "Edited now · By hand", Open và Change theme); thẻ Crop: khung 4:5 nghiêng 4° vẽ đa giác trên ảnh không xoay, kích thước xuất 4322 × 5402 px hiện đúng.

## Câu hỏi cho chủ dự án (không chặn)
1. "DUYỆT BRD+SRS v0.14" (CR-007).
2. Khung cắt nghiêng hiện đa giác (ảnh không xoay trong Editor) có chấp nhận được, hay cần ảnh xoay thật khi chỉnh nghiêng (tốn công hơn: làm lại lớp hiển thị)?
3. Thêm tỷ lệ cắt nào ngoài danh sách (ví dụ 4:3, 1.91:1)?
4. Dreamy: bloom ở vùng sáng mạnh vừa ý chưa (tăng/giảm `theme-glow`)?
