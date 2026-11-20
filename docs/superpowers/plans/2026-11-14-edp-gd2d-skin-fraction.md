# GĐ2d — Tỷ lệ da `skin_fraction` bằng model (`edp-mask`, `edp-theme`): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử và kiểm chứng ở thư mục thử `E:\tools\probe\gd2d`; **chép đúng từng ký tự**, controller so từng byte với bản đã kiểm chứng sau mỗi task.

**Mục tiêu:** tính `skin_fraction` (tỷ lệ diện tích ảnh là da) bằng model MediaPipe `selfie_multiclass_256x256` chạy trong Rust (`tract-onnx`), để bốn chủ đề (trừ `studio-pro`) có lại luật `protect-skin`.

**Kiến trúc:** crate mới `crates/edp-mask` (chỉ native, không vào `edp-wasm`): `SkinModel::load` kiểm SHA-256 rồi nạp `models/selfie_multiclass_256x256.onnx`; `estimate(ảnh, ev)` chuẩn bị ảnh 256 × 256 và đếm các ô lớp da. `edp-analyze::Analysis` thêm `skin_fraction: Option<f64>`; `edp-theme` thêm `auto_edit_with_skin` nhận hàm tính `skin_fraction` và coi số liệu vắng theo từng ảnh. `edp-analyze` và `edp-theme` vẫn CPU thuần, build được wasm32.

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`; `tract-onnx` 0.23.10 và `sha2` 0.11.1 (ghim ở `Cargo.toml` gốc); Python (venv `spikes\.venv`: numpy, Pillow, `onnxruntime`).

**Spec:** `docs/superpowers/specs/2026-11-14-edp-gd2d-skin-fraction-design.md` (đã duyệt 2026-11-14). Đọc mục 1 đến 7; mục 8 là việc để sau, **không làm**.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF.
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn.
- Chạy từ thư mục `E:\Project\EDP`. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`. Python: `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"` và `spikes\.venv\Scripts\python.exe -X utf8`.
- **Build có `tract-onnx` rất lâu** (lần đầu khoảng 10 phút cho mỗi chế độ `test` hoặc `release`): chạy lệnh nền (`run_in_background`) và đợi bằng kiểm tra tệp log hoặc thông báo hoàn tất; không chạy lại lệnh khi chưa thấy nó kết thúc.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu và ảnh sinh ra có thể chứa người; chỉ chạy script và đọc số. Bạn không mở các tệp PNG, JPEG, TIFF, `.f32`; chỉ chủ dự án xem bảng so sánh.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là của controller.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `crates/edp-raw`, `crates/edp-export`, `crates/edp-wasm`, `crates/edp-core`, `crates/edp-engine/src`, `docs/superpowers/specs/*`, `docs/specs/*`, `docs/architecture/*`, `docs/ml/*` (Task 7 do controller giao riêng), và mọi tệp ngoài danh sách "Cấu trúc tệp" của task đang làm. `Cargo.lock` do cargo tự cập nhật.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Trạng thái có sẵn (controller đã làm trước khi viết plan, 2026-11-14)

- GĐ2c đã đóng; `target\review\e1` có `nef/arw/cr2/cr3/r6/white .f32` và `.json` (**thiếu thì dừng và báo**); `target\review\c2\rebuild9.f32`; `spikes\.venv` có numpy, Pillow, `onnxruntime-directml` (dùng `CPUExecutionProvider`), `jsonschema`.
- Tệp `spikes\out\s6\model.onnx` (kết quả spike S-6, SHA-256 `794ff87ff8288bdccf1e3469edb6575328b7c6a3d91b85d065ec9c960aed0470`, 16454520 byte) là nguồn để chép vào `models\` ở Task 2 (**thiếu hoặc băm khác thì dừng và báo**). Dữ liệu 100 ảnh: `spikes\samples\masks_eval\facesynthetics_100_raw` (ảnh tổng hợp).
- Controller đã chạy thử toàn bộ chuỗi ở thư mục thử `E:\tools\probe\gd2d` (số tham chiếu ở "Kỳ vọng" từng bước): `edp-analyze` lib 21, `edp-theme` 18, `edp-mask` 6 và 1 test so numpy; Rust khớp numpy; `skin_review`, `theme_review` chạy 6 ảnh; `check_recipes.py` 0 kiểm tra hỏng; wasm 1788272 byte.

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 6 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | **Dữ liệu đo là ảnh tổng hợp** (FaceSynthetics), cả 100 ảnh đều là chân dung nên không kiểm được ca "không có người" trên nhãn; ca đó chỉ kiểm trên `white` | spec mục 6 điểm 1 | chưa có bằng chứng trên RAW có nhãn (ASM-011) |
| 2 | **Luật màu đã bị số đo loại** (thăm dò của controller: IoU 0,46, tương quan 0,05 đến 0,15) nên dùng model; đây là thăm dò, không phải mã của dự án | spec mục 2 | chủ dự án chọn model sau spike S-6 |
| 3 | Chuỗi chuyển đổi `.tflite` → ONNX dùng TensorFlow 2.22.0rc0 (bản ứng viên), một lần; dựng lại cho tệp khác băm 40 byte nhưng đầu ra giống (chênh 0 trên 10 ảnh) | spec mục 6 điểm 4; `models/MODEL.md` | chỉ ảnh hưởng công cụ tái tạo |
| 4 | Model card ghi Apache 2.0, không nêu dữ liệu huấn luyện; chưa có tư vấn pháp lý (RISK-006, RISK-010); chưa đo công bằng theo tông da | spec mục 6 điểm 3 | khai báo ở `models/MODEL.md` |
| 5 | Ngưỡng `skin_fraction > 0,05` của luật giữ nguyên, chưa hiệu chỉnh trên ảnh thật; **trên 6 ảnh luật được áp nhưng không đổi Recipe** (giá trị `orange.sat` của chủ đề đã nằm trong biên của luật) nên bảng ghép chủ đề không có và có `skin_fraction` giống nhau | spec mục 6 điểm 5 và 6 | tiêu chí duyệt của chủ dự án là "không làm xấu" và vùng da tô đúng |
| 6 | Bước chuẩn bị ảnh (spec 3.2) khác bước của S-6 (PIL bilinear); tương quan đo lại (tham chiếu numpy độc lập 0,7085 so với 0,702 của S-6) | spec mục 6 điểm 8 | số S-6 là về model |
| 7 | Chỉ CPU, chỉ native: nạp khoảng 0,2 giây (một lần), suy luận khoảng 0,27 giây cho 256 × 256 (chưa gồm chuẩn bị ảnh lớn: tổng khoảng 0,6 đến 1,1 giây mỗi ảnh thật 20 MP) | spec mục 6 điểm 7 | chưa đo hàng loạt |
| 8 | `Metric::available()` bị bỏ (số liệu vắng xét theo từng ảnh); `dominant_hue` vẫn chưa có; `check_recipes.py` mở rộng kiểm luật `skin_fraction` | spec mục 3.3, 3.5 | không đổi hành vi của `auto_edit` |
| 9 | `edp_wasm.wasm` không đổi (1788272 byte); Chrome và Edge không chạy lại | — | không |
| 10 | **Bộ ảnh mở rộng (37 RAW do chủ dự án bổ sung 2026-11-14) không có nhãn da**: chỉ cho biết phân bố `skin_fraction` và chuỗi chạy ổn trên ảnh lớn (khoảng 40 đến 60 MP), không đo độ chính xác; nguồn gốc và giấy phép của ảnh chưa rõ (nhiều tệp "stock suu tam"), chủ dự án xác nhận dùng nội bộ (spec D7); tài liệu chỉ dùng mã `x01` đến `x37` | spec mục 3.9, 6 điểm 10 | không kết luận từng nhóm ảnh; không điều chỉnh ngưỡng |

## Cấu trúc tệp

| Tệp | Việc | Task |
|---|---|---|
| `crates/edp-analyze/src/lib.rs` (sửa); `crates/edp-theme/src/{lib,model,apply,tests}.rs` (sửa) | `Analysis.skin_fraction`, `auto_edit_with_skin`, số liệu vắng theo từng ảnh | 1 |
| `Cargo.toml` gốc (sửa); `crates/edp-mask/{Cargo.toml, src/lib.rs, tests/mask.rs}`, `models/selfie_multiclass_256x256.onnx` (chép), `models/MODEL.md`, `tools/mask/convert_tflite_to_onnx.py` (mới) | crate `edp-mask`, model | 2 |
| `tools/mask/skin_reference.py`, `crates/edp-mask/tests/skin_reference.rs` (mới) | so numpy và nhãn trên 100 ảnh | 3 |
| `crates/edp-engine/Cargo.toml`, `examples/theme_review.rs`, `tools/themes/check_recipes.py` (sửa); `examples/skin_review.rs` (mới) | công cụ duyệt và kiểm độc lập | 4 |
| `tools/mask/skin_extended.py` (mới) | chạy bộ ảnh mở rộng 37 RAW từng ảnh một | 5 |
| `docs/gd2/GD2d-results.md`, `GD2d.json` (mới) | kết quả | 6 |
| `docs/architecture/architecture.md`, `docs/ml/mask-ai.md`, `docs/specs/themes.md`, `docs/specs/recipe-theme.md` (cập nhật) | tài liệu, ADR-012 | 7 |


---

### Task 1: `Analysis.skin_fraction` và `auto_edit_with_skin`

**Giao diện:** Produces: `edp_analyze::Analysis.skin_fraction: Option<f64>` (`analyze` luôn đặt `None`); `edp_theme::auto_edit_with_skin<F>(img: &ImageBuf, theme: &Theme, skin: F) -> Result<ThemeResult, ThemeError> where F: FnOnce(&ImageBuf, f64) -> Result<f64, String>` (hàm nhận ảnh và EV chuẩn hóa; `Ok(f)` điền `skin_fraction`, `Err(m)` giữ `None` và thêm ghi chú `skin_fraction không tính được: {m}`); luật dùng `skin_fraction` bị bỏ qua khi `Analysis.skin_fraction` là `None` (xét theo từng ảnh, không còn `Metric::available()`); `auto_edit` giữ nguyên.

- [ ] **Bước 1: Sửa `crates/edp-analyze/src/lib.rs`:**

**Sửa `crates/edp-analyze/src/lib.rs`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
    pub mean_hue_warmth: f64,
    /// Ước lượng cân bằng trắng tự động tại `exposure_ev` (GĐ2c).
    pub wb: WbEstimate,
}

/// Vì sao `estimate_wb` áp hay không áp cân bằng trắng.
````

`new_string`:

````rust
    pub mean_hue_warmth: f64,
    /// Ước lượng cân bằng trắng tự động tại `exposure_ev` (GĐ2c).
    pub wb: WbEstimate,
    /// Tỷ lệ diện tích ảnh là da (0 đến 1), do `edp-mask` tính và nơi gọi điền (GĐ2d); `analyze` luôn để `None`.
    pub skin_fraction: Option<f64>,
}

/// Vì sao `estimate_wb` áp hay không áp cân bằng trắng.
````

Edit 2, `old_string`:

````rust
        mean_saturation: extra.mean_saturation,
        mean_hue_warmth: extra.mean_hue_warmth,
        wb,
    })
}

````

`new_string`:

````rust
        mean_saturation: extra.mean_saturation,
        mean_hue_warmth: extra.mean_hue_warmth,
        wb,
        skin_fraction: None,
    })
}

````

- [ ] **Bước 2: Sửa `crates/edp-theme/src/model.rs`:**

**Sửa `crates/edp-theme/src/model.rs`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
    pub targets: Targets,
}

/// Số liệu ảnh dùng trong điều kiện. `SkinFraction` và `DominantHue` đọc được nhưng chưa có (quy tắc dùng chúng bị bỏ qua khi áp).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
````

`new_string`:

````rust
    pub targets: Targets,
}

/// Số liệu ảnh dùng trong điều kiện. `SkinFraction` có khi nơi gọi điền `Analysis.skin_fraction` (GĐ2d); `DominantHue` chưa có. Quy tắc dùng số liệu vắng bị bỏ qua khi áp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
````

Edit 2, `old_string`:

````rust
        }
    }

    /// Có tính được ở GĐ2b không.
    pub fn available(self) -> bool {
        !matches!(self, Metric::SkinFraction | Metric::DominantHue)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
````

`new_string`:

````rust
        }
    }

}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
````

- [ ] **Bước 3: Sửa `crates/edp-theme/src/apply.rs`:**

**Sửa `crates/edp-theme/src/apply.rs`** bằng 3 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
        Metric::ClippedShadows => a.clipped_shadows,
        Metric::MeanSaturation => a.mean_saturation,
        Metric::MeanHueWarmth => a.mean_hue_warmth,
        Metric::SkinFraction | Metric::DominantHue => return None,
    })
}

/// Số liệu chưa có đầu tiên trong điều kiện (nếu có): quy tắc chứa nó bị bỏ qua nguyên quy tắc.
fn unavailable(c: &Cond) -> Option<Metric> {
    match c {
        Cond::Cmp(m) => (!m.metric.available()).then_some(m.metric),
        Cond::All(a) => a.all.iter().find_map(unavailable),
        Cond::Any(a) => a.any.iter().find_map(unavailable),
    }
}

````

`new_string`:

````rust
        Metric::ClippedShadows => a.clipped_shadows,
        Metric::MeanSaturation => a.mean_saturation,
        Metric::MeanHueWarmth => a.mean_hue_warmth,
        Metric::SkinFraction => return a.skin_fraction,
        Metric::DominantHue => return None,
    })
}

/// Số liệu chưa có của ảnh này đầu tiên trong điều kiện (nếu có): quy tắc chứa nó bị bỏ qua nguyên quy tắc.
fn unavailable(a: &Analysis, c: &Cond) -> Option<Metric> {
    match c {
        Cond::Cmp(m) => metric_value(a, m.metric).is_none().then_some(m.metric),
        Cond::All(x) => x.all.iter().find_map(|c| unavailable(a, c)),
        Cond::Any(x) => x.any.iter().find_map(|c| unavailable(a, c)),
    }
}

````

Edit 2, `old_string`:

````rust
    let mut value = serde_json::to_value(&recipe).map_err(|e| ThemeError::Internal(e.to_string()))?;
    let mut outcomes = Vec::with_capacity(theme.rules.len());
    for rule in &theme.rules {
        let status = if let Some(m) = unavailable(&rule.when) {
            RuleStatus::Skipped(format!("số liệu {} chưa có", m.name()))
        } else if !eval(analysis, &rule.when) {
            RuleStatus::NotMatched
````

`new_string`:

````rust
    let mut value = serde_json::to_value(&recipe).map_err(|e| ThemeError::Internal(e.to_string()))?;
    let mut outcomes = Vec::with_capacity(theme.rules.len());
    for rule in &theme.rules {
        let status = if let Some(m) = unavailable(analysis, &rule.when) {
            RuleStatus::Skipped(format!("số liệu {} chưa có", m.name()))
        } else if !eval(analysis, &rule.when) {
            RuleStatus::NotMatched
````

Edit 3, `old_string`:

````rust
    apply_theme(theme, &analysis)
}

````

`new_string`:

````rust
    apply_theme(theme, &analysis)
}

/// Như `auto_edit` nhưng điền `Analysis.skin_fraction` từ hàm `skin(ảnh, EV chuẩn hóa)` (GĐ2d; thường là `edp-mask::SkinModel::estimate`).
/// `Err(lý do)` giữ `skin_fraction = None` (quy tắc dùng nó bị bỏ qua như `auto_edit`) và ghi thêm một ghi chú.
pub fn auto_edit_with_skin<F>(img: &ImageBuf, theme: &Theme, skin: F) -> Result<ThemeResult, ThemeError>
where
    F: FnOnce(&ImageBuf, f64) -> Result<f64, String>,
{
    let params = NormalizeParams { mid_gray_luma: theme.normalize.targets.mid_gray_luma, ..NormalizeParams::default() };
    let mut analysis = analyze(img, &params).map_err(ThemeError::Analyze)?;
    let mut why = None;
    match skin(img, analysis.exposure_ev) {
        Ok(f) => analysis.skin_fraction = Some(f),
        Err(m) => why = Some(m),
    }
    let mut result = apply_theme(theme, &analysis)?;
    if let Some(m) = why {
        result.notes.push(format!("skin_fraction không tính được: {m}"));
    }
    Ok(result)
}

````

- [ ] **Bước 4: Sửa `crates/edp-theme/src/lib.rs`:**

**Sửa `crates/edp-theme/src/lib.rs`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
mod builtin;
mod model;

pub use apply::{apply_theme, auto_edit, RuleOutcome, RuleStatus, ThemeError, ThemeResult};
pub use builtin::builtin_themes;
pub use model::{Action, Cmp, Cond, ExposureMode, Metric, Name, Normalize, Op, Rule, Targets, Theme, WbSetting};

````

`new_string`:

````rust
mod builtin;
mod model;

pub use apply::{apply_theme, auto_edit, auto_edit_with_skin, RuleOutcome, RuleStatus, ThemeError, ThemeResult};
pub use builtin::builtin_themes;
pub use model::{Action, Cmp, Cond, ExposureMode, Metric, Name, Normalize, Op, Rule, Targets, Theme, WbSetting};

````

- [ ] **Bước 5: Sửa `crates/edp-theme/src/tests.rs`:**

**Sửa `crates/edp-theme/src/tests.rs`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
        mean_saturation: 0.05,
        mean_hue_warmth: 0.7,
        wb: wb_estimate(WbReason::TooFewNeutrals),
    }
}

````

`new_string`:

````rust
        mean_saturation: 0.05,
        mean_hue_warmth: 0.7,
        wb: wb_estimate(WbReason::TooFewNeutrals),
        skin_fraction: None,
    }
}

````

Edit 2, `old_string`:

````rust
        assert_eq!(r.notes.len(), 1, "{}: normalize.wb là auto nên có ghi chú", t.id);
    }
}

````

`new_string`:

````rust
        assert_eq!(r.notes.len(), 1, "{}: normalize.wb là auto nên có ghi chú", t.id);
    }
}

const SKIN_BASE: &str = r#"{"color":{"hsl":{"orange":{"sat":20}}}}"#;
const SKIN_RULE: &str = r#"{"clamp":{"path":"color.hsl.orange.sat","min":-10,"max":5}}"#;

fn run_with_skin(skin: Option<f64>) -> ThemeResult {
    let rules = format!("[{},{}]", rule("protect", &cmp("skin_fraction", ">", 0.05), SKIN_RULE), rule("hue", &cmp("dominant_hue", ">", 10.0), SKIN_RULE));
    let mut a = analysis();
    a.skin_fraction = skin;
    apply_theme(&theme_with(SKIN_BASE, "{}", &rules), &a).unwrap()
}

#[test]
fn skin_fraction_present_drives_the_rule_and_absent_skips_it() {
    let r = run_with_skin(Some(0.2));
    assert_eq!(status(&r, "protect"), RuleStatus::Applied);
    assert_eq!(r.recipe.color.hsl.orange.sat, 5.0, "kẹp 20 về biên 5");
    assert_eq!(r.analysis.skin_fraction, Some(0.2));
    let r = run_with_skin(Some(0.03));
    assert_eq!(status(&r, "protect"), RuleStatus::NotMatched);
    assert_eq!(r.recipe.color.hsl.orange.sat, 20.0);
    let r = run_with_skin(None);
    assert_eq!(status(&r, "protect"), RuleStatus::Skipped("số liệu skin_fraction chưa có".into()));
    assert_eq!(r.recipe.color.hsl.orange.sat, 20.0);
    assert_eq!(status(&r, "hue"), RuleStatus::Skipped("số liệu dominant_hue chưa có".into()), "dominant_hue vẫn chưa có");
}

#[test]
fn auto_edit_with_skin_passes_the_normalized_ev_and_records_errors() {
    let img = pattern_image(64, 48);
    let t = theme_with(SKIN_BASE, r#"{"wb":"as_shot"}"#, &format!("[{}]", rule("protect", &cmp("skin_fraction", ">", 0.05), SKIN_RULE)));
    let seen = std::cell::Cell::new(f64::NAN);
    let ok = auto_edit_with_skin(&img, &t, |i, ev| {
        assert_eq!((i.width, i.height), (64, 48));
        seen.set(ev);
        Ok(0.2)
    })
    .unwrap();
    assert_eq!(seen.get(), ok.analysis.exposure_ev, "hàm nhận EV chuẩn hóa, chưa cộng exposure_offset");
    assert_eq!(status(&ok, "protect"), RuleStatus::Applied);
    assert_eq!(ok.recipe.color.hsl.orange.sat, 5.0);
    let bad = auto_edit_with_skin(&img, &t, |_, _| Err("hỏng".to_string())).unwrap();
    assert_eq!(status(&bad, "protect"), RuleStatus::Skipped("số liệu skin_fraction chưa có".into()));
    assert_eq!(bad.notes, vec!["skin_fraction không tính được: hỏng".to_string()]);
    // không có skin: giống hệt auto_edit ngoài ghi chú
    let plain = auto_edit(&img, &t).unwrap();
    assert_eq!(plain.recipe, bad.recipe);
    assert_eq!(plain.analysis, bad.analysis);
    assert_eq!(plain.rules, bad.rules);
    assert!(plain.notes.is_empty());
}

#[test]
fn builtin_themes_apply_protect_skin_when_skin_fraction_is_high() {
    let img = pattern_image(64, 48);
    for t in builtin_themes().unwrap() {
        let r = auto_edit_with_skin(&img, &t, |_, _| Ok(0.3)).unwrap();
        assert!(r.recipe.validate().is_ok(), "{}", t.id);
        if let Some(o) = r.rules.iter().find(|o| o.id == "protect-skin") {
            assert_eq!(o.status, RuleStatus::Applied, "{}", t.id);
        }
        let low = auto_edit_with_skin(&img, &t, |_, _| Ok(0.0)).unwrap();
        if let Some(o) = low.rules.iter().find(|o| o.id == "protect-skin") {
            assert_eq!(o.status, RuleStatus::NotMatched, "{}", t.id);
        }
    }
}

````

- [ ] **Bước 6: Test.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo test -p edp-analyze --lib -j 2 -- --test-threads=1` (kỳ vọng `ok. 21 passed; 0 failed`, không đổi so với trước); `cargo test -p edp-theme -j 2 -- --test-threads=1` (kỳ vọng `ok. 18 passed; 0 failed`: 15 cũ cộng 3 mới `skin_fraction_present_drives_the_rule_and_absent_skips_it`, `auto_edit_with_skin_passes_the_normalized_ev_and_records_errors`, `builtin_themes_apply_protect_skin_when_skin_fraction_is_high`; không `warning`). Rồi `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2` và `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`).

- [ ] **Bước 7: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường. Controller sẽ so từng byte với bản đã kiểm chứng.


---

### Task 2: crate `edp-mask` và model

**Giao diện:** Consumes: không (độc lập với Task 1). Produces: `edp_mask::{SkinModel::load(&Path) -> Result<SkinModel, MaskError>, SkinModel::estimate(&self, &ImageBuf, ev: f64) -> Result<SkinEstimate, MaskError>, prepare_input(&ImageBuf, ev: f64) -> Result<Vec<f32>, MaskError>, SkinEstimate {skin_fraction: f64, class_map: Vec<u8>}, MaskError {Io, HashMismatch{expected, actual}, Model, InvalidImage}, MODEL_SHA256, INPUT_SIZE (256), CLASSES (6), SKIN_CLASSES ([2, 3]), REC2020_TO_SRGB}`.

- [ ] **Bước 1: Chép model và kiểm băm.** `New-Item -ItemType Directory -Force models`; `Copy-Item spikes\out\s6\model.onnx models\selfie_multiclass_256x256.onnx`; `(Get-FileHash models\selfie_multiclass_256x256.onnx -Algorithm SHA256).Hash.ToLower()` phải bằng `794ff87ff8288bdccf1e3469edb6575328b7c6a3d91b85d065ec9c960aed0470` và `(Get-Item models\selfie_multiclass_256x256.onnx).Length` bằng `16454520`; khác thì **dừng và báo**.

- [ ] **Bước 2: Sửa `Cargo.toml` gốc** (thêm crate vào `members` và hai phụ thuộc ghim):

**Sửa `Cargo.toml`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````toml
[workspace]
resolver = "2"
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw", "crates/edp-analyze", "crates/edp-export", "crates/edp-theme"]

[workspace.package]
edition = "2021"
````

`new_string`:

````toml
[workspace]
resolver = "2"
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw", "crates/edp-analyze", "crates/edp-export", "crates/edp-theme", "crates/edp-mask"]

[workspace.package]
edition = "2021"
````

Edit 2, `old_string`:

````toml
jpeg-encoder = "=0.7.1"
webp = "=0.3.1"
moxcms = "=0.9.2"

[profile.dev]
opt-level = 1
````

`new_string`:

````toml
jpeg-encoder = "=0.7.1"
webp = "=0.3.1"
moxcms = "=0.9.2"
tract-onnx = "=0.23.10"
sha2 = "=0.11.1"

[profile.dev]
opt-level = 1
````

- [ ] **Bước 3: Tạo `crates/edp-mask/Cargo.toml`:**

**Tạo `crates/edp-mask/Cargo.toml`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````toml
[package]
name = "edp-mask"
edition.workspace = true
version.workspace = true
license.workspace = true
publish.workspace = true

[dependencies]
edp-core = { path = "../edp-core" }
tract-onnx = { workspace = true }
sha2 = { workspace = true }

[dev-dependencies]
edp-engine = { path = "../edp-engine" }
serde_json = { workspace = true }
````

- [ ] **Bước 4: Tạo `crates/edp-mask/src/lib.rs`:**

**Tạo `crates/edp-mask/src/lib.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! `edp-mask`: tỷ lệ da (`skin_fraction`) bằng model phân đoạn người MediaPipe `selfie_multiclass_256x256` chạy qua `tract-onnx` (spec GĐ2d,
//! `docs/superpowers/specs/2026-11-14-edp-gd2d-skin-fraction-design.md`). Chỉ native (không vào `edp-wasm`). Ảnh không rời máy (NFR-011).
//! `SkinModel::load` kiểm SHA-256 của tệp model rồi nạp từ chính các byte đã kiểm; `estimate` chuẩn bị ảnh (mục 3.2 của spec) và đếm các ô lớp da.
use edp_core::ImageBuf;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::Arc;
use tract_onnx::prelude::*;

/// SHA-256 của `models/selfie_multiclass_256x256.onnx` (16454520 byte, tệp đã kiểm chứng ở spike S-6).
pub const MODEL_SHA256: &str = "794ff87ff8288bdccf1e3469edb6575328b7c6a3d91b85d065ec9c960aed0470";
/// Cạnh ảnh vào model (256 × 256).
pub const INPUT_SIZE: usize = 256;
/// Số lớp đầu ra của model (0 nền, 1 tóc, 2 da thân, 3 da mặt, 4 quần áo, 5 khác).
pub const CLASSES: usize = 6;
/// Lớp được tính là da: `body-skin` và `face-skin` (ánh xạ S-4).
pub const SKIN_CLASSES: [u8; 2] = [2, 3];

/// Ma trận Rec.2020 tuyến tính -> sRGB tuyến tính (D65, không đổi điểm trắng). Bản sao của `edp-engine::reference::color::rec2020_to_srgb()`;
/// test `matrix_matches_engine` giữ cho hai bản khớp.
pub const REC2020_TO_SRGB: [[f64; 3]; 3] = [
    [1.6604910021084347, -0.5876411387885496, -0.07284986331988486],
    [-0.12455047452159052, 1.13289989712596, -0.008349422604369487],
    [-0.01815076335490522, -0.10057889800800737, 1.1187296613629125],
];

#[derive(Clone, Debug, PartialEq)]
pub enum MaskError {
    Io(String),
    HashMismatch { expected: String, actual: String },
    Model(String),
    InvalidImage(String),
}

impl std::fmt::Display for MaskError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MaskError::Io(s) => write!(f, "không đọc được tệp model: {s}"),
            MaskError::HashMismatch { expected, actual } => write!(f, "băm SHA-256 của model không khớp: kỳ vọng {expected}, thực tế {actual}"),
            MaskError::Model(s) => write!(f, "lỗi model: {s}"),
            MaskError::InvalidImage(s) => write!(f, "ảnh không hợp lệ: {s}"),
        }
    }
}

impl std::error::Error for MaskError {}

/// Kết quả ước lượng: tỷ lệ ô da và bản đồ lớp để duyệt.
#[derive(Clone, Debug, PartialEq)]
pub struct SkinEstimate {
    /// (số ô 256 × 256 có lớp argmax thuộc `SKIN_CLASSES`) ÷ 65536.
    pub skin_fraction: f64,
    /// 256 × 256 lớp argmax (0 đến 5), hàng trước, từ trái sang phải.
    pub class_map: Vec<u8>,
}

pub struct SkinModel {
    plan: Arc<RunnableModel<TypedFact, Box<dyn TypedOp>>>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Mã hóa sRGB (ngưỡng 0,0031308; 12,92; 1,055; 2,4; 0,055) cho giá trị đã kẹp vào [0, 1].
fn srgb_encode(v: f64) -> f64 {
    if v > 0.0031308 {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    } else {
        12.92 * v
    }
}

/// Với mỗi ô đích (0..256) trên một chiều dài `n`: các (chỉ số nguồn, trọng số) theo phần diện tích phủ; tổng trọng số của một ô là `n / 256`.
fn bins(n: usize) -> Vec<Vec<(usize, f64)>> {
    let step = n as f64 / INPUT_SIZE as f64;
    (0..INPUT_SIZE)
        .map(|i| {
            let (a, b) = (i as f64 * step, (i + 1) as f64 * step);
            let first = a.floor() as usize;
            let last = (b.ceil() as usize).min(n);
            (first..last).map(|s| (s, ((s + 1) as f64).min(b) - (s as f64).max(a))).filter(|&(_, w)| w > 0.0).collect()
        })
        .collect()
}

/// Chuẩn bị đầu vào model: NHWC f32 `256 × 256 × 3`, giá trị trong [−1, 1]. Mục 3.2 của spec: nhân `2^ev`, kẹp [0, 1], trung bình theo diện tích trong
/// không gian tuyến tính (ảnh không vuông bị kéo giãn, không cắt), Rec.2020 -> sRGB tuyến tính (kẹp [0, 1]), mã hóa sRGB, `2v − 1`.
/// Giá trị không hữu hạn coi là 0. Tất định (thứ tự cộng cố định).
pub fn prepare_input(img: &ImageBuf, ev: f64) -> Result<Vec<f32>, MaskError> {
    if img.width == 0 || img.height == 0 {
        return Err(MaskError::InvalidImage(format!("kích thước {}x{}", img.width, img.height)));
    }
    if !ev.is_finite() {
        return Err(MaskError::InvalidImage(format!("EV không hữu hạn: {ev}")));
    }
    let (w, h) = (img.width as usize, img.height as usize);
    let scale = ev.exp2();
    let (bx, by) = (bins(w), bins(h));
    // bin cột của từng cột nguồn: (ô đích, trọng số)
    let mut col_bins: Vec<Vec<(usize, f64)>> = vec![Vec::new(); w];
    for (i, b) in bx.iter().enumerate() {
        for &(s, wt) in b {
            col_bins[s].push((i, wt));
        }
    }
    let mut row_bins: Vec<Vec<(usize, f64)>> = vec![Vec::new(); h];
    for (j, b) in by.iter().enumerate() {
        for &(s, wt) in b {
            row_bins[s].push((j, wt));
        }
    }
    let mut acc = vec![0.0f64; INPUT_SIZE * INPUT_SIZE * 3];
    let mut row = vec![0.0f64; INPUT_SIZE * 3];
    for y in 0..h {
        row.iter_mut().for_each(|v| *v = 0.0);
        for x in 0..w {
            let p = img.pixel(x as u32, y as u32);
            let v = [0, 1, 2].map(|c| {
                let t = p[c] as f64;
                if t.is_finite() { (t * scale).clamp(0.0, 1.0) } else { 0.0 }
            });
            for &(i, wt) in &col_bins[x] {
                for c in 0..3 {
                    row[i * 3 + c] += wt * v[c];
                }
            }
        }
        for &(j, wy) in &row_bins[y] {
            for k in 0..INPUT_SIZE * 3 {
                acc[j * INPUT_SIZE * 3 + k] += wy * row[k];
            }
        }
    }
    let norm = (w as f64 / INPUT_SIZE as f64) * (h as f64 / INPUT_SIZE as f64);
    let mut out = Vec::with_capacity(INPUT_SIZE * INPUT_SIZE * 3);
    for cell in 0..INPUT_SIZE * INPUT_SIZE {
        let lin = [0, 1, 2].map(|c| acc[cell * 3 + c] / norm);
        for r in REC2020_TO_SRGB.iter() {
            let v = (r[0] * lin[0] + r[1] * lin[1] + r[2] * lin[2]).clamp(0.0, 1.0);
            out.push((2.0 * srgb_encode(v) - 1.0) as f32);
        }
    }
    Ok(out)
}

impl SkinModel {
    /// Đọc tệp, kiểm SHA-256 với `MODEL_SHA256`, rồi nạp và tối ưu từ chính các byte đã kiểm (khoảng 0,2 giây: nạp một lần mỗi tiến trình).
    pub fn load(path: &Path) -> Result<SkinModel, MaskError> {
        let bytes = std::fs::read(path).map_err(|e| MaskError::Io(format!("{}: {e}", path.display())))?;
        let actual = sha256_hex(&bytes);
        if actual != MODEL_SHA256 {
            return Err(MaskError::HashMismatch { expected: MODEL_SHA256.to_string(), actual });
        }
        let model = |e: tract_onnx::prelude::TractError| MaskError::Model(e.to_string());
        let plan = tract_onnx::onnx()
            .model_for_read(&mut std::io::Cursor::new(bytes))
            .map_err(model)?
            .with_input_fact(0, f32::fact([1, INPUT_SIZE, INPUT_SIZE, 3]).into())
            .map_err(model)?
            .into_optimized()
            .map_err(model)?
            .into_runnable()
            .map_err(model)?;
        Ok(SkinModel { plan })
    }

    /// Chạy model trên ảnh tại EV chuẩn hóa `ev` (mục 3.2 của spec). Cùng ảnh, cùng EV, cùng model cho cùng kết quả.
    pub fn estimate(&self, img: &ImageBuf, ev: f64) -> Result<SkinEstimate, MaskError> {
        let input = prepare_input(img, ev)?;
        let model = |e: tract_onnx::prelude::TractError| MaskError::Model(e.to_string());
        let tensor = Tensor::from_shape(&[1, INPUT_SIZE, INPUT_SIZE, 3], &input).map_err(model)?;
        let outputs = self.plan.run(tvec!(tensor.into())).map_err(model)?;
        let out = outputs[0].to_plain_array_view::<f32>().map_err(model)?;
        if out.shape() != [1, INPUT_SIZE, INPUT_SIZE, CLASSES] {
            return Err(MaskError::Model(format!("hình dạng đầu ra {:?} khác [1, {INPUT_SIZE}, {INPUT_SIZE}, {CLASSES}]", out.shape())));
        }
        let flat: Vec<f32> = out.iter().copied().collect();
        let mut class_map = Vec::with_capacity(INPUT_SIZE * INPUT_SIZE);
        for cell in flat.chunks_exact(CLASSES) {
            let mut best = 0usize;
            for (k, v) in cell.iter().enumerate() {
                if *v > cell[best] {
                    best = k;
                }
            }
            class_map.push(best as u8);
        }
        let skin = class_map.iter().filter(|c| SKIN_CLASSES.contains(c)).count();
        Ok(SkinEstimate { skin_fraction: skin as f64 / (INPUT_SIZE * INPUT_SIZE) as f64, class_map })
    }
}
````

- [ ] **Bước 5: Tạo `crates/edp-mask/tests/mask.rs`:**

**Tạo `crates/edp-mask/tests/mask.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Test `edp-mask` (spec GĐ2d mục 3.8 điểm 1). Cần tệp model ở `models/` của dự án.
use edp_core::ImageBuf;
use edp_mask::*;
use std::path::PathBuf;

fn model_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/selfie_multiclass_256x256.onnx")
}

fn constant(w: u32, h: u32, v: f32) -> ImageBuf {
    ImageBuf::new(w, h, vec![v; (w * h * 3) as usize]).unwrap()
}

fn encode(v: f64) -> f64 {
    if v > 0.0031308 { 1.055 * v.powf(1.0 / 2.4) - 0.055 } else { 12.92 * v }
}

#[test]
fn matrix_matches_engine() {
    let m = edp_engine::reference::color::rec2020_to_srgb();
    for i in 0..3 {
        for j in 0..3 {
            assert!((m[i][j] - REC2020_TO_SRGB[i][j]).abs() < 1e-12, "[{i}][{j}]");
        }
    }
}

#[test]
fn prepare_input_gray_is_exact_and_normalizes_any_size() {
    // xám phẳng (Rec.2020 và sRGB cùng D65: xám giữ xám); kích thước không chia hết 256 vẫn ra đúng hằng số
    for (w, h) in [(512u32, 512u32), (300, 200), (100, 37), (1, 1)] {
        let x = prepare_input(&constant(w, h, 0.18), 0.0).unwrap();
        assert_eq!(x.len(), 256 * 256 * 3);
        let want = (2.0 * encode(0.18) - 1.0) as f32;
        assert!(x.iter().all(|v| (v - want).abs() < 1e-5), "{w}x{h}: {} đến {}", x.iter().cloned().fold(f32::MAX, f32::min), x.iter().cloned().fold(f32::MIN, f32::max));
    }
    // EV +1 nhân đôi giá trị tuyến tính; giá trị cháy bị kẹp về 1 (x = 1)
    let up = prepare_input(&constant(64, 64, 0.18), 1.0).unwrap();
    assert!((up[0] - (2.0 * encode(0.36) - 1.0) as f32).abs() < 1e-5);
    let hot = prepare_input(&constant(64, 64, 100.0), 0.0).unwrap();
    assert!(hot.iter().all(|v| (v - 1.0).abs() < 1e-6));
    // không hữu hạn coi là 0 (x = −1)
    let nan = prepare_input(&constant(8, 8, f32::NAN), 0.0).unwrap();
    assert!(nan.iter().all(|v| (v + 1.0).abs() < 1e-6));
}

#[test]
fn prepare_input_averages_by_area() {
    // nửa trái 0, nửa phải 1 ở 512 × 512: cột 0..127 ra −1, cột 128..255 ra +1
    let mut data = vec![0.0f32; 512 * 512 * 3];
    for y in 0..512usize {
        for x in 256..512usize {
            for c in 0..3 {
                data[(y * 512 + x) * 3 + c] = 1.0;
            }
        }
    }
    let x = prepare_input(&ImageBuf::new(512, 512, data).unwrap(), 0.0).unwrap();
    assert!((x[0] + 1.0).abs() < 1e-6 && (x[(100 * 256 + 127) * 3] + 1.0).abs() < 1e-6);
    assert!((x[(100 * 256 + 128) * 3] - 1.0).abs() < 1e-6 && (x[(255 * 256 + 255) * 3 + 2] - 1.0).abs() < 1e-6);
    // 384 chia 256 = 1,5 pixel mỗi ô: ô 0 phủ pixel 0 và nửa pixel 1; ảnh 0 ở pixel chẵn và 1 ở pixel lẻ -> (0·1 + 1·0,5)/1,5 = 1/3
    let mut d2 = vec![0.0f32; 384 * 4 * 3];
    for y in 0..4usize {
        for x in (1..384usize).step_by(2) {
            for c in 0..3 {
                d2[(y * 384 + x) * 3 + c] = 1.0;
            }
        }
    }
    let x = prepare_input(&ImageBuf::new(384, 4, d2).unwrap(), 0.0).unwrap();
    let third = (2.0 * encode(1.0 / 3.0) - 1.0) as f32;
    assert!((x[0] - third).abs() < 1e-5, "{} và {third}", x[0]);
}

#[test]
fn invalid_input_is_rejected() {
    assert!(matches!(prepare_input(&ImageBuf::zeros(0, 5), 0.0), Err(MaskError::InvalidImage(_))));
    assert!(matches!(prepare_input(&constant(4, 4, 0.5), f64::NAN), Err(MaskError::InvalidImage(_))));
}

#[test]
fn wrong_hash_missing_file_are_rejected() {
    let dir = std::env::temp_dir().join("edp_mask_test_hash");
    std::fs::create_dir_all(&dir).unwrap();
    let bad = dir.join("not_the_model.onnx");
    std::fs::write(&bad, b"khong phai model").unwrap();
    match SkinModel::load(&bad) {
        Err(MaskError::HashMismatch { expected, actual }) => {
            assert_eq!(expected, MODEL_SHA256);
            assert_ne!(actual, MODEL_SHA256);
        }
        other => panic!("mong HashMismatch, được {:?}", other.map(|_| ())),
    }
    assert!(matches!(SkinModel::load(&dir.join("khong_co.onnx")), Err(MaskError::Io(_))));
}

#[test]
fn estimate_is_deterministic_and_in_range() {
    let m = SkinModel::load(&model_path()).expect("nạp model");
    // ảnh nhẹ có cấu trúc, không vuông
    let (w, h) = (200u32, 120u32);
    let mut data = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let t = (x + y) as f32 / (w + h) as f32;
            data.extend_from_slice(&[0.2 + 0.4 * t, 0.12 + 0.2 * t, 0.08 + 0.1 * (1.0 - t)]);
        }
    }
    let img = ImageBuf::new(w, h, data).unwrap();
    let a = m.estimate(&img, 0.5).unwrap();
    let b = m.estimate(&img, 0.5).unwrap();
    assert_eq!(a, b, "hai lần chạy giống từng bit");
    assert!((0.0..=1.0).contains(&a.skin_fraction));
    assert_eq!(a.class_map.len(), 256 * 256);
    assert!(a.class_map.iter().all(|&c| (c as usize) < CLASSES));
    let skin = a.class_map.iter().filter(|c| SKIN_CLASSES.contains(c)).count();
    assert_eq!(a.skin_fraction, skin as f64 / 65536.0);
    // ảnh vuông và không vuông đều ra kết quả hữu hạn; EV khác nhau cho kết quả hợp lệ
    let sq = m.estimate(&constant(64, 64, 0.2), 0.0).unwrap();
    assert!((0.0..=1.0).contains(&sq.skin_fraction));
}
````

- [ ] **Bước 6: Tạo `models/MODEL.md`:**

**Tạo `models/MODEL.md`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````markdown
# Model tỷ lệ da: `selfie_multiclass_256x256.onnx`

Dùng bởi crate `edp-mask` (spec GĐ2d: `docs/superpowers/specs/2026-11-14-edp-gd2d-skin-fraction-design.md`). Chỉ chạy cục bộ, không gửi ảnh ra ngoài (NFR-011). Bảng giấy phép theo NFR-016.

| Mục | Giá trị |
|---|---|
| Tệp | `models/selfie_multiclass_256x256.onnx`, 16 454 520 byte |
| SHA-256 (ghim trong `edp_mask::MODEL_SHA256`) | `794ff87ff8288bdccf1e3469edb6575328b7c6a3d91b85d065ec9c960aed0470` |
| Nguồn gốc | MediaPipe Multiclass Selfie Segmentation, bản `float32`, `selfie_multiclass_256x256.tflite`, tải từ URL chính thức `https://storage.googleapis.com/mediapipe-models/image_segmenter/selfie_multiclass_256x256/float32/latest/selfie_multiclass_256x256.tflite` (spike S-4, `docs/spikes/S-4-mediapipe-probe.md`) |
| SHA-256 của `.tflite` | `c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0` (16 371 837 byte) |
| Chuyển đổi | `tf2onnx` 1.17.0 (`python -m tf2onnx.convert --tflite <tflite> --output <onnx>`), TensorFlow 2.22.0rc0 (**bản ứng viên**), opset 15; kiểm bằng spike S-6 (`docs/spikes/S-6-results.md`). Tái tạo: `tools/mask/convert_tflite_to_onnx.py` (venv riêng) |
| Đầu vào | `[1, 256, 256, 3]` f32 NHWC, giá trị `x/127,5 − 1` (dải −1 đến 1); chuẩn bị ảnh theo spec GĐ2d mục 3.2 |
| Đầu ra | `[1, 256, 256, 6]` f32 NHWC; lớp 0 nền, 1 tóc, 2 da thân, 3 da mặt, 4 quần áo, 5 khác. `skin_fraction` tính trên lớp 2 và 3 |
| Chạy bằng | `tract-onnx` 0.23.10 (thuần Rust, CPU), `docs/architecture/architecture.md` ADR-012 |

## Giấy phép (NFR-016, công cụ nội bộ nghiên cứu, không thương mại: CR-001, DEC-032)

| Thành phần | Giấy phép ghi trên nguồn | Điều chưa biết |
|---|---|---|
| Model MediaPipe Multiclass Selfie Segmentation | Apache 2.0 theo model card của Google (`docs/spikes/S-4-candidates-addendum.md`) | Dữ liệu huấn luyện không được nêu; chưa tìm điều khoản chung của MediaPipe áp cho tệp model; chưa có tư vấn pháp lý (RISK-006, RISK-010) |
| `tract-onnx`, `tract-tflite` (crates.io) | MIT hoặc Apache-2.0 (`cargo info`) | |
| `tf2onnx` 1.17.0, TensorFlow 2.22.0rc0 (chỉ công cụ chuyển đổi, không nằm trong sản phẩm) | Apache-2.0 (metadata gói) | TensorFlow là bản ứng viên, chỉ thử một lần |
| Dữ liệu đo (FaceSynthetics, ảnh tổng hợp) | R-UDA, nghiên cứu phi thương mại (`docs/spikes/S-4-mediapipe-eval.md`) | Chỉ dùng nội bộ cho đo; không phân phối |

## Giới hạn đã biết

- Đo trên ảnh mặt tổng hợp, mọi ảnh là chân dung; chưa đo trên RAW thật hay nhóm tông da (bộ dữ liệu không có nhãn tông da).
- Model nhầm ở một số ca (râu, kính, mũ bị coi là da hoặc tóc; áo treo coi là quần áo): `docs/spikes/S-4-mediapipe-eval.md`.
- Đổi model là đổi băm và phiên bản; mask cũ giữ `model_id` (`docs/ml/mask-ai.md` mục 6).

## Kiểm tái tạo (controller, 2026-11-14)

Chạy lại `tools/mask/convert_tflite_to_onnx.py` trong venv của S-6 cho tệp 16 454 560 byte, SHA-256 `5366a1ff987db452c63e2be4c146e041de88b2b28cb0fcff689b1e9af6cdbe28`: **khác băm đã ghim** (lệch 40 byte, chưa tra nguyên nhân). Đầu ra của hai tệp trên 10 ảnh đầu vào (onnxruntime CPU) giống nhau, chênh tối đa 0. Vì vậy `MODEL_SHA256` giữ băm của tệp đã kiểm chứng ở S-6; dựng lại không cho băm giống, chỉ cho kết quả số học giống.
````

- [ ] **Bước 7: Tạo `tools/mask/convert_tflite_to_onnx.py`** (chỉ tạo tệp; **không chạy**, vì cần venv riêng có TensorFlow; sản phẩm không dùng):

**Tạo `tools/mask/convert_tflite_to_onnx.py`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````python
"""Tái tạo `models/selfie_multiclass_256x256.onnx` từ `.tflite` (spec GĐ2d mục 3.4). Chỉ để minh bạch nguồn gốc; sản phẩm KHÔNG chạy script này.

Cần một venv RIÊNG (không phải `spikes\\.venv`) có `tf2onnx` 1.17.0 và `tensorflow` 2.22.0rc0 (bản ứng viên; ghi ở `models/MODEL.md`).
Dùng: <python của venv riêng> -X utf8 tools/mask/convert_tflite_to_onnx.py <tệp .tflite> <tệp .onnx ra>
In SHA-256 và kích thước của kết quả. Băm có thể khác băm đã ghim (`edp_mask::MODEL_SHA256`) nếu phiên bản công cụ khác: tệp đã ghim là tệp đã kiểm chứng ở spike S-6;
script chỉ cho phép dựng lại và so sánh bằng số (chênh tối đa so với LiteRT), xem `docs/spikes/S-6-results.md`.
"""
import hashlib
import subprocess
import sys
from pathlib import Path

PINNED_SHA256 = "794ff87ff8288bdccf1e3469edb6575328b7c6a3d91b85d065ec9c960aed0470"
TFLITE_SHA256 = "c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0"


def sha256(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    got = sha256(src)
    if got != TFLITE_SHA256:
        sys.exit(f"băm của .tflite không khớp: {got} (kỳ vọng {TFLITE_SHA256})")
    subprocess.run([sys.executable, "-m", "tf2onnx.convert", "--tflite", str(src), "--output", str(dst)], check=True)
    out = sha256(dst)
    print(f"{dst}: {dst.stat().st_size} byte, SHA-256 {out}")
    print("khớp băm đã ghim" if out == PINNED_SHA256 else f"KHÁC băm đã ghim {PINNED_SHA256}: kiểm lại bằng số trước khi thay model (đổi model là đổi MODEL_SHA256 và phiên bản)")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(64)
    main()
````

- [ ] **Bước 8: Test** (chạy nền; lần build đầu khoảng 10 phút vì biên dịch `tract-onnx`). `cargo test -p edp-mask --test mask -j 2 -- --test-threads=1`. Kỳ vọng `ok. 6 passed; 0 failed` (`matrix_matches_engine`, `prepare_input_gray_is_exact_and_normalizes_any_size`, `prepare_input_averages_by_area`, `invalid_input_is_rejected`, `wrong_hash_missing_file_are_rejected`, `estimate_is_deterministic_and_in_range`), không `warning`. Ghi thời gian build.

- [ ] **Bước 9: Báo cáo** (như Task 1 Bước 7).


---

### Task 3: so `edp-mask` với numpy độc lập và với nhãn (100 ảnh)

**Giao diện:** Consumes: Task 2. Produces: `tools/mask/skin_reference.py <thư mục FaceSynthetics> <model .onnx> <thư mục ra>` (ghi 100 tệp `NNNNNN.f32` tuyến tính Rec.2020 và `reference.json`); test `rust_matches_numpy_reference_and_correlates_with_labels` (cần `EDP_SKIN_REF`).

- [ ] **Bước 1: Tạo `tools/mask/skin_reference.py`:**

**Tạo `tools/mask/skin_reference.py`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````python
"""Tham chiếu numpy độc lập cho `edp-mask` (spec GĐ2d mục 3.5, 3.8 điểm 2 và 3).

Đổi 100 ảnh FaceSynthetics (sRGB 8-bit, ảnh tổng hợp) sang `.f32` tuyến tính Rec.2020 (định dạng `ImageBuf` của dự án), rồi tự cài bước chuẩn bị ảnh
của mục 3.2 (nhân 2^EV, kẹp, trung bình theo diện tích, ma trận, mã hóa sRGB, 2v-1) và chạy onnxruntime (CPU) để lấy `skin_fraction` tham chiếu.
Không dùng mã Rust. Ghi `reference.json` kèm tỷ lệ da theo nhãn.

Dùng: py -X utf8 tools/mask/skin_reference.py <thư mục ảnh FaceSynthetics> <tệp model .onnx> <thư mục ra>
"""
import hashlib
import json
import sys
from pathlib import Path

import numpy as np
import onnxruntime as ort
from PIL import Image

ort.set_default_logger_severity(3)  # chỉ lỗi (onnxruntime in cảnh báo `tf_half_pixel_for_nn` cho model này)
N = 256
GT_SKIN = (1, 2, 7, 8, 12)  # ánh xạ nhãn của S-4
SKIN_CLASSES = (2, 3)
EV = 0.0

D65 = (0.3127, 0.3290)
SRGB_P = ((0.640, 0.330), (0.300, 0.600), (0.150, 0.060))
BT2020_P = ((0.708, 0.292), (0.170, 0.797), (0.131, 0.046))


def rgb_to_xyz(p, white):
    xy = lambda c: np.array([c[0] / c[1], 1.0, (1 - c[0] - c[1]) / c[1]])
    prim = np.stack([xy(c) for c in p], axis=1)  # cột = màu cơ bản
    w = xy(white)
    s = np.linalg.solve(prim, w)
    return prim * s


M_REC2020_TO_SRGB = np.linalg.inv(rgb_to_xyz(SRGB_P, D65)) @ rgb_to_xyz(BT2020_P, D65)
M_SRGB_TO_REC2020 = np.linalg.inv(M_REC2020_TO_SRGB)


def srgb_decode(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def srgb_encode(v):
    return np.where(v > 0.0031308, 1.055 * np.power(v, 1 / 2.4) - 0.055, 12.92 * v)


def area_matrix(n):
    """Ma trận N × n: hàng i có trọng số phủ diện tích của ô i trên n pixel, chuẩn hóa tổng bằng 1."""
    step = n / N
    m = np.zeros((N, n), dtype=np.float64)
    for i in range(N):
        a, b = i * step, (i + 1) * step
        for s in range(int(np.floor(a)), min(int(np.ceil(b)), n)):
            m[i, s] = min(s + 1, b) - max(s, a)
    return m / step


def prepare(img_lin, ev):
    """img_lin: H × W × 3 float tuyến tính Rec.2020 -> 1 × 256 × 256 × 3 float32 trong [-1, 1] (mục 3.2)."""
    h, w, _ = img_lin.shape
    x = np.clip(np.where(np.isfinite(img_lin), img_lin.astype(np.float64) * (2.0 ** ev), 0.0), 0.0, 1.0)
    wy, wx = area_matrix(h), area_matrix(w)
    small = np.einsum("ih,hwc,jw->ijc", wy, x, wx, optimize=True)
    srgb_lin = np.clip(small @ M_REC2020_TO_SRGB.T, 0.0, 1.0)
    return (2.0 * srgb_encode(srgb_lin) - 1.0).astype(np.float32)[None]


def main():
    data_dir, model, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    out.mkdir(parents=True, exist_ok=True)
    sess = ort.InferenceSession(str(model), providers=["CPUExecutionProvider"])
    name = sess.get_inputs()[0].name
    files, ref, gt, hw = [], [], [], None
    for i in range(100):
        stem = f"{i:06d}"
        srgb = np.array(Image.open(data_dir / f"{stem}.png").convert("RGB")).astype(np.float64) / 255.0
        lin2020 = (srgb_decode(srgb) @ M_SRGB_TO_REC2020.T).astype(np.float32)
        lin2020.tofile(out / f"{stem}.f32")  # HWC, little-endian (máy x86)
        back = np.fromfile(out / f"{stem}.f32", dtype="<f4").reshape(lin2020.shape)
        x = prepare(back, EV)
        y = sess.run(None, {name: x})[0]
        cls = y.argmax(-1)
        ref.append(float(np.isin(cls, SKIN_CLASSES).mean()))
        seg = np.array(Image.open(data_dir / f"{stem}_seg.png"))
        seg = seg[..., 0] if seg.ndim == 3 else seg
        gt.append(float(np.isin(seg, GT_SKIN).mean()))
        files.append(stem)
        hw = list(lin2020.shape[:2])
    ref_a, gt_a = np.array(ref), np.array(gt)
    summary = {
        "model_sha256": hashlib.sha256(model.read_bytes()).hexdigest(),
        "ev": EV,
        "height_width": hw,
        "files": files,
        "ref_fraction": ref,
        "gt_fraction": gt,
        "corr_ref_vs_gt": float(np.corrcoef(ref_a, gt_a)[0, 1]),
        "mae_ref_vs_gt": float(np.abs(ref_a - gt_a).mean()),
        "bias_ref_vs_gt": float((ref_a - gt_a).mean()),
    }
    (out / "reference.json").write_text(json.dumps(summary, indent=1), encoding="utf-8")
    print("100 ảnh: tương quan tham chiếu so nhãn %.4f, MAE %.4f, bias %+.4f" % (summary["corr_ref_vs_gt"], summary["mae_ref_vs_gt"], summary["bias_ref_vs_gt"]))


if __name__ == "__main__":
    main()
````

- [ ] **Bước 2: Tạo `crates/edp-mask/tests/skin_reference.rs`:**

**Tạo `crates/edp-mask/tests/skin_reference.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! So `edp-mask` với tham chiếu numpy độc lập và với nhãn trên 100 ảnh FaceSynthetics (spec GĐ2d mục 3.8 điểm 2 và 3).
//! Cần biến môi trường `EDP_SKIN_REF`: thư mục có `NNNNNN.f32` và `reference.json` do `tools/mask/skin_reference.py` sinh (thiếu thì test hỏng, không bỏ qua).
use edp_core::ImageBuf;
use edp_mask::SkinModel;
use std::path::PathBuf;

fn corr(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        sab += (x - ma) * (y - mb);
        saa += (x - ma) * (x - ma);
        sbb += (y - mb) * (y - mb);
    }
    sab / (saa * sbb).sqrt()
}

#[test]
fn rust_matches_numpy_reference_and_correlates_with_labels() {
    let dir = PathBuf::from(std::env::var("EDP_SKIN_REF").expect("đặt EDP_SKIN_REF tới thư mục tham chiếu da (xem plan GĐ2d)"));
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("reference.json")).unwrap()).unwrap();
    let hw = (j["height_width"][0].as_u64().unwrap() as u32, j["height_width"][1].as_u64().unwrap() as u32);
    let files: Vec<String> = j["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    let reference: Vec<f64> = j["ref_fraction"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    let gt: Vec<f64> = j["gt_fraction"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!(j["model_sha256"].as_str().unwrap(), edp_mask::MODEL_SHA256, "tham chiếu sinh bằng model khác");
    assert_eq!(files.len(), 100);
    let model = SkinModel::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/selfie_multiclass_256x256.onnx")).expect("nạp model");
    let (mut got, mut max_diff) = (Vec::new(), 0.0f64);
    for (k, stem) in files.iter().enumerate() {
        let data: Vec<f32> = std::fs::read(dir.join(format!("{stem}.f32"))).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let img = ImageBuf::new(hw.1, hw.0, data).unwrap();
        let f = model.estimate(&img, 0.0).unwrap().skin_fraction;
        max_diff = max_diff.max((f - reference[k]).abs());
        got.push(f);
    }
    let c = corr(&got, &gt);
    let mae = got.iter().zip(&gt).map(|(a, b)| (a - b).abs()).sum::<f64>() / 100.0;
    let bias = got.iter().zip(&gt).map(|(a, b)| a - b).sum::<f64>() / 100.0;
    let same = got.iter().zip(&gt).filter(|(a, b)| (**a > 0.05) == (**b > 0.05)).count();
    println!("chênh tối đa so numpy {max_diff:.3e}; tương quan so nhãn {c:.4}; MAE {mae:.4}; bias {bias:+.4}; trùng quyết định ngưỡng 0,05: {same}/100");
    assert!(max_diff <= 1e-3, "chênh so với numpy {max_diff}");
    assert!(c >= 0.65, "tương quan so với nhãn {c}");
}
````

- [ ] **Bước 3: Tham chiếu numpy.** `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\mask\skin_reference.py spikes\samples\masks_eval\facesynthetics_100_raw models\selfie_multiclass_256x256.onnx target\review\e2\skin` (khoảng 20 giây). Kỳ vọng dòng cuối `100 ảnh: tương quan tham chiếu so nhãn 0.7085, MAE 0.0186, bias +0.0176` (số của controller; ghi **số thật**), và thư mục có 100 tệp `.f32` cùng `reference.json`.

- [ ] **Bước 4: So Rust với numpy và nhãn.** `$env:EDP_SKIN_REF="E:\Project\EDP\target\review\e2\skin"; cargo test -p edp-mask --test skin_reference -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng `ok. 1 passed; 0 failed`; dòng in ra `chênh tối đa so numpy 0.000e0; tương quan so nhãn 0.7085; MAE 0.0186; bias +0.0176; trùng quyết định ngưỡng 0,05: 100/100` (số của controller; ghi **số thật**; dung sai của test: chênh ≤ 1e-3 và tương quan ≥ 0,65). Test không bỏ qua khi thiếu biến môi trường (hỏng: báo controller).

- [ ] **Bước 5: Báo cáo** (như Task 1 Bước 7), kèm toàn bộ đầu ra Bước 3 và 4.


---

### Task 4: công cụ duyệt `skin_review`, `theme_review --skin-model` và kiểm độc lập

**Giao diện:** Consumes: Task 1 đến 3. Produces: ví dụ mới `skin_review <thư mục đích> <thư mục .f32> <model .onnx> [--names ...] [--theme neutral-muse] [--long-edge N]` (mỗi ảnh: `contact_<tên>.png` lưới 3 cột × 1 hàng: chủ đề không có `skin_fraction`, có `skin_fraction`, ảnh với vùng da tô hồng 40%; `<tên>/<chủ đề>_no_skin.recipe.json`, `<tên>/<chủ đề>_skin.recipe.json`; `report.json`); `theme_review` có thêm `--skin-model <model .onnx>` (dùng `auto_edit_with_skin`) và `analysis.skin_fraction` trong `report.json`; `check_recipes.py` kiểm luật `skin_fraction`.

- [ ] **Bước 1: Sửa `crates/edp-engine/Cargo.toml`** (thêm `edp-mask` vào dev-dependencies không phải wasm):

**Sửa `crates/edp-engine/Cargo.toml`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````toml
edp-analyze = { path = "../edp-analyze" }
edp-export = { path = "../edp-export" }
edp-theme = { path = "../edp-theme" }

````

`new_string`:

````toml
edp-analyze = { path = "../edp-analyze" }
edp-export = { path = "../edp-export" }
edp-theme = { path = "../edp-theme" }
edp-mask = { path = "../edp-mask" }

````

- [ ] **Bước 2: Sửa `crates/edp-engine/examples/theme_review.rs`:**

**Sửa `crates/edp-engine/examples/theme_review.rs`** bằng 5 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! Công cụ duyệt chủ đề (spec GĐ2b mục 3.8): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → `auto_edit` cho từng chủ đề trên ẢNH ĐẦY ĐỦ → thu nhỏ trong không gian tuyến tính
//! (`edp_export::resize_linear`) → render GPU (đích sRGB) → PNG 8-bit. Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example theme_review -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> [--names nef,arw,cr2,cr3,r6,white] [--long-edge 1280]
//! Với mỗi ảnh `<tên>` ghi vào `<thư mục đích>/<tên>/`: `baseline.png` (chỉ chuẩn hóa phơi sáng của GĐ2a, Recipe trung tính), `<id chủ đề>.png`, `<id chủ đề>.recipe.json`,
//! và bảng ghép `contact_<tên>.png` (lưới 3 cột × 2 hàng, mỗi ô cạnh dài bằng nửa `--long-edge`; thứ tự: baseline, studio-pro, dreamy-muse / neutral-muse, elegant, warm-film).
//! `<thư mục đích>/report.json`: EV, số liệu ảnh, quy tắc nào chạy hay bị bỏ, trường bị kẹp, ghi chú từng chủ đề.
````

`new_string`:

````rust
//! Công cụ duyệt chủ đề (spec GĐ2b mục 3.8): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → `auto_edit` cho từng chủ đề trên ẢNH ĐẦY ĐỦ → thu nhỏ trong không gian tuyến tính
//! (`edp_export::resize_linear`) → render GPU (đích sRGB) → PNG 8-bit. Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example theme_review -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> [--names nef,arw,cr2,cr3,r6,white] [--long-edge 1280] [--skin-model models/selfie_multiclass_256x256.onnx]
//! Có `--skin-model` (GĐ2d): nạp model một lần và dùng `auto_edit_with_skin` (EV chuẩn hóa của từng chủ đề) nên luật `protect-skin` chạy; không có thì `skin_fraction` vắng như GĐ2c.
//! Với mỗi ảnh `<tên>` ghi vào `<thư mục đích>/<tên>/`: `baseline.png` (chỉ chuẩn hóa phơi sáng của GĐ2a, Recipe trung tính), `<id chủ đề>.png`, `<id chủ đề>.recipe.json`,
//! và bảng ghép `contact_<tên>.png` (lưới 3 cột × 2 hàng, mỗi ô cạnh dài bằng nửa `--long-edge`; thứ tự: baseline, studio-pro, dreamy-muse / neutral-muse, elegant, warm-film).
//! `<thư mục đích>/report.json`: EV, số liệu ảnh, quy tắc nào chạy hay bị bỏ, trường bị kẹp, ghi chú từng chủ đề.
````

Edit 2, `old_string`:

````rust
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_theme::{auto_edit, builtin_themes, RuleStatus};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::Instant;
````

`new_string`:

````rust
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_mask::SkinModel;
use edp_theme::{auto_edit, auto_edit_with_skin, builtin_themes, RuleStatus};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::Instant;
````

Edit 3, `old_string`:

````rust
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6", "white"].iter().map(|s| s.to_string()).collect();
    let mut long_edge = 1280u32;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = args.next().expect("thiếu danh sách tên").split(',').map(|s| s.to_string()).collect(),
            "--long-edge" => long_edge = args.next().expect("thiếu số").parse().expect("--long-edge phải là số"),
            other => panic!("tham số lạ: {other}"),
        }
    }
````

`new_string`:

````rust
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6", "white"].iter().map(|s| s.to_string()).collect();
    let mut long_edge = 1280u32;
    let mut skin_model: Option<SkinModel> = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = args.next().expect("thiếu danh sách tên").split(',').map(|s| s.to_string()).collect(),
            "--long-edge" => long_edge = args.next().expect("thiếu số").parse().expect("--long-edge phải là số"),
            "--skin-model" => skin_model = Some(SkinModel::load(Path::new(&args.next().expect("thiếu đường dẫn model"))).expect("nạp model da")),
            other => panic!("tham số lạ: {other}"),
        }
    }
````

Edit 4, `old_string`:

````rust
        let big = long_edge.min(long);
        let half = (long_edge / 2).min(long);
        let (big_img, half_img) = (resize_linear(&img, big).expect("resize"), resize_linear(&img, half).expect("resize"));
        let results: Vec<_> = themes.iter().map(|th| (th, auto_edit(&img, th).unwrap_or_else(|e| panic!("{name}/{}: {e}", th.id)))).collect();
        let (iw, ih) = (img.width, img.height);
        drop(img);
        let baseline = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{base_ev}}}}}"#)).unwrap();
````

`new_string`:

````rust
        let big = long_edge.min(long);
        let half = (long_edge / 2).min(long);
        let (big_img, half_img) = (resize_linear(&img, big).expect("resize"), resize_linear(&img, half).expect("resize"));
        let results: Vec<_> = themes
            .iter()
            .map(|th| {
                let r = match &skin_model {
                    Some(m) => auto_edit_with_skin(&img, th, |i, ev| m.estimate(i, ev).map(|e| e.skin_fraction).map_err(|e| e.to_string())),
                    None => auto_edit(&img, th),
                };
                (th, r.unwrap_or_else(|e| panic!("{name}/{}: {e}", th.id)))
            })
            .collect();
        let (iw, ih) = (img.width, img.height);
        drop(img);
        let baseline = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{base_ev}}}}}"#)).unwrap();
````

Edit 5, `old_string`:

````rust
                    "clamped": res.clamped.iter().map(|c| json!({"path": c.path, "before": c.before, "after": c.after})).collect::<Vec<_>>(),
                    "notes": res.notes,
                    "analysis": {"exposure_ev": a.exposure_ev, "limited_by": format!("{:?}", a.limited_by), "mean_luma": a.mean_luma, "luma_p05": a.luma_p05, "luma_p95": a.luma_p95,
                                 "clipped_highlights": a.clipped_highlights, "clipped_shadows": a.clipped_shadows, "mean_saturation": a.mean_saturation, "mean_hue_warmth": a.mean_hue_warmth,
                                 "wb": {"applied": a.wb.applied, "clamped": a.wb.clamped, "reason": format!("{:?}", a.wb.reason), "kelvin": a.wb.kelvin, "tint": a.wb.tint, "raw_kelvin": a.wb.raw_kelvin,
                                        "raw_tint": a.wb.raw_tint, "cast_mired": a.wb.cast_mired, "neutral_count": a.wb.neutral_count, "neutral_fraction": a.wb.neutral_fraction}},
                }),
````

`new_string`:

````rust
                    "clamped": res.clamped.iter().map(|c| json!({"path": c.path, "before": c.before, "after": c.after})).collect::<Vec<_>>(),
                    "notes": res.notes,
                    "analysis": {"exposure_ev": a.exposure_ev, "limited_by": format!("{:?}", a.limited_by), "mean_luma": a.mean_luma, "luma_p05": a.luma_p05, "luma_p95": a.luma_p95,
                                 "clipped_highlights": a.clipped_highlights, "clipped_shadows": a.clipped_shadows, "mean_saturation": a.mean_saturation, "mean_hue_warmth": a.mean_hue_warmth, "skin_fraction": a.skin_fraction,
                                 "wb": {"applied": a.wb.applied, "clamped": a.wb.clamped, "reason": format!("{:?}", a.wb.reason), "kelvin": a.wb.kelvin, "tint": a.wb.tint, "raw_kelvin": a.wb.raw_kelvin,
                                        "raw_tint": a.wb.raw_tint, "cast_mired": a.wb.cast_mired, "neutral_count": a.wb.neutral_count, "neutral_fraction": a.wb.neutral_fraction}},
                }),
````

- [ ] **Bước 3: Tạo `crates/edp-engine/examples/skin_review.rs`:**

**Tạo `crates/edp-engine/examples/skin_review.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Công cụ duyệt tỷ lệ da (spec GĐ2d mục 3.5): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → `analyze` (EV chuẩn hóa) → `edp-mask` (`skin_fraction`, bản đồ lớp) →
//! `auto_edit` không có và có `skin_fraction` cho một chủ đề → thu nhỏ trong không gian tuyến tính (`edp_export::resize_linear`) → render GPU (đích sRGB) → PNG 8-bit.
//! Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example skin_review -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> <tệp model .onnx> [--names nef,arw,cr2,cr3,r6,white] [--theme neutral-muse] [--long-edge 1280]
//! Với mỗi ảnh `<tên>` ghi bảng ghép `<thư mục đích>/contact_<tên>.png` (lưới 3 cột × 1 hàng, mỗi ô cạnh dài bằng nửa `--long-edge`; thứ tự: chủ đề KHÔNG có `skin_fraction`,
//! chủ đề CÓ `skin_fraction`, ảnh sau cùng với vùng da tô hồng 40% từ bản đồ lớp 256 × 256) và `<tên>/<chủ đề>_no_skin.recipe.json`, `<tên>/<chủ đề>_skin.recipe.json`.
//! `<thư mục đích>/report.json`: EV, `skin_fraction`, trạng thái luật `protect-skin`, ghi chú, thời gian suy luận.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_mask::{SkinModel, INPUT_SIZE, SKIN_CLASSES};
use edp_theme::{auto_edit, auto_edit_with_skin, builtin_themes, RuleStatus};
use serde_json::json;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn render(r: &mut Renderer, recipe: &Recipe, small: &ImageBuf, scale: f64) -> ImageBuf {
    pollster::block_on(r.render_with(recipe, None, small, RenderOpts { scale, output: OutputSpace::Srgb })).expect("render")
}

fn png(img: &ImageBuf) -> Vec<u8> {
    export(img, &ExportMeta::default(), &ExportOptions { format: Format::png(PngDepth::Eight), color_space: ColorSpace::Srgb }).expect("xuất PNG")
}

/// Tô hồng 40% các pixel có ô lớp (kéo giãn 256 × 256 về cỡ ảnh) thuộc lớp da.
fn overlay(tile: &ImageBuf, class_map: &[u8]) -> ImageBuf {
    let mut out = tile.clone();
    for y in 0..tile.height {
        for x in 0..tile.width {
            let (cx, cy) = ((x as usize * INPUT_SIZE) / tile.width as usize, (y as usize * INPUT_SIZE) / tile.height as usize);
            if SKIN_CLASSES.contains(&class_map[cy * INPUT_SIZE + cx]) {
                let p = tile.pixel(x, y);
                let pink = [1.0f32, 0.2, 0.6];
                out.set_pixel(x, y, [0, 1, 2].map(|c| 0.6 * p[c] + 0.4 * pink[c]));
            }
        }
    }
    out
}

/// Ghép các ảnh (đã mã hóa sRGB) vào lưới 3 cột × 1 hàng; mỗi ô là hình vuông `cell`, ảnh đặt giữa ô, nền xám đậm.
fn sheet(tiles: &[ImageBuf], cell: u32) -> ImageBuf {
    let cols = 3u32;
    let mut out = ImageBuf::zeros(cols * cell, cell);
    for y in 0..out.height {
        for x in 0..out.width {
            out.set_pixel(x, y, [0.12, 0.12, 0.12]);
        }
    }
    for (i, t) in tiles.iter().enumerate() {
        let (ox, oy) = (i as u32 * cell + (cell - t.width) / 2, (cell - t.height) / 2);
        for y in 0..t.height {
            for x in 0..t.width {
                out.set_pixel(ox + x, oy + y, t.pixel(x, y));
            }
        }
    }
    out
}

fn status_json(s: &RuleStatus) -> serde_json::Value {
    match s {
        RuleStatus::Applied => json!("applied"),
        RuleStatus::NotMatched => json!("not_matched"),
        RuleStatus::Skipped(why) => json!({"skipped": why}),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    let model_path = PathBuf::from(args.next().expect("cần tệp model .onnx"));
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6", "white"].iter().map(|s| s.to_string()).collect();
    let mut theme_id = "neutral-muse".to_string();
    let mut long_edge = 1280u32;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = args.next().expect("thiếu danh sách tên").split(',').map(|s| s.to_string()).collect(),
            "--theme" => theme_id = args.next().expect("thiếu id chủ đề"),
            "--long-edge" => long_edge = args.next().expect("thiếu số").parse().expect("--long-edge phải là số"),
            other => panic!("tham số lạ: {other}"),
        }
    }
    let theme = builtin_themes().expect("đọc 5 chủ đề có sẵn").into_iter().find(|t| t.id == theme_id).unwrap_or_else(|| panic!("không có chủ đề {theme_id}"));
    let t_load = Instant::now();
    let model = SkinModel::load(&model_path).expect("nạp model da");
    println!("nạp model: {:.2} s", t_load.elapsed().as_secs_f64());
    std::fs::create_dir_all(&out).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let mut report = serde_json::Map::new();
    for name in &names {
        let dst = out.join(name);
        std::fs::create_dir_all(&dst).unwrap();
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let long = img.width.max(img.height);
        let half = (long_edge / 2).min(long);
        let half_img = resize_linear(&img, half).expect("resize");
        let ev = analyze(&img, &NormalizeParams { mid_gray_luma: theme.normalize.targets.mid_gray_luma, ..NormalizeParams::default() }).expect("analyze").exposure_ev;
        let infer = Instant::now();
        let class_map: RefCell<Vec<u8>> = RefCell::new(Vec::new());
        let with = auto_edit_with_skin(&img, &theme, |i, e| {
            let est = model.estimate(i, e).map_err(|x| x.to_string())?;
            *class_map.borrow_mut() = est.class_map.clone();
            Ok(est.skin_fraction)
        })
        .unwrap_or_else(|e| panic!("{name}/{theme_id}: {e}"));
        let infer_s = infer.elapsed().as_secs_f64();
        let without = auto_edit(&img, &theme).unwrap_or_else(|e| panic!("{name}/{theme_id}: {e}"));
        let (iw, ih) = (img.width, img.height);
        drop(img);
        std::fs::write(dst.join(format!("{theme_id}_no_skin.recipe.json")), serde_json::to_string_pretty(&without.recipe).unwrap()).unwrap();
        std::fs::write(dst.join(format!("{theme_id}_skin.recipe.json")), serde_json::to_string_pretty(&with.recipe).unwrap()).unwrap();
        let scale = half as f64 / long as f64;
        let t_without = render(&mut r, &without.recipe, &half_img, scale);
        let t_with = render(&mut r, &with.recipe, &half_img, scale);
        let t_overlay = overlay(&t_with, &class_map.borrow());
        std::fs::write(out.join(format!("contact_{name}.png")), png(&sheet(&[t_without, t_with, t_overlay], half))).unwrap();
        let skin = with.analysis.skin_fraction;
        let protect = with.rules.iter().find(|o| o.id == "protect-skin").map(|o| o.status.clone());
        println!(
            "{name}: nguồn {iw}x{ih}; EV {ev:+.4}; skin_fraction {}; protect-skin {:?}; recipe orange.sat {:+.2} (không skin) và {:+.2} (có skin); tách và suy luận {infer_s:.2} s",
            skin.map_or("vắng".to_string(), |f| format!("{f:.4}")),
            protect,
            without.recipe.color.hsl.orange.sat,
            with.recipe.color.hsl.orange.sat
        );
        report.insert(
            name.clone(),
            json!({
                "width": iw, "height": ih, "exposure_ev": ev, "theme": theme_id,
                "sheet_order": ["no_skin", "skin", "skin_overlay"],
                "skin_fraction": skin,
                "protect_skin": protect.as_ref().map(status_json),
                "orange_sat_no_skin": without.recipe.color.hsl.orange.sat,
                "orange_sat_skin": with.recipe.color.hsl.orange.sat,
                "notes": with.notes,
                "estimate_seconds": infer_s,
            }),
        );
    }
    std::fs::write(out.join("report.json"), serde_json::to_string_pretty(&serde_json::Value::Object(report)).unwrap()).unwrap();
    println!("đã ghi {}", out.join("report.json").display());
}
````

- [ ] **Bước 4: Sửa `tools/themes/check_recipes.py`:**

**Sửa `tools/themes/check_recipes.py`** bằng 3 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````python
  - có `theme` {id, version} khớp `themes/<id>/theme.json`;
  - `base.exposure` = `exposure_ev` của báo cáo + `normalize.exposure_offset` của chủ đề (kẹp [-5, 5]);
  - `base.wb` (GĐ2c): nếu chủ đề đặt `normalize.wb` là `auto` và `analysis.wb.applied` của báo cáo là đúng thì `mode` là `auto` với `kelvin` và `tint` bằng `analysis.wb`; ngược lại `mode` là `as_shot`;
  - mọi giá trị số nằm trong khoảng schema (đã được schema kiểm).
Rồi thống kê từ `report.json`: trường bị kẹp theo chủ đề (cảnh báo nếu quá 20% số ảnh), quy tắc đã áp, không khớp, bị bỏ qua theo chủ đề.
Chỉ in số, không đọc ảnh. Thoát 0 nếu không có kiểm tra hỏng."""
````

`new_string`:

````python
  - có `theme` {id, version} khớp `themes/<id>/theme.json`;
  - `base.exposure` = `exposure_ev` của báo cáo + `normalize.exposure_offset` của chủ đề (kẹp [-5, 5]);
  - `base.wb` (GĐ2c): nếu chủ đề đặt `normalize.wb` là `auto` và `analysis.wb.applied` của báo cáo là đúng thì `mode` là `auto` với `kelvin` và `tint` bằng `analysis.wb`; ngược lại `mode` là `as_shot`;
  - luật dùng `skin_fraction` (GĐ2d): nếu `analysis.skin_fraction` vắng thì trạng thái là `skipped`; nếu có thì `applied` khi điều kiện đúng, `not_matched` khi sai (tính lại độc lập từ `theme.json`); khi luật `clamp` đã áp và không luật sau nào đổi cùng đường dẫn, giá trị cuối của Recipe nằm trong biên của luật;
  - mọi giá trị số nằm trong khoảng schema (đã được schema kiểm).
Rồi thống kê từ `report.json`: trường bị kẹp theo chủ đề (cảnh báo nếu quá 20% số ảnh), quy tắc đã áp, không khớp, bị bỏ qua theo chủ đề.
Chỉ in số, không đọc ảnh. Thoát 0 nếu không có kiểm tra hỏng."""
````

Edit 2, `old_string`:

````python
from jsonschema import Draft202012Validator

FAILS = []


def check(name, ok, detail=""):
````

`new_string`:

````python
from jsonschema import Draft202012Validator

FAILS = []
OPS = {">": lambda a, b: a > b, ">=": lambda a, b: a >= b, "<": lambda a, b: a < b, "<=": lambda a, b: a <= b, "==": lambda a, b: a == b}


def get_path(obj, path):
    for k in path.split("."):
        obj = obj.get(k, {}) if isinstance(obj, dict) else {}
    return obj if isinstance(obj, (int, float)) else 0.0


def check(name, ok, detail=""):
````

Edit 3, `old_string`:

````python
                check(f"{image}/{tid}: base.wb là auto và khớp analysis.wb", ok, f"{wb_got} so với kelvin {wb_est['kelvin']} tint {wb_est['tint']}")
            else:
                check(f"{image}/{tid}: base.wb.mode là as_shot (không áp cân bằng trắng tự động)", wb_got.get("mode", "as_shot") == "as_shot", f"{wb_got}")
            if th["clamped"]:
                clamp_images[tid] += 1
            for r in th["rules"]:
````

`new_string`:

````python
                check(f"{image}/{tid}: base.wb là auto và khớp analysis.wb", ok, f"{wb_got} so với kelvin {wb_est['kelvin']} tint {wb_est['tint']}")
            else:
                check(f"{image}/{tid}: base.wb.mode là as_shot (không áp cân bằng trắng tự động)", wb_got.get("mode", "as_shot") == "as_shot", f"{wb_got}")
            skin = th["analysis"].get("skin_fraction")
            rules_def = themes[tid].get("rules", [])
            by_id = {r["id"]: r["status"] for r in th["rules"]}
            for k, rd in enumerate(rules_def):
                w = rd["when"]
                if w.get("metric") != "skin_fraction":
                    continue
                st = by_id[rd["id"]]
                if skin is None:
                    check(f"{image}/{tid}/{rd['id']}: skin_fraction vắng thì quy tắc bị bỏ qua", isinstance(st, dict), str(st))
                    continue
                want = "applied" if OPS[w["op"]](skin, w["value"]) else "not_matched"
                check(f"{image}/{tid}/{rd['id']}: trạng thái khớp skin_fraction {skin:.4f} {w['op']} {w['value']}", st == want, f"{st} so với {want}")
                cl = rd["then"].get("clamp")
                if want == "applied" and cl:
                    later = any(any(isinstance(v, dict) and v.get("path") == cl["path"] for v in r2["then"].values()) for r2 in rules_def[k + 1:])
                    if not later:
                        v = get_path(recipe, cl["path"])
                        check(f"{image}/{tid}/{rd['id']}: {cl['path']} trong biên của luật", cl["min"] - 1e-9 <= v <= cl["max"] + 1e-9, f"{v} so với biên [{cl['min']}, {cl['max']}]")
            if th["clamped"]:
                clamp_images[tid] += 1
            for r in th["rules"]:
````

- [ ] **Bước 5: Build** (chạy nền; khoảng 10 phút). `cargo build --release -p edp-engine --examples -j 2` (kỳ vọng `Finished`, không `warning`).

- [ ] **Bước 6: Chạy `skin_review`.** `cargo run --release -p edp-engine --example skin_review -j 2 -- target\review\g2d\skin target\review\e1 models\selfie_multiclass_256x256.onnx`. Kỳ vọng: dòng `nạp model: ... s`, 6 dòng ảnh, rồi `đã ghi ...\report.json`. Số tham chiếu của controller (`skin_fraction`; `protect-skin`): `nef` 0.1491, Applied; `arw` 0.0673, Applied; `cr2` 0.0017, NotMatched; `cr3` 0.1746, Applied; `r6` 0.0437, NotMatched; `white` 0.0000, NotMatched; `orange.sat` là -6.00 ở cả hai Recipe của mọi ảnh (luật không đổi Recipe: điểm lệch 5). EV: nef +2.1671, arw +0.9125, cr2 +0.2687, cr3 +0.3462, r6 -0.8202, white +0.0000. Thời gian nạp khoảng 0,2 giây; tách và suy luận khoảng 0,6 đến 1,1 giây mỗi ảnh. Ghi **đầu ra thật**.

- [ ] **Bước 7: Chạy `theme_review` có model (5 chủ đề × 6 ảnh).** `cargo run --release -p edp-engine --example theme_review -j 2 -- target\review\g2d\themes target\review\e1 --skin-model models\selfie_multiclass_256x256.onnx` (mất vài phút). Kỳ vọng: 6 khối; `protect-skin` nằm trong danh sách quy tắc đã áp ở `nef`, `arw`, `cr3` cho bốn chủ đề có luật và không ở `cr2`, `r6`, `white`; mọi chủ đề `trường bị kẹp 0`; EV chuẩn hóa như Bước 6.

- [ ] **Bước 8: Kiểm độc lập.** `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\themes\check_recipes.py target\review\g2d\themes docs\specs\recipe.schema.json themes`. Kỳ vọng: mọi dòng `PASS`, cuối cùng `kết quả: 0 kiểm tra hỏng`, `30 Recipe được kiểm`; bảng quy tắc (áp / không khớp / bỏ qua): dreamy-muse/dont-lift-blacks-on-bright 1/5/0, dreamy-muse/protect-highlights 2/4/0, dreamy-muse/protect-skin 3/3/0, elegant/protect-skin 3/3/0, elegant/recover-crushed-shadows 0/6/0, neutral-muse/already-warm 3/3/0, neutral-muse/protect-skin 3/3/0, studio-pro/low-saturation-no-boost 4/2/0, studio-pro/protect-highlights 2/4/0, warm-film/already-warm 3/3/0, warm-film/protect-skin 3/3/0.

- [ ] **Bước 9: Đếm tệp (không mở ảnh).** `Get-ChildItem target\review\g2d\skin -Recurse -File | Measure-Object` (kỳ vọng 6 ảnh × 2 Recipe = 12, cộng 6 `contact_*.png` và `report.json` = 19) và `Get-ChildItem target\review\g2d\themes -Recurse -File | Measure-Object` (kỳ vọng 73). Ghi kích thước từng `contact_*.png` của `skin`.

- [ ] **Bước 10: Báo cáo** (như Task 1 Bước 7), kèm toàn bộ đầu ra Bước 6, 7 và 8.


---

### Task 5: bộ ảnh mở rộng (37 RAW chủ dự án bổ sung), chạy từng ảnh một

**Giao diện:** Consumes: Task 2 (model), Task 4 (`target\release\examples\skin_review.exe`). Produces: `tools/mask/skin_extended.py <thư mục samples> <edp-raw-cli.exe> <skin_review.exe> <model .onnx> <thư mục ra> [--theme ...] [--long-edge N]`; `target\review\g2d\ext\` gồm `mapping.csv` (mã `xNN` → đường dẫn, cục bộ), `summary.csv` và thư mục `x01` đến `x37`. **Ảnh không có nhãn da; không đo độ chính xác. Không ghi tên tệp RAW vào báo cáo hay tài liệu: chỉ dùng mã `xNN`** (spec D7).

- [ ] **Bước 1: Tạo `tools/mask/skin_extended.py`:**

**Tạo `tools/mask/skin_extended.py`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````python
"""Chạy `skin_review` trên bộ ảnh RAW mở rộng (spec GĐ2d mục 3.9). Chỉ in số; không mở ảnh.

Tập ảnh: mọi tệp RAW (.arw .cr2 .cr3 .nef .dng) dưới `<thư mục samples>` mà KHÔNG có trong `manifest.csv` (cột `file`, đường dẫn tương đối kiểu `a/b.cr3`),
trừ thư mục `masks_eval`; sắp theo đường dẫn tương đối, đặt mã `x01`, `x02`, ... Tài liệu của dự án chỉ dùng mã; bảng ánh xạ `mapping.csv` nằm trong thư mục ra (cục bộ).

Với từng ảnh, LẦN LƯỢT: `edp-raw-cli decode` (mặc định Rebuild(7)) ra `.f32` tạm -> đổi tên thành `<mã>.f32` và `<mã>.json` -> `skin_review` cho đúng ảnh đó -> xóa `.f32`
(một ảnh 60 MP ở f32 chiếm khoảng 0,7 GB). Có `<thư mục ra>/<mã>/report.json` sẵn thì dùng lại (chạy tiếp sau khi bị ngắt).
Ghi `<thư mục ra>/summary.csv` (mã, định dạng, hãng, model, kích thước, skin_fraction, trạng thái protect-skin, EV, giây giải mã, giây suy luận, trạng thái) và in thống kê.

Dùng: py -X utf8 tools/mask/skin_extended.py <thư mục samples> <edp-raw-cli.exe> <skin_review.exe> <model .onnx> <thư mục ra> [--theme neutral-muse] [--long-edge 1280]
Cần `E:\\msys64\\mingw64\\bin` trong PATH (`. E:\\tools\\edp-env.ps1`) để `edp-raw-cli` nạp LibRaw."""
import csv
import json
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path

EXTS = {".arw", ".cr2", ".cr3", ".nef", ".dng"}
FIELDS = ["code", "format", "make", "model", "width", "height", "skin_fraction", "protect_skin", "exposure_ev", "decode_seconds", "review_seconds", "status"]


def run(cmd, timeout):
    t = time.time()
    r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=timeout)
    return r, time.time() - t


def main():
    args = sys.argv[1:]
    if len(args) < 5:
        print(__doc__)
        sys.exit(64)
    samples, cli, review, model, out = Path(args[0]), args[1], args[2], args[3], Path(args[4])
    extra = args[5:]
    listed = {row["file"].replace("\\", "/") for row in csv.DictReader(open(samples / "manifest.csv", encoding="utf-8"))}
    files = sorted(p for p in samples.rglob("*") if p.is_file() and p.suffix.lower() in EXTS and "masks_eval" not in p.parts and p.relative_to(samples).as_posix() not in listed)
    out.mkdir(parents=True, exist_ok=True)
    tmp = out / "tmp"
    with open(out / "mapping.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["code", "relative_path", "format", "size_bytes"])
        for i, p in enumerate(files, 1):
            w.writerow([f"x{i:02d}", p.relative_to(samples).as_posix(), p.suffix.lower().lstrip("."), p.stat().st_size])
    print(f"{len(files)} ảnh RAW không có trong manifest.csv")
    rows = []
    for i, p in enumerate(files, 1):
        code = f"x{i:02d}"
        row = {k: "" for k in FIELDS}
        row.update(code=code, format=p.suffix.lower().lstrip("."))
        dst = out / code
        rep = dst / "report.json"
        try:
            if not rep.exists():
                shutil.rmtree(tmp, ignore_errors=True)
                tmp.mkdir(parents=True)
                r, row["decode_seconds"] = run([cli, "decode", str(p), "--out", str(tmp)], 900)
                if r.returncode != 0:
                    row["status"] = "decode_error: " + (r.stderr.strip().splitlines() or ["?"])[-1][:200]
                    rows.append(row)
                    print(code, row["status"])
                    continue
                for ext in (".f32", ".json"):
                    (tmp / (p.stem + ext)).rename(tmp / (code + ext))
                meta = json.loads((tmp / f"{code}.json").read_text(encoding="utf-8"))
                dst.mkdir(parents=True, exist_ok=True)
                shutil.copy(tmp / f"{code}.json", dst / "decode_meta.json")
                r, row["review_seconds"] = run([review, str(dst), str(tmp), model, "--names", code] + extra, 900)
                shutil.rmtree(tmp, ignore_errors=True)
                if r.returncode != 0 or not rep.exists():
                    row["status"] = "review_error: " + (r.stderr.strip().splitlines() or ["?"])[-1][:200]
                    rows.append(row)
                    print(code, row["status"])
                    continue
            meta = json.loads((dst / "decode_meta.json").read_text(encoding="utf-8"))
            entry = json.loads(rep.read_text(encoding="utf-8"))[code]
            ps = entry.get("protect_skin")
            row.update(make=meta.get("make", ""), model=meta.get("model", ""), width=entry["width"], height=entry["height"], skin_fraction=entry["skin_fraction"],
                       protect_skin=json.dumps(ps, ensure_ascii=False) if isinstance(ps, dict) else (ps or ""), exposure_ev=entry["exposure_ev"], status="ok")
        except subprocess.TimeoutExpired:
            row["status"] = "timeout"
        rows.append(row)
        s = row["skin_fraction"]
        print(code, row["format"], row["model"], f"{row['width']}x{row['height']}", "skin_fraction", f"{s:.4f}" if s != "" else "?", row["protect_skin"], row["status"],
              "giải mã %s s, suy luận %s s" % (f"{row['decode_seconds']:.1f}" if row["decode_seconds"] != "" else "-", f"{row['review_seconds']:.1f}" if row["review_seconds"] != "" else "-"), flush=True)
        with open(out / "summary.csv", "w", encoding="utf-8", newline="") as f:
            w = csv.DictWriter(f, fieldnames=FIELDS)
            w.writeheader()
            w.writerows(rows)
    with open(out / "summary.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=FIELDS)
        w.writeheader()
        w.writerows(rows)
    ok = [r for r in rows if r["status"] == "ok"]
    vals = sorted(r["skin_fraction"] for r in ok)
    print("-" * 60)
    print(f"{len(ok)} / {len(rows)} ảnh chạy được; lỗi: {[(r['code'], r['status']) for r in rows if r['status'] != 'ok']}")
    if vals:
        print(f"skin_fraction: nhỏ nhất {vals[0]:.4f}, trung vị {statistics.median(vals):.4f}, lớn nhất {vals[-1]:.4f}")
        print(f"nhóm: < 0,02: {sum(v < 0.02 for v in vals)}; 0,02 đến 0,05: {sum(0.02 <= v <= 0.05 for v in vals)}; > 0,05: {sum(v > 0.05 for v in vals)}")
    dec = [r["decode_seconds"] for r in rows if r["decode_seconds"] != ""]
    rev = [r["review_seconds"] for r in rows if r["review_seconds"] != ""]
    if dec:
        print(f"giải mã trung vị {statistics.median(dec):.1f} s (nhiều nhất {max(dec):.1f}); skin_review trung vị {statistics.median(rev):.1f} s (nhiều nhất {max(rev):.1f})")
    sys.exit(0 if len(ok) == len(rows) else 1)


if __name__ == "__main__":
    main()
````

- [ ] **Bước 2: Kiểm điều kiện.** `Test-Path target\debug\edp-raw-cli.exe` (phải `True`; thiếu thì `. E:\tools\edp-env.ps1; cargo build -p edp-raw --bin edp-raw-cli -j 2` rồi kiểm lại) và `Test-Path target\release\examples\skin_review.exe` (từ Task 4 Bước 5; phải `True`). Ổ E cần trống ít nhất 3 GB (mỗi lần chỉ giữ một `.f32` khoảng 0,5 đến 0,7 GB; script xóa sau mỗi ảnh). `Remove-Item -Recurse -Force target\review\g2d\ext` nếu thư mục tồn tại (để chạy mới, không dùng lại báo cáo cũ).

- [ ] **Bước 3: Chạy** (nền; khoảng 15 đến 25 phút; đợi thông báo hoàn tất, không chạy lại khi chưa thấy kết thúc). `. E:\tools\edp-env.ps1; $env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\mask\skin_extended.py spikes\samples target\debug\edp-raw-cli.exe target\release\examples\skin_review.exe models\selfie_multiclass_256x256.onnx target\review\g2d\ext`. Kỳ vọng: dòng đầu `37 ảnh RAW không có trong manifest.csv`; 37 dòng `xNN ... ok`; cuối `37 / 37 ảnh chạy được; lỗi: []`; thoát mã 0. Số tham chiếu của controller (thư mục thử, cùng ảnh): `skin_fraction` nhỏ nhất 0.0008, trung vị 0.0155, lớn nhất 0.2064; nhóm `< 0,02`: 20; `0,02` đến `0,05`: 12; `> 0,05`: 5 (mã `x07` 0.0750, `x08` 0.2064, `x14` 0.0708, `x25` 0.0528, `x35` 0.0604, đều `applied`); giải mã trung vị khoảng 13 giây (lớn nhất khoảng 18), `skin_review` trung vị khoảng 5 giây. Số `skin_fraction` từng ảnh phải **giống số của controller đến 4 chữ số thập phân** (suy luận CPU tất định): khác thì **dừng và báo**, kèm mã ảnh. Thời gian có thể khác. Ghi **đầu ra thật** (chỉ mã, không tên tệp).

- [ ] **Bước 4: Đếm tệp (không mở ảnh).** `(Get-ChildItem target\review\g2d\ext -Recurse -File | Measure-Object).Count` (kỳ vọng 187 = 37 ảnh × 5 tệp (`contact_xNN.png`, `decode_meta.json`, `report.json`, hai Recipe) + `mapping.csv` + `summary.csv`); `(Get-ChildItem target\review\g2d\ext -Recurse -Filter *.f32).Count` (kỳ vọng 0) và thư mục `target\review\g2d\ext\tmp` không còn. Ghi tổng kích thước thư mục (số tham chiếu khoảng 56 MB).

- [ ] **Bước 5: Thống kê từ `summary.csv`** (không mở ảnh, không in tên tệp): `spikes\.venv\Scripts\python.exe -X utf8 -c "import csv,collections;r=list(csv.DictReader(open('target/review/g2d/ext/summary.csv',encoding='utf-8')));print(len(r),collections.Counter((x['format'],x['make'],x['model']) for x in r));print([(x['code'],x['skin_fraction']) for x in r if float(x['skin_fraction'])>0.05])"`. Kỳ vọng: `37`; `('arw','Sony','ILCE-7RM3')` 26, `('arw','Sony','ILCE-7M4')` 8, `('cr2','Canon','EOS 5D Mark IV')` 2, `('cr2','Canon','EOS 5DS R')` 1; năm mã ảnh `> 0,05` như Bước 3.

- [ ] **Bước 6: Báo cáo** (như Task 1 Bước 7), kèm toàn bộ đầu ra Bước 3 và 5 (chỉ mã).


---

### Task 6: toàn workspace, wasm và kết quả

**Giao diện:** Consumes: Task 1 đến 5. Produces: `docs/gd2/GD2d-results.md` và `docs/gd2/GD2d.json`. Không đổi mã.

- [ ] **Bước 1: Toàn workspace** (chạy nền; có thể mất 30 phút trở lên). `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; $env:EDP_SKIN_REF="E:\Project\EDP\target\review\e2\skin"; cargo test --workspace -j 2 -- --test-threads=1`. Kỳ vọng: mọi binary `test result: ok`; tổng **288** test (278 của GĐ2c cộng 3 test mới của `edp-theme`, 6 của `edp-mask` `mask.rs` và 1 `skin_reference`); ghi số test từng binary.
- [ ] **Bước 2: wasm.** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2` và `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `(Get-Item target\wasm32-unknown-unknown\release\edp_wasm.wasm).Length` (số của controller ở thư mục thử: 1788272, **không đổi** so với GĐ2c; **ghi số thật**).
- [ ] **Bước 3: Viết `docs/gd2/GD2d-results.md`** (tiếng Việt, UTF-8 không BOM, công cụ Write), cùng khung với `docs/gd2/GD2c-results.md` (đọc tệp đó để theo cấu trúc). Nội dung:
  - Đầu: ngày thực thi; spec; plan; máy; Rust.
  - **Bảng tiêu chí ra** (spec mục 7), cột `# | Tiêu chí | Kết quả | Bằng chứng`:
    1. Test đạt, wasm không đổi — PASS nếu Bước 1 và 2 như kỳ vọng, cộng Task 1 Bước 6, Task 2 Bước 8 (kể tên test).
    2. Rust khớp numpy độc lập trên 100 ảnh (chênh ≤ 1e-3) — PASS nếu Task 3 Bước 4 đạt; ghi chênh tối đa thật.
    3. Tương quan `skin_fraction` với nhãn ≥ 0,65 — PASS nếu Task 3 Bước 4 đạt; ghi tương quan, MAE, bias và số ảnh trùng quyết định ngưỡng 0,05.
    4. Luật `protect-skin` chạy đúng và `auto_edit` không đổi — PASS nếu Task 1 Bước 6 đạt (kể tên 3 test mới).
    5. 30 Recipe hợp lệ, `white` gần 0, 6 ảnh có số, **bộ ảnh mở rộng 37 ảnh chạy hết không lỗi** — PASS nếu Task 4 Bước 6 đến 8 và Task 5 Bước 3 đến 5 như kỳ vọng (`white` phải `< 0,02`).
    6. Tài liệu (ADR-012, `architecture.md`, `mask-ai.md`, `themes.md`, `recipe-theme.md`, `models/MODEL.md`) — `PENDING` ("chờ Task 7"; `models/MODEL.md` đã có từ Task 2).
    7. Chủ dự án duyệt bằng mắt bảng ghép `target\review\g2d\skin\contact_<tên>.png` (6 ảnh cũ) và danh sách ngắn của bộ mở rộng (`target\review\g2d\ext\<mã>\contact_<mã>.png`) — **PENDING_OWNER** (hướng dẫn `docs/gd2/GD2d-huong-dan-duyet-vung-da.md` do controller viết).
    Dòng tổng theo kết quả thật (đếm lại).
  - Mục **Bộ ảnh mở rộng** (từ Task 5 Bước 3, `summary.csv`; **chỉ dùng mã `xNN`, không ghi tên tệp RAW**): số ảnh theo định dạng và model máy; số ảnh chạy được; `skin_fraction` nhỏ nhất, trung vị, lớn nhất; số ảnh ở ba nhóm (`< 0,02`, `0,02` đến `0,05`, `> 0,05`) và mã ảnh `> 0,05`; thời gian giải mã và `skin_review` (trung vị, lớn nhất); lỗi nếu có. Nêu rõ: không có nhãn, không kết luận độ chính xác; số tham chiếu của controller: 37 / 37 chạy được; 26 ARW ILCE-7RM3, 8 ARW ILCE-7M4, 2 CR2 EOS 5D Mark IV, 1 CR2 EOS 5DS R; nhỏ nhất 0.0008, trung vị 0.0155, lớn nhất 0.2064; nhóm 20 / 12 / 5.
  - Mục **Kết quả đo**: bảng `skin_fraction` của 6 ảnh (từ `skin_review` `report.json`: `skin_fraction`, trạng thái `protect-skin`, `orange.sat` không có và có skin, thời gian suy luận); chênh tối đa so với numpy; tương quan, MAE, bias trên 100 ảnh; số test từng binary; kích thước wasm; kích thước binary không đo.
  - Mục **Khai báo giới hạn và điểm lệch**: chép nguyên bảng 10 điểm của plan.
  - Mục **Phát hiện**: (1) luật màu Oklab bị loại bằng số đo (spec mục 2); (2) tham chiếu numpy độc lập cho tương quan 0,7085 với bước chuẩn bị của spec 3.2 (S-6: 0,702); (3) trên 6 ảnh luật `protect-skin` được áp ở `nef`, `arw`, `cr3` nhưng không đổi Recipe vì `orange.sat` của chủ đề nằm sẵn trong biên của luật; (4) `white` cho `skin_fraction` 0,0000; (5) trên bộ mở rộng chỉ 5 trong 37 ảnh vượt ngưỡng 0,05 (mã `x07`, `x08`, `x14`, `x25`, `x35`) và 12 ảnh nằm trong khoảng 0,02 đến 0,05: ngưỡng 0,05 chỉ bắt các ảnh có da chiếm phần lớn khung hình; chưa biết (không nhãn, controller không mở ảnh) bao nhiêu ảnh trong 12 ảnh đó thực sự có người; chưa điều chỉnh ngưỡng (ghi nhận để chủ dự án quyết định ở bước sau).
  - Mục **Việc chờ chủ dự án**: duyệt bảng ghép bằng mắt theo hướng dẫn.
- [ ] **Bước 4: Viết `docs/gd2/GD2d.json`** (UTF-8 không BOM, Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd2/GD2d.json',encoding='utf-8'))"`): khóa `phase` ("GD2d"), `date`, `criteria` (c1 đến c7; c1 đến c5 theo kết quả thật, c6 `"PENDING"`, c7 `"PENDING_OWNER"`), `criteria_notes`, `numbers` (số test từng binary, kích thước wasm, chênh numpy, tương quan, bảng `skin_fraction` 6 ảnh), `deviations` (9 điểm), `pending_owner` (`["c7"]`).
- [ ] **Bước 5: Kiểm baseline không đổi.** `py -3 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo (kỳ vọng `brd.md` bằng `brd-v0.10.md`, tương tự SRS và Diagrams).
- [ ] **Bước 6: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.

---

## Cổng duyệt của chủ dự án (controller làm, không giao cho subagent)

Sau Task 6, controller kiểm lại độc lập (so từng byte, chạy lại `check_recipes.py`, test), viết `docs/gd2/GD2d-huong-dan-duyet-vung-da.md` và mời chủ dự án xem sáu bảng ghép `target\review\g2d\skin\contact_<tên>.png` (lưới 3 × 1: chủ đề không có `skin_fraction`, có `skin_fraction`, vùng da tô hồng) và danh sách ngắn khoảng 10 ảnh của bộ mở rộng do controller chọn theo số (`x08`, `x07`, `x14`, `x25`, `x35` là năm ảnh trên ngưỡng; `x20`, `x26`, `x01` sát dưới ngưỡng; `x34`, `x30` gần 0). Controller báo trung thực: hai ô đầu giống nhau vì luật không đổi Recipe; điều cần duyệt là vùng da tô có đúng hay không và `skin_fraction` từng ảnh. Chủ dự án quyết định kết quả tiêu chí 7 và cho biết có cần thêm ảnh (khi đó controller báo; chủ dự án đã dặn "khi nào cần thêm hình ảnh thì báo").

---

### Task 7 (chạy sau khi chủ dự án duyệt): ghi kết quả và đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 6 và kết quả duyệt do controller cho trong brief. Produces: `GD2d-results.md` và `GD2d.json` cập nhật (tiêu chí 6, 7); `docs/architecture/architecture.md`, `docs/ml/mask-ai.md`, `docs/specs/themes.md`, `docs/specs/recipe-theme.md` cập nhật. Không đổi mã.

- [ ] **Bước 1:** Cập nhật `docs/gd2/GD2d-results.md` và `GD2d.json`: tiêu chí 7 theo kết quả controller ghi trong brief (nhận xét của chủ dự án, điều kiện khai báo); tiêu chí 6 `PASS` sau Bước 2 đến 5; sửa dòng tổng và trạng thái; thay mục "Việc chờ chủ dự án" bằng "Việc còn mở sau GĐ2d" (lớp mask trong Recipe và engine, mask da dùng chỉnh riêng vùng da; cân bằng trắng theo da; `dominant_hue`; hiệu chỉnh ngưỡng `skin_fraction` trên bộ ảnh thật có người và không có người, đo theo tông da; GPU hoặc trình duyệt; chốt phiên bản TensorFlow và `tf2onnx` ổn định; tư vấn pháp lý RISK-006, RISK-010); `pending_owner` thành `[]`.
- [ ] **Bước 2: `docs/architecture/architecture.md`** (đọc tệp trước): (a) dòng sơ đồ `│   ├─ edp-mask     ONNX Runtime (CUDA/CPU)               │` đổi thành `│   ├─ edp-mask     tract-onnx (CPU, ADR-012)             │` (giữ nguyên độ rộng khung); (b) hàng bảng `| `edp-mask` | Chạy model ONNX, hậu xử lý mask (feather, guided filter) | ort |` đổi thành `| `edp-mask` | Chạy model ONNX bằng `tract-onnx` (GĐ2d đã cài: `skin_fraction` từ model MediaPipe `selfie_multiclass_256x256`, kiểm SHA-256 trước khi nạp, `docs/gd2/GD2d-results.md`, `models/MODEL.md`); chỉ native; hậu xử lý mask (feather, guided filter) chưa làm | edp-core, tract-onnx, sha2 |`; (c) **thêm vào cuối tệp** mục `### ADR-012 — Chạy model mask bằng tract-onnx` với các dòng: `- **Trạng thái:** Accepted (chủ dự án chọn 2026-11-14, spec GĐ2d)`; `- **Bối cảnh:** model MediaPipe chỉ có dạng `.tflite`; `tract-tflite` 0.23.10 không có toán tử `TRANSPOSE_CONV` (spike S-6: BLOCKED); `ort` (ONNX Runtime) có bản dựng sẵn nhắm MSVC trong khi dự án dùng `x86_64-pc-windows-gnu` và chưa được kiểm.`; `- **Quyết định:** chuyển `.tflite` sang ONNX một lần (`tf2onnx`, công cụ ngoài sản phẩm) và chạy bằng `tract-onnx` (thuần Rust, CPU) trong crate `edp-mask` chỉ native; tệp model ở `models/`, ghim SHA-256 trong mã và kiểm khi nạp.`; `- **Hệ quả:** không cần DLL ngoài; độ trễ CPU khoảng 0,27 giây mỗi lần suy luận 256 × 256 (S-6); GPU và trình duyệt chưa có (khi cần GPU xét lại `ort` và kiểm toolchain GNU); công cụ tái tạo dùng TensorFlow 2.22.0rc0 (bản ứng viên); `edp-analyze` và `edp-theme` vẫn CPU thuần, build được wasm32 (số liệu do nơi gọi cung cấp qua `auto_edit_with_skin`).`
- [ ] **Bước 3: `docs/ml/mask-ai.md`** (đọc tệp trước): (a) mục 3 bước 2: thay `**Suy luận:** ONNX Runtime (CUDA EP khi có GPU, CPU EP khi không).` bằng `**Suy luận:** `tract-onnx` (thuần Rust, CPU; ADR-012, GĐ2d). ONNX Runtime với CUDA là hướng khi cần GPU, chưa kiểm trên toolchain GNU của dự án.`; (b) **thêm vào cuối mục "Kết quả S-4 và hướng chọn hiện tại"** một gạch đầu dòng: `- GĐ2d (2026-11-14, `docs/gd2/GD2d-results.md`, `docs/spikes/S-6-results.md`): MediaPipe Multiclass chạy trong Rust (`edp-mask`, `.tflite` chuyển ONNX, `tract-onnx`) để tính `skin_fraction`; trên 100 ảnh mặt tổng hợp, tương quan tỷ lệ da với nhãn 0,7085 (tham chiếu numpy độc lập); luật màu Oklab bị loại (tương quan 0,05 đến 0,15). Chưa dùng làm mask vùng (FR-018, GĐ3); chưa đo trên RAW thật có nhãn; ADR cho model mask chốt ở GĐ3 vẫn còn.`
- [ ] **Bước 4: `docs/specs/themes.md`** (đọc tệp trước): thay dòng mục 4 `4. Da người được bảo vệ: chủ đề dùng quy tắc kẹp `color.hsl.orange.sat` khi ảnh có nhiều da (`skin_fraction`).` bằng `4. Da người được bảo vệ: chủ đề dùng quy tắc kẹp `color.hsl.orange.sat` khi ảnh có nhiều da (`skin_fraction`). Từ GĐ2d `skin_fraction` do `edp-mask` tính bằng model phân đoạn người (`docs/gd2/GD2d-results.md`); ngưỡng `0,05` chưa hiệu chỉnh trên ảnh thật.` Không đổi gì khác.
- [ ] **Bước 5: `docs/specs/recipe-theme.md`** (đọc tệp trước): (a) thay hàng bảng `| `skin_fraction` | Tỷ lệ diện tích da ước lượng |` bằng `| `skin_fraction` | Tỷ lệ diện tích da ước lượng (GĐ2d: model phân đoạn qua `edp-mask`; vắng khi nơi gọi không cung cấp, khi đó quy tắc dùng nó bị bỏ qua) |`; (b) thêm **sau đoạn `Cập nhật GĐ2c`** (sau gạch đầu dòng cuối của đoạn đó, trước đoạn `Lý do giữ DSL nhỏ`) một đoạn `Cập nhật GĐ2d (docs/gd2/GD2d-results.md):` với các gạch đầu dòng: `Analysis.skin_fraction: Option<f64>`, do `edp-mask` tính và nơi gọi điền qua `auto_edit_with_skin` (`analyze` và `auto_edit` luôn để `None`); số liệu vắng xét theo từng ảnh (quy tắc dùng số liệu vắng bị bỏ qua và ghi lại như GĐ2b); `dominant_hue` vẫn chưa có; EV truyền cho hàm tính là EV chuẩn hóa (chưa cộng `exposure_offset`); luật `protect-skin` chạy khi `skin_fraction > 0,05`. Không sửa các bảng khác.
- [ ] **Bước 6:** Kiểm baseline không đổi (lệnh Task 6 Bước 5) và **báo cáo** vào tệp báo cáo.
