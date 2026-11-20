# GĐ2c — Cân bằng trắng tự động (`edp-analyze`, `edp-theme`, `edp-engine`): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử và kiểm chứng ở thư mục thử `E:\tools\probe\gd2c`; **chép đúng từng ký tự**, controller so từng byte với bản đã kiểm chứng sau mỗi task.

**Mục tiêu:** khi chủ đề đặt `normalize.wb: "auto"`, `auto_edit` ước lượng phần lệch màu còn lại của ảnh (điểm gần trung tính) và, nếu đủ tin cậy và độ lệch đủ rõ, ghi `base.wb = {mode: "auto", kelvin, tint}` vào Recipe; ngược lại giữ `as_shot` kèm lý do. Mức can thiệp **thận trọng** (chủ dự án chọn).

**Kiến trúc:** `edp-analyze` thêm `estimate_wb` (module `wb` chứa bản sao ma trận Bradford, Planckian, `wb_matrix` và bộ giải Newton tất định) và `Analysis.wb`; `edp-theme::apply_theme` ghi kết quả vào Recipe; `edp-engine` coi `WbMode::Auto` như `Manual` theo kelvin và tint đã lưu; công cụ duyệt `wb_review` (so `as_shot` với tự động) và `theme_review`, `check_recipes.py` cập nhật.

**Công nghệ:** Rust 1.99.1 `x86_64-pc-windows-gnu`; Python (venv `spikes\.venv`: numpy, `jsonschema` 4.26.0).

**Spec:** `docs/superpowers/specs/2026-11-13-edp-gd2c-auto-wb-design.md` (đã duyệt 2026-11-13, kèm "Điều chỉnh 2026-11-13" ở mục 3.1, 3.2, 3.6, 6). Đọc mục 1 đến 7; mục 8 là việc để sau, **không làm**.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, kết thúc dòng LF.
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn.
- Chạy từ thư mục `E:\Project\EDP`. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`. Python: `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"` và `spikes\.venv\Scripts\python.exe -X utf8`.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu và ảnh sinh ra có thể chứa người; chỉ chạy script và đọc số. Bạn không mở các tệp PNG, JPEG, TIFF, `.f32`; chỉ chủ dự án xem bảng so sánh.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là của controller.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `crates/edp-raw`, `crates/edp-export`, `crates/edp-wasm`, `crates/edp-core`, `docs/superpowers/specs/*`, `docs/specs/*`, `docs/architecture/*` (Task 6 do controller giao riêng), và mọi tệp ngoài danh sách "Cấu trúc tệp" của task đang làm. `Cargo.lock` do cargo tự cập nhật.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Trạng thái có sẵn (controller đã làm trước khi viết plan, 2026-11-13)

- GĐ2b đã đóng; `target\review\e1` có `nef/arw/cr2/cr3/r6/white .f32` và `.json` (**thiếu thì dừng và báo**); `target\review\c2\rebuild9.f32`; `spikes\.venv` có numpy và `jsonschema`.
- Controller đã chạy thử toàn bộ chuỗi ở thư mục thử `E:\tools\probe\gd2c` (số tham chiếu ở "Kỳ vọng" từng bước): `edp-analyze` lib 21 và `wb_estimate` 11 test; Rust khớp numpy; `edp-theme` 15 test; engine `auto` giống `manual` từng bit (CPU, 3 backend GPU); `wb_review`, `theme_review` chạy 6 ảnh; `check_recipes.py` 0 kiểm tra hỏng.

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 6 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | **Không có đáp án đúng** (không bảng xám, ASM-010): "đúng" chỉ là Rust khớp numpy, tìm lại lệch đã biết trên ảnh tổng hợp và chủ dự án thấy ổn | spec mục 1, 6 điểm 1 | không tuyên bố độ chính xác tuyệt đối |
| 2 | Thuật toán (hướng A) và mọi ngưỡng là **đề xuất của trợ lý**; ngưỡng chroma của điểm gần trung tính đổi từ 0,05 xuống **0,02** theo số đo: với 0,05 ước lượng của `nef` đổi tint −34 đến −127 theo ngưỡng (không ổn định) | spec mục 3.6 | có thể chỉnh sau lần xem đầu |
| 3 | **Ám nặng không sửa được**: lệch từ khoảng 35 mired trở lên làm chroma của xám vượt 0,02 nên không đủ điểm, giữ `as_shot`; mức trần 60 mired gần như không chạm tới (trần tint 40 chạm được) | spec mục 3.6, 6 điểm 3 | đúng tinh thần thận trọng, nhưng nằm ngoài khả năng sửa |
| 4 | Ước lượng **phụ thuộc EV chuẩn hóa** (EV đổi tập pixel không cháy và không quá tối được chọn): đo tại EV chuẩn hóa thật của ảnh, chưa cộng `exposure_offset` | spec mục 3.6, 6 | ước lượng đã ghi không đổi khi chủ đề đổi offset |
| 5 | Engine coi `auto` như `manual` theo giá trị đã lưu (đổi một điều kiện ở `reference/mod.rs`; không đổi shader) | spec mục 3.4 | Recipe cũ không đổi kết quả |
| 6 | Duyệt trên 6 ảnh (5 RAW và 1 JPG nền trắng đã tone, của chủ dự án), chưa đạt cỡ khoảng 20 ảnh | spec mục 6 | chạy lại công cụ khi có thêm ảnh |
| 7 | wasm đổi kích thước (engine và `edp-analyze` đổi mã); Chrome và Edge không chạy lại (shader, golden không đổi) | — | ghi số wasm mới |
| 8 | FR-010 phần cân bằng trắng đạt ở chế độ thận trọng; **phần mask da** (luật `protect-skin`) vẫn mở (GĐ2d) | spec mục 1 | SRS vẫn đúng, không cần CR |

## Cấu trúc tệp

| Tệp | Việc | Task |
|---|---|---|
| `crates/edp-analyze/src/lib.rs` (sửa); `src/wb.rs`, `tests/wb_estimate.rs` (mới) | `estimate_wb`, `WbEstimate`, `Analysis.wb`, toán WB | 1 |
| `tools/analyze/wb_reference.py`, `crates/edp-analyze/tests/wb_reference.rs` (mới) | so với numpy độc lập | 2 |
| `crates/edp-engine/src/reference/mod.rs`, `tests/b1_parity.rs` (sửa) | `auto` giống `manual` | 3 |
| `crates/edp-theme/src/apply.rs`, `src/tests.rs` (sửa) | ghi cân bằng trắng vào Recipe | 4 |
| `crates/edp-engine/examples/theme_review.rs`, `tools/themes/check_recipes.py` (sửa); `examples/wb_review.rs` (mới) | công cụ duyệt và kiểm độc lập | 5 |
| `docs/gd2/GD2c-results.md`, `GD2c.json` (mới) | kết quả | 6 |
| `docs/specs/color-pipeline.md`, `recipe-theme.md`, `docs/architecture/architecture.md` (cập nhật) | tài liệu | 7 |


---

### Task 1: `edp-analyze`: `estimate_wb` và toán cân bằng trắng

**Giao diện:** Produces: `edp_analyze::{estimate_wb(&ImageBuf, ev: f64) -> Result<WbEstimate, AnalyzeError>, WbEstimate {applied, clamped, reason: WbReason, kelvin, tint, raw_kelvin, raw_tint, cast_mired, neutral_count: u64, neutral_fraction}, WbReason {Applied, TooFewNeutrals, WithinDeadZone, SolveFailed}}`; `Analysis.wb: WbEstimate` (do `analyze` điền tại `exposure_ev`). Module riêng `wb` (không công khai) chứa bản sao `wb_matrix` và bộ giải.

- [ ] **Bước 1: Tạo `crates/edp-analyze/src/wb.rs`:**

**Tạo `crates/edp-analyze/src/wb.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Toán cân bằng trắng cho `estimate_wb` (spec GĐ2c, `docs/superpowers/specs/2026-11-13-edp-gd2c-auto-wb-design.md` mục 3.1).
//! `edp-analyze` không phụ thuộc `edp-engine`, nên ma trận Bradford, xấp xỉ Planckian locus (Kim và cộng sự) và `wb_matrix` được SAO từ
//! `edp_engine::reference::wb` và `reference::color`; test `wb_matrix_matches_the_engine_reference` kiểm khớp đến 1e-12 trên một lưới (kelvin, tint).
//! Nguồn số liệu của các hằng số: xem đầu `edp-engine/src/reference/wb.rs`.
type Mat3 = [[f64; 3]; 3];
type Vec3 = [f64; 3];

/// Kelvin mà tại đó thanh cân bằng trắng là "không đổi" (bản sao của `edp_engine::params::WB_REFERENCE_KELVIN`).
pub(crate) const WB_REFERENCE_KELVIN: f64 = 6500.0;
/// Dải hợp lệ của hàm Planckian (bản sao của `WB_MODEL_MIN_KELVIN` và `WB_MODEL_MAX_KELVIN`).
pub(crate) const WB_MODEL_MIN_KELVIN: f64 = 1667.0;
pub(crate) const WB_MODEL_MAX_KELVIN: f64 = 25000.0;
/// |Duv| ứng với tint = ±150 (bản sao của `WB_TINT_DUV_AT_150`).
const WB_TINT_DUV_AT_150: f64 = 0.015;

const BRADFORD: Mat3 = [[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]];
const D65_XY: [f64; 2] = [0.3127, 0.3290];
const BT2020_PRIMARIES: [[f64; 2]; 3] = [[0.708, 0.292], [0.170, 0.797], [0.131, 0.046]];

/// Số lần lặp tối đa của bộ giải, bước tối đa mỗi lần lặp (mired và đơn vị tint), bước sai phân của ma trận Jacobi, và ngưỡng dư để coi là hội tụ.
const SOLVE_MAX_ITER: usize = 60;
const SOLVE_MAX_STEP: f64 = 50.0;
const SOLVE_DIFF_STEP: f64 = 0.5;
const SOLVE_TOLERANCE: f64 = 1e-12;
/// Nghiệm phải nằm trong dải mired của mô hình Planckian và trong khoảng tint của Recipe.
const SOLVE_MAX_ABS_TINT: f64 = 150.0;

fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut o = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    o
}

fn mat_vec(m: &Mat3, v: &Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn mat_inv(m: &Mat3) -> Mat3 {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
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

fn rec2020_to_xyz() -> Mat3 {
    let col = |xy: [f64; 2]| -> Vec3 { [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]] };
    let (r, g, b) = (col(BT2020_PRIMARIES[0]), col(BT2020_PRIMARIES[1]), col(BT2020_PRIMARIES[2]));
    let m: Mat3 = [[r[0], g[0], b[0]], [r[1], g[1], b[1]], [r[2], g[2], b[2]]];
    let s = mat_vec(&mat_inv(&m), &col(D65_XY));
    [
        [m[0][0] * s[0], m[0][1] * s[1], m[0][2] * s[2]],
        [m[1][0] * s[0], m[1][1] * s[1], m[1][2] * s[2]],
        [m[2][0] * s[0], m[2][1] * s[1], m[2][2] * s[2]],
    ]
}

fn kim_xy(t: f64) -> [f64; 2] {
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

fn xy_to_uv(xy: [f64; 2]) -> [f64; 2] {
    let d = -2.0 * xy[0] + 12.0 * xy[1] + 3.0;
    [4.0 * xy[0] / d, 6.0 * xy[1] / d]
}

fn uv_to_xy(uv: [f64; 2]) -> [f64; 2] {
    let d = 2.0 * uv[0] - 8.0 * uv[1] + 4.0;
    [3.0 * uv[0] / d, 2.0 * uv[1] / d]
}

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

fn white_xy(kelvin: f64, tint: f64) -> [f64; 2] {
    let t = kelvin.clamp(WB_MODEL_MIN_KELVIN, WB_MODEL_MAX_KELVIN);
    let uv = xy_to_uv(kim_xy(t));
    let n = locus_normal_uv(t);
    let duv = tint / 150.0 * WB_TINT_DUV_AT_150;
    uv_to_xy([uv[0] + duv * n[0], uv[1] + duv * n[1]])
}

fn white_xyz(xy: [f64; 2]) -> Vec3 {
    [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]]
}

fn bradford_adapt(src_white_xyz: Vec3, dst_white_xyz: Vec3) -> Mat3 {
    let rs = mat_vec(&BRADFORD, &src_white_xyz);
    let rd = mat_vec(&BRADFORD, &dst_white_xyz);
    let d: Mat3 = [[rd[0] / rs[0], 0.0, 0.0], [0.0, rd[1] / rs[1], 0.0], [0.0, 0.0, rd[2] / rs[2]]];
    mat_mul(&mat_inv(&BRADFORD), &mat_mul(&d, &BRADFORD))
}

/// Ma trận cân bằng trắng trong linear Rec.2020 (bản sao của `edp_engine::reference::wb::wb_matrix`): coi nguồn sáng là (kelvin, tint) rồi đưa về (6500 K, tint 0).
pub(crate) fn wb_matrix(kelvin: f64, tint: f64) -> Mat3 {
    let src = white_xyz(white_xy(kelvin, tint));
    let dst = white_xyz(white_xy(WB_REFERENCE_KELVIN, 0.0));
    let a = bradford_adapt(src, dst);
    let to_xyz = rec2020_to_xyz();
    mat_mul(&mat_inv(&to_xyz), &mat_mul(&a, &to_xyz))
}

/// Dư của phương trình trung tính: `wb_matrix(kelvin, tint) · m` có ba kênh bằng nhau khi cả hai tỷ số `R'/G' − 1` và `B'/G' − 1` bằng 0. Ẩn x = (mired, tint).
fn residual(x: [f64; 2], m: &Vec3) -> [f64; 2] {
    let v = mat_vec(&wb_matrix(1e6 / x[0], x[1]), m);
    [v[0] / v[1] - 1.0, v[2] / v[1] - 1.0]
}

/// Tìm (kelvin, tint) sao cho `wb_matrix(kelvin, tint) · m` là trung tính (ba kênh bằng nhau). Tất định: Newton với ma trận Jacobi sai phân trung tâm,
/// điểm đầu (6500 K, tint 0), tối đa `SOLVE_MAX_ITER` lần, mỗi bước giới hạn `SOLVE_MAX_STEP`. `None` nếu không hội tụ hoặc nghiệm ngoài dải
/// mired của mô hình Planckian (1667 K đến 25000 K) hoặc |tint| > 150.
pub(crate) fn solve_neutral(m: Vec3) -> Option<(f64, f64)> {
    if !(m[1] > 0.0) || !m.iter().all(|v| v.is_finite()) {
        return None;
    }
    let (mired_min, mired_max) = (1e6 / WB_MODEL_MAX_KELVIN, 1e6 / WB_MODEL_MIN_KELVIN);
    let mut x = [1e6 / WB_REFERENCE_KELVIN, 0.0];
    for _ in 0..SOLVE_MAX_ITER {
        let r = residual(x, &m);
        if !(r[0].is_finite() && r[1].is_finite()) {
            return None;
        }
        if r[0].abs() < SOLVE_TOLERANCE && r[1].abs() < SOLVE_TOLERANCE {
            let ok = x[0] >= mired_min && x[0] <= mired_max && x[1].abs() <= SOLVE_MAX_ABS_TINT;
            return if ok { Some((1e6 / x[0], x[1])) } else { None };
        }
        let mut j = [[0.0f64; 2]; 2];
        for c in 0..2 {
            let (mut xp, mut xm) = (x, x);
            xp[c] += SOLVE_DIFF_STEP;
            xm[c] -= SOLVE_DIFF_STEP;
            let (rp, rm) = (residual(xp, &m), residual(xm, &m));
            for row in 0..2 {
                j[row][c] = (rp[row] - rm[row]) / (2.0 * SOLVE_DIFF_STEP);
            }
        }
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        if !(det.abs() > 1e-30) {
            return None;
        }
        let dx = [-(j[1][1] * r[0] - j[0][1] * r[1]) / det, -(-j[1][0] * r[0] + j[0][0] * r[1]) / det];
        x = [x[0] + dx[0].clamp(-SOLVE_MAX_STEP, SOLVE_MAX_STEP), x[1] + dx[1].clamp(-SOLVE_MAX_STEP, SOLVE_MAX_STEP)];
        if !(x[0] > 1.0) {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use edp_engine::reference::wb as engine_wb;

    #[test]
    fn wb_matrix_matches_the_engine_reference() {
        for kelvin in [1667.0, 2000.0, 3200.0, 4500.0, 6500.0, 8000.0, 12000.0, 25000.0, 40000.0] {
            for tint in [-150.0, -40.0, 0.0, 5.0, 75.0, 150.0] {
                let (got, want) = (wb_matrix(kelvin, tint), engine_wb::wb_matrix(kelvin, tint));
                for i in 0..3 {
                    for j in 0..3 {
                        assert!((got[i][j] - want[i][j]).abs() < 1e-12, "kelvin {kelvin} tint {tint} [{i}][{j}]: {} khác {}", got[i][j], want[i][j]);
                    }
                }
            }
        }
    }

    #[test]
    fn solver_inverts_wb_matrix_for_a_known_cast() {
        for (kelvin, tint) in [(4500.0, 20.0), (5200.0, -15.0), (8500.0, 0.0), (6500.0, 0.0), (3500.0, 30.0)] {
            // màu bị ám: trung tính đi qua nghịch đảo của ma trận cân bằng trắng
            let cast = mat_vec(&mat_inv(&wb_matrix(kelvin, tint)), &[0.3, 0.3, 0.3]);
            let (k, t) = solve_neutral(cast).expect("phải có nghiệm");
            assert!((1e6 / k - 1e6 / kelvin).abs() < 1e-6 && (t - tint).abs() < 1e-6, "({kelvin}, {tint}) giải ra ({k}, {t})");
        }
    }

    #[test]
    fn solver_rejects_invalid_input_and_unreachable_casts() {
        assert_eq!(solve_neutral([0.2, 0.0, 0.2]), None);
        assert_eq!(solve_neutral([0.2, f64::NAN, 0.2]), None);
        // gần như chỉ có kênh xanh dương: nghiệm (nếu có) nằm ngoài dải của mô hình
        assert_eq!(solve_neutral([1e-6, 0.2, 5.0]), None);
    }
}
````

- [ ] **Bước 2: Sửa `crates/edp-analyze/src/lib.rs`:**

**Sửa `crates/edp-analyze/src/lib.rs`** bằng 7 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! `edp-analyze`: phân tích ảnh để chuẩn hóa phơi sáng (spec GĐ2a, `docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`).
//! GĐ2b thêm ba số liệu cho áp Theme (`clipped_shadows`, `mean_saturation`, `mean_hue_warmth`; spec `docs/superpowers/specs/2026-11-13-edp-gd2b-theme-apply-design.md` mục 3.4).
//! Thuần CPU, một luồng, không `unsafe`. Histogram chỉ dùng số nguyên (chỉ số lấy từ bit của f32, không `log`/`pow`) để kết quả
//! không phụ thuộc nền tảng. Đầu vào là ảnh f32 tuyến tính Rec.2020 sau giải mã (có thể lớn hơn 1,0).
use edp_core::ImageBuf;

/// Hệ số luma của Rec.2020 (ITU-R BT.2020: Kr 0,2627, Kb 0,0593, Kg 0,6780). Luma ở đây là TUYẾN TÍNH.
const LUMA: [f32; 3] = [0.2627, 0.6780, 0.0593];
````

`new_string`:

````rust
//! `edp-analyze`: phân tích ảnh để chuẩn hóa phơi sáng (spec GĐ2a, `docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`).
//! GĐ2b thêm ba số liệu cho áp Theme (`clipped_shadows`, `mean_saturation`, `mean_hue_warmth`; spec `docs/superpowers/specs/2026-11-13-edp-gd2b-theme-apply-design.md` mục 3.4).
//! GĐ2c thêm ước lượng cân bằng trắng tự động `estimate_wb` (điểm gần trung tính; spec `docs/superpowers/specs/2026-11-13-edp-gd2c-auto-wb-design.md` mục 3.1 và 3.2).
//! Thuần CPU, một luồng, không `unsafe`. Histogram chỉ dùng số nguyên (chỉ số lấy từ bit của f32, không `log`/`pow`) để kết quả
//! không phụ thuộc nền tảng. Đầu vào là ảnh f32 tuyến tính Rec.2020 sau giải mã (có thể lớn hơn 1,0).
use edp_core::ImageBuf;

mod wb;

/// Hệ số luma của Rec.2020 (ITU-R BT.2020: Kr 0,2627, Kb 0,0593, Kg 0,6780). Luma ở đây là TUYẾN TÍNH.
const LUMA: [f32; 3] = [0.2627, 0.6780, 0.0593];
````

Edit 2, `old_string`:

````rust
const SHADOW_LIMIT: f32 = 1.0 / 1024.0;
/// Hướng "ấm" trong mặt phẳng (a, b) của Oklab: hue 60° (cam). `mean_hue_warmth` tính chroma ở nửa mặt phẳng có tích vô hướng dương với hướng này.
const WARM_DIR: (f64, f64) = (0.5, 0.8660254037844386);

/// Tham số chuẩn hóa. Giá trị mặc định do chủ dự án chốt bằng mắt ở gói ảnh duyệt GĐ2a (2026-11-12).
#[derive(Clone, Copy, Debug, PartialEq)]
````

`new_string`:

````rust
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

/// Tham số chuẩn hóa. Giá trị mặc định do chủ dự án chốt bằng mắt ở gói ảnh duyệt GĐ2a (2026-11-12).
#[derive(Clone, Copy, Debug, PartialEq)]
````

Edit 3, `old_string`:

````rust
    pub mean_saturation: f64,
    /// Tỷ lệ chroma (có trọng số) ở nửa mặt phẳng hue ấm quanh 60° (0 đến 1; ảnh gần như không có màu, trung bình chroma dưới 1e-3, thì 0,5).
    pub mean_hue_warmth: f64,
}

/// Ba số liệu ảnh mới của GĐ2b tại một EV tùy ý (cùng định nghĩa như các trường của `Analysis`).
````

`new_string`:

````rust
    pub mean_saturation: f64,
    /// Tỷ lệ chroma (có trọng số) ở nửa mặt phẳng hue ấm quanh 60° (0 đến 1; ảnh gần như không có màu, trung bình chroma dưới 1e-3, thì 0,5).
    pub mean_hue_warmth: f64,
    /// Ước lượng cân bằng trắng tự động tại `exposure_ev` (GĐ2c).
    pub wb: WbEstimate,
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
````

Edit 4, `old_string`:

````rust
    })
}

/// Tính EV chuẩn hóa phơi sáng và các số liệu sau chuẩn hóa. Không đổi ảnh. Xem spec mục 3.2.
pub fn analyze(img: &ImageBuf, p: &NormalizeParams) -> Result<Analysis, AnalyzeError> {
    let valid = p.mid_gray_luma > 0.0 && p.mid_gray_luma <= 1.0 && p.max_abs_ev > 0.0 && p.max_abs_ev <= 5.0 && p.clip_limit >= 0.0 && p.clip_limit < 1.0;
````

`new_string`:

````rust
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
````

Edit 5, `old_string`:

````rust
        }
    }
    let extra = image_metrics(img, exposure_ev)?;
    Ok(Analysis {
        exposure_ev,
        ev_to_mid_gray,
````

`new_string`:

````rust
        }
    }
    let extra = image_metrics(img, exposure_ev)?;
    let wb = estimate_wb(img, exposure_ev)?;
    Ok(Analysis {
        exposure_ev,
        ev_to_mid_gray,
````

Edit 6, `old_string`:

````rust
        clipped_shadows: extra.clipped_shadows,
        mean_saturation: extra.mean_saturation,
        mean_hue_warmth: extra.mean_hue_warmth,
    })
}

````

`new_string`:

````rust
        clipped_shadows: extra.clipped_shadows,
        mean_saturation: extra.mean_saturation,
        mean_hue_warmth: extra.mean_hue_warmth,
        wb,
    })
}

````

Edit 7, `old_string`:

````rust
        y.mean_saturation = 0.0;
        x.mean_hue_warmth = 0.0;
        y.mean_hue_warmth = 0.0;
        assert_eq!(x, y);
    }

````

`new_string`:

````rust
        y.mean_saturation = 0.0;
        x.mean_hue_warmth = 0.0;
        y.mean_hue_warmth = 0.0;
        // ước lượng cân bằng trắng cũng lấy mẫu mỗi 4 pixel nên không bất biến khi lật hoặc xoay
        x.wb = y.wb;
        assert_eq!(x, y);
    }

````

- [ ] **Bước 3: Tạo `crates/edp-analyze/tests/wb_estimate.rs`:**

**Tạo `crates/edp-analyze/tests/wb_estimate.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! GĐ2c: `estimate_wb` trên ảnh tổng hợp có lệch màu ĐÃ BIẾT (spec mục 3.8 điểm 1). Lệch được tạo bằng nghịch đảo của `wb_matrix` của engine (tham chiếu độc lập với mã ước lượng).
use edp_analyze::{analyze, estimate_wb, AnalyzeError, NormalizeParams, WbReason};
use edp_core::ImageBuf;
use edp_engine::reference::color::{mat_inv, mat_vec};
use edp_engine::reference::wb::wb_matrix;

const SIZE: u32 = 256;

/// Nửa trái là dải xám (0,1 đến 0,5), nửa phải là các mảng màu bão hòa; mọi pixel đi qua nghịch đảo của `wb_matrix(kelvin, tint)` (ám màu).
/// `kelvin = 6500` và `tint = 0` là ảnh không ám.
fn cast_image(kelvin: f64, tint: f64, with_gray: bool) -> ImageBuf {
    cast_image_gray(kelvin, tint, with_gray, (0.1, 0.5))
}

/// Như `cast_image` nhưng dải xám là `gray.0` đến `gray.1` (xám tối ít màu hơn khi bị ám: chroma Oklab tăng theo độ sáng).
fn cast_image_gray(kelvin: f64, tint: f64, with_gray: bool, gray: (f64, f64)) -> ImageBuf {
    let cast = mat_inv(&wb_matrix(kelvin, tint));
    let colors = [[0.6, 0.1, 0.05], [0.05, 0.5, 0.1], [0.1, 0.1, 0.6]];
    let mut data = Vec::new();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let rgb = if x < SIZE / 2 && with_gray {
                let v = gray.0 + (gray.1 - gray.0) * (y as f64 / SIZE as f64);
                [v, v, v]
            } else {
                colors[((x / 16 + y / 16) % 3) as usize]
            };
            let c = mat_vec(&cast, &rgb);
            data.extend_from_slice(&[c[0] as f32, c[1] as f32, c[2] as f32]);
        }
    }
    ImageBuf::new(SIZE, SIZE, data).unwrap()
}

fn flat(v: f32) -> ImageBuf {
    ImageBuf::new(SIZE, SIZE, vec![v; (SIZE * SIZE * 3) as usize]).unwrap()
}

#[test]
fn an_uncast_image_is_inside_the_dead_zone() {
    let e = estimate_wb(&cast_image(6500.0, 0.0, true), 0.0).unwrap();
    assert_eq!((e.applied, e.clamped, e.reason), (false, false, WbReason::WithinDeadZone));
    assert_eq!((e.kelvin, e.tint), (6500.0, 0.0));
    assert!(e.cast_mired.abs() < 1e-6 && e.raw_tint.abs() < 1e-6, "{e:?}");
    assert!(e.neutral_count >= 500 && e.neutral_fraction > 0.4 && e.neutral_fraction < 0.6, "{e:?}");
}

#[test]
fn a_known_cast_within_the_cap_is_recovered() {
    // lệch nhẹ (khoảng 13 đến 19 mired): xám bị ám vẫn có chroma Oklab dưới 0,02 nên được chọn làm điểm trung tính
    for (kelvin, tint) in [(5900.0, 5.0), (6000.0, -8.0), (7200.0, 0.0), (7000.0, 12.0)] {
        let e = estimate_wb(&cast_image(kelvin, tint, true), 0.0).unwrap();
        assert!(e.applied && !e.clamped && e.reason == WbReason::Applied, "({kelvin}, {tint}): {e:?}");
        assert!((1e6 / e.kelvin - 1e6 / kelvin).abs() < 1e-3 && (e.tint - tint).abs() < 1e-3, "({kelvin}, {tint}) ước lượng ({}, {})", e.kelvin, e.tint);
        assert!((e.raw_kelvin - e.kelvin).abs() < 1e-6 && (e.raw_tint - e.tint).abs() < 1e-9);
    }
}

#[test]
fn warm_and_cool_casts_have_opposite_signs() {
    let warm = estimate_wb(&cast_image(5800.0, 0.0, true), 0.0).unwrap();
    let cool = estimate_wb(&cast_image(7400.0, 0.0, true), 0.0).unwrap();
    assert!(warm.cast_mired > 10.0 && warm.kelvin < 6500.0, "{warm:?}");
    assert!(cool.cast_mired < -10.0 && cool.kelvin > 6500.0, "{cool:?}");
}

#[test]
fn a_cast_beyond_the_cap_is_clamped() {
    // lệch tint +50 (trần là 40): xám tối (0,06 đến 0,09) để chroma sau khi bị ám vẫn dưới 0,02 và đủ điểm trung tính
    let e = estimate_wb(&cast_image_gray(6500.0, 50.0, true, (0.06, 0.09)), 0.0).unwrap();
    assert!(e.applied && e.clamped && e.reason == WbReason::Applied, "{e:?}");
    // tint bị kẹp ở +40; nghiệm chưa kẹp (+50) vẫn được ghi; kelvin không đổi
    assert!((e.tint - 40.0).abs() < 1e-9, "{e:?}");
    assert!((e.raw_tint - 50.0).abs() < 1e-3 && e.cast_mired.abs() < 1e-3, "{e:?}");
    assert!((e.kelvin - 6500.0).abs() < 1e-2, "{e:?}");
}

#[test]
fn a_strong_cast_makes_the_grays_too_colorful_to_be_neutral_points() {
    // giới hạn đã biết: ám nặng làm chroma Oklab của xám vượt 0,02 nên không còn đủ điểm trung tính; giữ as_shot
    let e = estimate_wb(&cast_image(4300.0, 60.0, true), 0.0).unwrap();
    assert_eq!((e.applied, e.reason), (false, WbReason::TooFewNeutrals), "{e:?}");
}

#[test]
fn a_small_cast_stays_as_shot() {
    let e = estimate_wb(&cast_image(6300.0, 2.0, true), 0.0).unwrap();
    assert_eq!((e.applied, e.reason), (false, WbReason::WithinDeadZone));
    assert_eq!((e.kelvin, e.tint), (6500.0, 0.0));
    assert!(e.cast_mired > 0.0 && e.cast_mired < 10.0, "{e:?}");
}

#[test]
fn an_image_of_saturated_colors_has_too_few_neutrals() {
    let e = estimate_wb(&cast_image(5000.0, 0.0, false), 0.0).unwrap();
    assert_eq!((e.applied, e.reason, e.neutral_count), (false, WbReason::TooFewNeutrals, 0));
    assert_eq!((e.kelvin, e.tint, e.raw_kelvin, e.raw_tint, e.cast_mired), (6500.0, 0.0, 6500.0, 0.0, 0.0));
}

#[test]
fn clipped_and_dark_pixels_are_not_neutral_points() {
    // 0,95 là vùng cháy (trên 0,9); 0,01 là quá tối (luma dưới 0,05)
    assert_eq!(estimate_wb(&flat(0.95), 0.0).unwrap().reason, WbReason::TooFewNeutrals);
    assert_eq!(estimate_wb(&flat(0.01), 0.0).unwrap().reason, WbReason::TooFewNeutrals);
    // EV đưa giá trị vào hoặc ra khỏi khoảng được chọn
    assert_eq!(estimate_wb(&flat(0.3), 0.0).unwrap().reason, WbReason::WithinDeadZone);
    assert_eq!(estimate_wb(&flat(0.3), 2.0).unwrap().reason, WbReason::TooFewNeutrals);
    assert_eq!(estimate_wb(&flat(0.01), 3.0).unwrap().reason, WbReason::WithinDeadZone);
}

#[test]
fn too_few_samples_is_not_enough_even_if_all_are_neutral() {
    // 32 x 32 pixel cho 64 mẫu, ít hơn 500
    let img = ImageBuf::new(32, 32, vec![0.3; 32 * 32 * 3]).unwrap();
    let e = estimate_wb(&img, 0.0).unwrap();
    assert_eq!((e.reason, e.neutral_count, e.neutral_fraction), (WbReason::TooFewNeutrals, 64, 1.0));
}

#[test]
fn analyze_carries_the_estimate_at_its_own_exposure() {
    let img = cast_image(5300.0, 10.0, true);
    let a = analyze(&img, &NormalizeParams::default()).unwrap();
    assert_eq!(a.wb, estimate_wb(&img, a.exposure_ev).unwrap());
}

#[test]
fn bad_input_is_reported() {
    assert_eq!(estimate_wb(&ImageBuf::new(0, 0, vec![]).unwrap(), 0.0), Err(AnalyzeError::EmptyImage));
    let mut data = vec![0.3f32; 12 * 12 * 3];
    data[7] = f32::NAN;
    assert_eq!(estimate_wb(&ImageBuf::new(12, 12, data).unwrap(), 0.0), Err(AnalyzeError::NonFinite));
}
````

- [ ] **Bước 4: Test.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"`; `cargo test -p edp-analyze --lib -j 2 -- --test-threads=1`. Kỳ vọng `test result: ok. 21 passed; 0 failed` (18 cũ cộng 3 mới ở `wb::tests`: `wb_matrix_matches_the_engine_reference`, `solver_inverts_wb_matrix_for_a_known_cast`, `solver_rejects_invalid_input_and_unreachable_casts`), không `warning`. Rồi `cargo test -p edp-analyze --release --test wb_estimate -j 2 -- --test-threads=1`. Kỳ vọng `ok. 11 passed; 0 failed`.

- [ ] **Bước 5: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường. Controller sẽ so từng byte với bản đã kiểm chứng.


---

### Task 2: so `estimate_wb` với numpy độc lập

**Giao diện:** Consumes: Task 1. Produces: `tools/analyze/wb_reference.py <thư mục>` (ghi `wb_reference.json`); test `estimate_wb_matches_the_numpy_reference_on_real_samples` (cần `EDP_EXPOSURE_F32`).

- [ ] **Bước 1: Tạo `tools/analyze/wb_reference.py`:**

**Tạo `tools/analyze/wb_reference.py`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````python
"""Tham chiếu độc lập (numpy và Python thuần) cho `estimate_wb` của `edp-analyze` (spec GĐ2c mục 3.8 điểm 2).
Dùng: py -3 -X utf8 tools/analyze/wb_reference.py <thư mục có nef/arw/cr2/cr3/r6/white .f32 và .json>
Với mỗi ảnh và mỗi EV trong EVS: nhân 2^EV bằng float32 như Rust, lấy mẫu mỗi 4 pixel theo cả hai chiều, chọn điểm gần trung tính (không cháy, không quá tối,
chroma Oklab nhỏ), lấy màu trung bình, rồi giải (kelvin, tint) đưa màu đó về trung tính bằng CÙNG thuật toán như Rust (Newton, Jacobi sai phân trung tâm, điểm đầu
6500 K và tint 0, tối đa 60 lần lặp, bước tối đa 50). Hàm Planckian (Kim và cộng sự), ma trận Bradford và ma trận Rec.2020 được viết lại ở đây từ nguồn công bố
(primaries và điểm trắng suy ra ma trận; KHÔNG chép từ mã Rust). Ghi `wb_reference.json` vào cùng thư mục cho test `crates/edp-analyze/tests/wb_reference.rs`.
Chỉ in số, không ghi ảnh."""
import json
import math
import sys
from pathlib import Path

import numpy as np

NAMES = ["nef", "arw", "cr2", "cr3", "r6", "white"]
EVS = [-1.0, 0.0, 1.5]

# Ngưỡng của spec GĐ2c mục 3.1 và 3.2
MAX_VALUE = np.float32(0.9)
MIN_LUMA = np.float32(0.05)
MAX_CHROMA = 0.02
MIN_COUNT = 500
MIN_FRACTION = 0.02
DEAD_MIRED, DEAD_TINT = 10.0, 5.0
CAP_MIRED, CAP_TINT = 60.0, 40.0
LUMA = [np.float32(0.2627), np.float32(0.6780), np.float32(0.0593)]

# Rec.2020 (ITU-R BT.2020) primaries và điểm trắng D65; Oklab M1, M2 (Ottosson)
PRIM = [[0.708, 0.292], [0.170, 0.797], [0.131, 0.046]]
D65 = [0.3127, 0.3290]
M1 = np.array([[0.8189330101, 0.3618667424, -0.1288597137], [0.0329845436, 0.9293118715, 0.0361456387], [0.0482003018, 0.2643662691, 0.6338517070]])
M2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099], [0.0259040371, 0.7827717662, -0.8086757660]])
BRADFORD = np.array([[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]])
KMIN, KMAX = 1667.0, 25000.0
REF_K = 6500.0
DUV150 = 0.015


def xyz_of(xy):
    return np.array([xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]])


def rgb_to_xyz():
    cols = np.stack([xyz_of(p) for p in PRIM], axis=1)
    s = np.linalg.solve(cols, xyz_of(D65))
    return cols * s


RGB_TO_XYZ = rgb_to_xyz()
M_RGB_TO_LMS = M1 @ RGB_TO_XYZ


def kim_xy(t):
    t = min(max(t, KMIN), KMAX)
    if t <= 4000.0:
        x = -0.2661239e9 / t**3 - 0.2343580e6 / t**2 + 0.8776956e3 / t + 0.179910
    else:
        x = -3.0258469e9 / t**3 + 2.1070379e6 / t**2 + 0.2226347e3 / t + 0.240390
    if t <= 2222.0:
        y = -1.1063814 * x**3 - 1.34811020 * x**2 + 2.18555832 * x - 0.20219683
    elif t <= 4000.0:
        y = -0.9549476 * x**3 - 1.37418593 * x**2 + 2.09137015 * x - 0.16748867
    else:
        y = 3.0817580 * x**3 - 5.87338670 * x**2 + 3.75112997 * x - 0.37001483
    return x, y


def xy_to_uv(xy):
    d = -2.0 * xy[0] + 12.0 * xy[1] + 3.0
    return 4.0 * xy[0] / d, 6.0 * xy[1] / d


def uv_to_xy(uv):
    d = 2.0 * uv[0] - 8.0 * uv[1] + 4.0
    return 3.0 * uv[0] / d, 2.0 * uv[1] / d


def locus_normal(t):
    a = xy_to_uv(kim_xy(max(t - 10.0, KMIN)))
    b = xy_to_uv(kim_xy(min(t + 10.0, KMAX)))
    tu, tv = b[0] - a[0], b[1] - a[1]
    n = math.hypot(tu, tv)
    nu, nv = -tv / n, tu / n
    if nv < 0.0:
        nu, nv = -nu, -nv
    return nu, nv


def white_xy(kelvin, tint):
    t = min(max(kelvin, KMIN), KMAX)
    u, v = xy_to_uv(kim_xy(t))
    nu, nv = locus_normal(t)
    duv = tint / 150.0 * DUV150
    return uv_to_xy((u + duv * nu, v + duv * nv))


def wb_matrix(kelvin, tint):
    src = xyz_of(white_xy(kelvin, tint))
    dst = xyz_of(white_xy(REF_K, 0.0))
    rs, rd = BRADFORD @ src, BRADFORD @ dst
    adapt = np.linalg.inv(BRADFORD) @ np.diag(rd / rs) @ BRADFORD
    return np.linalg.inv(RGB_TO_XYZ) @ adapt @ RGB_TO_XYZ


def residual(x, m):
    v = wb_matrix(1e6 / x[0], x[1]) @ m
    return np.array([v[0] / v[1] - 1.0, v[2] / v[1] - 1.0])


def solve_neutral(m):
    """Cùng thuật toán như `solve_neutral` của Rust. Trả (kelvin, tint) hoặc None."""
    if not (m[1] > 0.0):
        return None
    mired_min, mired_max = 1e6 / KMAX, 1e6 / KMIN
    x = np.array([1e6 / REF_K, 0.0])
    for _ in range(60):
        r = residual(x, m)
        if not np.all(np.isfinite(r)):
            return None
        if abs(r[0]) < 1e-12 and abs(r[1]) < 1e-12:
            ok = mired_min <= x[0] <= mired_max and abs(x[1]) <= 150.0
            return (1e6 / x[0], x[1]) if ok else None
        j = np.zeros((2, 2))
        for c in range(2):
            xp, xm = x.copy(), x.copy()
            xp[c] += 0.5
            xm[c] -= 0.5
            j[:, c] = (residual(xp, m) - residual(xm, m)) / 1.0
        det = j[0, 0] * j[1, 1] - j[0, 1] * j[1, 0]
        if not abs(det) > 1e-30:
            return None
        dx = np.array([-(j[1, 1] * r[0] - j[0, 1] * r[1]) / det, -(-j[1, 0] * r[0] + j[0, 0] * r[1]) / det])
        x = x + np.clip(dx, -50.0, 50.0)
        if not x[0] > 1.0:
            return None
    return None


def estimate(img, ev):
    g = np.float32(2.0**ev)
    s = img[::4, ::4, :].reshape(-1, 3)  # float32, mẫu (hàng y % 4 == 0, cột x % 4 == 0)
    sampled = s.shape[0]
    m = np.maximum(s.max(axis=1), np.float32(0.0))
    y = np.maximum(LUMA[0] * s[:, 0] + LUMA[1] * s[:, 1] + LUMA[2] * s[:, 2], np.float32(0.0))
    c = np.clip((s * g).astype(np.float64), 0.0, 1.0)
    lab = np.cbrt(c @ M_RGB_TO_LMS.T) @ M2.T
    chroma = np.hypot(lab[:, 1], lab[:, 2])
    pick = (m * g <= MAX_VALUE) & (y * g >= MIN_LUMA) & (chroma <= MAX_CHROMA)
    count = int(pick.sum())
    out = {"sampled": sampled, "count": count, "fraction": count / sampled, "reason": "TooFewNeutrals", "applied": False, "clamped": False,
           "kelvin": 6500.0, "tint": 0.0, "raw_kelvin": 6500.0, "raw_tint": 0.0, "cast_mired": 0.0}
    if count < MIN_COUNT or count / sampled < MIN_FRACTION:
        return out
    mean = c[pick].sum(axis=0) / count
    sol = solve_neutral(mean)
    if sol is None:
        out["reason"] = "SolveFailed"
        return out
    raw_k, raw_t = sol
    cast = 1e6 / raw_k - 1e6 / REF_K
    out.update({"raw_kelvin": raw_k, "raw_tint": raw_t, "cast_mired": cast})
    if abs(cast) < DEAD_MIRED and abs(raw_t) < DEAD_TINT:
        out["reason"] = "WithinDeadZone"
        return out
    cc, tc = min(max(cast, -CAP_MIRED), CAP_MIRED), min(max(raw_t, -CAP_TINT), CAP_TINT)
    out.update({"reason": "Applied", "applied": True, "clamped": bool(cc != cast or tc != raw_t), "kelvin": 1e6 / (1e6 / REF_K + cc), "tint": tc})
    return out


def main(d):
    d = Path(d)
    out = {}
    print("ảnh | EV | điểm trung tính | tỷ lệ | lý do | kelvin | tint | cast_mired")
    for name in NAMES:
        meta = json.loads((d / f"{name}.json").read_text(encoding="utf-8"))
        img = np.fromfile(d / f"{name}.f32", dtype="<f4").reshape(meta["height"], meta["width"], 3)
        out[name] = {}
        for ev in EVS:
            r = estimate(img, ev)
            out[name][f"ev_{ev}"] = r
            print(f"{name} | {ev:+.1f} | {r['count']} | {r['fraction']:.4f} | {r['reason']} | {r['raw_kelvin']:.2f} | {r['raw_tint']:.3f} | {r['cast_mired']:+.3f}")
    (d / "wb_reference.json").write_text(json.dumps(out, indent=1), encoding="utf-8")
    print("đã ghi", d / "wb_reference.json")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1]))
````

- [ ] **Bước 2: Tạo `crates/edp-analyze/tests/wb_reference.rs`:**

**Tạo `crates/edp-analyze/tests/wb_reference.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! GĐ2c: so `estimate_wb` với tham chiếu numpy độc lập trên ảnh thật (spec mục 3.8 điểm 2).
//! Đọc `nef/arw/cr2/cr3/r6/white .f32` cùng `.json` và `wb_reference.json` (do `tools/analyze/wb_reference.py` sinh) trong thư mục ở biến môi trường
//! `EDP_EXPOSURE_F32`. Thiếu biến hoặc thiếu tệp thì test HỎNG (không bỏ qua im lặng). Chỉ đọc và so số, không ghi ảnh.
use edp_analyze::{estimate_wb, WbReason};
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

fn reason_name(r: WbReason) -> &'static str {
    match r {
        WbReason::Applied => "Applied",
        WbReason::TooFewNeutrals => "TooFewNeutrals",
        WbReason::WithinDeadZone => "WithinDeadZone",
        WbReason::SolveFailed => "SolveFailed",
    }
}

#[test]
fn estimate_wb_matches_the_numpy_reference_on_real_samples() {
    let dir = PathBuf::from(std::env::var("EDP_EXPOSURE_F32").expect("đặt EDP_EXPOSURE_F32 = thư mục có nef.f32 ... white.f32 và wb_reference.json (tools/analyze/wb_reference.py)"));
    let reference: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("wb_reference.json")).expect("thiếu wb_reference.json: chạy tools/analyze/wb_reference.py")).unwrap();
    let mut worst = (0f64, 0f64, 0f64, 0f64);
    for name in NAMES {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        for ev in EVS {
            let e = estimate_wb(&img, ev).unwrap();
            let r = &reference[name][format!("ev_{ev:?}")];
            let f = |k: &str| r[k].as_f64().unwrap();
            println!("{name} / ev {ev:+.1}: {} điểm ({:.4}), {}, kelvin {:.3} ({:.3}), tint {:.4} ({:.4}), cast {:+.4} ({:+.4})", e.neutral_count, e.neutral_fraction, reason_name(e.reason), e.raw_kelvin, f("raw_kelvin"), e.raw_tint, f("raw_tint"), e.cast_mired, f("cast_mired"));
            assert_eq!(e.neutral_count, r["count"].as_u64().unwrap(), "{name}/{ev}: số điểm trung tính");
            assert_eq!(reason_name(e.reason), r["reason"].as_str().unwrap(), "{name}/{ev}: lý do");
            assert_eq!((e.applied, e.clamped), (r["applied"].as_bool().unwrap(), r["clamped"].as_bool().unwrap()), "{name}/{ev}: applied, clamped");
            let (d_frac, d_raw_k, d_tint, d_cast) = (
                (e.neutral_fraction - f("fraction")).abs(),
                // kelvin so theo mired (kelvin lớn thì sai số tuyệt đối lớn hơn nhưng mired ổn định)
                (1e6 / e.raw_kelvin - 1e6 / f("raw_kelvin")).abs(),
                (e.raw_tint - f("raw_tint")).abs().max((e.tint - f("tint")).abs()),
                (e.cast_mired - f("cast_mired")).abs().max((1e6 / e.kelvin - 1e6 / f("kelvin")).abs()),
            );
            worst = (worst.0.max(d_frac), worst.1.max(d_raw_k), worst.2.max(d_tint), worst.3.max(d_cast));
            assert!(d_frac <= 1e-12, "{name}/{ev}: tỷ lệ điểm {} khác {}", e.neutral_fraction, f("fraction"));
            assert!(d_raw_k <= 1e-6, "{name}/{ev}: mired {} khác {}", 1e6 / e.raw_kelvin, 1e6 / f("raw_kelvin"));
            assert!(d_tint <= 1e-6, "{name}/{ev}: tint {} khác {}", e.raw_tint, f("raw_tint"));
            assert!(d_cast <= 1e-6, "{name}/{ev}: cast_mired {} khác {}", e.cast_mired, f("cast_mired"));
        }
    }
    println!("chênh tối đa so với numpy: tỷ lệ điểm {:.3e}, mired {:.3e}, tint {:.3e}, cast_mired {:.3e}", worst.0, worst.1, worst.2, worst.3);
}
````

- [ ] **Bước 3: Tham chiếu numpy.** `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\analyze\wb_reference.py target\review\e1`. Kỳ vọng 18 dòng số (6 ảnh × 3 EV) rồi `đã ghi ...\wb_reference.json`. Số tham chiếu của controller (`ảnh | EV | điểm trung tính | tỷ lệ | lý do | kelvin | tint | cast_mired`): `nef | +1.5 | 31535 | 0.0242 | Applied | 6293.89 | -42.691 | +5.038`; `arw | +0.0 | 372130 | 0.1807 | Applied | 6518.11 | 9.762 | -0.427`; `cr2 | +0.0 | 891761 | 0.6747 | Applied | 7103.09 | 4.330 | -13.062`; `cr3 | +0.0 | 983469 | 0.6010 | WithinDeadZone | 6776.02 | 4.571 | -6.267`; `white | +1.5 | 435 | 0.0006 | TooFewNeutrals | 6500.00 | 0.000 | +0.000`.

- [ ] **Bước 4: So Rust với numpy.** `$env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test --release -p edp-analyze --test wb_reference -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng `ok. 1 passed; 0 failed`; dòng cuối `chênh tối đa so với numpy: tỷ lệ điểm ..., mired ..., tint ..., cast_mired ...` (số của controller: 1.110e-16, 2.728e-12, 1.342e-12, 2.728e-12; ghi **số thật**, đều phải ≤ 1e-6 theo dung sai của test).

- [ ] **Bước 5: Hồi quy.** `cargo test -p edp-analyze --test real_samples --test metrics_reference --release -j 2 -- --test-threads=1` (cần `EDP_EXPOSURE_F32` như trên). Kỳ vọng mỗi test `ok. 1 passed`.

- [ ] **Bước 6: Báo cáo** (như Task 1 Bước 5), kèm toàn bộ đầu ra Bước 3 và 4.


---

### Task 3: engine coi `auto` như `manual`

**Giao diện:** Consumes: không. Produces: `reference::prepare` dùng kelvin và tint của Recipe khi `base.wb.mode` là `manual` **hoặc** `auto` (và khác 6500 K, tint 0); không đổi shader.

- [ ] **Bước 1: Sửa `crates/edp-engine/src/reference/mod.rs`:**

**Sửa `crates/edp-engine/src/reference/mod.rs`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
        (None, _) => None,
    };
    let w = &recipe.base.wb;
    let wb = if w.mode == WbMode::Manual && (w.kelvin != WB_REFERENCE_KELVIN || w.tint != 0.0) {
        Some(wb::wb_matrix(w.kelvin, w.tint))
    } else {
        None
````

`new_string`:

````rust
        (None, _) => None,
    };
    let w = &recipe.base.wb;
    // `auto` (giá trị do `edp-analyze::estimate_wb` ước lượng và `edp-theme` ghi vào Recipe, spec GĐ2c mục 3.4) hoạt động như `manual` theo kelvin và tint đã lưu.
    let wb = if matches!(w.mode, WbMode::Manual | WbMode::Auto) && (w.kelvin != WB_REFERENCE_KELVIN || w.tint != 0.0) {
        Some(wb::wb_matrix(w.kelvin, w.tint))
    } else {
        None
````

Edit 2, `old_string`:

````rust
        let e = srgb_encode(0.18) as f32;
        for c in 0..3 {
            assert!((o.data[c] - e).abs() < 1e-6, "{:?}", o.data);
        }
    }

````

`new_string`:

````rust
        let e = srgb_encode(0.18) as f32;
        for c in 0..3 {
            assert!((o.data[c] - e).abs() < 1e-6, "{:?}", o.data);
        }
    }

    #[test]
    fn auto_white_balance_behaves_like_manual_with_the_stored_kelvin_and_tint() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.9, 0.3]).unwrap();
        let manual = render(&r(r#"{"base":{"wb":{"mode":"manual","kelvin":5200,"tint":12}}}"#), None, &img).unwrap();
        let auto = render(&r(r#"{"base":{"wb":{"mode":"auto","kelvin":5200,"tint":12}}}"#), None, &img).unwrap();
        let plain = render(&r("{}"), None, &img).unwrap();
        assert_eq!(auto.data, manual.data);
        assert_ne!(auto.data, plain.data);
        // `auto` ở kelvin 6500 và tint 0 (không áp ước lượng) và `as_shot` đều không đổi ảnh
        for j in [r#"{"base":{"wb":{"mode":"auto"}}}"#, r#"{"base":{"wb":{"mode":"as_shot","kelvin":5200,"tint":12}}}"#] {
            assert_eq!(render(&r(j), None, &img).unwrap().data, plain.data, "{j}");
        }
    }

````

- [ ] **Bước 2: Sửa `crates/edp-engine/tests/b1_parity.rs`:**

**Sửa `crates/edp-engine/tests/b1_parity.rs`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
    assert!(at(&o, 110) > at(&neutral, 110), "contrast dương làm sáng vùng trên điểm trụ");
}

````

`new_string`:

````rust
    assert!(at(&o, 110) > at(&neutral, 110), "contrast dương làm sáng vùng trên điểm trụ");
}

#[test]
fn b1_auto_white_balance_is_bit_identical_to_manual_and_matches_the_cpu_reference() {
    // GĐ2c: `auto` với kelvin và tint đã lưu hoạt động như `manual` (spec mục 3.4)
    let manual = edp_core::Recipe::from_json(r#"{"base":{"wb":{"mode":"manual","kelvin":5200,"tint":12}}}"#).unwrap();
    let auto = edp_core::Recipe::from_json(r#"{"base":{"wb":{"mode":"auto","kelvin":5200,"tint":12}}}"#).unwrap();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (iname, img) in golden_images() {
            let gm = pollster::block_on(r.render(&manual, None, &img)).unwrap();
            let ga = pollster::block_on(r.render(&auto, None, &img)).unwrap();
            assert_eq!(ga.data, gm.data, "{bname} / {iname}: auto phải giống manual từng bit");
            let cpu = reference::render(&auto, None, &img.quantize_f16()).unwrap();
            let d = diff(&ga, &cpu);
            assert!(within_tolerance(&d), "{bname} / {iname}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
        }
    }
}

````

- [ ] **Bước 3: Test.** `cargo test -p edp-engine --lib auto_white -j 2 -- --test-threads=1` (kỳ vọng `1 passed`; lần build đầu mất vài phút); `cargo test -p edp-engine --test b1_parity b1_auto -j 2 -- --test-threads=1` (kỳ vọng `1 passed`, chạy trên 3 backend: `nvidia_vulkan`, `nvidia_dx12`, `warp`; không có adapter thì test HỎNG, báo controller); rồi hồi quy `cargo test -p edp-engine --test b1_parity -j 2 -- --test-threads=1` (kỳ vọng `ok. 5 passed; 0 failed`).

- [ ] **Bước 4: Báo cáo** (như Task 1 Bước 5).


---

### Task 4: `edp-theme` ghi cân bằng trắng tự động vào Recipe

**Giao diện:** Consumes: Task 1 (`Analysis.wb`, `WbEstimate`, `WbReason`). Produces: `apply_theme` với `normalize.wb == Auto`: nếu `analysis.wb.applied` thì `recipe.base.wb = Wb { mode: Auto, kelvin, tint }` và ghi chú nêu kelvin, tint, lệch mired, `đã kẹp ở mức trần` nếu `clamped`; ngược lại `as_shot` và ghi chú `normalize.wb = auto: giữ as_shot (<lý do tiếng Việt>)`. `normalize.wb == AsShot`: không đổi hành vi, không ghi chú.

- [ ] **Bước 1: Sửa `crates/edp-theme/src/apply.rs`:**

**Sửa `crates/edp-theme/src/apply.rs`** bằng 3 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
//! Áp Theme: chuẩn hóa phơi sáng, chạy quy tắc, kẹp giá trị, ghi `theme` vào Recipe (spec mục 3.3 và 3.5).
use crate::model::{Action, Cmp, Cond, Metric, Op, Theme, WbSetting};
use edp_analyze::{analyze, Analysis, AnalyzeError, NormalizeParams};
use edp_core::{ClampedField, ImageBuf, Recipe, ThemeRef};
use serde_json::Value;

````

`new_string`:

````rust
//! Áp Theme: chuẩn hóa phơi sáng, chạy quy tắc, kẹp giá trị, ghi `theme` vào Recipe (spec mục 3.3 và 3.5).
use crate::model::{Action, Cmp, Cond, Metric, Op, Theme, WbSetting};
use edp_analyze::{analyze, Analysis, AnalyzeError, NormalizeParams, WbEstimate, WbReason};
use edp_core::recipe::{Wb, WbMode};
use edp_core::{ClampedField, ImageBuf, Recipe, ThemeRef};
use serde_json::Value;

````

Edit 2, `old_string`:

````rust
    cur.is_number().then_some(cur)
}

/// Áp một hành động; trả lý do nếu bỏ qua.
fn act(recipe: &mut Value, action: &Action) -> Result<(), String> {
    let path = action.path();
````

`new_string`:

````rust
    cur.is_number().then_some(cur)
}

/// Lý do không áp cân bằng trắng tự động (tiếng Việt, cho ghi chú của kết quả).
fn wb_reason_text(w: &WbEstimate) -> String {
    match w.reason {
        WbReason::TooFewNeutrals => format!("ít điểm gần trung tính: {} điểm, {:.1}% số mẫu", w.neutral_count, w.neutral_fraction * 100.0),
        WbReason::WithinDeadZone => format!("độ lệch nhỏ, trong vùng chết: {:+.1} mired, tint {:+.1}", w.cast_mired, w.raw_tint),
        WbReason::SolveFailed => "bộ giải không hội tụ hoặc nghiệm ngoài dải của mô hình".to_string(),
        WbReason::Applied => "đã áp".to_string(),
    }
}

/// Áp một hành động; trả lý do nếu bỏ qua.
fn act(recipe: &mut Value, action: &Action) -> Result<(), String> {
    let path = action.path();
````

Edit 3, `old_string`:

````rust
    recipe.base.exposure = analysis.exposure_ev + theme.normalize.exposure_offset;
    let mut notes = Vec::new();
    if theme.normalize.wb == WbSetting::Auto {
        notes.push("normalize.wb = auto: chưa có ước lượng cân bằng trắng tự động, dùng as_shot".to_string());
    }
    let mut value = serde_json::to_value(&recipe).map_err(|e| ThemeError::Internal(e.to_string()))?;
    let mut outcomes = Vec::with_capacity(theme.rules.len());
````

`new_string`:

````rust
    recipe.base.exposure = analysis.exposure_ev + theme.normalize.exposure_offset;
    let mut notes = Vec::new();
    if theme.normalize.wb == WbSetting::Auto {
        let w = &analysis.wb;
        if w.applied {
            recipe.base.wb = Wb { mode: WbMode::Auto, kelvin: w.kelvin, tint: w.tint };
            notes.push(format!(
                "normalize.wb = auto: áp cân bằng trắng tự động, kelvin {:.0}, tint {:.1} (lệch ước lượng {:+.1} mired{})",
                w.kelvin,
                w.tint,
                w.cast_mired,
                if w.clamped { ", đã kẹp ở mức trần" } else { "" }
            ));
        } else {
            notes.push(format!("normalize.wb = auto: giữ as_shot ({})", wb_reason_text(w)));
        }
    }
    let mut value = serde_json::to_value(&recipe).map_err(|e| ThemeError::Internal(e.to_string()))?;
    let mut outcomes = Vec::with_capacity(theme.rules.len());
````

- [ ] **Bước 2: Sửa `crates/edp-theme/src/tests.rs`:**

**Sửa `crates/edp-theme/src/tests.rs`** bằng 3 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
use super::*;
use edp_analyze::{Analysis, EvLimit};
use edp_core::ImageBuf;

fn analysis() -> Analysis {
````

`new_string`:

````rust
use super::*;
use edp_analyze::{Analysis, EvLimit, WbEstimate, WbReason};
use edp_core::ImageBuf;

fn analysis() -> Analysis {
````

Edit 2, `old_string`:

````rust
        clipped_shadows: 0.01,
        mean_saturation: 0.05,
        mean_hue_warmth: 0.7,
    }
}

````

`new_string`:

````rust
        clipped_shadows: 0.01,
        mean_saturation: 0.05,
        mean_hue_warmth: 0.7,
        wb: wb_estimate(WbReason::TooFewNeutrals),
    }
}

/// Ước lượng cân bằng trắng giả: `Applied` đã kẹp ở mức trần (kelvin 4800, tint −12, nghiệm gốc 4500 và −55); các lý do khác không áp.
fn wb_estimate(reason: WbReason) -> WbEstimate {
    let applied = reason == WbReason::Applied;
    WbEstimate {
        applied,
        clamped: applied,
        reason,
        kelvin: if applied { 4800.0 } else { 6500.0 },
        tint: if applied { -12.0 } else { 0.0 },
        raw_kelvin: if applied { 4500.0 } else { 6500.0 },
        raw_tint: if applied { -55.0 } else { 0.0 },
        cast_mired: if applied { 68.4 } else { 0.0 },
        neutral_count: 1234,
        neutral_fraction: 0.0456,
    }
}

````

Edit 3, `old_string`:

````rust
}

#[test]
fn auto_edit_is_deterministic_and_uses_the_theme_mid_gray_target() {
    let img = pattern_image(48, 32);
    let t = theme("[]");
````

`new_string`:

````rust
}

#[test]
fn auto_white_balance_is_written_into_the_recipe_when_the_estimate_applies() {
    use edp_core::recipe::{Wb, WbMode};
    let t = theme_with(r#"{}"#, r#"{"wb":"auto"}"#, "[]");
    let mut a = analysis();
    a.wb = wb_estimate(WbReason::Applied);
    let r = apply_theme(&t, &a).unwrap();
    assert_eq!(r.recipe.base.wb, Wb { mode: WbMode::Auto, kelvin: 4800.0, tint: -12.0 });
    assert_eq!(r.notes.len(), 1);
    assert!(r.notes[0].contains("áp cân bằng trắng tự động") && r.notes[0].contains("4800") && r.notes[0].contains("đã kẹp"), "{}", r.notes[0]);
    assert!(r.clamped.is_empty(), "kelvin 4800 và tint -12 nằm trong khoảng của Recipe");
    // chủ đề đặt as_shot không bao giờ nhận cân bằng trắng tự động, dù ước lượng áp được
    let t2 = theme_with(r#"{}"#, r#"{"wb":"as_shot"}"#, "[]");
    let r2 = apply_theme(&t2, &a).unwrap();
    assert_eq!(r2.recipe.base.wb.mode, WbMode::AsShot);
    assert!(r2.notes.is_empty());
}

#[test]
fn auto_white_balance_keeps_as_shot_and_says_why_when_the_estimate_does_not_apply() {
    use edp_core::recipe::WbMode;
    let t = theme_with(r#"{}"#, r#"{"wb":"auto"}"#, "[]");
    for (reason, text) in [
        (WbReason::TooFewNeutrals, "ít điểm gần trung tính: 1234 điểm, 4.6% số mẫu"),
        (WbReason::WithinDeadZone, "trong vùng chết"),
        (WbReason::SolveFailed, "không hội tụ"),
    ] {
        let mut a = analysis();
        a.wb = wb_estimate(reason);
        let r = apply_theme(&t, &a).unwrap();
        assert_eq!(r.recipe.base.wb.mode, WbMode::AsShot, "{reason:?}");
        assert_eq!((r.recipe.base.wb.kelvin, r.recipe.base.wb.tint), (6500.0, 0.0), "{reason:?}");
        assert_eq!(r.notes.len(), 1);
        assert!(r.notes[0].starts_with("normalize.wb = auto: giữ as_shot") && r.notes[0].contains(text), "{reason:?}: {}", r.notes[0]);
    }
}

#[test]
fn auto_edit_is_deterministic_and_uses_the_theme_mid_gray_target() {
    let img = pattern_image(48, 32);
    let t = theme("[]");
````

- [ ] **Bước 3: Test.** `cargo test -p edp-theme -j 2 -- --test-threads=1`. Kỳ vọng `ok. 15 passed; 0 failed` (13 cũ cộng 2 mới: `auto_white_balance_is_written_into_the_recipe_when_the_estimate_applies`, `auto_white_balance_keeps_as_shot_and_says_why_when_the_estimate_does_not_apply`), không `warning`. Rồi `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2` và `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`).

- [ ] **Bước 4: Báo cáo** (như Task 1 Bước 5).


---

### Task 5: công cụ duyệt `wb_review`, `theme_review` và kiểm độc lập

**Giao diện:** Consumes: Task 1 đến 4. Produces: ví dụ mới `wb_review <thư mục đích> <thư mục .f32> [--names ...] [--theme neutral-muse] [--long-edge N]` (mỗi ảnh: `baseline_as_shot.png`, `baseline_auto.png`, `<chủ đề>_as_shot.png`, `<chủ đề>_auto.png`, hai `.recipe.json`; `contact_<tên>.png` lưới 2 cột × 2 hàng: cột trái `as_shot`, cột phải tự động, hàng trên mốc, hàng dưới chủ đề; `report.json`); `theme_review` có thêm khối `wb` trong `analysis` của `report.json`; `check_recipes.py` đòi `base.wb` khớp `analysis.wb`.

- [ ] **Bước 1: Sửa `crates/edp-engine/examples/theme_review.rs`:**

**Sửa `crates/edp-engine/examples/theme_review.rs`** bằng 1 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````rust
                    "clamped": res.clamped.iter().map(|c| json!({"path": c.path, "before": c.before, "after": c.after})).collect::<Vec<_>>(),
                    "notes": res.notes,
                    "analysis": {"exposure_ev": a.exposure_ev, "limited_by": format!("{:?}", a.limited_by), "mean_luma": a.mean_luma, "luma_p05": a.luma_p05, "luma_p95": a.luma_p95,
                                 "clipped_highlights": a.clipped_highlights, "clipped_shadows": a.clipped_shadows, "mean_saturation": a.mean_saturation, "mean_hue_warmth": a.mean_hue_warmth},
                }),
            );
        }
````

`new_string`:

````rust
                    "clamped": res.clamped.iter().map(|c| json!({"path": c.path, "before": c.before, "after": c.after})).collect::<Vec<_>>(),
                    "notes": res.notes,
                    "analysis": {"exposure_ev": a.exposure_ev, "limited_by": format!("{:?}", a.limited_by), "mean_luma": a.mean_luma, "luma_p05": a.luma_p05, "luma_p95": a.luma_p95,
                                 "clipped_highlights": a.clipped_highlights, "clipped_shadows": a.clipped_shadows, "mean_saturation": a.mean_saturation, "mean_hue_warmth": a.mean_hue_warmth,
                                 "wb": {"applied": a.wb.applied, "clamped": a.wb.clamped, "reason": format!("{:?}", a.wb.reason), "kelvin": a.wb.kelvin, "tint": a.wb.tint, "raw_kelvin": a.wb.raw_kelvin,
                                        "raw_tint": a.wb.raw_tint, "cast_mired": a.wb.cast_mired, "neutral_count": a.wb.neutral_count, "neutral_fraction": a.wb.neutral_fraction}},
                }),
            );
        }
````

- [ ] **Bước 2: Tạo `crates/edp-engine/examples/wb_review.rs`:**

**Tạo `crates/edp-engine/examples/wb_review.rs`** (chép nguyên văn, UTF-8 không BOM, kết thúc dòng LF, công cụ Write):

````rust
//! Công cụ duyệt cân bằng trắng tự động (spec GĐ2c mục 3.7): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → `analyze` (EV chuẩn hóa và `estimate_wb`) →
//! so SÁNH `as_shot` với cân bằng trắng tự động, ở mức mốc (chỉ chuẩn hóa phơi sáng) và với một chủ đề → thu nhỏ trong không gian tuyến tính
//! (`edp_export::resize_linear`) → render GPU (đích sRGB) → PNG 8-bit. Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example wb_review -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> [--names nef,arw,cr2,cr3,r6,white] [--theme neutral-muse] [--long-edge 1280]
//! Với mỗi ảnh `<tên>` ghi vào `<thư mục đích>/<tên>/`: `baseline_as_shot.png`, `baseline_auto.png`, `<chủ đề>_as_shot.png`, `<chủ đề>_auto.png` và hai Recipe `<chủ đề>_as_shot.recipe.json`,
//! `<chủ đề>_auto.recipe.json`; bảng ghép `contact_<tên>.png` (lưới 2 cột × 2 hàng, mỗi ô cạnh dài bằng nửa `--long-edge`; cột trái `as_shot`, cột phải tự động;
//! hàng trên mốc, hàng dưới chủ đề). `<thư mục đích>/report.json`: EV và ước lượng cân bằng trắng từng ảnh. Khi ước lượng không áp (`applied` false) hai cột giống hệt nhau.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_theme::{auto_edit, builtin_themes, WbSetting};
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

/// Ghép bốn ảnh (đã mã hóa sRGB) vào lưới 2 cột × 2 hàng; mỗi ô là hình vuông `cell`, ảnh đặt giữa ô, nền xám đậm.
fn sheet(tiles: &[ImageBuf], cell: u32) -> ImageBuf {
    let (cols, rows) = (2u32, 2u32);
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

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6", "white"].iter().map(|s| s.to_string()).collect();
    let mut theme_id = "neutral-muse".to_string();
    let mut long_edge = 1280u32;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = args.next().expect("thiếu danh sách tên").split(',').map(|s| s.to_string()).collect(),
            "--theme" => theme_id = args.next().expect("thiếu id chủ đề"),
            "--long-edge" => long_edge = args.next().expect("thiếu số").parse().expect("--long-edge phải là số"),
            other => panic!("tham số lạ: {other}"),
        }
    }
    let theme_auto = builtin_themes().expect("đọc 5 chủ đề có sẵn").into_iter().find(|t| t.id == theme_id).unwrap_or_else(|| panic!("không có chủ đề {theme_id}"));
    assert_eq!(theme_auto.normalize.wb, WbSetting::Auto, "chủ đề {theme_id} phải đặt normalize.wb = auto");
    let mut theme_as_shot = theme_auto.clone();
    theme_as_shot.normalize.wb = WbSetting::AsShot;
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let mut report = serde_json::Map::new();
    for name in &names {
        let dst = out.join(name);
        std::fs::create_dir_all(&dst).unwrap();
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let long = img.width.max(img.height);
        let t = Instant::now();
        let analysis = analyze(&img, &NormalizeParams::default()).expect("analyze");
        let (ev, wb) = (analysis.exposure_ev, analysis.wb);
        let big = long_edge.min(long);
        let half = (long_edge / 2).min(long);
        let (big_img, half_img) = (resize_linear(&img, big).expect("resize"), resize_linear(&img, half).expect("resize"));
        let res_auto = auto_edit(&img, &theme_auto).unwrap_or_else(|e| panic!("{name}/{theme_id}: {e}"));
        let res_as_shot = auto_edit(&img, &theme_as_shot).unwrap_or_else(|e| panic!("{name}/{theme_id}: {e}"));
        let (iw, ih) = (img.width, img.height);
        drop(img);
        let base_as_shot = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev}}}}}"#)).unwrap();
        let base_auto = if wb.applied {
            Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev},"wb":{{"mode":"auto","kelvin":{},"tint":{}}}}}}}"#, wb.kelvin, wb.tint)).unwrap()
        } else {
            base_as_shot.clone()
        };
        let variants = [
            ("baseline_as_shot", &base_as_shot),
            ("baseline_auto", &base_auto),
            (&format!("{theme_id}_as_shot") as &str, &res_as_shot.recipe),
            (&format!("{theme_id}_auto") as &str, &res_auto.recipe),
        ];
        let mut tiles = Vec::new();
        for (label, recipe) in variants {
            std::fs::write(dst.join(format!("{label}.png")), png(&render(&mut r, recipe, &big_img, big as f64 / long as f64))).unwrap();
            if label.starts_with(&theme_id) {
                std::fs::write(dst.join(format!("{label}.recipe.json")), serde_json::to_string_pretty(recipe).unwrap()).unwrap();
            }
            tiles.push(render(&mut r, recipe, &half_img, half as f64 / long as f64));
        }
        std::fs::write(out.join(format!("contact_{name}.png")), png(&sheet(&tiles, half))).unwrap();
        println!(
            "{name}: nguồn {iw}x{ih}; EV {ev:+.4}; cân bằng trắng: {:?}, {} điểm trung tính ({:.2}%), nghiệm kelvin {:.0} tint {:+.1} (lệch {:+.1} mired); ghi vào Recipe: kelvin {:.0} tint {:+.1}{}; {:.1} s",
            wb.reason,
            wb.neutral_count,
            wb.neutral_fraction * 100.0,
            wb.raw_kelvin,
            wb.raw_tint,
            wb.cast_mired,
            wb.kelvin,
            wb.tint,
            if wb.clamped { " (đã kẹp)" } else { "" },
            t.elapsed().as_secs_f64()
        );
        report.insert(
            name.clone(),
            json!({
                "width": iw, "height": ih, "exposure_ev": ev, "theme": theme_id,
                "sheet_order": ["baseline_as_shot", "baseline_auto", format!("{theme_id}_as_shot"), format!("{theme_id}_auto")],
                "wb": {"applied": wb.applied, "clamped": wb.clamped, "reason": format!("{:?}", wb.reason), "kelvin": wb.kelvin, "tint": wb.tint, "raw_kelvin": wb.raw_kelvin,
                       "raw_tint": wb.raw_tint, "cast_mired": wb.cast_mired, "neutral_count": wb.neutral_count, "neutral_fraction": wb.neutral_fraction},
                "theme_notes": res_auto.notes,
            }),
        );
    }
    std::fs::write(out.join("report.json"), serde_json::to_string_pretty(&serde_json::Value::Object(report)).unwrap()).unwrap();
    println!("đã ghi {}", out.join("report.json").display());
}
````

- [ ] **Bước 3: Sửa `tools/themes/check_recipes.py`:**

**Sửa `tools/themes/check_recipes.py`** bằng 2 lần Edit (đọc tệp trước; làm lần lượt từ trên xuống; mỗi `old_string` là duy nhất trong tệp tại thời điểm làm):

Edit 1, `old_string`:

````python
Với mỗi `<ảnh>/<chủ đề>.recipe.json`:
  - hợp lệ theo JSON Schema (`jsonschema`, Draft 2020-12; `recipe.schema.json` có additionalProperties false nên trường lạ bị từ chối);
  - có `theme` {id, version} khớp `themes/<id>/theme.json`;
  - `base.exposure` = `exposure_ev` của báo cáo + `normalize.exposure_offset` của chủ đề (kẹp [-5, 5]), `base.wb.mode` là as_shot;
  - mọi giá trị số nằm trong khoảng schema (đã được schema kiểm).
Rồi thống kê từ `report.json`: trường bị kẹp theo chủ đề (cảnh báo nếu quá 20% số ảnh), quy tắc đã áp, không khớp, bị bỏ qua theo chủ đề.
Chỉ in số, không đọc ảnh. Thoát 0 nếu không có kiểm tra hỏng."""
````

`new_string`:

````python
Với mỗi `<ảnh>/<chủ đề>.recipe.json`:
  - hợp lệ theo JSON Schema (`jsonschema`, Draft 2020-12; `recipe.schema.json` có additionalProperties false nên trường lạ bị từ chối);
  - có `theme` {id, version} khớp `themes/<id>/theme.json`;
  - `base.exposure` = `exposure_ev` của báo cáo + `normalize.exposure_offset` của chủ đề (kẹp [-5, 5]);
  - `base.wb` (GĐ2c): nếu chủ đề đặt `normalize.wb` là `auto` và `analysis.wb.applied` của báo cáo là đúng thì `mode` là `auto` với `kelvin` và `tint` bằng `analysis.wb`; ngược lại `mode` là `as_shot`;
  - mọi giá trị số nằm trong khoảng schema (đã được schema kiểm).
Rồi thống kê từ `report.json`: trường bị kẹp theo chủ đề (cảnh báo nếu quá 20% số ảnh), quy tắc đã áp, không khớp, bị bỏ qua theo chủ đề.
Chỉ in số, không đọc ảnh. Thoát 0 nếu không có kiểm tra hỏng."""
````

Edit 2, `old_string`:

````python
            want = max(-5.0, min(5.0, th["analysis"]["exposure_ev"] + offset))
            got = recipe.get("base", {}).get("exposure", 0.0)
            check(f"{image}/{tid}: base.exposure = EV chuẩn hóa + exposure_offset", abs(got - want) < 1e-9, f"{got} so với {want}")
            check(f"{image}/{tid}: base.wb.mode là as_shot", recipe.get("base", {}).get("wb", {}).get("mode", "as_shot") == "as_shot")
            if th["clamped"]:
                clamp_images[tid] += 1
            for r in th["rules"]:
````

`new_string`:

````python
            want = max(-5.0, min(5.0, th["analysis"]["exposure_ev"] + offset))
            got = recipe.get("base", {}).get("exposure", 0.0)
            check(f"{image}/{tid}: base.exposure = EV chuẩn hóa + exposure_offset", abs(got - want) < 1e-9, f"{got} so với {want}")
            wb_est = th["analysis"]["wb"]
            wb_got = recipe.get("base", {}).get("wb", {"mode": "as_shot"})
            if themes[tid].get("normalize", {}).get("wb", "auto") == "auto" and wb_est["applied"]:
                ok = wb_got.get("mode") == "auto" and abs(wb_got.get("kelvin", 0.0) - wb_est["kelvin"]) < 1e-9 and abs(wb_got.get("tint", 0.0) - wb_est["tint"]) < 1e-9
                check(f"{image}/{tid}: base.wb là auto và khớp analysis.wb", ok, f"{wb_got} so với kelvin {wb_est['kelvin']} tint {wb_est['tint']}")
            else:
                check(f"{image}/{tid}: base.wb.mode là as_shot (không áp cân bằng trắng tự động)", wb_got.get("mode", "as_shot") == "as_shot", f"{wb_got}")
            if th["clamped"]:
                clamp_images[tid] += 1
            for r in th["rules"]:
````

- [ ] **Bước 4: Build.** `cargo build --release -p edp-engine --examples -j 2` (kỳ vọng `Finished`, không `warning`).

- [ ] **Bước 5: Chạy `wb_review`.** `cargo run --release -p edp-engine --example wb_review -j 2 -- target\review\g2c\wb target\review\e1`. Kỳ vọng: 6 dòng (`nef`, `arw`, `cr2`, `cr3`, `r6`, `white`) rồi `đã ghi ...\report.json`. Số tham chiếu của controller (lý do; điểm trung tính; nghiệm; ghi vào Recipe): `nef`: Applied; 77994 (5.98%); kelvin 6248 tint -34.0 (lệch +6.2 mired); ghi kelvin 6248 tint -34.0. `arw`: Applied; 392521 (19.06%); kelvin 6372 tint +11.5 (+3.1); ghi 6372, +11.5. `cr2`: Applied; 860728 (65.13%); kelvin 7112 tint +4.3 (-13.2); ghi 7112, +4.3. `cr3`: WithinDeadZone; 995835 (60.85%); kelvin 6762 tint +4.1 (-6.0); ghi 6500, +0.0. `r6`: WithinDeadZone; 505984 (40.12%); kelvin 6642 tint -3.6 (-3.3); ghi 6500, +0.0. `white`: WithinDeadZone; 161018 (21.13%); kelvin 6592 tint -3.8 (-2.2); ghi 6500, +0.0. Ghi **đầu ra thật**.

- [ ] **Bước 6: Chạy `theme_review` (5 chủ đề × 6 ảnh).** `cargo run --release -p edp-engine --example theme_review -j 2 -- target\review\g2c\themes target\review\e1` (mất vài phút). Kỳ vọng: 6 khối, mỗi khối một dòng nguồn và 5 dòng chủ đề với `trường bị kẹp 0`; EV chuẩn hóa và quy tắc đã áp **giống GĐ2b** (nef +2.1671, arw +0.9125, cr2 +0.2687, cr3 +0.3462, r6 -0.8202, white +0.0000), vì cân bằng trắng không đọc bởi quy tắc.

- [ ] **Bước 7: Kiểm độc lập.** `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\themes\check_recipes.py target\review\g2c\themes docs\specs\recipe.schema.json themes`. Kỳ vọng: mọi dòng `PASS`, cuối cùng `kết quả: 0 kiểm tra hỏng`, `30 Recipe được kiểm`; ở `nef`, `arw`, `cr2` mọi Recipe có `base.wb` là `auto` khớp `analysis.wb`, ở `cr3`, `r6`, `white` là `as_shot`; bảng quy tắc giống GĐ2b (dreamy-muse/dont-lift-blacks-on-bright 1/5/0, dreamy-muse/protect-highlights 2/4/0, dreamy-muse/protect-skin 0/0/6, elegant/protect-skin 0/0/6, elegant/recover-crushed-shadows 0/6/0, neutral-muse/already-warm 3/3/0, neutral-muse/protect-skin 0/0/6, studio-pro/low-saturation-no-boost 4/2/0, studio-pro/protect-highlights 2/4/0, warm-film/already-warm 3/3/0, warm-film/protect-skin 0/0/6).

- [ ] **Bước 8: Đếm tệp (không mở ảnh).** `Get-ChildItem target\review\g2c\wb -Recurse -File | Measure-Object` (kỳ vọng 6 ảnh × (4 PNG + 2 recipe) = 36 tệp, cộng 6 `contact_*.png` và `report.json` = 43) và `Get-ChildItem target\review\g2c\themes -Recurse -File | Measure-Object` (kỳ vọng 73). Ghi kích thước từng `contact_*.png` của `wb`.

- [ ] **Bước 9: Báo cáo** (như Task 1 Bước 5), kèm toàn bộ đầu ra Bước 5, 6 và 7.


---

### Task 6: toàn workspace, wasm và kết quả

**Giao diện:** Consumes: Task 1 đến 5. Produces: `docs/gd2/GD2c-results.md` và `docs/gd2/GD2c.json`. Không đổi mã.

- [ ] **Bước 1: Toàn workspace.** `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; $env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"; cargo test --workspace -j 2 -- --test-threads=1` (có thể mất 15 phút trở lên; chạy nền và đợi bằng kiểm tra tệp log). Kỳ vọng: mọi binary `test result: ok`; tổng **278** test (259 trước đó cộng 3 `wb::tests`, 11 `wb_estimate`, 1 `wb_reference` của `edp-analyze`, 1 test engine lib, 1 test `b1_parity`, 2 test `edp-theme`); ghi số test từng binary.
- [ ] **Bước 2: wasm.** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo build -p edp-analyze --target wasm32-unknown-unknown --release -j 2` và `cargo build -p edp-theme --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `(Get-Item target\wasm32-unknown-unknown\release\edp_wasm.wasm).Length` (số của controller ở thư mục thử: 1788272; **ghi số thật**; khác 1788274 của GĐ2b là bình thường vì engine và `edp-analyze` đổi mã).
- [ ] **Bước 3: Viết `docs/gd2/GD2c-results.md`** (tiếng Việt, UTF-8 không BOM, công cụ Write), cùng khung với `docs/gd2/GD2b-results.md` (đọc tệp đó để theo cấu trúc). Nội dung:
  - Đầu: ngày thực thi; spec; plan; máy; Rust.
  - **Bảng tiêu chí ra** (spec mục 7), cột `# | Tiêu chí | Kết quả | Bằng chứng`:
    1. test (mục 3.8 điểm 1, 3, 4), `cargo test --workspace` (ba biến môi trường), `edp-analyze` và `edp-theme` build wasm32, kích thước wasm — PASS nếu Bước 1 và 2 như kỳ vọng, cộng Task 1 Bước 4, Task 3 Bước 3, Task 4 Bước 3.
    2. Rust khớp numpy độc lập trên 6 ảnh — PASS nếu Task 2 Bước 4 đạt; ghi chênh tối đa thật.
    3. Ảnh tổng hợp: tìm lại lệch đã biết, ca không đủ điểm và vùng chết giữ `as_shot` — PASS nếu Task 1 Bước 4 đạt (kể tên các test `wb_estimate`).
    4. 30 Recipe hợp lệ theo schema, `base.wb` khớp `analysis.wb`, engine coi `auto` giống `manual` (CPU và GPU 3 backend) — PASS nếu Task 3 Bước 3 và Task 5 Bước 6, 7 như kỳ vọng.
    5. Tài liệu — "chờ Task 7".
    6. Chủ dự án duyệt bằng mắt bảng ghép `as_shot` và tự động — **PENDING_OWNER** (bảng ghép ở `target\review\g2c\wb\contact_<tên>.png`; hướng dẫn `docs/gd2/GD2c-huong-dan-duyet-can-bang-trang.md` do controller viết).
    Dòng tổng theo kết quả thật (đếm lại).
  - Mục **Kết quả đo**: bảng ước lượng cân bằng trắng của 6 ảnh (từ `wb_review` `report.json`: lý do, số điểm trung tính và tỷ lệ, nghiệm kelvin và tint, `cast_mired`, giá trị ghi vào Recipe, `clamped`); số test từng binary; kích thước wasm; chênh tối đa so với numpy.
  - Mục **Khai báo giới hạn và điểm lệch**: chép nguyên bảng 8 điểm của plan.
  - Mục **Phát hiện**: (1) với ngưỡng chroma 0,05 ước lượng không ổn định theo ngưỡng (`nef`: tint −34, −66, −127 ở 0,02, 0,03, 0,05), nên đổi 0,02; (2) ước lượng phụ thuộc EV (số liệu `wb_reference` theo EV −1, 0, 1,5); (3) ám nặng không đủ điểm trung tính, mức trần mired khó chạm.
  - Mục **Việc chờ chủ dự án**: duyệt bảng ghép bằng mắt theo hướng dẫn và nêu chỗ cần chỉnh.
- [ ] **Bước 4: Viết `docs/gd2/GD2c.json`** (UTF-8 không BOM, Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd2/GD2c.json',encoding='utf-8'))"`): khóa `phase` ("GD2c"), `date`, `criteria` (c1 đến c6; c1 đến c4 theo kết quả thật, c5 `"PENDING"`, c6 `"PENDING_OWNER"`), `criteria_notes`, `numbers` (số test từng binary, kích thước wasm, chênh numpy, bảng ước lượng 6 ảnh), `deviations` (8 điểm).
- [ ] **Bước 5: Kiểm baseline không đổi.** `py -3 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo (kỳ vọng `brd.md` bằng `brd-v0.10.md`, tương tự SRS và Diagrams).
- [ ] **Bước 6: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.

---

## Cổng duyệt của chủ dự án (controller làm, không giao cho subagent)

Sau Task 6, controller kiểm lại độc lập (`gd2c_tool.py check 6`, chạy lại `check_recipes.py`), viết `docs/gd2/GD2c-huong-dan-duyet-can-bang-trang.md` và mời chủ dự án xem sáu bảng ghép `target\review\g2c\wb\contact_<tên>.png` (lưới 2 × 2: mốc `as_shot` và tự động, chủ đề `neutral-muse` `as_shot` và tự động). Chủ dự án nêu chỗ cần chỉnh (có thể một lần chỉnh ngưỡng: sinh lại bảng) và quyết định kết quả tiêu chí 6.

---

### Task 7 (chạy sau khi chủ dự án duyệt): ghi kết quả và đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 6 và kết quả duyệt do controller cho trong brief. Produces: `GD2c-results.md` và `GD2c.json` cập nhật (tiêu chí 5, 6); `docs/specs/color-pipeline.md`, `docs/specs/recipe-theme.md`, `docs/architecture/architecture.md` cập nhật. Không đổi mã.

- [ ] **Bước 1:** Cập nhật `docs/gd2/GD2c-results.md` và `GD2c.json`: tiêu chí 6 theo kết quả controller ghi trong brief (nhận xét của chủ dự án, ngưỡng đã chỉnh nếu có; điều kiện khai báo); tiêu chí 5 `PASS` sau Bước 2 đến 4; sửa dòng tổng; xóa "chờ Task 7".
- [ ] **Bước 2:** Cập nhật `docs/specs/color-pipeline.md` mục 7: đọc tệp rồi **thay** câu "Chủ đề đặt `normalize.wb: auto` hiện hoạt động như `as_shot` (GĐ2b), ghi chú trong kết quả áp chủ đề." ở cột "Ghi chú" của dòng `WB` bằng: "Chủ đề đặt `normalize.wb: auto` (GĐ2c, `docs/gd2/GD2c-results.md`): `edp-analyze::estimate_wb` ước lượng từ điểm gần trung tính (chroma Oklab ≤ 0,02, không cháy, không quá tối); chỉ áp khi đủ điểm, độ lệch vượt vùng chết (10 mired hoặc tint 5) và kẹp ở mức trần (60 mired, tint 40); ngược lại giữ `as_shot`, ghi lý do trong kết quả áp chủ đề." Không đổi gì khác.
- [ ] **Bước 3:** Cập nhật `docs/specs/recipe-theme.md`: (a) đọc tệp rồi đổi mô tả `base.wb.kelvin` từ "Chỉ khi `manual`" thành "Khi `manual` hoặc `auto` (với `auto` là giá trị do `edp-analyze` ước lượng; người dùng kéo thanh vẫn sửa được)"; (b) thêm **sau** đoạn `Cập nhật GĐ2b` ở mục 5.3 một đoạn `Cập nhật GĐ2c (docs/gd2/GD2c-results.md):` nêu `Analysis.wb` (`WbEstimate`: `applied`, `clamped`, `reason`, `kelvin`, `tint`, `raw_kelvin`, `raw_tint`, `cast_mired`, `neutral_count`, `neutral_fraction`), rằng quy tắc `when/then` chưa đọc số liệu cân bằng trắng, và `apply_theme` ghi `base.wb = {mode: auto, kelvin, tint}` khi `normalize.wb` là `auto` và `applied`. Không sửa các bảng cũ.
- [ ] **Bước 4:** Cập nhật `docs/architecture/architecture.md`: đọc tệp; trong hàng của crate `edp-analyze` thêm ngắn gọn "ước lượng cân bằng trắng tự động (`estimate_wb`, GĐ2c)" và trong hàng `edp-theme` thêm "ghi `base.wb` tự động"; không đổi ADR.
- [ ] **Bước 5:** Kiểm baseline không đổi (lệnh Task 6 Bước 5) và **báo cáo** vào tệp báo cáo.
