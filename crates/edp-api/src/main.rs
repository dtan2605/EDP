//! `edp-api serve` và `edp-api create-admin --email <email>`. Mã thoát: 0 đạt, 2 lỗi cấu hình hoặc môi trường, 64 sai tham số.
use edp_api::{admin, autoedit, gpu, queue, router, system_clock, tasks, AppState, Config, Store};
use std::sync::Arc;

const USAGE: &str = "dùng:\n  edp-api serve\n  edp-api create-admin --email <email>   (hỏi mật khẩu trên màn hình)";

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("serve") if args.len() == 1 => run_serve().await,
        Some("create-admin") if args.len() == 3 && args[1] == "--email" => run_create_admin(&args[2]).await,
        _ => {
            eprintln!("{USAGE}");
            64
        }
    };
    std::process::exit(code);
}

fn init_logging(level: &str) {
    let filter = tracing_subscriber::EnvFilter::try_new(level).unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

async fn open(config: &Config) -> Result<Store, String> {
    std::fs::create_dir_all(&config.data_dir).map_err(|e| format!("không tạo được thư mục dữ liệu {}: {e}", config.data_dir.display()))?;
    if let Some(parent) = config.db_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| format!("không tạo được thư mục của cơ sở dữ liệu: {e}"))?;
    }
    Store::open(&config.db_path).await.map_err(|e| format!("không mở được cơ sở dữ liệu {}: {e}", config.db_path.display()))
}

async fn run_serve() -> i32 {
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("lỗi cấu hình: {e}");
            return 2;
        }
    };
    init_logging(&config.log_level);
    if !config.raw_cli.is_file() {
        eprintln!("không thấy công cụ giải mã edp-raw-cli: {} (đặt EDP_RAW_CLI)", config.raw_cli.display());
        return 2;
    }
    // mô hình mặt nạ: thiếu hoặc sai băm thì thoát mã 2 (không chạy lặng lẽ thiếu lớp da và nền)
    let model_path = config.model_dir.join(autoedit::MODEL_FILE);
    let skin = match edp_mask::SkinModel::load(&model_path) {
        Ok(m) => Arc::new(m),
        Err(e) => {
            eprintln!("không nạp được mô hình mặt nạ {}: {e} (đặt EDP_MODEL_DIR)", model_path.display());
            return 2;
        }
    };
    if !config.auto_cli.is_file() {
        eprintln!("không thấy công cụ xuất edp-auto: {} (đặt EDP_AUTO_CLI)", config.auto_cli.display());
        return 2;
    }
    let store = match open(&config).await {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    // GĐ1d15: LaMa thiếu hoặc sai băm chỉ cảnh báo (không thoát), thao tác lama trả 503
    let lama = edp_api::heal::load_lama(&config.model_dir);
    let listener = match tokio::net::TcpListener::bind(config.bind).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("không mở được {}: {e}", config.bind);
            return 2;
        }
    };
    tracing::info!(bind = %config.bind, cookie_secure = config.cookie_secure, "edp-api khởi động");
    // GĐ1d23: cảnh báo cấu hình xác thực v2 (không in giá trị khóa).
    if config.jwt_key.is_none() {
        tracing::warn!("thiếu EDP_JWT_KEY: các endpoint /v1/auth/token* trả 503 AUTH_NOT_CONFIGURED");
    }
    if config.mfa_key.is_none() {
        tracing::warn!("thiếu EDP_MFA_KEY: các endpoint MFA trả 503 AUTH_NOT_CONFIGURED");
    }
    if !config.bind.ip().is_loopback() {
        tracing::warn!("bind không phải loopback và chưa có TLS: MFA không được ép và endpoint MFA/JWT trả 503 AUTH_INSECURE_TRANSPORT");
    }
    if config.rate_limit_disabled {
        tracing::warn!("EDP_RATE_LIMIT_DISABLED đang bật: KHÔNG dùng cho vận hành thật");
    }
    let state = AppState::new(store, Arc::new(config), system_clock()).with_skin(skin).with_lama(lama);
    // GĐ1d5d: kiểm GPU trước khi nghe yêu cầu; thiếu GPU không làm `serve` thoát (ingest và auto-edit vẫn chạy), chỉ `/readyz` và xuất báo 503
    let gpu = gpu::refresh(&state).await;
    if gpu.ok {
        tracing::info!(adapter = gpu.adapter.as_deref().unwrap_or("?"), "GPU sẵn sàng");
    } else {
        tracing::warn!("GPU không dùng được: {}", gpu.detail.unwrap_or_default());
    }
    match queue::recover(&state).await {
        Ok(n) => tracing::info!(requeued = n, "khôi phục hàng đợi sau khởi động"),
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    }
    // GĐ1d19: lô đang chạy khi tắt máy thì chạy tiếp từ pha còn dở
    if let Err(e) = edp_api::batch_run::recover(&state).await {
        eprintln!("không khôi phục được lô: {e}");
        return 2;
    }
    queue::spawn_workers(&state);
    edp_api::batch_run::spawn(state.clone());
    tasks::spawn_purge(state.clone());
    tasks::spawn_export_sweep(state.clone());
    if state.config.llm_base_url.is_none() {
        tasks::spawn_llm_idle(state.clone());
    }
    gpu::spawn_probe_loop(state.clone());
    let shutdown = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    let served = axum::serve(listener, router(state.clone()).into_make_service_with_connect_info::<std::net::SocketAddr>()).with_graceful_shutdown(shutdown).await;
    // GĐ1d10d: dừng llama-server chạy sẵn khi tắt; nếu tiến trình thoát bất thường, Job Object (KILL_ON_JOB_CLOSE) vẫn giết nó
    edp_api::llm::stop_resident(&state).await;
    match served {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("máy chủ dừng vì lỗi: {e}");
            2
        }
    }
}

async fn run_create_admin(email: &str) -> i32 {
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("lỗi cấu hình: {e}");
            return 2;
        }
    };
    let store = match open(&config).await {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let read = |prompt: &str| rpassword::prompt_password(prompt);
    let (p1, p2) = match (read("Mật khẩu: "), read("Nhập lại mật khẩu: ")) {
        (Ok(a), Ok(b)) => (a, b),
        _ => {
            eprintln!("không đọc được mật khẩu từ bàn phím");
            return 2;
        }
    };
    if p1 != p2 {
        eprintln!("hai lần nhập mật khẩu không giống nhau");
        return 64;
    }
    match admin::create_or_update_admin(&store, email, &p1, time::OffsetDateTime::now_utc()).await {
        Ok(_) => {
            println!("đã tạo hoặc cập nhật quản trị: {}", email.trim().to_lowercase());
            0
        }
        Err(e) => {
            eprintln!("{e}");
            64
        }
    }
}
