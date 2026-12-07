//! `edp-analyze`: phân tích ảnh để chuẩn hóa phơi sáng (spec GĐ2a, `docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`).
//! GĐ2b thêm ba số liệu cho áp Theme (`clipped_shadows`, `mean_saturation`, `mean_hue_warmth`; spec `docs/superpowers/specs/2026-11-13-edp-gd2b-theme-apply-design.md` mục 3.4).
//! GĐ2c thêm ước lượng cân bằng trắng tự động `estimate_wb` (điểm gần trung tính; spec `docs/superpowers/specs/2026-11-13-edp-gd2c-auto-wb-design.md` mục 3.1 và 3.2).
//! Thuần CPU, một luồng, không `unsafe`. Histogram chỉ dùng số nguyên (chỉ số lấy từ bit của f32, không `log`/`pow`) để kết quả
//! không phụ thuộc nền tảng. Đầu vào là ảnh f32 tuyến tính Rec.2020 sau giải mã (có thể lớn hơn 1,0).
use edp_core::ImageBuf;

mod wb;

mod output;
pub use output::{noise_sigma, oklab_srgb_linear, output_metrics, OutputMetrics};

pub mod subject;
pub use subject::{person_fraction, skin_luma, SkinLuma, SKIN_MASK_THRESHOLD, SKIN_MIN_FRACTION};

/// Hệ số luma của Rec.2020 (ITU-R BT.2020: Kr 0,2627, Kb 0,0593, Kg 0,6780). Luma ở đây là TUYẾN TÍNH.
const LUMA: [f32; 3] = [0.2627, 0.6780, 0.0593];
/// Chỉ số ô = bit(f32) >> 17: 8 bit mũ và 6 bit đầu của phần định trị, tức 64 ô mỗi lũy thừa 2. Số hữu hạn lớn nhất cho chỉ số 16319.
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
/// `estimate_wb` (spec GĐ2c mục 3.1 và 3.2; mọi ngưỡng là đề xuất khởi điểm, chỉnh theo số đo ở mục 3.6).
/// Điểm gần trung tính: `max(R,G,B) ≤ WB_MAX_VALUE` (không cháy), luma tuyến tính `≥ WB_MIN_LUMA` (không quá tối), chroma Oklab `≤ WB_MAX_CHROMA`.
const WB_MAX_VALUE: f32 = 0.9;
const WB_MIN_LUMA: f32 = 0.05;
const WB_MAX_CHROMA: f64 = 0.02;
/// Cần ít nhất `WB_MIN_COUNT` điểm và `WB_MIN_FRACTION` số mẫu.
const WB_MIN_COUNT: u64 = 500;
const WB_MIN_FRACTION: f64 = 0.02;
/// Vùng chết: giữ `as_shot` nếu `|cast_mired| < WB_DEAD_MIRED` và `|tint| < WB_DEAD_TINT`. Mức trần: kẹp `cast_mired` vào ±`WB_CAP_MIRED` và `tint` vào ±`WB_CAP_TINT`.
const WB_DEAD_MIRED: f64 = 10.0;
const WB_DEAD_TINT: f64 = 5.0;
const WB_CAP_MIRED: f64 = 60.0;
const WB_CAP_TINT: f64 = 40.0;

/// Tham số chuẩn hóa. Mặc định do chủ dự án chốt bằng mắt: GĐ2a (2026-11-12) `max_abs_ev` 4,0 và `clip_limit` 0,05; GĐ2f (2026-11-14) đổi thành 2,0 và 0,15 sau khi xem biến thể E
/// trên ảnh tương phản cao và ngược sáng (spec GĐ2f mục 3.1).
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
        Self { mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.15 }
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
    /// Tỷ lệ pixel có `max(R,G,B) × 2^exposure_ev` dưới 2^-10 (toàn ảnh).
    pub clipped_shadows: f64,
    /// Trung bình chroma Oklab √(a² + b²) (mẫu mỗi 4 pixel theo cả hai chiều).
    pub mean_saturation: f64,
    /// Tỷ lệ chroma (có trọng số) ở nửa mặt phẳng hue ấm quanh 60° (0 đến 1; ảnh gần như không có màu, trung bình chroma dưới 1e-3, thì 0,5).
    pub mean_hue_warmth: f64,
    /// Ước lượng cân bằng trắng tự động tại `exposure_ev` (GĐ2c).
    pub wb: WbEstimate,
    /// Tỷ lệ diện tích ảnh là da (0 đến 1), do `edp-mask` tính và nơi gọi điền (GĐ2d); `analyze` luôn để `None`.
    pub skin_fraction: Option<f64>,
}

/// Vì sao `estimate_wb` áp hay không áp cân bằng trắng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WbReason {
    Applied,
    /// Ít hơn 500 điểm gần trung tính hoặc ít hơn 2% số mẫu.
    TooFewNeutrals,
    /// Độ lệch nhỏ (|cast_mired| < 10 và |tint| < 5): giữ `as_shot`.
    WithinDeadZone,
    /// Bộ giải không hội tụ hoặc nghiệm ngoài dải của mô hình.
    SolveFailed,
}

/// Kết quả ước lượng cân bằng trắng (spec GĐ2c mục 3.2). `kelvin` và `tint` là giá trị sẽ ghi vào Recipe (6500 và 0 khi không áp);
/// `raw_kelvin`, `raw_tint`, `cast_mired` là nghiệm chưa kẹp (6500, 0 và 0 khi không có nghiệm, tức `TooFewNeutrals` hoặc `SolveFailed`).
/// `cast_mired = 1e6/kelvin − 1e6/6500`: dương là nguồn ấm hơn 6500 K (ảnh ám cam, vàng), âm là ám xanh; tint dương là ngả xanh lá.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WbEstimate {
    pub applied: bool,
    pub clamped: bool,
    pub reason: WbReason,
    pub kelvin: f64,
    pub tint: f64,
    pub raw_kelvin: f64,
    pub raw_tint: f64,
    pub cast_mired: f64,
    pub neutral_count: u64,
    pub neutral_fraction: f64,
}

/// Ba số liệu ảnh mới của GĐ2b tại một EV tùy ý (cùng định nghĩa như các trường của `Analysis`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageMetrics {
    pub clipped_shadows: f64,
    pub mean_saturation: f64,
    pub mean_hue_warmth: f64,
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

/// Ước lượng cân bằng trắng của ảnh sau khi nhân `2^ev` (spec GĐ2c mục 3.1 và 3.2): chọn điểm gần trung tính trong các pixel lấy mẫu
/// (`x % 4 == 0 && y % 4 == 0`), lấy màu trung bình của chúng rồi giải (kelvin, tint) đưa màu đó về trung tính; quyết định thận trọng bằng vùng chết và mức trần.
pub fn estimate_wb(img: &ImageBuf, ev: f64) -> Result<WbEstimate, AnalyzeError> {
    if img.data.is_empty() {
        return Err(AnalyzeError::EmptyImage);
    }
    let g32 = ev.exp2() as f32;
    let w = img.width as usize;
    let (mut sampled, mut count, mut sum) = (0u64, 0u64, [0f64; 3]);
    for (i, px) in img.data.chunks_exact(3).enumerate() {
        let (y, m) = pixel(px)?;
        if (i % w) % SAMPLE_STEP == 0 && (i / w) % SAMPLE_STEP == 0 {
            sampled += 1;
            if m * g32 <= WB_MAX_VALUE && y * g32 >= WB_MIN_LUMA {
                let c = |k: usize| ((px[k] * g32) as f64).clamp(0.0, 1.0);
                let (r, g, b) = (c(0), c(1), c(2));
                let (_, oa, ob) = oklab(r, g, b);
                if oa.hypot(ob) <= WB_MAX_CHROMA {
                    count += 1;
                    sum[0] += r;
                    sum[1] += g;
                    sum[2] += b;
                }
            }
        }
    }
    let fraction = count as f64 / sampled as f64;
    let base = WbEstimate {
        applied: false,
        clamped: false,
        reason: WbReason::TooFewNeutrals,
        kelvin: wb::WB_REFERENCE_KELVIN,
        tint: 0.0,
        raw_kelvin: wb::WB_REFERENCE_KELVIN,
        raw_tint: 0.0,
        cast_mired: 0.0,
        neutral_count: count,
        neutral_fraction: fraction,
    };
    if count < WB_MIN_COUNT || fraction < WB_MIN_FRACTION {
        return Ok(base);
    }
    let mean = [sum[0] / count as f64, sum[1] / count as f64, sum[2] / count as f64];
    let Some((raw_kelvin, raw_tint)) = wb::solve_neutral(mean) else {
        return Ok(WbEstimate { reason: WbReason::SolveFailed, ..base });
    };
    let cast_mired = 1e6 / raw_kelvin - 1e6 / wb::WB_REFERENCE_KELVIN;
    let solved = WbEstimate { raw_kelvin, raw_tint, cast_mired, ..base };
    if cast_mired.abs() < WB_DEAD_MIRED && raw_tint.abs() < WB_DEAD_TINT {
        return Ok(WbEstimate { reason: WbReason::WithinDeadZone, ..solved });
    }
    let cast_capped = cast_mired.clamp(-WB_CAP_MIRED, WB_CAP_MIRED);
    let tint_capped = raw_tint.clamp(-WB_CAP_TINT, WB_CAP_TINT);
    Ok(WbEstimate {
        applied: true,
        clamped: cast_capped != cast_mired || tint_capped != raw_tint,
        reason: WbReason::Applied,
        kelvin: 1e6 / (1e6 / wb::WB_REFERENCE_KELVIN + cast_capped),
        tint: tint_capped,
        ..solved
    })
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
    let extra = image_metrics(img, exposure_ev)?;
    let wb = estimate_wb(img, exposure_ev)?;
    Ok(Analysis {
        exposure_ev,
        ev_to_mid_gray,
        ev_highlight_cap,
        limited_by,
        mean_luma: sum_y / n as f64 * g,
        luma_p05: bin_mid(quantile_bin(&hist_y, n, 0.05)) * g,
        luma_p95: bin_mid(quantile_bin(&hist_y, n, 0.95)) * g,
        clipped_highlights: clipped as f64 / n as f64,
        clipped_shadows: extra.clipped_shadows,
        mean_saturation: extra.mean_saturation,
        mean_hue_warmth: extra.mean_hue_warmth,
        wb,
        skin_fraction: None,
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
        // hai số liệu lấy mẫu mỗi 4 pixel phụ thuộc vị trí pixel nên không bất biến khi lật hoặc xoay (clipped_shadows thì bất biến, vẫn được so)
        x.mean_saturation = 0.0;
        y.mean_saturation = 0.0;
        x.mean_hue_warmth = 0.0;
        y.mean_hue_warmth = 0.0;
        // ước lượng cân bằng trắng cũng lấy mẫu mỗi 4 pixel nên không bất biến khi lật hoặc xoay
        x.wb = y.wb;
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
        assert_eq!(NormalizeParams::default(), NormalizeParams { mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.15 });
    }
}
