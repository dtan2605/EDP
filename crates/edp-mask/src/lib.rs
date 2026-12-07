//! `edp-mask`: tỷ lệ da (`skin_fraction`) bằng model phân đoạn người MediaPipe `selfie_multiclass_256x256` chạy qua `tract-onnx` (spec GĐ2d,
//! `docs/superpowers/specs/2026-11-14-edp-gd2d-skin-fraction-design.md`). Chỉ native (không vào `edp-wasm`). Ảnh không rời máy (NFR-011).
//! `SkinModel::load` kiểm SHA-256 của tệp model rồi nạp từ chính các byte đã kiểm; `estimate` chuẩn bị ảnh (mục 3.2 của spec) và đếm các ô lớp da.
use edp_core::{ImageBuf, Mask, SubjectMasks};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::Arc;
use tract_onnx::prelude::*;

/// SHA-256 của `models/selfie_multiclass_256x256.onnx` (16454520 byte, tệp đã kiểm chứng ở spike S-6).
pub const MODEL_SHA256: &str = "794ff87ff8288bdccf1e3469edb6575328b7c6a3d91b85d065ec9c960aed0470";
/// Cạnh ảnh vào model (256 × 256).
pub const INPUT_SIZE: usize = 256;
/// Số lớp đầu ra của model (0 nền, 1 tóc, 2 da thân, 3 da mặt, 4 quần áo, 5 khác).
pub const CLASSES: usize = 6;
/// Lớp được tính là da: `body-skin` và `face-skin` (ánh xạ S-4).
pub const SKIN_CLASSES: [u8; 2] = [2, 3];

/// Ma trận Rec.2020 tuyến tính -> sRGB tuyến tính (D65, không đổi điểm trắng). Bản sao của `edp-engine::reference::color::rec2020_to_srgb()`;
/// test `matrix_matches_engine` giữ cho hai bản khớp.
pub const REC2020_TO_SRGB: [[f64; 3]; 3] = [
    [1.6604910021084347, -0.5876411387885496, -0.07284986331988486],
    [-0.12455047452159052, 1.13289989712596, -0.008349422604369487],
    [-0.01815076335490522, -0.10057889800800737, 1.1187296613629125],
];

#[derive(Clone, Debug, PartialEq)]
pub enum MaskError {
    Io(String),
    HashMismatch { expected: String, actual: String },
    Model(String),
    InvalidImage(String),
}

impl std::fmt::Display for MaskError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MaskError::Io(s) => write!(f, "không đọc được tệp model: {s}"),
            MaskError::HashMismatch { expected, actual } => write!(f, "băm SHA-256 của model không khớp: kỳ vọng {expected}, thực tế {actual}"),
            MaskError::Model(s) => write!(f, "lỗi model: {s}"),
            MaskError::InvalidImage(s) => write!(f, "ảnh không hợp lệ: {s}"),
        }
    }
}

impl std::error::Error for MaskError {}

/// Kết quả ước lượng: tỷ lệ ô da và bản đồ lớp để duyệt.
#[derive(Clone, Debug, PartialEq)]
pub struct SkinEstimate {
    /// (số ô 256 × 256 có lớp argmax thuộc `SKIN_CLASSES`) ÷ 65536.
    pub skin_fraction: f64,
    /// 256 × 256 lớp argmax (0 đến 5), hàng trước, từ trái sang phải.
    pub class_map: Vec<u8>,
}

pub struct SkinModel {
    plan: Arc<RunnableModel<TypedFact, Box<dyn TypedOp>>>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Mã hóa sRGB (ngưỡng 0,0031308; 12,92; 1,055; 2,4; 0,055) cho giá trị đã kẹp vào [0, 1].
fn srgb_encode(v: f64) -> f64 {
    if v > 0.0031308 {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    } else {
        12.92 * v
    }
}

/// Với mỗi ô đích (0..256) trên một chiều dài `n`: các (chỉ số nguồn, trọng số) theo phần diện tích phủ; tổng trọng số của một ô là `n / 256`.
fn bins(n: usize) -> Vec<Vec<(usize, f64)>> {
    let step = n as f64 / INPUT_SIZE as f64;
    (0..INPUT_SIZE)
        .map(|i| {
            let (a, b) = (i as f64 * step, (i + 1) as f64 * step);
            let first = a.floor() as usize;
            let last = (b.ceil() as usize).min(n);
            (first..last).map(|s| (s, ((s + 1) as f64).min(b) - (s as f64).max(a))).filter(|&(_, w)| w > 0.0).collect()
        })
        .collect()
}

/// Chuẩn bị đầu vào model: NHWC f32 `256 × 256 × 3`, giá trị trong [−1, 1]. Mục 3.2 của spec: nhân `2^ev`, kẹp [0, 1], trung bình theo diện tích trong
/// không gian tuyến tính (ảnh không vuông bị kéo giãn, không cắt), Rec.2020 -> sRGB tuyến tính (kẹp [0, 1]), mã hóa sRGB, `2v − 1`.
/// Giá trị không hữu hạn coi là 0. Tất định (thứ tự cộng cố định).
pub fn prepare_input(img: &ImageBuf, ev: f64) -> Result<Vec<f32>, MaskError> {
    if img.width == 0 || img.height == 0 {
        return Err(MaskError::InvalidImage(format!("kích thước {}x{}", img.width, img.height)));
    }
    if !ev.is_finite() {
        return Err(MaskError::InvalidImage(format!("EV không hữu hạn: {ev}")));
    }
    let (w, h) = (img.width as usize, img.height as usize);
    let scale = ev.exp2();
    let (bx, by) = (bins(w), bins(h));
    // bin cột của từng cột nguồn: (ô đích, trọng số)
    let mut col_bins: Vec<Vec<(usize, f64)>> = vec![Vec::new(); w];
    for (i, b) in bx.iter().enumerate() {
        for &(s, wt) in b {
            col_bins[s].push((i, wt));
        }
    }
    let mut row_bins: Vec<Vec<(usize, f64)>> = vec![Vec::new(); h];
    for (j, b) in by.iter().enumerate() {
        for &(s, wt) in b {
            row_bins[s].push((j, wt));
        }
    }
    let mut acc = vec![0.0f64; INPUT_SIZE * INPUT_SIZE * 3];
    let mut row = vec![0.0f64; INPUT_SIZE * 3];
    for y in 0..h {
        row.iter_mut().for_each(|v| *v = 0.0);
        for x in 0..w {
            let p = img.pixel(x as u32, y as u32);
            let v = [0, 1, 2].map(|c| {
                let t = p[c] as f64;
                if t.is_finite() { (t * scale).clamp(0.0, 1.0) } else { 0.0 }
            });
            for &(i, wt) in &col_bins[x] {
                for c in 0..3 {
                    row[i * 3 + c] += wt * v[c];
                }
            }
        }
        for &(j, wy) in &row_bins[y] {
            for k in 0..INPUT_SIZE * 3 {
                acc[j * INPUT_SIZE * 3 + k] += wy * row[k];
            }
        }
    }
    let norm = (w as f64 / INPUT_SIZE as f64) * (h as f64 / INPUT_SIZE as f64);
    let mut out = Vec::with_capacity(INPUT_SIZE * INPUT_SIZE * 3);
    for cell in 0..INPUT_SIZE * INPUT_SIZE {
        let lin = [0, 1, 2].map(|c| acc[cell * 3 + c] / norm);
        for r in REC2020_TO_SRGB.iter() {
            let v = (r[0] * lin[0] + r[1] * lin[1] + r[2] * lin[2]).clamp(0.0, 1.0);
            out.push((2.0 * srgb_encode(v) - 1.0) as f32);
        }
    }
    Ok(out)
}

impl SkinModel {
    /// Đọc tệp, kiểm SHA-256 với `MODEL_SHA256`, rồi nạp và tối ưu từ chính các byte đã kiểm (khoảng 0,2 giây: nạp một lần mỗi tiến trình).
    pub fn load(path: &Path) -> Result<SkinModel, MaskError> {
        let bytes = std::fs::read(path).map_err(|e| MaskError::Io(format!("{}: {e}", path.display())))?;
        let actual = sha256_hex(&bytes);
        if actual != MODEL_SHA256 {
            return Err(MaskError::HashMismatch { expected: MODEL_SHA256.to_string(), actual });
        }
        let model = |e: tract_onnx::prelude::TractError| MaskError::Model(e.to_string());
        let plan = tract_onnx::onnx()
            .model_for_read(&mut std::io::Cursor::new(bytes))
            .map_err(model)?
            .with_input_fact(0, f32::fact([1, INPUT_SIZE, INPUT_SIZE, 3]).into())
            .map_err(model)?
            .into_optimized()
            .map_err(model)?
            .into_runnable()
            .map_err(model)?;
        Ok(SkinModel { plan })
    }

    /// Logit thô của model trên ảnh tại EV chuẩn hóa `ev`: NHWC phẳng `256 × 256 × 6` (đầu ra KHÔNG phải xác suất: spike S-7).
    fn logits(&self, img: &ImageBuf, ev: f64) -> Result<Vec<f32>, MaskError> {
        let input = prepare_input(img, ev)?;
        let model = |e: tract_onnx::prelude::TractError| MaskError::Model(e.to_string());
        let tensor = Tensor::from_shape(&[1, INPUT_SIZE, INPUT_SIZE, 3], &input).map_err(model)?;
        let outputs = self.plan.run(tvec!(tensor.into())).map_err(model)?;
        let out = outputs[0].to_plain_array_view::<f32>().map_err(model)?;
        if out.shape() != [1, INPUT_SIZE, INPUT_SIZE, CLASSES] {
            return Err(MaskError::Model(format!("hình dạng đầu ra {:?} khác [1, {INPUT_SIZE}, {INPUT_SIZE}, {CLASSES}]", out.shape())));
        }
        Ok(out.iter().copied().collect())
    }

    /// Chạy model trên ảnh tại EV chuẩn hóa `ev` (mục 3.2 của spec GĐ2d). Cùng ảnh, cùng EV, cùng model cho cùng kết quả.
    pub fn estimate(&self, img: &ImageBuf, ev: f64) -> Result<SkinEstimate, MaskError> {
        Ok(estimate_from_logits(&self.logits(img, ev)?))
    }

    /// Như `estimate` và thêm mặt nạ mềm da và người (GĐ2g, spec mục 3.1): cùng một lần chạy model.
    pub fn estimate_masks(&self, img: &ImageBuf, ev: f64) -> Result<(SkinEstimate, SubjectMasks), MaskError> {
        let flat = self.logits(img, ev)?;
        Ok((estimate_from_logits(&flat), soft_masks(&flat)?))
    }
}

/// Bản đồ lớp argmax và tỷ lệ da từ logit `256 × 256 × 6` (chính xác như `estimate` của GĐ2d).
pub fn estimate_from_logits(flat: &[f32]) -> SkinEstimate {
    let mut class_map = Vec::with_capacity(INPUT_SIZE * INPUT_SIZE);
    for cell in flat.chunks_exact(CLASSES) {
        let mut best = 0usize;
        for (k, v) in cell.iter().enumerate() {
            if *v > cell[best] {
                best = k;
            }
        }
        class_map.push(best as u8);
    }
    let skin = class_map.iter().filter(|c| SKIN_CLASSES.contains(c)).count();
    SkinEstimate { skin_fraction: skin as f64 / (INPUT_SIZE * INPUT_SIZE) as f64, class_map }
}

/// Mặt nạ mềm từ logit (GĐ2g, spec mục 3.1): softmax tất định theo từng ô (f64, trừ giá trị lớn nhất), `skin` = p(lớp 2) + p(lớp 3),
/// `person` = 1 − p(lớp 0), `clothes` = p(lớp 4) (GĐ1d9a, quần áo), kẹp [0, 1].
/// Mỗi mặt nạ `256 × 256`, hàng trước. Logit không hữu hạn hoặc độ dài sai là lỗi.
pub fn soft_masks(logits: &[f32]) -> Result<SubjectMasks, MaskError> {
    if logits.len() != INPUT_SIZE * INPUT_SIZE * CLASSES {
        return Err(MaskError::Model(format!("{} logit, cần {}", logits.len(), INPUT_SIZE * INPUT_SIZE * CLASSES)));
    }
    let mut skin = Vec::with_capacity(INPUT_SIZE * INPUT_SIZE);
    let mut person = Vec::with_capacity(INPUT_SIZE * INPUT_SIZE);
    let mut clothes = Vec::with_capacity(INPUT_SIZE * INPUT_SIZE);
    for cell in logits.chunks_exact(CLASSES) {
        if cell.iter().any(|v| !v.is_finite()) {
            return Err(MaskError::Model("logit không hữu hạn".into()));
        }
        let m = cell.iter().fold(f64::NEG_INFINITY, |a, v| a.max(*v as f64));
        let mut e = [0.0f64; CLASSES];
        let mut s = 0.0;
        for (k, v) in cell.iter().enumerate() {
            e[k] = (*v as f64 - m).exp();
            s += e[k];
        }
        skin.push(((e[2] + e[3]) / s).clamp(0.0, 1.0) as f32);
        person.push((1.0 - e[0] / s).clamp(0.0, 1.0) as f32);
        clothes.push((e[4] / s).clamp(0.0, 1.0) as f32);
    }
    let mk = |d: Vec<f32>| Mask::new(INPUT_SIZE as u32, INPUT_SIZE as u32, d).map_err(MaskError::Model);
    Ok(SubjectMasks { skin: mk(skin)?, person: mk(person)?, clothes: mk(clothes)? })
}
