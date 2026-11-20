# GĐ1c — Giải mã RAW trong Rust (`edp-raw`): thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-12 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-12)**; thiết kế mục 3 đã được duyệt trong hội thoại cùng ngày; plan `docs/superpowers/plans/2026-11-12-edp-gd1c-raw-decode.md` đã duyệt; **đã thực thi và đóng 2026-11-12, 8/8 tiêu chí (tiêu chí 3 có điều kiện khai báo), kết quả `docs/gd1/GD1c-results.md`**. Kết quả thử trước plan (2026-11-12): NEF, ARW, CR2 giống rawpy từng bit; CR3 lệch 6 pixel trên 26183520, chủ dự án chấp nhận và yêu cầu ghi khai báo (tiêu chí 3 thành "PASS có điều kiện khai báo") |
| Thuộc | GĐ1, sub-project (c); (b3b) đã đóng 2026-11-12 |
| Dựa trên | `docs/architecture/architecture.md` (mục 2, 4.1, 7; ADR-004, ADR-005); `docs/specs/color-pipeline.md` mục 2, 3; `docs/specs/raw-support-matrix.md`; `docs/spikes/S-1-results.md`; `tools/raw-bridge/raw_to_f32.py`; SRS: FR-006, FR-007, FR-008, NFR-010, NFR-016, BR-002, DR-001 |
| Quyết định của chủ dự án đã nhận | (c) làm trước các hướng còn lại (2026-11-12); nền giải mã là LibRaw qua FFI (ADR-004); phạm vi thư viện cộng CLI nhỏ; cài LibRaw 0.22.3 bằng `pacman` vào `E:\msys64`; giữ kẹp vùng cháy trong (c) và làm phục hồi vùng cháy ở (c2) sau đó |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu

Thay cầu nối Python/rawpy (mã tạm) bằng crate Rust `edp-raw`: mở một tệp RAW, trả ảnh tuyến tính Rec.2020 f32 dạng `ImageBuf` cùng metadata, và chạy được như tiến trình con có giới hạn thời gian và bộ nhớ. Kết quả phải **giống từng bit** với bản rawpy đã được chủ dự án duyệt bằng mắt (S-1 và các gói ảnh GĐ1b), nên (c) kế thừa các duyệt đó mà không cần xem ảnh lại.

## 2. Phạm vi

**Trong phạm vi**
1. Crate `crates/edp-raw`: thư viện và binary `edp-raw-cli`. Phụ thuộc `edp-core`, không nằm trong đồ thị `wasm32`.
2. Gọi LibRaw (C++) qua lớp keo C++ nhỏ biên dịch bằng crate `cc`, link động (ADR-004).
3. `decode_file(path, DecodeOptions) -> Result<Decoded, RawError>` (mục 3.2, 3.3).
4. `edp-raw-cli decode` và `decode_isolated` với timeout và giới hạn bộ nhớ (mục 3.5).
5. Kiểm chứng trên 4 tệp thật đã có: so băm với bản rawpy, lỗi có cấu trúc, tiến trình con (mục 5).
6. Tài liệu: kết quả (c), cập nhật ma trận hỗ trợ RAW, ADR-004, CLAUDE.md.

**Ngoài phạm vi**
- Phục hồi vùng cháy: sub-project (c2), spec riêng (mục 3.4, 6).
- Proxy 2MP, thumbnail, cache f16 theo tile, hàng đợi job, `edp-api` (kiến trúc mục 4.1 bước còn lại, mục 6).
- Hiệu chuẩn màu theo model (GĐ4); cân bằng trắng tự động (GĐ2).
- DNG đầu vào, Fujifilm X-Trans, Nikon D750 và Canon 450D (chưa có tệp mẫu).
- Đổi hợp đồng ảnh vào của engine (xem mục 3.4, hướng dữ liệu camera chưa cân bằng trắng).

## 3. Thiết kế

### 3.1 Cấu trúc crate

| Thành phần | Việc |
|---|---|
| `build.rs` + `shim/edp_libraw_shim.cpp` | Biên dịch lớp keo bằng `cc` (mingw g++), link động `libraw` từ `E:\msys64\mingw64`. Không tìm thấy LibRaw thì build dừng với thông báo nêu cách cài. |
| `src/ffi.rs` | Khai báo `extern "C"` cho các hàm phẳng của lớp keo; đây là nơi duy nhất có `unsafe`. |
| `src/lib.rs` | API an toàn: `decode_file`, `decode_isolated`, `DecodeOptions`, `Decoded`, `RawInfo`, `RawError`, `Limits`. |
| `src/bin/edp-raw-cli.rs` | CLI (mục 3.5). |

Lớp keo che cấu trúc tham số lớn và thay đổi giữa các bản của LibRaw: Rust chỉ gọi hàm phẳng (mở tệp, đặt tham số, giải mã, lấy dữ liệu và trường metadata), không đoán bố cục bộ nhớ. Tên hàm, hằng số (Rec.2020, AHD) và việc mở tệp theo đường dẫn Unicode (nhiều tệp mẫu có tên tiếng Việt, tiếng Trung) được **xác minh với tiêu đề LibRaw đã cài** ở Task 1 của plan, không viết từ trí nhớ.

### 3.2 Tham số giải mã

Giống hệt S-1 và `raw_to_f32.py` để kết quả giống từng bit: cân bằng trắng của máy; không tự sáng; 16-bit; Rec.2020; gamma tuyến tính (1, 1); demosaic AHD; áp hướng ảnh của tệp một lần (color-pipeline mục 3); đổi sang f32 bằng chia 65535. Chỉ dùng demosaic có trong lõi LibRaw (AHD), không dùng gói demosaic GPL (color-pipeline mục 3).

`DecodeOptions` là struct `#[non_exhaustive]` rỗng hoặc gần rỗng ở (c): chỉ để (c2) thêm chế độ vùng cháy mà các nơi gọi không phải đổi. Không thêm biến thể chưa cài đặt.

### 3.3 Kết quả: `Decoded` và `RawInfo`

`Decoded { image: ImageBuf, info: RawInfo }`; `image` tuyến tính Rec.2020, f32 trong [0, 1], kích thước sau khi xoay.

`RawInfo`: hãng, model (chuỗi LibRaw), ISO, tốc độ màn trập, khẩu độ, tiêu cự, **thời gian chụp và GPS nếu có** (DR-001 yêu cầu lưu; xử lý GPS khi xuất ở BR-003, không thuộc (c)), kích thước ảnh đầu ra, hướng đã áp, hệ số cân bằng trắng của máy, black và white level, ma trận màu của LibRaw, tên bộ giải mã và kiểu nén nếu LibRaw báo, phiên bản LibRaw, **tỷ lệ pixel bão hòa** (cùng định nghĩa S-1: tỷ lệ pixel có ít nhất một kênh bằng 65535 trong ảnh 16-bit), **chuỗi tham số giải mã** (ví dụ `wb=camera;bps=16;color=rec2020;gamma=linear;demosaic=ahd;highlight=clip`) để biết ảnh nào cần giải mã lại sau (c2).

**Không đọc:** số seri thân máy và ống kính, tên chủ máy, mã định danh thiết bị khác (CLAUDE.md quy tắc 9; DR-001 không yêu cầu). Test không in thời gian chụp hay GPS.

`RawError`: hai mã theo kiến trúc mục 7, `RAW_UNSUPPORTED` (kèm hãng và model nếu đọc được, thỏa FR-007; gồm cả tệp hỏng và không phải RAW, kèm thông điệp LibRaw) và `RAW_DECODE_LIMIT` (vượt timeout hoặc bộ nhớ). Lỗi đọc tệp (không tồn tại, không có quyền) là biến thể riêng của lỗi Rust, không phải mã của API.

### 3.4 Vùng cháy: giữ kẹp, mở đường cho (c2)

LibRaw xuất 16-bit nên giá trị tối đa là 1,0: vùng cháy bị kẹp ngay khi giải mã. Đây là **điểm lệch có chủ đích so với color-pipeline mục 3** ("không clip khi decode"), mục đó là đề xuất của trợ lý (SRC-004), chưa phải yêu cầu đã duyệt. Lý do giữ: giữ được kiểm chứng giống từng bit với bản đã duyệt; cách phục hồi đúng cần đo trên ảnh cháy thật và có thể đổi hợp đồng ảnh vào của engine (decoder đưa dữ liệu camera tuyến tính f32 chưa cân bằng trắng cùng hệ số cân bằng trắng và ma trận màu; engine cân bằng trắng bằng f32 không kẹp, rồi xử lý vùng cháy), việc đó chạm bước cân bằng trắng của GĐ1b1 và cần spec riêng.

Không mất dữ liệu: RAW gốc được giữ đến khi người dùng xóa (BR-002), ảnh tuyến tính chỉ là cache dẫn xuất; sau (c2) chạy lại ingest cho ảnh cũ. Chuỗi tham số giải mã (mục 3.3) cho biết ảnh nào cần chạy lại.

### 3.5 Cô lập tiến trình (ADR-004, kiến trúc mục 7, NFR-010)

- `edp-raw-cli decode <raw> --out <thư mục>`: ghi `<tên>.f32` (RGB f32 little-endian xen kẽ) và `<tên>.json` có `width`, `height` cùng các trường `RawInfo`, cùng định dạng cầu nối Python để các ví dụ `review_*` hiện có đọc được (kiểm ở plan rằng việc đọc JSON của chúng bỏ qua trường lạ). Lỗi: thoát mã khác 0 và in JSON có trường `code` ra stderr.
- `decode_isolated(path, out_dir, Limits { timeout, max_memory })`: chạy CLI như tiến trình con; timeout bằng `std` (hết giờ thì kill); giới hạn bộ nhớ bằng Windows Job Object (crate `windows-sys`, chỉ `cfg(windows)`). Vượt giới hạn thì trả `RAW_DECODE_LIMIT`.
- **Giá trị giới hạn mặc định chưa đặt trong (c).** NFR-010 để "giới hạn cụ thể chốt ở thiết kế": (c) cung cấp cơ chế và ghi **số đo bộ nhớ đỉnh và thời gian** trên 4 tệp thật để chủ dự án chốt khi làm job ingest (edp-api). Test dùng giá trị cực nhỏ để gây vượt.

### 3.6 Quy ước test

Test đọc mẫu RAW ở `spikes/samples` (đổi được bằng biến `EDP_RAW_SAMPLES`). Thiếu mẫu thì test **hỏng** với thông báo rõ, không bỏ qua im lặng (cùng cách các test GPU). Test không ghi ảnh ra đâu ngoài bộ nhớ và `target/`; so sánh với rawpy bằng **băm SHA-256** của dữ liệu f32 (tệp `crates/edp-raw/tests/reference_hashes.json`, chỉ chứa băm, không chứa ảnh). Băm tham chiếu sinh bằng cầu nối Python ở độ phân giải đầy đủ (`--long-edge 100000`) trên máy này; lệnh sinh và phiên bản rawpy ghi trong kết quả. Khi băm khác, chẩn đoán bằng cách so tệp f32 do cầu nối ghi ra `target/` (số pixel khác, chênh lớn nhất theo mức 16-bit).

## 4. Rủi ro và giới hạn

1. **Lệch phiên bản LibRaw:** S-1 dùng 0.22.2 (gói trong rawpy 0.28.0), `pacman` cài 0.22.3. Băm có thể khác dù tham số giống. Cách xử lý: mục 5 tiêu chí 3.
2. **LibRaw trên MSYS2 có thể được build với tùy chọn khác** bản trong rawpy (ví dụ bộ giải mã có sẵn, thư viện nén). Kiểm bằng lệnh và ghi vào kết quả.
3. **Chỉ 4 tệp, 4 model, một tệp mỗi model**; chưa ghi chế độ nén của từng tệp ở S-1 nên mức B chỉ đúng cho đúng 4 tệp (ma trận hỗ trợ RAW).
4. Giải mã chạy trên dữ liệu demosaic bằng AHD của LibRaw; khử nhiễu trên dữ liệu thô cảm biến (trước demosaic) vẫn ngoài phạm vi.
5. Windows Job Object chỉ có trên Windows; máy chủ hiện là Windows (DEC-015). Linux cần cơ chế khác, ngoài phạm vi.

## 5. Tiêu chí ra

Kết quả mỗi tiêu chí chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; số đo lấy từ lệnh đã chạy.

1. `cargo test --workspace` đạt (gồm test mới của `edp-raw`) và build `wasm32` của `edp-wasm` không đổi.
2. Cả 4 tệp thật (Nikon Z 30, Sony ILCE-7M4, Canon EOS 5D Mark II, Canon EOS RP) giải mã được; hãng, model và kích thước đúng như S-1 (kích thước so với bản rawpy).
3. **So với rawpy:** băm SHA-256 dữ liệu f32 của cả 4 tệp giống băm tham chiếu. Giống hết thì PASS. Có tệp khác: ghi số đo (số pixel khác, chênh tối đa), điều tra nguyên nhân (phiên bản LibRaw, tùy chọn build), kết quả `PENDING_OWNER` để chủ dự án quyết định hoặc duyệt mắt. **Không nới dung sai.**
4. Lỗi có cấu trúc, không panic: tệp RAW cắt cụt, tệp không phải RAW và tệp rỗng trả `RAW_UNSUPPORTED`; timeout cực ngắn và giới hạn bộ nhớ cực nhỏ trả `RAW_DECODE_LIMIT`; tệp không tồn tại trả lỗi đọc tệp.
5. `decode_isolated` cho dữ liệu giống từng byte với `decode_file` trên 4 tệp.
6. Giấy phép: bằng lệnh, xác minh gói `pacman` LibRaw không bật gói demosaic GPL (giấy phép gói và cờ khả năng của thư viện), và ghi phiên bản cùng giấy phép của `cc`, `windows-sys`, lớp keo (NFR-016: nội bộ, nghiên cứu, phi thương mại).
7. Số đo chỉ để ghi nhận (không có ngưỡng, DEC-018): thời gian giải mã mỗi megapixel và bộ nhớ đỉnh của tiến trình con trên 4 tệp; so với S-1 (trung vị 0,064 s mỗi megapixel qua rawpy, một lần đọc mỗi tệp).
8. `docs/gd1/GD1c-results.md` và `GD1c.json` ghi mọi số đo; khai báo điểm lệch và giới hạn. Cập nhật `docs/specs/raw-support-matrix.md` (4 model, phiên bản LibRaw của `edp-raw`, kiểu nén nếu có), `docs/architecture/architecture.md` (ADR-004 từ Proposed sang Accepted kèm dòng kiểm chứng; **chỉ khi tiêu chí 2, 3, 6 không còn PENDING_OWNER**), `CLAUDE.md`. BRD, SRS, Diagrams không đổi.

## 6. Việc để sau (ghi nhận, không làm trong (c))

- **(c2) Phục hồi vùng cháy** khi giải mã: cần ảnh cháy thật làm mẫu, đo, spec riêng, duyệt bằng mắt; có thể đổi hợp đồng ảnh vào của engine (mục 3.4). Liên quan FR-010 (chống cháy sáng ở GĐ2).
- Giá trị giới hạn bộ nhớ và timeout mặc định (NFR-010) khi làm job ingest.
- Proxy, thumbnail, cache f16, `edp-api`; hiệu chuẩn màu theo model (GĐ4).
- Nikon D750, Canon 450D (chưa có tệp), DNG, Fujifilm; kiểm khử nhiễu trên nhiễu thô cảm biến.
- Việc có sẵn: tư vấn pháp lý RISK-006 và RISK-010 (chưa có).
