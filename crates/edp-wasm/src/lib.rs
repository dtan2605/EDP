//! edp-wasm: binding wasm-bindgen của edp-engine cho trình duyệt (WebGPU).
//! Chỉ có nội dung trên target wasm32; trên native crate này rỗng để workspace vẫn build được.
#![cfg(target_arch = "wasm32")]

mod editor;
pub use editor::Editor;

use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::{list_adapters, AdapterSelector};
use edp_engine::reference::lut::Lut3D;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    /// Một Renderer dùng lại cho mọi lần gọi: tạo thiết bị WebGPU mới cho mỗi lần render làm Dawn/D3D12 hết bộ nhớ
    /// (`E_OUTOFMEMORY` ở `requestDevice`) sau khoảng 64 lần gọi (quan sát ở GĐ1b1).
    static RENDERER: RefCell<Option<Renderer>> = const { RefCell::new(None) };
}

async fn take_renderer() -> Result<Renderer, String> {
    if let Some(r) = RENDERER.with(|c| c.borrow_mut().take()) {
        return Ok(r);
    }
    Renderer::new(&AdapterSelector::browser()).await
}

/// Tên adapter WebGPU và giới hạn, dạng văn bản một dòng, để ghi vào báo cáo.
#[wasm_bindgen]
pub async fn adapter_info() -> Result<String, JsValue> {
    let list = list_adapters().await;
    let a = list.first().ok_or_else(|| JsValue::from_str("không có adapter WebGPU"))?;
    Ok(format!(
        "{} | {} | tex2d_max={} | buffer_max={} | rgba16float_storage_write={}",
        a.name, a.backend, a.max_texture_dimension_2d, a.max_buffer_size, a.rgba16float_storage_write
    ))
}

/// Render ảnh RGB float32 xen kẽ (linear Rec.2020) theo Recipe JSON; `cube_text` rỗng nếu Recipe không có LUT.
/// `scale` là tỉ lệ cạnh dài ảnh đang render so với ảnh đầu ra đầy đủ (1 nếu không thu nhỏ; chỉ sharpen dùng).
/// Trả về RGB float32 xen kẽ (sRGB mã hóa, 0..1). Các lần gọi phải tuần tự (không gọi chồng nhau).
#[wasm_bindgen]
pub async fn render_rgb(width: u32, height: u32, rgb: Vec<f32>, recipe_json: String, cube_text: String, scale: f64) -> Result<Vec<f32>, JsValue> {
    let err = |e: String| JsValue::from_str(&e);
    let recipe = Recipe::from_json(&recipe_json).map_err(err)?;
    let image = ImageBuf::new(width, height, rgb).map_err(err)?;
    let lut = if cube_text.trim().is_empty() { None } else { Some(Lut3D::parse_cube(&cube_text).map_err(err)?) };
    let mut r = take_renderer().await.map_err(err)?;
    let out = r.render_with(&recipe, lut.as_ref(), &image, RenderOpts { scale, ..Default::default() }).await;
    RENDERER.with(|c| *c.borrow_mut() = Some(r));
    Ok(out.map_err(err)?.data)
}
