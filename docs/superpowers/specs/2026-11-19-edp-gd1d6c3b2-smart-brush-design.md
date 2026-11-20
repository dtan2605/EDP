# GĐ1d6c3b2 — Cọ thông minh (cắt theo biên) và kéo chuột phải để dịch ảnh

Ngày: 2026-11-19. Trạng thái: **bản nháp, chờ chủ dự án duyệt**. Dựa trên: spec GĐ1d6c3b (cọ, `mask_resolve`), spike S-11 ([docs/spikes/S-11-results.md](../../spikes/S-11-results.md)), nhận xét duyệt d6c3b ([docs/gd1/GD1d6c3b-results.md](../../gd1/GD1d6c3b-results.md)). Không đổi baseline BRD, SRS, Diagrams (v0.10 APPROVED): chỉ mở rộng giao diện Editor (FR-019 về cọ đã có từ d6c3b).

## 1. Mục tiêu và phạm vi

Chủ dự án nhận xét d6c3b "khá ổn" và yêu cầu hai việc (2026-11-19):

1. "khi bôi vùng nào thì sẽ tự dò bắt mask theo vật thể ở đó" → **cọ thông minh**.
2. "khi phóng to thì không có thao tác nào giúp tôi di chuyển qua lại các vị trí của ảnh, tôi muốn phóng to thì khi đè chuột phải thì sẽ có thể di chuyển qua lại" → **kéo chuột phải để dịch ảnh**.

**Quyết định của chủ dự án (brainstorm 2026-11-19):** cọ thông minh **dò theo màu và cạnh của chính ảnh, không dùng model**, và dùng thêm thuật toán để chính xác, nhanh (spike S-11 chọn thuật toán); **"cắt theo biên trong dấu cọ"**: bôi lên vật thể, kể cả tràn ra ngoài mép, phần tràn tự bị cắt theo cạnh ảnh, chỉ phần vật thể dưới nét cọ được giữ. **Không** làm "lan ra cả vật thể từ một nét nhỏ" (S-11: chưa đạt, IoU khoảng 0,69; để việc riêng, có thể kèm model phân đoạn).

**Trong phạm vi:** (a) kéo chuột phải dịch ảnh; (b) trường `snap` của nét cọ, thuật toán trong `edp_core::mask_resolve`, ảnh dẫn đường (`Guide`) cho cả ba nơi gọi (`edp-wasm`, `edp-api`, `edp-auto render`); (c) nút **Smart** và thanh **Sensitivity** trong công cụ cọ; (d) tài liệu, test, e2e.

**Ngoài phạm vi:** lan ra cả vật thể; model phân đoạn (SAM); xem trước nét đã cắt **trong lúc kéo** (nét cọ hiện dạng thường khi kéo, cắt khi thả); áp thông minh cho Expand, Feather hay mặt nạ AI; đổi engine, shader, lưới 1024 (Rust của engine không đổi); cảm ứng.

## 2. Kéo chuột phải để dịch ảnh (`ZoomStage.tsx`)

- Khi đã phóng to (không ở Vừa khung), **đè nút chuột phải và kéo** thì dịch ảnh, **ở mọi chế độ** (đang vẽ cọ hay không). Giữ nguyên: kéo nút trái khi không vẽ, Space + kéo, nút giữa (khi đang vẽ).
- Chặn menu ngữ cảnh của trình duyệt trong khung ảnh **khi đã phóng to** (sự kiện `contextmenu` gọi `preventDefault`); khi Vừa khung (không có gì để dịch) giữ menu mặc định.
- Con trỏ đổi thành `grabbing` lúc kéo (đã có lớp `is-panning`); trình xử lý dùng `setPointerCapture` như hiện tại.
- Nhấp chuột phải không kéo thì không làm gì (không vẽ, không đổi mức phóng).
- Cập nhật tooltip và hướng dẫn: dòng gợi ý dưới bộ chọn phạm vi nói rõ "Chuột phải kéo để dịch ảnh" (EN và VI).
- Không đổi Rust, API, schema.

## 3. Dữ liệu

`Stroke` thêm **`snap`**: số 0…100, mặc định 0.

- `0` (hoặc vắng): cọ thường, **hành vi và Recipe cũ không đổi (giống từng bit)**; không xuất khỏi JSON khi 0 (`skip_serializing_if`).
- `1…100`: cọ thông minh, `snap` chính là **độ nhạy** (cao = cắt mạnh hơn). Giá trị nằm ngoài [0, 100] bị kẹp và báo `clamped`, như `hardness`; không đổi hạn mức 200 nét, 1000 điểm, 20000 điểm.
- Cập nhật `recipe.schema.json`, `recipe-theme.md`, `data-model.md`, `openapi.yaml` (mô tả `snap`), kèm `layers.rs` (struct, kiểm hợp lệ, kẹp), `web/src/lib/...` kiểu TypeScript.
- `Layer::has_mask_edits` không đổi (lớp có nét vẫn là lớp có chỉnh sửa).

## 4. Thuật toán (kết quả của S-11)

### 4.1 Ảnh dẫn đường `Guide`

`edp_core::mask_resolve::Guide`: lưới `gw × gh` (đúng lưới của mặt nạ cuối, `grid_size` theo kích thước ảnh gốc), mỗi ô 3 đặc trưng `f = 100 × sqrt(clamp(v, 0, 1))` với `v` là kênh tuyến tính Rec.2020 của **ảnh dùng để tính mặt nạ** (không áp phơi sáng hay look). Dựng bằng **trung bình theo diện tích** (phần giao theo tỷ lệ, tất định) từ `ImageBuf` về lưới, chỉ `+ − × /` và `sqrt`. Hệ quả: kết quả từ proxy 1800 px (Editor, xem trước) và từ ảnh nguyên độ phân giải (xuất file) chỉ lệch do nhiễu và độ phân giải; mức lệch được đo (mục 7).

`Guide` giữ một bộ đệm trong (`RefCell`, mỗi nét thông minh đã tính một lần, khóa = băm FNV-1a 64 bit của `mode, radius, hardness, snap, pts`) để Editor không tính lại cả lớp mỗi lần chỉnh Feather hay Expand. `Guide` không dùng chung giữa luồng (WASM một luồng; `edp-api` và `edp-auto` dựng riêng mỗi yêu cầu).

### 4.2 Một nét thông minh

Cho nét `st` (bán kính `R` ô, độ cứng, `snap` = `s`), phủ `cov(x)` như `apply_stroke` hiện tại (vùng `F = {cov > 0}` là **dấu cọ**).

1. **Khung cắt** = hộp bao của `F` nới 2 ô, cắt theo lưới. **Miền tính** = `F` cộng vòng viền 1 ô quanh `F` (miền mỏng, nhanh).
2. **Hạt giống tiền cảnh** = các ô cách đường gấp khúc ≤ `max(0,2·R, 1,5)` ô (lõi nét; giả định tâm nét nằm trên vật thể). **Hạt giống nền** = vòng viền 1 ô ngoài `F`.
3. **Chi phí cạnh** giữa hai ô kề (4 hướng) = `‖f_a − f_b‖₂ + 0,05`. Tính `d_fg` (khoảng cách ngắn nhất từ hạt giống tiền cảnh) và `d_bg` (từ hạt giống nền) bằng Dijkstra nhiều nguồn trong miền tính; hàng đợi ưu tiên so theo (chi phí, chỉ số ô) bằng `total_cmp` để thứ tự tất định.
4. **Thuộc vật thể** nếu `d_fg ≤ d_bg + δ` (lõi luôn thuộc). `δ = 4 + 44·(1 − t)²`, `t = (s − 1)/99` (đề xuất của trợ lý, nội suy từ bảng S-11 vòng 3: `s = 1` → δ = 48, `s = 50` → δ ≈ 15, `s = 100` → δ = 4).
5. **Làm mịn mép:** `m` (0/1) qua bộ lọc nhị thức `[1 2 1]/4` hai chiều trong khung, rồi `cov' = cov × m`.
6. `Add`: `v = max(v, cov')`; `Erase`: `v = v × (1 − cov')`. Nét thường (`snap = 0`) giữ phép cũ với `cov`. Thứ tự áp nét, Expand, Feather, `invert`, `opacity` không đổi.

Ghi chú: S-11 tính trắc địa trên cả khung cắt; miền tính của spec này hẹp hơn nên **khác một chút** (mục 7 đo lại bằng chính bản cài đặt).

### 4.3 Các trường hợp biên

Không có hạt giống nền (dấu cọ phủ hết khung) thì `m = 1` (như cọ thường). Nét một điểm hoặc `R` rất nhỏ: lõi tối thiểu 1 ô. Ảnh phẳng (mọi chi phí 0,05) thì `d_fg ≤ d_bg + δ` thành "cách lõi không quá xa hơn cách nền" cộng δ: cho phép dấu cọ gần như nguyên vẹn (kiểm bằng test).

## 5. Nơi gọi

`resolve_layer_masks(recipe, base, guide: Option<&Guide>, width, height)` (và `resolve_layer_mask`, `resolve_layer_mask_on_grid`): nếu một lớp **bật** có nét `snap > 0` mà `guide` là `None` hoặc sai kích thước lưới thì lỗi `LAYER_GUIDE_MISSING: <id>`. Không có nét thông minh thì `guide` có thể `None` và đường cũ không đổi.

| Nơi | Ảnh nguồn | Dựng `Guide` |
|---|---|---|
| `edp-wasm::Editor` | `cpu` (proxy 1800 px, đã có) | khi cần lần đầu và khi `set_image` hoặc `set_source_size` đổi; xóa `resolved` cùng lúc |
| `edp-api::preview::masks_for` | `proxy` | mỗi yêu cầu, chỉ khi Recipe có nét `snap > 0` |
| `edp-auto render` | `image` (nguyên độ phân giải, trước khi thu nhỏ) | như trên; `rep.mask_s` đã đo thời gian mặt nạ |

Mã khung: giao diện web không đổi lời gọi WASM (`layer_mask`, `render`): chỉ JSON nét có thêm `snap`.

## 6. Giao diện (`MaskTools`, `useBrushSettings`, `BrushLayer`)

- Trong cụm công cụ cọ: nút bật/tắt **Smart** (`aria-pressed`) và thanh **Sensitivity** (1…100, bước 1, mặc định 50), thanh chỉ hiện khi Smart bật. Cả hai nhớ ở `localStorage` cùng `useBrushSettings`. **Smart mặc định bật** (đề xuất của trợ lý, chủ dự án có thể đổi khi duyệt bằng mắt).
- Nét mới ghi `snap = Smart ? Sensitivity : 0`. Áp cho cả Add và Erase.
- Trong lúc kéo cọ vẫn hiện dấu cọ thường; khi thả, nét được cắt theo biên (vài chục mili giây, đo ở mục 7). Lớp phủ vùng dùng `layerMask` như hiện tại.
- Văn bản EN và VI mới (khoảng 5 khóa), kiểm i18n, axe 0 vi phạm nghiêm trọng, thao tác bàn phím (nút và thanh có nhãn).
- Hoàn tác, Lịch sử, tự lưu: nét thông minh là một nét như mọi nét (không đổi).

## 7. Kiểm chứng và tiêu chí nghiệm thu

Số liệu chỉ lấy từ lệnh đã chạy; tiêu chí duyệt bằng mắt là của chủ dự án.

1. **Dữ liệu:** `snap` đúng schema, mặc định 0, ngoài [0, 100] bị kẹp và báo; Recipe cũ (không `snap`) cho mặt nạ **giống từng bit** với trước (test `edp-core`).
2. **Thuật toán trên ảnh tổng hợp** (test `edp-core`): ảnh hai nửa đen và trắng, nét đi qua biên → mặt nạ không vượt biên quá 1 ô; ảnh phẳng → gần dấu cọ thường; nét `Erase` cắt đúng phần vật thể; hạt giống nền vắng → như cọ thường; `LAYER_GUIDE_MISSING`.
3. **Tham chiếu numpy độc lập** (`tools/mask/smart_reference.py`, cài đúng thuật toán mục 4 bằng numpy): Rust khớp numpy trên bộ ca cố định (lệch tối đa ghi lại; ngưỡng 1e-5 như `brush_reference`).
4. **Đo chất lượng bằng chính bản cài đặt** (tham chiếu numpy, 100 ảnh có nhãn của S-11, cùng nét giả lập, `snap = 50`, 50 ảnh sau): phần tràn được cắt **≥ 0,35** và vật thể mất oan **≤ 0,06** (ngưỡng suy từ S-11 vòng 3 ở δ 12 đến 16: cắt 0,41 đến 0,49, mất 0,04 đến 0,05; đề xuất của trợ lý); ghi cả bảng `snap` = 1, 25, 50, 75, 100.
5. **Tính tất định và khớp giữa nơi gọi:** hai lần dựng cho cùng mặt nạ từng bit (native); Editor (WASM) và xem trước máy chủ cho ảnh khớp trong ngưỡng `blocks4` đã dùng ở d6c3b (trung bình ≤ 1, p95 ≤ 3); xuất file từ `edp-auto render` với nét thông minh tải được JPEG hợp lệ và điểm ảnh thay đổi nằm trong dấu cọ (≥ 99%).
6. **Mức lệch proxy so với nguyên độ phân giải:** đo trên ảnh RAW thật (`edp-auto render` so với xem trước máy chủ cho cùng Recipe có nét thông minh), ghi nhận (không ngưỡng đặt trước).
7. **Tốc độ** (ghi nhận, không ngưỡng): thời gian dựng một nét thông minh điển hình trên lưới 1024 ở WASM (Chrome và Edge) và native; mục tiêu mềm của trợ lý: dưới 150 ms cho nét có `R` 20 ô và dài 300 ô.
8. **Kéo chuột phải:** Vitest (chuột phải kéo đổi `translate`; `contextmenu` bị chặn khi phóng, không chặn khi Vừa khung; vẽ bằng nút trái không bị ảnh hưởng; chuột phải không kéo không vẽ) và Playwright thật Chrome và Edge (bôi, phóng 200%, kéo chuột phải đổi vị trí ảnh nhìn thấy; không có menu).
9. **e2e thật** (Chrome và Edge, RAW thật, `run_e2e_web.ps1 -RawCount 3`): thêm ca cọ thông minh (nét cắt qua biên; mặt nạ khác cọ thường; điểm ảnh đổi nằm ngoài dấu cọ ≤ 1%), hoàn tác và khôi phục lịch sử với nét thông minh; mọi ca d6c1 đến d6c3b vẫn đạt.
10. **Hồi quy:** `cargo test --workspace` (cần các biến môi trường như CLAUDE.md), Vitest, `tsc`, i18n, axe, 0 yêu cầu mạng ra ngoài, log máy chủ sạch; giấy phép không đổi (không thêm gói).
11. **Duyệt bằng mắt của chủ dự án** theo hướng dẫn riêng (cọ cắt theo biên trên ảnh RAW thật; kéo chuột phải khi phóng to).

## 8. Giới hạn và rủi ro (khai báo trước)

- Số đo thuật toán là trên **mặt tổng hợp** (S-11); ảnh thật (sản phẩm, phong cảnh) có thể khác; ảnh tối hoặc nhiễu cao chưa đo (`Guide` không bù phơi sáng; nếu thấy thiếu cạnh ở ảnh tối thì thêm bù phơi sáng cho `Guide` ở lát sau).
- Cắt theo biên không hoàn hảo: ở biên tương phản thấp (màu vật thể và nền gần nhau), phần tràn còn lại và phần mất oan khoảng 4% đến 8% tùy độ nhạy.
- Giả định tâm nét nằm trên vật thể; nếu người dùng bôi ngoài vật thể thì kết quả là phần ngoài.
- Nét thông minh cũ phụ thuộc ảnh nguồn: nếu proxy được tạo lại khác (ví dụ auto-edit giải mã lại), mặt nạ có thể lệch rất nhẹ so với lúc vẽ.
- Xem trước trong lúc kéo là cọ thường, không phải bản đã cắt (khai báo; thả chuột mới thấy kết quả cắt).
- Không HTTPS; không đổi chính sách riêng tư (không gửi ảnh ra ngoài).
- δ, lõi 0,2·R, bộ lọc `[1 2 1]/4`, mặc định Smart bật, độ nhạy 50, hộp nới 2 ô là đề xuất của trợ lý, chủ dự án có thể đổi khi duyệt.

## 9. Kế hoạch triển khai (tóm tắt; chi tiết ở plan sau khi spec được duyệt)

Controller viết và kiểm chứng mã ở thư mục thử `E:\tools\probe\gd1d6c3b2` (bản chép của dự án), Haiku 5.5 chép theo bảng băm và chạy lệnh theo plan, controller kiểm lại độc lập (băm, `cargo test`, Vitest, `tsc`, i18n, Playwright, log). Thứ tự: (1) `smart_reference.py` + `layers.rs` (`snap`) + `Guide` + thuật toán + test `edp-core`; (2) nối ba nơi gọi + test `edp-api` và `edp-engine` (so GPU với CPU trên mặt nạ có nét thông minh); (3) giao diện (`ZoomStage`, `MaskTools`, `useBrushSettings`, i18n) + Vitest; (4) e2e Playwright + đo; (5) tài liệu, kết quả, hướng dẫn duyệt.
