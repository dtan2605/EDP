//! Chỉ để KIỂM THỬ: tạo quản trị không tương tác để `tools/api/e2e_auth.py` chạy được trong môi trường không có bàn phím.
//! Không dùng khi vận hành: tài khoản thật tạo bằng `edp-api create-admin` (hỏi mật khẩu trên màn hình, chủ dự án chốt không nhận mật khẩu qua tham số hay môi trường).
//! Dùng: EDP_E2E_ADMIN_PASSWORD=... cargo run -p edp-api --example e2e_admin -- <email>   (cùng EDP_DATA_DIR hoặc EDP_DB_PATH với máy chủ thử)
use edp_api::{admin, Config, Store};

#[tokio::main]
async fn main() {
    let email = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("dùng: e2e_admin <email>");
        std::process::exit(64)
    });
    let password = std::env::var("EDP_E2E_ADMIN_PASSWORD").unwrap_or_else(|_| {
        eprintln!("thiếu EDP_E2E_ADMIN_PASSWORD");
        std::process::exit(64)
    });
    let config = Config::from_env().unwrap_or_else(|e| {
        eprintln!("lỗi cấu hình: {e}");
        std::process::exit(2)
    });
    std::fs::create_dir_all(&config.data_dir).expect("tạo thư mục dữ liệu");
    let store = Store::open(&config.db_path).await.expect("mở cơ sở dữ liệu");
    match admin::create_or_update_admin(&store, &email, &password, time::OffsetDateTime::now_utc()).await {
        Ok(id) => println!("quản trị thử: {id}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(64)
        }
    }
}
