//! `edp-inpaint`: xóa vật thể và bù nền (GĐ1d15, FR-040; spec `docs/superpowers/specs/2026-11-25-edp-gd1d15-object-removal-design.md` mục 3).
//! Chỉ native (không vào `edp-wasm`). Hai phương pháp: `Lama` (mô hình LaMa float32 qua tract-onnx, kiểm SHA-256 khi nạp) và `Smooth` (nội suy điều hòa, `harmonic.rs`).
//! Ảnh vào là linear Rec.2020 (ADR-005). Xóa chạy trên ảnh nguồn, trước mọi chỉnh sửa; ngoài `alpha > 0` điểm ảnh không đổi từng bit.
mod harmonic;

pub use harmonic::{harmonic_fill, MAX_SWEEPS, OMEGA, TOL};

use edp_core::{mask_resolve::apply_stroke, HealMethod, HealOp, ImageBuf, Stroke};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;
use tract_onnx::prelude::*;

/// SHA-256 của `models/lama_fp32.onnx` (208 044 816 byte; nguồn `Carve/LaMa-ONNX`, Apache-2.0).
pub const LAMA_SHA256: &str = "1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6";
/// Cạnh ô vá đưa vào mô hình (cố định trong đồ thị).
pub const LAMA_SIZE: usize = 512;

/// Ngưỡng độ lệch chuẩn luma 8-bit để chọn `smooth` (S-15; đề xuất của trợ lý).
const SMOOTH_STD_MAX: f64 = 6.0;
/// Điểm thuộc lỗ khi độ phủ vượt ngưỡng này (spec mục 3 bước 1).
const COVER_MIN: f32 = 0.02;
/// Hệ số độ phủ thành alpha dán (spec mục 3 bước 1).
const ALPHA_GAIN: f32 = 1.25;
/// Vành ngoài lỗ để đo phân vị sáng (bước 3). ponytail: 16 px là đề xuất, không có trong spec.
const RING_OUT: usize = 16;
/// Đệm tối thiểu quanh lỗ khi cắt ô vá (bước 2).
const PAD_MIN: usize = 32;
/// Bán kính làm mềm alpha, px (bước 1).
const BLUR_R: usize = 2;

type M3 = [[f64; 3]; 3];
/// Rec.2020 tuyến tính -> sRGB tuyến tính (D65). Bản sao của `edp-mask::REC2020_TO_SRGB`; không phụ thuộc edp-engine hay edp-mask.
const REC2020_TO_SRGB: M3 = [
    [1.6604910021084347, -0.5876411387885496, -0.07284986331988486],
    [-0.12455047452159052, 1.13289989712596, -0.008349422604369487],
    [-0.01815076335490522, -0.10057889800800737, 1.1187296613629125],
];

fn te<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Mô hình LaMa đã nạp. Đầu vào: ảnh NCHW `1×3×512×512` (sRGB [0,1]) và mặt nạ `1×1×512×512` (1 = lỗ).
pub struct LamaModel {
    plan: Arc<RunnableModel<TypedFact, Box<dyn TypedOp>>>,
}

impl LamaModel {
    /// Đọc tệp, kiểm SHA-256 với `LAMA_SHA256`, rồi nạp từ chính các byte đã kiểm; hình dạng đầu vào cố định 512.
    pub fn load(path: &Path) -> Result<LamaModel, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("không đọc được tệp mô hình {}: {e}", path.display()))?;
        let actual = sha256_hex(&bytes);
        if actual != LAMA_SHA256 {
            return Err(format!("băm SHA-256 của LaMa không khớp: kỳ vọng {LAMA_SHA256}, thực tế {actual}"));
        }
        let n = LAMA_SIZE;
        let plan = tract_onnx::onnx()
            .model_for_read(&mut std::io::Cursor::new(bytes))
            .map_err(te)?
            .with_input_fact(0, f32::fact([1, 3, n, n]).into())
            .map_err(te)?
            .with_input_fact(1, f32::fact([1, 1, n, n]).into())
            .map_err(te)?
            .into_optimized()
            .map_err(te)?
            .into_runnable()
            .map_err(te)?;
        Ok(LamaModel { plan })
    }

    /// Vá một ô: `img01` là 3×512×512 NCHW trong [0,1], `mask` là 512×512 (1 = lỗ). Trả 3×512×512 NCHW trong thang 0..255.
    pub fn run(&self, img01: &[f32], mask: &[f32]) -> Result<Vec<f32>, String> {
        let n = LAMA_SIZE;
        if img01.len() != 3 * n * n || mask.len() != n * n {
            return Err(format!("kích thước đầu vào {} và {} khác {} và {}", img01.len(), mask.len(), 3 * n * n, n * n));
        }
        let img = Tensor::from_shape(&[1, 3, n, n], img01).map_err(te)?;
        let msk = Tensor::from_shape(&[1, 1, n, n], mask).map_err(te)?;
        let outputs = self.plan.run(tvec!(img.into(), msk.into())).map_err(te)?;
        let out = outputs[0].to_plain_array_view::<f32>().map_err(te)?;
        if out.len() != 3 * n * n {
            return Err(format!("{} phần tử đầu ra, cần {}", out.len(), 3 * n * n));
        }
        Ok(out.iter().copied().collect())
    }
}

/// Kết quả `heal_image`: số thao tác đã áp và thời gian (giây) của từng thao tác đó.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HealReport {
    pub applied: usize,
    pub seconds: Vec<f64>,
}

/// Chọn phương pháp khi tạo thao tác (spec mục 3 bước 6): độ lệch chuẩn luma 8-bit (đã mã hóa) trên vành 3..15 px ngoài mép lỗ.
/// `< 6` thì `Smooth`, ngược lại `Lama`. Vùng không có vành thì `Smooth`.
pub fn choose_method(img: &ImageBuf, strokes: &[Stroke], ev: f64) -> HealMethod {
    let (w, h) = (img.width as usize, img.height as usize);
    let cov = coverage(w, h, strokes);
    let Some(plan) = analyse(&cov, w, h, strokes) else {
        return HealMethod::Smooth;
    };
    // vành 3..15 px NGOÀI mép lỗ (lỗ đã có bán kính nét), như spike S-15 đo `r+3 < d ≤ r+15` tính từ tâm nét
    let (vw, vh) = (plan.win.w, plan.win.h);
    let inner = dilate(&plan.hole0, vw, vh, 3);
    let outer = dilate(&plan.hole0, vw, vh, 15);
    let k = scale_k(img, &plan, ev);
    let m = REC2020_TO_SRGB;
    let mut luma = Vec::new();
    for i in 0..vw * vh {
        if outer[i] > 0.0 && inner[i] <= 0.0 {
            let p = img.pixel((plan.win.x0 + i % vw) as u32, (plan.win.y0 + i / vw) as u32);
            let lin = mat_mul(&m, [p[0] as f64, p[1] as f64, p[2] as f64]);
            let e = [0, 1, 2].map(|c| srgb_encode((lin[c] * k).clamp(0.0, 1.0)));
            luma.push((255.0 * (0.2126 * e[0] + 0.7152 * e[1] + 0.0722 * e[2])).round());
        }
    }
    if luma.is_empty() {
        return HealMethod::Smooth;
    }
    let mean = luma.iter().sum::<f64>() / luma.len() as f64;
    let std = (luma.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / luma.len() as f64).sqrt();
    if std < SMOOTH_STD_MAX {
        HealMethod::Smooth
    } else {
        HealMethod::Lama
    }
}

/// Áp các thao tác `enabled` theo thứ tự mảng lên `img` (tại độ phân giải của `img`). `ev` là EV chuẩn hóa (`mask_ev`).
/// Thao tác `Lama` cần `model`; thiếu thì lỗi `INPAINT_MODEL_UNAVAILABLE` trước khi sửa ảnh.
pub fn heal_image(img: &mut ImageBuf, ops: &[HealOp], ev: f64, model: Option<&LamaModel>) -> Result<HealReport, String> {
    if !ev.is_finite() {
        return Err(format!("EV không hữu hạn: {ev}"));
    }
    let active: Vec<&HealOp> = ops.iter().filter(|o| o.is_active()).collect();
    if model.is_none() && active.iter().any(|o| o.method == HealMethod::Lama) {
        return Err("INPAINT_MODEL_UNAVAILABLE: chưa nạp mô hình LaMa (lama_fp32.onnx)".into());
    }
    let mut report = HealReport::default();
    for op in active {
        let t = Instant::now();
        apply_op(img, op, ev, model)?;
        report.applied += 1;
        report.seconds.push(t.elapsed().as_secs_f64());
    }
    Ok(report)
}

/// Một thao tác: mặt nạ, vùng cắt 512, mã hóa, vá, giải mã và dán (spec mục 3 bước 1 đến 5).
fn apply_op(img: &mut ImageBuf, op: &HealOp, ev: f64, model: Option<&LamaModel>) -> Result<(), String> {
    let (w, h) = (img.width as usize, img.height as usize);
    let cov = coverage(w, h, &op.strokes);
    let Some(plan) = analyse(&cov, w, h, &op.strokes) else {
        return Ok(());
    };
    let k = scale_k(img, &plan, ev);
    let mut tile = build_tile(img, &plan, k);
    match op.method {
        HealMethod::Smooth => {
            harmonic_fill(&mut tile.rgb, LAMA_SIZE, LAMA_SIZE, &tile.hole);
        }
        HealMethod::Lama => {
            let m = model.ok_or("INPAINT_MODEL_UNAVAILABLE: chưa nạp mô hình LaMa (lama_fp32.onnx)")?;
            let n = LAMA_SIZE * LAMA_SIZE;
            let mut nchw = vec![0f32; 3 * n];
            for p in 0..n {
                for c in 0..3 {
                    nchw[c * n + p] = tile.rgb[p * 3 + c];
                }
            }
            let mask: Vec<f32> = tile.hole.iter().map(|&b| if b { 1.0 } else { 0.0 }).collect();
            let out = m.run(&nchw, &mask)?;
            for p in 0..n {
                for c in 0..3 {
                    tile.rgb[p * 3 + c] = out[c * n + p] / 255.0;
                }
            }
        }
    }
    paste(img, &plan, &tile, k);
    Ok(())
}

/// Độ phủ của mọi nét trên lưới `w × h` (lưới = điểm ảnh). Nét dùng hàm có sẵn của `edp-core` (cùng bán kính và độ cứng).
fn coverage(w: usize, h: usize, strokes: &[Stroke]) -> Vec<f32> {
    let mut m = vec![0f32; w * h];
    for st in strokes {
        apply_stroke(&mut m, w, h, st);
    }
    m
}

/// Cửa sổ làm việc: hình chữ nhật `[x0, x0+w) × [y0, y0+h)` của ảnh. Mảng cục bộ có chỉ số `(y−y0)·w + (x−x0)`.
#[derive(Clone, Copy, Debug)]
struct Win {
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
}

/// Phần tính chung của một thao tác, trong cửa sổ. `hole0`: lỗ chưa nở (độ phủ > 0,02); `hole`: lỗ nở `d`; `alpha`: alpha dán đã nở và làm mềm.
struct Plan {
    win: Win,
    hole0: Vec<f32>,
    hole: Vec<f32>,
    alpha: Vec<f32>,
}

/// Bán kính nở `d` = `max(2, 0,1·r_px)` px, làm tròn lên (bước 1). Trả `None` khi không có điểm nào trong lỗ.
fn analyse(cov: &[f32], w: usize, h: usize, strokes: &[Stroke]) -> Option<Plan> {
    let long = w.max(h) as f64;
    let r_px = strokes.iter().map(|s| s.radius as f64 / 10000.0 * long).fold(0.0, f64::max);
    let d = (0.1 * r_px).max(2.0).ceil() as usize;
    let margin = r_px.ceil() as usize + d + RING_OUT + BLUR_R + 4;
    let win = window(cov, w, h, margin)?;
    let c = crop(cov, w, win);
    let hole0: Vec<f32> = c.iter().map(|&v| if v > COVER_MIN { 1.0 } else { 0.0 }).collect();
    if hole0.iter().all(|&v| v <= 0.0) {
        return None;
    }
    let hole = dilate(&hole0, win.w, win.h, d);
    let alpha0: Vec<f32> = c.iter().map(|&v| (v * ALPHA_GAIN).clamp(0.0, 1.0)).collect();
    let alpha = box_blur(&dilate(&alpha0, win.w, win.h, d), win.w, win.h, BLUR_R);
    Some(Plan { win, hole0, hole, alpha })
}

/// Khung bao độ phủ > 0 nở `margin` px, kẹp trong ảnh. `None` nếu không có nét.
fn window(cov: &[f32], w: usize, h: usize, margin: usize) -> Option<Win> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0usize, 0usize);
    for y in 0..h {
        for x in 0..w {
            if cov[y * w + x] > 0.0 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x0 == usize::MAX {
        return None;
    }
    let (x0, y0) = (x0.saturating_sub(margin), y0.saturating_sub(margin));
    let (x1, y1) = ((x1 + margin).min(w), (y1 + margin).min(h));
    Some(Win { x0, y0, w: x1 - x0, h: y1 - y0 })
}

/// Sao chép một cửa sổ từ mảng `w` cột.
fn crop(src: &[f32], w: usize, win: Win) -> Vec<f32> {
    let mut out = Vec::with_capacity(win.w * win.h);
    for j in 0..win.h {
        let row = (win.y0 + j) * w + win.x0;
        out.extend_from_slice(&src[row..row + win.w]);
    }
    out
}

/// Nở max với bán kính `d` ô (hình vuông, tách hai chiều). ponytail: O(n·d) không cửa sổ trượt; đủ cho cọ cỡ vừa.
fn dilate(src: &[f32], w: usize, h: usize, d: usize) -> Vec<f32> {
    if d == 0 {
        return src.to_vec();
    }
    let mut tmp = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let (lo, hi) = (x.saturating_sub(d), (x + d).min(w - 1));
            tmp[y * w + x] = src[y * w + lo..=y * w + hi].iter().fold(0f32, |a, &v| a.max(v));
        }
    }
    let mut out = vec![0f32; w * h];
    for y in 0..h {
        let (lo, hi) = (y.saturating_sub(d), (y + d).min(h - 1));
        for x in 0..w {
            out[y * w + x] = (lo..=hi).fold(0f32, |a, yy| a.max(tmp[yy * w + x]));
        }
    }
    out
}

/// Làm mờ trung bình hộp bán kính `r` (tách hai chiều, mẫu trong ảnh).
fn box_blur(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut tmp = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let (lo, hi) = (x.saturating_sub(r), (x + r).min(w - 1));
            let s: f32 = src[y * w + lo..=y * w + hi].iter().sum();
            tmp[y * w + x] = s / (hi - lo + 1) as f32;
        }
    }
    let mut out = vec![0f32; w * h];
    for y in 0..h {
        let (lo, hi) = (y.saturating_sub(r), (y + r).min(h - 1));
        for x in 0..w {
            let s: f32 = (lo..=hi).map(|yy| tmp[yy * w + x]).sum();
            out[y * w + x] = s / (hi - lo + 1) as f32;
        }
    }
    out
}

/// Hệ số `k = min(2^ev, 1/p99)` (bước 3). `p99` là phân vị 99,5 (nghiệm hạng gần nhất) của `max(R,G,B)` trên vành ngoài lỗ, ≥ 1e-6; vành rỗng thì `p99 = 1`.
fn scale_k(img: &ImageBuf, plan: &Plan, ev: f64) -> f64 {
    let (w, h) = (plan.win.w, plan.win.h);
    let outer = dilate(&plan.hole, w, h, RING_OUT);
    let mut vals: Vec<f64> = Vec::new();
    for i in 0..w * h {
        if outer[i] > 0.0 && plan.hole[i] <= 0.0 {
            let p = img.pixel((plan.win.x0 + i % w) as u32, (plan.win.y0 + i / w) as u32);
            vals.push(p[0].max(p[1]).max(p[2]) as f64);
        }
    }
    let p99 = if vals.is_empty() {
        1.0
    } else {
        vals.sort_by(f64::total_cmp);
        let n = vals.len();
        vals[((0.995 * n as f64).ceil() as usize).max(1).min(n) - 1]
    };
    ev.exp2().min(1.0 / p99.max(1e-6))
}

/// Ô vá 512×512 (bước 2): `ox, oy` là góc trên trái trong ảnh, `s` là số điểm ảnh mỗi ô (1 khi khung ≤ 512, ngược lại thu về 512 bằng trung bình diện tích).
/// `rgb` là ô đã mã hóa sRGB (bước 3), xen kẽ, trong [0,1]; `hole` là lỗ trong ô.
struct Tile {
    ox: i64,
    oy: i64,
    s: f64,
    rgb: Vec<f32>,
    hole: Vec<bool>,
}

/// Chỉ số phản chiếu kiểu `symmetric` (mẫu ngoài ảnh lấy đối xứng qua biên).
fn refl(p: i64, n: usize) -> usize {
    let n = n as i64;
    let m = p.rem_euclid(2 * n);
    (if m < n { m } else { 2 * n - 1 - m }) as usize
}

/// Trọng số một trục: với mỗi ô `i` của ô vá, các (chỉ số nguồn, độ chồng lấn) theo đoạn `[o + i·s, o + (i+1)·s)`.
fn axis_weights(o: i64, s: f64) -> Vec<Vec<(i64, f64)>> {
    (0..LAMA_SIZE)
        .map(|i| {
            let lo = o as f64 + i as f64 * s;
            let hi = lo + s;
            (lo.floor() as i64..hi.ceil() as i64)
                .filter_map(|p| {
                    let ov = hi.min(p as f64 + 1.0) - lo.max(p as f64);
                    (ov > 0.0).then_some((p, ov))
                })
                .collect()
        })
        .collect()
}

/// Lỗ tại tọa độ ảnh `(x, y)`; ngoài cửa sổ thì không phải lỗ (lỗ luôn nằm trong cửa sổ).
fn hole_at(plan: &Plan, x: i64, y: i64) -> bool {
    let (lx, ly) = (x - plan.win.x0 as i64, y - plan.win.y0 as i64);
    lx >= 0 && ly >= 0 && (lx as usize) < plan.win.w && (ly as usize) < plan.win.h && plan.hole[ly as usize * plan.win.w + lx as usize] > 0.5
}

/// Dựng ô vá (bước 2 và 3): khung bao lỗ nở `max(32, cạnh lớn nhất)` mỗi phía; khung vuông 512 quanh tâm nếu cạnh ≤ 512, ngược lại thu về 512.
fn build_tile(img: &ImageBuf, plan: &Plan, k: f64) -> Tile {
    let (w, h) = (plan.win.w, plan.win.h);
    let (lx0, ly0, lx1, ly1) = bbox_pos(&plan.hole, w, h).expect("lỗ không rỗng (analyse đã kiểm)");
    let (ax0, ay0) = ((plan.win.x0 + lx0) as i64, (plan.win.y0 + ly0) as i64);
    let (ax1, ay1) = ((plan.win.x0 + lx1) as i64, (plan.win.y0 + ly1) as i64);
    let pad = PAD_MIN.max((ax1 - ax0).max(ay1 - ay0) as usize) as i64;
    let (bx0, by0, bx1, by1) = (ax0 - pad, ay0 - pad, ax1 + pad, ay1 + pad);
    let l = (bx1 - bx0).max(by1 - by0);
    let (cx, cy) = ((bx0 + bx1).div_euclid(2), (by0 + by1).div_euclid(2));
    let (s, ox, oy) = if l <= LAMA_SIZE as i64 {
        (1.0, cx - LAMA_SIZE as i64 / 2, cy - LAMA_SIZE as i64 / 2)
    } else {
        (l as f64 / LAMA_SIZE as f64, cx - l / 2, cy - l / 2)
    };

    let (wx, wy) = (axis_weights(ox, s), axis_weights(oy, s));
    let (iw, ih) = (img.width as usize, img.height as usize);
    let m = REC2020_TO_SRGB;
    let n = LAMA_SIZE;
    let mut rgb = vec![0f32; n * n * 3];
    let mut hole = vec![false; n * n];
    for j in 0..n {
        for i in 0..n {
            let mut acc = [0f64; 3];
            for &(py, vy) in &wy[j] {
                let yy = refl(py, ih) as u32;
                for &(px, vx) in &wx[i] {
                    let p = img.pixel(refl(px, iw) as u32, yy);
                    let wgt = vx * vy;
                    for c in 0..3 {
                        acc[c] += wgt * p[c] as f64;
                    }
                }
            }
            let inv = 1.0 / (s * s);
            let lin = mat_mul(&m, [acc[0] * inv, acc[1] * inv, acc[2] * inv]);
            for c in 0..3 {
                rgb[(j * n + i) * 3 + c] = srgb_encode((lin[c] * k).clamp(0.0, 1.0)) as f32;
            }
            let px = ox + ((i as f64 + 0.5) * s).floor() as i64;
            let py = oy + ((j as f64 + 0.5) * s).floor() as i64;
            hole[j * n + i] = hole_at(plan, px, py);
        }
    }
    Tile { ox, oy, s, rgb, hole }
}

/// Dán nội suy của ô vá lên các điểm có `alpha > 0` (bước 5): sRGB → tuyến tính, chia `k`, → Rec.2020; `img = img·(1−α) + vá·α`.
fn paste(img: &mut ImageBuf, plan: &Plan, tile: &Tile, k: f64) {
    let m_inv = mat_inv(&REC2020_TO_SRGB);
    let (w, h) = (plan.win.w, plan.win.h);
    for j in 0..h {
        for i in 0..w {
            let a32 = plan.alpha[j * w + i];
            if a32 <= 0.0 {
                continue;
            }
            let (x, y) = (plan.win.x0 + i, plan.win.y0 + j);
            let u = ((x as f64 + 0.5) - tile.ox as f64) / tile.s - 0.5;
            let v = ((y as f64 + 0.5) - tile.oy as f64) / tile.s - 0.5;
            let enc = sample_tile(&tile.rgb, u, v);
            let lin = [0, 1, 2].map(|c| srgb_decode(enc[c]) / k);
            let raw = mat_mul(&m_inv, lin);
            let p = img.pixel(x as u32, y as u32);
            let a = a32 as f64;
            img.set_pixel(x as u32, y as u32, [0, 1, 2].map(|c| (p[c] as f64 * (1.0 - a) + raw[c] * a) as f32));
        }
    }
}

/// Song tuyến tính trên ô vá tại `(u, v)` (tọa độ ô, kẹp trong [0, 511]).
fn sample_tile(rgb: &[f32], u: f64, v: f64) -> [f64; 3] {
    let n = LAMA_SIZE;
    let (u, v) = (u.clamp(0.0, (n - 1) as f64), v.clamp(0.0, (n - 1) as f64));
    let (u0, v0) = (u.floor() as usize, v.floor() as usize);
    let (u1, v1) = ((u0 + 1).min(n - 1), (v0 + 1).min(n - 1));
    let (fu, fv) = (u - u0 as f64, v - v0 as f64);
    let f = |y: usize, x: usize, c: usize| rgb[(y * n + x) * 3 + c] as f64;
    [0, 1, 2].map(|c| {
        let top = f(v0, u0, c) * (1.0 - fu) + f(v0, u1, c) * fu;
        let bot = f(v1, u0, c) * (1.0 - fu) + f(v1, u1, c) * fu;
        top * (1.0 - fv) + bot * fv
    })
}

/// Khung bao của các điểm `> 0,5` trong mảng `w × h`, `x1, y1` loại trừ.
fn bbox_pos(mask: &[f32], w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0usize, 0usize);
    for y in 0..h {
        for x in 0..w {
            if mask[y * w + x] > 0.5 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    (x0 != usize::MAX).then_some((x0, y0, x1, y1))
}

fn mat_mul(m: &M3, v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

/// Nghịch đảo 3×3 bằng phụ hợp (adjugate).
fn mat_inv(a: &M3) -> M3 {
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    let d = 1.0 / det;
    [
        [(a[1][1] * a[2][2] - a[1][2] * a[2][1]) * d, -(a[0][1] * a[2][2] - a[0][2] * a[2][1]) * d, (a[0][1] * a[1][2] - a[0][2] * a[1][1]) * d],
        [-(a[1][0] * a[2][2] - a[1][2] * a[2][0]) * d, (a[0][0] * a[2][2] - a[0][2] * a[2][0]) * d, -(a[0][0] * a[1][2] - a[0][2] * a[1][0]) * d],
        [(a[1][0] * a[2][1] - a[1][1] * a[2][0]) * d, -(a[0][0] * a[2][1] - a[0][1] * a[2][0]) * d, (a[0][0] * a[1][1] - a[0][1] * a[1][0]) * d],
    ]
}

/// Mã hóa sRGB (ngưỡng 0,0031308).
fn srgb_encode(v: f64) -> f64 {
    if v > 0.0031308 {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    } else {
        12.92 * v
    }
}

/// Giải mã sRGB (ngưỡng 0,04045).
fn srgb_decode(v: f64) -> f64 {
    if v > 0.04045 {
        ((v + 0.055) / 1.055).powf(2.4)
    } else {
        v / 12.92
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mat_inv_is_inverse() {
        let inv = mat_inv(&REC2020_TO_SRGB);
        for i in 0..3 {
            for j in 0..3 {
                let s: f64 = (0..3).map(|k| REC2020_TO_SRGB[i][k] * inv[k][j]).sum();
                assert!((s - if i == j { 1.0 } else { 0.0 }).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn reflect_indices() {
        assert_eq!([refl(-1, 5), refl(0, 5), refl(4, 5), refl(5, 5), refl(9, 5), refl(10, 5)], [0, 0, 4, 4, 0, 0]);
        assert_eq!(refl(-7, 1), 0);
    }
}
