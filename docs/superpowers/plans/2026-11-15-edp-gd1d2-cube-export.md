# GĐ1d2 — Xuất `.cube` kèm ảnh nền: kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. **Mã đã được controller viết, chạy và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d2`** (bản sao của dự án sau GĐ2g, kèm các thay đổi của GĐ1d2). Nhiệm vụ của bạn ở các task mã là **chép đúng tệp từ `$PROBE` sang dự án, kiểm giống từng byte, chạy lệnh kiểm và báo số thật**, không tự viết lại mã.

**Mục tiêu:** `edp-auto --cube` xuất thêm với mỗi ảnh một LUT 3D `.cube` (phần look của Recipe: tông, màu, gamut mapping, bake bằng chính engine) và một ảnh nền TIFF 16-bit sRGB (chỉ phơi sáng và cân bằng trắng) để chỉnh tiếp trong Affinity.

**Kiến trúc:** `edp-core` thêm `Recipe::base_only` và `Recipe::look_only`; `edp-engine` thêm `bake_lut` (render ảnh lưới `size²` × `size` qua `Renderer` rồi xếp thành `Lut3D`; ghi `.cube` bằng `Lut3D::to_cube_text` có sẵn); `edp-auto` thêm `--cube` và `--cube-size`, mục `cube` trong báo cáo, cột `cube` trong `summary.csv`; công cụ đo `cube_check` (example của `edp-engine`) và kiểm độc lập `tools/export/verify_cube.py`.

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`, wgpu; Python (venv `spikes\.venv`: numpy, Pillow, tifffile, scikit-image).

**Spec:** `docs/superpowers/specs/2026-11-15-edp-gd1d2-cube-export-design.md` (đã duyệt 2026-11-15). Đọc mục 1 đến 5 và **mục 9 (điều chỉnh sau kiểm chứng, thay cho mục 4 nếu mâu thuẫn: R1 tiêu chí 1, R2 tiêu chí 3, 5, 7)**.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)** hoặc `Copy-Item`; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF. **Không dùng heredoc của bash để ghi tệp có dấu `\`** (bị mất dấu).
- **Sau mỗi `Copy-Item` phải đặt `LastWriteTime` của tệp đích về thời điểm hiện tại** (`(Get-Item <đích>).LastWriteTime = Get-Date`): `Copy-Item` giữ giờ sửa của nguồn nên cargo có thể dùng cache cũ và báo test đạt trên mã cũ.
- Mỗi phiên PowerShell trước khi chạy `cargo`: khối môi trường ở mục "Khối môi trường". Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`.
- **Build lâu**: chạy lệnh nền (`run_in_background`) và đợi thông báo hoàn tất; không chạy lại lệnh khi chưa thấy nó kết thúc. **Không chạy hai lệnh cargo cùng lúc** (khóa thư mục `target`, và build release `tract` dễ hết bộ nhớ).
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu và ảnh sinh ra có thể chứa người; chỉ chạy script và đọc số. Bạn không mở các tệp PNG, JPEG, TIFF, `.f32`. **Tên tệp RAW của ảnh bổ sung có thể chứa tên người: không ghi tên tệp RAW vào báo cáo hay tài liệu; chỉ dùng mã `xNN`** (ánh xạ ở `target\review\g2d\ext\mapping.csv`, chỉ dùng trong lệnh, không in ra).
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là "của controller".
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `docs/superpowers/specs/*`, và mọi tệp ngoài danh sách của task đang làm. `Cargo.lock` do cargo tự cập nhật (**không chép** `Cargo.lock` từ thư mục thử).
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Khối môi trường (chạy đầu mỗi phiên PowerShell, từ `E:\Project\EDP`)

```powershell
. E:\tools\edp-env.ps1
$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; $env:CARGO_INCREMENTAL="0"
$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"
$env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"
$env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"
$env:EDP_SKIN_REF="E:\Project\EDP\target\review\e2\skin"
$env:EDP_SUBJECT_REF="E:\Project\EDP\target\review\g2g\subject_reference.json"
$env:EDP_RAW_CLI="E:\Project\EDP\target\release\edp-raw-cli.exe"
Set-Location E:\Project\EDP
$PROBE = "E:\tools\probe\gd1d2"
```

`EDP_RAW_CLI` trỏ tới tệp do Task 4 build (trước đó chỉ các test `edp-auto` dùng RAW mới cần nó).

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 5 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Tiêu chí "ΔE2000 **tối đa** < 1" của `color-pipeline.md` mục 8 không đạt (23/30 ca, tối đa đến 6,829); chủ dự án đổi sang trung bình < 0,25 và p99 < 1 (30/30 ca đạt). Ngưỡng 0,25 là đề xuất của trợ lý | spec mục 9 R2 | tối đa và tỷ lệ ΔE > 1 (≤ 0,563%) chỉ báo |
| 2 | LUT của Recipe rỗng không gần identity ở cạnh xanh dương (ΔE2000 đến khoảng 5): hành vi gamut mapping của engine, không do bake | spec mục 9 R1 | tiêu chí 1 loại vùng đó; không sửa engine |
| 3 | Ảnh nền bị kẹp ở 1,0 và gam sRGB: phần look áp lên vùng bị kẹp không tái tạo pipeline đầy đủ (ΔE2000 trung bình ở điểm bị kẹp 0,26 đến 8,85; tỷ lệ điểm bị kẹp 0 đến 98,4%) | spec mục 5 rủi ro 1 | `clipped_fraction` trong báo cáo cho người dùng biết; không có ngưỡng |
| 4 | `.cube` không có clarity, sharpen, khử nhiễu và lớp vùng (da, nền) | spec mục 3.1 | báo trong `report.json` (`skipped`) |
| 5 | Bộ đo 6 ảnh (5 RAW và 1 JPG `white`) và 5 chủ đề; chưa có RAW nền trắng thật | spec mục 5 rủi ro 7 | không khái quát được |
| 6 | Chỉ LUT 33³ được kiểm chứng (và chờ phép thử Affinity); `--cube-size` cho phép 2 đến 65 nhưng chưa kiểm trong Affinity; LUT 65³ không hạ tối đa (1,55 đến 3,80, 9 ca) | spec mục 3.2, 9 R2 | |
| 7 | Phép thử Affinity (tiêu chí 7) do chủ dự án chạy: `PENDING_OWNER` đến khi có kết quả | spec mục 4 | |
| 8 | Chrome và Edge không chạy lại: `bake.rs` không đổi shader, chỉ thêm hàm gọi `Renderer`; wasm đổi kích thước vì `edp-engine` đổi mã | | |
| 9 | Tất định kiểm trên 10 ảnh RAW (hai lần chạy giống từng byte cho `.cube` và `base.tif`) | | |

## Cấu trúc tệp (mọi tệp dưới đây có bản đã kiểm chứng ở `$PROBE`, cùng đường dẫn tương đối)

- `crates/edp-core/src/recipe.rs` (thêm `base_only`, `look_only` và 2 test)
- `crates/edp-engine/src/{bake.rs (mới), lib.rs}`, `crates/edp-engine/tests/bake.rs (mới)`, `crates/edp-engine/examples/cube_check.rs (mới)`
- `crates/edp-auto/src/{cube.rs (mới), lib.rs, cli.rs, main.rs, report.rs, session.rs}`, `crates/edp-auto/tests/{cube.rs (mới), cli.rs, planned.rs, report.rs, session.rs}`
- `tools/export/verify_cube.py (mới)`, `tools/auto/check_outputs.py` (thêm kiểm phần `cube`)
- Tài liệu (Task 5 và 6): `docs/gd1/GD1d2-results.md`, `GD1d2.json`, `GD1d2-huong-dan-thu-affinity.md` (controller viết), cập nhật `docs/specs/export-spec.md`

## Tiêu chí (spec mục 4, đã sửa ở mục 9) và task phụ trách

| # | Tiêu chí | Task |
|---|---|---|
| 1 | LUT của Recipe rỗng gần identity (ngoài vùng cạnh xanh dương, ΔE2000 tối đa < 0,25), size 17 và 33 | 2 |
| 2 | Khứ hồi `.cube` ≤ 1e-9; `base_only` và `look_only` đúng nhóm trường | 1, 2 |
| 3 | Điểm không bị kẹp: trung bình < 0,25 và p99 < 1; 6 ảnh × 5 chủ đề, 33³ | 4 |
| 4 | Điểm bị kẹp: chỉ báo | 4 |
| 5 | Kiểm độc lập Python (cùng tiêu chí 3); Python và Rust khớp tối đa < 0,05 | 4 |
| 6 | `edp-auto --cube` 10 ảnh RAW: 10/10 ok, tất định, báo cáo đúng, lỗi tham số mã 64 | 3, 4 |
| 7 | Phép thử Affinity (chủ dự án) | `PENDING_OWNER` |
| 8 | `cargo test --workspace` đạt; ghi kích thước wasm | 5 |
| 9 | Tài liệu | 5, 6 |

### Task 1: `edp-core`: `Recipe::base_only` và `Recipe::look_only`

**Giao diện:** Produces: `Recipe::base_only(&self) -> Recipe` (giữ `version` và `base`), `Recipe::look_only(&self) -> Recipe` (giữ `tone`, `color`, `lut`; `base`, `detail`, `layers`, `theme` về mặc định).

- [ ] **Bước 1:** Chép `crates/edp-core/src/recipe.rs` từ `$PROBE`; kiểm giống từng byte (`Get-FileHash`) và đặt `LastWriteTime` về bây giờ.
- [ ] **Bước 2:** `cargo test -p edp-core -j 2 -- --test-threads=1` (nền). Kỳ vọng: `Finished`, không `warning`, **`test result: ok. 35 passed`** (33 cũ cộng 2 mới `base_only_keeps_exactly_base`, `look_only_keeps_tone_color_lut_and_drops_the_rest`).
- [ ] **Bước 3: Báo cáo.**

### Task 2: `edp-engine`: `bake_lut`

**Giao diện:** Consumes: Task 1. Produces: `edp_engine::bake::{identity_grid, lut_from_output, bake_lut, MIN_LUT_SIZE (2), MAX_LUT_SIZE (65)}`.

- [ ] **Bước 1:** Chép `crates/edp-engine/src/bake.rs`, `crates/edp-engine/src/lib.rs`, `crates/edp-engine/tests/bake.rs` từ `$PROBE`; kiểm giống từng byte; đặt `LastWriteTime`.
- [ ] **Bước 2:** `cargo test -p edp-engine --test bake -j 2 -- --test-threads=1` (nền; lần đầu build engine và test mất nhiều phút). Kỳ vọng: **`test result: ok. 5 passed`** (`grid_size_is_validated`, `lut_from_output_uses_r_fastest_order`, `empty_recipe_bakes_to_near_identity`, `bake_rejects_detail_and_layers`, `bake_changes_with_look_and_cube_text_roundtrips`), không `warning`. Cần GPU NVIDIA qua Vulkan; không có thì test HỎNG (báo BLOCKED).
- [ ] **Bước 3:** `cargo test -p edp-engine --lib -j 2 -- --test-threads=1` (nền). Kỳ vọng: **`125 passed`** (không đổi).
- [ ] **Bước 4: Báo cáo.**

### Task 3: `edp-auto`: `--cube`, mục `cube` trong báo cáo, cột `cube` trong `summary.csv`

**Giao diện:** Consumes: Task 1, 2. Produces: `Cli.cube: Option<usize>`, `Job.cube: Option<usize>`, `edp_auto::{CubeInfo, cube_groups, cube_json, clipped_fraction, CLIP_LEVEL}`, `ReportInput.cube`, `SummaryRow.cube`, mã lỗi `AUTO_CUBE`.

- [ ] **Bước 1:** Chép `crates/edp-auto/src/{cube.rs, lib.rs, cli.rs, main.rs, report.rs, session.rs}` và `crates/edp-auto/tests/{cube.rs, cli.rs, planned.rs, report.rs, session.rs}` từ `$PROBE`; kiểm giống từng byte; đặt `LastWriteTime`.
- [ ] **Bước 2:** `cargo test -p edp-auto --test cli --test cube --test options --test planned --test report -j 2 -- --test-threads=1` (nền). Kỳ vọng: không `warning` từ `edp-auto`; `cli` **5 passed**, `cube` **3 passed**, `options` **5 passed**, `planned` **2 passed**, `report` **3 passed**. (Test `session` cần RAW và `edp-raw-cli`: chạy ở Task 4.)
- [ ] **Bước 3: Báo cáo.**

### Task 4: công cụ đo, kiểm độc lập, chạy thật

**Giao diện:** Consumes: Task 1 đến 3. Produces: ví dụ `cube_check`, `tools/export/verify_cube.py`, `tools/auto/check_outputs.py` (kiểm phần `cube`), số đo tiêu chí 3 đến 6.

- [ ] **Bước 1:** Chép `crates/edp-engine/examples/cube_check.rs`, `tools/export/verify_cube.py`, `tools/auto/check_outputs.py` từ `$PROBE`; kiểm giống từng byte; đặt `LastWriteTime`.
- [ ] **Bước 2: Build release** (nền, khoảng 10 đến 25 phút): `cargo build --release -j 2 -p edp-engine --example cube_check -p edp-auto -p edp-raw --bin edp-raw-cli --bin edp-auto`. Kỳ vọng: `Finished`; có `target\release\examples\cube_check.exe`, `target\release\edp-auto.exe`, `target\release\edp-raw-cli.exe`.
- [ ] **Bước 3: Test `session` của `edp-auto`** (nền, khoảng 3 đến 5 phút, cần `EDP_RAW_CLI`, `EDP_RAW_SAMPLES`, GPU): `cargo test -p edp-auto --test session -j 2 -- --test-threads=1`. Kỳ vọng: **`test result: ok. 4 passed`** (`cube_and_base_image_are_written_and_reported` và ba test cũ). Số của controller: 4 passed, 138,71 giây.
- [ ] **Bước 4: `cube_check` 6 ảnh × 5 chủ đề** (nền, vài phút): `Remove-Item -Recurse -Force target\review\g1d2\cube -ErrorAction SilentlyContinue; New-Item -ItemType Directory -Force target\review\g1d2\cube | Out-Null; target\release\examples\cube_check.exe target\review\e1 target\review\g1d2\cube nef,arw,cr2,cr3,r6,white *> target\review\g1d2\cube_check.log`. Kỳ vọng: thoát mã 0; `target\review\g1d2\cube\results.json` có **30 khóa**. Rồi viết **tệp tạm** `target\review\g1d2\summ.py` (không nằm trong dự án) đọc `results.json` và in: số ca; với nhóm `not_clipped`: giá trị lớn nhất của `mean`, `p95`, `p99`, `max`, `fraction_over_1` qua 30 ca, giá trị nhỏ nhất của `mean`, và số ca có `max` > 1; với nhóm `clipped`: khoảng của `clipped_fraction`, khoảng của `mean`, `max` lớn nhất. Kỳ vọng (số của controller): 30 ca; `not_clipped` mean lớn nhất **0,1642** (nhỏ nhất 0,0309), p95 lớn nhất 0,4218, **p99 lớn nhất 0,6546**, max lớn nhất 6,829, `fraction_over_1` lớn nhất 0,00563, **23 ca có max > 1**; `clipped_fraction` từ 0 đến 0,9843, `clipped` mean từ 0,262 đến 8,853, max lớn nhất 15,35. **Tiêu chí 3: `PASS` nếu mean lớn nhất < 0,25 và p99 lớn nhất < 1 ở cả 30 ca**; ghi số thật (có thể lệch nhỏ do GPU, nhưng ngưỡng phải đạt). Tiêu chí 4: chỉ ghi số.
- [ ] **Bước 5: Kiểm độc lập Python** (nền, khoảng 10 phút; chỉ in số): `spikes\.venv\Scripts\python.exe -X utf8 tools\export\verify_cube.py target\review\g1d2\cube *> target\review\g1d2\verify_cube.log`. Kỳ vọng: thoát mã 0, dòng cuối **`0 kiểm tra hỏng`**; ghi ΔE2000 tối đa lớn nhất giữa "Python tetra" và "Rust" (lấy từ các dòng `Python tetra ↔ Rust`; số của controller **0,00654**, phải < 0,05). Tiêu chí 5: `PASS` khi cả hai đạt.
- [ ] **Bước 6: `edp-auto --cube` trên 10 ảnh RAW, hai lần** (nền, mỗi lần khoảng 6 đến 8 phút; ổ E cần trống ít nhất 6 GB; **không in tên tệp RAW**): viết **tệp tạm** `target\review\g1d2\run10.py` (Write) nhận tên thư mục ra và chạy `target\release\edp-auto.exe` với `--theme neutral-muse --cube --no-preview --tmp <thư mục ra>\.tmp --overwrite` và danh sách 10 đường dẫn: 5 ảnh gốc (5 tệp ở cột `file` của `spikes\samples\manifest.csv`, đường dẫn tính từ `spikes\samples`; **không** quét cả thư mục vì gốc `spikes\samples` còn chứa ảnh bổ sung) và 5 ảnh `x01` đến `x05` (đọc `target\review\g2d\ext\mapping.csv`, cột `code` và `relative_path` tính từ `spikes\samples`); đầu ra script chỉ in `[i/10] <trạng thái>` và dòng `xong:` (script **không in** đường dẫn hay tên tệp). Chạy `run10.py target\review\g1d2\auto_a` rồi `run10.py target\review\g1d2\auto_b`. Kỳ vọng mỗi lần: dòng `xong: 10 ảnh, 0 lỗi`. Rồi: (a) `spikes\.venv\Scripts\python.exe -X utf8 tools\auto\check_outputs.py target\review\g1d2\auto_a` kỳ vọng `0 kiểm tra hỏng` (script có kiểm phần `cube`); (b) so SHA-256 mọi tệp `.cube`, `.base.tif`, `.jpg`, `.recipe.json` giữa `auto_a` và `auto_b`: kỳ vọng **giống từng byte** (bỏ `.report.json` và `summary.csv` vì có thời gian chạy); (c) kiểm `--cube-size` sai: `target\release\edp-auto.exe x.nef --theme neutral-muse --out target\review\g1d2\bad --cube-size 17` thoát **mã 64** và in `--cube-size cần --cube`; `... --cube --cube-size 1` thoát mã 64. Tiêu chí 6: `PASS` khi (a), (b), (c) đạt.
- [ ] **Bước 7: Báo cáo** (số, lệnh, kết quả; không tên tệp RAW).

### Task 5: toàn workspace, wasm và kết quả

**Giao diện:** Consumes: Task 1 đến 4. Produces: `docs/gd1/GD1d2-results.md` và `GD1d2.json`.

- [ ] **Bước 1:** `cargo test --workspace -j 2 -- --test-threads=1` (nền; khoảng 30 đến 40 phút; `PATH` phải có `E:\msys64\mingw64\bin`, đã có sau `. E:\tools\edp-env.ps1`), ghi vào tệp. Kỳ vọng: mọi binary `ok`, 0 `FAILED`; ghi **tổng số test** (cộng các dòng `test result: ok. N passed`) và so với 343 của GĐ2g (kỳ vọng 343 + 2 của `edp-core` + 5 của `edp-engine` bake + 1 của `cli` + 3 của `cube` + 1 của `planned` + 1 của `session` = **356**; ghi số thật và lý do nếu khác).
- [ ] **Bước 2: wasm:** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`; ghi kích thước `.wasm` (GĐ2g: 1827984 byte; có thể đổi vì `edp-engine` thêm `bake.rs`) và xác nhận `edp-mask` không vào gói (`cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String edp-mask` không có dòng nào).
- [ ] **Bước 3: Viết `docs/gd1/GD1d2-results.md`** (cấu trúc như `docs/gd1/GD1d1b-results.md`): bảng tiêu chí 1 đến 9 (tiêu chí 7 `PENDING_OWNER`, tiêu chí 9 `PENDING` đến Task 6) theo kết quả đo thật của Task 1 đến 4 và Bước 1 đến 2; bảng khai báo giới hạn ở trên (9 điểm); mục "Phát hiện" (nút lệch ở cạnh xanh dương; tối đa không đạt nhưng trung bình và p99 đạt, điểm lệch có một kênh ảnh nền sát 0; 65³ không hạ tối đa; ảnh sáng có tỷ lệ bị kẹp lớn thì look áp lên ảnh nền kém: số `clipped_fraction` lớn nhất); mục "Việc chờ chủ dự án" (phép thử Affinity theo `docs/gd1/GD1d2-huong-dan-thu-affinity.md`). Không ghi tên tệp RAW.
- [ ] **Bước 4: Viết `docs/gd1/GD1d2.json`** (UTF-8 không BOM, Write; mẫu `docs/gd1/GD1d1b.json`): `c1` đến `c6`, `c8` theo kết quả, `c7` `PENDING_OWNER`, `c9` `PENDING`, `deviations` (9 điểm trên), `pending_owner: ["c7"]`; kiểm hợp lệ bằng `spikes\.venv\Scripts\python.exe -X utf8 -c "import json;json.load(open('docs/gd1/GD1d2.json',encoding='utf-8'))"`.
- [ ] **Bước 5: Kiểm baseline không đổi** (băm `docs/brd/brd.md`, `docs/srs/srs.md`, `docs/diagrams/diagrams.md` so với `*-v0.10.md`: phải giống) và **báo cáo.**

### Cổng phép thử Affinity (controller làm, không phải task)

Controller viết `docs/gd1/GD1d2-huong-dan-thu-affinity.md` và chuẩn bị thư mục `target\review\g1d2\affinity` (`base.tif`, `.cube`, `ref.tif` của một ca). Chủ dự án mở `base.tif` trong Affinity, thêm LUT layer `.cube`, xuất TIFF 16-bit sRGB; controller chạy `verify_cube.py --affinity ... --key ...` và ghi tiêu chí 7. Task 6 chạy sau khi có kết quả.

### Task 6 (chạy sau phép thử Affinity): đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 5 và kết quả Affinity do controller cho trong brief. Produces: tài liệu cập nhật. Không đổi mã.

- [ ] **Bước 1:** Cập nhật `docs/gd1/GD1d2-results.md` và `GD1d2.json`: tiêu chí 7 theo kết quả trong brief, tiêu chí 9 `PASS` sau các bước dưới; sửa dòng tổng và trạng thái; thay "Việc chờ chủ dự án" bằng "Việc còn mở sau GĐ1d2" (Linear DNG (d3) và DNG gốc kèm XMP (d4) cần spike; nền máy chủ (d5); giao diện (d6); sửa gamut mapping gần cusp xanh dương nếu muốn LUT sát identity; ảnh nền ở gam rộng nếu muốn giảm vùng bị kẹp; RAW nền trắng thật); `pending_owner` thành `[]`.
- [ ] **Bước 2: `docs/specs/export-spec.md`** (đọc tệp trước): ở mục 6.3 thêm đoạn `Cập nhật 2026-11-15 theo GĐ1d2 (docs/gd1/GD1d2-results.md):` ghi: `.cube` 33³ bake bằng engine từ phần look (tông, màu, LUT, gamut mapping), đi kèm ảnh nền `.base.tif` (TIFF 16-bit sRGB, chỉ phơi sáng và cân bằng trắng); không gồm chi tiết (clarity, sharpen, khử nhiễu) và lớp vùng; tiêu chí đạt là trung bình < 0,25 và p99 < 1 ở điểm không bị kẹp (tối đa không đạt, số đo ở kết quả); tên tệp `<tên>.<chủ đề>.cube` và `<tên>.<chủ đề>.base.tif`; mục `cube` trong `report.json`. Không sửa phần khác.
- [ ] **Bước 3:** Kiểm baseline không đổi và **báo cáo.**
