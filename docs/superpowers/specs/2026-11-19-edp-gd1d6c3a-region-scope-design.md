# GĐ1d6c3a — Chỉnh theo vùng trong Editor: bộ chọn phạm vi và lớp phủ

Ngày: 2026-11-19. Trạng thái: **nháp, chờ chủ dự án duyệt**. Lát đầu của d6c3 (chỉnh vùng và cọ). Dựa trên: UC-006, FR-018, FR-020 (SRS); `docs/specs/recipe-theme.md` (lớp vùng GĐ2g), `docs/ux/ui-ux.md` mục 4; spec GĐ2g (lớp vùng trong engine) và GĐ1d6c1, GĐ1d6c2a (Editor).

## 1. Mục tiêu và quyết định của chủ dự án

Cho người dùng **chọn một vùng (Da, Nền, Người) rồi kéo thanh để chỉnh riêng vùng đó** trong Editor, và **thấy vùng đang chỉnh** trên ảnh. Hiện Editor chỉ có danh sách lớp chỉ đọc (`EditorWorkspace.tsx`, mục Layers); auto-edit đã tự tạo lớp `auto-skin` và `auto-background` (40/42 ảnh thử ở GĐ2g) nhưng người dùng không sửa được.

Quyết định (chủ dự án, 2026-11-19):
- **Mô hình thao tác:** bộ chọn phạm vi `Toàn ảnh | Da | Nền | Người` ở đầu bảng điều khiển; mỗi vùng tối đa một lớp; lớp tự tạo khi chỉnh lần đầu. (Không chọn "danh sách lớp kiểu Photoshop".)
- **Lớp phủ:** nút bật/tắt "Hiện vùng", **mặc định bật khi chọn vùng**.
- **Cọ (tự chọn hoặc sửa vùng khi mặt nạ tự động sai) không nằm trong lát này**: chủ dự án chốt làm ngay sau, là **d6c3b**; các thanh khác cho lớp (contrast, màu, HSL) lùi xuống **d6c3c**. Trong lúc chưa có cọ, mặt nạ tự động sai thì chỉ giảm Opacity, tắt vùng hoặc dùng Toàn ảnh.

## 2. Phạm vi

**Có:**
1. Bộ chọn phạm vi (nhóm nút radio, bàn phím mũi tên như `HslPicker`) ở đầu `editor-panel`.
2. Bảng vùng khi chọn Da, Nền hoặc Người: **Exposure** (−5 đến +5 EV, bước 0,05, mặc định 0), **Warmth** (thanh `adjust.temp`, −100 đến +100, bước 1, mặc định 0; engine đổi ±100 = ±60 mired, dương là ấm), **Opacity** (0 đến 100, bước 1, mặc định 100), nút **Bật/Tắt vùng**, nút **Xóa chỉnh vùng này** (xóa lớp). Khoảng giá trị theo `recipe.schema.json` (`layerAdjust`, `layer.opacity`). Nhấp đúp thanh về mặc định như các thanh khác.
3. Lớp phủ vùng trên ảnh, nút "Hiện vùng".
4. Tải mặt nạ lười (khi cần), khóa vùng khi ảnh không có người.
5. Chấm "có chỉnh" ở nút phạm vi.
6. Máy chủ: `GET /v1/images/{id}/masks?force=1`.

**Không có (để d6c3b và d6c3c):** cọ, feather, expand, invert (engine báo `LAYER_MASK_OPTION_UNSUPPORTED` cho feather và expand), các thanh khác của lớp (engine báo `LAYER_ADJUST_UNSUPPORTED`), nhiều lớp cùng loại, vùng "chủ thể" không phải người, lệnh câu chữ (UC-007), lưu vùng vào chủ đề cá nhân (UC-008 không chứa lớp).

## 3. Giao diện

- **Nút phạm vi** (nhãn EN mặc định, VI chuyển được): *Whole photo / Skin / Background / Person* (Toàn ảnh / Da / Nền / Người). Phạm vi là **trạng thái giao diện** (không nằm trong Recipe, Undo hay tự lưu), mặc định Toàn ảnh, đặt lại khi đổi ảnh. `Person` ứng với `mask.type: subject`.
- Chọn vùng: `ControlsPanel` (các nhóm Basic, Tone, Color, HSL, Detail) được thay bằng **bảng vùng** (mục 2 điểm 2) kèm một dòng ghi chú: các thanh khác chỉ chỉnh được cho Toàn ảnh. Về Toàn ảnh thì bảng cũ hiện lại, giữ nguyên trạng thái nhóm thu gọn.
- Lớp của một vùng là **lớp đầu tiên có `mask.type` tương ứng** (da → `skin`, nền → `background`, người → `subject`), kể cả lớp do auto-edit tạo; giá trị thanh hiển thị đúng giá trị đã lưu. Chưa có thì hiện giá trị mặc định và **tạo lớp ở lần chỉnh đầu**: `{ id: "region-<skin|background|subject>", enabled: true, opacity: 100, mask: { type }, adjust: { ... } }` (không đặt `name`; giao diện hiển thị tên theo nhãn phạm vi). Còn lớp thứ hai cùng loại (do API) thì chỉ chỉnh lớp đầu và ghi chú "còn N lớp cùng loại".
- **Chỉnh sửa không bao giờ để ảnh "đứng yên":** chỉnh Exposure hoặc Warmth trên lớp đang tắt thì **tự bật lại lớp** (cùng nguyên tắc đã sửa cho Before ở GĐ1d6c2a); lớp tắt hoặc Opacity 0 hiện dòng trạng thái "Vùng đang tắt" hoặc "Opacity 0%".
- **Chấm "có chỉnh"** ở nút phạm vi khi lớp của vùng tồn tại, đang bật và có `exposure`, `temp` khác 0 (mẫu như `groupModified`).
- **Lớp phủ:** nút `aria-pressed` "Show region" (Hiện vùng), mặc định bật khi vào phạm vi vùng, ẩn ở Toàn ảnh. Vẽ mặt nạ 256×256 lên một `<canvas>` phụ đặt trong khung phóng thu cùng ảnh (CSS kéo giãn về đúng khung ảnh, nội suy của trình duyệt), tô một màu với alpha = mặt nạ × hệ số; Da và Người dùng mặt phẳng `skin` và `person`, Nền dùng `1 − person` (đúng cách engine suy ra). Lớp phủ `pointer-events: none`, **chỉ là hình vẽ phụ**: không vào canvas WebGPU, Recipe, ảnh xuất hay phép đo; khi đang kéo thanh thì mờ đi để thấy màu thật. Màu từng vùng và hệ số alpha là đề xuất của trợ lý (kiểm bằng mắt ở bước duyệt).
- **Tải mặt nạ lười:** nút Da, Nền, Người được bấm khi chưa có mặt nạ thì hiện "Finding the region…" (Đang tìm vùng…) với vòng quay, thanh vùng khóa cho tới khi xong (mô hình chạy vài giây trên máy chủ).
- **Không tìm thấy người:** sau khi có mặt nạ, nếu tỷ lệ ô `person ≥ 0,5` dưới **0,05** (cùng định nghĩa và ngưỡng `person_fraction`, `min_person_fraction` của auto-edit GĐ2g) thì ba nút vùng bị khóa, phạm vi trở về Toàn ảnh, hiện "No person found in this photo. Use Whole photo." (đồng thời gợi ý cọ ở bản sau là việc của d6c3b, nên chưa nhắc cọ trong lời nhắn).
- **Mặt nạ lỗi:** đã có biểu ngữ `masksFailed`; ba nút vùng khóa, phần còn lại của Editor dùng bình thường.
- Danh sách lớp chỉ đọc hiện nay bị gỡ (nút phạm vi thay thế).
- Truy cập: nút phạm vi là nhóm radio có tên, mũi tên chuyển vùng; thanh dùng lại `Slider`; nút bật/tắt `aria-pressed`; tiếng Việt và tiếng Anh đủ khóa (kiểm bằng `check:i18n`).

## 4. Dữ liệu và luồng

- **Máy chủ** (thay đổi Rust duy nhất): `GET /v1/images/{id}/masks` thêm tham số `force=1`: không trả `204` khi Recipe mới nhất không có lớp, mà tính mặt nạ như thường (cùng khóa cache `masks-ev<mask_ev>`). Không có `force` thì hành vi cũ (204). Lý do: Editor cần mặt nạ để thêm lớp đầu tiên cho ảnh chưa có lớp nào.
- **Phiên Editor** (`useEditorSession`): giữ mặt nạ đã giải mã (hiện chỉ đưa vào engine) và thêm `loadMasks()` (gọi `?force=1`, `engine.setMasks`, lưu mặt nạ cho lớp phủ và phép đo `person`). Trạng thái mặt nạ: `idle | loading | ready | failed`; `ready` ngay từ đầu khi Recipe lúc mở đã có lớp (hành vi cũ).
- **Tự tải khi Recipe có lớp mà chưa có mặt nạ:** Undo, Redo hoặc khôi phục Lịch sử có thể đưa về Recipe có lớp trong khi phiên mở với Recipe không lớp (hôm nay sẽ báo `LAYER_MASK_MISSING`). Khi `layerSummaries(recipe).length > 0` và mặt nạ `idle` thì gọi `loadMasks()` tự động.
- **Chỉnh sửa** đi cùng đường của thanh toàn cục: hàm thuần mới trong `recipeEdit.ts` (`findRegionLayer`, `getRegionValue`, `setRegionValue` tạo lớp nếu thiếu, `setRegionEnabled`, `removeRegionLayer`, `regionModified`) trả Recipe mới; kéo → render nửa độ phân giải, thả → đầy đủ; tự lưu 1 giây; Undo/Redo; Lịch sử; xung đột `base_revision`; mỗi lần lưu là một revision (như d6c1). Lớp chỉ được tạo khi mặt nạ `ready` (khóa thanh khi chưa có) để không gây `LAYER_MASK_MISSING`.
- **Khớp với ảnh xuất:** revision chỉnh tay kế thừa `mask_ev` từ revision trước (đã có ở d5d), nên mặt nạ mà máy chủ tính cho xem trước và xuất file giống mặt nạ Editor đã tải. Không đổi `edp-auto render`, engine hay WASM.

## 5. Tiêu chí ra (đề xuất)

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | Hàm lớp thuần đúng: tìm lớp theo loại (kể cả lớp `auto-*`), đặt giá trị tạo lớp mới đúng schema, kẹp biên, bật lại khi chỉnh lớp tắt, xóa lớp, chấm có chỉnh | Vitest |
| 2 | Nút phạm vi: radio có tên, mũi tên, mặc định Toàn ảnh, đổi ảnh thì đặt lại, bảng cũ về lại đúng trạng thái nhóm | Vitest |
| 3 | Bảng vùng hiển thị đúng giá trị của lớp `auto-skin` và `auto-background`; chỉnh Exposure và Warmth đổi Recipe đúng trường; nhấp đúp về mặc định; Opacity; Bật/Tắt; Xóa lớp | Vitest |
| 4 | Lớp phủ: bật mặc định ở vùng, ẩn ở Toàn ảnh, nút bật/tắt, Nền = `1 − person`, mờ khi kéo, không `pointer-events` | Vitest |
| 5 | Tải mặt nạ lười: trạng thái `loading`, khóa thanh, thành công và thất bại; tự tải khi Undo/Redo/Restore đưa về Recipe có lớp | Vitest |
| 6 | Ảnh không có người: ba nút vùng khóa, trở về Toàn ảnh, có lời nhắn (ngưỡng 0,05) | Vitest + e2e (ảnh `cr2`, `x22`) |
| 7 | `GET /masks?force=1`: 200 cho Recipe không lớp; không `force` vẫn 204; ETag và 304 giữ nguyên | test Rust (`edp-api`) |
| 8 | Chỉnh vùng thật: chọn Da, kéo Exposure thì ảnh đổi và **chủ yếu trong vùng da** (đo tỷ lệ điểm ảnh đổi nằm ngoài mặt nạ và ghi nhận; ngưỡng 5% là đề xuất của trợ lý, chốt khi viết plan) | Playwright thật |
| 9 | Ảnh trong trình duyệt khớp ảnh xem trước của máy chủ sau khi lưu có lớp mới (gộp khối 4×4, cùng phép đo d6c1) | Playwright thật |
| 10 | Undo hoàn tác việc tạo lớp; Lịch sử khôi phục đúng; xung đột revision không đổi hành vi | Playwright thật |
| 11 | Kéo thanh vùng mượt: không đổi cỡ ảnh (`sizeSpreadPx` 0), số lần vẽ ghi nhận | Playwright thật |
| 12 | Chrome và Edge; axe 0 serious/critical (có vùng được chọn và lớp phủ); không yêu cầu mạng ra ngoài, không vi phạm CSP, không lỗi JavaScript | Playwright thật |
| 13 | Không đổi Rust ngoài tham số `force`, WASM (`edp_wasm_bg.wasm` 655383 byte), schema, hợp đồng engine; toàn bộ test cũ vẫn đạt | `cargo test --workspace`, Vitest |
| 14 | Chủ dự án duyệt bằng mắt (vùng có đúng chỗ, lớp phủ dễ nhìn, chỉnh có tự nhiên, bố cục không rối) | Duyệt tay |

## 6. Rủi ro và giới hạn đã biết

- Mặt nạ 256×256 thô (S-7: IoU 0,83 da, 0,97 người); viền có thể lem; làm mịn mép guided filter đã đo là không cải thiện (S-8), tùy chọn "mép mềm" dành cho cọ (d6c3b). Mô hình chưa đo công bằng theo tông da.
- Mặt nạ tính trên proxy với `mask_ev` của revision tự động; đổi mạnh phơi sáng toàn cục sau đó không tính lại mặt nạ (giới hạn đã có từ GĐ2g và d5d).
- Lớp phủ là xấp xỉ hình học (kéo giãn 256×256 về khung ảnh) của mặt nạ mà engine lấy mẫu song tuyến tính; đo ở tiêu chí 8.
- Chỉ Warmth theo `temp` của lớp, không phải Kelvin; nhãn và ghi chú phải nói rõ để không lẫn với thanh Kelvin của Toàn ảnh.
- Lần mở đầu tiên chọn vùng ở ảnh chưa có lớp chờ vài giây (mô hình chạy trên máy chủ, CPU); chưa đo thời gian trong spec này, sẽ ghi số đo thật ở kết quả.
- Mô hình mặt nạ nạp lúc `serve`; thiếu mô hình thì `serve` đã thoát (d5c), nên `MODEL_UNAVAILABLE` chỉ còn là trường hợp phòng thủ.
- Chưa thử cảm ứng, trình đọc màn hình thật, Firefox; chưa HTTPS.
- Màu lớp phủ, hệ số alpha, nhãn tiếng Việt, mã `id` lớp tự tạo là đề xuất của trợ lý.

## 7. Công việc sau lát này (đã thống nhất)

d6c3b: **cọ** (thêm/bớt trên mặt nạ tự động và vẽ vùng mới; lưu mặt nạ ở máy chủ qua `mask.ref`, mở rộng API, WASM nhận nhiều mặt nạ có khóa và độ phân giải cao hơn, `edp-auto render` nạp mặt nạ vẽ tay, feather "mép mềm"). d6c3c: thêm các thanh khác cho lớp (contrast, vibrance, saturation, HSL, ...; mở rộng engine và golden). Sau đó: lệnh câu chữ, chủ đề cá nhân, d6d (HTTPS), d6c2b (Color grading và Đường cong).

## 8. Điều chỉnh sau khi thực thi (2026-11-19)

Số đo thật (xem `docs/gd1/GD1d6c3a-results.md`) làm đổi hai điểm của spec:
- **Thời gian tìm vùng lần đầu:** mục 6 viết "vài giây" là dự đoán chưa đo. Số đo e2e ở bản `debug` của máy chủ (mô hình CPU, một job): **24 đến 29 giây** khi chọn vùng ở ảnh chưa có mặt nạ (ảnh không có người). Bản `release` và lần sau (đệm `masks-ev…`) chưa đo. Ảnh có người đã có lớp từ auto-edit thì mặt nạ tải lúc mở Editor.
- **Ngưỡng tiêu chí 8:** "ngưỡng 5% là đề xuất của trợ lý, chốt khi viết plan". Số đo **6,61%** điểm ảnh đổi nằm ngoài vùng da (mặt nạ dưới 0,05; điểm sáng sát viền mặt nạ), nên plan chốt **10%** (đề xuất của trợ lý).
