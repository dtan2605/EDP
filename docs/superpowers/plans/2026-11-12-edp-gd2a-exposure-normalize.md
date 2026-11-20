# GĐ2a — Chuẩn hóa phơi sáng tự động (`edp-analyze`): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử trong thư mục thử `E:\tools\probe\gd2a` (edp-analyze: 11 test đơn vị cộng 1 test ảnh thật đạt, build wasm32 đạt; ví dụ sinh gói ảnh chạy được trên GPU NVIDIA); bạn chép đúng nguyên văn, không "cải thiện".

**Mục tiêu:** tạo crate `edp-analyze` với hàm `analyze` tính EV chuẩn hóa phơi sáng (trung vị luma tuyến tính về `mid_gray_luma` 0,18, kẹp ±2 EV, rồi chống cháy sáng theo tỷ lệ pixel vượt 1,0) cùng bốn số liệu sau chuẩn hóa; kiểm chứng bằng test tổng hợp, so với tham chiếu numpy độc lập trên 5 ảnh mẫu, và sinh gói ảnh để chủ dự án chốt `max_abs_ev` và `clip_limit` bằng mắt.

**Kiến trúc:** crate mới `crates/edp-analyze` (thuần Rust, chỉ phụ thuộc `edp-core`, histogram số nguyên, một luồng, build được wasm32). Test ảnh thật nằm ở `crates/edp-analyze/tests`; ví dụ sinh gói ảnh nằm ở `crates/edp-engine/examples` (dùng `edp-analyze` làm dev-dependency). **Không đổi hành vi của engine, `edp-core`, `edp-raw`, `edp-wasm`.**

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`; `serde_json` (chỉ dev-dependency), `png` và `pollster` (đã có ở engine); Python (numpy, Pillow trong `spikes/.venv`) cho script tham chiếu.

**Spec:** `docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md` (đã duyệt 2026-11-12). Đọc cả spec; spec là căn cứ khi plan và spec có chỗ khác nhau.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, xuống dòng LF.
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn.
- Chạy từ thư mục `E:\Project\EDP`. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Tệp mẫu (`spikes/samples`, `spikes/samples/highlights`) có thể chứa ảnh người; chỉ giải mã, đếm và đo số. Gói ảnh duyệt chỉ để **chủ dự án** xem: bạn không mở các tệp PNG; chỉ chạy script thống kê số mà plan ghi. Không in thời gian chụp hay GPS.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là "controller đo". Không chép số từ trí nhớ.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `crates/edp-core`, `crates/edp-raw`, `crates/edp-wasm`, `tools/raw-bridge`. Chỉ sửa `Cargo.toml` gốc ở Task 1 (thêm một thành viên) và `crates/edp-engine/Cargo.toml` ở Task 2 (thêm một dev-dependency), đúng như plan; `Cargo.lock` do cargo tự cập nhật.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Trạng thái có sẵn (controller đã làm trước khi viết plan, 2026-11-12)

- (c2) đã đóng; `crates/edp-raw` có `DecodeOptions::default()` = `Rebuild(7)`; `target\debug\edp-raw-cli.exe` đã build. LibRaw 0.22.3 đã cài. **Không cài lại.**
- Mẫu: `spikes/samples` (NEF Nikon Z 30, ARW Sony ILCE-7M4, CR2 Canon EOS 5D Mark II, CR3 Canon EOS RP; mỗi đuôi đúng một tệp) và `spikes/samples/highlights` (CR3 Canon EOS R6).
- Script ngoài dự án: `E:\tools\tmp\exposure_pack_stats.py` (thống kê số trên gói ảnh, controller viết). `spikes\.venv` có numpy và Pillow.
- Controller đã chạy thử toàn bộ chuỗi trong thư mục thử và có số đo tham chiếu (mục Task 3 ghi lại để đối chiếu): trên 5 ảnh giải mã bằng `Rebuild(7)`, EV của Rust khớp numpy trong dung sai; `analyze` mất 0,12 đến 0,24 giây mỗi ảnh ở profile dev.

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 3 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Chỉ phần phơi sáng và chống cháy sáng; cân bằng trắng tự động, vùng khuôn mặt, các số liệu còn lại của `recipe-theme.md` 5.3 (`clipped_shadows`, `mean_hue_warmth`, `mean_saturation`, `skin_fraction`, `dominant_hue`), quy tắc Theme và sinh Recipe để sau | spec mục 4 | FR-010 chưa hoàn tất; không sửa BRD, SRS, Diagrams |
| 2 | `NormalizeParams::default()` = (0,18; 2,0; 0,05) là **Đề xuất**; `clip_limit` 0,05 là đề xuất của spec (không có trong tài liệu); chủ dự án chốt bằng mắt ở gói ảnh | spec mục 3.3 | Task 4 đổi mặc định nếu chủ dự án chọn khác |
| 3 | Histogram thô (64 ô mỗi lũy thừa 2): sai số trung vị, p05, p95 tối đa 0,0112 EV; `ev_highlight_cap` thấp hơn giá trị chính xác một phía tối đa 0,0224 EV; so với numpy dung sai 0,0125 và 0,025 EV | spec mục 3.2 điểm 2 | chuẩn hóa mịn hơn 0,03 EV không cần thiết cho mục đích này |
| 4 | Luma là **tuyến tính** Rec.2020 (Y = 0,2627 R + 0,6780 G + 0,0593 B); các ngưỡng trong `docs/specs/themes.md` (ví dụ `mean_luma > 0,55`) đọc như giá trị mã hóa và chưa được chỉnh | spec mục 5 điểm 3 | phải chỉnh lại khi áp Theme (giai đoạn sau) |
| 5 | Số liệu Theme tính trên ảnh **sau** chuẩn hóa là cách hiểu của spec | `recipe-theme.md` 5.2 không nói rõ | ghi ở `recipe-theme.md` 5.3 (Task 4) |
| 6 | `mean_luma` là tổng f64 theo thứ tự quét nên khi lật hay xoay ảnh chỉ bằng nhau đến 1e-12 tương đối (các trường khác bằng từng bit) | số học f64 | chỉ ở test bất biến |
| 7 | Chỉ 5 ảnh, 5 model; **chưa có ảnh sản phẩm nền trắng**: trung vị của cả ảnh sẽ rất cao nên EV kẹp ở −`max_abs_ev` và nền trắng bị kéo xám; chống cháy không cứu được (chỉ hạ EV) | spec mục 5 điểm 1 | chủ dự án thêm mẫu hoặc ghi nhận giới hạn (tiêu chí 6) |
| 8 | Chỉ kiểm **build** wasm32, chưa chạy `analyze` trên wasm32 để so số với native; `clipped_highlights` dùng `exp2` f64 có thể lệch 1 ulp giữa nền tảng | spec mục 5 điểm 7 | pixel ngay ở ngưỡng có thể đếm khác một hai điểm |
| 9 | "Pixel cháy" của số liệu là `max(R,G,B) × 2^EV > 1,0`; pixel đúng bằng 1,0 (trắng hoàn toàn) không tính. Ví dụ R6: sau chuẩn hóa 0% "cháy" nhưng trong gói ảnh có khoảng 12% pixel gần trắng (luma mã hóa ≥ 250; controller đo) | định nghĩa của spec | khi duyệt, đừng đọc "0% cháy" là "không có vùng trắng" |
| 10 | Test ảnh thật `real_samples` cần biến `EDP_EXPOSURE_F32` (thư mục có `nef/arw/cr2/cr3/r6 .f32`, `.json` và `reference.json`); thiếu thì **hỏng**. Từ nay `cargo test --workspace` cần **ba** biến: `EDP_RAW_SAMPLES`, `EDP_HIGHLIGHT_F32`, `EDP_EXPOSURE_F32` | quy ước dự án | ghi ở `CLAUDE.md` (controller) |
| 11 | Thời gian `analyze` (hai lượt đọc, một luồng) chỉ ghi nhận (DEC-018): controller đo 0,12 đến 0,24 giây mỗi ảnh (21 đến 33 MP) ở profile dev | spec mục 5 điểm 8 | không có chỉ tiêu |
| 12 | Gói ảnh duyệt từ ảnh thật có thể chứa người | mẫu do chủ dự án cung cấp | chỉ chủ dự án xem; subagent không mở |

## Cấu trúc tệp

| Tệp | Việc |
|---|---|
| `Cargo.toml` (gốc, sửa) | thêm thành viên `crates/edp-analyze` |
| `crates/edp-analyze/Cargo.toml`, `src/lib.rs` (mới) | crate và thuật toán, 11 test đơn vị |
| `crates/edp-analyze/tests/real_samples.rs` (mới) | so với numpy trên ảnh thật |
| `tools/analyze/exposure_reference.py` (mới) | tham chiếu độc lập numpy |
| `crates/edp-engine/Cargo.toml` (sửa), `examples/review_exposure.rs` (mới) | ví dụ sinh gói ảnh |
| `docs/gd2/GD2a-results.md`, `GD2a.json` (mới, Task 3); cập nhật tài liệu (Task 4) | tài liệu |

---

### Task 1: crate `edp-analyze` và test đơn vị

**Giao diện:** Produces: `edp_analyze::{NormalizeParams{mid_gray_luma, max_abs_ev, clip_limit} (Default = 0,18; 2,0; 0,05), EvLimit::{None, MaxEv, MinEv, Highlights}, Analysis{exposure_ev, ev_to_mid_gray, ev_highlight_cap, limited_by, mean_luma, luma_p05, luma_p95, clipped_highlights}, AnalyzeError::{EmptyImage, NonFinite, InvalidParams}, analyze(&edp_core::ImageBuf, &NormalizeParams) -> Result<Analysis, AnalyzeError>}`. Consumes: `edp_core::ImageBuf`.

- [ ] **Bước 1: Sửa `Cargo.toml` gốc** bằng một lần Edit (đọc tệp trước). `old_string`:

```
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw"]
```

  `new_string`:

```
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw", "crates/edp-analyze"]
```

- [ ] **Bước 2: Tạo `crates/edp-analyze/Cargo.toml`:**

```toml
[package]
name = "edp-analyze"
edition.workspace = true
version.workspace = true
license.workspace = true
publish.workspace = true

[dependencies]
edp-core = { path = "../edp-core" }

[dev-dependencies]
serde_json = { workspace = true }
```

- [ ] **Bước 3: Tạo `crates/edp-analyze/src/lib.rs`:**

```rust
//! `edp-analyze`: phân tích ảnh để chuẩn hóa phơi sáng (spec GĐ2a, `docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`).
//! Thuần CPU, một luồng, không `unsafe`. Histogram chỉ dùng số nguyên (chỉ số lấy từ bit của f32, không `log`/`pow`) để kết quả
//! không phụ thuộc nền tảng. Đầu vào là ảnh f32 tuyến tính Rec.2020 sau giải mã (có thể lớn hơn 1,0).
use edp_core::ImageBuf;

/// Hệ số luma của Rec.2020 (ITU-R BT.2020: Kr 0,2627, Kb 0,0593, Kg 0,6780). Luma ở đây là TUYẾN TÍNH.
const LUMA: [f32; 3] = [0.2627, 0.6780, 0.0593];
/// Chỉ số ô = bit(f32) >> 17: 8 bit mũ và 6 bit đầu của phần định trị, tức 64 ô mỗi lũy thừa 2. Số hữu hạn lớn nhất cho chỉ số 16319.
const BINS: usize = (0x7F80_0000u32 >> 17) as usize;
/// Các ô dưới 64 (0 và số dưới chuẩn, nhỏ hơn 2^-126) gom vào ô 0.
const FIRST_NORMAL_BIN: usize = 64;

/// Tham số chuẩn hóa. Giá trị mặc định là Đề xuất (spec mục 3.3), chốt bằng mắt ở gói ảnh duyệt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NormalizeParams {
    /// Độ sáng (luma tuyến tính) trung vị mục tiêu, hợp lệ trong (0, 1].
    pub mid_gray_luma: f64,
    /// EV tối đa theo mỗi chiều, hợp lệ trong (0, 5] (khoảng của `base.exposure`).
    pub max_abs_ev: f64,
    /// Tỷ lệ pixel được phép vượt 1,0 sau khi nhân, hợp lệ trong [0, 1).
    pub clip_limit: f64,
}

impl Default for NormalizeParams {
    fn default() -> Self {
        Self { mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.05 }
    }
}

/// Ràng buộc nào quyết định EV cuối.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvLimit {
    None,
    MaxEv,
    MinEv,
    Highlights,
}

/// Kết quả phân tích. Các số liệu luma ở cuối là SAU khi nhân `2^exposure_ev` và theo luma tuyến tính.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Analysis {
    /// EV chuẩn hóa cuối, để ghi vào `base.exposure` ở bước áp Theme.
    pub exposure_ev: f64,
    /// `log2(mid_gray_luma ÷ trung vị Y)`; +∞ nếu trung vị bằng 0.
    pub ev_to_mid_gray: f64,
    /// EV lớn nhất để tỷ lệ pixel có `max(R,G,B)` vượt 1,0 không quá `clip_limit`; +∞ nếu không giới hạn.
    pub ev_highlight_cap: f64,
    pub limited_by: EvLimit,
    pub mean_luma: f64,
    pub luma_p05: f64,
    pub luma_p95: f64,
    /// Tỷ lệ pixel có `max(R,G,B) × 2^exposure_ev > 1,0`.
    pub clipped_highlights: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalyzeError {
    EmptyImage,
    NonFinite,
    InvalidParams,
}

/// Luma Y và giá trị lớn nhất ba kênh M của một pixel (cả hai kẹp về không âm); lỗi nếu có kênh không hữu hạn.
fn pixel(px: &[f32]) -> Result<(f32, f32), AnalyzeError> {
    let (r, g, b) = (px[0], px[1], px[2]);
    if !(r.is_finite() && g.is_finite() && b.is_finite()) {
        return Err(AnalyzeError::NonFinite);
    }
    let y = LUMA[0] * r + LUMA[1] * g + LUMA[2] * b;
    let m = r.max(g).max(b);
    Ok((if y > 0.0 { y } else { 0.0 }, if m > 0.0 { m } else { 0.0 }))
}

fn bin_of(v: f32) -> usize {
    let b = (v.to_bits() >> 17) as usize;
    if b < FIRST_NORMAL_BIN {
        0
    } else {
        b
    }
}

/// Điểm giữa của ô (ô 0 là 0).
fn bin_mid(b: usize) -> f64 {
    if b == 0 {
        0.0
    } else {
        f32::from_bits(((b as u32) << 17) | (1 << 16)) as f64
    }
}

/// Cạnh trên của ô (mọi giá trị trong ô nhỏ hơn số này), kẹp ở f32::MAX cho ô cuối.
fn bin_upper(b: usize) -> f64 {
    f32::from_bits(((b as u32) + 1) << 17).min(f32::MAX) as f64
}

/// Ô nhỏ nhất mà tổng tích lũy đạt `ceil(p × n)` (tối thiểu 1).
fn quantile_bin(hist: &[u64], n: u64, p: f64) -> usize {
    let target = ((p * n as f64).ceil() as u64).max(1);
    let mut acc = 0u64;
    for (i, &c) in hist.iter().enumerate() {
        acc += c;
        if acc >= target {
            return i;
        }
    }
    hist.len() - 1
}

/// Tính EV chuẩn hóa phơi sáng và các số liệu sau chuẩn hóa. Không đổi ảnh. Xem spec mục 3.2.
pub fn analyze(img: &ImageBuf, p: &NormalizeParams) -> Result<Analysis, AnalyzeError> {
    let valid = p.mid_gray_luma > 0.0 && p.mid_gray_luma <= 1.0 && p.max_abs_ev > 0.0 && p.max_abs_ev <= 5.0 && p.clip_limit >= 0.0 && p.clip_limit < 1.0;
    if !valid {
        return Err(AnalyzeError::InvalidParams);
    }
    let n = (img.data.len() / 3) as u64;
    if n == 0 {
        return Err(AnalyzeError::EmptyImage);
    }
    let mut hist_y = vec![0u64; BINS];
    let mut hist_m = vec![0u64; BINS];
    let mut sum_y = 0f64;
    for px in img.data.chunks_exact(3) {
        let (y, m) = pixel(px)?;
        hist_y[bin_of(y)] += 1;
        hist_m[bin_of(m)] += 1;
        sum_y += y as f64;
    }
    let ev_to_mid_gray = match quantile_bin(&hist_y, n, 0.5) {
        0 => f64::INFINITY,
        b => (p.mid_gray_luma / bin_mid(b)).log2(),
    };
    let ev_highlight_cap = match quantile_bin(&hist_m, n, 1.0 - p.clip_limit) {
        0 => f64::INFINITY,
        b => -bin_upper(b).log2(),
    };
    let candidate = ev_to_mid_gray.min(ev_highlight_cap);
    let exposure_ev = candidate.clamp(-p.max_abs_ev, p.max_abs_ev);
    let limited_by = if candidate > p.max_abs_ev {
        EvLimit::MaxEv
    } else if candidate < -p.max_abs_ev {
        EvLimit::MinEv
    } else if ev_highlight_cap < ev_to_mid_gray {
        EvLimit::Highlights
    } else {
        EvLimit::None
    };
    let g = exposure_ev.exp2();
    let g32 = g as f32;
    let mut clipped = 0u64;
    for px in img.data.chunks_exact(3) {
        if let Ok((_, m)) = pixel(px) {
            if m * g32 > 1.0 {
                clipped += 1;
            }
        }
    }
    Ok(Analysis {
        exposure_ev,
        ev_to_mid_gray,
        ev_highlight_cap,
        limited_by,
        mean_luma: sum_y / n as f64 * g,
        luma_p05: bin_mid(quantile_bin(&hist_y, n, 0.05)) * g,
        luma_p95: bin_mid(quantile_bin(&hist_y, n, 0.95)) * g,
        clipped_highlights: clipped as f64 / n as f64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tham số tường minh cho test (không phụ thuộc `Default`, để đổi mặc định không làm hỏng test).
    fn params() -> NormalizeParams {
        NormalizeParams { mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.05 }
    }

    fn flat(w: u32, h: u32, v: f32) -> ImageBuf {
        ImageBuf::new(w, h, vec![v; (w * h * 3) as usize]).unwrap()
    }

    /// Ảnh giả ngẫu nhiên xác định (LCG), giá trị trong [0, 1,5).
    fn lcg_image(w: u32, h: u32) -> ImageBuf {
        let mut s = 12345u64;
        let data = (0..w * h * 3)
            .map(|_| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                ((s >> 40) as f32 / (1u64 << 24) as f32) * 1.5
            })
            .collect();
        ImageBuf::new(w, h, data).unwrap()
    }

    fn assert_bit_equal_except_mean(a: &Analysis, b: &Analysis) {
        let mut x = *a;
        let mut y = *b;
        assert!((x.mean_luma - y.mean_luma).abs() <= 1e-12 * x.mean_luma.abs().max(1e-300), "mean_luma {} khác {}", x.mean_luma, y.mean_luma);
        x.mean_luma = 0.0;
        y.mean_luma = 0.0;
        assert_eq!(x, y);
    }

    #[test]
    fn mid_gray_image_needs_no_exposure_change() {
        let a = analyze(&flat(32, 32, 0.18), &params()).unwrap();
        assert!(a.exposure_ev.abs() < 0.0125, "ev {}", a.exposure_ev);
        assert_eq!(a.limited_by, EvLimit::None);
        assert_eq!(a.clipped_highlights, 0.0);
    }

    #[test]
    fn dark_uniform_image_is_brightened_by_the_ev_to_mid_gray() {
        let a = analyze(&flat(32, 32, 0.09), &params()).unwrap();
        assert!((a.exposure_ev - 1.0).abs() < 0.0125, "ev {}", a.exposure_ev);
        assert_eq!(a.limited_by, EvLimit::None);
        assert!((a.luma_p05 - 0.18).abs() < 0.18 * 0.02 && (a.luma_p95 - 0.18).abs() < 0.18 * 0.02 && (a.mean_luma - 0.18).abs() < 0.18 * 0.01);
    }

    #[test]
    fn very_dark_and_very_bright_images_hit_the_ev_clamp() {
        let d = analyze(&flat(16, 16, 0.01), &params()).unwrap();
        assert_eq!((d.exposure_ev, d.limited_by), (2.0, EvLimit::MaxEv));
        let b = analyze(&flat(16, 16, 0.9), &params()).unwrap();
        assert_eq!((b.exposure_ev, b.limited_by), (-2.0, EvLimit::MinEv));
    }

    #[test]
    fn highlight_cap_lowers_ev_and_keeps_clipped_fraction_within_the_limit() {
        // 90% pixel tối (0,1), 10% pixel sáng (0,8): trung vị đòi +0,85 EV nhưng 10% > 5% sẽ vượt 1,0
        let mut data = Vec::new();
        for i in 0..100 {
            let v = if i < 90 { 0.1f32 } else { 0.8f32 };
            data.extend_from_slice(&[v, v, v]);
        }
        let img = ImageBuf::new(10, 10, data).unwrap();
        let a = analyze(&img, &params()).unwrap();
        assert_eq!(a.limited_by, EvLimit::Highlights);
        assert!(a.ev_highlight_cap < a.ev_to_mid_gray && (a.exposure_ev - a.ev_highlight_cap).abs() < 1e-12);
        assert!(a.clipped_highlights <= 0.05, "cháy {}", a.clipped_highlights);
        // không cho phép cháy (clip_limit 0): mọi pixel còn ≤ 1,0
        let strict = analyze(&img, &NormalizeParams { clip_limit: 0.0, ..params() }).unwrap();
        assert_eq!(strict.clipped_highlights, 0.0);
        assert!(strict.exposure_ev <= a.exposure_ev);
    }

    #[test]
    fn all_black_image_is_clamped_to_max_ev_with_infinite_components() {
        let a = analyze(&flat(8, 8, 0.0), &params()).unwrap();
        assert_eq!((a.exposure_ev, a.limited_by), (2.0, EvLimit::MaxEv));
        assert!(a.ev_to_mid_gray.is_infinite() && a.ev_highlight_cap.is_infinite());
        assert_eq!((a.mean_luma, a.luma_p05, a.luma_p95, a.clipped_highlights), (0.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn bad_input_is_reported() {
        let ok = flat(4, 4, 0.2);
        assert_eq!(analyze(&ImageBuf::new(0, 0, vec![]).unwrap(), &params()), Err(AnalyzeError::EmptyImage));
        let mut nan = ok.clone();
        nan.data[7] = f32::NAN;
        assert_eq!(analyze(&nan, &params()), Err(AnalyzeError::NonFinite));
        let mut inf = ok.clone();
        inf.data[0] = f32::INFINITY;
        assert_eq!(analyze(&inf, &params()), Err(AnalyzeError::NonFinite));
        let d = params();
        for bad in [
            NormalizeParams { mid_gray_luma: 0.0, ..d },
            NormalizeParams { mid_gray_luma: 1.5, ..d },
            NormalizeParams { max_abs_ev: 0.0, ..d },
            NormalizeParams { max_abs_ev: 5.5, ..d },
            NormalizeParams { clip_limit: -0.1, ..d },
            NormalizeParams { clip_limit: 1.0, ..d },
            NormalizeParams { clip_limit: f64::NAN, ..d },
        ] {
            assert_eq!(analyze(&ok, &bad), Err(AnalyzeError::InvalidParams), "{bad:?}");
        }
    }

    #[test]
    fn percentiles_of_a_ramp_are_within_one_bin() {
        let n = 1000u32;
        let data: Vec<f32> = (1..=n).flat_map(|i| [i as f32 / n as f32; 3]).collect();
        let img = ImageBuf::new(n, 1, data).unwrap();
        let a = analyze(&img, &NormalizeParams { max_abs_ev: 5.0, ..params() }).unwrap();
        let g = a.exposure_ev.exp2();
        for (got, want) in [(a.luma_p05 / g, 0.05), (a.luma_p95 / g, 0.95), (a.mean_luma / g, 0.5005)] {
            assert!((got - want).abs() <= want * 0.0079, "{got} khác {want}");
        }
    }

    #[test]
    fn scaling_by_a_power_of_two_shifts_the_evs_exactly() {
        let img = lcg_image(48, 32);
        let p = params();
        let a = analyze(&img, &p).unwrap();
        for k in [1i32, 3] {
            let f = 2f32.powi(k);
            let scaled = ImageBuf::new(48, 32, img.data.iter().map(|v| v * f).collect()).unwrap();
            let b = analyze(&scaled, &p).unwrap();
            assert!((b.ev_to_mid_gray - (a.ev_to_mid_gray - k as f64)).abs() < 1e-12, "k={k}");
            assert!((b.ev_highlight_cap - (a.ev_highlight_cap - k as f64)).abs() < 1e-12, "k={k}");
        }
    }

    #[test]
    fn flips_and_rotation_do_not_change_the_result() {
        let (w, h) = (48u32, 32u32);
        let img = lcg_image(w, h);
        let p = params();
        let a = analyze(&img, &p).unwrap();
        let build = |f: &dyn Fn(u32, u32) -> (u32, u32), nw: u32, nh: u32| {
            let mut out = ImageBuf::zeros(nw, nh);
            for y in 0..nh {
                for x in 0..nw {
                    let (sx, sy) = f(x, y);
                    out.set_pixel(x, y, img.pixel(sx, sy));
                }
            }
            out
        };
        let flip_h = build(&|x, y| (w - 1 - x, y), w, h);
        let flip_v = build(&|x, y| (x, h - 1 - y), w, h);
        let rot90 = build(&|x, y| (y, h - 1 - x), h, w);
        for other in [flip_h, flip_v, rot90] {
            assert_bit_equal_except_mean(&a, &analyze(&other, &p).unwrap());
        }
    }

    #[test]
    fn analysis_is_repeatable() {
        let img = lcg_image(40, 40);
        let p = params();
        assert_eq!(analyze(&img, &p).unwrap(), analyze(&img, &p).unwrap());
    }

    #[test]
    fn defaults_are_the_documented_proposal() {
        assert_eq!(NormalizeParams::default(), NormalizeParams { mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.05 });
    }
}
```

- [ ] **Bước 4: Build và test.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo build -p edp-analyze -j 2` (kỳ vọng `Finished`, không dòng `warning`); `cargo test -p edp-analyze -j 2 -- --test-threads=1`. Kỳ vọng: `test result: ok. 11 passed` (cùng các test: `mid_gray_image_needs_no_exposure_change`, `dark_uniform_image_is_brightened_by_the_ev_to_mid_gray`, `very_dark_and_very_bright_images_hit_the_ev_clamp`, `highlight_cap_lowers_ev_and_keeps_clipped_fraction_within_the_limit`, `all_black_image_is_clamped_to_max_ev_with_infinite_components`, `bad_input_is_reported`, `percentiles_of_a_ramp_are_within_one_bin`, `scaling_by_a_power_of_two_shifts_the_evs_exactly`, `flips_and_rotation_do_not_change_the_result`, `analysis_is_repeatable`, `defaults_are_the_documented_proposal`).

- [ ] **Bước 5: Build wasm32.** `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2`. Kỳ vọng: `Finished`, không `warning`.

- [ ] **Bước 6: Báo cáo** vào tệp báo cáo: tệp đã tạo hoặc sửa, lệnh và kết quả thật (số test, dòng `Finished`). `Cargo.lock` thay đổi do cargo tự cập nhật (thêm `edp-analyze`): ghi nhận, không sửa tay.

---

### Task 2: tham chiếu numpy, test ảnh thật, ví dụ sinh gói ảnh

**Giao diện:** Consumes: `edp_analyze::{analyze, Analysis, NormalizeParams}` (Task 1), `edp_engine::{Renderer, gpu::AdapterSelector, reference::RenderOpts}`. Produces: script `tools/analyze/exposure_reference.py <thư mục>` (ghi `reference.json`); test `crates/edp-analyze/tests/real_samples.rs` (biến `EDP_EXPOSURE_F32`); ví dụ `review_exposure <thư mục đích> <thư mục .f32>`.

- [ ] **Bước 1: Tạo `tools/analyze/exposure_reference.py`** (thư mục `tools/analyze` chưa có; công cụ Write tự tạo):

```python
"""Tham chiếu độc lập (numpy, f64) cho `edp-analyze` (spec GĐ2a mục 3.4 điểm 2).
Dùng: py -3 -X utf8 tools/analyze/exposure_reference.py <thư mục có nef/arw/cr2/cr3/r6 .f32 và .json>
Đọc ảnh f32 tuyến tính Rec.2020 do `edp-raw-cli decode` sinh, tính trung vị luma và phân vị giá trị lớn nhất ba kênh CHÍNH XÁC
(không dùng histogram), rồi ghi `reference.json` vào cùng thư mục cho test `crates/edp-analyze/tests/real_samples.rs`.
Chỉ in số, không ghi ảnh. `null` trong JSON nghĩa là +vô cực."""
import json
import math
import sys
from pathlib import Path

import numpy as np

LUMA = np.array([0.2627, 0.6780, 0.0593])
NAMES = ["nef", "arw", "cr2", "cr3", "r6"]
SETS = {"l2_ev2": (0.02, 2.0), "l5_ev2": (0.05, 2.0), "l5_ev4": (0.05, 4.0)}
MID = 0.18


def kth(x, p):
    """Giá trị nhỏ thứ ceil(p * n) (tối thiểu 1), cùng định nghĩa phân vị với histogram của Rust."""
    k = max(math.ceil(p * x.size), 1)
    return float(np.partition(x, k - 1)[k - 1])


def main(d):
    d = Path(d)
    out = {}
    print("ảnh | trung vị Y | EV→0,18 | trần L2% | trần L5% | cuối l2_ev2 | cuối l5_ev2 | cuối l5_ev4 | trung vị sau l5_ev2 | cháy sau l5_ev2")
    for name in NAMES:
        meta = json.loads((d / f"{name}.json").read_text(encoding="utf-8"))
        a = np.fromfile(d / f"{name}.f32", dtype="<f4").reshape(-1, 3).astype(np.float64)
        assert a.shape[0] == meta["width"] * meta["height"], f"{name}: kích thước không khớp"
        y = np.maximum(a @ LUMA, 0.0)
        m = np.maximum(a.max(axis=1), 0.0)
        med = kth(y, 0.5)
        ev_mid = math.log2(MID / med) if med > 0 else None
        entry = {"median_y": med, "mean_y": float(y.mean())}
        caps = {}
        for key, (clip, max_ev) in SETS.items():
            mq = kth(m, 1.0 - clip)
            cap = -math.log2(mq) if mq > 0 else None
            caps[key] = cap
            cands = [v for v in (ev_mid, cap) if v is not None]
            ev = max(-max_ev, min(max_ev, min(cands) if cands else max_ev))
            entry[key] = {
                "ev_to_mid_gray": ev_mid,
                "ev_highlight_cap": cap,
                "exposure_ev": ev,
                "median_after": med * 2.0**ev,
                "clipped_after": float(np.mean(m * 2.0**ev > 1.0)),
            }
        out[name] = entry
        f = lambda v: "inf" if v is None else f"{v:+.4f}"
        print(
            f"{name} | {med:.5f} | {f(ev_mid)} | {f(caps['l2_ev2'])} | {f(caps['l5_ev2'])} | {entry['l2_ev2']['exposure_ev']:+.4f} | "
            f"{entry['l5_ev2']['exposure_ev']:+.4f} | {entry['l5_ev4']['exposure_ev']:+.4f} | {entry['l5_ev2']['median_after']:.4f} | {entry['l5_ev2']['clipped_after']:.4f}"
        )
    (d / "reference.json").write_text(json.dumps(out, indent=1), encoding="utf-8")
    print("đã ghi", d / "reference.json")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(64)
    main(sys.argv[1])
```

- [ ] **Bước 2: Tạo `crates/edp-analyze/tests/real_samples.rs`:**

```rust
//! GĐ2a: so `analyze` với tham chiếu numpy độc lập trên ảnh thật (spec mục 3.4 điểm 2). Đọc `nef/arw/cr2/cr3/r6 .f32` cùng `.json` và `reference.json`
//! (do `tools/analyze/exposure_reference.py` sinh) trong thư mục ở biến môi trường `EDP_EXPOSURE_F32`. Thiếu biến hoặc thiếu tệp thì test HỎNG
//! (không bỏ qua im lặng). Ảnh thật có thể chứa người: test chỉ đọc và so số, không ghi ảnh.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::ImageBuf;
use std::path::{Path, PathBuf};
use std::time::Instant;

const NAMES: [&str; 5] = ["nef", "arw", "cr2", "cr3", "r6"];
/// (khóa trong reference.json, clip_limit, max_abs_ev): ba bộ tham số của gói ảnh duyệt.
const SETS: [(&str, f64, f64); 3] = [("l2_ev2", 0.02, 2.0), ("l5_ev2", 0.05, 2.0), ("l5_ev4", 0.05, 4.0)];

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(path.with_extension("json")).unwrap_or_else(|e| panic!("thiếu .json cùng tên với {}: {e}", path.display()))).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("không đọc được {}: {e}", path.display()));
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// `null` trong JSON là +vô cực.
fn num(v: &serde_json::Value) -> f64 {
    if v.is_null() {
        f64::INFINITY
    } else {
        v.as_f64().unwrap()
    }
}

#[test]
fn analyze_matches_the_numpy_reference_on_real_samples() {
    let dir = PathBuf::from(std::env::var("EDP_EXPOSURE_F32").expect("đặt EDP_EXPOSURE_F32 = thư mục có nef.f32 ... r6.f32 và reference.json (tools/analyze/exposure_reference.py)"));
    let reference: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("reference.json")).expect("thiếu reference.json: chạy tools/analyze/exposure_reference.py")).unwrap();
    for name in NAMES {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        for (set, clip, max_ev) in SETS {
            let p = NormalizeParams { clip_limit: clip, max_abs_ev: max_ev, ..NormalizeParams::default() };
            let t = Instant::now();
            let a = analyze(&img, &p).unwrap();
            let secs = t.elapsed().as_secs_f64();
            let r = &reference[name][set];
            let (r_mid, r_cap, r_ev) = (num(&r["ev_to_mid_gray"]), num(&r["ev_highlight_cap"]), num(&r["exposure_ev"]));
            println!(
                "{name} / {set}: ev {:+.4} (numpy {:+.4}); trung vị→0,18 {:+.4} ({:+.4}); trần {:+.4} ({:+.4}); giới hạn {:?}; cháy sau {:.4} (numpy {:.4}); trung bình {:.4}; p05 {:.5}; p95 {:.5}; {:.2} s",
                a.exposure_ev, r_ev, a.ev_to_mid_gray, r_mid, a.ev_highlight_cap, r_cap, a.limited_by, a.clipped_highlights, num(&r["clipped_after"]), a.mean_luma, a.luma_p05, a.luma_p95, secs
            );
            assert!(a.ev_to_mid_gray == r_mid || (a.ev_to_mid_gray - r_mid).abs() <= 0.0125, "{name}/{set}: ev_to_mid_gray {} khác {}", a.ev_to_mid_gray, r_mid);
            assert!(a.ev_highlight_cap == r_cap || (a.ev_highlight_cap <= r_cap + 1e-9 && r_cap - a.ev_highlight_cap <= 0.025), "{name}/{set}: ev_highlight_cap {} khác {}", a.ev_highlight_cap, r_cap);
            assert!((a.exposure_ev - r_ev).abs() <= 0.025, "{name}/{set}: exposure_ev {} khác {}", a.exposure_ev, r_ev);
        }
    }
}
```

- [ ] **Bước 3: Sửa `crates/edp-engine/Cargo.toml`** bằng một lần Edit (đọc tệp trước). `old_string` là hai dòng:

```
pollster = { workspace = true }
png = { workspace = true }
```

  `new_string`:

```
pollster = { workspace = true }
png = { workspace = true }
edp-analyze = { path = "../edp-analyze" }
```

- [ ] **Bước 4: Tạo `crates/edp-engine/examples/review_exposure.rs`:**

```rust
//! Gói ảnh duyệt cho chuẩn hóa phơi sáng tự động (spec GĐ2a mục 3.4 điểm 4). Mỗi ảnh một tệp PNG, một hàng 4 cột là CẢ khung ảnh thu nhỏ:
//! EV 0; tự động (L 2%, ±2); tự động (L 5%, ±2); tự động (L 5%, ±4). EV được tính trên ảnh đầy đủ bằng `edp_analyze::analyze`, ảnh thu nhỏ chỉ để xem.
//! Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example review_exposure -- <thư mục đích> <thư mục có nef/arw/cr2/cr3/r6 .f32 và .json>
use edp_analyze::{analyze, Analysis, NormalizeParams};
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use std::path::{Path, PathBuf};

const NAMES: [&str; 5] = ["nef", "arw", "cr2", "cr3", "r6"];
/// (nhãn cột, clip_limit, max_abs_ev); cột đầu (EV 0) không phân tích.
const SETS: [(&str, f64, f64); 3] = [("tự động L 2%, ±2 EV", 0.02, 2.0), ("tự động L 5%, ±2 EV", 0.05, 2.0), ("tự động L 5%, ±4 EV", 0.05, 4.0)];
const THUMB_W: u32 = 800;

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu tệp .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được tệp .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// Thu nhỏ theo hệ số nguyên bằng trung bình diện tích trong không gian tuyến tính (chiều rộng ra không quá `max_w`).
fn thumb(img: &ImageBuf, max_w: u32) -> ImageBuf {
    let f = img.width.div_ceil(max_w).max(1);
    let (w, h) = (img.width / f, img.height / f);
    let mut data = Vec::with_capacity((w * h * 3) as usize);
    let k = (f * f) as f64;
    for y in 0..h {
        for x in 0..w {
            let mut s = [0f64; 3];
            for dy in 0..f {
                for dx in 0..f {
                    let i = (((y * f + dy) * img.width + x * f + dx) * 3) as usize;
                    for c in 0..3 {
                        s[c] += img.data[i + c] as f64;
                    }
                }
            }
            data.extend(s.iter().map(|v| (v / k) as f32));
        }
    }
    ImageBuf::new(w, h, data).unwrap()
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

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    std::fs::create_dir_all(&out).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let mut readme = String::from(
        "# Gói ảnh duyệt chuẩn hóa phơi sáng GĐ2a\n\nMỗi tệp PNG là một hàng 4 cột, mỗi cột là cả khung ảnh thu nhỏ (độ rộng khoảng 800 px), từ trái sang phải: **EV 0** (không chỉnh), **tự động L 2%, ±2 EV**, \
**tự động L 5%, ±2 EV**, **tự động L 5%, ±4 EV**. L là tỷ lệ pixel được phép vượt 1,0 (cháy) sau khi chỉnh; ±N là giới hạn EV mỗi chiều. Recipe chỉ có `base.exposure`, không có tone hay màu.\n\n\
Hướng dẫn chấm: docs/gd2/GD2a-huong-dan-duyet-phoi-sang.md.\n\n",
    );
    for (i, name) in NAMES.iter().enumerate() {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let analyses: Vec<(&str, Analysis)> = SETS
            .iter()
            .map(|(label, clip, max_ev)| (*label, analyze(&img, &NormalizeParams { clip_limit: *clip, max_abs_ev: *max_ev, ..NormalizeParams::default() }).expect("analyze")))
            .collect();
        let small = thumb(&img, THUMB_W);
        let (iw, ih) = (img.width, img.height);
        drop(img);
        let (tw, th) = (small.width, small.height);
        let evs: Vec<f64> = std::iter::once(0.0).chain(analyses.iter().map(|(_, a)| a.exposure_ev)).collect();
        let gap = 6u32;
        let n = evs.len() as u32;
        let (w, h) = (n * tw + (n + 1) * gap, th + 2 * gap);
        let mut canvas = vec![32u8; (w * h * 3) as usize];
        for (c, ev) in evs.iter().enumerate() {
            let recipe = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev}}}}}"#)).unwrap();
            let px = to_rgb8(&pollster::block_on(r.render_with(&recipe, None, &small, RenderOpts::default())).unwrap());
            let x0 = gap + c as u32 * (tw + gap);
            for y in 0..th {
                let s = (y * tw * 3) as usize;
                let d = (((gap + y) * w + x0) * 3) as usize;
                canvas[d..d + (tw * 3) as usize].copy_from_slice(&px[s..s + (tw * 3) as usize]);
            }
        }
        let file = format!("{}_{name}.png", i + 1);
        write_png(&out.join(&file), w, h, &canvas);
        readme.push_str(&format!("## `{file}` — {name}, ảnh {iw}x{ih}, thu nhỏ {tw}x{th}\n\n| Cột | EV | Giới hạn | Trung vị Y sau (suy ra) | Pixel cháy sau | Trung bình Y sau |\n|---|---|---|---|---|---|\n| 1: EV 0 | +0,00 | — | — | — | — |\n"));
        for (c, (label, a)) in analyses.iter().enumerate() {
            readme.push_str(&format!("| {}: {label} | {:+.2} | {:?} | {:.4} | {:.2}% | {:.4} |\n", c + 2, a.exposure_ev, a.limited_by, 0.18 * (a.exposure_ev - a.ev_to_mid_gray).exp2(), a.clipped_highlights * 100.0, a.mean_luma));
        }
        readme.push('\n');
        println!("{name}: EV {:?}", evs);
    }
    std::fs::write(out.join("README.md"), readme).unwrap();
    println!("đã ghi {} ảnh và README.md vào {}", NAMES.len(), out.display());
}
```

- [ ] **Bước 5: Build (chưa chạy ví dụ và test ảnh thật, vì chưa có dữ liệu).** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo test -p edp-analyze --no-run -j 2` (kỳ vọng `Finished`, không `warning`); `cargo build -p edp-engine --examples --tests --release -j 2` (lần đầu có thể 3 đến 4 phút; timeout 1800000; kỳ vọng `Finished`, không `warning`); kiểm cú pháp Python: `py -3 -c "import ast;ast.parse(open('tools/analyze/exposure_reference.py',encoding='utf-8').read());print('ok')"` (kỳ vọng `ok`; không dùng `py_compile` vì sẽ tạo thư mục `__pycache__`).

- [ ] **Bước 6: Báo cáo** vào tệp báo cáo: tệp đã tạo hoặc sửa, lệnh và kết quả thật.

---

### Task 3: dữ liệu, kiểm chứng, gói ảnh và kết quả

**Giao diện:** Consumes: Task 1 và 2. Produces: `target\review\e1` (5 tệp `.f32` cùng `.json` và `reference.json`), `target\review\e1\pack` (5 PNG và `README.md`), `docs/gd2/GD2a-results.md`, `docs/gd2/GD2a.json`.

- [ ] **Bước 1: Sinh 5 tệp `.f32` bằng mặc định hiện tại (`Rebuild(7)`)**, đặt tên ngắn. Lệnh (PowerShell, từ `E:\Project\EDP`):

```
. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"
cargo build -p edp-raw --bin edp-raw-cli -j 2
$cli = "E:\Project\EDP\target\debug\edp-raw-cli.exe"; $s = "E:\Project\EDP\spikes\samples"
$src = [ordered]@{
  nef = (Get-ChildItem -LiteralPath $s -File -Filter *.nef | Select-Object -First 1).FullName
  arw = (Get-ChildItem -LiteralPath $s -File -Filter *.arw | Select-Object -First 1).FullName
  cr2 = (Get-ChildItem -LiteralPath $s -File -Filter *.cr2 | Select-Object -First 1).FullName
  cr3 = (Get-ChildItem -LiteralPath $s -File -Filter *.cr3 | Select-Object -First 1).FullName
  r6  = (Get-ChildItem -LiteralPath "$s\highlights" -File -Filter *.cr3 | Select-Object -First 1).FullName
}
$d = "E:\Project\EDP\target\review\e1"; New-Item -ItemType Directory -Force $d | Out-Null
foreach ($k in $src.Keys) {
  $t = "$d\tmp_$k"; New-Item -ItemType Directory -Force $t | Out-Null
  $sw = [Diagnostics.Stopwatch]::StartNew(); & $cli decode $src[$k] --out $t; $e = $LASTEXITCODE; $sw.Stop()
  Get-ChildItem $t -File | ForEach-Object { Move-Item -LiteralPath $_.FullName -Destination "$d\$k$($_.Extension)" -Force }
  Remove-Item $t
  "$k exit=$e $([math]::Round($sw.Elapsed.TotalSeconds,1)) s"
}
Get-ChildItem $d -File | Select-Object Name,Length
```

  Kỳ vọng: 5 dòng `exit=0` (controller đo: nef 7,6; arw 11,5; cr2 1,9; cr3 9,2; r6 4,9 giây); 10 tệp: `nef.f32` 250521600, `arw.f32` 395367168, `cr2.f32` 253665216, `cr3.f32` 314202240, `r6.f32` 242043840 byte, cùng 5 tệp `.json`. (Thư mục có thể đã có tệp do controller tạo khi thử: lệnh ghi đè.)

- [ ] **Bước 2: Chạy tham chiếu numpy.** `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"`; `spikes\.venv\Scripts\python.exe -X utf8 tools\analyze\exposure_reference.py target\review\e1`. Kỳ vọng: bảng 5 dòng rồi `đã ghi ...reference.json`. Ghi toàn bộ bảng. Số controller đo để đối chiếu (trung vị Y; EV về 0,18; cuối l5_ev2): nef 0,01100; +4,0329; +2,0000; arw 0,03978; +2,1780; +0,9186; cr2 0,14870; +0,2756; +0,2756; cr3 0,14097; +0,3526; +0,3526; r6 0,23067; −0,3578; −0,8178. Khác ở chữ số thứ ba trở đi: **dừng và báo**.

- [ ] **Bước 3: Test so Rust với numpy trên ảnh thật.** `$env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test -p edp-analyze -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng: lib 11 test đạt; `real_samples` 1 test đạt, in 15 dòng `<ảnh> / <bộ>: ev ... (numpy ...)`; không `panicked`. Ghi cả 15 dòng (EV của Rust và numpy, `giới hạn`, `cháy sau`, thời gian).

- [ ] **Bước 4: Sinh gói ảnh duyệt.** `cargo run --release -p edp-engine --example review_exposure -j 2 -- target\review\e1\pack target\review\e1` (cùng môi trường). Kỳ vọng: 5 dòng `<ảnh>: EV [...]` (controller đo, cột 2 đến 4: nef 1,5406; 2,0; 2,1671; arw 0,4150; 0,9125; 0,9125; cr2, cr3, r6 ba cột bằng nhau: 0,2687; 0,3462; −0,8202) và `đã ghi 5 ảnh và README.md vào ...\pack`; thư mục có 5 PNG (`1_nef.png` ... `5_r6.png`) và `README.md`. **Không mở các tệp PNG.**

- [ ] **Bước 5: Thống kê số trên gói ảnh (không xem ảnh).** `spikes\.venv\Scripts\python.exe -X utf8 E:\tools\tmp\exposure_pack_stats.py target\review\e1\pack`. Ghi toàn bộ đầu ra (luma trung bình, tỷ lệ gần trắng và gần đen của 4 cột mỗi ảnh). Kiểm hợp lý: luma trung bình cột 2 đến 4 lớn hơn cột 1 với nef, arw, cr2, cr3 và nhỏ hơn với r6. Đây không phải tiêu chí.

- [ ] **Bước 6: Toàn workspace và wasm** (có thể mất 15 phút; timeout 900000 hoặc chạy nền). Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; $env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test --workspace -j 2 -- --test-threads=1`. Kỳ vọng: mọi binary `test result: ok`, 0 lỗi; tổng 181 test (169 của (c2) cộng 11 của `edp-analyze` lib và 1 của `real_samples`); ghi số test từng binary. Sau đó: `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String edp-analyze` (kỳ vọng không có dòng); `(Get-Item target\wasm32-unknown-unknown\release\edp_wasm.wasm).Length` (kỳ vọng 1775490; ghi số byte).

- [ ] **Bước 7: Viết `docs/gd2/GD2a-results.md`** (tiếng Việt, UTF-8 không BOM, công cụ Write; thư mục `docs/gd2` chưa có), cùng khung với `docs/gd1/GD1c2-results.md` (đọc tệp đó để theo cấu trúc). Nội dung:
  - Đầu: ngày 2026-11-12; spec; plan; máy.
  - **Bảng tiêu chí ra** (spec mục 6), cột `# | Tiêu chí | Kết quả | Bằng chứng`:
    1. test workspace (ba biến môi trường) và build wasm32 — PASS nếu Bước 6 như kỳ vọng.
    2. test đơn vị mục 3.4 điểm 1 đạt (11 test, gồm các bất biến nhân `2^k`, lật, xoay) — PASS nếu Task 1 Bước 4 như kỳ vọng.
    3. Ba EV của Rust chênh numpy trong giới hạn (0,0125 và 0,025 EV) trên 5 ảnh — PASS nếu Bước 3 đạt; ghi chênh lớn nhất quan sát được (tính từ 15 dòng).
    4. Script numpy tham chiếu nằm trong `tools/analyze/` và chạy lại được — PASS nếu Bước 2 chạy; so bảng spec mục 2 với đầu ra, **ghi rõ chỗ nào khác** (bảng spec đo ở chế độ `Clip` cho 4 ảnh, bảng mới ở `Rebuild(7)`).
    5. Bảng số trên 5 ảnh (Bước 3 và 5) — ghi nhận.
    6. Chủ dự án duyệt bằng mắt, chọn `max_abs_ev` và `clip_limit`, xử lý ảnh sản phẩm nền trắng — **PENDING_OWNER** (gói ở `target/review/e1/pack`; hướng dẫn `docs/gd2/GD2a-huong-dan-duyet-phoi-sang.md` do controller viết).
    7. Tài liệu — "chờ Task 4".
    Dòng tổng: "5/7 PASS hoặc ghi nhận; tiêu chí 6 PENDING_OWNER; tiêu chí 7 chờ Task 4; GĐ2a chưa đóng." (đếm lại theo kết quả thật).
  - Mục **Kết quả đo**: bảng 15 dòng của Bước 3, thời gian `analyze` (ghi nhận), thống kê gói ảnh (Bước 5), số test từng binary (Bước 6), kích thước wasm.
  - Mục **Khai báo giới hạn và điểm lệch**: chép nguyên bảng 12 điểm của plan.
  - Mục **Phát hiện**: (1) chống cháy sáng là ràng buộc chính ở NEF và ARW (ghi EV trung vị so với EV cuối và `limited_by` từ Bước 3); (2) R6 bị hạ về −0,82 EV đúng `−log2(1,763)`, trần dữ liệu của (c2); (3) CR2 và CR3 không bị ràng buộc; (4) ở NEF, cột ±4 EV chỉ lên thêm khoảng 0,17 EV so với ±2 vì chống cháy chặn (từ Bước 3).
  - Mục **Việc chờ chủ dự án**: duyệt gói ảnh, chọn `max_abs_ev` và `clip_limit`, quyết định về ảnh sản phẩm nền trắng.

- [ ] **Bước 8: Viết `docs/gd2/GD2a.json`** (UTF-8 không BOM, Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd2/GD2a.json',encoding='utf-8'))"`): khóa `phase` ("GD2a"), `date`, `criteria` (c1 đến c7; c5 là `"Ghi nhận"`, c6 là `"PENDING_OWNER"`, c7 là `"PENDING"`), `criteria_notes`, `numbers` (số test theo binary; 15 dòng EV Rust và numpy; thời gian `analyze`; wasm byte), `findings`, `pending_owner` (mảng: duyệt gói ảnh, chọn tham số, ảnh nền trắng).

- [ ] **Bước 9: Kiểm baseline không đổi.** Lệnh: `py -3 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo (kỳ vọng `brd.md` bằng `brd-v0.10.md`, tương tự `srs`, `diagrams`).

- [ ] **Bước 10: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.

---

## Cổng duyệt của chủ dự án (controller làm, không giao cho subagent)

Sau Task 3, controller kiểm lại độc lập, viết `docs/gd2/GD2a-huong-dan-duyet-phoi-sang.md`, mời chủ dự án xem `target/review/e1/pack` (5 tệp PNG, mỗi tệp 4 cột: EV 0, tự động L 2% ±2, L 5% ±2, L 5% ±4) và **chọn `max_abs_ev` và `clip_limit`**, và quyết định cách ghi nhận ảnh sản phẩm nền trắng. Task 4 chỉ chạy sau khi chủ dự án chọn; controller điền các giá trị đã chọn vào **{MAX_EV}** và **{L}** (số thập phân, ví dụ 0,05) và **{L_PCT}** (phần trăm, ví dụ 5) ở Task 4 trước khi giao (đây là biến quyết định, không phải chỗ trống chưa nghĩ tới).

---

### Task 4 (chạy sau khi chủ dự án chọn `max_abs_ev` = {MAX_EV}, `clip_limit` = {L}): đổi mặc định và đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 3. Produces: `NormalizeParams::default()` = (0,18; {MAX_EV}; {L}); tài liệu cập nhật. Không đổi API khác. Mỗi lần Edit dưới đây: `old_string` là đúng khối "Thay" và `new_string` là đúng khối "Bằng" (không kèm dòng rào ```).

- [ ] **Bước 1: Sửa `crates/edp-analyze/src/lib.rs`** (đọc tệp trước) bằng bốn lần Edit.

  Edit 1. Thay:

```
/// Tham số chuẩn hóa. Giá trị mặc định là Đề xuất (spec mục 3.3), chốt bằng mắt ở gói ảnh duyệt.
```

  Bằng:

```
/// Tham số chuẩn hóa. Giá trị mặc định do chủ dự án chốt bằng mắt ở gói ảnh duyệt GĐ2a (2026-11-12).
```

  Edit 2. Thay:

```
        Self { mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.05 }
```

  Bằng:

```
        Self { mid_gray_luma: 0.18, max_abs_ev: {MAX_EV}, clip_limit: {L} }
```

  Edit 3. Thay:

```
    fn defaults_are_the_documented_proposal() {
```

  Bằng:

```
    fn defaults_are_the_values_chosen_by_the_owner() {
```

  Edit 4. Thay:

```
        assert_eq!(NormalizeParams::default(), NormalizeParams { mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.05 });
```

  Bằng:

```
        assert_eq!(NormalizeParams::default(), NormalizeParams { mid_gray_luma: 0.18, max_abs_ev: {MAX_EV}, clip_limit: {L} });
```

  (Các test khác dùng hàm `params()` có tham số tường minh nên không phụ thuộc mặc định. Viết `{MAX_EV}` và `{L}` dạng số f64 Rust, ví dụ `2.0` và `0.05`.)

- [ ] **Bước 2: Build và test.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"`; `cargo build -p edp-analyze -j 2` (không `warning`); `cargo test -p edp-analyze -j 2 -- --test-threads=1` (11 test lib và 1 test `real_samples` đạt; `real_samples` truyền tham số tường minh nên giữ kết quả).

- [ ] **Bước 3: Cập nhật `docs/gd2/GD2a-results.md` và `GD2a.json`:** tiêu chí 6 thành `PASS` (chủ dự án chọn `max_abs_ev` = {MAX_EV}, `clip_limit` = {L} ngày 2026-11-12; điều kiện khai báo và cách xử lý ảnh sản phẩm nền trắng do controller ghi trong brief); tiêu chí 7 `PASS`; cập nhật dòng tổng; bỏ mục "Việc chờ" và ghi mục "Việc còn mở" (cân bằng trắng tự động; vùng khuôn mặt hoặc mask; các số liệu Theme còn lại; quy tắc Theme và sinh Recipe; chỉnh lại ngưỡng `themes.md` theo luma tuyến tính; ảnh sản phẩm nền trắng; chạy `analyze` trên wasm32 để so số).

- [ ] **Bước 4: Cập nhật `docs/specs/color-pipeline.md` mục 7.** Dùng Edit hai lần. Lần 1, thay:

```
| Phơi sáng | Đưa độ sáng trung vị của vùng quan trọng về mục tiêu Theme (`mid_gray_luma`), kẹp trong ±2 EV | Vùng quan trọng ưu tiên khuôn mặt nếu có, nếu không thì cả ảnh |
```

  Bằng:

```
| Phơi sáng | Đã cài ở GĐ2a (`docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`, `edp-analyze`): đưa trung vị luma tuyến tính Rec.2020 của cả ảnh về `mid_gray_luma` (0,18), kẹp trong ±{MAX_EV} EV | Chưa có vùng khuôn mặt (chưa có mask trong Rust): dùng cả ảnh; ảnh sản phẩm nền trắng bị kéo xám, xem `docs/gd2/GD2a-results.md` |
```

  Lần 2, thay:

```
| Chống cháy sáng | Nếu tỷ lệ pixel cháy vượt ngưỡng thì giảm phơi sáng để giữ chi tiết | Ngưỡng chốt khi thử với ảnh thật |
```

  Bằng:

```
| Chống cháy sáng | Đã cài ở GĐ2a: EV không vượt mức để tỷ lệ pixel có `max(R,G,B) × 2^EV > 1,0` quá {L_PCT}% | Ngưỡng {L_PCT}% do chủ dự án chốt bằng mắt trên 5 ảnh mẫu |
```

- [ ] **Bước 5: Cập nhật `docs/specs/recipe-theme.md` mục 5.3.** Dùng Edit: `old_string` là đoạn

```
Lý do giữ DSL nhỏ: Theme là dữ liệu do con người viết và đánh giá được bằng mắt; không cần Turing-complete.
```

  (nguyên văn tới hết dấu chấm này; phần còn lại của dòng giữ nguyên bằng cách dùng đúng đoạn này làm `old_string`) và `new_string`: đoạn mới, dòng trống, rồi đoạn cũ:

```
Cập nhật GĐ2a (`docs/gd2/GD2a-results.md`): `mean_luma`, `luma_p05`, `luma_p95` và `clipped_highlights` do `edp-analyze` tính theo **luma tuyến tính Rec.2020** (Y = 0,2627 R + 0,6780 G + 0,0593 B) trên ảnh **sau** chuẩn hóa phơi sáng; `clipped_highlights` là tỷ lệ pixel có `max(R,G,B) > 1,0` sau chuẩn hóa. Các ngưỡng trong `docs/specs/themes.md` (ví dụ `mean_luma > 0,55`) được viết khi chưa có số đo và phải chỉnh lại theo luma tuyến tính khi áp Theme. Các metric còn lại trong bảng chưa cài.

Lý do giữ DSL nhỏ: Theme là dữ liệu do con người viết và đánh giá được bằng mắt; không cần Turing-complete.
```

- [ ] **Bước 6: Cập nhật `docs/architecture/architecture.md`.** Dùng Edit: thay dòng bảng

```
| `edp-analyze` | Histogram, ước lượng phơi sáng/WB, nhận dạng đặc điểm cảnh, áp quy tắc thích ứng của Theme | edp-core |
```

  bằng

```
| `edp-analyze` | Histogram, ước lượng phơi sáng/WB, nhận dạng đặc điểm cảnh, áp quy tắc thích ứng của Theme (GĐ2a đã cài: chuẩn hóa phơi sáng và chống cháy sáng, `docs/gd2/GD2a-results.md`; phần còn lại chưa cài) | edp-core |
```

- [ ] **Bước 7: Kiểm baseline không đổi** (lệnh như Task 3 Bước 9) và **báo cáo** vào tệp báo cáo.
