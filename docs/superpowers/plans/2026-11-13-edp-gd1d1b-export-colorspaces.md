# GĐ1d1b — Xuất file ra các không gian màu khác sRGB (Display P3, AdobeRGB, ProPhoto, Rec.2020): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d1b`; **chép đúng từng ký tự**, controller so từng byte với bản đã kiểm chứng sau mỗi task.

**Mục tiêu:** engine render được ảnh ra theo đích `OutputSpace` (sRGB, Display P3, AdobeRGB, ProPhoto, Rec.2020) với gamut mapping và mã hóa theo đích, và `edp-export` nhúng đúng profile ICC cho từng đích (TIFF 16-bit và PNG-16 mọi đích; PNG-8, JPEG, WebP chỉ sRGB, Display P3, AdobeRGB).

**Kiến trúc:** kiểu `edp_core::OutputSpace` dùng chung; hằng số đích (primaries, điểm trắng, ma trận, đường cong) ở một nơi (`reference/color.rs`) và shader WGSL sinh từ cùng hằng số; đích sRGB cho shader giống từng byte như trước. `edp_export::ColorSpace` là tên khác của `OutputSpace`. Kiểm màu độc lập bằng `verify_colorspaces.py` (bộ đọc ICC viết bằng numpy, đối chiếu lcms2 của Pillow).

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`, `wgpu`, `moxcms` 0.9.2 (đã ghim), Python (venv `spikes\.venv`: numpy, Pillow, OpenCV, scikit-image).

**Spec:** `docs/superpowers/specs/2026-11-13-edp-gd1d1b-export-colorspaces-design.md` (đã duyệt 2026-11-13). Đọc mục 1 đến 7; mục 8 là việc để sau, **không làm**.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF.
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn.
- Chạy từ thư mục `E:\Project\EDP`. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu và ảnh xuất có thể chứa người; chỉ giải mã, đếm và đo số. Bạn không mở các tệp PNG, JPEG, WebP, TIFF; chỉ chạy script đo và ghi số.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là của controller.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `crates/edp-raw`, `crates/edp-analyze`, `docs/superpowers/specs/*`, và mọi tệp ngoài danh sách "Cấu trúc tệp" của task đang làm.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Trạng thái có sẵn (controller đã làm trước khi viết plan, 2026-11-13)

- (d1) đã đóng; `target\review\e1` có `nef/arw/cr2/cr3/r6/white .f32` và `.json`; `target\review\d1\chart_src\chart.f32/json` (bảng màu S-3 sRGB mã hóa, 600×400); `target\review\c2\rebuild9.f32`. **Thiếu thì dừng và báo.**
- Controller đã chạy thử toàn bộ chuỗi ở thư mục thử `E:\tools\probe\gd1d1b` (ghi số tham chiếu ở "Kỳ vọng" từng bước): test `edp-core` 19, `edp-engine` (lib 118, `b1_parity` 4, `b2_parity` 5, `b3_parity` 4, `b3b_parity` 4, `dest_parity` 3, `gamut` 1, `golden` 3, `gpu_parity` 3, `highlight` 1), `edp-export` 38; GPU so CPU cho 4 đích × 3 backend native: ΔE2000 tối đa 0,152605, lệch 8-bit tối đa 1 (63 ca); `verify_colorspaces.py` 0 kiểm tra hỏng.

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 5 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Đường cong truyền của ProPhoto (gamma thuần 1,8) và Rec.2020 (hàm Rec.709 α = 1,09929682680944, β = 0,018053968510807) theo **profile ICC của `moxcms`**; W3C CSS Color 4 dùng ProPhoto có đoạn tuyến tính ở đáy (16/512) và Rec.2020 gamma 2,4 | file xuất mang đúng profile nhúng; phần mềm đọc ICC sẽ giải mã theo profile | không (nhất quán giữa engine và profile); ma trận primaries và điểm trắng đã đối chiếu độc lập với W3C |
| 2 | Ô màu nằm đúng trên biên gam sRGB (ví dụ xanh dương thuần (0, 0, 0,5)) nhạy: ảnh vào qua f16 đẩy ra ngoài gam một chút rồi gamut mapping (Ottosson, từ (b2) và (b3b)) gần cusp xanh dương dịch màu (ΔE2000 5,0446 ở 3 ô đích sRGB); **đã có từ trước (d1b), không phải hồi quy**; ở các đích rộng ô tương ứng nằm sâu trong gam nên sai lệch dưới 0,04 | spec mục 6 | `verify_colorspaces.py` chia ô "hẳn trong gam" (bắt buộc ΔE2000 < 1) và ô "trên biên" (INFO) |
| 3 | Recipe có LUT chạy trong miền sRGB mã hóa nên chỉ giữ gam sRGB ở mọi đích | spec mục 3.3 | mất màu ngoài gam sRGB khi có LUT |
| 4 | Sàn độ chính xác f16 của ảnh ra (GĐ1a) vẫn áp dụng cho mọi đích | spec mục 6 | không hơn mức đó |
| 5 | Chrome và Edge không chạy lại cho 4 đích mới (chỉ 3 backend native); đích sRGB giống từng byte nên kết quả (b3b) giữ nguyên | spec mục 3.7 điểm 3 | khai báo chưa chạy |
| 6 | Đích mặc định khi xuất cho Affinity (sRGB hay rộng hơn) **chưa quyết**, hoãn đến (d6) và kết quả phép thử Affinity | spec mục 5 | không |
| 7 | `export_demo --space` chỉ chạy thử trên một ảnh (NEF) ở P3 và ProPhoto, chưa kiểm bằng mắt | spec mục 3.6 | nhỏ |
| 8 | Bộ đọc ICC numpy chỉ hỗ trợ profile kiểu ma trận và TRC (`curv`, `para`) | spec mục 6 | đúng với 5 profile của `moxcms` |
| 9 | Ảnh thử gồm ảnh tổng hợp (lưới 64 ô) và bảng màu S-3; ảnh RAW thật chỉ cho `export_demo`, chỉ chủ dự án xem | spec mục 6 | không |

## Cấu trúc tệp

| Tệp | Việc | Task |
|---|---|---|
| `crates/edp-core/src/output_space.rs` (mới), `lib.rs` (sửa) | kiểu `OutputSpace` | 1 |
| `crates/edp-engine/src/reference/{color,gamut,mod}.rs` (sửa) | hằng số đích, gamut theo đích, `RenderOpts.output` | 1 |
| `crates/edp-engine/examples/compare_browser.rs`, `crates/edp-engine/tests/b3_parity.rs`, `crates/edp-wasm/src/lib.rs` (sửa) | literal `RenderOpts` thêm `..Default::default()` | 1 |
| `crates/edp-engine/src/{shader,render,testutil}.rs` (sửa), `tests/dest_parity.rs` (mới) | shader theo đích, so GPU với CPU | 2 |
| `crates/edp-export/src/{icc,exif,lib}.rs` (sửa) | ICC từng đích, EXIF, hạn chế định dạng, lỗi mới | 3 |
| `crates/edp-engine/examples/export_spaces.rs` (mới), `export_demo.rs` (sửa), `tools/export/verify_colorspaces.py`, `icc_desc.py` (mới) | ví dụ và kiểm chứng độc lập | 4 |
| `docs/gd1/GD1d1b-results.md`, `GD1d1b.json` (mới) | kết quả | 5 |
| `docs/specs/color-pipeline.md`, `export-spec.md`, `docs/architecture/architecture.md` (cập nhật) | tài liệu | 6 |


---

### Task 1: kiểu `OutputSpace` và tham chiếu CPU theo đích

**Giao diện:** Produces: `edp_core::OutputSpace {Srgb, DisplayP3, AdobeRgb, ProPhoto, Rec2020}` (`Default` = `Srgb`, `ALL`, `name()`, `supports_8bit()`, `parse(&str) -> Option<Self>`); `reference::RenderOpts { scale, output }` (có `Default`); các hàm `reference::color::{dest_to_xyz, rec2020_to_dest, dest_to_rec2020, dest_encode, dest_decode, dest_encoded_to_lab, delta_e2000_dest}`; `reference::gamut::map_rec2020_to_dest_gamut(rgb, space)`. GPU **chưa** dùng `output` (Task 2).

- [ ] **Bước 1: Tạo `crates/edp-core/src/output_space.rs`:**

**Tạo `crates/edp-core/src/output_space.rs`** (chép nguyên văn, UTF-8 không BOM, công cụ Write):

````rust
//! Không gian màu đích của ảnh xuất (spec GĐ1d1b mục 3.1). Dùng chung cho engine (render ra đích nào) và `edp-export` (nhúng ICC nào).

/// Không gian màu đích. `Srgb` là mặc định và giữ kết quả như các giai đoạn trước.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OutputSpace {
    #[default]
    Srgb,
    DisplayP3,
    AdobeRgb,
    ProPhoto,
    Rec2020,
}

impl OutputSpace {
    /// Mọi đích, theo thứ tự cố định.
    pub const ALL: [OutputSpace; 5] = [OutputSpace::Srgb, OutputSpace::DisplayP3, OutputSpace::AdobeRgb, OutputSpace::ProPhoto, OutputSpace::Rec2020];

    pub fn name(self) -> &'static str {
        match self {
            OutputSpace::Srgb => "srgb",
            OutputSpace::DisplayP3 => "display-p3",
            OutputSpace::AdobeRgb => "adobe-rgb",
            OutputSpace::ProPhoto => "prophoto",
            OutputSpace::Rec2020 => "rec2020",
        }
    }

    /// Định dạng 8-bit (PNG-8, JPEG, WebP) chỉ nhận sRGB, Display P3, AdobeRGB (export-spec mục 2); ProPhoto và Rec.2020 chỉ cho 16-bit.
    pub fn supports_8bit(self) -> bool {
        matches!(self, OutputSpace::Srgb | OutputSpace::DisplayP3 | OutputSpace::AdobeRgb)
    }

    /// Phân tích tên (không phân biệt hoa thường): `srgb`, `p3` hoặc `display-p3`, `adobe` hoặc `adobe-rgb`, `prophoto`, `rec2020`.
    pub fn parse(s: &str) -> Option<OutputSpace> {
        match s.to_ascii_lowercase().as_str() {
            "srgb" => Some(OutputSpace::Srgb),
            "p3" | "display-p3" | "displayp3" => Some(OutputSpace::DisplayP3),
            "adobe" | "adobe-rgb" | "adobergb" => Some(OutputSpace::AdobeRgb),
            "prophoto" | "pro-photo" => Some(OutputSpace::ProPhoto),
            "rec2020" | "bt2020" => Some(OutputSpace::Rec2020),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_srgb_and_names_roundtrip_through_parse() {
        assert_eq!(OutputSpace::default(), OutputSpace::Srgb);
        for s in OutputSpace::ALL {
            assert_eq!(OutputSpace::parse(s.name()), Some(s));
        }
        assert_eq!(OutputSpace::parse("P3"), Some(OutputSpace::DisplayP3));
        assert_eq!(OutputSpace::parse("xyz"), None);
    }

    #[test]
    fn only_three_spaces_allow_8bit_formats() {
        let ok: Vec<_> = OutputSpace::ALL.iter().filter(|s| s.supports_8bit()).map(|s| s.name()).collect();
        assert_eq!(ok, vec!["srgb", "display-p3", "adobe-rgb"]);
    }
}
````

- [ ] **Bước 2: Sửa `crates/edp-core/src/lib.rs`:**

**Sửa `crates/edp-core/src/lib.rs`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! edp-core: kiểu dữ liệu dùng chung. Không I/O, không GPU.
pub mod image;
pub mod recipe;

pub use image::ImageBuf;
pub use recipe::{Base, Curve, Lut, Recipe, Tone};

````

`new_string`:

````rust
//! edp-core: kiểu dữ liệu dùng chung. Không I/O, không GPU.
pub mod image;
pub mod output_space;
pub mod recipe;

pub use image::ImageBuf;
pub use output_space::OutputSpace;
pub use recipe::{Base, Curve, Lut, Recipe, Tone};

````

- [ ] **Bước 3: Sửa `crates/edp-engine/src/reference/color.rs`** (hằng số đích, hàm biến đổi và 5 test mới):

**Sửa `crates/edp-engine/src/reference/color.rs`** bằng 3 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//!   12.92, 1.055, 2.4, 0.055): W3C CSS Color 4, https://www.w3.org/TR/css-color-4/ mục 10.2 và 19.
//! - Oklab M1, M2: Björn Ottosson, https://bottosson.github.io/posts/oklab/ (M1 nhận XYZ D65 với Y=1 cho trắng).
//! - Lab và hằng số epsilon/kappa: CIE 15 (ISO 11664-4), 216/24389 và 24389/27.

pub type Mat3 = [[f64; 3]; 3];
pub type Vec3 = [f64; 3];
````

`new_string`:

````rust
//!   12.92, 1.055, 2.4, 0.055): W3C CSS Color 4, https://www.w3.org/TR/css-color-4/ mục 10.2 và 19.
//! - Oklab M1, M2: Björn Ottosson, https://bottosson.github.io/posts/oklab/ (M1 nhận XYZ D65 với Y=1 cho trắng).
//! - Lab và hằng số epsilon/kappa: CIE 15 (ISO 11664-4), 216/24389 và 24389/27.
//! - Các đích ngoài sRGB (GĐ1d1b): primaries, điểm trắng D50 và D65, hàm truyền tải và ma trận Bradford D65 sang D50 theo W3C CSS Color 4,
//!   https://www.w3.org/TR/css-color-4/ mục 10.2 đến 10.8 và 19 (đọc 2026-11-13); hàm truyền tải của ProPhoto và Rec.2020 theo profile ICC của
//!   `moxcms` 0.9.2 (spec GĐ1d1b mục 2 và 5) chứ không theo W3C (đoạn tuyến tính của ProPhoto; gamma 2,4 của Rec.2020).

use edp_core::OutputSpace;

pub type Mat3 = [[f64; 3]; 3];
pub type Vec3 = [f64; 3];
````

Edit 2, `old_string`:

````rust
    let f = |t: f64| if t > eps { t.cbrt() } else { (kappa * t + 16.0) / 116.0 };
    let (fx, fy, fz) = (f(xyz[0] / w[0]), f(xyz[1] / w[1]), f(xyz[2] / w[2]));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// CIEDE2000 theo Sharma, Wu, Dalal (2005), kg = kl = kc = kh = 1.
````

`new_string`:

````rust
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
````

Edit 3, `old_string`:

````rust
        let big = delta_e2000_srgb([0.5, 0.5, 0.5], [0.6, 0.5, 0.5]);
        assert!(small > 0.0 && big > small);
    }
}

````

`new_string`:

````rust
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

````

- [ ] **Bước 4: Sửa `crates/edp-engine/src/reference/gamut.rs`:**

**Sửa `crates/edp-engine/src/reference/gamut.rs`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! - `clip_halley`: bản chép đúng thuật toán của tác giả (f64), chỉ dùng để kiểm và để chẩn đoán. Từ GĐ1b3b shader KHÔNG còn dùng bước
//!   Halley cho giao điểm mà quét rồi chia đôi như `clip_bisect` (xem `GAMUT_SCAN_STEPS`).
use super::color::*;

/// alpha của adaptive L0 (tác giả: "a good default choice would be adaptive L0 with alpha = 0.05").
pub const GAMUT_ALPHA: f64 = 0.05;
````

`new_string`:

````rust
//! - `clip_halley`: bản chép đúng thuật toán của tác giả (f64), chỉ dùng để kiểm và để chẩn đoán. Từ GĐ1b3b shader KHÔNG còn dùng bước
//!   Halley cho giao điểm mà quét rồi chia đôi như `clip_bisect` (xem `GAMUT_SCAN_STEPS`).
use super::color::*;
use edp_core::OutputSpace;

/// alpha của adaptive L0 (tác giả: "a good default choice would be adaptive L0 with alpha = 0.05").
pub const GAMUT_ALPHA: f64 = 0.05;
````

Edit 2, `old_string`:

````rust
    oklab_o_to_srgb([lc, cc * a_, cc * b_])
}

/// Gamut mapping cho một pixel linear Rec.2020 (đích sRGB), dùng tham chiếu chia đôi. Pixel trong gam trả nguyên.
pub fn map_rec2020_to_srgb_gamut(rgb: Vec3) -> Vec3 {
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
````

`new_string`:

````rust
    oklab_o_to_srgb([lc, cc * a_, cc * b_])
}

/// Như `clip_bisect` nhưng gam đích là gam RGB tuyến tính của `m_dest_from_srgb` (ma trận linear sRGB -> linear đích, spec GĐ1d1b mục 3.3):
/// `s` là màu linear sRGB (có thể ngoài gam sRGB); hình học Oklab (L, C, hue) và đường chiếu giữ nguyên, chỉ vị từ "trong gam" xét theo
/// tọa độ đích. Trả về màu linear của đích; pixel trong gam đích trả nguyên (đã đổi sang tọa độ đích).
pub fn clip_bisect_dest(s: Vec3, alpha: f64, m_dest_from_srgb: &Mat3) -> Vec3 {
    let d = mat_vec(m_dest_from_srgb, &s);
    if in_gamut(&d) {
        return d;
    }
    let (l1, c1, a_, b_) = polar(s);
    let l0 = adaptive_l0(l1, c1, alpha);
    let at = |t: f64| mat_vec(m_dest_from_srgb, &oklab_o_to_srgb([l0 * (1.0 - t) + t * l1, t * c1 * a_, t * c1 * b_]));
    let inside = |v: &Vec3| v.iter().all(|x| *x >= 0.0 && *x <= 1.0);
    let n = 512;
    let (mut lo, mut hi) = (0.0, 1.0);
    for i in 1..=n {
        let t = i as f64 / n as f64;
        if !inside(&at(t)) {
            hi = t;
            lo = (i - 1) as f64 / n as f64;
            break;
        }
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if inside(&at(mid)) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(lo)
}

/// Gamut mapping cho một pixel linear Rec.2020 theo gam của đích `space`. `Srgb` dùng đúng `map_rec2020_to_srgb_gamut`. Pixel trong gam trả nguyên.
pub fn map_rec2020_to_dest_gamut(rgb: Vec3, space: OutputSpace) -> Vec3 {
    if space == OutputSpace::Srgb {
        return map_rec2020_to_srgb_gamut(rgb);
    }
    let to_dest = rec2020_to_dest(space);
    if in_gamut(&mat_vec(&to_dest, &rgb)) {
        return rgb;
    }
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    let m_dest_from_srgb = mat_mul(&to_dest, &srgb_to_rec2020());
    mat_vec(&dest_to_rec2020(space), &clip_bisect_dest(s, GAMUT_ALPHA, &m_dest_from_srgb))
}

/// Gamut mapping cho một pixel linear Rec.2020 (đích sRGB), dùng tham chiếu chia đôi. Pixel trong gam trả nguyên.
pub fn map_rec2020_to_srgb_gamut(rgb: Vec3) -> Vec3 {
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
````

- [ ] **Bước 5: Sửa `crates/edp-engine/src/reference/mod.rs`** (`Prepared.output`, `RenderOpts`, pixel theo đích, 5 test mới, literal `RenderOpts` trong test):

**Sửa `crates/edp-engine/src/reference/mod.rs`** bằng 9 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
use color::*;
use coloradj::{ColorOps, Grade, HslBand, Wheel};
use edp_core::recipe::WbMode;
use edp_core::{ImageBuf, Recipe};
use lut::Lut3D;
use tone::Zones;
````

`new_string`:

````rust
use color::*;
use coloradj::{ColorOps, Grade, HslBand, Wheel};
use edp_core::recipe::WbMode;
use edp_core::OutputSpace;
use edp_core::{ImageBuf, Recipe};
use lut::Lut3D;
use tone::Zones;
````

Edit 2, `old_string`:

````rust
    /// Khử nhiễu (None khi luma và chroma đều 0).
    pub denoise: Option<DenoiseOp>,
    pub lut: Option<(&'a Lut3D, f64)>, // (LUT, intensity 0..1)
}

/// Sharpen đã chia thang: amount = slider/100, radius (px của ảnh đầu ra), masking = slider/100.
````

`new_string`:

````rust
    /// Khử nhiễu (None khi luma và chroma đều 0).
    pub denoise: Option<DenoiseOp>,
    pub lut: Option<(&'a Lut3D, f64)>, // (LUT, intensity 0..1)
    /// Đích màu của đầu ra (mặc định sRGB); `render_with` đặt theo `RenderOpts.output`.
    pub output: OutputSpace,
}

/// Sharpen đã chia thang: amount = slider/100, radius (px của ảnh đầu ra), masking = slider/100.
````

Edit 3, `old_string`:

````rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderOpts {
    pub scale: f64,
}

impl Default for RenderOpts {
    fn default() -> Self {
        RenderOpts { scale: 1.0 }
    }
}

````

`new_string`:

````rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderOpts {
    pub scale: f64,
    /// Đích màu của ảnh ra (spec GĐ1d1b); mặc định sRGB, giữ kết quả như các giai đoạn trước.
    pub output: OutputSpace,
}

impl Default for RenderOpts {
    fn default() -> Self {
        RenderOpts { scale: 1.0, output: OutputSpace::Srgb }
    }
}

````

Edit 4, `old_string`:

````rust
    let clarity = if d.clarity != 0.0 { Some(d.clarity / 100.0) } else { None };
    let sharpen = if d.sharpen.amount != 0.0 { Some(SharpenOp { amount: d.sharpen.amount / 100.0, radius: d.sharpen.radius, masking: d.sharpen.masking / 100.0 }) } else { None };
    let denoise = if d.denoise.luma != 0.0 || d.denoise.chroma != 0.0 { Some(DenoiseOp { luma: d.denoise.luma / 100.0, chroma: d.denoise.chroma / 100.0 }) } else { None };
    Ok(Prepared { wb, exposure_ev: recipe.base.exposure, zones, contrast_g, curve_table, color: color_ops(recipe), clarity, sharpen, denoise, lut })
}

/// Các phép màu của Recipe (slider chia 100); `None` khi không có phép nào tác động.
````

`new_string`:

````rust
    let clarity = if d.clarity != 0.0 { Some(d.clarity / 100.0) } else { None };
    let sharpen = if d.sharpen.amount != 0.0 { Some(SharpenOp { amount: d.sharpen.amount / 100.0, radius: d.sharpen.radius, masking: d.sharpen.masking / 100.0 }) } else { None };
    let denoise = if d.denoise.luma != 0.0 || d.denoise.chroma != 0.0 { Some(DenoiseOp { luma: d.denoise.luma / 100.0, chroma: d.denoise.chroma / 100.0 }) } else { None };
    Ok(Prepared { wb, exposure_ev: recipe.base.exposure, zones, contrast_g, curve_table, color: color_ops(recipe), clarity, sharpen, denoise, lut, output: OutputSpace::Srgb })
}

/// Các phép màu của Recipe (slider chia 100); `None` khi không có phép nào tác động.
````

Edit 5, `old_string`:

````rust
    if let Some(c) = &p.color {
        rgb = coloradj::apply_color(rgb, c);
    }
    // 6b. gamut mapping về trong gam sRGB, giữ hue (Ottosson adaptive L0); luôn bật; pixel trong gam không đổi
    if gamut_map {
        rgb = gamut::map_rec2020_to_srgb_gamut(rgb);
    }
    // 7. LUT 3D trong không gian sRGB mã hóa; cắt từng kênh về [0,1] trước khi tra chỉ còn là bảo vệ sai số làm tròn
    if let Some((lut, k)) = &p.lut {
````

`new_string`:

````rust
    if let Some(c) = &p.color {
        rgb = coloradj::apply_color(rgb, c);
    }
    // 6b. gamut mapping về trong gam, giữ hue (Ottosson adaptive L0); luôn bật; pixel trong gam không đổi. Gam sRGB khi đích là sRGB hoặc khi có LUT
    // (LUT làm việc trong miền sRGB mã hóa [0, 1]); ngược lại gam của đích (spec GĐ1d1b mục 3.3).
    if gamut_map {
        rgb = if p.lut.is_some() || p.output == OutputSpace::Srgb { gamut::map_rec2020_to_srgb_gamut(rgb) } else { gamut::map_rec2020_to_dest_gamut(rgb, p.output) };
    }
    // 7. LUT 3D trong không gian sRGB mã hóa; cắt từng kênh về [0,1] trước khi tra chỉ còn là bảo vệ sai số làm tròn
    if let Some((lut, k)) = &p.lut {
````

Edit 6, `old_string`:

````rust
        lab[0] = detail::apply_sharpen(lab[0], b, sh.amount, sh.masking);
        rgb = oklab_to_rec2020(lab);
    }
    // 9. biến đổi đầu ra: sang sRGB, mã hóa, cắt
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    [srgb_encode(s[0]).clamp(0.0, 1.0), srgb_encode(s[1]).clamp(0.0, 1.0), srgb_encode(s[2]).clamp(0.0, 1.0)]
}

fn l_plane(px: &[Vec3]) -> Vec<f64> {
````

`new_string`:

````rust
        lab[0] = detail::apply_sharpen(lab[0], b, sh.amount, sh.masking);
        rgb = oklab_to_rec2020(lab);
    }
    // 9. biến đổi đầu ra: sang RGB của đích, mã hóa theo đích, cắt
    let s = mat_vec(&rec2020_to_dest(p.output), &rgb);
    [dest_encode(p.output, s[0]).clamp(0.0, 1.0), dest_encode(p.output, s[1]).clamp(0.0, 1.0), dest_encode(p.output, s[2]).clamp(0.0, 1.0)]
}

fn l_plane(px: &[Vec3]) -> Vec<f64> {
````

Edit 7, `old_string`:

````rust

/// Render cả ảnh với tùy chọn (hệ số `scale`).
pub fn render_with(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, opts: RenderOpts) -> Result<ImageBuf, String> {
    let prep = prepare(recipe, lut)?;
    Ok(render_image_impl(&prep, image, opts, true))
}

````

`new_string`:

````rust

/// Render cả ảnh với tùy chọn (hệ số `scale`).
pub fn render_with(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, opts: RenderOpts) -> Result<ImageBuf, String> {
    let mut prep = prepare(recipe, lut)?;
    prep.output = opts.output;
    Ok(render_image_impl(&prep, image, opts, true))
}

````

Edit 8, `old_string`:

````rust
        let small = ImageBuf::new(64, 48, small_data).unwrap();
        let rc = r(r#"{"detail":{"sharpen":{"amount":100,"radius":2,"masking":0}}}"#);
        let full_out = render(&rc, None, &big).unwrap();
        let right = render_with(&rc, None, &small, RenderOpts { scale: 0.5 }).unwrap();
        let wrong = render_with(&rc, None, &small, RenderOpts { scale: 1.0 }).unwrap();
        let err = |small_out: &ImageBuf| -> f64 {
            let mut sum = 0.0;
            for y in 0..48 {
````

`new_string`:

````rust
        let small = ImageBuf::new(64, 48, small_data).unwrap();
        let rc = r(r#"{"detail":{"sharpen":{"amount":100,"radius":2,"masking":0}}}"#);
        let full_out = render(&rc, None, &big).unwrap();
        let right = render_with(&rc, None, &small, RenderOpts { scale: 0.5, ..Default::default() }).unwrap();
        let wrong = render_with(&rc, None, &small, RenderOpts { scale: 1.0, ..Default::default() }).unwrap();
        let err = |small_out: &ImageBuf| -> f64 {
            let mut sum = 0.0;
            for y in 0..48 {
````

Edit 9, `old_string`:

````rust
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        assert!(render(&r(r#"{"lut":{"id":"x"}}"#), None, &img).is_err());
    }
}

````

`new_string`:

````rust
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        assert!(render(&r(r#"{"lut":{"id":"x"}}"#), None, &img).is_err());
    }

    fn render_px(rgb2020: [f32; 3], space: OutputSpace) -> [f64; 3] {
        let img = ImageBuf::new(1, 1, rgb2020.to_vec()).unwrap();
        let o = render_with(&r("{}"), None, &img, RenderOpts { output: space, ..Default::default() }).unwrap();
        [o.data[0] as f64, o.data[1] as f64, o.data[2] as f64]
    }

    /// linear Rec.2020 của một màu cho bằng linear RGB của đích.
    fn from_dest(space: OutputSpace, lin: [f64; 3]) -> [f32; 3] {
        let o = mat_vec(&dest_to_rec2020(space), &lin);
        [o[0] as f32, o[1] as f32, o[2] as f32]
    }

    #[test]
    fn default_output_is_srgb_and_matches_the_explicit_srgb_render() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 1.3, 0.3]).unwrap();
        let a = render(&r(r#"{"color":{"saturation":40}}"#), None, &img).unwrap();
        let b = render_with(&r(r#"{"color":{"saturation":40}}"#), None, &img, RenderOpts { output: OutputSpace::Srgb, ..Default::default() }).unwrap();
        assert_eq!(a.data, b.data);
    }

    #[test]
    fn neutral_gray_encodes_with_the_destination_function() {
        for space in OutputSpace::ALL {
            let o = render_px([0.18, 0.18, 0.18], space);
            let e = dest_encode(space, 0.18) as f32 as f64;
            for c in o {
                assert!((c - e).abs() < 1e-6, "{}: {o:?} vs {e}", space.name());
            }
        }
    }

    #[test]
    fn colors_inside_a_wide_gamut_but_outside_srgb_are_kept_not_clipped() {
        // đỏ thuần của đích ở độ sáng tuyến tính 0,5: nằm trong gam đích, ngoài gam sRGB (đỏ P3, xanh lá AdobeRGB, đỏ và xanh lá ProPhoto)
        for (space, lin) in [
            (OutputSpace::DisplayP3, [0.5, 0.0, 0.0]),
            (OutputSpace::AdobeRgb, [0.0, 0.5, 0.0]),
            (OutputSpace::ProPhoto, [0.5, 0.0, 0.0]),
            (OutputSpace::ProPhoto, [0.0, 0.5, 0.0]),
            (OutputSpace::Rec2020, [0.0, 0.5, 0.0]),
        ] {
            let o = render_px(from_dest(space, lin), space);
            for c in 0..3 {
                // so trong miền tuyến tính: ảnh vào f32 làm tròn nên kênh bằng 0 có thể lệch cỡ 1e-8, mã hóa gamma phóng đại sai lệch gần 0
                assert!((dest_decode(space, o[c]) - lin[c]).abs() < 2e-6, "{} {lin:?}: {o:?}", space.name());
            }
            // và quả thật ngoài gam sRGB (nên đích sRGB phải đổi màu này)
            let s = mat_vec(&rec2020_to_srgb(), &mat_vec(&dest_to_rec2020(space), &lin));
            assert!(s.iter().any(|v| *v < -1e-3 || *v > 1.0 + 1e-3), "{} {lin:?} phải ngoài gam sRGB: {s:?}", space.name());
        }
    }

    #[test]
    fn colors_outside_the_destination_gamut_are_mapped_inside_and_keep_hue() {
        // xanh lá thuần của Rec.2020 nằm ngoài gam P3, AdobeRGB và sRGB
        let g = [0.0f32, 0.6, 0.0];
        for space in [OutputSpace::DisplayP3, OutputSpace::AdobeRgb, OutputSpace::Srgb] {
            let o = render_px(g, space);
            assert!(o.iter().all(|v| (0.0..=1.0).contains(v)), "{}: {o:?}", space.name());
            // đưa kết quả về Rec.2020 tuyến tính, so hue Oklab với đầu vào
            let lin = [dest_decode(space, o[0]), dest_decode(space, o[1]), dest_decode(space, o[2])];
            let back = mat_vec(&dest_to_rec2020(space), &lin);
            let (hin, hout) = (rec2020_to_oklab([0.0, 0.6, 0.0]), rec2020_to_oklab(back));
            let (ain, aout) = (hin[2].atan2(hin[1]), hout[2].atan2(hout[1]));
            assert!((ain - aout).abs() < 5e-3, "{}: hue {ain} so với {aout}", space.name());
        }
        // Rec.2020 là gam của không gian làm việc: cùng màu đó nằm trọn trong gam, giữ nguyên
        let o = render_px(g, OutputSpace::Rec2020);
        assert!((o[1] - dest_encode(OutputSpace::Rec2020, 0.6)).abs() < 2e-6 && o[0].abs() < 1e-6 && o[2].abs() < 1e-6, "{o:?}");
    }

    #[test]
    fn lut_keeps_the_srgb_gamut_before_the_lut_on_wide_destinations() {
        // Recipe có LUT: gamut mapping về sRGB trước LUT (spec GĐ1d1b mục 3.3), nên màu ngoài gam sRGB bị đưa vào gam sRGB dù đích là P3
        let lut = Lut3D::identity(33);
        let rc = r(r#"{"lut":{"id":"id.cube","intensity":100}}"#);
        let img = ImageBuf::new(1, 1, from_dest(OutputSpace::DisplayP3, [0.5, 0.0, 0.0]).to_vec()).unwrap();
        let with_lut = render_with(&rc, Some(&lut), &img, RenderOpts { output: OutputSpace::DisplayP3, ..Default::default() }).unwrap();
        let no_lut = render_with(&r("{}"), None, &img, RenderOpts { output: OutputSpace::DisplayP3, ..Default::default() }).unwrap();
        // không LUT: đỏ P3 giữ đúng (R mã hóa của 0,5, G và B bằng 0); có LUT: đã bị kẹp vào gam sRGB nên R nhỏ hơn
        assert!((no_lut.data[0] as f64 - dest_encode(OutputSpace::DisplayP3, 0.5)).abs() < 2e-6);
        assert!(with_lut.data[0] < no_lut.data[0] - 1e-3, "{:?} vs {:?}", with_lut.data, no_lut.data);
    }
}

````

- [ ] **Bước 6: Cập nhật literal `RenderOpts` ở ba tệp khác** (thêm `..Default::default()` để biên dịch):

**Sửa `crates/edp-engine/examples/compare_browser.rs`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
                continue;
            }
        };
        let cpu = edp_engine::reference::render_with(&recipe, lut.as_ref(), &big.quantize_f16(), edp_engine::reference::RenderOpts { scale }).unwrap();
        let dc = diff(&out, &cpu);
        worst_cpu = worst_cpu.max(dc.max_de2000);
        worst_cpu_level = worst_cpu_level.max(dc.max_level8);
````

`new_string`:

````rust
                continue;
            }
        };
        let cpu = edp_engine::reference::render_with(&recipe, lut.as_ref(), &big.quantize_f16(), edp_engine::reference::RenderOpts { scale, ..Default::default() }).unwrap();
        let dc = diff(&out, &cpu);
        worst_cpu = worst_cpu.max(dc.max_de2000);
        worst_cpu_level = worst_cpu_level.max(dc.max_level8);
````

**Sửa `crates/edp-engine/tests/b3_parity.rs`** bằng 3 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
        .iter()
        .map(|(_, r, sc)| {
            let lut = lut_for(r);
            reference::render_with(r, lut.as_ref(), &img.quantize_f16(), RenderOpts { scale: *sc }).unwrap()
        })
        .collect();
    for (bname, sel) in backends() {
````

`new_string`:

````rust
        .iter()
        .map(|(_, r, sc)| {
            let lut = lut_for(r);
            reference::render_with(r, lut.as_ref(), &img.quantize_f16(), RenderOpts { scale: *sc, ..Default::default() }).unwrap()
        })
        .collect();
    for (bname, sel) in backends() {
````

Edit 2, `old_string`:

````rust
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        for (i, (name, r, sc)) in cases.iter().enumerate() {
            let lut = lut_for(r);
            let gpu = pollster::block_on(rd.render_with(r, lut.as_ref(), &img, RenderOpts { scale: *sc })).unwrap();
            let d = diff(&gpu, &cpu[i]);
            if d.max_de2000 > worst_de {
                worst_de = d.max_de2000;
````

`new_string`:

````rust
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        for (i, (name, r, sc)) in cases.iter().enumerate() {
            let lut = lut_for(r);
            let gpu = pollster::block_on(rd.render_with(r, lut.as_ref(), &img, RenderOpts { scale: *sc, ..Default::default() })).unwrap();
            let d = diff(&gpu, &cpu[i]);
            if d.max_de2000 > worst_de {
                worst_de = d.max_de2000;
````

Edit 3, `old_string`:

````rust
        let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (name, r, sc) in detail_cases() {
            let lut = lut_for(&r);
            let opts = RenderOpts { scale: sc };
            let whole = pollster::block_on(rd.render_with(&r, lut.as_ref(), &img, opts)).unwrap();
            // gồm tile hẹp hơn halo (7 px) và tile không chia hết
            for (tw, th) in [(37u32, 23u32), (101, 16), (7, 200)] {
````

`new_string`:

````rust
        let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (name, r, sc) in detail_cases() {
            let lut = lut_for(&r);
            let opts = RenderOpts { scale: sc, ..Default::default() };
            let whole = pollster::block_on(rd.render_with(&r, lut.as_ref(), &img, opts)).unwrap();
            // gồm tile hẹp hơn halo (7 px) và tile không chia hết
            for (tw, th) in [(37u32, 23u32), (101, 16), (7, 200)] {
````

**Sửa `crates/edp-wasm/src/lib.rs`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
    let image = ImageBuf::new(width, height, rgb).map_err(err)?;
    let lut = if cube_text.trim().is_empty() { None } else { Some(Lut3D::parse_cube(&cube_text).map_err(err)?) };
    let mut r = take_renderer().await.map_err(err)?;
    let out = r.render_with(&recipe, lut.as_ref(), &image, RenderOpts { scale }).await;
    RENDERER.with(|c| *c.borrow_mut() = Some(r));
    Ok(out.map_err(err)?.data)
}
````

`new_string`:

````rust
    let image = ImageBuf::new(width, height, rgb).map_err(err)?;
    let lut = if cube_text.trim().is_empty() { None } else { Some(Lut3D::parse_cube(&cube_text).map_err(err)?) };
    let mut r = take_renderer().await.map_err(err)?;
    let out = r.render_with(&recipe, lut.as_ref(), &image, RenderOpts { scale, ..Default::default() }).await;
    RENDERER.with(|c| *c.borrow_mut() = Some(r));
    Ok(out.map_err(err)?.data)
}
````

- [ ] **Bước 7: Build và test.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo test -p edp-core -j 2 -- --test-threads=1`. Kỳ vọng `test result: ok. 19 passed; 0 failed`. Rồi `cargo test -p edp-engine --lib -j 2 -- --test-threads=1` (kỳ vọng `ok. 118 passed; 0 failed`; trong đó 10 test mới ở `reference::color` và `reference::tests`), `cargo check -p edp-engine --tests -j 2` và `cargo check -p edp-wasm -j 2` (kỳ vọng `Finished`, không `error`; **cảnh báo `warning`: ghi nguyên văn nếu có**); `cargo check -p edp-engine --examples -j 2` kỳ vọng **đúng một lỗi** `E0063 missing field output` ở `examples\export_demo.rs:86` (Task 4 Bước 2 sửa tệp này; **không sửa ở Task 1**), mọi example khác không lỗi. Ghi đầu ra.

- [ ] **Bước 8: Báo cáo** vào tệp báo cáo: danh sách tệp sửa/tạo, mọi lệnh và kết quả, mọi bất thường. Controller sẽ so từng byte các tệp với bản đã kiểm chứng.


---

### Task 2: shader WGSL, kết xuất GPU theo đích và test so GPU với CPU

**Giao diện:** Consumes: Task 1 (`OutputSpace`, `RenderOpts.output`, `dest_*`, `diff` CPU). Produces: `OpSig.output: OutputSpace` (khóa pipeline); `testutil::diff_dest(space, a, b)`; test `tests/dest_parity.rs`. Đích sRGB cho shader **giống từng byte** như trước.

- [ ] **Bước 1: Sửa `crates/edp-engine/src/shader.rs`:**

**Sửa `crates/edp-engine/src/shader.rs`** bằng 12 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! `reference::color` (cùng một nguồn số liệu) và in ra với độ chính xác f32; tham số thẩm mỹ lấy từ `params`.
use crate::params::*;
use crate::reference::color::*;
use crate::reference::gamut::{GAMUT_ALPHA, GAMUT_BISECT_STEPS, GAMUT_C_EPS, GAMUT_EPS_IN, GAMUT_SCAN_STEPS, LMSP_FROM_LAB_O, LMS_FROM_SRGB_O, SRGB_FROM_LMS_O};

/// Chữ ký các phép có mặt; dùng làm khóa cache pipeline.
````

`new_string`:

````rust
//! `reference::color` (cùng một nguồn số liệu) và in ra với độ chính xác f32; tham số thẩm mỹ lấy từ `params`.
use crate::params::*;
use crate::reference::color::*;
use edp_core::OutputSpace;
use crate::reference::gamut::{GAMUT_ALPHA, GAMUT_BISECT_STEPS, GAMUT_C_EPS, GAMUT_EPS_IN, GAMUT_SCAN_STEPS, LMSP_FROM_LAB_O, LMS_FROM_SRGB_O, SRGB_FROM_LMS_O};

/// Chữ ký các phép có mặt; dùng làm khóa cache pipeline.
````

Edit 2, `old_string`:

````rust
    pub sharpen: bool,
    /// Khử nhiễu (GĐ1b3b): thêm lượt `Den` và lượt non-local means trước các lượt còn lại; các lượt đó đọc `Lab` đã khử nhiễu.
    pub denoise: bool,
}

/// Lượt của pipeline. `Whole` là lượt hợp nhất duy nhất khi không có phép lân cận (giống hệt các giai đoạn trước).
````

`new_string`:

````rust
    pub sharpen: bool,
    /// Khử nhiễu (GĐ1b3b): thêm lượt `Den` và lượt non-local means trước các lượt còn lại; các lượt đó đọc `Lab` đã khử nhiễu.
    pub denoise: bool,
    /// Đích màu của đầu ra (spec GĐ1d1b). `Srgb` sinh đúng văn bản shader của các giai đoạn trước.
    pub output: OutputSpace,
}

/// Lượt của pipeline. `Whole` là lượt hợp nhất duy nhất khi không có phép lân cận (giống hệt các giai đoạn trước).
````

Edit 3, `old_string`:

````rust
impl OpSig {
    /// Chữ ký không có phép nào (chỉ biến đổi đầu ra).
    pub fn none() -> OpSig {
        OpSig { wb: false, exposure: false, zones: false, contrast: false, curve: false, lut: false, sat: false, vib: false, hsl: false, grade: false, clarity: false, sharpen: false, denoise: false }
    }
}

````

`new_string`:

````rust
impl OpSig {
    /// Chữ ký không có phép nào (chỉ biến đổi đầu ra).
    pub fn none() -> OpSig {
        OpSig { wb: false, exposure: false, zones: false, contrast: false, curve: false, lut: false, sat: false, vib: false, hsl: false, grade: false, clarity: false, sharpen: false, denoise: false, output: OutputSpace::Srgb }
    }
}

````

Edit 4, `old_string`:

````rust

fn zone_consts(prefix: &str, z: &Zone) -> String {
    format!("const {prefix}_LO: f32 = {};\nconst {prefix}_HI: f32 = {};\nconst {prefix}_R: f32 = {};\n", f(z.lo), f(z.hi), f(z.range_ev))
}

/// Lượt hợp nhất (không có clarity và sharpen).
````

`new_string`:

````rust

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
````

Edit 5, `old_string`:

````rust
    s.push_str(&rows("G_SRGB_FROM_LMS", &SRGB_FROM_LMS_O));
    s.push_str(&format!("const GAMUT_EPS_IN: f32 = {};\nconst GAMUT_C_EPS: f32 = {};\nconst GAMUT_ALPHA: f32 = {};\n", f(GAMUT_EPS_IN), f(GAMUT_C_EPS), f(GAMUT_ALPHA)));
    s.push_str(&format!("const GAMUT_SCAN_STEPS: i32 = {GAMUT_SCAN_STEPS};\nconst GAMUT_BISECT_STEPS: i32 = {GAMUT_BISECT_STEPS};\n"));
    s.push_str(&format!(
        "const COLOR_GATE_C: f32 = {};\nconst VIB_C_LO: f32 = {};\nconst VIB_C_HI: f32 = {};\nconst VIB_SKIN_HUE: f32 = {};\nconst VIB_SKIN_HALF: f32 = {};\nconst VIB_SKIN_PROTECT: f32 = {};\n",
        f(COLOR_GATE_C), f(VIB_C_LO), f(VIB_C_HI), f(VIB_SKIN_HUE), f(VIB_SKIN_HALF), f(VIB_SKIN_PROTECT)
````

`new_string`:

````rust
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
````

Edit 6, `old_string`:

````rust
    return vec3<f32>(l, a, b);
}

// ---- Gamut mapping (spec GĐ1b2 mục 3.8): Björn Ottosson, "sRGB gamut clipping", adaptive L0 (xem reference/gamut.rs, giấy phép MIT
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
"#,
    );
    // phép lân cận (GĐ1b3a): trọng số vùng tông giữa, clarity, mặt nạ và sharpen, theo từng giá trị L
    s.push_str(
        r#"
````

`new_string`:

````rust
    return vec3<f32>(l, a, b);
}

"#,
    );
    s.push_str(&gamut_wgsl(sig));
    // phép lân cận (GĐ1b3a): trọng số vùng tông giữa, clarity, mặt nạ và sharpen, theo từng giá trị L
    s.push_str(
        r#"
````

Edit 7, `old_string`:

````rust
            push_src_load(&mut s, sig, "P.region");
            push_pre_ops(&mut s, sig);
            push_mid_ops(&mut s, sig);
            push_output_store(&mut s);
        }
        Stage::Den => {
            s.push_str("    if (gid.x >= P.rect0.z || gid.y >= P.rect0.w) {\n        return;\n    }\n");
````

`new_string`:

````rust
            push_src_load(&mut s, sig, "P.region");
            push_pre_ops(&mut s, sig);
            push_mid_ops(&mut s, sig);
            push_output_store(&mut s, sig);
        }
        Stage::Den => {
            s.push_str("    if (gid.x >= P.rect0.z || gid.y >= P.rect0.w) {\n        return;\n    }\n");
````

Edit 8, `old_string`:

````rust
            if inter {
                s.push_str("    textureStore(out_a, gi, vec4<f32>(rgb, 1.0));\n    textureStore(out_l, gi, vec4<f32>(to_oklab(rgb).x, 0.0, 0.0, 0.0));\n");
            } else {
                push_output_store(&mut s);
            }
        }
        Stage::Post => {
````

`new_string`:

````rust
            if inter {
                s.push_str("    textureStore(out_a, gi, vec4<f32>(rgb, 1.0));\n    textureStore(out_l, gi, vec4<f32>(to_oklab(rgb).x, 0.0, 0.0, 0.0));\n");
            } else {
                push_output_store(&mut s, sig);
            }
        }
        Stage::Post => {
````

Edit 9, `old_string`:

````rust
            s.push_str("    let q = vec2<i32>(i32(gid.x + P.region.x - P.rect.x), i32(gid.y + P.region.y - P.rect.y));\n");
            s.push_str("    var rgb = textureLoad(in_a, q, 0).rgb;\n    let bl = textureLoad(in_b, q, 0).r;\n");
            s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = apply_sharpen_l(lab.x, bl);\n        rgb = from_oklab(lab);\n    }\n");
            push_output_store(&mut s);
        }
    }
    s.push_str("}\n");
````

`new_string`:

````rust
            s.push_str("    let q = vec2<i32>(i32(gid.x + P.region.x - P.rect.x), i32(gid.y + P.region.y - P.rect.y));\n");
            s.push_str("    var rgb = textureLoad(in_a, q, 0).rgb;\n    let bl = textureLoad(in_b, q, 0).r;\n");
            s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = apply_sharpen_l(lab.x, bl);\n        rgb = from_oklab(lab);\n    }\n");
            push_output_store(&mut s, sig);
        }
    }
    s.push_str("}\n");
````

Edit 10, `old_string`:

````rust
    }
}

/// Biến đổi đầu ra (sang sRGB, mã hóa, cắt) và ghi vào `dst`.
fn push_output_store(s: &mut String) {
    s.push_str(
        r#"    let so = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    let oc = clamp(vec3<f32>(srgb_encode(so.x), srgb_encode(so.y), srgb_encode(so.z)), vec3<f32>(0.0), vec3<f32>(1.0));
````

`new_string`:

````rust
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
````

Edit 11, `old_string`:

````rust
        let none = build(OpSig::none());
        assert!(!none.contains("exp2(P.exposure)") && !none.contains("tone_value(lab.x)") && !none.contains("lut_tetra(enc)"));
        assert!(!none.contains("mulm(P.wb0") && !none.contains("zone_ev(dot"));
        let all = build(OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true, clarity: false, sharpen: false, denoise: false });
        let pos = |needle: &str| all.find(needle).unwrap_or_else(|| panic!("thiếu {needle}"));
        let (w, e, z, c, g, l) = (pos("mulm(P.wb0"), pos("exp2(P.exposure)"), pos("exp2(zone_ev(dot"), pos("tone_value(lab.x)"), pos("rgb = gamut_map(rgb)"), pos("lut_tetra(enc)"));
        // thứ tự: cân bằng trắng, phơi sáng, vùng tông, contrast và đường cong, gamut mapping, LUT (recipe-theme.md mục 2)
````

`new_string`:

````rust
        let none = build(OpSig::none());
        assert!(!none.contains("exp2(P.exposure)") && !none.contains("tone_value(lab.x)") && !none.contains("lut_tetra(enc)"));
        assert!(!none.contains("mulm(P.wb0") && !none.contains("zone_ev(dot"));
        let all = build(OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true, clarity: false, sharpen: false, denoise: false, output: OutputSpace::Srgb });
        let pos = |needle: &str| all.find(needle).unwrap_or_else(|| panic!("thiếu {needle}"));
        let (w, e, z, c, g, l) = (pos("mulm(P.wb0"), pos("exp2(P.exposure)"), pos("exp2(zone_ev(dot"), pos("tone_value(lab.x)"), pos("rgb = gamut_map(rgb)"), pos("lut_tetra(enc)"));
        // thứ tự: cân bằng trắng, phơi sáng, vùng tông, contrast và đường cong, gamut mapping, LUT (recipe-theme.md mục 2)
````

Edit 12, `old_string`:

````rust

    #[test]
    fn stages_split_the_ops_in_spec_order() {
        let all = OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true, clarity: true, sharpen: true, denoise: false };
        let pre = build_stage(all, Stage::Pre);
        assert!(pre.contains("textureStore(out_a") && pre.contains("textureStore(out_l") && pre.contains("tone_value(lab.x)"));
        assert!(!pre.contains("apply_clarity_l(lab.x") && !pre.contains("rgb = gamut_map(rgb)"));
````

`new_string`:

````rust

    #[test]
    fn stages_split_the_ops_in_spec_order() {
        let all = OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true, clarity: true, sharpen: true, denoise: false, output: OutputSpace::Srgb };
        let pre = build_stage(all, Stage::Pre);
        assert!(pre.contains("textureStore(out_a") && pre.contains("textureStore(out_l") && pre.contains("tone_value(lab.x)"));
        assert!(!pre.contains("apply_clarity_l(lab.x") && !pre.contains("rgb = gamut_map(rgb)"));
````

- [ ] **Bước 2: Sửa `crates/edp-engine/src/render.rs`:**

**Sửa `crates/edp-engine/src/render.rs`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
            clarity: prep.clarity.is_some(),
            sharpen: prep.sharpen.is_some(),
            denoise: prep.denoise.is_some(),
        };
        // halo: tổng bán kính nhân của các phép lân cận; vùng tính mở rộng theo halo (cắt theo biên ảnh)
        let long_edge = src.width.max(src.height) as f64;
````

`new_string`:

````rust
            clarity: prep.clarity.is_some(),
            sharpen: prep.sharpen.is_some(),
            denoise: prep.denoise.is_some(),
            output: opts.output,
        };
        // halo: tổng bán kính nhân của các phép lân cận; vùng tính mở rộng theo halo (cắt theo biên ảnh)
        let long_edge = src.width.max(src.height) as f64;
````

- [ ] **Bước 3: Sửa `crates/edp-engine/src/testutil.rs`:**

**Sửa `crates/edp-engine/src/testutil.rs`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
    d
}

/// Dung sai giữa các backend và so với tham chiếu CPU (color-pipeline.md mục 8): ΔE2000 tối đa < 1, lệch 8-bit tối đa 1.
pub fn within_tolerance(d: &Diff) -> bool {
    d.max_de2000 < 1.0 && d.max_level8 <= 1
````

`new_string`:

````rust
    d
}

/// Như `diff` nhưng cho hai ảnh mã hóa theo cùng một đích màu (ΔE2000 đo bằng `dest_encoded_to_lab`).
pub fn diff_dest(space: edp_core::OutputSpace, a: &ImageBuf, b: &ImageBuf) -> Diff {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let n = a.width as usize * a.height as usize;
    let mut d = Diff { pixels: n, ..Default::default() };
    let mut sum = 0.0;
    for i in 0..n {
        let pa = [a.data[i * 3] as f64, a.data[i * 3 + 1] as f64, a.data[i * 3 + 2] as f64];
        let pb = [b.data[i * 3] as f64, b.data[i * 3 + 1] as f64, b.data[i * 3 + 2] as f64];
        let de = crate::reference::color::delta_e2000_dest(space, pa, pb);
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
````

- [ ] **Bước 4: Tạo `crates/edp-engine/tests/dest_parity.rs`:**

**Tạo `crates/edp-engine/tests/dest_parity.rs`** (chép nguyên văn, UTF-8 không BOM, công cụ Write):

````rust
//! GĐ1d1b: so GPU với tham chiếu CPU f64 cho từng đích màu ngoài sRGB, trên mọi ca của `cases()` và mọi ảnh của `golden_images()`, ở từng backend
//! native. Dung sai như các giai đoạn trước (`within_tolerance`: ΔE2000 tối đa < 1 đo bằng `dest_encoded_to_lab`, lệch 8-bit tối đa 1).
//! Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_core::OutputSpace;
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{self, RenderOpts};
use edp_engine::testutil::*;
use edp_engine::Renderer;

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12()), ("warp", AdapterSelector::warp())]
}

#[test]
fn gpu_matches_cpu_reference_for_every_destination_case_and_backend() {
    let cases = cases();
    let images = golden_images();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for space in OutputSpace::ALL.into_iter().filter(|s| *s != OutputSpace::Srgb) {
            let opts = RenderOpts { output: space, ..Default::default() };
            let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
            for case in &cases {
                let lut = lut_for(&case.recipe);
                for (iname, img) in &images {
                    let gpu = pollster::block_on(r.render_with(&case.recipe, lut.as_ref(), img, opts)).unwrap();
                    let cpu = reference::render_with(&case.recipe, lut.as_ref(), &img.quantize_f16(), opts).unwrap();
                    let d = diff_dest(space, &gpu, &cpu);
                    if d.max_de2000 > worst_de {
                        worst_de = d.max_de2000;
                        worst_case = format!("{} / {iname}", case.name);
                    }
                    worst_lv = worst_lv.max(d.max_level8);
                    assert!(within_tolerance(&d), "{bname} / {} / {} / {iname}: max_de2000={:.5} max_level8={}", space.name(), case.name, d.max_de2000, d.max_level8);
                }
            }
            println!("backend {bname} / {}: {} ca, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", space.name(), cases.len());
        }
    }
}

#[test]
fn srgb_output_option_is_bit_identical_to_the_default_render_on_gpu() {
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let rc = edp_core::Recipe::from_json(r#"{"base":{"exposure":0.5},"tone":{"contrast":30},"color":{"saturation":50,"vibrance":30}}"#).unwrap();
    for (iname, img) in golden_images() {
        let a = pollster::block_on(r.render(&rc, None, &img)).unwrap();
        let b = pollster::block_on(r.render_with(&rc, None, &img, RenderOpts { output: OutputSpace::Srgb, ..Default::default() })).unwrap();
        assert_eq!(a.data, b.data, "{iname}");
    }
}

#[test]
fn tiled_render_is_bit_identical_to_whole_render_for_a_wide_destination() {
    let img = noise(100, 60, 0.0, 1.5, 33);
    let rc = edp_core::Recipe::from_json(r#"{"color":{"saturation":60},"tone":{"contrast":20}}"#).unwrap();
    let opts = RenderOpts { output: OutputSpace::DisplayP3, ..Default::default() };
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let whole = pollster::block_on(r.render_with(&rc, None, &img, opts)).unwrap();
    let tiled = pollster::block_on(r.render_tiled_with(&rc, None, &img, 37, 23, opts)).unwrap();
    assert_eq!(tiled.data, whole.data);
}
````

- [ ] **Bước 5: Build và test lib.** `cargo test -p edp-engine --lib -j 2 -- --test-threads=1`. Kỳ vọng `ok. 118 passed; 0 failed` (test shader đổi literal, không thêm).

- [ ] **Bước 6: So GPU với CPU cho 4 đích.** `cargo test -p edp-engine --test dest_parity -j 2 -- --test-threads=1` (có thể vài phút; timeout 900000). Kỳ vọng `ok. 3 passed; 0 failed`. Ghi đầu ra (test in ΔE2000 tối đa và lệch 8-bit tối đa; số tham chiếu của controller: ΔE2000 tối đa 0,152605, lệch 8-bit tối đa 1, 63 ca trên nvidia_vulkan, nvidia_dx12, warp).

- [ ] **Bước 7: Hồi quy sRGB toàn engine.** `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test -p edp-engine -j 2 -- --test-threads=1` (chạy nền hoặc timeout 900000). Kỳ vọng mọi binary `ok`, `0 failed`: lib 118, `b1_parity` 4, `b2_parity` 5, `b3_parity` 4, `b3b_parity` 4, `dest_parity` 3, `gamut` 1, `golden` 3, `gpu_parity` 3, `highlight` 1 (golden 386 tệp **không đổi**: không tệp golden nào bị ghi lại; test golden chỉ so, không tự sinh). Ghi số từng binary.

- [ ] **Bước 8: Báo cáo** (như Task 1 Bước 8).


---

### Task 3: `edp-export` theo đích

**Giao diện:** Consumes: `edp_core::OutputSpace`. Produces: `edp_export::{ColorSpace (= OutputSpace), OutputSpace, check_color_space(&Format, OutputSpace) -> Result<(), ExportError>}`; `ExportError::InvalidColorSpace(String)` (mã `EXPORT_INVALID_COLORSPACE`); `icc::icc_for(space)`; EXIF `ColorSpace` 1 cho sRGB và 0xFFFF cho các đích khác. Hành vi cho `ColorSpace::Srgb` giữ nguyên.

- [ ] **Bước 1: Sửa `crates/edp-export/src/icc.rs`:**

**Sửa `crates/edp-export/src/icc.rs`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! Profile ICC sRGB do `moxcms` tạo (spec GĐ1d mục 3.4). Đo ngày 2026-11-12: 616 byte, ICC v4.3, mô tả "sRGB IEC61966-2.1".
use crate::ExportError;

/// Ngày giờ cố định ghi vào tiêu đề ICC (byte 24 đến 35, kiểu `dateTimeNumber`: năm, tháng, ngày, giờ, phút, giây, mỗi số 2 byte big-endian).
/// `moxcms` ghi thời điểm hiện tại, làm tệp xuất khác nhau giữa các lần chạy (phát hiện ở GĐ1d1, Task 3); Profile ID trong profile này bằng 0
/// (không tính MD5) nên đổi ngày không làm hỏng chữ ký.
const FIXED_DATE: [u16; 6] = [2026, 11, 12, 0, 0, 0];

pub(crate) fn srgb_icc() -> Result<Vec<u8>, ExportError> {
    let mut b = moxcms::ColorProfile::new_srgb().encode().map_err(|e| ExportError::Encode(format!("ICC sRGB: {e:?}")))?;
    if b.len() < 128 {
        return Err(ExportError::Encode("ICC sRGB: tiêu đề ngắn hơn 128 byte".into()));
    }
    for (i, v) in FIXED_DATE.iter().enumerate() {
        b[24 + 2 * i..26 + 2 * i].copy_from_slice(&v.to_be_bytes());
````

`new_string`:

````rust
//! Profile ICC của từng đích màu do `moxcms` tạo (spec GĐ1d1b mục 3.5). sRGB đo ngày 2026-11-12: 616 byte, ICC v4.3, mô tả "sRGB IEC61966-2.1".
use crate::ExportError;
use edp_core::OutputSpace;
use moxcms::ColorProfile;

/// Ngày giờ cố định ghi vào tiêu đề ICC (byte 24 đến 35, kiểu `dateTimeNumber`: năm, tháng, ngày, giờ, phút, giây, mỗi số 2 byte big-endian).
/// `moxcms` ghi thời điểm hiện tại, làm tệp xuất khác nhau giữa các lần chạy (phát hiện ở GĐ1d1, Task 3); Profile ID của các profile này bằng 0
/// (không tính MD5; test `profile_id_is_zero_for_every_space` kiểm) nên đổi ngày không làm hỏng chữ ký.
const FIXED_DATE: [u16; 6] = [2026, 11, 12, 0, 0, 0];

/// Profile ICC của đích `space`, đã mã hóa và đặt ngày cố định.
pub(crate) fn icc_for(space: OutputSpace) -> Result<Vec<u8>, ExportError> {
    let profile = match space {
        OutputSpace::Srgb => ColorProfile::new_srgb(),
        OutputSpace::DisplayP3 => ColorProfile::new_display_p3(),
        OutputSpace::AdobeRgb => ColorProfile::new_adobe_rgb(),
        OutputSpace::ProPhoto => ColorProfile::new_pro_photo_rgb(),
        OutputSpace::Rec2020 => ColorProfile::new_bt2020(),
    };
    let mut b = profile.encode().map_err(|e| ExportError::Encode(format!("ICC {}: {e:?}", space.name())))?;
    if b.len() < 128 {
        return Err(ExportError::Encode(format!("ICC {}: tiêu đề ngắn hơn 128 byte", space.name())));
    }
    for (i, v) in FIXED_DATE.iter().enumerate() {
        b[24 + 2 * i..26 + 2 * i].copy_from_slice(&v.to_be_bytes());
````

Edit 2, `old_string`:

````rust
    use super::*;

    #[test]
    fn srgb_profile_is_stable_and_well_formed() {
        let a = srgb_icc().unwrap();
        assert_eq!(a, srgb_icc().unwrap());
        assert_eq!(a.len() as u32, u32::from_be_bytes([a[0], a[1], a[2], a[3]]), "kích thước ghi trong tiêu đề phải bằng độ dài thật");
        assert_eq!(&a[12..16], b"mntr");
        assert_eq!(&a[16..20], b"RGB ");
        assert_eq!(&a[20..24], b"XYZ ");
        assert_eq!(&a[36..40], b"acsp");
    }

    #[test]
    fn creation_date_is_fixed_so_exports_are_reproducible() {
        let a = srgb_icc().unwrap();
        assert_eq!(&a[24..36], &[0x07, 0xEA, 0, 11, 0, 12, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&a[84..100], &[0u8; 16], "Profile ID phải bằng 0 để đổi ngày không làm sai chữ ký");
    }
}

````

`new_string`:

````rust
    use super::*;

    #[test]
    fn every_profile_is_stable_and_well_formed() {
        for space in OutputSpace::ALL {
            let a = icc_for(space).unwrap();
            assert_eq!(a, icc_for(space).unwrap(), "{}", space.name());
            assert_eq!(a.len() as u32, u32::from_be_bytes([a[0], a[1], a[2], a[3]]), "{}: kích thước ghi trong tiêu đề phải bằng độ dài thật", space.name());
            assert_eq!(&a[12..16], b"mntr", "{}", space.name());
            assert_eq!(&a[16..20], b"RGB ", "{}", space.name());
            assert_eq!(&a[20..24], b"XYZ ", "{}", space.name());
            assert_eq!(&a[36..40], b"acsp", "{}", space.name());
        }
    }

    #[test]
    fn creation_date_is_fixed_so_exports_are_reproducible() {
        for space in OutputSpace::ALL {
            let a = icc_for(space).unwrap();
            assert_eq!(&a[24..36], &[0x07, 0xEA, 0, 11, 0, 12, 0, 0, 0, 0, 0, 0], "{}", space.name());
        }
    }

    #[test]
    fn profile_id_is_zero_for_every_space() {
        // Profile ID (byte 84 đến 99) bằng 0: đổi ngày không làm sai chữ ký MD5
        for space in OutputSpace::ALL {
            assert_eq!(&icc_for(space).unwrap()[84..100], &[0u8; 16], "{}", space.name());
        }
    }

    #[test]
    fn profiles_of_different_spaces_differ() {
        let all: Vec<Vec<u8>> = OutputSpace::ALL.iter().map(|s| icc_for(*s).unwrap()).collect();
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                assert_ne!(all[i], all[j], "{} và {} cho cùng profile", OutputSpace::ALL[i].name(), OutputSpace::ALL[j].name());
            }
        }
    }
}

````

- [ ] **Bước 2: Sửa `crates/edp-export/src/exif.rs`:**

**Sửa `crates/edp-export/src/exif.rs`** bằng 7 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! EXIF tối thiểu và quy tắc GPS (spec GĐ1d mục 3.5). Số thẻ theo đặc tả EXIF của CIPA DC-008; kiểm lại bằng trình đọc độc lập ở `tools/export/verify_export.py`.
//! Không ghi số seri máy, tên chủ sở hữu, tên ống kính, MakerNote hay IPTC.
use crate::{ExportMeta, Gps};

pub(crate) const TYPE_BYTE: u16 = 1;
pub(crate) const TYPE_ASCII: u16 = 2;
````

`new_string`:

````rust
//! EXIF tối thiểu và quy tắc GPS (spec GĐ1d mục 3.5). Số thẻ theo đặc tả EXIF của CIPA DC-008; kiểm lại bằng trình đọc độc lập ở `tools/export/verify_export.py`.
//! Không ghi số seri máy, tên chủ sở hữu, tên ống kính, MakerNote hay IPTC.
use crate::{ExportMeta, Gps};
use edp_core::OutputSpace;

pub(crate) const TYPE_BYTE: u16 = 1;
pub(crate) const TYPE_ASCII: u16 = 2;
````

Edit 2, `old_string`:

````rust
    ]
}

/// Dựng dữ liệu EXIF từ metadata. GPS chỉ có khi `include_gps` và `meta.gps` hợp lệ (spec mục 3.5; không hợp lệ thì bỏ qua im lặng).
pub(crate) fn exif_data(meta: &ExportMeta, include_gps: bool) -> ExifData {
    let mut ifd0 = Vec::new();
    if !meta.make.is_empty() {
        ifd0.push(ascii(0x010F, &meta.make));
````

`new_string`:

````rust
    ]
}

/// Dựng dữ liệu EXIF từ metadata và đích màu. GPS chỉ có khi `include_gps` và `meta.gps` hợp lệ (spec mục 3.5; không hợp lệ thì bỏ qua im lặng).
pub(crate) fn exif_data(meta: &ExportMeta, include_gps: bool, space: OutputSpace) -> ExifData {
    let mut ifd0 = Vec::new();
    if !meta.make.is_empty() {
        ifd0.push(ascii(0x010F, &meta.make));
````

Edit 3, `old_string`:

````rust
    if meta.focal_length_mm.is_finite() && meta.focal_length_mm > 0.0 {
        exif.push(rationals(0x920A, &[tenths(meta.focal_length_mm)]));
    }
    exif.push(short(0xA001, 1));
    let gps = if include_gps { meta.gps.as_ref().filter(|g| gps_valid(g)).map(gps_fields) } else { None };
    ExifData { ifd0, exif, gps }
}
````

`new_string`:

````rust
    if meta.focal_length_mm.is_finite() && meta.focal_length_mm > 0.0 {
        exif.push(rationals(0x920A, &[tenths(meta.focal_length_mm)]));
    }
    // ColorSpace: 1 = sRGB; 0xFFFF = không hiệu chuẩn (đặc tả EXIF): màu thật do profile ICC nhúng mang (spec GĐ1d1b mục 3.5)
    exif.push(short(0xA001, if space == OutputSpace::Srgb { 1 } else { 0xFFFF }));
    let gps = if include_gps { meta.gps.as_ref().filter(|g| gps_valid(g)).map(gps_fields) } else { None };
    ExifData { ifd0, exif, gps }
}
````

Edit 4, `old_string`:

````rust

    #[test]
    fn block_roundtrips_with_gps() {
        let d = exif_data(&meta(), true);
        let (ifd0, exif, gps) = parse(&encode_block(&d));
        assert_eq!(ifd0[&0x010F].2, b"Canon\0");
        assert_eq!(ifd0[&0x0110].2, b"EOS R6\0");
````

`new_string`:

````rust

    #[test]
    fn block_roundtrips_with_gps() {
        let d = exif_data(&meta(), true, OutputSpace::Srgb);
        let (ifd0, exif, gps) = parse(&encode_block(&d));
        assert_eq!(ifd0[&0x010F].2, b"Canon\0");
        assert_eq!(ifd0[&0x0110].2, b"EOS R6\0");
````

Edit 5, `old_string`:

````rust

    #[test]
    fn no_gps_when_not_allowed_or_invalid_or_absent() {
        assert!(exif_data(&meta(), false).gps.is_none());
        let (ifd0, _, gps) = parse(&encode_block(&exif_data(&meta(), false)));
        assert!(gps.is_none() && !ifd0.contains_key(&TAG_GPS_IFD));
        let mut m = meta();
        m.gps.as_mut().unwrap().latitude_ref = 'X';
        assert!(exif_data(&m, true).gps.is_none());
        m = meta();
        m.gps.as_mut().unwrap().longitude[2] = f32::NAN;
        assert!(exif_data(&m, true).gps.is_none());
        m = meta();
        m.gps.as_mut().unwrap().latitude[0] = 91.0;
        assert!(exif_data(&m, true).gps.is_none());
        m = meta();
        m.gps = None;
        assert!(exif_data(&m, true).gps.is_none());
    }

    #[test]
    fn negative_altitude_sets_below_sea_level_ref() {
        let mut m = meta();
        m.gps.as_mut().unwrap().altitude = -5.5;
        let (_, _, gps) = parse(&encode_block(&exif_data(&m, true)));
        let gps = gps.unwrap();
        assert_eq!(gps[&0x0005].2, vec![1]);
        assert_eq!(rat(&gps[&0x0006].2, 0), (550, 100));
````

`new_string`:

````rust

    #[test]
    fn no_gps_when_not_allowed_or_invalid_or_absent() {
        assert!(exif_data(&meta(), false, OutputSpace::Srgb).gps.is_none());
        let (ifd0, _, gps) = parse(&encode_block(&exif_data(&meta(), false, OutputSpace::Srgb)));
        assert!(gps.is_none() && !ifd0.contains_key(&TAG_GPS_IFD));
        let mut m = meta();
        m.gps.as_mut().unwrap().latitude_ref = 'X';
        assert!(exif_data(&m, true, OutputSpace::Srgb).gps.is_none());
        m = meta();
        m.gps.as_mut().unwrap().longitude[2] = f32::NAN;
        assert!(exif_data(&m, true, OutputSpace::Srgb).gps.is_none());
        m = meta();
        m.gps.as_mut().unwrap().latitude[0] = 91.0;
        assert!(exif_data(&m, true, OutputSpace::Srgb).gps.is_none());
        m = meta();
        m.gps = None;
        assert!(exif_data(&m, true, OutputSpace::Srgb).gps.is_none());
    }

    #[test]
    fn negative_altitude_sets_below_sea_level_ref() {
        let mut m = meta();
        m.gps.as_mut().unwrap().altitude = -5.5;
        let (_, _, gps) = parse(&encode_block(&exif_data(&m, true, OutputSpace::Srgb)));
        let gps = gps.unwrap();
        assert_eq!(gps[&0x0005].2, vec![1]);
        assert_eq!(rat(&gps[&0x0006].2, 0), (550, 100));
````

Edit 6, `old_string`:

````rust
    #[test]
    fn missing_or_invalid_fields_are_omitted_and_non_ascii_is_replaced() {
        let m = ExportMeta { make: "Cänon".into(), model: String::new(), iso: 0.0, shutter_s: 0.0, aperture: f32::NAN, focal_length_mm: -1.0, capture_time_unix: None, gps: None };
        let (ifd0, exif, _) = parse(&encode_block(&exif_data(&m, true)));
        assert_eq!(ifd0[&0x010F].2, b"C?non\0");
        assert!(!ifd0.contains_key(&0x0110));
        for t in [0x829Au16, 0x829D, 0x8827, 0x9003, 0x920A] {
````

`new_string`:

````rust
    #[test]
    fn missing_or_invalid_fields_are_omitted_and_non_ascii_is_replaced() {
        let m = ExportMeta { make: "Cänon".into(), model: String::new(), iso: 0.0, shutter_s: 0.0, aperture: f32::NAN, focal_length_mm: -1.0, capture_time_unix: None, gps: None };
        let (ifd0, exif, _) = parse(&encode_block(&exif_data(&m, true, OutputSpace::Srgb)));
        assert_eq!(ifd0[&0x010F].2, b"C?non\0");
        assert!(!ifd0.contains_key(&0x0110));
        for t in [0x829Au16, 0x829D, 0x8827, 0x9003, 0x920A] {
````

Edit 7, `old_string`:

````rust

    #[test]
    fn block_never_contains_serial_owner_or_lens_tags() {
        let (ifd0, exif, gps) = parse(&encode_block(&exif_data(&meta(), true)));
        // BodySerialNumber 0xA431, CameraOwnerName 0xA430, LensModel 0xA434, LensSerialNumber 0xA435, MakerNote 0x927C, Artist 0x013B
        for t in [0xA431u16, 0xA430, 0xA434, 0xA435, 0x927C, 0x013B] {
            assert!(!ifd0.contains_key(&t) && !exif.contains_key(&t));
````

`new_string`:

````rust

    #[test]
    fn block_never_contains_serial_owner_or_lens_tags() {
        let (ifd0, exif, gps) = parse(&encode_block(&exif_data(&meta(), true, OutputSpace::Srgb)));
        // BodySerialNumber 0xA431, CameraOwnerName 0xA430, LensModel 0xA434, LensSerialNumber 0xA435, MakerNote 0x927C, Artist 0x013B
        for t in [0xA431u16, 0xA430, 0xA434, 0xA435, 0x927C, 0x013B] {
            assert!(!ifd0.contains_key(&t) && !exif.contains_key(&t));
````

- [ ] **Bước 3: Sửa `crates/edp-export/src/lib.rs`:**

**Sửa `crates/edp-export/src/lib.rs`** bằng 11 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! `edp-export`: xuất ảnh đã render (sRGB đã mã hóa, f32 trong [0, 1]) ra TIFF 16-bit, PNG, JPEG, WebP cho đích sRGB, nhúng ICC sRGB và EXIF tối thiểu,
//! áp quy tắc GPS (BR-003); cùng hàm thu nhỏ ảnh tuyến tính chạy trước khi render. Spec: `docs/superpowers/specs/2026-11-12-edp-gd1d1-export-exact-design.md`.
//! Chỉ native, một luồng, không phụ thuộc engine.
mod exif;
````

`new_string`:

````rust
//! `edp-export`: xuất ảnh đã render (mã hóa theo đích màu `ColorSpace`, f32 trong [0, 1]) ra TIFF 16-bit, PNG, JPEG, WebP, nhúng ICC của đích và EXIF tối thiểu,
//! áp quy tắc GPS (BR-003); cùng hàm thu nhỏ ảnh tuyến tính chạy trước khi render. Spec: `docs/superpowers/specs/2026-11-12-edp-gd1d1-export-exact-design.md`.
//! Chỉ native, một luồng, không phụ thuộc engine.
mod exif;
````

Edit 2, `old_string`:

````rust
    }
}

/// Không gian màu đích; (d1b) sẽ thêm biến thể.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColorSpace {
    Srgb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportOptions {
````

`new_string`:

````rust
    }
}

/// Không gian màu đích (spec GĐ1d1b): tên khác của `edp_core::OutputSpace`, dùng chung với engine (`RenderOpts.output`).
pub use edp_core::OutputSpace as ColorSpace;
pub use edp_core::OutputSpace;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportOptions {
````

Edit 3, `old_string`:

````rust
    InvalidImage,
    InvalidOptions(String),
    TooLarge { limit: String },
    Encode(String),
}

impl ExportError {
    /// Mã lỗi theo `export-spec.md` mục 8. `EXPORT_INVALID_COLORSPACE` dành cho (d1b) (khi có thêm không gian màu); (d1) chỉ có sRGB nên không trả mã này.
    pub fn code(&self) -> &'static str {
        match self {
            ExportError::TooLarge { .. } => "EXPORT_TOO_LARGE",
            _ => "EXPORT_FAILED",
        }
    }
````

`new_string`:

````rust
    InvalidImage,
    InvalidOptions(String),
    TooLarge { limit: String },
    /// Định dạng không nhận không gian màu đã chọn (PNG-8, JPEG, WebP chỉ nhận sRGB, Display P3, AdobeRGB).
    InvalidColorSpace(String),
    Encode(String),
}

impl ExportError {
    /// Mã lỗi theo `export-spec.md` mục 8.
    pub fn code(&self) -> &'static str {
        match self {
            ExportError::TooLarge { .. } => "EXPORT_TOO_LARGE",
            ExportError::InvalidColorSpace(_) => "EXPORT_INVALID_COLORSPACE",
            _ => "EXPORT_FAILED",
        }
    }
````

Edit 4, `old_string`:

````rust
            ExportError::InvalidImage => write!(f, "ảnh không hợp lệ"),
            ExportError::InvalidOptions(s) => write!(f, "tùy chọn không hợp lệ: {s}"),
            ExportError::TooLarge { limit } => write!(f, "vượt giới hạn: {limit}"),
            ExportError::Encode(s) => write!(f, "lỗi mã hóa: {s}"),
        }
    }
````

`new_string`:

````rust
            ExportError::InvalidImage => write!(f, "ảnh không hợp lệ"),
            ExportError::InvalidOptions(s) => write!(f, "tùy chọn không hợp lệ: {s}"),
            ExportError::TooLarge { limit } => write!(f, "vượt giới hạn: {limit}"),
            ExportError::InvalidColorSpace(s) => write!(f, "không gian màu không hợp lệ cho định dạng: {s}"),
            ExportError::Encode(s) => write!(f, "lỗi mã hóa: {s}"),
        }
    }
````

Edit 5, `old_string`:

````rust
    }
}

fn check_quality(q: u8) -> Result<(), ExportError> {
    if (1..=100).contains(&q) {
        Ok(())
````

`new_string`:

````rust
    }
}

/// Hạn chế định dạng theo không gian màu (export-spec mục 2): PNG-8, JPEG, WebP chỉ nhận sRGB, Display P3, AdobeRGB; TIFF 16-bit và PNG-16 nhận mọi đích.
pub fn check_color_space(format: &Format, space: OutputSpace) -> Result<(), ExportError> {
    let eight_bit = matches!(format, Format::Png { depth: PngDepth::Eight } | Format::Jpeg { .. } | Format::Webp { .. });
    if eight_bit && !space.supports_8bit() {
        return Err(ExportError::InvalidColorSpace(format!("định dạng 8-bit không nhận {}; dùng TIFF 16-bit hoặc PNG-16", space.name())));
    }
    Ok(())
}

fn check_quality(q: u8) -> Result<(), ExportError> {
    if (1..=100).contains(&q) {
        Ok(())
````

Edit 6, `old_string`:

````rust

/// Mã hóa ảnh sRGB đã mã hóa (giá trị ngoài [0, 1] bị kẹp) thành tệp theo `opts`. GPS chỉ có ở TIFF (BR-003, FR-030).
pub fn export(img: &ImageBuf, meta: &ExportMeta, opts: &ExportOptions) -> Result<Vec<u8>, ExportError> {
    let ColorSpace::Srgb = opts.color_space;
    validate_image(img)?;
    check_size(&opts.format, img.width, img.height)?;
    let icc = icc::srgb_icc()?;
    let (w, h) = (img.width, img.height);
    match opts.format {
        Format::Tiff16 { compression, big_tiff } => {
````

`new_string`:

````rust

/// Mã hóa ảnh sRGB đã mã hóa (giá trị ngoài [0, 1] bị kẹp) thành tệp theo `opts`. GPS chỉ có ở TIFF (BR-003, FR-030).
pub fn export(img: &ImageBuf, meta: &ExportMeta, opts: &ExportOptions) -> Result<Vec<u8>, ExportError> {
    let space = opts.color_space;
    validate_image(img)?;
    check_size(&opts.format, img.width, img.height)?;
    check_color_space(&opts.format, space)?;
    let icc = icc::icc_for(space)?;
    let (w, h) = (img.width, img.height);
    match opts.format {
        Format::Tiff16 { compression, big_tiff } => {
````

Edit 7, `old_string`:

````rust
                BigTiff::Auto => tiff_estimate(w, h) >= TIFF_CLASSIC_LIMIT,
            };
            let data = quant::to_u16(img);
            tiff_out::encode_tiff(w, h, &data, &icc, &exif::exif_data(meta, true), compression, big)
        }
        Format::Png { depth } => {
            let block = exif::encode_block(&exif::exif_data(meta, false));
            match depth {
                PngDepth::Eight => png_out::encode_png(w, h, depth, Some(&quant::to_u8(img)), None, &icc, &block),
                PngDepth::Sixteen => png_out::encode_png(w, h, depth, None, Some(&quant::to_u16(img)), &icc, &block),
````

`new_string`:

````rust
                BigTiff::Auto => tiff_estimate(w, h) >= TIFF_CLASSIC_LIMIT,
            };
            let data = quant::to_u16(img);
            tiff_out::encode_tiff(w, h, &data, &icc, &exif::exif_data(meta, true, space), compression, big)
        }
        Format::Png { depth } => {
            let block = exif::encode_block(&exif::exif_data(meta, false, space));
            match depth {
                PngDepth::Eight => png_out::encode_png(w, h, depth, Some(&quant::to_u8(img)), None, &icc, &block),
                PngDepth::Sixteen => png_out::encode_png(w, h, depth, None, Some(&quant::to_u16(img)), &icc, &block),
````

Edit 8, `old_string`:

````rust
        }
        Format::Jpeg { quality, chroma, progressive } => {
            check_quality(quality)?;
            let block = exif::encode_block(&exif::exif_data(meta, false));
            jpeg_out::encode_jpeg(w, h, &quant::to_u8(img), quality, chroma, progressive, &icc, &block)
        }
        Format::Webp { quality } => {
            check_quality(quality)?;
            let block = exif::encode_block(&exif::exif_data(meta, false));
            webp_out::encode_webp(w, h, &quant::to_u8(img), quality, &icc, &block)
        }
    }
````

`new_string`:

````rust
        }
        Format::Jpeg { quality, chroma, progressive } => {
            check_quality(quality)?;
            let block = exif::encode_block(&exif::exif_data(meta, false, space));
            jpeg_out::encode_jpeg(w, h, &quant::to_u8(img), quality, chroma, progressive, &icc, &block)
        }
        Format::Webp { quality } => {
            check_quality(quality)?;
            let block = exif::encode_block(&exif::exif_data(meta, false, space));
            webp_out::encode_webp(w, h, &quant::to_u8(img), quality, &icc, &block)
        }
    }
````

Edit 9, `old_string`:

````rust
        let bytes = export(&gradient(8, 8), &meta_with_gps(), &opts(Format::tiff16())).unwrap();
        let mut dec = tiff::decoder::Decoder::new(Cursor::new(&bytes)).unwrap();
        let icc = dec.get_tag_u8_vec(tiff::tags::Tag::IccProfile).unwrap();
        assert_eq!(icc, icc::srgb_icc().unwrap());
        assert_eq!(dec.get_tag_ascii_string(tiff::tags::Tag::Make).unwrap(), "Canon");
        assert_eq!(dec.get_tag_ascii_string(tiff::tags::Tag::Model).unwrap(), "EOS R6");
        assert!(dec.get_tag(tiff::tags::Tag::ExifDirectory).is_ok());
````

`new_string`:

````rust
        let bytes = export(&gradient(8, 8), &meta_with_gps(), &opts(Format::tiff16())).unwrap();
        let mut dec = tiff::decoder::Decoder::new(Cursor::new(&bytes)).unwrap();
        let icc = dec.get_tag_u8_vec(tiff::tags::Tag::IccProfile).unwrap();
        assert_eq!(icc, icc::icc_for(ColorSpace::Srgb).unwrap());
        assert_eq!(dec.get_tag_ascii_string(tiff::tags::Tag::Make).unwrap(), "Canon");
        assert_eq!(dec.get_tag_ascii_string(tiff::tags::Tag::Model).unwrap(), "EOS R6");
        assert!(dec.get_tag(tiff::tags::Tag::ExifDirectory).is_ok());
````

Edit 10, `old_string`:

````rust

    #[test]
    fn exif_blob_of_non_tiff_formats_equals_the_no_gps_block() {
        let expected = exif::encode_block(&exif::exif_data(&meta_with_gps(), false));
        let png = export(&gradient(8, 8), &meta_with_gps(), &opts(Format::png(PngDepth::Eight))).unwrap();
        assert_eq!(png_exif(&png).unwrap(), expected);
        // khối không có GPS vẫn đọc lại được bằng trình đọc của test
````

`new_string`:

````rust

    #[test]
    fn exif_blob_of_non_tiff_formats_equals_the_no_gps_block() {
        let expected = exif::encode_block(&exif::exif_data(&meta_with_gps(), false, ColorSpace::Srgb));
        let png = export(&gradient(8, 8), &meta_with_gps(), &opts(Format::png(PngDepth::Eight))).unwrap();
        assert_eq!(png_exif(&png).unwrap(), expected);
        // khối không có GPS vẫn đọc lại được bằng trình đọc của test
````

Edit 11, `old_string`:

````rust
        let got: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        assert_eq!(got, vec![0, 32768, 65535, 0, 65535, 65535]);
    }
}

````

`new_string`:

````rust
        let got: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        assert_eq!(got, vec![0, 32768, 65535, 0, 65535, 65535]);
    }

    fn all_formats() -> Vec<Format> {
        vec![Format::tiff16(), Format::png(PngDepth::Eight), Format::png(PngDepth::Sixteen), Format::jpeg(), Format::webp()]
    }

    #[test]
    fn eight_bit_formats_reject_prophoto_and_rec2020_with_the_colorspace_error_code() {
        for format in [Format::png(PngDepth::Eight), Format::jpeg(), Format::webp()] {
            for space in [ColorSpace::ProPhoto, ColorSpace::Rec2020] {
                let e = export(&gradient(8, 8), &ExportMeta::default(), &ExportOptions { format, color_space: space }).unwrap_err();
                assert!(matches!(e, ExportError::InvalidColorSpace(_)), "{format:?} {space:?}: {e:?}");
                assert_eq!(e.code(), "EXPORT_INVALID_COLORSPACE");
                assert_eq!(check_color_space(&format, space), Err(e));
            }
            for space in [ColorSpace::Srgb, ColorSpace::DisplayP3, ColorSpace::AdobeRgb] {
                assert!(check_color_space(&format, space).is_ok());
                assert!(export(&gradient(8, 8), &ExportMeta::default(), &ExportOptions { format, color_space: space }).is_ok(), "{format:?} {space:?}");
            }
        }
        for format in [Format::tiff16(), Format::png(PngDepth::Sixteen)] {
            for space in ColorSpace::ALL {
                assert!(check_color_space(&format, space).is_ok());
            }
        }
    }

    #[test]
    fn sixteen_bit_formats_embed_the_icc_of_every_space() {
        for space in ColorSpace::ALL {
            let want = icc::icc_for(space).unwrap();
            let tif = export(&gradient(8, 8), &ExportMeta::default(), &ExportOptions { format: Format::tiff16(), color_space: space }).unwrap();
            let mut dec = tiff::decoder::Decoder::new(Cursor::new(&tif)).unwrap();
            assert_eq!(dec.get_tag_u8_vec(tiff::tags::Tag::IccProfile).unwrap(), want, "TIFF {}", space.name());
            let png = export(&gradient(8, 8), &ExportMeta::default(), &ExportOptions { format: Format::png(PngDepth::Sixteen), color_space: space }).unwrap();
            let reader = png::Decoder::new(Cursor::new(&png)).read_info().unwrap();
            assert_eq!(reader.info().icc_profile.as_deref(), Some(want.as_slice()), "PNG-16 {}", space.name());
        }
    }

    #[test]
    fn every_allowed_format_embeds_its_destination_icc_and_exif_colorspace() {
        for space in ColorSpace::ALL {
            let want = icc::icc_for(space).unwrap();
            let want_cs: u16 = if space == ColorSpace::Srgb { 1 } else { 0xFFFF };
            for format in all_formats() {
                if check_color_space(&format, space).is_err() {
                    continue;
                }
                let bytes = export(&gradient(16, 16), &meta_with_gps(), &ExportOptions { format, color_space: space }).unwrap();
                let (exif_block, icc_bytes): (Option<Vec<u8>>, Option<Vec<u8>>) = match format {
                    Format::Png { .. } => {
                        let r = png::Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
                        (png_exif(&bytes), r.info().icc_profile.as_deref().map(|v| v.to_vec()))
                    }
                    Format::Jpeg { .. } => (jpeg_segments(&bytes).0, None),
                    Format::Webp { .. } => (webp_chunks(&bytes).0, None),
                    Format::Tiff16 { .. } => (None, None),
                };
                if let Some(b) = exif_block {
                    let (_, exif, _) = parse(&b);
                    assert_eq!(u16::from_le_bytes([exif[&0xA001].2[0], exif[&0xA001].2[1]]), want_cs, "{format:?} {space:?}");
                }
                if let Some(i) = icc_bytes {
                    assert_eq!(i, want, "{format:?} {space:?}");
                }
            }
        }
    }
}

````

- [ ] **Bước 4: Build và test.** `cargo build -p edp-export -j 2` (kỳ vọng `Finished`, không `warning`); `cargo test -p edp-export -j 2 -- --test-threads=1`. Kỳ vọng `ok. 38 passed; 0 failed` (33 cũ cộng 5 mới: ICC từng đích, Profile ID bằng 0 cho cả năm profile, EXIF ColorSpace, hạn chế 8-bit, mã lỗi). Ghi đầu ra.

- [ ] **Bước 5: Báo cáo** (như Task 1 Bước 8).


---

### Task 4: ví dụ, `export_demo --space` và script kiểm chứng độc lập

**Giao diện:** Consumes: Task 1 đến 3. Produces: ví dụ `export_spaces <thư mục đích> [--source-srgb <nguồn không đuôi>]` (ghi `source.f32/json`, và với mỗi đích `<tên>_tiff16.tif`, `<tên>_png16.png`, `<tên>_png8.png` chỉ với sRGB, Display P3, AdobeRGB); `export_demo ... [--space srgb|p3|adobe|prophoto|rec2020]`; script `tools/export/verify_colorspaces.py <thư mục>`.

- [ ] **Bước 1: Tạo `crates/edp-engine/examples/export_spaces.rs`:**

**Tạo `crates/edp-engine/examples/export_spaces.rs`** (chép nguyên văn, UTF-8 không BOM, công cụ Write):

````rust
//! Sinh bộ tệp xuất đa không gian màu để kiểm chứng độc lập (`tools/export/verify_colorspaces.py`) và để chủ dự án thử trong Affinity (spec GĐ1d1b mục 3.7).
//! Ảnh nguồn là lưới 8×8 ô (mỗi ô 8×8 pixel, ảnh 64×64) màu tuyến tính Rec.2020: dốc xám, màu trong gam sRGB, màu ngoài gam sRGB nhưng trong gam đích
//! (đỏ, xanh lá, xanh dương thuần của Display P3, AdobeRGB, ProPhoto), primaries Rec.2020 và vòng màu bão hòa. Recipe trung tính (mọi trường mặc định, không LUT):
//! chỉ có gamut mapping theo đích và mã hóa theo đích, nên màu trong gam đích phải giữ đúng như nguồn.
//! Dùng: cargo run --release -p edp-engine --example export_spaces -- <thư mục đích> [--source-srgb <đường dẫn nguồn không đuôi>]
//! Với `--source-srgb`: nguồn là ảnh sRGB đã mã hóa (`<nguồn>.f32` và `.json`, ví dụ bảng màu S-3 qua `tools/export/chart_to_f32.py`), đổi sang tuyến tính Rec.2020
//! thay cho lưới ô thử; dùng cho phép thử Affinity.
//! Ghi `source.f32` và `source.json` (nguồn tuyến tính Rec.2020, f32 xen kẽ RGB) và với mỗi không gian màu: `<tên>_tiff16.tif`, `<tên>_png16.png`
//! (mọi đích) và `<tên>_png8.png` (chỉ sRGB, Display P3, AdobeRGB).
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::color::{dest_to_rec2020, mat_vec, srgb_decode, srgb_to_rec2020};
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use std::path::PathBuf;

const CELL: u32 = 8;
const GRID: u32 = 8;

/// Màu tuyến tính Rec.2020 của 64 ô.
fn patches() -> Vec<[f32; 3]> {
    let to2020 = |space: OutputSpace, lin: [f64; 3]| -> [f32; 3] {
        let o = mat_vec(&dest_to_rec2020(space), &lin);
        [o[0] as f32, o[1] as f32, o[2] as f32]
    };
    let mut v: Vec<[f32; 3]> = Vec::new();
    // 0..8: dốc xám trung tính
    for g in [0.01f32, 0.03, 0.1, 0.18, 0.3, 0.5, 0.7, 0.9] {
        v.push([g, g, g]);
    }
    // 8..20: màu hẳn trong gam sRGB (tuyến tính sRGB; các kênh thấp lùi khỏi biên 0,03)
    for c in [
        [0.5, 0.03, 0.03],
        [0.03, 0.5, 0.03],
        [0.03, 0.03, 0.5],
        [0.5, 0.5, 0.03],
        [0.03, 0.5, 0.5],
        [0.5, 0.03, 0.5],
        [0.3, 0.2, 0.1],
        [0.1, 0.3, 0.2],
        [0.2, 0.1, 0.3],
        [0.6, 0.5, 0.4],
        [0.15, 0.15, 0.5],
        [0.8, 0.3, 0.1],
    ] {
        v.push(to2020(OutputSpace::Srgb, c));
    }
    // 20..29: primaries của P3, AdobeRGB, ProPhoto ở độ sáng tuyến tính 0,5 (ngoài gam sRGB, trong gam của chính đích đó)
    for space in [OutputSpace::DisplayP3, OutputSpace::AdobeRgb, OutputSpace::ProPhoto] {
        for k in 0..3 {
            let mut c = [0.0f64; 3];
            c[k] = 0.5;
            v.push(to2020(space, c));
        }
    }
    // 29..35: primaries Rec.2020 ở 0,5 và 0,2
    for lv in [0.5f32, 0.2] {
        for k in 0..3 {
            let mut c = [0.0f32; 3];
            c[k] = lv;
            v.push(c);
        }
    }
    // 35..64: vòng màu bão hòa ở độ sáng 0,3 (tuyến tính Rec.2020): pha trộn xác định của ba primaries
    let n = 64 - v.len();
    for i in 0..n {
        let t = i as f32 / n as f32 * 6.0;
        let (r, g, b) = match t as u32 {
            0 => (1.0, t.fract(), 0.0),
            1 => (1.0 - t.fract(), 1.0, 0.0),
            2 => (0.0, 1.0, t.fract()),
            3 => (0.0, 1.0 - t.fract(), 1.0),
            4 => (t.fract(), 0.0, 1.0),
            _ => (1.0, 0.0, 1.0 - t.fract()),
        };
        v.push([0.3 * r, 0.3 * g, 0.3 * b]);
    }
    assert_eq!(v.len(), 64);
    v
}

fn source_image() -> ImageBuf {
    let (w, h) = (CELL * GRID, CELL * GRID);
    let p = patches();
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            img.set_pixel(x, y, p[((y / CELL) * GRID + x / CELL) as usize]);
        }
    }
    img
}

/// Đọc ảnh sRGB mã hóa (f32 xen kẽ RGB, `.json` có width và height) rồi đổi sang tuyến tính Rec.2020.
fn read_srgb_source(base: &std::path::Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(base.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let raw: Vec<f32> = std::fs::read(base.with_extension("f32")).expect("thiếu .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let to2020 = srgb_to_rec2020();
    let mut data = Vec::with_capacity(raw.len());
    for px in raw.chunks_exact(3) {
        let lin = [srgb_decode(px[0] as f64), srgb_decode(px[1] as f64), srgb_decode(px[2] as f64)];
        let o = mat_vec(&to2020, &lin);
        data.extend_from_slice(&[o[0] as f32, o[1] as f32, o[2] as f32]);
    }
    ImageBuf::new(w, h, data).unwrap()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    std::fs::create_dir_all(&out).unwrap();
    let mut source: Option<String> = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--source-srgb" => source = Some(args.next().expect("thiếu đường dẫn sau --source-srgb")),
            other => panic!("tham số lạ: {other}"),
        }
    }
    let img = match &source {
        Some(b) => read_srgb_source(std::path::Path::new(b)),
        None => source_image(),
    };
    let bytes: Vec<u8> = img.data.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(out.join("source.f32"), bytes).unwrap();
    std::fs::write(out.join("source.json"), format!("{{\"width\":{},\"height\":{}}}", img.width, img.height)).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let recipe = Recipe::from_json("{}").unwrap();
    let meta = ExportMeta::default();
    for space in OutputSpace::ALL {
        let rendered = pollster::block_on(r.render_with(&recipe, None, &img, RenderOpts { output: space, ..Default::default() })).expect("render");
        let mut files: Vec<(String, Format)> = vec![(format!("{}_tiff16.tif", space.name()), Format::tiff16()), (format!("{}_png16.png", space.name()), Format::png(PngDepth::Sixteen))];
        if space.supports_8bit() {
            files.push((format!("{}_png8.png", space.name()), Format::png(PngDepth::Eight)));
        }
        for (name, format) in files {
            let data = export(&rendered, &meta, &ExportOptions { format, color_space: space }).unwrap_or_else(|e| panic!("{name}: {e}"));
            std::fs::write(out.join(&name), &data).unwrap();
            println!("{name}: {} byte", data.len());
        }
    }
}
````

- [ ] **Bước 2: Sửa `crates/edp-engine/examples/export_demo.rs`:**

**Sửa `crates/edp-engine/examples/export_demo.rs`** bằng 4 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! Chuỗi xuất đầy đủ từ ảnh RAW đã giải mã (spec GĐ1d mục 3.8 điểm 3): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → chuẩn hóa phơi sáng (`edp-analyze`)
//! → thu nhỏ trong không gian tuyến tính (`edp_export::resize_linear`) → render bằng engine với `RenderOpts.scale` → xuất TIFF 16-bit, PNG-8, PNG-16, JPEG, WebP.
//! Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example export_demo -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> [--names nef,arw,cr2,cr3,r6] [--long-edge 2048]
//! `.json` là tệp của `edp-raw-cli` (make, model, iso, shutter_s, aperture, focal_length_mm, capture_time_unix, gps); thiếu trường thì để trống.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
````

`new_string`:

````rust
//! Chuỗi xuất đầy đủ từ ảnh RAW đã giải mã (spec GĐ1d mục 3.8 điểm 3): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → chuẩn hóa phơi sáng (`edp-analyze`)
//! → thu nhỏ trong không gian tuyến tính (`edp_export::resize_linear`) → render bằng engine với `RenderOpts.scale` → xuất TIFF 16-bit, PNG-8, PNG-16, JPEG, WebP.
//! Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example export_demo -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> [--names nef,arw,cr2,cr3,r6] [--long-edge 2048] [--space srgb|p3|adobe|prophoto|rec2020]
//! `--space` (mặc định sRGB): render và xuất theo không gian màu đã chọn; định dạng 8-bit mà đích không hỗ trợ (ProPhoto, Rec.2020) bị bỏ qua và ghi rõ.
//! `.json` là tệp của `edp-raw-cli` (make, model, iso, shutter_s, aperture, focal_length_mm, capture_time_unix, gps); thiếu trường thì để trống.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
````

Edit 2, `old_string`:

````rust
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6"].iter().map(|s| s.to_string()).collect();
    let mut long_edge = 2048u32;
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
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6"].iter().map(|s| s.to_string()).collect();
    let mut long_edge = 2048u32;
    let mut space = OutputSpace::Srgb;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = args.next().expect("thiếu danh sách tên").split(',').map(|s| s.to_string()).collect(),
            "--long-edge" => long_edge = args.next().expect("thiếu số").parse().expect("--long-edge phải là số"),
            "--space" => space = OutputSpace::parse(&args.next().expect("thiếu tên không gian màu")).expect("--space: srgb, p3, adobe, prophoto hoặc rec2020"),
            other => panic!("tham số lạ: {other}"),
        }
    }
````

Edit 3, `old_string`:

````rust
        drop(img);
        let recipe = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev}}}}}"#)).unwrap();
        let t = Instant::now();
        let rendered = pollster::block_on(r.render_with(&recipe, None, &small, RenderOpts { scale: target as f64 / long as f64 })).expect("render");
        let t_rd = t.elapsed().as_secs_f64();
        println!("{name}: nguồn {iw}x{ih} → {}x{}; EV {ev:+.4}; analyze {t_an:.2} s, resize {t_rs:.2} s, render {t_rd:.2} s; GPS trong metadata: {}", rendered.width, rendered.height, meta.gps.as_ref().is_some_and(|g| matches!(g.latitude_ref, 'N' | 'S')));
        let files: [(&str, Format); 5] = [
````

`new_string`:

````rust
        drop(img);
        let recipe = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev}}}}}"#)).unwrap();
        let t = Instant::now();
        let rendered = pollster::block_on(r.render_with(&recipe, None, &small, RenderOpts { scale: target as f64 / long as f64, output: space })).expect("render");
        let t_rd = t.elapsed().as_secs_f64();
        println!("{name}: nguồn {iw}x{ih} → {}x{}; EV {ev:+.4}; analyze {t_an:.2} s, resize {t_rs:.2} s, render {t_rd:.2} s; GPS trong metadata: {}", rendered.width, rendered.height, meta.gps.as_ref().is_some_and(|g| matches!(g.latitude_ref, 'N' | 'S')));
        let files: [(&str, Format); 5] = [
````

Edit 4, `old_string`:

````rust
            ("out.webp", Format::webp()),
        ];
        for (file, format) in files {
            let t = Instant::now();
            let bytes = export(&rendered, &meta, &ExportOptions { format, color_space: ColorSpace::Srgb }).unwrap_or_else(|e| panic!("{name}/{file}: {e}"));
            std::fs::write(dst.join(file), &bytes).unwrap();
            println!("  {file}: {} byte, {:.2} s", bytes.len(), t.elapsed().as_secs_f64());
        }
````

`new_string`:

````rust
            ("out.webp", Format::webp()),
        ];
        for (file, format) in files {
            if check_color_space(&format, space).is_err() {
                println!("  {file}: bỏ qua ({} không hỗ trợ định dạng 8-bit)", space.name());
                continue;
            }
            let t = Instant::now();
            let bytes = export(&rendered, &meta, &ExportOptions { format, color_space: space }).unwrap_or_else(|e| panic!("{name}/{file}: {e}"));
            std::fs::write(dst.join(file), &bytes).unwrap();
            println!("  {file}: {} byte, {:.2} s", bytes.len(), t.elapsed().as_secs_f64());
        }
````

- [ ] **Bước 3: Tạo `tools/export/verify_colorspaces.py`:**

**Tạo `tools/export/verify_colorspaces.py`** (chép nguyên văn, UTF-8 không BOM, công cụ Write):

````python
"""Kiểm chứng độc lập màu của các tệp đa không gian màu do `export_spaces` sinh ra (spec GĐ1d1b mục 3.7 điểm 4 và 5). Không dùng mã Rust để suy màu.
Dùng: py -3 -X utf8 tools/export/verify_colorspaces.py <thư mục do `cargo run --release -p edp-engine --example export_spaces` ghi>

Cách làm: tự phân tích profile ICC kiểu ma trận và TRC nhúng trong tệp (numpy), đổi từng ô sang XYZ D50, rồi so ΔE2000 với màu kỳ vọng suy ra từ ảnh nguồn
(RGB tuyến tính Rec.2020 -> XYZ D65 từ primaries BT.2020 -> thích ứng Bradford sang D50). Với ô nằm trong gam của đích (tính trong script) kỳ vọng bằng chính màu nguồn;
ô ngoài gam đích phải được đưa vào gam và giữ hue Oklab. Bộ đọc ICC được đối chiếu với lcms2 (Pillow ImageCms) trước khi tin kết quả.
Thoát 0 nếu mọi kiểm tra bắt buộc đạt."""
import io
import json
import struct
import sys
from pathlib import Path

import cv2
import numpy as np
import tifffile
from PIL import Image, ImageCms
from skimage.color import deltaE_ciede2000, xyz2lab

FAILS = []


def check(name, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + name + (f"  [{detail}]" if detail else ""))
    if not ok:
        FAILS.append(name)


# ---- hằng số màu (W3C CSS Color 4, mục 10 và 19; viết lại độc lập trong script)
D65 = (0.3127, 0.3290)
D50 = (0.3457, 0.3585)
PRIMARIES = {
    "srgb": ([(0.640, 0.330), (0.300, 0.600), (0.150, 0.060)], D65),
    "display-p3": ([(0.680, 0.320), (0.265, 0.690), (0.150, 0.060)], D65),
    "adobe-rgb": ([(0.640, 0.330), (0.210, 0.710), (0.150, 0.060)], D65),
    "prophoto": ([(0.734699, 0.265301), (0.159597, 0.840403), (0.036598, 0.000105)], D50),
    "rec2020": ([(0.708, 0.292), (0.170, 0.797), (0.131, 0.046)], D65),
}
BRADFORD = np.array([[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]])
OKLAB_M1 = np.array([[0.8189330101, 0.3618667424, -0.1288597137], [0.0329845436, 0.9293118715, 0.0361456387], [0.0482003018, 0.2643662691, 0.6338517070]])
OKLAB_M2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099], [0.0259040371, 0.7827717662, -0.8086757660]])


def white_xyz(xy):
    return np.array([xy[0] / xy[1], 1.0, (1 - xy[0] - xy[1]) / xy[1]])


def rgb_to_xyz(prim, white):
    cols = np.array([white_xyz(p) for p in prim]).T
    s = np.linalg.solve(cols, white_xyz(white))
    return cols * s


def adapt(src, dst):
    """Ma trận thích ứng Bradford XYZ(trắng src) -> XYZ(trắng dst)."""
    ls, ld = BRADFORD @ white_xyz(src), BRADFORD @ white_xyz(dst)
    return np.linalg.inv(BRADFORD) @ np.diag(ld / ls) @ BRADFORD


M2020 = rgb_to_xyz(*PRIMARIES["rec2020"])
A65_50 = adapt(D65, D50)
A50_65 = np.linalg.inv(A65_50)


def dest_matrix(space):
    prim, white = PRIMARIES[space]
    return rgb_to_xyz(prim, white), white


def expected_xyz50(rgb2020):
    return (rgb2020 @ M2020.T) @ A65_50.T


def dest_lin(space, rgb2020):
    """RGB tuyến tính của đích (không kẹp) từ RGB tuyến tính Rec.2020."""
    m, white = dest_matrix(space)
    xyz = (rgb2020 @ M2020.T)
    if white == D50:
        xyz = xyz @ A65_50.T
    return xyz @ np.linalg.inv(m).T


def in_gamut(space, rgb2020, eps=1e-6):
    lin = dest_lin(space, rgb2020)
    return np.all((lin >= -eps) & (lin <= 1 + eps), axis=1)


def oklab_from_xyz65(xyz):
    lms = np.cbrt(xyz @ OKLAB_M1.T)
    return lms @ OKLAB_M2.T


# ---- bộ đọc ICC kiểu ma trận và TRC
class Icc:
    def __init__(self, data):
        self.d = data
        n = struct.unpack(">I", data[128:132])[0]
        self.tags = {}
        for i in range(n):
            sig, off, size = struct.unpack(">4sII", data[132 + 12 * i : 144 + 12 * i])
            self.tags[sig.decode("latin1")] = (off, size)
        for need in ("rXYZ", "gXYZ", "bXYZ", "rTRC", "gTRC", "bTRC"):
            assert need in self.tags, f"profile không phải kiểu ma trận và TRC: thiếu {need}"
        self.matrix = np.array([self._xyz(t) for t in ("rXYZ", "gXYZ", "bXYZ")]).T
        self.trc = [self._curve(t) for t in ("rTRC", "gTRC", "bTRC")]

    def _tag(self, name):
        off, size = self.tags[name]
        return self.d[off : off + size]

    def _xyz(self, name):
        t = self._tag(name)
        assert t[:4] == b"XYZ "
        return np.array(struct.unpack(">3i", t[8:20])) / 65536.0

    def _curve(self, name):
        t = self._tag(name)
        kind = t[:4]
        if kind == b"curv":
            n = struct.unpack(">I", t[8:12])[0]
            if n == 0:
                return ("identity", None)
            if n == 1:
                return ("gamma", struct.unpack(">H", t[12:14])[0] / 256.0)
            return ("table", np.array(struct.unpack(f">{n}H", t[12 : 12 + 2 * n])) / 65535.0)
        assert kind == b"para", f"kiểu đường cong lạ: {kind}"
        ftype = struct.unpack(">H", t[8:10])[0]
        counts = {0: 1, 1: 3, 2: 4, 3: 5, 4: 7}
        p = np.array(struct.unpack(f">{counts[ftype]}i", t[12 : 12 + 4 * counts[ftype]])) / 65536.0
        return ("para", (ftype, p))

    @staticmethod
    def _eval(c, x):
        kind, p = c
        x = np.asarray(x, dtype=np.float64)
        if kind == "identity":
            return x
        if kind == "gamma":
            return np.power(x, p)
        if kind == "table":
            return np.interp(x, np.linspace(0, 1, len(p)), p)
        ftype, q = p
        g = q[0]
        if ftype == 0:
            return np.power(x, g)
        a, b = q[1], q[2]
        if ftype == 1:
            return np.where(x >= -b / a, np.power(np.maximum(a * x + b, 0), g), 0.0)
        c_ = q[3]
        if ftype == 2:
            return np.where(x >= -b / a, np.power(np.maximum(a * x + b, 0), g) + c_, c_)
        d = q[4]
        if ftype == 3:
            return np.where(x >= d, np.power(np.maximum(a * x + b, 0), g), c_ * x)
        e, f = q[5], q[6]
        return np.where(x >= d, np.power(np.maximum(a * x + b, 0), g) + e, c_ * x + f)

    def to_xyz50(self, enc):
        """enc: (N, 3) mã hóa trong [0, 1] -> XYZ D50 (PCS)."""
        lin = np.stack([self._eval(self.trc[i], enc[:, i]) for i in range(3)], axis=1)
        return lin @ self.matrix.T, lin


def srgb_encode(v):
    v = np.clip(v, 0.0, 1.0)
    return np.where(v <= 0.0031308, 12.92 * v, 1.055 * np.power(v, 1 / 2.4) - 0.055)


def lcms_validate(icc_bytes, name):
    """Đối chiếu bộ đọc numpy với lcms2: 4096 màu 8-bit ngẫu nhiên xác định, profile của tệp -> sRGB; chỉ so các màu nằm trong gam sRGB."""
    rng = np.random.default_rng(2026)
    enc8 = rng.integers(0, 256, size=(4096, 3), dtype=np.uint8)
    prof = ImageCms.ImageCmsProfile(io.BytesIO(icc_bytes))
    t = ImageCms.buildTransform(prof, ImageCms.createProfile("sRGB"), "RGB", "RGB", renderingIntent=ImageCms.Intent.RELATIVE_COLORIMETRIC)
    got = np.asarray(ImageCms.applyTransform(Image.fromarray(enc8.reshape(1, -1, 3)), t)).reshape(-1, 3).astype(int)
    icc = Icc(icc_bytes)
    xyz50, _ = icc.to_xyz50(enc8 / 255.0)
    lin_srgb = (xyz50 @ A50_65.T) @ np.linalg.inv(rgb_to_xyz(*PRIMARIES["srgb"])).T
    inside = np.all((lin_srgb > 0.002) & (lin_srgb < 0.998), axis=1)
    want = np.round(srgb_encode(lin_srgb) * 255).astype(int)
    diff = np.abs(got - want)[inside].max() if inside.any() else 0
    check(f"{name}: bộ đọc ICC khớp lcms2 (sang sRGB, {int(inside.sum())} màu trong gam sRGB)", diff <= 1, f"lệch tối đa {diff} mức 8-bit")


def main(d):
    d = Path(d)
    meta = json.loads((d / "source.json").read_text(encoding="utf-8"))
    src = np.fromfile(d / "source.f32", dtype="<f4").reshape(meta["height"], meta["width"], 3).astype(np.float64)
    cell = meta["width"] // 8
    mid = cell // 2
    patches = src[mid::cell, mid::cell].reshape(-1, 3)
    print(f"nguồn {meta['width']}x{meta['height']}, {len(patches)} ô")
    xyz_exp50 = expected_xyz50(patches)
    lab_exp = xyz2lab(xyz_exp50, illuminant="D50", observer="2")
    xyz_exp65 = patches @ M2020.T
    ok_hue = np.hypot(*oklab_from_xyz65(xyz_exp65)[:, 1:].T) > 0.02  # chỉ xét hue ở ô có chroma đủ lớn
    summary = []
    for space in PRIMARIES:
        tif = tifffile.imread(d / f"{space}_tiff16.tif")
        png = cv2.imread(str(d / f"{space}_png16.png"), cv2.IMREAD_UNCHANGED | cv2.IMREAD_ANYDEPTH)[..., ::-1]
        check(f"{space}: TIFF 16-bit và PNG-16 giống từng bit", tif.dtype == np.uint16 and np.array_equal(tif, png), f"{tif.dtype} {tif.shape}")
        with tifffile.TiffFile(d / f"{space}_tiff16.tif") as tf:
            icc_bytes = bytes(tf.pages[0].tags[34675].value)
        png_icc = Image.open(d / f"{space}_png16.png").info.get("icc_profile")
        check(f"{space}: TIFF và PNG nhúng cùng một profile ICC", png_icc == icc_bytes, f"{len(icc_bytes)} byte")
        lcms_validate(icc_bytes, space)
        icc = Icc(icc_bytes)
        enc = (tif.astype(np.float64) / 65535.0)[mid::cell, mid::cell].reshape(-1, 3)
        xyz50, lin_dest = icc.to_xyz50(enc)
        lab_got = xyz2lab(xyz50, illuminant="D50", observer="2")
        de = deltaE_ciede2000(lab_exp, lab_got)
        ing = in_gamut(space, patches)
        n_in, n_out = int(ing.sum()), int((~ing).sum())
        de_in = de[ing]
        # ô trong gam: kênh tuyến tính của đích nằm trong [0, 1]; "bên trong" nếu cách biên trên 0,002; ô sát biên chỉ ghi nhận (nhạy với f16 của ảnh vào)
        lin_d = dest_lin(space, patches)
        deep = ing & np.all((lin_d >= 0.002) & (lin_d <= 0.998), axis=1)
        edge = ing & ~deep
        check(f"{space}: {int(deep.sum())} ô nằm hẳn trong gam đích (mọi kênh tuyến tính trong [0,002; 0,998]) khớp kỳ vọng, ΔE2000 tối đa nhỏ hơn 1", de[deep].max() < 1.0, f"tối đa {de[deep].max():.4f}, trung bình {de[deep].mean():.4f}")
        if edge.any():
            print(f"INFO {space}: {int(edge.sum())} ô nằm trên biên gam đích: ΔE2000 tối đa {de[edge].max():.4f}, trung bình {de[edge].mean():.4f} (ghi nhận; ô sát biên nhạy với f16 của ảnh vào và gamut mapping gần cusp xanh dương)")
        # ô ngoài gam đích: nằm trong gam (đã đúng vì mã hóa trong [0, 1]) và giữ hue Oklab
        if n_out:
            hue_in = np.degrees(np.arctan2(*oklab_from_xyz65(xyz_exp65)[:, 2:0:-1].T))
            hue_out = np.degrees(np.arctan2(*oklab_from_xyz65(xyz50 @ A50_65.T)[:, 2:0:-1].T))
            dh = np.abs((hue_in - hue_out + 180) % 360 - 180)[(~ing) & ok_hue]
            worst = dh.max() if len(dh) else 0.0
            check(f"{space}: {n_out} ô ngoài gam đích được đưa vào gam và giữ hue (độ lệch hue Oklab dưới 1 độ)", worst < 1.0, f"tối đa {worst:.4f} độ trên {len(dh)} ô có chroma đủ lớn; ΔE2000 so với nguồn: tối đa {de[~ing].max():.2f} (ghi nhận)")
        else:
            print(f"INFO {space}: mọi ô nằm trong gam đích")
        # màu ngoài gam sRGB nhưng trong gam đích phải được giữ (không bị kẹp về sRGB)
        kept = (~in_gamut("srgb", patches)) & ing
        if space != "srgb" and kept.any():
            check(f"{space}: {int(kept.sum())} ô ngoài gam sRGB nhưng trong gam đích được giữ", de[kept].max() < 1.0, f"tối đa {de[kept].max():.4f}")
        summary.append((space, int(deep.sum()), n_out, de[deep].max(), de[deep].mean()))
    print("-" * 40)
    print("tóm tắt (đích, ô bên trong gam, ô ngoài gam, ΔE2000 tối đa, trung bình ở ô bên trong gam):")
    for row in summary:
        print(f"  {row[0]:10s} {row[1]:3d} {row[2]:3d}  {row[3]:.4f}  {row[4]:.4f}")
    print(f"kết quả: {len(FAILS)} kiểm tra hỏng")
    return 1 if FAILS else 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1]))
````

- [ ] **Bước 4: Build.** `cargo build --release -p edp-engine --examples -j 2` (kỳ vọng `Finished`, không `warning`).

- [ ] **Bước 5: Bộ tệp thử tổng hợp và kiểm chứng độc lập.** `cargo run --release -p edp-engine --example export_spaces -j 2 -- target\review\d1b\spaces` (kỳ vọng 13 dòng `<tệp>: <n> byte`: sRGB, Display P3, AdobeRGB mỗi đích 3 tệp; ProPhoto và Rec.2020 mỗi đích 2 tệp). Rồi `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\export\verify_colorspaces.py target\review\d1b\spaces`. Kỳ vọng: mọi dòng `PASS`, không `FAIL`, cuối cùng `kết quả: 0 kiểm tra hỏng`; bảng tóm tắt (đích, ô bên trong gam, ô ngoài gam, ΔE2000 tối đa, trung bình) tham chiếu của controller: srgb 20 41 0,0560 0,0269; display-p3 21 39 0,0797 0,0277; adobe-rgb 20 40 0,0722 0,0224; prophoto 56 4 0,0700 0,0283; rec2020 25 4 0,0878 0,0241; dòng `INFO` cho ô trên biên: sRGB ΔE2000 tối đa 5,0446 (3 ô), các đích khác tối đa 0,0332. Số của bạn có thể lệch ở chữ số cuối nếu GPU khác; **dừng và báo nếu có `FAIL` hoặc `kiểm tra hỏng` khác 0**. Ghi toàn bộ đầu ra.

- [ ] **Bước 6: Bộ tệp bảng màu S-3 cho phép thử Affinity.** `cargo run --release -p edp-engine --example export_spaces -j 2 -- target\review\d1b\chart --source-srgb target\review\d1\chart_src\chart` (kỳ vọng cũng 13 dòng; `target\review\d1b\chart\source.json` là `{"width":600,"height":400}`). Không chạy `verify_colorspaces.py` trên thư mục này (script chỉ dành cho lưới 64 ô; bảng màu dùng cho phép thử Affinity).

- [ ] **Bước 7: Tạo `tools/export/icc_desc.py`:**

**Tạo `tools/export/icc_desc.py`** (chép nguyên văn, UTF-8 không BOM, công cụ Write):

````python
import io
import sys

from PIL import Image, ImageCms

for p in sys.argv[1:]:
    im = Image.open(p)
    icc = im.info.get("icc_profile")
    if icc is None:
        print(p, "KHÔNG có ICC")
        continue
    prof = ImageCms.ImageCmsProfile(io.BytesIO(icc))
    print(p, len(icc), "byte,", ImageCms.getProfileDescription(prof).strip())
````

- [ ] **Bước 8: `export_demo --space`.** Với `$sp` lần lượt `p3` và `prophoto`: `cargo run --release -p edp-engine --example export_demo -j 2 -- target\review\d1b\demo_$sp target\review\e1 --names nef --long-edge 512 --space $sp`. Kỳ vọng: với `p3` đủ 5 tệp (`out.tif`, `out8.png`, `out16.png`, `out.jpg`, `out.webp`); với `prophoto` chỉ 2 tệp (`out.tif`, `out16.png`), ba tệp 8-bit in dòng `bỏ qua (prophoto không hỗ trợ định dạng 8-bit)`. Rồi kiểm profile nhúng: `spikes\.venv\Scripts\python.exe -X utf8 tools\export\icc_desc.py target\review\d1b\demo_p3\nef\out.jpg target\review\d1b\demo_p3\nef\out8.png target\review\d1b\demo_p3\nef\out16.png target\review\d1b\demo_p3\nef\out.webp target\review\d1b\demo_prophoto\nef\out16.png target\review\d1b\demo_prophoto\nef\out.tif`. Kỳ vọng: bốn tệp P3 `600 byte, Display P3`, hai tệp ProPhoto `532 byte, ProPhoto RGB`.

- [ ] **Bước 9: Báo cáo** (như Task 1 Bước 8), kèm toàn bộ đầu ra các lệnh ở Bước 5 đến 8.


---

### Task 5: toàn workspace, wasm và kết quả

**Giao diện:** Consumes: Task 1 đến 4. Produces: `docs/gd1/GD1d1b-results.md` và `docs/gd1/GD1d1b.json`. Không đổi mã.

- [ ] **Bước 1: Toàn workspace.** `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test --workspace -j 2 -- --test-threads=1` (có thể mất 15 phút trở lên; chạy nền và đợi bằng kiểm tra tệp log). Kỳ vọng: mọi binary `test result: ok`; tổng **235** test (215 trước đó cộng 2 của `edp-core`, 10 của `edp-engine` lib, 3 của `dest_parity`, 5 của `edp-export`); ghi số test từng binary (`edp_core` 19, `edp_engine` lib 118, `dest_parity` 3, `edp_export` 38).
- [ ] **Bước 2: wasm.** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String "edp-export|webp|tiff|moxcms|jpeg-encoder"` (kỳ vọng không có dòng); `(Get-Item target\wasm32-unknown-unknown\release\edp_wasm.wasm).Length`. **Engine đổi mã nên kích thước có thể khác 1775490: ghi số thật** (không phải lỗi; không dừng).
- [ ] **Bước 3: Viết `docs/gd1/GD1d1b-results.md`** (tiếng Việt, UTF-8 không BOM, công cụ Write), cùng khung với `docs/gd1/GD1d1-results.md` (đọc tệp đó để theo cấu trúc). Nội dung:
  - Đầu: ngày thực thi; spec; plan; máy; phiên bản `moxcms` 0,9,2.
  - **Bảng tiêu chí ra** (spec mục 7), cột `# | Tiêu chí | Kết quả | Bằng chứng`:
    1. test workspace (ba biến môi trường) và build wasm32 — PASS nếu Bước 1 và 2 như kỳ vọng; ghi kích thước wasm.
    2. hồi quy sRGB — PASS nếu Task 2 Bước 7 như kỳ vọng (mọi test và golden hiện có đạt, 0 failed).
    3. test hằng số — PASS nếu Task 1 Bước 7 như kỳ vọng.
    4. GPU so CPU cho từng đích trên 3 backend native — PASS nếu Task 2 Bước 6 đạt; ghi ΔE2000 tối đa và lệch 8-bit tối đa thật.
    5. `verify_colorspaces.py` — PASS nếu Task 4 Bước 5 `0 kiểm tra hỏng`; ghi bảng tóm tắt và dòng `INFO`.
    6. test `edp-export` — PASS nếu Task 3 Bước 4 như kỳ vọng.
    7. Phép thử Affinity — **PENDING_OWNER** (bộ tệp ở `target\review\d1b\chart`; hướng dẫn do controller viết).
    8. Tài liệu — "chờ Task 6".
    Dòng tổng theo kết quả thật (đếm lại).
  - Mục **Kết quả đo**: bảng của `verify_colorspaces.py` (Task 4 Bước 5), dòng `INFO` ô trên biên, số test từng binary, kích thước tệp xuất ở `d1b\spaces` và `d1b\chart`, kết quả `export_demo --space` và profile nhúng (Task 4 Bước 8), kích thước wasm.
  - Mục **Khai báo giới hạn và điểm lệch**: chép nguyên bảng 9 điểm của plan.
  - Mục **Phát hiện**: (1) bộ đọc ICC numpy khớp lcms2 (Pillow `ImageCms`) trong 1 mức 8-bit cho cả 5 profile; (2) ô trên biên gam sRGB nhạy (điểm 2 của bảng); (3) mọi TIFF 16-bit và PNG-16 cùng đích giống từng bit và cùng ICC.
  - Mục **Việc chờ chủ dự án**: chạy phép thử Affinity (hướng dẫn do controller viết) và quyết định đích mặc định khi xuất cho Affinity (hoãn đến (d6)).
- [ ] **Bước 4: Viết `docs/gd1/GD1d1b.json`** (UTF-8 không BOM, Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd1/GD1d1b.json',encoding='utf-8'))"`): khóa `phase` ("GD1d1b"), `date`, `criteria` (c1 đến c8; c7 là `"PENDING_OWNER"`, c8 là `"PENDING"`), `criteria_notes`, `numbers` (số test từng binary, kích thước wasm, bảng ΔE2000 từng đích, ΔE2000 và lệch 8-bit GPU so CPU), `deviations` (9 điểm).
- [ ] **Bước 5: Kiểm baseline không đổi.** `py -3 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo (kỳ vọng `brd.md` bằng `brd-v0.10.md`, tương tự SRS và Diagrams).
- [ ] **Bước 6: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.

---

## Cổng duyệt của chủ dự án (controller làm, không giao cho subagent)

Sau Task 5, controller kiểm lại độc lập (`gd1d1b_tool.py check 5`, chạy lại `verify_colorspaces.py`), viết `docs/gd1/GD1d1b-huong-dan-thu-affinity.md` và mời chủ dự án mở năm TIFF 16-bit của bảng màu S-3 (`target\review\d1b\chart\*_tiff16.tif`, mỗi tệp nhúng profile riêng) trong Affinity 3.3.3, xuất lại từng tệp thành TIFF 16-bit sRGB (không nén, giữ nguyên kích thước), lưu vào `spikes\out\d1b\affinity_export`. Controller so ΔE2000 với nguồn bằng `tools/export/affinity_compare.py` (hoặc phiên bản cho d1b): nếu Affinity hiểu ICC thì ΔE2000 gần 0 ở cả năm tệp; nếu bỏ qua ICC thì AdobeRGB, ProPhoto, Rec.2020 (và P3 ở mức nhẹ hơn) lệch rõ. Chủ dự án quyết định kết quả tiêu chí 7.

---

### Task 6 (chạy sau khi chủ dự án chạy phép thử Affinity): ghi kết quả và đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 5 và kết quả Affinity do controller cho trong brief. Produces: `GD1d1b-results.md` và `GD1d1b.json` cập nhật (tiêu chí 7, 8); `docs/specs/color-pipeline.md`, `docs/specs/export-spec.md`, `docs/architecture/architecture.md` cập nhật. Không đổi mã.

- [ ] **Bước 1:** Cập nhật `docs/gd1/GD1d1b-results.md` và `GD1d1b.json`: tiêu chí 7 theo kết quả controller ghi trong brief (ΔE2000 từng tệp Affinity; Affinity hiểu ICC hay bỏ qua; kèm điều kiện khai báo nếu chủ dự án nêu); tiêu chí 8 `PASS` sau Bước 2 đến 4; sửa dòng tổng; xóa "chờ Task 6".
- [ ] **Bước 2:** Cập nhật `docs/specs/color-pipeline.md`: đọc tệp rồi thêm một đoạn `Cập nhật 2026-11-13 theo GĐ1d1b (docs/gd1/GD1d1b-results.md):` **ở cuối mục 6 (xuất file)** hoặc ngay sau mục đó nếu không có mục riêng (không sửa các bảng cũ), nêu: engine nhận `RenderOpts.output` (`OutputSpace`), gamut mapping Ottosson tổng quát theo ma trận đích, mã hóa theo đích; Recipe có LUT chỉ giữ gam sRGB; hằng số lấy từ nguồn chính thức, đường cong ProPhoto và Rec.2020 theo profile `moxcms` (khác W3C CSS Color 4, nêu số liệu như bảng khai báo điểm 1).
- [ ] **Bước 3:** Cập nhật `docs/specs/export-spec.md`: đọc tệp rồi thêm **trước** mục `## 8. Lỗi và giới hạn` một đoạn `Cập nhật 2026-11-13 theo GĐ1d1b (docs/gd1/GD1d1b-results.md):` (không sửa các bảng cũ), nêu: đã cài Display P3, AdobeRGB, ProPhoto, Rec.2020; PNG-8, JPEG, WebP chỉ sRGB, Display P3, AdobeRGB (mã `EXPORT_INVALID_COLORSPACE`); TIFF 16-bit và PNG-16 mọi đích; EXIF `ColorSpace` 1 hoặc 0xFFFF; kết quả phép thử Affinity.
- [ ] **Bước 4:** Cập nhật `docs/architecture/architecture.md`: đọc tệp; nếu có dòng mô tả `edp-core` hoặc `edp-export` thì thêm ngắn "kiểu `OutputSpace` dùng chung (GĐ1d1b)"; không đổi ADR.
- [ ] **Bước 5:** Kiểm baseline không đổi (lệnh Task 5 Bước 5) và **báo cáo** vào tệp báo cáo.
