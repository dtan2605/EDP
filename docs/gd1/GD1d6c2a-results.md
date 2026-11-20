# GĐ1d6c2a — Kết quả: Editor thêm HSL và Chi tiết (clarity, sharpen, khử nhiễu)

Ngày: 2026-11-19. **Trạng thái: đóng 2026-11-19** (16/16 tiêu chí đạt; 11 và 15 có điều kiện khai báo). Spec: docs/superpowers/specs/2026-11-17-edp-gd1d6c2a-detail-hsl-design.md (đã duyệt 2026-11-17). Plan: docs/superpowers/plans/2026-11-17-edp-gd1d6c2a-detail-hsl.md (đã duyệt 2026-11-19; bảng băm 12 tệp `web/` ở `...-manifest.sha256`).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB, NVIDIA RTX 3050 Laptop 4 GB. Node 24; Chrome và Edge bản đã cài. Mã do controller viết và kiểm chứng ở thư mục thử (`E:\tools\probe\gd1d6c2a`, bản chép của dự án sau GĐ1d6c1); subagent Haiku 5.5 chép đúng tệp (kiểm băm SHA-256 khớp 12/12 tệp `web/`; `crates/` 9/9 và `tools/` 1/1 khớp bảng băm của d6c1, tức không đổi Rust), chạy lệnh theo plan; controller đọc lại `report.json`, log, băm và chạy lại Vitest trên dự án độc lập.

Thư viện mới: **không có** (Rust và npm). Cấu hình mới: không. **Không đổi Rust, API, Recipe schema hay hợp đồng WASM** (wasm `edp_wasm_bg.wasm` giữ 655383 byte).

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Mô hình chỉnh Recipe: 6 điều khiển Chi tiết và 24 điều khiển HSL đúng khoảng, bước, mặc định, đường dẫn; đặt giá trị giữ nguyên trường khác; kẹp | **PASS** | Vitest `editorPure.test.ts` (31 test, thêm 7): Chi tiết đúng `detail.clarity`, `detail.sharpen.{amount,radius,masking}`, `detail.denoise.{luma,chroma}` với khoảng −100…100, 0…150, 0,5…3 (mặc định 1, bước 0,1), 0…100; 24 điều khiển `color.hsl.<dải>.<hue\|sat\|lum>` −100…100; đặt giá trị tạo đối tượng trung gian, kẹp, làm tròn theo bước, giữ nguyên `layers`, `lut`, `tone.curve`, `color.grade`; Recipe thưa có mặc định bán kính 1,0 |
| 2 | Bảng điều khiển 5 nhóm; mở/đóng nhớ lại; chấm "có thay đổi" đúng | **PASS** | Vitest `d6c2a.test.tsx` (13 test): Basic, Tone, Color mở sẵn, HSL, Detail đóng sẵn; bấm tiêu đề mở hay đóng, nhớ lại bằng `localStorage` khi dựng lại Editor, `localStorage` hỏng vẫn dùng được; chấm đúng (Kelvin lưu sẵn ở As shot không tính); e2e: Enter trên tiêu đề, nhớ trạng thái sau khi tải lại trang |
| 3 | HSL: 8 ô màu radio (mũi tên), dải đang chọn hiện 3 thanh, ô có chấm khi dải khác 0, tên dải bằng chữ | **PASS** | Vitest: nhóm radio "Color range" 8 ô, mặc định Red, đổi dải đổi 3 thanh, ArrowRight chuyển dải, hiển thị đúng giá trị HSL đã lưu của chủ đề, chấm ô và nhóm; e2e: chọn dải bằng bàn phím trên RAW thật |
| 4 | Chi tiết: 6 thanh; Radius mặc định 1,0 và nhấp đúp về 1,0 | **PASS** | Vitest: 6 thanh đúng min, max, `aria-valuetext`, Radius bước 0,1 và nhấp đúp về `1.0`, nhóm con Sharpen và Noise reduction, ghi chú xấp xỉ |
| 5 | Quy tắc kéo: kéo thanh Chi tiết giữ đúng phần đang kéo; thanh khác bỏ toàn bộ `detail`; thả render đầy đủ; Recipe đã lưu không mất `detail` | **PASS** | Vitest (hỏng khi tạm bỏ `keepDetail`, đã kiểm): kéo Clarity → `detail` chỉ còn `clarity`; kéo Amount → chỉ `sharpen`; kéo Luminance → chỉ `denoise`; kéo Contrast → không `detail`; thả → đầy đủ; tự lưu giữ `detail`; e2e: hai khung tạm khác nhau cho hai giá trị Clarity và hai giá trị khử nhiễu (nếu bỏ hết `detail` hai khung giống nhau) |
| 6 | Lưu: chỉnh HSL và Chi tiết tạo đúng trường Recipe ở `GET /recipe` (revision `manual`) | **PASS** | e2e (2 trình duyệt): `color.hsl.orange.sat` 60, `detail.clarity` 40, `detail.denoise.luma` 30, `detail.sharpen.radius` 1,5; Vitest: `PUT` đúng trường sau 1 giây |
| 7 | Undo, Redo, Lịch sử, Reset to auto áp dụng cho trường mới | **PASS** | Vitest: Undo, Redo và nhấp đúp áp dụng cho HSL (Recipe là một khối nên cơ chế chung của d6c1 áp dụng cho mọi trường). **Chỉ kiểm bằng Vitest**, chưa e2e cho trường mới |
| 8 | **Độ khớp** Editor so với `GET /preview` của máy chủ cùng Recipe có chỉnh tay HSL và Chi tiết (gộp khối 4×4 trung bình < 4, tối đa < 40) | **PASS** | e2e (Chrome và Edge giống hệt nhau, RAW thật, 1800 px, Recipe có `orange.sat` 60, clarity 40, khử nhiễu 30, bán kính 1,5): từng điểm ảnh trung bình 4,279, p95 14, tối đa 67 (gồm nhiễu nén JPEG của ảnh máy chủ); **gộp khối 4×4: trung bình 0,708, p95 2, tối đa 8** (d6c1 với Recipe chủ đề: 0,704, 2, 9) |
| 9 | Độ mượt và ổn định khi kéo (kéo liên tục ở 60 Hz: số lần vẽ bản tạm; `sizeSpreadPx` < 1) | **PASS** | e2e: `sizeSpreadPx` **0** ở mọi thanh, cả hai trình duyệt. Chrome: HSL 13 lần vẽ trong 0,50 s (30,8 ms mỗi khung), clarity 10 trong 0,40 s (38,9 ms), khử nhiễu 18 trong 1,08 s (56,8 ms). Edge: HSL 11 trong 0,63 s (42,9 ms), clarity 8 trong 0,47 s (58,7 ms), khử nhiễu 15 trong 1,16 s (76,0 ms). Ngưỡng test (≥ 5 lần HSL, ≥ 3 lần khử nhiễu) là đề xuất của trợ lý |
| 10 | i18n: hai tệp cùng khóa, không chữ viết cứng | **PASS** | `npm run check:i18n`: **288 khóa**, `en` và `vi` khớp (d6c1: 264) |
| 11 | A11y: axe 0 serious/critical ở Editor với HSL và Chi tiết mở; bàn phím; tương phản | **PASS có điều kiện khai báo** | e2e (`expectNoSeriousA11y`, 2 trình duyệt): 0 `serious` hoặc `critical` với cả hai nhóm mở; bàn phím: Enter trên tiêu đề nhóm, mũi tên chuyển dải HSL; tương phản không đổi (`check_contrast.cjs`: mọi cặp đạt, `--border-strong` 3,58:1). **Chưa thử trình đọc màn hình thật**; ô màu HSL (30 px, khác mục tiêu 44 px của nút) chưa kiểm bằng cảm ứng |
| 12 | Chrome và Edge; không cuộn ngang ở 768, 1024, 1280, 1440 px; không mạng ra ngoài, không vi phạm CSP | **PASS** | Playwright `chrome` và `edge`: **28 passed** (14 mỗi trình duyệt); bố cục `scrollWidth - clientWidth ≤ 0` ở 4 độ rộng với HSL và Chi tiết mở; fixture `guard`: 0 yêu cầu ra nguồn gốc khác, 0 vi phạm CSP, 0 lỗi JavaScript |
| 13 | Hồi quy | **PASS** | Vitest **164 passed** (13 tệp; Haiku 3 lần, controller chạy lại trên dự án; thư mục thử 8 lần liên tiếp đều 164); e2e d6a (7), d6b (3), d6c1 (3) vẫn đạt trên cả hai trình duyệt; `crates/` và `tools/` không đổi (bảng băm d6c1 khớp 9/9 và 1/1) nên wasm không đổi (655383 byte sau `wasm-bindgen`); giấy phép: không thêm gói (11 gói npm chạy thật, 0 ngoài nhóm thoáng; Rust không đổi); log máy chủ 1011 dòng: 0 bí mật, 0 đuôi RAW, 0 `RAW_DECODE_LIMIT`, `/masks` và xem trước toàn `200` trừ 2 yêu cầu `/masks` trả `304` (xem điểm lệch 4) |
| 14 | Tài liệu | **PASS** | `ui-ux.md` (2.3: HSL và Chi tiết đã cài; mục 3: **thêm hàng Chi tiết** còn thiếu từ trước), tài liệu này, `GD1d6c2a.json` và `GD1d6c2a-huong-dan-duyet-hsl-chi-tiet.md` |
| 16 | Ảnh Trước (nút Before) không che ảnh đã chỉnh khi chỉnh; nhãn; thả phím `\` khi mất focus; cảnh báo render treo (điều chỉnh sau khi chủ dự án thử, 2026-11-19) | **PASS** | Vitest `beforeStall.test.tsx` (6 test; mỗi hành vi hỏng khi tạm bỏ mã: bỏ `setBefore(false)`, bỏ `blur`, bỏ `onStall`): bật Before rồi kéo thanh, nhập số, nhấp đúp, Undo, Redo, Ctrl+Z đều đưa về ảnh đã chỉnh; tự lưu không tắt Before; giữ `\` tạm thời không bị kéo thanh tắt, nhả phím hoặc `blur` thì hết; render quá 8 giây hiện cảnh báo `role="alert"` và hết khi vẽ được ảnh kế tiếp; render nhanh không bao giờ hiện cảnh báo; e2e (2 trình duyệt): bật Before, kéo Whites → nút `aria-pressed` false, nhãn mất, ảnh đã chỉnh đổi |
| 15 | Duyệt bằng mắt của chủ dự án | **PASS có điều kiện khai báo** | chủ dự án chốt 2026-11-19, nguyên văn "duyệt"; trước đó nhận xét "HSL và Detail khá tốt rồi". Biên bản không ghi đã xem từng mục, không ghi đã thử lại đúng thao tác Undo/Lịch sử trên bản sửa, không nhận xét tiếng Việt, màu ô hay bước thanh; tham số và bản dịch giữ giá trị đề xuất |

## Kết quả đo

- **Web (sau sửa lỗi Before):** `tsc` thoát 0; `check:i18n` **290** khóa; **Vitest 170 passed** (14 tệp: d6c1 144 cộng `editorPure.test.ts` thêm 7, `d6c2a.test.tsx` 13 và `beforeStall.test.tsx` 6; Haiku 3 lần, controller chạy lại trên dự án, thư mục thử 5 lần liên tiếp); build: JS **378334** byte (d6c1 371519), CSS **21551** byte (d6c1 20284), WASM 655383 byte (không đổi). (Trước sửa: 288 khóa, Vitest 164, JS 377289, CSS 21271.)
- **Playwright thật (sau sửa lỗi Before: 28 passed, 18,4 phút; `sizeSpreadPx` 0 ở mọi dòng; `d6c2a parity` blocks4 mean 0,711, p95 2, max 8; log máy chủ 921 dòng: 0 bí mật, 0 đuôi RAW, 0 `RAW_DECODE_LIMIT`, xem trước và `/masks` chỉ `200` (70) và `304` (2); Chrome và Edge: `d6c2a drag` HSL 12 và 11 lần vẽ trong 0,4 s, clarity 11 trong 0,33 s, khử nhiễu 21 trong 1,0 s, khoảng 46 ms mỗi khung):** **28 passed** (24,6 phút; d6c1: 26 passed, 15,2 phút; thêm 1 test mỗi trình duyệt, kèm phép so ảnh máy chủ với khử nhiễu ở 1800 px nên lâu hơn), 0 hỏng. Test d6c2a: kéo HSL, Chi tiết, đặt giá trị bằng ô số, lưu, so với `GET /preview`, tải lại trang.
- **Xem trước qua HTTP trong e2e:** 60 yêu cầu `preview` và `theme-preview` toàn `200`; 11 yêu cầu `/masks`: 9 `200`, 2 `304`.

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Xem trước clarity và khử nhiễu là xấp xỉ so với ảnh xuất nguyên độ phân giải (engine chỉ co sharpen theo `scale`) | spec mục 4.6; GĐ2e | giao diện có ghi chú ở nhóm Detail; chưa đo độ lệch riêng của hai phép này ở nguyên độ phân giải |
| 2 | Kéo khử nhiễu chậm hơn các thanh khác: khoảng 57 ms mỗi khung ở Chrome và 76 ms ở Edge (15 đến 18 lần vẽ mỗi giây) | spec mục 4.4, S-10 | chủ dự án cảm nhận khi duyệt; có thể đổi sang chỉ thấy khi thả |
| 3 | Màu 8 ô HSL (minh họa), ô 30 px, bước thanh (Radius 0,1; còn lại 1), thứ tự và mở sẵn các nhóm, bản dịch tiếng Việt mới là đề xuất của trợ lý | quy tắc 1 | chủ dự án đổi được; chưa hiệu chuẩn |
| 4 | Plan ghi `/masks` "toàn 200" nhưng 2 yêu cầu `/masks` trả `304` | ETag: trình duyệt gửi `If-None-Match` khi đã đệm (tải lại trang trong e2e); đúng thiết kế d6b, d6c1 | controller quyết: chấp nhận 200 hoặc 304, không có mã lỗi nào |
| 5 | Độ khớp trong e2e đo gộp khối 4×4 với JPEG 85 của máy chủ; độ khớp chính xác (tối đa 1 bậc) chỉ đo ở S-10 với bản không nén và với Recipe chủ đề, chưa với giá trị HSL và Chi tiết bất kỳ | như d6c1 | |
| 6 | Undo, Redo cho trường mới chỉ kiểm bằng Vitest (không e2e) | cơ chế chung của d6c1 | |
| 7 | Mỗi lần lưu là một revision (kéo nhiều thanh HSL sinh nhiều revision) | như d6c1 | |
| 8 | Chưa thử: trình đọc màn hình thật, Firefox, cảm ứng; không HTTPS | ngoài phạm vi | |
| 9 | Chưa có: Color grading và Đường cong (d6c2b), LUT (hoãn: chưa có thư viện LUT, API tải LUT, đường truyền LUT vào WASM), vùng và cọ (d6c3), nút "Reset cả nhóm" (chủ dự án không chọn) | phạm vi d6c2a | |

## Phát hiện

- **Độ khớp WASM so với CPU của HSL và Chi tiết chỉnh tay đạt ngay** (rủi ro số 1 của spec): với `orange.sat` 60, clarity 40, khử nhiễu 30, bán kính 1,5, lệch gộp khối 4×4 trung bình 0,708 (Recipe chủ đề của d6c1: 0,704), tối đa 8; cả hai trình duyệt giống hệt.
- **Phép đo số lần vẽ phụ thuộc độ dài cửa sổ đo:** lần đầu kéo khử nhiễu chỉ đo 0,15 s nên chỉ 2 lần vẽ và hỏng ngưỡng; kéo dài cửa sổ lên khoảng 1 s cho 15 đến 20 lần. Số khung hình thật phụ thuộc cả tốc độ vòng lặp `requestAnimationFrame` của trình duyệt headless (cao hơn 60 Hz).
- **Edge chậm hơn Chrome khi kéo** (khoảng 1,3 đến 1,4 lần mỗi khung ở cả ba nhóm), không do mã.

## Việc còn mở sau GĐ1d6c2a

d6c2b (Color grading: 3 bánh xe và Đường cong tông: điều khiển tự vẽ, cần brainstorm, spec và plan riêng); LUT (cần thư viện LUT); d6c3 (vùng và cọ); lệnh câu chữ; chủ đề cá nhân; d6d (HTTPS); chỉnh chi tiết phần auto-edit (chủ dự án nêu ở d6b); WebSocket dự phòng; cảnh báo kích thước ZIP; auto-edit hàng loạt; giao diện quản trị; d4 hoãn.

## Điều chỉnh sau khi chủ dự án thử (2026-11-19)

Chủ dự án thử d6c2a và nhận xét: "HSL và Detail khá tốt rồi"; đồng thời báo một lỗi: **"sau khi tôi thao tác undo với history thì hệ thống lại bị lỗi kéo thanh nào cũng không có tác động gì tới ảnh"** (khi hỏi chọn triệu chứng "thanh kéo vẫn di chuyển nhưng ảnh đứng yên"; chưa thử F5). Chủ dự án cũng hỏi nên cho chọn mask để chỉnh thanh kéo không (trả lời: nên, là d6c3 của lộ trình; chia d6c3a giao diện chọn lớp Da, Nền, Người với hai thanh engine đã hỗ trợ `exposure` và `temp`, d6c3b mở rộng engine cho các thanh còn lại, d6c3c cọ; chờ chủ dự án chọn thứ tự với d6c2b).

**Điều tra (superpowers:systematic-debugging):** không tái hiện được bằng kịch bản tự động trên Chrome và Edge (tốc độ chậm và nhanh; Undo nhiều lần, Redo, Ctrl+Z khi đứng trên thanh kéo, mở Lịch sử, Restore ba mục mới nhất, Reset to auto, Undo của Reset): sau mỗi bước kéo thanh vẫn đổi ảnh, không banner lỗi, không hộp thoại, trạng thái lưu đúng (revision tăng theo từng lần tự lưu). Đã loại trừ: trình duyệt chọn card AMD (Chrome và Edge, có và không headless, đều chọn NVIDIA Ampere); `Editor.render` trả lại trạng thái đúng ở mọi đường thoát; bộ giảm trạng thái, tự lưu, hộp thoại xung đột và Lịch sử không có đường nào kẹt (Vitest tái hiện chuỗi kéo, thả, Undo, Lịch sử, Restore rồi kéo lại đều đạt).

**Nguyên nhân khả dĩ nhất trong mã (chưa chứng minh là nguyên nhân lần của chủ dự án):** nút **Before** là nút bật/tắt; đang bật thì ảnh Trước phủ lên canvas nên kéo thanh trông như không có tác dụng (khớp triệu chứng "thanh kéo vẫn di chuyển, ảnh đứng yên, không báo lỗi"); nó nằm cạnh Undo, Redo, Reset to auto, History. **Sửa:** mọi thao tác chỉnh của người dùng tắt Before (`userDispatch`; tự lưu không tắt); nhãn "Showing the original photo" phủ trên ảnh khi đang xem ảnh Trước; mất focus cửa sổ khi đang giữ `\` thì thả; **giám sát render treo** (quá 8 giây: cảnh báo `role="alert"` và `console.warn`) để nếu nguyên nhân thật là render treo thì lần sau thấy được thay vì im lặng. Chi tiết: spec mục 9; phụ lục plan `2026-11-19-edp-gd1d6c2a-before-fix-addendum.md`.

**Nếu lỗi còn xảy ra:** chủ dự án nhìn nút **Before** có sáng không, thử **F5** và mở console (F12) tìm dòng `[editor] lần render chạy quá ...` hoặc cảnh báo "The preview is taking too long to draw"; đó là bằng chứng để điều tra tiếp (động cơ WASM, GPU).

## Đóng GĐ1d6c2a (2026-11-19)

Chủ dự án chốt "duyệt". Giới hạn còn lại: lỗi "Undo với Lịch sử rồi kéo thanh không đổi ảnh" chưa tái hiện được, bản sửa theo nguyên nhân khả dĩ nhất (nút Before) và biên bản không xác nhận lỗi hết; nếu tái hiện, dùng bằng chứng ở mục trên (nút Before, F5, cảnh báo vàng, console `[editor] lần render chạy quá ...`). Việc còn mở: d6c2b (Color grading, Đường cong), LUT (hoãn), d6c3 (chỉnh theo vùng: chọn mặt nạ Da, Nền, Người rồi chỉnh sáng và nhiệt độ; cọ), lệnh câu chữ, chủ đề cá nhân, d6d (HTTPS), chỉnh chi tiết auto-edit, WebSocket dự phòng, cảnh báo kích thước ZIP, auto-edit hàng loạt, quản trị, d4 hoãn.
