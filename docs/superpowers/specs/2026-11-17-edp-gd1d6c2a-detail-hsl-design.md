# GĐ1d6c2a — Giao diện: Editor thêm HSL và Chi tiết (clarity, sharpen, khử nhiễu) (thiết kế)

Ngày: 2026-11-17 · Trạng thái: **chờ chủ dự án duyệt**.

Lát thứ tư của (d6) giao diện web, tiếp sau d6c1 (Editor cơ bản, đã đóng: `docs/gd1/GD1d6c1-results.md`). d6c2 được chia hai lát theo quyết định của chủ dự án (2026-11-17): **d6c2a (tài liệu này): HSL và Chi tiết**; d6c2b: Color grading và Đường cong tông; **LUT hoãn** (chưa có thư viện LUT, API tải LUT lên hay đường truyền LUT vào WASM: là một hệ con riêng, cần quyết định về nguồn và giấy phép LUT theo NFR-016). Sau đó d6c3 (vùng và cọ), lệnh câu chữ, chủ đề cá nhân, d6d (HTTPS).

## 1. Mục tiêu và phạm vi

**Mục tiêu:** ở Editor (bước ③) người dùng chỉnh thêm hai nhóm theo FR-014: **HSL 8 dải màu** (hue, saturation, luminance mỗi dải) và **Chi tiết** (clarity, sharpen, khử nhiễu), thấy ảnh đổi ngay (FR-015), tự lưu, hoàn tác và lịch sử như d6c1 (FR-016).

**Trong phạm vi (chỉ `web/`; không đổi Rust, API, Recipe schema hay hợp đồng WASM):**
- mô hình chỉnh Recipe cho 6 điều khiển Chi tiết và 24 điều khiển HSL (`recipeEdit.ts`);
- bảng điều khiển: thêm nhóm **HSL** và **Detail**, nhóm thu gọn được có nhớ trạng thái và chấm "có thay đổi";
- giao diện HSL: hàng 8 ô màu, chọn một ô thì chỉnh 3 thanh;
- quy tắc render khi kéo thanh Detail (mục 4.4);
- i18n en/vi, e2e và Vitest, tài liệu và hướng dẫn duyệt bằng mắt.

**Ngoài phạm vi:** Color grading, Đường cong tông (d6c2b); LUT (hoãn); vùng, cọ, `layerAdjust` (d6c3); lệnh câu chữ; chủ đề cá nhân; WebSocket dự phòng; nút "Reset cả nhóm" (chủ dự án không chọn; nhấp đúp từng thanh vẫn có).

## 2. Căn cứ (tài liệu đã duyệt)

- FR-014 (thanh kéo gồm HSL 8 dải, độ nét, clarity, khử nhiễu, mỗi thanh trong khoảng của `recipe-theme.md`), FR-015 (xem trước tức thì), FR-016 (revision, hoàn tác, xung đột), UC-005; `docs/specs/recipe-theme.md` mục 3 (khoảng và mặc định); `docs/specs/recipe.schema.json` (`color.hsl.<dải>.{hue,sat,lum}`, `detail.*`).
- `docs/ux/ui-ux.md` mục 2.3 và 3 ("Chọn dải bằng ô màu"; chú ý: bảng mục 3 hiện **chưa có hàng Chi tiết** dù FR-014 có: sẽ thêm ở lát này).
- d6c1: `docs/superpowers/specs/2026-11-16-edp-gd1d6c1-editor-basic-design.md` (mục 4 và mục 8: kéo khung tạm 900 px bỏ `detail`, thả render đầy đủ 1800 px, tự lưu, `ZoomStage`), `docs/spikes/S-10-results.md` (đầy đủ Recipe 900 px 57 ms, bỏ chi tiết 16 ms), `docs/spikes/S-9-results.md` (khử nhiễu chiếm khoảng 92% thời gian render CPU).
- GĐ1b2 (HSL), GĐ1b3a (clarity, sharpen), GĐ1b3b (khử nhiễu): engine đã render các trường này; spec GĐ2e (`docs/superpowers/specs/2026-11-14-edp-gd2e-auto-edit-cli-design.md` mục 3.7): `RenderOpts.scale` chỉ co sharpen, clarity và khử nhiễu không co theo `scale`.
- DEC-009 (giao diện tiếng Anh, chuyển được tiếng Việt), NFR-011 (không mạng ra ngoài).

## 3. Quyết định của chủ dự án (brainstorm 2026-11-17)

1. d6c2 chia hai lát; **d6c2a = HSL + Chi tiết**; Color grading và Đường cong là d6c2b; LUT hoãn.
2. **HSL: hàng 8 ô màu, chọn một ô thì hiện 3 thanh Hue, Saturation, Luminance** của dải đó (không phải 24 thanh liền, không phải ba tab).
3. Duyệt thiết kế ở mục 4 (nhóm thu gọn được, kéo Detail chỉ giữ phần đang kéo, xem trước chi tiết là xấp xỉ).

## 4. Thiết kế

### 4.1 Bảng điều khiển

Năm nhóm thu gọn được (`<details>`): **Basic, Tone, Color** (đã có), **HSL, Detail** (mới, thứ tự này). Mở sẵn: Basic, Tone, Color; đóng sẵn: HSL, Detail. Trạng thái mở hay đóng **nhớ theo trình duyệt** (`localStorage` khóa `edp.editor.groups`; đọc, ghi bọc `try/catch`, không có thì dùng mặc định). Tiêu đề mỗi nhóm có **chấm** (kèm chữ ẩn cho trình đọc màn hình "has changes") khi có giá trị khác mặc định của nhóm đó. Mỗi thanh: nhấp đúp về mặc định, nhập số, mũi tên (như d6c1).

### 4.2 HSL

- 8 dải theo schema: `red, orange, yellow, green, aqua, blue, purple, magenta`; tên hiển thị: Red, Orange, Yellow, Green, Aqua, Blue, Purple, Magenta (i18n).
- Hàng **8 ô màu** là nhóm radio (`role="radiogroup"`, mũi tên chuyển dải, `title` và tên truy cập là tên dải; **dải đang chọn hiển thị tên bằng chữ**, không chỉ bằng màu); ô có dấu chấm khi dải có giá trị khác 0. Màu ô chỉ để minh họa (giá trị cố định, đề xuất của trợ lý).
- Dải đang chọn (mặc định `red`; nhớ trong lúc mở Editor) hiện 3 thanh **Hue, Saturation, Luminance**, mỗi thanh −100 đến +100, bước 1, mặc định 0 (`color.hsl.<dải>.{hue,sat,lum}`).

### 4.3 Chi tiết

| Thanh | Trường Recipe | Khoảng | Mặc định | Bước (đề xuất) |
|---|---|---|---|---|
| Clarity | `detail.clarity` | −100 … +100 | 0 | 1 |
| Sharpen: Amount | `detail.sharpen.amount` | 0 … 150 | 0 | 1 |
| Sharpen: Radius | `detail.sharpen.radius` | 0,5 … 3 | 1,0 | 0,1 |
| Sharpen: Masking | `detail.sharpen.masking` | 0 … 100 | 0 | 1 |
| Noise reduction: Luminance | `detail.denoise.luma` | 0 … 100 | 0 | 1 |
| Noise reduction: Color | `detail.denoise.chroma` | 0 … 100 | 0 | 1 |

Các điều khiển dùng chung `Slider` và `ControlSpec` của d6c1 (thêm nhóm `detail` và `hsl`). Đặt giá trị tạo đối tượng trung gian nếu thiếu (Recipe thưa, `setPath`), giữ nguyên mọi trường khác (kể cả `layers`, `lut`, `tone.curve`, `color.grade` mà lát này chưa chỉnh).

### 4.4 Kéo thanh (điều chỉnh quy tắc của d6c1 mục 8.1)

Khi kéo, khung tạm (900 px) bỏ `detail` để mượt. **Quy tắc mới:** khi thanh đang kéo thuộc Chi tiết, khung tạm **giữ đúng phần đang kéo** của `detail` (`clarity`, `sharpen` hoặc `denoise`) và bỏ các phần còn lại; thanh khác (Basic, Tone, Color, HSL) vẫn bỏ toàn bộ `detail`. Thả hoặc dừng 150 ms thì render **đầy đủ** Recipe ở 1800 px như cũ (ảnh cuối và Recipe đã lưu không đổi). Hệ quả: kéo khử nhiễu chậm hơn (khoảng 57 ms mỗi khung ở 900 px, S-10); kéo clarity hay sharpen nhanh hơn (đo ở mục 5, tiêu chí 9). `EditorWorkspace` biết thanh đang kéo qua `onDrag` và truyền `keepDetail` cho `useRenderLoop`.

### 4.5 Lưu, hoàn tác

Như d6c1: tự lưu 1 giây sau khi ngừng chỉnh, `PUT /recipe` với `base_revision`, kẹp về biên (`clamped`), mỗi lần lưu một revision `manual`; Undo, Redo, Lịch sử, Reset to auto áp dụng cho các trường mới (Recipe là một khối).

### 4.6 Xem trước chi tiết là xấp xỉ

Engine chỉ co sharpen theo `scale` (bán kính tính bằng điểm ảnh của đầu ra, d6c1 truyền `full_long_edge`); clarity và khử nhiễu không co. Vì Editor chạy trên proxy 1800 px, **hiệu ứng clarity và khử nhiễu ở xem trước khác ảnh xuất nguyên độ phân giải một chút** (chủ yếu về độ mịn hạt). Giao diện ghi chú ngắn ở nhóm Detail ("Preview is approximate at full size").

### 4.7 i18n và tiếp cận

Khóa mới ở `en.json` và `vi.json` cùng bộ (`check:i18n`): tên nhóm, 8 dải, Hue, Sat, Lum, 6 thanh Chi tiết, chú thích xấp xỉ, chữ ẩn "has changes". Bản dịch tiếng Việt là đề xuất của trợ lý (chủ dự án đọc khi duyệt). Chuyển dải HSL bằng mũi tên; nhóm thu gọn bằng bàn phím (Enter, Space trên `summary`); axe 0 `serious` hoặc `critical`; tương phản không đổi.

## 5. Tiêu chí ra

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | Mô hình chỉnh Recipe: 6 điều khiển Chi tiết và 24 điều khiển HSL đúng khoảng, bước, mặc định, đường dẫn; đặt giá trị giữ nguyên trường khác; kẹp | Vitest |
| 2 | Bảng điều khiển 5 nhóm; mở/đóng nhớ lại; chấm "có thay đổi" đúng | Vitest, Playwright |
| 3 | HSL: 8 ô màu radio (mũi tên), dải đang chọn hiện 3 thanh, ô có chấm khi dải khác 0, tên dải bằng chữ | Vitest, Playwright |
| 4 | Chi tiết: 6 thanh; Radius mặc định 1,0 và nhấp đúp về 1,0 | Vitest, Playwright |
| 5 | Quy tắc kéo (mục 4.4): kéo thanh Chi tiết giữ đúng phần đang kéo; kéo thanh khác bỏ toàn bộ `detail`; thả render đầy đủ; Recipe đã lưu không mất `detail` | Vitest |
| 6 | Lưu: chỉnh HSL và Chi tiết tạo đúng trường Recipe ở `GET /recipe` (revision `manual`) | Playwright |
| 7 | Undo, Redo, Lịch sử, Reset to auto áp dụng cho trường mới | Vitest, Playwright |
| 8 | **Độ khớp:** sau khi chỉnh HSL (ví dụ dải cam) và Chi tiết (clarity, khử nhiễu) và lưu, canvas Editor so với `GET /preview` của máy chủ cùng Recipe: gộp khối 4×4 trung bình < 4, tối đa < 40 (như d6c1); công bố số | Playwright (Chrome, Edge) |
| 9 | **Độ mượt và ổn định khi kéo thanh Chi tiết:** số lần vẽ bản tạm trong khoảng 1 giây kéo (số đo công bố, ngưỡng ≥ 3 cho khử nhiễu), `sizeSpreadPx` < 1 | Playwright |
| 10 | i18n: hai tệp cùng khóa, không chữ viết cứng | `check:i18n`, Vitest |
| 11 | A11y: axe 0 serious/critical ở Editor với HSL và Detail mở; bàn phím (chuyển dải, thanh, thu gọn nhóm); tương phản | Playwright, `check_contrast.cjs` |
| 12 | Chrome và Edge; không cuộn ngang ở 768, 1024, 1280, 1440 px; không mạng ra ngoài, không vi phạm CSP | Playwright |
| 13 | Hồi quy: toàn bộ Vitest; e2e d6a, d6b, d6c1 vẫn đạt; **wasm 1876784 byte không đổi** (không đổi Rust); băm `crates/` không đổi; giấy phép chỉ nhóm thoáng (không thêm gói) | lệnh |
| 14 | Tài liệu: `ui-ux.md` (2.3, 3: thêm hàng Chi tiết), `GD1d6c2a-results.md` và `.json`, hướng dẫn duyệt bằng mắt | đọc lại |
| 15 | Duyệt bằng mắt của chủ dự án (ghi nhận xét nguyên văn; PASS, PASS có điều kiện khai báo hoặc FAIL) | chủ dự án chạy theo hướng dẫn |

## 6. Rủi ro và giới hạn khai báo trước

1. **Khớp WASM so với CPU của HSL và Chi tiết chưa đo cho giá trị bất kỳ:** S-10 đo trên Recipe của chủ đề; tiêu chí 8 là phép đo đầu tiên với chỉnh tay HSL, clarity, khử nhiễu. Nếu lệch, điều tra ở lát này (không đoán).
2. **Xem trước chi tiết là xấp xỉ** (mục 4.6); kéo khử nhiễu chậm hơn các thanh khác.
3. **Bảng điều khiển dài hơn:** 5 nhóm trong khung 320 px có cuộn riêng; nhóm đóng sẵn để giảm cuộn; chấm báo có thay đổi bên trong nhóm đóng.
4. **Màu ô HSL minh họa, bước thanh (Radius 0,1; các thanh khác 1), thứ tự nhóm, nhãn tiếng Việt là đề xuất của trợ lý**; chưa hiệu chuẩn.
5. Mỗi lần lưu là một revision (như d6c1); HSL kéo nhiều thanh sinh nhiều revision.
6. Không HTTPS; chưa trình đọc màn hình thật; chỉ Chrome và Edge có WebGPU (không có thì thanh kéo khóa như d6c1).
7. Chủ đề có thể đã đặt sẵn giá trị Chi tiết hoặc HSL: giao diện hiển thị đúng giá trị đã lưu (không giả định mặc định).

## 7. Cách làm

1. Duyệt spec này.
2. Controller viết và chạy mã ở thư mục thử (`E:\tools\probe\gd1d6c2a`, bản chép từ dự án), kiểm chứng (Vitest, e2e Chrome và Edge), viết plan từ mã đã chạy; chủ dự án duyệt plan.
3. Subagent Haiku 5.5 chép tệp, kiểm băm, chạy lệnh theo plan; controller kiểm chứng độc lập (đọc lại `report.json`, log, băm); lưu ý: **chạy e2e từ thư mục thử cần `CARGO_TARGET_DIR=E:\Project\EDP\target` và biến đường dẫn mẫu** (memory dự án), không có `edp-api` nào đang chạy khi build.
4. Đóng bằng tài liệu kết quả và duyệt bằng mắt của chủ dự án.

## 9. Điều chỉnh sau khi chủ dự án thử (2026-11-19)

Chủ dự án báo: "sau khi tôi thao tác undo với history thì hệ thống lại bị lỗi kéo thanh nào cũng không có tác động gì tới ảnh"; khi hỏi, chọn triệu chứng "thanh kéo vẫn di chuyển nhưng ảnh đứng yên" (chưa thử F5). Không tái hiện được bằng kịch bản tự động (Chrome và Edge, tốc độ chậm và nhanh; Undo, Redo, Ctrl+Z, Lịch sử, Restore từng mục, Reset to auto: kéo thanh sau mỗi bước vẫn đổi ảnh, không banner lỗi, không hộp thoại). Đã loại trừ: trình duyệt chọn card AMD (Chrome và Edge, có và không headless, đều chọn NVIDIA Ampere); `Editor.render` trả lại trạng thái đúng ở mọi đường thoát.

**Nguyên nhân khả dĩ nhất trong mã (chưa chứng minh là nguyên nhân lần của chủ dự án):** nút **Before** là nút bật/tắt; đang bật thì ảnh Trước phủ lên canvas, kéo thanh trông như không có tác dụng và không có dấu hiệu nào khác ngoài nút sáng nhẹ; nút nằm cạnh Undo, Redo, Reset to auto, History. Sửa: (1) mọi thao tác chỉnh của người dùng tắt Before (`userDispatch`; tự lưu không tắt); (2) nhãn "Showing the original photo" phủ trên ảnh khi đang xem ảnh Trước (nút hoặc giữ `\`); (3) mất focus cửa sổ khi đang giữ `\` thì thả (nếu không keyup mất và Before kẹt); (4) giám sát: một lần render quá 8 giây thì hiện cảnh báo (`role="alert"`) và `console.warn`, để nếu nguyên nhân là render treo thì thấy được thay vì im lặng.

Tiêu chí thêm: 16 (Before không che ảnh khi chỉnh; nhãn; thả phím khi mất focus; cảnh báo render treo; kiểm bằng Vitest `beforeStall.test.tsx` và một bước e2e). Nếu lỗi còn xảy ra sau bản này: chủ dự án nhìn nút Before có sáng không và thử F5; cảnh báo render treo và `console.warn` là bằng chứng để điều tra tiếp (động cơ WASM, GPU).
