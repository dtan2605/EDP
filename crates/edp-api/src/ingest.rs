//! Xử lý một ảnh của job `ingest` (spec GĐ1d5b mục 4.6): giải mã trong tiến trình con (có thể hủy), tạo `proxy.f16` và `thumb.webp`.
//! Chạy đồng bộ (gọi trong `spawn_blocking`). CPU thuần, không dùng GPU. Không bao giờ để đường dẫn tệp lọt vào thông điệp lỗi.
use crate::config::Config;
use crate::{proxy, storage};
use crate::raster;
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::reference::{render_with, RenderOpts};
use edp_export::{export, resize_linear, ColorSpace, ExportMeta, ExportOptions, Format};
use edp_raw::{decode_isolated_cancellable, DecodeOptions, Limits, RawError, RawInfo};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Cạnh dài của proxy (khoảng 2 MP, data-model.md mục 4; đề xuất của trợ lý).
pub const PROXY_LONG_EDGE: u32 = 1800;
/// Cạnh dài của thumbnail (đề xuất của trợ lý).
pub const THUMB_LONG_EDGE: u32 = 320;

pub struct Done {
    pub info: RawInfo,
    pub proxy_width: u32,
    pub proxy_height: u32,
    pub decode_ms: u128,
    pub elapsed_ms: u128,
    pub peak_memory_bytes: u64,
}

pub(crate) struct DecodedSource {
    pub image: ImageBuf,
    pub peak_memory_bytes: u64,
}

#[derive(Debug)]
pub struct Failure {
    pub code: &'static str,
    pub make: Option<String>,
    pub model: Option<String>,
    pub detail: String,
    /// Bị hủy bởi yêu cầu xóa ảnh: không phải lỗi, không ghi vào ảnh.
    pub cancelled: bool,
}

impl Failure {
    pub(crate) fn io(what: &str) -> Failure {
        Failure { code: "INGEST_IO", make: None, model: None, detail: what.to_string(), cancelled: false }
    }
    pub(crate) fn cancelled() -> Failure {
        Failure { code: "RAW_CANCELLED", make: None, model: None, detail: "bị hủy".into(), cancelled: true }
    }
}

pub(crate) struct TmpGuard(pub(crate) PathBuf);

impl Drop for TmpGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn from_raw(e: RawError, cfg: &Config) -> Failure {
    match e {
        RawError::Unsupported { make, model, detail } => {
            let who = match (&make, &model) {
                (Some(a), Some(b)) => format!(" ({a} {b})"),
                (Some(a), None) => format!(" ({a})"),
                (None, Some(b)) => format!(" ({b})"),
                (None, None) => String::new(),
            };
            let dir = cfg.data_dir.to_string_lossy().into_owned();
            let detail: String = detail.replace(&dir, "<data>").chars().take(200).collect();
            Failure { code: "RAW_UNSUPPORTED", make, model, detail: format!("Không đọc được tệp RAW{who}: {detail}"), cancelled: false }
        }
        RawError::Limit { .. } => Failure { code: "RAW_DECODE_LIMIT", make: None, model: None, detail: "Giải mã vượt giới hạn thời gian hoặc bộ nhớ".into(), cancelled: false },
        RawError::Io(_) => Failure::io("Lỗi đọc hoặc ghi tệp khi giải mã"),
        RawError::Cancelled => Failure::cancelled(),
    }
}

/// "<việc>: <lỗi gốc cắt còn 120 ký tự>"; lỗi gốc của engine và bộ mã hóa không chứa đường dẫn.
pub(crate) fn short(what: &str, cause: &str) -> String {
    let cause: String = cause.chars().take(120).collect();
    format!("{what}: {cause}")
}

pub(crate) fn read_f32(path: &Path, width: u32, height: u32) -> Result<ImageBuf, Failure> {
    let bytes = std::fs::read(path).map_err(|_| Failure::io("Không đọc được kết quả giải mã"))?;
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    drop(bytes);
    ImageBuf::new(width, height, data).map_err(|_| Failure::io("Kết quả giải mã có kích thước không khớp"))
}

pub(crate) fn decode_source(cfg: &Config, path: &Path, tmp: &Path, cancel: &AtomicBool) -> Result<DecodedSource, Failure> {
    let mut file = std::fs::File::open(path).map_err(|_| Failure::io("source open failed"))?;
    let mut head = [0u8; 16];
    let n = file.read(&mut head).map_err(|_| Failure::io("source read failed"))?;
    if matches!(storage::input_family(&head[..n]), Some("png" | "jpg")) {
        let bytes = std::fs::read(path).map_err(|_| Failure::io("raster read failed"))?;
        let image = raster::decode(&bytes, cfg.decode_mem_limit_bytes).map_err(|e| Failure { code: "RASTER_DECODE_FAILED", make: None, model: None, detail: e, cancelled: false })?;
        let peak_memory_bytes = bytes.len() as u64 + image.data.len() as u64 * 4;
        return Ok(DecodedSource { image, peak_memory_bytes });
    }
    let limits = Limits { timeout: Duration::from_secs(cfg.decode_timeout_seconds), max_memory: Some(cfg.decode_mem_limit_bytes) };
    let iso = decode_isolated_cancellable(&cfg.raw_cli, path, tmp, &DecodeOptions::default(), &limits, cancel).map_err(|e| from_raw(e, cfg))?;
    let image = read_f32(&iso.f32_path, iso.info.width, iso.info.height)?;
    Ok(DecodedSource { image, peak_memory_bytes: iso.peak_memory_bytes })
}

fn long_edge(img: &ImageBuf) -> u32 {
    img.width.max(img.height)
}

/// Thu nhỏ về cạnh dài `edge` (không phóng to).
pub(crate) fn shrink(img: &ImageBuf, edge: u32) -> Result<ImageBuf, Failure> {
    if long_edge(img) <= edge {
        return Ok(img.clone());
    }
    resize_linear(img, edge).map_err(|_| Failure::io("Không thu nhỏ được ảnh"))
}

pub(crate) fn write_atomic(dest: &Path, bytes: &[u8]) -> Result<(), Failure> {
    let mut tmp = dest.as_os_str().to_owned();
    tmp.push(".part");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, bytes).map_err(|_| Failure::io("Không ghi được tệp kết quả"))?;
    std::fs::rename(&tmp, dest).map_err(|_| {
        let _ = std::fs::remove_file(&tmp);
        Failure::io("Không ghi được tệp kết quả")
    })
}

pub fn process(cfg: &Config, user_id: &str, image_id: &str, stored_name: &str, job_id: &str, cancel: &AtomicBool) -> Result<Done, Failure> {
    let start = Instant::now();
    let raw = storage::original_path(cfg, user_id, image_id, stored_name);
    let tmp = storage::tmp_dir(cfg).join(job_id);
    std::fs::create_dir_all(&tmp).map_err(|_| Failure::io("Không tạo được thư mục tạm"))?;
    let _guard = TmpGuard(tmp.clone());
    let limits = Limits { timeout: Duration::from_secs(cfg.decode_timeout_seconds), max_memory: Some(cfg.decode_mem_limit_bytes) };

    let t = Instant::now();
    let is_raster = matches!(Path::new(stored_name).extension().and_then(|x| x.to_str()), Some("png" | "jpg"));
    let (full, info, peak_memory_bytes) = if is_raster {
        let bytes = std::fs::read(&raw).map_err(|_| Failure::io("Không đọc được tệp raster"))?;
        let image = raster::decode(&bytes, cfg.decode_mem_limit_bytes).map_err(|e| Failure { code: "RASTER_DECODE_FAILED", make: None, model: None, detail: e, cancelled: false })?;
        let info = edp_raw::RawInfo { make: String::new(), model: String::new(), iso: 0.0, shutter_s: 0.0, aperture: 0.0, focal_length_mm: 0.0, capture_time_unix: None, gps: None, width: image.width, height: image.height, orientation_flip: 0, wb_camera_mul: [1.0; 4], black_level: 0, white_level_data_max: 65535, white_level_max: 65535, cam_xyz: [[0.0; 3]; 4], decoder: stored_name.rsplit('.').next().unwrap_or("raster").to_string(), libraw_version: String::new(), saturated_fraction: 0.0, decode_params: String::new(), highlight_mode: String::new(), highlight_gain: 1.0 };
        (image, info, 0)
    } else {
        let iso = decode_isolated_cancellable(&cfg.raw_cli, &raw, &tmp, &DecodeOptions::default(), &limits, cancel).map_err(|e| from_raw(e, cfg))?;
        let image = read_f32(&iso.f32_path, iso.info.width, iso.info.height)?;
        (image, iso.info, iso.peak_memory_bytes)
    };
    let decode_ms = t.elapsed().as_millis();
    if cancel.load(Ordering::Relaxed) {
        return Err(Failure::cancelled());
    }

    let proxy_img = shrink(&full, PROXY_LONG_EDGE)?;
    drop(full);
    if cancel.load(Ordering::Relaxed) {
        return Err(Failure::cancelled());
    }
    let dir = storage::image_dir(cfg, user_id, image_id);
    write_atomic(&storage::proxy_path(cfg, user_id, image_id), &proxy::encode(&proxy_img))?;

    // thumbnail: phơi sáng tự động trên proxy, CPU tham chiếu của engine (không viết lại công thức màu ở đây)
    let ev = analyze(&proxy_img, &NormalizeParams::default()).map_err(|_| Failure::io("Không phân tích được ảnh"))?.exposure_ev;
    let thumb_src = shrink(&proxy_img, THUMB_LONG_EDGE)?;
    // `Recipe::default()` có version 0 (không hợp lệ); Recipe rỗng hợp lệ dựng từ JSON
    let mut recipe = Recipe::from_json("{}").map_err(|_| Failure::io("Không dựng được Recipe"))?;
    recipe.base.exposure = ev;
    let rendered = render_with(&recipe, None, &thumb_src, RenderOpts { scale: 1.0, output: OutputSpace::Srgb }).map_err(|e| Failure::io(&short("Không tạo được thumbnail", &e)))?;
    let webp = export(&rendered, &ExportMeta::default(), &ExportOptions { format: Format::webp(), color_space: ColorSpace::Srgb }).map_err(|e| Failure::io(&short("Không mã hóa được thumbnail", &format!("{e:?}"))))?;
    write_atomic(&dir.join("thumb.webp"), &webp)?;

    Ok(Done {
        info,
        proxy_width: proxy_img.width,
        proxy_height: proxy_img.height,
        decode_ms,
        elapsed_ms: start.elapsed().as_millis(),
        peak_memory_bytes,
    })
}
