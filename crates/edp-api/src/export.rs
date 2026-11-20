//! Xuất file (spec GĐ1d5d mục 4.1 đến 4.6): kiểm yêu cầu, xử lý một mục (tiến trình con `edp-auto render` có giới hạn, hủy được) và đóng gói ZIP.
//! Chạy đồng bộ trong `spawn_blocking`. Không bao giờ để đường dẫn tệp hay tên tệp RAW lọt vào thông điệp lỗi.
use crate::config::Config;
use crate::error::ApiError;
use crate::ingest::{Failure, TmpGuard};
use crate::store_exports::ItemRow;
use axum::http::StatusCode;
use edp_raw::{run_supervised, Limits, SupervisedError};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const MAX_EXPORT_IMAGES: usize = 100;

#[derive(Debug, Deserialize)]
pub struct ExportBody {
    pub image_ids: Vec<String>,
    pub format: String,
    pub color_space: Option<String>,
    pub max_long_edge: Option<i64>,
    pub quality: Option<i64>,
    pub cube: Option<bool>,
    pub cube_size: Option<i64>,
    /// Chỉ `exact` được hỗ trợ (chế độ xấp xỉ là d4).
    pub mode: Option<String>,
}

/// Cấu hình đã chuẩn hóa, lưu ở `export.config_json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExportConfig {
    pub format: String,
    pub color_space: String,
    pub max_long_edge: Option<u32>,
    pub quality: Option<u8>,
    pub cube: bool,
    pub cube_size: Option<u32>,
}

fn invalid(msg: &'static str) -> ApiError {
    ApiError::bad_request("EXPORT_INVALID", msg)
}

fn extension(format: &str) -> &'static str {
    match format {
        "jpeg" => "jpg",
        "png8" | "png16" => "png",
        "webp" => "webp",
        _ => "tif",
    }
}

/// Kiểm yêu cầu (spec 4.6): danh sách ảnh, định dạng, không gian màu và tổ hợp, kích thước, chất lượng, `.cube`.
pub fn validate(b: &ExportBody) -> Result<ExportConfig, ApiError> {
    if b.image_ids.is_empty() || b.image_ids.len() > MAX_EXPORT_IMAGES {
        return Err(invalid("image_ids phải có từ 1 đến 100 ảnh"));
    }
    let mut seen = std::collections::HashSet::new();
    if !b.image_ids.iter().all(|i| seen.insert(i.as_str())) {
        return Err(invalid("image_ids có ảnh trùng"));
    }
    if b.mode.as_deref().is_some_and(|m| m != "exact") {
        return Err(ApiError::bad_request("EXPORT_FORMAT_UNSUPPORTED", "Chỉ hỗ trợ chế độ xuất chính xác (exact)"));
    }
    let format = b.format.as_str();
    if matches!(format, "linear_dng" | "dng_xmp_cube") {
        return Err(ApiError::bad_request("EXPORT_FORMAT_UNSUPPORTED", "Định dạng này chưa được hỗ trợ"));
    }
    if !matches!(format, "jpeg" | "png8" | "png16" | "webp" | "tiff16") {
        return Err(invalid("format phải là jpeg, png8, png16, webp hoặc tiff16"));
    }
    let space = b.color_space.as_deref().unwrap_or("srgb");
    if !matches!(space, "srgb" | "display_p3" | "adobe_rgb" | "prophoto" | "rec2020") {
        return Err(invalid("color_space phải là srgb, display_p3, adobe_rgb, prophoto hoặc rec2020"));
    }
    let eight_bit = matches!(format, "jpeg" | "png8" | "webp");
    if eight_bit && !matches!(space, "srgb" | "display_p3" | "adobe_rgb") {
        return Err(ApiError::bad_request("EXPORT_INVALID_COLORSPACE", "Định dạng này chỉ nhận sRGB, Display P3 hoặc AdobeRGB"));
    }
    let max_long_edge = match b.max_long_edge {
        None => None,
        Some(n) if (64..=65535).contains(&n) => Some(n as u32),
        Some(_) => return Err(invalid("max_long_edge phải từ 64 đến 65535")),
    };
    let quality = match (b.quality, format) {
        (None, "jpeg") => Some(92),
        (None, "webp") => Some(90),
        (None, _) => None,
        (Some(q), "jpeg" | "webp") if (1..=100).contains(&q) => Some(q as u8),
        (Some(_), "jpeg" | "webp") => return Err(invalid("quality phải từ 1 đến 100")),
        (Some(_), _) => return Err(invalid("quality chỉ dùng cho jpeg và webp")),
    };
    let cube = b.cube.unwrap_or(false);
    let cube_size = match (cube, b.cube_size) {
        (false, None) => None,
        (false, Some(_)) => return Err(invalid("cube_size cần cube")),
        (true, None) => Some(33),
        (true, Some(n)) if (2..=65).contains(&n) => Some(n as u32),
        (true, Some(_)) => return Err(invalid("cube_size phải từ 2 đến 65")),
    };
    Ok(ExportConfig { format: format.to_string(), color_space: space.to_string(), max_long_edge, quality, cube, cube_size })
}

/// Tên không gian màu của `edp-auto`.
fn cli_space(space: &str) -> &'static str {
    match space {
        "display_p3" => "display-p3",
        "adobe_rgb" => "adobergb",
        "prophoto" => "prophoto",
        "rec2020" => "rec2020",
        _ => "srgb",
    }
}

/// Mã lỗi đã biết của `edp-auto render` (mã lạ thành `EXPORT_FAILED`).
fn known_code(code: &str) -> &'static str {
    match code {
        "EXPORT_TOO_LARGE" => "EXPORT_TOO_LARGE",
        "EXPORT_OOM" => "EXPORT_OOM",
        "EXPORT_INVALID_COLORSPACE" => "EXPORT_INVALID_COLORSPACE",
        "EXPORT_RECIPE_INVALID" => "EXPORT_RECIPE_INVALID",
        "RAW_UNSUPPORTED" => "RAW_UNSUPPORTED",
        "RAW_DECODE_LIMIT" => "RAW_DECODE_LIMIT",
        "GPU_UNAVAILABLE" => "GPU_UNAVAILABLE",
        "MODEL_UNAVAILABLE" => "MODEL_UNAVAILABLE",
        "EXPORT_MASK" => "EXPORT_MASK",
        "EXPORT_RENDER" => "EXPORT_RENDER",
        "EXPORT_CUBE" => "EXPORT_CUBE",
        "EXPORT_IO" => "EXPORT_IO",
        _ => "EXPORT_FAILED",
    }
}

/// Thông điệp cố định theo mã (không chứa đường dẫn hay tên tệp).
pub fn message(code: &str) -> &'static str {
    match code {
        "EXPORT_TOO_LARGE" => "Kích thước vượt giới hạn của định dạng; giảm kích thước rồi thử lại",
        "EXPORT_OOM" => "Hết bộ nhớ khi xuất; giảm kích thước rồi thử lại",
        "EXPORT_INVALID_COLORSPACE" => "Định dạng không nhận không gian màu đã chọn",
        "EXPORT_RECIPE_INVALID" => "Recipe không hợp lệ",
        "RAW_UNSUPPORTED" => "Không đọc được tệp RAW",
        "RAW_DECODE_LIMIT" => "Giải mã vượt giới hạn thời gian hoặc bộ nhớ",
        "GPU_UNAVAILABLE" => "Không dùng được GPU",
        "MODEL_UNAVAILABLE" => "Không nạp được mô hình mặt nạ",
        "EXPORT_MASK" => "Không tính được mặt nạ vùng",
        "EXPORT_RENDER" => "Lỗi khi render ảnh",
        "EXPORT_CUBE" => "Lỗi khi tạo tệp .cube",
        "EXPORT_TIMEOUT" => "Xuất vượt giới hạn thời gian",
        "EXPORT_IO" | "STORAGE_FULL" => "Không ghi được tệp xuất",
        _ => "Xuất thất bại",
    }
}

fn fail(code: &'static str) -> Failure {
    Failure { code, make: None, model: None, detail: message(code).to_string(), cancelled: false }
}

pub struct Done {
    /// `(tên cuối, kích thước)` của từng tệp.
    pub files: Vec<(String, u64)>,
    pub report_json: String,
    pub result_json: String,
}

/// Xử lý một mục xuất: ghi Recipe, chạy `edp-auto render`, rồi chuyển `out.*` thành `<stem>_edp.*` trong thư mục của mục.
#[allow(clippy::too_many_arguments)]
pub fn process(cfg: &Config, raw: &std::path::Path, item_dir: &std::path::Path, job_id: &str, stem: &str, recipe_json: &str, mask_ev: Option<f64>, ec: &ExportConfig, cancel: &AtomicBool) -> Result<Done, Failure> {
    let start = Instant::now();
    let tmp = crate::storage::tmp_dir(cfg).join(job_id);
    let out = tmp.join("out");
    std::fs::create_dir_all(&out).map_err(|_| fail("EXPORT_IO"))?;
    let _guard = TmpGuard(tmp.clone());
    let recipe_path = tmp.join("recipe.json");
    std::fs::write(&recipe_path, recipe_json).map_err(|_| fail("EXPORT_IO"))?;

    let mut cmd = Command::new(&cfg.auto_cli);
    cmd.arg("render").arg(raw).arg("--recipe").arg(&recipe_path).arg("--out").arg(&out);
    cmd.args(["--format", &ec.format, "--space", cli_space(&ec.color_space)]);
    if let Some(n) = ec.max_long_edge {
        cmd.args(["--max-long-edge", &n.to_string()]);
    }
    if let Some(q) = ec.quality {
        cmd.args([if ec.format == "webp" { "--webp-quality" } else { "--jpeg-quality" }, &q.to_string()]);
    }
    if ec.cube {
        cmd.arg("--cube").args(["--cube-size", &ec.cube_size.unwrap_or(33).to_string()]);
    }
    if let Some(ev) = mask_ev {
        cmd.args(["--mask-ev", &format!("{ev}")]);
    }
    let gib = (cfg.decode_mem_limit_bytes / (1024 * 1024 * 1024)).max(1);
    cmd.arg("--models").arg(&cfg.model_dir).arg("--raw-cli").arg(&cfg.raw_cli).arg("--tmp").arg(tmp.join("dec"));
    cmd.args(["--timeout-s", &cfg.decode_timeout_seconds.to_string(), "--max-memory-gb", &gib.to_string()]);

    let limits = Limits { timeout: Duration::from_secs(cfg.export_timeout_seconds), max_memory: Some(cfg.export_mem_limit_bytes) };
    let sup = match run_supervised(cmd, &limits, cancel) {
        Ok(s) => s,
        Err(SupervisedError::Cancelled) => return Err(Failure::cancelled()),
        Err(SupervisedError::Timeout) => return Err(fail("EXPORT_TIMEOUT")),
        Err(SupervisedError::Io(_)) => return Err(fail("EXPORT_IO")),
    };
    if cancel.load(Ordering::Relaxed) {
        return Err(Failure::cancelled());
    }
    let report: Option<Value> = std::fs::read(out.join("report.json")).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let ok = sup.status.success() && report.as_ref().is_some_and(|r| r["status"] == "ok");
    if !ok {
        let code = match &report {
            Some(r) if r["status"] == "failed" => known_code(r["error"]["code"].as_str().unwrap_or("")),
            // không có báo cáo: tiến trình chết giữa chừng; mã thoát của lỗi cấp phát (Rust abort khi cấp phát thất bại, hoặc hết bộ nhớ) là hết bộ nhớ
            _ => match sup.status.code().map(|c| c as u32) {
                Some(0xC000_0409) | Some(0xC000_0017) => "EXPORT_OOM",
                _ => "EXPORT_FAILED",
            },
        };
        tracing::warn!(code, exit = ?sup.status.code(), "edp-auto render thất bại");
        return Err(fail(code));
    }
    let report = report.expect("đã kiểm có báo cáo");
    std::fs::create_dir_all(item_dir).map_err(|_| fail("EXPORT_IO"))?;
    let ext = extension(&ec.format);
    let mut moves = vec![(format!("out.{ext}"), format!("{stem}_edp.{ext}"))];
    if ec.cube {
        moves.push(("out.cube".to_string(), format!("{stem}_edp.cube")));
        moves.push(("out.base.tif".to_string(), format!("{stem}_edp.base.tif")));
    }
    let mut files = Vec::new();
    for (from, to) in moves {
        let dest = item_dir.join(&to);
        std::fs::rename(out.join(&from), &dest).map_err(|_| fail("EXPORT_IO"))?;
        let size = std::fs::metadata(&dest).map(|m| m.len()).map_err(|_| fail("EXPORT_IO"))?;
        files.push((to, size));
    }
    let t = &report["timings"];
    let mut keep = report.clone();
    if let Some(o) = keep.as_object_mut() {
        o.remove("error");
        o.remove("status");
    }
    let elapsed_ms = start.elapsed().as_millis() as u64;
    let result = json!({
        "elapsed_ms": elapsed_ms,
        "decode_ms": (t["decode"].as_f64().unwrap_or(0.0) * 1000.0) as u64,
        "mask_ms": (t["mask"].as_f64().unwrap_or(0.0) * 1000.0) as u64,
        "render_ms": (t["render"].as_f64().unwrap_or(0.0) * 1000.0) as u64,
        "export_ms": (t["export"].as_f64().unwrap_or(0.0) * 1000.0) as u64,
        "peak_memory_bytes": sup.peak_memory_bytes,
        "decode_peak_memory_bytes": report["peak_memory_bytes"],
        "width": report["width"],
        "height": report["height"],
        "bytes": report["bytes"],
    });
    Ok(Done { files, report_json: keep.to_string(), result_json: result.to_string() })
}

/// Kết quả đóng gói của một gói xuất.
pub struct Packed {
    /// `done`, `partial` hoặc `failed`.
    pub status: &'static str,
    pub file_name: Option<String>,
    pub size_bytes: Option<i64>,
}

fn item_files(i: &ItemRow) -> Vec<(String, u64)> {
    i.files_json.as_deref().and_then(|s| serde_json::from_str::<Vec<Value>>(s).ok()).unwrap_or_default().iter().filter_map(|f| Some((f["name"].as_str()?.to_string(), f["size_bytes"].as_u64()?))).collect()
}

/// Đóng gói (spec 4.5): không mục nào thành công thì `failed`; mọi mục thành công và đúng một tệp thì dùng thẳng tệp đó; còn lại ghi `package.zip`
/// gồm các tệp thành công và `export_report.json`. Lỗi ghi tệp trả `Err` (gói thành `failed`).
pub fn pack(cfg: &Config, user_id: &str, export_id: &str, config_json: &str, created_at: &str, now: &str, items: &[ItemRow]) -> Result<Packed, std::io::Error> {
    let done: Vec<&ItemRow> = items.iter().filter(|i| i.status == "done").collect();
    if done.is_empty() {
        return Ok(Packed { status: "failed", file_name: None, size_bytes: None });
    }
    let all_ok = done.len() == items.len();
    let files: Vec<(&ItemRow, (String, u64))> = done.iter().flat_map(|i| item_files(i).into_iter().map(move |f| (*i, f))).collect();
    if all_ok && files.len() == 1 {
        let (_, (name, size)) = &files[0];
        return Ok(Packed { status: "done", file_name: Some(name.clone()), size_bytes: Some(*size as i64) });
    }
    let dir = crate::storage::export_dir(cfg, user_id, export_id);
    std::fs::create_dir_all(&dir)?;
    let zip_path = crate::storage::export_zip_path(cfg, user_id, export_id);
    let part = dir.join("package.zip.part");
    {
        let file = std::fs::File::create(&part)?;
        let mut zw = zip::ZipWriter::new(std::io::BufWriter::new(file));
        let big = |size: u64| zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).large_file(size >= 0xFFFF_FFFF);
        for (item, (name, size)) in &files {
            zw.start_file(name.as_str(), big(*size)).map_err(std::io::Error::other)?;
            let mut src = std::fs::File::open(crate::storage::export_item_dir(cfg, user_id, export_id, &item.image_id).join(name))?;
            std::io::copy(&mut src, &mut zw)?;
        }
        let report = json!({
            "export_id": export_id,
            "created_at": created_at,
            "config": serde_json::from_str::<Value>(config_json).unwrap_or(Value::Null),
            "items": items.iter().map(|i| json!({
                "filename": i.filename,
                "recipe_revision": i.recipe_revision,
                "status": i.status,
                "error": i.error_code.as_ref().map(|c| json!({"code": c, "message": message(c)})),
                "files": item_files(i).iter().map(|(n, s)| json!({"name": n, "size_bytes": s})).collect::<Vec<_>>(),
                "report": i.report_json.as_deref().and_then(|s| serde_json::from_str::<Value>(s).ok()),
            })).collect::<Vec<_>>(),
        });
        zw.start_file("export_report.json", big(0)).map_err(std::io::Error::other)?;
        zw.write_all(serde_json::to_string_pretty(&report).unwrap_or_default().as_bytes())?;
        zw.finish().map_err(std::io::Error::other)?.flush()?;
    }
    std::fs::rename(&part, &zip_path)?;
    let size = std::fs::metadata(&zip_path)?.len() as i64;
    let date: String = now.chars().take(10).filter(|c| *c != '-').collect();
    let short: String = export_id.chars().take(8).collect();
    Ok(Packed { status: if all_ok { "done" } else { "partial" }, file_name: Some(format!("edp-export-{date}-{short}.zip")), size_bytes: Some(size) })
}

/// Đường tệp để tải: `package.zip` nếu có, ngược lại tệp duy nhất của mục thành công đầu tiên có tên `file_name`.
pub fn download_path(cfg: &Config, user_id: &str, export_id: &str, file_name: &str, items: &[ItemRow]) -> Option<PathBuf> {
    let zip = crate::storage::export_zip_path(cfg, user_id, export_id);
    if file_name.ends_with(".zip") && zip.is_file() {
        return Some(zip);
    }
    items.iter().filter(|i| i.status == "done").find_map(|i| {
        let p = crate::storage::export_item_dir(cfg, user_id, export_id, &i.image_id).join(file_name);
        p.is_file().then_some(p)
    })
}

pub fn content_type(file_name: &str) -> &'static str {
    match file_name.rsplit('.').next().unwrap_or("") {
        "jpg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "tif" => "image/tiff",
        "zip" => "application/zip",
        "cube" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

pub fn conflict(code: &'static str, msg: &'static str) -> ApiError {
    ApiError::new(StatusCode::CONFLICT, code, msg)
}
