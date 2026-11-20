//! Phiên Editor (spec GĐ1d6c1 mục 4.2): giữ proxy đã upload lên GPU (bản đầy đủ và bản thu nửa cho lúc kéo) cùng mặt nạ lớp vùng, render theo Recipe ra RGBA8 cho canvas,
//! ước lượng cân bằng trắng trong trình duyệt. Các hàm async nhận `&self` (wasm-bindgen không cho `&mut self` ở hàm async): trạng thái nằm trong `RefCell`,
//! lấy ra trong lúc await rồi trả lại, nên các lần gọi phải tuần tự.
use edp_core::mask_resolve::{grid_size, resolve_layer_mask};
use edp_core::{Guide, ImageBuf, LayerMasks, Mask, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::{GpuImage, Renderer};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

/// Hai bản của cùng một ảnh trên GPU: đầy đủ và thu nửa (trung bình vùng 2×2).
struct Images {
    full: GpuImage,
    half: GpuImage,
}

#[wasm_bindgen]
pub struct Editor {
    renderer: RefCell<Option<Renderer>>,
    images: RefCell<Option<Images>>,
    cpu: RefCell<Option<ImageBuf>>,
    /// Mặt nạ AI (`skin`, `background`, `person`).
    masks: RefCell<LayerMasks>,
    /// Kích thước ảnh GỐC (spec GĐ1d6c3b mục 5): lưới mặt nạ cuối theo tỷ lệ này; (0, 0) thì dùng kích thước ảnh đang nạp.
    src_size: Cell<(u32, u32)>,
    /// Mặt nạ cuối đã dựng theo lớp: id lớp → (dấu vân tay của `mask` và mặt nạ AI, mặt nạ). Xóa khi mặt nạ AI hoặc kích thước nguồn đổi.
    resolved: RefCell<BTreeMap<String, (String, Mask)>>,
    epoch: Cell<u64>,
    /// Ảnh dẫn đường của cọ thông minh (GĐ1d6c3b2), dựng lười từ `cpu` khi có nét `snap > 0`; xóa khi ảnh hoặc kích thước nguồn đổi.
    guide: RefCell<Option<Guide>>,
}

fn err(e: impl ToString) -> JsValue {
    JsValue::from_str(&e.to_string())
}

/// Thu nửa bằng trung bình vùng 2×2 trong không gian tuyến tính (cột hoặc hàng lẻ cuối bị bỏ; cạnh nhỏ nhất giữ 1 điểm).
fn halve(img: &ImageBuf) -> Result<ImageBuf, String> {
    let (w, h) = (img.width as usize, img.height as usize);
    let (hw, hh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = vec![0f32; hw * hh * 3];
    for y in 0..hh {
        let (y0, y1) = ((2 * y).min(h - 1), (2 * y + 1).min(h - 1));
        for x in 0..hw {
            let (x0, x1) = ((2 * x).min(w - 1), (2 * x + 1).min(w - 1));
            for c in 0..3 {
                let at = |yy: usize, xx: usize| img.data[(yy * w + xx) * 3 + c];
                out[(y * hw + x) * 3 + c] = 0.25 * (at(y0, x0) + at(y0, x1) + at(y1, x0) + at(y1, x1));
            }
        }
    }
    ImageBuf::new(hw as u32, hh as u32, out)
}

#[wasm_bindgen]
impl Editor {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Editor {
        Editor { renderer: RefCell::new(None), images: RefCell::new(None), cpu: RefCell::new(None), masks: RefCell::new(LayerMasks::new()), src_size: Cell::new((0, 0)), resolved: RefCell::new(BTreeMap::new()), epoch: Cell::new(0), guide: RefCell::new(None) }
    }

    /// Tạo thiết bị WebGPU (một lần cho cả phiên).
    pub async fn init(&self) -> Result<(), JsValue> {
        if self.renderer.borrow().is_some() {
            return Ok(());
        }
        let r = Renderer::new(&AdapterSelector::browser()).await.map_err(err)?;
        *self.renderer.borrow_mut() = Some(r);
        Ok(())
    }

    /// Nạp ảnh linear Rec.2020 f32 xen kẽ RGB; upload lên GPU một lần cùng bản thu nửa (thay ảnh cũ nếu có).
    pub fn set_image(&self, width: u32, height: u32, rgb: Vec<f32>) -> Result<(), JsValue> {
        let img = ImageBuf::new(width, height, rgb).map_err(err)?;
        let half = halve(&img).map_err(err)?;
        let images = {
            let r = self.renderer.borrow();
            let r = r.as_ref().ok_or_else(|| err("chưa gọi init"))?;
            Images { full: r.upload(&img).map_err(err)?, half: r.upload(&half).map_err(err)? }
        };
        *self.images.borrow_mut() = Some(images);
        *self.cpu.borrow_mut() = Some(img);
        *self.guide.borrow_mut() = None;
        self.resolved.borrow_mut().clear();
        Ok(())
    }

    /// Nạp mặt nạ mềm da và người (cùng kích thước, giá trị [0, 1]); `background` = 1 − `person` (như `edp-auto render`).
    pub fn set_masks(&self, width: u32, height: u32, skin: Vec<f32>, person: Vec<f32>) -> Result<(), JsValue> {
        let skin = Mask::new(width, height, skin).map_err(err)?;
        let person = Mask::new(width, height, person).map_err(err)?;
        let mut m = LayerMasks::new();
        m.insert("background".to_string(), person.inverted());
        m.insert("skin".to_string(), skin);
        m.insert("person".to_string(), person);
        *self.masks.borrow_mut() = m;
        self.resolved.borrow_mut().clear();
        self.epoch.set(self.epoch.get() + 1);
        Ok(())
    }

    /// Kích thước ảnh gốc (một lần cho mỗi ảnh): lưới mặt nạ cuối của cọ, Expand và Feather theo tỷ lệ này để Editor, xem trước máy chủ và xuất file cho cùng một mặt nạ.
    pub fn set_source_size(&self, width: u32, height: u32) {
        if self.src_size.get() != (width, height) {
            self.src_size.set((width, height));
            *self.guide.borrow_mut() = None;
            self.resolved.borrow_mut().clear();
        }
    }

    /// Kích thước lưới mặt nạ cuối `[w, h]` (từ kích thước ảnh gốc, hoặc ảnh đang nạp nếu chưa đặt).
    pub fn mask_grid(&self) -> Vec<u32> {
        let (w, h) = self.source_dims();
        let (gw, gh) = grid_size(w, h);
        vec![gw, gh]
    }

    /// Mặt nạ cuối (trước `invert` và `opacity`, giá trị [0, 1], hàng trước, theo `mask_grid`) của lớp `layer_id` trong Recipe, để vẽ lớp phủ vùng.
    pub fn layer_mask(&self, recipe_json: String, layer_id: String) -> Result<Vec<f32>, JsValue> {
        let recipe = Recipe::from_json(&recipe_json).map_err(err)?;
        let layer = recipe.layers.iter().find(|l| l.id == layer_id).ok_or_else(|| err(format!("không có lớp {layer_id}")))?;
        let m = self.resolved_mask(layer).map_err(err)?;
        Ok(m.data)
    }

    /// Render theo Recipe; `half` chọn bản thu nửa (lúc kéo). `full_long_edge` là cạnh dài của ảnh gốc: `scale` = cạnh dài ảnh dùng / `full_long_edge` (chỉ sharpen dùng).
    /// Trả RGBA8 sRGB (alpha 255), kích thước của ảnh dùng, để vẽ bằng `putImageData`.
    pub async fn render(&self, recipe_json: String, half: bool, full_long_edge: u32) -> Result<Vec<u8>, JsValue> {
        let recipe = Recipe::from_json(&recipe_json).map_err(err)?;
        let masks = self.masks_for(&recipe).map_err(err)?;
        let mut r = self.renderer.borrow_mut().take().ok_or_else(|| err("chưa gọi init"))?;
        let imgs = match self.images.borrow_mut().take() {
            Some(s) => s,
            None => {
                *self.renderer.borrow_mut() = Some(r);
                return Err(err("chưa gọi set_image"));
            }
        };
        let src = if half { &imgs.half } else { &imgs.full };
        let long = src.width.max(src.height) as f64;
        let scale = long / full_long_edge.max(1) as f64;
        let out = r.render_region_with_masks(&recipe, None, src, 0, 0, src.width, src.height, RenderOpts { scale, ..Default::default() }, &masks).await;
        *self.renderer.borrow_mut() = Some(r);
        *self.images.borrow_mut() = Some(imgs);
        let img = out.map_err(err)?;
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let mut px = Vec::with_capacity(img.width as usize * img.height as usize * 4);
        for c in img.data.chunks_exact(3) {
            px.extend_from_slice(&[q(c[0]), q(c[1]), q(c[2]), 255]);
        }
        Ok(px)
    }

    /// Kích thước (rộng, cao) của ảnh đầy đủ và của bản thu nửa, dạng `[w, h, hw, hh]`; rỗng nếu chưa có ảnh.
    pub fn image_sizes(&self) -> Vec<u32> {
        match self.images.borrow().as_ref() {
            Some(i) => vec![i.full.width, i.full.height, i.half.width, i.half.height],
            None => vec![],
        }
    }

    /// Ước lượng cân bằng trắng trên ảnh đầy đủ tại EV đã cho (JSON một dòng; `reason` là tên biến thể của `WbReason`).
    pub fn estimate_wb(&self, ev: f64) -> Result<String, JsValue> {
        let cpu = self.cpu.borrow();
        let img = cpu.as_ref().ok_or_else(|| err("chưa gọi set_image"))?;
        let e = edp_analyze::estimate_wb(img, ev).map_err(|e| err(format!("{e:?}")))?;
        Ok(format!(
            "{{\"applied\":{},\"clamped\":{},\"reason\":\"{:?}\",\"kelvin\":{},\"tint\":{},\"raw_kelvin\":{},\"raw_tint\":{},\"cast_mired\":{},\"neutral_count\":{},\"neutral_fraction\":{}}}",
            e.applied, e.clamped, e.reason, e.kelvin, e.tint, e.raw_kelvin, e.raw_tint, e.cast_mired, e.neutral_count, e.neutral_fraction
        ))
    }

    /// Giải phóng ảnh, mặt nạ và texture (giữ thiết bị để dùng lại).
    pub fn dispose(&self) {
        *self.images.borrow_mut() = None;
        *self.cpu.borrow_mut() = None;
        *self.masks.borrow_mut() = LayerMasks::new();
        *self.guide.borrow_mut() = None;
        self.resolved.borrow_mut().clear();
    }
}

impl Editor {
    /// Kích thước ảnh gốc đã đặt, hoặc kích thước ảnh đang nạp (proxy) nếu chưa đặt.
    fn source_dims(&self) -> (u32, u32) {
        let (w, h) = self.src_size.get();
        if w > 0 && h > 0 {
            return (w, h);
        }
        self.images.borrow().as_ref().map(|i| (i.full.width, i.full.height)).or_else(|| self.cpu.borrow().as_ref().map(|c| (c.width, c.height))).unwrap_or((1, 1))
    }

    /// Mặt nạ cuối của một lớp có chỉnh sửa, lấy từ đệm nếu `mask` của lớp và mặt nạ AI không đổi.
    fn resolved_mask(&self, layer: &edp_core::Layer) -> Result<Mask, String> {
        let print = format!("{}|{:?}|{:?}", self.epoch.get(), self.source_dims(), layer.mask);
        if let Some((p, m)) = self.resolved.borrow().get(&layer.id) {
            if *p == print {
                return Ok(m.clone());
            }
        }
        let (w, h) = self.source_dims();
        if layer.mask.strokes.iter().any(|s| s.snap > 0.0) && self.guide.borrow().is_none() {
            let cpu = self.cpu.borrow();
            let img = cpu.as_ref().ok_or_else(|| "chưa gọi set_image".to_string())?;
            let (gw, gh) = grid_size(w, h);
            *self.guide.borrow_mut() = Some(Guide::from_image(img, gw, gh));
        }
        let m = resolve_layer_mask(layer, &self.masks.borrow(), self.guide.borrow().as_ref(), w, h)?;
        self.resolved.borrow_mut().insert(layer.id.clone(), (print, m.clone()));
        Ok(m)
    }

    /// Mặt nạ cho `render`: mặt nạ AI cộng mặt nạ cuối của các lớp bật có chỉnh sửa (khóa `layer:<id>`).
    fn masks_for(&self, recipe: &Recipe) -> Result<LayerMasks, String> {
        let mut out = self.masks.borrow().clone();
        for l in recipe.layers.iter().filter(|l| l.enabled && l.has_mask_edits()) {
            out.insert(l.mask_key(), self.resolved_mask(l)?);
        }
        Ok(out)
    }
}

impl Default for Editor {
    fn default() -> Self {
        Editor::new()
    }
}
