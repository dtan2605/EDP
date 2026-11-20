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

/// Lớp vùng (GĐ2g, spec mục 3.3): `temp` ±100 dịch ±60 mired, trùng trần ±60 mired của cân bằng trắng tự động (GĐ2c). THẨM MỸ (đề xuất).
pub const LAYER_TEMP_MIRED_PER_UNIT: f64 = 0.6;

/// Trọng số = 1 - smoothstep(lo, hi, u): mạnh ở vùng tối.
pub const SHADOWS: Zone = Zone { lo: -5.0, hi: 0.5, range_ev: 1.5 };
/// Trọng số = smoothstep(lo, hi, u): mạnh ở vùng sáng.
pub const HIGHLIGHTS: Zone = Zone { lo: -0.5, hi: 4.0, range_ev: 1.5 };
/// Trọng số = smoothstep(lo, hi, u): chỉ vùng sáng nhất.
pub const WHITES: Zone = Zone { lo: 1.5, hi: 3.5, range_ev: 0.6 };
/// Trọng số = 1 - smoothstep(lo, hi, u): chỉ vùng tối nhất.
pub const BLACKS: Zone = Zone { lo: -7.0, hi: -3.0, range_ev: 1.0 };

// ---- GĐ1b2: tham số THẨM MỸ của các phép màu (spec GĐ1b2 mục 3.3 đến 3.7); đề xuất của trợ lý, chủ dự án chỉnh theo mắt.

/// Cổng chroma của OkLCh: smoothstep(0, COLOR_GATE_C, C) tắt dần các phép dựa trên hue khi gần xám.
pub const COLOR_GATE_C: f64 = 0.02;

/// Vibrance: tác động mạnh ở chroma thấp, giảm dần về 0 giữa VIB_C_LO và VIB_C_HI (chroma Oklab).
pub const VIB_C_LO: f64 = 0.04;
pub const VIB_C_HI: f64 = 0.20;
/// Vibrance: bảo vệ dải hue da, tâm VIB_SKIN_HUE (độ OkLCh), nửa rộng VIB_SKIN_HALF, mức giảm tối đa VIB_SKIN_PROTECT.
/// Chỉnh lần 1 (2026-11-09, theo nhận xét chủ dự án trên DSC_0995.NEF): da trong ảnh đó nằm ở hue khoảng 0 đến 30 độ,
/// ngoài dải 55 ± 25 độ cũ; nay tâm 35 độ, nửa rộng 45 độ (bảo vệ từ -10 đến 80 độ), mức bảo vệ 0,8.
pub const VIB_SKIN_HUE: f64 = 35.0;
pub const VIB_SKIN_HALF: f64 = 45.0;
pub const VIB_SKIN_PROTECT: f64 = 0.8;

/// Saturation: phía dương chỉ nhân chroma thêm SAT_POS_GAIN * s (s = slider/100), nên +100 là x1,5 thay vì x2 (chỉnh lần 1);
/// phía âm vẫn tuyến tính, -100 về xám.
pub const SAT_POS_GAIN: f64 = 0.5;

/// HSL 8 dải: tâm hue (độ OkLCh) của red, orange, yellow, green, aqua, blue, purple, magenta. ĐO bằng lệnh
/// (test `hsl_centers_match_the_oklch_hue_of_the_reference_colors`) từ các màu sRGB (1,0,0), (1,0.5,0), (1,1,0), (0,1,0),
/// (0,1,1), (0,0,1), (0.5,0,1), (1,0,1) qua chuỗi sRGB -> Rec.2020 -> Oklab của engine.
pub const HSL_CENTERS: [f64; 8] = [29.227136, 52.772466, 109.787449, 142.511173, 194.810828, 264.058541, 293.767875, 328.345955];
/// HSL: slider hue ±100 dịch hue tối đa ±HSL_HUE_RANGE độ; slider lum ±100 NHÂN L của Oklab với (1 ± HSL_LUM_GAIN)
/// (chỉnh lần 1: trước đây cộng 0,15 tuyệt đối làm vùng tối của ảnh thiếu sáng rơi về đen hoặc bị nâng phẳng).
pub const HSL_HUE_RANGE: f64 = 30.0;
pub const HSL_LUM_GAIN: f64 = 0.35;

/// Grading: tâm ranh giới ở L = 0,5 dịch -GRADE_BALANCE_RANGE * balance; hai ranh giới lệch ±GRADE_SPREAD; độ rộng mỗi
/// ranh giới tăng tuyến tính với blending từ GRADE_WIDTH_MIN đến GRADE_WIDTH_MAX; bánh sat 100 cộng GRADE_MAX_CHROMA
/// vào (a, b); bánh lum ±100 cộng ±GRADE_LUM_RANGE vào L.
pub const GRADE_BALANCE_RANGE: f64 = 0.25;
pub const GRADE_SPREAD: f64 = 0.20;
pub const GRADE_WIDTH_MIN: f64 = 0.05;
pub const GRADE_WIDTH_MAX: f64 = 0.25;
pub const GRADE_MAX_CHROMA: f64 = 0.06;
pub const GRADE_LUM_RANGE: f64 = 0.10;

// ---- GĐ1b3a: tham số THẨM MỸ của clarity và sharpen (spec GĐ1b3a mục 3.4, 3.5); đề xuất của trợ lý, chủ dự án chỉnh theo mắt.

/// Clarity: σ của Gaussian = CLARITY_SIGMA_FRAC * cạnh dài của ảnh đang render (0,005 là khoảng 30 px ở ảnh 6000 px).
pub const CLARITY_SIGMA_FRAC: f64 = 0.005;
/// Clarity: chi tiết (L - bản mờ) bị cắt ở ±CLARITY_DETAIL_LIMIT để giảm quầng sáng quanh cạnh mạnh.
pub const CLARITY_DETAIL_LIMIT: f64 = 0.25;
/// Clarity: slider ±100 cộng ±CLARITY_GAIN lần chi tiết ở vùng tông giữa.
pub const CLARITY_GAIN: f64 = 1.0;

/// Sharpen: masking 100 đặt ngưỡng chi tiết (|L - bản mờ|) ở SHARPEN_MASK_THRESHOLD_MAX; mặt nạ chuyển từ 0 lên 1
/// trong khoảng rộng SHARPEN_MASK_WIDTH.
pub const SHARPEN_MASK_THRESHOLD_MAX: f64 = 0.03;
pub const SHARPEN_MASK_WIDTH: f64 = 0.02;

// ---- GĐ1b3b: tham số THẨM MỸ của khử nhiễu non-local means (spec GĐ1b3b mục 3.3, 3.6); đề xuất khởi đầu của trợ lý (căn cứ số đo
// σ của L, a, b ở spec mục 3.6), chủ dự án chỉnh theo mắt.

/// Bán kính cửa sổ tìm (cửa sổ 11x11) và bán kính mảnh (mảnh 5x5), tính bằng pixel.
pub const DN_SEARCH_R: usize = 5;
pub const DN_PATCH_R: usize = 2;
/// Thanh luma 100 ứng với h = DN_H_LUMA_MAX (đơn vị L của Oklab); thanh chroma 100 ứng với h = DN_H_CHROMA_MAX.
pub const DN_H_LUMA_MAX: f64 = 0.035;
pub const DN_H_CHROMA_MAX: f64 = 0.08;
