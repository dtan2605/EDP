//! Cấu hình từ biến môi trường `EDP_*` (spec d5a mục 4.3, d5b mục 4.2). Giá trị sai trả lỗi rõ ràng; `main` thoát mã 2.
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub bind: SocketAddr,
    pub cookie_secure: bool,
    pub db_path: PathBuf,
    pub data_dir: PathBuf,
    pub session_idle_seconds: i64,
    pub audit_retention_days: i64,
    pub log_level: String,
    /// Kích thước tối đa một tệp RAW (byte). Mặc định 200 MiB (chủ dự án chốt, GĐ1d5b).
    pub max_upload_bytes: u64,
    /// Hạn mức RAW gốc mỗi người dùng thường (byte). Mặc định 5 GiB; quản trị không giới hạn; `user.quota_bytes` riêng ưu tiên.
    pub user_quota_bytes: u64,
    /// Số job giải mã (`ingest` và `auto_edit` cộng lại) chạy song song (đề xuất của trợ lý). GĐ1d5c: đổi tên từ `EDP_MAX_INGEST_JOBS`.
    pub max_decode_jobs: usize,
    /// Đường dẫn `edp-raw-cli.exe`; mặc định nằm cạnh tệp chạy `edp-api`.
    pub raw_cli: PathBuf,
    /// Thư mục chứa mô hình mặt nạ (`selfie_multiclass_256x256.onnx`); mặc định `models` cạnh tệp chạy `edp-api` (GĐ1d5c).
    pub model_dir: PathBuf,
    pub decode_timeout_seconds: u64,
    pub decode_mem_limit_bytes: u64,
    /// Đường dẫn `edp-auto.exe` (chế độ `render` và `probe`); mặc định nằm cạnh tệp chạy `edp-api` (GĐ1d5d).
    pub auto_cli: PathBuf,
    /// Số job `export` chạy cùng lúc (mỗi job còn chiếm một chỗ của `max_decode_jobs`); đề xuất của trợ lý.
    pub max_gpu_jobs: usize,
    /// Hạn tệp xuất (giây); mặc định 7 ngày (FR-031).
    pub export_ttl_seconds: i64,
    pub export_timeout_seconds: u64,
    pub export_mem_limit_bytes: u64,
    /// Thư mục giao diện web đã build (`web/dist`; GĐ1d6a). Không tồn tại thì chỉ chạy API.
    pub web_dir: PathBuf,
    /// Số lần render xem trước (CPU) chạy cùng lúc (GĐ1d6b); đề xuất của trợ lý.
    pub max_preview_jobs: usize,
}

fn default_auto_cli() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("edp-auto.exe"))).unwrap_or_else(|| PathBuf::from("edp-auto.exe"))
}

fn default_model_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("models"))).unwrap_or_else(|| PathBuf::from("models"))
}

fn default_raw_cli() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("edp-raw-cli.exe"))).unwrap_or_else(|| PathBuf::from("edp-raw-cli.exe"))
}

impl Config {
    pub fn from_env() -> Result<Config, String> {
        Config::from_lookup(|k| std::env::var(k).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Config, String> {
        let bind = get("EDP_BIND").unwrap_or_else(|| "127.0.0.1:8080".into());
        let bind: SocketAddr = bind.parse().map_err(|_| format!("EDP_BIND không phải địa chỉ:cổng hợp lệ: {bind}"))?;
        let cookie_secure = match get("EDP_COOKIE_SECURE").as_deref() {
            None | Some("false") | Some("0") => false,
            Some("true") | Some("1") => true,
            Some(v) => return Err(format!("EDP_COOKIE_SECURE chỉ nhận true hoặc false: {v}")),
        };
        let data_dir = PathBuf::from(get("EDP_DATA_DIR").unwrap_or_else(|| "data".into()));
        let db_path = get("EDP_DB_PATH").map(PathBuf::from).unwrap_or_else(|| data_dir.join("edp.sqlite"));
        let positive = |name: &str, default: i64| -> Result<i64, String> {
            match get(name) {
                None => Ok(default),
                Some(v) => v.parse::<i64>().ok().filter(|n| *n > 0).ok_or_else(|| format!("{name} phải là số nguyên dương: {v}")),
            }
        };
        let positive_u64 = |name: &str, default: u64| -> Result<u64, String> { positive(name, default as i64).map(|n| n as u64) };
        Ok(Config {
            bind,
            cookie_secure,
            db_path,
            data_dir,
            session_idle_seconds: positive("EDP_SESSION_IDLE_SECONDS", 28800)?,
            audit_retention_days: positive("EDP_AUDIT_RETENTION_DAYS", 90)?,
            log_level: get("EDP_LOG_LEVEL").unwrap_or_else(|| "info".into()),
            max_upload_bytes: positive_u64("EDP_MAX_UPLOAD_BYTES", 200 * 1024 * 1024)?,
            user_quota_bytes: positive_u64("EDP_USER_QUOTA_BYTES", 5 * 1024 * 1024 * 1024)?,
            max_decode_jobs: positive("EDP_MAX_DECODE_JOBS", 2)? as usize,
            raw_cli: get("EDP_RAW_CLI").map(PathBuf::from).unwrap_or_else(default_raw_cli),
            model_dir: get("EDP_MODEL_DIR").map(PathBuf::from).unwrap_or_else(default_model_dir),
            decode_timeout_seconds: positive_u64("EDP_DECODE_TIMEOUT_SECONDS", 600)?,
            decode_mem_limit_bytes: positive_u64("EDP_DECODE_MEM_LIMIT_BYTES", 12 * 1024 * 1024 * 1024)?,
            auto_cli: get("EDP_AUTO_CLI").map(PathBuf::from).unwrap_or_else(default_auto_cli),
            max_gpu_jobs: positive("EDP_MAX_GPU_JOBS", 1)? as usize,
            export_ttl_seconds: positive("EDP_EXPORT_TTL_SECONDS", 7 * 24 * 3600)?,
            export_timeout_seconds: positive_u64("EDP_EXPORT_TIMEOUT_SECONDS", 900)?,
            export_mem_limit_bytes: positive_u64("EDP_EXPORT_MEM_LIMIT_BYTES", 12 * 1024 * 1024 * 1024)?,
            web_dir: get("EDP_WEB_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("web/dist")),
            max_preview_jobs: positive("EDP_MAX_PREVIEW_JOBS", 2)? as usize,
        })
    }
}
