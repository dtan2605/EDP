# GĐ1d17 Chủ đề thích ứng — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:subagent-driven-development. Steps dùng `- [ ]`.

**Goal:** Chủ đề có `target` (khoảng số đo ảnh kết quả); sau auto-edit, render thử bản 512 px, đo, chỉnh phơi sáng, contrast, vibrance, ấm lạnh tối đa 3 vòng; khử nhiễu theo mức nhiễu đo được.

**Architecture:** `edp-analyze` thêm số đo ảnh ra và mức nhiễu (CPU thuần). `edp-theme` thêm `Target`, `adapt`, `auto_edit_adaptive` nhận hàm render tiêm từ nơi gọi (không phụ thuộc engine). `edp-engine::reference` thêm `render_for_measure` và `shrink_for_measure`. `edp-api` (job auto-edit, xem trước chủ đề) và `edp-auto` gọi `auto_edit_adaptive`.

**Tech Stack:** Rust (workspace hiện có), numpy cho bản tham chiếu.

**Spec:** `docs/superpowers/specs/2026-11-26-edp-gd1d17-adaptive-themes-design.md`

## Global Constraints
- Không `git init`, không commit. Viết tệp `.rs`, `.py`, `.json`, `.md` bằng công cụ Write/Edit (không `Set-Content`/`Out-File`).
- Mỗi phiên PowerShell chạy `. E:\tools\edp-env.ps1` trước `cargo`.
- `edp-analyze`, `edp-theme` phải vẫn build được `wasm32-unknown-unknown` (không I/O, không thread, không phụ thuộc mới).
- Chủ đề **không** có `target` thì Recipe giống từng bit như trước (mọi test cũ giữ nguyên).
- Comment và thông báo bằng tiếng Việt như mã xung quanh.
- Không sửa `docs/brd`, `docs/srs`, `docs/diagrams`.

---

### Task 1: `edp-analyze` — số đo ảnh ra và mức nhiễu

**Files:** Create `crates/edp-analyze/src/output.rs`; Modify `crates/edp-analyze/src/lib.rs` (thêm `mod output; pub use output::{...}`); Create `tools/themes/output_metrics_reference.py`; Create `crates/edp-analyze/tests/output_reference.rs`.

**Produces:** `pub struct OutputMetrics { pub l_median: f64, pub l_spread: f64, pub chroma_mean: f64, pub warmth: Option<f64>, pub clip_hi: f64, pub clip_lo: f64 }`, `pub fn output_metrics(img: &ImageBuf) -> Result<OutputMetrics, AnalyzeError>`, `pub fn noise_sigma(img: &ImageBuf, ev: f64) -> Result<f64, AnalyzeError>`.

- [ ] **Step 1: viết `output.rs`** đúng như sau:

```rust
//! Số đo ảnh KẾT QUẢ (sRGB đã mã hóa, 0..1) cho chủ đề thích ứng (spec GĐ1d17 mục 3.1) và mức nhiễu (mục 3.2).
use crate::AnalyzeError;
use edp_core::ImageBuf;

/// Số ngăn histogram của L trên [0, 1].
pub const OUT_BINS: usize = 4096;
pub const WARMTH_MAX_CHROMA: f64 = 0.08;
pub const WARMTH_L_MIN: f64 = 0.2;
pub const WARMTH_L_MAX: f64 = 0.95;
pub const WARMTH_MIN_FRACTION: f64 = 0.02;
pub const CLIP_HI: f32 = 0.995;
pub const CLIP_LO: f32 = 0.005;
pub const NOISE_LONG_EDGE: u32 = 1024;
/// Bỏ phần trăm điểm có |Laplace| lớn nhất (cạnh, kết cấu) khi ước lượng nhiễu.
pub const NOISE_DROP_TOP: f64 = 0.10;
const LUMA2020: [f64; 3] = [0.2627, 0.6780, 0.0593];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutputMetrics {
    pub l_median: f64,
    pub l_spread: f64,
    pub chroma_mean: f64,
    pub warmth: Option<f64>,
    pub clip_hi: f64,
    pub clip_lo: f64,
}

fn srgb_decode(v: f64) -> f64 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

/// Oklab của sRGB tuyến tính (Ottosson 2020).
pub fn oklab_srgb_linear(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    (
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    )
}

/// Bách phân vị p của histogram L: điểm giữa ngăn đầu tiên có tổng tích lũy ≥ ceil(p·n) (tối thiểu 1).
fn hist_quantile(hist: &[u64], n: u64, p: f64) -> f64 {
    let target = ((p * n as f64).ceil() as u64).max(1);
    let mut acc = 0u64;
    for (i, &c) in hist.iter().enumerate() {
        acc += c;
        if acc >= target {
            return (i as f64 + 0.5) / OUT_BINS as f64;
        }
    }
    1.0 - 0.5 / OUT_BINS as f64
}

pub fn output_metrics(img: &ImageBuf) -> Result<OutputMetrics, AnalyzeError> {
    let n = img.width as u64 * img.height as u64;
    if n == 0 {
        return Err(AnalyzeError::EmptyImage);
    }
    let mut hist = vec![0u64; OUT_BINS];
    let (mut chroma_sum, mut warm_sum, mut warm_n, mut hi, mut lo) = (0.0f64, 0.0f64, 0u64, 0u64, 0u64);
    for px in img.data.chunks_exact(3) {
        if !(px[0].is_finite() && px[1].is_finite() && px[2].is_finite()) {
            return Err(AnalyzeError::NonFinite);
        }
        let mx = px[0].max(px[1]).max(px[2]);
        if mx >= CLIP_HI { hi += 1; }
        if mx <= CLIP_LO { lo += 1; }
        let c = |v: f32| srgb_decode((v as f64).clamp(0.0, 1.0));
        let (l, a, b) = oklab_srgb_linear(c(px[0]), c(px[1]), c(px[2]));
        let bin = ((l.clamp(0.0, 1.0) * OUT_BINS as f64) as usize).min(OUT_BINS - 1);
        hist[bin] += 1;
        let ch = (a * a + b * b).sqrt();
        chroma_sum += ch;
        if ch < WARMTH_MAX_CHROMA && (WARMTH_L_MIN..=WARMTH_L_MAX).contains(&l) {
            warm_sum += b;
            warm_n += 1;
        }
    }
    let p = |q: f64| hist_quantile(&hist, n, q);
    Ok(OutputMetrics {
        l_median: p(0.5),
        l_spread: p(0.95) - p(0.05),
        chroma_mean: chroma_sum / n as f64,
        warmth: (warm_n as f64 >= WARMTH_MIN_FRACTION * n as f64 && warm_n > 0).then(|| warm_sum / warm_n as f64),
        clip_hi: hi as f64 / n as f64,
        clip_lo: lo as f64 / n as f64,
    })
}

/// Độ lệch chuẩn nhiễu của luma tuyến tính (Rec.2020) sau khi nhân 2^ev (Immerkær 1996), trên lưới lấy mẫu cách k điểm
/// (k = ceil(cạnh dài / 1024), không trung bình để giữ nhiễu từng điểm), bỏ 10% điểm có |Laplace| lớn nhất.
pub fn noise_sigma(img: &ImageBuf, ev: f64) -> Result<f64, AnalyzeError> {
    let (w, h) = (img.width as usize, img.height as usize);
    if w == 0 || h == 0 {
        return Err(AnalyzeError::EmptyImage);
    }
    let k = ((w.max(h) as f64 / NOISE_LONG_EDGE as f64).ceil() as usize).max(1);
    let (sw, sh) = ((w + k - 1) / k, (h + k - 1) / k);
    if sw < 3 || sh < 3 {
        return Ok(0.0);
    }
    let gain = 2f64.powf(ev);
    let mut y = vec![0.0f64; sw * sh];
    for j in 0..sh {
        for i in 0..sw {
            let o = ((j * k) * w + i * k) * 3;
            let px = &img.data[o..o + 3];
            if !(px[0].is_finite() && px[1].is_finite() && px[2].is_finite()) {
                return Err(AnalyzeError::NonFinite);
            }
            let v = LUMA2020[0] * px[0] as f64 + LUMA2020[1] * px[1] as f64 + LUMA2020[2] * px[2] as f64;
            y[j * sw + i] = (v * gain).clamp(0.0, 1.0);
        }
    }
    let mut r: Vec<f64> = Vec::with_capacity((sw - 2) * (sh - 2));
    for j in 1..sh - 1 {
        for i in 1..sw - 1 {
            let g = |di: isize, dj: isize| y[(j as isize + dj) as usize * sw + (i as isize + di) as usize];
            let v = g(-1, -1) - 2.0 * g(0, -1) + g(1, -1) - 2.0 * g(-1, 0) + 4.0 * g(0, 0) - 2.0 * g(1, 0) + g(-1, 1) - 2.0 * g(0, 1) + g(1, 1);
            r.push(v.abs());
        }
    }
    r.sort_by(|a, b| a.partial_cmp(b).expect("hữu hạn"));
    let keep = ((r.len() as f64) * (1.0 - NOISE_DROP_TOP)).floor() as usize;
    if keep == 0 {
        return Ok(0.0);
    }
    let sum: f64 = r[..keep].iter().sum();
    Ok((std::f64::consts::PI / 2.0).sqrt() * sum / (6.0 * keep as f64))
}
```
Ghi chú: công thức gốc chia cho 6·(W−2)(H−2) trên toàn bộ điểm; ở đây chia cho 6·số điểm giữ lại (đã bỏ 10%), ghi rõ trong comment là biến thể của trợ lý.

- [ ] **Step 2: `lib.rs`**: thêm `mod output;` và `pub use output::{noise_sigma, oklab_srgb_linear, output_metrics, OutputMetrics};`.

- [ ] **Step 3: test đơn vị trong `output.rs`** (`#[cfg(test)] mod tests`): (a) ảnh xám đều 0,5 (sRGB mã hóa): `l_median` ≈ L của xám đó (sai ≤ 1/4096), `l_spread` < 1/4096·2, `chroma_mean` < 1e-3, `warmth` là `Some(|b| < 1e-3)`, `clip_hi = clip_lo = 0`; (b) ảnh nửa đen (0) nửa trắng (1): `clip_lo = clip_hi = 0,5`, `l_spread` > 0,99, `warmth = None` (không điểm nào trong [0,2; 0,95]); (c) màu cam bão hòa: `chroma_mean` > 0,1; (d) `noise_sigma` của ảnh phẳng là 0; ảnh phẳng 0,18 cộng nhiễu Gauss σ = 0,01 (LCG + Box–Muller tất định) cho kết quả trong ±25% của 0,01 (ev = 0); (e) `noise_sigma` với ev = 1 của cùng ảnh ≈ gấp đôi (±10%); (f) NaN → `NonFinite`; ảnh 0×0 → `EmptyImage`.

- [ ] **Step 4: bản tham chiếu numpy** `tools/themes/output_metrics_reference.py`: hàm `output_metrics(rgb_float32_HxWx3)` và `noise_sigma(rgb_linear, ev)` cài lại độc lập đúng công thức trên (histogram 4096 ngăn, cùng định nghĩa bách phân vị "điểm giữa ngăn đầu tiên đạt ceil(p·n)", cùng lưới lấy mẫu k, cùng bỏ 10% lớn nhất bằng sắp xếp). CLI: `py -3 tools/themes/output_metrics_reference.py <thư mục>`: với mỗi `<tên>.f32` + `<tên>.json` (width, height; dữ liệu f32 little-endian HxWx3) trong thư mục, tính `noise_sigma(ảnh, ev)` với ev đọc từ trường `exposure_ev` trong `<tên>.json` nếu có (không có thì 0), và `output_metrics` của ảnh `<tên>.out.f32` nếu có; ghi `output_reference.json` `{tên: {noise_sigma, output: {...}|null}}` vào thư mục đó.

- [ ] **Step 5: test so numpy** `crates/edp-analyze/tests/output_reference.rs`: đọc biến môi trường `EDP_OUTPUT_REF` (thư mục chứa `output_reference.json`); không có thì in "bỏ qua" và return (giống `EDP_GOBO_REF` ở `edp-core/tests/gobo.rs`). Với mỗi mục: so `noise_sigma` và các trường `output_metrics`, sai tương đối ≤ 1e-6 (hoặc tuyệt đối ≤ 1e-9 khi giá trị gần 0).

- [ ] **Step 6: chạy** `cargo test -p edp-analyze` (đạt), `cargo build -p edp-analyze --target wasm32-unknown-unknown` (đạt). Báo số test.

### Task 2: `edp-theme` — `Target`, `adapt`, `auto_edit_adaptive`

**Files:** Modify `crates/edp-theme/src/model.rs`, `crates/edp-theme/src/apply.rs`, `crates/edp-theme/src/personal.rs` (thêm `target: None` nơi dựng `Theme`), `crates/edp-theme/src/lib.rs`; Create `crates/edp-theme/src/adapt.rs`; test trong `crates/edp-theme/src/tests.rs` hoặc `adapt.rs`.

**Consumes:** Task 1 (`output_metrics`, `noise_sigma`, `OutputMetrics`).
**Produces:** `pub struct Target`, `pub struct NoiseTarget`, `Theme.target: Option<Target>`; `pub struct AdaptRound`, `pub struct AdaptReport`; `pub fn adapt<R>(result: &mut ThemeResult, theme: &Theme, img: &ImageBuf, masks: Option<&SubjectMasks>, render: R) -> Result<AdaptReport, ThemeError> where R: FnMut(&Recipe, &LayerMasks) -> Result<ImageBuf, String>`; `pub fn auto_edit_adaptive<F, R>(img: &ImageBuf, theme: &Theme, masks: F, render: R) -> Result<(ThemeResult, AdaptReport), ThemeError>` (F như `auto_edit_with_subject`).

- [ ] **Step 1: model.** Thêm (deny_unknown_fields, mọi trường `#[serde(default)]`):
```rust
pub struct NoiseTarget { pub sigma_lo: f64, pub sigma_hi: f64, pub denoise_luma_max: f64, pub denoise_chroma_max: f64, pub sharpen_min: f64 }
pub struct Target {
    pub l_median: Option<[f64; 2]>, pub l_spread: Option<[f64; 2]>, pub chroma_mean: Option<[f64; 2]>,
    pub warmth: Option<[f64; 2]>, pub clip_hi_max: Option<f64>, pub noise: Option<NoiseTarget>,
}
```
`RawTheme` và `Theme` thêm `target: Option<Target>` (`#[serde(default)]`). `from_json` kiểm: mỗi khoảng hữu hạn và `lo ≤ hi`; `l_median`, `l_spread` trong [0, 1]; `chroma_mean` trong [0, 0,5]; `warmth` trong [−0,2, 0,2]; `clip_hi_max` trong [0, 1]; `noise`: `0 < sigma_lo < sigma_hi`, `denoise_*_max` trong [0, 100], `sharpen_min` trong [0, 150]. Lỗi trả chuỗi tiếng Việt dạng `chủ đề {id}: target.<trường> ...` như `check_subject`. `personal.rs`: nơi tạo `Theme { ... }` thêm `target: None`.

- [ ] **Step 2: tách hàm nội bộ ở `apply.rs`**: `fn auto_edit_subject_inner<F>(img, theme, masks: F) -> Result<(ThemeResult, Option<SubjectMasks>), ThemeError>` chứa thân hiện tại của `auto_edit_with_subject` nhưng trả thêm mặt nạ; `auto_edit_with_subject` gọi nó và bỏ mặt nạ (hành vi không đổi). `apply_subject` giữ `pub(crate)`.

- [ ] **Step 3: `adapt.rs`** (hằng số và thuật toán đúng như dưới; `GAIN_*` là giá trị tạm, Task 4 thay bằng số đo):
```rust
pub const MAX_ROUNDS: usize = 3;
pub const EV_STEP_MAX: f64 = 1.0;
pub const EV_TOTAL_MAX: f64 = 1.5;
pub const EV_CLIP_STEP: f64 = 0.25;
pub const CONTRAST_STEP_MAX: f64 = 20.0;
pub const CONTRAST_TOTAL_MAX: f64 = 30.0;
pub const VIBRANCE_STEP_MAX: f64 = 20.0;
pub const VIBRANCE_TOTAL_MAX: f64 = 30.0;
pub const MIRED_STEP_MAX: f64 = 15.0;
pub const MIRED_TOTAL_MAX: f64 = 25.0;
pub const GAIN_CONTRAST: f64 = 0.002;   // Δl_spread / 1 đơn vị contrast (tạm)
pub const GAIN_VIBRANCE: f64 = 0.0004;  // Δchroma_mean / 1 đơn vị vibrance (tạm)
pub const GAIN_WARMTH: f64 = -0.0003;   // Δwarmth / 1 mired (tăng mired là lạnh hơn) (tạm)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptRound { pub metrics: OutputMetrics, pub d_ev: f64, pub d_contrast: f64, pub d_vibrance: f64, pub d_mired: f64 }

#[derive(Clone, Debug, PartialEq, Default)]
pub struct AdaptReport {
    /// Mỗi lần đo một mục; thay đổi ghi trong mục là thay đổi áp SAU lần đo đó (mục cuối: 0).
    pub rounds: Vec<AdaptRound>,
    pub final_metrics: Option<OutputMetrics>,
    /// Số đo còn ngoài khoảng sau vòng cuối, dạng "l_spread 0.41 ngoài [0.45, 0.55]".
    pub out_of_range: Vec<String>,
    pub noise_sigma: Option<f64>,
    pub denoise: Option<[f64; 2]>,
    pub sharpen: Option<f64>,
    /// Tổng đã chỉnh: [ev, contrast, vibrance, mired].
    pub totals: [f64; 4],
}
```
Thuật toán `adapt` (`t = theme.target`; `None` thì trả `AdaptReport::default()` ngay, không gọi `render`, Recipe không đổi):
1. Nếu `t.noise` có: `σ = noise_sigma(img, result.recipe.base.exposure)`; `k = clamp((σ − sigma_lo)/(sigma_hi − sigma_lo), 0, 1)`; `lerp(a, b) = a + (b − a)·k`; `denoise.luma = max(cũ, lerp(cũ, denoise_luma_max))`, `denoise.chroma` tương tự với `denoise_chroma_max`; `sharpen.amount = min(cũ, lerp(cũ, sharpen_min))`. Ghi `noise_sigma`, `denoise`, `sharpen` vào báo cáo.
2. `wb0 = result.recipe.base.wb` (sau bước subject). Tổng `ev_t, c_t, v_t, m_t = 0`. Độ dốc `kc, kv, kw = GAIN_*`. `prev: Option<(OutputMetrics, dc, dv, dm)> = None`.
3. Lặp `round in 0..=MAX_ROUNDS`:
   - `out = render(&result.recipe, &result.masks)?` (lỗi → `ThemeError::Internal`); `m = output_metrics(&out)?` (lỗi → `ThemeError::Analyze`).
   - Cập nhật độ dốc (secant) từ `prev`: `g = (m.x − pm.x)/d`; nhận `g` nếu `d ≠ 0`, `g` cùng dấu với độ dốc hiện tại và `|g|` lớn hơn 1e-5 (contrast), 1e-6 (vibrance), 1e-7 (warmth; cần cả hai `warmth` là `Some`).
   - `ok` = mọi đích thỏa: `l_median ≥ lo` (**cận trên không xét**: không bao giờ hạ ảnh sáng, spec 3.4), `l_spread`, `chroma_mean` trong khoảng, `warmth` trong khoảng hoặc `m.warmth = None`, `clip_hi ≤ clip_hi_max`. Nếu `ok` hoặc `round == MAX_ROUNDS`: đẩy `AdaptRound{metrics: m, 0, 0, 0, 0}`, `final_metrics = Some(m)`, dừng.
   - Phơi sáng: nếu `clip_hi > clip_hi_max` thì `d_ev = −EV_CLIP_STEP·(2 nếu clip_hi > 2·clip_hi_max, ngược lại 1)`; ngược lại nếu `l_median < lo` và `l_median > 1e-4` thì `d_ev = min(3·log2(mid/l_median), EV_STEP_MAX)` (mid = (lo+hi)/2). Kẹp tổng: `d = clamp(tổng + d, −MAX, MAX) − tổng`.
   - Contrast: `l_spread` ngoài khoảng → `dc = clamp((mid − l_spread)/kc, ±CONTRAST_STEP_MAX)`, kẹp tổng ±`CONTRAST_TOTAL_MAX`.
   - Vibrance: `chroma_mean` ngoài khoảng → tương tự với `kv`, `VIBRANCE_*`.
   - Ấm lạnh: `warmth` là `Some(w)` và ngoài khoảng → `dm = clamp((mid − w)/kw, ±MIRED_STEP_MAX)`, kẹp tổng ±`MIRED_TOTAL_MAX`.
   - Nếu cả bốn bằng 0: đẩy round với 0, `final_metrics = Some(m)`, dừng (không tiến được nữa).
   - Áp: `base.exposure += d_ev`; nếu `d_ev ≠ 0` và có cả `theme.subject` và `masks` thì gọi lại `apply_subject(result, s, img, masks)` (tính lại lớp da theo phơi sáng mới); `tone.contrast += dc`; `color.vibrance += dv`; cộng tổng; `base.wb = shift_wb(wb0, m_t)` với
```rust
fn shift_wb(wb: Wb, dm: f64) -> Wb {
    if dm == 0.0 { return wb; }
    let (k0, tint, mode) = if wb.mode == WbMode::AsShot { (6500.0, 0.0, WbMode::Manual) } else { (wb.kelvin, wb.tint, wb.mode) };
    let kelvin = (1e6 / (1e6 / k0 + dm)).clamp(2000.0, 50000.0);
    Wb { mode, kelvin, tint }
}
```
   - Đẩy `AdaptRound{metrics: m, d_ev, dc, dv, dm}`; `prev = Some((m, dc, dv, dm))`.
4. `out_of_range` từ `final_metrics` (mọi đích không thỏa theo định nghĩa `ok`, cộng `l_median` trên cận trên ghi thêm "(không hạ ảnh sáng)"). `totals = [ev_t, c_t, v_t, m_t]`. `result.clamped.extend(result.recipe.clamp_to_ranges())`; `result.recipe.validate()` (lỗi → `Internal`).

`auto_edit_adaptive`: gọi `auto_edit_subject_inner`, rồi `adapt(&mut result, theme, img, masks.as_ref(), render)`; trả `(result, report)`.

`lib.rs`: `mod adapt; pub use adapt::{adapt, auto_edit_adaptive, AdaptReport, AdaptRound};` và thêm `NoiseTarget, Target` vào `pub use model::{...}`. Giữ nguyên các export cũ.

- [ ] **Step 4: test** (trong `adapt.rs`, `#[cfg(test)]`). Hàm render giả, tất định, không cần engine: dựng ảnh sRGB 64×64 hai nửa xám có giá trị mã hóa `v1 = clamp(0.25·2^(e/3)·(1 − c/400))`, `v2 = clamp(0.25·2^(e/3)·(1 + c/400))` với `e = recipe.base.exposure`, `c = recipe.tone.contrast`; và một hàm render giả đếm số lần gọi. Ảnh vào `img` là ảnh phẳng 0,18 (Rec.2020 tuyến tính). Các test:
  1. chủ đề không có `target` → `render` không bị gọi, Recipe bằng `==` trước khi gọi.
  2. đích `l_median` cao hơn ảnh → sau `adapt`, `final_metrics.l_median ≥ lo` hoặc `totals[0]` chạm 1,5; số lần render ≤ 4.
  3. ảnh sáng (`e` lớn, `clip_hi = 0`, `l_median > hi`) → `totals[0] == 0` (không hạ).
  4. render giả trả ảnh có 30% điểm bằng 1,0 khi `e > 0`: `clip_hi_max = 0.01` → `totals[0] < 0`.
  5. đích `l_spread` → `totals[1] ≠ 0`, `|totals[1]| ≤ 30`.
  6. gọi hai lần cùng đầu vào → Recipe và báo cáo bằng nhau.
  7. `noise`: ảnh vào có nhiễu σ ≈ 0,02 sau EV, `sigma_lo = 0.005`, `sigma_hi = 0.015` → `denoise.luma == denoise_luma_max`, `sharpen.amount == sharpen_min` (khi chủ đề có sharpen lớn hơn).
  8. `Theme::from_json` từ chối `l_median: [0.6, 0.4]` và trường lạ trong `target`.
- [ ] **Step 5: chạy** `cargo test -p edp-theme` (đạt, test cũ giữ nguyên), `cargo build -p edp-theme --target wasm32-unknown-unknown`.

### Task 3: `edp-engine` — render để đo và công cụ hiệu chuẩn

**Files:** Modify `crates/edp-engine/src/reference/mod.rs` (thêm hai hàm); Create `crates/edp-engine/examples/adapt_calibrate.rs`; Create `tools/themes/prepare_calibration.py`.

**Produces:** `pub fn shrink_for_measure(img: &ImageBuf, long_edge: u32) -> ImageBuf` (trung bình khối số nguyên: hệ số `k = ceil(cạnh dài / long_edge)`, ảnh ra `floor(w/k) × floor(h/k)`, mỗi điểm là trung bình k×k điểm; `k = 1` thì trả bản sao) và `pub fn render_for_measure(recipe: &Recipe, small: &ImageBuf, full_long_edge: u32, masks: &LayerMasks) -> Result<ImageBuf, String>` (sao Recipe, đặt `detail.denoise.luma = detail.denoise.chroma = detail.clarity = detail.sharpen.amount = 0`, gọi `render_with_masks(&r, None, small, RenderOpts { scale: small_long / full_long_edge, output: OutputSpace::Srgb }, masks)`). Hằng `pub const MEASURE_LONG_EDGE: u32 = 512;`.

- [ ] **Step 1:** cài hai hàm và hằng; test đơn vị: `shrink_for_measure` của ảnh 1024×512 về 512 cho 512×256 và giá trị là trung bình 2×2; `render_for_measure` của Recipe rỗng trên ảnh phẳng chạy được và ra đúng kích thước.
- [ ] **Step 2: `tools/themes/prepare_calibration.py`**: tham số `--raw-cli <edp-raw-cli.exe> --out <thư mục> --manifest spikes/samples/manifest.csv --mapping target/review/g2d/ext/mapping.csv --samples spikes/samples`. Với 5 tệp trong manifest (mã `nef`, `arw`, `cr2`, `cr3`, `r6` theo thứ tự dòng: DSC_0995.NEF→nef, KIM09957→arw, RAW原片→cr2, RYN…cr3→cr3, highlights/…cr3→r6) và 37 dòng của mapping (mã `x01`…`x37`): chạy `edp-raw-cli decode <raw> --out <tmp>` (xem `edp-raw-cli --help` để lấy đúng cú pháp; mặc định rebuild 7), đọc `.f32` và `.json` (width, height), thu về cạnh dài ≤ 1024 bằng trung bình khối số nguyên như `shrink_for_measure`, ghi `<out>/<mã>.f32` (HxWx3 f32 little-endian) và `<out>/<mã>.json` (`{"width":..,"height":..}`), xóa tệp tạm. Bỏ qua mã đã có. In mỗi ảnh một dòng. Không in tên tệp gốc ra log (chỉ mã).
- [ ] **Step 3: `examples/adapt_calibrate.rs`** (dùng `edp-theme`, `edp-mask` dev-dependency sẵn có). Cú pháp: `cargo run --release -p edp-engine --example adapt_calibrate -- <thư mục cal> <model .onnx> <thư mục ra> [--themes <thư mục themes>] [--codes x01,x02,...] [--gains] [--png]`.
  - Đọc chủ đề từ `--themes` (mặc định `themes/`, đọc `themes/<id>/theme.json` cho 5 id của `builtin_themes()` bằng `Theme::from_json`).
  - Với mỗi ảnh và mỗi chủ đề: `before` = `auto_edit_with_subject` (mặt nạ từ `SkinModel::load(model).estimate_masks`); `after` = `auto_edit_adaptive` với render `|r, m| render_for_measure(r, &small, long, m)` (`small = shrink_for_measure(&img, MEASURE_LONG_EDGE)`). Đo `output_metrics(render_for_measure(recipe, small, ...))` cho cả hai, `noise_sigma(img, before.recipe.base.exposure)`.
  - Ghi `metrics.csv`: `code,theme,variant,l_median,l_spread,chroma_mean,warmth,clip_hi,clip_lo,noise_sigma,exposure,contrast,vibrance,kelvin,denoise_luma,sharpen,rounds,out_of_range` (variant `before`/`after`; `warmth` rỗng khi None; `rounds` = số lần đo; `out_of_range` nối bằng `;`).
  - `--gains`: với `before` của mỗi cặp, render thêm ba biến thể (contrast +10; vibrance +10; `shift_wb` −10 mired, cài lại tại chỗ cùng công thức) và ghi `gains.csv`: `code,theme,d_spread_per_contrast,d_chroma_per_vibrance,d_warmth_per_mired`.
  - `--png`: ghi `<mã>.<chủ đề>.before.png` và `.after.png` render **đầy đủ** Recipe (kể cả chi tiết) ở cạnh dài 1024 bằng `render_with_masks` (`edp-export` hoặc crate `png` sẵn có ở dev-dependencies; 8-bit sRGB).
  - Chạy tuần tự, in tiến độ một dòng mỗi ảnh.
- [ ] **Step 4: chạy** `cargo test -p edp-engine --lib reference` (đạt) và `cargo build --release -p edp-engine --example adapt_calibrate` (đạt). Không chạy hiệu chuẩn (controller chạy).

### Task 4 (controller, không giao Haiku): hiệu chuẩn và đặt `target`
- [ ] Chạy `prepare_calibration.py` (42 ảnh) → `target/review/g1d17/cal/`.
- [ ] Chạy `numpy` tham chiếu trên `target/review/e1` (Task 1 Step 4) và test `EDP_OUTPUT_REF`.
- [ ] Chạy `adapt_calibrate ... --gains` với chủ đề hiện tại (chưa có `target`): lấy `metrics.csv` (before) và `gains.csv`.
- [ ] Tính khoảng đích = [P25, P75] trên nửa hiệu chuẩn (mã lẻ theo thứ tự `nef, arw, cr2, cr3, r6, x01..x37`), `clip_hi_max = max(P75, 0.005)`, `sigma_lo/hi = P50/P90` (chung), `GAIN_*` = trung vị `gains.csv` (nửa hiệu chuẩn); ghi vào 5 `themes/<id>/theme.json` (`version` 4) và `adapt.rs`. Script `tools/themes/derive_targets.py` (controller viết) in bảng và ghi JSON.
- [ ] Chạy lại `adapt_calibrate --png` → so trước/sau trên **nửa kiểm**; bảng so sánh bằng `tools/themes/compare_sheets.py`; xem bằng mắt.

### Task 5: nối vào `edp-api` và `edp-auto`

**Files:** Modify `crates/edp-api/src/autoedit.rs`, `crates/edp-api/src/preview.rs`, `crates/edp-auto/src/session.rs` (+ nơi đọc cờ CLI và `report.rs`), test liên quan.

**Consumes:** `edp_theme::auto_edit_adaptive`, `AdaptReport`; `edp_engine::reference::{shrink_for_measure, render_for_measure, MEASURE_LONG_EDGE}`.

- [ ] **Step 1: `autoedit.rs`**: thay `auto_edit_with_subject(...)` bằng `auto_edit_adaptive(&full, theme, <closure mặt nạ như cũ>, |r, m| render_for_measure(r, &small, long, m))` với `small = shrink_for_measure(&full, MEASURE_LONG_EDGE)`, `long = max(full.width, full.height)`. Báo cáo job (`report(...)`) thêm `"adapt": {rounds: [{l_median,l_spread,chroma_mean,warmth,clip_hi,d_ev,d_contrast,d_vibrance,d_mired}], out_of_range, noise_sigma, denoise, sharpen, totals}`; thêm `adapt_ms` vào báo cáo.
- [ ] **Step 2: `preview.rs` `theme_result`**: dùng `auto_edit_adaptive` tương tự trên proxy (bỏ báo cáo); chữ ký `theme_result` giữ nguyên.
- [ ] **Step 3: `edp-auto`**: đường có model và lớp (`use_model && job.use_layers`) dùng `auto_edit_adaptive` trừ khi cờ mới `--no-adapt`; hai nhánh còn lại (không model) dùng `adapt(&mut tr, theme, &image, None, ...)` sau `auto_edit`/`auto_edit_with_skin` trừ khi `--no-adapt`. `report.json` thêm `adapt` (cùng dạng Step 1) và `timings.adapt`. `--help` liệt kê cờ.
- [ ] **Step 4: test**: các test cũ của `edp-api` (`autoedit`, `previews`) và `edp-auto` phải đạt; thêm một test `edp-api --test autoedit` (nhóm cần RAW và mô hình như các test cùng tệp) khẳng định báo cáo job có `adapt.rounds` không rỗng khi chủ đề có `target`; thêm test `edp-auto` cho `--no-adapt` (Recipe giống `auto_edit_with_subject`).
- [ ] **Step 5: chạy** `cargo test -p edp-api --lib`, `--test previews`, `--test autoedit`, `cargo test -p edp-auto` với biến môi trường như các giai đoạn trước (`EDP_RAW_SAMPLES`, `EDP_RAW_CLI`, `EDP_AUTO_CLI`, `EDP_MODEL_DIR`); nếu `edp-api.exe` đang chạy (máy chủ thử) đặt `CARGO_TARGET_DIR=E:\Project\EDP\target\d12`. Báo số test.

### Task 6 (controller): đánh giá, e2e, tài liệu
- [ ] Số đo nửa kiểm trước/sau (tiêu chí 3), AC-FR-010-03 (tiêu chí 4), thời gian job (tiêu chí 7).
- [ ] Dựng lại `edp-auto` release; Playwright thật Chrome `d6b|d6c1`.
- [ ] `docs/gd1/GD1d17-results.md`, CLAUDE.md, bộ nhớ.
