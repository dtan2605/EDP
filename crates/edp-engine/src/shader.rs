//! Dựng mã WGSL cho một chuỗi phép. Mỗi phép là một đoạn trong một entry point duy nhất, giá trị giữ ở f32 trong
//! thanh ghi giữa các phép (không cắt giữa các giai đoạn, color-pipeline.md mục 1.3). Hằng số ma trận lấy từ
//! `reference::color` (cùng một nguồn số liệu) và in ra với độ chính xác f32; tham số thẩm mỹ lấy từ `params`.
use crate::params::*;
use crate::reference::color::*;
use edp_core::OutputSpace;
use crate::reference::gamut::{GAMUT_ALPHA, GAMUT_BISECT_STEPS, GAMUT_C_EPS, GAMUT_EPS_IN, GAMUT_SCAN_STEPS, LMSP_FROM_LAB_O, LMS_FROM_SRGB_O, SRGB_FROM_LMS_O};

/// Chữ ký các phép có mặt; dùng làm khóa cache pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OpSig {
    pub wb: bool,
    pub exposure: bool,
    pub zones: bool,
    pub contrast: bool,
    pub curve: bool,
    pub lut: bool,
    pub sat: bool,
    pub vib: bool,
    pub hsl: bool,
    pub grade: bool,
    /// Phép có hàng xóm (GĐ1b3a): clarity và sharpen. Khi có một trong hai, pipeline chia lượt (`Stage`).
    pub clarity: bool,
    pub sharpen: bool,
    /// Khử nhiễu (GĐ1b3b): thêm lượt `Den` và lượt non-local means trước các lượt còn lại; các lượt đó đọc `Lab` đã khử nhiễu.
    pub denoise: bool,
    /// Lớp vùng (GĐ2g): có thêm mặt nạ (texture mảng) và vòng lặp lớp ngay sau cân bằng trắng và phơi sáng. Không có thì shader giữ nguyên văn bản các phần khác.
    pub layers: bool,
    /// Đích màu của đầu ra (spec GĐ1d1b). `Srgb` sinh đúng văn bản shader của các giai đoạn trước.
    pub output: OutputSpace,
}

/// Lượt của pipeline. `Whole` là lượt hợp nhất duy nhất khi không có phép lân cận (giống hệt các giai đoạn trước).
/// Có phép lân cận thì: (chỉ khi khử nhiễu) `Den` -> non-local means -> `Pre` (chỉ khi clarity) -> làm mờ -> `Mid` -> (chỉ khi sharpen)
/// làm mờ -> `Post`. Khi có khử nhiễu, các lượt `Whole`, `Pre`, `Mid` đọc `Lab` đã khử nhiễu (đổi lại RGB) thay vì ảnh nguồn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stage {
    Whole,
    Den,
    Pre,
    Mid,
    Post,
}

impl OpSig {
    /// Chữ ký không có phép nào (chỉ biến đổi đầu ra).
    pub fn none() -> OpSig {
        OpSig { wb: false, exposure: false, zones: false, contrast: false, curve: false, lut: false, sat: false, vib: false, hsl: false, grade: false, clarity: false, sharpen: false, denoise: false, layers: false, output: OutputSpace::Srgb }
    }
}

/// Lượt có chạy cân bằng trắng và phơi sáng (nơi lớp vùng áp) nên cần mặt nạ ở binding 9: `Den`; `Whole`, `Pre` khi không khử nhiễu; `Mid` khi không khử nhiễu và không clarity.
pub fn stage_uses_layers(sig: OpSig, stage: Stage) -> bool {
    sig.layers
        && match stage {
            Stage::Den => true,
            Stage::Whole | Stage::Pre => !sig.denoise,
            Stage::Mid => !sig.denoise && !sig.clarity,
            Stage::Post => false,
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

/// Khối WGSL gamut mapping cho đích sRGB (nguyên văn của các giai đoạn trước).
const GAMUT_WGSL_SRGB: &str = r#"// ---- Gamut mapping (spec GĐ1b2 mục 3.8): Björn Ottosson, "sRGB gamut clipping", adaptive L0 (xem reference/gamut.rs, giấy phép MIT
// cho công thức L0). Khác tác giả: hướng (a, b) luôn là vector đơn vị; từ GĐ1b3b giao điểm với biên gam tìm bằng quét rồi chia đôi
// (như tham chiếu CPU) thay cho đa thức cusp và bước Halley đơn, vốn cho t > 1 (sai) gần cusp xanh dương.
fn g_to_lab(rgb: vec3<f32>) -> vec3<f32> {
    let lms = mulm(G_LMS_FROM_SRGB_R0, G_LMS_FROM_SRGB_R1, G_LMS_FROM_SRGB_R2, rgb);
    let lp = vec3<f32>(cbrt_s(lms.x), cbrt_s(lms.y), cbrt_s(lms.z));
    return mulm(M_LAB_FROM_LMSP_R0, M_LAB_FROM_LMSP_R1, M_LAB_FROM_LMSP_R2, lp);
}

fn g_from_lab(lab: vec3<f32>) -> vec3<f32> {
    let lp = mulm(G_LMSP_FROM_LAB_R0, G_LMSP_FROM_LAB_R1, G_LMSP_FROM_LAB_R2, lab);
    return mulm(G_SRGB_FROM_LMS_R0, G_SRGB_FROM_LMS_R1, G_SRGB_FROM_LMS_R2, lp * lp * lp);
}

// Điểm t của đường chiếu L = L0 (1 - t) + t L1, C = t C1 (hướng đơn vị (a, b)) có nằm trong gam sRGB không.
fn g_ray_inside(a: f32, b: f32, l1: f32, c1: f32, l0: f32, t: f32) -> bool {
    let o = g_from_lab(vec3<f32>(l0 * (1.0 - t) + t * l1, t * c1 * a, t * c1 * b));
    return all(o >= vec3<f32>(0.0)) && all(o <= vec3<f32>(1.0));
}

// Giao điểm đầu tiên (từ phía trục xám) của đường chiếu với biên gam: quét GAMUT_SCAN_STEPS bước đều tìm t đầu tiên ra ngoài, rồi
// chia đôi GAMUT_BISECT_STEPS lần; trả về cận phía trong gam. Cùng định nghĩa với `clip_bisect` của bản tham chiếu CPU.
fn g_intersection(a: f32, b: f32, l1: f32, c1: f32, l0: f32) -> f32 {
    var lo = 0.0;
    var hi = 1.0;
    for (var i = 1; i <= GAMUT_SCAN_STEPS; i = i + 1) {
        let t = f32(i) / f32(GAMUT_SCAN_STEPS);
        if (!g_ray_inside(a, b, l1, c1, l0, t)) {
            hi = t;
            lo = f32(i - 1) / f32(GAMUT_SCAN_STEPS);
            break;
        }
    }
    for (var k = 0; k < GAMUT_BISECT_STEPS; k = k + 1) {
        let mid = 0.5 * (lo + hi);
        if (g_ray_inside(a, b, l1, c1, l0, mid)) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    return lo;
}

// Đưa pixel linear Rec.2020 về trong gam sRGB; pixel trong gam (kể cả sai số GAMUT_EPS_IN) trả về nguyên giá trị.
fn gamut_map(rgb: vec3<f32>) -> vec3<f32> {
    let s = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    if (all(s >= vec3<f32>(-GAMUT_EPS_IN)) && all(s <= vec3<f32>(1.0 + GAMUT_EPS_IN))) {
        return rgb;
    }
    let lab = g_to_lab(s);
    let c_raw = sqrt(lab.y * lab.y + lab.z * lab.z);
    var a_ = 1.0;
    var b_ = 0.0;
    if (c_raw > 1.0e-30) {
        a_ = lab.y / c_raw;
        b_ = lab.z / c_raw;
    }
    let c1 = max(c_raw, GAMUT_C_EPS);
    let l1 = lab.x;
    let ld = l1 - 0.5;
    let e1 = 0.5 + abs(ld) + GAMUT_ALPHA * c1;
    let sg = select(select(0.0, -1.0, ld < 0.0), 1.0, ld > 0.0);
    let l0 = 0.5 * (1.0 + sg * (e1 - sqrt(max(e1 * e1 - 2.0 * abs(ld), 0.0))));
    let t = g_intersection(a_, b_, l1, c1, l0);
    let lc = l0 * (1.0 - t) + t * l1;
    let cc = t * c1;
    let o = g_from_lab(vec3<f32>(lc, cc * a_, cc * b_));
    return mulm(M_SRGB_2020_R0, M_SRGB_2020_R1, M_SRGB_2020_R2, o);
}
"#;

/// Khối gamut mapping của shader theo đích. Có LUT thì luôn gam sRGB (LUT làm việc trong miền sRGB mã hóa [0, 1]); đích sRGB dùng nguyên khối cũ;
/// đích khác (không LUT) dùng cùng thuật toán với ma trận và vị từ gam của đích (`G_DEST_FROM_LMS` = Rec.2020 -> đích sau LMS -> sRGB).
fn gamut_wgsl(sig: OpSig) -> String {
    if sig.lut || sig.output == OutputSpace::Srgb {
        return GAMUT_WGSL_SRGB.to_string();
    }
    let mut g = GAMUT_WGSL_SRGB.to_string();
    for (from, to) in [
        ("    return mulm(G_SRGB_FROM_LMS_R0, G_SRGB_FROM_LMS_R1, G_SRGB_FROM_LMS_R2, lp * lp * lp);", "    return mulm(G_DEST_FROM_LMS_R0, G_DEST_FROM_LMS_R1, G_DEST_FROM_LMS_R2, lp * lp * lp);"),
        ("    let s = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);\n    if (all(s >=", "    let s = mulm(M_2020_DEST_R0, M_2020_DEST_R1, M_2020_DEST_R2, rgb);\n    if (all(s >="),
        ("    let lab = g_to_lab(s);", "    let lab = g_to_lab(mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb));"),
        ("    return mulm(M_SRGB_2020_R0, M_SRGB_2020_R1, M_SRGB_2020_R2, o);", "    return mulm(M_DEST_2020_R0, M_DEST_2020_R1, M_DEST_2020_R2, o);"),
    ] {
        assert_eq!(g.matches(from).count(), 1, "khối gamut WGSL đã đổi: {from}");
        g = g.replace(from, to);
    }
    g
}

/// Hàm mã hóa của đích (tuyến tính -> mã hóa, đối xứng cho giá trị âm); `Srgb` không dùng (đã có `srgb_encode`).
fn dest_encode_wgsl(o: OutputSpace) -> String {
    match o {
        OutputSpace::Srgb | OutputSpace::DisplayP3 => "fn dest_encode(v: f32) -> f32 {\n    return srgb_encode(v);\n}\n".to_string(),
        OutputSpace::AdobeRgb => format!("fn dest_encode(v: f32) -> f32 {{\n    let a = abs(v);\n    let s = select(1.0, -1.0, v < 0.0);\n    return s * pow(a, {});\n}}\n", f(1.0 / ADOBE_GAMMA)),
        OutputSpace::ProPhoto => format!("fn dest_encode(v: f32) -> f32 {{\n    let a = abs(v);\n    let s = select(1.0, -1.0, v < 0.0);\n    return s * pow(a, {});\n}}\n", f(1.0 / PROPHOTO_GAMMA)),
        OutputSpace::Rec2020 => format!(
            "fn dest_encode(v: f32) -> f32 {{\n    let a = abs(v);\n    let s = select(1.0, -1.0, v < 0.0);\n    if (a < {}) {{\n        return 4.5 * v;\n    }}\n    return s * ({} * pow(a, 0.45) - {});\n}}\n",
            f(REC709_BETA),
            f(REC709_ALPHA),
            f(REC709_ALPHA - 1.0)
        ),
    }
}

/// Lượt hợp nhất (không có clarity và sharpen).
pub fn build(sig: OpSig) -> String {
    build_stage(sig, Stage::Whole)
}

/// Dựng WGSL cho một lượt.
pub fn build_stage(sig: OpSig, stage: Stage) -> String {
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
    s.push_str(&rows("G_LMS_FROM_SRGB", &LMS_FROM_SRGB_O));
    s.push_str(&rows("G_LMSP_FROM_LAB", &LMSP_FROM_LAB_O));
    s.push_str(&rows("G_SRGB_FROM_LMS", &SRGB_FROM_LMS_O));
    s.push_str(&format!("const GAMUT_EPS_IN: f32 = {};\nconst GAMUT_C_EPS: f32 = {};\nconst GAMUT_ALPHA: f32 = {};\n", f(GAMUT_EPS_IN), f(GAMUT_C_EPS), f(GAMUT_ALPHA)));
    s.push_str(&format!("const GAMUT_SCAN_STEPS: i32 = {GAMUT_SCAN_STEPS};\nconst GAMUT_BISECT_STEPS: i32 = {GAMUT_BISECT_STEPS};\n"));
    if sig.output != OutputSpace::Srgb {
        let m_2020_dest = rec2020_to_dest(sig.output);
        s.push_str(&rows("M_2020_DEST", &m_2020_dest));
        s.push_str(&rows("M_DEST_2020", &dest_to_rec2020(sig.output)));
        // Rec.2020 -> đích, sau đó LMS (không căn) -> linear sRGB -> Rec.2020 -> đích: ma trận từ LMS thẳng sang RGB của đích
        s.push_str(&rows("G_DEST_FROM_LMS", &mat_mul(&m_2020_dest, &mat_mul(&m_srgb_2020, &SRGB_FROM_LMS_O))));
        s.push_str(&dest_encode_wgsl(sig.output));
    }
    s.push_str(&format!(
        "const COLOR_GATE_C: f32 = {};\nconst VIB_C_LO: f32 = {};\nconst VIB_C_HI: f32 = {};\nconst VIB_SKIN_HUE: f32 = {};\nconst VIB_SKIN_HALF: f32 = {};\nconst VIB_SKIN_PROTECT: f32 = {};\n",
        f(COLOR_GATE_C), f(VIB_C_LO), f(VIB_C_HI), f(VIB_SKIN_HUE), f(VIB_SKIN_HALF), f(VIB_SKIN_PROTECT)
    ));
    s.push_str(&format!("const HSL_HUE_RANGE: f32 = {};\nconst HSL_LUM_GAIN: f32 = {};\nconst SAT_POS_GAIN: f32 = {};\n", f(HSL_HUE_RANGE), f(HSL_LUM_GAIN), f(SAT_POS_GAIN)));
    s.push_str(&format!(
        "const GRADE_BALANCE_RANGE: f32 = {};\nconst GRADE_SPREAD: f32 = {};\nconst GRADE_WIDTH_MIN: f32 = {};\nconst GRADE_WIDTH_MAX: f32 = {};\nconst GRADE_MAX_CHROMA: f32 = {};\nconst GRADE_LUM_RANGE: f32 = {};\n",
        f(GRADE_BALANCE_RANGE), f(GRADE_SPREAD), f(GRADE_WIDTH_MIN), f(GRADE_WIDTH_MAX), f(GRADE_MAX_CHROMA), f(GRADE_LUM_RANGE)
    ));
    let hc = HSL_CENTERS;
    s.push_str(&format!(
        "const HSL_CENTERS: array<f32, 8> = array<f32, 8>({}, {}, {}, {}, {}, {}, {}, {});\n",
        f(hc[0]), f(hc[1]), f(hc[2]), f(hc[3]), f(hc[4]), f(hc[5]), f(hc[6]), f(hc[7])
    ));
    s.push_str(&format!(
        "const CLARITY_DETAIL_LIMIT: f32 = {};\nconst CLARITY_GAIN: f32 = {};\nconst SHARPEN_MASK_THRESHOLD_MAX: f32 = {};\nconst SHARPEN_MASK_WIDTH: f32 = {};\n",
        f(CLARITY_DETAIL_LIMIT), f(CLARITY_GAIN), f(SHARPEN_MASK_THRESHOLD_MAX), f(SHARPEN_MASK_WIDTH)
    ));
    s.push_str(&format!("const Y_ROW: vec3<f32> = vec3<f32>({}, {}, {});\n", f(y_row[0]), f(y_row[1]), f(y_row[2])));
    s.push_str(&format!("const FX_LIGHT_GAIN: f32 = {};\nconst FX_RELIGHT_GAIN: f32 = {};\nconst GRAIN_CELL_OFFSET: f32 = {};\nconst FX_FOLLOW_LO: f32 = {};\nconst FX_FOLLOW_HI: f32 = {};\n", f(edp_core::effects::LIGHT_GAIN), f(edp_core::effects::RELIGHT_GAIN), f(crate::reference::effects::GRAIN_CELL_OFFSET), f(edp_core::effects::FOLLOW_LO), f(edp_core::effects::FOLLOW_HI)));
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
    color: vec4<f32>,    // x: saturation, y: vibrance (slider / 100), z: blending (0..1), w: balance (-1..1)
    hsl: array<vec4<f32>, 8>,   // 8 dải theo thứ tự hue tăng dần: x hue, y sat, z lum (slider / 100)
    grade: array<vec4<f32>, 3>, // shadows, midtones, highlights: x hue (radian), y sat (0..1), z lum (-1..1)
    rect: vec4<u32>,     // vùng tính mở rộng (halo) x, y, w, h trong ảnh nguồn; các lượt trung gian chạy trên vùng này
    detail: vec4<f32>,   // x: clarity (slider / 100), y: amount sharpen (slider / 100), z: masking sharpen (0..1)
    rect0: vec4<u32>,    // vùng vào của lượt khử nhiễu (rect mở rộng thêm halo khử nhiễu) x, y, w, h trong ảnh nguồn
    imgsize: vec4<f32>,  // x, y: kích thước ảnh nguồn (chuẩn hóa tọa độ mặt nạ lớp vùng)
    layer_n: vec4<u32>,  // x: số lớp vùng đang bật
    layer_par: array<vec4<f32>, 16>, // theo lớp: x opacity (0..1), y EV, z đảo mặt nạ (0 hoặc 1), w có ma trận nhiệt độ (0 hoặc 1)
    layer_temp: array<vec4<f32>, 48>, // theo lớp: ba hàng ma trận nhiệt độ (3 vec4 mỗi lớp)
    layer_color: array<vec4<f32>, 16>, // theo lớp (GĐ1d6c3c): x saturation, y vibrance (slider / 100), z có HSL (0 hoặc 1), w có phép màu (0 hoặc 1)
    layer_hsl: array<vec4<f32>, 128>,  // theo lớp 8 dải theo thứ tự hue tăng dần (lớp i dùng phần tử 8i đến 8i + 7): x hue, y sat, z lum (slider / 100)
    fx_n: vec4<u32>,                  // x: số hiệu ứng đang bật (GĐ1d10a)
    fx_par: array<vec4<f32>, 12>,     // theo hiệu ứng: x loại (0 add, 1 screen, 2 normal, 3 multiply, 4 relight, 5 grain), y a (opacity·intensity; grain: 0,3·amount·opacity), z N của hạt, w chỉ số mặt nạ
    fx_color: array<vec4<f32>, 12>,   // theo hiệu ứng: rgb màu sơn tuyến tính Rec.2020; w cổng follow (0 nếu tắt, GĐ1d12)
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba16float, write>;
@group(0) @binding(2) var<uniform> P: Params;
@group(0) @binding(3) var<storage, read> curve_tab: array<f32>;
@group(0) @binding(4) var<storage, read> lut_tab: array<f32>;
@group(0) @binding(5) var out_a: texture_storage_2d<rgba32float, write>;
@group(0) @binding(6) var out_l: texture_storage_2d<r32float, write>;
@group(0) @binding(7) var in_a: texture_2d<f32>;
@group(0) @binding(8) var in_b: texture_2d<f32>;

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

// ---- Phép màu trong OkLCh (spec GĐ1b2 mục 3.3 đến 3.7). Bản dịch từng công thức của reference/coloradj.rs.
const PI_F: f32 = 3.14159265358979;

fn hue_deg_of(a: f32, b: f32) -> f32 {
    // atan2(0, 0) không xác định trong WGSL (D3D12 cho giá trị không hợp lệ, Vulkan cho 0); giá trị đó lan ra qua các kết quả trung gian f32 và phép làm mờ
    if (a == 0.0 && b == 0.0) {
        return 0.0;
    }
    var h = atan2(b, a) * 57.29577951308232;
    if (h < 0.0) {
        h = h + 360.0;
    }
    return h;
}

fn hue_diff(a: f32, b: f32) -> f32 {
    return ((a - b + 540.0) % 360.0) - 180.0;
}

fn vib_gain(c: f32, h: f32, v: f32) -> f32 {
    let w_c = 1.0 - smoothstep(VIB_C_LO, VIB_C_HI, c);
    let d = hue_diff(h, VIB_SKIN_HUE);
    var bump = 0.0;
    if (abs(d) < VIB_SKIN_HALF) {
        bump = 0.5 * (1.0 + cos(PI_F * d / VIB_SKIN_HALF));
    }
    return 1.0 + v * w_c * (1.0 - VIB_SKIN_PROTECT * bump);
}

fn apply_hsl(lab: vec3<f32>) -> vec3<f32> {
    let c = sqrt(lab.y * lab.y + lab.z * lab.z);
    let h = hue_deg_of(lab.y, lab.z);
    var hs = HSL_CENTERS;
    var hh = h;
    if (hh < hs[0]) {
        hh = hh + 360.0;
    }
    var i = 7u;
    for (var k = 0u; k < 7u; k = k + 1u) {
        if (hh >= hs[k] && hh < hs[k + 1u]) {
            i = k;
            break;
        }
    }
    var lo = hs[7];
    var hi = hs[0] + 360.0;
    if (i < 7u) {
        lo = hs[i];
        hi = hs[i + 1u];
    }
    let t = (hh - lo) / (hi - lo);
    let wi = 0.5 * (1.0 + cos(PI_F * t));
    let j = (i + 1u) % 8u;
    let d = P.hsl[i].xyz * wi + P.hsl[j].xyz * (1.0 - wi);
    let g = smoothstep(0.0, COLOR_GATE_C, c);
    let h2 = (h + g * d.x * HSL_HUE_RANGE) * 0.017453292519943295;
    let c2 = c * (1.0 + d.y);
    let l2 = lab.x * (1.0 + g * d.z * HSL_LUM_GAIN);
    return vec3<f32>(l2, c2 * cos(h2), c2 * sin(h2));
}

fn apply_grade(lab: vec3<f32>) -> vec3<f32> {
    let cen = 0.5 - GRADE_BALANCE_RANGE * P.color.w;
    let width = GRADE_WIDTH_MIN + (GRADE_WIDTH_MAX - GRADE_WIDTH_MIN) * P.color.z;
    let cs = cen - GRADE_SPREAD;
    let ch = cen + GRADE_SPREAD;
    let ws = 1.0 - smoothstep(cs - width, cs + width, lab.x);
    let wh = smoothstep(ch - width, ch + width, lab.x);
    let wm = clamp(1.0 - ws - wh, 0.0, 1.0);
    var l = lab.x;
    var a = lab.y;
    var b = lab.z;
    for (var k = 0u; k < 3u; k = k + 1u) {
        var w = ws;
        if (k == 1u) {
            w = wm;
        } else if (k == 2u) {
            w = wh;
        }
        let wheel = P.grade[k];
        a = a + GRADE_MAX_CHROMA * wheel.y * w * cos(wheel.x);
        b = b + GRADE_MAX_CHROMA * wheel.y * w * sin(wheel.x);
        l = l + GRADE_LUM_RANGE * wheel.z * w;
    }
    return vec3<f32>(l, a, b);
}

"#,
    );
    s.push_str(&gamut_wgsl(sig));
    if stage_uses_layers(sig, stage) {
        s.push_str(LAYER_WGSL);
    }
    // phép lân cận (GĐ1b3a): trọng số vùng tông giữa, clarity, mặt nạ và sharpen, theo từng giá trị L
    s.push_str(
        r#"
fn clarity_w(l: f32) -> f32 {
    return clamp(4.0 * l * (1.0 - l), 0.0, 1.0);
}

fn apply_clarity_l(l: f32, b: f32) -> f32 {
    let d = clamp(l - b, -CLARITY_DETAIL_LIMIT, CLARITY_DETAIL_LIMIT);
    return l + P.detail.x * CLARITY_GAIN * clarity_w(l) * d;
}

fn sharpen_mask(ad: f32) -> f32 {
    let m = P.detail.z;
    if (m <= 0.0) {
        return 1.0;
    }
    let lo = SHARPEN_MASK_THRESHOLD_MAX * m;
    return smoothstep(lo, lo + SHARPEN_MASK_WIDTH, ad);
}

fn apply_sharpen_l(l: f32, b: f32) -> f32 {
    let d = l - b;
    return l + P.detail.y * d * sharpen_mask(abs(d));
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
    s.push_str("\n@compute @workgroup_size(8, 8, 1)\nfn main(@builtin(global_invocation_id) gid: vec3<u32>) {\n");
    let gi = "    let gi = vec2<i32>(i32(gid.x), i32(gid.y));\n";
    match stage {
        Stage::Whole => {
            s.push_str("    if (gid.x >= P.region.z || gid.y >= P.region.w) {\n        return;\n    }\n");
            s.push_str(gi);
            push_src_load(&mut s, sig, "P.region");
            push_pre_ops(&mut s, sig);
            push_mid_ops(&mut s, sig);
            push_output_store(&mut s, sig);
        }
        Stage::Den => {
            s.push_str("    if (gid.x >= P.rect0.z || gid.y >= P.rect0.w) {\n        return;\n    }\n");
            s.push_str(gi);
            s.push_str("    let px = vec2<i32>(i32(P.rect0.x + gid.x), i32(P.rect0.y + gid.y));\n    var rgb = textureLoad(src, px, 0).rgb;\n");
            push_base_ops(&mut s, sig);
            s.push_str("    textureStore(out_a, gi, vec4<f32>(to_oklab(rgb), 1.0));\n");
        }
        Stage::Pre => {
            s.push_str("    if (gid.x >= P.rect.z || gid.y >= P.rect.w) {\n        return;\n    }\n");
            s.push_str(gi);
            push_src_load(&mut s, sig, "P.rect");
            push_pre_ops(&mut s, sig);
            s.push_str("    textureStore(out_a, gi, vec4<f32>(rgb, 1.0));\n    textureStore(out_l, gi, vec4<f32>(to_oklab(rgb).x, 0.0, 0.0, 0.0));\n");
        }
        Stage::Mid => {
            let inter = sig.sharpen;
            if inter {
                s.push_str("    if (gid.x >= P.rect.z || gid.y >= P.rect.w) {\n        return;\n    }\n");
            } else {
                s.push_str("    if (gid.x >= P.region.z || gid.y >= P.region.w) {\n        return;\n    }\n");
            }
            s.push_str(gi);
            if sig.clarity {
                if inter {
                    s.push_str("    let q = gi;\n");
                } else {
                    s.push_str("    let q = vec2<i32>(i32(gid.x + P.region.x - P.rect.x), i32(gid.y + P.region.y - P.rect.y));\n");
                }
                s.push_str("    var rgb = textureLoad(in_a, q, 0).rgb;\n    let bl = textureLoad(in_b, q, 0).r;\n");
                s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = apply_clarity_l(lab.x, bl);\n        rgb = from_oklab(lab);\n    }\n");
            } else {
                push_src_load(&mut s, sig, "P.rect");
                push_pre_ops(&mut s, sig);
            }
            push_mid_ops(&mut s, sig);
            if inter {
                s.push_str("    textureStore(out_a, gi, vec4<f32>(rgb, 1.0));\n    textureStore(out_l, gi, vec4<f32>(to_oklab(rgb).x, 0.0, 0.0, 0.0));\n");
            } else {
                push_output_store(&mut s, sig);
            }
        }
        Stage::Post => {
            s.push_str("    if (gid.x >= P.region.z || gid.y >= P.region.w) {\n        return;\n    }\n");
            s.push_str(gi);
            s.push_str("    let q = vec2<i32>(i32(gid.x + P.region.x - P.rect.x), i32(gid.y + P.region.y - P.rect.y));\n");
            s.push_str("    var rgb = textureLoad(in_a, q, 0).rgb;\n    let bl = textureLoad(in_b, q, 0).r;\n");
            s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = apply_sharpen_l(lab.x, bl);\n        rgb = from_oklab(lab);\n    }\n");
            push_output_store(&mut s, sig);
        }
    }
    s.push_str("}\n");
    s
}

/// Đọc pixel nguồn của lượt `Whole`, `Pre`, `Mid`: không khử nhiễu thì từ ảnh nguồn tại `origin` + gid; có khử nhiễu thì từ `Lab`
/// đã khử nhiễu (cùng kích thước với vùng tính của lượt, nên toạ độ là gid), đổi lại RGB tuyến tính.
fn push_src_load(s: &mut String, sig: OpSig, origin: &str) {
    if sig.denoise {
        s.push_str("    var rgb = from_oklab(textureLoad(src, gi, 0).xyz);\n");
    } else {
        s.push_str(&format!("    let px = vec2<i32>(i32({origin}.x + gid.x), i32({origin}.y + gid.y));\n    var rgb = textureLoad(src, px, 0).rgb;\n"));
    }
}

/// Mặt nạ lớp vùng (GĐ2g, spec mục 3.3): texture mảng R32Float, mỗi lớp một mặt phẳng; lấy mẫu song tuyến tính tự viết bằng `textureLoad`
/// (tâm texel ở (i + 0,5) / chiều, ngoài biên kẹp vào texel biên) để bản tham chiếu CPU tái tạo được đến sai số làm tròn f32.
const LAYER_WGSL: &str = r#"
@group(0) @binding(9) var masks: texture_2d_array<f32>;

// HSL của lớp `li` với độ mạnh nhân `w` (GĐ1d6c3c): cùng công thức với `apply_hsl`, dải lấy từ `P.layer_hsl`.
fn apply_hsl_layer(lab: vec3<f32>, li: u32, w: f32) -> vec3<f32> {
    let c = sqrt(lab.y * lab.y + lab.z * lab.z);
    let h = hue_deg_of(lab.y, lab.z);
    var hs = HSL_CENTERS;
    var hh = h;
    if (hh < hs[0]) {
        hh = hh + 360.0;
    }
    var i = 7u;
    for (var k = 0u; k < 7u; k = k + 1u) {
        if (hh >= hs[k] && hh < hs[k + 1u]) {
            i = k;
            break;
        }
    }
    var lo = hs[7];
    var hi = hs[0] + 360.0;
    if (i < 7u) {
        lo = hs[i];
        hi = hs[i + 1u];
    }
    let t = (hh - lo) / (hi - lo);
    let wi = 0.5 * (1.0 + cos(PI_F * t));
    let j = (i + 1u) % 8u;
    let d = (P.layer_hsl[8u * li + i].xyz * wi + P.layer_hsl[8u * li + j].xyz * (1.0 - wi)) * w;
    let g = smoothstep(0.0, COLOR_GATE_C, c);
    let h2 = (h + g * d.x * HSL_HUE_RANGE) * 0.017453292519943295;
    let c2 = c * (1.0 + d.y);
    let l2 = lab.x * (1.0 + g * d.z * HSL_LUM_GAIN);
    return vec3<f32>(l2, c2 * cos(h2), c2 * sin(h2));
}

// Hàm băm lowbias32 cho hạt (GĐ1d10a), cùng công thức với `grain_noise` ở reference/effects.rs; trả về [−1, 1].
fn fx_noise(xi: i32, yi: i32, seed: u32) -> f32 {
    var x = (bitcast<u32>(xi) * 73856093u) ^ (bitcast<u32>(yi) * 19349663u) ^ (seed * 83492791u);
    x = x ^ (x >> 16u);
    x = x * 0x7feb352du;
    x = x ^ (x >> 15u);
    x = x * 0x846ca68bu;
    x = x ^ (x >> 16u);
    return f32(x & 0xFFFFu) / 32767.5 - 1.0;
}

fn mask_sample(layer: i32, uv: vec2<f32>) -> f32 {
    let dims = vec2<i32>(textureDimensions(masks));
    let f = uv * vec2<f32>(dims) - vec2<f32>(0.5);
    let f0 = floor(f);
    let t = f - f0;
    let i0 = vec2<i32>(f0);
    let lo = vec2<i32>(0, 0);
    let hi = dims - vec2<i32>(1, 1);
    let p0 = clamp(i0, lo, hi);
    let p1 = clamp(i0 + vec2<i32>(1, 1), lo, hi);
    let a = textureLoad(masks, vec2<i32>(p0.x, p0.y), layer, 0).r;
    let b = textureLoad(masks, vec2<i32>(p1.x, p0.y), layer, 0).r;
    let c = textureLoad(masks, vec2<i32>(p0.x, p1.y), layer, 0).r;
    let d = textureLoad(masks, vec2<i32>(p1.x, p1.y), layer, 0).r;
    let top = a * (1.0 - t.x) + b * t.x;
    let bottom = c * (1.0 - t.x) + d * t.x;
    return top * (1.0 - t.y) + bottom * t.y;
}
"#;

/// Cân bằng trắng, phơi sáng và lớp vùng (cần biến `px`: tọa độ pixel nguồn).
fn push_base_ops(s: &mut String, sig: OpSig) {
    if sig.wb {
        s.push_str("    rgb = mulm(P.wb0.xyz, P.wb1.xyz, P.wb2.xyz, rgb);\n");
    }
    if sig.exposure {
        s.push_str("    rgb = rgb * exp2(P.exposure);\n");
    }
    if sig.layers {
        s.push_str(
            r#"    {
        let uvm = (vec2<f32>(px) + vec2<f32>(0.5)) / P.imgsize.xy;
        for (var li = 0u; li < P.layer_n.x; li = li + 1u) {
            let lp = P.layer_par[li];
            let mv = mask_sample(i32(li), uvm);
            let lw = lp.x * select(mv, 1.0 - mv, lp.z > 0.5);
            if (lp.w > 0.5) {
                let lt = mulm(P.layer_temp[3u * li].xyz, P.layer_temp[3u * li + 1u].xyz, P.layer_temp[3u * li + 2u].xyz, rgb);
                rgb = rgb + lw * (lt - rgb);
            }
            if (lp.y != 0.0) {
                rgb = rgb * exp2(lw * lp.y);
            }
            let lc = P.layer_color[li];
            if (lc.w > 0.5 && lw > 0.0) {
                var lab = to_oklab(rgb);
                if (lc.x != 0.0) {
                    let sv = lw * lc.x;
                    let ks = select(1.0 + sv, 1.0 + SAT_POS_GAIN * sv, sv > 0.0);
                    lab = vec3<f32>(lab.x, lab.y * ks, lab.z * ks);
                }
                if (lc.y != 0.0) {
                    let cc = sqrt(lab.y * lab.y + lab.z * lab.z);
                    let kv = vib_gain(cc, hue_deg_of(lab.y, lab.z), lw * lc.y);
                    lab = vec3<f32>(lab.x, lab.y * kv, lab.z * kv);
                }
                if (lc.z > 0.5) {
                    lab = apply_hsl_layer(lab, li, lw);
                }
                rgb = from_oklab(lab);
            }
        }
        // hiệu ứng ánh sáng (GĐ1d10a), sau các lớp vùng; mặt nạ ở chỉ số fp.w cùng mảng với lớp (mục 2 của spec)
        let asp = vec2<f32>(P.imgsize.x, P.imgsize.y) / max(P.imgsize.x, P.imgsize.y);
        for (var k = 0u; k < P.fx_n.x; k = k + 1u) {
            let fp = P.fx_par[k];
            var aw = fp.y * mask_sample(i32(fp.w), uvm);
            // cổng follow (GĐ1d12): chỉ sáng nơi đã có sáng; không áp cho grain (kind 5)
            let fl = P.fx_color[k].w;
            if (fl > 0.0 && u32(fp.x) < 5u) {
                aw = aw * ((1.0 - fl) + fl * smoothstep(FX_FOLLOW_LO, FX_FOLLOW_HI, dot(Y_ROW, rgb)));
            }
            if (aw > 0.0) {
                let fc = P.fx_color[k].xyz;
                let kind = u32(fp.x);
                if (kind == 0u) {
                    rgb = rgb + aw * FX_LIGHT_GAIN * fc;
                } else if (kind == 1u) {
                    let scr = vec3<f32>(1.0) - (vec3<f32>(1.0) - clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0))) * (vec3<f32>(1.0) - aw * fc);
                    // phần vượt 1 giữ nguyên (không kéo vùng sáng đã phục hồi xuống 1)
                    rgb = select(scr, rgb, rgb > vec3<f32>(1.0));
                } else if (kind == 2u) {
                    rgb = rgb + aw * (fc - rgb);
                } else if (kind == 3u) {
                    rgb = rgb * (vec3<f32>(1.0) + aw * (fc - vec3<f32>(1.0)));
                } else if (kind == 4u) {
                    // relight (GĐ1d13): nhân theo bề mặt, đen giữ đen
                    rgb = rgb * (vec3<f32>(1.0) + aw * FX_RELIGHT_GAIN * fc);
                } else if (kind == 5u) {
                    let xi = i32(floor(uvm.x * fp.z * asp.x + GRAIN_CELL_OFFSET));
                    let yi = i32(floor(uvm.y * fp.z * asp.y + GRAIN_CELL_OFFSET));
                    let nz = 0.5 * (fx_noise(xi, yi, 1u) + fx_noise(xi, yi, 2u));
                    let yl = clamp(dot(Y_ROW, rgb), 0.0, 1.0);
                    let mt = 4.0 * yl * (1.0 - yl);
                    rgb = rgb * (1.0 + aw * nz * (0.3 + 0.7 * mt));
                }
            }
        }
    }
"#,
        );
    }
}

/// Cân bằng trắng, phơi sáng (trừ khi đã làm ở lượt `Den`), vùng tông, contrast và đường cong (các phép từng pixel trước clarity).
fn push_pre_ops(s: &mut String, sig: OpSig) {
    if !sig.denoise {
        push_base_ops(s, sig);
    }
    if sig.zones {
        s.push_str("    rgb = rgb * exp2(zone_ev(dot(Y_ROW, rgb)));\n");
    }
    if sig.contrast || sig.curve {
        s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = tone_value(lab.x);\n        rgb = from_oklab(lab);\n    }\n");
    }
}

/// Phép màu, gamut mapping và LUT (các phép từng pixel sau clarity).
fn push_mid_ops(s: &mut String, sig: OpSig) {
    if sig.sat || sig.vib || sig.hsl || sig.grade {
        s.push_str("    {\n        var lab = to_oklab(rgb);\n");
        if sig.sat {
            s.push_str("        let ks = select(1.0 + P.color.x, 1.0 + SAT_POS_GAIN * P.color.x, P.color.x > 0.0);\n        lab = vec3<f32>(lab.x, lab.y * ks, lab.z * ks);\n");
        }
        if sig.vib {
            s.push_str(
                "        {\n            let c = sqrt(lab.y * lab.y + lab.z * lab.z);\n            let k = vib_gain(c, hue_deg_of(lab.y, lab.z), P.color.y);\n            lab = vec3<f32>(lab.x, lab.y * k, lab.z * k);\n        }\n",
            );
        }
        if sig.hsl {
            s.push_str("        lab = apply_hsl(lab);\n");
        }
        if sig.grade {
            s.push_str("        lab = apply_grade(lab);\n");
        }
        s.push_str("        rgb = from_oklab(lab);\n    }\n");
    }
    s.push_str("    rgb = gamut_map(rgb);\n");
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
}

/// Biến đổi đầu ra (sang RGB của đích, mã hóa theo đích, cắt) và ghi vào `dst`.
fn push_output_store(s: &mut String, sig: OpSig) {
    if sig.output != OutputSpace::Srgb {
        s.push_str(
            r#"    let so = mulm(M_2020_DEST_R0, M_2020_DEST_R1, M_2020_DEST_R2, rgb);
    let oc = clamp(vec3<f32>(dest_encode(so.x), dest_encode(so.y), dest_encode(so.z)), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst, gi, vec4<f32>(oc, 1.0));
"#,
        );
        return;
    }
    s.push_str(
        r#"    let so = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    let oc = clamp(vec3<f32>(srgb_encode(so.x), srgb_encode(so.y), srgb_encode(so.z)), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst, gi, vec4<f32>(oc, 1.0));
"#,
    );
}

/// Lượt làm mờ Gaussian tách trục trên một mặt phẳng r32float (spec GĐ1b3a mục 3.3): kẹp biên, chuẩn hóa chia tổng trọng số,
/// thứ tự cộng cố định (i tăng dần) để tile và ảnh nguyên giống từng bit.
pub fn build_blur() -> String {
    r#"
struct BlurParams {
    size: vec2<u32>,
    radius: u32,
    axis: u32,       // 0: ngang, 1: dọc
    sigma: f32,
    pad0: f32,
    pad1: f32,
    pad2: f32,
};

@group(0) @binding(0) var bin: texture_2d<f32>;
@group(0) @binding(1) var bout: texture_storage_2d<r32float, write>;
@group(0) @binding(2) var<uniform> BP: BlurParams;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= BP.size.x || gid.y >= BP.size.y) {
        return;
    }
    let r = i32(BP.radius);
    let inv2s2 = 1.0 / (2.0 * BP.sigma * BP.sigma);
    let maxc = vec2<i32>(i32(BP.size.x) - 1, i32(BP.size.y) - 1);
    var sum = 0.0;
    var wsum = 0.0;
    for (var i = -r; i <= r; i = i + 1) {
        let w = exp(-f32(i * i) * inv2s2);
        var p = vec2<i32>(i32(gid.x), i32(gid.y));
        if (BP.axis == 0u) {
            p.x = clamp(p.x + i, 0, maxc.x);
        } else {
            p.y = clamp(p.y + i, 0, maxc.y);
        }
        sum = sum + w * textureLoad(bin, p, 0).r;
        wsum = wsum + w;
    }
    textureStore(bout, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(sum / wsum, 0.0, 0.0, 0.0));
}
"#
    .to_string()
}

/// Lượt non-local means (spec GĐ1b3b mục 3.3): đọc `Lab` (RGBA f32) của vùng vào, ghi `Lab` đã khử nhiễu của vùng ra (nhỏ hơn mỗi
/// phía DN_SEARCH_R + DN_PATCH_R trừ khi chạm biên ảnh). Toạ độ đọc kẹp về biên vùng vào (trùng biên ảnh ở nơi cần kẹp).
pub fn build_nlm() -> String {
    let (rs, rp) = (DN_SEARCH_R as i32, DN_PATCH_R as i32);
    let side = 2 * rp + 1;
    format!(
        r#"
const RS: i32 = {rs};
const RP: i32 = {rp};
const SIDE: i32 = {side};

struct NlmParams {{
    size: vec2<u32>,    // kích thước vùng ra
    size0: vec2<u32>,   // kích thước vùng vào
    off: vec2<u32>,     // toạ độ góc vùng ra trong vùng vào
    flags: vec2<u32>,   // x: khử luma, y: khử chroma
    h: vec2<f32>,       // h_L, h_C
    pad: vec2<f32>,
}};

@group(0) @binding(0) var nin: texture_2d<f32>;
@group(0) @binding(1) var nout: texture_storage_2d<rgba32float, write>;
@group(0) @binding(2) var<uniform> NP: NlmParams;

fn ld(p: vec2<i32>, maxc: vec2<i32>) -> vec3<f32> {{
    return textureLoad(nin, clamp(p, vec2<i32>(0, 0), maxc), 0).xyz;
}}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {{
    if (gid.x >= NP.size.x || gid.y >= NP.size.y) {{
        return;
    }}
    let maxc = vec2<i32>(i32(NP.size0.x) - 1, i32(NP.size0.y) - 1);
    let p = vec2<i32>(i32(gid.x + NP.off.x), i32(gid.y + NP.off.y));
    var pp: array<vec3<f32>, {n}>;
    for (var j = 0; j < SIDE; j = j + 1) {{
        for (var i = 0; i < SIDE; i = i + 1) {{
            pp[j * SIDE + i] = ld(p + vec2<i32>(i - RP, j - RP), maxc);
        }}
    }}
    let inv_n = 1.0 / {n}.0;
    let hl2 = NP.h.x * NP.h.x;
    let hc2 = NP.h.y * NP.h.y;
    var swl = 0.0;
    var sl = 0.0;
    var swc = 0.0;
    var sa = 0.0;
    var sb = 0.0;
    for (var oy = -RS; oy <= RS; oy = oy + 1) {{
        for (var ox = -RS; ox <= RS; ox = ox + 1) {{
            var dl = 0.0;
            var dc = 0.0;
            for (var j = 0; j < SIDE; j = j + 1) {{
                for (var i = 0; i < SIDE; i = i + 1) {{
                    let e = pp[j * SIDE + i] - ld(p + vec2<i32>(ox + i - RP, oy + j - RP), maxc);
                    dl = dl + e.x * e.x;
                    dc = dc + e.y * e.y + e.z * e.z;
                }}
            }}
            dl = dl * inv_n;
            dc = dc * inv_n;
            let c = ld(p + vec2<i32>(ox, oy), maxc);
            if (NP.flags.x != 0u) {{
                let wt = exp(-dl / hl2);
                swl = swl + wt;
                sl = sl + wt * c.x;
            }}
            if (NP.flags.y != 0u) {{
                let wt = exp(-(dl + dc) / hc2);
                swc = swc + wt;
                sa = sa + wt * c.y;
                sb = sb + wt * c.z;
            }}
        }}
    }}
    var o = ld(p, maxc);
    if (NP.flags.x != 0u) {{
        o.x = sl / swl;
    }}
    if (NP.flags.y != 0u) {{
        o.y = sa / swc;
        o.z = sb / swc;
    }}
    textureStore(nout, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(o, 1.0));
}}
"#,
        n = side * side
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_only_requested_ops() {
        let none = build(OpSig::none());
        assert!(!none.contains("exp2(P.exposure)") && !none.contains("tone_value(lab.x)") && !none.contains("lut_tetra(enc)"));
        assert!(!none.contains("mulm(P.wb0") && !none.contains("zone_ev(dot"));
        let all = build(OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true, clarity: false, sharpen: false, denoise: false, layers: false, output: OutputSpace::Srgb });
        let pos = |needle: &str| all.find(needle).unwrap_or_else(|| panic!("thiếu {needle}"));
        let (w, e, z, c, g, l) = (pos("mulm(P.wb0"), pos("exp2(P.exposure)"), pos("exp2(zone_ev(dot"), pos("tone_value(lab.x)"), pos("rgb = gamut_map(rgb)"), pos("lut_tetra(enc)"));
        // thứ tự: cân bằng trắng, phơi sáng, vùng tông, contrast và đường cong, gamut mapping, LUT (recipe-theme.md mục 2)
        assert!(w < e && e < z && z < c && c < g && g < l);
        // gamut mapping luôn có mặt, kể cả khi không có phép nào khác
        assert!(none.contains("rgb = gamut_map(rgb)") && none.contains("fn g_intersection"));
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
    fn tone_is_applied_only_to_oklab_lightness() {
        let a = build(OpSig { contrast: true, ..OpSig::none() });
        assert!(a.contains("tone_value(lab.x)") && !a.contains("tone_value(srgb_encode"));
    }

    #[test]
    fn whole_stage_has_no_neighbor_code_paths_executed() {
        let w = build(OpSig::none());
        assert!(!w.contains("apply_clarity_l(lab.x") && !w.contains("apply_sharpen_l(lab.x") && !w.contains("textureStore(out_a"));
    }

    #[test]
    fn layers_add_mask_binding_and_loop_only_where_base_ops_run() {
        let off = OpSig { wb: true, exposure: true, ..OpSig::none() };
        let on = OpSig { layers: true, ..off };
        assert!(!build_stage(off, Stage::Whole).contains("mask_sample") && !build_stage(off, Stage::Whole).contains("binding(9)"));
        for (sig, st, expect) in [
            (on, Stage::Whole, true),
            (OpSig { denoise: true, ..on }, Stage::Whole, false),
            (OpSig { denoise: true, ..on }, Stage::Den, true),
            (OpSig { clarity: true, ..on }, Stage::Pre, true),
            (OpSig { clarity: true, ..on }, Stage::Mid, false),
            (OpSig { sharpen: true, ..on }, Stage::Mid, true),
            (OpSig { sharpen: true, ..on }, Stage::Post, false),
        ] {
            let w = build_stage(sig, st);
            assert_eq!(stage_uses_layers(sig, st), expect, "{sig:?} {st:?}");
            assert_eq!(w.contains("binding(9)") && w.contains("mask_sample(i32(li), uvm)"), expect, "{sig:?} {st:?}");
        }
        // lớp vùng đứng sau phơi sáng và trước vùng tông
        let all = build_stage(OpSig { zones: true, ..on }, Stage::Whole);
        let (e, l, z) = (all.find("exp2(P.exposure)").unwrap(), all.find("mask_sample(i32(li), uvm)").unwrap(), all.find("exp2(zone_ev(dot").unwrap());
        assert!(e < l && l < z);
    }

    #[test]
    fn stages_split_the_ops_in_spec_order() {
        let all = OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true, clarity: true, sharpen: true, denoise: false, layers: false, output: OutputSpace::Srgb };
        let pre = build_stage(all, Stage::Pre);
        assert!(pre.contains("textureStore(out_a") && pre.contains("textureStore(out_l") && pre.contains("tone_value(lab.x)"));
        assert!(!pre.contains("apply_clarity_l(lab.x") && !pre.contains("rgb = gamut_map(rgb)"));
        let mid = build_stage(all, Stage::Mid);
        let (c, col, g, l) = (mid.find("apply_clarity_l(lab.x").unwrap(), mid.find("lab = apply_hsl(lab)").unwrap(), mid.find("rgb = gamut_map(rgb)").unwrap(), mid.find("lut_tetra(enc)").unwrap());
        assert!(c < col && col < g && g < l, "clarity trước phép màu, gamut mapping, LUT");
        assert!(!mid.contains("mulm(P.wb0") && mid.contains("textureStore(out_a") && !mid.contains("textureStore(dst"));
        let post = build_stage(all, Stage::Post);
        assert!(post.contains("apply_sharpen_l(lab.x") && post.contains("textureStore(dst") && !post.contains("rgb = gamut_map(rgb)"));
        // chỉ sharpen: Mid chạy cả các phép tiền xử lý từ ảnh nguồn; chỉ clarity: Mid ghi thẳng đầu ra
        let only_sharp = OpSig { wb: true, sharpen: true, ..OpSig::none() };
        let m2 = build_stage(only_sharp, Stage::Mid);
        assert!(m2.contains("mulm(P.wb0") && m2.contains("textureLoad(src") && !m2.contains("apply_clarity_l(lab.x") && m2.contains("textureStore(out_a"));
        let only_clar = OpSig { clarity: true, ..OpSig::none() };
        let m3 = build_stage(only_clar, Stage::Mid);
        assert!(m3.contains("apply_clarity_l(lab.x") && m3.contains("textureStore(dst") && !m3.contains("textureStore(out_a"));
    }

    #[test]
    fn blur_shader_has_the_documented_loop() {
        let b = build_blur();
        assert!(b.contains("exp(-f32(i * i) * inv2s2)") && b.contains("sum / wsum") && b.contains("clamp(p.x + i, 0, maxc.x)"));
    }

    #[test]
    fn matrices_and_parameters_are_printed_as_f32_literals() {
        let s = build(OpSig::none());
        assert!(s.contains("const M_2020_SRGB_R0: vec3<f32> = vec3<f32>("));
        assert!(s.contains("const SH_LO: f32 = -5.0;") && s.contains("const MID_GRAY: f32 = 0.18;"));
        assert!(!s.contains("NaN") && !s.contains("inf"));
    }
    #[test]
    fn denoise_stages_move_base_ops_to_den_and_read_lab() {
        let sig = OpSig { wb: true, exposure: true, zones: true, denoise: true, ..OpSig::none() };
        let den = build_stage(sig, Stage::Den);
        assert!(den.contains("P.rect0") && den.contains("mulm(P.wb0") && den.contains("exp2(P.exposure)") && den.contains("textureStore(out_a, gi, vec4<f32>(to_oklab(rgb), 1.0))"));
        assert!(!den.contains("zone_ev(dot"));
        let whole = build_stage(sig, Stage::Whole);
        assert!(whole.contains("from_oklab(textureLoad(src, gi, 0).xyz)") && whole.contains("zone_ev(dot"));
        assert!(!whole.contains("mulm(P.wb0") && !whole.contains("exp2(P.exposure)"));
        let plain = build_stage(OpSig { wb: true, exposure: true, ..OpSig::none() }, Stage::Whole);
        assert!(plain.contains("mulm(P.wb0") && plain.contains("textureLoad(src, px, 0)") && !plain.contains("from_oklab(textureLoad(src, gi"));
    }

    #[test]
    fn nlm_shader_uses_the_parameter_constants() {
        let w = build_nlm();
        assert!(w.contains(&format!("const RS: i32 = {DN_SEARCH_R};")) && w.contains(&format!("const RP: i32 = {DN_PATCH_R};")));
        assert!(w.contains("array<vec3<f32>, 25>") && w.contains("exp(-(dl + dc) / hc2)") && w.contains("exp(-dl / hl2)"));
    }
}
