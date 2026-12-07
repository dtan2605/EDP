# GĐ1d16 — Thẻ Effects và Adjust gọn, dễ hiểu: thiết kế

Ngày: 2026-11-26. Nguồn: chủ dự án (nguyên văn): "hiện tại giao diện vẫn đang khá khó hiểu để xài, ngoài ra các block khi thêm vào thì bị list ra hết khó nhìn ví dụ như bên effect, thiết kế giao diện đảm bảo dễ nhìn dễ dùng giúp tôi". Chỉ `web/`; không đổi Recipe, API, engine. Dùng skill ui-ux-pro-max (quy tắc `progressive-disclosure`, `visual-hierarchy`, `field-grouping`, `whitespace-balance`, `empty-data-state`, `destructive-emphasis`, `avoid-mixed-patterns`). Thực thi theo chỉ dẫn tự chủ 2026-11-20.

## 1. Chẩn đoán (ảnh chụp thật `target/review/g1d16/shots/before-*.png`, 1440×900)
- **Effects:** lưới 26 ô mẫu luôn chiếm hết khung bên phải; hiệu ứng đã thêm nằm **dưới** lưới (phải cuộn); **mỗi hiệu ứng mở bung khoảng 15 điều khiển** (ô bật + ô tên, Move up/Move down/Delete, Opacity, Intensity, Blend, bánh xe màu lớn, Hue/Saturation/Value, các thanh hình dạng, vùng...) → 12 hiệu ứng thành danh sách hàng nghìn pixel. Nhóm mẫu (Sunlight 3 lớp, Backlight 5 lớp...) hiện thành từng lớp kỹ thuật ("Sunlight shade").
- **Adjust:** "Quick command" ở trên cùng, nút "Remove" đứng một mình không giải thích, rồi mới tới các nhóm thanh; nhóm nào cũng mở.

## 2. Thẻ Effects (mới)
Thứ tự từ trên xuống:
1. **Đầu thẻ:** tiêu đề "Effects on this photo" + số đếm "(n/12)" và nút chính **"+ Add effect"** (đầy 12 thì tắt, có dòng giải thích).
2. **Danh sách hiệu ứng đã thêm** (theo thứ tự áp, mới nhất ở cuối), **mỗi mục là một dòng gọn (khoảng 44 px)**: nút mắt bật/tắt (`aria-pressed`), biểu tượng, tên (cắt bớt nếu dài), chữ phụ nhỏ (với nhóm: "3 layers"; với hiệu ứng đơn: kiểu hòa trộn bằng chữ thường hoặc bỏ trống), mũi tên mở. **Accordion: chỉ một mục mở một lúc**; mục vừa thêm tự mở; chọn núm trên ảnh cũng mở mục đó.
   - **Nhóm mẫu** (Sunlight, Backlight, Leaf light, Window light, Light shafts) hiện **một dòng cho cả nhóm**. Mở ra: thanh **Strength**, **8 nút hướng** (đang có ở `LookControls`), nút **Remove** (xóa cả nhóm), và mục thu gọn "Fine-tune layers" liệt kê các lớp bên trong dạng dòng gọn lồng (mở được từng lớp như hiệu ứng đơn). Nút mắt của nhóm bật/tắt cả nhóm.
   - **Hiệu ứng đơn** mở ra: **phần chính** = thanh **Strength** (`intensity`) + các điều khiển vị trí/góc thiết yếu của loại đó (ví dụ `angle`, hoặc `x`/`y`; tối đa 2 thanh, theo bảng `essentialFields` mỗi loại) + ô màu nhỏ (bấm mở bánh xe màu và Hue/Saturation/Value trong một ngăn bật lên ngay dưới, đóng được); **"More settings"** (thu gọn): Opacity, Blend, các thanh hình dạng còn lại, vùng giới hạn, "Lit areas only", đổi tên; **chân mục**: nút biểu tượng Move up / Move down (có `aria-label`), Reset, và **Delete** màu nguy hiểm tách riêng bên phải.
3. **Trạng thái trống** (chưa có hiệu ứng): câu hướng dẫn "Add light or a look to your photo." + 4 lối tắt phổ biến (Sunlight, Backlight, Vignette, Background blur) + nút "+ Add effect".
4. **Bộ chọn mẫu** ("+ Add effect"): **ngăn bật lên phủ trong khung thẻ** (không đẩy danh sách), có tiêu đề, nút đóng, ô tìm theo tên (lọc ngay), hai nhóm **Light** và **Look**; mỗi mẫu là ô có biểu tượng, tên và **một dòng mô tả ngắn** (ví dụ Sunlight: "Warm sun from one side"; VI: "Nắng ấm chiếu từ một phía"). Chọn xong ngăn đóng, mục mới mở trong danh sách. `Esc` đóng; bẫy tiêu điểm khi mở; trả tiêu điểm về nút.
5. Lưới 26 ô cố định **bỏ khỏi thẻ** (chỉ còn trong bộ chọn).

## 3. Thẻ Adjust (mới)
1. **Thẻ "Remove objects"** ở trên cùng, khung riêng: tiêu đề, một dòng hướng dẫn ("Paint over a spot to remove it. Flat areas are instant, detailed areas take about 10 s."), nút bật **Remove** (khi bật: nhãn "Painting… click to stop", viền nhấn), cỡ cọ, danh sách vật thể đã xóa (giữ như GĐ1d15) — chỉ hiện khi có.
2. **Các nhóm thanh** (Basic, Tone, Color, HSL, Color grading, Detail...): **Basic mở, các nhóm khác thu gọn mặc định** (người dùng mở thì nhớ như hiện có), mỗi tiêu đề nhóm có chấm "đã chỉnh" (đang có) và **một dòng mô tả ngắn** dưới tiêu đề khi mở ("Brightness and white balance", "Contrast and light/dark areas"...).
3. **"Quick command" chuyển sang thẻ Ask AI**, đặt cuối thẻ trong mục thu gọn "Quick command (works offline)". Thẻ Adjust không còn ô lệnh.

## 4. Chung
- Khoảng cách: 16 px giữa các khối, 8 px trong khối; dòng danh sách tối thiểu 40 px cao, vùng bấm ≥ 32 px (máy tính) — theo quy tắc `touch-density` cho giao diện chuột.
- Không đổi màu chủ đạo, phông chữ; i18n EN/VI đối xứng cho mọi chuỗi mới.
- Bàn phím: dòng danh sách là nút mở/đóng (`aria-expanded`), mũi tên lên/xuống di chuyển giữa các dòng; Delete có `aria-label` chứa tên hiệu ứng.

## 5. Tiêu chí
1. Ảnh chụp 1440×900 sau khi thêm Sunlight, Backlight, Leaf light, Window light (12 lớp): **toàn bộ danh sách hiệu ứng nằm gọn trong khung thẻ không cần cuộn** (4 dòng nhóm, đều thu gọn trừ mục đang mở), so với trước phải cuộn hàng nghìn pixel.
2. Vitest đạt toàn bộ (cập nhật test cũ chỉ vì cấu trúc đổi, ghi lý do); thêm test accordion, bộ chọn (lọc, Esc, tiêu điểm), nhóm một dòng, trạng thái trống, Quick command ở thẻ Ask AI.
3. Playwright thật (Chrome) các bài hiệu ứng, nhóm, AI, xóa vật thể (`d10`, `d10c`, `d10d`, `d12`, `d13`, `d14`, `d15`, `d6c4` lệnh) đạt sau khi cập nhật cách tìm điều khiển; axe không có lỗi serious/critical ở thẻ Effects (có và không có hiệu ứng, bộ chọn mở) và thẻ Adjust.
4. Chủ dự án duyệt bằng mắt (`PENDING_OWNER`).
