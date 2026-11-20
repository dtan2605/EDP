# GĐ1c2 — Phục hồi vùng cháy khi giải mã RAW: thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-12 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-12)**; thiết kế mục 3 đã được duyệt trong hội thoại cùng ngày; plan: `docs/superpowers/plans/2026-11-12-edp-gd1c2-highlight-recovery.md` (đã duyệt 2026-11-12; thực thi xong, (c2) đóng 2026-11-12, kết quả: `docs/gd1/GD1c2-results.md`) |
| Thuộc | GĐ1, sub-project (c2) của (c); (c) đã đóng 2026-11-12 |
| Dựa trên | `docs/superpowers/specs/2026-11-12-edp-gd1c-raw-decode-design.md` (mục 3.4: giữ kẹp, mở đường cho (c2)); `docs/gd1/GD1c-results.md`; `docs/specs/color-pipeline.md` mục 2, 3 (đề xuất "giữ giá trị lớn hơn 1,0"); `docs/architecture/architecture.md` (ADR-004, ADR-005); FR-006, FR-010 (AC-FR-010-02), BR-002 (`docs/srs/srs.md`) |
| Quyết định của chủ dự án đã nhận | làm (c2) sau (c) (2026-11-12); thêm ảnh có vùng cháy để thử (`spikes/samples/highlights/`, Canon EOS R6); hướng A (chế độ rebuild của LibRaw cộng chia lại hệ số) và thiết kế mục 3 duyệt trong hội thoại 2026-11-12 |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu

Khi giải mã RAW, **không cắt cụt** thông tin vùng sáng: giữ được độ chuyển sắc ở vùng sáng mà chế độ kẹp hiện tại làm phẳng thành 1,0, để các bước sau (giảm phơi sáng, thanh highlights, chống cháy sáng ở GĐ2) có dữ liệu thật để làm việc. Giá trị ra có thể lớn hơn 1,0 (color-pipeline mục 3). Việc này áp cho mọi ảnh vào khi ingest (chủ dự án muốn xử lý "mỗi khi đưa ảnh vào"), với mức do chủ dự án chọn bằng mắt.

## 2. Dữ kiện đã đo (controller, 2026-11-12; script trong `tools/raw-bridge/`, chạy lại được, chỉ in số)

**Vì sao kẹp đang mất thông tin.** Chế độ hiện dùng (`highlight=clip`) nhân hệ số cân bằng trắng của máy rồi cắt ở 1,0, nên kênh đỏ và xanh dương (hệ số lớn hơn kênh xanh lá) bị cắt dù cảm biến chưa cháy kênh đó.

| Tệp | Kết quả | Lệnh |
|---|---|---|
| Nikon Z 30 (NEF) | chỉ 0,045% photosite thô chạm mức trắng, gần như chỉ kênh xanh lá (G 0,088%, R 0,004%, B 0,001%); khối 2x2 có cháy 0,105%, trong đó cháy hết 4/4 chỉ 0,001% | `highlight_clip_stats.py` trên thư mục chứa tệp NEF |
| Sony ILCE-7M4 (ARW), Canon EOS 5D Mark II (CR2), Canon EOS RP (CR3) | không photosite nào ≥ 90% mức trắng thô | `highlight_clip_stats.py` trên từng tệp |
| **Canon EOS R6 (CR3), mẫu mới** `spikes/samples/highlights/` | kênh xanh lá có 35% photosite ≥ 98% mức trắng nhưng chỉ 1% chạm đúng mức trắng; hệ số WB chuẩn hóa R 1,763, G 1, B 1,649; sau khi nhân hệ số WB, 17,03% photosite vượt 1,0, trong đó 16,52% **chưa chạm trần thô** (photosite, không phải pixel); ở đầu ra 16-bit chế độ kẹp, 34,8% pixel chạm 1,0 | `highlight_clip_stats.py spikes\samples\highlights`; `highlight_scale_check.py` |

**Chế độ vùng cháy của LibRaw.** Tài liệu chính thức chỉ ghi nhãn: "0-9: Highlight mode (0=clip, 1=unclip, 2=blend, 3+=rebuild)" (https://www.libraw.org/docs/API-datastruct.html, đọc 2026-11-12); không mô tả hành vi, không nói 16-bit có kẹp hay không. Vì vậy hành vi được **đo thực nghiệm**:

- Từ chế độ 1 trở lên, LibRaw chuẩn hóa hệ số cân bằng trắng theo giá trị lớn nhất (không phải nhỏ nhất như chế độ kẹp), nên ảnh ra tối đi một hệ số cố định nhưng có headroom. **Hệ số thang đo được bằng 1/(hệ số WB lớn nhất ÷ nhỏ nhất) với sai khác dưới 1e-3**: ARW 0,4262 (công thức 0,4263), CR3 R6 0,5673 (công thức 0,5673). Sau khi chia lại, vùng không cháy giống chế độ kẹp với chênh trung vị 1,33 mức 16-bit (ARW) và 0,91 (R6); lớn nhất lên tới 32162 và 15502 mức ở vài pixel sát ranh giới vùng cháy (nơi rebuild đổi giá trị).
- **Bài thử có đối chứng** (`highlight_synth.py`: lấy ARW không cháy, giả lập phơi dư trên dữ liệu thô, so với đáp án thật; `half_size`; chỉ trên một ảnh): ở phơi dư 2 EV (7,96% pixel bị cắt), sai số tương đối trung vị so với đáp án: kẹp 0,504, unclip 0,216, blend 0,256, **rebuild 3, 5, 7, 9: 0,089, 0,086, 0,082, 0,081**; tỷ lệ pixel trong 10% đáp án: kẹp 0,053, unclip 0,203, blend 0,174, rebuild 3 đến 9: 0,538, 0,561, 0,588, 0,608. Ở phơi dư 1 EV tương tự (rebuild 9 tốt nhất: 0,072 và 0,857). Unclip lệch màu rõ (R/G gấp 2,222 lần đáp án ở 2 EV). Blend và unclip kém hẳn rebuild nên **không đưa vào** (YAGNI).
- Trên R6 sau rebuild 9 và chia lại: ở các pixel chạm 1,0 khi kẹp, trung vị R 1,452, G 1,451, B 1,498 (R/G 0,998, B/G 1,000, không ám màu); trung vị giá trị lớn nhất kênh 1,517; từ phân vị 90 trở lên bằng 1,763 (trần của dữ liệu thật: photosite đỏ chạm trần thô nhân hệ số 1,763). Tức là pixel cháy hẳn cả ba kênh chỉ lên được đến trần đó.

## 3. Thiết kế

### 3.1 API

- `DecodeOptions { highlight: HighlightMode }` (vẫn `#[non_exhaustive]`; cung cấp `Default`).
- `HighlightMode::Clip` (như (c)) và `HighlightMode::Rebuild(u8)` với n từ 3 đến 9 (số của LibRaw); n ngoài khoảng bị từ chối khi tạo. Không có `Unblend` hay `Unclip` (mục 2: kém rebuild).
- **Giá trị mặc định.** Trong lúc thực thi, `Default` giữ `Clip` để các hash của (c) không đổi. Sau khi chủ dự án chọn n ở gói ảnh (mục 3.5, tiêu chí 7), bước cuối đổi `Default` thành `Rebuild(n)` (chủ dự án muốn bật cho mọi ảnh vào). Các test truyền chế độ rõ ràng, không dựa vào `Default`.

### 3.2 Chia lại hệ số

Gọi LibRaw với `highlight = n`. Ảnh ra: `f32(v) / 65535.0 × gain` với `v` là giá trị 16-bit, `gain = max(cam_mul[0..3]) / min(cam_mul[0..3])` (R, G, B) tính trong f32; chế độ `Clip` thì `gain = 1`. Thứ tự phép tính cố định (chia rồi nhân) để mọi nơi cho cùng từng bit. Kiểm chứng: ở plan, đo thang thật (LibRaw rebuild so với kẹp ở vùng giữa) trên cả 5 tệp mẫu và so với `gain`; ngưỡng đặt trước là 1e-3 (khớp mục 2: sai khác dưới 1e-3 trên ARW và R6). Nếu một tệp lệch hơn, **dừng và báo** (không nới).

### 3.3 Metadata

`RawInfo` thêm `highlight_mode` (chuỗi `clip` hoặc `rebuildN`) và `highlight_gain` (f32). `decode_params` đổi phần `highlight=` tương ứng (`highlight=clip` hoặc `highlight=rebuildN`). Ảnh đã ingest bằng chế độ cũ nhận ra được qua chuỗi này để chạy lại (RAW gốc còn, BR-002).

`saturated_fraction` giữ định nghĩa của (c) (pixel có kênh bằng 65535 trong ảnh 16-bit của LibRaw); ở chế độ rebuild nó đo độ chạm trần của bộ đệm LibRaw, không phải độ cháy theo nghĩa kẹp. Ghi rõ trong tài liệu.

### 3.4 CLI

`edp-raw-cli decode <raw> --out <thư mục> [--highlight clip|rebuild3|rebuild4|…|rebuild9]`; mặc định như `DecodeOptions::default()`. `decode_isolated` nhận `DecodeOptions` và chuyển thành tham số CLI.

### 3.5 Kiểm chứng đối chứng và gói ảnh duyệt

1. **Bảng giả lập** (`highlight_synth.py`): chạy và ghi vào kết quả, làm bằng chứng khách quan (mục 2). Không phải chỉ tiêu đạt/không đạt.
2. **Gói ảnh duyệt bằng mắt** (ví dụ `review_highlight` của `edp-engine`, đọc tệp `.f32` do CLI sinh): ảnh R6 (có thể có người, **chỉ chủ dự án xem**, tôi không mở), vùng cắt quanh vùng cháy lớn nhất, hàng ô so `Clip` với `Rebuild(3)`, `Rebuild(5)`, `Rebuild(7)`, `Rebuild(9)` ở phơi sáng 0, −1 và −2 EV, và một hàng có thanh highlights. Chủ dự án chọn n và xác nhận bật mặc định.
3. **Engine với dữ liệu thật vượt 1,0:** test GPU so tham chiếu CPU f64 trên một vùng cắt 512×512 quanh vùng cháy lớn nhất của ảnh R6 đã phục hồi (đọc từ `.f32` qua biến môi trường; thiếu thì test **hỏng**), recipe có phơi sáng −1 EV và highlights âm, trên 3 backend native, dung sai ΔE2000 tối đa dưới 1 và lệch 8-bit tối đa 1 (color-pipeline mục 8).

## 4. Phạm vi

**Trong phạm vi:** mục 3 (API, hệ số, metadata, CLI), script đo trong `tools/raw-bridge/` (3 script đã có), test, gói ảnh, kết quả, cập nhật tài liệu liên quan (ma trận RAW, `color-pipeline.md` mục 3, ADR-004 hoặc ADR-005 chỉ khi cần), mặc định mới sau khi chủ dự án chọn.

**Ngoài phạm vi:** dựng lại vượt trần dữ liệu thật; chuyển cân bằng trắng sang engine với f32 không kẹp (hướng B, chưa có bằng chứng cần); thuật toán tự viết trên dữ liệu thô (hướng C, chỉ xét nếu gói ảnh cho thấy A chưa đủ); tích hợp job ingest và `edp-api`; chống cháy sáng tự động theo chủ đề (GĐ2, FR-010).

## 5. Rủi ro và giới hạn

1. Chất lượng bị giới hạn ở mức thuật toán rebuild của LibRaw (tài liệu không mô tả); bài thử có đối chứng chỉ trên **một ảnh ARW** (`half_size`); gói ảnh R6 là bằng chứng chính, do chủ dự án duyệt.
2. Lệch với rawpy ở một số tệp (như CR3 của EOS RP ở (c): 6 pixel) có thể lặp lại ở chế độ rebuild: nếu có, ghi số đo, kết quả `PASS có điều kiện khai báo` hoặc `PENDING_OWNER`, **không nới dung sai**.
3. Ảnh vào engine có giá trị tới `gain` (R6: 1,763; ARW: 2,346). Engine đã kiểm với giá trị HDR tới 3,0 (GĐ1a đến GĐ1b3b); bước kiểm mục 3.5 điểm 3 xác nhận trên dữ liệu thật.
4. Đổi mặc định làm ảnh đã ingest có vùng sáng khác trước; kết quả của gói ảnh GĐ1b mà chủ dự án đã duyệt (trên dữ liệu kẹp) vẫn đúng với vùng không cháy (chênh trung vị dưới 2 mức 16-bit) nhưng khác ở vùng cháy.
5. Chỉ 5 tệp, 5 model (Nikon Z 30, Sony ILCE-7M4, Canon EOS 5D Mark II, EOS RP, EOS R6), một tệp mỗi model.

## 6. Tiêu chí ra

Kết quả mỗi tiêu chí chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; số đo lấy từ lệnh đã chạy.

1. `cargo test --workspace` và build `wasm32` của `edp-wasm` đạt (kích thước wasm không đổi vì `edp-raw` ngoài đồ thị).
2. **Hồi quy:** chế độ `Clip` giống từng bit với (c) (4 băm của `decode.rs`, trong đó CR3 EOS RP giữ băm hồi quy đã khai báo) và `decode_isolated` giống từng byte với `decode_file` ở cả hai chế độ.
3. **So với rawpy:** với `Rebuild(3)`, `Rebuild(5)`, `Rebuild(7)`, `Rebuild(9)` và 5 tệp mẫu, băm SHA-256 của dữ liệu f32 (cùng công thức mục 3.2) giống băm tham chiếu do rawpy 0.28.0 sinh (`tools/raw-bridge/make_reference_hashes.py`, mở rộng cho chế độ vùng cháy). Có lệch: ghi số pixel khác và chênh lớn nhất, điều tra, `PENDING_OWNER` hoặc `PASS có điều kiện khai báo`; không nới dung sai.
4. **Hệ số:** thang đo được so với `gain` khớp dưới 1e-3 trên cả 5 tệp (mục 3.2).
5. **Bảng giả lập** (`highlight_synth.py`) ghi trong kết quả; rebuild có sai số tương đối trung vị thấp hơn kẹp ở cả 1 EV và 2 EV (mô tả, không phải chỉ tiêu chất lượng).
6. **Engine:** GPU so CPU trên vùng cắt thật vượt 1,0 của ảnh R6, 3 backend native, đạt dung sai mục 3.5 điểm 3.
7. **Chủ dự án duyệt bằng mắt** gói ảnh (mục 3.5 điểm 2), chọn n và xác nhận bật mặc định; trước đó `PENDING_OWNER`.
8. `docs/gd1/GD1c2-results.md` và `GD1c2.json` ghi mọi số đo (kể cả hiệu năng giải mã và bộ nhớ đỉnh ở chế độ rebuild so với kẹp, chỉ ghi nhận, DEC-018), khai báo điểm lệch và giới hạn; cập nhật ma trận hỗ trợ RAW (thêm EOS R6 mức B nếu đạt), `color-pipeline.md` mục 3 (đã đổi từ "đề xuất không clip" sang hành vi thực), CLAUDE.md. BRD, SRS, Diagrams không đổi.

## 7. Việc để sau

- Hướng B hoặc C nếu gói ảnh cho thấy A chưa đủ.
- Chống cháy sáng theo chủ đề (FR-010, GĐ2) dùng dữ liệu vượt 1,0 mà (c2) cung cấp.
- Thử trên nhiều ảnh cháy hơn (ngoài R6), nhiều model hơn.
- Tư vấn pháp lý RISK-006 và RISK-010 (chưa có).
