# GĐ1a — Nền engine và bộ golden image: thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-08 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-08). Đã thực thi theo plan; kết quả và bằng chứng: `docs/gd1/GD1a-results.md`** |
| Thuộc | GĐ1 (lõi), sub-project (a) trong 4 phần (a) nền engine, (b) phép chỉnh, (c) decode RAW, (d) xuất file; chủ dự án đồng ý cách chia và thứ tự (a) → (b) → (c) → (d) |
| Dựa trên | Thiết kế tổng thể đã duyệt mục 8; DEC-005, ADR-003, ADR-005, ADR-006, ADR-009; `docs/specs/color-pipeline.md` mục 1, 2, 5, 8; `docs/specs/recipe-theme.md` mục 2, 3, 6; `docs/qa/test-plan.md` mục 3, 9; kết quả GĐ0 (S-2, S-5, `docs/spikes/GD0-summary.md`) |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu

Có một workspace Rust chạy được và một khung engine nhỏ nhưng thật, để chứng minh những điều GĐ0 chưa chứng minh được (`GD0-summary.md`, mục "Chưa kiểm chứng ở GĐ0"):

- build được sang `wasm32` và chạy trong trình duyệt (ADR-003; S-2 chỉ chạy WGSL qua wgpu-py và WebGPU, chưa có Rust);
- cùng một shader cho cùng kết quả trên các backend, với phép toán phức tạp hơn kernel nhân hệ số của S-2 (đường cong, chuyển không gian màu, LUT 3D);
- render theo tile khớp render nguyên ảnh (ADR-009: VRAM 4 GB nên bắt buộc tile);
- hành vi số học f16/f32 trong engine thật (S-5 chỉ là mô phỏng CPU);
- số đo thời gian render ảnh 26 MP bằng engine thật, làm đầu vào cho Q-009 (hoãn theo DEC-018); chỉ là số đo, không phải chỉ tiêu.

## 2. Phạm vi

**Trong phạm vi**
1. Cài Rust (rustup, bản stable) và target `wasm32-unknown-unknown` trên máy hiện có; công cụ đóng gói WASM chọn trong plan và kiểm bằng lệnh thật.
2. Workspace với 3 crate: `edp-core`, `edp-engine`, `edp-wasm` (cấu trúc và quy tắc phụ thuộc theo `architecture.md` mục 2).
3. Hạ tầng engine và **4 phép đại diện** (mục 4) để thử hạ tầng.
4. Render theo tile.
5. Bộ golden image và bộ so sánh trên các backend (mục 6).
6. Đường chạy trong trình duyệt: `edp-wasm` và trang thử, chạy trên Chrome 156 và Edge 157.
7. Số đo nền (mục 7) và báo cáo kết quả trong `docs/gd1/`.

**Ngoài phạm vi** (để các phần sau)
- Công thức cân bằng trắng, tone vùng sáng/tối, contrast, HSL, vibrance, grading (phần (b); `color-pipeline.md` mục 5 ghi "Chốt ở GĐ1").
- Decode RAW, `edp-raw`, LibRaw ((c)). Ảnh thử của (a) chỉ là ảnh tổng hợp, không dùng ảnh người.
- Xuất JPEG/PNG/WebP/TIFF16, ICC, dither ((d)).
- `edp-analyze`, `edp-mask`, `edp-api`, `web/`, mask, lớp cục bộ, giảm nhiễu, làm nét, clarity.
- Halo cho phép có lân cận (clarity, sharpen): các phép của (a) đều theo từng pixel.

## 3. Thiết kế

### 3.1 Workspace

Thư mục gốc `E:\Project\EDP\` chứa `Cargo.toml` (workspace) và `crates/`:

| Crate | Nội dung của (a) |
|---|---|
| `edp-core` | `ImageBuf` (f16 và f32), `Recipe` tối thiểu bằng serde; không I/O, không GPU |
| `edp-engine` | `render(recipe, image, opts) -> image` bằng wgpu; biên dịch được native và `wasm32`; chọn adapter; các hàm WGSL; mã so sánh golden nằm trong test |
| `edp-wasm` | binding wasm-bindgen cho `render` |

Quy tắc: `edp-core` không phụ thuộc crate nào trong workspace; `edp-engine` chỉ phụ thuộc `edp-core`; mọi biến đổi màu chỉ nằm trong `edp-engine` (`color-pipeline.md` mục 1.1). Không `git init`, không commit (CLAUDE.md quy tắc 6).

### 3.2 Hợp đồng và Recipe tối thiểu

`render(recipe, image, opts)`: thuần về dữ liệu; `image` là linear Rec.2020 (ADR-005); `opts` gồm vùng cần render (tile hoặc toàn ảnh) và không gian đích (ở (a): sRGB mã hóa). `Recipe` của (a) chỉ có ba trường, trùng tên trong `recipe.schema.json`: `base.exposure` (stop, −5…+5), `tone.curve.points` (2…32 điểm (x,y) trong [0,1], mặc định đường chéo), `lut.id` và `lut.intensity` (0…100, mặc định 100). Các trường khác của schema bị bỏ qua ở (a), không phải lỗi.

### 3.3 Thứ tự phép của (a) (theo `recipe-theme.md` mục 2)

| # | Phép | Không gian | Trường | Nguồn công thức |
|---|---|---|---|---|
| 2 | Phơi sáng | linear Rec.2020 | `base.exposure` | `rgb' = rgb · 2^ev` (`color-pipeline.md` mục 5) |
| 4 | Đường cong | Oklab (xem P1) | `tone.curve.points` | nội suy monotone cubic (`recipe.schema.json`); hàm đường cong dựng sẵn trên CPU thành bảng 1D |
| — | Chuyển Oklab ↔ linear Rec.2020 | | (dùng bởi phép 4) | Oklab chuẩn (`color-pipeline.md` mục 5); hằng số lấy từ nguồn công bố của tác giả (Ottosson, https://bottosson.github.io/posts/oklab/), plan phải đọc và ghi lại nguồn; ma trận Rec.2020 ↔ XYZ suy ra từ tọa độ primaries của ITU-R BT.2020, không chép từ trí nhớ |
| 7 | LUT 3D | display-referred, mã hóa sRGB | `lut.id`, `lut.intensity` | `recipe-theme.md` mục 6: nội suy tetrahedral, trộn tuyến tính theo intensity trong cùng không gian; Rec.2020 linear → sRGB linear → mã hóa sRGB trước LUT, và chuyển về sau LUT |
| 9 | Biến đổi đầu ra | | `opts` | linear Rec.2020 → sRGB, hàm truyền sRGB (`color-pipeline.md` mục 6) |

LUT thử: `identity_33.cube` và `warm_33.cube` do spike S-3 sinh ra (`spikes/out/s3/`, 33³), đã được Affinity 3.3.3 áp đúng (ΔE2000 0,001 và 0,0014; `docs/spikes/S-3-results.md`). Chuyển đúng định dạng `.cube` trong (a) chỉ ở mức đọc tệp thử; `lut.id` ở (a) là tên tệp thử, không phải kho LUT.

**Điểm tạm thời, phải ghi rõ trong code, test và báo cáo, và chốt ở phần (b) hoặc sau:**
- **P1 (không gian của đường cong).** `color-pipeline.md` mục 5 ghi đường cong nằm trong "không gian perceptual" nhưng chưa chọn không gian cụ thể. Ở (a), đường cong áp lên kênh L của Oklab chỉ để thử hạ tầng (đọc bảng 1D, chuyển Oklab); đây **chưa phải** quyết định công thức tone của sản phẩm.
- **P2 (ngoài gam trước LUT).** Chuyển Rec.2020 sang sRGB có thể cho giá trị ngoài [0,1]; LUT cần miền [0,1]. Ở (a), cắt từng kênh về [0,1] ngay trước khi tra LUT, và test CPU tham chiếu làm y hệt. `color-pipeline.md` mục 6 dự kiến cắt chroma giữ hue cho gamut mapping; thuật toán chốt khi cài đặt ở phần sau. (Liên hệ S-3: ô màu bão hòa sát biên gam màu là chỗ Affinity lệch.)

### 3.4 Số học và bố cục bộ nhớ

- **Một compute pass hợp nhất cho mỗi tile.** Mỗi phép là một hàm WGSL; engine ghép các hàm đó theo thứ tự ở 3.3 thành một entry point, giữ giá trị ở f32 trong thanh ghi giữa các phép (không cắt giữa các giai đoạn, `color-pipeline.md` mục 1.3; không cộng dồn lỗi làm tròn f16 qua nhiều pass), và chỉ ghi một lần ở cuối. Pipeline được cache theo "chữ ký" danh sách phép.
- **Ảnh vào và ra:** texture 2D `rgba16float` (ADR-005: lưu f16, tính f32). Không dùng `shader-f16`: S-2 ghi tính năng này "có" trên Vulkan nhưng "không" trên D3D12 của NVIDIA. Nếu một backend không hỗ trợ ghi storage texture `rgba16float`, dùng `rgba32float` cho backend đó và ghi vào báo cáo.
- **Bảng LUT 1D và 3D** nằm trong storage buffer f32, nội suy (tuyến tính và tetrahedral) viết tay trong shader, **không dùng sampler lọc của phần cứng**, vì phần cứng lọc có độ chính xác khác nhau giữa GPU và làm hỏng dung sai ở `color-pipeline.md` mục 8.
- **Giới hạn thiết bị** (kích thước texture, buffer) khác nhau giữa native và WebGPU; plan phải đo giá trị thật của từng backend ở task đầu, không dựa vào trí nhớ.

### 3.5 Tile

`opts` có vùng render. Với các phép theo từng pixel của (a), render nguyên ảnh và render theo tile (kích thước tile và ranh giới không chia hết đều trong test) phải giống từng bit (`color-pipeline.md` mục 8). Tham số halo chưa có (chưa phép nào cần); thêm ở (b) khi có phép lân cận.

### 3.6 Chọn GPU

Ép chọn NVIDIA GeForce RTX 3050 và ghi tên adapter vào log (ADR-009). Lý do thêm: GPU AMD qua Vulkan hết bộ nhớ ở buffer 312 MB (`docs/spikes/00-amd-vulkan-oom-probe.md`). Adapter chuẩn so sánh: NVIDIA qua Vulkan (như S-2).

## 4. Các phép đại diện: vì sao đúng 4 phép

| Phép | Thử điều gì |
|---|---|
| Phơi sáng | phép nhân thuần, kiểm tra hạ tầng pass hợp nhất |
| Đường cong 1D (bảng trong buffer) | tra bảng, nội suy tuyến tính tự viết |
| Chuyển Oklab và về | phép phi tuyến (căn bậc ba), ma trận 3×3, độ chính xác giữa GPU |
| LUT 3D tetrahedral và hàm truyền sRGB | tra bảng 3D tự viết, `pow` khác nhau giữa driver (cảnh báo ở `color-pipeline.md` mục 8) |

## 5. Bộ golden và bộ so sánh

- **Đầu vào:** ảnh linear Rec.2020 tổng hợp (dải xám, gradient, bảng 24 màu số, ảnh nhiễu ngẫu nhiên hạt giống cố định); không dùng ảnh người.
- **Tham chiếu độc lập:** một bản cài đặt CPU độ chính xác f64 của đúng chuỗi phép (mục 3.3 gồm P1 và P2), viết trong mã test, không dùng chung mã với shader. Mỗi kết quả GPU phải khớp bản CPU này trong dung sai, để có kiểm tra tuyệt đối chứ không chỉ so các backend với nhau.
- **Golden:** kết quả tham chiếu lưu ở 16-bit kèm phiên bản engine và danh sách Recipe (`test-plan.md` mục 3). Đổi cố ý ngữ nghĩa shader phải cập nhật golden cùng lúc, kèm giải thích.
- **Công cụ đo:** ΔE2000 và sai khác kênh 8-bit viết bằng Rust trong mã test. Bản ΔE2000 phải đúng với bộ số liệu kiểm thử công bố của Sharma, Wu, Dalal (cần đọc từ nguồn chính thức và ghi URL trong plan) trước khi dùng cho bất kỳ phép đo nào.
- **Backend** (thay lavapipe bằng WARP, chủ dự án duyệt 2026-11-08): NVIDIA Vulkan (chuẩn so sánh), NVIDIA D3D12, Microsoft Basic Render Driver (WARP, D3D12), và WebGPU trên Chrome 156 và Edge 157.
- **Dung sai** (`color-pipeline.md` mục 8, đề xuất, giữ nguyên): giữa backend, ΔE2000 tối đa nhỏ hơn 1 và sai khác kênh 8-bit tối đa 1 bậc; nguyên ảnh so với tile: giống từng bit. Nếu một backend lệch hơn, điều tra nguyên nhân (thứ tự phép tính, `pow`/`exp`, độ chính xác f16), **không nới dung sai**.

## 6. Đường chạy trong trình duyệt

`edp-wasm` xuất hàm render; một trang thử nạp ảnh đầu vào và Recipe thử, chạy trên Chrome 156 và Edge 157 (cùng cách S-2 dùng Playwright), trả kết quả để so với bản native bằng cùng bộ so sánh. Cần chạy trên adapter NVIDIA qua WebGPU như S-2.

## 7. Số đo nền (chỉ ghi nhận)

Thời gian render ảnh 26 MP (6000×4000 là kích thước dự kiến, plan xác nhận) và ảnh proxy khoảng 2 MP, tách các phần: tải lên, tính, đọc về, trên NVIDIA Vulkan và D3D12; số lần đo và trung vị theo cách S-2 đã dùng. Không đặt chỉ tiêu (Q-009, DEC-018 vẫn hoãn); số liệu ghi vào `docs/gd1/` để tham chiếu cho CR-GD0-02.

## 8. Tiêu chí ra của (a) (đều kiểm bằng lệnh và ghi bằng chứng)

1. `cargo build` và `cargo test` thành công trên máy này; `cargo build --target wasm32-unknown-unknown -p edp-wasm` thành công.
2. Bản ΔE2000 đúng với dữ liệu kiểm thử công bố; hằng số Oklab và ma trận primaries có nguồn ghi trong plan.
3. Mỗi kết quả GPU khớp tham chiếu CPU f64 trong dung sai trên cả 5 backend ở mục 5, với tất cả Recipe thử (gồm biên: exposure ±5, đường cong 2 và 32 điểm, LUT intensity 0, 50, 100).
4. Kết quả giữa các backend khớp nhau trong dung sai; tile so với nguyên ảnh giống từng bit trên ít nhất hai kích thước tile, một kích thước không chia hết ảnh.
5. Có `docs/gd1/GD1a-results.md` và `GD1a.json` với số đo; mọi ô kết quả là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER` (CLAUDE.md quy tắc 4); không tuyên bố đạt khi thiếu bằng chứng.

## 9. Rủi ro và cách phát hiện sớm

| Rủi ro | Phát hiện bằng |
|---|---|
| Rust hoặc công cụ WASM không cài được trên Windows | task đầu của plan: cài và build "hello" cho native và `wasm32` |
| Storage texture `rgba16float` không ghi được trên một backend | task đầu: thử từng backend; có đường lùi `rgba32float` |
| Giới hạn thiết bị của WebGPU nhỏ hơn native (kích thước texture, buffer) | task đầu: đo giới hạn thật; ảnh 26 MP chỉ chạy native, trình duyệt dùng proxy |
| WARP hoặc driver tính `pow`, căn bậc ba lệch lớn | so với CPU f64; điều tra, không nới dung sai |
| ΔE2000 tự cài sai | đối chiếu bộ số liệu kiểm thử công bố trước khi dùng |
| Hằng số Oklab chép sai | đọc nguồn tác giả, kiểm tra khứ hồi và giá trị mẫu trong nguồn |
| Pipeline hợp nhất làm WGSL ghép sai thứ tự | test thứ tự phép và chữ ký cache |

## 10. Câu hỏi và điểm cho các phần sau

- P1 và P2 ở mục 3.3 (không gian đường cong; thuật toán gamut mapping) → quyết định ở (b) cùng công thức tone, hoặc phần (d) cho xuất file.
- Công thức cân bằng trắng, tone, HSL, vibrance, grading → (b).
- Halo và tile cho phép lân cận → (b).
- Ảnh thật dùng cho golden → (c), sau khi có decode RAW.

## 11. Quy tắc làm việc cho giai đoạn này

- Code do subagent Haiku 5.5 viết, mô hình chính lập plan và duyệt (CLAUDE.md quy tắc 5).
- Mọi số liệu và kết quả lấy từ lệnh đã chạy hoặc nguồn chính thức có URL (quy tắc 4); thiếu thông tin thì hỏi chủ dự án, không điền thay (quy tắc 2).
- Không sửa `docs/brd`, `docs/srs`, `docs/diagrams` (v0.10 APPROVED); thay đổi đi qua Change Request.
- Dùng công cụ Write cho tệp `.rs`, `.wgsl`, `.md`, `.toml`; không dùng `Set-Content` hay `Out-File` (BOM, đã làm hỏng shader ở GĐ0).
- Ảnh người không dùng trong (a); không gửi ảnh ra ngoài máy.
- Tài liệu thiết kế tổng thể đã duyệt (`2026-11-08-edp-auto-edit-design.md`, dòng 58) còn ghi Docker/lavapipe; ADR-009 đã thay hướng đó cho máy hiện có và tài liệu đó không bị sửa.
