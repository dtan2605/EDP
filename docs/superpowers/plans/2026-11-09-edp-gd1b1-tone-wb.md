# GĐ1b1 — Cân bằng trắng, vùng tông, contrast và đường cong: Plan triển khai

> **Cho tác tử thực thi:** BẮT BUỘC dùng `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans` để thực hiện plan này từng task. Các bước dùng cú pháp checkbox (`- [ ]`).

**Quyết định của chủ dự án (2026-11-09): chọn phương án A (Oklab L) cho contrast và đường cong**, theo đề xuất của trợ lý (A giữ nguyên sắc và độ bão hòa, phù hợp ảnh sản phẩm cần đúng màu; điểm yếu là một phần màu sáng bão hòa bị đẩy ra ngoài gam, xử lý bằng gamut mapping ở (b2)). Phương án B vẫn được giữ trong lần thực thi này để có gói ảnh chính thức so cạnh; sau khi chủ dự án xem gói đó và xác nhận, B bị xóa khỏi mã.

**Mục tiêu:** thêm vào engine cân bằng trắng thủ công (Bradford), bốn thanh vùng tông, contrast và đường cong tone với **hai phương án không gian** (A: Oklab L, B: từng kênh sRGB) để chủ dự án so cạnh bằng mắt; mọi phép được kiểm chứng bằng bản tham chiếu CPU f64, test tính chất, golden trên 3 backend native và hai trình duyệt; kèm gói ảnh duyệt bằng mắt.

**Kiến trúc:** giữ một compute pass hợp nhất. `edp-core` mở rộng `Recipe` (`base.wb`, `tone.{contrast,highlights,shadows,whites,blacks}`). `edp-engine` thêm `params.rs` (tham số), `reference/wb.rs` (Planckian locus và Bradford), `reference/tone.rs` (vùng tông, contrast, hai phương án không gian), mở rộng `shader.rs`, `render.rs`; `Renderer.tone_space` chọn phương án (chỉ trong giai đoạn so sánh).

**Công nghệ:** như GĐ1a (Rust 1.99.1 host gnu, wgpu 30.0.1 ...), thêm `png` 0.18.1 (chỉ ví dụ `review_pack`).

**Spec:** `docs/superpowers/specs/2026-11-08-edp-gd1b1-tone-wb-design.md` (chủ dự án đã duyệt 2026-11-08). Kết quả phần (a): `docs/gd1/GD1a-results.md`.

**Mã trong plan đã được kiểm chứng:** toàn bộ mã dưới đây đã được biên dịch và chạy trên máy này ngày 2026-11-09 (workspace thử `E:\tools\probe\gd1b1`): `cargo test --workspace` đạt (13 + 62 + 4 + 2 + 3 test), 225 golden đạt trên NVIDIA Vulkan, NVIDIA D3D12 và WARP, Chrome 156 và Edge 157 đạt cả 225 ca. Số đếm test trong từng task (kể cả ở các trạng thái trung gian) là số đã quan sát.

## Nguồn số liệu mới (đã đọc 2026-11-09; chi tiết và cách kiểm trong chú thích đầu `reference/wb.rs`)

| Số liệu | Nguồn | Cách kiểm |
|---|---|---|
| Xấp xỉ Planckian locus (Kim và cộng sự, CIE 1931 xy, 1667 đến 25000 K) | https://en.wikipedia.org/wiki/Planckian_locus mục "Approximation" | công cụ đọc làm mất dấu mũ và phân số; hệ số suy ra từ chuỗi ký tự, kiểm bằng xấp xỉ độc lập của Krystek (1985) trên cùng trang: lệch uv tối đa 2.9e-4 (test `kim_agrees_with_krystek_in_uv`) |
| Chuyển xy và uv (CIE 1960); định nghĩa Duv | https://en.wikipedia.org/wiki/CIE_1960_color_space; https://en.wikipedia.org/wiki/Correlated_color_temperature | test khứ hồi |
| Ma trận Bradford | chín số từ https://en.wikipedia.org/wiki/LMS_color_space (trang mất dấu âm) | trong 2^6 tổ hợp dấu **chỉ một** tái tạo đúng ma trận D65 sang D50 của W3C CSS Color 4 mục 19 (sai số 2.2e-16); test `bradford_reproduces_w3c_d65_to_d50` |

Giới hạn đã biết: hàm Planckian chỉ hợp lệ đến **25000 K**; Recipe cho kelvin đến 50000. Plan **kẹp** kelvin ở 25000 K (kelvin 25000 đến 50000 cho cùng kết quả). **Chủ dự án đã chọn giữ kẹp ở 25000 K (2026-11-09, "Giữ A")** sau khi được cho biết kelvin 50000 so với 25000 có thể chênh khoảng 1,2 ΔE2000 nếu đường màu vật đen tiếp tục đổi; thanh trượt có đoạn cuối 25000 đến 50000 không đổi kết quả.

## Ràng buộc chung (áp cho mọi task)

- **Không `git init`, không commit.** Thư mục dự án không phải git repo (CLAUDE.md quy tắc 6). Báo cáo từng task là bản ghi duy nhất của đầu ra, ghi đủ.
- **Tạo và sửa tệp `.rs`, `.wgsl`, `.toml`, `.md`, `.html`, `.py` chỉ bằng công cụ Write/Edit.** Không dùng `Set-Content`, `Out-File` hay `>` của PowerShell (chèn BOM, từng làm hỏng shader ở GĐ0). Sao chép tệp nhị phân (`.cube` trong `tests/fixtures`) bằng `cp`/`Copy-Item`.
- **Chạy lệnh Rust trong công cụ Bash**, mở đầu mỗi lệnh bằng `source /e/tools/edp-env.sh` (đặt Rust, gcc, TEMP về ổ E; không sửa PATH vĩnh viễn). Không chạy `cargo` trong PowerShell 5.1 (stderr bị báo thành lỗi giả).
- **Không cài hay tải gì vào ổ C** (ổ C còn khoảng 4,7 GB). Mọi cài đặt thêm phải nằm ở ổ E, và chỉ khi plan nói rõ.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams` (v0.10 APPROVED); không sửa các bản chụp `*-v0.9.md`, `*-v0.10.md`.
- **Chỉ dùng ảnh tổng hợp.** Không dùng, không mở ảnh người; không gửi ảnh ra ngoài máy.
- **Không tự nới dung sai, không tự sửa test cho khớp.** Dung sai (`color-pipeline.md` mục 8): ΔE2000 tối đa nhỏ hơn 1 và lệch tối đa 1 bậc 8-bit giữa backend và so với tham chiếu; render theo tile so với nguyên ảnh phải giống từng bit. Nếu một lệnh cho kết quả khác dòng "Kỳ vọng" (số test, giá trị vượt dung sai, lỗi biên dịch không phải lỗi gõ nhầm), **dừng và báo trạng thái `BLOCKED` kèm toàn bộ đầu ra**, không tự đổi hành vi.
- **Phiên bản đã ghim.** Không đổi phiên bản crate. wgpu 30.0.1 có API khác nhiều bản cũ; nếu cần tra, đọc mã nguồn ở `E:\tools\cargo\registry\src\index.crates.io-*\wgpu-30.0.1`, không viết từ trí nhớ. Một lỗi biên dịch do gõ sai so với mã trong plan thì sửa cho khớp plan.
- **Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`** (CLAUDE.md quy tắc 4). Mọi con số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task, kèm tên lệnh; không chép số từ plan.
- Script Python in tiếng Việt phải gọi `sys.stdout.reconfigure(encoding="utf-8")` (đã có trong mã).
- Văn bản tài liệu bằng tiếng Việt; ID, tên trường, giá trị trạng thái giữ tiếng Anh.
- **Ảnh người:** không mở, không xem, không gửi đi bất kỳ ảnh nào do chủ dự án cung cấp. Ảnh tổng hợp (do mã sinh ra) được phép xem. Plan này **không** chạy `raw_to_f32.py` trên tệp RAW thật; việc đó chỉ làm khi chủ dự án chọn tệp.
- **Tham số thẩm mỹ** trong `params.rs` là đề xuất; không tự đổi giá trị. Nếu test tính chất (đơn điệu, v.v.) hỏng với giá trị trong plan thì BLOCKED, không tự chỉnh.
- Mọi lệnh Rust chạy ở thư mục `/e/Project/EDP` (workspace gốc), mở đầu bằng `source /e/tools/edp-env.sh`.

---
## Cấu trúc tệp

| Đường dẫn | Việc |
|---|---|
| `Cargo.toml`, `crates/edp-engine/Cargo.toml` | thêm `png` (dev-dependency native) |
| `crates/edp-core/src/recipe.rs` | `Wb`, `WbMode`, `Tone` mở rộng, validate |
| `crates/edp-engine/src/params.rs` | tham số thẩm mỹ và giới hạn mô hình |
| `crates/edp-engine/src/reference/{wb,tone}.rs`, `reference/mod.rs` | tham chiếu CPU f64: cân bằng trắng; vùng tông, contrast, hai phương án |
| `crates/edp-engine/src/{shader,render,lib,testutil}.rs` | shader hợp nhất mở rộng, `Renderer.tone_space`, `cases()` |
| `crates/edp-engine/tests/{b1_parity,golden}.rs`, `tests/golden/` | parity (b1), golden cho 45 ca (225 tệp) |
| `crates/edp-engine/examples/{make_golden,export_web_inputs,compare_browser,review_pack}.rs` | golden, trình duyệt, gói ảnh duyệt |
| `crates/edp-wasm/src/lib.rs`, `tools/browser-test/index.html` | binding có `tone_space`, dùng lại một `Renderer` |
| `tools/raw-bridge/raw_to_f32.py` | cầu nối RAW tạm (mã ném đi) |
| `docs/gd1/GD1b1-results.md`, `GD1b1.json` | kết quả (b1) |

---
### Task 1: `Recipe` mở rộng (`edp-core`)

**Spec:** mục 3.2. **Files:** sửa `crates/edp-core/src/recipe.rs` (thay toàn bộ).

**Interfaces:**
- Produces: `edp_core::recipe::{Wb, WbMode}`; `Base.wb: Wb` (mode, kelvin mặc định 6500, tint mặc định 0); `Tone.{contrast, highlights, shadows, whites, blacks}: f64` (mặc định 0, −100…+100); `Recipe::validate` kiểm kelvin 2000…50000, tint −150…+150, các thanh −100…+100.

- [ ] **Bước 1: Thay toàn bộ `crates/edp-core/src/recipe.rs`** (tệp chứa cả test; các test cũ của GĐ1a giữ nguyên và thêm 2 test mới).

```rust
use serde::{Deserialize, Serialize};

/// Recipe của GĐ1a và GĐ1b1, trùng tên trường trong docs/specs/recipe.schema.json.
/// Các trường khác của schema (color, detail, layers...) bị bỏ qua khi đọc JSON (serde mặc định),
/// vì chưa phép nào dùng chúng.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub base: Base,
    #[serde(default)]
    pub tone: Tone,
    #[serde(default)]
    pub lut: Option<Lut>,
}

fn default_version() -> u32 {
    1
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Base {
    /// Đơn vị stop (EV), khoảng −5…+5, mặc định 0. Nhân linear 2^ev.
    #[serde(default)]
    pub exposure: f64,
    #[serde(default)]
    pub wb: Wb,
}

/// Chế độ cân bằng trắng. `AsShot` và `Auto` là phép không đổi ở GĐ1b1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WbMode {
    #[default]
    AsShot,
    Auto,
    Manual,
}

/// Cân bằng trắng. `kelvin` và `tint` chỉ có tác dụng khi `mode` là `Manual`.
/// Thanh tương đối: kelvin 6500 và tint 0 là không đổi (spec GĐ1b1 mục 3.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wb {
    #[serde(default)]
    pub mode: WbMode,
    /// 2000…50000, mặc định 6500.
    #[serde(default = "default_kelvin")]
    pub kelvin: f64,
    /// −150…+150, mặc định 0. Dương là về phía magenta, âm là về phía xanh lá.
    #[serde(default)]
    pub tint: f64,
}

fn default_kelvin() -> f64 {
    6500.0
}

impl Default for Wb {
    fn default() -> Self {
        Wb { mode: WbMode::AsShot, kelvin: 6500.0, tint: 0.0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tone {
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub contrast: f64,
    #[serde(default)]
    pub highlights: f64,
    #[serde(default)]
    pub shadows: f64,
    #[serde(default)]
    pub whites: f64,
    #[serde(default)]
    pub blacks: f64,
    /// None nghĩa là đường chéo (không đổi).
    #[serde(default)]
    pub curve: Option<Curve>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Curve {
    /// 2…32 điểm (x, y) trong [0, 1], x tăng ngặt.
    pub points: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lut {
    /// Ở GĐ1a: tên tệp .cube thử, không phải kho LUT.
    pub id: String,
    /// 0…100, mặc định 100.
    #[serde(default = "default_intensity")]
    pub intensity: f64,
}

fn default_intensity() -> f64 {
    100.0
}

fn in_range(v: f64, lo: f64, hi: f64) -> bool {
    !v.is_nan() && v >= lo && v <= hi
}

impl Recipe {
    pub fn from_json(s: &str) -> Result<Self, String> {
        let r: Recipe = serde_json::from_str(s).map_err(|e| format!("JSON Recipe sai: {e}"))?;
        r.validate()?;
        Ok(r)
    }

    /// Kiểm tra khoảng giá trị theo docs/specs/recipe-theme.md mục 3.
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!("version {} không được hỗ trợ (chỉ 1)", self.version));
        }
        if !in_range(self.base.exposure, -5.0, 5.0) {
            return Err(format!("base.exposure {} ngoài [-5, 5]", self.base.exposure));
        }
        if !in_range(self.base.wb.kelvin, 2000.0, 50000.0) {
            return Err(format!("base.wb.kelvin {} ngoài [2000, 50000]", self.base.wb.kelvin));
        }
        if !in_range(self.base.wb.tint, -150.0, 150.0) {
            return Err(format!("base.wb.tint {} ngoài [-150, 150]", self.base.wb.tint));
        }
        for (name, v) in [
            ("tone.contrast", self.tone.contrast),
            ("tone.highlights", self.tone.highlights),
            ("tone.shadows", self.tone.shadows),
            ("tone.whites", self.tone.whites),
            ("tone.blacks", self.tone.blacks),
        ] {
            if !in_range(v, -100.0, 100.0) {
                return Err(format!("{name} {v} ngoài [-100, 100]"));
            }
        }
        if let Some(c) = &self.tone.curve {
            let n = c.points.len();
            if !(2..=32).contains(&n) {
                return Err(format!("tone.curve.points có {n} điểm, cần 2 đến 32"));
            }
            for (i, p) in c.points.iter().enumerate() {
                if !(0.0..=1.0).contains(&p[0]) || !(0.0..=1.0).contains(&p[1]) {
                    return Err(format!("điểm {i} {:?} ngoài [0, 1]", p));
                }
                if i > 0 && p[0] <= c.points[i - 1][0] {
                    return Err(format!("x của điểm {i} không tăng ngặt"));
                }
            }
        }
        if let Some(l) = &self.lut {
            if l.id.is_empty() {
                return Err("lut.id rỗng".into());
            }
            if !in_range(l.intensity, 0.0, 100.0) {
                return Err(format!("lut.intensity {} ngoài [0, 100]", l.intensity));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_object_gives_defaults() {
        let r = Recipe::from_json("{}").unwrap();
        assert_eq!(r.version, 1);
        assert_eq!(r.base.exposure, 0.0);
        assert_eq!(r.base.wb, Wb { mode: WbMode::AsShot, kelvin: 6500.0, tint: 0.0 });
        assert_eq!((r.tone.contrast, r.tone.highlights, r.tone.shadows, r.tone.whites, r.tone.blacks), (0.0, 0.0, 0.0, 0.0, 0.0));
        assert!(r.tone.curve.is_none());
        assert!(r.lut.is_none());
    }

    #[test]
    fn parses_subset_and_ignores_other_fields() {
        let j = r#"{"version":1,"base":{"exposure":1.5,"wb":{"mode":"manual","kelvin":4500,"tint":-20}},
                    "tone":{"contrast":10,"highlights":-30,"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}},
                    "color":{"vibrance":20},
                    "lut":{"id":"warm_33.cube","intensity":50}}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!(r.base.exposure, 1.5);
        assert_eq!(r.base.wb, Wb { mode: WbMode::Manual, kelvin: 4500.0, tint: -20.0 });
        assert_eq!((r.tone.contrast, r.tone.highlights), (10.0, -30.0));
        assert_eq!(r.tone.curve.as_ref().unwrap().points.len(), 3);
        assert_eq!(r.lut.as_ref().unwrap().intensity, 50.0);
    }

    #[test]
    fn json_roundtrip_keeps_everything() {
        let j = r#"{"base":{"exposure":-1,"wb":{"mode":"manual","kelvin":9000,"tint":50}},
                    "tone":{"contrast":-40,"shadows":25,"whites":-10,"blacks":100,"curve":{"points":[[0,0],[1,1]]}},
                    "lut":{"id":"x.cube","intensity":10}}"#;
        let r = Recipe::from_json(j).unwrap();
        let back = Recipe::from_json(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(r, back);
    }

    #[test]
    fn lut_intensity_defaults_to_100() {
        let r = Recipe::from_json(r#"{"lut":{"id":"x.cube"}}"#).unwrap();
        assert_eq!(r.lut.unwrap().intensity, 100.0);
    }

    #[test]
    fn rejects_out_of_range_and_bad_curves() {
        assert!(Recipe::from_json(r#"{"base":{"exposure":5.01}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"exposure":-5.01}}"#).is_err());
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0]]}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[0,1]]}}}"#).is_err()); // x không tăng ngặt
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[1,1.2]]}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"lut":{"id":"a.cube","intensity":101}}"#).is_err());
        assert!(Recipe::from_json(r#"{"lut":{"id":""}}"#).is_err());
        assert!(Recipe::from_json(r#"{"version":2}"#).is_err());
    }

    #[test]
    fn rejects_out_of_range_wb_and_tone_sliders() {
        assert!(Recipe::from_json(r#"{"base":{"wb":{"kelvin":1999.9}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"kelvin":50000.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"tint":150.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"tint":-150.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"mode":"sunny"}}}"#).is_err());
        for f in ["contrast", "highlights", "shadows", "whites", "blacks"] {
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":100.1}}}}"#)).is_err(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":-100.1}}}}"#)).is_err(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":100}}}}"#)).is_ok(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":-100}}}}"#)).is_ok(), "{f}");
        }
    }

    #[test]
    fn rejects_more_than_32_points() {
        let pts: Vec<String> = (0..33).map(|i| format!("[{},{}]", i as f64 / 32.0, i as f64 / 32.0)).collect();
        let j = format!(r#"{{"tone":{{"curve":{{"points":[{}]}}}}}}"#, pts.join(","));
        assert!(Recipe::from_json(&j).is_err());
    }

    #[test]
    fn accepts_boundary_values() {
        assert!(Recipe::from_json(r#"{"base":{"exposure":5},"lut":{"id":"a.cube","intensity":0}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"base":{"exposure":-5,"wb":{"mode":"manual","kelvin":2000,"tint":-150}}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"mode":"manual","kelvin":50000,"tint":150}}}"#).is_ok());
    }
}
```

- [ ] **Bước 2: Chạy test, kỳ vọng ĐẠT** (đây là thay thế tệp có sẵn kèm test trong cùng tệp nên không có bước RED riêng; nếu hỏng là BLOCKED).

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-core 2>&1 | tail -12
```

Kỳ vọng: `running 13 tests` ... `13 passed` (trước đó 11).

- [ ] **Bước 3: Chạy test engine của GĐ1a để chắc không vỡ:** `source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --lib 2>&1 | tail -5`. Kỳ vọng: `37 passed`.
- [ ] **Bước 4: Báo cáo Task 1** (trạng thái, đầu ra Bước 2 và 3).

---
### Task 2: `params.rs` và cân bằng trắng (`reference/wb.rs`)

**Spec:** mục 3.3. **Phụ thuộc:** Task 1. **Files:** tạo `crates/edp-engine/src/params.rs`, `crates/edp-engine/src/reference/wb.rs`; sửa `crates/edp-engine/src/lib.rs`, `crates/edp-engine/src/reference/mod.rs`.

**Interfaces:**
- Produces: `params::{MID_GRAY, WB_REFERENCE_KELVIN, WB_MODEL_MIN_KELVIN, WB_MODEL_MAX_KELVIN, WB_TINT_DUV_AT_150, CONTRAST_RANGE, Zone, SHADOWS, HIGHLIGHTS, WHITES, BLACKS}`; `reference::wb::{BRADFORD, kim_xy, xy_to_uv, uv_to_xy, white_xy, white_xyz, bradford_adapt, wb_matrix}`.
- Mọi số trong `wb.rs` có nguồn ghi ở đầu tệp (bảng "Nguồn số liệu mới" của plan). **Không đổi hằng số.**

- [ ] **Bước 1: Khai báo module trước (RED).** Sửa `crates/edp-engine/src/lib.rs`: thêm dòng `pub mod params;` ngay sau `pub mod gpu;`. Sửa `crates/edp-engine/src/reference/mod.rs`: thêm dòng `pub mod wb;` ngay sau dòng `pub mod lut;`.
- [ ] **Bước 2: Chạy, kỳ vọng HỎNG** vì thiếu hai tệp:

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --lib 2>&1 | grep -E "^error" | head
```

Kỳ vọng: `error[E0583]: file not found for module params` (và `wb`).

- [ ] **Bước 3: Tạo `crates/edp-engine/src/params.rs`.**

```rust
//! Tham số của GĐ1b1. Có hai loại, tách bạch:
//! 1. Giới hạn của mô hình có nguồn công bố (dải hợp lệ của hàm Planckian locus).
//! 2. Tham số THẨM MỸ do trợ lý đề xuất, chưa có nguồn; chủ dự án chỉnh theo mắt ở bước duyệt gói ảnh
//!    (spec GĐ1b1 mục 3.4, 3.5, 3.8). Đổi tham số ở đây là đổi cả bản tham chiếu CPU lẫn shader.

/// Xám trung bình 18 %, mốc của cửa sổ vùng tông và điểm trụ của contrast.
pub const MID_GRAY: f64 = 0.18;

/// Kelvin mà tại đó thanh cân bằng trắng là "không đổi" (thanh tương đối, spec mục 3.3).
pub const WB_REFERENCE_KELVIN: f64 = 6500.0;

/// Dải hợp lệ của xấp xỉ Planckian locus của Kim và cộng sự (CIE 1931 xy):
/// https://en.wikipedia.org/wiki/Planckian_locus mục "Approximation" (đọc 2026-11-09).
/// Recipe cho kelvin 2000 đến 50000; nhiệt độ trên giới hạn này bị KẸP ở đây vì chưa có nguồn cho 25000 đến 50000 K.
pub const WB_MODEL_MIN_KELVIN: f64 = 1667.0;
pub const WB_MODEL_MAX_KELVIN: f64 = 25000.0;

/// THẨM MỸ: |Duv| (khoảng cách trong CIE 1960 uv) ứng với tint = ±150.
pub const WB_TINT_DUV_AT_150: f64 = 0.015;

/// THẨM MỸ: contrast = ±100 ứng với gain g = 2^(±CONTRAST_RANGE).
pub const CONTRAST_RANGE: f64 = 0.75;

/// Một vùng tông: trọng số là smoothstep theo u = log2(Y / MID_GRAY) giữa `lo` và `hi`;
/// `range_ev` là số stop mà thanh ±100 đổi độ sáng ở nơi trọng số bằng 1. THẨM MỸ.
#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub lo: f64,
    pub hi: f64,
    pub range_ev: f64,
}

/// Trọng số = 1 - smoothstep(lo, hi, u): mạnh ở vùng tối.
pub const SHADOWS: Zone = Zone { lo: -5.0, hi: 0.5, range_ev: 1.5 };
/// Trọng số = smoothstep(lo, hi, u): mạnh ở vùng sáng.
pub const HIGHLIGHTS: Zone = Zone { lo: -0.5, hi: 4.0, range_ev: 1.5 };
/// Trọng số = smoothstep(lo, hi, u): chỉ vùng sáng nhất.
pub const WHITES: Zone = Zone { lo: 1.5, hi: 3.5, range_ev: 0.6 };
/// Trọng số = 1 - smoothstep(lo, hi, u): chỉ vùng tối nhất.
pub const BLACKS: Zone = Zone { lo: -7.0, hi: -3.0, range_ev: 1.0 };
```

- [ ] **Bước 4: Tạo `crates/edp-engine/src/reference/wb.rs`** (chứa cả test: phép thử Bradford với ma trận W3C, so Kim với Krystek, hướng kelvin và tint).

```rust
//! Cân bằng trắng bằng chuyển đổi thích nghi Bradford trong working space (bản tham chiếu f64).
//! Nguồn số liệu (đã đọc 2026-11-09), và cách kiểm:
//! - Xấp xỉ Planckian locus của Kim và cộng sự (CIE 1931 xy, 1667 đến 25000 K): https://en.wikipedia.org/wiki/Planckian_locus
//!   mục "Approximation". Công cụ đọc làm mất dấu mũ và phân số nên các hệ số là suy ra từ chuỗi ký tự; được kiểm bằng
//!   cách so với xấp xỉ độc lập của Krystek (1985, CIE 1960 uv, 1000 đến 15000 K) trên cùng trang: lệch tối đa 2.9e-4 (test).
//! - Chuyển xy và uv (CIE 1960): https://en.wikipedia.org/wiki/CIE_1960_color_space. Duv là khoảng cách có dấu trong (u,v),
//!   dương khi điểm nằm trên locus: https://en.wikipedia.org/wiki/Correlated_color_temperature.
//! - Ma trận Bradford: chín số từ https://en.wikipedia.org/wiki/LMS_color_space (mục "Bradford's spectrally sharpened matrix");
//!   trang mất dấu âm. Dấu được xác định bằng phép thử: trong 2^6 tổ hợp dấu chỉ MỘT tổ hợp tái tạo đúng ma trận D65 sang D50
//!   của W3C CSS Color 4 mục 19 (sai số 2.2e-16); test `bradford_reproduces_w3c_d65_to_d50` giữ phép thử này.
use super::color::*;
use crate::params::*;

/// Ma trận Bradford XYZ -> đáp ứng nón.
pub const BRADFORD: Mat3 = [[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]];

/// Điểm trên Planckian locus (CIE 1931 xy) theo xấp xỉ Kim và cộng sự; `t` bị kẹp vào [1667, 25000] K.
pub fn kim_xy(t: f64) -> [f64; 2] {
    let t = t.clamp(WB_MODEL_MIN_KELVIN, WB_MODEL_MAX_KELVIN);
    let x = if t <= 4000.0 {
        -0.2661239e9 / t.powi(3) - 0.2343580e6 / t.powi(2) + 0.8776956e3 / t + 0.179910
    } else {
        -3.0258469e9 / t.powi(3) + 2.1070379e6 / t.powi(2) + 0.2226347e3 / t + 0.240390
    };
    let y = if t <= 2222.0 {
        -1.1063814 * x.powi(3) - 1.34811020 * x.powi(2) + 2.18555832 * x - 0.20219683
    } else if t <= 4000.0 {
        -0.9549476 * x.powi(3) - 1.37418593 * x.powi(2) + 2.09137015 * x - 0.16748867
    } else {
        3.0817580 * x.powi(3) - 5.87338670 * x.powi(2) + 3.75112997 * x - 0.37001483
    };
    [x, y]
}

pub fn xy_to_uv(xy: [f64; 2]) -> [f64; 2] {
    let d = -2.0 * xy[0] + 12.0 * xy[1] + 3.0;
    [4.0 * xy[0] / d, 6.0 * xy[1] / d]
}

pub fn uv_to_xy(uv: [f64; 2]) -> [f64; 2] {
    let d = 2.0 * uv[0] - 8.0 * uv[1] + 4.0;
    [3.0 * uv[0] / d, 2.0 * uv[1] / d]
}

/// Pháp tuyến đơn vị của locus trong (u,v) tại nhiệt độ `t`, hướng lên (v tăng).
fn locus_normal_uv(t: f64) -> [f64; 2] {
    let delta = 10.0;
    let a = xy_to_uv(kim_xy((t - delta).max(WB_MODEL_MIN_KELVIN)));
    let b = xy_to_uv(kim_xy((t + delta).min(WB_MODEL_MAX_KELVIN)));
    let (tu, tv) = (b[0] - a[0], b[1] - a[1]);
    let len = (tu * tu + tv * tv).sqrt();
    let (mut nu, mut nv) = (-tv / len, tu / len);
    if nv < 0.0 {
        nu = -nu;
        nv = -nv;
    }
    [nu, nv]
}

/// Điểm trắng (CIE 1931 xy) cho kelvin và tint. Kelvin bị kẹp vào dải của mô hình; tint dịch theo pháp tuyến
/// của locus một khoảng Duv = tint/150 * WB_TINT_DUV_AT_150 (dương = phía trên locus = ngả xanh lá).
pub fn white_xy(kelvin: f64, tint: f64) -> [f64; 2] {
    let t = kelvin.clamp(WB_MODEL_MIN_KELVIN, WB_MODEL_MAX_KELVIN);
    let uv = xy_to_uv(kim_xy(t));
    let n = locus_normal_uv(t);
    let duv = tint / 150.0 * WB_TINT_DUV_AT_150;
    uv_to_xy([uv[0] + duv * n[0], uv[1] + duv * n[1]])
}

/// XYZ của điểm trắng với Y = 1.
pub fn white_xyz(xy: [f64; 2]) -> Vec3 {
    [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]]
}

/// Ma trận thích nghi Bradford XYZ -> XYZ từ điểm trắng nguồn sang điểm trắng đích.
pub fn bradford_adapt(src_white_xyz: Vec3, dst_white_xyz: Vec3) -> Mat3 {
    let rs = mat_vec(&BRADFORD, &src_white_xyz);
    let rd = mat_vec(&BRADFORD, &dst_white_xyz);
    let d: Mat3 = [[rd[0] / rs[0], 0.0, 0.0], [0.0, rd[1] / rs[1], 0.0], [0.0, 0.0, rd[2] / rs[2]]];
    mat_mul(&mat_inv(&BRADFORD), &mat_mul(&d, &BRADFORD))
}

/// Ma trận cân bằng trắng trong linear Rec.2020: coi nguồn sáng là (kelvin, tint) rồi đưa về điểm trắng
/// của kelvin 6500, tint 0 (thanh tương đối). Kelvin thấp làm ảnh xanh hơn, kelvin cao làm ảnh ấm hơn.
pub fn wb_matrix(kelvin: f64, tint: f64) -> Mat3 {
    let src = white_xyz(white_xy(kelvin, tint));
    let dst = white_xyz(white_xy(WB_REFERENCE_KELVIN, 0.0));
    let a = bradford_adapt(src, dst);
    let to_xyz = rec2020_to_xyz();
    mat_mul(&mat_inv(&to_xyz), &mat_mul(&a, &to_xyz))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    fn krystek_uv(t: f64) -> [f64; 2] {
        [
            (0.860117757 + 1.54118254e-4 * t + 1.28641212e-7 * t * t) / (1.0 + 8.42420235e-4 * t + 7.08145163e-7 * t * t),
            (0.317398726 + 4.22806245e-5 * t + 4.20481691e-8 * t * t) / (1.0 - 2.89741816e-5 * t + 1.61456053e-7 * t * t),
        ]
    }

    #[test]
    fn bradford_reproduces_w3c_d65_to_d50() {
        // W3C CSS Color 4 mục 19, D65_to_D50 (số thập phân như tóm tắt của công cụ đọc, chưa đối chiếu văn bản gốc;
        // khớp 2.2e-16 với ma trận Bradford 4 chữ số là bằng chứng đủ mạnh cho cả hai).
        let w3c: Mat3 = [
            [1.0479297925449969, 0.022946870601609652, -0.05019226628920524],
            [0.02962780877005599, 0.9904344267538799, -0.017073799063418826],
            [-0.009243040646204504, 0.015055191490298152, 0.7518742814281371],
        ];
        let a = bradford_adapt(white_xyz([0.3127, 0.3290]), white_xyz([0.3457, 0.3585]));
        for i in 0..3 {
            for j in 0..3 {
                assert!(close(a[i][j], w3c[i][j], 1e-12), "[{i}][{j}] {} vs {}", a[i][j], w3c[i][j]);
            }
        }
    }

    #[test]
    fn kim_agrees_with_krystek_in_uv() {
        let mut worst = 0.0f64;
        let mut t = 2000.0;
        while t <= 15000.0 {
            let k = xy_to_uv(kim_xy(t));
            let s = krystek_uv(t);
            worst = worst.max((k[0] - s[0]).abs()).max((k[1] - s[1]).abs());
            t += 50.0;
        }
        assert!(worst < 4e-4, "lệch uv tối đa {worst}");
    }

    #[test]
    fn kim_is_continuous_at_range_joins_and_clamps_outside() {
        for t in [2222.0, 4000.0] {
            let (a, b) = (kim_xy(t - 1e-9), kim_xy(t + 1e-9));
            assert!(close(a[0], b[0], 1e-4) && close(a[1], b[1], 1e-4), "gián đoạn tại {t}");
        }
        assert_eq!(kim_xy(50000.0), kim_xy(25000.0));
        assert_eq!(kim_xy(1000.0), kim_xy(1667.0));
        let hot = kim_xy(25000.0);
        // giới hạn T -> vô cùng theo trang nguồn là (0.2399, 0.2340); 25000 K phải gần nhưng chưa tới
        assert!(hot[0] > 0.2399 && hot[0] < 0.26 && hot[1] > 0.2340 && hot[1] < 0.26, "{hot:?}");
    }

    #[test]
    fn xy_uv_roundtrip() {
        for xy in [[0.3127, 0.3290], [0.5, 0.4], [0.25, 0.25]] {
            let back = uv_to_xy(xy_to_uv(xy));
            assert!(close(back[0], xy[0], 1e-12) && close(back[1], xy[1], 1e-12));
        }
    }

    #[test]
    fn tint_moves_along_the_normal_by_the_stated_duv_and_upward_for_positive() {
        for t in [2000.0, 4500.0, 6500.0, 12000.0, 25000.0] {
            let on = xy_to_uv(white_xy(t, 0.0));
            let up = xy_to_uv(white_xy(t, 150.0));
            let down = xy_to_uv(white_xy(t, -150.0));
            let dist = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
            assert!(close(dist(on, up), WB_TINT_DUV_AT_150, 1e-12), "T={t}");
            assert!(close(dist(on, down), WB_TINT_DUV_AT_150, 1e-12), "T={t}");
            assert!(up[1] > on[1] && down[1] < on[1], "T={t}: dương phải ở phía trên locus");
        }
    }

    #[test]
    fn reference_setting_is_identity() {
        let m = wb_matrix(6500.0, 0.0);
        for i in 0..3 {
            for j in 0..3 {
                assert!(close(m[i][j], if i == j { 1.0 } else { 0.0 }, 1e-12), "[{i}][{j}] {}", m[i][j]);
            }
        }
    }

    #[test]
    fn source_white_maps_exactly_to_destination_white() {
        for (k, tint) in [(3000.0, 0.0), (4500.0, 75.0), (12000.0, -100.0), (2000.0, 150.0), (25000.0, -150.0)] {
            let src = white_xyz(white_xy(k, tint));
            let dst = white_xyz(white_xy(WB_REFERENCE_KELVIN, 0.0));
            let a = bradford_adapt(src, dst);
            let got = mat_vec(&a, &src);
            for c in 0..3 {
                assert!(close(got[c], dst[c], 1e-12), "k={k} tint={tint} kênh {c}");
            }
            // cùng điều đó trong linear Rec.2020
            let to_xyz = rec2020_to_xyz();
            let src_rgb = mat_vec(&mat_inv(&to_xyz), &src);
            let dst_rgb = mat_vec(&mat_inv(&to_xyz), &dst);
            let m = wb_matrix(k, tint);
            let got_rgb = mat_vec(&m, &src_rgb);
            for c in 0..3 {
                assert!(close(got_rgb[c], dst_rgb[c], 1e-12), "k={k} tint={tint} rgb kênh {c}");
            }
        }
    }

    #[test]
    fn directions_are_as_specified() {
        let gray = [1.0, 1.0, 1.0];
        let cool = mat_vec(&wb_matrix(3000.0, 0.0), &gray); // nguồn sáng ngả cam được bù: xanh hơn
        assert!(cool[2] > cool[0], "kelvin thấp phải xanh hơn: {cool:?}");
        let warm = mat_vec(&wb_matrix(12000.0, 0.0), &gray); // nguồn sáng ngả xanh được bù: ấm hơn
        assert!(warm[0] > warm[2], "kelvin cao phải ấm hơn: {warm:?}");
        let magenta = mat_vec(&wb_matrix(6500.0, 150.0), &gray);
        assert!(magenta[1] < magenta[0] && magenta[1] < magenta[2], "tint dương phải về magenta: {magenta:?}");
        let green = mat_vec(&wb_matrix(6500.0, -150.0), &gray);
        assert!(green[1] > green[0] && green[1] > green[2], "tint âm phải về xanh lá: {green:?}");
    }

    #[test]
    fn kelvin_above_model_limit_equals_the_limit() {
        let (a, b) = (wb_matrix(25000.0, 20.0), wb_matrix(50000.0, 20.0));
        for i in 0..3 {
            for j in 0..3 {
                assert_eq!(a[i][j], b[i][j]);
            }
        }
    }
}
```

- [ ] **Bước 5: Chạy test, kỳ vọng ĐẠT.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --lib reference::wb 2>&1 | tail -16 && cargo test -p edp-engine --lib 2>&1 | grep -E "running|test result"
```

Kỳ vọng: `reference::wb` có `9 passed`; toàn bộ test lib `46 passed` (37 cũ cộng 9). Nếu `bradford_reproduces_w3c_d65_to_d50`, `kim_agrees_with_krystek_in_uv` hoặc `source_white_maps_exactly_to_destination_white` hỏng: **BLOCKED**, không sửa hằng số hay dung sai.
- [ ] **Bước 6: Báo cáo Task 2** (trạng thái, đầu ra Bước 2 và 5).

---
### Task 3: Vùng tông, contrast, hai phương án (`reference/tone.rs`) và chuỗi tham chiếu

**Spec:** mục 3.4 đến 3.7. **Phụ thuộc:** Task 2. **Files:** tạo `crates/edp-engine/src/reference/tone.rs`; thay `crates/edp-engine/src/lib.rs` và `crates/edp-engine/src/reference/mod.rs` bằng bản đầy đủ.

**Interfaces:**
- Produces: `reference::tone::{ToneSpace, Zones, smoothstep, luminance, zone_ev, apply_zones, contrast_gain, pivot, tone_f, apply_tone}` (`ToneSpace::{OklabL, PerChannelSrgb}` có `name()` và `from_name()`); `reference::{Prepared, prepare, prepare_with, render_pixel, render_region, render_region_with, render, render_with_space}`; `edp_engine::ToneSpace` (re-export).
- `Prepared` có thêm `wb`, `zones`, `contrast_g`, `tone_space`; mỗi phép chỉ `Some` khi thật sự đổi ảnh để Recipe mặc định cho kết quả giống hệt GĐ1a.

- [ ] **Bước 1: Thay `crates/edp-engine/src/lib.rs` bằng bản cuối** (có `pub use reference::tone::ToneSpace;`), rồi chạy, kỳ vọng HỎNG vì chưa có `tone`:

```rust
//! edp-engine: toàn bộ biến đổi màu của EDP. Chạy native và wasm32.
pub mod gpu;
pub mod params;
pub mod reference;
pub mod render;
pub mod shader;
pub mod testutil;

pub use reference::tone::ToneSpace;
pub use render::{GpuImage, GpuOutput, Renderer};
```

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --lib 2>&1 | grep -E "^error" | head
```

Kỳ vọng: lỗi `unresolved import` hoặc `could not find tone in reference`.

- [ ] **Bước 2: Tạo `crates/edp-engine/src/reference/tone.rs`** (chứa test tính chất: đơn điệu của đường cong độ sáng cho cả 81 tổ hợp thanh ±100, giữ tỉ lệ kênh, hai phương án).

```rust
//! Vùng tông (highlights, shadows, whites, blacks), contrast và hai phương án không gian cho contrast và
//! đường cong (bản tham chiếu f64). Mọi công thức là ĐỀ XUẤT của trợ lý (spec GĐ1b1 mục 3.4 đến 3.6); tham số ở `params`.
use super::color::*;
use super::curve;
use crate::params::*;

/// Hai phương án không gian cho contrast và đường cong, để chủ dự án so cạnh (spec mục 3.6).
/// Sau khi chủ dự án chọn bằng mắt, phương án còn lại bị xóa.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToneSpace {
    /// Phương án A: Oklab, chỉ biến đổi kênh L, giữ nguyên a và b.
    OklabL,
    /// Phương án B: từng kênh R, G, B ở dạng sRGB mã hóa.
    PerChannelSrgb,
}

impl ToneSpace {
    /// Tên ổn định dùng trong manifest và wasm.
    pub fn name(&self) -> &'static str {
        match self {
            ToneSpace::OklabL => "oklab_l",
            ToneSpace::PerChannelSrgb => "per_channel_srgb",
        }
    }

    pub fn from_name(s: &str) -> Option<ToneSpace> {
        match s {
            "oklab_l" => Some(ToneSpace::OklabL),
            "per_channel_srgb" => Some(ToneSpace::PerChannelSrgb),
            _ => None,
        }
    }
}

pub fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Độ sáng Y của linear Rec.2020 (hàng Y của ma trận sang XYZ).
pub fn luminance(rgb: Vec3) -> f64 {
    let m = rec2020_to_xyz();
    m[1][0] * rgb[0] + m[1][1] * rgb[1] + m[1][2] * rgb[2]
}

/// Giá trị bốn thanh vùng tông, mỗi thanh là slider/100 trong [-1, 1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Zones {
    pub shadows: f64,
    pub highlights: f64,
    pub whites: f64,
    pub blacks: f64,
}

impl Zones {
    pub fn is_zero(&self) -> bool {
        self.shadows == 0.0 && self.highlights == 0.0 && self.whites == 0.0 && self.blacks == 0.0
    }
}

/// Số stop gain tại độ sáng `y`.
pub fn zone_ev(y: f64, z: &Zones) -> f64 {
    let u = (y.max(1e-6) / MID_GRAY).log2();
    SHADOWS.range_ev * z.shadows * (1.0 - smoothstep(SHADOWS.lo, SHADOWS.hi, u))
        + HIGHLIGHTS.range_ev * z.highlights * smoothstep(HIGHLIGHTS.lo, HIGHLIGHTS.hi, u)
        + WHITES.range_ev * z.whites * smoothstep(WHITES.lo, WHITES.hi, u)
        + BLACKS.range_ev * z.blacks * (1.0 - smoothstep(BLACKS.lo, BLACKS.hi, u))
}

/// Nhân đều ba kênh bằng 2^ev: giữ tỉ lệ kênh (không lệch hue, xám giữ trung tính).
pub fn apply_zones(rgb: Vec3, z: &Zones) -> Vec3 {
    let k = 2f64.powf(zone_ev(luminance(rgb), z));
    [rgb[0] * k, rgb[1] * k, rgb[2] * k]
}

/// Gain của contrast: g = 2^(CONTRAST_RANGE * slider/100).
pub fn contrast_gain(slider: f64) -> f64 {
    2f64.powf(CONTRAST_RANGE * slider / 100.0)
}

/// Điểm trụ `m` của contrast: giá trị tông của xám 18 % trong không gian của phương án.
pub fn pivot(space: ToneSpace) -> f64 {
    match space {
        ToneSpace::OklabL => MID_GRAY.cbrt(),
        ToneSpace::PerChannelSrgb => srgb_encode(MID_GRAY),
    }
}

/// Đường cong tông: f(0)=0, f(m)=m, f(1)=1, đạo hàm tại m bằng g từ hai phía; ngoài [0,1] giữ độ dốc 1.
pub fn tone_f(x: f64, m: f64, g: f64) -> f64 {
    if x <= 0.0 || x >= 1.0 {
        x
    } else if x < m {
        m * (x / m).powf(g)
    } else {
        1.0 - (1.0 - m) * ((1.0 - x) / (1.0 - m)).powf(g)
    }
}

/// Áp contrast (nếu có) rồi đường cong (nếu có) lên một giá trị tông.
fn tone_value(x: f64, m: f64, contrast_g: Option<f64>, table: Option<&[f64]>) -> f64 {
    let mut v = x;
    if let Some(g) = contrast_g {
        v = tone_f(v, m, g);
    }
    if let Some(t) = table {
        v = curve::lookup(t, v);
    }
    v
}

/// Áp contrast và đường cong theo không gian đã chọn. Không có cả hai thì trả nguyên đầu vào.
pub fn apply_tone(rgb: Vec3, space: ToneSpace, contrast_g: Option<f64>, table: Option<&[f64]>) -> Vec3 {
    if contrast_g.is_none() && table.is_none() {
        return rgb;
    }
    let m = pivot(space);
    match space {
        ToneSpace::OklabL => {
            let mut lab = rec2020_to_oklab(rgb);
            lab[0] = tone_value(lab[0], m, contrast_g, table);
            oklab_to_rec2020(lab)
        }
        ToneSpace::PerChannelSrgb => {
            let s = mat_vec(&rec2020_to_srgb(), &rgb);
            let e = [
                tone_value(srgb_encode(s[0]), m, contrast_g, table),
                tone_value(srgb_encode(s[1]), m, contrast_g, table),
                tone_value(srgb_encode(s[2]), m, contrast_g, table),
            ];
            mat_vec(&srgb_to_rec2020(), &[srgb_decode(e[0]), srgb_decode(e[1]), srgb_decode(e[2])])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    fn all_zone_combos() -> Vec<Zones> {
        let v = [-1.0, 0.0, 1.0];
        let mut out = Vec::new();
        for &s in &v {
            for &h in &v {
                for &w in &v {
                    for &b in &v {
                        out.push(Zones { shadows: s, highlights: h, whites: w, blacks: b });
                    }
                }
            }
        }
        out
    }

    #[test]
    fn zones_at_zero_are_identity() {
        let z = Zones::default();
        assert!(z.is_zero());
        for rgb in [[0.2, 0.4, 0.6], [5.0, 3.0, 1.0], [0.0, 0.0, 0.0], [0.001, 0.002, 0.0005]] {
            assert_eq!(apply_zones(rgb, &z), rgb);
        }
    }

    #[test]
    fn zones_keep_channel_ratios_so_gray_stays_gray_and_hue_is_kept() {
        let z = Zones { shadows: 0.7, highlights: -0.4, whites: 1.0, blacks: -1.0 };
        for rgb in [[0.5, 0.5, 0.5], [0.02, 0.02, 0.02], [3.0, 3.0, 3.0]] {
            let o = apply_zones(rgb, &z);
            assert!(close(o[0], o[1], 1e-12) && close(o[1], o[2], 1e-12));
        }
        let rgb = [0.6, 0.3, 0.1];
        let o = apply_zones(rgb, &z);
        assert!(close(o[0] / o[1], rgb[0] / rgb[1], 1e-12) && close(o[1] / o[2], rgb[1] / rgb[2], 1e-12));
    }

    #[test]
    fn each_zone_brightens_with_positive_slider_and_darkens_with_negative() {
        // ở độ sáng mà trọng số của vùng đó đáng kể
        let cases: [(&str, f64, fn(f64) -> Zones); 4] = [
            ("shadows", 0.02, |s| Zones { shadows: s, ..Default::default() }),
            ("highlights", 0.9, |s| Zones { highlights: s, ..Default::default() }),
            ("whites", 2.5, |s| Zones { whites: s, ..Default::default() }),
            ("blacks", 0.002, |s| Zones { blacks: s, ..Default::default() }),
        ];
        for (name, y, make) in cases {
            let up = zone_ev(y, &make(1.0));
            let half = zone_ev(y, &make(0.5));
            let down = zone_ev(y, &make(-1.0));
            assert!(up > half && half > 0.0 && down < 0.0, "{name}: {up} {half} {down}");
        }
    }

    #[test]
    fn zones_total_gain_is_bounded_by_the_ranges() {
        let bound = SHADOWS.range_ev + HIGHLIGHTS.range_ev + WHITES.range_ev + BLACKS.range_ev;
        for z in all_zone_combos() {
            let mut y = 1e-6;
            while y < 1e3 {
                assert!(zone_ev(y, &z).abs() <= bound + 1e-12);
                y *= 1.1;
            }
        }
    }

    #[test]
    fn output_luminance_never_decreases_with_input_luminance_for_every_slider_combination() {
        // Tính đơn điệu của đường cong độ sáng tổng hợp ở ±100 (spec mục 4, 3).
        for z in all_zone_combos() {
            let mut prev = 0.0f64;
            let mut y = 1e-5;
            while y < 100.0 {
                let out = y * 2f64.powf(zone_ev(y, &z));
                assert!(out >= prev - 1e-15, "không đơn điệu tại y={y}, zones={z:?}: {out} < {prev}");
                prev = out;
                y *= 1.0005;
            }
        }
    }

    #[test]
    fn tone_space_names_roundtrip() {
        for s in [ToneSpace::OklabL, ToneSpace::PerChannelSrgb] {
            assert_eq!(ToneSpace::from_name(s.name()), Some(s));
        }
        assert_eq!(ToneSpace::from_name("khác"), None);
    }

    #[test]
    fn smoothstep_basics() {
        assert_eq!(smoothstep(0.0, 1.0, -1.0), 0.0);
        assert_eq!(smoothstep(0.0, 1.0, 2.0), 1.0);
        assert!(close(smoothstep(0.0, 1.0, 0.5), 0.5, 1e-15));
    }

    #[test]
    fn contrast_curve_properties_for_both_spaces() {
        for space in [ToneSpace::OklabL, ToneSpace::PerChannelSrgb] {
            let m = pivot(space);
            assert!(m > 0.0 && m < 1.0);
            for slider in [-100.0, -50.0, 0.0, 30.0, 100.0] {
                let g = contrast_gain(slider);
                assert!(close(tone_f(0.0, m, g), 0.0, 1e-15) && close(tone_f(1.0, m, g), 1.0, 1e-15));
                assert!(close(tone_f(m, m, g), m, 1e-12), "f(m)=m, slider={slider}");
                let mut prev = -1.0;
                for i in 0..=1000 {
                    let y = tone_f(i as f64 / 1000.0, m, g);
                    assert!(y >= prev, "không đơn điệu, slider={slider}");
                    prev = y;
                }
                // ngoài [0,1] giữ độ dốc 1
                assert_eq!(tone_f(1.7, m, g), 1.7);
                assert_eq!(tone_f(-0.3, m, g), -0.3);
            }
            assert_eq!(contrast_gain(0.0), 1.0);
            for i in 0..=100 {
                let x = i as f64 / 100.0;
                assert!(close(tone_f(x, m, 1.0), x, 1e-12), "g=1 phải là phép đồng nhất");
            }
            // contrast dương làm tối vùng dưới điểm trụ và sáng vùng trên điểm trụ
            let g = contrast_gain(100.0);
            assert!(tone_f(m * 0.5, m, g) < m * 0.5 && tone_f(m + (1.0 - m) * 0.5, m, g) > m + (1.0 - m) * 0.5);
        }
    }

    #[test]
    fn pivot_values_match_definitions() {
        assert!(close(pivot(ToneSpace::OklabL), 0.18f64.cbrt(), 1e-15));
        assert!(close(pivot(ToneSpace::PerChannelSrgb), srgb_encode(0.18), 1e-15));
        // xám 18 % tuyến tính có L của Oklab bằng cbrt(0.18) (hàng của M2 cộng bằng 1)
        let lab = rec2020_to_oklab([0.18, 0.18, 0.18]);
        assert!(close(lab[0], pivot(ToneSpace::OklabL), 1e-6), "{}", lab[0]);
    }

    #[test]
    fn no_contrast_and_no_curve_returns_the_input() {
        for space in [ToneSpace::OklabL, ToneSpace::PerChannelSrgb] {
            let rgb = [0.3, 0.1, 5.0];
            assert_eq!(apply_tone(rgb, space, None, None), rgb);
        }
    }

    #[test]
    fn variant_a_keeps_oklab_a_and_b_and_changes_only_lightness() {
        let g = contrast_gain(80.0);
        for rgb in [[0.1, 0.3, 0.2], [0.5, 0.2, 0.1], [0.05, 0.04, 0.3]] {
            let before = rec2020_to_oklab(rgb);
            let after = rec2020_to_oklab(apply_tone(rgb, ToneSpace::OklabL, Some(g), None));
            assert!(close(before[1], after[1], 1e-9) && close(before[2], after[2], 1e-9), "{rgb:?}");
            assert!(!close(before[0], after[0], 1e-6), "L phải đổi: {rgb:?}");
        }
    }

    #[test]
    fn variant_b_keeps_neutral_gray_neutral() {
        let g = contrast_gain(100.0);
        let table = curve::build_table(&[[0.0, 0.0], [0.3, 0.2], [0.7, 0.85], [1.0, 1.0]]);
        for v in [0.01, 0.18, 0.5, 0.9] {
            let o = apply_tone([v, v, v], ToneSpace::PerChannelSrgb, Some(g), Some(&table));
            assert!(close(o[0], o[1], 1e-9) && close(o[1], o[2], 1e-9), "{o:?}");
        }
    }

    #[test]
    fn values_outside_the_unit_range_are_not_clipped() {
        let g = contrast_gain(100.0);
        // HDR sáng: L của Oklab lớn hơn 1 nên phương án A giữ nguyên
        let rgb = [8.0, 6.0, 5.0];
        let o = apply_tone(rgb, ToneSpace::OklabL, Some(g), None);
        for c in 0..3 {
            assert!(o[c].is_finite() && close(o[c], rgb[c], 1e-9), "{o:?}");
        }
        // phương án B: kênh sRGB mã hóa lớn hơn 1 giữ độ dốc 1 nên vẫn rất lớn, hữu hạn, không bị cắt về 1
        let ob = apply_tone(rgb, ToneSpace::PerChannelSrgb, Some(g), None);
        assert!(ob.iter().all(|v| v.is_finite() && *v > 1.0), "{ob:?}");
        // âm
        let neg = apply_tone([-0.05, 0.3, 0.2], ToneSpace::PerChannelSrgb, Some(g), None);
        assert!(neg.iter().all(|v| v.is_finite()));
    }
}
```

- [ ] **Bước 3: Thay `crates/edp-engine/src/reference/mod.rs` bằng bản cuối** (chuỗi tham chiếu: cân bằng trắng, phơi sáng, vùng tông, contrast và đường cong, LUT, đầu ra; giữ nguyên 8 test của GĐ1a).

```rust
//! Bản tham chiếu CPU f64 của chuỗi phép GĐ1a và GĐ1b1. Viết độc lập với shader để có kiểm tra tuyệt đối.
//! Thứ tự theo docs/specs/recipe-theme.md mục 2: cân bằng trắng -> phơi sáng -> vùng tông -> contrast và đường cong
//! -> LUT 3D -> biến đổi đầu ra.
pub mod color;
pub mod curve;
pub mod lut;
pub mod tone;
pub mod wb;

use crate::params::WB_REFERENCE_KELVIN;
use color::*;
use edp_core::recipe::WbMode;
use edp_core::{ImageBuf, Recipe};
use lut::Lut3D;
use tone::{ToneSpace, Zones};

/// Dữ liệu đã chuẩn bị từ Recipe: ma trận cân bằng trắng, bảng đường cong, LUT. Dùng chung cho CPU và GPU.
/// Mỗi phép chỉ có mặt (Some) khi nó thật sự đổi ảnh, để Recipe mặc định cho kết quả giống hệt GĐ1a.
pub struct Prepared<'a> {
    pub wb: Option<Mat3>,
    pub exposure_ev: f64,
    pub zones: Option<Zones>,
    pub contrast_g: Option<f64>,
    pub curve_table: Option<Vec<f64>>,
    pub tone_space: ToneSpace,
    pub lut: Option<(&'a Lut3D, f64)>, // (LUT, intensity 0..1)
}

/// Chuẩn bị với phương án không gian mặc định (A, Oklab L), như GĐ1a.
pub fn prepare<'a>(recipe: &Recipe, lut: Option<&'a Lut3D>) -> Result<Prepared<'a>, String> {
    prepare_with(recipe, lut, ToneSpace::OklabL)
}

pub fn prepare_with<'a>(recipe: &Recipe, lut: Option<&'a Lut3D>, tone_space: ToneSpace) -> Result<Prepared<'a>, String> {
    recipe.validate()?;
    let curve_table = recipe.tone.curve.as_ref().map(|c| curve::build_table(&c.points));
    let lut = match (&recipe.lut, lut) {
        (Some(l), Some(t)) => Some((t, l.intensity / 100.0)),
        (Some(_), None) => return Err("Recipe có lut nhưng không có dữ liệu LUT".into()),
        (None, _) => None,
    };
    let w = &recipe.base.wb;
    let wb = if w.mode == WbMode::Manual && (w.kelvin != WB_REFERENCE_KELVIN || w.tint != 0.0) {
        Some(wb::wb_matrix(w.kelvin, w.tint))
    } else {
        None
    };
    let t = &recipe.tone;
    let zones = Zones { shadows: t.shadows / 100.0, highlights: t.highlights / 100.0, whites: t.whites / 100.0, blacks: t.blacks / 100.0 };
    let zones = if zones.is_zero() { None } else { Some(zones) };
    let contrast_g = if t.contrast != 0.0 { Some(tone::contrast_gain(t.contrast)) } else { None };
    Ok(Prepared { wb, exposure_ev: recipe.base.exposure, zones, contrast_g, curve_table, tone_space, lut })
}

/// Render một pixel: đầu vào linear Rec.2020, đầu ra sRGB mã hóa đã cắt về [0,1].
pub fn render_pixel(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    let mut rgb: Vec3 = [rgb_in[0] as f64, rgb_in[1] as f64, rgb_in[2] as f64];
    // 1. cân bằng trắng
    if let Some(m) = &p.wb {
        rgb = mat_vec(m, &rgb);
    }
    // 2. phơi sáng
    if p.exposure_ev != 0.0 {
        let k = 2f64.powf(p.exposure_ev);
        rgb = [rgb[0] * k, rgb[1] * k, rgb[2] * k];
    }
    // 3. vùng tông
    if let Some(z) = &p.zones {
        rgb = tone::apply_zones(rgb, z);
    }
    // 4. contrast rồi đường cong, theo phương án không gian đã chọn
    rgb = tone::apply_tone(rgb, p.tone_space, p.contrast_g, p.curve_table.as_deref());
    // 7. LUT 3D trong không gian sRGB mã hóa; P2: cắt từng kênh về [0,1] trước khi tra
    if let Some((lut, k)) = &p.lut {
        let s = mat_vec(&rec2020_to_srgb(), &rgb);
        let enc = [srgb_encode(s[0].clamp(0.0, 1.0)), srgb_encode(s[1].clamp(0.0, 1.0)), srgb_encode(s[2].clamp(0.0, 1.0))];
        let l = lut.sample_tetra(enc);
        let mixed = [enc[0] * (1.0 - k) + l[0] * k, enc[1] * (1.0 - k) + l[1] * k, enc[2] * (1.0 - k) + l[2] * k];
        let lin = [srgb_decode(mixed[0]), srgb_decode(mixed[1]), srgb_decode(mixed[2])];
        rgb = mat_vec(&srgb_to_rec2020(), &lin);
    }
    // 9. biến đổi đầu ra: sang sRGB, mã hóa, cắt
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    [srgb_encode(s[0]).clamp(0.0, 1.0), srgb_encode(s[1]).clamp(0.0, 1.0), srgb_encode(s[2]).clamp(0.0, 1.0)]
}

/// Render cả vùng (x, y, w, h) của ảnh; đầu ra là ImageBuf kích thước (w, h) với sRGB mã hóa.
pub fn render_region(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
    render_region_with(recipe, lut, image, x, y, w, h, ToneSpace::OklabL)
}

#[allow(clippy::too_many_arguments)]
pub fn render_region_with(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32, tone_space: ToneSpace) -> Result<ImageBuf, String> {
    if x + w > image.width || y + h > image.height {
        return Err(format!("vùng ({x},{y},{w},{h}) vượt ảnh {}x{}", image.width, image.height));
    }
    let prep = prepare_with(recipe, lut, tone_space)?;
    let mut out = ImageBuf::zeros(w, h);
    for j in 0..h {
        for i in 0..w {
            let o = render_pixel(&prep, image.pixel(x + i, y + j));
            out.set_pixel(i, j, [o[0] as f32, o[1] as f32, o[2] as f32]);
        }
    }
    Ok(out)
}

pub fn render(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
    render_region(recipe, lut, image, 0, 0, image.width, image.height)
}

pub fn render_with_space(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, tone_space: ToneSpace) -> Result<ImageBuf, String> {
    render_region_with(recipe, lut, image, 0, 0, image.width, image.height, tone_space)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(json: &str) -> Recipe {
        Recipe::from_json(json).unwrap()
    }

    #[test]
    fn neutral_recipe_is_srgb_encode_of_converted_input() {
        let img = ImageBuf::new(1, 1, vec![0.18, 0.18, 0.18]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        // xám trung tính Rec.2020 -> xám sRGB: mỗi kênh = encode(0.18)
        let e = srgb_encode(0.18) as f32;
        for c in 0..3 {
            assert!((o.data[c] - e).abs() < 1e-6, "{:?}", o.data);
        }
    }

    #[test]
    fn exposure_plus_one_stop_doubles_linear_value() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        let o = render(&r(r#"{"base":{"exposure":1}}"#), None, &img).unwrap();
        assert!((o.data[0] as f64 - srgb_encode(0.2)).abs() < 1e-6);
    }

    #[test]
    fn diagonal_curve_does_not_change_result() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.9, 0.3]).unwrap();
        let a = render(&r("{}"), None, &img).unwrap();
        let b = render(&r(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}}}"#), None, &img).unwrap();
        for i in 0..a.data.len() {
            assert!((a.data[i] - b.data[i]).abs() < 1e-5, "i={i}");
        }
    }

    #[test]
    fn identity_lut_at_any_intensity_does_not_change_in_gamut_result() {
        let lut = Lut3D::identity(33);
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.3, 0.3]).unwrap();
        let base = render(&r("{}"), None, &img).unwrap();
        for k in [0, 50, 100] {
            let j = format!(r#"{{"lut":{{"id":"id.cube","intensity":{k}}}}}"#);
            let o = render(&r(&j), Some(&lut), &img).unwrap();
            for i in 0..base.data.len() {
                assert!((base.data[i] - o.data[i]).abs() < 1e-5, "k={k} i={i}: {} vs {}", base.data[i], o.data[i]);
            }
        }
    }

    #[test]
    fn lut_intensity_zero_equals_no_lut_and_hundred_equals_full() {
        // LUT đảo kênh (r<->b) để thấy khác biệt rõ.
        let size = 5;
        let mut lut = Lut3D::identity(size);
        for b in 0..size {
            for g in 0..size {
                for rr in 0..size {
                    let s = (size - 1) as f64;
                    let i = ((b * size + g) * size + rr) * 3;
                    lut.data[i..i + 3].copy_from_slice(&[b as f64 / s, g as f64 / s, rr as f64 / s]);
                }
            }
        }
        let img = ImageBuf::new(1, 1, vec![0.3, 0.2, 0.1]).unwrap();
        let none = render(&r("{}"), None, &img).unwrap();
        let z = render(&r(r#"{"lut":{"id":"x","intensity":0}}"#), Some(&lut), &img).unwrap();
        let full = render(&r(r#"{"lut":{"id":"x","intensity":100}}"#), Some(&lut), &img).unwrap();
        let half = render(&r(r#"{"lut":{"id":"x","intensity":50}}"#), Some(&lut), &img).unwrap();
        for c in 0..3 {
            assert!((none.data[c] - z.data[c]).abs() < 1e-5);
        }
        assert!((full.data[0] - none.data[2]).abs() < 0.02 && (full.data[2] - none.data[0]).abs() < 0.02, "{:?} {:?}", full.data, none.data);
        assert!(half.data[0] > full.data[0].min(none.data[0]) - 1e-3 && half.data[0] < full.data[0].max(none.data[0]) + 1e-3);
    }

    #[test]
    fn output_is_clamped_to_unit_interval() {
        let img = ImageBuf::new(1, 1, vec![5.0, -0.3, 0.2]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        for c in 0..3 {
            assert!((0.0..=1.0).contains(&o.data[c]), "{:?}", o.data);
        }
    }

    #[test]
    fn region_render_equals_slice_of_full_render() {
        let mut data = Vec::new();
        for i in 0..(7 * 5) {
            let v = (i as f32) / 35.0;
            data.extend_from_slice(&[v, 1.0 - v, (v * 3.0).fract()]);
        }
        let img = ImageBuf::new(7, 5, data).unwrap();
        let rc = r(r#"{"base":{"exposure":0.5},"tone":{"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 2, 1, 4, 3).unwrap();
        for j in 0..3 {
            for i in 0..4 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 2, j + 1));
            }
        }
        assert!(render_region(&rc, None, &img, 5, 0, 4, 1).is_err());
    }

    #[test]
    fn lut_required_when_recipe_has_lut() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        assert!(render(&r(r#"{"lut":{"id":"x"}}"#), None, &img).is_err());
    }
}
```

- [ ] **Bước 4: Chạy test, kỳ vọng ĐẠT.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --lib 2>&1 | grep -E "^error|^warning|running|test result"
```

Kỳ vọng: `59 passed` (46 cộng 13 của `reference::tone`), không cảnh báo.
- [ ] **Bước 5: Chạy lại test GPU của GĐ1a** (vẫn dùng shader cũ; Recipe mặc định phải cho kết quả cũ):

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --test gpu_parity --test golden -- --nocapture --test-threads=1 2>&1 | grep -E "so sánh golden|ΔE2000 tối đa|test result"
```

Kỳ vọng: `golden` và `gpu_parity` đạt; `180 so sánh golden, ΔE2000 tối đa 0.091163, lệch 8-bit tối đa 1`.
- [ ] **Bước 6: Báo cáo Task 3** (trạng thái, đầu ra Bước 1, 4, 5).

---
### Task 4: Shader hợp nhất mở rộng và `Renderer`

**Spec:** mục 3.7. **Phụ thuộc:** Task 3. **Files:** thay `crates/edp-engine/src/shader.rs` và `crates/edp-engine/src/render.rs` bằng bản cuối.

**Interfaces:**
- Produces: `shader::{OpSig, build}` (`OpSig::none()`; thêm cờ `wb`, `zones`, `contrast`, `tone_space`); `Renderer.tone_space: ToneSpace` (công khai, mặc định `OklabL`); `Params` uniform 112 byte (thêm ma trận cân bằng trắng, bốn thanh vùng tông, gain và điểm trụ của contrast).
- Tham số thẩm mỹ và ma trận được in vào WGSL từ `params` và `reference::color` (một nguồn duy nhất cho CPU và GPU).

- [ ] **Bước 1: Thay `crates/edp-engine/src/shader.rs`.**

```rust
//! Dựng mã WGSL cho một chuỗi phép. Mỗi phép là một đoạn trong một entry point duy nhất, giá trị giữ ở f32 trong
//! thanh ghi giữa các phép (không cắt giữa các giai đoạn, color-pipeline.md mục 1.3). Hằng số ma trận lấy từ
//! `reference::color` (cùng một nguồn số liệu) và in ra với độ chính xác f32; tham số thẩm mỹ lấy từ `params`.
use crate::params::*;
use crate::reference::color::*;
use crate::reference::tone::ToneSpace;

/// Chữ ký các phép có mặt; dùng làm khóa cache pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OpSig {
    pub wb: bool,
    pub exposure: bool,
    pub zones: bool,
    pub contrast: bool,
    pub curve: bool,
    pub lut: bool,
    /// Chỉ có nghĩa khi `contrast` hoặc `curve`; khi không có cả hai luôn là `OklabL` để không nhân đôi pipeline.
    pub tone_space: ToneSpace,
}

impl OpSig {
    /// Chữ ký không có phép nào (chỉ biến đổi đầu ra).
    pub fn none() -> OpSig {
        OpSig { wb: false, exposure: false, zones: false, contrast: false, curve: false, lut: false, tone_space: ToneSpace::OklabL }
    }
}

fn f(v: f64) -> String {
    format!("{:?}", v as f32)
}

fn rows(name: &str, m: &Mat3) -> String {
    let mut s = String::new();
    for (i, r) in m.iter().enumerate() {
        s.push_str(&format!("const {name}_R{i}: vec3<f32> = vec3<f32>({}, {}, {});\n", f(r[0]), f(r[1]), f(r[2])));
    }
    s
}

fn zone_consts(prefix: &str, z: &Zone) -> String {
    format!("const {prefix}_LO: f32 = {};\nconst {prefix}_HI: f32 = {};\nconst {prefix}_R: f32 = {};\n", f(z.lo), f(z.hi), f(z.range_ev))
}

pub fn build(sig: OpSig) -> String {
    let m_2020_lms = rec2020_to_lms();
    let m_lms_2020 = mat_inv(&m_2020_lms);
    let m_2020_srgb = rec2020_to_srgb();
    let m_srgb_2020 = srgb_to_rec2020();
    let y_row = rec2020_to_xyz()[1];
    let mut s = String::new();
    s.push_str(&rows("M_2020_LMS", &m_2020_lms));
    s.push_str(&rows("M_LMS_2020", &m_lms_2020));
    s.push_str(&rows("M_LAB_FROM_LMSP", &OKLAB_M2));
    s.push_str(&rows("M_LMSP_FROM_LAB", &mat_inv(&OKLAB_M2)));
    s.push_str(&rows("M_2020_SRGB", &m_2020_srgb));
    s.push_str(&rows("M_SRGB_2020", &m_srgb_2020));
    s.push_str(&format!("const Y_ROW: vec3<f32> = vec3<f32>({}, {}, {});\n", f(y_row[0]), f(y_row[1]), f(y_row[2])));
    s.push_str(&format!("const MID_GRAY: f32 = {};\n", f(MID_GRAY)));
    s.push_str(&zone_consts("SH", &SHADOWS));
    s.push_str(&zone_consts("HI", &HIGHLIGHTS));
    s.push_str(&zone_consts("WH", &WHITES));
    s.push_str(&zone_consts("BL", &BLACKS));
    s.push_str(
        r#"
struct Params {
    region: vec4<u32>,   // x, y, w, h của vùng cần render trong ảnh nguồn
    exposure: f32,       // EV
    lut_intensity: f32,  // 0..1
    lut_size: u32,
    curve_n: u32,
    wb0: vec4<f32>,      // ba hàng của ma trận cân bằng trắng (Rec.2020 -> Rec.2020)
    wb1: vec4<f32>,
    wb2: vec4<f32>,
    zones: vec4<f32>,    // shadows, highlights, whites, blacks (slider / 100)
    tone: vec4<f32>,     // x: gain contrast g, y: điểm trụ m
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba16float, write>;
@group(0) @binding(2) var<uniform> P: Params;
@group(0) @binding(3) var<storage, read> curve_tab: array<f32>;
@group(0) @binding(4) var<storage, read> lut_tab: array<f32>;

fn mulm(r0: vec3<f32>, r1: vec3<f32>, r2: vec3<f32>, v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(r0, v), dot(r1, v), dot(r2, v));
}

fn srgb_encode(v: f32) -> f32 {
    let a = abs(v);
    let s = select(1.0, -1.0, v < 0.0);
    if (a > 0.0031308) {
        return s * (1.055 * pow(a, 1.0 / 2.4) - 0.055);
    }
    return 12.92 * v;
}

fn srgb_decode(v: f32) -> f32 {
    let a = abs(v);
    let s = select(1.0, -1.0, v < 0.0);
    if (a <= 0.04045) {
        return v / 12.92;
    }
    return s * pow((a + 0.055) / 1.055, 2.4);
}

fn cbrt_s(x: f32) -> f32 {
    let a = abs(x);
    if (a < 1.0e-30) {
        return 0.0;
    }
    return select(1.0, -1.0, x < 0.0) * pow(a, 1.0 / 3.0);
}

fn to_oklab(rgb: vec3<f32>) -> vec3<f32> {
    let lms = mulm(M_2020_LMS_R0, M_2020_LMS_R1, M_2020_LMS_R2, rgb);
    let lp = vec3<f32>(cbrt_s(lms.x), cbrt_s(lms.y), cbrt_s(lms.z));
    return mulm(M_LAB_FROM_LMSP_R0, M_LAB_FROM_LMSP_R1, M_LAB_FROM_LMSP_R2, lp);
}

fn from_oklab(lab: vec3<f32>) -> vec3<f32> {
    let lp = mulm(M_LMSP_FROM_LAB_R0, M_LMSP_FROM_LAB_R1, M_LMSP_FROM_LAB_R2, lab);
    let lms = lp * lp * lp;
    return mulm(M_LMS_2020_R0, M_LMS_2020_R1, M_LMS_2020_R2, lms);
}

fn curve_lookup(l: f32) -> f32 {
    let c = clamp(l, 0.0, 1.0);
    let n = P.curve_n;
    let t = c * f32(n - 1u);
    let i0 = min(u32(floor(t)), n - 2u);
    let fr = t - f32(i0);
    return curve_tab[i0] * (1.0 - fr) + curve_tab[i0 + 1u] * fr + (l - c);
}

fn zone_ev(y: f32) -> f32 {
    let u = log2(max(y, 1.0e-6) / MID_GRAY);
    return SH_R * P.zones.x * (1.0 - smoothstep(SH_LO, SH_HI, u))
         + HI_R * P.zones.y * smoothstep(HI_LO, HI_HI, u)
         + WH_R * P.zones.z * smoothstep(WH_LO, WH_HI, u)
         + BL_R * P.zones.w * (1.0 - smoothstep(BL_LO, BL_HI, u));
}

fn tone_f(x: f32, m: f32, g: f32) -> f32 {
    if (x <= 0.0 || x >= 1.0) {
        return x;
    }
    if (x < m) {
        return m * pow(x / m, g);
    }
    return 1.0 - (1.0 - m) * pow((1.0 - x) / (1.0 - m), g);
}

fn lut_at(r: u32, g: u32, b: u32) -> vec3<f32> {
    let i = ((b * P.lut_size + g) * P.lut_size + r) * 3u;
    return vec3<f32>(lut_tab[i], lut_tab[i + 1u], lut_tab[i + 2u]);
}

fn lut_tetra(rgb: vec3<f32>) -> vec3<f32> {
    let n = P.lut_size;
    let s = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)) * f32(n - 1u);
    let i0 = min(vec3<u32>(floor(s)), vec3<u32>(n - 2u));
    let fv = s - vec3<f32>(i0);
    let r = i0.x;
    let g = i0.y;
    let b = i0.z;
    let c000 = lut_at(r, g, b);
    let c100 = lut_at(r + 1u, g, b);
    let c010 = lut_at(r, g + 1u, b);
    let c001 = lut_at(r, g, b + 1u);
    let c110 = lut_at(r + 1u, g + 1u, b);
    let c101 = lut_at(r + 1u, g, b + 1u);
    let c011 = lut_at(r, g + 1u, b + 1u);
    let c111 = lut_at(r + 1u, g + 1u, b + 1u);
    let fr = fv.x;
    let fg = fv.y;
    let fb = fv.z;
    var o: vec3<f32>;
    if (fr >= fg) {
        if (fg >= fb) {
            o = c000 + fr * (c100 - c000) + fg * (c110 - c100) + fb * (c111 - c110);
        } else if (fr >= fb) {
            o = c000 + fr * (c100 - c000) + fb * (c101 - c100) + fg * (c111 - c101);
        } else {
            o = c000 + fb * (c001 - c000) + fr * (c101 - c001) + fg * (c111 - c101);
        }
    } else if (fr >= fb) {
        o = c000 + fg * (c010 - c000) + fr * (c110 - c010) + fb * (c111 - c110);
    } else if (fg >= fb) {
        o = c000 + fg * (c010 - c000) + fb * (c011 - c010) + fr * (c111 - c011);
    } else {
        o = c000 + fb * (c001 - c000) + fg * (c011 - c001) + fr * (c111 - c011);
    }
    return o;
}
"#,
    );
    // contrast rồi đường cong trên một giá trị tông (chỉ khi có ít nhất một trong hai)
    if sig.contrast || sig.curve {
        s.push_str("\nfn tone_value(x: f32) -> f32 {\n    var v = x;\n");
        if sig.contrast {
            s.push_str("    v = tone_f(v, P.tone.y, P.tone.x);\n");
        }
        if sig.curve {
            s.push_str("    v = curve_lookup(v);\n");
        }
        s.push_str("    return v;\n}\n");
    }
    s.push_str(
        r#"
@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= P.region.z || gid.y >= P.region.w) {
        return;
    }
    let px = vec2<i32>(i32(P.region.x + gid.x), i32(P.region.y + gid.y));
    var rgb = textureLoad(src, px, 0).rgb;
"#,
    );
    if sig.wb {
        s.push_str("    rgb = mulm(P.wb0.xyz, P.wb1.xyz, P.wb2.xyz, rgb);\n");
    }
    if sig.exposure {
        s.push_str("    rgb = rgb * exp2(P.exposure);\n");
    }
    if sig.zones {
        s.push_str("    rgb = rgb * exp2(zone_ev(dot(Y_ROW, rgb)));\n");
    }
    if sig.contrast || sig.curve {
        match sig.tone_space {
            ToneSpace::OklabL => s.push_str(
                "    {\n        var lab = to_oklab(rgb);\n        lab.x = tone_value(lab.x);\n        rgb = from_oklab(lab);\n    }\n",
            ),
            ToneSpace::PerChannelSrgb => s.push_str(
                r#"    {
        let sl = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
        let e = vec3<f32>(tone_value(srgb_encode(sl.x)), tone_value(srgb_encode(sl.y)), tone_value(srgb_encode(sl.z)));
        let lin = vec3<f32>(srgb_decode(e.x), srgb_decode(e.y), srgb_decode(e.z));
        rgb = mulm(M_SRGB_2020_R0, M_SRGB_2020_R1, M_SRGB_2020_R2, lin);
    }
"#,
            ),
        }
    }
    if sig.lut {
        s.push_str(
            r#"    {
        let sl = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
        let enc = vec3<f32>(srgb_encode(clamp(sl.x, 0.0, 1.0)), srgb_encode(clamp(sl.y, 0.0, 1.0)), srgb_encode(clamp(sl.z, 0.0, 1.0)));
        let l = lut_tetra(enc);
        let k = P.lut_intensity;
        let mixed = enc * (1.0 - k) + l * k;
        let lin = vec3<f32>(srgb_decode(mixed.x), srgb_decode(mixed.y), srgb_decode(mixed.z));
        rgb = mulm(M_SRGB_2020_R0, M_SRGB_2020_R1, M_SRGB_2020_R2, lin);
    }
"#,
        );
    }
    s.push_str(
        r#"    let so = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    let oc = clamp(vec3<f32>(srgb_encode(so.x), srgb_encode(so.y), srgb_encode(so.z)), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(oc, 1.0));
}
"#,
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_only_requested_ops() {
        let none = build(OpSig::none());
        assert!(!none.contains("exp2(P.exposure)") && !none.contains("tone_value(lab.x)") && !none.contains("lut_tetra(enc)"));
        assert!(!none.contains("mulm(P.wb0") && !none.contains("zone_ev(dot"));
        let all = build(OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, tone_space: ToneSpace::OklabL });
        let pos = |needle: &str| all.find(needle).unwrap_or_else(|| panic!("thiếu {needle}"));
        let (w, e, z, c, l) = (pos("mulm(P.wb0"), pos("exp2(P.exposure)"), pos("exp2(zone_ev(dot"), pos("tone_value(lab.x)"), pos("lut_tetra(enc)"));
        // thứ tự: cân bằng trắng, phơi sáng, vùng tông, contrast và đường cong, LUT (recipe-theme.md mục 2)
        assert!(w < e && e < z && z < c && c < l);
    }

    #[test]
    fn tone_value_has_only_requested_stages_in_order() {
        let both = build(OpSig { contrast: true, curve: true, ..OpSig::none() });
        let (a, b) = (both.find("tone_f(v, P.tone.y, P.tone.x)").unwrap(), both.find("curve_lookup(v)").unwrap());
        assert!(a < b, "contrast phải trước đường cong");
        let only_curve = build(OpSig { curve: true, ..OpSig::none() });
        assert!(!only_curve.contains("tone_f(v, P.tone.y"));
        let only_contrast = build(OpSig { contrast: true, ..OpSig::none() });
        assert!(!only_contrast.contains("curve_lookup(v)"));
    }

    #[test]
    fn tone_space_selects_the_code_path() {
        let a = build(OpSig { contrast: true, ..OpSig::none() });
        assert!(a.contains("tone_value(lab.x)") && !a.contains("tone_value(srgb_encode(sl.x))"));
        let b = build(OpSig { contrast: true, tone_space: ToneSpace::PerChannelSrgb, ..OpSig::none() });
        assert!(b.contains("tone_value(srgb_encode(sl.x))") && !b.contains("tone_value(lab.x)"));
    }

    #[test]
    fn matrices_and_parameters_are_printed_as_f32_literals() {
        let s = build(OpSig::none());
        assert!(s.contains("const M_2020_SRGB_R0: vec3<f32> = vec3<f32>("));
        assert!(s.contains("const SH_LO: f32 = -5.0;") && s.contains("const MID_GRAY: f32 = 0.18;"));
        assert!(!s.contains("NaN") && !s.contains("inf"));
    }
}
```

- [ ] **Bước 2: Thay `crates/edp-engine/src/render.rs`** (đã gồm hàm `flush` của GĐ1a).

```rust
//! Render bằng wgpu: một compute pass hợp nhất cho mỗi vùng (tile). Ảnh vào/ra là texture `rgba16float`
//! (ADR-005: lưu f16, tính f32 trong shader). Không dùng `shader-f16`.
use crate::gpu::{AdapterSelector, Gpu};
use crate::reference::tone::{self, ToneSpace};
use crate::reference::{self, lut::Lut3D};
use crate::shader::{self, OpSig};
use edp_core::{ImageBuf, Recipe};
use std::borrow::Cow;
use std::collections::HashMap;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    region: [u32; 4],
    exposure: f32,
    lut_intensity: f32,
    lut_size: u32,
    curve_n: u32,
    wb: [[f32; 4]; 3],
    zones: [f32; 4],
    tone: [f32; 4],
}

struct Pipeline {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

/// Ảnh nguồn đã tải lên GPU (linear Rec.2020, f16).
pub struct GpuImage {
    texture: wgpu::Texture,
    pub width: u32,
    pub height: u32,
}

/// Kết quả một lần dispatch (sRGB mã hóa, f16), chưa đọc về CPU.
pub struct GpuOutput {
    texture: wgpu::Texture,
    pub width: u32,
    pub height: u32,
}

pub struct Renderer {
    pub gpu: Gpu,
    /// Phương án không gian cho contrast và đường cong; chỉ dùng trong giai đoạn so sánh A/B (spec GĐ1b1 mục 3.6).
    pub tone_space: ToneSpace,
    pipelines: HashMap<OpSig, Pipeline>,
}

fn align_up(v: u32, a: u32) -> u32 {
    v.div_ceil(a) * a
}

impl Renderer {
    pub async fn new(selector: &AdapterSelector) -> Result<Renderer, String> {
        Ok(Renderer { gpu: Gpu::request(selector).await?, tone_space: ToneSpace::OklabL, pipelines: HashMap::new() })
    }

    pub fn upload(&self, image: &ImageBuf) -> Result<GpuImage, String> {
        let limit = self.gpu.device.limits().max_texture_dimension_2d;
        if image.width == 0 || image.height == 0 || image.width > limit || image.height > limit {
            return Err(format!("kích thước ảnh {}x{} ngoài giới hạn texture {limit}", image.width, image.height));
        }
        let extent = wgpu::Extent3d { width: image.width, height: image.height, depth_or_array_layers: 1 };
        let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("edp-src"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let bits = image.to_rgba_f16_bits();
        self.gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&bits),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(image.width * 8), rows_per_image: Some(image.height) },
            extent,
        );
        Ok(GpuImage { texture, width: image.width, height: image.height })
    }

    fn pipeline(&mut self, sig: OpSig) -> &Pipeline {
        if !self.pipelines.contains_key(&sig) {
            let device = &self.gpu.device;
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("edp-shader"),
                source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader::build(sig))),
            });
            let storage = |binding: u32| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            };
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("edp-bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::StorageTexture {
                            access: wgpu::StorageTextureAccess::WriteOnly,
                            format: wgpu::TextureFormat::Rgba16Float,
                            view_dimension: wgpu::TextureViewDimension::D2,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    storage(3),
                    storage(4),
                ],
            });
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("edp-pl"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("edp-pipeline"),
                layout: Some(&pl),
                module: &module,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });
            self.pipelines.insert(sig, Pipeline { pipeline, layout });
        }
        &self.pipelines[&sig]
    }

    fn storage_buffer(&self, label: &str, data: &[f32]) -> wgpu::Buffer {
        // buffer storage không được rỗng: dùng 4 phần tử 0 khi không có dữ liệu
        let dummy = [0.0f32; 4];
        let data = if data.is_empty() { &dummy[..] } else { data };
        let buf = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (data.len() * 4) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.gpu.queue.write_buffer(&buf, 0, bytemuck::cast_slice(data));
        buf
    }

    /// Gửi lệnh render vùng (x, y, w, h) của `src`. Không chờ GPU xong.
    pub fn dispatch(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32) -> Result<GpuOutput, String> {
        if w == 0 || h == 0 || x + w > src.width || y + h > src.height {
            return Err(format!("vùng ({x},{y},{w},{h}) không hợp lệ với ảnh {}x{}", src.width, src.height));
        }
        let prep = reference::prepare_with(recipe, lut, self.tone_space)?;
        let has_tone = prep.contrast_g.is_some() || prep.curve_table.is_some();
        let sig = OpSig {
            wb: prep.wb.is_some(),
            exposure: prep.exposure_ev != 0.0,
            zones: prep.zones.is_some(),
            contrast: prep.contrast_g.is_some(),
            curve: prep.curve_table.is_some(),
            lut: prep.lut.is_some(),
            tone_space: if has_tone { self.tone_space } else { ToneSpace::OklabL },
        };
        let curve_f32: Vec<f32> = prep.curve_table.as_ref().map(|t| t.iter().map(|v| *v as f32).collect()).unwrap_or_default();
        let (lut_f32, lut_size, lut_k): (Vec<f32>, u32, f32) = match prep.lut {
            Some((l, k)) => (l.data.iter().map(|v| *v as f32).collect(), l.size as u32, k as f32),
            None => (Vec::new(), 0, 0.0),
        };
        let wb_rows = match &prep.wb {
            Some(m) => [
                [m[0][0] as f32, m[0][1] as f32, m[0][2] as f32, 0.0],
                [m[1][0] as f32, m[1][1] as f32, m[1][2] as f32, 0.0],
                [m[2][0] as f32, m[2][1] as f32, m[2][2] as f32, 0.0],
            ],
            None => [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
        };
        let zones = prep.zones.unwrap_or_default();
        let params = Params {
            region: [x, y, w, h],
            exposure: prep.exposure_ev as f32,
            lut_intensity: lut_k,
            lut_size,
            curve_n: curve_f32.len() as u32,
            wb: wb_rows,
            zones: [zones.shadows as f32, zones.highlights as f32, zones.whites as f32, zones.blacks as f32],
            tone: [prep.contrast_g.unwrap_or(1.0) as f32, tone::pivot(prep.tone_space) as f32, 0.0, 0.0],
        };
        let curve_buf = self.storage_buffer("edp-curve", &curve_f32);
        let lut_buf = self.storage_buffer("edp-lut", &lut_f32);
        let param_buf = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("edp-params"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.gpu.queue.write_buffer(&param_buf, 0, bytemuck::bytes_of(&params));
        let out_tex = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("edp-out"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let src_view = src.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let out_view = out_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let device = self.gpu.device.clone();
        let queue = self.gpu.queue.clone();
        let p = self.pipeline(sig);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("edp-bg"),
            layout: &p.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&src_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&out_view) },
                wgpu::BindGroupEntry { binding: 2, resource: param_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: curve_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: lut_buf.as_entire_binding() },
            ],
        });
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-enc") });
        {
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-pass"), timestamp_writes: None });
            pass.set_pipeline(&p.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
        }
        queue.submit([enc.finish()]);
        Ok(GpuOutput { texture: out_tex, width: w, height: h })
    }

    /// Chờ GPU xong mọi việc đã gửi (chỉ có nghĩa trên native; trên trình duyệt không làm gì).
    pub fn wait_idle(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = self.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        }
    }

    /// Đẩy các lệnh tải lên đang chờ và chờ GPU xong (để đo riêng thời gian tải lên; chỉ có nghĩa trên native).
    pub fn flush(&self) {
        self.gpu.queue.submit(std::iter::empty());
        self.wait_idle();
    }

    /// Đọc kết quả về CPU thành ImageBuf (sRGB mã hóa, f32 từ f16).
    pub async fn readback(&self, out: &GpuOutput) -> Result<ImageBuf, String> {
        let (w, h) = (out.width, out.height);
        let bpr = align_up(w * 8, 256);
        let buffer = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("edp-readback"),
            size: bpr as u64 * h as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-rb-enc") });
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &out.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(h) },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.gpu.queue.submit([enc.finish()]);
        let (tx, rx) = futures_channel::oneshot::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.wait_idle();
        rx.await.map_err(|_| "kênh map bị hủy".to_string())?.map_err(|e| format!("map_async lỗi: {e}"))?;
        let mut bits: Vec<u16> = Vec::with_capacity(w as usize * h as usize * 4);
        {
            let view = buffer.slice(..).get_mapped_range().map_err(|e| format!("get_mapped_range lỗi: {e}"))?;
            let bytes: &[u8] = &view;
            for row in 0..h as usize {
                let start = row * bpr as usize;
                let row_bytes = &bytes[start..start + w as usize * 8];
                bits.extend(row_bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])));
            }
        }
        buffer.unmap();
        ImageBuf::from_rgba_f16_bits(w, h, &bits)
    }

    pub async fn render_region(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
        let out = self.dispatch(recipe, lut, src, x, y, w, h)?;
        self.readback(&out).await
    }

    /// Render cả ảnh một lần.
    pub async fn render(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
        let src = self.upload(image)?;
        self.render_region(recipe, lut, &src, 0, 0, image.width, image.height).await
    }

    /// Render theo tile `tile_w` x `tile_h` rồi ghép lại (tile cuối có thể nhỏ hơn).
    pub async fn render_tiled(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, tile_w: u32, tile_h: u32) -> Result<ImageBuf, String> {
        if tile_w == 0 || tile_h == 0 {
            return Err("kích thước tile bằng 0".into());
        }
        let src = self.upload(image)?;
        let mut out = ImageBuf::zeros(image.width, image.height);
        let mut y = 0;
        while y < image.height {
            let h = tile_h.min(image.height - y);
            let mut x = 0;
            while x < image.width {
                let w = tile_w.min(image.width - x);
                let tile = self.render_region(recipe, lut, &src, x, y, w, h).await?;
                for j in 0..h {
                    for i in 0..w {
                        out.set_pixel(x + i, y + j, tile.pixel(i, j));
                    }
                }
                x += w;
            }
            y += h;
        }
        Ok(out)
    }
}
```

- [ ] **Bước 3: Chạy test, kỳ vọng ĐẠT** (không có bước RED riêng: thay tệp có sẵn).

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --lib 2>&1 | grep -E "^error|^warning|running|test result" && cargo test -p edp-engine --test gpu_parity --test golden -- --nocapture --test-threads=1 2>&1 | grep -E "so sánh golden|^backend .*: so|test result"
```

Kỳ vọng: lib `61 passed` (4 test shader thay 2); `golden` và `gpu_parity` đạt **với đúng số cũ** (`180 so sánh golden, ΔE2000 tối đa 0.091163`, mỗi backend `0.099952` và 1 bậc): mở rộng shader không được làm đổi kết quả của GĐ1a.
- [ ] **Bước 4: Báo cáo Task 4** (trạng thái, đầu ra Bước 3).

---
### Task 5: Các ca thử, test parity (b1) và golden

**Spec:** mục 4, 5 (tiêu chí 2, 3). **Phụ thuộc:** Task 4. **Files:** thay `crates/edp-engine/src/testutil.rs`, `crates/edp-engine/tests/golden.rs`, `crates/edp-engine/examples/make_golden.rs`; tạo `crates/edp-engine/tests/b1_parity.rs`; sinh `crates/edp-engine/tests/golden/*.edpg` (225 tệp).

**Interfaces:**
- Produces: `testutil::{Case, cases}`: 45 ca (12 của GĐ1a giữ tên cũ ở phương án A; 21 ca không phụ thuộc phương án; 6 ca phụ thuộc, mỗi ca tạo `_A` và `_B`). Tên ca là tên tệp golden: `<ca>__<ảnh>.edpg`.
- Test: `b1_parity` (GPU so tham chiếu CPU f64 cho mọi ca trên 3 backend; tile giống từng bit; Recipe mặc định và wb không tác dụng giống hệt Recipe rỗng; hướng của cân bằng trắng và tông trên GPU); `golden` chạy trên mọi ca.

- [ ] **Bước 1: Tạo `tests/b1_parity.rs`** (viết test trước), rồi chạy, kỳ vọng HỎNG vì chưa có `cases`:

```rust
//! GĐ1b1: so GPU với bản tham chiếu CPU f64 cho mọi ca của `cases()` (cân bằng trắng, vùng tông, contrast,
//! đường cong, cả hai phương án không gian) trên từng backend native; render theo tile; vài tính chất đo trực tiếp trên GPU.
//! Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference;
use edp_engine::testutil::*;
use edp_engine::Renderer;

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![
        ("nvidia_vulkan", AdapterSelector::nvidia_vulkan()),
        ("nvidia_dx12", AdapterSelector::nvidia_dx12()),
        ("warp", AdapterSelector::warp()),
    ]
}

#[test]
fn b1_gpu_matches_cpu_reference_for_every_case_on_every_backend() {
    let cases = cases();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        for case in &cases {
            r.tone_space = case.tone_space;
            let lut = lut_for(&case.recipe);
            for (iname, img) in golden_images() {
                let gpu = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                // tham chiếu nhận ảnh vào đã qua f16, đúng hợp đồng lưu f16 của engine (như GĐ1a)
                let cpu = reference::render_with_space(&case.recipe, lut.as_ref(), &img.quantize_f16(), case.tone_space).unwrap();
                let d = diff(&gpu, &cpu);
                if d.max_de2000 > worst_de {
                    worst_de = d.max_de2000;
                    worst_case = format!("{} / {iname}", case.name);
                }
                worst_lv = worst_lv.max(d.max_level8);
                assert!(
                    within_tolerance(&d),
                    "{bname} / {} / {iname}: max_de2000={:.5} max_level8={}",
                    case.name,
                    d.max_de2000,
                    d.max_level8
                );
            }
        }
        println!("backend {bname}: {} ca, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", cases.len());
    }
}

#[test]
fn b1_tiled_render_is_bit_identical_to_whole_render_for_every_case() {
    let img = noise(100, 60, 0.0, 1.5, 21);
    let cases = cases();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for case in &cases {
            r.tone_space = case.tone_space;
            let lut = lut_for(&case.recipe);
            let whole = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
            for (tw, th) in [(37u32, 23u32), (100, 7)] {
                let tiled = pollster::block_on(r.render_tiled(&case.recipe, lut.as_ref(), &img, tw, th)).unwrap();
                assert_eq!(tiled.data, whole.data, "{bname} / {} / tile {tw}x{th} khác render nguyên ảnh", case.name);
            }
        }
    }
}

#[test]
fn b1_default_and_noop_wb_recipes_are_bit_identical_to_the_plain_render() {
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let all = cases();
    let get = |n: &str| all.iter().find(|c| c.name == n).unwrap().recipe.clone();
    for (iname, img) in golden_images() {
        let plain = pollster::block_on(r.render(&get("neutral"), None, &img)).unwrap();
        for name in ["wb_manual_ref", "wb_as_shot_ignored"] {
            let o = pollster::block_on(r.render(&get(name), None, &img)).unwrap();
            assert_eq!(o.data, plain.data, "{name} / {iname} phải giống hệt Recipe rỗng");
        }
    }
}

#[test]
fn b1_gpu_white_balance_and_tone_directions() {
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let all = cases();
    let get = |n: &str| all.iter().find(|c| c.name == n).unwrap().recipe.clone();
    let ramp = gray_ramp(128, 4);
    let mid = |img: &edp_core::ImageBuf| img.pixel(80, 1);
    let neutral = pollster::block_on(r.render(&get("neutral"), None, &ramp)).unwrap();
    let cool = pollster::block_on(r.render(&get("wb_k3000"), None, &ramp)).unwrap();
    let warm = pollster::block_on(r.render(&get("wb_k12000"), None, &ramp)).unwrap();
    let magenta = pollster::block_on(r.render(&get("wb_tint_p150"), None, &ramp)).unwrap();
    let (c, w, m, n) = (mid(&cool), mid(&warm), mid(&magenta), mid(&neutral));
    assert!(c[2] > c[0], "kelvin 3000 phải xanh hơn: {c:?}");
    assert!(w[0] > w[2], "kelvin 12000 phải ấm hơn: {w:?}");
    assert!(m[1] < m[0] && m[1] < m[2], "tint +150 phải về magenta: {m:?}");
    assert!(n[0] == n[1] && n[1] == n[2], "xám trung tính phải giữ nguyên: {n:?}");
    // vùng tông: thanh dương làm sáng, thanh âm làm tối ở đúng vùng (dải xám, mọi kênh bằng nhau)
    let lum = |p: [f32; 3]| p[0];
    let at = |img: &edp_core::ImageBuf, x: u32| lum(img.pixel(x, 1));
    let sh_p = pollster::block_on(r.render(&get("zone_shadows_p100"), None, &ramp)).unwrap();
    let sh_m = pollster::block_on(r.render(&get("zone_shadows_m100"), None, &ramp)).unwrap();
    let hi_p = pollster::block_on(r.render(&get("zone_highlights_p100"), None, &ramp)).unwrap();
    let hi_m = pollster::block_on(r.render(&get("zone_highlights_m100"), None, &ramp)).unwrap();
    assert!(at(&sh_p, 24) > at(&neutral, 24) && at(&sh_m, 24) < at(&neutral, 24), "shadows ở vùng tối");
    assert!(at(&hi_p, 100) >= at(&neutral, 100) && at(&hi_m, 100) < at(&neutral, 100), "highlights ở vùng sáng");
    for (name, space_a, space_b) in [("contrast_p100", "contrast_p100_A", "contrast_p100_B")] {
        let _ = name;
        for case in [space_a, space_b] {
            let cs = all.iter().find(|c| c.name == case).unwrap();
            r.tone_space = cs.tone_space;
            let o = pollster::block_on(r.render(&cs.recipe, None, &ramp)).unwrap();
            assert!(at(&o, 24) < at(&neutral, 24), "{case}: contrast dương làm tối vùng dưới điểm trụ");
            assert!(at(&o, 110) > at(&neutral, 110), "{case}: contrast dương làm sáng vùng trên điểm trụ");
        }
    }
}
```

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --test b1_parity 2>&1 | grep -E "^error" | head
```

Kỳ vọng: `cannot find function cases in this scope` (hoặc tương tự).

- [ ] **Bước 2: Thay `crates/edp-engine/src/testutil.rs`** (thêm `Case` và `cases()`, một test mới).

```rust
//! Công cụ dùng chung cho test và golden: ảnh thử tổng hợp, bộ Recipe thử, và đo sai khác.
//! Chỉ ảnh tổng hợp, không dùng ảnh người (spec GĐ1a mục 5).
use crate::reference::color::delta_e2000_srgb;
use crate::reference::lut::Lut3D;
use crate::reference::tone::ToneSpace;
use edp_core::{ImageBuf, Recipe};

/// Bộ sinh số giả ngẫu nhiên cố định hạt giống (LCG 64-bit), tái lập tuyệt đối.
pub struct Lcg(pub u64);
impl Lcg {
    pub fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

/// Dải xám linear: w x h, cột chạy 0..1 (mũ 2.2 để phủ cả vùng tối).
pub fn gray_ramp(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let t = x as f32 / (w - 1).max(1) as f32;
            let v = t.powf(2.2);
            img.set_pixel(x, y, [v, v, v]);
        }
    }
    img
}

/// Bảng 24 màu số (6x4 ô) trong linear Rec.2020, mỗi ô `cell` pixel vuông.
/// Giá trị ô: dải xám 6 mức, rồi 18 màu lấy từ lưới (r,g,b) cố định, gồm vài màu bão hòa.
pub fn chart24(cell: u32) -> ImageBuf {
    let mut patches: Vec<[f32; 3]> = Vec::new();
    for i in 0..6 {
        let v = (i as f32 / 5.0).powf(2.2);
        patches.push([v, v, v]);
    }
    let levels = [0.02f32, 0.18, 0.5, 0.9];
    let mut seed = Lcg(2026);
    for _ in 0..18 {
        let pick = |s: &mut Lcg| levels[(s.next_f32() * 4.0) as usize % 4];
        patches.push([pick(&mut seed), pick(&mut seed), pick(&mut seed)]);
    }
    let (w, h) = (6 * cell, 4 * cell);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let idx = (y / cell * 6 + x / cell) as usize;
            img.set_pixel(x, y, patches[idx]);
        }
    }
    img
}

/// Gradient hai chiều trong gam (r theo x, g theo y, b chéo), linear Rec.2020 trong [0, 1].
pub fn gradient(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / (w - 1).max(1) as f32;
            let v = y as f32 / (h - 1).max(1) as f32;
            img.set_pixel(x, y, [u * u, v * v, ((u + v) / 2.0) * ((u + v) / 2.0)]);
        }
    }
    img
}

/// Nhiễu đều trong [lo, hi] mỗi kênh, hạt giống cố định; có thể ra ngoài [0, 1] để thử HDR (hi > 1).
pub fn noise(w: u32, h: u32, lo: f32, hi: f32, seed: u64) -> ImageBuf {
    let mut g = Lcg(seed);
    let data = (0..w as usize * h as usize * 3).map(|_| lo + (hi - lo) * g.next_f32()).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// LUT thử: "warm" của S-3 (R x 1.06 kẹp 1, B x 0.94) kích thước `size`.
pub fn warm_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        p[0] = (p[0] * 1.06).min(1.0);
        p[2] *= 0.94;
    }
    l
}

/// LUT phi tuyến thử: đảo kênh và bóp mềm để tetrahedral khác trilinear rõ.
pub fn twist_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        let (r, g, b) = (p[0], p[1], p[2]);
        p[0] = (0.6 * g + 0.4 * b * b).min(1.0);
        p[1] = (r * r * 0.7 + 0.3 * b).min(1.0);
        p[2] = (0.5 * r + 0.5 * g * g).min(1.0);
    }
    l
}

/// Các Recipe thử (tên, JSON). Gồm biên theo spec mục 8: exposure ±5, đường cong 2 và 32 điểm, LUT intensity 0/50/100.
pub fn recipes() -> Vec<(String, Recipe)> {
    let mut v: Vec<(String, String)> = vec![
        ("neutral".into(), "{}".into()),
        ("exp_plus1".into(), r#"{"base":{"exposure":1}}"#.into()),
        ("exp_minus2_5".into(), r#"{"base":{"exposure":-2.5}}"#.into()),
        ("exp_plus5".into(), r#"{"base":{"exposure":5}}"#.into()),
        ("exp_minus5".into(), r#"{"base":{"exposure":-5}}"#.into()),
        ("curve_2pts".into(), r#"{"tone":{"curve":{"points":[[0,0.05],[1,0.95]]}}}"#.into()),
        ("curve_s".into(), r#"{"tone":{"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}}}"#.into()),
    ];
    let pts: Vec<String> = (0..32)
        .map(|i| {
            let x = i as f64 / 31.0;
            let y = x + 0.08 * (6.0 * x).sin() * (1.0 - x) * x * 4.0;
            format!("[{x},{}]", y.clamp(0.0, 1.0))
        })
        .collect();
    v.push(("curve_32pts".into(), format!(r#"{{"tone":{{"curve":{{"points":[{}]}}}}}}"#, pts.join(","))));
    for k in [0, 50, 100] {
        v.push((format!("lut_warm_{k}"), format!(r#"{{"lut":{{"id":"warm","intensity":{k}}}}}"#)));
    }
    v.push((
        "all_ops".into(),
        r#"{"base":{"exposure":0.7},"tone":{"curve":{"points":[[0,0],[0.3,0.2],[0.7,0.85],[1,1]]}},"lut":{"id":"twist","intensity":75}}"#.into(),
    ));
    v.into_iter()
        .map(|(n, j)| {
            let r = Recipe::from_json(&j).unwrap_or_else(|e| panic!("recipe {n}: {e}"));
            (n, r)
        })
        .collect()
}

/// Một ca thử đầy đủ: tên (dùng làm tên tệp golden), Recipe và phương án không gian của contrast/đường cong.
#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    pub recipe: Recipe,
    pub tone_space: ToneSpace,
}

/// Mọi ca thử: Recipe của GĐ1a (phương án A, tên không đổi, nên golden cũ vẫn dùng được) và ca của GĐ1b1.
/// Ca của GĐ1b1 có contrast hoặc đường cong được tạo hai lần, hậu tố `_A` và `_B`.
pub fn cases() -> Vec<Case> {
    let mut out: Vec<Case> = recipes().into_iter().map(|(name, recipe)| Case { name, recipe, tone_space: ToneSpace::OklabL }).collect();
    let curve_s = r#""curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}"#;
    // ca không phụ thuộc phương án không gian
    let plain: Vec<(&str, String)> = vec![
        ("wb_manual_ref", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":0}}}"#.into()),
        ("wb_k2000", r#"{"base":{"wb":{"mode":"manual","kelvin":2000,"tint":0}}}"#.into()),
        ("wb_k3000", r#"{"base":{"wb":{"mode":"manual","kelvin":3000,"tint":0}}}"#.into()),
        ("wb_k12000", r#"{"base":{"wb":{"mode":"manual","kelvin":12000,"tint":0}}}"#.into()),
        ("wb_k25000", r#"{"base":{"wb":{"mode":"manual","kelvin":25000,"tint":0}}}"#.into()),
        ("wb_k50000", r#"{"base":{"wb":{"mode":"manual","kelvin":50000,"tint":0}}}"#.into()),
        ("wb_tint_p150", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":150}}}"#.into()),
        ("wb_tint_m150", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":-150}}}"#.into()),
        ("wb_k4500_tint_p75", r#"{"base":{"wb":{"mode":"manual","kelvin":4500,"tint":75}}}"#.into()),
        ("wb_as_shot_ignored", r#"{"base":{"wb":{"mode":"as_shot","kelvin":3000,"tint":100}}}"#.into()),
        ("zone_shadows_p100", r#"{"tone":{"shadows":100}}"#.into()),
        ("zone_shadows_m100", r#"{"tone":{"shadows":-100}}"#.into()),
        ("zone_highlights_p100", r#"{"tone":{"highlights":100}}"#.into()),
        ("zone_highlights_m100", r#"{"tone":{"highlights":-100}}"#.into()),
        ("zone_whites_p100", r#"{"tone":{"whites":100}}"#.into()),
        ("zone_whites_m100", r#"{"tone":{"whites":-100}}"#.into()),
        ("zone_blacks_p100", r#"{"tone":{"blacks":100}}"#.into()),
        ("zone_blacks_m100", r#"{"tone":{"blacks":-100}}"#.into()),
        ("zones_all_p100", r#"{"tone":{"shadows":100,"highlights":100,"whites":100,"blacks":100}}"#.into()),
        ("zones_all_m100", r#"{"tone":{"shadows":-100,"highlights":-100,"whites":-100,"blacks":-100}}"#.into()),
        ("zones_mixed", r#"{"base":{"exposure":0.5},"tone":{"shadows":60,"highlights":-70,"whites":30,"blacks":-40}}"#.into()),
    ];
    for (name, json) in plain {
        let recipe = Recipe::from_json(&json).unwrap_or_else(|e| panic!("ca {name}: {e}"));
        out.push(Case { name: name.to_string(), recipe, tone_space: ToneSpace::OklabL });
    }
    // ca phụ thuộc phương án không gian: tạo cả A và B
    let dependent: Vec<(&str, String)> = vec![
        ("contrast_p100", r#"{"tone":{"contrast":100}}"#.into()),
        ("contrast_m100", r#"{"tone":{"contrast":-100}}"#.into()),
        ("contrast_p50", r#"{"tone":{"contrast":50}}"#.into()),
        ("curve_s", format!(r#"{{"tone":{{{curve_s}}}}}"#)),
        ("contrast_curve", format!(r#"{{"tone":{{"contrast":40,{curve_s}}}}}"#)),
        (
            "all_b1",
            format!(
                r#"{{"base":{{"exposure":0.5,"wb":{{"mode":"manual","kelvin":4500,"tint":20}}}},"tone":{{"contrast":30,"shadows":40,"highlights":-30,{curve_s}}},"lut":{{"id":"twist","intensity":60}}}}"#
            ),
        ),
    ];
    for (name, json) in dependent {
        let recipe = Recipe::from_json(&json).unwrap_or_else(|e| panic!("ca {name}: {e}"));
        for (suffix, space) in [("A", ToneSpace::OklabL), ("B", ToneSpace::PerChannelSrgb)] {
            out.push(Case { name: format!("{name}_{suffix}"), recipe: recipe.clone(), tone_space: space });
        }
    }
    out
}

/// LUT ứng với `lut.id` của các Recipe thử.
pub fn lut_for(recipe: &Recipe) -> Option<Lut3D> {
    recipe.lut.as_ref().map(|l| match l.id.as_str() {
        "warm" => warm_lut(33),
        "twist" => twist_lut(17),
        other => panic!("lut.id thử không biết: {other}"),
    })
}


/// Lưu ảnh sRGB mã hóa dạng 16-bit (làm tròn v*65535) để làm golden: "EDPG", rộng u32, cao u32, rồi u16 little-endian.
pub fn golden_bytes(img: &ImageBuf) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + img.data.len() * 2);
    out.extend_from_slice(b"EDPG");
    out.extend_from_slice(&img.width.to_le_bytes());
    out.extend_from_slice(&img.height.to_le_bytes());
    for v in &img.data {
        out.extend_from_slice(&((v.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes());
    }
    out
}

pub fn parse_golden(bytes: &[u8]) -> Result<ImageBuf, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"EDPG" {
        return Err("không phải tệp golden EDPG".into());
    }
    let w = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let h = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    let n = w as usize * h as usize * 3;
    if bytes.len() != 12 + n * 2 {
        return Err(format!("độ dài {} khác kỳ vọng {}", bytes.len(), 12 + n * 2));
    }
    let data = bytes[12..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as f32 / 65535.0).collect();
    ImageBuf::new(w, h, data)
}

/// Các ảnh thử dùng cho golden: (tên, ảnh). Kích thước nhỏ để golden gọn.
pub fn golden_images() -> Vec<(&'static str, ImageBuf)> {
    vec![
        ("gray_ramp", gray_ramp(128, 4)),
        ("chart24", chart24(6)),
        ("gradient", gradient(61, 47)),
        ("noise_unit", noise(53, 41, 0.0, 1.0, 11)),
        ("noise_hdr", noise(37, 29, -0.05, 3.0, 12)),
    ]
}

/// Số đo sai khác giữa hai ảnh sRGB mã hóa cùng kích thước.
#[derive(Clone, Debug, Default)]
pub struct Diff {
    pub max_de2000: f64,
    pub mean_de2000: f64,
    pub max_level8: u32,
    pub pixels: usize,
}

pub fn diff(a: &ImageBuf, b: &ImageBuf) -> Diff {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let n = a.width as usize * a.height as usize;
    let mut d = Diff { pixels: n, ..Default::default() };
    let mut sum = 0.0;
    for i in 0..n {
        let pa = [a.data[i * 3] as f64, a.data[i * 3 + 1] as f64, a.data[i * 3 + 2] as f64];
        let pb = [b.data[i * 3] as f64, b.data[i * 3 + 1] as f64, b.data[i * 3 + 2] as f64];
        let de = delta_e2000_srgb(pa, pb);
        sum += de;
        d.max_de2000 = d.max_de2000.max(de);
        for c in 0..3 {
            let (qa, qb) = ((pa[c] * 255.0).round() as i32, (pb[c] * 255.0).round() as i32);
            d.max_level8 = d.max_level8.max((qa - qb).unsigned_abs());
        }
    }
    d.mean_de2000 = sum / n as f64;
    d
}

/// Dung sai giữa các backend và so với tham chiếu CPU (color-pipeline.md mục 8): ΔE2000 tối đa < 1, lệch 8-bit tối đa 1.
pub fn within_tolerance(d: &Diff) -> bool {
    d.max_de2000 < 1.0 && d.max_level8 <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcg_is_deterministic_and_in_range() {
        let mut a = Lcg(5);
        let mut b = Lcg(5);
        for _ in 0..1000 {
            let (x, y) = (a.next_f32(), b.next_f32());
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn cases_have_unique_names_and_cover_both_spaces() {
        let cs = cases();
        let mut names: Vec<&str> = cs.iter().map(|c| c.name.as_str()).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "tên ca trùng");
        assert!(cs.iter().any(|c| c.name == "wb_k50000") && cs.iter().any(|c| c.name == "all_b1_B"));
        assert!(cs.iter().filter(|c| c.tone_space == ToneSpace::PerChannelSrgb).count() >= 6);
        // mọi ca của GĐ1a vẫn có mặt với tên cũ và phương án A
        for (name, _) in recipes() {
            assert!(cs.iter().any(|c| c.name == name && c.tone_space == ToneSpace::OklabL), "{name}");
        }
        for c in &cs {
            if c.recipe.lut.is_some() {
                assert!(lut_for(&c.recipe).is_some());
            }
        }
    }

    #[test]
    fn chart_and_recipes_build() {
        let c = chart24(4);
        assert_eq!((c.width, c.height), (24, 16));
        assert_eq!(c.pixel(0, 0), c.pixel(3, 3)); // cùng một ô
        let rs = recipes();
        assert!(rs.len() >= 12);
        assert!(rs.iter().any(|(n, _)| n == "curve_32pts"));
        for (_, r) in &rs {
            if r.lut.is_some() {
                assert!(lut_for(r).is_some());
            }
        }
    }

    #[test]
    fn diff_of_identical_images_is_zero() {
        let img = noise(8, 8, 0.0, 1.0, 3);
        let d = diff(&img, &img);
        assert_eq!(d.max_de2000, 0.0);
        assert_eq!(d.max_level8, 0);
        assert!(within_tolerance(&d));
    }

    #[test]
    fn golden_roundtrip_within_16bit_quantization() {
        let img = noise(9, 7, 0.0, 1.0, 5);
        let back = parse_golden(&golden_bytes(&img)).unwrap();
        assert_eq!((back.width, back.height), (9, 7));
        for (a, b) in img.data.iter().zip(back.data.iter()) {
            assert!((a - b).abs() <= 0.5 / 65535.0 + 1e-7);
        }
        assert!(parse_golden(b"XXXX").is_err());
        let mut bad = golden_bytes(&img);
        bad.pop();
        assert!(parse_golden(&bad).is_err());
    }

    #[test]
    fn diff_detects_difference() {
        let a = noise(8, 8, 0.2, 0.8, 3);
        let mut b = a.clone();
        b.data[0] += 0.1;
        let d = diff(&a, &b);
        assert!(d.max_level8 >= 25 && !within_tolerance(&d));
    }
}
```

- [ ] **Bước 3: Chạy test (b1), kỳ vọng ĐẠT.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --lib 2>&1 | grep -E "running|test result" && cargo test -p edp-engine --test b1_parity -- --nocapture --test-threads=1 2>&1 | grep -E "backend|test result|panicked"
```

Kỳ vọng: lib `62 passed`; `b1_parity` `4 passed`; mỗi backend một dòng `45 ca, ΔE2000 tối đa <nhỏ hơn 1> (ca ...), lệch 8-bit tối đa <không quá 1>` (khi kiểm chứng: 0.101815, ca `all_b1_B / gradient`, 1 bậc, cho cả 3 backend). Nếu hỏng vì vượt dung sai: **BLOCKED** kèm ca và số đo, không nới dung sai.

- [ ] **Bước 4: Sao lưu golden cũ để kiểm tính tái lập.**

```bash
mkdir -p /e/tools/tmp && rm -rf /e/tools/tmp/golden_a && cp -r /e/Project/EDP/crates/edp-engine/tests/golden /e/tools/tmp/golden_a && ls /e/tools/tmp/golden_a | wc -l
```

Kỳ vọng: 61 (60 `.edpg` của GĐ1a và `manifest.json`).

- [ ] **Bước 5: Thay `tests/golden.rs` và `examples/make_golden.rs`.**

```rust
//! So kết quả render của từng backend native với golden đã lưu (sinh từ NVIDIA Vulkan), và các backend với nhau.
//! Chạy trên mọi ca của `cases()` (GĐ1a và GĐ1b1, cả hai phương án không gian).
use edp_engine::gpu::AdapterSelector;
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::path::PathBuf;

fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden")
}

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![
        ("nvidia_vulkan", AdapterSelector::nvidia_vulkan()),
        ("nvidia_dx12", AdapterSelector::nvidia_dx12()),
        ("warp", AdapterSelector::warp()),
    ]
}

#[test]
fn every_backend_matches_stored_golden() {
    let mut worst = 0.0f64;
    let mut worst_level = 0u32;
    let mut count = 0;
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for case in cases() {
            r.tone_space = case.tone_space;
            let lut = lut_for(&case.recipe);
            for (iname, img) in golden_images() {
                let path = golden_dir().join(format!("{}__{iname}.edpg", case.name));
                let golden = parse_golden(&std::fs::read(&path).unwrap_or_else(|e| panic!("thiếu golden {}: {e}", path.display()))).unwrap();
                let out = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                let d = diff(&out, &golden);
                worst = worst.max(d.max_de2000);
                worst_level = worst_level.max(d.max_level8);
                count += 1;
                assert!(within_tolerance(&d), "{bname} / {} / {iname}: ΔE2000 max {:.5}, lệch 8-bit {}", case.name, d.max_de2000, d.max_level8);
            }
        }
    }
    println!("{count} so sánh golden, ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}");
}

#[test]
fn backends_agree_with_the_reference_backend_within_tolerance() {
    let mut reference = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let mut worst = 0.0f64;
    let mut worst_level = 0;
    for (bname, sel) in backends().into_iter().skip(1) {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for case in cases() {
            reference.tone_space = case.tone_space;
            r.tone_space = case.tone_space;
            let lut = lut_for(&case.recipe);
            for (iname, img) in golden_images() {
                let a = pollster::block_on(reference.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                let b = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                let d = diff(&a, &b);
                worst = worst.max(d.max_de2000);
                worst_level = worst_level.max(d.max_level8);
                assert!(within_tolerance(&d), "{bname} vs nvidia_vulkan / {} / {iname}: ΔE2000 max {:.5}, lệch 8-bit {}", case.name, d.max_de2000, d.max_level8);
            }
        }
    }
    println!("lệch giữa backend và NVIDIA Vulkan: ΔE2000 tối đa {worst:.6}, 8-bit tối đa {worst_level}");
}
```

```rust
//! Sinh lại golden từ GPU chuẩn (NVIDIA Vulkan) cho mọi ca của `cases()`. Chạy: cargo run -p edp-engine --example make_golden
//! Đổi cố ý ngữ nghĩa shader thì chạy lại và ghi lý do trong docs/gd1/ (test-plan.md mục 3, bước 4).
use edp_engine::gpu::AdapterSelector;
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden");
    std::fs::create_dir_all(&dir).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let adapter = format!("{} ({})", r.gpu.summary.name, r.gpu.summary.backend);
    let mut files = Vec::new();
    for case in cases() {
        r.tone_space = case.tone_space;
        let lut = lut_for(&case.recipe);
        for (iname, img) in golden_images() {
            let out = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
            let name = format!("{}__{iname}.edpg", case.name);
            std::fs::write(dir.join(&name), golden_bytes(&out)).unwrap();
            files.push(name);
        }
    }
    let manifest = format!(
        "{{\n  \"engine_version\": \"{}\",\n  \"adapter\": \"{}\",\n  \"format\": \"EDPG: 'EDPG', width u32 LE, height u32 LE, then u16 LE sRGB-encoded RGB (round(v*65535))\",\n  \"files\": {}\n}}\n",
        env!("CARGO_PKG_VERSION"),
        adapter,
        format!("[{}]", files.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", "))
    );
    std::fs::write(dir.join("manifest.json"), manifest).unwrap();
    println!("đã ghi {} golden vào {} từ {adapter}", files.len(), dir.display());
}
```

- [ ] **Bước 6: Sinh golden cho mọi ca rồi so với bản cũ.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo run -q -p edp-engine --example make_golden 2>&1 | tail -2 && ls crates/edp-engine/tests/golden | wc -l && n=0; d=0; for f in /e/tools/tmp/golden_a/*.edpg; do b=$(basename $f); if cmp -s "$f" "crates/edp-engine/tests/golden/$b"; then n=$((n+1)); else d=$((d+1)); echo "DIFF $b"; fi; done; echo "golden GĐ1a giống từng byte sau khi sinh lại: $n, khác: $d"
```

Kỳ vọng: `đã ghi 225 golden ... từ NVIDIA GeForce RTX 3050 Laptop GPU (Vulkan)`; thư mục có 226 tệp (225 `.edpg` và `manifest.json`); `giống từng byte: 60, khác: 0`. Nếu có tệp khác: BLOCKED (Recipe mặc định phải cho đúng kết quả cũ).

- [ ] **Bước 7: Chạy test golden, kỳ vọng ĐẠT.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --test golden -- --nocapture --test-threads=1 2>&1 | grep -E "so sánh golden|lệch giữa|test result"
```

Kỳ vọng: `675 so sánh golden, ΔE2000 tối đa <nhỏ hơn 1>, lệch 8-bit tối đa <không quá 1>` (khi kiểm chứng: 0.106010 và 1) và `lệch giữa backend và NVIDIA Vulkan: ... 0.106008 ... 1`.
- [ ] **Bước 8: Báo cáo Task 5** (trạng thái, đầu ra Bước 1, 3, 6, 7).

---
### Task 6: Binding wasm và chạy trên Chrome, Edge

**Spec:** mục 4 (trình duyệt), tiêu chí 3. **Phụ thuộc:** Task 5. **Files:** thay `crates/edp-wasm/src/lib.rs`, `crates/edp-engine/examples/export_web_inputs.rs`, `crates/edp-engine/examples/compare_browser.rs`, `tools/browser-test/index.html`.

**Interfaces:**
- `render_rgb(width, height, Float32Array, recipe_json, cube_text, tone_space)` (thêm tham số `tone_space`: `oklab_l` hoặc `per_channel_srgb`); wasm giữ **một `Renderer` dùng lại** cho mọi lần gọi.
- **Phát hiện khi kiểm chứng (ghi vào báo cáo của task):** nếu tạo một thiết bị WebGPU mới cho mỗi lần gọi, sau đúng 64 lần `requestDevice` báo `E_OUTOFMEMORY` (Dawn/D3D12). Bộ 60 ca của GĐ1a vì thế chỉ vừa dưới giới hạn đó. Dùng lại một `Renderer` loại bỏ vấn đề; plan này đã làm như vậy.

- [ ] **Bước 1: Thay bốn tệp.**

```rust
//! edp-wasm: binding wasm-bindgen của edp-engine cho trình duyệt (WebGPU).
//! Chỉ có nội dung trên target wasm32; trên native crate này rỗng để workspace vẫn build được.
#![cfg(target_arch = "wasm32")]

use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::{list_adapters, AdapterSelector};
use edp_engine::reference::lut::Lut3D;
use edp_engine::{Renderer, ToneSpace};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    /// Một Renderer dùng lại cho mọi lần gọi: tạo thiết bị WebGPU mới cho mỗi lần render làm Dawn/D3D12 hết bộ nhớ
    /// (`E_OUTOFMEMORY` ở `requestDevice`) sau khoảng 64 lần gọi (quan sát ở GĐ1b1).
    static RENDERER: RefCell<Option<Renderer>> = const { RefCell::new(None) };
}

async fn take_renderer() -> Result<Renderer, String> {
    if let Some(r) = RENDERER.with(|c| c.borrow_mut().take()) {
        return Ok(r);
    }
    Renderer::new(&AdapterSelector::browser()).await
}

/// Tên adapter WebGPU và giới hạn, dạng văn bản một dòng, để ghi vào báo cáo.
#[wasm_bindgen]
pub async fn adapter_info() -> Result<String, JsValue> {
    let list = list_adapters().await;
    let a = list.first().ok_or_else(|| JsValue::from_str("không có adapter WebGPU"))?;
    Ok(format!(
        "{} | {} | tex2d_max={} | buffer_max={} | rgba16float_storage_write={}",
        a.name, a.backend, a.max_texture_dimension_2d, a.max_buffer_size, a.rgba16float_storage_write
    ))
}

/// Render ảnh RGB float32 xen kẽ (linear Rec.2020) theo Recipe JSON; `cube_text` rỗng nếu Recipe không có LUT.
/// `tone_space` là `oklab_l` (phương án A) hoặc `per_channel_srgb` (phương án B); chỉ có nghĩa khi Recipe có contrast
/// hoặc đường cong. Trả về RGB float32 xen kẽ (sRGB mã hóa, 0..1). Các lần gọi phải tuần tự (không gọi chồng nhau).
#[wasm_bindgen]
pub async fn render_rgb(width: u32, height: u32, rgb: Vec<f32>, recipe_json: String, cube_text: String, tone_space: String) -> Result<Vec<f32>, JsValue> {
    let err = |e: String| JsValue::from_str(&e);
    let recipe = Recipe::from_json(&recipe_json).map_err(err)?;
    let image = ImageBuf::new(width, height, rgb).map_err(err)?;
    let space = ToneSpace::from_name(&tone_space).ok_or_else(|| JsValue::from_str(&format!("tone_space không hợp lệ: {tone_space}")))?;
    let lut = if cube_text.trim().is_empty() { None } else { Some(Lut3D::parse_cube(&cube_text).map_err(err)?) };
    let mut r = take_renderer().await.map_err(err)?;
    r.tone_space = space;
    let out = r.render(&recipe, lut.as_ref(), &image).await;
    RENDERER.with(|c| *c.borrow_mut() = Some(r));
    Ok(out.map_err(err)?.data)
}
```

```rust
//! Xuất đầu vào thử cho trình duyệt: ảnh (.f32 little-endian), LUT (.cube) và manifest.json, cho mọi ca của `cases()`.
//! Dùng: cargo run -p edp-engine --example export_web_inputs -- <thư mục đích>
use edp_engine::testutil::*;
use serde_json::json;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("cần đường dẫn thư mục đích"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut written = std::collections::BTreeSet::new();
    let mut cases_json = Vec::new();
    for case in cases() {
        let cube_name = case.recipe.lut.as_ref().map(|l| format!("{}.cube", l.id));
        if let (Some(name), Some(lut)) = (&cube_name, lut_for(&case.recipe)) {
            if written.insert(name.clone()) {
                std::fs::write(dir.join(name), lut.to_cube_text(name)).unwrap();
            }
        }
        for (iname, img) in golden_images() {
            let fname = format!("{iname}.f32");
            if written.insert(fname.clone()) {
                let bytes: Vec<u8> = img.data.iter().flat_map(|v| v.to_le_bytes()).collect();
                std::fs::write(dir.join(&fname), bytes).unwrap();
            }
            cases_json.push(json!({
                "key": format!("{}__{iname}", case.name),
                "width": img.width,
                "height": img.height,
                "input": fname,
                "recipe": serde_json::to_string(&case.recipe).unwrap(),
                "cube": cube_name.clone().unwrap_or_default(),
                "tone_space": case.tone_space.name(),
            }));
        }
    }
    std::fs::write(dir.join("manifest.json"), serde_json::to_string_pretty(&json!({ "cases": cases_json })).unwrap()).unwrap();
    println!("đã ghi {} ca thử vào {}", cases_json.len(), dir.display());
}
```

```rust
//! So kết quả render của trình duyệt (tệp .f32 sRGB mã hóa) với golden đã lưu VÀ trực tiếp với bản tham chiếu CPU f64
//! (ảnh vào qua f16, đúng hợp đồng lưu f16 của engine), trên mọi ca của `cases()`.
//! Dùng: cargo run -p edp-engine --example compare_browser -- <thư mục kết quả trình duyệt>
//! Thoát mã 0 nếu mọi ca nằm trong dung sai (ΔE2000 tối đa < 1, lệch 8-bit tối đa 1), mã 1 nếu không.
use edp_core::ImageBuf;
use edp_engine::testutil::*;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("cần thư mục kết quả trình duyệt"));
    let golden_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden");
    let (mut count, mut bad, mut worst, mut worst_level) = (0, 0, 0.0f64, 0u32);
    let (mut worst_cpu, mut worst_cpu_level) = (0.0f64, 0u32);
    for case in cases() {
        let lut = lut_for(&case.recipe);
        for (iname, img) in golden_images() {
            let key = format!("{}__{iname}", case.name);
            let golden = parse_golden(&std::fs::read(golden_dir.join(format!("{key}.edpg"))).expect("thiếu golden")).unwrap();
            let path = dir.join(format!("{key}.f32"));
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(e) => {
                    println!("THIẾU {key}: {e}");
                    bad += 1;
                    continue;
                }
            };
            let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            let out = match ImageBuf::new(img.width, img.height, data) {
                Ok(o) => o,
                Err(e) => {
                    println!("SAI KÍCH THƯỚC {key}: {e}");
                    bad += 1;
                    continue;
                }
            };
            let d = diff(&out, &golden);
            let cpu = edp_engine::reference::render_with_space(&case.recipe, lut.as_ref(), &img.quantize_f16(), case.tone_space).unwrap();
            let dc = diff(&out, &cpu);
            worst_cpu = worst_cpu.max(dc.max_de2000);
            worst_cpu_level = worst_cpu_level.max(dc.max_level8);
            if !within_tolerance(&dc) {
                bad += 1;
                println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
            }
            count += 1;
            worst = worst.max(d.max_de2000);
            worst_level = worst_level.max(d.max_level8);
            if !within_tolerance(&d) {
                bad += 1;
                println!("NGOÀI DUNG SAI {key}: ΔE2000 max {:.5}, lệch 8-bit {}", d.max_de2000, d.max_level8);
            }
        }
    }
    println!("{count} ca so sánh, {bad} lỗi; so với golden: ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}; so với tham chiếu CPU f64: ΔE2000 tối đa {worst_cpu:.6}, lệch 8-bit tối đa {worst_cpu_level}");
    std::process::exit(if bad == 0 && count > 0 { 0 } else { 1 });
}
```

```html
<!doctype html>
<html lang="vi">
<head><meta charset="utf-8"><title>EDP GĐ1a browser test</title></head>
<body>
<pre id="log">đang chạy...</pre>
<script type="module">
  window.__done = false;
  window.__error = null;
  window.__adapter = null;
  const log = (m) => { document.getElementById('log').textContent += '\n' + m; };
  (async () => {
    try {
      const params = new URLSearchParams(location.search);
      const browser = params.get('name');
      if (!/^[a-z0-9_]+$/.test(browser || '')) throw new Error('thiếu hoặc sai tham số name');
      const { default: init, adapter_info, render_rgb } = await import('./pkg/edp_wasm.js');
      await init();
      window.__adapter = await adapter_info();
      // Trình duyệt không đưa tên adapter qua wgpu; đọc thẳng từ WebGPU để biết GPU nào được dùng.
      const a = await navigator.gpu.requestAdapter();
      const i = a && a.info ? a.info : {};
      window.__adapter_js = JSON.stringify({ vendor: i.vendor, architecture: i.architecture, device: i.device, description: i.description });
      const manifest = await (await fetch('inputs/manifest.json')).json();
      const inputs = new Map();
      const cubes = new Map();
      let n = 0;
      for (const c of manifest.cases) {
        if (!inputs.has(c.input)) {
          inputs.set(c.input, new Float32Array(await (await fetch('inputs/' + c.input)).arrayBuffer()));
        }
        let cube = '';
        if (c.cube) {
          if (!cubes.has(c.cube)) cubes.set(c.cube, await (await fetch('inputs/' + c.cube)).text());
          cube = cubes.get(c.cube);
        }
        const out = await render_rgb(c.width, c.height, inputs.get(c.input), c.recipe, cube, c.tone_space);
        const resp = await fetch('/result?name=' + browser + '&key=' + encodeURIComponent(c.key), { method: 'POST', body: new Uint8Array(out.buffer, out.byteOffset, out.byteLength) });
        if (!resp.ok) throw new Error('POST thất bại cho ' + c.key + ': ' + resp.status);
        n++;
      }
      log('xong ' + n + ' ca');
      window.__done = true;
    } catch (e) {
      window.__error = String(e && e.stack ? e.stack : e);
      log('LỖI: ' + window.__error);
    }
  })();
</script>
</body>
</html>
```

- [ ] **Bước 2: Build `wasm32`, lắp thư mục web và chạy hai trình duyệt.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo build -p edp-wasm --target wasm32-unknown-unknown --release 2>&1 | tail -3 && rm -rf target/web-test && mkdir -p target/web-test && cp tools/browser-test/index.html target/web-test/ && wasm-bindgen --target web --out-dir target/web-test/pkg --out-name edp_wasm target/wasm32-unknown-unknown/release/edp_wasm.wasm && cargo run -q -p edp-engine --example export_web_inputs -- target/web-test/inputs 2>&1 | tail -1
```

Kỳ vọng: `Finished release`; `đã ghi 225 ca thử vào target/web-test/inputs`.

```bash
cd /e/Project/EDP && spikes/.venv/Scripts/python.exe tools/browser-test/run_browsers.py target/web-test
```

Kỳ vọng: hai dòng JSON (chrome 156, msedge 157), `"error": null`, `adapter_webgpu_info` có `"vendor":"nvidia","architecture":"ampere"`.

- [ ] **Bước 3: So với golden và với tham chiếu CPU f64.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && for b in chrome msedge; do echo "== $b"; cargo run -q -p edp-engine --example compare_browser -- target/web-test/out/$b; echo "exit: $?"; done
```

Kỳ vọng: mỗi trình duyệt `225 ca so sánh, 0 lỗi; so với golden: ΔE2000 tối đa <nhỏ hơn 1>, ...; so với tham chiếu CPU f64: ΔE2000 tối đa <nhỏ hơn 1>, lệch 8-bit tối đa <không quá 1>` và `exit: 0` (khi kiểm chứng: 0.104487 và 0.101815, 1 bậc, cho cả hai).
- [ ] **Bước 4: Báo cáo Task 6** (trạng thái, đầu ra Bước 2 và 3, nội dung `out/chrome.json` và `out/msedge.json`).

---
### Task 7: Gói ảnh duyệt bằng mắt và cầu nối RAW

**Spec:** mục 3.8. **Phụ thuộc:** Task 6. **Files:** sửa `Cargo.toml` và `crates/edp-engine/Cargo.toml` (thêm `png`); tạo `crates/edp-engine/examples/review_pack.rs`, `crates/edp-engine/examples/tone_diag.rs`, `tools/raw-bridge/raw_to_f32.py`.

**Interfaces:**
- `review_pack <thư mục đích> [--raw <tệp.f32>]...` ghi 8 PNG cho mỗi ảnh nguồn (kelvin, tint, shadows, highlights, whites, blacks, contrast, đường cong S) và `README.md` (cột, hàng, tham số đang dùng). Contrast và đường cong có hai hàng: A (trên), B (dưới).
- `raw_to_f32.py <tệp RAW> --out <thư mục>`: decode (rawpy, cân bằng trắng của máy), thu nhỏ bằng trung bình khối trong ánh sáng tuyến tính, ghi `.f32` và `.json`. **Plan này chỉ chạy `--selftest`, không chạy trên RAW thật.**

- [ ] **Bước 1: Sửa `Cargo.toml` gốc:** thêm dòng `png = "=0.18.1"` ngay sau dòng `futures-channel = "=0.3.34"` trong `[workspace.dependencies]`. Sửa `crates/edp-engine/Cargo.toml`: thêm dòng `png = { workspace = true }` ngay sau dòng `pollster = { workspace = true }` (trong mục dev-dependencies native).
- [ ] **Bước 2: Tạo `review_pack.rs` và `raw_to_f32.py`.**

```rust
//! Gói ảnh duyệt bằng mắt (spec GĐ1b1 mục 3.8): mỗi thanh ở 5 mức trên ảnh tổng hợp và ảnh RAW do chủ dự án chọn;
//! contrast và đường cong in hai hàng, phương án A (Oklab L) và B (từng kênh sRGB) cạnh nhau.
//! Dùng: cargo run --release -p edp-engine --example review_pack -- <thư mục đích> [--raw <tệp.f32>]...
//! Mỗi tệp .f32 (linear Rec.2020, RGB float32 xen kẽ) cần một tệp .json cùng tên chứa {"width":..,"height":..}
//! (do tools/raw-bridge/raw_to_f32.py sinh ra). Kết quả là PNG 8-bit sRGB và README.md mô tả cột và hàng.
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::params;
use edp_engine::testutil::{chart24, gradient, gray_ramp, lut_for};
use edp_engine::{Renderer, ToneSpace};
use std::path::{Path, PathBuf};

struct Spec {
    name: &'static str,
    title: &'static str,
    labels: [&'static str; 5],
    /// Có phụ thuộc phương án không gian (in hàng A và B).
    dependent: bool,
    json: fn(usize) -> String,
}

const SLIDER_LABELS: [&str; 5] = ["-100", "-50", "0", "+50", "+100"];
const KELVIN: [f64; 5] = [3000.0, 4500.0, 6500.0, 9000.0, 12000.0];
const TINT: [f64; 5] = [-150.0, -75.0, 0.0, 75.0, 150.0];
const SLIDER: [f64; 5] = [-100.0, -50.0, 0.0, 50.0, 100.0];
const CURVE_D: [f64; 5] = [-0.10, -0.05, 0.0, 0.05, 0.10];

fn specs() -> Vec<Spec> {
    vec![
        Spec { name: "wb_kelvin", title: "Cân bằng trắng: kelvin (tint 0); 6500 là không đổi", labels: ["3000", "4500", "6500", "9000", "12000"], dependent: false,
               json: |i| format!(r#"{{"base":{{"wb":{{"mode":"manual","kelvin":{},"tint":0}}}}}}"#, KELVIN[i]) },
        Spec { name: "wb_tint", title: "Cân bằng trắng: tint (kelvin 6500); dương về magenta", labels: SLIDER_LABELS, dependent: false,
               json: |i| format!(r#"{{"base":{{"wb":{{"mode":"manual","kelvin":6500,"tint":{}}}}}}}"#, TINT[i]) },
        Spec { name: "shadows", title: "Shadows", labels: SLIDER_LABELS, dependent: false, json: |i| format!(r#"{{"tone":{{"shadows":{}}}}}"#, SLIDER[i]) },
        Spec { name: "highlights", title: "Highlights", labels: SLIDER_LABELS, dependent: false, json: |i| format!(r#"{{"tone":{{"highlights":{}}}}}"#, SLIDER[i]) },
        Spec { name: "whites", title: "Whites", labels: SLIDER_LABELS, dependent: false, json: |i| format!(r#"{{"tone":{{"whites":{}}}}}"#, SLIDER[i]) },
        Spec { name: "blacks", title: "Blacks", labels: SLIDER_LABELS, dependent: false, json: |i| format!(r#"{{"tone":{{"blacks":{}}}}}"#, SLIDER[i]) },
        Spec { name: "contrast", title: "Contrast: hàng trên phương án A (Oklab L), hàng dưới phương án B (từng kênh sRGB)", labels: SLIDER_LABELS, dependent: true,
               json: |i| format!(r#"{{"tone":{{"contrast":{}}}}}"#, SLIDER[i]) },
        Spec { name: "curve_s", title: "Đường cong chữ S (độ lệch d ở hai điểm 0,25 và 0,75): hàng trên A, hàng dưới B", labels: ["-0.10", "-0.05", "0", "+0.05", "+0.10"], dependent: true,
               json: |i| {
                   let d = CURVE_D[i];
                   format!(r#"{{"tone":{{"curve":{{"points":[[0,0],[0.25,{}],[0.75,{}],[1,1]]}}}}}}"#, 0.25 - d, 0.75 + d)
               } },
    ]
}

fn to_rgb8(img: &ImageBuf) -> Vec<u8> {
    img.data.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect()
}

fn write_png(path: &Path, w: u32, h: u32, rgb8: &[u8]) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut enc = png::Encoder::new(file, w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgb8).unwrap();
}

fn read_raw_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu tệp .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap();
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out_dir = PathBuf::from(args.next().expect("cần thư mục đích"));
    let mut sources: Vec<(String, ImageBuf)> = vec![
        ("gray_ramp".into(), gray_ramp(512, 64)),
        ("gradient".into(), gradient(384, 256)),
        ("chart24".into(), chart24(48)),
    ];
    while let Some(a) = args.next() {
        assert_eq!(a, "--raw", "tham số không biết: {a}");
        let p = PathBuf::from(args.next().expect("--raw cần đường dẫn"));
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        sources.push((format!("raw_{name}"), read_raw_f32(&p)));
    }
    std::fs::create_dir_all(&out_dir).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let gap = 8u32;
    let mut index = Vec::new();
    for (sname, img) in &sources {
        for spec in specs() {
            let rows: Vec<ToneSpace> = if spec.dependent { vec![ToneSpace::OklabL, ToneSpace::PerChannelSrgb] } else { vec![ToneSpace::OklabL] };
            let (cw, ch) = (img.width, img.height);
            let (w, h) = (5 * cw + 6 * gap, rows.len() as u32 * ch + (rows.len() as u32 + 1) * gap);
            let mut canvas = vec![32u8; (w * h * 3) as usize];
            for (ri, space) in rows.iter().enumerate() {
                r.tone_space = *space;
                for ci in 0..5 {
                    let recipe = Recipe::from_json(&(spec.json)(ci)).unwrap();
                    let lut = lut_for(&recipe);
                    let out = pollster::block_on(r.render(&recipe, lut.as_ref(), img)).unwrap();
                    let px = to_rgb8(&out);
                    let (x0, y0) = (gap + ci as u32 * (cw + gap), gap + ri as u32 * (ch + gap));
                    for y in 0..ch {
                        let src = (y * cw * 3) as usize;
                        let dst = (((y0 + y) * w + x0) * 3) as usize;
                        canvas[dst..dst + (cw * 3) as usize].copy_from_slice(&px[src..src + (cw * 3) as usize]);
                    }
                }
            }
            let file = format!("{sname}__{}.png", spec.name);
            write_png(&out_dir.join(&file), w, h, &canvas);
            index.push((file, spec.title, spec.labels, rows.len()));
        }
    }
    let mut md = String::from("# Gói ảnh duyệt bằng mắt GĐ1b1\n\n");
    md.push_str("Mỗi tệp PNG là một thanh trên một ảnh nguồn. Năm cột là năm mức theo thứ tự trái sang phải (nhãn dưới đây). ");
    md.push_str("Tệp có hai hàng: hàng trên là **phương án A** (contrast và đường cong chỉ đổi kênh L của Oklab, giữ màu), hàng dưới là **phương án B** (áp từng kênh R, G, B ở dạng sRGB mã hóa). ");
    md.push_str("Ảnh nguồn: `gray_ramp`, `gradient`, `chart24` là ảnh tổng hợp; `raw_*` là ảnh RAW do chủ dự án chọn (đã thu nhỏ). Cột giữa của thanh có giá trị 0 hoặc 6500/0 luôn là ảnh gốc.\n\n");
    md.push_str("## Tham số thẩm mỹ đang dùng (đề xuất, chỉnh theo mắt chủ dự án; `crates/edp-engine/src/params.rs`)\n\n");
    md.push_str(&format!("- Tint ±150 tương ứng |Duv| = {}\n- Contrast ±100 tương ứng gain g = 2^(±{})\n", params::WB_TINT_DUV_AT_150, params::CONTRAST_RANGE));
    for (n, z) in [("Shadows", params::SHADOWS), ("Highlights", params::HIGHLIGHTS), ("Whites", params::WHITES), ("Blacks", params::BLACKS)] {
        md.push_str(&format!("- {n}: cửa sổ theo u = log2(Y/0,18) từ {} đến {}, biên độ {} stop\n", z.lo, z.hi, z.range_ev));
    }
    md.push_str(&format!("- Kelvin được kẹp vào [{}, {}] K (giới hạn của công thức Planckian đã dùng)\n\n", params::WB_MODEL_MIN_KELVIN, params::WB_MODEL_MAX_KELVIN));
    md.push_str("## Danh sách tệp\n\n");
    for (file, title, labels, rows) in &index {
        md.push_str(&format!("- `{file}`: {title}; cột: {}; {} hàng\n", labels.join(" | "), rows));
    }
    std::fs::write(out_dir.join("README.md"), md).unwrap();
    println!("đã ghi {} ảnh và README.md vào {}", index.len(), out_dir.display());
}
```

- Ví dụ `tone_diag` đo giúp chọn A hoặc B (chỉ in số: đổi bão hòa, lệch hue, tỉ lệ pixel ra ngoài gam của contrast -50, +50 và +100):

```rust
//! Số đo giúp chọn giữa phương án A (Oklab L) và B (từng kênh sRGB) cho contrast: với mỗi mức contrast, đo trên ảnh
//! tổng hợp và (nếu có) ảnh RAW đã thu nhỏ: đổi bão hòa (chroma Oklab), lệch hue (độ), tỉ lệ pixel ra ngoài gam sRGB.
//! Dùng: cargo run --release -p edp-engine --example tone_diag -- [--raw <tệp.f32>]
//! Chỉ in số; không ghi, không hiển thị ảnh.
use edp_core::{ImageBuf, Recipe};
use edp_engine::reference::{self, color::*};
use edp_engine::testutil::chart24;
use edp_engine::ToneSpace;

fn chroma_hue(rgb: [f64; 3]) -> (f64, f64) {
    let lab = rec2020_to_oklab(rgb);
    ((lab[1] * lab[1] + lab[2] * lab[2]).sqrt(), lab[2].atan2(lab[1]).to_degrees())
}

fn out_of_srgb(rgb: [f64; 3]) -> bool {
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    s.iter().any(|v| *v < -1e-3 || *v > 1.0 + 1e-3)
}

struct Stats {
    mean_chroma_change_pct: f64,
    mean_abs_hue_shift_deg: f64,
    max_abs_hue_shift_deg: f64,
    out_of_gamut_pct: f64,
    pixels_used: usize,
}

fn measure(img: &ImageBuf, slider: f64, space: ToneSpace) -> Stats {
    let g = reference::tone::contrast_gain(slider);
    let (mut dc, mut dh, mut dhmax, mut oog, mut used, mut n) = (0.0, 0.0, 0.0f64, 0usize, 0usize, 0usize);
    for i in 0..(img.width * img.height) as usize {
        let rgb = [img.data[i * 3] as f64, img.data[i * 3 + 1] as f64, img.data[i * 3 + 2] as f64];
        // chỉ xét giá trị trong gam có nghĩa (không âm)
        if rgb.iter().any(|v| *v < 0.0) {
            continue;
        }
        n += 1;
        let out = reference::tone::apply_tone(rgb, space, Some(g), None);
        if out_of_srgb(out) && !out_of_srgb(rgb) {
            oog += 1;
        }
        let (c0, h0) = chroma_hue(rgb);
        if c0 < 0.02 {
            continue; // gần xám: hue không có nghĩa
        }
        let (c1, h1) = chroma_hue(out);
        let mut d = (h1 - h0).abs();
        if d > 180.0 {
            d = 360.0 - d;
        }
        dc += c1 / c0 - 1.0;
        dh += d;
        dhmax = dhmax.max(d);
        used += 1;
    }
    let used_f = used.max(1) as f64;
    Stats { mean_chroma_change_pct: 100.0 * dc / used_f, mean_abs_hue_shift_deg: dh / used_f, max_abs_hue_shift_deg: dhmax, out_of_gamut_pct: 100.0 * oog as f64 / n.max(1) as f64, pixels_used: used }
}

fn read_raw(path: &str) -> ImageBuf {
    let p = std::path::Path::new(path);
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p.with_extension("json")).unwrap()).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(p).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn main() {
    let mut sources: Vec<(String, ImageBuf)> = vec![("chart24 (bảng 24 màu tổng hợp)".into(), chart24(8))];
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        assert_eq!(a, "--raw");
        let p = args.next().expect("--raw cần đường dẫn");
        sources.push((format!("RAW {p}"), read_raw(&p)));
    }
    let _ = Recipe::default();
    println!("Contrast so với ảnh gốc; chroma và hue tính trong Oklab, chỉ trên pixel có chroma từ 0,02 trở lên.");
    println!("'ra ngoài gam' = tỉ lệ pixel vốn nằm trong gam sRGB nhưng sau contrast có kênh sRGB tuyến tính ngoài [0, 1] (sẽ bị cắt ở đầu ra).\n");
    for (name, img) in &sources {
        println!("== {name}");
        println!("{:>9} | {:>5} | {:>16} | {:>14} | {:>13} | {:>11}", "contrast", "p.án", "đổi chroma (TB)", "lệch hue (TB)", "lệch hue max", "ra ngoài gam");
        for slider in [-50.0, 50.0, 100.0] {
            for (label, space) in [("A", ToneSpace::OklabL), ("B", ToneSpace::PerChannelSrgb)] {
                let s = measure(img, slider, space);
                println!(
                    "{:>+9.0} | {:>5} | {:>+15.1}% | {:>12.2}° | {:>11.2}° | {:>10.2}%  (n={})",
                    slider, label, s.mean_chroma_change_pct, s.mean_abs_hue_shift_deg, s.max_abs_hue_shift_deg, s.out_of_gamut_pct, s.pixels_used
                );
            }
        }
        println!();
    }
}
```

```python
"""Cầu nối RAW tạm cho gói ảnh duyệt GĐ1b1 (mã ném đi, không thay `edp-raw` của phần (c)).

Giải mã một tệp RAW bằng rawpy (LibRaw) giống bước decode của spike S-1: cân bằng trắng của máy, không tự sáng,
16-bit, Rec.2020 tuyến tính, demosaic AHD; chuyển sang float32 trong [0, 1]; thu nhỏ bằng trung bình khối trong ánh sáng
tuyến tính (đúng về vật lý); ghi `<tên>.f32` (RGB float32 little-endian xen kẽ) và `<tên>.json` ({"width","height"}).

Dùng (từ thư mục gốc dự án, bằng venv của spikes):
    spikes\\.venv\\Scripts\\python.exe tools\\raw-bridge\\raw_to_f32.py <tệp RAW> --out target\\review\\b1\\raw [--long-edge 800]
    spikes\\.venv\\Scripts\\python.exe tools\\raw-bridge\\raw_to_f32.py --selftest <thư mục> (kiểm logic, không cần RAW)
Chỉ chạy trên tệp mà chủ dự án chọn. Không mở, không gửi ảnh đi đâu; chỉ ghi tệp số ra máy.
"""
import argparse
import json
import math
import sys
from pathlib import Path

import numpy as np


def block_average(a, f):
    """Trung bình khối f x f của ảnh (H, W, 3) float32; cắt phần dư ở rìa phải và dưới."""
    h, w = a.shape[0] // f * f, a.shape[1] // f * f
    return a[:h, :w].reshape(h // f, f, w // f, f, 3).mean(axis=(1, 3), dtype=np.float32)


def factor_for(shape, long_edge):
    return max(1, math.ceil(max(shape[0], shape[1]) / long_edge))


def downsample(a, long_edge):
    f = factor_for(a.shape, long_edge)
    return block_average(a, f) if f > 1 else a


def write_f32(out_dir, name, a):
    out_dir.mkdir(parents=True, exist_ok=True)
    a = np.ascontiguousarray(a, dtype="<f4")
    (out_dir / f"{name}.f32").write_bytes(a.tobytes())
    (out_dir / f"{name}.json").write_text(json.dumps({"width": int(a.shape[1]), "height": int(a.shape[0])}), encoding="utf-8")


def decode_linear_rec2020(path):
    import rawpy  # chỉ cần khi giải mã thật

    with rawpy.imread(str(path)) as raw:
        rgb16 = raw.postprocess(use_camera_wb=True, no_auto_bright=True, output_bps=16,
                                output_color=rawpy.ColorSpace.Rec2020, gamma=(1, 1),
                                demosaic_algorithm=rawpy.DemosaicAlgorithm.AHD)
    return rgb16.astype(np.float32) / 65535.0


def selftest(out_dir):
    # 1) trung bình khối đúng trên mảng hằng và mảng dốc
    c = np.full((8, 8, 3), 0.25, dtype=np.float32)
    assert np.allclose(block_average(c, 4), 0.25) and block_average(c, 4).shape == (2, 2, 3)
    ramp = np.tile(np.arange(8, dtype=np.float32)[None, :, None], (8, 1, 3))
    avg = block_average(ramp, 2)
    assert np.allclose(avg[0, :, 0], [0.5, 2.5, 4.5, 6.5]), avg[0, :, 0]
    # 2) cắt phần dư và hệ số thu nhỏ
    assert block_average(np.zeros((9, 10, 3), np.float32), 4).shape == (2, 2, 3)
    assert factor_for((4000, 6000), 800) == 8 and factor_for((500, 700), 800) == 1
    assert downsample(np.zeros((4000, 6000, 3), np.float32), 800).shape == (500, 750, 3)
    # 3) ghi và đọc lại tiêu đề, độ dài tệp
    sample = np.stack([np.linspace(0, 1, 96, dtype=np.float32)[None, :].repeat(64, 0)] * 3, axis=-1)
    write_f32(out_dir, "selftest_sample", sample)
    meta = json.loads((out_dir / "selftest_sample.json").read_text(encoding="utf-8"))
    assert meta == {"width": 96, "height": 64}
    back = np.frombuffer((out_dir / "selftest_sample.f32").read_bytes(), dtype="<f4").reshape(64, 96, 3)
    assert np.array_equal(back, sample)
    print("selftest đạt; đã ghi mẫu tổng hợp vào", out_dir / "selftest_sample.f32")


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("raw", nargs="?", help="tệp RAW do chủ dự án chọn")
    ap.add_argument("--out", help="thư mục đích")
    ap.add_argument("--long-edge", type=int, default=800)
    ap.add_argument("--selftest", metavar="DIR", help="kiểm logic và ghi mẫu tổng hợp vào DIR")
    a = ap.parse_args()
    if a.selftest:
        selftest(Path(a.selftest))
        return 0
    if not a.raw or not a.out:
        ap.error("cần <tệp RAW> và --out (hoặc dùng --selftest)")
    img = downsample(decode_linear_rec2020(a.raw), a.long_edge)
    name = Path(a.raw).stem
    write_f32(Path(a.out), name, img)
    print(f"đã ghi {name}.f32 ({img.shape[1]}x{img.shape[0]}) vào {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
```

- [ ] **Bước 3: Chạy tự kiểm của cầu nối** (không cần RAW) rồi sinh gói ảnh với ảnh tổng hợp:

```bash
cd /e/Project/EDP && spikes/.venv/Scripts/python.exe tools/raw-bridge/raw_to_f32.py --selftest target/review/b1/raw && source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo run --release -q -p edp-engine --example review_pack -- target/review/b1 --raw target/review/b1/raw/selftest_sample.f32 2>&1 | tail -3 && ls target/review/b1 | wc -l
```

Kỳ vọng: `selftest đạt; đã ghi mẫu tổng hợp ...`; `đã ghi 32 ảnh và README.md vào target/review/b1` (4 nguồn × 8 thanh); thư mục có 34 mục (32 PNG, `README.md`, thư mục `raw`).
- [ ] **Bước 3b: Chạy `tone_diag`** (chỉ ảnh tổng hợp và mẫu tổng hợp, không RAW thật):

```bash
cd /e/Project/EDP && source /e/tools/edp-env.sh && cargo run --release -q -p edp-engine --example tone_diag -- --raw target/review/b1/raw/selftest_sample.f32 2>&1 | tail -30
```

Kỳ vọng: bảng cho `chart24` với các hàng contrast -50, +50, +100, mỗi mức hai dòng A và B. Khi kiểm chứng trên `chart24`: phương án A có đổi chroma +0.0% và lệch hue 0.00° (do cấu tạo), ra ngoài gam 12.50% ở contrast +50 và +100 (3 trong 24 màu); phương án B có lệch hue trung bình khoảng 1 đến 2° (tối đa 7.54° ở +100) và ra ngoài gam 0.00%. Ghi bảng vào báo cáo.
- [ ] **Bước 4: Kiểm nhanh một ảnh tổng hợp** (được phép xem vì là ảnh do mã sinh): mở `target/review/b1/chart24__contrast.png` và `target/review/b1/gray_ramp__wb_kelvin.png`; ghi một câu mô tả điều thấy (ví dụ: contrast phẳng và dốc đúng chiều; kelvin thấp ngả xanh, cao ngả ấm, cột giữa là ảnh gốc). **Không** mở bất kỳ ảnh nào bắt đầu bằng `raw_` ngoài `raw_selftest_sample`.
- [ ] **Bước 5: Báo cáo Task 7** (trạng thái, đầu ra Bước 3, mô tả Bước 4).

---
### Task 8: Kết quả, tài liệu và bàn giao duyệt bằng mắt

**Spec:** mục 5 (tiêu chí 1, 2, 3, 4, 6). **Phụ thuộc:** Task 7. **Files:** tạo `docs/gd1/GD1b1-results.md`, `docs/gd1/GD1b1.json`; sửa `CLAUDE.md`, `docs/architecture/architecture.md` (dòng ghi chú, không đổi trạng thái ADR).

- [ ] **Bước 1: Chạy toàn bộ test và ghi số.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test --workspace -- --test-threads=1 2>&1 | grep -E "Running|running [0-9]+ tests|test result|FAILED|panicked"
```

Kỳ vọng: `edp_core` 13; `edp_engine` lib 62; `b1_parity` 4; `golden` 2; `gpu_parity` 3; `edp_wasm` 0; không lỗi.

- [ ] **Bước 2: Viết `docs/gd1/GD1b1-results.md`** (tiếng Việt, mọi số lấy từ lệnh của Task 1 đến 8, ghi tên lệnh). Cấu trúc bắt buộc:

```markdown
# GĐ1b1 — Kết quả: cân bằng trắng, vùng tông, contrast, đường cong

Ngày: <ngày>. Spec: docs/superpowers/specs/2026-11-08-edp-gd1b1-tone-wb-design.md. Plan: docs/superpowers/plans/2026-11-09-edp-gd1b1-tone-wb.md.

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | cargo test --workspace và build wasm32 đạt | PASS/FAIL/BLOCKED | <số test theo binary, Task 8 Bước 1; wasm Task 6> |
| 2 | Test tính chất đạt trên CPU và GPU | PASS/FAIL/BLOCKED | <tên các test: wb, tone, b1_parity> |
| 3 | GPU khớp CPU f64 trên 5 backend, cả A và B; tile giống từng bit | PASS/FAIL/BLOCKED | <ΔE2000 và lệch 8-bit theo backend: Task 5 Bước 3; trình duyệt: Task 6 Bước 3> |
| 4 | Nguồn số liệu mới có URL và đã đối chiếu bằng test | PASS/FAIL/BLOCKED | <3 nguồn trong bảng của plan, tên test> |
| 5 | Chủ dự án duyệt bằng mắt, chọn A hoặc B, chốt tham số | PENDING_OWNER | gói ảnh ở target/review/b1 (README.md) |
| 6 | Tài liệu này và GD1b1.json | PASS | tệp này |

Tổng: <số PASS>/6; tiêu chí 5 đang PENDING_OWNER nên (b1) CHƯA được tuyên bố đóng.

## Kết quả đo
<bảng theo backend: ΔE2000 tối đa, lệch 8-bit tối đa, số ca; golden; trình duyệt (so với golden và so với CPU)>

## Phát hiện
1. wasm: <mô tả giới hạn 64 thiết bị WebGPU và cách xử lý, số lần quan sát>
2. <mọi điều quan sát khác; chỉ ghi điều đo được, không suy diễn nguyên nhân>

## Số đo giúp chọn A hoặc B (từ `tone_diag`)
<bảng từ Task 7 Bước 3b; nêu rõ: A giữ hue và chroma theo cấu tạo nhưng một phần màu sáng bão hòa ra ngoài gam sRGB (bị cắt ở đầu ra); B không ra ngoài gam nhưng lệch hue; chưa có số trên ảnh RAW thật trong lần thực thi này>

## Khai báo giới hạn và điểm lệch (bài học review cuối của (a))
- Kelvin trên 25000 K bị kẹp ở 25000 K vì hàm Planckian chỉ hợp lệ đến 25000 K; chủ dự án đã chọn giữ kẹp (2026-11-09). Mất tối đa khoảng 1,2 ΔE2000 ở 50000 K nếu đường màu vật đen tiếp tục đổi (ước tính của trợ lý, nội suy theo mired tới giới hạn T->vô cùng của trang nguồn).
- Hệ số Kim suy ra từ chuỗi ký tự bị mất dấu mũ; được kiểm chéo với Krystek (lệch uv tối đa 2.9e-4), không phải đối chiếu với văn bản gốc.
- Ma trận Bradford: dấu âm xác định bằng phép thử với ma trận D65 sang D50 của W3C (tóm tắt do công cụ đọc, chưa đối chiếu văn bản gốc).
- Tham số thẩm mỹ (WB_TINT_DUV_AT_150, CONTRAST_RANGE, cửa sổ và biên độ bốn vùng tông) là đề xuất, chưa được mắt chủ dự án duyệt.
- Golden sinh từ NVIDIA Vulkan (chủ dự án chấp nhận ở GĐ1a). Bảng đường cong Fritsch-Carlson dùng chung giữa CPU và GPU (đã khai báo ở GĐ1a).
- Ảnh vào lưu f16 (ADR-005) và ảnh ra rgba16float: sàn độ chính xác; test dùng tham chiếu nhận ảnh vào qua f16 như GĐ1a.
- Tile chỉ kiểm trên một ảnh nhiễu 100x60 cho 45 ca, native; chưa có tile có halo.
- Gói ảnh RAW chưa tạo: chờ chủ dự án chọn tệp.

## Việc chờ chủ dự án
1. Chọn tệp RAW dùng cho gói ảnh (mặc định: không tệp nào).
2. Xem gói ảnh, chọn phương án A hoặc B, nêu tham số cần chỉnh.
3. (đã xong) Kelvin trên 25000 K: giữ kẹp.
```

- [ ] **Bước 3: Viết `docs/gd1/GD1b1.json`** (UTF-8, không BOM, bằng công cụ Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd1/GD1b1.json',encoding='utf-8'))"`): khóa `phase` ("GD1b1"), `date`, `criteria` (c1 đến c6, giá trị `PASS`/`FAIL`/`BLOCKED`/`PENDING_OWNER`), `numbers` (tests theo binary; `max_de2000` và `max_level8` theo backend; trình duyệt; wasm_bytes), `findings`, `pending_owner` (mảng ba việc ở trên).
- [ ] **Bước 4: Sửa `CLAUDE.md`:** thêm một dòng trạng thái GĐ1b1 (kết quả, tiêu chí 5 PENDING_OWNER, đường dẫn `docs/gd1/GD1b1-results.md` và `target/review/b1/README.md`); đổi dòng spec GĐ1b1 trong bảng bản đồ tài liệu thành "đã duyệt 2026-11-08; plan: docs/superpowers/plans/2026-11-09-edp-gd1b1-tone-wb.md; kết quả: docs/gd1/GD1b1-results.md". Không sửa dòng nào khác.
- [ ] **Bước 5: Sửa `docs/architecture/architecture.md`:** cuối ADR-005 thêm một dòng bắt đầu `- **Kiểm chứng GĐ1b1 (<ngày>):**` nêu: Oklab L và hai phương án so cạnh đã chạy trên 5 backend (số), tiêu chí duyệt bằng mắt đang PENDING_OWNER. **Không đổi dòng `Trạng thái`.**
- [ ] **Bước 6: Báo cáo Task 8** (trạng thái; tệp đã tạo/sửa; đầu ra Bước 1; đường dẫn gói ảnh `target/review/b1/`).

---

## Tự rà soát plan (người lập plan)

1. **Phủ spec:** mục 2 (1 đến 5) → Task 2, 3, 4, 1, 5, 7; mục 3.2 → Task 1; 3.3 → Task 2; 3.4, 3.5, 3.6 → Task 3 và 4; 3.7 → Task 4; 3.8 → Task 7; mục 4 (test tính chất, so CPU, golden, trình duyệt) → Task 2, 3, 5, 6; mục 5 → Task 8; mục 6 → bảng nguồn số liệu và phần khai báo.
2. **Chỗ cố ý ngoài spec hoặc đã quyết trong plan:** (a) dùng xấp xỉ **Kim** (xy, 1667 đến 25000 K) thay cho Krystek làm hàm Planckian chính (một nguồn, một dải); Krystek chỉ dùng để kiểm chéo trong test; (b) kelvin trên 25000 K bị **kẹp**, chủ dự án đã chọn giữ (2026-11-09); (c) ca golden của GĐ1a giữ tên cũ trong `cases()` và **cùng một thư mục golden**; (d) wasm dùng lại một `Renderer` (phát hiện giới hạn 64 thiết bị); (e) thêm thư viện `png` 0.18.1 (giấy phép tự do, ghim phiên bản; chỉ dùng trong ví dụ); (f) `ToneSpace` là trường công khai của `Renderer`, tạm thời, bị xóa sau khi chủ dự án chọn phương án.
3. **Kiểu và tên:** `Prepared`, `OpSig`, `Case`, `ToneSpace::{OklabL, PerChannelSrgb}`, `Renderer.tone_space`, `reference::render_with_space` dùng nhất quán (đã biên dịch cùng nhau).
