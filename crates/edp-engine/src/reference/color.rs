//! Toán màu độ chính xác f64 cho bản tham chiếu CPU. Không dùng chung mã với shader.
//! Nguồn số liệu (đã đọc từ nguồn chính thức ngày 2026-11-08):
//! - Primaries và trắng của BT.2020: ITU-R BT.2020-2, Table 3, https://www.itu.int/rec/R-REC-BT.2020 (R 0.708,0.292; G 0.170,0.797; B 0.131,0.046; D65 0.3127,0.3290).
//! - Primaries sRGB (R 0.640,0.330; G 0.300,0.600; B 0.150,0.060) và hàm truyền sRGB (ngưỡng 0.04045 và 0.0031308,
//!   12.92, 1.055, 2.4, 0.055): W3C CSS Color 4, https://www.w3.org/TR/css-color-4/ mục 10.2 và 19.
//! - Oklab M1, M2: Björn Ottosson, https://bottosson.github.io/posts/oklab/ (M1 nhận XYZ D65 với Y=1 cho trắng).
//! - Lab và hằng số epsilon/kappa: CIE 15 (ISO 11664-4), 216/24389 và 24389/27.
//! - Các đích ngoài sRGB (GĐ1d1b): primaries, điểm trắng D50 và D65, hàm truyền tải và ma trận Bradford D65 sang D50 theo W3C CSS Color 4,
//!   https://www.w3.org/TR/css-color-4/ mục 10.2 đến 10.8 và 19 (đọc 2026-11-13); hàm truyền tải của ProPhoto và Rec.2020 theo profile ICC của
//!   `moxcms` 0.9.2 (spec GĐ1d1b mục 2 và 5) chứ không theo W3C (đoạn tuyến tính của ProPhoto; gamma 2,4 của Rec.2020).

use edp_core::OutputSpace;

pub type Mat3 = [[f64; 3]; 3];
pub type Vec3 = [f64; 3];

pub const D65_XY: [f64; 2] = [0.3127, 0.3290];
pub const BT2020_PRIMARIES: [[f64; 2]; 3] = [[0.708, 0.292], [0.170, 0.797], [0.131, 0.046]];
pub const SRGB_PRIMARIES: [[f64; 2]; 3] = [[0.640, 0.330], [0.300, 0.600], [0.150, 0.060]];

/// Oklab M1: XYZ (D65, Y=1) -> LMS. Nguyên văn từ trang của Ottosson.
pub const OKLAB_M1: Mat3 = [
    [0.8189330101, 0.3618667424, -0.1288597137],
    [0.0329845436, 0.9293118715, 0.0361456387],
    [0.0482003018, 0.2643662691, 0.6338517070],
];
/// Oklab M2: LMS' (sau căn bậc ba) -> Lab. Nguyên văn từ trang của Ottosson.
pub const OKLAB_M2: Mat3 = [
    [0.2104542553, 0.7936177850, -0.0040720468],
    [1.9779984951, -2.4285922050, 0.4505937099],
    [0.0259040371, 0.7827717662, -0.8086757660],
];

pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut o = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    o
}

pub fn mat_vec(m: &Mat3, v: &Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

pub fn mat_inv(m: &Mat3) -> Mat3 {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    assert!(det.abs() > 1e-14, "ma trận suy biến");
    let d = 1.0 / det;
    [
        [
            (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * d,
            (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * d,
            (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * d,
        ],
        [
            (m[1][2] * m[2][0] - m[1][0] * m[2][2]) * d,
            (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * d,
            (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * d,
        ],
        [
            (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * d,
            (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * d,
            (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * d,
        ],
    ]
}

/// Ma trận RGB tuyến tính -> XYZ suy ra từ tọa độ primaries và điểm trắng (Y trắng = 1).
pub fn rgb_to_xyz_from_primaries(p: &[[f64; 2]; 3], white_xy: [f64; 2]) -> Mat3 {
    let col = |xy: [f64; 2]| -> Vec3 { [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]] };
    let (r, g, b) = (col(p[0]), col(p[1]), col(p[2]));
    let m: Mat3 = [[r[0], g[0], b[0]], [r[1], g[1], b[1]], [r[2], g[2], b[2]]];
    let s = mat_vec(&mat_inv(&m), &col(white_xy));
    [
        [m[0][0] * s[0], m[0][1] * s[1], m[0][2] * s[2]],
        [m[1][0] * s[0], m[1][1] * s[1], m[1][2] * s[2]],
        [m[2][0] * s[0], m[2][1] * s[1], m[2][2] * s[2]],
    ]
}

pub fn rec2020_to_xyz() -> Mat3 {
    rgb_to_xyz_from_primaries(&BT2020_PRIMARIES, D65_XY)
}
pub fn srgb_to_xyz() -> Mat3 {
    rgb_to_xyz_from_primaries(&SRGB_PRIMARIES, D65_XY)
}
/// linear Rec.2020 -> linear sRGB.
pub fn rec2020_to_srgb() -> Mat3 {
    mat_mul(&mat_inv(&srgb_to_xyz()), &rec2020_to_xyz())
}
/// linear sRGB -> linear Rec.2020.
pub fn srgb_to_rec2020() -> Mat3 {
    mat_inv(&rec2020_to_srgb())
}
/// linear Rec.2020 -> LMS (Oklab, trước căn bậc ba).
pub fn rec2020_to_lms() -> Mat3 {
    mat_mul(&OKLAB_M1, &rec2020_to_xyz())
}

/// Hàm giải mã sRGB mở rộng (đối xứng cho giá trị âm), theo W3C CSS Color 4.
pub fn srgb_decode(v: f64) -> f64 {
    let a = v.abs();
    let s = if v < 0.0 { -1.0 } else { 1.0 };
    if a <= 0.04045 {
        v / 12.92
    } else {
        s * ((a + 0.055) / 1.055).powf(2.4)
    }
}

/// Hàm mã hóa sRGB mở rộng, theo W3C CSS Color 4.
pub fn srgb_encode(v: f64) -> f64 {
    let a = v.abs();
    let s = if v < 0.0 { -1.0 } else { 1.0 };
    if a > 0.0031308 {
        s * (1.055 * a.powf(1.0 / 2.4) - 0.055)
    } else {
        12.92 * v
    }
}

fn cbrt_signed(x: f64) -> f64 {
    x.cbrt() // f64::cbrt giữ dấu
}

/// XYZ (D65, Y=1) -> Oklab.
pub fn xyz_to_oklab(xyz: Vec3) -> Vec3 {
    let lms = mat_vec(&OKLAB_M1, &xyz);
    let l = [cbrt_signed(lms[0]), cbrt_signed(lms[1]), cbrt_signed(lms[2])];
    mat_vec(&OKLAB_M2, &l)
}

/// linear Rec.2020 -> Oklab.
pub fn rec2020_to_oklab(rgb: Vec3) -> Vec3 {
    let lms = mat_vec(&rec2020_to_lms(), &rgb);
    let l = [cbrt_signed(lms[0]), cbrt_signed(lms[1]), cbrt_signed(lms[2])];
    mat_vec(&OKLAB_M2, &l)
}

/// Oklab -> linear Rec.2020.
pub fn oklab_to_rec2020(lab: Vec3) -> Vec3 {
    let lp = mat_vec(&mat_inv(&OKLAB_M2), &lab);
    let lms = [lp[0] * lp[0] * lp[0], lp[1] * lp[1] * lp[1], lp[2] * lp[2] * lp[2]];
    mat_vec(&mat_inv(&rec2020_to_lms()), &lms)
}

/// sRGB mã hóa (0..1) -> CIE Lab (D65, Y=1), dùng để đo ΔE2000.
pub fn srgb_encoded_to_lab(rgb: Vec3) -> Vec3 {
    let lin = [srgb_decode(rgb[0]), srgb_decode(rgb[1]), srgb_decode(rgb[2])];
    let xyz = mat_vec(&srgb_to_xyz(), &lin);
    let w = [D65_XY[0] / D65_XY[1], 1.0, (1.0 - D65_XY[0] - D65_XY[1]) / D65_XY[1]];
    let eps = 216.0 / 24389.0;
    let kappa = 24389.0 / 27.0;
    let f = |t: f64| if t > eps { t.cbrt() } else { (kappa * t + 16.0) / 116.0 };
    let (fx, fy, fz) = (f(xyz[0] / w[0]), f(xyz[1] / w[1]), f(xyz[2] / w[2]));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

pub const D50_XY: [f64; 2] = [0.3457, 0.3585];
pub const P3_PRIMARIES: [[f64; 2]; 3] = [[0.680, 0.320], [0.265, 0.690], [0.150, 0.060]];
pub const ADOBE_PRIMARIES: [[f64; 2]; 3] = [[0.640, 0.330], [0.210, 0.710], [0.150, 0.060]];
pub const PROPHOTO_PRIMARIES: [[f64; 2]; 3] = [[0.734699, 0.265301], [0.159597, 0.840403], [0.036598, 0.000105]];
/// Ma trận thích ứng sắc độ Bradford D65 -> D50 (W3C CSS Color 4, mục 19, `D65_to_D50`).
pub const BRADFORD_D65_TO_D50: Mat3 = [
    [1.0479297925449969, 0.022946870601609652, -0.05019226628920524],
    [0.02962780877005599, 0.9904344267538799, -0.017073799063418826],
    [-0.009243040646204504, 0.015055191490298152, 0.7518742814281371],
];
/// Số mũ của AdobeRGB (1998): 563/256 (W3C CSS Color 4, mục 10.6).
pub const ADOBE_GAMMA: f64 = 563.0 / 256.0;
/// Số mũ của ProPhoto trong profile ICC của `moxcms` (gamma thuần, không có đoạn tuyến tính của ROMM RGB).
pub const PROPHOTO_GAMMA: f64 = 1.8;
/// Hàm Rec.709 của profile Rec.2020 trong `moxcms`: alpha, beta (ngưỡng tuyến tính) và độ dốc 4,5, số mũ 0,45.
pub const REC709_ALPHA: f64 = 1.09929682680944;
pub const REC709_BETA: f64 = 0.018053968510807;

/// Ma trận RGB tuyến tính của đích -> XYZ (D65 cho mọi đích trừ ProPhoto là D50), Y trắng bằng 1.
pub fn dest_to_xyz(space: OutputSpace) -> Mat3 {
    match space {
        OutputSpace::Srgb => srgb_to_xyz(),
        OutputSpace::DisplayP3 => rgb_to_xyz_from_primaries(&P3_PRIMARIES, D65_XY),
        OutputSpace::AdobeRgb => rgb_to_xyz_from_primaries(&ADOBE_PRIMARIES, D65_XY),
        OutputSpace::ProPhoto => rgb_to_xyz_from_primaries(&PROPHOTO_PRIMARIES, D50_XY),
        OutputSpace::Rec2020 => rec2020_to_xyz(),
    }
}

/// linear Rec.2020 -> linear RGB của đích. `Srgb` trả đúng `rec2020_to_srgb()`. ProPhoto thêm thích ứng Bradford D65 -> D50.
pub fn rec2020_to_dest(space: OutputSpace) -> Mat3 {
    match space {
        OutputSpace::Srgb => rec2020_to_srgb(),
        OutputSpace::ProPhoto => mat_mul(&mat_inv(&dest_to_xyz(space)), &mat_mul(&BRADFORD_D65_TO_D50, &rec2020_to_xyz())),
        _ => mat_mul(&mat_inv(&dest_to_xyz(space)), &rec2020_to_xyz()),
    }
}

/// linear RGB của đích -> linear Rec.2020.
pub fn dest_to_rec2020(space: OutputSpace) -> Mat3 {
    match space {
        OutputSpace::Srgb => srgb_to_rec2020(),
        _ => mat_inv(&rec2020_to_dest(space)),
    }
}

/// Hàm mã hóa (tuyến tính -> mã hóa) của đích, mở rộng đối xứng cho giá trị âm. sRGB và Display P3 dùng hàm sRGB.
pub fn dest_encode(space: OutputSpace, v: f64) -> f64 {
    let a = v.abs();
    let s = if v < 0.0 { -1.0 } else { 1.0 };
    match space {
        OutputSpace::Srgb | OutputSpace::DisplayP3 => srgb_encode(v),
        OutputSpace::AdobeRgb => s * a.powf(1.0 / ADOBE_GAMMA),
        OutputSpace::ProPhoto => s * a.powf(1.0 / PROPHOTO_GAMMA),
        OutputSpace::Rec2020 => {
            if a < REC709_BETA {
                4.5 * v
            } else {
                s * (REC709_ALPHA * a.powf(0.45) - (REC709_ALPHA - 1.0))
            }
        }
    }
}

/// Hàm giải mã (mã hóa -> tuyến tính) của đích, nghịch đảo của `dest_encode`.
pub fn dest_decode(space: OutputSpace, v: f64) -> f64 {
    let a = v.abs();
    let s = if v < 0.0 { -1.0 } else { 1.0 };
    match space {
        OutputSpace::Srgb | OutputSpace::DisplayP3 => srgb_decode(v),
        OutputSpace::AdobeRgb => s * a.powf(ADOBE_GAMMA),
        OutputSpace::ProPhoto => s * a.powf(PROPHOTO_GAMMA),
        OutputSpace::Rec2020 => {
            if a < 4.5 * REC709_BETA {
                v / 4.5
            } else {
                s * ((a + (REC709_ALPHA - 1.0)) / REC709_ALPHA).powf(1.0 / 0.45)
            }
        }
    }
}

/// Màu mã hóa theo đích (0..1) -> CIE Lab (D65, Y=1), dùng để đo ΔE2000 giữa hai ảnh cùng đích. ProPhoto (XYZ D50) được đưa về D65 bằng
/// nghịch đảo Bradford.
pub fn dest_encoded_to_lab(space: OutputSpace, rgb: Vec3) -> Vec3 {
    let lin = [dest_decode(space, rgb[0]), dest_decode(space, rgb[1]), dest_decode(space, rgb[2])];
    let mut xyz = mat_vec(&dest_to_xyz(space), &lin);
    if space == OutputSpace::ProPhoto {
        xyz = mat_vec(&mat_inv(&BRADFORD_D65_TO_D50), &xyz);
    }
    let w = [D65_XY[0] / D65_XY[1], 1.0, (1.0 - D65_XY[0] - D65_XY[1]) / D65_XY[1]];
    let eps = 216.0 / 24389.0;
    let kappa = 24389.0 / 27.0;
    let f = |t: f64| if t > eps { t.cbrt() } else { (kappa * t + 16.0) / 116.0 };
    let (fx, fy, fz) = (f(xyz[0] / w[0]), f(xyz[1] / w[1]), f(xyz[2] / w[2]));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// ΔE2000 giữa hai màu mã hóa theo cùng một đích.
pub fn delta_e2000_dest(space: OutputSpace, a: Vec3, b: Vec3) -> f64 {
    delta_e2000_lab(dest_encoded_to_lab(space, a), dest_encoded_to_lab(space, b))
}

/// CIEDE2000 theo Sharma, Wu, Dalal (2005), kg = kl = kc = kh = 1.
pub fn delta_e2000_lab(lab1: Vec3, lab2: Vec3) -> f64 {
    let (l1, a1, b1) = (lab1[0], lab1[1], lab1[2]);
    let (l2, a2, b2) = (lab2[0], lab2[1], lab2[2]);
    let pi = std::f64::consts::PI;
    let c1 = (a1 * a1 + b1 * b1).sqrt();
    let c2 = (a2 * a2 + b2 * b2).sqrt();
    let cbar = (c1 + c2) / 2.0;
    let cbar7 = cbar.powi(7);
    let g = 0.5 * (1.0 - (cbar7 / (cbar7 + 25f64.powi(7))).sqrt());
    let a1p = (1.0 + g) * a1;
    let a2p = (1.0 + g) * a2;
    let c1p = (a1p * a1p + b1 * b1).sqrt();
    let c2p = (a2p * a2p + b2 * b2).sqrt();
    let hp = |b: f64, ap: f64| -> f64 {
        if b == 0.0 && ap == 0.0 {
            0.0
        } else {
            let h = b.atan2(ap);
            if h < 0.0 { h + 2.0 * pi } else { h }
        }
    };
    let h1p = hp(b1, a1p);
    let h2p = hp(b2, a2p);
    let dlp = l2 - l1;
    let dcp = c2p - c1p;
    let dhp = if c1p * c2p == 0.0 {
        0.0
    } else {
        let d = h2p - h1p;
        if d.abs() <= pi {
            d
        } else if d > pi {
            d - 2.0 * pi
        } else {
            d + 2.0 * pi
        }
    };
    let dhp_big = 2.0 * (c1p * c2p).sqrt() * (dhp / 2.0).sin();
    let lbarp = (l1 + l2) / 2.0;
    let cbarp = (c1p + c2p) / 2.0;
    let hbarp = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= pi {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 2.0 * pi {
        (h1p + h2p + 2.0 * pi) / 2.0
    } else {
        (h1p + h2p - 2.0 * pi) / 2.0
    };
    let deg = pi / 180.0;
    let t = 1.0 - 0.17 * (hbarp - 30.0 * deg).cos() + 0.24 * (2.0 * hbarp).cos() + 0.32 * (3.0 * hbarp + 6.0 * deg).cos()
        - 0.20 * (4.0 * hbarp - 63.0 * deg).cos();
    let dtheta = 30.0 * deg * (-(((hbarp / deg - 275.0) / 25.0).powi(2))).exp();
    let cbarp7 = cbarp.powi(7);
    let rc = 2.0 * (cbarp7 / (cbarp7 + 25f64.powi(7))).sqrt();
    let sl = 1.0 + 0.015 * (lbarp - 50.0).powi(2) / (20.0 + (lbarp - 50.0).powi(2)).sqrt();
    let sc = 1.0 + 0.045 * cbarp;
    let sh = 1.0 + 0.015 * cbarp * t;
    let rt = -(2.0 * dtheta).sin() * rc;
    ((dlp / sl).powi(2) + (dcp / sc).powi(2) + (dhp_big / sh).powi(2) + rt * (dcp / sc) * (dhp_big / sh)).sqrt()
}

/// ΔE2000 giữa hai màu sRGB mã hóa trong [0,1].
pub fn delta_e2000_srgb(a: Vec3, b: Vec3) -> f64 {
    delta_e2000_lab(srgb_encoded_to_lab(a), srgb_encoded_to_lab(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    /// Dữ liệu kiểm thử công bố của Sharma, Wu, Dalal: 34 hàng L1 a1 b1 L2 a2 b2 dE,
    /// https://hajim.rochester.edu/ece/sites/gsharma/ciede2000/dataNprograms/ciede2000testdata.txt (đọc 2026-11-08).
    const SHARMA: [[f64; 7]; 34] = [
        [50.0000, 2.6772, -79.7751, 50.0000, 0.0000, -82.7485, 2.0425],
        [50.0000, 3.1571, -77.2803, 50.0000, 0.0000, -82.7485, 2.8615],
        [50.0000, 2.8361, -74.0200, 50.0000, 0.0000, -82.7485, 3.4412],
        [50.0000, -1.3802, -84.2814, 50.0000, 0.0000, -82.7485, 1.0000],
        [50.0000, -1.1848, -84.8006, 50.0000, 0.0000, -82.7485, 1.0000],
        [50.0000, -0.9009, -85.5211, 50.0000, 0.0000, -82.7485, 1.0000],
        [50.0000, 0.0000, 0.0000, 50.0000, -1.0000, 2.0000, 2.3669],
        [50.0000, -1.0000, 2.0000, 50.0000, 0.0000, 0.0000, 2.3669],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0009, 7.1792],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0010, 7.1792],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0011, 7.2195],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0012, 7.2195],
        [50.0000, -0.0010, 2.4900, 50.0000, 0.0009, -2.4900, 4.8045],
        [50.0000, -0.0010, 2.4900, 50.0000, 0.0010, -2.4900, 4.8045],
        [50.0000, -0.0010, 2.4900, 50.0000, 0.0011, -2.4900, 4.7461],
        [50.0000, 2.5000, 0.0000, 50.0000, 0.0000, -2.5000, 4.3065],
        [50.0000, 2.5000, 0.0000, 73.0000, 25.0000, -18.0000, 27.1492],
        [50.0000, 2.5000, 0.0000, 61.0000, -5.0000, 29.0000, 22.8977],
        [50.0000, 2.5000, 0.0000, 56.0000, -27.0000, -3.0000, 31.9030],
        [50.0000, 2.5000, 0.0000, 58.0000, 24.0000, 15.0000, 19.4535],
        [50.0000, 2.5000, 0.0000, 50.0000, 3.1736, 0.5854, 1.0000],
        [50.0000, 2.5000, 0.0000, 50.0000, 3.2972, 0.0000, 1.0000],
        [50.0000, 2.5000, 0.0000, 50.0000, 1.8634, 0.5757, 1.0000],
        [50.0000, 2.5000, 0.0000, 50.0000, 3.2592, 0.3350, 1.0000],
        [60.2574, -34.0099, 36.2677, 60.4626, -34.1751, 39.4387, 1.2644],
        [63.0109, -31.0961, -5.8663, 62.8187, -29.7946, -4.0864, 1.2630],
        [61.2901, 3.7196, -5.3901, 61.4292, 2.2480, -4.9620, 1.8731],
        [35.0831, -44.1164, 3.7933, 35.0232, -40.0716, 1.5901, 1.8645],
        [22.7233, 20.0904, -46.6940, 23.0331, 14.9730, -42.5619, 2.0373],
        [36.4612, 47.8580, 18.3852, 36.2715, 50.5065, 21.2231, 1.4146],
        [90.8027, -2.0831, 1.4410, 91.1528, -1.6435, 0.0447, 1.4441],
        [90.9257, -0.5406, -0.9208, 88.6381, -0.8985, -0.7239, 1.5381],
        [6.7747, -0.2908, -2.4247, 5.8714, -0.0985, -2.2286, 0.6377],
        [2.0776, 0.0795, -1.1350, 0.9033, -0.0636, -0.5514, 0.9082],
    ];

    #[test]
    fn delta_e2000_matches_sharma_published_test_data() {
        for (i, r) in SHARMA.iter().enumerate() {
            let de = delta_e2000_lab([r[0], r[1], r[2]], [r[3], r[4], r[5]]);
            assert!(close(de, r[6], 5e-5), "hàng {}: tính {de}, công bố {}", i + 1, r[6]);
            // đối xứng
            let de2 = delta_e2000_lab([r[3], r[4], r[5]], [r[0], r[1], r[2]]);
            assert!(close(de, de2, 1e-9), "hàng {} không đối xứng", i + 1);
        }
    }

    #[test]
    fn primaries_matrices_match_w3c_published_fractions() {
        // W3C CSS Color 4 mục 19, lin_sRGB_to_XYZ và lin_2020_to_XYZ (phân số nguyên văn).
        let srgb: Mat3 = [
            [506752.0 / 1228815.0, 87881.0 / 245763.0, 12673.0 / 70218.0],
            [87098.0 / 409605.0, 175762.0 / 245763.0, 12673.0 / 175545.0],
            [7918.0 / 409605.0, 87881.0 / 737289.0, 1001167.0 / 1053270.0],
        ];
        let rec2020: Mat3 = [
            [63426534.0 / 99577255.0, 20160776.0 / 139408157.0, 47086771.0 / 278816314.0],
            [26158966.0 / 99577255.0, 472592308.0 / 697040785.0, 8267143.0 / 139408157.0],
            [0.0, 19567812.0 / 697040785.0, 295819943.0 / 278816314.0],
        ];
        let (s, r) = (srgb_to_xyz(), rec2020_to_xyz());
        for i in 0..3 {
            for j in 0..3 {
                assert!(close(s[i][j], srgb[i][j], 1e-9), "sRGB [{i}][{j}] {} vs {}", s[i][j], srgb[i][j]);
                assert!(close(r[i][j], rec2020[i][j], 1e-9), "Rec2020 [{i}][{j}] {} vs {}", r[i][j], rec2020[i][j]);
            }
        }
    }

    #[test]
    fn white_maps_to_white_between_spaces() {
        let w = mat_vec(&rec2020_to_srgb(), &[1.0, 1.0, 1.0]);
        for c in w {
            assert!(close(c, 1.0, 1e-9), "{w:?}");
        }
        let back = mat_vec(&srgb_to_rec2020(), &[1.0, 1.0, 1.0]);
        for c in back {
            assert!(close(c, 1.0, 1e-9));
        }
    }

    #[test]
    fn srgb_transfer_roundtrip_and_known_points() {
        for i in 0..=100 {
            let x = i as f64 / 100.0;
            assert!(close(srgb_decode(srgb_encode(x)), x, 1e-12));
        }
        assert!(close(srgb_encode(0.0), 0.0, 1e-15));
        assert!(close(srgb_encode(1.0), 1.0, 1e-12));
        // ngưỡng nối: 0.0031308 * 12.92 = 0.04044...
        assert!(close(srgb_encode(0.0031308), 12.92 * 0.0031308, 1e-6));
        // đối xứng mở rộng
        assert!(close(srgb_encode(-0.5), -srgb_encode(0.5), 1e-15));
    }

    #[test]
    fn oklab_matches_ottosson_published_samples() {
        // Bảng "example XYZ and Oklab pairs" của Ottosson, làm tròn 3 chữ số.
        let cases: [([f64; 3], [f64; 3]); 4] = [
            ([0.950, 1.000, 1.089], [1.000, 0.000, 0.000]),
            ([1.000, 0.000, 0.000], [0.450, 1.236, -0.019]),
            ([0.000, 1.000, 0.000], [0.922, -0.671, 0.263]),
            ([0.000, 0.000, 1.000], [0.153, -1.415, -0.449]),
        ];
        for (xyz, lab) in cases {
            let got = xyz_to_oklab(xyz);
            for c in 0..3 {
                assert!(close(got[c], lab[c], 1.5e-3), "xyz {xyz:?}: kênh {c} tính {} công bố {}", got[c], lab[c]);
            }
        }
    }

    #[test]
    fn rec2020_white_is_oklab_white() {
        // Quan sát: L=0.99999880, a=-2.2e-5, b=-1.2e-4 (trắng suy từ xy 0.3127,0.3290). Ottosson chỉ công bố
        // "D65 -> L=1, a=0, b=0"; bảng mẫu của ông làm tròn 3 chữ số, nên dùng dung sai 5e-4. Nguyên nhân độ lệch
        // 1e-4 chưa được điều tra.
        let lab = rec2020_to_oklab([1.0, 1.0, 1.0]);
        assert!(close(lab[0], 1.0, 5e-4) && close(lab[1], 0.0, 5e-4) && close(lab[2], 0.0, 5e-4), "{lab:?}");
    }

    #[test]
    fn oklab_roundtrip_including_out_of_gamut() {
        for rgb in [[0.2, 0.4, 0.6], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.5, 0.1, 0.05], [-0.05, 0.3, 0.2]] {
            let back = oklab_to_rec2020(rec2020_to_oklab(rgb));
            for c in 0..3 {
                assert!(close(back[c], rgb[c], 1e-9), "{rgb:?} -> {back:?}");
            }
        }
    }

    #[test]
    fn lab_of_white_and_black() {
        let w = srgb_encoded_to_lab([1.0, 1.0, 1.0]);
        assert!(close(w[0], 100.0, 1e-6) && close(w[1], 0.0, 1e-4) && close(w[2], 0.0, 1e-4), "{w:?}");
        let k = srgb_encoded_to_lab([0.0, 0.0, 0.0]);
        assert!(close(k[0], 0.0, 1e-9));
    }

    #[test]
    fn delta_e_of_identical_is_zero_and_grows_with_difference() {
        assert_eq!(delta_e2000_srgb([0.3, 0.5, 0.7], [0.3, 0.5, 0.7]), 0.0);
        let small = delta_e2000_srgb([0.5, 0.5, 0.5], [0.51, 0.5, 0.5]);
        let big = delta_e2000_srgb([0.5, 0.5, 0.5], [0.6, 0.5, 0.5]);
        assert!(small > 0.0 && big > small);
    }

    fn frac(rows: [[(f64, f64); 3]; 3]) -> Mat3 {
        let mut m = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] = rows[i][j].0 / rows[i][j].1;
            }
        }
        m
    }

    fn max_diff(a: &Mat3, b: &Mat3) -> f64 {
        let mut d: f64 = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                d = d.max((a[i][j] - b[i][j]).abs());
            }
        }
        d
    }

    #[test]
    fn dest_matrices_match_the_w3c_published_rgb_to_xyz_matrices() {
        // W3C CSS Color 4, mục 19 (đọc 2026-11-13): ma trận RGB tuyến tính -> XYZ, dạng phân số chính xác (D65) và thập phân (ProPhoto, D50)
        let srgb = frac([[(506752.0, 1228815.0), (87881.0, 245763.0), (12673.0, 70218.0)], [(87098.0, 409605.0), (175762.0, 245763.0), (12673.0, 175545.0)], [(7918.0, 409605.0), (87881.0, 737289.0), (1001167.0, 1053270.0)]]);
        let p3 = frac([[(608311.0, 1250200.0), (189793.0, 714400.0), (198249.0, 1000160.0)], [(35783.0, 156275.0), (247089.0, 357200.0), (198249.0, 2500400.0)], [(0.0, 1.0), (32229.0, 714400.0), (5220557.0, 5000800.0)]]);
        let adobe = frac([[(573536.0, 994567.0), (263643.0, 1420810.0), (187206.0, 994567.0)], [(591459.0, 1989134.0), (6239551.0, 9945670.0), (374412.0, 4972835.0)], [(53769.0, 1989134.0), (351524.0, 4972835.0), (4929758.0, 4972835.0)]]);
        let r2020 = frac([[(63426534.0, 99577255.0), (20160776.0, 139408157.0), (47086771.0, 278816314.0)], [(26158966.0, 99577255.0), (472592308.0, 697040785.0), (8267143.0, 139408157.0)], [(0.0, 1.0), (19567812.0, 697040785.0), (295819943.0, 278816314.0)]]);
        let prophoto: Mat3 = [[0.79776664490064230, 0.13518129740053308, 0.03134773412839220], [0.28807482881940130, 0.71183523424187300, 0.00008993693872564], [0.0, 0.0, 0.82510460251046020]];
        for (space, want, tol) in [(OutputSpace::Srgb, srgb, 1e-12), (OutputSpace::DisplayP3, p3, 1e-12), (OutputSpace::AdobeRgb, adobe, 1e-12), (OutputSpace::Rec2020, r2020, 1e-12), (OutputSpace::ProPhoto, prophoto, 1e-8)] {
            let d = max_diff(&dest_to_xyz(space), &want);
            assert!(d < tol, "{}: lệch tối đa {d:e}", space.name());
        }
    }

    #[test]
    fn bradford_constant_maps_d65_white_to_d50_white() {
        let w65 = [D65_XY[0] / D65_XY[1], 1.0, (1.0 - D65_XY[0] - D65_XY[1]) / D65_XY[1]];
        let w50 = [D50_XY[0] / D50_XY[1], 1.0, (1.0 - D50_XY[0] - D50_XY[1]) / D50_XY[1]];
        let m = mat_vec(&BRADFORD_D65_TO_D50, &w65);
        for i in 0..3 {
            assert!((m[i] - w50[i]).abs() < 1e-6, "i={i}: {} vs {}", m[i], w50[i]);
        }
    }

    #[test]
    fn rec2020_white_maps_to_dest_white_and_srgb_is_unchanged() {
        for space in OutputSpace::ALL {
            let w = mat_vec(&rec2020_to_dest(space), &[1.0, 1.0, 1.0]);
            for c in w {
                assert!((c - 1.0).abs() < 1e-5, "{}: {w:?}", space.name());
            }
            let back = mat_mul(&dest_to_rec2020(space), &rec2020_to_dest(space));
            assert!(max_diff(&back, &[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]) < 1e-12, "{}", space.name());
        }
        assert_eq!(rec2020_to_dest(OutputSpace::Srgb), rec2020_to_srgb());
        assert_eq!(dest_to_rec2020(OutputSpace::Srgb), srgb_to_rec2020());
    }

    #[test]
    fn dest_transfer_functions_roundtrip_are_odd_and_hit_known_points() {
        for space in OutputSpace::ALL {
            assert!(close(dest_encode(space, 0.0), 0.0, 1e-15) && close(dest_encode(space, 1.0), 1.0, 1e-12), "{}", space.name());
            for i in 0..=100 {
                let x = i as f64 / 100.0;
                assert!(close(dest_decode(space, dest_encode(space, x)), x, 1e-12), "{} x={x}", space.name());
                assert!(close(dest_encode(space, -x), -dest_encode(space, x), 1e-15), "{} đối xứng x={x}", space.name());
            }
        }
        assert!(close(dest_encode(OutputSpace::AdobeRgb, 0.5), 0.5f64.powf(256.0 / 563.0), 1e-15));
        assert!(close(dest_encode(OutputSpace::ProPhoto, 0.5), 0.5f64.powf(1.0 / 1.8), 1e-15));
        assert!(close(dest_encode(OutputSpace::DisplayP3, 0.2), srgb_encode(0.2), 0.0));
        // Rec.709: đoạn tuyến tính ở dưới ngưỡng, liên tục tại ngưỡng
        let t = REC709_BETA;
        assert!(close(dest_encode(OutputSpace::Rec2020, 0.5 * t), 4.5 * 0.5 * t, 1e-15));
        assert!(close(dest_encode(OutputSpace::Rec2020, t * 0.999999), dest_encode(OutputSpace::Rec2020, t * 1.000001), 1e-5));
    }

    #[test]
    fn dest_lab_of_white_is_100_and_matches_srgb_function_for_srgb() {
        for space in OutputSpace::ALL {
            let l = dest_encoded_to_lab(space, [1.0, 1.0, 1.0]);
            assert!(close(l[0], 100.0, 1e-3) && l[1].abs() < 1e-2 && l[2].abs() < 1e-2, "{}: {l:?}", space.name());
        }
        let c = [0.3, 0.6, 0.2];
        assert_eq!(dest_encoded_to_lab(OutputSpace::Srgb, c), srgb_encoded_to_lab(c));
    }
}
