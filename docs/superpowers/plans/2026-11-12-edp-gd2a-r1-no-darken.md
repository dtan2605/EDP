# GĐ2a r1 — Trung vị chỉ được tăng sáng (sửa đổi `edp-analyze`): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử trong thư mục thử `E:\tools\probe\gd2a` (edp-analyze: 12 test đơn vị cộng 1 test ảnh thật trên 6 ảnh đạt; build wasm32 đạt; ví dụ sinh gói ảnh chạy trên GPU NVIDIA); bạn chép đúng nguyên văn, không "cải thiện".

**Mục tiêu:** sửa `analyze` để phần trung vị không bao giờ hạ sáng (EV tối thiểu 0 cho phần này; chỉ chống cháy mới hạ), để ảnh nền trắng không bị kéo xám; thêm `EvLimit::NoDarken`; thêm ảnh JPG nền trắng của chủ dự án làm mẫu thứ sáu (`white`) qua cầu nối JPG sang f32.

**Kiến trúc:** chỉ đổi `crates/edp-analyze/src/lib.rs` (một nhánh, một biến thể enum, hai test), test ảnh thật, script numpy tham chiếu, ví dụ gói ảnh và thêm một script cầu nối `tools/analyze/jpg_to_f32.py`. **Không đổi engine, `edp-core`, `edp-raw`, `edp-wasm`.**

**Công nghệ:** như GĐ2a (Rust 1.99.1 `x86_64-pc-windows-gnu`; Python numpy và Pillow trong `spikes/.venv`).

**Spec:** `docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md` mục 8 (sửa đổi r1; đã có quyết định hướng của chủ dự án 2026-11-12, plan này chờ duyệt). Đọc cả mục 3 và mục 8; mục 8 là căn cứ khi có chỗ khác nhau.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6).
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 cho `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM). UTF-8 không BOM, xuống dòng LF.
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Chạy từ `E:\Project\EDP`. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`: chỉ là cách hiển thị; đọc dòng `Finished` và `test result`.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh JPG và RAW mẫu có thể chứa người; chỉ giải mã, đếm và đo số. Gói ảnh duyệt chỉ để **chủ dự án** xem: bạn không mở các tệp PNG; chỉ chạy script thống kê số mà plan ghi.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** hoặc từ giá trị plan ghi rõ là "controller đo".
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `crates/edp-core`, `crates/edp-raw`, `crates/edp-wasm`, `crates/edp-engine/src`, `Cargo.toml`.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa.

## Trạng thái có sẵn (controller đã làm, 2026-11-12)

- GĐ2a đã đóng với `NormalizeParams::default()` = (0,18; 4,0; 0,05); `target\review\e1` có `nef/arw/cr2/cr3/r6 .f32`, `.json` và `reference.json` (của bản chưa sửa).
- Ảnh JPG mẫu của chủ dự án: `spikes/samples/pexels-felipepelaquim-10234879.jpg` (3024×4032).
- Số đo controller (cho kỳ vọng): ảnh `white`: trung vị luma tuyến tính 0,9143; EV về 0,18 là −2,3447 (numpy) hoặc −2,3504 (Rust); sau sửa: EV cuối 0,0000 ở cả ba bộ, `limited_by` = `NoDarken`. Năm ảnh RAW: EV cuối ở ba bộ (l2_ev2; l5_ev2; l5_ev4) không đổi: nef 1,5406; 2,0000; 2,1671; arw 0,4150; 0,9125; 0,9125; cr2 0,2687 ×3; cr3 0,3462 ×3; r6 −0,8202 ×3 (Rust).

## Khai báo giới hạn và điểm lệch (Task 2 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| r1.1 | Mẫu `white` là **JPG** (giả định sRGB, không ICC), đổi sang tuyến tính Rec.2020 bằng ma trận tính từ các màu cơ bản chuẩn; JPG đã qua tone màu của máy hoặc phần mềm | chủ dự án không có RAW nền trắng | phép thử gần đúng, không thay RAW thật |
| r1.2 | Ảnh sáng nhưng chưa cháy (trung vị cao) không còn bị hạ về xám trung bình; muốn hạ phải dùng thanh kéo hoặc `exposure_offset` của Theme | hướng "trung vị chỉ được tăng sáng" do chủ dự án chọn | rủi ro spec mục 5 điểm 2 giảm; điểm 1 giảm cho nền trắng |
| r1.3 | Không có tham số mới: sàn 0 EV của phần trung vị là hằng số trong mã | YAGNI | đổi sàn (ví dụ −0,5 EV) cần sửa mã và gói ảnh mới |
| r1.4 | `cargo test --workspace` giờ cần `white.f32`, `white.json` và `reference.json` (6 ảnh) trong thư mục `EDP_EXPOSURE_F32` (`target/review/e1`); thiếu thì **hỏng** | quy ước dự án | Task 2 Bước 1 và 2 sinh |
| r1.5 | Các điểm 1 đến 12 của `GD2a-results.md` giữ nguyên, trừ điểm 7 (ảnh nền trắng) nay có phép thử gần đúng bằng JPG | spec mục 8 | ghi ở kết quả |

## Cấu trúc tệp

| Tệp | Việc |
|---|---|
| `crates/edp-analyze/src/lib.rs` (ghi đè) | `mid_up`, `EvLimit::NoDarken`, 12 test |
| `crates/edp-analyze/tests/real_samples.rs` (ghi đè) | thêm `white` (6 ảnh) |
| `tools/analyze/exposure_reference.py` (ghi đè) | sàn 0 EV và `white` |
| `tools/analyze/jpg_to_f32.py` (mới) | cầu nối JPG sang f32 tuyến tính Rec.2020 |
| `crates/edp-engine/examples/review_exposure.rs` (ghi đè) | thêm `white` (6 ảnh) |
| `docs/gd2/GD2a-results.md`, `GD2a.json` (sửa), `docs/specs/color-pipeline.md` (sửa) | tài liệu (Task 2) |

---

### Task 1: sửa mã và test

**Giao diện:** Produces: `edp_analyze::EvLimit::NoDarken` (biến thể mới); `analyze` dùng `max(ev_to_mid_gray, 0)` cho phần trung vị; script `tools/analyze/jpg_to_f32.py <jpg> <thư mục đích> <tên>`. Consumes: toàn bộ GĐ2a.

- [ ] **Bước 1: Ghi đè `crates/edp-analyze/src/lib.rs`** (đọc tệp hiện có trước khi ghi đè):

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

/// Tham số chuẩn hóa. Giá trị mặc định do chủ dự án chốt bằng mắt ở gói ảnh duyệt GĐ2a (2026-11-12).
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
        Self { mid_gray_luma: 0.18, max_abs_ev: 4.0, clip_limit: 0.05 }
    }
}

/// Ràng buộc nào quyết định EV cuối.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvLimit {
    None,
    MaxEv,
    MinEv,
    Highlights,
    /// Trung vị đòi hạ sáng nhưng bị chặn ở 0 EV (trung vị chỉ được tăng sáng, spec GĐ2a sửa đổi r1).
    NoDarken,
}

/// Kết quả phân tích. Các số liệu luma ở cuối là SAU khi nhân `2^exposure_ev` và theo luma tuyến tính.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Analysis {
    /// EV chuẩn hóa cuối, để ghi vào `base.exposure` ở bước áp Theme.
    pub exposure_ev: f64,
    /// `log2(mid_gray_luma ÷ trung vị Y)` (có thể âm: ảnh sáng hơn mục tiêu; khi đó EV cuối vẫn không thấp hơn 0 vì trung vị); +∞ nếu trung vị bằng 0.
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
    // Trung vị chỉ được tăng sáng: không hạ sáng vì trung vị (ảnh nền trắng không bị kéo xám); chỉ chống cháy mới hạ.
    let mid_up = ev_to_mid_gray.max(0.0);
    let candidate = mid_up.min(ev_highlight_cap);
    let exposure_ev = candidate.clamp(-p.max_abs_ev, p.max_abs_ev);
    let limited_by = if candidate > p.max_abs_ev {
        EvLimit::MaxEv
    } else if candidate < -p.max_abs_ev {
        EvLimit::MinEv
    } else if ev_highlight_cap < mid_up {
        EvLimit::Highlights
    } else if ev_to_mid_gray < 0.0 {
        EvLimit::NoDarken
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
        assert!(matches!(a.limited_by, EvLimit::None | EvLimit::NoDarken), "{:?}", a.limited_by);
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
        // giá trị 20 (HDR) vượt trần 2^-2 EV: chống cháy đòi hạ quá −2 EV nên kẹp ở −2
        let b = analyze(&flat(16, 16, 20.0), &params()).unwrap();
        assert_eq!((b.exposure_ev, b.limited_by), (-2.0, EvLimit::MinEv));
    }

    #[test]
    fn bright_image_without_clipping_is_not_darkened_by_the_median() {
        // nền gần trắng (0,9): trung vị đòi −2,3 EV nhưng trung vị chỉ được tăng sáng, nên EV là 0 và nền giữ nguyên
        let a = analyze(&flat(16, 16, 0.9), &params()).unwrap();
        assert!(a.ev_to_mid_gray < -2.0);
        assert_eq!((a.exposure_ev, a.limited_by), (0.0, EvLimit::NoDarken));
        assert_eq!(a.clipped_highlights, 0.0);
        // chống cháy vẫn hạ được: ảnh có 10% pixel 1,5 (quá 5% cho phép) và còn lại 0,9
        let mut data = Vec::new();
        for i in 0..100 {
            let v = if i < 90 { 0.9f32 } else { 1.5f32 };
            data.extend_from_slice(&[v, v, v]);
        }
        let b = analyze(&ImageBuf::new(10, 10, data).unwrap(), &params()).unwrap();
        assert_eq!(b.limited_by, EvLimit::Highlights);
        assert!(b.exposure_ev < 0.0 && b.clipped_highlights <= 0.05, "ev {} cháy {}", b.exposure_ev, b.clipped_highlights);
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
    fn defaults_are_the_values_chosen_by_the_owner() {
        assert_eq!(NormalizeParams::default(), NormalizeParams { mid_gray_luma: 0.18, max_abs_ev: 4.0, clip_limit: 0.05 });
    }
}
```

- [ ] **Bước 2: Ghi đè `crates/edp-analyze/tests/real_samples.rs`:**

```rust
//! GĐ2a: so `analyze` với tham chiếu numpy độc lập trên ảnh thật (spec mục 3.4 điểm 2). Đọc `nef/arw/cr2/cr3/r6/white .f32` cùng `.json` và `reference.json`
//! (do `tools/analyze/exposure_reference.py` sinh) trong thư mục ở biến môi trường `EDP_EXPOSURE_F32`. Thiếu biến hoặc thiếu tệp thì test HỎNG
//! (không bỏ qua im lặng). Ảnh thật có thể chứa người: test chỉ đọc và so số, không ghi ảnh.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::ImageBuf;
use std::path::{Path, PathBuf};
use std::time::Instant;

const NAMES: [&str; 6] = ["nef", "arw", "cr2", "cr3", "r6", "white"];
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
    let dir = PathBuf::from(std::env::var("EDP_EXPOSURE_F32").expect("đặt EDP_EXPOSURE_F32 = thư mục có nef.f32 ... white.f32 và reference.json (tools/analyze/exposure_reference.py)"));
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

- [ ] **Bước 3: Ghi đè `tools/analyze/exposure_reference.py`:**

```python
"""Tham chiếu độc lập (numpy, f64) cho `edp-analyze` (spec GĐ2a mục 3.4 điểm 2).
Dùng: py -3 -X utf8 tools/analyze/exposure_reference.py <thư mục có nef/arw/cr2/cr3/r6/white .f32 và .json>
Đọc ảnh f32 tuyến tính Rec.2020 do `edp-raw-cli decode` sinh, tính trung vị luma và phân vị giá trị lớn nhất ba kênh CHÍNH XÁC
(không dùng histogram), rồi ghi `reference.json` vào cùng thư mục cho test `crates/edp-analyze/tests/real_samples.rs`.
Chỉ in số, không ghi ảnh. `null` trong JSON nghĩa là +vô cực."""
import json
import math
import sys
from pathlib import Path

import numpy as np

LUMA = np.array([0.2627, 0.6780, 0.0593])
NAMES = ["nef", "arw", "cr2", "cr3", "r6", "white"]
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
            cands = [v for v in (None if ev_mid is None else max(ev_mid, 0.0), cap) if v is not None]  # trung vị chỉ được tăng sáng (spec sửa đổi r1)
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

- [ ] **Bước 4: Tạo `tools/analyze/jpg_to_f32.py`:**

```python
"""Cầu nối JPG sang f32 cho `edp-analyze` (GĐ2a, spec sửa đổi r1): đọc JPG (giả định sRGB, không có ICC), đổi sang f32 TUYẾN TÍNH Rec.2020
(cùng định dạng `edp-raw-cli decode`: RGB xen kẽ, little-endian), ghi <thư mục>/<tên>.f32 và .json (width, height). KHÔNG phải đường giải mã RAW:
JPG đã qua tone màu của máy hoặc phần mềm nên chỉ dùng làm phép thử gần đúng (ví dụ ảnh nền trắng). Ma trận sRGB sang Rec.2020 tính từ các màu cơ bản
chuẩn (sRGB: R 0,64 0,33; G 0,30 0,60; B 0,15 0,06; BT.2020: R 0,708 0,292; G 0,170 0,797; B 0,131 0,046; điểm trắng D65 0,3127 0,3290). Chỉ in số.
Dùng: py -3 -X utf8 tools/analyze/jpg_to_f32.py <jpg> <thư mục đích> <tên>"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageOps


def rgb_to_xyz(prim, white):
    (xr, yr), (xg, yg), (xb, yb) = prim
    m = np.array([[xr / yr, xg / yg, xb / yb], [1, 1, 1], [(1 - xr - yr) / yr, (1 - xg - yg) / yg, (1 - xb - yb) / yb]])
    w = np.array([white[0] / white[1], 1.0, (1 - white[0] - white[1]) / white[1]])
    return m * np.linalg.solve(m, w)


D65 = (0.3127, 0.3290)
M_SRGB = rgb_to_xyz([(0.64, 0.33), (0.30, 0.60), (0.15, 0.06)], D65)
M_2020 = rgb_to_xyz([(0.708, 0.292), (0.170, 0.797), (0.131, 0.046)], D65)
SRGB_TO_2020 = np.linalg.solve(M_2020, M_SRGB)
LUMA = np.array([0.2627, 0.6780, 0.0593])


def main(jpg, out, name):
    im = ImageOps.exif_transpose(Image.open(jpg)).convert("RGB")
    a = np.asarray(im).astype(np.float64) / 255.0
    lin = np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)
    rec = lin @ SRGB_TO_2020.T
    h, w = rec.shape[:2]
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    rec.astype("<f4").tofile(out / f"{name}.f32")
    (out / f"{name}.json").write_text(json.dumps({"width": w, "height": h}), encoding="utf-8")
    y = np.maximum(rec.reshape(-1, 3) @ LUMA, 0.0)
    print(f"{name}: {w}x{h}; ma trận sRGB→Rec.2020: {np.round(SRGB_TO_2020, 4).tolist()}")
    print(f"luma tuyến tính: trung vị {float(np.median(y)):.4f}, trung bình {float(y.mean()):.4f}")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    main(*sys.argv[1:])
```

- [ ] **Bước 5: Ghi đè `crates/edp-engine/examples/review_exposure.rs`:**

```rust
//! Gói ảnh duyệt cho chuẩn hóa phơi sáng tự động (spec GĐ2a mục 3.4 điểm 4). Mỗi ảnh một tệp PNG, một hàng 4 cột là CẢ khung ảnh thu nhỏ:
//! EV 0; tự động (L 2%, ±2); tự động (L 5%, ±2); tự động (L 5%, ±4). EV được tính trên ảnh đầy đủ bằng `edp_analyze::analyze`, ảnh thu nhỏ chỉ để xem.
//! Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example review_exposure -- <thư mục đích> <thư mục có nef/arw/cr2/cr3/r6/white .f32 và .json>
use edp_analyze::{analyze, Analysis, NormalizeParams};
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use std::path::{Path, PathBuf};

const NAMES: [&str; 6] = ["nef", "arw", "cr2", "cr3", "r6", "white"];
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

- [ ] **Bước 6: Build và test.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo build -p edp-analyze -j 2` (kỳ vọng `Finished`, không `warning`); `cargo test -p edp-analyze --lib -j 2 -- --test-threads=1` (kỳ vọng `12 passed`, gồm `bright_image_without_clipping_is_not_darkened_by_the_median`); `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`, không `warning`); `cargo test -p edp-analyze --no-run -j 2` và `cargo build -p edp-engine --examples --release -j 2` (kỳ vọng `Finished`, không `warning`; lần đầu có thể vài phút, timeout 1800000); kiểm cú pháp Python: `py -3 -c "import ast;[ast.parse(open(f,encoding='utf-8').read()) for f in ('tools/analyze/exposure_reference.py','tools/analyze/jpg_to_f32.py')];print('ok')"` (kỳ vọng `ok`; không dùng `py_compile`).

- [ ] **Bước 7: Báo cáo** vào tệp báo cáo: tệp đã ghi, lệnh và kết quả thật (số test, dòng `Finished`).

---

### Task 2: dữ liệu, kiểm chứng, gói ảnh và kết quả

**Giao diện:** Consumes: Task 1. Produces: `target\review\e1\white.f32/.json`, `reference.json` mới (6 ảnh), gói ảnh `target\review\e1\pack` (6 PNG), cập nhật `docs/gd2/GD2a-results.md`, `GD2a.json`, `docs/specs/color-pipeline.md`.

- [ ] **Bước 1: Sinh `white.f32` từ ảnh JPG** (không xem ảnh). Lệnh: `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\analyze\jpg_to_f32.py "spikes\samples\pexels-felipepelaquim-10234879.jpg" target\review\e1 white`. Kỳ vọng: in `white: 3024x4032; ma trận ...: [[0.6274, 0.3293, 0.0433], [0.0691, 0.9195, 0.0114], [0.0164, 0.088, 0.8956]]` và `luma tuyến tính: trung vị 0.9143, trung bình 0.9092`; có `target\review\e1\white.f32` (146313216 byte = 3024×4032×3×4) và `white.json`. Ghi các dòng in ra và kích thước tệp.

- [ ] **Bước 2: Chạy lại tham chiếu numpy cho 6 ảnh.** `spikes\.venv\Scripts\python.exe -X utf8 tools\analyze\exposure_reference.py target\review\e1`. Kỳ vọng: bảng 6 dòng; 5 dòng đầu (nef, arw, cr2, cr3, r6) **giống hệt** bảng trong `docs/gd2/GD2a-results.md` mục "Tham chiếu numpy"; dòng `white`: trung vị Y 0.91433, EV→0,18 −2.3447, trần L2% +0.0156, trần L5% +0.0388, cuối l2_ev2 +0.0000, cuối l5_ev2 +0.0000, cuối l5_ev4 +0.0000, trung vị sau 0.9143, cháy sau 0.0000; rồi `đã ghi ...reference.json`. Ghi toàn bộ bảng. Khác ở chữ số thứ ba trở đi: **dừng và báo**.

- [ ] **Bước 3: Test so Rust với numpy.** `$env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test -p edp-analyze -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng: lib 12 test đạt; `real_samples` 1 test đạt, in 18 dòng `<ảnh> / <bộ>: ev ... (numpy ...)`; 3 dòng `white` có `ev +0.0000 (numpy +0.0000)` và `giới hạn NoDarken`; EV của 15 dòng RAW như số controller đo ở mục "Trạng thái có sẵn". Ghi cả 18 dòng.

- [ ] **Bước 4: Sinh lại gói ảnh duyệt.** `cargo run --release -p edp-engine --example review_exposure -j 2 -- target\review\e1\pack target\review\e1` (lần đầu có thể vài phút). Kỳ vọng: 6 dòng `<ảnh>: EV [...]` (dòng `white`: `[0.0, 0.0, 0.0, 0.0]`) và `đã ghi 6 ảnh và README.md vào ...\pack`; thư mục có 6 PNG (`1_nef.png` ... `6_white.png`) và `README.md`. **Không mở PNG.** Rồi `spikes\.venv\Scripts\python.exe -X utf8 E:\tools\tmp\exposure_pack_stats.py target\review\e1\pack` và ghi toàn bộ đầu ra. Kiểm hợp lý: `6_white.png` cả 4 cột có luma trung bình bằng nhau (controller đo 244,4) và tỷ lệ ≥250 bằng nhau (0,0965); năm ảnh còn lại giống số ở `GD2a-results.md` mục "Thống kê gói ảnh".

- [ ] **Bước 5: Toàn workspace và wasm** (có thể mất 15 phút; timeout 900000 hoặc chạy nền và đợi bằng kiểm tra tệp log). `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test --workspace -j 2 -- --test-threads=1`. Kỳ vọng: mọi binary `test result: ok`; tổng **182** test (181 của GĐ2a cộng 1 test mới của `edp-analyze` lib); ghi số test từng binary. Sau đó: `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String edp-analyze` (kỳ vọng không dòng); `(Get-Item target\wasm32-unknown-unknown\release\edp_wasm.wasm).Length` (kỳ vọng 1775490).

- [ ] **Bước 6: Cập nhật `docs/gd2/GD2a-results.md`** bằng Edit (đọc tệp trước; giữ nguyên các phần cũ). Thêm **trước** mục `## Việc còn mở` một mục mới `## Sửa đổi r1 (trung vị chỉ được tăng sáng)` gồm: (a) một đoạn bối cảnh một hai câu (ảnh JPG nền trắng, số đo từ Bước 1 và 2, đối chiếu spec mục 8); (b) bảng tiêu chí r1 (spec mục 8) với cột `# | Tiêu chí | Kết quả | Bằng chứng`: r1.1 12 test đơn vị đạt (Task 1 Bước 6) PASS; r1.2 `real_samples` 18 dòng đạt, ghi chênh lớn nhất so numpy của EV cuối (tính từ 18 dòng) PASS; r1.3 EV của 15 dòng RAW giữ nguyên (so với bảng "So sánh Rust với numpy" cũ) PASS nếu đúng; r1.4 `white` EV 0 và `NoDarken` ở cả ba bộ PASS nếu đúng; r1.5 workspace 182 test và wasm (Bước 5) PASS; r1.6 chủ dự án xem `6_white.png` — **PENDING_OWNER**; r1.7 tài liệu PASS khi Bước 6 và 7 xong; (c) bảng 3 dòng `white` của Bước 3 và thống kê gói ảnh của `6_white.png` (Bước 4); (d) bảng 5 điểm "Khai báo giới hạn và điểm lệch (r1)" chép nguyên từ plan (r1.1 đến r1.5); (e) dòng tổng. Sửa **một** dòng trong mục "Việc còn mở": dòng bắt đầu bằng `- Ảnh sản phẩm nền trắng:` thành `- Ảnh sản phẩm nền trắng: đã có phép thử gần đúng bằng JPG (sửa đổi r1, mục "Sửa đổi r1"); chưa có RAW nền trắng thật.` Cũng sửa dòng cuối `GĐ2a đã đóng.` thành `GĐ2a đã đóng; sửa đổi r1 chờ chủ dự án xem 6_white.png (r1.6 PENDING_OWNER).`

- [ ] **Bước 7: Cập nhật `docs/gd2/GD2a.json`** (đọc trước; sửa bằng Edit hoặc ghi lại toàn bộ bằng Write; kiểm hợp lệ `py -3 -c "import json;json.load(open('docs/gd2/GD2a.json',encoding='utf-8'))"`): thêm khóa `r1` với `criteria` (r1_1 đến r1_7; r1_6 là `"PENDING_OWNER"`), `numbers` (EV Rust và numpy của 3 dòng `white`; số test workspace; wasm byte) và `pending_owner` thêm một mục: "Xem 6_white.png trong gói ảnh target/review/e1/pack, xác nhận nền trắng giữ trắng và năm ảnh còn lại không đổi (r1.6)". Giữ nguyên các khóa cũ.

- [ ] **Bước 8: Cập nhật `docs/specs/color-pipeline.md` mục 7.** Dùng Edit: thay dòng bảng

```
| Phơi sáng | Đã cài ở GĐ2a (`docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`, `edp-analyze`): đưa trung vị luma tuyến tính Rec.2020 của cả ảnh về `mid_gray_luma` (0,18), kẹp trong ±4 EV | Chưa có vùng khuôn mặt (chưa có mask trong Rust): dùng cả ảnh; ảnh sản phẩm nền trắng bị kéo xám, xem `docs/gd2/GD2a-results.md` |
```

  bằng

```
| Phơi sáng | Đã cài ở GĐ2a (`docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`, `edp-analyze`): đưa trung vị luma tuyến tính Rec.2020 của cả ảnh về `mid_gray_luma` (0,18) chỉ theo chiều **tăng sáng** (sửa đổi r1, mục 8 của spec: trung vị không hạ sáng; chỉ chống cháy mới hạ), kẹp trong ±4 EV | Chưa có vùng khuôn mặt (chưa có mask trong Rust): dùng cả ảnh; ảnh nền trắng giữ trắng ở phép thử JPG (RAW nền trắng thật chưa thử), xem `docs/gd2/GD2a-results.md` |
```

- [ ] **Bước 9: Kiểm baseline không đổi.** `py -3 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo (kỳ vọng `brd.md` bằng `brd-v0.10.md`, tương tự `srs`, `diagrams`).

- [ ] **Bước 10: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.
