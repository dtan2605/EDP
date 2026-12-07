//! Cấu hình từ biến môi trường `EDP_*` (spec d5a mục 4.3, d5b mục 4.2, d23 mục 7). Giá trị sai trả lỗi rõ ràng; `main` thoát mã 2.
use base64::Engine as _;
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
    /// `llama-server` (GĐ1d7b); thiếu thì tạo chủ đề từ mô tả trả 503 `LLM_UNAVAILABLE`, mọi chức năng khác chạy như cũ.
    pub llama_server: Option<PathBuf>,
    pub llm_model: Option<PathBuf>,
    /// `127.0.0.1:cổng` của một `llama-server` đã chạy sẵn (test và gỡ lỗi; không khởi động tiến trình, không kiểm băm).
    pub llm_base_url: Option<String>,
    pub llm_ngl: i64,
    pub llm_ctx: i64,
    pub llm_timeout_seconds: u64,
    /// Số giây rỗi trước khi dừng `llama-server` chạy sẵn (GĐ1d10d); mặc định 300.
    pub llm_idle_seconds: u64,
    /// Mô hình thị giác `Qwen3VL-4B-Instruct-Q4_K_M.gguf` (GĐ1d18, spike S-16); thiếu cùng `EDP_LLAMA_SERVER` thì mô tả ảnh tắt (không lỗi).
    pub vlm_model: Option<PathBuf>,
    /// Bộ chiếu thị giác `mmproj-Qwen3VL-4B-Instruct-Q8_0.gguf` (GĐ1d18); phải đi cùng `vlm_model`.
    pub vlm_mmproj: Option<PathBuf>,
    /// Worker SAM 3 local và checkpoint text-to-instance-mask (CR-012).
    pub sam3_python: Option<PathBuf>,
    pub sam3_worker: Option<PathBuf>,
    pub sam3_model: Option<PathBuf>,
    /// Số giây tối đa một lần chạy worker SAM 3 (mặc định 900): trên CPU mỗi
    /// yêu cầu nạp lại checkpoint 3,45 GB nên mất khoảng 7 phút; quá hạn thì
    /// giết tiến trình để không giữ chỗ chạy mãi. Đề xuất của trợ lý, 2026-12-06.
    pub sam3_timeout_seconds: u64,
    /// Dịch cụm đối tượng sang tiếng Anh bằng mô hình ngôn ngữ cục bộ trước khi
    /// gọi SAM 3 (mặc định bật): SAM 3 chỉ hiểu cụm danh từ tiếng Anh, câu tiếng
    /// Việt trả 0 mask. Tắt bằng `EDP_SAM3_TRANSLATE=false`. Đề xuất của trợ lý,
    /// 2026-12-06, theo yêu cầu của chủ dự án.
    pub sam3_translate: bool,
    /// Phiên bản prompt và schema chế độ AI: 1 (chỉ thanh), 2 (thêm `effects`), 3 (20 mẫu, GĐ1d10d), 4 (báo cáo ảnh, GĐ1d11a), 5 (thêm mẫu `backlight`, GĐ1d12) hoặc 6 (thêm `shafts`, `dapple`, `window`). Mặc định xem `DEFAULT_AI_EDIT_PROMPT_VERSION`.
    pub ai_edit_prompt_version: u8,
    /// GĐ1d23 (CR-008): khóa ký JWT HS256, 32 byte. `None` = endpoint `token*` trả 503 `AUTH_NOT_CONFIGURED`.
    pub jwt_key: Option<Vec<u8>>,
    pub jwt_access_seconds: i64,
    pub jwt_refresh_days: i64,
    /// Khóa mã hóa secret TOTP (32 byte). `None` = endpoint MFA trả 503 `AUTH_NOT_CONFIGURED`.
    pub mfa_key: Option<Vec<u8>>,
    pub mfa_ticket_seconds: i64,
    pub invite_ttl_hours: i64,
    pub invite_max_pending: i64,
    /// Gốc liên kết lời mời; không lấy từ tiêu đề `Host` (spec 7).
    pub public_base_url: String,
    /// `EDP_SMTP_URL` (bí mật) và `EDP_SMTP_FROM`; phải đi cùng nhau.
    pub smtp_url: Option<String>,
    pub smtp_from: Option<String>,
    pub smtp_timeout_seconds: u64,
    pub rate_auth_per_minute: u32,
    pub rate_write_per_minute: u32,
    pub rate_ai_per_minute: u32,
    pub rate_export_per_minute: u32,
    /// Chỉ dùng cho test (spec 5); ghi cảnh báo lúc khởi động.
    pub rate_limit_disabled: bool,
}

/// Mặc định phiên bản prompt chế độ AI: 2 (GĐ1d10c, vượt cổng: bộ test cũ 36/42, trung tính 5/5 cộng t29, không tiêm lệnh nào thực hiện).
/// GĐ1d10d: 3 sau khi bộ v3 dev đạt 28/30 (vòng 2) và bộ v2 dev dưới prompt v3 đạt cũ 13/14, hiệu ứng 11/12 (v2: 12/14, 11/12).
/// GĐ1d11a: 4 (báo cáo ảnh và `reason`), xem `ai_edit::request_body_v4`.
/// GĐ1d12: 5 (thêm mẫu `backlight`), xem `ai_edit::request_body_report`.
/// GĐ1d14: 6 (thêm `shafts`, `dapple`, `window`). Kiểm hồi quy bằng mô hình thật 2026-11-25: bộ giữ lại 12/12 (v5 3/12),
/// `blind2` 31/40 (v5 34/40; một ca là thay đổi có chủ đích `rays` → `shafts`). Đặt `EDP_AI_EDIT_PROMPT_VERSION=5` để quay lại.
pub const DEFAULT_AI_EDIT_PROMPT_VERSION: u8 = 6;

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
        let non_negative = |name: &str, default: i64| -> Result<i64, String> {
            match get(name) {
                None => Ok(default),
                Some(v) => v.parse::<i64>().ok().filter(|n| *n >= 0).ok_or_else(|| format!("{name} phải là số nguyên không âm: {v}")),
            }
        };
        let flag = |name: &str, default: bool| -> Result<bool, String> {
            match get(name).as_deref() {
                None => Ok(default),
                Some("true") | Some("1") => Ok(true),
                Some("false") | Some("0") => Ok(false),
                Some(v) => Err(format!("{name} chỉ nhận true hoặc false: {v}")),
            }
        };
        // GĐ1d23: khóa bí mật 32 byte, base64. Sai thì thoát mã 2 thay vì chạy với khóa nửa vời.
        let key32 = |name: &str| -> Result<Option<Vec<u8>>, String> {
            let Some(v) = get(name) else { return Ok(None) };
            let b = base64::engine::general_purpose::STANDARD.decode(v.trim()).map_err(|_| format!("{name} phải là base64 hợp lệ"))?;
            if b.len() != 32 {
                return Err(format!("{name} phải là 32 byte sau khi giải mã base64 (đang {} byte)", b.len()));
            }
            Ok(Some(b))
        };
        let per_minute = |name: &str, default: u32| -> Result<u32, String> {
            let n = positive(name, default as i64)?;
            u32::try_from(n).ok().filter(|n| *n > 0).ok_or_else(|| format!("{name} quá lớn: {n}"))
        };
        let public_base_url = get("EDP_PUBLIC_BASE_URL").unwrap_or_else(|| "http://127.0.0.1:8080".into()).trim_end_matches('/').to_owned();
        if !(public_base_url.starts_with("http://") || public_base_url.starts_with("https://")) || public_base_url.len() < 10 {
            return Err(format!("EDP_PUBLIC_BASE_URL phải bắt đầu bằng http:// hoặc https://: {public_base_url}"));
        }
        let smtp_url = get("EDP_SMTP_URL").filter(|s| !s.trim().is_empty());
        let smtp_from = get("EDP_SMTP_FROM").filter(|s| !s.trim().is_empty());
        match (&smtp_url, &smtp_from) {
            (Some(_), None) => return Err("EDP_SMTP_FROM bắt buộc khi có EDP_SMTP_URL".into()),
            (None, Some(_)) => return Err("EDP_SMTP_URL bắt buộc khi có EDP_SMTP_FROM".into()),
            _ => {}
        }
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
            llama_server: get("EDP_LLAMA_SERVER").map(PathBuf::from),
            llm_model: get("EDP_LLM_MODEL").map(PathBuf::from),
            llm_base_url: get("EDP_LLM_BASE_URL"),
            llm_ngl: non_negative("EDP_LLM_NGL", 99)?,
            // GĐ1d11a: 6144 (8192 làm VRAM 4 GB gần đầy: 3945 MiB) vì prompt chế độ AI v4 khoảng 4,5k token (400 "exceeds the available context" ở 4096)
            llm_ctx: positive("EDP_LLM_CTX", 6144)?,
            llm_timeout_seconds: positive_u64("EDP_LLM_TIMEOUT_SECONDS", 240)?,
            llm_idle_seconds: positive_u64("EDP_LLM_IDLE_SECONDS", 300)?,
            vlm_model: get("EDP_VLM_MODEL").map(PathBuf::from),
            vlm_mmproj: get("EDP_VLM_MMPROJ").map(PathBuf::from),
            sam3_python: get("EDP_SAM3_PYTHON").map(PathBuf::from),
            sam3_worker: get("EDP_SAM3_WORKER").map(PathBuf::from),
            sam3_model: get("EDP_SAM3_MODEL").map(PathBuf::from),
            sam3_timeout_seconds: positive_u64("EDP_SAM3_TIMEOUT_SECONDS", 900)?,
            sam3_translate: match get("EDP_SAM3_TRANSLATE").as_deref() {
                None | Some("true") | Some("1") => true,
                Some("false") | Some("0") => false,
                Some(v) => return Err(format!("EDP_SAM3_TRANSLATE chỉ nhận true hoặc false: {v}")),
            },
            ai_edit_prompt_version: match get("EDP_AI_EDIT_PROMPT_VERSION").as_deref() {
                None => DEFAULT_AI_EDIT_PROMPT_VERSION,
                Some("1") => 1,
                Some("2") => 2,
                Some("3") => 3,
                Some("4") => 4,
                Some("5") => 5,
                Some("6") => 6,
                Some("7") => 7,
                Some(v) => return Err(format!("EDP_AI_EDIT_PROMPT_VERSION chỉ nhận 1, 2, 3, 4, 5, 6 hoặc 7: {v}")),
            },
            jwt_key: key32("EDP_JWT_KEY")?,
            jwt_access_seconds: positive("EDP_JWT_ACCESS_SECONDS", 900)?,
            jwt_refresh_days: positive("EDP_JWT_REFRESH_DAYS", 30)?,
            mfa_key: key32("EDP_MFA_KEY")?,
            mfa_ticket_seconds: positive("EDP_MFA_TICKET_SECONDS", 300)?,
            invite_ttl_hours: positive("EDP_INVITE_TTL_HOURS", 168)?,
            invite_max_pending: positive("EDP_INVITE_MAX_PENDING", 20)?,
            public_base_url,
            smtp_url,
            smtp_from,
            smtp_timeout_seconds: positive_u64("EDP_SMTP_TIMEOUT_SECONDS", 10)?,
            rate_auth_per_minute: per_minute("EDP_RATE_AUTH_PER_MINUTE", 20)?,
            rate_write_per_minute: per_minute("EDP_RATE_WRITE_PER_MINUTE", 50)?,
            rate_ai_per_minute: per_minute("EDP_RATE_AI_PER_MINUTE", 10)?,
            rate_export_per_minute: per_minute("EDP_RATE_EXPORT_PER_MINUTE", 6)?,
            rate_limit_disabled: flag("EDP_RATE_LIMIT_DISABLED", false)?,
        })
    }
}
