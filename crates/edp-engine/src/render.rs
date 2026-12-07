//! Render bằng wgpu: một compute pass hợp nhất cho mỗi vùng (tile); khi có clarity hoặc sharpen thì chia lượt với kết quả trung
//! gian f32 và lề chồng (halo) (spec GĐ1b3a). Ảnh vào/ra là texture `rgba16float` (ADR-005: lưu f16, tính f32 trong shader).
//! Không dùng `shader-f16`. Khử nhiễu (GĐ1b3b) thêm lượt `Den` và lượt non-local means ở đầu chuỗi.
use crate::gpu::{AdapterSelector, Gpu};
use crate::params::{DN_H_CHROMA_MAX, DN_H_LUMA_MAX, DN_PATCH_R, DN_SEARCH_R};
use crate::reference::tone;
use crate::reference::{self, detail, lut::Lut3D, RenderOpts};
use crate::shader::{self, OpSig, Stage};
use crate::spatial_gpu::{self, Geo};
use edp_core::{ImageBuf, LayerMasks, Recipe};
use std::borrow::Cow;
use std::collections::HashMap;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    region: [u32; 4],
    exposure: f32,
    lut_intensity: f32,
    lut_size: u32,
    curve_n: u32,
    wb: [[f32; 4]; 3],
    zones: [f32; 4],
    tone: [f32; 4],
    color: [f32; 4],
    hsl: [[f32; 4]; 8],
    grade: [[f32; 4]; 3],
    rect: [u32; 4],
    detail: [f32; 4],
    rect0: [u32; 4],
    imgsize: [f32; 4],
    layer_n: [u32; 4],
    layer_info: [[f32; 4]; 16],
    layer_temp: [[f32; 4]; 48],
    layer_color: [[f32; 4]; 16],
    layer_hsl: [[f32; 4]; 128],
    fx_n: [u32; 4],
    fx_par: [[f32; 4]; 12],
    fx_color: [[f32; 4]; 12],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct BlurParams {
    size: [u32; 2],
    radius: u32,
    axis: u32,
    sigma: f32,
    pad: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct NlmParams {
    size: [u32; 2],
    size0: [u32; 2],
    off: [u32; 2],
    flags: [u32; 2],
    h: [f32; 2],
    pad: [f32; 2],
}

struct Pipeline {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

/// Ảnh nguồn đã tải lên GPU (linear Rec.2020, f16).
pub struct GpuImage {
    texture: wgpu::Texture,
    pub width: u32,
    pub height: u32,
}

/// Kết quả một lần dispatch (sRGB mã hóa, f16), chưa đọc về CPU.
pub struct GpuOutput {
    texture: wgpu::Texture,
    pub width: u32,
    pub height: u32,
}

pub struct Renderer {
    pub gpu: Gpu,
    pipelines: HashMap<(OpSig, Stage), Pipeline>,
    blur: Option<Pipeline>,
    nlm: Option<Pipeline>,
    spatial: Option<spatial_gpu::SpatialPipelines>,
}

fn bge(binding: u32, v: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(v) }
}

/// Thêm mặt nạ vào binding 9 nếu lượt `stage` của `sig` có dùng lớp vùng.
fn push_mask<'a>(entries: &mut Vec<wgpu::BindGroupEntry<'a>>, sig: OpSig, stage: Stage, mask: Option<&'a wgpu::TextureView>) {
    if shader::stage_uses_layers(sig, stage) {
        if let Some(v) = mask {
            entries.push(bge(9, v));
        }
    }
}

fn align_up(v: u32, a: u32) -> u32 {
    v.div_ceil(a) * a
}

impl Renderer {
    pub async fn new(selector: &AdapterSelector) -> Result<Renderer, String> {
        Ok(Renderer { gpu: Gpu::request(selector).await?, pipelines: HashMap::new(), blur: None, nlm: None, spatial: None })
    }

    pub fn upload(&self, image: &ImageBuf) -> Result<GpuImage, String> {
        let limit = self.gpu.device.limits().max_texture_dimension_2d;
        if image.width == 0 || image.height == 0 || image.width > limit || image.height > limit {
            return Err(format!("kích thước ảnh {}x{} ngoài giới hạn texture {limit}", image.width, image.height));
        }
        let extent = wgpu::Extent3d { width: image.width, height: image.height, depth_or_array_layers: 1 };
        let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("edp-src"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let bits = image.to_rgba_f16_bits();
        self.gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&bits),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(image.width * 8), rows_per_image: Some(image.height) },
            extent,
        );
        Ok(GpuImage { texture, width: image.width, height: image.height })
    }

    fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
        wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::COMPUTE, ty, count: None }
    }

    fn tex_ty() -> wgpu::BindingType {
        wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }
    }

    /// Mặt nạ lớp vùng (GĐ2g): texture mảng R32Float đọc bằng `textureLoad` (không lọc).
    fn mask_ty() -> wgpu::BindingType {
        wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false }
    }

    /// Tải các mặt nạ (lớp vùng rồi hiệu ứng, mỗi mặt nạ một mặt phẳng; khác kích thước thì phóng về kích thước lớn nhất bằng lấy mẫu song tuyến tính trên CPU).
    fn mask_view(&self, masks: &[&edp_core::Mask]) -> wgpu::TextureView {
        let (mw, mh) = masks.iter().fold((1u32, 1u32), |a, m| (a.0.max(m.width), a.1.max(m.height)));
        let n = masks.len().max(1) as u32;
        let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("edp-masks"),
            size: wgpu::Extent3d { width: mw, height: mh, depth_or_array_layers: n },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (i, m) in masks.iter().enumerate() {
            let data: Vec<f32> = if m.width == mw && m.height == mh {
                m.data.clone()
            } else {
                let mut d = Vec::with_capacity(mw as usize * mh as usize);
                for y in 0..mh {
                    for x in 0..mw {
                        d.push(m.sample((x as f64 + 0.5) / mw as f64, (y as f64 + 0.5) / mh as f64) as f32);
                    }
                }
                d
            };
            self.gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: 0, z: i as u32 }, aspect: wgpu::TextureAspect::All },
                bytemuck::cast_slice(&data),
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(mw * 4), rows_per_image: Some(mh) },
                wgpu::Extent3d { width: mw, height: mh, depth_or_array_layers: 1 },
            );
        }
        texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
    }

    fn stex_ty(format: wgpu::TextureFormat) -> wgpu::BindingType {
        wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format, view_dimension: wgpu::TextureViewDimension::D2 }
    }

    fn buf_ty(ty: wgpu::BufferBindingType) -> wgpu::BindingType {
        wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None }
    }

    /// Các mục bind group layout của một lượt (phải khớp các binding mà shader của lượt đó dùng).
    fn stage_entries(sig: OpSig, stage: Stage) -> Vec<wgpu::BindGroupLayoutEntry> {
        let (uni, sb) = (Self::buf_ty(wgpu::BufferBindingType::Uniform), Self::buf_ty(wgpu::BufferBindingType::Storage { read_only: true }));
        let (f16, f32x4, r32) = (wgpu::TextureFormat::Rgba16Float, wgpu::TextureFormat::Rgba32Float, wgpu::TextureFormat::R32Float);
        let mut v = vec![Self::entry(2, uni)];
        match stage {
            Stage::Whole => {
                v.extend([Self::entry(0, Self::tex_ty()), Self::entry(1, Self::stex_ty(f16)), Self::entry(3, sb), Self::entry(4, sb)]);
            }
            Stage::Den => {
                v.extend([Self::entry(0, Self::tex_ty()), Self::entry(5, Self::stex_ty(f32x4))]);
            }
            Stage::Pre => {
                v.extend([Self::entry(0, Self::tex_ty()), Self::entry(3, sb), Self::entry(4, sb), Self::entry(5, Self::stex_ty(f32x4)), Self::entry(6, Self::stex_ty(r32))]);
            }
            Stage::Mid => {
                v.extend([Self::entry(3, sb), Self::entry(4, sb)]);
                if sig.clarity {
                    v.extend([Self::entry(7, Self::tex_ty()), Self::entry(8, Self::tex_ty())]);
                } else {
                    v.push(Self::entry(0, Self::tex_ty()));
                }
                if sig.sharpen {
                    v.extend([Self::entry(5, Self::stex_ty(f32x4)), Self::entry(6, Self::stex_ty(r32))]);
                } else {
                    v.push(Self::entry(1, Self::stex_ty(f16)));
                }
            }
            Stage::Post => {
                v.extend([Self::entry(7, Self::tex_ty()), Self::entry(8, Self::tex_ty()), Self::entry(1, Self::stex_ty(f16))]);
            }
        }
        if shader::stage_uses_layers(sig, stage) {
            v.push(Self::entry(9, Self::mask_ty()));
        }
        v
    }

    fn make_pipeline(&self, wgsl: String, entries: &[wgpu::BindGroupLayoutEntry]) -> Pipeline {
        let device = &self.gpu.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("edp-shader"), source: wgpu::ShaderSource::Wgsl(Cow::Owned(wgsl)) });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("edp-bgl"), entries });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("edp-pl"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("edp-pipeline"),
            layout: Some(&pl),
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        Pipeline { pipeline, layout }
    }

    fn ensure_pipeline(&mut self, sig: OpSig, stage: Stage) {
        if !self.pipelines.contains_key(&(sig, stage)) {
            let p = self.make_pipeline(shader::build_stage(sig, stage), &Self::stage_entries(sig, stage));
            self.pipelines.insert((sig, stage), p);
        }
    }

    fn ensure_blur(&mut self) {
        if self.blur.is_none() {
            let entries = [
                Self::entry(0, Self::tex_ty()),
                Self::entry(1, Self::stex_ty(wgpu::TextureFormat::R32Float)),
                Self::entry(2, Self::buf_ty(wgpu::BufferBindingType::Uniform)),
            ];
            self.blur = Some(self.make_pipeline(shader::build_blur(), &entries));
        }
    }

    fn ensure_nlm(&mut self) {
        if self.nlm.is_none() {
            let entries = [
                Self::entry(0, Self::tex_ty()),
                Self::entry(1, Self::stex_ty(wgpu::TextureFormat::Rgba32Float)),
                Self::entry(2, Self::buf_ty(wgpu::BufferBindingType::Uniform)),
            ];
            self.nlm = Some(self.make_pipeline(shader::build_nlm(), &entries));
        }
    }

    fn inter_texture(&self, label: &str, w: u32, h: u32, format: wgpu::TextureFormat) -> wgpu::Texture {
        self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    }

    /// Ghi hai lượt làm mờ (ngang rồi dọc) của mặt phẳng `input` ra `output`, dùng `tmp` làm trung gian. Phải gọi `ensure_blur` trước.
    #[allow(clippy::too_many_arguments)]
    fn encode_blur(&self, enc: &mut wgpu::CommandEncoder, input: &wgpu::Texture, tmp: &wgpu::Texture, output: &wgpu::Texture, w: u32, h: u32, sigma: f64) {
        let bp = self.blur.as_ref().expect("blur pipeline");
        let radius = detail::blur_radius(sigma) as u32;
        let view = |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor::default());
        for (axis, from, to) in [(0u32, input, tmp), (1u32, tmp, output)] {
            let params = BlurParams { size: [w, h], radius, axis, sigma: sigma as f32, pad: [0.0; 3] };
            let buf = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("edp-blur-params"),
                size: std::mem::size_of::<BlurParams>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.gpu.queue.write_buffer(&buf, 0, bytemuck::bytes_of(&params));
            let (fv, tv) = (view(from), view(to));
            let bg = self.gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("edp-blur-bg"),
                layout: &bp.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&fv) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&tv) },
                    wgpu::BindGroupEntry { binding: 2, resource: buf.as_entire_binding() },
                ],
            });
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-blur-pass"), timestamp_writes: None });
            pass.set_pipeline(&bp.pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
        }
    }

    fn storage_buffer(&self, label: &str, data: &[f32]) -> wgpu::Buffer {
        // buffer storage không được rỗng: dùng 4 phần tử 0 khi không có dữ liệu
        let dummy = [0.0f32; 4];
        let data = if data.is_empty() { &dummy[..] } else { data };
        let buf = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (data.len() * 4) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.gpu.queue.write_buffer(&buf, 0, bytemuck::cast_slice(data));
        buf
    }

    /// Gửi lệnh render vùng (x, y, w, h) của `src`. Không chờ GPU xong.
    pub fn dispatch(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32) -> Result<GpuOutput, String> {
        self.dispatch_with(recipe, lut, src, x, y, w, h, RenderOpts::default())
    }

    /// Như `dispatch` với tùy chọn (hệ số `scale` của sharpen). Có clarity hoặc sharpen thì chạy nhiều lượt trên vùng mở rộng
    /// (halo) và chỉ ghi phần lõi (x, y, w, h) ra.
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch_with(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32, opts: RenderOpts) -> Result<GpuOutput, String> {
        self.dispatch_with_masks(recipe, lut, src, x, y, w, h, opts, &LayerMasks::new())
    }

    /// Như `dispatch_with` kèm mặt nạ cho lớp vùng (GĐ2g, spec mục 3.3). Recipe có lớp bật mà thiếu mặt nạ thì lỗi `LAYER_MASK_MISSING`.
    /// Có hiệu ứng lọc không gian (GĐ1d10b) thì render vùng mở rộng rồi chạy chuỗi hiệu ứng và cắt về vùng yêu cầu; không có thì đi đường cũ.
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch_with_masks(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32, opts: RenderOpts, masks: &LayerMasks) -> Result<GpuOutput, String> {
        if w == 0 || h == 0 || x + w > src.width || y + h > src.height {
            return Err(format!("vùng ({x},{y},{w},{h}) không hợp lệ với ảnh {}x{}", src.width, src.height));
        }
        let prep = reference::prepare_with_masks(recipe, lut, masks)?;
        if prep.spatial.is_empty() {
            return self.dispatch_inner(recipe, lut, src, x, y, w, h, opts, masks);
        }
        // halo của hiệu ứng không gian: tổng (spec mục 2.4), cạnh dài của ảnh đầy đủ; vùng mở rộng cắt theo biên ảnh
        let halo = reference::spatial::spatial_halo(&prep.spatial, src.width.max(src.height) as f64);
        let (ex0, ey0) = (x.saturating_sub(halo), y.saturating_sub(halo));
        let (ex1, ey1) = ((x + w + halo).min(src.width), (y + h + halo).min(src.height));
        let base = self.dispatch_inner(recipe, lut, src, ex0, ey0, ex1 - ex0, ey1 - ey0, opts, masks)?;
        if self.spatial.is_none() {
            self.spatial = Some(spatial_gpu::SpatialPipelines::new(&self.gpu.device));
        }
        let sp_masks: Vec<&edp_core::Mask> = prep.spatial.iter().map(|f| f.mask).collect();
        let sp_view = self.mask_view(&sp_masks);
        let out = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("edp-spatial-out"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let ctx = spatial_gpu::Ctx { device: &self.gpu.device, queue: &self.gpu.queue, pipes: self.spatial.as_ref().expect("spatial pipelines") };
        let geo = Geo { origin: (ex0, ey0), size: (ex1 - ex0, ey1 - ey0), full: (src.width, src.height), cofs: (x - ex0, y - ey0), wh: (w, h) };
        let mut enc = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-spatial-enc") });
        spatial_gpu::encode_chain(&ctx, &mut enc, &base.texture, &prep.spatial, &sp_view, geo, &out);
        self.gpu.queue.submit([enc.finish()]);
        Ok(GpuOutput { texture: out, width: w, height: h })
    }

    /// Đường render cũ (không có hiệu ứng không gian): chuẩn bị, lượt clarity/sharpen/khử nhiễu và lượt hợp nhất.
    #[allow(clippy::too_many_arguments)]
    fn dispatch_inner(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32, opts: RenderOpts, masks: &LayerMasks) -> Result<GpuOutput, String> {
        if w == 0 || h == 0 || x + w > src.width || y + h > src.height {
            return Err(format!("vùng ({x},{y},{w},{h}) không hợp lệ với ảnh {}x{}", src.width, src.height));
        }
        let prep = reference::prepare_with_masks(recipe, lut, masks)?;
        let sig = OpSig {
            wb: prep.wb.is_some(),
            exposure: prep.exposure_ev != 0.0,
            zones: prep.zones.is_some(),
            contrast: prep.contrast_g.is_some(),
            curve: prep.curve_table.is_some(),
            lut: prep.lut.is_some(),
            sat: prep.color.as_ref().is_some_and(|c| c.saturation != 0.0),
            vib: prep.color.as_ref().is_some_and(|c| c.vibrance != 0.0),
            hsl: prep.color.as_ref().is_some_and(|c| c.hsl.is_some()),
            grade: prep.color.as_ref().is_some_and(|c| c.grade.is_some()),
            clarity: prep.clarity.is_some(),
            sharpen: prep.sharpen.is_some(),
            denoise: prep.denoise.is_some(),
            layers: !prep.layers.is_empty() || !prep.fx.is_empty(),
            output: opts.output,
        };
        // halo: tổng bán kính nhân của các phép lân cận; vùng tính mở rộng theo halo (cắt theo biên ảnh)
        let long_edge = src.width.max(src.height) as f64;
        let sigma_c = detail::clarity_sigma(long_edge);
        let sigma_s = prep.sharpen.map_or(0.0, |sh| detail::sharpen_sigma(sh.radius, opts.scale));
        let halo = if sig.clarity { detail::blur_radius(sigma_c) as u32 } else { 0 } + if sig.sharpen { detail::blur_radius(sigma_s) as u32 } else { 0 };
        let (ex0, ey0) = (x.saturating_sub(halo), y.saturating_sub(halo));
        let (ex1, ey1) = ((x + w + halo).min(src.width), (y + h + halo).min(src.height));
        let (ew, eh) = (ex1 - ex0, ey1 - ey0);
        // khử nhiễu: vùng vào của lượt Den mở rộng thêm halo khử nhiễu (cắt theo biên ảnh)
        let dn_halo = if sig.denoise { (DN_SEARCH_R + DN_PATCH_R) as u32 } else { 0 };
        let (dx0, dy0) = (ex0.saturating_sub(dn_halo), ey0.saturating_sub(dn_halo));
        let (dx1, dy1) = ((ex1 + dn_halo).min(src.width), (ey1 + dn_halo).min(src.height));
        let (dw, dh) = (dx1 - dx0, dy1 - dy0);
        let curve_f32: Vec<f32> = prep.curve_table.as_ref().map(|t| t.iter().map(|v| *v as f32).collect()).unwrap_or_default();
        let (lut_f32, lut_size, lut_k): (Vec<f32>, u32, f32) = match prep.lut {
            Some((l, k)) => (l.data.iter().map(|v| *v as f32).collect(), l.size as u32, k as f32),
            None => (Vec::new(), 0, 0.0),
        };
        let wb_rows = match &prep.wb {
            Some(m) => [
                [m[0][0] as f32, m[0][1] as f32, m[0][2] as f32, 0.0],
                [m[1][0] as f32, m[1][1] as f32, m[1][2] as f32, 0.0],
                [m[2][0] as f32, m[2][1] as f32, m[2][2] as f32, 0.0],
            ],
            None => [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
        };
        let zones = prep.zones.unwrap_or_default();
        let mut color = [0.0f32; 4];
        let mut hsl = [[0.0f32; 4]; 8];
        let mut grade = [[0.0f32; 4]; 3];
        color[2] = 0.5;
        if let Some(c) = &prep.color {
            color[0] = c.saturation as f32;
            color[1] = c.vibrance as f32;
            if let Some(bands) = &c.hsl {
                for (k, b) in bands.iter().enumerate() {
                    hsl[k] = [b.hue as f32, b.sat as f32, b.lum as f32, 0.0];
                }
            }
            if let Some(g) = &c.grade {
                color[2] = g.blending as f32;
                color[3] = g.balance as f32;
                for (k, w) in [g.shadows, g.midtones, g.highlights].iter().enumerate() {
                    grade[k] = [w.hue_deg.to_radians() as f32, w.sat as f32, w.lum as f32, 0.0];
                }
            }
        }
        let mut layer_info = [[0.0f32; 4]; 16];
        let mut layer_temp = [[0.0f32; 4]; 48];
        let mut layer_color = [[0.0f32; 4]; 16];
        let mut layer_hsl = [[0.0f32; 4]; 128];
        for (i, l) in prep.layers.iter().enumerate() {
            layer_info[i] = [l.opacity as f32, l.ev as f32, l.invert as u32 as f32, l.temp.is_some() as u32 as f32];
            let has_color = l.sat != 0.0 || l.vib != 0.0 || l.hsl.is_some();
            layer_color[i] = [l.sat as f32, l.vib as f32, l.hsl.is_some() as u32 as f32, has_color as u32 as f32];
            if let Some(bands) = &l.hsl {
                for (k, band) in bands.iter().enumerate() {
                    layer_hsl[8 * i + k] = [band.hue as f32, band.sat as f32, band.lum as f32, 0.0];
                }
            }
            if let Some(m) = &l.temp {
                for r in 0..3 {
                    layer_temp[3 * i + r] = [m[r][0] as f32, m[r][1] as f32, m[r][2] as f32, 0.0];
                }
            }
        }
        // hiệu ứng (GĐ1d10a): mặt nạ nối sau các lớp vùng; `fx_par.w` là chỉ số mặt nạ trong mảng
        let mut fx_par = [[0.0f32; 4]; 12];
        let mut fx_color = [[0.0f32; 4]; 12];
        for (k, f) in prep.fx.iter().enumerate() {
            fx_par[k] = [f.kind as f32, f.a as f32, f.grain_n as f32, (prep.layers.len() + k) as f32];
            fx_color[k] = [f.color[0] as f32, f.color[1] as f32, f.color[2] as f32, f.follow as f32];
        }
        let mut params = Params {
            region: [x, y, w, h],
            exposure: prep.exposure_ev as f32,
            lut_intensity: lut_k,
            lut_size,
            curve_n: curve_f32.len() as u32,
            wb: wb_rows,
            zones: [zones.shadows as f32, zones.highlights as f32, zones.whites as f32, zones.blacks as f32],
            tone: [prep.contrast_g.unwrap_or(1.0) as f32, tone::pivot() as f32, 0.0, 0.0],
            color,
            hsl,
            grade,
            rect: [x, y, w, h],
            detail: [prep.clarity.unwrap_or(0.0) as f32, prep.sharpen.map_or(0.0, |s| s.amount) as f32, prep.sharpen.map_or(0.0, |s| s.masking) as f32, 0.0],
            rect0: [0; 4],
            imgsize: [src.width as f32, src.height as f32, 0.0, 0.0],
            layer_n: [prep.layers.len() as u32, 0, 0, 0],
            layer_info,
            layer_temp,
            layer_color,
            layer_hsl,
            fx_n: [prep.fx.len() as u32, 0, 0, 0],
            fx_par,
            fx_color,
        };
        params.rect = [ex0, ey0, ew, eh];
        params.rect0 = [dx0, dy0, dw, dh];
        let mut mask_refs: Vec<&edp_core::Mask> = prep.layers.iter().map(|l| l.mask).collect();
        mask_refs.extend(prep.fx.iter().map(|f| f.mask));
        let mask_view = if sig.layers { Some(self.mask_view(&mask_refs)) } else { None };
        let mask_ref = mask_view.as_ref();
        let curve_buf = self.storage_buffer("edp-curve", &curve_f32);
        let lut_buf = self.storage_buffer("edp-lut", &lut_f32);
        let param_buf = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("edp-params"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.gpu.queue.write_buffer(&param_buf, 0, bytemuck::bytes_of(&params));
        let out_tex = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("edp-out"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor::default());
        let (src_view, out_view) = (view(&src.texture), view(&out_tex));
        let device = self.gpu.device.clone();
        let queue = self.gpu.queue.clone();
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-enc") });
        let (g_out, g_inter) = ((w.div_ceil(8), h.div_ceil(8)), (ew.div_ceil(8), eh.div_ceil(8)));
        // khử nhiễu: lượt Den (cân bằng trắng, phơi sáng, sang Oklab) rồi non-local means; các lượt sau đọc Lab đã khử nhiễu
        let lab1_view: Option<wgpu::TextureView> = if let Some(dn) = prep.denoise {
            self.ensure_pipeline(sig, Stage::Den);
            self.ensure_nlm();
            let f32x4 = wgpu::TextureFormat::Rgba32Float;
            let lab0 = self.inter_texture("edp-lab0", dw, dh, f32x4);
            let lab1 = self.inter_texture("edp-lab1", ew, eh, f32x4);
            let (l0v, l1v) = (view(&lab0), view(&lab1));
            {
                let p = &self.pipelines[&(sig, Stage::Den)];
                let mut den_entries = vec![bge(0, &src_view), wgpu::BindGroupEntry { binding: 2, resource: param_buf.as_entire_binding() }, bge(5, &l0v)];
                push_mask(&mut den_entries, sig, Stage::Den, mask_ref);
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("edp-bg-den"), layout: &p.layout, entries: &den_entries });
                let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-den"), timestamp_writes: None });
                pass.set_pipeline(&p.pipeline);
                pass.set_bind_group(0, &bg, &[]);
                pass.dispatch_workgroups(dw.div_ceil(8), dh.div_ceil(8), 1);
            }
            {
                let np = self.nlm.as_ref().expect("nlm pipeline");
                let nparams = NlmParams {
                    size: [ew, eh],
                    size0: [dw, dh],
                    off: [ex0 - dx0, ey0 - dy0],
                    flags: [(dn.luma > 0.0) as u32, (dn.chroma > 0.0) as u32],
                    h: [(dn.luma * DN_H_LUMA_MAX) as f32, (dn.chroma * DN_H_CHROMA_MAX) as f32],
                    pad: [0.0; 2],
                };
                let nbuf = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("edp-nlm-params"),
                    size: std::mem::size_of::<NlmParams>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                queue.write_buffer(&nbuf, 0, bytemuck::bytes_of(&nparams));
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("edp-bg-nlm"),
                    layout: &np.layout,
                    entries: &[bge(0, &l0v), bge(1, &l1v), wgpu::BindGroupEntry { binding: 2, resource: nbuf.as_entire_binding() }],
                });
                let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-nlm"), timestamp_writes: None });
                pass.set_pipeline(&np.pipeline);
                pass.set_bind_group(0, &bg, &[]);
                pass.dispatch_workgroups(g_inter.0, g_inter.1, 1);
            }
            Some(view(&lab1))
        } else {
            None
        };
        let src_in: &wgpu::TextureView = lab1_view.as_ref().unwrap_or(&src_view);
        if !sig.clarity && !sig.sharpen {
            self.ensure_pipeline(sig, Stage::Whole);
            let p = &self.pipelines[&(sig, Stage::Whole)];
            let mut whole_entries = vec![bge(0, src_in), bge(1, &out_view), wgpu::BindGroupEntry { binding: 2, resource: param_buf.as_entire_binding() }, wgpu::BindGroupEntry { binding: 3, resource: curve_buf.as_entire_binding() }, wgpu::BindGroupEntry { binding: 4, resource: lut_buf.as_entire_binding() }];
            push_mask(&mut whole_entries, sig, Stage::Whole, mask_ref);
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("edp-bg"), layout: &p.layout, entries: &whole_entries });
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-pass"), timestamp_writes: None });
            pass.set_pipeline(&p.pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.dispatch_workgroups(g_out.0, g_out.1, 1);
        } else {
            self.ensure_blur();
            for st in [Stage::Pre, Stage::Mid, Stage::Post] {
                if st != Stage::Pre || sig.clarity {
                    if st != Stage::Post || sig.sharpen {
                        self.ensure_pipeline(sig, st);
                    }
                }
            }
            let (f32x4, r32) = (wgpu::TextureFormat::Rgba32Float, wgpu::TextureFormat::R32Float);
            let uni = wgpu::BindGroupEntry { binding: 2, resource: param_buf.as_entire_binding() };
            let cur = wgpu::BindGroupEntry { binding: 3, resource: curve_buf.as_entire_binding() };
            let lutb = wgpu::BindGroupEntry { binding: 4, resource: lut_buf.as_entire_binding() };
            let tmp = self.inter_texture("edp-tmp", ew, eh, r32);
            // lượt tiền xử lý và làm mờ cho clarity
            let (mut a_tex, mut b_tex) = (None, None);
            if sig.clarity {
                let (a, lp, b) = (self.inter_texture("edp-a", ew, eh, f32x4), self.inter_texture("edp-lp", ew, eh, r32), self.inter_texture("edp-b", ew, eh, r32));
                {
                    let p = &self.pipelines[&(sig, Stage::Pre)];
                    let (av, lv) = (view(&a), view(&lp));
                    let mut pre_entries = vec![bge(0, src_in), uni.clone(), cur.clone(), lutb.clone(), bge(5, &av), bge(6, &lv)];
                    push_mask(&mut pre_entries, sig, Stage::Pre, mask_ref);
                    let bg = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("edp-bg-pre"), layout: &p.layout, entries: &pre_entries });
                    let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-pre"), timestamp_writes: None });
                    pass.set_pipeline(&p.pipeline);
                    pass.set_bind_group(0, &bg, &[]);
                    pass.dispatch_workgroups(g_inter.0, g_inter.1, 1);
                }
                self.encode_blur(&mut enc, &lp, &tmp, &b, ew, eh, sigma_c);
                a_tex = Some(a);
                b_tex = Some(b);
            }
            // lượt giữa
            let (mut c_tex, mut lc_tex) = (None, None);
            if sig.sharpen {
                c_tex = Some(self.inter_texture("edp-c", ew, eh, f32x4));
                lc_tex = Some(self.inter_texture("edp-lc", ew, eh, r32));
            }
            {
                let p = &self.pipelines[&(sig, Stage::Mid)];
                let in_views: Vec<wgpu::TextureView> = match (&a_tex, &b_tex) {
                    (Some(a), Some(b)) => vec![view(a), view(b)],
                    _ => Vec::new(),
                };
                let out_views: Vec<wgpu::TextureView> = match (&c_tex, &lc_tex) {
                    (Some(c), Some(l)) => vec![view(c), view(l)],
                    _ => Vec::new(),
                };
                let mut entries: Vec<wgpu::BindGroupEntry> = vec![uni.clone(), cur.clone(), lutb.clone()];
                if sig.clarity {
                    entries.extend([bge(7, &in_views[0]), bge(8, &in_views[1])]);
                } else {
                    entries.push(bge(0, src_in));
                }
                if sig.sharpen {
                    entries.extend([bge(5, &out_views[0]), bge(6, &out_views[1])]);
                } else {
                    entries.push(bge(1, &out_view));
                }
                push_mask(&mut entries, sig, Stage::Mid, mask_ref);
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("edp-bg-mid"), layout: &p.layout, entries: &entries });
                let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-mid"), timestamp_writes: None });
                pass.set_pipeline(&p.pipeline);
                pass.set_bind_group(0, &bg, &[]);
                let g = if sig.sharpen { g_inter } else { g_out };
                pass.dispatch_workgroups(g.0, g.1, 1);
            }
            // làm mờ cho sharpen và lượt cuối
            if sig.sharpen {
                let (c, lc) = (c_tex.as_ref().unwrap(), lc_tex.as_ref().unwrap());
                let b2 = self.inter_texture("edp-b2", ew, eh, r32);
                self.encode_blur(&mut enc, lc, &tmp, &b2, ew, eh, sigma_s);
                let p = &self.pipelines[&(sig, Stage::Post)];
                let (cv, bv) = (view(c), view(&b2));
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("edp-bg-post"),
                    layout: &p.layout,
                    entries: &[uni.clone(), bge(7, &cv), bge(8, &bv), bge(1, &out_view)],
                });
                let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-post"), timestamp_writes: None });
                pass.set_pipeline(&p.pipeline);
                pass.set_bind_group(0, &bg, &[]);
                pass.dispatch_workgroups(g_out.0, g_out.1, 1);
            }
        }
        queue.submit([enc.finish()]);
        Ok(GpuOutput { texture: out_tex, width: w, height: h })
    }

    /// Chờ GPU xong mọi việc đã gửi (chỉ có nghĩa trên native; trên trình duyệt không làm gì).
    pub fn wait_idle(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = self.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        }
    }

    /// Đẩy các lệnh tải lên đang chờ và chờ GPU xong (để đo riêng thời gian tải lên; chỉ có nghĩa trên native).
    pub fn flush(&self) {
        self.gpu.queue.submit(std::iter::empty());
        self.wait_idle();
    }

    /// Đọc kết quả về CPU thành ImageBuf (sRGB mã hóa, f32 từ f16).
    pub async fn readback(&self, out: &GpuOutput) -> Result<ImageBuf, String> {
        let (w, h) = (out.width, out.height);
        let bpr = align_up(w * 8, 256);
        let buffer = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("edp-readback"),
            size: bpr as u64 * h as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-rb-enc") });
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &out.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(h) },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.gpu.queue.submit([enc.finish()]);
        let (tx, rx) = futures_channel::oneshot::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.wait_idle();
        rx.await.map_err(|_| "kênh map bị hủy".to_string())?.map_err(|e| format!("map_async lỗi: {e}"))?;
        let mut bits: Vec<u16> = Vec::with_capacity(w as usize * h as usize * 4);
        {
            let view = buffer.slice(..).get_mapped_range().map_err(|e| format!("get_mapped_range lỗi: {e}"))?;
            let bytes: &[u8] = &view;
            for row in 0..h as usize {
                let start = row * bpr as usize;
                let row_bytes = &bytes[start..start + w as usize * 8];
                bits.extend(row_bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])));
            }
        }
        buffer.unmap();
        ImageBuf::from_rgba_f16_bits(w, h, &bits)
    }

    pub async fn render_region(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
        self.render_region_with(recipe, lut, src, x, y, w, h, RenderOpts::default()).await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn render_region_with(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32, opts: RenderOpts) -> Result<ImageBuf, String> {
        self.render_region_with_masks(recipe, lut, src, x, y, w, h, opts, &LayerMasks::new()).await
    }

    /// Như `render_region_with` kèm mặt nạ cho lớp vùng (GĐ2g); tọa độ mặt nạ theo ảnh nguồn nguyên.
    #[allow(clippy::too_many_arguments)]
    pub async fn render_region_with_masks(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32, opts: RenderOpts, masks: &LayerMasks) -> Result<ImageBuf, String> {
        let out = self.dispatch_with_masks(recipe, lut, src, x, y, w, h, opts, masks)?;
        self.readback(&out).await
    }

    /// Render cả ảnh một lần.
    pub async fn render(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
        self.render_with(recipe, lut, image, RenderOpts::default()).await
    }

    pub async fn render_with(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, opts: RenderOpts) -> Result<ImageBuf, String> {
        self.render_with_masks(recipe, lut, image, opts, &LayerMasks::new()).await
    }

    /// Như `render_with` kèm mặt nạ cho lớp vùng (GĐ2g).
    pub async fn render_with_masks(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, opts: RenderOpts, masks: &LayerMasks) -> Result<ImageBuf, String> {
        let src = self.upload(image)?;
        self.render_region_with_masks(recipe, lut, &src, 0, 0, image.width, image.height, opts, masks).await
    }

    /// Render theo tile `tile_w` x `tile_h` rồi ghép lại (tile cuối có thể nhỏ hơn).
    pub async fn render_tiled(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, tile_w: u32, tile_h: u32) -> Result<ImageBuf, String> {
        self.render_tiled_with(recipe, lut, image, tile_w, tile_h, RenderOpts::default()).await
    }

    pub async fn render_tiled_with(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, tile_w: u32, tile_h: u32, opts: RenderOpts) -> Result<ImageBuf, String> {
        self.render_tiled_with_masks(recipe, lut, image, tile_w, tile_h, opts, &LayerMasks::new()).await
    }

    /// Như `render_tiled_with` kèm mặt nạ cho lớp vùng (GĐ2g); mọi tile dùng cùng mặt nạ theo tọa độ toàn ảnh.
    #[allow(clippy::too_many_arguments)]
    pub async fn render_tiled_with_masks(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, tile_w: u32, tile_h: u32, opts: RenderOpts, masks: &LayerMasks) -> Result<ImageBuf, String> {
        if tile_w == 0 || tile_h == 0 {
            return Err("kích thước tile bằng 0".into());
        }
        let src = self.upload(image)?;
        let mut out = ImageBuf::zeros(image.width, image.height);
        let mut y = 0;
        while y < image.height {
            let h = tile_h.min(image.height - y);
            let mut x = 0;
            while x < image.width {
                let w = tile_w.min(image.width - x);
                let tile = self.render_region_with_masks(recipe, lut, &src, x, y, w, h, opts, masks).await?;
                for j in 0..h {
                    for i in 0..w {
                        out.set_pixel(x + i, y + j, tile.pixel(i, j));
                    }
                }
                x += w;
            }
            y += h;
        }
        Ok(out)
    }
}
