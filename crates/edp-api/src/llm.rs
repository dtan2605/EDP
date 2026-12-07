//! Mô hình ngôn ngữ cục bộ sinh ý định chủ đề (GĐ1d7b, spec mục 2 L1 đến L16) và chỉnh ảnh bằng lệnh (GĐ1d8a).
//! Chế độ `Spawn`: một `llama-server` ở cổng 127.0.0.1 ngẫu nhiên trong Job Object, CHẠY SẴN và dùng lại giữa các yêu cầu (GĐ1d10d);
//! dừng khi rỗi (`EDP_LLM_IDLE_SECONDS`), khi job `export` bắt đầu, khi lỗi, khi máy chủ tắt. Hoặc dùng máy chủ đã chạy sẵn (`EDP_LLM_BASE_URL`, chỉ để test). HTTP thô, chỉ 127.0.0.1.
use crate::config::Config;
use crate::error::ApiError;
use crate::intent::{self, RawIntent};
use crate::routes::AppState;
use axum::http::StatusCode;
use edp_core::Recipe;
use edp_raw::{run_supervised, Limits, Supervised, SupervisedError};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{OnceCell, Semaphore};
use tokio::time::Instant;

/// Băm SHA-256 của `Qwen3-4B-Q4_K_M.gguf` (đã chốt ở S-12). Băm `llama-server` không kiểm (L14).
pub const MODEL_SHA256: &str = "7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5";
const CACHE_MAX: usize = 64;
const WAIT_LIMIT: Duration = Duration::from_secs(60);
/// Chờ dừng lượt đang sinh trước khi dừng tiến trình (export, rỗi, tắt máy chủ).
const STOP_WAIT: Duration = Duration::from_secs(30);
/// Giới hạn cứng của `run_supervised` cho tiến trình chạy sẵn: rất lớn, chỉ là chốt chặn; việc dừng thật là cờ hủy.
const RESIDENT_LIMIT: Duration = Duration::from_secs(30 * 24 * 3600);
type Proc = tokio::task::JoinHandle<Result<Supervised, SupervisedError>>;

/// Loại mô hình đang nạp trong tiến trình chạy sẵn (GĐ1d18): ngôn ngữ (Qwen3-4B) hoặc thị giác (Qwen3-VL-4B). VRAM 4 GB chỉ đủ một loại.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelKind {
    Text,
    Vision,
}

/// Tiến trình `llama-server` chạy sẵn (GĐ1d10d). `handle` kết thúc khi tiến trình thoát (kể cả bị giết).
pub struct Resident {
    addr: String,
    kind: ModelKind,
    cancel: Arc<AtomicBool>,
    handle: Proc,
    last_used: Instant,
}

impl Resident {
    /// Đặt cờ hủy (Job Object giết cả cây tiến trình) rồi chờ `run_supervised` trả về.
    async fn stop(self) {
        self.cancel.store(true, Ordering::SeqCst);
        let _ = self.handle.await;
    }
}

/// Ý định đã kiểm và Recipe đã đổi (đệm lưu cái này).
pub struct Generated {
    pub intent: RawIntent,
    pub recipe: Recipe,
    pub exposure_offset: f64,
    pub neutral: bool,
}

/// Trạng thái dùng chung của tính năng: một lần sinh cùng lúc, đệm, kết quả kiểm băm.
pub struct LlmState {
    pub sem: Semaphore,
    pub cache: Mutex<HashMap<String, Arc<Generated>>>,
    pub model_checked: OnceCell<Result<(), String>>,
    /// Kết quả kiểm băm mô hình thị giác và bộ chiếu (GĐ1d18), một lần trong tiến trình.
    pub vlm_checked: OnceCell<Result<(), String>>,
    /// Tiến trình chạy sẵn (chỉ chế độ `Spawn`). Thứ tự khóa: `sem` rồi `resident`.
    pub resident: tokio::sync::Mutex<Option<Resident>>,
}

impl Default for LlmState {
    fn default() -> Self {
        LlmState {
            sem: Semaphore::new(1),
            cache: Mutex::new(HashMap::new()),
            model_checked: OnceCell::new(),
            vlm_checked: OnceCell::new(),
            resident: tokio::sync::Mutex::new(None),
        }
    }
}

/// Băm SHA-256 của `Qwen3VL-4B-Instruct-Q4_K_M.gguf` và `mmproj-Qwen3VL-4B-Instruct-Q8_0.gguf` (GĐ1d18, spike S-16).
pub const VLM_SHA256: &str = "66358cb18bb6b3b1b6675aa412c7a88ef01d228f481184d13668e5201c730a0a";
pub const MMPROJ_SHA256: &str = "30ba2c7dd3127a4561b6cba9d13d0f711c91bdb38742e2f56d73c8cb596bd06d";
/// Cửa sổ ngữ cảnh của mô hình thị giác (ảnh 768 px và prompt ngắn, S-16 dùng 4096).
const VISION_CTX: i64 = 4096;

fn unavailable() -> ApiError {
    ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "LLM_UNAVAILABLE", "Chưa sẵn sàng tạo chủ đề từ mô tả")
}

fn busy() -> ApiError {
    ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "LLM_BUSY", "Máy đang bận, thử lại sau ít phút")
}

fn timed_out() -> ApiError {
    ApiError::new(StatusCode::GATEWAY_TIMEOUT, "LLM_TIMEOUT", "Mô hình trả lời quá lâu")
}

pub(crate) fn bad_output() -> ApiError {
    ApiError::new(StatusCode::BAD_GATEWAY, "LLM_BAD_OUTPUT", "Mô hình trả kết quả không hợp lệ; thử diễn đạt khác")
}

/// Thay ký tự điều khiển bằng dấu cách, bỏ `<description>` và `</description>` (lặp đến khi hết), gộp khoảng trắng; 1 đến 300 ký tự.
pub fn clean_description(raw: &str) -> Result<String, ApiError> {
    let mut s: String = raw.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    // to_ascii_lowercase giữ nguyên độ dài byte, nên vị trí tìm được dùng được trên chuỗi gốc
    while let Some((p, n)) = {
        let low = s.to_ascii_lowercase();
        ["</description>", "<description>"].iter().find_map(|t| low.find(t).map(|p| (p, t.len())))
    } {
        s.replace_range(p..p + n, "");
    }
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let n = s.chars().count();
    if n == 0 || n > 300 {
        return Err(ApiError::bad_request("DESCRIPTION_INVALID", "Câu mô tả phải từ 1 đến 300 ký tự"));
    }
    Ok(s)
}

/// Khóa đệm: phiên bản prompt và câu đã chuẩn hóa hoa thường (đã gộp khoảng trắng nhờ `clean_description`).
pub fn cache_key(desc: &str) -> String {
    format!("v{}|{}", intent::PROMPT_VERSION, desc.to_lowercase())
}

/// Thân yêu cầu chat đúng như S-12 (`run_s12.py`, hàm `post`).
pub fn request_body(desc: &str) -> String {
    let schema: Value = serde_json::from_str(intent::SCHEMA).expect("schema ý định hợp lệ (có kiểm trong test)");
    json!({
        "model": "x",
        "messages": [
            {"role": "system", "content": intent::PROMPT},
            {"role": "user", "content": format!("<description>\n{desc}\n</description>")},
        ],
        "temperature": 0,
        "seed": 1,
        "max_tokens": 512,
        "cache_prompt": false,
        "chat_template_kwargs": {"enable_thinking": false},
        "response_format": {"type": "json_schema", "json_schema": {"name": "style", "strict": true, "schema": schema}},
    })
    .to_string()
}

/// Lấy `choices[0].message.content` (chuỗi). Không chép nội dung vào thông điệp lỗi.
pub fn content_of(resp: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(resp).map_err(|_| "phản hồi không phải JSON".to_string())?;
    v["choices"][0]["message"]["content"].as_str().map(str::to_owned).ok_or_else(|| "thiếu choices[0].message.content".to_string())
}

/// Lỗi mạng của `http`: hết giờ hoặc không kết nối được / phản hồi hỏng.
#[derive(Debug, PartialEq, Eq)]
pub enum NetError {
    Timeout,
    Failed,
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    hay.get(from..)?.windows(needle.len()).position(|w| w == needle).map(|p| from + p)
}

/// Giải mã `Transfer-Encoding: chunked`.
pub fn dechunk(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut i = 0;
    loop {
        let end = find(raw, b"\r\n", i).ok_or("chunk không có CRLF")?;
        let size_text = std::str::from_utf8(&raw[i..end]).map_err(|e| e.to_string())?;
        let size = usize::from_str_radix(size_text.split(';').next().unwrap_or("").trim(), 16).map_err(|e| e.to_string())?;
        i = end + 2;
        if size == 0 {
            return Ok(out);
        }
        let data_end = i.checked_add(size).filter(|e| e + 2 <= raw.len()).ok_or("chunk thiếu dữ liệu")?;
        out.extend_from_slice(&raw[i..data_end]);
        if &raw[data_end..data_end + 2] != b"\r\n" {
            return Err("chunk sai CRLF".into());
        }
        i = data_end + 2;
    }
}

fn parse_response(raw: &[u8]) -> Result<(u16, String), NetError> {
    let p = find(raw, b"\r\n\r\n", 0).ok_or(NetError::Failed)?;
    let head = String::from_utf8_lossy(&raw[..p]).to_ascii_lowercase();
    let status: u16 = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).and_then(|c| c.parse().ok()).ok_or(NetError::Failed)?;
    let body = if head.contains("transfer-encoding: chunked") { dechunk(&raw[p + 4..]).map_err(|_| NetError::Failed)? } else { raw[p + 4..].to_vec() };
    Ok((status, String::from_utf8(body).map_err(|_| NetError::Failed)?))
}

/// HTTP/1.0 thô tới `addr` (chỉ `127.0.0.1:…`, không bao giờ ra ngoài máy), đọc đến hết, bọc `timeout`.
pub async fn http(addr: &str, path: &str, method: &str, body: Option<&str>, timeout: Duration) -> Result<(u16, String), NetError> {
    if !addr.starts_with("127.0.0.1:") {
        return Err(NetError::Failed);
    }
    let body = body.unwrap_or("");
    let req = format!("{method} {path} HTTP/1.0\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    let fut = async {
        let mut s = TcpStream::connect(addr).await.map_err(|_| NetError::Failed)?;
        s.write_all(req.as_bytes()).await.map_err(|_| NetError::Failed)?;
        let mut raw = Vec::new();
        s.read_to_end(&mut raw).await.map_err(|_| NetError::Failed)?;
        parse_response(&raw)
    };
    tokio::time::timeout(timeout, fut).await.map_err(|_| NetError::Timeout)?
}

/// Gửi yêu cầu chat và lấy nội dung ý định. Mọi phản hồi không phải 200 hoặc không đúng khuôn là `LLM_BAD_OUTPUT`.
async fn chat(addr: &str, body: &str, timeout: Duration) -> Result<String, ApiError> {
    match http(addr, "/v1/chat/completions", "POST", Some(body), timeout).await {
        Ok((200, text)) => content_of(&text).map_err(|_| bad_output()),
        Ok(_) => Err(bad_output()),
        Err(NetError::Timeout) => Err(timed_out()),
        Err(NetError::Failed) => Err(unavailable()),
    }
}

/// Băm SHA-256 của tệp (đệm 1 MiB), trên luồng chặn.
pub async fn sha256_file(path: PathBuf) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        use sha2::{Digest, Sha256};
        use std::io::Read;
        let mut f = std::fs::File::open(&path).map_err(|e| e.to_string())?;
        let mut h = Sha256::new();
        let mut buf = vec![0u8; 1 << 20];
        loop {
            let n = f.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            h.update(&buf[..n]);
        }
        Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Tiến trình sẽ chạy: `llama-server` với mô hình và, với thị giác, bộ chiếu `--mmproj`.
struct Spawn {
    exe: PathBuf,
    model: PathBuf,
    mmproj: Option<PathBuf>,
}

enum Mode {
    Base(String),
    Spawn(Spawn),
}

fn mode(cfg: &Config, kind: ModelKind) -> Option<Mode> {
    if let Some(addr) = &cfg.llm_base_url {
        return Some(Mode::Base(addr.clone()));
    }
    let exe = cfg.llama_server.as_ref()?;
    let (model, mmproj) = match kind {
        ModelKind::Text => (cfg.llm_model.clone()?, None),
        ModelKind::Vision => (cfg.vlm_model.clone()?, Some(cfg.vlm_mmproj.clone()?)),
    };
    let present = exe.is_file() && model.is_file() && mmproj.as_ref().is_none_or(|p| p.is_file());
    present.then(|| Mode::Spawn(Spawn { exe: exe.clone(), model, mmproj }))
}

/// `true` khi mô hình thị giác đã cấu hình và tệp có mặt (GĐ1d18). Không kiểm băm ở đây.
pub fn vision_configured(cfg: &Config) -> bool {
    mode(cfg, ModelKind::Vision).is_some()
}

/// Kiểm băm các tệp một lần trong tiến trình (`cell`); sai thì `LLM_UNAVAILABLE`. Nhật ký chỉ ghi tên tệp.
async fn check_files(cell: &OnceCell<Result<(), String>>, files: Vec<(PathBuf, &'static str)>) -> Result<(), ApiError> {
    let r = cell
        .get_or_init(|| async move {
            for (path, want) in files {
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                match sha256_file(path).await {
                    Ok(h) if h == want => {}
                    Ok(_) => {
                        tracing::error!(file = %name, "băm mô hình không khớp");
                        return Err("băm không khớp".to_string());
                    }
                    Err(_) => {
                        tracing::error!(file = %name, "không đọc được mô hình");
                        return Err("không đọc được".to_string());
                    }
                }
            }
            Ok(())
        })
        .await;
    match r {
        Ok(()) => Ok(()),
        Err(_) => Err(unavailable()),
    }
}

/// Chờ đến khi không còn job `export` đang chạy (VRAM 4 GB dùng chung), tối đa 60 giây (L13).
async fn wait_gpu_idle(st: &AppState) -> Result<(), ApiError> {
    let start = Instant::now();
    loop {
        if st.store.running_export_count().await? == 0 {
            return Ok(());
        }
        if start.elapsed() >= WAIT_LIMIT {
            return Err(busy());
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// Đợi `/health` (200) của tiến trình trong `deadline`. Tiến trình thoát trước khi sẵn sàng là `LLM_UNAVAILABLE`.
async fn wait_health(handle: &Proc, addr: &str, deadline: Instant) -> Result<(), ApiError> {
    loop {
        if handle.is_finished() {
            tracing::error!("llama-server thoát trước khi sẵn sàng");
            return Err(unavailable());
        }
        if Instant::now() >= deadline {
            return Err(timed_out());
        }
        if let Ok((200, _)) = http(addr, "/health", "GET", None, Duration::from_secs(2)).await {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// Khởi động `llama-server` trên cổng trống trong Job Object và chờ `/health`. Lỗi thì đã dừng tiến trình.
async fn start_resident(st: &AppState, sp: &Spawn, kind: ModelKind, deadline: Instant) -> Result<Resident, ApiError> {
    let cfg = &st.config;
    let ctx = match kind {
        ModelKind::Text => cfg.llm_ctx,
        ModelKind::Vision => VISION_CTX,
    };
    let port = std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(|_| unavailable())?.port();
    let addr = format!("127.0.0.1:{port}");
    let mut cmd = Command::new(&sp.exe);
    cmd.arg("-m").arg(&sp.model);
    if let Some(mm) = &sp.mmproj {
        cmd.arg("--mmproj").arg(mm);
    }
    cmd.args(["--host", "127.0.0.1"]).args(["--port", &port.to_string()]).args(["-c", &ctx.to_string()]).args(["-ngl", &cfg.llm_ngl.to_string()]);
    if let Some(dir) = sp.exe.parent() {
        // DLL CUDA nằm cạnh tệp chạy
        cmd.current_dir(dir);
    }
    let limits = Limits { timeout: RESIDENT_LIMIT, max_memory: None };
    let cancel = Arc::new(AtomicBool::new(false));
    let c2 = cancel.clone();
    let handle = tokio::task::spawn_blocking(move || run_supervised(cmd, &limits, &c2));
    let r = Resident { addr: addr.clone(), kind, cancel, handle, last_used: Instant::now() };
    match wait_health(&r.handle, &addr, deadline).await {
        Ok(()) => Ok(r),
        Err(e) => {
            r.stop().await;
            Err(e)
        }
    }
}

/// Chat qua tiến trình chạy sẵn trong `slot`; khởi động nếu chưa có hoặc đã thoát. Thời gian chờ chung một yêu cầu (`EDP_LLM_TIMEOUT_SECONDS`).
async fn resident_chat(st: &AppState, slot: &mut Option<Resident>, sp: &Spawn, kind: ModelKind, body: &str) -> Result<String, ApiError> {
    let deadline = Instant::now() + Duration::from_secs(st.config.llm_timeout_seconds);
    if slot.as_ref().is_some_and(|r| r.handle.is_finished()) {
        *slot = None;
    }
    // một slot chung: đang chạy mô hình loại khác thì dừng trước (VRAM 4 GB, GĐ1d18)
    if slot.as_ref().is_some_and(|r| r.kind != kind) {
        if let Some(r) = slot.take() {
            r.stop().await;
        }
    }
    if slot.is_none() {
        *slot = Some(start_resident(st, sp, kind, deadline).await?);
    }
    let Some(r) = slot.as_mut() else { return Err(unavailable()) };
    let out = chat(&r.addr, body, deadline.saturating_duration_since(Instant::now())).await;
    r.last_used = Instant::now();
    out
}

/// Dừng tiến trình chạy sẵn nếu có. Chờ lượt đang sinh tối đa 30 giây trước (không giết giữa chừng); quá thì dừng luôn.
/// Gọi khi job `export` bắt đầu (VRAM 4 GB dùng chung), khi rỗi, và khi máy chủ tắt.
pub async fn stop_resident(st: &AppState) {
    let _permit = tokio::time::timeout(STOP_WAIT, st.llm.sem.acquire()).await;
    let taken = st.llm.resident.lock().await.take();
    if let Some(r) = taken {
        r.stop().await;
        tracing::info!("đã dừng llama-server chạy sẵn");
    }
}

/// Dừng tiến trình chạy sẵn nếu rỗi quá `EDP_LLM_IDLE_SECONDS`. Tác vụ nền gọi mỗi 15 giây; không có tiến trình thì không làm gì.
pub async fn stop_if_idle(st: &AppState) {
    let idle = Duration::from_secs(st.config.llm_idle_seconds);
    let stale = st.llm.resident.lock().await.as_ref().is_some_and(|r| r.last_used.elapsed() >= idle);
    if stale {
        stop_resident(st).await;
    }
}

/// Gửi một thân yêu cầu chat (đã dựng sẵn) tới mô hình cục bộ và trả `choices[0].message.content`. Dùng chung cho sinh chủ đề (GĐ1d7b) và chỉnh ảnh bằng lệnh (GĐ1d8a).
/// Chờ tối đa `WAIT_LIMIT` lấy chỗ (một lượt cùng lúc), kiểm băm và chờ job `export` rồi mới chạy `llama-server` (chế độ `Spawn`, chạy sẵn và dùng lại).
/// Lỗi trong lúc chat thì dừng tiến trình chạy sẵn để lần sau khởi động sạch.
pub async fn run_chat(st: &AppState, body: String) -> Result<String, ApiError> {
    run_kind(st, ModelKind::Text, body).await
}

/// Như `run_chat` nhưng cho mô hình thị giác (GĐ1d18): thân yêu cầu có ảnh dạng `image_url` data URI. Thiếu cấu hình thì `LLM_UNAVAILABLE`.
pub async fn run_vision_chat(st: &AppState, body: String) -> Result<String, ApiError> {
    run_kind(st, ModelKind::Vision, body).await
}

async fn run_kind(st: &AppState, kind: ModelKind, body: String) -> Result<String, ApiError> {
    let mode = mode(&st.config, kind).ok_or_else(unavailable)?;
    let _permit = tokio::time::timeout(WAIT_LIMIT, st.llm.sem.acquire())
        .await
        .map_err(|_| busy())?
        .map_err(|_| ApiError::internal())?;
    let timeout = Duration::from_secs(st.config.llm_timeout_seconds);
    match mode {
        Mode::Base(addr) => chat(&addr, &body, timeout).await,
        Mode::Spawn(sp) => {
            match (kind, &sp.mmproj) {
                (ModelKind::Vision, Some(mm)) => check_files(&st.llm.vlm_checked, vec![(sp.model.clone(), VLM_SHA256), (mm.clone(), MMPROJ_SHA256)]).await?,
                _ => check_files(&st.llm.model_checked, vec![(sp.model.clone(), MODEL_SHA256)]).await?,
            }
            wait_gpu_idle(st).await?;
            let mut slot = st.llm.resident.lock().await;
            let out = resident_chat(st, &mut slot, &sp, kind, &body).await;
            if out.is_err() {
                if let Some(r) = slot.take() {
                    r.stop().await;
                }
            }
            out
        }
    }
}

/// Sinh ý định (có đệm). Trả (kết quả, có lấy từ đệm không). Không ghi câu mô tả vào nhật ký.
pub async fn generate(st: &AppState, desc: String) -> Result<(Arc<Generated>, bool), ApiError> {
    let started = Instant::now();
    let key = cache_key(&desc);
    if let Some(hit) = st.llm.cache.lock().ok().and_then(|c| c.get(&key).cloned()) {
        return Ok((hit, true));
    }
    // Chặn tất định chỉ dẫn nhằm đổi quy tắc (AC-FR-038-02): không hỏi mô hình, trả chủ đề trung tính.
    if intent::looks_like_injection(&desc) {
        let intent = RawIntent::neutral("The text asks to change the rules, not a photo look.", "not a photo look");
        let (recipe, exposure_offset) = intent.to_recipe().map_err(|_| bad_output())?;
        tracing::info!(chars = desc.chars().count(), "câu bị chặn: nhằm đổi quy tắc");
        return Ok((Arc::new(Generated { intent, recipe, exposure_offset, neutral: true }), false));
    }
    let content = run_chat(st, request_body(&desc)).await?;
    let mut intent: RawIntent = serde_json::from_str(&content).map_err(|_| bad_output())?;
    if intent.contradicts_itself() {
        // mô hình tự nhận "không phải mô tả ảnh" nhưng vẫn đặt mức: bỏ mức, giữ lý do
        let reason = intent.unsupported.first().cloned().unwrap_or_else(|| "not a photo look".into());
        intent = RawIntent::neutral(&intent.analysis, &reason);
    }
    let (recipe, exposure_offset) = intent.to_recipe().map_err(|_| bad_output())?;
    let neutral = intent.is_neutral();
    let g = Arc::new(Generated { intent, recipe, exposure_offset, neutral });
    if let Ok(mut c) = st.llm.cache.lock() {
        if c.len() >= CACHE_MAX {
            c.clear();
        }
        c.insert(key, g.clone());
    }
    tracing::info!(chars = desc.chars().count(), neutral, ms = started.elapsed().as_millis() as u64, "đã sinh ý định chủ đề");
    Ok((g, false))
}
