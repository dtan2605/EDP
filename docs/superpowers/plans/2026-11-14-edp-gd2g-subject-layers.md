# GĐ2g — Lớp vùng trong engine và chỉnh tự động theo da, nền: kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. **Mã đã được controller viết, chạy và kiểm chứng ở thư mục thử `E:\tools\probe\gd2g`** (bản sao của dự án sau GĐ2f, kèm các thay đổi của GĐ2g). Nhiệm vụ của bạn ở các task mã là **chép đúng từng byte** các tệp được liệt kê từ thư mục thử vào dự án rồi chạy đúng các lệnh kiểm và ghi số thật; controller so từng byte với bản đã kiểm chứng sau mỗi task. Không tự sửa mã.

**Mục tiêu:** cài lớp vùng (`layers[]`: `exposure` và `temp` theo mặt nạ) cho Recipe và engine, rồi cho auto-edit tự thêm lớp **da** (nâng để độ sáng da đạt mức đích của chủ đề, tùy chọn sửa nhiệt độ màu riêng cho da) và lớp **nền** (hạ nhẹ) khi ảnh có người.

**Kiến trúc:** `edp-core` thêm `Mask`, `Layer`, `SubjectMasks`; `edp-engine` áp lớp ngay sau cân bằng trắng và phơi sáng trong compute pass hợp nhất (mặt nạ là texture mảng R32Float, lấy mẫu song tuyến tính tự viết bằng `textureLoad`); `edp-mask` xuất mặt nạ mềm (softmax); `edp-analyze` đo `skin_luma`, `person_fraction`; `edp-theme` đọc mục `subject` và thêm lớp (`auto_edit_with_subject`); `edp-auto` truyền mặt nạ vào render.

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`, wgpu/WGSL, `tract-onnx`; Python (venv `spikes\.venv`: numpy, Pillow, onnxruntime, jsonschema).

**Spec:** `docs/superpowers/specs/2026-11-14-edp-gd2g-subject-layers-design.md` (đã duyệt 2026-11-14). Đọc mục 1 đến 7 và **mục 9 (điều chỉnh sau kiểm chứng, thay cho mục 3 và 5 nếu mâu thuẫn)**; mục 8 là việc để sau, **không làm**.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)** hoặc `Copy-Item`; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF. **Không dùng heredoc của bash để ghi tệp có dấu `\`** (bị mất dấu).
- Mỗi phiên PowerShell trước khi chạy `cargo`: khối môi trường ở mục "Khối môi trường" bên dưới. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`. **Không cắt đầu ra bằng `Select-Object -First N` khi chạy chương trình dài** (làm tiến trình dừng sớm); ghi đầu ra vào tệp rồi đọc.
- **Build lâu**: mỗi cấu hình khoảng 8 đến 15 phút: chạy lệnh nền (`run_in_background`) và đợi thông báo hoàn tất; không chạy lại lệnh khi chưa thấy nó kết thúc.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu và ảnh sinh ra có thể chứa người; chỉ chạy script và đọc số. Bạn không mở các tệp PNG, JPEG, TIFF, `.f32`. **Tên tệp RAW của ảnh bổ sung có thể chứa tên người: không ghi tên tệp RAW vào báo cáo hay tài liệu; chỉ dùng mã `xNN` (ánh xạ ở `target\review\g2d\ext\mapping.csv`) hoặc `nef`, `arw`, `cr2`, `cr3`, `r6`** (spec GĐ2d D7).
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là của controller.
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
Set-Location E:\Project\EDP
$PROBE = "E:\tools\probe\gd2g"
```

`EDP_SUBJECT_REF` trỏ tới tệp do Task 3 sinh (đã có một bản của controller ở đường dẫn đó; Task 3 sinh lại).

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 7 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Mức đích sáng da, `background_ev`, ngưỡng và `skin_ev_range` của 5 chủ đề là **đề xuất của trợ lý**, hiệu chỉnh trên ít ảnh (nguy cơ khớp quá mức) | spec mục 6 điểm 7, mục 9 R3 | chủ dự án chỉnh theo mắt |
| 2 | `x30`: model thấy người (12,7% diện tích) nhưng da chỉ 0,25%; lớp da có thể rất nhỏ, lớp nền là lớp chính | S-7 | duyệt bằng mắt |
| 3 | Mặt nạ 256 × 256 thô, có thể viền sáng hoặc tối quanh người | spec mục 6 điểm 2 | duyệt bằng mắt |
| 4 | Model chưa đo công bằng theo tông da; 100 ảnh có nhãn là ảnh tổng hợp | spec mục 6 điểm 3 và 10 | |
| 5 | Mức đích đo trước vùng tông; da sáng có thể chạm trần; `skin_wb: skin_only` chưa sửa tint | spec mục 6 điểm 4 đến 6 | |
| 6 | Chrome và Edge không chạy lại (tiêu chí 8 ghi "không chạy") | spec mục 9 R8 | shader chỉ kiểm bằng naga trên 3 backend native |
| 7 | Mặt nạ khác kích thước giữa các lớp chỉ là xấp xỉ (GĐ2g dùng cùng 256 × 256) | spec mục 9 R7 | |
| 8 | Tính tất định kiểm trên 5 ảnh gốc (hai lần chạy giống từng byte), không phải cả 42 ảnh (mỗi lần chạy 42 ảnh khoảng 30 phút) | giảm thời gian | |
| 9 | `x04` (nén vùng sáng mềm) không thuộc GĐ2g; lớp vùng không sửa được cháy sáng của nó | spec mục 1 | |

## Cấu trúc tệp (mọi tệp dưới đây có bản đã kiểm chứng ở `$PROBE`, cùng đường dẫn tương đối)

- `crates/edp-core/src/{layers.rs (mới), lib.rs, recipe.rs}`
- `crates/edp-analyze/src/{subject.rs (mới), lib.rs}`
- `crates/edp-mask/{Cargo.toml, src/lib.rs, tests/mask.rs, tests/subject_reference.rs (mới)}`, `tools/mask/{subject_probe.py, subject_reference.py}` (mới)
- `crates/edp-theme/src/{apply.rs, lib.rs, model.rs, tests.rs}`, `themes/{neutral-muse,elegant,dreamy-muse,warm-film,studio-pro}/theme.json`
- `crates/edp-engine/src/{params.rs, render.rs, shader.rs, reference/mod.rs, reference/layers.rs (mới)}`, `crates/edp-engine/tests/layers_parity.rs` (mới), `crates/edp-engine/examples/subject_compare.rs` (mới)
- `crates/edp-auto/src/{cli.rs, main.rs, report.rs, session.rs}`, `crates/edp-auto/tests/{planned.rs, report.rs, session.rs}`
- Tài liệu: `docs/spikes/S-7-results.md`, `S-7.json`, `docs/gd2/GD2g-results.md`, `GD2g.json`, `docs/gd2/GD2g-huong-dan-duyet-lop-vung.md`, `docs/specs/{recipe-theme.md, themes.md}`, `docs/ml/mask-ai.md`

**Sau khi chép, đặt giờ sửa của từng tệp đã chép về bây giờ** (`(Get-Item "E:\Project\EDP\<tệp>").LastWriteTime = Get-Date`): `Copy-Item` giữ giờ sửa cũ của nguồn nên cargo có thể tưởng tệp chưa đổi và dùng cache cũ (đã xảy ra ở Task 5).

Mẫu lệnh chép một danh sách tệp (thay `<tệp>`): `Copy-Item "$PROBE\<tệp>" "E:\Project\EDP\<tệp>" -Force`; sau khi chép, kiểm giống từng byte: `(Get-FileHash "$PROBE\<tệp>").Hash -eq (Get-FileHash "E:\Project\EDP\<tệp>").Hash` phải `True` cho mọi tệp.

---

### Task 1: Spike S-7 (công cụ và kết quả)

**Giao diện:** Consumes: `models/selfie_multiclass_256x256.onnx`, `tools/mask/skin_reference.py` (có sẵn). Produces: `tools/mask/subject_probe.py`, `docs/spikes/S-7-results.md`, `docs/spikes/S-7.json`. Không đổi mã khác.

- [ ] **Bước 1:** Chép `tools/mask/subject_probe.py` từ `$PROBE` và kiểm giống từng byte. Chạy `spikes\.venv\Scripts\python.exe -X utf8 tools\mask\subject_probe.py` không đối số: kỳ vọng in mô tả và thoát mã 64. **Không chạy đầy đủ** (khoảng 35 phút; controller đã chạy, số bên dưới).
- [ ] **Bước 2:** Viết `docs/spikes/S-7-results.md` và `S-7.json` (UTF-8 không BOM, bằng Write; đọc `docs/spikes/S-6-results.md` và `S-6.json` làm mẫu cấu trúc) với các số **của controller** (lệnh: `subject_probe.py` đầy đủ, đầu ra `target\review\g2g\s7\s7_summary.json` và `s7_images.csv`):
  - **Câu hỏi:** mặt nạ mềm từ model MediaPipe Multiclass có đủ tốt để dẫn lớp da và lớp nền (spec GĐ2g mục 3.8)?
  - **Kết quả:** `PASS`, kèm giới hạn. Mức đo: (1) đầu ra là **logit** (tổng 6 lớp thô từ −3,60 đến 2,45; sau softmax f64 tổng từ 0,9999999999999994 đến 1,0000000000000007) nên mặt nạ mềm lấy qua softmax; (2) 100 ảnh tổng hợp có nhãn (FaceSynthetics, S-4): IoU ở ngưỡng 0,5 trung bình **0,828** (trung vị 0,863) cho da, **0,965** (trung vị 0,984) cho người; IoU mềm (tổng min ÷ tổng max) 0,625 cho da, 0,829 cho người; tỷ lệ ô ở vùng chuyển (xác suất giữa 0,2 và 0,8) trung bình 0,018 (da) và 0,017 (người); (3) 42 ảnh RAW (42/42 chạy được): trung bình mềm của mặt nạ người có phân vị 0, 10%, 25%, 50%, 75%, 90%, 100% lần lượt 0,090, 0,139, 0,174, 0,294, 0,432, 0,447, 0,763 (nền nhiễu khoảng 0,08: **không dùng trung bình mềm làm `person_fraction`**); diện tích mặt nạ người ≥ 0,5 có trung vị 0,233, nhỏ nhất 0,007 (`cr2`), 2 ảnh dưới 0,05 (`cr2` 0,007, `x22` 0,033), 8 ảnh dưới 0,08, 11 ảnh dưới 0,10; diện tích da ≥ 0,5: 1 ảnh dưới 0,0025 (`cr2` 0,0015), 5 ảnh dưới 0,005, 14 ảnh dưới 0,01; (4) ảnh cụ thể (EV chuẩn hóa; diện tích người ≥ 0,5; diện tích da ≥ 0,5): `nef` (+2,00; 0,388; 0,148), `x07` (+1,39; 0,405; 0,074), `x30` (+2,00; 0,127; 0,0025), `x13` (−0,48; 0,383; 0,039), `x28` (+1,01; 0,095; 0,0044), `x32` (+1,29; 0,350; 0,051), `x04` (+2,00; 0,099; 0,0090). **`x30`: model thấy người (12,7% diện tích) dù da chỉ 0,25%, nên điều kiện dừng của spec (người dưới 0,02) không xảy ra.** (5) Chốt ngưỡng: `person_fraction` = tỷ lệ ô có xác suất người ≥ 0,5, `min_person_fraction` 0,05, `SKIN_MIN_FRACTION` 0,0025 (spec mục 9 R2 và R5).
  - **Giới hạn:** nhãn tổng hợp (100/100 là chân dung); 42 RAW không có nhãn; chưa có ảnh không có người để đo âm tính; chưa đo công bằng theo tông da; chỉ CPU.
  Dùng mã `xNN`, không ghi tên tệp RAW. `S-7.json`: `{"spike": "S-7", "result": "PASS", "date": "2026-11-14", ...}` theo cùng khóa của `S-6.json`.
- [ ] **Bước 3: Báo cáo** vào tệp báo cáo: tệp tạo, lệnh và kết quả.

### Task 2: `edp-core`: `Mask`, `Layer`, `SubjectMasks`, `Recipe.layers`

**Giao diện:** Produces: `edp_core::{Mask, MaskType, Layer, LayerMask, LayerAdjust, LayerMasks, SubjectMasks, check_supported, MAX_LAYERS}`, `Recipe.layers: Vec<Layer>` (không xuất khi rỗng).

- [ ] **Bước 1:** Chép `crates/edp-core/src/layers.rs`, `lib.rs`, `recipe.rs` từ `$PROBE`; kiểm giống từng byte.
- [ ] **Bước 2:** `cargo test -p edp-core -j 2 -- --test-threads=1` (nền). Kỳ vọng: `Finished`, không `warning`, **`test result: ok. 33 passed`**.
- [ ] **Bước 3: Báo cáo.**

### Task 3: `edp-analyze` và `edp-mask`: số liệu và mặt nạ mềm, kiểm numpy

**Giao diện:** Consumes: Task 2. Produces: `edp_analyze::{skin_luma, person_fraction, SkinLuma, SKIN_MASK_THRESHOLD, SKIN_MIN_FRACTION}`; `edp_mask::{SkinModel::estimate_masks, soft_masks, estimate_from_logits}`; `tools/mask/subject_reference.py`.

- [ ] **Bước 1:** Chép `crates/edp-analyze/src/{subject.rs, lib.rs}`, `crates/edp-mask/{Cargo.toml, src/lib.rs, tests/mask.rs, tests/subject_reference.rs}`, `tools/mask/subject_reference.py`; kiểm giống từng byte.
- [ ] **Bước 2: Sinh tham chiếu numpy** (khoảng 2 phút): `spikes\.venv\Scripts\python.exe -X utf8 tools\mask\subject_reference.py target\review\e2\skin models\selfie_multiclass_256x256.onnx target\review\g2g\subject_reference.json 0.5`. Kỳ vọng in `100 ảnh, EV 0.5: 100 ảnh có skin_luma; ghi target\review\g2g\subject_reference.json`.
- [ ] **Bước 3:** `cargo test -p edp-analyze -p edp-mask -j 2 -- --test-threads=1 --nocapture` (nền). Kỳ vọng: `edp-analyze` lib **24 passed**; `edp-mask` `tests/mask.rs` **9 passed**; test `rust_subject_metrics_match_numpy_reference` in `100 ảnh, EV 0.5: 100 ảnh có skin_luma; chênh tối đa person_fraction 0.000e0, skin_luma (tương đối) 1.488e-16, số điểm da (tương đối) 0.000e0` (số của controller; ghi số thật), các test GĐ2d còn lại vẫn đạt (`rust_matches_numpy_reference_and_correlates_with_labels`, `edp-analyze` `metrics_reference`, `real_samples`, ...).
- [ ] **Bước 4: Báo cáo.**

### Task 4: `edp-theme`: mục `subject`, `auto_edit_with_subject`, 5 chủ đề `version` 3

**Giao diện:** Consumes: Task 2 và 3. Produces: `edp_theme::{auto_edit_with_subject, SubjectInfo, Subject, SkinWb, SKIN_TEMP_MIRED_PER_UNIT}`, `Theme.subject`, `ThemeResult.{masks, subject}`.

- [ ] **Bước 1:** Chép `crates/edp-theme/src/{apply.rs, lib.rs, model.rs, tests.rs}` và `themes/<id>/theme.json` của 5 chủ đề (`neutral-muse`, `elegant`, `dreamy-muse`, `warm-film`, `studio-pro`); kiểm giống từng byte.
- [ ] **Bước 2:** `cargo test -p edp-theme -j 2 -- --test-threads=1` (nền). Kỳ vọng: **`test result: ok. 26 passed`**, không `warning`.
- [ ] **Bước 3: Báo cáo.**

### Task 5: `edp-engine`: lớp vùng ở tham chiếu CPU, shader và API GPU

**Giao diện:** Consumes: Task 2 đến 4. Produces: `edp_engine::reference::{render_with_masks, render_region_with_masks, prepare_with_masks, layers::{PreparedLayer, temp_matrix, prepare_layers, apply_layers}}`, `Renderer::{render_with_masks, render_region_with_masks, render_tiled_with_masks, dispatch_with_masks}`, `OpSig.layers`, `params::LAYER_TEMP_MIRED_PER_UNIT`.

- [ ] **Bước 1:** Chép `crates/edp-engine/src/{params.rs, render.rs, shader.rs, reference/mod.rs, reference/layers.rs}` và `crates/edp-engine/tests/layers_parity.rs`; kiểm giống từng byte.
- [ ] **Bước 2:** `cargo test -p edp-engine --lib -j 2 -- --test-threads=1` (nền). Kỳ vọng: **`125 passed`**.
- [ ] **Bước 3:** `cargo test -p edp-engine --test layers_parity -j 2 -- --test-threads=1 --nocapture` (nền, khoảng 1 phút). Kỳ vọng: **`6 passed`** và ba dòng `backend nvidia_vulkan`, `nvidia_dx12`, `warp`: `11 ca x 3 ảnh, ΔE2000 tối đa 0.109465 (ca with_denoise / detail), lệch 8-bit tối đa 1` (số của controller; ghi số thật; ΔE2000 phải dưới 1 và lệch 8-bit tối đa 1).
- [ ] **Bước 4: Hồi quy không lớp:** `cargo test -p edp-engine -j 2 -- --test-threads=1` toàn bộ (nền, **khoảng 20 phút**): kỳ vọng mọi binary `ok` (golden, `b1_parity` đến `b3b_parity`, `dest_parity`, `gamut_parity`, `highlight_parity`, ... không đổi); ghi tổng số test và mọi test bị bỏ qua.
- [ ] **Bước 5: Báo cáo.**

### Task 6: `edp-auto`, công cụ so sánh, chạy 42 ảnh

**Giao diện:** Consumes: Task 2 đến 5. Produces: `edp-auto --no-layers`, `.recipe.json` có `layers`, `.report.json` có `subject`, `summary.csv` có cột `layers`; ví dụ `subject_compare`.

- [ ] **Bước 1:** Chép `crates/edp-auto/src/{cli.rs, main.rs, report.rs, session.rs}`, `crates/edp-auto/tests/{planned.rs, report.rs, session.rs}` và `crates/edp-engine/examples/subject_compare.rs`; kiểm giống từng byte.
- [ ] **Bước 2:** `cargo test -p edp-auto -j 2 -- --test-threads=1` (nền). Kỳ vọng: mọi binary `ok`, không `warning` từ `edp-auto`.
- [ ] **Bước 3: Build release** (nền, khoảng 15 đến 25 phút): `cargo build --release -p edp-auto -p edp-raw --bin edp-raw-cli -j 2` hoặc tách hai lệnh nếu `-p edp-raw --bin ...` không build được cùng lúc; cả `target\release\edp-auto.exe` và `target\release\edp-raw-cli.exe` phải có. Rồi `cargo build --release -p edp-engine --example subject_compare -j 2`.
- [ ] **Bước 4: Chạy 42 ảnh** (nền, khoảng 30 đến 40 phút; ghi đầu ra vào tệp, **không in tên tệp vào báo cáo**; ổ E cần trống ít nhất 3 GB): `Remove-Item -Recurse -Force target\review\g2g\run42 -ErrorAction SilentlyContinue; $dd=(Get-ChildItem spikes\samples -Directory -Filter 'drive-download*').FullName; target\release\edp-auto.exe spikes\samples spikes\samples\highlights $dd --theme neutral-muse --out target\review\g2g\run42 --with-baseline *> target\review\g2g\run42.log` (đúng cách gọi của GĐ2f Task 4 Bước 3). Kỳ vọng: thoát mã 0; dòng cuối của `run42.log` bắt đầu `xong: 42 ảnh, 0 lỗi`. Rồi `spikes\.venv\Scripts\python.exe -X utf8 tools\auto\check_outputs.py target\review\g2g\run42`: kỳ vọng `0 kiểm tra hỏng`.
- [ ] **Bước 5: Recipe có lớp hợp lệ theo schema:** viết **tệp tạm** `target\review\g2g\check_layers.py` bằng Write (không nằm trong dự án) đọc mọi `*.recipe.json` của `target\review\g2g\run42` và kiểm với `docs/specs/recipe.schema.json` bằng `jsonschema` (Draft 2020-12 nếu schema khai báo như vậy), in số Recipe, số Recipe có lớp (`layers` không rỗng), số lớp theo `id`, và số vi phạm; kỳ vọng 0 vi phạm. Ghi số ảnh có lớp (không đặt chỉ tiêu).
- [ ] **Bước 6: Tất định trên 5 ảnh:** chạy lại đúng thư mục `spikes\samples` (quét phẳng: 5 ảnh gốc) vào `target\review\g2g\run5b` với cùng tùy chọn (`--theme neutral-muse --with-baseline --overwrite`), rồi so SHA-256 của mọi tệp đầu ra cùng stem (`.jpg`, `.preview.jpg`, `.baseline.preview.jpg`, `.recipe.json`; **bỏ `.report.json` và `summary.csv` vì có thời gian chạy**) giữa `run5b` và `run42`: kỳ vọng giống từng byte. Ghi lệnh và kết quả.
- [ ] **Bước 7: Bảng so sánh cho chủ dự án (chỉ ghi tệp, không mở ảnh):** giải mã lại 11 ảnh vào `target\review\g2g\in` theo đúng đoạn của GĐ2f Task 3 Bước 4 (`docs/superpowers/plans/2026-11-14-edp-gd2f-exposure-contrast.md`) với danh sách `x07,x30,x13,x28,x32,x08,x01,x22,x04` và sao `nef`, `arw` từ `target\review\e1` (tệp `.f32` và `.json`); chạy `target\release\examples\subject_compare.exe target\review\g2g\in target\review\g2g\cmp nef,x07,x30,x13,x28,x32,x08,x01,x22,x04,arw models\selfie_multiclass_256x256.onnx *> target\review\g2g\compare.log`; thoát 0; rồi `spikes\.venv\Scripts\python.exe -X utf8 tools\themes\compare_sheets.py target\review\g2g\cmp target\review\g2g\sheets nef,x07,x30,x13,x28,x32,x08,x01,x22,x04,arw`; **xóa `.f32` và `.json` của `target\review\g2g\in` sau khi xong**. Đọc từ `compare.log` các dòng `neutral-muse` và ghi vào báo cáo: số ảnh có lớp, `skin_ev`, `skin_temp`, `bg_ev`, `person` của từng ảnh (kỳ vọng của controller: `nef` skin_ev +0,71 và bg −0,30; `x07` không có skin_ev, skin_temp −73,0; `x30` skin_ev +0,48, skin_temp −46,6; `x22` không có lớp vì người 0,0333; `x13` skin_ev +1,50).
- [ ] **Bước 8: Báo cáo.**

### Task 7: toàn workspace, wasm và kết quả

**Giao diện:** Consumes: Task 1 đến 6. Produces: `docs/gd2/GD2g-results.md` và `GD2g.json`.

- [ ] **Bước 1:** `cargo test --workspace -j 2 -- --test-threads=1` (nền; khoảng 30 đến 40 phút; `PATH` phải có `E:\msys64\mingw64\bin`, đã có sau `. E:\tools\edp-env.ps1`), ghi vào tệp. Kỳ vọng: mọi binary `ok`, 0 `FAILED`; ghi **tổng số test** (cộng các dòng `test result: ok. N passed`) và so với 308 của GĐ2f.
- [ ] **Bước 2: wasm:** `$env:CARGO_TARGET_DIR` giữ mặc định của dự án; `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`; ghi kích thước `.wasm` (GĐ2f: 1788272 byte; thay đổi vì engine đổi mã) và xác nhận `edp-mask` không vào gói (`cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String edp-mask` không có dòng nào).
- [ ] **Bước 3: Viết `docs/gd2/GD2g-results.md`** (cấu trúc như `docs/gd2/GD2f-results.md`): bảng tiêu chí (spec mục 7: 1 S-7, 2 không lớp giống từng bit, 3 GPU so CPU, 4 numpy, 5 Recipe hợp lệ, 6 42 ảnh, 7 wasm, 8 trình duyệt "không chạy" (giới hạn 6), 9 chủ dự án duyệt bằng mắt `PENDING_OWNER`, 10 tài liệu `PENDING` đến Task 8); kết quả đo thật của Task 1 đến 6; bảng khai báo giới hạn ở trên; mục "Phát hiện" (x30 có người dù da nhỏ; `person_fraction` bằng diện tích; bản thử với `skin_ev_range` âm hạ da ở ảnh da đã sáng nên đổi thành [0, cao]); mục "Việc chờ chủ dự án" (duyệt 11 bảng `target\review\g2g\sheets`, hướng dẫn `docs/gd2/GD2g-huong-dan-duyet-lop-vung.md`). Không ghi tên tệp RAW.
- [ ] **Bước 4: Viết `docs/gd2/GD2g.json`** (UTF-8 không BOM, Write; mẫu `docs/gd2/GD2f.json`): `c1` đến `c8` theo kết quả, `c9` `PENDING_OWNER`, `c10` `PENDING`, `deviations` (9 điểm trên), `pending_owner: ["c9"]`; kiểm hợp lệ bằng `spikes\.venv\Scripts\python.exe -X utf8 -c "import json;json.load(open('docs/gd2/GD2g.json',encoding='utf-8'))"`.
- [ ] **Bước 5: Kiểm baseline không đổi** (băm `docs/brd/brd.md`, `docs/srs/srs.md`, `docs/diagrams/diagrams.md` so với `*-v0.10.md`: phải giống) và **báo cáo.**

### Cổng duyệt của chủ dự án (controller làm, không phải task)

Controller viết `docs/gd2/GD2g-huong-dan-duyet-lop-vung.md` và mời chủ dự án xem 11 bảng ở `target\review\g2g\sheets` (mỗi bảng 5 hàng chủ đề; trái là GĐ2f, phải là GĐ2g). Task 8 chỉ chạy sau khi có kết quả duyệt; nếu chủ dự án muốn chỉnh giá trị của chủ đề (`skin_target_luma`, `background_ev`, `skin_ev_range`, `skin_wb`) thì controller chỉnh `themes/<id>/theme.json` (tăng `version`), chạy lại Task 6 Bước 7 và Task 4 Bước 2 rồi trình lại.

### Task 8 (chạy sau khi chủ dự án duyệt): đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 7 và kết quả duyệt do controller cho trong brief. Produces: tài liệu cập nhật. Không đổi mã.

- [ ] **Bước 1:** Cập nhật `docs/gd2/GD2g-results.md` và `GD2g.json`: tiêu chí 9 theo kết quả duyệt trong brief; tiêu chí 10 `PASS` sau các bước dưới; sửa dòng tổng và trạng thái; thay "Việc chờ chủ dự án" bằng "Việc còn mở sau GĐ2g" (theo spec mục 8: giao diện cọ và tinh chỉnh biên (FR-019), các thanh còn lại của `layerAdjust`, nén vùng sáng mềm cho `x04`, tham số chuẩn hóa theo chủ đề, sửa tint cho da, phân biệt từng người, đo công bằng theo tông da, nền máy chủ, giao diện, xuất `.cube` và DNG); `pending_owner` thành `[]`.
- [ ] **Bước 2: `docs/specs/recipe-theme.md`** (đọc tệp trước): (a) ở mục 2, câu "Lớp cục bộ áp **sau** các điều chỉnh toàn cục, trộn bằng `opacity × mask`." thành đoạn nói rõ: từ GĐ2g lớp vùng **exposure và temp** áp **ngay sau cân bằng trắng và phơi sáng toàn cục, trước vùng tông** (tuyến tính, tuần tự theo thứ tự mảng; vì phép tuyến tính sau LUT là sai; spec GĐ2g mục 3.3 và D2), trộn bằng `opacity × mặt nạ lấy mẫu song tuyến tính`; và sửa dòng 8 của bảng thứ tự cho khớp; (b) thêm đoạn `Cập nhật GĐ2g (docs/gd2/GD2g-results.md):` với các gạch đầu dòng: `Recipe.layers` đã cài trong `edp-core` (kiểm khoảng, kẹp, tối đa 16 lớp, không xuất khi rỗng); engine chỉ hỗ trợ `adjust.exposure` và `adjust.temp` (thanh khác báo `LAYER_ADJUST_UNSUPPORTED`; `feather` và `expand` ≠ 0 báo `LAYER_MASK_OPTION_UNSUPPORTED`; `invert` được hỗ trợ); khóa mặt nạ `skin`, `background`, `person` (cho `subject`), hoặc `ref`; thiếu mặt nạ báo `LAYER_MASK_MISSING: <id>`; `temp` ±100 = ±60 mired (0,6 mired mỗi đơn vị), dương là ấm; mục `subject` của Theme (xem `themes.md`); `ThemeResult.masks` và `ThemeResult.subject`; mặt nạ là dữ liệu của nơi gọi (engine không tự sinh). Không sửa các bảng khác.
- [ ] **Bước 3: `docs/specs/themes.md`** (đọc tệp trước): thêm ngay sau đoạn `Cập nhật 2026-11-14 theo GĐ2f` một đoạn `Cập nhật 2026-11-14 theo GĐ2g (docs/gd2/GD2g-results.md):` ghi: cả 5 chủ đề thêm mục `subject` (giá trị đọc **từ tệp `themes/<id>/theme.json` hiện tại**, bảng 5 hàng: `min_person_fraction`, `skin_target_luma`, `skin_ev_range`, `background_ev`, `skin_wb`) và `version` lên 3; cách tính (lớp `auto-skin`: `exposure = clamp(log2(skin_target_luma ÷ skin_luma), thấp, cao)`, bỏ nếu |EV| dưới 0,05; `skin_only` giữ `as_shot` toàn ảnh và sửa nhiệt độ lớp da; lớp `auto-background`: `background_ev`); nguồn chính là `theme.json`; các giá trị là đề xuất của trợ lý, chủ dự án đã xem bảng so sánh (ghi kết quả duyệt trong brief). Không sửa khối JSON cũ.
- [ ] **Bước 4: `docs/ml/mask-ai.md`** (đọc tệp trước): thêm đoạn `Cập nhật GĐ2g:` (đầu ra model là logit; mặt nạ mềm qua softmax: da = p2 + p3, người = 1 − p0; `edp-mask::estimate_masks`; `person_fraction` bằng diện tích ≥ 0,5; số S-7 chính: IoU 0,83 và 0,97, `x30`).
- [ ] **Bước 5:** Kiểm baseline không đổi và **báo cáo.**
