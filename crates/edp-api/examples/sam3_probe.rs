//! Dò SAM 3 qua đúng cầu nối Rust (`edp_api::sam3`) trên một ảnh cục bộ.
//!
//! Chạy: `cargo run -p edp-api --example sam3_probe -- <ảnh> [prompt]`
//! Cần `EDP_SAM3_PYTHON`, `EDP_SAM3_WORKER`, `EDP_SAM3_MODEL` và (tuỳ chọn)
//! `EDP_SAM3_DEVICE=cpu`; ảnh chỉ đọc trên máy này, không gửi ra mạng.
use edp_api::{config::Config, sam3};

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: sam3_probe <image> [prompt]");
        std::process::exit(64);
    };
    let prompt = args.next().unwrap_or_else(|| "red rectangle".to_string());
    let cfg = match Config::from_env() {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("config: {e}");
            std::process::exit(2);
        }
    };
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("read {path}: {e}");
            std::process::exit(1);
        }
    };
    let image = match edp_api::raster::decode(&bytes, cfg.decode_mem_limit_bytes) {
        Ok(img) => img,
        Err(e) => {
            eprintln!("decode: {e}");
            std::process::exit(1);
        }
    };
    println!("image={}x{} prompt={prompt:?}", image.width, image.height);
    let started = std::time::Instant::now();
    match sam3::segment(cfg, image, prompt).await {
        Ok(masks) => {
            println!("masks={} elapsed_s={:.1}", masks.len(), started.elapsed().as_secs_f64());
            for m in &masks {
                println!("score={} box={:?} mask={}x{}", m.score, m.box_xyxy, m.mask.width, m.mask.height);
            }
        }
        Err(e) => {
            eprintln!("ERROR: {e}");
            std::process::exit(1);
        }
    }
}
