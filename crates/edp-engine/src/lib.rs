//! edp-engine: toàn bộ biến đổi màu của EDP. Chạy native và wasm32.
pub mod bake;
pub mod gpu;
pub mod params;
pub mod reference;
pub mod render;
pub mod shader;
mod spatial_gpu;
pub mod testutil;

pub use render::{GpuImage, GpuOutput, Renderer};
