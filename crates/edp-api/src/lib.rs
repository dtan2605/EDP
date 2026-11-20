//! `edp-api`: máy chủ EDP. GĐ1d5a: tài khoản cục bộ, phiên, nhật ký, health. GĐ1d5b: tải RAW lên, job nhập ảnh (ingest), thư viện ảnh.
//! Spec: docs/superpowers/specs/2026-11-15-edp-gd1d5a-api-foundation-design.md và 2026-11-15-edp-gd1d5b-ingest-design.md.
pub mod admin;
pub mod autoedit;
pub mod auth;
pub mod clock;
pub mod config;
pub mod error;
pub mod export;
pub mod exports;
pub mod gpu;
pub mod images;
pub mod ingest;
pub mod preview;
pub mod previews;
pub mod proxy;
pub mod queue;
pub mod recipes;
pub mod routes;
pub mod storage;
pub mod store;
pub mod store_exports;
pub mod store_images;
pub mod tasks;
pub mod web;

pub use clock::{system_clock, Clock};
pub use config::Config;
pub use error::ApiError;
pub use routes::{router, AppState};
pub use store::Store;
