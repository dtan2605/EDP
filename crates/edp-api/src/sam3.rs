//! Cầu nối SAM 3 local của CR-012.
//!
//! Rust quản lý hợp đồng, tệp tạm và chuẩn hóa mask. SAM 3 chạy trong worker
//! Python local; ảnh không được gửi qua mạng.

use crate::config::Config;
use base64::Engine as _;
use edp_core::{ImageBuf, Mask};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Chỉ một worker SAM 3 chạy cùng lúc: mỗi tiến trình nạp checkpoint 3,45 GB
/// vào RAM, nên hai yêu cầu song song cần gần 9 GB và làm chết máy 24 GB còn
/// ít bộ nhớ ảo. Yêu cầu thứ hai chờ yêu cầu trước xong. Đề xuất của trợ lý,
/// 2026-12-06.
static SAM3_SLOT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);


#[derive(Debug)]
pub struct ObjectMask {
    pub score: f32,
    pub box_xyxy: [f32; 4],
    pub mask: Mask,
}

const CACHE_MAGIC: &[u8; 7] = b"EDPSAM3";
const CACHE_VERSION: u32 = 1;

fn cache_name(semantic: &str, model: &std::path::Path) -> String {
    let model_size = std::fs::metadata(model).map(|m| m.len()).unwrap_or(0);
    let mut h = Sha256::new();
    h.update(semantic.as_bytes());
    h.update(model_size.to_le_bytes());
    let digest = h.finalize();
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    format!("sam3-v{CACHE_VERSION}-{hex}.mask")
}

/// Khóa đệm theo ảnh + semantic + checkpoint + dấu vân tay của proxy.
///
/// Trước 2026-12-06 khóa còn có `revision` của Recipe, nên mỗi lần Editor tự
/// lưu (sinh revision mới) là object mask vừa sinh bị coi như mất: Editor báo
/// "area layers could not be loaded" và không vẽ được ảnh (mask chỉ phụ thuộc
/// pixel proxy + câu prompt + checkpoint, không phụ thuộc revision).
pub fn cache_path(config: &Config, user_id: &str, image_id: &str, semantic: &str) -> Result<PathBuf, String> {
    let model = config.sam3_model.as_ref().ok_or_else(|| "SAM3 chưa cấu hình model để tạo cache key".to_string())?;
    let tag = proxy_tag(config, user_id, image_id);
    Ok(crate::storage::cache_dir(config, user_id, image_id).join(format!("object-{tag}-{}", cache_name(semantic, model))))
}

/// Dấu vân tay của proxy (độ dài + giờ sửa). Nhập lại/giải mã lại cùng một
/// image id mà proxy đổi thì mask cũ không được dùng.
fn proxy_tag(config: &Config, user_id: &str, image_id: &str) -> String {
    let path = crate::storage::proxy_path(config, user_id, image_id);
    match std::fs::metadata(&path) {
        Ok(m) => {
            let modified = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_nanos()).unwrap_or(0);
            format!("p{:x}-{modified:x}", m.len())
        }
        Err(_) => "pnone".to_string(),
    }
}

/// Đệm của bản trước (khóa theo revision): `object-r<revision>-<tên>`.
/// Chỉ đọc khi chưa có đệm theo proxy, để ảnh đã sinh mask không phải chạy lại SAM 3.
fn legacy_cache_path(config: &Config, user_id: &str, image_id: &str, semantic: &str) -> Option<PathBuf> {
    let model = config.sam3_model.as_ref()?;
    let suffix = cache_name(semantic, model);
    let dir = crate::storage::cache_dir(config, user_id, image_id);
    for entry in std::fs::read_dir(&dir).ok()?.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("object-r") && name.ends_with(&suffix) {
            return Some(entry.path());
        }
    }
    None
}

/// Đường dẫn đọc/ghi thật: đệm theo proxy, hoặc đệm cũ theo revision (đổi tên
/// sang khóa mới để lần sau đọc thẳng).
fn resolve_cache_path(config: &Config, user_id: &str, image_id: &str, semantic: &str) -> Result<PathBuf, String> {
    let path = cache_path(config, user_id, image_id, semantic)?;
    if path.exists() { return Ok(path); }
    if let Some(legacy) = legacy_cache_path(config, user_id, image_id, semantic) {
        match std::fs::rename(&legacy, &path) {
            Ok(()) => return Ok(path),
            // một yêu cầu song song đã đổi tên trước
            Err(_) if path.exists() => return Ok(path),
            Err(_) => return Ok(legacy),
        }
    }
    Ok(path)
}

fn load_cache(path: &std::path::Path) -> Result<Vec<ObjectMask>, String> {
    let bytes = std::fs::read(path).map_err(|_| "không đọc được cache SAM3".to_string())?;
    if bytes.len() < 7 + 4 + 4 + 4 + 4 || &bytes[..7] != CACHE_MAGIC {
        return Err("cache SAM3 không hợp lệ".into());
    }
    let u32_at = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
    if u32_at(7) != CACHE_VERSION { return Err("cache SAM3 sai version".into()); }
    let (w, h, count) = (u32_at(11), u32_at(15), u32_at(19));
    let n = w as usize * h as usize;
    let stride = 4 * 4 + 4 + n;
    if count > 64 || bytes.len() != 23 + count as usize * stride { return Err("cache SAM3 sai kích thước".into()); }
    let mut at = 23;
    let mut out = Vec::new();
    for _ in 0..count {
        let mut b = [0f32; 4];
        for v in &mut b { *v = f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()); at += 4; }
        let score = f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()); at += 4;
        let data = bytes[at..at + n].iter().map(|v| *v as f32 / 255.0).collect(); at += n;
        out.push(ObjectMask { score, box_xyxy: b, mask: Mask::new(w, h, data)? });
    }
    Ok(out)
}

pub fn cached_mask(config: &Config, user_id: &str, image_id: &str, semantic: &str) -> Result<Option<Mask>, String> {
    let path = resolve_cache_path(config, user_id, image_id, semantic)?;
    let items = match load_cache(&path) {
        Ok(items) => items,
        Err(_error) if !path.exists() => return Ok(None),
        Err(error) => return Err(format!("{}: {}", error, path.display())),
    };
    let Some(first) = items.first() else { return Ok(None) };
    let (width, height, len) = (first.mask.width, first.mask.height, first.mask.data.len());
    let mut data = vec![0.0f32; len];
    for item in items {
        if item.mask.width != width || item.mask.height != height { return Err("cache SAM3 có mask khác kích thước".into()); }
        for (a, b) in data.iter_mut().zip(item.mask.data) { *a = a.max(b); }
    }
    Ok(Some(Mask::new(width, height, data)?))
}

fn save_cache(path: &std::path::Path, masks: &[ObjectMask]) -> Result<(), String> {
    let Some(first) = masks.first() else { return Err("SAM3 không tạo được mask phù hợp với prompt".into()) };
    if masks.iter().any(|m| m.mask.width != first.mask.width || m.mask.height != first.mask.height) { return Err("SAM3 cache có mask khác kích thước".into()); }
    let n = first.mask.width as usize * first.mask.height as usize;
    let mut out = Vec::with_capacity(23 + masks.len() * (20 + n));
    out.extend_from_slice(CACHE_MAGIC); out.extend_from_slice(&CACHE_VERSION.to_le_bytes());
    out.extend_from_slice(&first.mask.width.to_le_bytes()); out.extend_from_slice(&first.mask.height.to_le_bytes()); out.extend_from_slice(&(masks.len() as u32).to_le_bytes());
    for m in masks {
        for v in m.box_xyxy { out.extend_from_slice(&v.to_le_bytes()); }
        out.extend_from_slice(&m.score.to_le_bytes());
        out.extend(m.mask.data.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8));
    }
    let tmp = path.with_extension("tmp");
    std::fs::create_dir_all(path.parent().ok_or_else(|| "cache path không hợp lệ".to_string())?).map_err(|_| "không tạo được thư mục cache SAM3".to_string())?;
    std::fs::write(&tmp, out).map_err(|_| "không ghi được cache SAM3".to_string())?;
    std::fs::rename(tmp, path).map_err(|_| "không hoàn tất cache SAM3".to_string())
}

fn temp_path(suffix: &str) -> PathBuf {
    let n = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    std::env::temp_dir().join(format!("edp-sam3-{}-{n}.{suffix}", std::process::id()))
}

fn decode_mask(encoded: &str) -> Result<Mask, String> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(encoded).map_err(|_| "SAM3 trả mask base64 không hợp lệ".to_string())?;
    let decoder = png::Decoder::new(Cursor::new(bytes));
    let mut reader = decoder.read_info().map_err(|e| format!("không đọc được PNG mask SAM3: {e}"))?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or_else(|| "PNG mask SAM3 thiếu kích thước output".to_string())?];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("không giải mã được PNG mask SAM3: {e}"))?;
    if info.color_type != png::ColorType::Grayscale || info.bit_depth != png::BitDepth::Eight {
        return Err("SAM3 trả mask không phải grayscale 8-bit".into());
    }
    let data = buf[..info.buffer_size()].iter().map(|v| *v as f32 / 255.0).collect();
    Mask::new(info.width, info.height, data)
}

fn parse_response(stdout: &[u8]) -> Result<Vec<ObjectMask>, String> {
    let value: Value = serde_json::from_slice(stdout).map_err(|_| "SAM3 trả response không phải JSON".to_string())?;
    if value.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(value.get("error").and_then(Value::as_str).unwrap_or("SAM3 worker thất bại").to_string());
    }
    let mut out = Vec::new();
    for item in value.get("items").and_then(Value::as_array).cloned().unwrap_or_default() {
        let score = item.get("score").and_then(Value::as_f64).unwrap_or(0.0) as f32;
        let b = item.get("box").and_then(Value::as_array).ok_or_else(|| "SAM3 thiếu box".to_string())?;
        if b.len() != 4 { return Err("SAM3 box không đủ 4 tọa độ".into()); }
        let box_xyxy = [0, 1, 2, 3].map(|i| b[i].as_f64().unwrap_or(0.0) as f32);
        let encoded = item.get("mask_png_base64").and_then(Value::as_str).ok_or_else(|| "SAM3 thiếu mask".to_string())?;
        out.push(ObjectMask { score, box_xyxy, mask: decode_mask(encoded)? });
    }
    Ok(out)
}

/// Phần cuối stderr của worker, đủ để hiện lỗi mà không đổ hàng megabyte vào
/// thông báo trên giao diện. Cắt theo ký tự để không vỡ UTF-8.
fn tail(text: &str) -> String {
    let trimmed = text.trim();
    let mut chars: Vec<char> = trimmed.chars().rev().take(800).collect();
    chars.reverse();
    format!(": {}", chars.into_iter().collect::<String>())
}

fn run(config: &Config, image: &ImageBuf, prompt: &str) -> Result<Vec<ObjectMask>, String> {
    let python = config.sam3_python.as_ref().ok_or_else(|| "SAM3 chưa cấu hình EDP_SAM3_PYTHON".to_string())?;
    let worker = config.sam3_worker.as_ref().ok_or_else(|| "SAM3 chưa cấu hình EDP_SAM3_WORKER".to_string())?;
    let model = config.sam3_model.as_ref().ok_or_else(|| "SAM3 chưa cấu hình EDP_SAM3_MODEL".to_string())?;
    if !python.is_file() || !worker.is_file() || !model.is_file() {
        return Err("SAM3 thiếu Python, worker hoặc checkpoint local".into());
    }
    let image_path = temp_path("jpg");
    std::fs::write(&image_path, crate::preview::jpeg(image)?).map_err(|_| "không ghi được ảnh tạm cho SAM3".to_string())?;
    let request = serde_json::json!({ "image_path": image_path, "prompt": prompt });
    let mut command = Command::new(python);
    command.arg(worker).env("EDP_SAM3_MODEL", model).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().map_err(|e| format!("không khởi động được SAM3: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(serde_json::to_string(&request).map_err(|_| "không tạo được request SAM3".to_string())?.as_bytes()).map_err(|_| "không ghi request SAM3".to_string())?;
        stdin.write_all(b"\n").map_err(|_| "không kết thúc request SAM3".to_string())?;
    }
    // Đọc hai luồng song song: worker in cảnh báo ra stderr trong lúc nạp model,
    // nếu không đọc thì ống đầy và tiến trình con đứng.
    let mut out_pipe = child.stdout.take().ok_or_else(|| "SAM3 thiếu stdout".to_string())?;
    let mut err_pipe = child.stderr.take().ok_or_else(|| "SAM3 thiếu stderr".to_string())?;
    let out_reader = std::thread::spawn(move || { let mut s = String::new(); let _ = out_pipe.read_to_string(&mut s); s });
    let err_reader = std::thread::spawn(move || { let mut s = String::new(); let _ = err_pipe.read_to_string(&mut s); s });
    let deadline = Instant::now() + Duration::from_secs(config.sam3_timeout_seconds);
    let status = loop {
        match child.try_wait().map_err(|e| format!("SAM3 worker không kiểm tra được trạng thái: {e}"))? {
            Some(status) => break status,
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                let stderr = err_reader.join().unwrap_or_default();
                let _ = out_reader.join();
                let _ = std::fs::remove_file(&image_path);
                return Err(format!("SAM3 quá thời gian {} giây{}", config.sam3_timeout_seconds, tail(&stderr)));
            }
            None => std::thread::sleep(Duration::from_millis(200)),
        }
    };
    let stdout = out_reader.join().unwrap_or_default();
    let stderr = err_reader.join().unwrap_or_default();
    let _ = std::fs::remove_file(&image_path);
    if !status.success() {
        return Err(format!("SAM3 worker thoát lỗi{}", tail(&stderr)));
    }
    parse_response(stdout.as_bytes())
}

pub async fn segment(config: Config, image: ImageBuf, prompt: String) -> Result<Vec<ObjectMask>, String> {
    let _slot = SAM3_SLOT.acquire().await.map_err(|_| "SAM3 đang bận".to_string())?;
    tokio::task::spawn_blocking(move || run(&config, &image, &prompt)).await.map_err(|e| format!("SAM3 task lỗi: {e}"))?
}

pub async fn segment_cached(config: Config, image: ImageBuf, user_id: String, image_id: String, semantic: String, prompt: String) -> Result<(Vec<ObjectMask>, bool), String> {
    let path = resolve_cache_path(&config, &user_id, &image_id, &semantic)?;
    if let Ok(masks) = load_cache(&path) { return Ok((masks, true)); }
    let _slot = SAM3_SLOT.acquire().await.map_err(|_| "SAM3 đang bận".to_string())?;
    let prompt_shown = prompt.clone();
    let masks = tokio::task::spawn_blocking({
        let config = config.clone();
        move || run(&config, &image, &prompt)
    }).await.map_err(|e| format!("SAM3 task lỗi: {e}"))??;
    if masks.is_empty() {
        // SAM 3 dùng tokenizer CLIP (tiếng Anh) và chỉ nhận cụm danh từ; câu
        // tiếng Việt hoặc câu dài trả 0 mask. Nói rõ đã tìm cụm nào.
        return Err(format!("SAM3 không tìm thấy \"{prompt_shown}\" trong ảnh; thử tên đối tượng bằng tiếng Anh, ví dụ \"red car\""));
    }
    save_cache(&path, &masks)?;
    Ok((masks, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_round_trip_preserves_mask_metadata() {
        let path = std::env::temp_dir().join(format!("edp-sam3-test-{}.mask", std::process::id()));
        let mask = Mask::new(2, 1, vec![0.0, 1.0]).unwrap();
        let input = vec![ObjectMask { score: 0.75, box_xyxy: [1.0, 2.0, 3.0, 4.0], mask }];
        save_cache(&path, &input).unwrap();
        let output = load_cache(&path).unwrap();
        assert_eq!(output.len(), 1);
        assert_eq!(output[0].box_xyxy, [1.0, 2.0, 3.0, 4.0]);
        assert!((output[0].score - 0.75).abs() < 1e-6);
        assert_eq!(output[0].mask.data, vec![0.0, 1.0]);
        let _ = std::fs::remove_file(path);
    }

    /// Đệm object mask không phụ thuộc revision (Editor tự lưu sinh revision mới) và
    /// đệm cũ khóa theo revision được đổi tên sang khóa mới khi đọc.
    #[test]
    fn object_cache_ignores_revision_and_migrates_legacy() {
        let dir = std::env::temp_dir().join(format!(
            "edp-sam3-cache-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let data = dir.join("data");
        let cfg = Config::from_lookup(|k| match k {
            "EDP_DATA_DIR" => Some(data.to_string_lossy().into_owned()),
            "EDP_SAM3_MODEL" => Some(dir.join("model.pt").to_string_lossy().into_owned()),
            _ => None,
        })
        .unwrap();
        let (user, image) = ("u", "i");
        let cache = crate::storage::cache_dir(&cfg, user, image);
        std::fs::create_dir_all(&cache).unwrap();
        let proxy = crate::storage::proxy_path(&cfg, user, image);
        std::fs::write(&proxy, b"proxy").unwrap();
        // đệm của bản trước: tên có revision
        let model = cfg.sam3_model.clone().unwrap();
        let legacy = cache.join(format!("object-r50-{}", cache_name("red car", &model)));
        let mask = Mask::new(2, 1, vec![0.5, 1.0]).unwrap();
        save_cache(&legacy, &[ObjectMask { score: 0.9, box_xyxy: [0.0, 0.0, 1.0, 1.0], mask }]).unwrap();
        // đọc không truyền revision: thấy mask cũ và đệm được đổi tên
        let got = cached_mask(&cfg, user, image, "red car").unwrap().unwrap();
        assert_eq!((got.width, got.height), (2, 1));
        assert!(!legacy.exists());
        assert!(cache_path(&cfg, user, image, "red car").unwrap().exists());
        // khóa không đổi giữa các revision: đọc lại vẫn thấy
        assert!(cached_mask(&cfg, user, image, "red car").unwrap().is_some());
        let _ = std::fs::remove_dir_all(dir);
    }
}
