# GĐ2f — Phơi sáng cho ảnh tương phản cao và ngược sáng: kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử và kiểm chứng ở thư mục thử `E:\tools\probe\gd2f`; **chép đúng từng ký tự**, controller so từng byte với bản đã kiểm chứng sau mỗi task.

**Mục tiêu:** đưa biến thể **E** (chủ dự án đã xem và khen) vào hệ thống cho cả 5 chủ đề: mặc định chuẩn hóa mới (`max_abs_ev` 2,0, `clip_limit` 0,15) và ba luật tông (`lift-deep-shadows`, `tame-bright-areas`, `tame-clipping`) trong `themes/<id>/theme.json` (`version` 2); công cụ so sánh cũ và mới để chủ dự án duyệt.

**Kiến trúc:** `edp-analyze::NormalizeParams::default()` đổi giá trị (thuật toán `analyze` không đổi); năm `theme.json` thêm luật (DSL `when/then` của GĐ2b, không đổi mã `edp-theme` ngoài test); ví dụ mới `exposure_compare` (ở `edp-engine/examples`) và các script Python so sánh; không đổi engine, shader, xuất file, giải mã.

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`; Python (venv `spikes\.venv`: numpy, Pillow, jsonschema).

**Spec:** `docs/superpowers/specs/2026-11-14-edp-gd2f-exposure-contrast-design.md` (đã duyệt 2026-11-14). Đọc mục 1 đến 7; mục 8 là việc để sau, **không làm**.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF.
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn. Python: `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"` và `spikes\.venv\Scripts\python.exe -X utf8`.
- Chạy từ thư mục `E:\Project\EDP`. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`. **Không cắt đầu ra bằng `Select-Object -First N` khi chạy chương trình dài** (làm tiến trình dừng sớm); ghi đầu ra vào tệp rồi đọc.
- **Build lâu**: lần đầu mỗi cấu hình khoảng 8 đến 15 phút: chạy lệnh nền (`run_in_background`) và đợi thông báo hoàn tất; không chạy lại lệnh khi chưa thấy nó kết thúc.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu và ảnh sinh ra có thể chứa người; chỉ chạy script và đọc số. Bạn không mở các tệp PNG, JPEG, TIFF, `.f32`. **Tên tệp RAW của ảnh bổ sung có thể chứa tên người: không ghi tên tệp RAW vào báo cáo hay tài liệu; chỉ dùng mã `xNN` (ánh xạ ở `target\review\g2d\ext\mapping.csv`) hoặc `nef`, `arw`, `cr2`, `cr3`, `r6`** (spec GĐ2d D7).
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là của controller.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, mọi crate ngoài `edp-analyze`, `edp-theme` (test) và `edp-engine/examples/exposure_compare.rs`, `docs/superpowers/specs/*`, `docs/specs/*` (Task 6 do controller giao riêng), và mọi tệp ngoài danh sách "Cấu trúc tệp" của task đang làm. `Cargo.lock` do cargo tự cập nhật.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test. Nếu một test khác (ngoài danh sách plan) hỏng vì giá trị mặc định mới, **dừng và báo** kèm tên test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Trạng thái có sẵn (controller đã làm trước khi viết plan, 2026-11-14)

- GĐ2e đã đóng. Có sẵn: `target\review\e1` (`nef/arw/cr2/cr3/r6/white .f32`, `.json`, `reference.json`), `target\review\g2d\ext\mapping.csv`, `target\review\g2e\run42` (lần chạy 42 ảnh của GĐ2e, dùng làm "cũ"), `target\release\edp-raw-cli.exe`, GPU NVIDIA qua Vulkan. Thiếu thì dừng và báo.
- Controller đã chạy thử toàn bộ chuỗi ở thư mục thử `E:\tools\probe\gd2f`: `edp-analyze` lib 21 và `real_samples` đạt với bộ tham số thứ tư; `edp-theme` 20 test; `exposure_compare` trên 12 ảnh; `theme_review` và `check_recipes.py` 0 hỏng; `edp-auto` chạy 42 ảnh (42 / 42 `ok`, `check_outputs.py` 0 hỏng).

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 5 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | **Thay đổi toàn cục và thay quyết định đã chốt ở GĐ2a** (`max_abs_ev` 4,0 và `clip_limit` 0,05, chủ dự án chốt trên 5 ảnh): 25 trên 42 ảnh đổi EV hơn 0,25 ở lần chạy thử | spec mục 6 điểm 1 | ảnh đã quen kết quả cũ đổi EV |
| 2 | Ngưỡng và mức cộng của ba luật tông suy từ 4 ảnh lỗi (nguy cơ khớp quá mức); 4 ảnh đối chiếu chỉ kiểm hồi quy sơ bộ | spec mục 6 điểm 2 | chủ dự án duyệt trên 12 ảnh |
| 3 | Chỉ `neutral-muse` đã được chủ dự án xem với biến thể E; bốn chủ đề còn lại chưa xem (đặc biệt `elegant` cố ý hạ bóng và tương phản cao; `studio-pro` nền trắng) | spec mục 6 điểm 3 | duyệt bằng mắt (tiêu chí 7) |
| 4 | **Cho chạm trần 15% là rủi ro lớn nhất**: ở lần chạy thử `x28`, `x32`, `x07` sáng hơn nhiều (độ sáng trung bình mới 0,5 đến 0,58, p95 đến 4,19) và 14 ảnh chạm giới hạn nâng 2 EV; chủ dự án chưa xem các ảnh này | spec mục 6 điểm 4 | 12 ảnh so sánh gồm cả các ảnh đó |
| 5 | Ảnh cần nâng hơn +2 EV (như `x22`, `x30`) chỉ được nâng +2 nên tối hơn mức trung vị 0,18 | spec mục 6 điểm 5 | chủ dự án thấy tốt ở biến thể E |
| 6 | Chưa kiểm trên ảnh nền trắng RAW thật; chưa đo ngoài bộ 42 ảnh | spec mục 6 điểm 6 | |
| 7 | Không có đáp án đúng về thẩm mỹ; mọi tham số là đề xuất; chỉ chủ dự án xem ảnh | spec mục 6 điểm 7 | |
| 8 | `studio-pro` không thêm `tame-clipping` (đã có `protect-highlights` giống hệt, spec D4); `elegant` nhận cả `lift-deep-shadows` dù cố ý hạ bóng (spec D5) | spec mục 5 | chủ dự án xem và nêu chỗ chỉnh |

## Cấu trúc tệp

| Tệp | Việc | Task |
|---|---|---|
| `crates/edp-analyze/src/lib.rs`, `tests/real_samples.rs`, `tools/analyze/exposure_reference.py` (sửa) | mặc định mới, bộ tham số thứ tư | 1 |
| `themes/{neutral-muse,elegant,dreamy-muse,warm-film,studio-pro}/theme.json`, `crates/edp-theme/src/tests.rs` (sửa) | luật tông, `version` 2, test | 2 |
| `crates/edp-engine/examples/exposure_compare.rs`, `tools/themes/compare_sheets.py` (mới) | so sánh cũ và mới, bảng ghép; chạy 12 ảnh | 3 |
| `tools/auto/compare_runs.py` (mới) | chạy 42 ảnh bằng `edp-auto`, so EV cũ và mới | 4 |
| `docs/gd2/GD2f-results.md`, `GD2f.json` (mới) | kết quả | 5 |
| `docs/specs/themes.md`, `recipe-theme.md`, `color-pipeline.md` (cập nhật) | tài liệu | 6 |


---

### Task 1: `edp-analyze`: mặc định mới và bộ tham số thứ tư ở kiểm numpy

**Giao diện:** Produces: `NormalizeParams::default()` = `{ mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.15 }`; `real_samples` và `exposure_reference.py` thêm bộ `l15_ev2` (`clip_limit` 0,15, `max_abs_ev` 2,0). Thuật toán `analyze` không đổi.

- [ ] **Bước 1: Sửa `crates/edp-analyze/src/lib.rs`:**

**Sửa `crates/edp-analyze/src/lib.rs`** bằng 3 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
const WB_CAP_MIRED: f64 = 60.0;
const WB_CAP_TINT: f64 = 40.0;

/// Tham số chuẩn hóa. Giá trị mặc định do chủ dự án chốt bằng mắt ở gói ảnh duyệt GĐ2a (2026-11-12).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NormalizeParams {
    /// Độ sáng (luma tuyến tính) trung vị mục tiêu, hợp lệ trong (0, 1].
````

`new_string`:

````rust
const WB_CAP_MIRED: f64 = 60.0;
const WB_CAP_TINT: f64 = 40.0;

/// Tham số chuẩn hóa. Mặc định do chủ dự án chốt bằng mắt: GĐ2a (2026-11-12) `max_abs_ev` 4,0 và `clip_limit` 0,05; GĐ2f (2026-11-14) đổi thành 2,0 và 0,15 sau khi xem biến thể E
/// trên ảnh tương phản cao và ngược sáng (spec GĐ2f mục 3.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NormalizeParams {
    /// Độ sáng (luma tuyến tính) trung vị mục tiêu, hợp lệ trong (0, 1].
````

Edit 2, `old_string`:

````rust

impl Default for NormalizeParams {
    fn default() -> Self {
        Self { mid_gray_luma: 0.18, max_abs_ev: 4.0, clip_limit: 0.05 }
    }
}

````

`new_string`:

````rust

impl Default for NormalizeParams {
    fn default() -> Self {
        Self { mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.15 }
    }
}

````

Edit 3, `old_string`:

````rust

    #[test]
    fn defaults_are_the_values_chosen_by_the_owner() {
        assert_eq!(NormalizeParams::default(), NormalizeParams { mid_gray_luma: 0.18, max_abs_ev: 4.0, clip_limit: 0.05 });
    }
}

````

`new_string`:

````rust

    #[test]
    fn defaults_are_the_values_chosen_by_the_owner() {
        assert_eq!(NormalizeParams::default(), NormalizeParams { mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.15 });
    }
}

````

- [ ] **Bước 2: Sửa `crates/edp-analyze/tests/real_samples.rs`:**

**Sửa `crates/edp-analyze/tests/real_samples.rs`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
use std::time::Instant;

const NAMES: [&str; 6] = ["nef", "arw", "cr2", "cr3", "r6", "white"];
/// (khóa trong reference.json, clip_limit, max_abs_ev): ba bộ tham số của gói ảnh duyệt.
const SETS: [(&str, f64, f64); 3] = [("l2_ev2", 0.02, 2.0), ("l5_ev2", 0.05, 2.0), ("l5_ev4", 0.05, 4.0)];

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(path.with_extension("json")).unwrap_or_else(|e| panic!("thiếu .json cùng tên với {}: {e}", path.display()))).unwrap();
````

`new_string`:

````rust
use std::time::Instant;

const NAMES: [&str; 6] = ["nef", "arw", "cr2", "cr3", "r6", "white"];
/// (khóa trong reference.json, clip_limit, max_abs_ev): ba bộ tham số của gói ảnh duyệt GĐ2a và bộ mặc định mới của GĐ2f.
const SETS: [(&str, f64, f64); 4] = [("l2_ev2", 0.02, 2.0), ("l5_ev2", 0.05, 2.0), ("l5_ev4", 0.05, 4.0), ("l15_ev2", 0.15, 2.0)];

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(path.with_extension("json")).unwrap_or_else(|e| panic!("thiếu .json cùng tên với {}: {e}", path.display()))).unwrap();
````

- [ ] **Bước 3: Sửa `tools/analyze/exposure_reference.py`:**

**Sửa `tools/analyze/exposure_reference.py`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````python

LUMA = np.array([0.2627, 0.6780, 0.0593])
NAMES = ["nef", "arw", "cr2", "cr3", "r6", "white"]
SETS = {"l2_ev2": (0.02, 2.0), "l5_ev2": (0.05, 2.0), "l5_ev4": (0.05, 4.0)}
MID = 0.18


````

`new_string`:

````python

LUMA = np.array([0.2627, 0.6780, 0.0593])
NAMES = ["nef", "arw", "cr2", "cr3", "r6", "white"]
SETS = {"l2_ev2": (0.02, 2.0), "l5_ev2": (0.05, 2.0), "l5_ev4": (0.05, 4.0), "l15_ev2": (0.15, 2.0)}  # l15_ev2: mặc định mới của GĐ2f
MID = 0.18


````

- [ ] **Bước 4: Test đơn vị.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo test -p edp-analyze --lib -j 2 -- --test-threads=1`. Kỳ vọng `ok. 21 passed; 0 failed` (số test không đổi; test `default` của `NormalizeParams` đã đổi giá trị mong đợi).

- [ ] **Bước 5: Tham chiếu numpy.** `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\analyze\exposure_reference.py target\review\e1`. Kỳ vọng 6 dòng số rồi `đã ghi ...\reference.json` (tệp được ghi đè và có thêm khóa `l15_ev2`; các khóa cũ không đổi). Ghi đầu ra.

- [ ] **Bước 6: So Rust với numpy ở mọi bộ tham số (gồm bộ mới).** `$env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test --release -p edp-analyze --test real_samples -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng `ok. 1 passed; 0 failed`; dòng `l15_ev2` của từng ảnh (EV Rust, numpy): `nef` +2.0000 (+2.0000), `arw` +2.0000 (+2.0000), `cr2` +0.2687 (+0.2756), `cr3` +0.3462 (+0.3526), `r6` -0.7004 (-0.6970), `white` +0.0000 (+0.0000) (số của controller; ghi **số thật**).

- [ ] **Bước 7: Hồi quy.** `cargo test -p edp-analyze --test wb_estimate --release -j 2 -- --test-threads=1` (kỳ vọng `ok. 11 passed`).

- [ ] **Bước 8: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường. Controller sẽ so từng byte với bản đã kiểm chứng.


---

### Task 2: luật tông của 5 chủ đề (`version` 2) và test

**Giao diện:** Consumes: không. Produces: mỗi `themes/<id>/theme.json` có `version` 2 và thêm luật `lift-deep-shadows` (`luma_p05 < 0,01` thì cộng `tone.shadows` 25), `tame-bright-areas` (`luma_p95 > 0,85` thì cộng `tone.highlights` −25) và `tame-clipping` (`clipped_highlights > 0,02` thì cộng `tone.highlights` −15; **không thêm cho `studio-pro`**, đã có `protect-highlights` giống hệt) vào cuối `rules`. Các `theme.json` được nhúng vào chương trình lúc build (`builtin_themes`).

- [ ] **Bước 1: Sửa `themes/neutral-muse/theme.json`:**

**Sửa `themes/neutral-muse/theme.json`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````json
{
  "id": "neutral-muse",
  "version": 1,
  "name": { "en": "Neutral Muse", "vi": "Thơ neutral" },
  "base_recipe": {
    "version": 1,
````

`new_string`:

````json
{
  "id": "neutral-muse",
  "version": 2,
  "name": { "en": "Neutral Muse", "vi": "Thơ neutral" },
  "base_recipe": {
    "version": 1,
````

Edit 2, `old_string`:

````json
  "normalize": { "exposure": "auto", "exposure_offset": 0.2, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -10, "max": 5 } } },
    { "id": "already-warm", "when": { "metric": "mean_hue_warmth", "op": ">", "value": 0.6 }, "then": { "set": { "path": "color.grade.highlights.sat", "value": 0 } } }
  ]
}

````

`new_string`:

````json
  "normalize": { "exposure": "auto", "exposure_offset": 0.2, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -10, "max": 5 } } },
    { "id": "already-warm", "when": { "metric": "mean_hue_warmth", "op": ">", "value": 0.6 }, "then": { "set": { "path": "color.grade.highlights.sat", "value": 0 } } },
    { "id": "lift-deep-shadows", "when": { "metric": "luma_p05", "op": "<", "value": 0.01 }, "then": { "add": { "path": "tone.shadows", "value": 25 } } },
    { "id": "tame-bright-areas", "when": { "metric": "luma_p95", "op": ">", "value": 0.85 }, "then": { "add": { "path": "tone.highlights", "value": -25 } } },
    { "id": "tame-clipping", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.02 }, "then": { "add": { "path": "tone.highlights", "value": -15 } } }
  ]
}

````

- [ ] **Bước 2: Sửa `themes/elegant/theme.json`:**

**Sửa `themes/elegant/theme.json`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````json
{
  "id": "elegant",
  "version": 1,
  "name": { "en": "Elegant", "vi": "Thanh lịch" },
  "base_recipe": {
    "version": 1,
````

`new_string`:

````json
{
  "id": "elegant",
  "version": 2,
  "name": { "en": "Elegant", "vi": "Thanh lịch" },
  "base_recipe": {
    "version": 1,
````

Edit 2, `old_string`:

````json
  "normalize": { "exposure": "auto", "exposure_offset": -0.1, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "recover-crushed-shadows", "when": { "metric": "clipped_shadows", "op": ">", "value": 0.05 }, "then": { "add": { "path": "tone.blacks", "value": 8 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -15, "max": 5 } } }
  ]
}

````

`new_string`:

````json
  "normalize": { "exposure": "auto", "exposure_offset": -0.1, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "recover-crushed-shadows", "when": { "metric": "clipped_shadows", "op": ">", "value": 0.05 }, "then": { "add": { "path": "tone.blacks", "value": 8 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -15, "max": 5 } } },
    { "id": "lift-deep-shadows", "when": { "metric": "luma_p05", "op": "<", "value": 0.01 }, "then": { "add": { "path": "tone.shadows", "value": 25 } } },
    { "id": "tame-bright-areas", "when": { "metric": "luma_p95", "op": ">", "value": 0.85 }, "then": { "add": { "path": "tone.highlights", "value": -25 } } },
    { "id": "tame-clipping", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.02 }, "then": { "add": { "path": "tone.highlights", "value": -15 } } }
  ]
}

````

- [ ] **Bước 3: Sửa `themes/dreamy-muse/theme.json`:**

**Sửa `themes/dreamy-muse/theme.json`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````json
{
  "id": "dreamy-muse",
  "version": 1,
  "name": { "en": "Dreamy Muse", "vi": "Thơ mộng" },
  "base_recipe": {
    "version": 1,
````

`new_string`:

````json
{
  "id": "dreamy-muse",
  "version": 2,
  "name": { "en": "Dreamy Muse", "vi": "Thơ mộng" },
  "base_recipe": {
    "version": 1,
````

Edit 2, `old_string`:

````json
  "rules": [
    { "id": "dont-lift-blacks-on-bright", "when": { "metric": "mean_luma", "op": ">", "value": 0.55 }, "then": { "set": { "path": "tone.blacks", "value": 4 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -12, "max": 6 } } },
    { "id": "protect-highlights", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.03 }, "then": { "add": { "path": "tone.whites", "value": -10 } } }
  ]
}

````

`new_string`:

````json
  "rules": [
    { "id": "dont-lift-blacks-on-bright", "when": { "metric": "mean_luma", "op": ">", "value": 0.55 }, "then": { "set": { "path": "tone.blacks", "value": 4 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -12, "max": 6 } } },
    { "id": "protect-highlights", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.03 }, "then": { "add": { "path": "tone.whites", "value": -10 } } },
    { "id": "lift-deep-shadows", "when": { "metric": "luma_p05", "op": "<", "value": 0.01 }, "then": { "add": { "path": "tone.shadows", "value": 25 } } },
    { "id": "tame-bright-areas", "when": { "metric": "luma_p95", "op": ">", "value": 0.85 }, "then": { "add": { "path": "tone.highlights", "value": -25 } } },
    { "id": "tame-clipping", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.02 }, "then": { "add": { "path": "tone.highlights", "value": -15 } } }
  ]
}

````

- [ ] **Bước 4: Sửa `themes/warm-film/theme.json`:**

**Sửa `themes/warm-film/theme.json`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````json
{
  "id": "warm-film",
  "version": 1,
  "name": { "en": "Warm Film", "vi": "Phim ấm" },
  "base_recipe": {
    "version": 1,
````

`new_string`:

````json
{
  "id": "warm-film",
  "version": 2,
  "name": { "en": "Warm Film", "vi": "Phim ấm" },
  "base_recipe": {
    "version": 1,
````

Edit 2, `old_string`:

````json
  "normalize": { "exposure": "auto", "exposure_offset": 0.0, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "already-warm", "when": { "metric": "mean_hue_warmth", "op": ">", "value": 0.6 }, "then": { "scale": { "path": "color.grade.highlights.sat", "factor": 0.6 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -10, "max": 6 } } }
  ]
}

````

`new_string`:

````json
  "normalize": { "exposure": "auto", "exposure_offset": 0.0, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "already-warm", "when": { "metric": "mean_hue_warmth", "op": ">", "value": 0.6 }, "then": { "scale": { "path": "color.grade.highlights.sat", "factor": 0.6 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -10, "max": 6 } } },
    { "id": "lift-deep-shadows", "when": { "metric": "luma_p05", "op": "<", "value": 0.01 }, "then": { "add": { "path": "tone.shadows", "value": 25 } } },
    { "id": "tame-bright-areas", "when": { "metric": "luma_p95", "op": ">", "value": 0.85 }, "then": { "add": { "path": "tone.highlights", "value": -25 } } },
    { "id": "tame-clipping", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.02 }, "then": { "add": { "path": "tone.highlights", "value": -15 } } }
  ]
}

````

- [ ] **Bước 5: Sửa `themes/studio-pro/theme.json`:**

**Sửa `themes/studio-pro/theme.json`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````json
{
  "id": "studio-pro",
  "version": 1,
  "name": { "en": "Studio Professional", "vi": "Chuyên nghiệp studio" },
  "base_recipe": {
    "version": 1,
````

`new_string`:

````json
{
  "id": "studio-pro",
  "version": 2,
  "name": { "en": "Studio Professional", "vi": "Chuyên nghiệp studio" },
  "base_recipe": {
    "version": 1,
````

Edit 2, `old_string`:

````json
  "normalize": { "exposure": "auto", "exposure_offset": 0.1, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "protect-highlights", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.02 }, "then": { "add": { "path": "tone.highlights", "value": -15 } } },
    { "id": "low-saturation-no-boost", "when": { "metric": "mean_saturation", "op": "<", "value": 0.02 }, "then": { "set": { "path": "color.vibrance", "value": 0 } } }
  ]
}

````

`new_string`:

````json
  "normalize": { "exposure": "auto", "exposure_offset": 0.1, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "protect-highlights", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.02 }, "then": { "add": { "path": "tone.highlights", "value": -15 } } },
    { "id": "low-saturation-no-boost", "when": { "metric": "mean_saturation", "op": "<", "value": 0.02 }, "then": { "set": { "path": "color.vibrance", "value": 0 } } },
    { "id": "lift-deep-shadows", "when": { "metric": "luma_p05", "op": "<", "value": 0.01 }, "then": { "add": { "path": "tone.shadows", "value": 25 } } },
    { "id": "tame-bright-areas", "when": { "metric": "luma_p95", "op": ">", "value": 0.85 }, "then": { "add": { "path": "tone.highlights", "value": -25 } } }
  ]
}

````

- [ ] **Bước 6: Sửa `crates/edp-theme/src/tests.rs`** (đổi `version` mong đợi 1 thành 2 ở `builtin_themes_load_in_order` và thêm hai test luật tông):

**Sửa `crates/edp-theme/src/tests.rs`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
    let t = builtin_themes().unwrap();
    let ids: Vec<&str> = t.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["studio-pro", "dreamy-muse", "neutral-muse", "elegant", "warm-film"]);
    assert!(t.iter().all(|x| x.version == 1 && !x.name.vi.is_empty() && !x.name.en.is_empty() && !x.rules.is_empty()));
    assert_eq!(t[1].name.vi, "Thơ mộng");
}

````

`new_string`:

````rust
    let t = builtin_themes().unwrap();
    let ids: Vec<&str> = t.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["studio-pro", "dreamy-muse", "neutral-muse", "elegant", "warm-film"]);
    assert!(t.iter().all(|x| x.version == 2 && !x.name.vi.is_empty() && !x.name.en.is_empty() && !x.rules.is_empty()));
    assert_eq!(t[1].name.vi, "Thơ mộng");
}

````

Edit 2, `old_string`:

````rust
        }
    }
}

````

`new_string`:

````rust
        }
    }
}

/// Số liệu giả cho luật tông (GĐ2f): chỉ đổi `luma_p05`, `luma_p95`, `clipped_highlights`; các số khác không kích hoạt luật nào khác đáng kể.
fn tone_analysis(p05: f64, p95: f64, clipped: f64) -> Analysis {
    let mut a = analysis();
    a.luma_p05 = p05;
    a.luma_p95 = p95;
    a.clipped_highlights = clipped;
    a.clipped_shadows = 0.0;
    a.mean_luma = 0.3;
    a
}

fn status_of(r: &ThemeResult, id: &str) -> Option<RuleStatus> {
    r.rules.iter().find(|o| o.id == id).map(|o| o.status.clone())
}

#[test]
fn tone_rules_apply_to_all_five_themes_on_a_high_contrast_analysis() {
    for t in builtin_themes().unwrap() {
        let r = apply_theme(&t, &tone_analysis(0.005, 0.9, 0.05)).unwrap();
        assert_eq!(status_of(&r, "lift-deep-shadows"), Some(RuleStatus::Applied), "{}", t.id);
        assert_eq!(status_of(&r, "tame-bright-areas"), Some(RuleStatus::Applied), "{}", t.id);
        // studio-pro đã có `protect-highlights` giống hệt `tame-clipping` nên không thêm luật thứ hai (spec GĐ2f D4)
        let clip_rule = if t.id == "studio-pro" { "protect-highlights" } else { "tame-clipping" };
        assert_eq!(status_of(&r, clip_rule), Some(RuleStatus::Applied), "{}", t.id);
        assert_eq!(status_of(&r, "tame-clipping").is_some(), t.id != "studio-pro", "{}", t.id);
        assert_eq!(r.recipe.tone.shadows, t.base_recipe.tone.shadows + 25.0, "{}", t.id);
        assert_eq!(r.recipe.tone.highlights, t.base_recipe.tone.highlights - 40.0, "{}", t.id);
    }
}

#[test]
fn tone_rules_stay_quiet_on_a_balanced_or_boundary_analysis_and_every_theme_is_version_2() {
    for t in builtin_themes().unwrap() {
        assert_eq!(t.version, 2, "{}", t.id);
        // ảnh cân bằng, và ảnh đúng trên biên (điều kiện là bất đẳng thức chặt)
        for a in [tone_analysis(0.05, 0.6, 0.0), tone_analysis(0.01, 0.85, 0.02)] {
            let r = apply_theme(&t, &a).unwrap();
            for id in ["lift-deep-shadows", "tame-bright-areas", "tame-clipping", "protect-highlights"] {
                if let Some(s) = status_of(&r, id) {
                    assert_eq!(s, RuleStatus::NotMatched, "{}/{id}", t.id);
                }
            }
            assert_eq!(r.recipe.tone.shadows, t.base_recipe.tone.shadows, "{}", t.id);
            assert_eq!(r.recipe.tone.highlights, t.base_recipe.tone.highlights, "{}", t.id);
        }
    }
}

````

- [ ] **Bước 7: Test.** `cargo test -p edp-theme -j 2 -- --test-threads=1` (có thể build lại vài phút). Kỳ vọng `ok. 20 passed; 0 failed` (18 cũ cộng 2 mới: `tone_rules_apply_to_all_five_themes_on_a_high_contrast_analysis`, `tone_rules_stay_quiet_on_a_balanced_or_boundary_analysis_and_every_theme_is_version_2`), không `warning`. Rồi `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2` và `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`).

- [ ] **Bước 8: Báo cáo** (như Task 1 Bước 8).


---

### Task 3: `exposure_compare`, bảng so sánh cũ và mới (12 ảnh) và kiểm 30 Recipe

**Giao diện:** Consumes: Task 1, 2. Produces: ví dụ `exposure_compare <thư mục .f32> <thư mục đích> <tên1,tên2,...> [--long-edge N]` (với mỗi ảnh và mỗi chủ đề: `<tên>_<chủ đề>_cu.jpg` và `_moi.jpg`; in một dòng số mỗi bản) và `tools/themes/compare_sheets.py <thư mục do exposure_compare ghi> <thư mục đích> <tên1,tên2,...>` (mỗi ảnh một `<tên>_so_sanh.jpg`: mỗi hàng một chủ đề, trái cũ, phải mới).

- [ ] **Bước 1: Tạo `crates/edp-engine/examples/exposure_compare.rs`:**

**Tạo `crates/edp-engine/examples/exposure_compare.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Công cụ so sánh phơi sáng cũ và mới (spec GĐ2f mục 3.3): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → với MỖI chủ đề có sẵn, tính bản CŨ (`NormalizeParams` GĐ2a:
//! `max_abs_ev` 4,0 và `clip_limit` 0,05; chủ đề bỏ ba luật tông của GĐ2f) và bản MỚI (mặc định hiện tại, chủ đề như trong `themes/`) → thu nhỏ trong không gian tuyến tính
//! (`edp_export::resize_linear`) → render GPU (đích sRGB) → JPEG. Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example exposure_compare -- <thư mục có <tên>.f32 và <tên>.json> <thư mục đích> <tên1,tên2,...> [--long-edge 1000]
//! Ghi `<thư mục đích>/<tên>_<chủ đề>_cu.jpg` và `_moi.jpg`, và in một dòng số cho mỗi cặp: EV, ràng buộc, tỷ lệ chạm trần, độ sáng trung bình, p05, p95, tông cuối.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_theme::{apply_theme, builtin_themes, Theme};
use std::path::Path;

/// Các luật tông thêm ở GĐ2f (bản cũ không có).
const NEW_RULE_IDS: [&str; 3] = ["lift-deep-shadows", "tame-bright-areas", "tame-clipping"];

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("dùng: exposure_compare <thư mục .f32> <thư mục đích> <tên1,tên2,...> [--long-edge N]");
        std::process::exit(64);
    }
    let (dir, out) = (Path::new(&args[0]), Path::new(&args[1]));
    let names: Vec<&str> = args[2].split(',').collect();
    let mut long_edge = 1000u32;
    if let Some(i) = args.iter().position(|a| a == "--long-edge") {
        long_edge = args[i + 1].parse().expect("--long-edge phải là số");
    }
    std::fs::create_dir_all(out).unwrap();
    let themes = builtin_themes().expect("đọc 5 chủ đề có sẵn");
    let old_params = |t: &Theme| NormalizeParams { mid_gray_luma: t.normalize.targets.mid_gray_luma, max_abs_ev: 4.0, clip_limit: 0.05 };
    let new_params = |t: &Theme| NormalizeParams { mid_gray_luma: t.normalize.targets.mid_gray_luma, ..NormalizeParams::default() };
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    for name in names {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let long = img.width.max(img.height);
        let n = long_edge.min(long);
        let small = resize_linear(&img, n).expect("resize");
        let scale = n as f64 / long as f64;
        println!("{name}: {}x{}", img.width, img.height);
        for t in &themes {
            let mut old_theme = t.clone();
            old_theme.rules.retain(|r| !NEW_RULE_IDS.contains(&r.id.as_str()));
            for (tag, theme, params) in [("cu", &old_theme, old_params(t)), ("moi", t, new_params(t))] {
                let an = analyze(&img, &params).expect("analyze");
                let res = apply_theme(theme, &an).expect("apply_theme");
                let rendered = pollster::block_on(r.render_with(&res.recipe, None, &small, RenderOpts { scale, output: OutputSpace::Srgb })).expect("render");
                let jpg = export(&rendered, &ExportMeta::default(), &ExportOptions { format: Format::Jpeg { quality: 90, chroma: Chroma::C444, progressive: false }, color_space: ColorSpace::Srgb }).expect("xuất JPEG");
                std::fs::write(out.join(format!("{name}_{}_{tag}.jpg", t.id)), jpg).unwrap();
                println!(
                    "  {} {tag}: EV {:+.2} ({:?}), chạm trần {:.4}, mean_luma {:.3}, p05 {:.4}, p95 {:.3}; tone.shadows {:+.0}, highlights {:+.0}",
                    t.id, an.exposure_ev, an.limited_by, an.clipped_highlights, an.mean_luma, an.luma_p05, an.luma_p95, res.recipe.tone.shadows, res.recipe.tone.highlights
                );
            }
        }
    }
}
````

- [ ] **Bước 2: Tạo `tools/themes/compare_sheets.py`:**

**Tạo `tools/themes/compare_sheets.py`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````python
"""Bảng ghép so sánh phơi sáng cũ và mới (spec GĐ2f mục 3.3). Ghép các ảnh do `exposure_compare` sinh: mỗi ảnh một tệp `<tên>_so_sanh.jpg`, mỗi hàng một chủ đề,
hai ô: trái là CŨ (GĐ2a và luật cũ), phải là MỚI (mặc định GĐ2f và luật tông). Ảnh có thể chứa người: công cụ này không hiển thị gì, chỉ ghi tệp.

Dùng: py -X utf8 tools/themes/compare_sheets.py <thư mục do exposure_compare ghi> <thư mục đích> <tên1,tên2,...>"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

THEMES = ["studio-pro", "dreamy-muse", "neutral-muse", "elegant", "warm-film"]
ROW_H = 420


def main(d, dest, names):
    d, dest = Path(d), Path(dest)
    dest.mkdir(parents=True, exist_ok=True)
    for n in names:
        rows = []
        for t in THEMES:
            a, b = (Image.open(d / f"{n}_{t}_{k}.jpg").convert("RGB") for k in ("cu", "moi"))
            a, b = (im.resize((round(im.width * ROW_H / im.height), ROW_H)) for im in (a, b))
            row = Image.new("RGB", (a.width + b.width + 8, ROW_H), (30, 30, 30))
            row.paste(a, (0, 0))
            row.paste(b, (a.width + 8, 0))
            dr = ImageDraw.Draw(row)
            for x, label in ((4, f"{t} CU"), (a.width + 12, f"{t} MOI")):
                dr.rectangle((x - 2, 2, x + 150, 16), fill=(0, 0, 0))
                dr.text((x, 4), label, fill=(255, 255, 255))
            rows.append(row)
        sheet = Image.new("RGB", (max(r.width for r in rows), sum(r.height for r in rows) + 6 * (len(rows) - 1)), (30, 30, 30))
        y = 0
        for r in rows:
            sheet.paste(r, (0, y))
            y += r.height + 6
        sheet.save(dest / f"{n}_so_sanh.jpg", quality=86)
    print(f"đã ghi {len(names)} bảng ghép vào {dest}")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    main(sys.argv[1], sys.argv[2], sys.argv[3].split(","))
````

- [ ] **Bước 3: Build** (chạy nền; khoảng 10 phút). `cargo build --release -p edp-engine --example exposure_compare --example theme_review -j 2` (kỳ vọng `Finished`, không `warning`). Đồng thời đảm bảo `target\release\edp-raw-cli.exe` có (`Test-Path` phải `True`).

- [ ] **Bước 4: Giải mã 10 ảnh và chuẩn bị 2 ảnh có sẵn** (khoảng 3 phút; mỗi ảnh ghi `.f32` khoảng 0,5 GB vào `target\review\g2f\in`, cần khoảng 6 GB trống ở ổ E; **không in tên tệp**). Chạy đúng đoạn sau trong PowerShell sau `. E:\tools\edp-env.ps1` và `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"`, từ `E:\Project\EDP`:

````powershell
$py = "spikes\.venv\Scripts\python.exe"
New-Item -ItemType Directory -Force target\review\g2f\in | Out-Null
foreach ($c in 'x13','x14','x22','x30','x01','x07','x08','x28','x32','x04') {
  $rel = (& $py -X utf8 -c "import csv;print([r['relative_path'] for r in csv.DictReader(open(r'target\review\g2d\ext\mapping.csv',encoding='utf-8')) if r['code']=='$c'][0])")
  $src = Join-Path (Resolve-Path spikes\samples) $rel
  New-Item -ItemType Directory target\review\g2f\in\w | Out-Null
  & target\release\edp-raw-cli.exe decode $src --out target\review\g2f\in\w
  $f = Get-ChildItem target\review\g2f\in\w -Filter *.f32
  $b = $f.BaseName
  Move-Item $f.FullName "target\review\g2f\in\$c.f32"
  Move-Item "target\review\g2f\in\w\$b.json" "target\review\g2f\in\$c.json"
  Remove-Item -Recurse -Force target\review\g2f\in\w
}
Copy-Item target\review\e1\nef.f32, target\review\e1\nef.json, target\review\e1\arw.f32, target\review\e1\arw.json target\review\g2f\in
````

Kỳ vọng: không lỗi; `target\review\g2f\in` có 12 ảnh (`x13`, `x14`, `x22`, `x30`, `x01`, `x07`, `x08`, `x28`, `x32`, `x04`, `nef`, `arw`) mỗi ảnh một `.f32` và một `.json`.

- [ ] **Bước 5: Chạy so sánh** (khoảng 3 phút; ghi đầu ra vào tệp, không cắt bằng `Select-Object -First`). `target\release\examples\exposure_compare.exe target\review\g2f\in target\review\g2f\cmp x13,x14,x22,x30,x01,x07,x08,nef,x28,x32,x04,arw *> target\review\g2f\compare.log`; thoát mã 0. Rồi đọc từ log các dòng `neutral-muse cu` và `neutral-muse moi`. Kỳ vọng EV (cũ → mới) của `neutral-muse` theo thứ tự ảnh: `x13` -1.32 → -0.48; `x14` -1.34 → -0.71; `x22` +3.14 → +2.00; `x30` +3.25 → +2.00; `x01` +1.26 → +1.37; `x07` -0.09 → +1.39; `x08` -0.75 → -0.07; `nef` +2.17 → +2.00; `x28` -1.09 → +1.01; `x32` -0.29 → +1.29; `x04` +0.77 → +2.00; `arw` +0.91 → +2.00 (số của controller; ghi **số thật** và `mean_luma`, tỷ lệ chạm trần, p95 mới của từng ảnh vào báo cáo, ví dụ `x28` mới: `mean_luma` 0.584, chạm trần 0.1114, p95 4.186).

- [ ] **Bước 6: Ghép bảng.** `spikes\.venv\Scripts\python.exe -X utf8 tools\themes\compare_sheets.py target\review\g2f\cmp target\review\g2f\sheets x13,x14,x22,x30,x01,x07,x08,nef,x28,x32,x04,arw`. Kỳ vọng `đã ghi 12 bảng ghép vào ...`. Không mở ảnh. Xong thì xóa `target\review\g2f\in` (`Remove-Item -Recurse -Force`) để giải phóng ổ.

- [ ] **Bước 7: Kiểm 30 Recipe.** `target\release\examples\theme_review.exe target\review\g2f\themes target\review\e1 *> target\review\g2f\themes.log` (khoảng 1 phút; thoát mã 0); rồi `spikes\.venv\Scripts\python.exe -X utf8 tools\themes\check_recipes.py target\review\g2f\themes docs\specs\recipe.schema.json themes`. Kỳ vọng: mọi dòng `PASS`, `30 Recipe được kiểm`, cuối `kết quả: 0 kiểm tra hỏng`; bảng quy tắc (áp / không khớp / bỏ qua) mỗi luật tông mới `3 / 3 / 0` (`lift-deep-shadows`, `tame-bright-areas` ở cả 5 chủ đề; `tame-clipping` ở 4 chủ đề trừ `studio-pro`; `studio-pro/protect-highlights` `3 / 3 / 0`); EV chuẩn hóa từ `themes.log`: `nef` +2.0000, `arw` +2.0000, `cr2` +0.2687, `cr3` +0.3462, `r6` -0.7004, `white` +0.0000; `trường bị kẹp 0`.

- [ ] **Bước 8: Báo cáo** (như Task 1 Bước 8), kèm toàn bộ đầu ra Bước 5 và 7 (không tên tệp RAW).


---

### Task 4: chạy 42 ảnh bằng `edp-auto` và so EV cũ với mới

**Giao diện:** Consumes: Task 1 đến 3 và lần chạy GĐ2e ở `target\review\g2e\run42` (làm "cũ"). Produces: `target\review\g2f\run42` (như `run42` của GĐ2e, mặc định mới) và `tools/auto/compare_runs.py <thư mục chạy cũ> <thư mục chạy mới> <mapping.csv>`. **Chỉ dùng mã `xNN` (hoặc `cu01` cho ảnh cũ) khi ghi báo cáo; không ghi tên tệp RAW.**

- [ ] **Bước 1: Tạo `tools/auto/compare_runs.py`:**

**Tạo `tools/auto/compare_runs.py`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````python
"""So sánh hai lần chạy `edp-auto` (spec GĐ2f mục 3.4 điểm 5): EV chuẩn hóa và ràng buộc quyết định EV của từng ảnh, lần cũ và lần mới. Chỉ in số và mã ảnh, không in tên tệp.

Dùng: py -X utf8 tools/auto/compare_runs.py <thư mục chạy cũ> <thư mục chạy mới> <mapping.csv của GĐ2d: cột code, relative_path>
Ghép theo tên tệp bỏ đuôi; ảnh có trong `mapping.csv` in bằng mã `xNN`, ảnh cũ khác in `cuNN` (theo thứ tự tên). In: số ảnh ghép được; số ảnh theo ràng buộc cũ và mới
(`limited_by`); số ảnh đổi EV hơn 0,25; EV thay đổi trung bình, nhiều nhất tăng và nhiều nhất giảm (5 ảnh mỗi chiều, mã, EV cũ → mới)."""
import csv
import json
import pathlib
import statistics
import sys
from collections import Counter


def load(d):
    out = {}
    for rp in sorted(pathlib.Path(d).glob("*.report.json")):
        r = json.loads(rp.read_text(encoding="utf-8"))
        if r.get("status") != "ok":
            continue
        out[rp.name.split(".neutral-muse.")[0]] = (r["analysis"]["exposure_ev"], r["analysis"]["limited_by"])
    return out


def main(old_dir, new_dir, mapping):
    old, new = load(old_dir), load(new_dir)
    code_of = {pathlib.PurePosixPath(r["relative_path"]).stem: r["code"] for r in csv.DictReader(open(mapping, encoding="utf-8"))}
    stems = sorted(set(old) & set(new))
    labels, k = {}, 0
    for s in stems:
        if s in code_of:
            labels[s] = code_of[s]
        else:
            k += 1
            labels[s] = f"cu{k:02d}"
    print(f"ghép được {len(stems)} ảnh (cũ {len(old)}, mới {len(new)})")
    print("ràng buộc EV cũ:", dict(Counter(old[s][1] for s in stems)))
    print("ràng buộc EV mới:", dict(Counter(new[s][1] for s in stems)))
    d = {s: new[s][0] - old[s][0] for s in stems}
    print(f"số ảnh đổi EV hơn 0,25: {sum(abs(v) > 0.25 for v in d.values())}; EV đổi trung bình {statistics.mean(d.values()):+.3f}, trung vị {statistics.median(d.values()):+.3f}")
    srt = sorted(stems, key=lambda s: d[s])
    show = lambda s: f"{labels[s]} {old[s][0]:+.2f} → {new[s][0]:+.2f}"
    print("giảm nhiều nhất:", "; ".join(show(s) for s in srt[:5]))
    print("tăng nhiều nhất:", "; ".join(show(s) for s in srt[::-1][:5]))
    print("EV mới lớn nhất:", max(new[s][0] for s in stems), "; nhỏ nhất:", min(new[s][0] for s in stems))


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    main(*sys.argv[1:])
````

- [ ] **Bước 2: Build bản release** (chạy nền; khoảng 15 phút vì `edp-analyze` và `edp-theme` đổi). `cargo build --release -p edp-auto -j 2` (kỳ vọng `Finished`, không `warning`; `target\release\edp-auto.exe` và `target\release\edp-raw-cli.exe` cùng thư mục).

- [ ] **Bước 3: Chạy 42 ảnh** (chạy nền; khoảng 21 phút; ghi đầu ra vào tệp, **không in tên tệp vào báo cáo**; ổ E cần trống ít nhất 3 GB). `. E:\tools\edp-env.ps1; $env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; Remove-Item -Recurse -Force target\review\g2f\run42 -ErrorAction SilentlyContinue; $dd=(Get-ChildItem spikes\samples -Directory -Filter 'drive-download*').FullName; target\release\edp-auto.exe spikes\samples spikes\samples\highlights $dd --theme neutral-muse --out target\review\g2f\run42 --with-baseline *> target\review\g2f\run42.log`. Kỳ vọng: thoát mã 0; dòng cuối của `run42.log` bắt đầu `xong: 42 ảnh, 0 lỗi`. Nếu có ảnh lỗi: dừng và báo mã lỗi (cột `error_code` của `summary.csv`).

- [ ] **Bước 4: Kiểm độc lập.** `spikes\.venv\Scripts\python.exe -X utf8 tools\auto\check_outputs.py target\review\g2f\run42`. Kỳ vọng: không dòng `FAIL`; `42 báo cáo: 42 ok, 0 lỗi; 42 tệp ảnh xuất đã kiểm`; nhất quán độ phân giải (thu nhỏ tuyến tính) trung bình nhỏ nhất 0.753, trung vị 1.583, lớn nhất 5.641, p99 lớn nhất 34.0 (số của controller; ghi **số thật**; ngưỡng thô 10); cuối `kết quả: 0 kiểm tra hỏng`. Không ghi tên tệp ở dòng "(tệp: ...)".

- [ ] **Bước 5: So EV cũ với mới.** `spikes\.venv\Scripts\python.exe -X utf8 tools\auto\compare_runs.py target\review\g2e\run42 target\review\g2f\run42 target\review\g2d\ext\mapping.csv`. Kỳ vọng (số của controller): `ghép được 42 ảnh (cũ 42, mới 42)`; ràng buộc EV cũ `{'Highlights': 31, 'None': 11}`; mới `{'None': 18, 'MaxEv': 14, 'Highlights': 10}`; `số ảnh đổi EV hơn 0,25: 25; EV đổi trung bình +0.366, trung vị +0.310`; giảm nhiều nhất `x30 +3.25 → +2.00; x22 +3.14 → +2.00; x31 +2.73 → +2.00; cu01 +2.17 → +2.00; x37 +2.09 → +2.00`; tăng nhiều nhất `x28 -1.09 → +1.01; x32 -0.29 → +1.29; x07 -0.09 → +1.39; x04 +0.77 → +2.00; cu02 +0.91 → +2.00`; `EV mới lớn nhất: 2.0 ; nhỏ nhất: -0.7142...`. Các số này xác định (EV không phụ thuộc GPU): khác thì **dừng và báo**.

- [ ] **Bước 6: Thống kê thời gian và dung lượng** (không in tên tệp). `spikes\.venv\Scripts\python.exe -X utf8 -c "import csv,statistics as S;r=list(csv.DictReader(open('target/review/g2f/run42/summary.csv',encoding='utf-8')));t=[float(x['total_seconds']) for x in r];print(len(r),sum(x['status']=='ok' for x in r),'tổng',round(sum(t)),'s; trung vị',round(S.median(t),1),'; lớn nhất',round(max(t),1))"`. Kỳ vọng `42 42`, tổng khoảng 1265 s, trung vị khoảng 33,5 s, lớn nhất khoảng 44,8 s (thời gian có thể khác). Đếm: `(Get-ChildItem target\review\g2f\run42 -File | Measure-Object).Count` kỳ vọng 211; không còn `.f32`.

- [ ] **Bước 7: Báo cáo** (như Task 1 Bước 8), kèm toàn bộ đầu ra Bước 4 đến 6 (không tên tệp RAW).


---

### Task 5: toàn workspace, wasm và kết quả

**Giao diện:** Consumes: Task 1 đến 4. Produces: `docs/gd2/GD2f-results.md` và `docs/gd2/GD2f.json`. Không đổi mã.

- [ ] **Bước 1: Toàn workspace** (chạy nền; có thể mất 30 phút trở lên). `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; $env:EDP_SKIN_REF="E:\Project\EDP\target\review\e2\skin"; cargo test --workspace -j 2 -- --test-threads=1`. Kỳ vọng: mọi binary `test result: ok`; tổng **308** test (306 của GĐ2e cộng 2 test mới của `edp-theme`); ghi số test từng binary. Nếu có test hỏng vì giá trị mặc định mới: **dừng và báo** kèm tên test (không tự sửa test).
- [ ] **Bước 2: wasm.** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2` và `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `(Get-Item target\wasm32-unknown-unknown\release\edp_wasm.wasm).Length` (kỳ vọng **1788272**, không đổi; ghi số thật).
- [ ] **Bước 3: Viết `docs/gd2/GD2f-results.md`** (tiếng Việt, UTF-8 không BOM, công cụ Write), cùng khung với `docs/gd2/GD2e-results.md` (đọc tệp đó để theo cấu trúc). **Không ghi tên tệp RAW; ảnh bổ sung chỉ gọi bằng mã `xNN`, ảnh cũ bằng `nef`, `arw`, `cr2`, `cr3`, `r6`.** Nội dung:
  - Đầu: ngày thực thi; spec; plan; máy; Rust.
  - **Bảng tiêu chí ra** (spec mục 7), cột `# | Tiêu chí | Kết quả | Bằng chứng`:
    1. Test đạt, wasm không đổi — PASS nếu Bước 1 và 2 như kỳ vọng.
    2. Mặc định mới và luật tông có test; Rust khớp numpy ở bộ tham số mới — PASS nếu Task 1 Bước 4, 6 và Task 2 Bước 7 như kỳ vọng (kể tên test).
    3. 5 chủ đề hợp lệ, `version` 2; 30 Recipe hợp lệ — PASS nếu Task 3 Bước 7 như kỳ vọng.
    4. So sánh cũ và mới: bảng số cho 12 ảnh × 5 chủ đề (EV, ràng buộc, tỷ lệ chạm trần, `mean_luma`, tông cuối của `neutral-muse`; số của các chủ đề khác trong `target\review\g2f\compare.log`) — PASS nếu Task 3 Bước 5 và 6 như kỳ vọng.
    5. Bộ 42 ảnh chạy hết (42 / 42 `ok`), 0 kiểm tra hỏng, bảng EV cũ và mới — PASS nếu Task 4 Bước 3 đến 6 như kỳ vọng.
    6. Tài liệu — `PENDING` ("chờ Task 6"; CLAUDE.md do controller cập nhật).
    7. Chủ dự án duyệt bằng mắt bảng so sánh `target\review\g2f\sheets\<mã>_so_sanh.jpg` (12 ảnh × 5 chủ đề) — **PENDING_OWNER** (hướng dẫn `docs/gd2/GD2f-huong-dan-duyet-phoi-sang.md` do controller viết).
    Dòng tổng theo kết quả thật (đếm lại).
  - Mục **Kết quả đo**: bảng EV cũ → mới của 12 ảnh (từ `compare.log`, `neutral-muse`); số liệu so sánh 42 ảnh (Task 4 Bước 5, 6); số test từng binary; kích thước wasm; số ảnh đổi EV hơn 0,25.
  - Mục **Khai báo giới hạn và điểm lệch**: chép nguyên bảng 8 điểm của plan.
  - Mục **Phát hiện**: (1) siết giới hạn cháy xuống 1% làm mọi ảnh tối hẳn (thử nghiệm của controller: `nef` +2,17 → +0,96 EV, `x30` +3,25 → −0,17 EV) nên chọn cho chạm trần 15% và nén vùng sáng bằng tông; (2) ảnh sáng lên nhiều nhất ở bộ 42: `x28` (mean_luma mới 0,584, p95 4,19), `x32`, `x07`; 14 ảnh chạm giới hạn nâng 2 EV; (3) mọi điều bất thường khác khi chạy (chỉ mã `xNN`).
  - Mục **Việc chờ chủ dự án**: duyệt bảng so sánh bằng mắt theo hướng dẫn.
- [ ] **Bước 4: Viết `docs/gd2/GD2f.json`** (UTF-8 không BOM, Write; kiểm hợp lệ bằng `spikes\.venv\Scripts\python.exe -X utf8 -c "import json;json.load(open('docs/gd2/GD2f.json',encoding='utf-8'))"`): khóa `phase` ("GD2f"), `date`, `criteria` (c1 đến c7; c1 đến c5 theo kết quả thật, c6 `"PENDING"`, c7 `"PENDING_OWNER"`), `criteria_notes`, `numbers` (số test từng binary, wasm, bảng EV 12 ảnh, so sánh 42 ảnh), `deviations` (8 điểm), `pending_owner` (`["c7"]`).
- [ ] **Bước 5: Kiểm baseline không đổi.** `spikes\.venv\Scripts\python.exe -X utf8 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo (kỳ vọng `brd.md` bằng `brd-v0.10.md`, tương tự SRS và Diagrams).
- [ ] **Bước 6: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.

---

## Cổng duyệt của chủ dự án (controller làm, không giao cho subagent)

Sau Task 5, controller kiểm lại độc lập (so từng byte, chạy lại `exposure_compare` trên vài ảnh, `check_recipes.py`, test), viết `docs/gd2/GD2f-huong-dan-duyet-phoi-sang.md` và mời chủ dự án xem 12 bảng so sánh (mỗi bảng 5 hàng chủ đề, trái cũ, phải mới), đặc biệt các ảnh sáng lên nhiều nhất (`x28`, `x32`, `x07`). Chủ dự án quyết định tiêu chí 7 và nêu chủ đề nào cần chỉnh luật riêng.

---

### Task 6 (chạy sau khi chủ dự án duyệt): ghi kết quả và đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 5 và kết quả duyệt do controller cho trong brief. Produces: `GD2f-results.md` và `GD2f.json` cập nhật (tiêu chí 6, 7); `docs/specs/themes.md`, `docs/specs/recipe-theme.md`, `docs/specs/color-pipeline.md` cập nhật. Không đổi mã.

- [ ] **Bước 1:** Cập nhật `docs/gd2/GD2f-results.md` và `GD2f.json`: tiêu chí 7 theo kết quả controller ghi trong brief (nhận xét của chủ dự án; điều kiện khai báo); tiêu chí 6 `PASS` sau Bước 2 đến 4; sửa dòng tổng và trạng thái; thay mục "Việc chờ chủ dự án" bằng "Việc còn mở sau GĐ2f" (tham số chuẩn hóa theo từng chủ đề và hiệu chuẩn tinh luật từng chủ đề theo nhận xét của chủ dự án; thuật toán mới nếu luật tông không đủ; bộ ảnh đánh giá lớn hơn có ảnh nền trắng RAW; nền máy chủ, giao diện, chỉnh cục bộ GĐ3, xuất `.cube` và DNG); `pending_owner` thành `[]`.
- [ ] **Bước 2: `docs/specs/color-pipeline.md`** (đọc tệp trước): (a) ở hàng `| Phơi sáng |` thay chuỗi `kẹp trong ±4 EV |` bằng `kẹp trong ±2 EV (GĐ2f, 2026-11-14: trước đó ±4; `docs/superpowers/specs/2026-11-14-edp-gd2f-exposure-contrast-design.md`) |`; (b) ở hàng `| Chống cháy sáng |` thay chuỗi `quá 5% | Ngưỡng 5% do chủ dự án chốt bằng mắt trên 5 ảnh mẫu |` bằng `quá 15% (GĐ2f; trước đó 5%) | Ngưỡng 5% do chủ dự án chốt bằng mắt trên 5 ảnh mẫu ở GĐ2a; đổi thành 15% ở GĐ2f sau khi xem biến thể E trên ảnh tương phản cao và ngược sáng; vùng sáng chạm trần được nén bằng luật tông `tame-bright-areas` và `tame-clipping` của chủ đề (`docs/gd2/GD2f-results.md`) |`. Không đổi gì khác.
- [ ] **Bước 3: `docs/specs/themes.md`** (đọc tệp trước): **thêm ngay sau** đoạn bắt đầu bằng `Cập nhật 2026-11-13 theo GĐ2b` (đoạn ghi `version` các chủ đề giữ 1) một đoạn mới: `Cập nhật 2026-11-14 theo GĐ2f (docs/gd2/GD2f-results.md): cả 5 chủ đề thêm ba luật tông ở cuối `rules` và tăng `version` lên 2: `lift-deep-shadows` (`luma_p05 < 0,01` thì cộng `tone.shadows` 25), `tame-bright-areas` (`luma_p95 > 0,85` thì cộng `tone.highlights` −25) và `tame-clipping` (`clipped_highlights > 0,02` thì cộng `tone.highlights` −15; `studio-pro` không thêm vì đã có `protect-highlights` giống hệt). Các khối JSON trong tài liệu này không có ba luật đó; nguồn chính là `themes/<id>/theme.json`. Ngưỡng và mức cộng là đề xuất của trợ lý, chủ dự án đã xem biến thể E ở `neutral-muse` (2026-11-14).` Không sửa các khối cũ.
- [ ] **Bước 4: `docs/specs/recipe-theme.md`** (đọc tệp trước): **thêm** đoạn `Cập nhật GĐ2f (docs/gd2/GD2f-results.md):` ngay sau đoạn `Cập nhật GĐ2d` (cuối đoạn đó, trước đoạn `Lý do giữ DSL nhỏ`) với các gạch đầu dòng: mặc định `NormalizeParams` đổi thành `max_abs_ev` 2,0 và `clip_limit` 0,15 (trước đó 4,0 và 0,05); các số liệu `mean_luma`, `luma_p05`, `luma_p95`, `clipped_highlights` vẫn tính sau chuẩn hóa phơi sáng, nên ngưỡng luật tông là theo luma sau chuẩn hóa; năm chủ đề `version` 2 với ba luật tông (`docs/specs/themes.md`). Không sửa các bảng.
- [ ] **Bước 5:** Kiểm baseline không đổi (lệnh Task 5 Bước 5) và **báo cáo** vào tệp báo cáo.
