# Đặc tả UI/UX — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp. Đây là đặc tả hành vi và bố cục ở mức wireframe, chưa phải thiết kế hình ảnh (màu, font, logo chờ quyết định riêng). Chỉnh vùng nhỏ hỗ trợ cả hai cách (DEC-013): **chọn vùng (da/nền/chủ thể) rồi dùng slider**, và **lệnh bằng câu chữ**. Lệnh câu chữ được hiểu bằng bộ từ khóa cục bộ (DEC-016); mục 4.1 mô tả giao diện.

## 1. Luồng người dùng chính

```
Tải ảnh RAW → (xử lý nền, hiển thị tiến độ) → Chọn chủ đề → Xem kết quả tự động
   → Tinh chỉnh toàn cục (slider) → [tùy chọn] Chỉnh vùng (Da / Nền / Chủ thể) → Xuất file
```

## 2. Màn hình

### 2.1 Thư viện (Library)
- Lưới thumbnail, trạng thái từng ảnh (đang xử lý / sẵn sàng / lỗi).
- Nút tải lên: kéo-thả nhiều tệp, hiển thị tiến độ. Báo ngay nếu định dạng không hỗ trợ hoặc quá lớn.
- Mở ảnh sẵn sàng vào Editor. Ảnh lỗi hiển thị mã lỗi dễ hiểu và gợi ý (ví dụ model chưa hỗ trợ).

**GĐ1d6a đã cài (spec `docs/superpowers/specs/2026-11-15-edp-gd1d6a-web-library-design.md`, kết quả `docs/gd1/GD1d6a-results.md`):** ứng dụng `web/` (React 19, TypeScript, Vite) do `edp-api` phục vụ cùng nguồn gốc. Có: màn Đăng nhập (một thông điệp chung khi sai, ô mật khẩu được xóa), màn ép đổi mật khẩu tạm, Thư viện (tải nhiều RAW bằng kéo-thả hoặc chọn tệp, tiến độ từng tệp, tối đa 3 tệp tải song song, tệp không phải RAW hoặc quá lớn bị từ chối riêng kèm lý do, lưới thumbnail với trạng thái bằng chữ và biểu tượng, chọn một hoặc tất cả, xóa có hộp xác nhận mà nút mặc định là Hủy, "Thử lại" cho ảnh lỗi, "Tải thêm", làm mới chỉ các ảnh đang chờ hoặc xử lý mỗi 3 giây và dừng khi hết, biểu ngữ khi mất kết nối), **thanh quy trình 4 bước** ở trên cùng (① Tải ảnh hiện tại, ② chọn chủ đề, ③ chỉnh, ④ xuất: mờ, không bấm được, ghi "Sắp có" cho đến d6b đến d6d), nút chuyển **EN | VI** (lưu theo trình duyệt, mặc định tiếng Anh) và menu tài khoản. Hệ thiết kế: nền tối xám trung tính (R=G=B) để không ngả màu khi đánh giá ảnh, một màu nhấn, biến ở `web/src/styles/tokens.css` (giá trị là **đề xuất của trợ lý**, chờ chủ dự án duyệt bằng mắt). **Chưa có:** Editor, chọn chủ đề, hộp thoại xuất, quản trị tài khoản (d6b trở đi).

### 2.1b Danh sách ảnh đã chỉnh (Review list) — sau xử lý hàng loạt (DEC-010, UXP-004)

1. Người dùng chọn nhiều ảnh trong Thư viện, chọn một chủ đề, bấm **Auto edit**. Mỗi ảnh chạy thành job; hiển thị tiến độ tổng và từng ảnh.
2. Khi xong, hiển thị danh sách ảnh đã chỉnh dạng lưới, mỗi ô có ảnh kết quả, chủ đề đã dùng và dấu hiệu ảnh cần chú ý (ví dụ cháy sáng, đoán WB kém, lỗi).
3. Người dùng chọn các ảnh muốn tinh chỉnh; mở từng ảnh vào Editor. Có thể xuất cả lô mà không cần tinh chỉnh.
4. Xuất hàng loạt dùng cùng một cấu hình xuất cho cả lô; kết quả nén thành một tệp để tải.
5. Đổi chủ đề cho cả lô hoặc cho các ảnh đã chọn mà không mất lịch sử Recipe cũ.

### 2.2 Chọn chủ đề (Theme picker)
- Lưới thẻ chủ đề, mỗi thẻ có preview áp lên **chính ảnh của người dùng** (render proxy nhỏ) hoặc ảnh mẫu khi chưa kịp render.
- Chọn một thẻ để áp lên ảnh; có thể đổi chủ đề sau, Recipe cũ vẫn nằm trong lịch sử để quay lại.

**GĐ1d6b đã cài** (spec `docs/superpowers/specs/2026-11-16-edp-gd1d6b-theme-export-design.md`, kết quả `docs/gd1/GD1d6b-results.md`): bước ② ở `/images/:id/theme` có 5 thẻ chủ đề có sẵn (nhóm radio, bàn phím được), mỗi thẻ là **ảnh xem trước ~640 px trên chính ảnh của người dùng** do máy chủ render (auto-edit của chủ đề chạy trên proxy, không lưu gì); xem trước chậm (khoảng 9 s mỗi thẻ, năm thẻ ra lần lượt theo từng đợt) nên thẻ chờ có khung kèm chữ "Rendering preview…", đổi thành "Still working…" sau 20 s, lỗi có Thử lại; chọn được ngay khi xem trước chưa xong. **Apply theme** chạy auto-edit (job, 6 đến 24 s, thanh trạng thái `aria-live`), xong thì sang bước ③; ảnh đã có chỉnh tay thì hộp xác nhận "Replace manual edits?" (nút mặc định Hủy) rồi gửi lại với `force`. Chưa có chủ đề cá nhân.

Trong danh sách chủ đề có hai nhóm: **chủ đề có sẵn** (5 chủ đề của hệ thống) và **chủ đề của tôi** (chủ đề cá nhân, chỉ mình thấy). Chủ đề của tôi có thể đổi tên, sửa, xóa.

### 2.3 Editor

**GĐ1d6b đã cài bước ③ "Xem kết quả" dạng ảnh máy chủ:** `/images/:id/result` hiện ảnh xem trước lớn ~1280 px do máy chủ render đầy đủ Recipe đã lưu (lần đầu khoảng 37 s; trong lúc chờ hiện thumbnail 320 px làm ảnh tạm kèm chữ chờ), nút **Before/After** (`aria-pressed`; "Before" là Recipe rỗng với phơi sáng chuẩn hóa tự động), chủ đề, version chủ đề và revision, liên kết **Change theme** và **Export**. Từ GĐ1d6c1 đây là **phương án dự phòng** (`ServerPreview`) khi trình duyệt không có WebGPU hoặc động cơ WASM lỗi.

**GĐ1d6c1 đã cài (Editor cơ bản; spec `docs/superpowers/specs/2026-11-16-edp-gd1d6c1-editor-basic-design.md`, kết quả `docs/gd1/GD1d6c1-results.md`):** cũng ở `/images/:id/result`, bước ③ là Editor. Giao diện gồm khung ảnh canvas do **WASM và WebGPU trong trình duyệt** vẽ (động cơ `Editor` của `edp-wasm`: tải `proxy.f16` 1800 px và mặt nạ da, người từ `GET /v1/images/{id}/masks` một lần, rồi render lại Recipe đầy đủ, **kể cả lớp vùng, nên khớp ảnh xuất**), và bảng điều khiển ba nhóm: **Cơ bản** (phơi sáng; cân bằng trắng chọn chế độ As shot, Manual hoặc Auto kèm Kelvin và tint, giá trị ban đầu của Manual lấy từ ước lượng chạy ngay trong trình duyệt bằng `edp-analyze::estimate_wb`, giống bản native; Auto báo "Not enough neutral areas" khi không đủ điểm trung tính), **Tông** (contrast, highlights, shadows, whites, blacks), **Màu** (vibrance, saturation). Mỗi thanh kéo: nhập số, mũi tên, nhấp đúp để về mặc định (mục 3). Thanh trên cùng: **Undo**, **Redo** (`Ctrl/Cmd+Z`, `Shift+Ctrl/Cmd+Z`, `Ctrl+Y`), **Reset to auto** (khôi phục revision `auto` mới nhất qua API khôi phục, tạo revision `restore:N`), **Before/After** (nút `aria-pressed`, hoặc **giữ phím `\`**; **chỉnh bất cứ gì (kéo, nhập số, Undo, Redo, Restore, Reset) tự tắt Before**, ảnh Trước có nhãn "Showing the original photo" và mất focus cửa sổ khi đang giữ `\` thì tự thả; render quá 8 giây thì hiện cảnh báo "The preview is taking too long to draw"). Bảng **Lịch sử** liệt kê revision đã lưu (nhãn `auto`, `manual`, `restore:N`) và khôi phục từng bản; phiên chỉnh có giới hạn 100 bước hoàn tác. Lớp vùng của Recipe (nếu có) chỉ **liệt kê tên** và vẫn áp khi render; chưa chỉnh được. **Kéo thanh kéo:** khung xem tạm render ở 900 px **không có phần chi tiết** (khử nhiễu, clarity, sharpen: nhanh khoảng 16 ms, ảnh hơi nhiễu lúc kéo) và **luôn được vẽ khi xong** nên ảnh chuyển động liên tục theo tay; thả hoặc dừng 150 ms thì render đầy đủ Recipe ở 1800 px (ảnh cuối và Recipe đã lưu không đổi). **Khung ảnh** (điều chỉnh sau duyệt bằng mắt ngày 2026-11-16): cao tối đa `100vh - 240px` (bảng thanh kéo bên phải cùng chiều cao, nên trang không cuộn dọc) nên ảnh vừa khung, không cao quá màn hình và **không đổi kích thước khi kéo thanh**; **zoom riêng ảnh**: lăn chuột hoặc chụm ngón (Ctrl+lăn) trên ảnh thì chỉ phóng ảnh quanh con trỏ, **không phóng trang**; kéo chuột để di chuyển khi đã phóng; nhấp đúp chuyển Vừa khung và 100%; thanh nhỏ ở góc khung có −, mức %, +, Fit, 100%; phím `+`, `-`, `0` (vừa khung), `1` (100%). Phóng tối đa 400% của bản proxy 1800 px (100% là 1:1 với proxy; phóng hơn chỉ là phóng to); khi đang phóng và kéo thanh, khung tạm hơi mờ đến khi thả. **Tự lưu:** 1 giây sau khi ngừng chỉnh, một yêu cầu một lúc; mất mạng thì chỉ báo ngoại tuyến, thử lại mỗi 5 giây và giữ nguyên bản đang chỉnh; xung đột revision (409) mở hộp thoại **Giữ bản của tôi / Lấy bản mới nhất** (Esc không đóng). **Không có WebGPU:** hiện ảnh máy chủ (`ServerPreview`), khóa thanh kéo, vẫn xem được lịch sử. Chưa có: color grading và đường cong (d6c2b), LUT (hoãn), chỉnh vùng và cọ (d6c3); histogram, chế độ chia đôi, zoom bằng cử chỉ cảm ứng, phím mũi tên để di chuyển ảnh.

**GĐ1d6c2a đã cài (HSL và Chi tiết; spec `docs/superpowers/specs/2026-11-17-edp-gd1d6c2a-detail-hsl-design.md`, kết quả `docs/gd1/GD1d6c2a-results.md`):** bảng điều khiển có **năm nhóm thu gọn được** (Basic, Tone, Color mở sẵn; **HSL** và **Detail** đóng sẵn); bấm tiêu đề (hoặc Enter, Space) để mở hay đóng, trạng thái **nhớ theo trình duyệt**; tiêu đề nhóm có chấm "has changes" khi có giá trị khác mặc định. **HSL:** hàng 8 ô màu (Red, Orange, Yellow, Green, Aqua, Blue, Purple, Magenta) là nhóm radio dùng được bằng mũi tên; chọn một ô thì hiện 3 thanh Hue, Saturation, Luminance (−100 đến +100) của dải đó, tên dải luôn hiện bằng chữ, ô có dấu chấm khi dải khác 0. **Detail:** Clarity (−100 đến +100); Sharpen: Amount (0 đến 150), Radius (0,5 đến 3, mặc định 1,0), Masking (0 đến 100); Noise reduction: Luminance, Color (0 đến 100); ghi chú "xem trước chỉ gần đúng ở kích thước đầy đủ" (engine chỉ co sharpen theo kích thước, clarity và khử nhiễu không co). **Kéo thanh Detail:** khung tạm chỉ giữ đúng phần đang kéo của `detail` (clarity, sharpen hoặc denoise) nên thấy hiệu ứng ngay (khử nhiễu khoảng 50 ms mỗi khung); kéo thanh ngoài Detail vẫn bỏ toàn bộ `detail` như d6c1. Chưa có: Color grading và Đường cong (d6c2b), LUT (hoãn, chưa có thư viện LUT), vùng và cọ (d6c3).

**GĐ1d6c2b đã cài (Color grading và Đường cong; spec `docs/superpowers/specs/2026-11-20-edp-gd1d6c2b-grading-curve-design.md`, kết quả `docs/gd1/GD1d6c2b-results.md`):** nhóm **Color grading** (đóng sẵn, giữa HSL và Detail): ba bánh xe **Shadows, Midtones, Highlights**, mỗi bánh có **đĩa chọn màu** (kéo chuột đặt hue và saturation cùng lúc, nhấp đúp về 0; đĩa chỉ là phần bổ sung bằng chuột, ẩn với trình đọc màn hình), ba thanh Hue (0 đến 360), Saturation (0 đến 100), Luminance (−100 đến +100) và nút Reset của bánh; hai thanh **Blending** (0 đến 100, mặc định 50), **Balance** (−100 đến +100) và **Reset color grading**. **Đường cong** nằm trong nhóm **Tone** dưới năm thanh: khung vuông 240 px; nhấn chỗ trống thêm điểm (tối đa 32), kéo điểm, nhấp đúp hoặc Delete xóa điểm giữa, hai điểm đầu và cuối chỉ lên xuống, khoảng cách điểm tối thiểu 0,01, phím mũi tên 0,01 (Shift 0,05), ô Input và Output, Delete point, Reset curve; đường chéo thì Recipe không có khóa `curve`. Chấm "has changes" ở Tone tính cả đường cong. Chưa có: LUT (hoãn), đường cong từng kênh RGB, preset, histogram.

```
┌───────────────────────────────────────────────────────────────────┐
│ ← Thư viện   tên ảnh                  Hoàn tác  Làm lại   Xuất ▾  │
├──────────────────────────────────────────────┬────────────────────┤
│                                              │ Chủ đề: Film ấm ▾  │
│                                              │ ───────────────    │
│            Vùng xem ảnh                      │ ▸ Cơ bản           │
│        (zoom / kéo / trước-sau)              │ ▸ Tông             │
│                                              │ ▸ Màu              │
│                                              │ ▸ HSL              │
│                                              │ ▸ Color grading    │
│                                              │ ▸ LUT              │
│                                              │ ▸ Vùng (Da/Nền/…)  │
├──────────────────────────────────────────────┴────────────────────┤
│ Histogram     Trước/Sau [ ]      Zoom 100% ▾      Lịch sử ▾       │
└───────────────────────────────────────────────────────────────────┘
```

### 2.4 Hộp thoại xuất (Export)
- Chọn **Chế độ**: "Chính xác (đã bake)" hoặc "Chỉnh sửa tiếp (xấp xỉ)". Mỗi chế độ có mô tả một dòng về đánh đổi.
- Chọn định dạng phù hợp chế độ, không gian màu, kích thước, chất lượng, tùy chọn xóa GPS.
- Ở chế độ xấp xỉ, hiển thị trước bản báo cáo xuất: đã chuyển / xấp xỉ / bỏ qua (`docs/specs/export-spec.md` mục 7).
- Hiển thị tiến độ job; tải về khi xong; ghi rõ hạn tải.

**GĐ1d6b đã cài (bước ④, trang `/export?image=<id>&image=<id>...`, không phải hộp thoại):** một trang cho 1 đến 100 ảnh; ảnh chưa có Recipe, chưa xong hoặc không còn bị loại khỏi danh sách kèm lý do và liên kết "Choose theme". Tùy chọn theo quy tắc của API: định dạng JPEG, PNG 8-bit, PNG 16-bit, WebP, TIFF 16-bit (mặc định JPEG, sRGB: đề xuất của trợ lý); không gian màu sRGB, Display P3, Adobe RGB, ProPhoto RGB, Rec. 2020 (JPEG, PNG 8-bit, WebP chỉ ba đích đầu: các đích còn lại bị vô hiệu hóa kèm giải thích); chất lượng 1 đến 100 chỉ cho JPEG và WebP; cạnh dài tối đa (≥ 64, bỏ trống = nguyên độ phân giải); `.cube` kèm ảnh nền (kích thước LUT 2 đến 65). Từ Thư viện, nút **Export (N)** cho các ảnh đã chọn. Theo dõi job mỗi 2 giây; xong thì nút **Download** (một tệp tải thẳng, nhiều ảnh hoặc có `.cube` thì ZIP) và ngày hết hạn; xuất một phần (một số ảnh lỗi) vẫn tải được và liệt kê ảnh lỗi theo mã; thiếu GPU thì thông báo rõ. Chưa có: chế độ "Chỉnh sửa tiếp (xấp xỉ)", Linear DNG, DNG kèm XMP, tùy chọn xóa GPS (API chưa có trường này; theo GĐ1d1, JPEG, PNG, WebP không ghi GPS và TIFF chỉ ghi GPS hợp lệ của ảnh).

## 3. Danh sách điều khiển

Phạm vi và đơn vị theo `docs/specs/recipe-theme.md` mục 3.

| Nhóm | Điều khiển | Ghi chú giao diện |
|---|---|---|
| Cơ bản | Phơi sáng (stop), Cân bằng trắng (chế độ + Kelvin + tint) | Có nút "Tự động" quay về giá trị Theme đã chuẩn hóa |
| Tông | Contrast, Highlights, Shadows, Whites, Blacks, Đường cong | Đường cong kéo điểm trực tiếp |
| Màu | Vibrance, Saturation | |
| HSL | 8 dải × (Hue, Sat, Lum) | Chọn dải bằng ô màu |
| Color grading | 3 bánh xe (Shadows/Midtones/Highlights) + Blending + Balance | |
| Chi tiết | Clarity; Sharpen (Amount, Radius, Masking); Noise reduction (Luminance, Color) | FR-014; xem trước chỉ gần đúng ở kích thước đầy đủ |
| LUT | Chọn LUT (theo Theme hoặc thư viện) + Intensity | |
| Vùng | Da, Nền, Chủ thể, Cọ; mỗi vùng có bộ slider thu gọn | Xem mục 4 |

Mọi slider: nhấp đúp để về giá trị mặc định; nhập số trực tiếp; phím mũi tên tăng giảm; giá trị hiển thị cạnh slider.

**GĐ1d6c1 đã cài** các điều khiển sau (khoảng, bước, mặc định theo `recipe.schema.json`, kẹp khi nhập): phơi sáng −5 đến +5 (bước 0,05; mặc định 0), Kelvin 2000 đến 50000 (bước 50; 6500 khi chưa có giá trị), tint −150 đến +150, contrast, highlights, shadows, whites, blacks, vibrance, saturation (mỗi cái −100 đến +100, bước 1, mặc định 0). HSL và Chi tiết thêm ở GĐ1d6c2a (mục 2.3); các hàng còn lại của bảng trên là d6c2b (Color grading, đường cong), LUT (hoãn) và d6c3. Chỉnh theo vùng (Exposure, Warmth, Opacity) thêm ở GĐ1d6c3a (mục 4); các thanh khác cho vùng là d6c3c.

## 4. Chỉnh vùng nhỏ (Da / Nền / Chủ thể)

1. Người dùng chọn một vùng. Hệ thống sinh mask (có chỉ báo đang xử lý) và hiển thị lớp phủ mờ để xác nhận vùng đúng.
2. Hiện bộ slider của lớp: phơi sáng, contrast, highlights, shadows, nhiệt độ, tint, vibrance, saturation, HSL (`layerAdjust`).
3. Công cụ tinh chỉnh mask: feather, mở rộng/thu hẹp, đảo ngược; cọ thêm/bớt để sửa lỗi mask.
4. Cho phép tắt/bật lớp, đổi opacity, xóa lớp, tối đa 16 lớp.
5. Nếu mask AI không tìm thấy vùng (ví dụ ảnh không có người), hiển thị thông báo rõ và gợi ý dùng cọ.

**GĐ1d6c3a đã cài** (spec `docs/superpowers/specs/2026-11-19-edp-gd1d6c3a-region-scope-design.md`; cọ và công cụ tinh chỉnh mặt nạ thêm ở GĐ1d6c3b, xem đoạn dưới):
- **Bộ chọn phạm vi** ở đầu bảng điều khiển: *Whole photo / Skin / Background / Person* (Toàn ảnh / Da / Nền / Người), nhóm radio (mũi tên chuyển vùng), chấm khi vùng đang có chỉnh. Phạm vi chỉ là trạng thái giao diện, không nằm trong Recipe hay Undo, mặc định Toàn ảnh. Mỗi vùng tối đa một lớp: lớp đầu tiên có `mask.type` khớp (`skin`, `background`, `subject` cho Người), kể cả lớp `auto-*` của auto-edit; chưa có lớp thì tạo ở lần chỉnh đầu (`id` `region-<loại>`).
- **Bảng vùng** (thay bảng toàn cục khi chọn vùng): Exposure (±5 EV, bước 0,05), Warmth (thanh `temp` của lớp, ±100 = ±60 mired, khác thanh Kelvin toàn ảnh), Opacity (0 đến 100), nút Bật/Tắt vùng, Xóa chỉnh vùng này. Chỉnh một thanh của lớp đang tắt thì tự bật lại lớp; lớp tắt hoặc Opacity 0 có dòng trạng thái. **GĐ1d6c3c** thêm **Saturation**, **Vibrance** (−100 đến +100) và nhóm **HSL** thu gọn được (nhớ theo trình duyệt; 8 ô màu chọn dải, ba thanh Hue, Saturation, Luminance của dải, ô có chấm khi dải khác 0), mỗi phép nhân độ mạnh với trọng số vùng; có ghi chú rằng Contrast, Highlights, Shadows và các thanh khác chỉ chỉnh được cho Toàn ảnh (engine chưa hỗ trợ; d6c3c2).
- **Lớp phủ vùng**: nút "Show region" (mặc định bật khi chọn vùng); mặt nạ 256×256 tô màu mờ (Da hồng, Nền xanh dương, Người xanh lá; độ đậm tối đa 0,45), mờ thêm khi đang kéo thanh, ẩn khi xem ảnh Trước, không nhận chuột, không vào Recipe hay ảnh xuất.
- **Mặt nạ tải theo yêu cầu**: ảnh chưa có lớp thì chỉ tải mặt nạ khi chọn vùng lần đầu (`GET /v1/images/{id}/masks?force=1`; "Finding the region…" trong lúc chờ, lần đầu có thể mất hàng chục giây ở bản debug). Recipe có lớp mà chưa có mặt nạ (Undo, Redo, Lịch sử) thì tự tải.
- **Ảnh không có người** (dưới 5% ô `person ≥ 0,5`, cùng ngưỡng với auto-edit): ba nút vùng khóa, phạm vi về Toàn ảnh, có lời nhắn. Mặt nạ không tải được: ba nút khóa.

**GĐ1d6c3b đã cài** (spec `docs/superpowers/specs/2026-11-19-edp-gd1d6c3b-brush-design.md`):
- **Vùng tự vẽ:** nút **New area** ở thanh phạm vi thêm một vùng (lớp `brush`, mặt nạ gốc rỗng) có nút riêng (Area 1, Area 2, ...; đổi tên được ở ô "Area name"; Remove xóa vùng), chọn vùng đó và bật Paint; nút vùng tự vẽ **không bao giờ bị khóa** (không phụ thuộc người, không cần mô hình); tổng tối đa 16 lớp (đủ thì nút New area tắt). Vùng tự vẽ có đủ Exposure, Warmth, Opacity, Area on như vùng AI.
- **Mục Mask** (cả Da, Nền, Người lẫn vùng tự vẽ): nút **Paint** (`aria-pressed`) bật cọ; **Add** | **Erase**; **Size** (0,05% đến 25% cạnh dài ảnh, mặc định 3%) và **Hardness** (0 đến 100, mặc định 50), nút **Smart** (cọ thông minh, mặc định bật; `aria-pressed`) kèm thanh **Sensitivity** (1 đến 100, mặc định 50, chỉ hiện khi Smart bật), nhớ ở `localStorage` khóa `edp.editor.brush` (không nằm trong Recipe; GĐ1d6c3b2): lúc kéo hiện dấu cọ thường, **thả chuột thì nét tự cắt theo cạnh của vật thể** (nét lưu `snap` = độ nhạy); trên ảnh đã phóng, **kéo chuột phải để dịch ảnh ở mọi chế độ** (kể cả đang vẽ; menu chuột phải của trình duyệt bị chặn khi đã phóng); **Feather** (0 đến 100), **Expand** (−50 đến +50), nút **Invert**, **Clear strokes**.
- **Vẽ:** nhấn và kéo chuột trái trên ảnh; con trỏ là vòng tròn đúng cỡ cọ (theo mức phóng thu); một lần nhấn đến thả là một nét, một bước Undo, một lần tự lưu; chạm một lần là một chấm. **Dịch ảnh khi đang vẽ:** giữ Space rồi kéo, hoặc kéo nút chuột giữa; kéo chuột trái không dịch ảnh; nhấp đúp không đổi mức phóng thu; lăn chuột vẫn phóng thu. Phím: `[` và `]` đổi cỡ, `X` đổi Add và Erase, `Esc` tắt Paint. Vẽ khi đang xem ảnh Trước thì Before tự tắt. Cọ cần chuột (chưa bàn phím hay cảm ứng).
- **Giới hạn:** 200 nét mỗi lớp, 1000 điểm mỗi nét, 20000 điểm cả Recipe; đủ thì Paint báo "The brush limit is reached" và không thêm nét.
- **Lớp phủ:** dùng **mặt nạ cuối** (sau nét, Expand, Feather, `invert`) do WASM dựng (đúng thứ engine dùng) khi lớp có chỉnh sửa; vùng tự vẽ màu hổ phách; vùng AI chưa chỉnh sửa vẫn là mặt phẳng AI thô.
- Mặt nạ AI chỉ tải khi có lớp bật thuộc loại AI (Recipe chỉ có vùng tự vẽ thì không tải).

### 4.0 Lưu thành chủ đề của tôi (UC-008)

Trong menu của ô Chủ đề ở Editor có mục "Lưu thành chủ đề của tôi". Người dùng đặt tên; hệ thống lưu phần toàn cục của Recipe hiện tại (không gồm lớp vùng và không gồm phơi sáng, cân bằng trắng riêng của ảnh này). Hiển thị trước nội dung sẽ được lưu và những gì bị bỏ qua.

### 4.1 Lệnh bằng câu chữ (giao diện)

- Ô nhập lệnh trong panel **Vùng**, nhận tiếng Anh và tiếng Việt (DEC-009, DEC-013). Ví dụ: "skin looks too red", "make the background brighter and less saturated", "da đỏ quá", "nền sáng hơn".
- Hệ thống diễn giải câu thành thay đổi trên một lớp có mask (hoặc trên thanh kéo toàn cục) và **hiển thị danh sách thay đổi đã áp** (ví dụ "Skin: Orange saturation −10") để người dùng thấy, xác nhận hoặc hoàn tác. Không áp thay đổi mà không hiển thị.
- Mỗi lệnh chỉ thay đổi trong giới hạn an toàn (không vượt biên slider); lệnh lặp lại cộng dồn có kiểm soát.
- Nếu không hiểu câu, hiển thị gợi ý các câu mẫu thay vì đoán.
- Lệnh được hiểu bằng bộ từ khóa cục bộ (DEC-016): không cần mạng, không gửi gì ra ngoài. Chỉ hiểu các câu trong danh sách hỗ trợ; khi không hiểu thì hiển thị câu mẫu. Danh sách câu hỗ trợ (từ đồng nghĩa, mức độ như "hơi", "nhiều") ở `docs/specs/text-commands.md`.
- **GĐ1d6c4 đã cài (spec `docs/superpowers/specs/2026-11-20-edp-gd1d6c4-text-commands-design.md`):** ô **Command** nằm ở đầu bảng điều khiển bên phải (trên bộ chọn phạm vi, mọi phạm vi). Gõ câu rồi Enter hoặc **Interpret**: hiện **bảng đề xuất** (mỗi dòng có hộp chọn, mô tả như "Skin: Orange saturation", giá trị cũ → mới và ô số sửa được; dòng không áp được bị khóa kèm lý do: chưa chỉnh được theo vùng, không thấy người, vùng không dùng được, đủ 16 lớp, đang tìm vùng), nút **Apply (n)** và **Cancel**. **Recipe không đổi cho đến khi bấm Apply**; Apply là một thao tác (một bước Undo, tự lưu như mọi chỉnh sửa). Câu không hiểu: thông báo và câu mẫu bấm được; hiểu một phần: đề xuất phần hiểu được và nêu phần chưa hiểu. Không có yêu cầu mạng.

## 5. Hành vi realtime

| Hành vi | Đặc tả |
|---|---|
| Kéo slider | Render proxy cục bộ bằng WASM/WebGPU, cập nhật mỗi khung hình khi có thể |
| Thả slider | Lưu Recipe lên server (debounce), tạo mục lịch sử |
| Không có WebGPU | Tự dùng preview qua WebSocket của server; hiển thị biểu tượng nhỏ cho biết đang dùng chế độ dự phòng. **GĐ1d6c1 chưa làm WebSocket:** dự phòng là ảnh JPEG của máy chủ (`GET /preview`, chậm), thanh kéo bị khóa kèm thông báo; WebSocket (`/preview/ws`) để sau |
| Hoàn tác/Làm lại | Theo mục lịch sử; phím Ctrl/Cmd+Z, Shift+Ctrl/Cmd+Z |
| Trước/Sau | Giữ phím tắt để xem ảnh gốc đã chuẩn hóa tối thiểu; chế độ chia đôi kéo thả |
| Xung đột phiên bản | Hiển thị hộp thoại chọn: giữ bản của tôi / lấy bản mới nhất |

Mục tiêu cảm nhận (Đề xuất, chờ đo ở GĐ2): phản hồi hiển thị khi kéo slider không gây cảm giác giật trên máy mục tiêu; độ trễ của chế độ dự phòng được đo và công bố khi có số.

## 6. Trạng thái và lỗi

| Trạng thái | Hiển thị |
|---|---|
| Đang tải lên / giải mã | Thanh tiến độ, vẫn thao tác được với ảnh khác |
| RAW không hỗ trợ | Thông báo kèm hãng/model nếu đọc được, hướng dẫn gửi báo cáo |
| Mất kết nối | Biểu ngữ không chặn, tự thử lại; thay đổi chưa lưu được giữ trong bộ nhớ |
| Hết VRAM khi xuất | Thông báo nêu rõ, gợi ý giảm kích thước |
| Hết hạn tải | Nút "Xuất lại" |

## 7. Khả năng tiếp cận và ngôn ngữ

- Toàn bộ chức năng thao tác được bằng bàn phím; slider có nhãn ARIA, giá trị đọc được.
- Tương phản chữ đạt mức WCAG AA ở chữ chính và điều khiển (kiểm tra bằng công cụ tự động và duyệt mắt).
- Chú ý rằng đánh giá màu ảnh cần màn hình tin cậy; hiển thị cảnh báo nhẹ nếu trình duyệt không cung cấp thông tin hồ sơ màu của màn hình (hạn chế của nền tảng web).
- **GĐ1d6a đã kiểm:** thao tác chỉ bằng bàn phím trọn luồng đăng nhập, đổi mật khẩu, chọn và xóa ảnh (hộp xác nhận là `<dialog>` gốc, Esc là hủy); quét axe (WCAG 2 A và AA, 2.1 và 2.2 AA) 0 vi phạm mức `serious` hoặc `critical` ở mọi màn hình đã quét; tương phản đo bằng `tools/web/check_contrast.cjs` (chữ thường ≥ 5,84:1; viền của nút và ô nhập ≥ 3,58:1, đã nâng `--border-strong` từ `#5a5a5a` lên `#757575`); thông báo kết quả đọc được qua vùng `aria-live`. Chưa thử trình đọc màn hình thật.
- Ngôn ngữ giao diện: **tiếng Anh là mặc định, chuyển được sang tiếng Việt** (DEC-009, UXP-003). **GĐ1d6a:** hai tệp bản dịch `web/src/i18n/en.json` và `vi.json` cùng tập khóa (kiểm bằng `npm run check:i18n`); bản dịch tiếng Việt do trợ lý viết, chưa có người bản ngữ rà; lựa chọn lưu theo trình duyệt chứ không theo tài khoản. Mọi chuỗi chữ nằm trong tệp bản dịch (không viết cứng trong giao diện); tên Theme có sẵn `en` và `vi` (`docs/specs/themes.md`). Lệnh câu chữ chấp nhận cả hai ngôn ngữ bất kể ngôn ngữ giao diện.

## 8. Thiết bị và trình duyệt

- Mục tiêu chính: máy tính để bàn/laptop, trình duyệt có WebGPU (Chromium mới; các trình duyệt khác dùng chế độ dự phòng).
- Điện thoại/máy tính bảng: chỉ xem và chỉnh nhẹ ở giai đoạn sau, chưa nằm trong MVP (Đề xuất, chờ xác nhận).
