# GĐ2e — Đường auto-edit trọn gói (`edp-auto`): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử và kiểm chứng ở thư mục thử `E:\tools\probe\gd2e`; **chép đúng từng ký tự**, controller so từng byte với bản đã kiểm chứng sau mỗi task.

**Mục tiêu:** chương trình dòng lệnh `edp-auto` nhận ảnh RAW (một tệp hoặc cả thư mục) và một chủ đề, rồi cho ra với mỗi ảnh: ảnh đã chỉnh nguyên độ phân giải ở một hoặc nhiều định dạng (JPEG, PNG 8 hoặc 16-bit, TIFF 16-bit, WebP), bản xem trước, Recipe JSON và báo cáo số liệu.

**Kiến trúc:** crate mới `crates/edp-auto` (chỉ native): `options` (định dạng, không gian màu, tên tệp), `discover` (quét đầu vào), `report` (báo cáo và `summary.csv`), `cli` (phân tích dòng lệnh), `session` (`Session::new`, `Session::process`: giải mã trong tiến trình con, phân tích và chủ đề, tỷ lệ da, render tile, xuất, xem trước), `main`. Không thuật toán ảnh mới: chỉ nối `edp-raw`, `edp-analyze`, `edp-theme`, `edp-mask`, `edp-engine`, `edp-export`.

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`; không thêm phụ thuộc ngoài (`serde_json`, `pollster` đã có ở `Cargo.toml` gốc); Python (venv `spikes\.venv`: Pillow, tifffile, numpy).

**Spec:** `docs/superpowers/specs/2026-11-14-edp-gd2e-auto-edit-cli-design.md` (đã duyệt 2026-11-14, kèm mục 3.7 "Điều chỉnh khi dựng thử"). Đọc mục 1 đến 7; mục 8 là việc để sau, **không làm**.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF.
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn. Python: `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"` và `spikes\.venv\Scripts\python.exe -X utf8`.
- Chạy từ thư mục `E:\Project\EDP`. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`.
- **Build lâu**: lần đầu mỗi cấu hình (`test`, `debug`, `release`) có `edp-engine`, `tract-onnx` mất khoảng 8 đến 15 phút: chạy lệnh nền (`run_in_background`) và đợi thông báo hoàn tất; không chạy lại lệnh khi chưa thấy nó kết thúc.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu và ảnh sinh ra có thể chứa người; chỉ chạy script và đọc số. Bạn không mở các tệp PNG, JPEG, TIFF, WebP, `.f32`. **Tên tệp RAW của ảnh bổ sung có thể chứa tên người: không ghi tên tệp RAW vào báo cáo hay tài liệu; chỉ dùng mã `xNN` (ánh xạ ở `target\review\g2d\ext\mapping.csv`) hoặc `nef`, `arw`, `cr2`, `cr3`, `r6` cho 5 ảnh cũ** (spec GĐ2d D7).
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là của controller.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, mọi crate ngoài `crates/edp-auto`, `docs/superpowers/specs/*`, `docs/specs/*`, `docs/architecture/*`, `docs/ml/*` (Task 6 do controller giao riêng), và mọi tệp ngoài danh sách "Cấu trúc tệp" của task đang làm. `Cargo.lock` do cargo tự cập nhật.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Trạng thái có sẵn (controller đã làm trước khi viết plan, 2026-11-14)

- GĐ2d đã đóng; `target\review\e1` có `.f32` của 6 ảnh cũ (không dùng ở GĐ2e); `spikes\samples` có 5 RAW cũ (4 ở gốc, 1 ở `highlights`) và 37 RAW bổ sung (13 ở gốc, 24 ở thư mục `drive-download-...`); `models\selfie_multiclass_256x256.onnx`; `target\debug\edp-raw-cli.exe` (từ GĐ1c); GPU NVIDIA qua Vulkan.
- Controller đã chạy thử toàn bộ chuỗi ở thư mục thử `E:\tools\probe\gd2e` (số tham chiếu ở "Kỳ vọng" từng bước): 15 test thuần và 3 test tích hợp của `edp-auto` đạt; chạy thử `edp-auto` trên 2 ảnh với 4 định dạng; chạy thử cả 42 ảnh RAW bằng bản release.

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 5 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | **Chưa có chỉ tiêu hiệu năng** (Q-009): chỉ đo và ghi thời gian từng bước | spec mục 1, 6 | không tuyên bố đạt hay không đạt về tốc độ |
| 2 | **Bản xem trước là xấp xỉ** của ảnh đầy đủ thu nhỏ: `RenderOpts.scale` chỉ dùng cho bán kính sharpen; clarity và khử nhiễu không co theo `scale` (thiết kế GĐ1b3a, GĐ1d1); ảnh nâng nhiều EV khác nhiều hơn. Thăm dò của controller trên một ảnh (nâng +2,17 EV): chênh trung bình 3,55 bậc 8-bit (chỉ `base` 2,26) | spec mục 3.7 | tiêu chí 3 bậc của spec bản đầu bị thay bằng đo và ghi nhận, kèm ngưỡng thô 10 bậc |
| 3 | Chỉ NVIDIA qua Vulkan (ADR-009); không có GPU thì `edp-auto` thoát mã 2 (không tự lùi sang adapter khác) | spec mục 6 điểm 4 | chưa kiểm adapter khác với ảnh nguyên độ phân giải |
| 4 | Chưa đo bộ nhớ đỉnh của cả chuỗi (chỉ bộ nhớ đỉnh của tiến trình giải mã từ Job Object); máy có 24 GB RAM | spec mục 6 điểm 2 | ghi số đo của tiến trình giải mã |
| 5 | Ảnh `white` (JPG đã tone) không thuộc phạm vi (`edp-raw` chỉ giải mã RAW); bộ ảnh thật là **42 RAW** (5 cũ và 37 bổ sung, không nhãn thẩm mỹ) | spec mục 1 | thay cho "43 ảnh" của bản nháp |
| 6 | Không có đáp án đúng về thẩm mỹ; mọi tham số chủ đề, cân bằng trắng và ngưỡng da vẫn là đề xuất chưa hiệu chỉnh trên bộ ảnh lớn; chỉ chủ dự án xem ảnh | spec mục 6 điểm 6 | duyệt bằng mắt là tiêu chí 8 |
| 7 | Nguồn gốc và giấy phép của 37 ảnh bổ sung chưa rõ; đầu ra chỉ ở máy này; tài liệu chỉ dùng mã `xNN` | spec GĐ2d D7 | không đưa tên tệp hay ảnh vào `docs` |
| 8 | Mọi mặc định (JPEG 92 4:4:4, tile 2048, xem trước 1280, `Rebuild(7)`, giới hạn giải mã 600 giây và 12 GiB, bỏ qua tệp đã có) và ngưỡng là đề xuất của trợ lý | spec mục 5 D3 | chỉnh được bằng tùy chọn |

## Cấu trúc tệp

| Tệp | Việc | Task |
|---|---|---|
| `Cargo.toml` gốc (sửa); `crates/edp-auto/Cargo.toml`, `src/{options,discover,report,cli,session,lib,main}.rs`, `tests/{options,discover,cli,report,planned}.rs` (mới) | crate `edp-auto` và test thuần | 1 |
| `crates/edp-auto/tests/session.rs` (mới) | test tích hợp (GPU, RAW, model) | 2 |
| `tools/auto/check_outputs.py`, `tools/auto/make_sheets.py` (mới) | kiểm độc lập và bảng trước, sau; chạy thử 2 ảnh, kiểm tất định | 3 |
| (không tệp mã) `target\review\g2e\run42` | chạy bộ 42 ảnh RAW (bản release) | 4 |
| `docs/gd2/GD2e-results.md`, `GD2e.json` (mới) | kết quả | 5 |
| `docs/architecture/architecture.md`, `docs/specs/export-spec.md` (cập nhật) | tài liệu | 6 |


---

### Task 1: crate `edp-auto` và test thuần

**Giao diện:** Produces: `edp_auto::{parse_args, validate_theme, Cli, USAGE, discover_inputs, RAW_EXTS, parse_formats, parse_space, check_combo, format_name, extension, output_path, stem_of, stem_collisions, build_report, summary_csv, ReportInput, OutputInfo, PreviewInfo, Timings, Status, SummaryRow, Session, SessionOptions, Job, Outcome, AutoError, planned_outputs, MODEL_FILE}` và chương trình `edp-auto`. Task này chép toàn bộ mã nguồn; test tích hợp ở Task 2.

- [ ] **Bước 1: Sửa `Cargo.toml` gốc** (thêm crate vào `members`):

**Sửa `Cargo.toml`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````toml
[workspace]
resolver = "2"
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw", "crates/edp-analyze", "crates/edp-export", "crates/edp-theme", "crates/edp-mask"]

[workspace.package]
edition = "2021"
````

`new_string`:

````toml
[workspace]
resolver = "2"
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw", "crates/edp-analyze", "crates/edp-export", "crates/edp-theme", "crates/edp-mask", "crates/edp-auto"]

[workspace.package]
edition = "2021"
````

- [ ] **Bước 2: Tạo `crates/edp-auto/Cargo.toml`:**

**Tạo `crates/edp-auto/Cargo.toml`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````toml
[package]
name = "edp-auto"
edition.workspace = true
version.workspace = true
license.workspace = true
publish.workspace = true

[dependencies]
edp-core = { path = "../edp-core" }
edp-raw = { path = "../edp-raw" }
edp-analyze = { path = "../edp-analyze" }
edp-theme = { path = "../edp-theme" }
edp-mask = { path = "../edp-mask" }
edp-engine = { path = "../edp-engine" }
edp-export = { path = "../edp-export" }
serde_json = { workspace = true }
pollster = { workspace = true }

[[bin]]
name = "edp-auto"
path = "src/main.rs"
````

- [ ] **Bước 3: Tạo `crates/edp-auto/src/options.rs`:**

**Tạo `crates/edp-auto/src/options.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Định dạng xuất, không gian màu và tên tệp đầu ra (spec GĐ2e mục 3.3 đến 3.5). Thuần: không GPU, không I/O.
use edp_export::{check_color_space, Chroma, ColorSpace, Format, PngDepth};
use std::path::{Path, PathBuf};

pub const DEFAULT_JPEG_QUALITY: u8 = 92;
pub const DEFAULT_WEBP_QUALITY: u8 = 90;

/// Tên định dạng người dùng gõ: `jpeg`, `png8`, `png16`, `tiff16`, `webp`.
pub fn format_name(f: &Format) -> &'static str {
    match f {
        Format::Jpeg { .. } => "jpeg",
        Format::Png { depth: PngDepth::Eight } => "png8",
        Format::Png { depth: PngDepth::Sixteen } => "png16",
        Format::Tiff16 { .. } => "tiff16",
        Format::Webp { .. } => "webp",
    }
}

/// Đuôi tệp (không có dấu chấm).
pub fn extension(f: &Format) -> &'static str {
    match f {
        Format::Jpeg { .. } => "jpg",
        Format::Png { .. } => "png",
        Format::Tiff16 { .. } => "tif",
        Format::Webp { .. } => "webp",
    }
}

fn check_quality(name: &str, q: u32) -> Result<u8, String> {
    if (1..=100).contains(&q) {
        Ok(q as u8)
    } else {
        Err(format!("{name} {q} ngoài khoảng 1 đến 100"))
    }
}

/// Danh sách định dạng ngăn bằng dấu phẩy (ví dụ `jpeg,webp,tiff16`). Lỗi nếu rỗng, tên lạ, trùng tên, hoặc trùng đuôi tệp (`png8` với `png16`).
/// Chất lượng JPEG và WebP phải trong 1 đến 100 (như `edp-export`).
pub fn parse_formats(list: &str, jpeg_quality: u32, webp_quality: u32) -> Result<Vec<Format>, String> {
    let jq = check_quality("--jpeg-quality", jpeg_quality)?;
    let wq = check_quality("--webp-quality", webp_quality)?;
    let mut out: Vec<Format> = Vec::new();
    for raw in list.split(',') {
        let name = raw.trim();
        if name.is_empty() {
            return Err(format!("danh sách định dạng \"{list}\" có phần tử rỗng"));
        }
        let f = match name {
            "jpeg" => Format::Jpeg { quality: jq, chroma: Chroma::C444, progressive: true },
            "png8" => Format::png(PngDepth::Eight),
            "png16" => Format::png(PngDepth::Sixteen),
            "tiff16" => Format::tiff16(),
            "webp" => Format::Webp { quality: wq },
            other => return Err(format!("định dạng \"{other}\" không có (chọn: jpeg, png8, png16, tiff16, webp)")),
        };
        if out.iter().any(|g| format_name(g) == name) {
            return Err(format!("định dạng \"{name}\" bị chọn hai lần"));
        }
        if let Some(g) = out.iter().find(|g| extension(g) == extension(&f)) {
            return Err(format!("{} và {name} cùng đuôi .{}: không chọn cả hai trong một lần chạy", format_name(g), extension(&f)));
        }
        out.push(f);
    }
    Ok(out)
}

/// `srgb`, `display-p3` (hoặc `p3`), `adobergb` (hoặc `adobe-rgb`), `prophoto`, `rec2020`.
pub fn parse_space(s: &str) -> Result<ColorSpace, String> {
    ColorSpace::parse(s).ok_or_else(|| format!("không gian màu \"{s}\" không có (chọn: srgb, display-p3, adobergb, prophoto, rec2020)"))
}

/// Mọi định dạng phải nhận không gian màu đã chọn (PNG 8-bit, JPEG, WebP chỉ nhận sRGB, Display P3, AdobeRGB).
pub fn check_combo(formats: &[Format], space: ColorSpace) -> Result<(), String> {
    for f in formats {
        check_color_space(f, space).map_err(|e| format!("{} với {}: {e}", format_name(f), space.name()))?;
    }
    Ok(())
}

/// Tên tệp bỏ đuôi.
pub fn stem_of(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into())
}

/// `<out>/<stem>.<chủ đề>.<hậu tố>`; hậu tố ví dụ `jpg`, `preview.jpg`, `baseline.preview.jpg`, `recipe.json`, `report.json`.
pub fn output_path(out_dir: &Path, stem: &str, theme: &str, suffix: &str) -> PathBuf {
    out_dir.join(format!("{stem}.{theme}.{suffix}"))
}

/// Chỉ số các đầu vào có `stem` trùng với một đầu vào đứng trước (không phân biệt hoa thường, vì Windows): các ảnh đó bị `AUTO_OUTPUT_COLLISION`.
pub fn stem_collisions(inputs: &[PathBuf]) -> Vec<usize> {
    let mut seen = std::collections::HashSet::new();
    let mut dup = Vec::new();
    for (i, p) in inputs.iter().enumerate() {
        if !seen.insert(stem_of(p).to_lowercase()) {
            dup.push(i);
        }
    }
    dup
}
````

- [ ] **Bước 4: Tạo `crates/edp-auto/src/discover.rs`:**

**Tạo `crates/edp-auto/src/discover.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Quét đầu vào (spec GĐ2e mục 3.4): tệp được lấy nguyên; thư mục quét KHÔNG đệ quy, lấy tệp RAW theo đuôi, sắp theo tên.
use std::path::PathBuf;

/// Đuôi RAW của các hãng ưu tiên (DEC-007); không `.dng` vì chưa kiểm.
pub const RAW_EXTS: [&str; 4] = ["nef", "arw", "cr2", "cr3"];

pub fn is_raw(p: &std::path::Path) -> bool {
    p.extension().map(|e| RAW_EXTS.iter().any(|x| e.to_string_lossy().eq_ignore_ascii_case(x))).unwrap_or(false)
}

pub fn discover_inputs(paths: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for p in paths {
        if p.is_dir() {
            let rd = std::fs::read_dir(p).map_err(|e| format!("không đọc được thư mục {}: {e}", p.display()))?;
            let mut files: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|f| f.is_file() && is_raw(f)).collect();
            files.sort_by_key(|f| f.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default());
            out.extend(files);
        } else if p.is_file() {
            out.push(p.clone());
        } else {
            return Err(format!("không tìm thấy {}", p.display()));
        }
    }
    if out.is_empty() {
        return Err("không có ảnh RAW nào trong đầu vào (đuôi .nef, .arw, .cr2, .cr3)".to_string());
    }
    Ok(out)
}
````

- [ ] **Bước 5: Tạo `crates/edp-auto/src/report.rs`:**

**Tạo `crates/edp-auto/src/report.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Báo cáo từng ảnh (`<stem>.<chủ đề>.report.json`) và `summary.csv` (spec GĐ2e mục 3.3). Thuần: không GPU, không I/O.
//! Không có số seri máy ảnh và không có GPS (CLAUDE.md quy tắc 9, FR-030).
use edp_analyze::Analysis;
use edp_core::ClampedField;
use edp_raw::RawInfo;
use edp_theme::{RuleOutcome, RuleStatus};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    SkippedExists,
    Failed,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::SkippedExists => "skipped_exists",
            Status::Failed => "failed",
        }
    }
}

/// Giây cho từng bước.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timings {
    pub decode: f64,
    pub analyze: f64,
    pub render: f64,
    pub export: f64,
    pub preview: f64,
    pub total: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutputInfo {
    pub format: String,
    pub color_space: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub file: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreviewInfo {
    pub file: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
}

pub struct ReportInput<'a> {
    pub status: Status,
    pub theme_id: &'a str,
    pub theme_version: u32,
    pub source: Option<&'a RawInfo>,
    pub peak_memory_bytes: Option<u64>,
    pub analysis: Option<&'a Analysis>,
    pub rules: &'a [RuleOutcome],
    pub notes: &'a [String],
    pub clamped: &'a [ClampedField],
    pub outputs: &'a [OutputInfo],
    pub preview: Option<&'a PreviewInfo>,
    pub baseline_preview: Option<&'a PreviewInfo>,
    pub timings: &'a Timings,
    /// (mã, chi tiết) khi `Failed`.
    pub error: Option<(&'a str, &'a str)>,
}

fn rule_status(s: &RuleStatus) -> Value {
    match s {
        RuleStatus::Applied => json!("applied"),
        RuleStatus::NotMatched => json!("not_matched"),
        RuleStatus::Skipped(why) => json!({"skipped": why}),
    }
}

fn preview_json(p: Option<&PreviewInfo>) -> Value {
    match p {
        Some(p) => json!({"file": p.file, "width": p.width, "height": p.height, "bytes": p.bytes}),
        None => Value::Null,
    }
}

pub fn build_report(r: &ReportInput) -> Value {
    let source = r.source.map(|i| json!({"make": i.make, "model": i.model, "width": i.width, "height": i.height}));
    let decode = r.source.map(|i| json!({"highlight_mode": i.highlight_mode, "highlight_gain": i.highlight_gain, "seconds": r.timings.decode, "peak_memory_bytes": r.peak_memory_bytes}));
    let analysis = r.analysis.map(|a| {
        json!({
            "exposure_ev": a.exposure_ev,
            "limited_by": format!("{:?}", a.limited_by),
            "wb": {"applied": a.wb.applied, "clamped": a.wb.clamped, "reason": format!("{:?}", a.wb.reason), "kelvin": a.wb.kelvin, "tint": a.wb.tint,
                   "cast_mired": a.wb.cast_mired, "neutral_count": a.wb.neutral_count, "neutral_fraction": a.wb.neutral_fraction},
            "skin_fraction": a.skin_fraction,
        })
    });
    json!({
        "status": r.status.as_str(),
        "theme": {"id": r.theme_id, "version": r.theme_version},
        "source": source,
        "decode": decode,
        "analysis": analysis,
        "rules": r.rules.iter().map(|o| json!({"id": o.id, "status": rule_status(&o.status)})).collect::<Vec<_>>(),
        "notes": r.notes,
        "clamped": r.clamped.iter().map(|c| json!({"path": c.path, "before": c.before, "after": c.after})).collect::<Vec<_>>(),
        "outputs": r.outputs.iter().map(|o| json!({"format": o.format, "color_space": o.color_space, "width": o.width, "height": o.height, "bytes": o.bytes, "file": o.file})).collect::<Vec<_>>(),
        "preview": preview_json(r.preview),
        "baseline_preview": preview_json(r.baseline_preview),
        "timings_seconds": {"decode": r.timings.decode, "analyze": r.timings.analyze, "render": r.timings.render, "export": r.timings.export, "preview": r.timings.preview, "total": r.timings.total},
        "error": r.error.map(|(c, d)| json!({"code": c, "detail": d})),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct SummaryRow {
    pub stem: String,
    pub status: Status,
    pub error_code: String,
    /// tên định dạng nối bằng dấu chấm phẩy, ví dụ `jpeg;webp`
    pub formats: String,
    pub width: u32,
    pub height: u32,
    pub skin_fraction: Option<f64>,
    pub exposure_ev: Option<f64>,
    pub wb_applied: Option<bool>,
    pub total_seconds: f64,
}

/// Ô CSV: bọc dấu nháy kép khi có dấu phẩy, nháy kép hoặc xuống dòng (nháy kép nhân đôi).
pub fn csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub const SUMMARY_HEADER: &str = "stem,status,error_code,formats,width,height,skin_fraction,exposure_ev,wb_applied,total_seconds";

/// Nội dung `summary.csv`: dòng tiêu đề rồi mỗi ảnh một dòng; kết thúc dòng LF.
pub fn summary_csv(rows: &[SummaryRow]) -> String {
    let mut s = String::from(SUMMARY_HEADER);
    s.push('\n');
    for r in rows {
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{:.1}\n",
            csv_field(&r.stem),
            r.status.as_str(),
            csv_field(&r.error_code),
            csv_field(&r.formats),
            r.width,
            r.height,
            r.skin_fraction.map_or(String::new(), |v| format!("{v:.6}")),
            r.exposure_ev.map_or(String::new(), |v| format!("{v:.4}")),
            r.wb_applied.map_or(String::new(), |v| v.to_string()),
            r.total_seconds
        ));
    }
    s
}
````

- [ ] **Bước 6: Tạo `crates/edp-auto/src/cli.rs`:**

**Tạo `crates/edp-auto/src/cli.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Phân tích dòng lệnh `edp-auto` (spec GĐ2e mục 3.5). Thuần: không GPU, không I/O ngoài `builtin_themes`.
use crate::options::{check_combo, parse_formats, parse_space, DEFAULT_JPEG_QUALITY, DEFAULT_WEBP_QUALITY};
use edp_export::{ColorSpace, Format};
use edp_raw::HighlightMode;
use edp_theme::{builtin_themes, Theme};
use std::path::PathBuf;

pub const USAGE: &str = "dùng: edp-auto <ảnh RAW hoặc thư mục>... --theme <id> --out <thư mục> [tùy chọn]
  --theme <id>                 chủ đề (bắt buộc); --list-themes in danh sách rồi thoát
  --format <danh sách>         jpeg, png8, png16, tiff16, webp ngăn bằng dấu phẩy (mặc định jpeg); đuôi tệp phải khác nhau
  --space <tên>                srgb (mặc định), display-p3, adobergb, prophoto, rec2020
  --jpeg-quality N             1 đến 100 (mặc định 92)
  --webp-quality N             1 đến 100 (mặc định 90)
  --preview-long-edge N        cạnh dài bản xem trước (mặc định 1280); --no-preview bỏ bản xem trước
  --with-baseline              thêm bản \"trước\" (chỉ chuẩn hóa phơi sáng)
  --no-skin                    không dùng model tỷ lệ da
  --models <thư mục>           thư mục có selfie_multiclass_256x256.onnx (mặc định: models; chỉ định rõ mà nạp lỗi thì dừng)
  --raw-cli <đường dẫn>        edp-raw-cli.exe (mặc định: biến EDP_RAW_CLI, rồi tệp cạnh edp-auto.exe)
  --highlight <chế độ>         clip, rebuild3 đến rebuild9 (mặc định rebuild7)
  --tile N                     cạnh tile render (mặc định 2048)
  --timeout-s N                giới hạn thời gian giải mã (mặc định 600)
  --max-memory-gb N            giới hạn bộ nhớ giải mã (mặc định 12)
  --tmp <thư mục>              nơi đặt tệp .f32 tạm (mặc định <out>/.edp-tmp)
  --overwrite                  ghi đè đầu ra đã có (mặc định: bỏ qua ảnh đã có đầu ra)
mã thoát: 0 đạt, 1 có ảnh lỗi, 2 lỗi môi trường (GPU, model, edp-raw-cli), 64 sai tham số";

#[derive(Clone, Debug)]
pub struct Cli {
    pub inputs: Vec<PathBuf>,
    pub theme: String,
    pub out: PathBuf,
    pub formats: Vec<Format>,
    pub space: ColorSpace,
    pub preview_long_edge: Option<u32>,
    pub with_baseline: bool,
    pub use_skin: bool,
    /// `None` khi `--no-skin`.
    pub models_dir: Option<PathBuf>,
    /// `true` khi người dùng truyền `--models` tường minh.
    pub models_required: bool,
    pub raw_cli: Option<PathBuf>,
    pub highlight: HighlightMode,
    pub tile: u32,
    pub timeout_s: u64,
    pub max_memory_gb: u64,
    pub tmp: Option<PathBuf>,
    pub overwrite: bool,
    pub list_themes: bool,
}

fn val(it: &mut std::slice::Iter<String>, name: &str) -> Result<String, String> {
    it.next().cloned().ok_or_else(|| format!("{name} thiếu giá trị"))
}

fn num<T: std::str::FromStr>(s: &str, name: &str) -> Result<T, String> {
    s.parse::<T>().map_err(|_| format!("{name} \"{s}\" không phải số hợp lệ"))
}

/// Phân tích tham số (không gồm tên chương trình). Lỗi là một dòng tiếng Việt; chương trình in kèm `USAGE` và thoát 64.
pub fn parse_args(args: &[String]) -> Result<Cli, String> {
    let (mut inputs, mut theme, mut out) = (Vec::<PathBuf>::new(), None::<String>, None::<PathBuf>);
    let (mut format_list, mut space_s) = ("jpeg".to_string(), "srgb".to_string());
    let (mut jq, mut wq) = (DEFAULT_JPEG_QUALITY as u32, DEFAULT_WEBP_QUALITY as u32);
    let (mut preview, mut no_preview) = (None::<u32>, false);
    let (mut with_baseline, mut no_skin, mut overwrite, mut list_themes) = (false, false, false, false);
    let (mut models, mut raw_cli, mut tmp) = (None::<PathBuf>, None::<PathBuf>, None::<PathBuf>);
    let mut highlight = HighlightMode::rebuild(7).expect("rebuild7 hợp lệ");
    let (mut tile, mut timeout_s, mut max_memory_gb) = (2048u32, 600u64, 12u64);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--theme" => theme = Some(val(&mut it, "--theme")?),
            "--out" => out = Some(PathBuf::from(val(&mut it, "--out")?)),
            "--format" => format_list = val(&mut it, "--format")?,
            "--space" => space_s = val(&mut it, "--space")?,
            "--jpeg-quality" => jq = num(&val(&mut it, "--jpeg-quality")?, "--jpeg-quality")?,
            "--webp-quality" => wq = num(&val(&mut it, "--webp-quality")?, "--webp-quality")?,
            "--preview-long-edge" => preview = Some(num(&val(&mut it, "--preview-long-edge")?, "--preview-long-edge")?),
            "--no-preview" => no_preview = true,
            "--with-baseline" => with_baseline = true,
            "--no-skin" => no_skin = true,
            "--models" => models = Some(PathBuf::from(val(&mut it, "--models")?)),
            "--raw-cli" => raw_cli = Some(PathBuf::from(val(&mut it, "--raw-cli")?)),
            "--highlight" => {
                let v = val(&mut it, "--highlight")?;
                highlight = v.parse::<HighlightMode>().map_err(|e| format!("--highlight \"{v}\": {e}"))?;
            }
            "--tile" => tile = num(&val(&mut it, "--tile")?, "--tile")?,
            "--timeout-s" => timeout_s = num(&val(&mut it, "--timeout-s")?, "--timeout-s")?,
            "--max-memory-gb" => max_memory_gb = num(&val(&mut it, "--max-memory-gb")?, "--max-memory-gb")?,
            "--tmp" => tmp = Some(PathBuf::from(val(&mut it, "--tmp")?)),
            "--overwrite" => overwrite = true,
            "--list-themes" => list_themes = true,
            s if s.starts_with("--") => return Err(format!("tùy chọn lạ: {s}")),
            _ => inputs.push(PathBuf::from(a)),
        }
    }
    if list_themes {
        return Ok(Cli {
            inputs,
            theme: String::new(),
            out: PathBuf::new(),
            formats: Vec::new(),
            space: ColorSpace::Srgb,
            preview_long_edge: None,
            with_baseline,
            use_skin: false,
            models_dir: None,
            models_required: false,
            raw_cli,
            highlight,
            tile,
            timeout_s,
            max_memory_gb,
            tmp,
            overwrite,
            list_themes: true,
        });
    }
    let theme = theme.ok_or("thiếu --theme (dùng --list-themes để xem danh sách)")?;
    let out = out.ok_or("thiếu --out")?;
    if inputs.is_empty() {
        return Err("thiếu ảnh RAW hoặc thư mục đầu vào".to_string());
    }
    if no_preview && preview.is_some() {
        return Err("--no-preview và --preview-long-edge không dùng cùng nhau".to_string());
    }
    if no_skin && models.is_some() {
        return Err("--no-skin và --models không dùng cùng nhau".to_string());
    }
    let preview_long_edge = if no_preview { None } else { Some(preview.unwrap_or(1280)) };
    if preview_long_edge == Some(0) {
        return Err("--preview-long-edge phải lớn hơn 0".to_string());
    }
    if tile == 0 {
        return Err("--tile phải lớn hơn 0".to_string());
    }
    if timeout_s == 0 || max_memory_gb == 0 {
        return Err("--timeout-s và --max-memory-gb phải lớn hơn 0".to_string());
    }
    let formats = parse_formats(&format_list, jq, wq)?;
    let space = parse_space(&space_s)?;
    check_combo(&formats, space)?;
    let (models_dir, models_required) = if no_skin { (None, false) } else { (Some(models.clone().unwrap_or_else(|| PathBuf::from("models"))), models.is_some()) };
    Ok(Cli {
        inputs,
        theme,
        out,
        formats,
        space,
        preview_long_edge,
        with_baseline,
        use_skin: !no_skin,
        models_dir,
        models_required,
        raw_cli,
        highlight,
        tile,
        timeout_s,
        max_memory_gb,
        tmp,
        overwrite,
        list_themes: false,
    })
}

/// Chủ đề có sẵn theo id; lỗi liệt kê các id hợp lệ.
pub fn validate_theme(id: &str) -> Result<Theme, String> {
    let themes = builtin_themes().map_err(|e| format!("không đọc được chủ đề có sẵn: {e}"))?;
    let ids: Vec<String> = themes.iter().map(|t| t.id.clone()).collect();
    themes.into_iter().find(|t| t.id == id).ok_or_else(|| format!("không có chủ đề \"{id}\" (có: {})", ids.join(", ")))
}
````

- [ ] **Bước 7: Tạo `crates/edp-auto/src/session.rs`:**

**Tạo `crates/edp-auto/src/session.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Phiên làm việc và xử lý từng ảnh (spec GĐ2e mục 3.1, 3.2): giải mã trong tiến trình con, phân tích và áp chủ đề, render nguyên độ phân giải theo tile,
//! xuất nhiều định dạng, bản xem trước, Recipe và báo cáo. Chỉ native; cần GPU NVIDIA qua Vulkan (ADR-009).
use crate::options::{extension, format_name, output_path, stem_of};
use crate::report::{build_report, OutputInfo, PreviewInfo, Status, SummaryRow, Timings};
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::{export, resize_linear, Chroma, ColorSpace, ExportMeta, ExportOptions, Format, Gps};
use edp_mask::SkinModel;
use edp_raw::{decode_isolated, DecodeOptions, HighlightMode, Limits, RawInfo};
use edp_theme::{auto_edit, auto_edit_with_skin, Theme, ThemeResult};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Tên tệp model tỷ lệ da trong thư mục model.
pub const MODEL_FILE: &str = "selfie_multiclass_256x256.onnx";
/// Bản xem trước: JPEG sRGB, chất lượng 85, 4:4:4, không progressive.
pub const PREVIEW_FORMAT: Format = Format::Jpeg { quality: 85, chroma: Chroma::C444, progressive: false };

#[derive(Debug, Clone, PartialEq)]
pub enum AutoError {
    Gpu(String),
    Model(String),
    Io(String),
}

impl std::fmt::Display for AutoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AutoError::Gpu(s) => write!(f, "không khởi tạo được GPU NVIDIA qua Vulkan: {s}"),
            AutoError::Model(s) => write!(f, "không nạp được model tỷ lệ da: {s}"),
            AutoError::Io(s) => write!(f, "lỗi tệp: {s}"),
        }
    }
}

impl std::error::Error for AutoError {}

pub struct SessionOptions {
    pub raw_cli: PathBuf,
    /// `None` = không dùng model da.
    pub models_dir: Option<PathBuf>,
    /// `true` thì nạp model lỗi là lỗi của phiên; `false` thì chạy tiếp không có `skin_fraction` và ghi chú.
    pub models_required: bool,
    pub tmp_dir: PathBuf,
}

pub struct Session {
    renderer: Renderer,
    skin: Option<SkinModel>,
    skin_note: Option<String>,
    raw_cli: PathBuf,
    tmp_dir: PathBuf,
}

pub struct Job {
    pub theme: Theme,
    pub out_dir: PathBuf,
    /// ít nhất một, đuôi tệp khác nhau (đã kiểm ở `parse_formats`)
    pub formats: Vec<Format>,
    pub space: ColorSpace,
    pub preview_long_edge: Option<u32>,
    pub with_baseline: bool,
    pub overwrite: bool,
    pub use_skin: bool,
    pub highlight: HighlightMode,
    pub tile: u32,
    pub limits: Limits,
}

pub struct Outcome {
    pub status: Status,
    pub stem: String,
    /// nội dung `report.json`
    pub report: Value,
    pub files: Vec<PathBuf>,
    pub summary: SummaryRow,
}

struct Fail {
    code: String,
    detail: String,
}

fn fail(code: &str, detail: impl ToString) -> Fail {
    Fail { code: code.to_string(), detail: detail.to_string() }
}

#[derive(Default)]
struct State {
    timings: Timings,
    source: Option<RawInfo>,
    peak: Option<u64>,
    theme_result: Option<ThemeResult>,
    outputs: Vec<OutputInfo>,
    preview: Option<PreviewInfo>,
    baseline: Option<PreviewInfo>,
    files: Vec<PathBuf>,
}

/// Mọi tệp mà một lần xử lý sẽ ghi cho `stem` (định dạng đã chọn, Recipe, báo cáo, bản xem trước, bản "trước").
pub fn planned_outputs(job: &Job, stem: &str) -> Vec<PathBuf> {
    let t = &job.theme.id;
    let mut v: Vec<PathBuf> = job.formats.iter().map(|f| output_path(&job.out_dir, stem, t, extension(f))).collect();
    v.push(output_path(&job.out_dir, stem, t, "recipe.json"));
    v.push(output_path(&job.out_dir, stem, t, "report.json"));
    if job.preview_long_edge.is_some() {
        v.push(output_path(&job.out_dir, stem, t, "preview.jpg"));
        if job.with_baseline {
            v.push(output_path(&job.out_dir, stem, t, "baseline.preview.jpg"));
        }
    }
    v
}

fn export_meta(i: &RawInfo) -> ExportMeta {
    ExportMeta {
        make: i.make.clone(),
        model: i.model.clone(),
        iso: i.iso,
        shutter_s: i.shutter_s,
        aperture: i.aperture,
        focal_length_mm: i.focal_length_mm,
        capture_time_unix: i.capture_time_unix,
        gps: i.gps.as_ref().map(|g| Gps { latitude: g.latitude, latitude_ref: g.latitude_ref, longitude: g.longitude, longitude_ref: g.longitude_ref, altitude: g.altitude }),
    }
}

fn read_f32_image(path: &Path, w: u32, h: u32) -> Result<ImageBuf, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data)
}

impl Session {
    /// Khởi tạo GPU và nạp model da một lần.
    pub fn new(o: &SessionOptions) -> Result<Session, AutoError> {
        let renderer = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).map_err(AutoError::Gpu)?;
        let (skin, skin_note) = match &o.models_dir {
            None => (None, None),
            Some(dir) => {
                let p = dir.join(MODEL_FILE);
                match SkinModel::load(&p) {
                    Ok(m) => (Some(m), None),
                    Err(e) if o.models_required => return Err(AutoError::Model(format!("{}: {e}", p.display()))),
                    Err(e) => (None, Some(format!("model da không nạp được ({e}); không có skin_fraction"))),
                }
            }
        };
        std::fs::create_dir_all(&o.tmp_dir).map_err(|e| AutoError::Io(format!("{}: {e}", o.tmp_dir.display())))?;
        Ok(Session { renderer, skin, skin_note, raw_cli: o.raw_cli.clone(), tmp_dir: o.tmp_dir.clone() })
    }

    /// `true` nếu phiên có model da.
    pub fn has_skin_model(&self) -> bool {
        self.skin.is_some()
    }

    /// Xử lý một ảnh; không panic (panic bên trong thành `Failed` với mã `AUTO_PANIC`).
    pub fn process(&mut self, input: &Path, job: &Job) -> Outcome {
        let total = Instant::now();
        let stem = stem_of(input);
        if !job.overwrite && planned_outputs(job, &stem).iter().any(|p| p.exists()) {
            let summary = SummaryRow {
                stem: stem.clone(),
                status: Status::SkippedExists,
                error_code: String::new(),
                formats: job.formats.iter().map(format_name).collect::<Vec<_>>().join(";"),
                width: 0,
                height: 0,
                skin_fraction: None,
                exposure_ev: None,
                wb_applied: None,
                total_seconds: 0.0,
            };
            return Outcome { status: Status::SkippedExists, stem, report: json!({"status": "skipped_exists"}), files: Vec::new(), summary };
        }
        let mut st = State::default();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run(input, &stem, job, &mut st)));
        let result = match r {
            Ok(r) => r,
            Err(p) => {
                let msg = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_else(|| "panic không rõ".to_string());
                Err(fail("AUTO_PANIC", msg))
            }
        };
        st.timings.total = total.elapsed().as_secs_f64();
        self.finish(&stem, job, st, result)
    }

    fn run(&mut self, input: &Path, stem: &str, job: &Job, st: &mut State) -> Result<(), Fail> {
        std::fs::create_dir_all(&job.out_dir).map_err(|e| fail("AUTO_IO", format!("{}: {e}", job.out_dir.display())))?;
        // 1. giải mã trong tiến trình con có giới hạn
        let t = Instant::now();
        let iso = decode_isolated(&self.raw_cli, input, &self.tmp_dir, &DecodeOptions::default().with_highlight(job.highlight), &job.limits)
            .map_err(|e| fail(e.code().unwrap_or("AUTO_IO"), e))?;
        st.peak = iso.peak_memory_bytes.into();
        st.source = Some(iso.info.clone());
        let read = read_f32_image(&iso.f32_path, iso.info.width, iso.info.height);
        let _ = std::fs::remove_file(&iso.f32_path);
        let _ = std::fs::remove_file(&iso.json_path);
        let image = read.map_err(|d| fail("AUTO_IO", d))?;
        st.timings.decode = t.elapsed().as_secs_f64();
        let info = iso.info;
        // 2. phân tích và chủ đề (tỷ lệ da nếu có model)
        let t = Instant::now();
        let use_model = job.use_skin && self.skin.is_some();
        let mut tr = if use_model {
            let m = self.skin.as_ref().expect("đã kiểm có model");
            auto_edit_with_skin(&image, &job.theme, |i, ev| m.estimate(i, ev).map(|e| e.skin_fraction).map_err(|e| e.to_string()))
        } else {
            auto_edit(&image, &job.theme)
        }
        .map_err(|e| fail("AUTO_ANALYZE", e))?;
        if job.use_skin && !use_model {
            if let Some(n) = &self.skin_note {
                tr.notes.push(n.clone());
            }
        }
        st.timings.analyze = t.elapsed().as_secs_f64();
        let recipe = tr.recipe.clone();
        let ev = tr.analysis.exposure_ev;
        st.theme_result = Some(tr);
        let recipe_path = output_path(&job.out_dir, stem, &job.theme.id, "recipe.json");
        std::fs::write(&recipe_path, serde_json::to_string_pretty(&recipe).map_err(|e| fail("AUTO_IO", e))?).map_err(|e| fail("AUTO_IO", e))?;
        st.files.push(recipe_path);
        // 3. render nguyên độ phân giải theo tile rồi xuất từng định dạng
        let meta = export_meta(&info);
        let t = Instant::now();
        let rendered = pollster::block_on(self.renderer.render_tiled_with(&recipe, None, &image, job.tile, job.tile, RenderOpts { scale: 1.0, output: job.space })).map_err(|e| fail("AUTO_RENDER", e))?;
        st.timings.render = t.elapsed().as_secs_f64();
        let t = Instant::now();
        for f in &job.formats {
            let bytes = export(&rendered, &meta, &ExportOptions { format: *f, color_space: job.space }).map_err(|e| fail(e.code(), e))?;
            let path = output_path(&job.out_dir, stem, &job.theme.id, extension(f));
            std::fs::write(&path, &bytes).map_err(|e| fail("AUTO_IO", format!("{}: {e}", path.display())))?;
            st.outputs.push(OutputInfo {
                format: format_name(f).to_string(),
                color_space: job.space.name().to_string(),
                width: rendered.width,
                height: rendered.height,
                bytes: bytes.len() as u64,
                file: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            });
            st.files.push(path);
        }
        drop(rendered);
        st.timings.export = t.elapsed().as_secs_f64();
        // 4. bản xem trước (và bản "trước")
        if let Some(n) = job.preview_long_edge {
            let t = Instant::now();
            let long = image.width.max(image.height);
            let n = n.min(long);
            let small = resize_linear(&image, n).map_err(|e| fail("AUTO_PREVIEW", e))?;
            let scale = n as f64 / long as f64;
            let p = output_path(&job.out_dir, stem, &job.theme.id, "preview.jpg");
            st.preview = Some(self.render_preview(&recipe, &small, scale, &meta, &p)?);
            st.files.push(p);
            if job.with_baseline {
                let base = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev}}}}}"#)).map_err(|e| fail("AUTO_PREVIEW", e))?;
                let p = output_path(&job.out_dir, stem, &job.theme.id, "baseline.preview.jpg");
                st.baseline = Some(self.render_preview(&base, &small, scale, &meta, &p)?);
                st.files.push(p);
            }
            st.timings.preview = t.elapsed().as_secs_f64();
        }
        drop(image);
        Ok(())
    }

    fn render_preview(&mut self, recipe: &Recipe, small: &ImageBuf, scale: f64, meta: &ExportMeta, path: &Path) -> Result<PreviewInfo, Fail> {
        let out = pollster::block_on(self.renderer.render_with(recipe, None, small, RenderOpts { scale, output: ColorSpace::Srgb })).map_err(|e| fail("AUTO_RENDER", e))?;
        let bytes = export(&out, meta, &ExportOptions { format: PREVIEW_FORMAT, color_space: ColorSpace::Srgb }).map_err(|e| fail(e.code(), e))?;
        std::fs::write(path, &bytes).map_err(|e| fail("AUTO_IO", format!("{}: {e}", path.display())))?;
        Ok(PreviewInfo { file: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), width: out.width, height: out.height, bytes: bytes.len() as u64 })
    }

    fn finish(&mut self, stem: &str, job: &Job, st: State, result: Result<(), Fail>) -> Outcome {
        let status = if result.is_ok() { Status::Ok } else { Status::Failed };
        let (rules, notes, clamped, analysis) = match &st.theme_result {
            Some(t) => (t.rules.as_slice(), t.notes.as_slice(), t.clamped.as_slice(), Some(&t.analysis)),
            None => (&[][..], &[][..], &[][..], None),
        };
        let err = result.as_ref().err().map(|f| (f.code.as_str(), f.detail.as_str()));
        let report = build_report(&crate::report::ReportInput {
            status,
            theme_id: &job.theme.id,
            theme_version: job.theme.version,
            source: st.source.as_ref(),
            peak_memory_bytes: st.peak,
            analysis,
            rules,
            notes,
            clamped,
            outputs: &st.outputs,
            preview: st.preview.as_ref(),
            baseline_preview: st.baseline.as_ref(),
            timings: &st.timings,
            error: err,
        });
        let mut files = st.files.clone();
        let rp = output_path(&job.out_dir, stem, &job.theme.id, "report.json");
        if std::fs::create_dir_all(&job.out_dir).is_ok() && std::fs::write(&rp, serde_json::to_string_pretty(&report).unwrap_or_default()).is_ok() {
            files.push(rp);
        }
        let summary = SummaryRow {
            stem: stem.to_string(),
            status,
            error_code: err.map(|e| e.0.to_string()).unwrap_or_default(),
            formats: job.formats.iter().map(format_name).collect::<Vec<_>>().join(";"),
            width: st.source.as_ref().map_or(0, |i| i.width),
            height: st.source.as_ref().map_or(0, |i| i.height),
            skin_fraction: analysis.and_then(|a| a.skin_fraction),
            exposure_ev: analysis.map(|a| a.exposure_ev),
            wb_applied: analysis.map(|a| a.wb.applied),
            total_seconds: st.timings.total,
        };
        Outcome { status, stem: stem.to_string(), report, files, summary }
    }
}
````

- [ ] **Bước 8: Tạo `crates/edp-auto/src/lib.rs`:**

**Tạo `crates/edp-auto/src/lib.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! `edp-auto`: đường auto-edit trọn gói (spec GĐ2e, `docs/superpowers/specs/2026-11-14-edp-gd2e-auto-edit-cli-design.md`).
//! Nối các crate đã có: giải mã RAW (`edp-raw`) → phân tích, chủ đề, tỷ lệ da (`edp-analyze`, `edp-theme`, `edp-mask`) → render nguyên độ phân giải
//! (`edp-engine`) → xuất nhiều định dạng (`edp-export`), kèm bản xem trước, Recipe JSON và báo cáo. Chỉ native; cần GPU NVIDIA qua Vulkan.
pub mod cli;
pub mod discover;
pub mod options;
pub mod report;
pub mod session;

pub use cli::{parse_args, validate_theme, Cli, USAGE};
pub use discover::{discover_inputs, RAW_EXTS};
pub use options::{check_combo, extension, format_name, output_path, parse_formats, parse_space, stem_collisions, stem_of};
pub use report::{build_report, summary_csv, OutputInfo, PreviewInfo, ReportInput, Status, SummaryRow, Timings};
pub use session::{planned_outputs, AutoError, Job, Outcome, Session, SessionOptions, MODEL_FILE};
````

- [ ] **Bước 9: Tạo `crates/edp-auto/src/main.rs`:**

**Tạo `crates/edp-auto/src/main.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Chương trình `edp-auto` (spec GĐ2e mục 3.4, 3.5). Mã thoát: 0 đạt, 1 có ảnh lỗi, 2 lỗi môi trường, 64 sai tham số.
use edp_auto::*;
use edp_raw::Limits;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

fn resolve_raw_cli(opt: &Option<PathBuf>) -> Result<PathBuf, String> {
    let p = match opt {
        Some(p) => p.clone(),
        None => match std::env::var_os("EDP_RAW_CLI") {
            Some(v) => PathBuf::from(v),
            None => std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("edp-raw-cli.exe"))).unwrap_or_else(|| PathBuf::from("edp-raw-cli.exe")),
        },
    };
    if p.is_file() {
        Ok(p)
    } else {
        Err(format!("không thấy edp-raw-cli tại {} (dùng --raw-cli hoặc biến EDP_RAW_CLI)", p.display()))
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = match parse_args(&args) {
        Ok(c) => c,
        Err(m) => {
            eprintln!("lỗi tham số: {m}\n{USAGE}");
            return ExitCode::from(64);
        }
    };
    if cli.list_themes {
        match edp_theme::builtin_themes() {
            Ok(ts) => ts.iter().for_each(|t| println!("{}", t.id)),
            Err(e) => {
                eprintln!("không đọc được chủ đề: {e}");
                return ExitCode::from(2);
            }
        }
        return ExitCode::SUCCESS;
    }
    let theme = match validate_theme(&cli.theme) {
        Ok(t) => t,
        Err(m) => {
            eprintln!("lỗi tham số: {m}");
            return ExitCode::from(64);
        }
    };
    let inputs = match discover_inputs(&cli.inputs) {
        Ok(v) => v,
        Err(m) => {
            eprintln!("lỗi đầu vào: {m}");
            return ExitCode::from(64);
        }
    };
    if let Err(e) = std::fs::create_dir_all(&cli.out) {
        eprintln!("lỗi tham số: không tạo được thư mục ra {}: {e}", cli.out.display());
        return ExitCode::from(64);
    }
    let raw_cli = match resolve_raw_cli(&cli.raw_cli) {
        Ok(p) => p,
        Err(m) => {
            eprintln!("lỗi môi trường: {m}");
            return ExitCode::from(2);
        }
    };
    let tmp_dir = cli.tmp.clone().unwrap_or_else(|| cli.out.join(".edp-tmp"));
    let mut session = match Session::new(&SessionOptions { raw_cli, models_dir: cli.models_dir.clone(), models_required: cli.models_required, tmp_dir: tmp_dir.clone() }) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("lỗi môi trường: {e}");
            return ExitCode::from(2);
        }
    };
    if cli.use_skin && !session.has_skin_model() {
        eprintln!("cảnh báo: không có model tỷ lệ da, luật protect-skin bị bỏ qua (xem ghi chú trong báo cáo)");
    }
    let job = Job {
        theme,
        out_dir: cli.out.clone(),
        formats: cli.formats.clone(),
        space: cli.space,
        preview_long_edge: cli.preview_long_edge,
        with_baseline: cli.with_baseline,
        overwrite: cli.overwrite,
        use_skin: cli.use_skin,
        highlight: cli.highlight,
        tile: cli.tile,
        limits: Limits { timeout: Duration::from_secs(cli.timeout_s), max_memory: Some(cli.max_memory_gb * 1024 * 1024 * 1024) },
    };
    let collisions = stem_collisions(&inputs);
    let mut rows = Vec::new();
    let mut failed = 0usize;
    let n = inputs.len();
    for (i, input) in inputs.iter().enumerate() {
        let out = if collisions.contains(&i) {
            let stem = stem_of(input);
            let report = serde_json::json!({"status": "failed", "error": {"code": "AUTO_OUTPUT_COLLISION", "detail": "tên tệp trùng với một ảnh đứng trước trong lô"}});
            let summary = SummaryRow {
                stem: stem.clone(),
                status: Status::Failed,
                error_code: "AUTO_OUTPUT_COLLISION".to_string(),
                formats: job.formats.iter().map(format_name).collect::<Vec<_>>().join(";"),
                width: 0,
                height: 0,
                skin_fraction: None,
                exposure_ev: None,
                wb_applied: None,
                total_seconds: 0.0,
            };
            Outcome { status: Status::Failed, stem, report, files: Vec::new(), summary }
        } else {
            session.process(input, &job)
        };
        let detail = match out.status {
            Status::Ok => format!("{:.1} s", out.summary.total_seconds),
            Status::SkippedExists => "đã có đầu ra, bỏ qua".to_string(),
            Status::Failed => format!("LỖI {}", out.summary.error_code),
        };
        println!("[{}/{}] {}: {} ({})", i + 1, n, out.stem, out.status.as_str(), detail);
        if out.status == Status::Failed {
            failed += 1;
        }
        rows.push(out.summary);
    }
    let csv_path = cli.out.join("summary.csv");
    if let Err(e) = std::fs::write(&csv_path, summary_csv(&rows)) {
        eprintln!("không ghi được {}: {e}", csv_path.display());
        return ExitCode::from(2);
    }
    println!("xong: {} ảnh, {} lỗi; {}", n, failed, csv_path.display());
    if failed > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
````

- [ ] **Bước 10: Tạo `crates/edp-auto/tests/options.rs`:**

**Tạo `crates/edp-auto/tests/options.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Test thuần của `edp-auto`: định dạng, không gian màu, tên tệp, va chạm tên (spec GĐ2e mục 3.6 điểm 1).
use edp_auto::*;
use edp_export::{Chroma, ColorSpace, Format};
use std::path::PathBuf;

#[test]
fn default_format_list_is_jpeg_92_444_progressive() {
    let f = parse_formats("jpeg", 92, 90).unwrap();
    assert_eq!(f, vec![Format::Jpeg { quality: 92, chroma: Chroma::C444, progressive: true }]);
    assert_eq!(format_name(&f[0]), "jpeg");
    assert_eq!(extension(&f[0]), "jpg");
}

#[test]
fn several_formats_keep_order_and_qualities() {
    let f = parse_formats("jpeg, webp ,tiff16,png16", 80, 70).unwrap();
    let names: Vec<&str> = f.iter().map(format_name).collect();
    assert_eq!(names, ["jpeg", "webp", "tiff16", "png16"]);
    assert_eq!(f[0], Format::Jpeg { quality: 80, chroma: Chroma::C444, progressive: true });
    assert_eq!(f[1], Format::Webp { quality: 70 });
    let exts: Vec<&str> = f.iter().map(extension).collect();
    assert_eq!(exts, ["jpg", "webp", "tif", "png"]);
    assert_eq!(format_name(&parse_formats("png8", 92, 90).unwrap()[0]), "png8");
}

#[test]
fn bad_format_lists_are_rejected_with_a_reason() {
    for (list, want) in [("", "rỗng"), ("jpeg,,webp", "rỗng"), ("gif", "gif"), ("jpeg,jpeg", "hai lần"), ("png8,png16", ".png"), ("png16,png8", ".png")] {
        let e = parse_formats(list, 92, 90).unwrap_err();
        assert!(e.contains(want), "{list:?}: {e}");
    }
    assert!(parse_formats("jpeg", 0, 90).unwrap_err().contains("--jpeg-quality"));
    assert!(parse_formats("jpeg", 92, 101).unwrap_err().contains("--webp-quality"));
    assert!(parse_formats("jpeg", 1, 100).is_ok());
}

#[test]
fn color_spaces_parse_and_combinations_are_checked() {
    for (s, want) in [("srgb", ColorSpace::Srgb), ("p3", ColorSpace::DisplayP3), ("display-p3", ColorSpace::DisplayP3), ("adobergb", ColorSpace::AdobeRgb), ("prophoto", ColorSpace::ProPhoto), ("rec2020", ColorSpace::Rec2020)] {
        assert_eq!(parse_space(s).unwrap(), want, "{s}");
    }
    assert!(parse_space("xyz").unwrap_err().contains("xyz"));
    let jpeg_webp = parse_formats("jpeg,webp", 92, 90).unwrap();
    let sixteen = parse_formats("tiff16,png16", 92, 90).unwrap();
    assert!(check_combo(&jpeg_webp, ColorSpace::DisplayP3).is_ok());
    assert!(check_combo(&jpeg_webp, ColorSpace::ProPhoto).unwrap_err().contains("jpeg"));
    assert!(check_combo(&sixteen, ColorSpace::ProPhoto).is_ok() && check_combo(&sixteen, ColorSpace::Rec2020).is_ok());
    assert!(check_combo(&parse_formats("png8", 92, 90).unwrap(), ColorSpace::Rec2020).is_err());
    assert!(check_combo(&parse_formats("jpeg,tiff16", 92, 90).unwrap(), ColorSpace::Rec2020).is_err(), "một định dạng không hợp lệ là đủ để từ chối");
}

#[test]
fn stems_output_paths_and_collisions() {
    assert_eq!(stem_of(std::path::Path::new("x/DSC 0995.NEF")), "DSC 0995");
    assert_eq!(output_path(std::path::Path::new("out"), "a b", "neutral-muse", "preview.jpg"), PathBuf::from("out").join("a b.neutral-muse.preview.jpg"));
    let v = [PathBuf::from("a/X.arw"), PathBuf::from("b/x.ARW"), PathBuf::from("c/y.nef"), PathBuf::from("d/Y.cr2")];
    assert_eq!(stem_collisions(&v), vec![1, 3]);
    assert!(stem_collisions(&[PathBuf::from("a/x.arw"), PathBuf::from("a/y.arw")]).is_empty());
}
````

- [ ] **Bước 11: Tạo `crates/edp-auto/tests/discover.rs`:**

**Tạo `crates/edp-auto/tests/discover.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Test quét đầu vào (spec GĐ2e mục 3.4).
use edp_auto::*;
use std::path::PathBuf;

fn fresh(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("edp_auto_discover_{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn directory_scan_is_flat_filtered_by_extension_and_sorted() {
    let d = fresh("scan");
    for n in ["b.ARW", "a.nef", "C.cr2", "d.cr3", "e.jpg", "f.txt", "g.dng"] {
        std::fs::write(d.join(n), b"x").unwrap();
    }
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("sub").join("h.nef"), b"x").unwrap();
    let got = discover_inputs(&[d.clone()]).unwrap();
    let names: Vec<String> = got.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["a.nef", "b.ARW", "C.cr2", "d.cr3"], "không đệ quy, không .jpg .txt .dng, sắp theo tên không phân biệt hoa thường");
}

#[test]
fn explicit_files_are_kept_and_errors_are_reported() {
    let d = fresh("files");
    std::fs::write(d.join("z.jpg"), b"x").unwrap();
    std::fs::write(d.join("a.nef"), b"x").unwrap();
    let got = discover_inputs(&[d.join("z.jpg"), d.clone()]).unwrap();
    assert_eq!(got.len(), 2, "tệp chỉ định tường minh được giữ dù đuôi lạ; thư mục thêm a.nef");
    assert!(discover_inputs(&[d.join("khong_co.nef")]).unwrap_err().contains("không tìm thấy"));
    let empty = fresh("empty");
    assert!(discover_inputs(&[empty]).unwrap_err().contains("không có ảnh RAW"));
    assert!(is_raw_ext_list_ok());
}

fn is_raw_ext_list_ok() -> bool {
    RAW_EXTS == ["nef", "arw", "cr2", "cr3"]
}
````

- [ ] **Bước 12: Tạo `crates/edp-auto/tests/cli.rs`:**

**Tạo `crates/edp-auto/tests/cli.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Test phân tích dòng lệnh (spec GĐ2e mục 3.4, 3.5).
use edp_auto::*;
use edp_export::{Chroma, ColorSpace, Format};
use std::path::PathBuf;

fn args(s: &[&str]) -> Vec<String> {
    s.iter().map(|x| x.to_string()).collect()
}

#[test]
fn defaults_match_the_spec() {
    let c = parse_args(&args(&["x.nef", "--theme", "neutral-muse", "--out", "out"])).unwrap();
    assert_eq!(c.inputs, vec![PathBuf::from("x.nef")]);
    assert_eq!((c.theme.as_str(), c.out.clone()), ("neutral-muse", PathBuf::from("out")));
    assert_eq!(c.formats, vec![Format::Jpeg { quality: 92, chroma: Chroma::C444, progressive: true }]);
    assert_eq!(c.space, ColorSpace::Srgb);
    assert_eq!((c.preview_long_edge, c.with_baseline, c.use_skin, c.overwrite), (Some(1280), false, true, false));
    assert_eq!((c.models_dir.clone(), c.models_required), (Some(PathBuf::from("models")), false));
    assert_eq!((c.tile, c.timeout_s, c.max_memory_gb), (2048, 600, 12));
    assert_eq!(c.highlight.name(), "rebuild7");
    assert!(c.raw_cli.is_none() && c.tmp.is_none() && !c.list_themes);
}

#[test]
fn every_option_is_read() {
    let c = parse_args(&args(&[
        "a.nef", "dir", "--theme", "elegant", "--out", "o", "--format", "jpeg,webp,tiff16", "--space", "display-p3", "--jpeg-quality", "80", "--webp-quality", "70", "--no-preview", "--with-baseline",
        "--models", "m", "--tile", "1024", "--overwrite", "--highlight", "clip", "--tmp", "tt", "--raw-cli", "r.exe", "--timeout-s", "30", "--max-memory-gb", "4",
    ]))
    .unwrap();
    assert_eq!(c.inputs.len(), 2);
    assert_eq!(c.formats.len(), 3);
    assert_eq!(c.formats[0], Format::Jpeg { quality: 80, chroma: Chroma::C444, progressive: true });
    assert_eq!(c.formats[1], Format::Webp { quality: 70 });
    assert_eq!(c.space, ColorSpace::DisplayP3);
    assert_eq!((c.preview_long_edge, c.with_baseline, c.overwrite), (None, true, true));
    assert_eq!((c.models_dir.clone(), c.models_required), (Some(PathBuf::from("m")), true));
    assert_eq!((c.tile, c.timeout_s, c.max_memory_gb), (1024, 30, 4));
    assert_eq!(c.highlight.name(), "clip");
    assert_eq!((c.tmp.clone(), c.raw_cli.clone()), (Some(PathBuf::from("tt")), Some(PathBuf::from("r.exe"))));
    let c = parse_args(&args(&["a.nef", "--theme", "t", "--out", "o", "--no-skin", "--preview-long-edge", "800"])).unwrap();
    assert_eq!((c.use_skin, c.models_dir.clone(), c.preview_long_edge), (false, None, Some(800)));
}

#[test]
fn invalid_command_lines_are_rejected_with_a_reason() {
    let ok = ["a.nef", "--theme", "t", "--out", "o"];
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (vec!["a.nef", "--out", "o"], "--theme"),
        (vec!["a.nef", "--theme", "t"], "--out"),
        (vec!["--theme", "t", "--out", "o"], "đầu vào"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--format", "png8,png16"], ".png"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--format", "jpeg", "--space", "prophoto"], "jpeg"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--space", "xyz"], "xyz"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--no-preview", "--preview-long-edge", "800"], "--no-preview"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--no-skin", "--models", "m"], "--no-skin"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--tile", "0"], "--tile"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--tile", "abc"], "--tile"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--jpeg-quality", "0"], "--jpeg-quality"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--preview-long-edge", "0"], "--preview-long-edge"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--timeout-s", "0"], "--timeout-s"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--highlight", "rebuild2"], "--highlight"),
        (vec!["a.nef", "--theme", "t", "--out", "o", "--bogus"], "--bogus"),
        (vec!["a.nef", "--theme"], "--theme"),
    ];
    for (a, want) in cases {
        let e = parse_args(&args(&a)).unwrap_err();
        assert!(e.contains(want), "{a:?}: {e}");
    }
    assert!(parse_args(&args(&ok)).is_ok());
}

#[test]
fn list_themes_and_theme_validation() {
    let c = parse_args(&args(&["--list-themes"])).unwrap();
    assert!(c.list_themes);
    assert_eq!(validate_theme("neutral-muse").unwrap().id, "neutral-muse");
    let e = validate_theme("khong-co").unwrap_err();
    assert!(e.contains("khong-co") && e.contains("neutral-muse") && e.contains("studio-pro"), "{e}");
    assert!(USAGE.contains("--format") && USAGE.contains("mã thoát"));
}
````

- [ ] **Bước 13: Tạo `crates/edp-auto/tests/report.rs`:**

**Tạo `crates/edp-auto/tests/report.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Test báo cáo và `summary.csv` (spec GĐ2e mục 3.3, 3.6 điểm 1): khóa bắt buộc, không số seri, không GPS.
use edp_analyze::{analyze, NormalizeParams};
use edp_auto::report::{csv_field, SUMMARY_HEADER};
use edp_auto::*;
use edp_core::ImageBuf;
use edp_raw::RawInfo;

fn raw_info(with_gps: bool) -> RawInfo {
    let gps = if with_gps { r#"{"latitude":[10.0,20.0,30.0],"latitude_ref":"N","longitude":[106.0,40.0,10.0],"longitude_ref":"E","altitude":5.0}"# } else { "null" };
    let j = format!(
        r#"{{"make":"Sony","model":"ILCE-7RM3","iso":100.0,"shutter_s":0.004,"aperture":2.8,"focal_length_mm":85.0,"capture_time_unix":1667376834,"gps":{gps},"width":5320,"height":7968,
        "orientation_flip":5,"wb_camera_mul":[3072.0,1024.0,1360.0,1024.0],"black_level":0,"white_level_data_max":15871,"white_level_max":15871,
        "cam_xyz":[[0.664,-0.1847,-0.0503],[-0.5238,1.301,0.2474],[-0.0993,0.1673,0.6527],[0.0,0.0,0.0]],"decoder":"unpacked_load_raw()","libraw_version":"0.22.3-Release",
        "saturated_fraction":0.0028,"decode_params":"wb=camera","highlight_mode":"rebuild7","highlight_gain":1.0}}"#
    );
    serde_json::from_str(&j).expect("RawInfo hợp lệ")
}

fn analysis() -> edp_analyze::Analysis {
    let mut data = Vec::new();
    for y in 0..48u32 {
        for x in 0..64u32 {
            let t = (x + y) as f32 / 112.0;
            data.extend_from_slice(&[0.02 + 0.5 * t, 0.015 + 0.3 * t * t, 0.01 + 0.2 * (1.0 - t)]);
        }
    }
    let mut a = analyze(&ImageBuf::new(64, 48, data).unwrap(), &NormalizeParams::default()).unwrap();
    a.skin_fraction = Some(0.1234);
    a
}

fn outputs() -> Vec<OutputInfo> {
    vec![OutputInfo { format: "jpeg".into(), color_space: "srgb".into(), width: 5320, height: 7968, bytes: 123456, file: "a.neutral-muse.jpg".into() }]
}

#[test]
fn ok_report_has_every_key_and_no_gps_or_serial() {
    let info = raw_info(true);
    let a = analysis();
    let t = Timings { decode: 1.5, analyze: 2.0, render: 3.0, export: 4.0, preview: 0.5, total: 11.0 };
    let prev = PreviewInfo { file: "a.neutral-muse.preview.jpg".into(), width: 853, height: 1280, bytes: 99 };
    let notes = vec!["ghi chú".to_string()];
    let r = build_report(&ReportInput {
        status: Status::Ok,
        theme_id: "neutral-muse",
        theme_version: 1,
        source: Some(&info),
        peak_memory_bytes: Some(1_000_000),
        analysis: Some(&a),
        rules: &[],
        notes: &notes,
        clamped: &[],
        outputs: &outputs(),
        preview: Some(&prev),
        baseline_preview: None,
        timings: &t,
        error: None,
    });
    for k in ["status", "theme", "source", "decode", "analysis", "rules", "notes", "clamped", "outputs", "preview", "baseline_preview", "timings_seconds", "error"] {
        assert!(r.get(k).is_some(), "thiếu khóa {k}");
    }
    assert_eq!(r["status"], "ok");
    assert_eq!((r["theme"]["id"].as_str(), r["theme"]["version"].as_u64()), (Some("neutral-muse"), Some(1)));
    assert_eq!((r["source"]["make"].as_str(), r["source"]["width"].as_u64(), r["source"]["height"].as_u64()), (Some("Sony"), Some(5320), Some(7968)));
    assert_eq!(r["decode"]["highlight_mode"], "rebuild7");
    assert_eq!(r["decode"]["peak_memory_bytes"].as_u64(), Some(1_000_000));
    assert_eq!(r["analysis"]["skin_fraction"].as_f64(), Some(0.1234));
    assert!(r["analysis"]["wb"]["reason"].is_string() && r["analysis"]["exposure_ev"].is_number());
    assert_eq!(r["outputs"][0]["bytes"].as_u64(), Some(123456));
    assert_eq!(r["preview"]["height"].as_u64(), Some(1280));
    assert!(r["baseline_preview"].is_null() && r["error"].is_null());
    assert_eq!(r["timings_seconds"]["total"].as_f64(), Some(11.0));
    let text = serde_json::to_string(&r).unwrap().to_lowercase();
    for bad in ["gps", "latitude", "longitude", "serial", "altitude"] {
        assert!(!text.contains(bad), "báo cáo không được chứa {bad}");
    }
}

#[test]
fn failed_report_carries_the_error_and_tolerates_missing_parts() {
    let t = Timings::default();
    let r = build_report(&ReportInput {
        status: Status::Failed,
        theme_id: "elegant",
        theme_version: 2,
        source: None,
        peak_memory_bytes: None,
        analysis: None,
        rules: &[],
        notes: &[],
        clamped: &[],
        outputs: &[],
        preview: None,
        baseline_preview: None,
        timings: &t,
        error: Some(("RAW_UNSUPPORTED", "không đọc được")),
    });
    assert_eq!(r["status"], "failed");
    assert_eq!((r["error"]["code"].as_str(), r["error"]["detail"].as_str()), (Some("RAW_UNSUPPORTED"), Some("không đọc được")));
    assert!(r["source"].is_null() && r["decode"].is_null() && r["analysis"].is_null());
    assert_eq!(r["outputs"].as_array().unwrap().len(), 0);
}

#[test]
fn summary_csv_has_header_rows_and_quoting() {
    assert_eq!(csv_field("plain"), "plain");
    assert_eq!(csv_field("a,b \"c\""), "\"a,b \"\"c\"\"\"");
    let rows = vec![
        SummaryRow { stem: "x01".into(), status: Status::Ok, error_code: String::new(), formats: "jpeg;webp".into(), width: 5320, height: 7968, skin_fraction: Some(0.0378), exposure_ev: Some(1.259), wb_applied: Some(true), total_seconds: 61.234 },
        SummaryRow { stem: "a,b".into(), status: Status::Failed, error_code: "RAW_UNSUPPORTED".into(), formats: "jpeg".into(), width: 0, height: 0, skin_fraction: None, exposure_ev: None, wb_applied: None, total_seconds: 0.2 },
        SummaryRow { stem: "s".into(), status: Status::SkippedExists, error_code: String::new(), formats: "jpeg".into(), width: 0, height: 0, skin_fraction: None, exposure_ev: None, wb_applied: None, total_seconds: 0.0 },
    ];
    let csv = summary_csv(&rows);
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines[0], SUMMARY_HEADER);
    assert_eq!(lines[1], "x01,ok,,jpeg;webp,5320,7968,0.037800,1.2590,true,61.2");
    assert_eq!(lines[2], "\"a,b\",failed,RAW_UNSUPPORTED,jpeg,0,0,,,,0.2");
    assert_eq!(lines[3], "s,skipped_exists,,jpeg,0,0,,,,0.0");
    assert!(csv.ends_with('\n') && !csv.contains('\r'));
    assert_eq!(Status::Ok.as_str(), "ok");
}
````

- [ ] **Bước 14: Tạo `crates/edp-auto/tests/planned.rs`:**

**Tạo `crates/edp-auto/tests/planned.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Test danh sách tệp đầu ra dự kiến (cơ sở của quy tắc "bỏ qua nếu đã có", spec GĐ2e mục 3.2 bước 1). Không cần GPU hay RAW.
use edp_auto::*;
use edp_raw::{HighlightMode, Limits};
use std::path::PathBuf;
use std::time::Duration;

fn job(formats: &str, preview: Option<u32>, baseline: bool) -> Job {
    Job {
        theme: validate_theme("neutral-muse").unwrap(),
        out_dir: PathBuf::from("out"),
        formats: parse_formats(formats, 92, 90).unwrap(),
        space: parse_space("srgb").unwrap(),
        preview_long_edge: preview,
        with_baseline: baseline,
        overwrite: false,
        use_skin: true,
        highlight: HighlightMode::rebuild(7).unwrap(),
        tile: 2048,
        limits: Limits { timeout: Duration::from_secs(10), max_memory: None },
    }
}

fn names(j: &Job, stem: &str) -> Vec<String> {
    planned_outputs(j, stem).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect()
}

#[test]
fn planned_outputs_follow_the_selected_formats_and_previews() {
    assert_eq!(
        names(&job("jpeg,webp", Some(1280), true), "x01"),
        ["x01.neutral-muse.jpg", "x01.neutral-muse.webp", "x01.neutral-muse.recipe.json", "x01.neutral-muse.report.json", "x01.neutral-muse.preview.jpg", "x01.neutral-muse.baseline.preview.jpg"]
    );
    assert_eq!(names(&job("tiff16", Some(1280), false), "a b"), ["a b.neutral-muse.tif", "a b.neutral-muse.recipe.json", "a b.neutral-muse.report.json", "a b.neutral-muse.preview.jpg"]);
    assert_eq!(names(&job("png8", None, true), "p"), ["p.neutral-muse.png", "p.neutral-muse.recipe.json", "p.neutral-muse.report.json"], "không có bản xem trước thì không có bản trước");
}
````

- [ ] **Bước 15: Test** (chạy nền; lần build đầu khoảng 8 đến 10 phút). `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo test -p edp-auto --test options --test discover --test cli --test report --test planned -j 2 -- --test-threads=1`. Kỳ vọng: năm binary `test result: ok`; tổng **15** test đạt (`options` 5, `discover` 2, `cli` 4, `report` 3, `planned` 1), không `warning`. Rồi `cargo build -p edp-auto -j 2` (kỳ vọng `Finished`, không `warning`).

- [ ] **Bước 16: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, thời gian build, mọi bất thường. Controller sẽ so từng byte với bản đã kiểm chứng.


---

### Task 2: test tích hợp `Session::process` (GPU, RAW, model)

**Giao diện:** Consumes: Task 1. Produces: `crates/edp-auto/tests/session.rs` (3 test). Test cần GPU NVIDIA qua Vulkan, biến `EDP_RAW_SAMPLES` (thư mục `spikes\samples`, tệp `DSC_0995.NEF`), `edp-raw-cli.exe` (cạnh binary test trong `target\debug` hoặc biến `EDP_RAW_CLI`) và `models\selfie_multiclass_256x256.onnx`; thiếu thì test HỎNG, không bỏ qua.

- [ ] **Bước 1: Tạo `crates/edp-auto/tests/session.rs`:**

**Tạo `crates/edp-auto/tests/session.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Test tích hợp `Session::process` (spec GĐ2e mục 3.6 điểm 2): cần GPU NVIDIA qua Vulkan, mẫu RAW (`EDP_RAW_SAMPLES`, tệp `DSC_0995.NEF` của S-1),
//! `edp-raw-cli` (biến `EDP_RAW_CLI` hoặc `edp-raw-cli.exe` trong `target/<cấu hình>`) và `models/selfie_multiclass_256x256.onnx`.
//! Thiếu bất kỳ thứ nào thì test HỎNG (không bỏ qua im lặng). `edp-raw-cli` cần `E:\msys64\mingw64\bin` trong PATH để chạy.
use edp_auto::*;
use edp_core::Recipe;
use edp_raw::{HighlightMode, Limits};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn raw_cli() -> PathBuf {
    if let Some(p) = std::env::var_os("EDP_RAW_CLI") {
        return PathBuf::from(p);
    }
    let exe = std::env::current_exe().unwrap();
    exe.parent().unwrap().parent().unwrap().join("edp-raw-cli.exe")
}

fn sample() -> PathBuf {
    let d = std::env::var_os("EDP_RAW_SAMPLES").expect("đặt EDP_RAW_SAMPLES tới thư mục mẫu RAW");
    let p = PathBuf::from(d).join("DSC_0995.NEF");
    assert!(p.is_file(), "thiếu mẫu {}", p.display());
    p
}

fn models() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models")
}

fn fresh(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("edp_auto_session_{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn session(tmp: &Path) -> Session {
    let cli = raw_cli();
    assert!(cli.is_file(), "thiếu edp-raw-cli tại {} (đặt EDP_RAW_CLI hoặc build `cargo build -p edp-raw --bin edp-raw-cli`)", cli.display());
    Session::new(&SessionOptions { raw_cli: cli, models_dir: Some(models()), models_required: true, tmp_dir: tmp.to_path_buf() }).expect("khởi tạo phiên")
}

fn job(out: &Path, formats: &str, preview: Option<u32>, baseline: bool) -> Job {
    Job {
        theme: validate_theme("neutral-muse").unwrap(),
        out_dir: out.to_path_buf(),
        formats: parse_formats(formats, 92, 90).unwrap(),
        space: parse_space("srgb").unwrap(),
        preview_long_edge: preview,
        with_baseline: baseline,
        overwrite: false,
        use_skin: true,
        highlight: HighlightMode::rebuild(7).unwrap(),
        tile: 2048,
        limits: Limits { timeout: Duration::from_secs(600), max_memory: Some(12 * 1024 * 1024 * 1024) },
    }
}

fn read_json(p: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).unwrap()
}

#[test]
fn four_formats_preview_baseline_recipe_and_report_are_written() {
    let (out, tmp) = (fresh("four_out"), fresh("four_tmp"));
    let mut s = session(&tmp);
    let o = s.process(&sample(), &job(&out, "jpeg,png16,tiff16,webp", Some(640), true));
    assert_eq!(o.status, Status::Ok, "{}", o.report);
    assert_eq!(o.stem, "DSC_0995");
    for suffix in ["jpg", "png", "tif", "webp", "preview.jpg", "baseline.preview.jpg", "recipe.json", "report.json"] {
        let p = out.join(format!("DSC_0995.neutral-muse.{suffix}"));
        assert!(p.is_file() && std::fs::metadata(&p).unwrap().len() > 0, "thiếu hoặc rỗng {}", p.display());
    }
    let r = read_json(&out.join("DSC_0995.neutral-muse.report.json"));
    assert_eq!(r["status"], "ok");
    let (w, h) = (r["source"]["width"].as_u64().unwrap(), r["source"]["height"].as_u64().unwrap());
    let outs = r["outputs"].as_array().unwrap();
    assert_eq!(outs.len(), 4);
    for (k, want) in ["jpeg", "png16", "tiff16", "webp"].iter().enumerate() {
        assert_eq!(outs[k]["format"], *want);
        assert_eq!((outs[k]["width"].as_u64().unwrap(), outs[k]["height"].as_u64().unwrap()), (w, h), "kích thước ảnh xuất bằng ảnh giải mã");
    }
    assert!(r["analysis"]["skin_fraction"].is_number(), "có model da nên có skin_fraction");
    assert_eq!(r["preview"]["width"].as_u64().unwrap().max(r["preview"]["height"].as_u64().unwrap()), 640);
    assert!(r["baseline_preview"].is_object());
    let text = r.to_string().to_lowercase();
    assert!(!text.contains("gps") && !text.contains("serial"));
    let recipe = Recipe::from_json(&std::fs::read_to_string(out.join("DSC_0995.neutral-muse.recipe.json")).unwrap()).expect("Recipe đọc lại được");
    recipe.validate().expect("Recipe hợp lệ");
    assert_eq!(recipe.theme.as_ref().map(|t| t.id.as_str()), Some("neutral-muse"));
    let leftovers: Vec<_> = std::fs::read_dir(&tmp).unwrap().filter_map(|e| e.ok()).collect();
    assert!(leftovers.is_empty(), "tệp tạm phải bị xóa: {:?}", leftovers.iter().map(|e| e.path()).collect::<Vec<_>>());
    // chạy lại không --overwrite: bỏ qua; có --overwrite: ghi lại
    let again = s.process(&sample(), &job(&out, "jpeg,png16,tiff16,webp", Some(640), true));
    assert_eq!(again.status, Status::SkippedExists);
    let mut j = job(&out, "jpeg", None, false);
    j.overwrite = true;
    let third = s.process(&sample(), &j);
    assert_eq!(third.status, Status::Ok, "{}", third.report);
    // PNG 8-bit riêng (cùng đuôi với PNG-16 nên dùng thư mục khác)
    let out8 = fresh("png8_out");
    let p8 = s.process(&sample(), &job(&out8, "png8", None, false));
    assert_eq!(p8.status, Status::Ok, "{}", p8.report);
    assert!(out8.join("DSC_0995.neutral-muse.png").is_file());
    assert!(!out8.join("DSC_0995.neutral-muse.preview.jpg").exists(), "không bản xem trước khi tắt");
}

#[test]
fn unsupported_input_fails_cleanly_with_a_report_and_no_temp_files() {
    let (out, tmp) = (fresh("bad_out"), fresh("bad_tmp"));
    let mut s = session(&tmp);
    let bad = out.join("not_raw.nef");
    std::fs::write(&bad, b"day khong phai la tep RAW").unwrap();
    let o = s.process(&bad, &job(&out, "jpeg", Some(640), false));
    assert_eq!(o.status, Status::Failed);
    assert_eq!(o.summary.error_code, "RAW_UNSUPPORTED", "{}", o.report);
    let r = read_json(&out.join("not_raw.neutral-muse.report.json"));
    assert_eq!((r["status"].as_str(), r["error"]["code"].as_str()), (Some("failed"), Some("RAW_UNSUPPORTED")));
    assert!(!out.join("not_raw.neutral-muse.jpg").exists());
    assert_eq!(std::fs::read_dir(&tmp).unwrap().count(), 0);
}

#[test]
fn missing_required_model_is_an_environment_error_and_optional_one_is_not() {
    let tmp = fresh("model_tmp");
    let cli = raw_cli();
    let e = Session::new(&SessionOptions { raw_cli: cli.clone(), models_dir: Some(tmp.join("khong_co")), models_required: true, tmp_dir: tmp.clone() });
    assert!(matches!(e, Err(AutoError::Model(_))), "model thiếu mà bắt buộc phải là lỗi");
    let s = Session::new(&SessionOptions { raw_cli: cli.clone(), models_dir: Some(tmp.join("khong_co")), models_required: false, tmp_dir: tmp.clone() }).expect("model tùy chọn thiếu thì chạy tiếp");
    assert!(!s.has_skin_model());
    let s = Session::new(&SessionOptions { raw_cli: cli, models_dir: None, models_required: false, tmp_dir: tmp }).unwrap();
    assert!(!s.has_skin_model());
}
````

- [ ] **Bước 2: Đảm bảo `edp-raw-cli` bản debug có mặt.** `cargo build -p edp-raw --bin edp-raw-cli -j 2` (kỳ vọng `Finished`; `Test-Path target\debug\edp-raw-cli.exe` phải `True`).

- [ ] **Bước 3: Test** (chạy nền; khoảng 2 phút). `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; cargo test -p edp-auto --test session -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng: `ok. 3 passed; 0 failed` (`four_formats_preview_baseline_recipe_and_report_are_written`, `unsupported_input_fails_cleanly_with_a_report_and_no_temp_files`, `missing_required_model_is_an_environment_error_and_optional_one_is_not`), thời gian của controller ở thư mục thử khoảng 78 giây. Đầu ra test nằm ở `target\tmp\edp_auto_session_*`.

- [ ] **Bước 4: Báo cáo** (như Task 1 Bước 16).


---

### Task 3: công cụ kiểm độc lập, chạy thử hai ảnh và kiểm tất định

**Giao diện:** Consumes: Task 1, 2. Produces: `tools/auto/check_outputs.py <thư mục ra> [--max-mean-diff 10.0]` (Pillow, tifffile, numpy; kiểm kích thước, hồ sơ ICC, EXIF, GPS, TIFF 16-bit, bản xem trước, nhất quán độ phân giải, `summary.csv`); `tools/auto/make_sheets.py <thư mục ra> <thư mục đích> [--only a,b]` (bảng trước và sau).

- [ ] **Bước 1: Tạo `tools/auto/check_outputs.py`:**

**Tạo `tools/auto/check_outputs.py`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````python
"""Kiểm độc lập đầu ra của `edp-auto` (spec GĐ2e mục 3.6 điểm 3, 4, 7). Dùng Pillow, tifffile, numpy; không dùng mã Rust. Chỉ in số, không mở ảnh để xem.

Dùng: py -X utf8 tools/auto/check_outputs.py <thư mục ra của edp-auto> [--max-mean-diff 10.0]

Với mỗi `<stem>.<chủ đề>.report.json` có `status` là `ok`:
  - mỗi ảnh xuất mở được, kích thước bằng `source` trong báo cáo, có hồ sơ ICC đúng tên của không gian màu;
  - JPEG, PNG, WebP: EXIF có hãng, model, ISO khớp báo cáo; KHÔNG có GPS; không có số seri máy (EXIF BodySerialNumber);
  - TIFF 16-bit (tifffile): ba kênh uint16, đúng kích thước, có hồ sơ ICC;
  - bản xem trước (và bản "trước") mở được, cùng kích thước với nhau, đúng tỷ lệ ảnh gốc;
  - nhất quán độ phân giải: thu nhỏ ảnh xuất 8-bit sRGB về cỡ bản xem trước (BOX) **trong ánh sáng tuyến tính** (giống cách bản xem trước được làm) rồi so với bản xem trước:
    in sai khác tuyệt đối trung bình và phân vị 99 (kèm số khi thu nhỏ thẳng trên giá trị sRGB để so sánh); hỏng nếu trung bình (tuyến tính) lớn hơn `--max-mean-diff` (mặc định 10 bậc 8-bit: ngưỡng thô bắt lỗi nặng, spec GĐ2e mục 3.7);
  - báo cáo không chứa gps hay serial.
Rồi: không còn tệp .f32 trong thư mục ra; mỗi ảnh có báo cáo xuất hiện đúng một lần trong `summary.csv`. Thoát 0 nếu không có kiểm tra hỏng."""
import csv
import io
import json
import sys
from pathlib import Path

import numpy as np
import tifffile
from PIL import Image, ImageCms

FAILS = []
ICC_NAMES = {"srgb": ["srgb"], "display-p3": ["display p3", "p3"], "adobe-rgb": ["adobe rgb"], "prophoto": ["prophoto"], "rec2020": ["2020"]}
EXIF_IFD, GPS_IFD, TAG_MAKE, TAG_MODEL, TAG_ISO, TAG_BODY_SERIAL = 0x8769, 0x8825, 271, 272, 0x8827, 0xA431


def check(name, ok, detail=""):
    if not ok:
        print("FAIL " + name + (f"  [{detail}]" if detail else ""))
        FAILS.append(name)
    return ok


def icc_description(icc: bytes) -> str:
    return ImageCms.getProfileDescription(ImageCms.ImageCmsProfile(io.BytesIO(icc))).strip()


def downscale_linear(im, size):
    """Thu nhỏ trong ánh sáng tuyến tính (BOX từng kênh float32) rồi mã hóa sRGB, ra mảng int16 làm tròn."""
    a = np.asarray(im, dtype=np.float32) / 255.0
    lin = np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4).astype(np.float32)
    chans = [np.asarray(Image.fromarray(lin[..., c], mode="F").resize(size, Image.Resampling.BOX)) for c in range(3)]
    v = np.clip(np.stack(chans, axis=-1), 0.0, 1.0)
    enc = np.where(v <= 0.0031308, v * 12.92, 1.055 * np.power(v, 1 / 2.4) - 0.055)
    return np.rint(enc * 255.0).astype(np.int16)


def check_pillow_output(tag, path, o, src):
    im = Image.open(path)
    check(f"{tag}: kích thước {path.name}", im.size == (o["width"], o["height"]) == (src["width"], src["height"]), f"{im.size} so với báo cáo {o['width']}x{o['height']}")
    icc = im.info.get("icc_profile")
    if check(f"{tag}: có hồ sơ ICC {path.name}", bool(icc)):
        desc = icc_description(icc).lower()
        check(f"{tag}: tên hồ sơ ICC khớp {o['color_space']} ({path.name})", any(k in desc for k in ICC_NAMES[o["color_space"]]), desc)
    ex = im.getexif()
    check(f"{tag}: EXIF hãng và model khớp ({path.name})", ex.get(TAG_MAKE) == src["make"] and ex.get(TAG_MODEL) == src["model"], f"{ex.get(TAG_MAKE)} {ex.get(TAG_MODEL)}")
    exif_ifd = ex.get_ifd(EXIF_IFD)
    check(f"{tag}: EXIF có ISO ({path.name})", TAG_ISO in exif_ifd, str(dict(exif_ifd))[:80])
    check(f"{tag}: EXIF không có số seri ({path.name})", TAG_BODY_SERIAL not in exif_ifd)
    check(f"{tag}: EXIF không có GPS ({path.name})", not ex.get_ifd(GPS_IFD), str(dict(ex.get_ifd(GPS_IFD)))[:80])
    return im


def check_tiff(tag, path, o, src):
    with tifffile.TiffFile(path) as t:
        pg = t.pages[0]
        check(f"{tag}: TIFF ba kênh uint16 đúng kích thước ({path.name})", pg.shape == (o["height"], o["width"], 3) and pg.dtype == np.uint16 and (o["width"], o["height"]) == (src["width"], src["height"]), f"{pg.shape} {pg.dtype}")
        icc = pg.tags.get("InterColorProfile")
        if check(f"{tag}: TIFF có hồ sơ ICC ({path.name})", icc is not None):
            desc = icc_description(bytes(icc.value)).lower()
            check(f"{tag}: tên hồ sơ ICC của TIFF khớp {o['color_space']}", any(k in desc for k in ICC_NAMES[o["color_space"]]), desc)


def main(d, max_mean):
    d = Path(d)
    reports = sorted(d.glob("*.report.json"))
    n_ok = n_failed = n_img = 0
    stats = []
    for rp in reports:
        r = json.loads(rp.read_text(encoding="utf-8"))
        tag = rp.name[: -len(".report.json")]
        text = rp.read_text(encoding="utf-8").lower()
        check(f"{tag}: báo cáo không chứa gps hay serial", "gps" not in text and "serial" not in text)
        if r["status"] != "ok":
            n_failed += 1
            check(f"{tag}: ảnh chạy được", False, str(r.get("error")))
            continue
        n_ok += 1
        src = r["source"]
        full8 = None
        for o in r["outputs"]:
            p = d / o["file"]
            if not check(f"{tag}: có tệp {o['file']}", p.is_file()):
                continue
            n_img += 1
            if p.suffix == ".tif":
                check_tiff(tag, p, o, src)
            else:
                im = check_pillow_output(tag, p, o, src)
                if full8 is None and o["format"] in ("jpeg", "webp", "png8") and o["color_space"] == "srgb":
                    full8 = (p, im)
        pv = r.get("preview")
        if pv:
            pp = d / pv["file"]
            if check(f"{tag}: có bản xem trước", pp.is_file()):
                pim = Image.open(pp)
                check(f"{tag}: kích thước bản xem trước khớp báo cáo", pim.size == (pv["width"], pv["height"]), str(pim.size))
                check(f"{tag}: bản xem trước đúng tỷ lệ ảnh gốc", abs(pv["width"] / pv["height"] - src["width"] / src["height"]) < 0.01)
                bp = r.get("baseline_preview")
                if bp:
                    bim = Image.open(d / bp["file"])
                    check(f"{tag}: bản trước cùng kích thước bản xem trước", bim.size == pim.size, f"{bim.size} so với {pim.size}")
                if full8 is not None:
                    ref = np.asarray(pim.convert("RGB"), dtype=np.int16)
                    # (a) thu nhỏ trong ánh sáng tuyến tính (cách bản xem trước được làm: thu nhỏ tuyến tính rồi mới chỉnh): tiêu chí chính
                    lin_small = downscale_linear(full8[1].convert("RGB"), pim.size)
                    dl = np.abs(lin_small - ref)
                    mean, p99 = float(dl.mean()), float(np.percentile(dl, 99))
                    # (b) thu nhỏ BOX ngay trên giá trị sRGB 8-bit (chỉ để so sánh, không là tiêu chí)
                    sg = np.asarray(full8[1].convert("RGB").resize(pim.size, Image.Resampling.BOX), dtype=np.int16)
                    mean_g = float(np.abs(sg - ref).mean())
                    stats.append((tag, mean, p99, mean_g))
                    check(f"{tag}: nhất quán độ phân giải (trung bình ≤ {max_mean}, thu nhỏ tuyến tính)", mean <= max_mean, f"trung bình {mean:.3f}, p99 {p99:.1f}; thu nhỏ trên sRGB {mean_g:.3f}")
    f32 = list(d.rglob("*.f32"))
    check("không còn tệp .f32 trong thư mục ra", not f32, str(f32[:3]))
    sp = d / "summary.csv"
    if check("có summary.csv", sp.is_file()):
        rows = list(csv.DictReader(open(sp, encoding="utf-8")))
        stems = [x["stem"] for x in rows]
        for rp in reports:
            tag = rp.name[: -len(".report.json")]
            stem = tag.rsplit(".", 1)[0]
            check(f"{tag}: có đúng một dòng trong summary.csv", stems.count(stem) == 1, f"{stems.count(stem)} dòng")
    print("-" * 60)
    print(f"{len(reports)} báo cáo: {n_ok} ok, {n_failed} lỗi; {n_img} tệp ảnh xuất đã kiểm")
    if stats:
        means = [s[1] for s in stats]
        print(f"nhất quán độ phân giải, thu nhỏ tuyến tính ({len(stats)} ảnh): trung bình nhỏ nhất {min(means):.3f}, trung vị {float(np.median(means)):.3f}, lớn nhất {max(means):.3f} (tệp: {max(stats, key=lambda s: s[1])[0]}); p99 lớn nhất {max(s[2] for s in stats):.1f}")
        gm = [s[3] for s in stats]
        print(f"  (so sánh: thu nhỏ trên giá trị sRGB: trung bình nhỏ nhất {min(gm):.3f}, trung vị {float(np.median(gm)):.3f}, lớn nhất {max(gm):.3f})")
    print(f"kết quả: {len(FAILS)} kiểm tra hỏng")
    return 1 if FAILS else 0


if __name__ == "__main__":
    a = sys.argv[1:]
    if not a:
        print(__doc__)
        sys.exit(64)
    mm = 10.0
    if "--max-mean-diff" in a:
        i = a.index("--max-mean-diff")
        mm = float(a[i + 1])
        del a[i : i + 2]
    sys.exit(main(a[0], mm))
````

- [ ] **Bước 2: Tạo `tools/auto/make_sheets.py`:**

**Tạo `tools/auto/make_sheets.py`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````python
"""Bảng ghép trước và sau cho chủ dự án duyệt (spec GĐ2e mục 3.6 điểm 8). Ghép bản "trước" (`*.baseline.preview.jpg`) và bản xem trước (`*.preview.jpg`) cạnh nhau.
Ảnh có thể chứa người: chỉ chủ dự án xem; công cụ này không hiển thị gì, chỉ ghi tệp.

Dùng: py -X utf8 tools/auto/make_sheets.py <thư mục ra của edp-auto> <thư mục đích> [--only stem1,stem2]
Mỗi ảnh có đủ hai bản: ghi `<thư mục đích>/sheet_<stem>.jpg` (trái: trước, phải: sau; nhãn "before" và "after"). In số tệp đã ghi."""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw


def main(d, dest, only):
    d, dest = Path(d), Path(dest)
    dest.mkdir(parents=True, exist_ok=True)
    n = 0
    for rp in sorted(d.glob("*.report.json")):
        r = json.loads(rp.read_text(encoding="utf-8"))
        stem = rp.name[: -len(".report.json")]
        if only and stem.rsplit(".", 1)[0] not in only:
            continue
        pv, bp = r.get("preview"), r.get("baseline_preview")
        if r.get("status") != "ok" or not pv or not bp:
            continue
        a, b = Image.open(d / bp["file"]).convert("RGB"), Image.open(d / pv["file"]).convert("RGB")
        sheet = Image.new("RGB", (a.width + b.width + 12, max(a.height, b.height)), (30, 30, 30))
        sheet.paste(a, (0, 0))
        sheet.paste(b, (a.width + 12, 0))
        dr = ImageDraw.Draw(sheet)
        for x, label in ((8, "before"), (a.width + 20, "after")):
            dr.rectangle((x - 4, 4, x + 56, 20), fill=(0, 0, 0))
            dr.text((x, 6), label, fill=(255, 255, 255))
        sheet.save(dest / f"sheet_{stem}.jpg", quality=88)
        n += 1
    print(f"đã ghi {n} bảng ghép vào {dest}")


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) < 2:
        print(__doc__)
        sys.exit(64)
    only = None
    if "--only" in a:
        i = a.index("--only")
        only = set(a[i + 1].split(","))
        del a[i : i + 2]
    main(a[0], a[1], only)
````

- [ ] **Bước 3: Build bản debug của chương trình.** `cargo build -p edp-auto -j 2` (kỳ vọng `Finished`). `target\debug\edp-auto.exe` và `target\debug\edp-raw-cli.exe` phải cùng thư mục.

- [ ] **Bước 4: Chạy `edp-auto` trên hai ảnh với bốn định dạng** (khoảng 1,5 phút). `. E:\tools\edp-env.ps1; $env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; Remove-Item -Recurse -Force target\review\g2e\run2a -ErrorAction SilentlyContinue; target\debug\edp-auto.exe spikes\samples\DSC_0995.NEF spikes\samples\highlights --theme neutral-muse --out target\review\g2e\run2a --format jpeg,png16,tiff16,webp --with-baseline`. Kỳ vọng: `[1/2] DSC_0995: ok (... s)`, `[2/2] <tên>: ok (... s)` (ảnh thứ hai là `r6` trong `highlights`; **không ghi tên tệp vào báo cáo, chỉ gọi là `r6`**), `xong: 2 ảnh, 0 lỗi`, thoát mã 0. Mỗi ảnh khoảng 40 giây ở bản debug. `summary.csv` (đọc bằng Python UTF-8, không dùng `Get-Content`): `DSC_0995` `ok`, định dạng `jpeg;png16;tiff16;webp`, 5600 × 3728, `skin_fraction` 0.149078, EV 2.1671, `wb_applied` true; `r6` `ok`, 5496 × 3670, `skin_fraction` 0.043686, EV -0.8202, `wb_applied` false.

- [ ] **Bước 5: Kiểm độc lập.** `spikes\.venv\Scripts\python.exe -X utf8 tools\auto\check_outputs.py target\review\g2e\run2a`. Kỳ vọng: không dòng `FAIL`; `2 báo cáo: 2 ok, 0 lỗi; 8 tệp ảnh xuất đã kiểm`; dòng nhất quán độ phân giải (thu nhỏ tuyến tính, 2 ảnh): trung bình nhỏ nhất 1.427, lớn nhất 5.763 (số của controller; ghi **số thật**); cuối `kết quả: 0 kiểm tra hỏng`.

- [ ] **Bước 6: Kiểm tất định.** Chạy lại đúng lệnh Bước 4 với `--out target\review\g2e\run2b` (sau khi `Remove-Item` thư mục đó). Rồi so từng byte: `spikes\.venv\Scripts\python.exe -X utf8 -c "import hashlib,pathlib as P;a=P.Path('target/review/g2e/run2a');b=P.Path('target/review/g2e/run2b');names=sorted(p.name for p in a.iterdir() if p.is_file() and p.name not in ('summary.csv',) and not p.name.endswith('.report.json'));print(len(names),'tệp');print([n for n in names if hashlib.sha256((a/n).read_bytes()).hexdigest()!=hashlib.sha256((b/n).read_bytes()).hexdigest()])"`. Kỳ vọng: `{N['t3_files']} tệp` và danh sách khác nhau là `[]` (ảnh xuất, bản xem trước, Recipe giống từng byte; `report.json` và `summary.csv` bị loại vì có thời gian). Nếu khác: **dừng và báo** kèm tên tệp.

- [ ] **Bước 7: Thử bảng trước và sau.** `spikes\.venv\Scripts\python.exe -X utf8 tools\auto\make_sheets.py target\review\g2e\run2a target\review\g2e\sheets2a`. Kỳ vọng `đã ghi 2 bảng ghép vào ...`. Không mở ảnh.

- [ ] **Bước 8: Báo cáo** (như Task 1 Bước 16), kèm toàn bộ đầu ra Bước 4 đến 7 (chỉ `DSC_0995` và `r6`, không tên tệp khác).


---

### Task 4: chạy bộ 42 ảnh RAW (bản release), kiểm và thống kê

**Giao diện:** Consumes: Task 1 đến 3. Produces: `target\review\g2e\run42` (mỗi ảnh: `<tên>.neutral-muse.jpg`, `.preview.jpg`, `.baseline.preview.jpg`, `.recipe.json`, `.report.json`; `summary.csv`), `target\review\g2e\sheets42` (bảng trước và sau). **Chỉ dùng mã `xNN` (hoặc `nef`, `arw`, `cr2`, `cr3`, `r6`) khi ghi báo cáo; không ghi tên tệp RAW.**

- [ ] **Bước 1: Build bản release** (chạy nền; khoảng 15 phút). `cargo build --release -p edp-raw --bin edp-raw-cli -j 2` rồi `cargo build --release -p edp-auto -j 2` (kỳ vọng `Finished`; `target\release\edp-auto.exe` và `target\release\edp-raw-cli.exe` cùng thư mục).

- [ ] **Bước 2: Chạy 42 ảnh** (chạy nền; khoảng 22 phút; ổ E cần trống ít nhất 3 GB cho tệp tạm và đầu ra khoảng 0,3 GB). `. E:\tools\edp-env.ps1; $env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; Remove-Item -Recurse -Force target\review\g2e\run42 -ErrorAction SilentlyContinue; $dd=(Get-ChildItem spikes\samples -Directory -Filter 'drive-download*').FullName; target\release\edp-auto.exe spikes\samples spikes\samples\highlights $dd --theme neutral-muse --out target\review\g2e\run42 --with-baseline`. Kỳ vọng: 42 dòng `[i/42] ...: ok`, cuối `xong: 42 ảnh, 0 lỗi`, thoát mã 0. **Không in hay ghi lại các dòng có tên tệp vào báo cáo**; chỉ ghi số đếm và thống kê ở các bước sau. Nếu có ảnh `failed`: dừng chạy tiếp các bước sau, báo mã lỗi (`summary.csv` cột `error_code`) và số thứ tự.

- [ ] **Bước 3: Kiểm độc lập.** `spikes\.venv\Scripts\python.exe -X utf8 tools\auto\check_outputs.py target\review\g2e\run42`. Kỳ vọng: không dòng `FAIL`; `42 báo cáo: 42 ok, 0 lỗi; 42 tệp ảnh xuất đã kiểm`; nhất quán độ phân giải (thu nhỏ tuyến tính, 42 ảnh): trung bình nhỏ nhất 0.753, trung vị 1.522, lớn nhất 5.776 (số của controller; ghi **số thật**; ngưỡng thô 10); `kết quả: 0 kiểm tra hỏng`. Không ghi tên tệp của dòng "(tệp: ...)": thay bằng mã `xNN` tra từ `target\review\g2d\ext\mapping.csv` hoặc nêu "ảnh lớn nhất".

- [ ] **Bước 4: Thống kê từ `summary.csv`** (không in tên tệp). `spikes\.venv\Scripts\python.exe -X utf8 -c "import csv,statistics as S;r=list(csv.DictReader(open('target/review/g2e/run42/summary.csv',encoding='utf-8')));t=[float(x['total_seconds']) for x in r];print(len(r),sum(x['status']=='ok' for x in r),'tổng thời gian',round(sum(t)),'s; trung vị',round(S.median(t),1),'s; lớn nhất',round(max(t),1),'s');s=[float(x['skin_fraction']) for x in r];print('skin_fraction min',round(min(s),4),'median',round(S.median(s),4),'max',round(max(s),4))"`. Kỳ vọng: `42 42`; tổng thời gian khoảng 1332 s, trung vị khoảng 35,0 s, lớn nhất khoảng 44,9 s (số của controller, **thời gian có thể khác**); `skin_fraction` nhỏ nhất 0.0008, trung vị 0.0209, lớn nhất 0.2064.

- [ ] **Bước 5: Đối chiếu với GĐ2d (cùng ảnh, cùng EV, cùng model).** Với 37 ảnh bổ sung: `skin_fraction` ở `run42\summary.csv` phải bằng `skin_fraction` ở `target\review\g2d\ext\summary.csv` (cột `skin_fraction`; ghép theo `mapping.csv`: cột `relative_path` → tên tệp bỏ đuôi = `stem` của `run42`). Viết một đoạn Python ngắn (không in tên tệp) so từng ảnh đến 4 chữ số thập phân và in `số ảnh khác`. Kỳ vọng `0` ảnh khác. (Ghi chú: ở GĐ2d tỷ lệ da đo ở EV chuẩn hóa của chủ đề `neutral-muse`, cùng ở đây.) Khác thì **dừng và báo** kèm mã `xNN`.

- [ ] **Bước 6: Đếm tệp và dung lượng.** `(Get-ChildItem target\review\g2e\run42 -File | Measure-Object -Property Length -Sum)`: kỳ vọng 42 × 5 tệp (jpg, preview, baseline.preview, recipe.json, report.json) cộng `summary.csv` = **211 tệp**; ghi tổng dung lượng (số tham chiếu của controller {r['out_gb']} GB). `Get-ChildItem target\review\g2e\run42 -Recurse -Filter *.f32` phải rỗng; thư mục `.edp-tmp` (nếu còn) phải rỗng.

- [ ] **Bước 7: Bảng trước và sau cho 42 ảnh.** `spikes\.venv\Scripts\python.exe -X utf8 tools\auto\make_sheets.py target\review\g2e\run42 target\review\g2e\sheets42`. Kỳ vọng `đã ghi 42 bảng ghép`. Không mở ảnh.

- [ ] **Bước 8: Báo cáo** (như Task 1 Bước 16), kèm số liệu Bước 2 đến 6 (không tên tệp RAW).


---

### Task 5: toàn workspace, wasm và kết quả

**Giao diện:** Consumes: Task 1 đến 4. Produces: `docs/gd2/GD2e-results.md` và `docs/gd2/GD2e.json`. Không đổi mã.

- [ ] **Bước 1: Toàn workspace** (chạy nền; có thể mất 30 phút trở lên). `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; $env:EDP_SKIN_REF="E:\Project\EDP\target\review\e2\skin"; cargo test --workspace -j 2 -- --test-threads=1`. Kỳ vọng: mọi binary `test result: ok`; tổng **306** test (288 của GĐ2d cộng 15 test thuần và 3 test tích hợp của `edp-auto`); ghi số test từng binary.
- [ ] **Bước 2: wasm.** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2` và `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `(Get-Item target\wasm32-unknown-unknown\release\edp_wasm.wasm).Length` (kỳ vọng **1788272**, không đổi; ghi số thật).
- [ ] **Bước 3: Viết `docs/gd2/GD2e-results.md`** (tiếng Việt, UTF-8 không BOM, công cụ Write), cùng khung với `docs/gd2/GD2d-results.md` (đọc tệp đó để theo cấu trúc). **Không ghi tên tệp RAW; ảnh bổ sung chỉ gọi bằng mã `xNN`, ảnh cũ bằng `nef`, `arw`, `cr2`, `cr3`, `r6`.** Nội dung:
  - Đầu: ngày thực thi; spec; plan; máy; Rust.
  - **Bảng tiêu chí ra** (spec mục 7), cột `# | Tiêu chí | Kết quả | Bằng chứng`:
    1. Test đạt, wasm không đổi — PASS nếu Bước 1 và 2 như kỳ vọng.
    2. Test đơn vị và tích hợp của `edp-auto` (gồm xuất nhiều định dạng cùng lúc) — PASS nếu Task 1 Bước 15 và Task 2 Bước 3 như kỳ vọng (kể tên test).
    3. Kiểm độc lập bằng Python: 0 kiểm tra hỏng ở bộ 2 ảnh (Task 3 Bước 5) và bộ 42 ảnh (Task 4 Bước 3) — PASS nếu cả hai 0 hỏng.
    4. Nhất quán độ phân giải: ghi phân bố (nhỏ nhất, trung vị, lớn nhất, p99 lớn nhất) của bộ 42 ảnh; PASS nếu mọi ảnh trung bình ≤ 10 bậc 8-bit (ngưỡng thô, spec 3.7); nêu rõ đây là xấp xỉ, không phải đảm bảo.
    5. Tất định (Recipe và ảnh giống từng byte) — PASS nếu Task 3 Bước 6 không có tệp khác.
    6. Bộ 42 ảnh RAW chạy hết (42 / 42 `ok`), `skin_fraction` giống GĐ2d ở 37 ảnh, thời gian và dung lượng ghi lại — PASS nếu Task 4 Bước 2 đến 6 như kỳ vọng.
    7. Tài liệu (kiến trúc, `export-spec.md`, CLAUDE.md, hướng dẫn dùng) — `PENDING` ("chờ Task 6"; CLAUDE.md do controller cập nhật).
    8. Chủ dự án duyệt bằng mắt bản xem trước, bản "trước" và ảnh xuất — **PENDING_OWNER** (bảng ghép `target\review\g2e\sheets42\sheet_<tên>.jpg`; hướng dẫn `docs/gd2/GD2e-huong-dan-duyet-auto-edit.md` do controller viết).
    Dòng tổng theo kết quả thật (đếm lại).
  - Mục **Kết quả đo**: thời gian từng bước và tổng của bộ 42 ảnh (từ `report.json` và `summary.csv`: trung vị, lớn nhất theo bước giải mã, phân tích, render, xuất, xem trước; bộ nhớ đỉnh giải mã trung vị và lớn nhất, byte); số ảnh theo định dạng và model máy; dung lượng đầu ra; số test từng binary; kích thước wasm; so sánh `skin_fraction` với GĐ2d.
  - Mục **Khai báo giới hạn và điểm lệch**: chép nguyên bảng 8 điểm của plan.
  - Mục **Phát hiện**: (1) bản xem trước là xấp xỉ và số đo thăm dò của controller (đầy đủ 3,55; chỉ `base` 2,26; chỉ sharpen 2,48; chỉ clarity 2,32; chỉ khử nhiễu 3,28; sharpen cố tình sai `scale` 3,02) kèm ngưỡng 3 bậc bị thay (spec 3.7); (2) ảnh `white` là JPG nên không thuộc phạm vi; (3) mọi điều bất thường khác bạn gặp khi chạy (chỉ mã `xNN`).
  - Mục **Việc chờ chủ dự án**: duyệt bảng ghép bằng mắt theo hướng dẫn.
- [ ] **Bước 4: Viết `docs/gd2/GD2e.json`** (UTF-8 không BOM, Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd2/GD2e.json',encoding='utf-8'))"`): khóa `phase` ("GD2e"), `date`, `criteria` (c1 đến c8; c1 đến c6 theo kết quả thật, c7 `"PENDING"`, c8 `"PENDING_OWNER"`), `criteria_notes`, `numbers` (số test từng binary, wasm, thống kê 42 ảnh, nhất quán độ phân giải), `deviations` (8 điểm), `pending_owner` (`["c8"]`).
- [ ] **Bước 5: Kiểm baseline không đổi.** `py -3 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo (kỳ vọng `brd.md` bằng `brd-v0.10.md`, tương tự SRS và Diagrams).
- [ ] **Bước 6: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.

---

## Cổng duyệt của chủ dự án (controller làm, không giao cho subagent)

Sau Task 5, controller kiểm lại độc lập (so từng byte, chạy lại `check_outputs.py`, test), viết `docs/gd2/GD2e-huong-dan-duyet-auto-edit.md` và mời chủ dự án xem bảng trước và sau của một danh sách ngắn (khoảng 10 ảnh do controller chọn theo số) cùng vài ảnh xuất đầy đủ phóng to. Chủ dự án quyết định tiêu chí 8.

---

### Task 6 (chạy sau khi chủ dự án duyệt): ghi kết quả và đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 5 và kết quả duyệt do controller cho trong brief. Produces: `GD2e-results.md` và `GD2e.json` cập nhật (tiêu chí 7, 8); `docs/architecture/architecture.md` và `docs/specs/export-spec.md` cập nhật. Không đổi mã.

- [ ] **Bước 1:** Cập nhật `docs/gd2/GD2e-results.md` và `GD2e.json`: tiêu chí 8 theo kết quả controller ghi trong brief (nhận xét của chủ dự án, điều kiện khai báo); tiêu chí 7 `PASS` sau Bước 2 và 3; sửa dòng tổng và trạng thái; thay mục "Việc chờ chủ dự án" bằng "Việc còn mở sau GĐ2e" (nền máy chủ `edp-api`, tài khoản, hàng đợi, giao diện và xem trước WASM; chạy song song; chỉ tiêu hiệu năng (Q-009) khi có số đo; chủ đề cá nhân; chỉnh cục bộ (GĐ3); xuất `.cube`, Linear DNG, DNG kèm XMP; `.dng` và model máy khác; adapter ngoài NVIDIA Vulkan); `pending_owner` thành `[]`.
- [ ] **Bước 2: `docs/architecture/architecture.md`** (đọc tệp trước): (a) **thêm ngay sau** dòng sơ đồ ` │   ├─ edp-mask     tract-onnx (CPU, ADR-012)             │` một dòng mới đúng văn bản sau (cùng độ rộng; chép nguyên): ` │   ├─ edp-auto     CLI auto-edit trọn gói (GĐ2e)         │`; (b) **thêm ngay sau** hàng bảng của crate `edp-mask` (hàng bắt đầu bằng `| `edp-mask` |`) một hàng: `| `edp-auto` | CLI auto-edit trọn gói (GĐ2e, `docs/gd2/GD2e-results.md`): nối `edp-raw` (giải mã trong tiến trình con có giới hạn), `edp-analyze`, `edp-theme`, `edp-mask`, `edp-engine` (render tile nguyên độ phân giải) và `edp-export` (một hoặc nhiều định dạng); mỗi ảnh ra ảnh xuất, bản xem trước, Recipe JSON và báo cáo; chỉ native, cần GPU NVIDIA qua Vulkan | edp-raw, edp-analyze, edp-theme, edp-mask, edp-engine, edp-export |`. Không đổi ADR.
- [ ] **Bước 3: `docs/specs/export-spec.md`** (đọc tệp trước): **thêm vào cuối tệp** mục `## 9. Cập nhật GĐ2e (docs/gd2/GD2e-results.md)` với các gạch đầu dòng: (1) chương trình `edp-auto` xuất JPEG, PNG (8 hoặc 16-bit), TIFF 16-bit, WebP, một hoặc nhiều định dạng trong một lần chạy (`--format jpeg,webp,tiff16`), cùng một không gian màu (`--space`); (2) mặc định JPEG chất lượng 92, 4:4:4, progressive, sRGB; WebP chất lượng 90; chất lượng chỉnh bằng `--jpeg-quality`, `--webp-quality`; (3) PNG 8-bit, JPEG, WebP chỉ sRGB, Display P3, AdobeRGB; TIFF 16-bit và PNG 16-bit mọi đích; tổ hợp không hợp lệ bị từ chối trước khi xử lý ảnh; `png8` và `png16` không chọn cùng lúc (cùng đuôi `.png`); (4) metadata lấy từ RAW (hãng, model, ISO, tốc độ, khẩu độ, tiêu cự, thời điểm chụp), không số seri; GPS chỉ ở TIFF và chỉ khi hợp lệ (FR-030); (5) bản xem trước: JPEG sRGB, chất lượng 85, cạnh dài mặc định 1280, là xấp xỉ của ảnh đầy đủ thu nhỏ (spec GĐ2e mục 3.7). Không sửa các mục cũ.
- [ ] **Bước 4:** Kiểm baseline không đổi (lệnh Task 5 Bước 5) và **báo cáo** vào tệp báo cáo.
