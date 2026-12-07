//! Phiên Editor (spec GĐ1d6c1 mục 4.2): giữ proxy đã upload lên GPU (bản đầy đủ và bản thu nửa cho lúc kéo) cùng mặt nạ lớp vùng, render theo Recipe ra RGBA8 cho canvas,
//! ước lượng cân bằng trắng trong trình duyệt. Các hàm async nhận `&self` (wasm-bindgen không cho `&mut self` ở hàm async): trạng thái nằm trong `RefCell`,
//! lấy ra trong lúc await rồi trả lại, nên các lần gọi phải tuần tự.
use edp_core::mask_resolve::{grid_size, resolve_effect_masks, resolve_layer_mask_on_grid};
use edp_core::{Guide, ImageBuf, LayerMasks, Mask, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::{GpuImage, Renderer};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

/// Hai bản của cùng một ảnh trên GPU: đầy đủ và bản thu nửa (cạnh dài chia 2) cho khung tạm khi kéo.
struct Images {
    full: GpuImage,
    /// Bản dùng khi kéo (spec GĐ1d6c1 mục 4.1): **1/2** mỗi chiều so với ảnh đầy đủ. Trước 2026-12-07 là 1/4; chủ dự án thấy
    /// ảnh mờ khi vẽ vì bản 1/4 (450 px) bị kéo lên khung xem ~900 px. Ảnh proxy là 1800 px nên bản nửa (900 px) nét đúng
    /// bằng khung xem lúc vừa khung, vẫn nhanh hơn bản đầy đủ khoảng 2,5 lần.
    half: GpuImage,
}

/// Cạnh dài của lưới mặt nạ cho khung tạm khi kéo (lưới thật là 1024: dựng lại cả lớp mỗi khung tốn 3,5 ms ở 100 điểm và 21 ms ở 800 điểm, đo 2026-12-06).
const FAST_MASK_LONG: u32 = 256;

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
    /// Đệm mặt nạ hiệu ứng: (dấu vân tay epoch + lưới + mô tả effects, danh sách mặt nạ). Hiệu ứng không đổi khi vẽ/ kéo thanh nên dựng lại mỗi khung là thừa (halo ở lưới 1024 tốn 178 ms, đo 2026-12-06).
    effects_cache: RefCell<Option<(String, Vec<(String, Mask)>)>>,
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
        Editor { renderer: RefCell::new(None), images: RefCell::new(None), cpu: RefCell::new(None), masks: RefCell::new(LayerMasks::new()), src_size: Cell::new((0, 0)), resolved: RefCell::new(BTreeMap::new()), epoch: Cell::new(0), guide: RefCell::new(None), effects_cache: RefCell::new(None) }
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
        // bản tạm khi kéo: thu nửa (cạnh dài chia 2), đủ nét ở khung xem vừa khung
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
        *self.effects_cache.borrow_mut() = None;
        Ok(())
    }

    /// Nạp mặt nạ mềm da, người và quần áo (cùng kích thước, giá trị [0, 1]); `background` = 1 − `person` (như `edp-auto render`).
    pub fn set_masks(&self, width: u32, height: u32, skin: Vec<f32>, person: Vec<f32>, clothes: Vec<f32>) -> Result<(), JsValue> {
        let skin = Mask::new(width, height, skin).map_err(err)?;
        let person = Mask::new(width, height, person).map_err(err)?;
        let clothes = Mask::new(width, height, clothes).map_err(err)?;
        // Giữ các object mask (CR-012) đã nạp: tải lại mặt nạ AI sau khi xóa vật thể
        // không được làm mất chúng, nếu không lớp object báo LAYER_MASK_MISSING.
        let mut m = self.masks.borrow_mut();
        edp_core::set_builtin_masks(&mut m, skin, person, clothes);
        drop(m);
        self.resolved.borrow_mut().clear();
        self.epoch.set(self.epoch.get() + 1);
        Ok(())
    }

    /// Nạp một object mask theo semantic; các object mask độc lập cùng tồn tại với built-in masks.
    pub fn set_object_mask(&self, semantic: String, width: u32, height: u32, data: Vec<f32>) -> Result<(), JsValue> {
        let mask = Mask::new(width, height, data).map_err(err)?;
        self.masks.borrow_mut().insert(format!("object:{semantic}"), mask);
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

    /// Kích thước lưới mặt nạ cuối `[w, h]` (từ kích thước ảnh gốc, hoặc ảnh đang nạp nếu chưa đặt). `fast`: lưới thô của khung tạm khi kéo.
    pub fn mask_grid(&self, fast: Option<bool>) -> Vec<u32> {
        let (gw, gh) = self.mask_dims(fast.unwrap_or(false));
        vec![gw, gh]
    }

    /// Mặt nạ cuối (trước `invert` và `opacity`, giá trị [0, 1], hàng trước, theo `mask_grid`) của lớp `layer_id` trong Recipe, để vẽ lớp phủ vùng.
    /// `fast`: lưới thô như khung tạm khi kéo (dùng chung đệm với `render`).
    pub fn layer_mask(&self, recipe_json: String, layer_id: String, fast: Option<bool>) -> Result<Vec<f32>, JsValue> {
        let recipe = Recipe::from_json(&recipe_json).map_err(err)?;
        let layer = recipe.layers.iter().find(|l| l.id == layer_id).ok_or_else(|| err(format!("không có lớp {layer_id}")))?;
        let m = self.resolved_mask(layer, fast.unwrap_or(false)).map_err(err)?;
        Ok(m.data)
    }

    /// Render theo Recipe; `half` chọn bản thu nửa (lúc kéo). `full_long_edge` là cạnh dài của ảnh gốc: `scale` = cạnh dài ảnh dùng / `full_long_edge` (chỉ sharpen dùng).
    /// Trả RGBA8 sRGB (alpha 255), kích thước của ảnh dùng, để vẽ bằng `putImageData`.
    pub async fn render(&self, recipe_json: String, half: bool, full_long_edge: u32) -> Result<Vec<u8>, JsValue> {
        let recipe = Recipe::from_json(&recipe_json).map_err(err)?;
        // khung tạm khi kéo (`half`): mặt nạ ở lưới thô và ảnh thu nửa
        let masks = self.masks_for(&recipe, half).map_err(err)?;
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

    /// Kích thước (rộng, cao) của ảnh đầy đủ và của bản dùng khi kéo, dạng `[w, h, hw, hh]`; rỗng nếu chưa có ảnh.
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
        *self.effects_cache.borrow_mut() = None;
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

    /// Lưới mặt nạ cuối của lớp: 1024 cạnh dài (spec GĐ1d6c3b mục 5); `fast` (khung tạm khi kéo) dùng 256 để dựng nhanh.
    fn mask_dims(&self, fast: bool) -> (u32, u32) {
        let (w, h) = self.source_dims();
        let (gw, gh) = grid_size(w, h);
        if !fast || gw.max(gh) <= FAST_MASK_LONG {
            return (gw, gh);
        }
        let s = FAST_MASK_LONG as f64 / gw.max(gh) as f64;
        (((gw as f64 * s).round() as u32).max(1), ((gh as f64 * s).round() as u32).max(1))
    }

    /// Mặt nạ cuối của một lớp có chỉnh sửa, lấy từ đệm nếu `mask` của lớp và mặt nạ AI không đổi.
    fn resolved_mask(&self, layer: &edp_core::Layer, fast: bool) -> Result<Mask, String> {
        // Khung tạm khi kéo: nét thông minh vẽ như cọ thường, đúng như `BrushLayer` chỉ gắn `snap` lúc thả chuột. Nhờ vậy khung tạm
        // dựng được ở lưới thô và không cần `Guide`. Trước 2026-12-07 lớp có nét snap bị ép về lưới 1024, cắt lại từng nét mỗi
        // khung: lớp Quần áo của chủ dự án (13 nét snap 50, 354 điểm) kéo cọ rất giật. Thả chuột (`fast = false`) mới cắt theo biên.
        let simple;
        let layer = if fast && layer.mask.strokes.iter().any(|s| s.snap > 0.0) {
            simple = layer.without_snap();
            &simple
        } else {
            layer
        };
        let (gw, gh) = self.mask_dims(fast);
        let print = format!("{}|{gw}x{gh}|{:?}", self.epoch.get(), layer.mask);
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
        let m = resolve_layer_mask_on_grid(layer, &self.masks.borrow(), self.guide.borrow().as_ref(), gw, gh)?;
        self.resolved.borrow_mut().insert(layer.id.clone(), (print, m.clone()));
        Ok(m)
    }

    /// Mặt nạ cho `render`: mặt nạ AI cộng mặt nạ cuối của các lớp bật có chỉnh sửa (khóa `layer:<id>`).
    fn masks_for(&self, recipe: &Recipe, fast: bool) -> Result<LayerMasks, String> {
        let mut out = self.masks.borrow().clone();
        for l in recipe.layers.iter().filter(|l| l.enabled && l.has_mask_edits()) {
            out.insert(l.mask_key(), self.resolved_mask(l, fast)?);
        }
        // hiệu ứng (GĐ1d10a): mặt nạ cuối `layer:fx-<id>` dựng mỗi lần render, không cần cọ thông minh (guide);
        // khi kéo dựng ở lưới thô như mặt nạ lớp (khung tạm, thả thì dựng lại đầy đủ)
        if recipe.effects.iter().any(|e| e.is_active()) {
            let (gw, gh) = self.mask_dims(fast);
            // dựng lại chỉ khi epoch (mặt nạ AI), lưới hay chính effects đổi
            let print = format!("{}|{gw}x{gh}|{:?}", self.epoch.get(), recipe.effects);
            let cached = {
                let c = self.effects_cache.borrow();
                match c.as_ref() {
                    Some((p, v)) if *p == print => Some(v.clone()),
                    _ => None,
                }
            };
            let masks = match cached {
                Some(v) => v,
                None => {
                    let v = resolve_effect_masks(&recipe.effects, &self.masks.borrow(), None, gw, gh)?;
                    *self.effects_cache.borrow_mut() = Some((print, v.clone()));
                    v
                }
            };
            for (k, m) in masks {
                out.insert(k, m);
            }
        }
        Ok(out)
    }
}

impl Default for Editor {
    fn default() -> Self {
        Editor::new()
    }
}
