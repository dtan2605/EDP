# GĐ2b — Áp Theme và sinh Recipe (lõi Theme: crate `edp-theme`): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử và kiểm chứng ở thư mục thử `E:\tools\probe\gd2b`; **chép đúng từng ký tự**, controller so từng byte với bản đã kiểm chứng sau mỗi task.

**Mục tiêu:** `auto_edit(ảnh, chủ đề)` sinh Recipe khởi đầu: chuẩn hóa phơi sáng (GĐ2a), `base_recipe` của chủ đề, quy tắc thích ứng `when/then` theo số liệu ảnh, kẹp giá trị, ghi `theme.id/version`; 5 chủ đề thành dữ liệu `themes/<id>/theme.json`; công cụ duyệt `theme_review` sinh bảng so sánh 5 chủ đề × 6 ảnh cho chủ dự án xem.

**Kiến trúc:** crate mới `crates/edp-theme` (CPU thuần, build được wasm32) phụ thuộc `edp-core` và `edp-analyze`; `edp-analyze` thêm ba số liệu (`clipped_shadows`, `mean_saturation`, `mean_hue_warmth`) và hàm `image_metrics`; `edp-core::Recipe` thêm `theme` và `clamp_to_ranges`. Ví dụ `theme_review` nằm ở `crates/edp-engine/examples`.

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`; `serde`, `serde_json` (ghim ở `Cargo.toml` gốc); Python (venv `spikes\.venv`: numpy, `jsonschema` 4.26.0 đã cài).

**Spec:** `docs/superpowers/specs/2026-11-13-edp-gd2b-theme-apply-design.md` (đã duyệt 2026-11-13, kèm các "Điều chỉnh 2026-11-13"). Đọc mục 1 đến 7; mục 8 là việc để sau, **không làm**.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF.
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn.
- Chạy từ thư mục `E:\Project\EDP`. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`. Python: `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"` và `spikes\.venv\Scripts\python.exe -X utf8`.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu và ảnh sinh ra có thể chứa người; chỉ chạy script và đọc số. Bạn không mở các tệp PNG, JPEG, TIFF, `.f32`; chỉ chủ dự án xem bảng so sánh.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là của controller.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `crates/edp-raw`, `crates/edp-export`, `crates/edp-wasm`, `docs/superpowers/specs/*`, `docs/specs/*`, `docs/architecture/*` (Task 6 do controller giao riêng), và mọi tệp ngoài danh sách "Cấu trúc tệp" của task đang làm. `Cargo.lock` do cargo tự cập nhật.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Trạng thái có sẵn (controller đã làm trước khi viết plan, 2026-11-13)

- (d1b) đã đóng; `target\review\e1` có `nef/arw/cr2/cr3/r6/white .f32` và `.json` (**thiếu thì dừng và báo**); `target\review\c2\rebuild9.f32`; `spikes\.venv` đã có `jsonschema` 4.26.0.
- Controller đã chạy thử toàn bộ chuỗi ở thư mục thử `E:\tools\probe\gd2b` (số tham chiếu ở "Kỳ vọng" từng bước): test `edp-core` 23, `edp-analyze` lib 18, `edp-theme` 13; numpy khớp Rust; `theme_review` chạy 6 ảnh; `check_recipes.py` 0 kiểm tra hỏng.

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 5 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | **FR-010 mới đạt một phần**: chưa có cân bằng trắng tự động (`normalize.wb: "auto"` hoạt động như `as_shot`, ghi chú trong kết quả) và chưa có mask da | spec mục 1 | SRS vẫn đúng; phần còn lại ở sub-project sau |
| 2 | Quy tắc dùng `skin_fraction` hoặc `dominant_hue` được đọc nhưng **bị bỏ qua và ghi lại** (mọi chủ đề trừ `studio-pro` có luật `protect-skin`); bốn chủ đề mất lớp bảo vệ da | spec mục 1, 6 điểm 2 | chân dung có thể bị giảm bão hòa cam; chủ dự án để ý khi xem |
| 3 | Công thức `clipped_shadows`, `mean_saturation` và `mean_hue_warmth` là **đề xuất của trợ lý** (chủ dự án duyệt cùng spec); ngưỡng 2^-10, hue ấm 60°, mẫu mỗi 4 pixel, ngưỡng "không có màu" 1e-3 | spec mục 3.4 | có thể chỉnh sau lần xem đầu |
| 4 | Ngưỡng `mean_saturation < 0,08` của `studio-pro` luôn đúng trên 6 ảnh mẫu (0,0026 đến 0,0535) nên đổi thành `< 0,02`; các ngưỡng khác giữ nguyên (`mean_luma > 0,55` tách được ảnh nền trắng 0,909 khỏi 0,143 đến 0,356) | spec mục 3.7 | `studio-pro` là chủ đề duy nhất khác `themes.md` (một con số) |
| 5 | Mọi tham số thẩm mỹ của 5 chủ đề là **đề xuất chưa thử trên ảnh thật** (`themes.md`); duyệt bằng mắt (tiêu chí 4) dự kiến cần ít nhất một lần chỉnh | spec mục 6 điểm 7 | tăng `version` chủ đề sau chỉnh |
| 6 | Duyệt trên 6 ảnh (5 RAW và 1 JPG nền trắng, của chủ dự án), chưa đạt cỡ chuẩn khoảng 20 ảnh mỗi chủ đề của `themes.md` mục 4 | spec mục 5 điểm 4 | chạy lại công cụ khi có thêm ảnh |
| 7 | `Recipe` không còn xuất khóa `lut` và `tone.curve` khi vắng mặt (trước đây xuất `null`, không hợp lệ theo schema); kích thước wasm đổi | spec mục 3.6 | không đổi nghĩa; ghi số wasm mới |
| 8 | Chrome và Edge không chạy lại (không đổi engine, shader hay golden) | — | không |

## Cấu trúc tệp

| Tệp | Việc | Task |
|---|---|---|
| `crates/edp-core/src/recipe.rs`, `lib.rs` (sửa) | `theme`, `ThemeRef`, `ClampedField`, `clamp_to_ranges`, bỏ khóa `null` | 1 |
| `crates/edp-analyze/Cargo.toml`, `src/lib.rs` (sửa); `tests/metrics_reference.rs`, `tools/analyze/metrics_reference.py` (mới) | ba số liệu, `image_metrics`, so numpy | 2 |
| `Cargo.toml` gốc (sửa); `crates/edp-theme/{Cargo.toml, src/{lib,model,apply,builtin,tests}.rs}`, `themes/<id>/theme.json` × 5 (mới) | crate Theme | 3 |
| `crates/edp-engine/Cargo.toml` (sửa), `examples/theme_review.rs`, `tools/themes/check_recipes.py` (mới) | công cụ duyệt và kiểm độc lập | 4 |
| `docs/gd2/GD2b-results.md`, `GD2b.json` (mới) | kết quả | 5 |
| `docs/specs/themes.md`, `recipe-theme.md`, `color-pipeline.md`, `docs/architecture/architecture.md` (cập nhật) | tài liệu | 6 |


---

### Task 1: `edp-core`: `theme`, `clamp_to_ranges`

**Giao diện:** Produces: `edp_core::{ThemeRef {id: String, version: u32}, ClampedField {path: String, before: f64, after: f64}}`; `Recipe.theme: Option<ThemeRef>`; `Recipe::clamp_to_ranges(&mut self) -> Vec<ClampedField>`; `lut` và `tone.curve` vắng mặt không còn xuất khóa khi tuần tự hóa. **Lưu ý:** `Recipe::default()` có `version` 0 (không hợp lệ); dùng `Recipe::from_json("{}")` khi cần Recipe mặc định hợp lệ.

- [ ] **Bước 1: Sửa `crates/edp-core/src/recipe.rs`:**

**Sửa `crates/edp-core/src/recipe.rs`** bằng 4 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
    pub color: Color,
    #[serde(default)]
    pub detail: Detail,
    #[serde(default)]
    pub lut: Option<Lut>,
}

fn default_version() -> u32 {
````

`new_string`:

````rust
    pub color: Color,
    #[serde(default)]
    pub detail: Detail,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lut: Option<Lut>,
    /// Chủ đề đã dùng để sinh Recipe này (để truy vết, không ảnh hưởng render; GĐ2b). Vắng mặt thì không có trong JSON.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ThemeRef>,
}

/// Tham chiếu chủ đề đã dùng: `id` và `version` của Theme (docs/specs/recipe.schema.json, mục `theme`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeRef {
    pub id: String,
    pub version: u32,
}

/// Một trường bị `Recipe::clamp_to_ranges` đổi giá trị: đường dẫn, giá trị trước và sau.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClampedField {
    pub path: String,
    pub before: f64,
    pub after: f64,
}

fn default_version() -> u32 {
````

Edit 2, `old_string`:

````rust
    #[serde(default)]
    pub blacks: f64,
    /// None nghĩa là đường chéo (không đổi).
    #[serde(default)]
    pub curve: Option<Curve>,
}

````

`new_string`:

````rust
    #[serde(default)]
    pub blacks: f64,
    /// None nghĩa là đường chéo (không đổi).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve: Option<Curve>,
}

````

Edit 3, `old_string`:

````rust
    !v.is_nan() && v >= lo && v <= hi
}

impl Recipe {
    pub fn from_json(s: &str) -> Result<Self, String> {
        let r: Recipe = serde_json::from_str(s).map_err(|e| format!("JSON Recipe sai: {e}"))?;
        r.validate()?;
````

`new_string`:

````rust
    !v.is_nan() && v >= lo && v <= hi
}

/// Kẹp một số vào [lo, hi]; NaN được thay bằng `def`. Ghi vào `out` nếu giá trị đổi (NaN luôn tính là đổi).
fn clamp_field(path: &str, v: &mut f64, lo: f64, hi: f64, def: f64, out: &mut Vec<ClampedField>) {
    let before = *v;
    let after = if before.is_nan() { def } else { before.clamp(lo, hi) };
    if before.is_nan() || after != before {
        *v = after;
        out.push(ClampedField { path: path.to_string(), before, after });
    }
}

impl Recipe {
    /// Kẹp mọi trường số về khoảng của `validate` (một nguồn: cùng bảng khoảng). NaN thành mặc định của trường.
    /// Trả danh sách trường đã đổi theo thứ tự cố định. Điểm của `tone.curve` không được kẹp (không phải trường số đơn).
    pub fn clamp_to_ranges(&mut self) -> Vec<ClampedField> {
        let mut o: Vec<ClampedField> = Vec::new();
        clamp_field("base.exposure", &mut self.base.exposure, -5.0, 5.0, 0.0, &mut o);
        clamp_field("base.wb.kelvin", &mut self.base.wb.kelvin, 2000.0, 50000.0, 6500.0, &mut o);
        clamp_field("base.wb.tint", &mut self.base.wb.tint, -150.0, 150.0, 0.0, &mut o);
        let t = &mut self.tone;
        clamp_field("tone.contrast", &mut t.contrast, -100.0, 100.0, 0.0, &mut o);
        clamp_field("tone.highlights", &mut t.highlights, -100.0, 100.0, 0.0, &mut o);
        clamp_field("tone.shadows", &mut t.shadows, -100.0, 100.0, 0.0, &mut o);
        clamp_field("tone.whites", &mut t.whites, -100.0, 100.0, 0.0, &mut o);
        clamp_field("tone.blacks", &mut t.blacks, -100.0, 100.0, 0.0, &mut o);
        clamp_field("color.vibrance", &mut self.color.vibrance, -100.0, 100.0, 0.0, &mut o);
        clamp_field("color.saturation", &mut self.color.saturation, -100.0, 100.0, 0.0, &mut o);
        let h = &mut self.color.hsl;
        for (band, b) in [
            ("red", &mut h.red),
            ("orange", &mut h.orange),
            ("yellow", &mut h.yellow),
            ("green", &mut h.green),
            ("aqua", &mut h.aqua),
            ("blue", &mut h.blue),
            ("purple", &mut h.purple),
            ("magenta", &mut h.magenta),
        ] {
            clamp_field(&format!("color.hsl.{band}.hue"), &mut b.hue, -100.0, 100.0, 0.0, &mut o);
            clamp_field(&format!("color.hsl.{band}.sat"), &mut b.sat, -100.0, 100.0, 0.0, &mut o);
            clamp_field(&format!("color.hsl.{band}.lum"), &mut b.lum, -100.0, 100.0, 0.0, &mut o);
        }
        let g = &mut self.color.grade;
        for (zone, w) in [("shadows", &mut g.shadows), ("midtones", &mut g.midtones), ("highlights", &mut g.highlights)] {
            clamp_field(&format!("color.grade.{zone}.hue"), &mut w.hue, 0.0, 360.0, 0.0, &mut o);
            clamp_field(&format!("color.grade.{zone}.sat"), &mut w.sat, 0.0, 100.0, 0.0, &mut o);
            clamp_field(&format!("color.grade.{zone}.lum"), &mut w.lum, -100.0, 100.0, 0.0, &mut o);
        }
        clamp_field("color.grade.blending", &mut g.blending, 0.0, 100.0, 50.0, &mut o);
        clamp_field("color.grade.balance", &mut g.balance, -100.0, 100.0, 0.0, &mut o);
        let d = &mut self.detail;
        clamp_field("detail.clarity", &mut d.clarity, -100.0, 100.0, 0.0, &mut o);
        clamp_field("detail.sharpen.amount", &mut d.sharpen.amount, 0.0, 150.0, 0.0, &mut o);
        clamp_field("detail.sharpen.radius", &mut d.sharpen.radius, 0.5, 3.0, 1.0, &mut o);
        clamp_field("detail.sharpen.masking", &mut d.sharpen.masking, 0.0, 100.0, 0.0, &mut o);
        clamp_field("detail.denoise.luma", &mut d.denoise.luma, 0.0, 100.0, 0.0, &mut o);
        clamp_field("detail.denoise.chroma", &mut d.denoise.chroma, 0.0, 100.0, 0.0, &mut o);
        if let Some(l) = &mut self.lut {
            clamp_field("lut.intensity", &mut l.intensity, 0.0, 100.0, 100.0, &mut o);
        }
        o
    }

    pub fn from_json(s: &str) -> Result<Self, String> {
        let r: Recipe = serde_json::from_str(s).map_err(|e| format!("JSON Recipe sai: {e}"))?;
        r.validate()?;
````

Edit 4, `old_string`:

````rust
    }

    #[test]
    fn lut_intensity_defaults_to_100() {
        let r = Recipe::from_json(r#"{"lut":{"id":"x.cube"}}"#).unwrap();
        assert_eq!(r.lut.unwrap().intensity, 100.0);
````

`new_string`:

````rust
    }

    #[test]
    fn clamp_reports_changed_fields_and_result_validates() {
        let mut r = Recipe::from_json("{}").unwrap();
        r.tone.contrast = 150.0;
        r.color.hsl.orange.sat = -130.0;
        r.detail.sharpen.radius = 5.0;
        r.base.exposure = 6.0;
        r.color.grade.highlights.hue = 400.0;
        r.lut = Some(Lut { id: "x.cube".into(), intensity: 120.0 });
        let c = r.clamp_to_ranges();
        let paths: Vec<&str> = c.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["base.exposure", "tone.contrast", "color.hsl.orange.sat", "color.grade.highlights.hue", "detail.sharpen.radius", "lut.intensity"]);
        assert_eq!((c[0].before, c[0].after), (6.0, 5.0));
        assert_eq!((c[2].before, c[2].after), (-130.0, -100.0));
        assert!(r.validate().is_ok());
        assert!(r.clamp_to_ranges().is_empty(), "kẹp lần hai không đổi gì");
    }

    #[test]
    fn clamp_replaces_nan_with_field_default_and_keeps_in_range_untouched() {
        let mut r = Recipe::from_json("{}").unwrap();
        r.base.wb.kelvin = f64::NAN;
        r.color.grade.blending = f64::NAN;
        r.detail.sharpen.radius = f64::NAN;
        let c = r.clamp_to_ranges();
        assert_eq!(c.len(), 3);
        assert_eq!((r.base.wb.kelvin, r.color.grade.blending, r.detail.sharpen.radius), (6500.0, 50.0, 1.0));
        assert!(r.validate().is_ok());
        let mut ok = Recipe::from_json(r#"{"tone":{"contrast":22,"curve":{"points":[[0,0],[0.5,0.55],[1,1]]}},"color":{"vibrance":5}}"#).unwrap();
        let before = ok.clone();
        assert!(ok.clamp_to_ranges().is_empty());
        assert_eq!(ok, before);
    }

    #[test]
    fn theme_ref_roundtrips_and_absent_theme_keeps_json_unchanged() {
        let mut r = Recipe::from_json("{}").unwrap();
        let plain = serde_json::to_string(&r).unwrap();
        assert!(!plain.contains("theme"), "không theme thì JSON không có khóa theme: {plain}");
        r.theme = Some(ThemeRef { id: "studio-pro".into(), version: 2 });
        let j = serde_json::to_string(&r).unwrap();
        assert!(j.contains(r#""theme":{"id":"studio-pro","version":2}"#), "{j}");
        let back = Recipe::from_json(&j).unwrap();
        assert_eq!(back.theme, Some(ThemeRef { id: "studio-pro".into(), version: 2 }));
        assert_eq!(back, r);
    }

    #[test]
    fn absent_lut_and_curve_are_not_serialized_as_null() {
        let j = serde_json::to_string(&Recipe::from_json("{}").unwrap()).unwrap();
        assert!(!j.contains("null") && !j.contains("lut") && !j.contains("curve"), "{j}");
        let with = Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}},"lut":{"id":"a.cube"}}"#).unwrap();
        let k = serde_json::to_string(&with).unwrap();
        assert!(k.contains("curve") && k.contains("lut"), "{k}");
        assert_eq!(Recipe::from_json(&k).unwrap(), with);
    }

    #[test]
    fn lut_intensity_defaults_to_100() {
        let r = Recipe::from_json(r#"{"lut":{"id":"x.cube"}}"#).unwrap();
        assert_eq!(r.lut.unwrap().intensity, 100.0);
````

- [ ] **Bước 2: Sửa `crates/edp-core/src/lib.rs`:**

**Sửa `crates/edp-core/src/lib.rs`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust

pub use image::ImageBuf;
pub use output_space::OutputSpace;
pub use recipe::{Base, Curve, Lut, Recipe, Tone};

````

`new_string`:

````rust

pub use image::ImageBuf;
pub use output_space::OutputSpace;
pub use recipe::{Base, ClampedField, Curve, Lut, Recipe, ThemeRef, Tone};

````

- [ ] **Bước 3: Build và test.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo test -p edp-core -j 2 -- --test-threads=1`. Kỳ vọng `test result: ok. 23 passed; 0 failed` (19 cũ cộng 4 mới: `clamp_reports_changed_fields_and_result_validates`, `clamp_replaces_nan_with_field_default_and_keeps_in_range_untouched`, `theme_ref_roundtrips_and_absent_theme_keeps_json_unchanged`, `absent_lut_and_curve_are_not_serialized_as_null`), không `warning`. Rồi `cargo check -p edp-engine --tests -j 2` và `cargo check -p edp-wasm -j 2` (kỳ vọng `Finished`; engine và wasm không đọc trường mới). Ghi đầu ra.

- [ ] **Bước 4: Báo cáo** vào tệp báo cáo: danh sách tệp sửa, mọi lệnh và kết quả, mọi bất thường. Controller sẽ so từng byte với bản đã kiểm chứng.


---

### Task 2: `edp-analyze`: ba số liệu mới và so với numpy

**Giao diện:** Consumes: không. Produces: `edp_analyze::{Analysis (thêm clipped_shadows, mean_saturation, mean_hue_warmth: f64), ImageMetrics {clipped_shadows, mean_saturation, mean_hue_warmth}, image_metrics(&ImageBuf, ev: f64) -> Result<ImageMetrics, AnalyzeError>}`; `analyze` gọi `image_metrics`. `edp-engine` thành dev-dependency của `edp-analyze` (chỉ cho test `oklab_matches_the_engine_reference`).

- [ ] **Bước 1: Sửa `crates/edp-analyze/Cargo.toml`:**

**Sửa `crates/edp-analyze/Cargo.toml`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````toml

[dev-dependencies]
serde_json = { workspace = true }

````

`new_string`:

````toml

[dev-dependencies]
serde_json = { workspace = true }
edp-engine = { path = "../edp-engine" }

````

- [ ] **Bước 2: Sửa `crates/edp-analyze/src/lib.rs`:**

**Sửa `crates/edp-analyze/src/lib.rs`** bằng 7 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! `edp-analyze`: phân tích ảnh để chuẩn hóa phơi sáng (spec GĐ2a, `docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`).
//! Thuần CPU, một luồng, không `unsafe`. Histogram chỉ dùng số nguyên (chỉ số lấy từ bit của f32, không `log`/`pow`) để kết quả
//! không phụ thuộc nền tảng. Đầu vào là ảnh f32 tuyến tính Rec.2020 sau giải mã (có thể lớn hơn 1,0).
use edp_core::ImageBuf;
````

`new_string`:

````rust
//! `edp-analyze`: phân tích ảnh để chuẩn hóa phơi sáng (spec GĐ2a, `docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`).
//! GĐ2b thêm ba số liệu cho áp Theme (`clipped_shadows`, `mean_saturation`, `mean_hue_warmth`; spec `docs/superpowers/specs/2026-11-13-edp-gd2b-theme-apply-design.md` mục 3.4).
//! Thuần CPU, một luồng, không `unsafe`. Histogram chỉ dùng số nguyên (chỉ số lấy từ bit của f32, không `log`/`pow`) để kết quả
//! không phụ thuộc nền tảng. Đầu vào là ảnh f32 tuyến tính Rec.2020 sau giải mã (có thể lớn hơn 1,0).
use edp_core::ImageBuf;
````

Edit 2, `old_string`:

````rust
const BINS: usize = (0x7F80_0000u32 >> 17) as usize;
/// Các ô dưới 64 (0 và số dưới chuẩn, nhỏ hơn 2^-126) gom vào ô 0.
const FIRST_NORMAL_BIN: usize = 64;

/// Tham số chuẩn hóa. Giá trị mặc định do chủ dự án chốt bằng mắt ở gói ảnh duyệt GĐ2a (2026-11-12).
#[derive(Clone, Copy, Debug, PartialEq)]
````

`new_string`:

````rust
const BINS: usize = (0x7F80_0000u32 >> 17) as usize;
/// Các ô dưới 64 (0 và số dưới chuẩn, nhỏ hơn 2^-126) gom vào ô 0.
const FIRST_NORMAL_BIN: usize = 64;
/// Ma trận Rec.2020 tuyến tính sang LMS của Oklab (bản sao của `edp_engine::reference::color::rec2020_to_lms()`; test `oklab_matches_the_engine_reference` kiểm khớp).
const RGB2020_TO_LMS: [[f64; 3]; 3] = [
    [0.616688441751104, 0.3601590704701177, 0.023043293520905644],
    [0.26514019618320217, 0.6358564846985175, 0.09903023356639584],
    [0.1001506451032589, 0.20400432343192676, 0.6963246774370332],
];
/// Pixel (x, y) được lấy mẫu cho `mean_saturation` và `mean_hue_warmth` nếu `x % 4 == 0 && y % 4 == 0`.
const SAMPLE_STEP: usize = 4;
/// Nếu trung bình chroma của các pixel lấy mẫu dưới số này (ảnh gần như không có màu; xám của Oklab có chroma khoảng 7e-5 do hằng số làm tròn) thì `mean_hue_warmth` là 0,5.
const NEUTRAL_MEAN_CHROMA: f64 = 1e-3;
/// `clipped_shadows`: pixel có `max(R,G,B)` (sau nhân EV) dưới 2^-10.
const SHADOW_LIMIT: f32 = 1.0 / 1024.0;
/// Hướng "ấm" trong mặt phẳng (a, b) của Oklab: hue 60° (cam). `mean_hue_warmth` tính chroma ở nửa mặt phẳng có tích vô hướng dương với hướng này.
const WARM_DIR: (f64, f64) = (0.5, 0.8660254037844386);

/// Tham số chuẩn hóa. Giá trị mặc định do chủ dự án chốt bằng mắt ở gói ảnh duyệt GĐ2a (2026-11-12).
#[derive(Clone, Copy, Debug, PartialEq)]
````

Edit 3, `old_string`:

````rust
    pub luma_p95: f64,
    /// Tỷ lệ pixel có `max(R,G,B) × 2^exposure_ev > 1,0`.
    pub clipped_highlights: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
````

`new_string`:

````rust
    pub luma_p95: f64,
    /// Tỷ lệ pixel có `max(R,G,B) × 2^exposure_ev > 1,0`.
    pub clipped_highlights: f64,
    /// Tỷ lệ pixel có `max(R,G,B) × 2^exposure_ev` dưới 2^-10 (toàn ảnh).
    pub clipped_shadows: f64,
    /// Trung bình chroma Oklab √(a² + b²) (mẫu mỗi 4 pixel theo cả hai chiều).
    pub mean_saturation: f64,
    /// Tỷ lệ chroma (có trọng số) ở nửa mặt phẳng hue ấm quanh 60° (0 đến 1; ảnh gần như không có màu, trung bình chroma dưới 1e-3, thì 0,5).
    pub mean_hue_warmth: f64,
}

/// Ba số liệu ảnh mới của GĐ2b tại một EV tùy ý (cùng định nghĩa như các trường của `Analysis`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageMetrics {
    pub clipped_shadows: f64,
    pub mean_saturation: f64,
    pub mean_hue_warmth: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
````

Edit 4, `old_string`:

````rust
    hist.len() - 1
}

/// Tính EV chuẩn hóa phơi sáng và các số liệu sau chuẩn hóa. Không đổi ảnh. Xem spec mục 3.2.
pub fn analyze(img: &ImageBuf, p: &NormalizeParams) -> Result<Analysis, AnalyzeError> {
    let valid = p.mid_gray_luma > 0.0 && p.mid_gray_luma <= 1.0 && p.max_abs_ev > 0.0 && p.max_abs_ev <= 5.0 && p.clip_limit >= 0.0 && p.clip_limit < 1.0;
````

`new_string`:

````rust
    hist.len() - 1
}

/// Oklab (L, a, b) của một màu Rec.2020 tuyến tính trong [0, 1].
fn oklab(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let m = &RGB2020_TO_LMS;
    let l = (m[0][0] * r + m[0][1] * g + m[0][2] * b).cbrt();
    let mm = (m[1][0] * r + m[1][1] * g + m[1][2] * b).cbrt();
    let s = (m[2][0] * r + m[2][1] * g + m[2][2] * b).cbrt();
    (
        0.2104542553 * l + 0.7936177850 * mm - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * mm + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * mm - 0.8086757660 * s,
    )
}

/// `clipped_shadows`, `mean_saturation` và `mean_hue_warmth` của ảnh sau khi nhân `2^ev` (kênh kẹp vào [0, 1] khi chuyển sang Oklab).
/// `mean_saturation` và `mean_hue_warmth` chỉ lấy mẫu pixel có `x % 4 == 0 && y % 4 == 0`.
pub fn image_metrics(img: &ImageBuf, ev: f64) -> Result<ImageMetrics, AnalyzeError> {
    let n = img.data.len() / 3;
    if n == 0 {
        return Err(AnalyzeError::EmptyImage);
    }
    let g32 = ev.exp2() as f32;
    let w = img.width as usize;
    let (mut dark, mut sum_c, mut warm_c, mut sampled) = (0u64, 0f64, 0f64, 0u64);
    for (i, px) in img.data.chunks_exact(3).enumerate() {
        let (_, m) = pixel(px)?;
        if m * g32 < SHADOW_LIMIT {
            dark += 1;
        }
        if (i % w) % SAMPLE_STEP == 0 && (i / w) % SAMPLE_STEP == 0 {
            let c = |k: usize| ((px[k] * g32) as f64).clamp(0.0, 1.0);
            let (_, a, b) = oklab(c(0), c(1), c(2));
            let chroma = a.hypot(b);
            sum_c += chroma;
            if a * WARM_DIR.0 + b * WARM_DIR.1 > 0.0 {
                warm_c += chroma;
            }
            sampled += 1;
        }
    }
    Ok(ImageMetrics {
        clipped_shadows: dark as f64 / n as f64,
        mean_saturation: sum_c / sampled as f64,
        mean_hue_warmth: if sum_c / sampled as f64 >= NEUTRAL_MEAN_CHROMA { warm_c / sum_c } else { 0.5 },
    })
}

/// Tính EV chuẩn hóa phơi sáng và các số liệu sau chuẩn hóa. Không đổi ảnh. Xem spec mục 3.2.
pub fn analyze(img: &ImageBuf, p: &NormalizeParams) -> Result<Analysis, AnalyzeError> {
    let valid = p.mid_gray_luma > 0.0 && p.mid_gray_luma <= 1.0 && p.max_abs_ev > 0.0 && p.max_abs_ev <= 5.0 && p.clip_limit >= 0.0 && p.clip_limit < 1.0;
````

Edit 5, `old_string`:

````rust
            }
        }
    }
    Ok(Analysis {
        exposure_ev,
        ev_to_mid_gray,
````

`new_string`:

````rust
            }
        }
    }
    let extra = image_metrics(img, exposure_ev)?;
    Ok(Analysis {
        exposure_ev,
        ev_to_mid_gray,
````

Edit 6, `old_string`:

````rust
        luma_p05: bin_mid(quantile_bin(&hist_y, n, 0.05)) * g,
        luma_p95: bin_mid(quantile_bin(&hist_y, n, 0.95)) * g,
        clipped_highlights: clipped as f64 / n as f64,
    })
}

````

`new_string`:

````rust
        luma_p05: bin_mid(quantile_bin(&hist_y, n, 0.05)) * g,
        luma_p95: bin_mid(quantile_bin(&hist_y, n, 0.95)) * g,
        clipped_highlights: clipped as f64 / n as f64,
        clipped_shadows: extra.clipped_shadows,
        mean_saturation: extra.mean_saturation,
        mean_hue_warmth: extra.mean_hue_warmth,
    })
}

````

Edit 7, `old_string`:

````rust
        assert!((x.mean_luma - y.mean_luma).abs() <= 1e-12 * x.mean_luma.abs().max(1e-300), "mean_luma {} khác {}", x.mean_luma, y.mean_luma);
        x.mean_luma = 0.0;
        y.mean_luma = 0.0;
        assert_eq!(x, y);
    }

    #[test]
````

`new_string`:

````rust
        assert!((x.mean_luma - y.mean_luma).abs() <= 1e-12 * x.mean_luma.abs().max(1e-300), "mean_luma {} khác {}", x.mean_luma, y.mean_luma);
        x.mean_luma = 0.0;
        y.mean_luma = 0.0;
        // hai số liệu lấy mẫu mỗi 4 pixel phụ thuộc vị trí pixel nên không bất biến khi lật hoặc xoay (clipped_shadows thì bất biến, vẫn được so)
        x.mean_saturation = 0.0;
        y.mean_saturation = 0.0;
        x.mean_hue_warmth = 0.0;
        y.mean_hue_warmth = 0.0;
        assert_eq!(x, y);
    }

    fn px_image(w: u32, h: u32, f: impl Fn(u32, u32) -> [f32; 3]) -> ImageBuf {
        let mut data = Vec::new();
        for y in 0..h {
            for x in 0..w {
                data.extend_from_slice(&f(x, y));
            }
        }
        ImageBuf::new(w, h, data).unwrap()
    }

    #[test]
    fn oklab_matches_the_engine_reference() {
        let mut s = 987654321u64;
        let mut rnd = move || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        for _ in 0..200 {
            let c = [rnd(), rnd(), rnd()];
            let want = edp_engine::reference::color::rec2020_to_oklab(c);
            let got = oklab(c[0], c[1], c[2]);
            assert!((got.0 - want[0]).abs() < 1e-12 && (got.1 - want[1]).abs() < 1e-12 && (got.2 - want[2]).abs() < 1e-12, "{c:?}: {got:?} khác {want:?}");
        }
    }

    #[test]
    fn gray_image_has_no_saturation_neutral_warmth_and_no_dark_pixels() {
        let a = analyze(&flat(16, 16, 0.18), &params()).unwrap();
        assert!(a.mean_saturation < 1e-3, "{}", a.mean_saturation);
        assert_eq!(a.mean_hue_warmth, 0.5);
        assert_eq!(a.clipped_shadows, 0.0);
    }

    #[test]
    fn clipped_shadows_counts_the_dark_pixels_of_the_whole_image() {
        // 30 pixel đen và 70 pixel 0,18: trung vị 0,18 nên EV 0; đúng 30% pixel dưới 2^-10
        let img = px_image(10, 10, |x, y| if y * 10 + x < 30 { [0.0; 3] } else { [0.18; 3] });
        let a = analyze(&img, &params()).unwrap();
        assert_eq!(a.exposure_ev, 0.0);
        assert_eq!(a.clipped_shadows, 0.3);
    }

    #[test]
    fn warm_and_cool_colors_give_warmth_one_and_zero() {
        let warm = analyze(&flat_rgb(8, 8, [0.5, 0.2, 0.05]), &params()).unwrap();
        let cool = analyze(&flat_rgb(8, 8, [0.02, 0.05, 0.4]), &params()).unwrap();
        assert_eq!(warm.mean_hue_warmth, 1.0);
        assert_eq!(cool.mean_hue_warmth, 0.0);
        assert!(warm.mean_saturation > 0.05 && cool.mean_saturation > 0.05, "{} {}", warm.mean_saturation, cool.mean_saturation);
    }

    fn flat_rgb(w: u32, h: u32, c: [f32; 3]) -> ImageBuf {
        px_image(w, h, |_, _| c)
    }

    #[test]
    fn saturation_and_warmth_sample_only_every_fourth_pixel() {
        // chỉ pixel (0,0) và (1,1) có màu; mẫu là (0,0), (4,0), (0,4), (4,4): chỉ (0,0) có màu, ba mẫu còn lại là xám (chroma Oklab của xám nhỏ nhưng không bằng 0)
        let color = [0.5f32, 0.2, 0.05];
        let img = px_image(8, 8, |x, y| if (x, y) == (0, 0) || (x, y) == (1, 1) { color } else { [0.18; 3] });
        let a = analyze(&img, &params()).unwrap();
        let g = a.exposure_ev.exp2() as f32;
        let chroma = |v: [f32; 3]| {
            let c = |k: usize| ((v[k] * g) as f64).clamp(0.0, 1.0);
            let (_, oa, ob) = oklab(c(0), c(1), c(2));
            oa.hypot(ob)
        };
        let (cc, cg) = (chroma(color), chroma([0.18; 3]));
        assert!((a.mean_saturation - (cc + 3.0 * cg) / 4.0).abs() < 1e-12, "{} khác {}", a.mean_saturation, (cc + 3.0 * cg) / 4.0);
        // pixel (1,1) có màu cùng chroma nhưng không được lấy mẫu: nếu bị lấy mẫu thì trung bình sẽ khác; pixel ấm là toàn bộ chroma ấm (xám nằm ở nửa lạnh)
        assert!((a.mean_hue_warmth - cc / (cc + 3.0 * cg)).abs() < 1e-12, "{}", a.mean_hue_warmth);
    }

    #[test]
    fn image_metrics_at_a_fixed_ev_matches_analyze_at_its_own_ev() {
        let img = lcg_image(33, 17);
        let a = analyze(&img, &params()).unwrap();
        let m = image_metrics(&img, a.exposure_ev).unwrap();
        assert_eq!((m.clipped_shadows, m.mean_saturation, m.mean_hue_warmth), (a.clipped_shadows, a.mean_saturation, a.mean_hue_warmth));
        assert_eq!(image_metrics(&ImageBuf::new(0, 0, vec![]).unwrap(), 0.0), Err(AnalyzeError::EmptyImage));
    }

    #[test]
````

- [ ] **Bước 3: Tạo `tools/analyze/metrics_reference.py`:**

**Tạo `tools/analyze/metrics_reference.py`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````python
"""Tham chiếu độc lập (numpy) cho ba số liệu mới của `edp-analyze` (spec GĐ2b mục 3.9 điểm 3): `clipped_shadows`, `mean_saturation`, `mean_hue_warmth`.
Dùng: py -3 -X utf8 tools/analyze/metrics_reference.py <thư mục có nef/arw/cr2/cr3/r6/white .f32 và .json>
Với mỗi ảnh và mỗi EV trong EVS: nhân 2^EV bằng float32 như Rust, kẹp kênh vào [0, 1], đổi Rec.2020 tuyến tính sang Oklab bằng ma trận suy ra TỪ primaries
(Rec.2020 và ma trận XYZ→LMS của Oklab: không chép từ mã Rust), lấy mẫu mỗi 4 pixel theo cả hai chiều (hàng y % 4 == 0 và cột x % 4 == 0).
Ghi `metrics_reference.json` vào cùng thư mục cho test `crates/edp-analyze/tests/metrics_reference.rs`. Chỉ in số, không ghi ảnh."""
import json
import sys
from pathlib import Path

import numpy as np

NAMES = ["nef", "arw", "cr2", "cr3", "r6", "white"]
EVS = [-1.0, 0.0, 1.5]
SHADOW = np.float32(2.0**-10)

# Rec.2020 (ITU-R BT.2020) primaries và điểm trắng D65
PRIM = np.array([[0.708, 0.292], [0.170, 0.797], [0.131, 0.046]])
WHITE = np.array([0.3127, 0.3290])
# XYZ (D65) -> LMS của Oklab (Ottosson)
M1 = np.array([[0.8189330101, 0.3618667424, -0.1288597137], [0.0329845436, 0.9293118715, 0.0361456387], [0.0482003018, 0.2643662691, 0.6338517070]])
M2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099], [0.0259040371, 0.7827717662, -0.8086757660]])


def rgb_to_xyz(prim, white):
    def xyz(xy):
        return np.array([xy[0] / xy[1], 1.0, (1 - xy[0] - xy[1]) / xy[1]])

    cols = np.stack([xyz(p) for p in prim], axis=1)
    s = np.linalg.solve(cols, xyz(white))
    return cols * s


M_RGB_TO_LMS = M1 @ rgb_to_xyz(PRIM, WHITE)


def metrics(img, ev):
    g = np.float32(2.0**ev)
    n = img.shape[0] * img.shape[1]
    m = np.maximum(img.max(axis=2), np.float32(0.0))
    dark = int(np.count_nonzero(m * g < SHADOW))
    s = (img[::4, ::4, :] * g).astype(np.float64)
    s = np.clip(s, 0.0, 1.0).reshape(-1, 3)
    lab = np.cbrt(s @ M_RGB_TO_LMS.T) @ M2.T
    a, b = lab[:, 1], lab[:, 2]
    c = np.hypot(a, b)
    warm = (a * 0.5 + b * np.sin(np.radians(60.0))) > 0.0
    sum_c = float(c.sum())
    mean_c = sum_c / c.size
    return {
        "clipped_shadows": dark / n,
        "mean_saturation": mean_c,
        "mean_hue_warmth": float(c[warm].sum()) / sum_c if mean_c >= 1e-3 else 0.5,
    }


def main(d):
    d = Path(d)
    out = {}
    print("ảnh | EV | clipped_shadows | mean_saturation | mean_hue_warmth")
    for name in NAMES:
        meta = json.loads((d / f"{name}.json").read_text(encoding="utf-8"))
        img = np.fromfile(d / f"{name}.f32", dtype="<f4").reshape(meta["height"], meta["width"], 3)
        out[name] = {}
        for ev in EVS:
            r = metrics(img, ev)
            out[name][f"ev_{ev}"] = r
            print(f"{name} | {ev:+.1f} | {r['clipped_shadows']:.6f} | {r['mean_saturation']:.6f} | {r['mean_hue_warmth']:.6f}")
    (d / "metrics_reference.json").write_text(json.dumps(out, indent=1), encoding="utf-8")
    print("đã ghi", d / "metrics_reference.json")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1]))
````

- [ ] **Bước 4: Tạo `crates/edp-analyze/tests/metrics_reference.rs`:**

**Tạo `crates/edp-analyze/tests/metrics_reference.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! GĐ2b: so `image_metrics` (clipped_shadows, mean_saturation, mean_hue_warmth) với tham chiếu numpy độc lập trên ảnh thật (spec mục 3.9 điểm 3).
//! Đọc `nef/arw/cr2/cr3/r6/white .f32` cùng `.json` và `metrics_reference.json` (do `tools/analyze/metrics_reference.py` sinh) trong thư mục ở biến môi trường
//! `EDP_EXPOSURE_F32`. Thiếu biến hoặc thiếu tệp thì test HỎNG (không bỏ qua im lặng). Chỉ đọc và so số, không ghi ảnh.
use edp_analyze::image_metrics;
use edp_core::ImageBuf;
use std::path::{Path, PathBuf};

const NAMES: [&str; 6] = ["nef", "arw", "cr2", "cr3", "r6", "white"];
const EVS: [f64; 3] = [-1.0, 0.0, 1.5];

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(path.with_extension("json")).unwrap_or_else(|e| panic!("thiếu .json cùng tên với {}: {e}", path.display()))).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("không đọc được {}: {e}", path.display()));
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

#[test]
fn image_metrics_match_the_numpy_reference_on_real_samples() {
    let dir = PathBuf::from(std::env::var("EDP_EXPOSURE_F32").expect("đặt EDP_EXPOSURE_F32 = thư mục có nef.f32 ... white.f32 và metrics_reference.json (tools/analyze/metrics_reference.py)"));
    let reference: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("metrics_reference.json")).expect("thiếu metrics_reference.json: chạy tools/analyze/metrics_reference.py")).unwrap();
    let mut worst = (0f64, 0f64, 0f64);
    for name in NAMES {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        for ev in EVS {
            let m = image_metrics(&img, ev).unwrap();
            let r = &reference[name][format!("ev_{ev:?}")];
            let (rs, rsat, rw) = (r["clipped_shadows"].as_f64().unwrap(), r["mean_saturation"].as_f64().unwrap(), r["mean_hue_warmth"].as_f64().unwrap());
            println!("{name} / ev {ev:+.1}: clipped_shadows {:.6} (numpy {:.6}); mean_saturation {:.6} ({:.6}); mean_hue_warmth {:.6} ({:.6})", m.clipped_shadows, rs, m.mean_saturation, rsat, m.mean_hue_warmth, rw);
            let (d_shadow, d_sat, d_warm) = ((m.clipped_shadows - rs).abs(), (m.mean_saturation - rsat).abs(), (m.mean_hue_warmth - rw).abs());
            worst = (worst.0.max(d_shadow), worst.1.max(d_sat), worst.2.max(d_warm));
            assert!(d_shadow <= 1e-12, "{name}/{ev}: clipped_shadows {} khác {}", m.clipped_shadows, rs);
            assert!(d_sat <= 1e-9, "{name}/{ev}: mean_saturation {} khác {}", m.mean_saturation, rsat);
            assert!(d_warm <= 1e-9, "{name}/{ev}: mean_hue_warmth {} khác {}", m.mean_hue_warmth, rw);
        }
    }
    println!("chênh tối đa so với numpy: clipped_shadows {:.3e}, mean_saturation {:.3e}, mean_hue_warmth {:.3e}", worst.0, worst.1, worst.2);
}
````

- [ ] **Bước 5: Test đơn vị.** `cargo test -p edp-analyze --lib -j 2 -- --test-threads=1`. Kỳ vọng `ok. 18 passed; 0 failed` (12 cũ cộng 6 mới), không `warning`.

- [ ] **Bước 6: Tham chiếu numpy và so Rust.** `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\analyze\metrics_reference.py target\review\e1` (kỳ vọng 18 dòng số rồi `đã ghi ...\metrics_reference.json`; số tham chiếu của controller, ví dụ `nef | +0.0 | 0.000778 | 0.033916 | 0.352249`, `white | +1.5 | 0.000000 | 0.000128 | 0.500000`). Rồi `$env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test --release -p edp-analyze --test metrics_reference -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng `ok. 1 passed`; dòng cuối `chênh tối đa so với numpy` (số của controller: clipped_shadows 4.337e-19, mean_saturation 5.538e-14, mean_hue_warmth 2.876e-12; số của bạn có thể khác ở chữ số cuối nhưng phải trong dung sai 1e-12, 1e-9, 1e-9). Ghi toàn bộ đầu ra.

- [ ] **Bước 7: Hồi quy GĐ2a.** `cargo test -p edp-analyze --test real_samples --release -j 2 -- --test-threads=1` (cần `EDP_EXPOSURE_F32` như trên và `reference.json` đã có ở `target\review\e1`). Kỳ vọng `ok. 1 passed`.

- [ ] **Bước 8: Báo cáo** (như Task 1 Bước 4).


---

### Task 3: crate `edp-theme` và 5 chủ đề

**Giao diện:** Consumes: Task 1 (`Recipe`, `ThemeRef`, `ClampedField`, `clamp_to_ranges`) và Task 2 (`Analysis` có ba trường mới). Produces: `edp_theme::{Theme (from_json), builtin_themes() -> Result<Vec<Theme>, String>, auto_edit(&ImageBuf, &Theme) -> Result<ThemeResult, ThemeError>, apply_theme(&Theme, &Analysis) -> Result<ThemeResult, ThemeError>, ThemeResult {recipe, analysis, rules: Vec<RuleOutcome>, clamped: Vec<ClampedField>, notes: Vec<String>}, RuleOutcome {id, status}, RuleStatus {Applied, NotMatched, Skipped(String)}, ThemeError, Metric, Cond, Cmp, Op, Action, Rule, Normalize, Targets, ExposureMode, WbSetting, Name}`; thư mục `themes/<id>/theme.json` (5 tệp).

- [ ] **Bước 1: Sửa `Cargo.toml` gốc** bằng một lần Edit (đọc tệp trước). `old_string`:

```
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw", "crates/edp-analyze", "crates/edp-export"]
```

  `new_string`:

```
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw", "crates/edp-analyze", "crates/edp-export", "crates/edp-theme"]
```

- [ ] **Bước 2: Tạo `crates/edp-theme/Cargo.toml`:**

**Tạo `crates/edp-theme/Cargo.toml`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````toml
[package]
name = "edp-theme"
edition.workspace = true
version.workspace = true
license.workspace = true
publish.workspace = true

[dependencies]
edp-core = { path = "../edp-core" }
edp-analyze = { path = "../edp-analyze" }
serde = { workspace = true }
serde_json = { workspace = true }
````

- [ ] **Bước 3: Tạo `crates/edp-theme/src/lib.rs`:**

**Tạo `crates/edp-theme/src/lib.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! `edp-theme`: Theme (chủ đề tone màu) và áp Theme để sinh Recipe (spec GĐ2b, `docs/superpowers/specs/2026-11-13-edp-gd2b-theme-apply-design.md`).
//! Thuần CPU, không GPU, không I/O, build được wasm32. `auto_edit(ảnh, chủ đề)` chuẩn hóa phơi sáng (`edp-analyze`), lấy `base_recipe`, chạy các quy tắc
//! `when/then` theo số liệu của ảnh, kẹp giá trị về khoảng cho phép và ghi `theme.id/version` vào Recipe.
mod apply;
mod builtin;
mod model;

pub use apply::{apply_theme, auto_edit, RuleOutcome, RuleStatus, ThemeError, ThemeResult};
pub use builtin::builtin_themes;
pub use model::{Action, Cmp, Cond, ExposureMode, Metric, Name, Normalize, Op, Rule, Targets, Theme, WbSetting};

#[cfg(test)]
mod tests;
````

- [ ] **Bước 4: Tạo `crates/edp-theme/src/model.rs`:**

**Tạo `crates/edp-theme/src/model.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Mô hình Theme: đọc từ JSON và kiểm hợp lệ (spec mục 3.2). Trường lạ ở mọi cấp bị từ chối.
use edp_core::Recipe;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Name {
    pub en: String,
    pub vi: String,
}

/// Chuẩn hóa phơi sáng: chỉ `auto` ở GĐ2b.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExposureMode {
    #[default]
    Auto,
}

/// Cân bằng trắng của chủ đề. `Auto` hoạt động như `as_shot` ở GĐ2b (chưa có ước lượng tự động).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WbSetting {
    #[default]
    Auto,
    AsShot,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Targets {
    #[serde(default = "default_mid_gray")]
    pub mid_gray_luma: f64,
}

fn default_mid_gray() -> f64 {
    0.18
}

impl Default for Targets {
    fn default() -> Self {
        Targets { mid_gray_luma: 0.18 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Normalize {
    #[serde(default)]
    pub exposure: ExposureMode,
    /// EV cộng thêm sau chuẩn hóa (khẩu vị của chủ đề), mặc định 0.
    #[serde(default)]
    pub exposure_offset: f64,
    #[serde(default)]
    pub wb: WbSetting,
    #[serde(default)]
    pub targets: Targets,
}

/// Số liệu ảnh dùng trong điều kiện. `SkinFraction` và `DominantHue` đọc được nhưng chưa có (quy tắc dùng chúng bị bỏ qua khi áp).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    MeanLuma,
    LumaP05,
    LumaP95,
    ClippedHighlights,
    ClippedShadows,
    MeanSaturation,
    MeanHueWarmth,
    SkinFraction,
    DominantHue,
}

impl Metric {
    pub fn name(self) -> &'static str {
        match self {
            Metric::MeanLuma => "mean_luma",
            Metric::LumaP05 => "luma_p05",
            Metric::LumaP95 => "luma_p95",
            Metric::ClippedHighlights => "clipped_highlights",
            Metric::ClippedShadows => "clipped_shadows",
            Metric::MeanSaturation => "mean_saturation",
            Metric::MeanHueWarmth => "mean_hue_warmth",
            Metric::SkinFraction => "skin_fraction",
            Metric::DominantHue => "dominant_hue",
        }
    }

    /// Có tính được ở GĐ2b không.
    pub fn available(self) -> bool {
        !matches!(self, Metric::SkinFraction | Metric::DominantHue)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Op {
    #[serde(rename = ">")]
    Gt,
    #[serde(rename = ">=")]
    Ge,
    #[serde(rename = "<")]
    Lt,
    #[serde(rename = "<=")]
    Le,
    #[serde(rename = "==")]
    Eq,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cmp {
    pub metric: Metric,
    pub op: Op,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllCond {
    pub all: Vec<Cond>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnyCond {
    pub any: Vec<Cond>,
}

/// Điều kiện: một so sánh, hoặc `all` hay `any` chứa danh sách điều kiện (lồng được).
#[derive(Clone, Debug, PartialEq)]
pub enum Cond {
    All(AllCond),
    Any(AnyCond),
    Cmp(Cmp),
}

/// Đọc theo khóa có mặt (`all`, `any`, hay `metric`) để lỗi nêu đúng nguyên nhân thay vì "không khớp biến thể nào".
impl<'de> Deserialize<'de> for Cond {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        if v.get("all").is_some() {
            serde_json::from_value::<AllCond>(v).map(Cond::All).map_err(D::Error::custom)
        } else if v.get("any").is_some() {
            serde_json::from_value::<AnyCond>(v).map(Cond::Any).map_err(D::Error::custom)
        } else {
            serde_json::from_value::<Cmp>(v).map(Cond::Cmp).map_err(D::Error::custom)
        }
    }
}

/// Hành động trên một đường dẫn số của Recipe, ví dụ `tone.highlights`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Set { path: String, value: f64 },
    Add { path: String, value: f64 },
    Scale { path: String, factor: f64 },
    Clamp { path: String, min: f64, max: f64 },
}

impl Action {
    pub fn path(&self) -> &str {
        match self {
            Action::Set { path, .. } | Action::Add { path, .. } | Action::Scale { path, .. } | Action::Clamp { path, .. } => path,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub when: Cond,
    pub then: Action,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub id: String,
    pub version: u32,
    pub name: Name,
    pub base_recipe: Recipe,
    pub normalize: Normalize,
    pub rules: Vec<Rule>,
    pub preview: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTheme {
    id: String,
    version: u32,
    name: Name,
    base_recipe: Value,
    #[serde(default)]
    normalize: Normalize,
    #[serde(default)]
    rules: Vec<Rule>,
    #[serde(default)]
    preview: Option<String>,
}

/// Recipe đầy đủ làm mẫu: mọi trường (kể cả `tone.curve` và `lut`) có mặt để lấy tập khóa và đường dẫn số hợp lệ.
fn template() -> Value {
    let r = Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}},"lut":{"id":"x.cube"}}"#).expect("Recipe mẫu hợp lệ");
    serde_json::to_value(&r).expect("Recipe tuần tự hóa được")
}

fn collect_numeric_paths(v: &Value, prefix: &str, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                let p = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                collect_numeric_paths(x, &p, out);
            }
        }
        Value::Number(_) => {
            out.insert(prefix.to_string());
        }
        _ => {}
    }
}

/// Các đường dẫn số mà quy tắc được phép sửa: mọi trường số của Recipe trừ `version` và `base.*` (chủ đề không ghi đè kết quả chuẩn hóa).
pub(crate) fn rule_paths() -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    collect_numeric_paths(&template(), "", &mut all);
    all.retain(|p| p != "version" && !p.starts_with("base."));
    all
}

/// Khóa nào của `base` không có trong `full` (đệ quy theo đối tượng; mảng và giá trị lá không kiểm).
fn unknown_keys(base: &Value, full: &Value, prefix: &str, out: &mut Vec<String>) {
    if let (Value::Object(b), Value::Object(f)) = (base, full) {
        for (k, x) in b {
            let p = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
            match f.get(k) {
                None => out.push(p),
                Some(fx) => unknown_keys(x, fx, &p, out),
            }
        }
    }
}

fn check_cond(c: &Cond, rule: &str, theme: &str) -> Result<(), String> {
    match c {
        Cond::Cmp(m) => {
            if !m.value.is_finite() {
                return Err(format!("chủ đề {theme}, quy tắc {rule}: giá trị so sánh không hữu hạn"));
            }
            Ok(())
        }
        Cond::All(a) => {
            if a.all.is_empty() {
                return Err(format!("chủ đề {theme}, quy tắc {rule}: all rỗng"));
            }
            a.all.iter().try_for_each(|x| check_cond(x, rule, theme))
        }
        Cond::Any(a) => {
            if a.any.is_empty() {
                return Err(format!("chủ đề {theme}, quy tắc {rule}: any rỗng"));
            }
            a.any.iter().try_for_each(|x| check_cond(x, rule, theme))
        }
    }
}

impl Theme {
    /// Đọc và kiểm một Theme từ JSON. Lỗi là chuỗi tiếng Việt có tên chủ đề và quy tắc.
    pub fn from_json(s: &str) -> Result<Theme, String> {
        let raw: RawTheme = serde_json::from_str(s).map_err(|e| format!("JSON Theme sai: {e}"))?;
        let t = &raw.id;
        if raw.id.is_empty() {
            return Err("Theme có id rỗng".into());
        }
        if raw.version < 1 {
            return Err(format!("chủ đề {t}: version phải từ 1"));
        }
        let mut unknown = Vec::new();
        unknown_keys(&raw.base_recipe, &template(), "", &mut unknown);
        unknown.retain(|k| k != "theme");
        if !unknown.is_empty() || raw.base_recipe.get("theme").is_some() {
            return Err(format!("chủ đề {t}: base_recipe có trường lạ hoặc không được phép: {}", if unknown.is_empty() { "theme".to_string() } else { unknown.join(", ") }));
        }
        let base_recipe = Recipe::from_json(&raw.base_recipe.to_string()).map_err(|e| format!("chủ đề {t}: base_recipe không hợp lệ: {e}"))?;
        if base_recipe.base.exposure != 0.0 || base_recipe.base.wb != edp_core::recipe::Wb::default() {
            return Err(format!("chủ đề {t}: base_recipe không được đặt base.exposure hay base.wb (kết quả chuẩn hóa không bị chủ đề ghi đè)"));
        }
        let n = &raw.normalize;
        if !(n.targets.mid_gray_luma > 0.0 && n.targets.mid_gray_luma <= 1.0) {
            return Err(format!("chủ đề {t}: normalize.targets.mid_gray_luma {} ngoài (0, 1]", n.targets.mid_gray_luma));
        }
        if !(n.exposure_offset.is_finite() && n.exposure_offset.abs() <= 5.0) {
            return Err(format!("chủ đề {t}: normalize.exposure_offset {} ngoài [-5, 5]", n.exposure_offset));
        }
        let paths = rule_paths();
        let mut seen = BTreeSet::new();
        for r in &raw.rules {
            if r.id.is_empty() || !seen.insert(r.id.clone()) {
                return Err(format!("chủ đề {t}: id quy tắc rỗng hoặc trùng ({:?})", r.id));
            }
            check_cond(&r.when, &r.id, t)?;
            let path = r.then.path();
            if !paths.contains(path) {
                return Err(format!("chủ đề {t}, quy tắc {}: đường dẫn {path} không phải trường số hợp lệ của Recipe (hoặc nằm dưới base.)", r.id));
            }
            let finite = match &r.then {
                Action::Set { value, .. } | Action::Add { value, .. } => value.is_finite(),
                Action::Scale { factor, .. } => factor.is_finite(),
                Action::Clamp { min, max, .. } => {
                    if !(min.is_finite() && max.is_finite()) {
                        false
                    } else if min > max {
                        return Err(format!("chủ đề {t}, quy tắc {}: clamp có min {min} lớn hơn max {max}", r.id));
                    } else {
                        true
                    }
                }
            };
            if !finite {
                return Err(format!("chủ đề {t}, quy tắc {}: giá trị hành động không hữu hạn", r.id));
            }
        }
        Ok(Theme { id: raw.id, version: raw.version, name: raw.name, base_recipe, normalize: raw.normalize, rules: raw.rules, preview: raw.preview })
    }
}
````

- [ ] **Bước 5: Tạo `crates/edp-theme/src/apply.rs`:**

**Tạo `crates/edp-theme/src/apply.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Áp Theme: chuẩn hóa phơi sáng, chạy quy tắc, kẹp giá trị, ghi `theme` vào Recipe (spec mục 3.3 và 3.5).
use crate::model::{Action, Cmp, Cond, Metric, Op, Theme, WbSetting};
use edp_analyze::{analyze, Analysis, AnalyzeError, NormalizeParams};
use edp_core::{ClampedField, ImageBuf, Recipe, ThemeRef};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub enum RuleStatus {
    /// Điều kiện đúng và hành động đã áp.
    Applied,
    /// Điều kiện sai.
    NotMatched,
    /// Quy tắc không đánh giá hoặc không áp được (lý do bằng tiếng Việt): số liệu chưa có, đường dẫn vắng mặt, kết quả không hữu hạn.
    Skipped(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuleOutcome {
    pub id: String,
    pub status: RuleStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThemeResult {
    pub recipe: Recipe,
    pub analysis: Analysis,
    pub rules: Vec<RuleOutcome>,
    pub clamped: Vec<ClampedField>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ThemeError {
    Analyze(AnalyzeError),
    /// Lỗi nội bộ (Recipe sinh ra không hợp lệ sau khi kẹp): không xảy ra với chủ đề đã qua `Theme::from_json`.
    Internal(String),
}

impl std::fmt::Display for ThemeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThemeError::Analyze(e) => write!(f, "lỗi phân tích ảnh: {e:?}"),
            ThemeError::Internal(s) => write!(f, "lỗi nội bộ: {s}"),
        }
    }
}

impl std::error::Error for ThemeError {}

fn metric_value(a: &Analysis, m: Metric) -> Option<f64> {
    Some(match m {
        Metric::MeanLuma => a.mean_luma,
        Metric::LumaP05 => a.luma_p05,
        Metric::LumaP95 => a.luma_p95,
        Metric::ClippedHighlights => a.clipped_highlights,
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

fn compare(a: &Analysis, m: &Cmp) -> bool {
    let v = metric_value(a, m.metric).expect("số liệu có mặt đã kiểm trước");
    match m.op {
        Op::Gt => v > m.value,
        Op::Ge => v >= m.value,
        Op::Lt => v < m.value,
        Op::Le => v <= m.value,
        Op::Eq => v == m.value,
    }
}

fn eval(a: &Analysis, c: &Cond) -> bool {
    match c {
        Cond::Cmp(m) => compare(a, m),
        Cond::All(x) => x.all.iter().all(|c| eval(a, c)),
        Cond::Any(x) => x.any.iter().any(|c| eval(a, c)),
    }
}

/// Con trỏ tới trường số theo đường dẫn chấm; `None` nếu vắng mặt hoặc không phải số.
fn slot<'a>(v: &'a mut Value, path: &str) -> Option<&'a mut Value> {
    let mut cur = v;
    for key in path.split('.') {
        cur = cur.get_mut(key)?;
    }
    cur.is_number().then_some(cur)
}

/// Áp một hành động; trả lý do nếu bỏ qua.
fn act(recipe: &mut Value, action: &Action) -> Result<(), String> {
    let path = action.path();
    let cur = slot(recipe, path).ok_or_else(|| format!("đường dẫn {path} vắng mặt trong Recipe (ví dụ chưa có lut)"))?;
    let x = cur.as_f64().ok_or_else(|| format!("{path} không phải số"))?;
    let y = match action {
        Action::Set { value, .. } => *value,
        Action::Add { value, .. } => x + value,
        Action::Scale { factor, .. } => x * factor,
        Action::Clamp { min, max, .. } => x.clamp(*min, *max),
    };
    let n = serde_json::Number::from_f64(y).ok_or_else(|| format!("kết quả của {path} không hữu hạn"))?;
    *cur = Value::Number(n);
    Ok(())
}

/// Áp chủ đề lên số liệu ảnh đã có (hàm thuần, tất định). `analysis.exposure_ev` + `normalize.exposure_offset` thành `base.exposure`.
pub fn apply_theme(theme: &Theme, analysis: &Analysis) -> Result<ThemeResult, ThemeError> {
    let mut recipe = theme.base_recipe.clone();
    recipe.base.exposure = analysis.exposure_ev + theme.normalize.exposure_offset;
    let mut notes = Vec::new();
    if theme.normalize.wb == WbSetting::Auto {
        notes.push("normalize.wb = auto: chưa có ước lượng cân bằng trắng tự động, dùng as_shot".to_string());
    }
    let mut value = serde_json::to_value(&recipe).map_err(|e| ThemeError::Internal(e.to_string()))?;
    let mut outcomes = Vec::with_capacity(theme.rules.len());
    for rule in &theme.rules {
        let status = if let Some(m) = unavailable(&rule.when) {
            RuleStatus::Skipped(format!("số liệu {} chưa có", m.name()))
        } else if !eval(analysis, &rule.when) {
            RuleStatus::NotMatched
        } else {
            match act(&mut value, &rule.then) {
                Ok(()) => RuleStatus::Applied,
                Err(why) => RuleStatus::Skipped(why),
            }
        };
        outcomes.push(RuleOutcome { id: rule.id.clone(), status });
    }
    let mut recipe: Recipe = serde_json::from_value(value).map_err(|e| ThemeError::Internal(e.to_string()))?;
    let clamped = recipe.clamp_to_ranges();
    recipe.theme = Some(ThemeRef { id: theme.id.clone(), version: theme.version });
    recipe.validate().map_err(ThemeError::Internal)?;
    Ok(ThemeResult { recipe, analysis: *analysis, rules: outcomes, clamped, notes })
}

/// Chuỗi đầy đủ: phân tích ảnh (`mid_gray_luma` của chủ đề, các tham số còn lại mặc định GĐ2a) rồi áp chủ đề.
pub fn auto_edit(img: &ImageBuf, theme: &Theme) -> Result<ThemeResult, ThemeError> {
    let params = NormalizeParams { mid_gray_luma: theme.normalize.targets.mid_gray_luma, ..NormalizeParams::default() };
    let analysis = analyze(img, &params).map_err(ThemeError::Analyze)?;
    apply_theme(theme, &analysis)
}
````

- [ ] **Bước 6: Tạo `crates/edp-theme/src/builtin.rs`:**

**Tạo `crates/edp-theme/src/builtin.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Năm chủ đề có sẵn (FR-009), nhúng từ `themes/<id>/theme.json` ở gốc dự án (nguồn chính của chủ đề từ GĐ2b).
use crate::model::Theme;

const SOURCES: [(&str, &str); 5] = [
    ("studio-pro", include_str!("../../../themes/studio-pro/theme.json")),
    ("dreamy-muse", include_str!("../../../themes/dreamy-muse/theme.json")),
    ("neutral-muse", include_str!("../../../themes/neutral-muse/theme.json")),
    ("elegant", include_str!("../../../themes/elegant/theme.json")),
    ("warm-film", include_str!("../../../themes/warm-film/theme.json")),
];

/// Đọc năm chủ đề có sẵn theo thứ tự `studio-pro`, `dreamy-muse`, `neutral-muse`, `elegant`, `warm-film`; `id` trong tệp phải khớp tên thư mục.
pub fn builtin_themes() -> Result<Vec<Theme>, String> {
    SOURCES
        .iter()
        .map(|(dir, json)| {
            let t = Theme::from_json(json).map_err(|e| format!("themes/{dir}/theme.json: {e}"))?;
            if t.id != *dir {
                return Err(format!("themes/{dir}/theme.json: id {:?} khác tên thư mục", t.id));
            }
            Ok(t)
        })
        .collect()
}
````

- [ ] **Bước 7: Tạo `crates/edp-theme/src/tests.rs`:**

**Tạo `crates/edp-theme/src/tests.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
use super::*;
use edp_analyze::{Analysis, EvLimit};
use edp_core::ImageBuf;

fn analysis() -> Analysis {
    Analysis {
        exposure_ev: 1.0,
        ev_to_mid_gray: 1.0,
        ev_highlight_cap: f64::INFINITY,
        limited_by: EvLimit::None,
        mean_luma: 0.30,
        luma_p05: 0.02,
        luma_p95: 0.8,
        clipped_highlights: 0.04,
        clipped_shadows: 0.01,
        mean_saturation: 0.05,
        mean_hue_warmth: 0.7,
    }
}

fn theme_json(base: &str, normalize: &str, rules: &str) -> String {
    format!(r#"{{"id":"t","version":3,"name":{{"en":"T","vi":"T"}},"base_recipe":{base},"normalize":{normalize},"rules":{rules}}}"#)
}

fn theme_with(base: &str, normalize: &str, rules: &str) -> Theme {
    Theme::from_json(&theme_json(base, normalize, rules)).unwrap_or_else(|e| panic!("{e}"))
}

fn theme(rules: &str) -> Theme {
    theme_with(r#"{"tone":{"contrast":10,"highlights":-5}}"#, "{}", rules)
}

fn run(rules: &str) -> ThemeResult {
    apply_theme(&theme(rules), &analysis()).unwrap()
}

fn rule(id: &str, when: &str, then: &str) -> String {
    format!(r#"{{"id":"{id}","when":{when},"then":{then}}}"#)
}

fn cmp(metric: &str, op: &str, value: f64) -> String {
    format!(r#"{{"metric":"{metric}","op":"{op}","value":{value}}}"#)
}

fn status(r: &ThemeResult, id: &str) -> RuleStatus {
    r.rules.iter().find(|o| o.id == id).unwrap_or_else(|| panic!("không có quy tắc {id}")).status.clone()
}

/// Ảnh tổng hợp xác định (có cả vùng tối, vùng sáng và màu).
fn pattern_image(w: u32, h: u32) -> ImageBuf {
    let mut data = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let t = (x + y) as f32 / (w + h) as f32;
            data.extend_from_slice(&[0.02 + 0.5 * t, 0.015 + 0.3 * t * t, 0.01 + 0.2 * (1.0 - t)]);
        }
    }
    ImageBuf::new(w, h, data).unwrap()
}

#[test]
fn builtin_themes_load_in_order() {
    let t = builtin_themes().unwrap();
    let ids: Vec<&str> = t.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["studio-pro", "dreamy-muse", "neutral-muse", "elegant", "warm-film"]);
    assert!(t.iter().all(|x| x.version == 1 && !x.name.vi.is_empty() && !x.name.en.is_empty() && !x.rules.is_empty()));
    assert_eq!(t[1].name.vi, "Thơ mộng");
}

#[test]
fn rule_paths_include_lut_intensity_and_exclude_base_and_version() {
    let p = crate::model::rule_paths();
    assert!(p.contains("lut.intensity") && p.contains("tone.highlights") && p.contains("color.hsl.orange.sat") && p.contains("color.grade.highlights.sat") && p.contains("detail.denoise.luma"));
    assert!(!p.contains("base.exposure") && !p.contains("base.wb.kelvin") && !p.contains("version"));
}

#[test]
fn invalid_themes_are_rejected_with_a_reason() {
    let ok_rule = rule("r", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.shadows","value":5}}"#);
    let cases: Vec<(String, &str)> = vec![
        (theme_json("{}", "{}", "[]").replace(r#""version":3"#, r#""version":3,"extra":1"#), "unknown field"),
        (theme_json("{}", "{}", "[]").replace(r#""version":3"#, r#""version":0"#), "version"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("brightness", ">", 0.1), r#"{"add":{"path":"tone.shadows","value":5}}"#))), "brightness"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", "=", 0.1), r#"{"add":{"path":"tone.shadows","value":5}}"#))), "="),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.contrst","value":5}}"#))), "tone.contrst"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"base.exposure","value":1}}"#))), "base.exposure"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"version","value":1}}"#))), "version"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", ">", 0.1), r#"{"clamp":{"path":"tone.shadows","min":5,"max":1}}"#))), "min"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.shadows","value":5,"extra":1}}"#))), "unknown field"),
        (theme_json("{}", "{}", &format!("[{},{}]", ok_rule, ok_rule)), "trùng"),
        (theme_json("{}", "{}", &format!("[{}]", rule("r", r#"{"all":[]}"#, r#"{"add":{"path":"tone.shadows","value":5}}"#))), "all rỗng"),
        (theme_json(r#"{"tone":{"contrst":5}}"#, "{}", "[]"), "tone.contrst"),
        (theme_json(r#"{"base":{"exposure":1}}"#, "{}", "[]"), "base.exposure"),
        (theme_json(r#"{"theme":{"id":"x","version":1}}"#, "{}", "[]"), "theme"),
        (theme_json(r#"{"tone":{"contrast":500}}"#, "{}", "[]"), "base_recipe"),
        (theme_json("{}", r#"{"exposure":"manual"}"#, "[]"), "manual"),
        (theme_json("{}", r#"{"exposure_offset":9}"#, "[]"), "exposure_offset"),
        (theme_json("{}", r#"{"targets":{"mid_gray_luma":0}}"#, "[]"), "mid_gray_luma"),
        (theme_json("{}", r#"{"wb":"manual"}"#, "[]"), "manual"),
    ];
    for (json, expect) in cases {
        let e = Theme::from_json(&json).expect_err(&format!("phải bị từ chối: {json}"));
        assert!(e.contains(expect), "lỗi {e:?} thiếu {expect:?} cho {json}");
    }
}

#[test]
fn set_add_scale_clamp_change_the_recipe() {
    let r = run(&format!(
        "[{},{},{},{}]",
        rule("a", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"tone.contrast","value":33}}"#),
        rule("b", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.highlights","value":-15}}"#),
        rule("c", &cmp("mean_luma", ">", 0.1), r#"{"scale":{"path":"detail.sharpen.radius","factor":2.0}}"#),
        rule("d", &cmp("mean_luma", ">", 0.1), r#"{"clamp":{"path":"tone.highlights","min":-12,"max":5}}"#),
    ));
    assert_eq!(r.recipe.tone.contrast, 33.0);
    assert_eq!(r.recipe.detail.sharpen.radius, 2.0);
    assert_eq!(r.recipe.tone.highlights, -12.0, "-5 cộng -15 là -20 rồi kẹp vào [-12, 5]");
    assert!(r.rules.iter().all(|o| o.status == RuleStatus::Applied));
}

#[test]
fn rules_run_in_order_and_later_rules_see_earlier_changes() {
    let r = run(&format!(
        "[{},{}]",
        rule("a", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"tone.contrast","value":50}}"#),
        rule("b", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.contrast","value":10}}"#),
    ));
    assert_eq!(r.recipe.tone.contrast, 60.0);
    // đảo thứ tự cho kết quả khác: set sau add
    let r2 = run(&format!(
        "[{},{}]",
        rule("b", &cmp("mean_luma", ">", 0.1), r#"{"add":{"path":"tone.contrast","value":10}}"#),
        rule("a", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"tone.contrast","value":50}}"#),
    ));
    assert_eq!(r2.recipe.tone.contrast, 50.0);
}

#[test]
fn comparison_operators_and_all_any() {
    let a = analysis(); // mean_luma 0,30; clipped_highlights 0,04; mean_hue_warmth 0,7
    let _ = a;
    let add = r#"{"add":{"path":"tone.shadows","value":1}}"#;
    let cases: Vec<(String, bool)> = vec![
        (cmp("mean_luma", ">", 0.30), false),
        (cmp("mean_luma", ">=", 0.30), true),
        (cmp("mean_luma", "<", 0.30), false),
        (cmp("mean_luma", "<=", 0.30), true),
        (cmp("clipped_highlights", "==", 0.04), true),
        (cmp("clipped_highlights", "==", 0.05), false),
        (format!(r#"{{"all":[{},{}]}}"#, cmp("mean_luma", ">", 0.2), cmp("mean_hue_warmth", ">", 0.6)), true),
        (format!(r#"{{"all":[{},{}]}}"#, cmp("mean_luma", ">", 0.2), cmp("mean_hue_warmth", ">", 0.8)), false),
        (format!(r#"{{"any":[{},{}]}}"#, cmp("mean_luma", ">", 0.9), cmp("mean_hue_warmth", ">", 0.6)), true),
        (format!(r#"{{"any":[{},{}]}}"#, cmp("mean_luma", ">", 0.9), cmp("mean_hue_warmth", ">", 0.8)), false),
        (format!(r#"{{"all":[{},{{"any":[{},{}]}}]}}"#, cmp("mean_luma", ">", 0.2), cmp("clipped_shadows", ">", 0.5), cmp("mean_saturation", "<", 0.06)), true),
    ];
    for (when, want) in cases {
        let r = run(&format!("[{}]", rule("x", &when, add)));
        let got = status(&r, "x");
        assert_eq!(got == RuleStatus::Applied, want, "{when}: {got:?}");
        assert!(got == RuleStatus::Applied || got == RuleStatus::NotMatched, "{when}: {got:?}");
    }
}

#[test]
fn rules_using_unavailable_metrics_are_skipped_and_recorded() {
    let add = r#"{"add":{"path":"color.hsl.orange.sat","value":-50}}"#;
    let r = run(&format!(
        "[{},{},{}]",
        rule("skin", &cmp("skin_fraction", ">", 0.05), add),
        rule("hue", &cmp("dominant_hue", ">", 10.0), add),
        rule("mixed", &format!(r#"{{"all":[{},{}]}}"#, cmp("mean_luma", ">", 0.1), cmp("skin_fraction", ">", 0.0)), add),
    ));
    assert_eq!(status(&r, "skin"), RuleStatus::Skipped("số liệu skin_fraction chưa có".into()));
    assert_eq!(status(&r, "hue"), RuleStatus::Skipped("số liệu dominant_hue chưa có".into()));
    assert_eq!(status(&r, "mixed"), RuleStatus::Skipped("số liệu skin_fraction chưa có".into()));
    assert_eq!(r.recipe.color.hsl.orange.sat, 0.0, "quy tắc bị bỏ qua không đổi Recipe");
}

#[test]
fn missing_lut_path_is_skipped_and_present_lut_is_scaled() {
    let scale = r#"{"scale":{"path":"lut.intensity","factor":0.6}}"#;
    let r = run(&format!("[{}]", rule("l", &cmp("mean_luma", ">", 0.1), scale)));
    match status(&r, "l") {
        RuleStatus::Skipped(why) => assert!(why.contains("lut.intensity"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(r.recipe.lut.is_none());
    let t = theme_with(r#"{"lut":{"id":"film.cube","intensity":70}}"#, "{}", &format!("[{}]", rule("l", &cmp("mean_luma", ">", 0.1), scale)));
    let r2 = apply_theme(&t, &analysis()).unwrap();
    assert_eq!(status(&r2, "l"), RuleStatus::Applied);
    assert!((r2.recipe.lut.unwrap().intensity - 42.0).abs() < 1e-12);
}

#[test]
fn non_finite_results_are_skipped() {
    let r = run(&format!("[{}]", rule("big", &cmp("mean_luma", ">", 0.1), r#"{"scale":{"path":"tone.contrast","factor":1e308}}"#)));
    // 10 × 1e308 tràn thành vô cực: bỏ qua, Recipe giữ nguyên
    assert!(matches!(status(&r, "big"), RuleStatus::Skipped(_)));
    assert_eq!(r.recipe.tone.contrast, 10.0);
}

#[test]
fn final_clamp_is_reported_and_recipe_validates() {
    let r = run(&format!("[{}]", rule("hi", &cmp("mean_luma", ">", 0.1), r#"{"set":{"path":"tone.contrast","value":150}}"#)));
    assert_eq!(r.recipe.tone.contrast, 100.0);
    assert_eq!(r.clamped, vec![ClampedField { path: "tone.contrast".into(), before: 150.0, after: 100.0 }]);
    assert!(r.recipe.validate().is_ok());
    assert!(run("[]").clamped.is_empty());
}

use edp_core::ClampedField;

#[test]
fn exposure_offset_theme_ref_and_wb_note() {
    let t = theme_with(r#"{}"#, r#"{"exposure_offset":0.3,"wb":"auto"}"#, "[]");
    let r = apply_theme(&t, &analysis()).unwrap();
    assert!((r.recipe.base.exposure - 1.3).abs() < 1e-12);
    assert_eq!(r.recipe.base.wb.mode, edp_core::recipe::WbMode::AsShot);
    assert_eq!(r.recipe.theme, Some(edp_core::ThemeRef { id: "t".into(), version: 3 }));
    assert_eq!(r.notes.len(), 1);
    let t2 = theme_with(r#"{}"#, r#"{"wb":"as_shot"}"#, "[]");
    assert!(apply_theme(&t2, &analysis()).unwrap().notes.is_empty());
    // exposure_offset đẩy base.exposure ra ngoài [-5, 5] thì bị kẹp
    let t3 = theme_with(r#"{}"#, r#"{"exposure_offset":4.5}"#, "[]");
    let mut a = analysis();
    a.exposure_ev = 3.0;
    let r3 = apply_theme(&t3, &a).unwrap();
    assert_eq!(r3.recipe.base.exposure, 5.0);
    assert_eq!(r3.clamped.len(), 1);
    assert_eq!(r3.clamped[0].path, "base.exposure");
}

#[test]
fn auto_edit_is_deterministic_and_uses_the_theme_mid_gray_target() {
    let img = pattern_image(48, 32);
    let t = theme("[]");
    let a = auto_edit(&img, &t).unwrap();
    let b = auto_edit(&img, &t).unwrap();
    assert_eq!(a, b);
    // mục tiêu xám giữa 0,36 thay vì 0,18: cần thêm đúng 1 EV so với mục tiêu 0,18 (khi không bị chặn bởi chống cháy)
    let flat = ImageBuf::new(16, 16, vec![0.09; 16 * 16 * 3]).unwrap();
    let low = auto_edit(&flat, &theme_with("{}", r#"{"targets":{"mid_gray_luma":0.18}}"#, "[]")).unwrap();
    let high = auto_edit(&flat, &theme_with("{}", r#"{"targets":{"mid_gray_luma":0.36}}"#, "[]")).unwrap();
    assert!((high.recipe.base.exposure - low.recipe.base.exposure - 1.0).abs() < 0.0125, "{} và {}", high.recipe.base.exposure, low.recipe.base.exposure);
}

#[test]
fn every_builtin_theme_gives_a_valid_recipe_and_skips_the_skin_rules() {
    let img = pattern_image(64, 48);
    for t in builtin_themes().unwrap() {
        let r = auto_edit(&img, &t).unwrap();
        assert!(r.recipe.validate().is_ok(), "{}", t.id);
        assert_eq!(r.recipe.theme, Some(edp_core::ThemeRef { id: t.id.clone(), version: t.version }));
        assert_eq!(r.rules.len(), t.rules.len());
        assert!((-5.0..=5.0).contains(&r.recipe.base.exposure));
        let skin = r.rules.iter().find(|o| o.id == "protect-skin");
        if let Some(o) = skin {
            assert_eq!(o.status, RuleStatus::Skipped("số liệu skin_fraction chưa có".into()), "{}", t.id);
        }
        assert_eq!(r.notes.len(), 1, "{}: normalize.wb là auto nên có ghi chú", t.id);
    }
}
````

- [ ] **Bước 8: Tạo 5 tệp chủ đề** (nguyên văn các khối JSON của `docs/specs/themes.md`, riêng `studio-pro` đổi ngưỡng `mean_saturation` từ 0,08 xuống 0,02; ghi bằng Write, kết thúc bằng đúng một ký tự xuống dòng, không thêm dòng trống):

**Tạo `themes/studio-pro/theme.json`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````json
{
  "id": "studio-pro",
  "version": 1,
  "name": { "en": "Studio Professional", "vi": "Chuyên nghiệp studio" },
  "base_recipe": {
    "version": 1,
    "tone": { "contrast": 8, "highlights": -12, "shadows": 12, "whites": 8, "blacks": -4 },
    "color": { "vibrance": 4, "saturation": 0 },
    "detail": { "sharpen": { "amount": 60, "radius": 1.0, "masking": 20 }, "clarity": 8, "denoise": { "luma": 10, "chroma": 20 } }
  },
  "normalize": { "exposure": "auto", "exposure_offset": 0.1, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "protect-highlights", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.02 }, "then": { "add": { "path": "tone.highlights", "value": -15 } } },
    { "id": "low-saturation-no-boost", "when": { "metric": "mean_saturation", "op": "<", "value": 0.02 }, "then": { "set": { "path": "color.vibrance", "value": 0 } } }
  ]
}
````

**Tạo `themes/dreamy-muse/theme.json`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````json
{
  "id": "dreamy-muse",
  "version": 1,
  "name": { "en": "Dreamy Muse", "vi": "Thơ mộng" },
  "base_recipe": {
    "version": 1,
    "tone": { "contrast": -8, "highlights": -10, "shadows": 20, "whites": 5, "blacks": 12 },
    "color": {
      "vibrance": 10,
      "saturation": -8,
      "hsl": {
        "orange": { "sat": -8, "lum": 8 },
        "yellow": { "hue": -5, "sat": -10, "lum": 4 },
        "green": { "hue": 10, "sat": -18, "lum": 6 },
        "aqua": { "sat": -10 },
        "blue": { "sat": -12, "lum": 4 },
        "magenta": { "sat": 6 }
      },
      "grade": {
        "shadows": { "hue": 340, "sat": 8 },
        "midtones": { "hue": 30, "sat": 4 },
        "highlights": { "hue": 50, "sat": 8 },
        "blending": 60,
        "balance": 10
      }
    },
    "detail": { "sharpen": { "amount": 25, "radius": 1.2, "masking": 40 }, "clarity": -10, "denoise": { "luma": 20, "chroma": 25 } }
  },
  "normalize": { "exposure": "auto", "exposure_offset": 0.3, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "dont-lift-blacks-on-bright", "when": { "metric": "mean_luma", "op": ">", "value": 0.55 }, "then": { "set": { "path": "tone.blacks", "value": 4 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -12, "max": 6 } } },
    { "id": "protect-highlights", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.03 }, "then": { "add": { "path": "tone.whites", "value": -10 } } }
  ]
}
````

**Tạo `themes/neutral-muse/theme.json`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````json
{
  "id": "neutral-muse",
  "version": 1,
  "name": { "en": "Neutral Muse", "vi": "Thơ neutral" },
  "base_recipe": {
    "version": 1,
    "tone": { "contrast": 6, "highlights": -10, "shadows": 12, "whites": 6, "blacks": 0 },
    "color": {
      "vibrance": 8,
      "saturation": -4,
      "hsl": {
        "orange": { "sat": -6, "lum": 5 },
        "green": { "sat": -12, "lum": 3 },
        "blue": { "sat": -8 }
      },
      "grade": {
        "shadows": { "hue": 220, "sat": 3 },
        "highlights": { "hue": 50, "sat": 4 },
        "blending": 50,
        "balance": 0
      }
    },
    "detail": { "sharpen": { "amount": 55, "radius": 0.9, "masking": 30 }, "clarity": 8, "denoise": { "luma": 15, "chroma": 25 } }
  },
  "normalize": { "exposure": "auto", "exposure_offset": 0.2, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -10, "max": 5 } } },
    { "id": "already-warm", "when": { "metric": "mean_hue_warmth", "op": ">", "value": 0.6 }, "then": { "set": { "path": "color.grade.highlights.sat", "value": 0 } } }
  ]
}
````

**Tạo `themes/elegant/theme.json`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````json
{
  "id": "elegant",
  "version": 1,
  "name": { "en": "Elegant", "vi": "Thanh lịch" },
  "base_recipe": {
    "version": 1,
    "tone": {
      "contrast": 22,
      "highlights": -20,
      "shadows": -5,
      "whites": 0,
      "blacks": -12,
      "curve": { "points": [[0, 0], [0.25, 0.21], [0.5, 0.5], [0.75, 0.79], [1, 1]] }
    },
    "color": {
      "vibrance": 5,
      "saturation": -10,
      "hsl": {
        "red": { "sat": 5, "lum": -5 },
        "orange": { "sat": -5 },
        "green": { "sat": -25, "lum": -10 },
        "aqua": { "sat": -15, "lum": -8 },
        "blue": { "sat": -15, "lum": -15 }
      },
      "grade": {
        "shadows": { "hue": 215, "sat": 10 },
        "highlights": { "hue": 45, "sat": 6 },
        "blending": 50,
        "balance": -10
      }
    },
    "detail": { "sharpen": { "amount": 50, "radius": 1.0, "masking": 30 }, "clarity": 12, "denoise": { "luma": 15, "chroma": 25 } }
  },
  "normalize": { "exposure": "auto", "exposure_offset": -0.1, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "recover-crushed-shadows", "when": { "metric": "clipped_shadows", "op": ">", "value": 0.05 }, "then": { "add": { "path": "tone.blacks", "value": 8 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -15, "max": 5 } } }
  ]
}
````

**Tạo `themes/warm-film/theme.json`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````json
{
  "id": "warm-film",
  "version": 1,
  "name": { "en": "Warm Film", "vi": "Phim ấm" },
  "base_recipe": {
    "version": 1,
    "tone": {
      "contrast": 10,
      "highlights": -12,
      "shadows": 8,
      "whites": 0,
      "blacks": 8,
      "curve": { "points": [[0, 0.03], [0.5, 0.5], [1, 0.97]] }
    },
    "color": {
      "vibrance": 0,
      "saturation": -5,
      "hsl": {
        "red": { "hue": -3, "sat": 4 },
        "orange": { "hue": -4, "sat": -4, "lum": 3 },
        "yellow": { "hue": -8, "sat": -6 },
        "green": { "hue": -12, "sat": -18, "lum": -4 },
        "aqua": { "hue": -10, "sat": -12 },
        "blue": { "hue": -5, "sat": -10, "lum": -6 }
      },
      "grade": {
        "shadows": { "hue": 200, "sat": 10 },
        "midtones": { "hue": 35, "sat": 4 },
        "highlights": { "hue": 42, "sat": 12 },
        "blending": 55,
        "balance": 5
      }
    },
    "detail": { "sharpen": { "amount": 35, "radius": 1.1, "masking": 30 }, "clarity": -4, "denoise": { "luma": 10, "chroma": 20 } }
  },
  "normalize": { "exposure": "auto", "exposure_offset": 0.0, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "already-warm", "when": { "metric": "mean_hue_warmth", "op": ">", "value": 0.6 }, "then": { "scale": { "path": "color.grade.highlights.sat", "factor": 0.6 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -10, "max": 6 } } }
  ]
}
````

- [ ] **Bước 9: Build và test.** `cargo build -p edp-theme -j 2` (kỳ vọng `Finished`, không `warning`); `cargo test -p edp-theme -j 2 -- --test-threads=1`. Kỳ vọng `test result: ok. 13 passed; 0 failed`. Rồi `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`). Ghi đầu ra.

- [ ] **Bước 10: Báo cáo** (như Task 1 Bước 4).


---

### Task 4: `theme_review`, kiểm độc lập và chạy 5 chủ đề × 6 ảnh

**Giao diện:** Consumes: Task 1 đến 3. Produces: ví dụ `theme_review <thư mục đích> <thư mục .f32> [--names ...] [--long-edge N]`; script `tools/themes/check_recipes.py <thư mục đầu ra> <recipe.schema.json> <thư mục themes>`; thư mục `target\review\g2b` (mỗi ảnh: `baseline.png`, `<id chủ đề>.png`, `<id chủ đề>.recipe.json`; `contact_<tên>.png`, `report.json`).

- [ ] **Bước 1: Sửa `crates/edp-engine/Cargo.toml`:**

**Sửa `crates/edp-engine/Cargo.toml`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````toml
png = { workspace = true }
edp-analyze = { path = "../edp-analyze" }
edp-export = { path = "../edp-export" }

````

`new_string`:

````toml
png = { workspace = true }
edp-analyze = { path = "../edp-analyze" }
edp-export = { path = "../edp-export" }
edp-theme = { path = "../edp-theme" }

````

- [ ] **Bước 2: Tạo `crates/edp-engine/examples/theme_review.rs`:**

**Tạo `crates/edp-engine/examples/theme_review.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Công cụ duyệt chủ đề (spec GĐ2b mục 3.8): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → `auto_edit` cho từng chủ đề trên ẢNH ĐẦY ĐỦ → thu nhỏ trong không gian tuyến tính
//! (`edp_export::resize_linear`) → render GPU (đích sRGB) → PNG 8-bit. Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example theme_review -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> [--names nef,arw,cr2,cr3,r6,white] [--long-edge 1280]
//! Với mỗi ảnh `<tên>` ghi vào `<thư mục đích>/<tên>/`: `baseline.png` (chỉ chuẩn hóa phơi sáng của GĐ2a, Recipe trung tính), `<id chủ đề>.png`, `<id chủ đề>.recipe.json`,
//! và bảng ghép `contact_<tên>.png` (lưới 3 cột × 2 hàng, mỗi ô cạnh dài bằng nửa `--long-edge`; thứ tự: baseline, studio-pro, dreamy-muse / neutral-muse, elegant, warm-film).
//! `<thư mục đích>/report.json`: EV, số liệu ảnh, quy tắc nào chạy hay bị bỏ, trường bị kẹp, ghi chú từng chủ đề.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_theme::{auto_edit, builtin_themes, RuleStatus};
use serde_json::json;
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

/// Ghép các ảnh (đã mã hóa sRGB) vào lưới 3 cột × 2 hàng; mỗi ô là hình vuông `cell`, ảnh đặt giữa ô, nền xám đậm.
fn sheet(tiles: &[ImageBuf], cell: u32) -> ImageBuf {
    let (cols, rows) = (3u32, 2u32);
    let mut out = ImageBuf::zeros(cols * cell, rows * cell);
    for y in 0..out.height {
        for x in 0..out.width {
            out.set_pixel(x, y, [0.12, 0.12, 0.12]);
        }
    }
    for (i, t) in tiles.iter().enumerate() {
        let (ox, oy) = ((i as u32 % cols) * cell + (cell - t.width) / 2, (i as u32 / cols) * cell + (cell - t.height) / 2);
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
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6", "white"].iter().map(|s| s.to_string()).collect();
    let mut long_edge = 1280u32;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = args.next().expect("thiếu danh sách tên").split(',').map(|s| s.to_string()).collect(),
            "--long-edge" => long_edge = args.next().expect("thiếu số").parse().expect("--long-edge phải là số"),
            other => panic!("tham số lạ: {other}"),
        }
    }
    let themes = builtin_themes().expect("đọc 5 chủ đề có sẵn");
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let mut report = serde_json::Map::new();
    for name in &names {
        let dst = out.join(name);
        std::fs::create_dir_all(&dst).unwrap();
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let long = img.width.max(img.height);
        let t = Instant::now();
        let base_ev = analyze(&img, &NormalizeParams::default()).expect("analyze").exposure_ev;
        let big = long_edge.min(long);
        let half = (long_edge / 2).min(long);
        let (big_img, half_img) = (resize_linear(&img, big).expect("resize"), resize_linear(&img, half).expect("resize"));
        let results: Vec<_> = themes.iter().map(|th| (th, auto_edit(&img, th).unwrap_or_else(|e| panic!("{name}/{}: {e}", th.id)))).collect();
        let (iw, ih) = (img.width, img.height);
        drop(img);
        let baseline = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{base_ev}}}}}"#)).unwrap();
        let mut tiles = vec![render(&mut r, &baseline, &half_img, half as f64 / long as f64)];
        std::fs::write(dst.join("baseline.png"), png(&render(&mut r, &baseline, &big_img, big as f64 / long as f64))).unwrap();
        let mut per_theme = serde_json::Map::new();
        for (th, res) in &results {
            std::fs::write(dst.join(format!("{}.recipe.json", th.id)), serde_json::to_string_pretty(&res.recipe).unwrap()).unwrap();
            std::fs::write(dst.join(format!("{}.png", th.id)), png(&render(&mut r, &res.recipe, &big_img, big as f64 / long as f64))).unwrap();
            tiles.push(render(&mut r, &res.recipe, &half_img, half as f64 / long as f64));
            let a = &res.analysis;
            per_theme.insert(
                th.id.clone(),
                json!({
                    "exposure": res.recipe.base.exposure,
                    "rules": res.rules.iter().map(|o| json!({"id": o.id, "status": status_json(&o.status)})).collect::<Vec<_>>(),
                    "clamped": res.clamped.iter().map(|c| json!({"path": c.path, "before": c.before, "after": c.after})).collect::<Vec<_>>(),
                    "notes": res.notes,
                    "analysis": {"exposure_ev": a.exposure_ev, "limited_by": format!("{:?}", a.limited_by), "mean_luma": a.mean_luma, "luma_p05": a.luma_p05, "luma_p95": a.luma_p95,
                                 "clipped_highlights": a.clipped_highlights, "clipped_shadows": a.clipped_shadows, "mean_saturation": a.mean_saturation, "mean_hue_warmth": a.mean_hue_warmth},
                }),
            );
        }
        std::fs::write(out.join(format!("contact_{name}.png")), png(&sheet(&tiles, half))).unwrap();
        println!("{name}: nguồn {iw}x{ih} → {}x{} (bảng ghép ô {half}); EV chuẩn hóa {base_ev:+.4}; {:.1} s", big_img.width, big_img.height, t.elapsed().as_secs_f64());
        for (th, res) in &results {
            let applied: Vec<&str> = res.rules.iter().filter(|o| o.status == RuleStatus::Applied).map(|o| o.id.as_str()).collect();
            let skipped = res.rules.iter().filter(|o| matches!(o.status, RuleStatus::Skipped(_))).count();
            println!("  {}: EV {:+.3}; quy tắc đã áp {:?}; bỏ qua {skipped}; trường bị kẹp {}", th.id, res.recipe.base.exposure, applied, res.clamped.len());
        }
        report.insert(name.clone(), json!({"width": iw, "height": ih, "baseline_ev": base_ev, "sheet_order": ["baseline", "studio-pro", "dreamy-muse", "neutral-muse", "elegant", "warm-film"], "themes": per_theme}));
    }
    std::fs::write(out.join("report.json"), serde_json::to_string_pretty(&serde_json::Value::Object(report)).unwrap()).unwrap();
    println!("đã ghi {}", out.join("report.json").display());
}
````

- [ ] **Bước 3: Tạo `tools/themes/check_recipes.py`:**

**Tạo `tools/themes/check_recipes.py`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````python
"""Kiểm độc lập các Recipe do `theme_review` sinh ra (spec GĐ2b mục 3.9 điểm 4).
Dùng: py -3 -X utf8 tools/themes/check_recipes.py <thư mục đầu ra của theme_review> <docs/specs/recipe.schema.json> <thư mục themes>
Với mỗi `<ảnh>/<chủ đề>.recipe.json`:
  - hợp lệ theo JSON Schema (`jsonschema`, Draft 2020-12; `recipe.schema.json` có additionalProperties false nên trường lạ bị từ chối);
  - có `theme` {id, version} khớp `themes/<id>/theme.json`;
  - `base.exposure` = `exposure_ev` của báo cáo + `normalize.exposure_offset` của chủ đề (kẹp [-5, 5]), `base.wb.mode` là as_shot;
  - mọi giá trị số nằm trong khoảng schema (đã được schema kiểm).
Rồi thống kê từ `report.json`: trường bị kẹp theo chủ đề (cảnh báo nếu quá 20% số ảnh), quy tắc đã áp, không khớp, bị bỏ qua theo chủ đề.
Chỉ in số, không đọc ảnh. Thoát 0 nếu không có kiểm tra hỏng."""
import json
import sys
from collections import defaultdict
from pathlib import Path

from jsonschema import Draft202012Validator

FAILS = []


def check(name, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + name + (f"  [{detail}]" if detail else ""))
    if not ok:
        FAILS.append(name)


def main(d, schema_path, themes_dir):
    d, themes_dir = Path(d), Path(themes_dir)
    schema = json.loads(Path(schema_path).read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema)
    report = json.loads((d / "report.json").read_text(encoding="utf-8"))
    themes = {p.parent.name: json.loads(p.read_text(encoding="utf-8")) for p in sorted(themes_dir.glob("*/theme.json"))}
    check(f"đọc được {len(themes)} chủ đề ở {themes_dir}", len(themes) == 5, ", ".join(themes))
    n_recipes = 0
    clamp_images = defaultdict(int)
    rules = defaultdict(lambda: defaultdict(int))
    for image, entry in report.items():
        for tid, th in entry["themes"].items():
            path = d / image / f"{tid}.recipe.json"
            recipe = json.loads(path.read_text(encoding="utf-8"))
            n_recipes += 1
            errs = sorted(validator.iter_errors(recipe), key=lambda e: list(e.path))
            check(f"{image}/{tid}: hợp lệ theo recipe.schema.json", not errs, "; ".join(f"{list(e.path)}: {e.message}" for e in errs[:3]))
            check(f"{image}/{tid}: theme.id và theme.version khớp theme.json", recipe.get("theme") == {"id": tid, "version": themes[tid]["version"]}, str(recipe.get("theme")))
            offset = themes[tid].get("normalize", {}).get("exposure_offset", 0.0)
            want = max(-5.0, min(5.0, th["analysis"]["exposure_ev"] + offset))
            got = recipe.get("base", {}).get("exposure", 0.0)
            check(f"{image}/{tid}: base.exposure = EV chuẩn hóa + exposure_offset", abs(got - want) < 1e-9, f"{got} so với {want}")
            check(f"{image}/{tid}: base.wb.mode là as_shot", recipe.get("base", {}).get("wb", {}).get("mode", "as_shot") == "as_shot")
            if th["clamped"]:
                clamp_images[tid] += 1
            for r in th["rules"]:
                st = r["status"]
                rules[tid][(r["id"], "skipped" if isinstance(st, dict) else st)] += 1
    check(f"{n_recipes} Recipe được kiểm (5 chủ đề × {len(report)} ảnh)", n_recipes == 5 * len(report))
    print("-" * 60)
    print("trường bị kẹp theo chủ đề (số ảnh có ít nhất một trường bị kẹp / số ảnh):")
    for tid in themes:
        frac = clamp_images[tid] / len(report)
        print(f"  {tid}: {clamp_images[tid]} / {len(report)}" + ("  CẢNH BÁO: quá 20%" if frac > 0.2 else ""))
        check(f"{tid}: tỷ lệ ảnh có trường bị kẹp không quá 20%", frac <= 0.2, f"{clamp_images[tid]} / {len(report)}")
    print("quy tắc theo chủ đề (số ảnh: áp / không khớp / bị bỏ qua):")
    for tid in themes:
        ids = sorted({k[0] for k in rules[tid]})
        for rid in ids:
            a, n, s = (rules[tid].get((rid, st), 0) for st in ("applied", "not_matched", "skipped"))
            print(f"  {tid}/{rid}: {a} / {n} / {s}")
    print("-" * 60)
    print(f"kết quả: {len(FAILS)} kiểm tra hỏng")
    return 1 if FAILS else 0


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(*sys.argv[1:]))
````

- [ ] **Bước 4: Build.** `cargo build --release -p edp-engine --examples -j 2` (kỳ vọng `Finished`, không `warning`).

- [ ] **Bước 5: Chạy 5 chủ đề × 6 ảnh.** `cargo run --release -p edp-engine --example theme_review -j 2 -- target\review\g2b target\review\e1` (mất vài phút). Kỳ vọng: 6 khối (`nef`, `arw`, `cr2`, `cr3`, `r6`, `white`), mỗi khối một dòng nguồn `→ 1280x...` và 5 dòng chủ đề, cuối cùng `đã ghi ...\report.json`; EV chuẩn hóa tham chiếu của controller: nef +2.1671, arw +0.9125, cr2 +0.2687, cr3 +0.3462, r6 -0.8202, white +0.0000; mọi dòng chủ đề có `trường bị kẹp 0`; quy tắc đã áp tham chiếu: `studio-pro`: nef và arw `protect-highlights`, cr2 cr3 r6 white `low-saturation-no-boost`; mọi chủ đề trừ `studio-pro` có đúng 1 quy tắc `bỏ qua` mỗi ảnh (luật `protect-skin`). Ghi toàn bộ đầu ra.

- [ ] **Bước 6: Kiểm độc lập.** `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\themes\check_recipes.py target\review\g2b docs\specs\recipe.schema.json themes`. Kỳ vọng: mọi dòng `PASS`, không dòng `FAIL`, cuối cùng `kết quả: 0 kiểm tra hỏng`; 30 Recipe (`30 Recipe được kiểm`); mọi chủ đề `0 / 6` ảnh có trường bị kẹp; bảng quy tắc tham chiếu (áp / không khớp / bị bỏ qua): dreamy-muse/dont-lift-blacks-on-bright 1/5/0, dreamy-muse/protect-highlights 2/4/0, dreamy-muse/protect-skin 0/0/6, elegant/protect-skin 0/0/6, elegant/recover-crushed-shadows 0/6/0, neutral-muse/already-warm 3/3/0, neutral-muse/protect-skin 0/0/6, studio-pro/low-saturation-no-boost 4/2/0, studio-pro/protect-highlights 2/4/0, warm-film/already-warm 3/3/0, warm-film/protect-skin 0/0/6. **Dừng và báo nếu có `FAIL` hoặc `kiểm tra hỏng` khác 0.** Ghi toàn bộ đầu ra.

- [ ] **Bước 7: Kiểm tệp sinh ra (chỉ đếm, không mở ảnh).** `Get-ChildItem target\review\g2b -Recurse -File | Measure-Object` (kỳ vọng 6 ảnh × (1 baseline + 5 PNG + 5 recipe) = 66 tệp, cộng 6 `contact_*.png` và `report.json` = 73 tệp). Ghi kích thước từng `contact_*.png` (`Get-Item ... | Select Name, Length`).

- [ ] **Bước 8: Báo cáo** (như Task 1 Bước 4), kèm toàn bộ đầu ra các lệnh Bước 5 và 6.


---

### Task 5: toàn workspace, wasm và kết quả

**Giao diện:** Consumes: Task 1 đến 4. Produces: `docs/gd2/GD2b-results.md` và `docs/gd2/GD2b.json`. Không đổi mã.

- [ ] **Bước 1: Toàn workspace.** `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test --workspace -j 2 -- --test-threads=1` (có thể mất 15 phút trở lên; chạy nền và đợi bằng kiểm tra tệp log). Kỳ vọng: mọi binary `test result: ok`; tổng **259** test (235 trước đó cộng 4 của `edp-core`, 7 của `edp-analyze` (6 lib và 1 `metrics_reference`), 13 của `edp-theme`); ghi số test từng binary (`edp_core` 23, `edp_analyze` lib 18, `metrics_reference` 1, `edp_theme` 13).
- [ ] **Bước 2: wasm.** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `(Get-Item target\wasm32-unknown-unknown\release\edp_wasm.wasm).Length` (số của controller ở thư mục thử: 1788274; **ghi số thật**; khác 1783628 của (d1b) là bình thường vì `Recipe` đổi).
- [ ] **Bước 3: Viết `docs/gd2/GD2b-results.md`** (tiếng Việt, UTF-8 không BOM, công cụ Write), cùng khung với `docs/gd2/GD2a-results.md` (đọc tệp đó để theo cấu trúc). Nội dung:
  - Đầu: ngày thực thi; spec; plan; máy; số `jsonschema` 4.26.0.
  - **Bảng tiêu chí ra** (spec mục 7), cột `# | Tiêu chí | Kết quả | Bằng chứng`:
    1. test workspace (ba biến môi trường), `edp-theme` build wasm32, kích thước wasm — PASS nếu Bước 1 và 2 như kỳ vọng, cộng Task 1 Bước 3, Task 2 Bước 5, Task 3 Bước 9.
    2. ba số liệu khớp numpy — PASS nếu Task 2 Bước 6 đạt; ghi chênh tối đa thật.
    3. 30 Recipe hợp lệ theo schema, render được, tỷ lệ kẹp, bảng quy tắc — PASS nếu Task 4 Bước 5 và 6 như kỳ vọng; ghi bảng quy tắc và EV từng ảnh.
    4. Chủ dự án duyệt bằng mắt — **PENDING_OWNER** (bảng ghép ở `target\review\g2b\contact_<tên>.png`; hướng dẫn `docs/gd2/GD2b-huong-dan-duyet-theme.md` do controller viết).
    5. Tài liệu — "chờ Task 6".
    Dòng tổng theo kết quả thật (đếm lại).
  - Mục **Kết quả đo**: bảng số liệu ảnh sau chuẩn hóa của 6 ảnh (từ `report.json`: `mean_luma`, `luma_p05`, `luma_p95`, `clipped_highlights`, `clipped_shadows`, `mean_saturation`, `mean_hue_warmth`, EV, giới hạn); bảng quy tắc (Task 4 Bước 6); số test từng binary; kích thước wasm; chênh tối đa so với numpy.
  - Mục **Khai báo giới hạn và điểm lệch**: chép nguyên bảng 8 điểm của plan.
  - Mục **Phát hiện**: (1) ngưỡng `mean_saturation < 0,08` luôn đúng trên 6 ảnh nên đổi `< 0,02`; (2) `Recipe` xuất `null` cho `lut` và `tone.curve` không hợp lệ theo schema: đã sửa; (3) Oklab của xám có chroma khoảng 7e-5 nên `mean_hue_warmth` dùng ngưỡng "không có màu" 1e-3; (4) mọi Recipe sinh ra hợp lệ, không trường nào bị kẹp.
  - Mục **Việc chờ chủ dự án**: duyệt bảng ghép bằng mắt theo `themes.md` mục 4 và nêu chỗ cần chỉnh.
- [ ] **Bước 4: Viết `docs/gd2/GD2b.json`** (UTF-8 không BOM, Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd2/GD2b.json',encoding='utf-8'))"`): khóa `phase` ("GD2b"), `date`, `criteria` (c1 đến c5; c1 đến c3 theo kết quả thật, c4 `"PENDING_OWNER"`, c5 `"PENDING"`), `criteria_notes`, `numbers` (số test từng binary, kích thước wasm, chênh numpy, bảng số liệu 6 ảnh, bảng quy tắc), `deviations` (8 điểm).
- [ ] **Bước 5: Kiểm baseline không đổi.** `py -3 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo (kỳ vọng `brd.md` bằng `brd-v0.10.md`, tương tự SRS và Diagrams).
- [ ] **Bước 6: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.

---

## Cổng duyệt của chủ dự án (controller làm, không giao cho subagent)

Sau Task 5, controller kiểm lại độc lập (`gd2b_tool.py check 5`, chạy lại `check_recipes.py`), viết `docs/gd2/GD2b-huong-dan-duyet-theme.md` và mời chủ dự án xem sáu bảng ghép `target\review\g2b\contact_<tên>.png` (mỗi bảng: baseline chỉ chuẩn hóa phơi sáng và 5 chủ đề) cùng ảnh đơn từng chủ đề. Chủ dự án nêu chỗ cần chỉnh (có thể một lần chỉnh tham số: tăng `version` chủ đề, sinh lại bảng) và quyết định kết quả tiêu chí 4.

---

### Task 6 (chạy sau khi chủ dự án duyệt): ghi kết quả và đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 5 và kết quả duyệt do controller cho trong brief. Produces: `GD2b-results.md` và `GD2b.json` cập nhật (tiêu chí 4, 5); `docs/specs/themes.md`, `docs/specs/recipe-theme.md`, `docs/specs/color-pipeline.md`, `docs/architecture/architecture.md` cập nhật. Không đổi mã.

- [ ] **Bước 1:** Cập nhật `docs/gd2/GD2b-results.md` và `GD2b.json`: tiêu chí 4 theo kết quả controller ghi trong brief (nhận xét của chủ dự án, tham số đã chỉnh và `version` mới nếu có; điều kiện khai báo); tiêu chí 5 `PASS` sau Bước 2 đến 5; sửa dòng tổng; xóa "chờ Task 6".
- [ ] **Bước 2:** Cập nhật `docs/specs/themes.md` (đọc tệp trước, không sửa phần lý do): thêm ngay dưới đoạn "Cảnh báo trung thực" một đoạn `Cập nhật 2026-11-13 theo GĐ2b (docs/gd2/GD2b-results.md):` nêu `themes/<id>/theme.json` là **nguồn chính** của chủ đề từ GĐ2b (các khối JSON dưới đây là bản ban đầu, có thể khác nguồn chính), ngưỡng `mean_saturation` của `studio-pro` đã đổi `< 0,08` thành `< 0,02` kèm số đo, và nêu thay đổi tham số (nếu controller ghi trong brief).
- [ ] **Bước 3:** Cập nhật `docs/specs/recipe-theme.md` mục 5.3: đọc tệp rồi thêm **sau** đoạn `Cập nhật GĐ2a` một đoạn `Cập nhật GĐ2b (docs/gd2/GD2b-results.md):` nêu công thức ba số liệu mới (`clipped_shadows`: tỷ lệ pixel có max(R,G,B) tuyến tính sau nhân EV dưới 2^-10; `mean_saturation`: trung bình chroma Oklab, mẫu mỗi 4 pixel theo cả hai chiều; `mean_hue_warmth`: tỷ lệ chroma có trọng số ở nửa mặt phẳng hue ấm quanh 60°, 0,5 nếu trung bình chroma dưới 1e-3), trạng thái từng số liệu (`skin_fraction` và `dominant_hue` đọc được nhưng chưa tính: quy tắc dùng chúng bị bỏ qua và ghi lại), crate `edp-theme` (`auto_edit`, `apply_theme`, `builtin_themes`) và các điều chỉnh (Recipe không xuất `null` cho `lut` và `tone.curve`; `Recipe::clamp_to_ranges`). Không sửa các bảng cũ.
- [ ] **Bước 4:** Cập nhật `docs/specs/color-pipeline.md` mục 7: đọc tệp rồi thêm một câu vào cột "Ghi chú" của dòng `WB`: "Chủ đề đặt `normalize.wb: auto` hiện hoạt động như `as_shot` (GĐ2b), ghi chú trong kết quả áp chủ đề." Không đổi gì khác.
- [ ] **Bước 5:** Cập nhật `docs/architecture/architecture.md`: đọc tệp; thêm một dòng bảng cho crate `edp-theme` (Theme, quy tắc `when/then`, `auto_edit`; phụ thuộc `edp-core`, `edp-analyze`; chưa trong `edp-wasm`) theo cùng định dạng các dòng crate khác; không đổi ADR.
- [ ] **Bước 6:** Kiểm baseline không đổi (lệnh Task 5 Bước 5) và **báo cáo** vào tệp báo cáo.
