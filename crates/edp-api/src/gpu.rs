//! Kiểm GPU (spec GĐ1d5d mục 4.7): chạy `edp-auto probe` lúc khởi động rồi định kỳ; kết quả lưu trong `AppState`, đọc bởi `/readyz` và `POST /v1/exports`.
use crate::config::Config;
use crate::routes::AppState;
use edp_raw::{run_supervised, Limits};
use serde_json::Value;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Chu kỳ thăm dò lại (giây; đề xuất của trợ lý).
pub const PROBE_INTERVAL_SECONDS: u64 = 300;

#[derive(Debug, Clone, PartialEq)]
pub struct GpuState {
    pub ok: bool,
    pub adapter: Option<String>,
    /// Lý do ngắn khi `ok` là `false` (không chứa đường dẫn).
    pub detail: Option<String>,
}

impl GpuState {
    /// Trạng thái ban đầu trước khi thăm dò lần đầu: coi là dùng được (`main` luôn thăm dò trước khi nghe cổng).
    pub fn assumed_ok() -> GpuState {
        GpuState { ok: true, adapter: None, detail: None }
    }

    pub fn unavailable(detail: &str) -> GpuState {
        GpuState { ok: false, adapter: None, detail: Some(detail.to_string()) }
    }
}

/// Chạy `edp-auto probe` (chặn luồng gọi; dùng trong `spawn_blocking`).
pub fn probe(cfg: &Config) -> GpuState {
    let limits = Limits { timeout: Duration::from_secs(30), max_memory: None };
    let cmd = {
        let mut c = Command::new(&cfg.auto_cli);
        c.arg("probe");
        c
    };
    match run_supervised(cmd, &limits, &AtomicBool::new(false)) {
        Ok(s) => {
            let v: Option<Value> = s.stdout.lines().rev().find_map(|l| serde_json::from_str(l.trim()).ok());
            match v {
                Some(v) if s.status.success() && v["ok"] == true => GpuState { ok: true, adapter: v["adapter"].as_str().map(str::to_string), detail: None },
                _ => GpuState::unavailable("Không khởi tạo được GPU NVIDIA qua Vulkan"),
            }
        }
        Err(_) => GpuState::unavailable("Không chạy được kiểm tra GPU"),
    }
}

/// Thăm dò một lần và cập nhật `AppState`.
pub async fn refresh(st: &AppState) -> GpuState {
    let cfg = st.config.clone();
    let g = tokio::task::spawn_blocking(move || probe(&cfg)).await.unwrap_or_else(|_| GpuState::unavailable("Kiểm tra GPU bị gián đoạn"));
    st.set_gpu(g.clone());
    g
}

/// Thăm dò lại mỗi `PROBE_INTERVAL_SECONDS` (lần đầu do `main` gọi `refresh` trước khi nghe cổng).
pub fn spawn_probe_loop(st: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(PROBE_INTERVAL_SECONDS));
        tick.tick().await;
        loop {
            tick.tick().await;
            let g = refresh(&st).await;
            if !g.ok {
                tracing::warn!("GPU không dùng được: {}", g.detail.unwrap_or_default());
            }
        }
    })
}
