# GĐ1d6c3b — Cọ và tinh chỉnh mặt nạ: tự chọn, sửa vùng

Ngày: 2026-11-19. Trạng thái: **nháp, chờ chủ dự án duyệt**. Lát thứ hai của d6c3 (chỉnh vùng và cọ). Dựa trên: UC-006, FR-018, FR-019, FR-020 (SRS); `docs/specs/recipe-theme.md` (lớp vùng GĐ2g), `docs/ml/mask-ai.md`, `docs/ux/ui-ux.md` mục 4; spec GĐ2g (lớp vùng trong engine), GĐ1d6c3a (bộ chọn phạm vi và lớp phủ), spike S-7 (độ chính xác mặt nạ), S-8 (guided filter không cải thiện).

## 1. Mục tiêu và quyết định của chủ dự án

Khi mặt nạ tự động (Da, Nền, Người) chưa đúng, hoặc cần chỉnh một vùng không phải người (áo, bầu trời, sản phẩm), cho người dùng **tự vẽ mặt nạ bằng cọ** và tinh chỉnh biên (làm mềm, mở rộng, thu hẹp, đảo ngược). Đây là phần còn lại của FR-019 và AC-FR-019-02 (thiếu một vùng thì vẽ thêm).

Quyết định (chủ dự án, 2026-11-19):
- **Phạm vi cọ:** sửa mặt nạ AI (thêm, bớt trên Da, Nền, Người) **và** vẽ vùng mới từ đầu (không cần mô hình, dùng được cả ở ảnh không có người).
- **Vùng tự vẽ:** nhiều vùng, thêm bằng nút **+ New area** ở thanh phạm vi, mỗi vùng là một lớp có bộ thanh riêng, đổi tên và xóa được; tổng tối đa 16 lớp (FR-020).
- **Lưu nét cọ:** **nét vector trong Recipe** (`layers[].mask.strokes`), mặt nạ dựng lại tất định bằng mã Rust chung (WASM trong trình duyệt, native ở máy chủ và `edp-auto`). Không có API, bảng hay tệp mặt nạ mới. (Không chọn "bitmap lưu ở máy chủ".)
- **Tinh chỉnh biên làm cùng lát này:** Feather, Expand/Shrink, Invert.
- Các thanh khác cho lớp (contrast, vibrance, saturation, HSL) vẫn là **d6c3c**.

## 2. Phạm vi

**Có:**
1. Mô hình dữ liệu: `mask.strokes` trong `Layer` (`edp-core`), schema, kiểm biên và giới hạn.
2. Hàm dựng mặt nạ cuối `resolve_layer_masks` trong `edp-core` (nét, Expand, Feather), dùng chung ở `edp-wasm`, `edp-api`, `edp-auto`.
3. Engine **không đổi** (mặt nạ cuối đưa vào `LayerMasks` theo khóa `layer:<id>`); `feather` và `expand` hết bị báo `LAYER_MASK_OPTION_UNSUPPORTED`.
4. `edp-wasm::Editor`: dựng mặt nạ từ Recipe và mặt phẳng AI, đệm theo lớp; `layer_mask` để vẽ lớp phủ.
5. Giao diện: nút **+ New area**; mục **Mask** trong bảng vùng (Paint, Add/Erase, Size, Hardness, Feather, Expand, Invert, Clear strokes); con trỏ cọ; vẽ trên ảnh; Undo từng nét; đổi tên và xóa vùng; lớp phủ hiện mặt nạ cuối.
6. Xem trước máy chủ và xuất file khớp Editor (cùng mã dựng mặt nạ).

**Không có:** các thanh khác cho lớp (d6c3c); bút cảm ứng áp lực; chọn thông minh (magic wand, smart select); mặt nạ AI cho vật không phải người; dọn revision cũ khi Recipe phình; sao chép mặt nạ giữa ảnh; lưu vùng vào chủ đề cá nhân (UC-008 không chứa lớp).

## 3. Mô hình dữ liệu

`layers[].mask` (schema `layer.mask`) thêm `strokes` (mặc định rỗng, không xuất khi rỗng):

```json
"mask": { "type": "brush", "feather": 0, "expand": 0, "invert": false,
          "strokes": [ { "mode": "add", "radius": 300, "hardness": 50, "pts": [1200, 3400, 1260, 3420] } ] }
```

- `mode`: `add` (thêm vào vùng) hoặc `erase` (bớt khỏi vùng).
- `radius`: số nguyên 5 đến 2500, **phần mười nghìn của cạnh dài ảnh** (300 = 3%).
- `hardness`: 0 đến 100 (0 mềm hoàn toàn, 100 cứng).
- `pts`: mảng phẳng số nguyên `x0, y0, x1, y1, ...`, mỗi giá trị 0 đến 10000 (phần mười nghìn của chiều tương ứng của ảnh; 0,01% độ chính xác); độ dài chẵn, tối thiểu 2 (một chấm); nối các điểm thành đường gấp khúc.
- `type: brush` là vùng tự vẽ (mặt nạ gốc rỗng). `type` `skin`, `background`, `subject` cũng có thể có `strokes` (sửa mặt nạ AI). Trường `ref` cũ của schema không dùng (bỏ qua).
- **Giới hạn** (đề xuất của trợ lý, chủ dự án duyệt cùng spec): tối đa **200 nét mỗi lớp**, **1000 điểm mỗi nét**, **20000 điểm mỗi Recipe**. Vượt giới hạn là lỗi kiểm Recipe (`RECIPE_INVALID`, không kẹp âm thầm); giao diện chặn vẽ thêm và báo. Kích thước tối đa khoảng 120 KB cho 20000 điểm (dưới giới hạn thân JSON 2 MB mặc định của máy chủ).
- Vùng tự vẽ mới: `{ "id": "area-<n>", "enabled": true, "opacity": 100, "mask": { "type": "brush" }, "adjust": {} }` (`name` chỉ có khi đổi tên; hiển thị mặc định "Area N", tiếng Việt "Vùng N").

## 4. Dựng mặt nạ cuối (`edp-core`)

`resolve_layer_masks(recipe, base: &LayerMasks, width, height) -> Result<LayerMasks, String>` trả `base` cộng thêm, cho mỗi lớp **bật** có chỉnh sửa mặt nạ, một mặt nạ cuối ở khóa `layer:<id>`. `width`, `height` là **kích thước ảnh gốc** (không phải proxy), để mọi nơi cho cùng lưới.

- **Lớp có chỉnh sửa** (`has_mask_edits`): `type` là `brush`, hoặc `strokes` không rỗng, hoặc `expand` ≠ 0, hoặc `feather` ≠ 0. `Layer::mask_key()` trả `layer:<id>` cho các lớp này; lớp không chỉnh sửa giữ khóa cũ (`skin`, `background`, `person`) nên đường cũ không đổi (giống từng bit khi không có lớp chỉnh sửa).
- **Lưới cố định:** cạnh dài **1024**, cạnh ngắn `round(1024 × ngắn / dài)` tối thiểu 1, ô vuông. Cọ và mặt nạ AI đều đưa về lưới này.
- **Thứ tự:** (1) mặt nạ gốc: AI (lấy mẫu song tuyến tính từ mặt nạ 256×256 tại tâm ô, `Mask::sample`) hoặc 0 cho `brush`; (2) áp từng nét theo thứ tự mảng; (3) Expand; (4) Feather; (5) `invert` do **engine** áp (không đổi); (6) nhân `opacity` (engine).
- **Một nét:** đường gấp khúc qua các điểm, bán kính `R` = `radius`/10000 × 1024 ô, `h` = `hardness`/100. Mỗi ô có tâm tại `(i + 0,5, j + 0,5)`; `d` là khoảng cách từ tâm ô đến đoạn gần nhất (một điểm thì đến điểm đó). Độ phủ `a(d)`: `1` khi `d ≤ R − w`, giảm theo `1 − s²(3 − 2s)` với `s = (d − (R − w)) / w` khi `R − w < d < R`, `0` khi `d ≥ R`; `w = max(R × (1 − h), 1)` ô (biên luôn mềm ít nhất một ô). Chỉ dùng phép `+ − × /`, so sánh và `sqrt` (không lượng giác) để kết quả giống nhau ở WASM và native.
- **Hợp nét:** `add`: `m = max(m, a)`; `erase`: `m = m × (1 − a)`.
- **Expand** `e` ∈ [−50, 50]: bán kính `ρ = |e| / 50 × 5% × 1024` ô (e = ±50 là 5% cạnh dài; đề xuất của trợ lý). `e > 0`: giãn nở xám (max trong đĩa bán kính ρ); `e < 0`: co (min trong đĩa); đĩa gồm các ô `dx² + dy² ≤ ρ²`, biên ngoài kẹp vào ô biên. `e = 0`: bỏ qua.
- **Feather** `f` ∈ [0, 100]: làm mờ gần Gaussian `σ = f / 100 × 5% × 1024` ô bằng **ba lượt box blur** theo công thức chuẩn (độ rộng hộp từ `σ`), biên kẹp; `f = 0` bỏ qua. (Đơn vị "% cạnh dài" ở `recipe-theme.md` mục 3 nay được định nghĩa: toàn thang = 5% cạnh dài.)
- Kết quả giữ trong [0, 1]; `Mask::new` kiểm hợp lệ.
- **Cần mô hình khi nào:** chỉ khi có lớp bật thuộc loại AI (`skin`, `background`, `subject`). Recipe chỉ có lớp `brush` thì **không** chạy mô hình ở `edp-api` và `edp-auto` (hôm nay chạy khi `layers` không rỗng), và Editor không tải mặt nạ AI.
- **Kiểm "chưa hỗ trợ":** `Layer::unsupported()` bỏ `mask.feather` và `mask.expand` (đã có hàm dựng); mã `LAYER_MASK_OPTION_UNSUPPORTED` không còn phát sinh. Lớp cần khóa `layer:<id>` mà thiếu mặt nạ thì vẫn `LAYER_MASK_MISSING: <id>` (lỗi to rõ nếu có nơi gọi quên gọi hàm dựng).

## 5. Các nơi gọi

- **`edp-wasm::Editor`:** `set_source_size(width, height)` (kích thước ảnh gốc, một lần); `render` gọi `resolve_layer_masks` với mặt phẳng AI đã nạp và kích thước đó; **đệm** mặt nạ cuối theo lớp (khóa = băm JSON của `mask` và `type` của lớp cùng kích thước; mặt nạ AI đổi thì xóa đệm) để kéo thanh Opacity hay Exposure không dựng lại; `layer_mask(recipe_json, layer_id) -> Float32Array` (và `mask_grid() -> [w, h]`) trả mặt nạ cuối (trước `invert`) cho lớp phủ.
- **`edp-api`:** `preview::masks_for` và `render` dùng hàm dựng (kích thước gốc lấy từ `image.width`, `image.height`); chạy mô hình chỉ khi cần AI. `GET /v1/images/{id}/masks` (mặt phẳng AI) **không đổi**.
- **`edp-auto`:** `render` và `session` gọi hàm dựng với kích thước ảnh đã giải mã; chạy mô hình chỉ khi cần AI.
- **`edp-theme`, `edp-engine`, shader:** không đổi (`auto_edit_with_subject` vẫn tạo lớp `skin` và `background` không có nét).
- **Recipe (`edp-core`):** `Stroke`, `LayerMask.strokes`; `validate_layers` kiểm khoảng và giới hạn; `clamp_layers` kẹp `radius`, `hardness`, `pts`; `docs/specs/recipe.schema.json` cập nhật. Không có migration cơ sở dữ liệu.

## 6. Giao diện (`web/`)

- **Thanh phạm vi:** `Whole photo | Skin | Background | Person | <vùng tự vẽ…> | + New area`. Vùng tự vẽ là nút radio như các vùng khác (chấm khi có chỉnh `exposure`, `temp`); các nút vùng tự vẽ **không bao giờ bị khóa** (không phụ thuộc người). `+ New area` tạo lớp `brush` rỗng và chọn nó; đủ 16 lớp thì tắt nút kèm lời nhắn.
- **Bảng vùng** giữ Exposure, Warmth, Opacity, Area on, Remove (xóa lớp) như d6c3a, thêm: với vùng tự vẽ, ô **đổi tên** (giữ trong `layer.name`); mục **Mask**:
  - nút **Paint** (`aria-pressed`) bật chế độ cọ; **Add** | **Erase** (nhóm radio); **Size** (0,05% đến 25% cạnh dài, bước 0,05%; mặc định 3%) và **Hardness** (0 đến 100; mặc định 50), cả hai đề xuất của trợ lý và nhớ ở `localStorage` khóa `edp.editor.brush`;
  - **Feather** (0 đến 100), **Expand** (−50 đến +50), nút **Invert** (`aria-pressed`), **Clear strokes** (xóa hết nét của lớp, một bước Undo; tắt khi không có nét).
- **Chế độ Paint:** con trỏ là vòng tròn đúng cỡ cọ (theo mức phóng thu); nhấn và kéo để vẽ (một lần nhấn đến thả là một nét, là **một bước Undo**, một lần tự lưu như thanh kéo); điểm thêm vào nét khi con trỏ cách điểm trước tối thiểu `radius / 4` (đề xuất của trợ lý) và gộp theo khung hình; **dịch ảnh** bằng giữ Space hoặc nút chuột giữa rồi kéo (kéo chuột trái không dịch ảnh; nhấp đúp không đổi mức phóng thu khi Paint bật); lăn chuột vẫn phóng thu; `[` và `]` đổi Size, `X` đổi Add và Erase, `Esc` tắt Paint (đề xuất của trợ lý). Rời vùng tự vẽ hay đổi phạm vi thì tắt Paint.
- **Vẽ lên Recipe:** mỗi lần di chuyển đưa Recipe tạm (hành động `drag` của bộ giảm trạng thái, như thanh kéo), thả chuột thì `commit`. Lần vẽ đầu ở Da, Nền, Người chưa có lớp thì tạo lớp của vùng (như d6c3a) rồi thêm nét. Đủ giới hạn nét hoặc điểm thì Paint báo "limit reached" và không thêm.
- **Lớp phủ:** vẫn nút Show region; nguồn là `Editor.layer_mask` của lớp đang chọn (mặt nạ cuối, đã tính `invert` ở phía giao diện: `1 − m` khi `invert` bật) thay cho mặt phẳng AI thô khi lớp có chỉnh sửa; lớp chưa tồn tại thì như d6c3a. Mặt nạ cuối vẽ ở lưới 1024.
- Mặt nạ AI chỉ được tải khi có lớp AI (`needsAiMasks(recipe)`): sửa quy tắc tự tải của d6c3a (hôm nay tải khi có bất kỳ lớp nào).
- Truy cập: Paint, Add/Erase, Invert là nút hoặc radio có tên; thanh dùng `Slider`; vòng tròn cọ `aria-hidden`; thao tác chỉ bằng bàn phím cho cọ **chưa có** (cọ cần chuột; khai báo giới hạn). Tiếng Việt và tiếng Anh đủ khóa.

## 7. Tiêu chí ra (đề xuất)

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | `Stroke` và `LayerMask.strokes`: đọc, ghi, mặc định rỗng không xuất; kiểm khoảng, độ dài `pts` chẵn, giới hạn 200, 1000, 20000 (lỗi, không kẹp âm thầm); kẹp trường số; schema JSON khớp | test Rust `edp-core`, kiểm schema |
| 2 | Dựng một nét (chấm, đoạn, nhiều đoạn; Add, Erase; hardness 0, 50, 100; biên ảnh, hai nét chồng) đúng định nghĩa mục 4 | test Rust so tham chiếu độc lập (Python numpy tự viết cùng công thức) |
| 3 | Expand (+, −, 0) và Feather (0, giữa, tối đa) đúng định nghĩa; kết quả trong [0, 1]; không đổi khi tham số bằng 0 | test Rust so tham chiếu numpy |
| 4 | `resolve_layer_masks`: khóa `layer:<id>`; lớp không chỉnh sửa giữ khóa và **giống từng bit** như trước; AI gốc lấy mẫu đúng; `brush` gốc rỗng; lớp tắt bị bỏ qua; tất định (chạy hai lần giống từng byte) | test Rust |
| 5 | Engine: `feather`, `expand` hết bị từ chối; render GPU với mặt nạ cuối khớp tham chiếu CPU (ΔE2000, lệch 8-bit như GĐ2g) trên 3 backend native | test engine |
| 6 | `edp-wasm`: `set_source_size`, `layer_mask`, đệm; build `wasm32` được; WASM đổi (kích thước ghi nhận) | build, test Rust |
| 7 | Xem trước `edp-api` và `edp-auto render` dùng hàm dựng; chỉ chạy mô hình khi cần AI; Recipe chỉ lớp `brush` xuất được khi không có mô hình; xuất khớp xem trước máy chủ | test Rust, `edp-auto` thật |
| 8 | Hàm giao diện thuần: tạo lớp `brush`, đặt tên, thêm nét, xóa nét, giới hạn, `needsAiMasks`, tọa độ con trỏ sang phần mười nghìn khi có phóng thu và dịch | Vitest |
| 9 | Thanh phạm vi và bảng vùng: `+ New area`, nút vùng tự vẽ không khóa khi không có người, đổi tên, xóa, đủ 16 lớp, mục Mask, Paint bật tắt, Add/Erase, Size, Hardness, Feather, Expand, Invert, Clear | Vitest |
| 10 | Vẽ: một lần kéo là một nét và một bước Undo; Undo, Redo từng nét; không dịch ảnh khi Paint; Space dịch; giới hạn báo; con trỏ cọ đúng cỡ | Vitest + Playwright |
| 11 | Vẽ thật trên RAW thật: vẽ vùng tự vẽ rồi chỉnh Exposure: ảnh chỉ đổi trong vùng vẽ (đo tỷ lệ điểm ảnh đổi ngoài vùng); Erase trên Da bớt vùng; lưu đúng `strokes`; Undo từng nét; khớp ảnh xem trước máy chủ (gộp khối 4×4) | Playwright thật |
| 12 | Ảnh không có người: tạo và vẽ vùng tự vẽ, chỉnh Exposure được, không gọi mô hình | Playwright thật |
| 13 | Vẽ mượt: ghi nhận số lần vẽ, thời gian mỗi nét, thời gian dựng mặt nạ (Feather, Expand lớn nhất); `sizeSpreadPx` 0 | Playwright thật (ghi số đo, không có ngưỡng đặt sẵn) |
| 14 | Chrome và Edge; axe 0 serious/critical (có Paint bật); không mạng ra ngoài, không vi phạm CSP | Playwright thật |
| 15 | Test cũ vẫn đạt (Vitest, Playwright 32, `cargo test --workspace`); đường mặt nạ AI không chỉnh sửa giống từng bit | toàn bộ |
| 16 | Chủ dự án duyệt bằng mắt (vẽ có tự nhiên, con trỏ và lớp phủ dễ nhìn, Feather/Expand dễ hiểu, bố cục không rối) | Duyệt tay |

## 8. Rủi ro và giới hạn đã biết

- **Tốc độ dựng khi vẽ liên tục và khi kéo Expand, Feather:** dựng lại cả lớp ở lưới 1024 mỗi lần đổi; Expand lớn (đĩa bán kính đến khoảng 51 ô) tốn khoảng 100 phép so sánh mỗi ô. Đệm theo lớp giúp Opacity và Exposure; tốc độ thật đo ở tiêu chí 13. Nếu quá chậm, cách xử lý (cần quyết định riêng, không làm trong spec này): bản tạm khi kéo dựng ở lưới 256, như quy tắc bỏ chi tiết khi kéo.
- **Độ chính xác:** mặt nạ AI 256×256 thô (S-7: IoU 0,83 da, 0,97 người) nên sửa bằng cọ; guided filter không cải thiện (S-8). Lưới 1024 nội suy song tuyến tính nên ở ảnh xuất nguyên độ phân giải biên cọ mềm hơn một chút so với độ phân giải ảnh; chấp nhận (vùng chỉnh cục bộ vốn mềm).
- **Recipe phình:** mỗi nét là một lần lưu và một revision chứa cả Recipe (đến khoảng 120 KB); chưa dọn revision cũ (khai báo). Giới hạn 200, 1000, 20000 là đề xuất của trợ lý.
- **Khớp WASM với native:** dùng cùng mã Rust, chỉ `+ − × /`, so sánh, `sqrt`; chưa có phép so từng byte giữa WASM và native (không có `wasm-bindgen-test`); kiểm gián tiếp bằng độ khớp ảnh Editor và ảnh xem trước máy chủ (tiêu chí 11).
- Công thức Expand và Feather (5% cạnh dài ở toàn thang, đĩa, ba lượt box blur), điểm tối thiểu cách `radius / 4`, mặc định Size 3% và Hardness 50, phím `[` `]` `X` `Esc` là đề xuất của trợ lý.
- **Cọ cần chuột** (chưa bàn phím, cảm ứng, bút áp lực, trình đọc màn hình); chưa Firefox; không HTTPS.
- Thay đổi hợp đồng WASM (`render`, `set_source_size`, `layer_mask`) nên cần build lại `web/src/wasm/pkg`.

## 9. Công việc sau lát này

d6c3c: các thanh khác cho lớp (contrast, vibrance, saturation, HSL; mở rộng engine và golden). Sau đó: d6c2b (Color grading và Đường cong), lệnh câu chữ, chủ đề cá nhân, d6d (HTTPS), dọn revision, chỉnh chi tiết auto-edit.
