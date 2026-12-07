//! Hiệu ứng lọc không gian trên GPU (GĐ1d10b, spec mục 3). Công thức khớp từng bước với `reference/spatial.rs` (CPU là chuẩn):
//! tách vùng sáng, Gaussian tách trục (trọng số từ `detail::kernel_weights`, chia tổng trọng số), trộn screen, cộng, lerp,
//! tia sáng (24 mẫu) và sắc sai. Chỉ gọi khi có hiệu ứng không gian đang hoạt động; đường cũ không đi qua đây.
//! Chuỗi dùng hai texture rgba16f ping-pong (ảnh đang xử lý); vùng trung gian (sáng, làm mờ) là rgba32f.
use crate::reference::detail;
use crate::reference::spatial::{self, PreparedSpatial};
use bytemuck::Zeroable;
use edp_core::effects::FxType;
use std::borrow::Cow;

/// Tham số dùng chung của mọi lượt. Bố cục khớp struct `SpU` của WGSL (96 byte, xem test).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct SpU {
    /// Cỡ vùng mở rộng E.
    size: [u32; 2],
    /// Góc E trong ảnh đầy đủ.
    origin: [u32; 2],
    /// Cỡ ảnh đầy đủ (chuẩn hóa tọa độ mặt nạ, tâm sắc sai, nguồn tia).
    full: [u32; 2],
    /// Góc vùng yêu cầu trong E (dùng khi cắt).
    cofs: [u32; 2],
    /// Bán kính nhân Gaussian (lượt làm mờ).
    radius: u32,
    /// 0 ngang, 1 dọc (lượt làm mờ).
    axis: u32,
    /// Chỉ số mặt nạ trong mảng mặt nạ hiệu ứng không gian.
    layer: u32,
    /// 0 glow, 1 halation, 2 soft, 3 blur, 4 rays, 5 chroma.
    kind: u32,
    /// Tổng trọng số Gaussian (lượt làm mờ).
    wsum: f32,
    /// Ngưỡng tách vùng sáng t ∈ [0, 0,95].
    thr: f32,
    /// opacity/100 và intensity/100.
    opacity: f32,
    intensity: f32,
    /// Màu mã hóa (HSV→RGB, không tuyến tính hóa).
    color: [f32; 4],
    /// Nguồn tia (điểm ảnh đầy đủ).
    src: [f32; 2],
    /// Độ dài tia (điểm ảnh đầy đủ).
    lpx: f32,
    /// Hệ số lệch sắc sai: d / (L/2).
    kk: f32,
}

const HEADER: &str = r#"
struct SpU {
    size: vec2<u32>,
    origin: vec2<u32>,
    full: vec2<u32>,
    cofs: vec2<u32>,
    radius: u32,
    axis: u32,
    layer: u32,
    kind: u32,
    wsum: f32,
    thr: f32,
    opacity: f32,
    intensity: f32,
    color: vec4<f32>,
    src: vec2<f32>,
    lpx: f32,
    kk: f32,
};
"#;

/// Tách vùng sáng: H = e · clamp((Y − t) / (1 − t), 0, 1), Y theo hệ số Rec.709 trên giá trị mã hóa.
const EXTRACT: &str = r#"
@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba32float, write>;
@group(0) @binding(2) var<uniform> U: SpU;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= U.size.x || gid.y >= U.size.y) {
        return;
    }
    let p = vec2<i32>(i32(gid.x), i32(gid.y));
    let e = textureLoad(src, p, 0).rgb;
    let y = 0.2126 * e.r + 0.7152 * e.g + 0.0722 * e.b;
    let h = clamp((y - U.thr) / (1.0 - U.thr), 0.0, 1.0);
    textureStore(dst, p, vec4<f32>(e * h, 0.0));
}
"#;

/// Một lượt Gaussian tách trục: kẹp tọa độ vào biên E, cộng theo thứ tự k tăng dần, chia `wsum` (như `blur_axis`).
const BLUR: &str = r#"
@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba32float, write>;
@group(0) @binding(2) var<uniform> U: SpU;
@group(0) @binding(3) var<storage, read> wts: array<f32>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= U.size.x || gid.y >= U.size.y) {
        return;
    }
    let r = i32(U.radius);
    let maxc = vec2<i32>(i32(U.size.x) - 1, i32(U.size.y) - 1);
    let p0 = vec2<i32>(i32(gid.x), i32(gid.y));
    var s = vec4<f32>(0.0, 0.0, 0.0, 0.0);
    for (var k = 0; k <= 2 * r; k = k + 1) {
        let i = k - r;
        var p = p0;
        if (U.axis == 0u) {
            p.x = clamp(p0.x + i, 0, maxc.x);
        } else {
            p.y = clamp(p0.y + i, 0, maxc.y);
        }
        s = s + wts[u32(k)] * textureLoad(src, p, 0);
    }
    // alpha mang tổng trọng số mặt nạ (làm mờ chuẩn hóa của Blur); các đường khác ghi 0 nên không ảnh hưởng
    textureStore(dst, p0, s / U.wsum);
}
"#;

/// Lượt chuẩn bị cho Blur: (e · m, m) với m là mặt nạ của hiệu ứng tại pixel (lấy mẫu như lượt trộn).
const PREMUL: &str = r#"
@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba32float, write>;
@group(0) @binding(2) var<uniform> U: SpU;
@group(0) @binding(4) var masks: texture_2d_array<f32>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= U.size.x || gid.y >= U.size.y) {
        return;
    }
    let p = vec2<i32>(i32(gid.x), i32(gid.y));
    let e = textureLoad(src, p, 0).rgb;
    let c = vec2<f32>(f32(U.origin.x + gid.x) + 0.5, f32(U.origin.y + gid.y) + 0.5);
    let w = sp_mask(U.layer, c / vec2<f32>(U.full));
    textureStore(dst, p, vec4<f32>(e * w, w));
}
"#;

/// Mặt nạ lấy mẫu song tuyến tính như `Mask::sample` của CPU (tọa độ ảnh đầy đủ). Cần khai báo `masks` ở module (lượt trộn và lượt `PREMUL`).
const MASKFN: &str = r#"
fn sp_mask(layer: u32, uv: vec2<f32>) -> f32 {
    let dims = vec2<i32>(textureDimensions(masks));
    let f = uv * vec2<f32>(dims) - vec2<f32>(0.5);
    let f0 = floor(f);
    let t = f - f0;
    let i0 = vec2<i32>(f0);
    let hi = dims - vec2<i32>(1, 1);
    let p0 = clamp(i0, vec2<i32>(0, 0), hi);
    let p1 = clamp(i0 + vec2<i32>(1, 1), vec2<i32>(0, 0), hi);
    let li = i32(layer);
    let a = textureLoad(masks, vec2<i32>(p0.x, p0.y), li, 0).r;
    let b = textureLoad(masks, vec2<i32>(p1.x, p0.y), li, 0).r;
    let c = textureLoad(masks, vec2<i32>(p0.x, p1.y), li, 0).r;
    let d = textureLoad(masks, vec2<i32>(p1.x, p1.y), li, 0).r;
    let top = a * (1.0 - t.x) + b * t.x;
    let bottom = c * (1.0 - t.x) + d * t.x;
    return top * (1.0 - t.y) + bottom * t.y;
}
"#;

/// Trộn một hiệu ứng: `cur` là ảnh đang xử lý, `aux` là B (làm mờ của H hoặc của e) hoặc H (tia) hoặc chính `cur` (sắc sai).
/// `a = 0` thì điểm ảnh giữ nguyên bit.
const COMPOSE: &str = r#"
@group(0) @binding(0) var cur: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba16float, write>;
@group(0) @binding(2) var<uniform> U: SpU;
@group(0) @binding(3) var aux: texture_2d<f32>;
@group(0) @binding(4) var masks: texture_2d_array<f32>;

// Lấy mẫu song tuyến tính của bộ đệm E tại tâm pixel p + off (đơn vị điểm ảnh); kẹp vào biên E (như `sample` của CPU).
// Tính từ độ lệch `off` chứ không từ tọa độ tuyệt đối: làm tròn f32 không phụ thuộc gốc E, nên tile giống từng bit toàn ảnh.
fn sp_bilinear(t: texture_2d<f32>, p: vec2<i32>, off: vec2<f32>) -> vec3<f32> {
    let f0 = floor(off);
    let tx = off.x - f0.x;
    let ty = off.y - f0.y;
    let base = p + vec2<i32>(i32(f0.x), i32(f0.y));
    let maxc = vec2<i32>(i32(U.size.x) - 1, i32(U.size.y) - 1);
    let xa = clamp(base.x, 0, maxc.x);
    let xb = clamp(base.x + 1, 0, maxc.x);
    let ya = clamp(base.y, 0, maxc.y);
    let yb = clamp(base.y + 1, 0, maxc.y);
    let p00 = textureLoad(t, vec2<i32>(xa, ya), 0).rgb;
    let p10 = textureLoad(t, vec2<i32>(xb, ya), 0).rgb;
    let p01 = textureLoad(t, vec2<i32>(xa, yb), 0).rgb;
    let p11 = textureLoad(t, vec2<i32>(xb, yb), 0).rgb;
    let top = p00 * (1.0 - tx) + p10 * tx;
    let bot = p01 * (1.0 - tx) + p11 * tx;
    return top * (1.0 - ty) + bot * ty;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= U.size.x || gid.y >= U.size.y) {
        return;
    }
    let p = vec2<i32>(i32(gid.x), i32(gid.y));
    let e = textureLoad(cur, p, 0).rgb;
    let c = vec2<f32>(f32(U.origin.x + gid.x) + 0.5, f32(U.origin.y + gid.y) + 0.5);
    let w = sp_mask(U.layer, c / vec2<f32>(U.full));
    let a = U.opacity * U.intensity * w;
    var o = e;
    if (a > 0.0) {
        if (U.kind == 0u) {
            let t = a * U.color.rgb * textureLoad(aux, p, 0).rgb;
            o = vec3<f32>(1.0) - (vec3<f32>(1.0) - e) * (vec3<f32>(1.0) - t);
        } else if (U.kind == 1u) {
            o = e + a * U.color.rgb * textureLoad(aux, p, 0).rgb;
        } else if (U.kind == 2u) {
            let b = textureLoad(aux, p, 0).rgb;
            let s = vec3<f32>(1.0) - (vec3<f32>(1.0) - e) * (vec3<f32>(1.0) - b);
            o = e * (1.0 - a) + s * a;
        } else if (U.kind == 3u) {
            // Blur: làm mờ chuẩn hóa theo mặt nạ, B = blur(e·m) / blur(m) (alpha của aux = blur(m)); dưới ngưỡng giữ pixel gốc
            let bb = textureLoad(aux, p, 0);
            var b = e;
            if (f32(bb.a) > 1e-6) {
                b = bb.rgb / bb.a;
            }
            o = e * (1.0 - a) + b * a;
        } else if (U.kind == 4u) {
            let dx = U.src.x - c.x;
            let dy = U.src.y - c.y;
            let dist = sqrt(dx * dx + dy * dy);
            var ux: f32 = 0.0;
            var uy: f32 = 0.0;
            if (dist >= 1.0) {
                ux = dx / dist;
                uy = dy / dist;
            }
            var acc = vec3<f32>(0.0, 0.0, 0.0);
            var wsum: f32 = 0.0;
            for (var s = 1; s <= 24; s = s + 1) {
                let t = f32(s) / 24.0;
                let ws = 1.0 - f32(s) / 25.0;
                acc = acc + ws * sp_bilinear(aux, p, vec2<f32>(ux * U.lpx * t, uy * U.lpx * t));
                wsum = wsum + ws;
            }
            o = vec3<f32>(1.0) - (vec3<f32>(1.0) - e) * (vec3<f32>(1.0) - a * U.color.rgb * (acc / wsum));
        } else {
            let ox = (c.x - f32(U.full.x) / 2.0) * U.kk;
            let oy = (c.y - f32(U.full.y) / 2.0) * U.kk;
            let r = sp_bilinear(cur, p, vec2<f32>(ox, oy)).r;
            let bl = sp_bilinear(cur, p, vec2<f32>(-ox, -oy)).b;
            let aw = U.opacity * w;
            o = e * (1.0 - aw) + vec3<f32>(r, e.g, bl) * aw;
        }
    }
    textureStore(dst, p, vec4<f32>(clamp(o, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));
}
"#;

/// Hình học của chuỗi: vùng mở rộng E (góc `origin`, cỡ `size`) trong ảnh đầy đủ `full`; vùng yêu cầu bắt đầu tại `cofs` trong E, cỡ `wh`.
#[derive(Clone, Copy)]
pub(crate) struct Geo {
    pub origin: (u32, u32),
    pub size: (u32, u32),
    pub full: (u32, u32),
    pub cofs: (u32, u32),
    pub wh: (u32, u32),
}

/// Pipeline của ba lượt (tách sáng, làm mờ, trộn), tạo một lần cho mỗi `Renderer`.
pub(crate) struct SpatialPipelines {
    extract: wgpu::ComputePipeline,
    extract_bgl: wgpu::BindGroupLayout,
    blur: wgpu::ComputePipeline,
    blur_bgl: wgpu::BindGroupLayout,
    compose: wgpu::ComputePipeline,
    compose_bgl: wgpu::BindGroupLayout,
    premul: wgpu::ComputePipeline,
    premul_bgl: wgpu::BindGroupLayout,
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::COMPUTE, ty, count: None }
}

fn sampled(binding: u32, dim: wgpu::TextureViewDimension) -> wgpu::BindGroupLayoutEntry {
    entry(binding, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: dim, multisampled: false })
}

fn stored(binding: u32, format: wgpu::TextureFormat) -> wgpu::BindGroupLayoutEntry {
    entry(binding, wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format, view_dimension: wgpu::TextureViewDimension::D2 })
}

fn uniform_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    entry(binding, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None })
}

fn read_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    entry(binding, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None })
}

fn pipe(device: &wgpu::Device, wgsl: String, entries: &[wgpu::BindGroupLayoutEntry]) -> (wgpu::ComputePipeline, wgpu::BindGroupLayout) {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("edp-spatial-shader"), source: wgpu::ShaderSource::Wgsl(Cow::Owned(wgsl)) });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("edp-spatial-bgl"), entries });
    let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("edp-spatial-pl"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("edp-spatial-pipeline"),
        layout: Some(&pl),
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    (pipeline, layout)
}

impl SpatialPipelines {
    pub(crate) fn new(device: &wgpu::Device) -> SpatialPipelines {
        let (extract, extract_bgl) = pipe(device, format!("{}{}", HEADER, EXTRACT), &[sampled(0, wgpu::TextureViewDimension::D2), stored(1, wgpu::TextureFormat::Rgba32Float), uniform_entry(2)]);
        let (blur, blur_bgl) = pipe(device, format!("{}{}", HEADER, BLUR), &[sampled(0, wgpu::TextureViewDimension::D2), stored(1, wgpu::TextureFormat::Rgba32Float), uniform_entry(2), read_entry(3)]);
        let (compose, compose_bgl) = pipe(
            device,
            format!("{}{}{}", HEADER, COMPOSE, MASKFN),
            &[sampled(0, wgpu::TextureViewDimension::D2), stored(1, wgpu::TextureFormat::Rgba16Float), uniform_entry(2), sampled(3, wgpu::TextureViewDimension::D2), sampled(4, wgpu::TextureViewDimension::D2Array)],
        );
        let (premul, premul_bgl) = pipe(
            device,
            format!("{}{}{}", HEADER, PREMUL, MASKFN),
            &[sampled(0, wgpu::TextureViewDimension::D2), stored(1, wgpu::TextureFormat::Rgba32Float), uniform_entry(2), sampled(4, wgpu::TextureViewDimension::D2Array)],
        );
        SpatialPipelines { extract, extract_bgl, blur, blur_bgl, compose, compose_bgl, premul, premul_bgl }
    }
}

/// Ngữ cảnh gọi: thiết bị, hàng đợi và pipeline.
pub(crate) struct Ctx<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub pipes: &'a SpatialPipelines,
}

fn texture(device: &wgpu::Device, w: u32, h: u32, format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("edp-spatial-tex"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

fn view(t: &wgpu::Texture) -> wgpu::TextureView {
    t.create_view(&wgpu::TextureViewDescriptor::default())
}

fn at(t: &wgpu::Texture, x: u32, y: u32) -> wgpu::TexelCopyTextureInfo<'_> {
    wgpu::TexelCopyTextureInfo { texture: t, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All }
}

fn extent(w: u32, h: u32) -> wgpu::Extent3d {
    wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }
}

fn bind(binding: u32, v: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(v) }
}

fn buf(binding: u32, b: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource: b.as_entire_binding() }
}

/// Buffer uniform mới cho từng lượt (không dùng chung: `write_buffer` của các lượt sẽ ghi đè nhau trước khi chạy).
fn uniform<T: bytemuck::Pod>(c: &Ctx, v: &T) -> wgpu::Buffer {
    let b = c.device.create_buffer(&wgpu::BufferDescriptor { label: Some("edp-spatial-u"), size: std::mem::size_of::<T>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    c.queue.write_buffer(&b, 0, bytemuck::bytes_of(v));
    b
}

fn run(enc: &mut wgpu::CommandEncoder, p: &wgpu::ComputePipeline, bg: &wgpu::BindGroup, size: (u32, u32)) {
    let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-spatial-pass"), timestamp_writes: None });
    pass.set_pipeline(p);
    pass.set_bind_group(0, bg, &[]);
    pass.dispatch_workgroups(size.0.div_ceil(8), size.1.div_ceil(8), 1);
}

fn base(geo: Geo) -> SpU {
    SpU { size: [geo.size.0, geo.size.1], origin: [geo.origin.0, geo.origin.1], full: [geo.full.0, geo.full.1], cofs: [geo.cofs.0, geo.cofs.1], ..SpU::zeroed() }
}

fn kind_code(k: FxType) -> u32 {
    match k {
        FxType::Glow => 0,
        FxType::Halation => 1,
        FxType::Soft => 2,
        FxType::Blur => 3,
        FxType::Rays => 4,
        // chỉ các kiểu không gian đi qua đây; các kiểu khác không bao giờ vào danh sách
        _ => 5,
    }
}

fn threshold(f: &PreparedSpatial) -> f32 {
    (f.threshold / 100.0).min(0.95) as f32
}

fn extract(c: &Ctx, enc: &mut wgpu::CommandEncoder, geo: Geo, src: &wgpu::Texture, dst: &wgpu::Texture, thr: f32) {
    let u = SpU { thr, ..base(geo) };
    let ub = uniform(c, &u);
    let (sv, dv) = (view(src), view(dst));
    let bg = c.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("edp-spatial-extract-bg"), layout: &c.pipes.extract_bgl, entries: &[bind(0, &sv), bind(1, &dv), buf(2, &ub)] });
    run(enc, &c.pipes.extract, &bg, geo.size);
}

/// Chuẩn bị Blur: `dst` = (e · m, m) với m là mặt nạ của hiệu ứng `layer`.
fn premul(c: &Ctx, enc: &mut wgpu::CommandEncoder, geo: Geo, src: &wgpu::Texture, dst: &wgpu::Texture, masks: &wgpu::TextureView, layer: u32) {
    let ub = uniform(c, &SpU { layer, ..base(geo) });
    let (sv, dv) = (view(src), view(dst));
    let bg = c.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("edp-spatial-premul-bg"),
        layout: &c.pipes.premul_bgl,
        entries: &[bind(0, &sv), bind(1, &dv), buf(2, &ub), bind(4, masks)],
    });
    run(enc, &c.pipes.premul, &bg, geo.size);
}

/// Làm mờ `src` → `tmp` (ngang) → `dst` (dọc), trọng số `detail::kernel_weights(sigma)` như CPU.
fn blur(c: &Ctx, enc: &mut wgpu::CommandEncoder, geo: Geo, src: &wgpu::Texture, tmp: &wgpu::Texture, dst: &wgpu::Texture, sigma: f64) {
    let weights = detail::kernel_weights(sigma);
    let wsum: f64 = weights.iter().sum();
    let w32: Vec<f32> = weights.iter().map(|v| *v as f32).collect();
    let wbuf = c.device.create_buffer(&wgpu::BufferDescriptor { label: Some("edp-spatial-w"), size: (w32.len() * 4) as u64, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    c.queue.write_buffer(&wbuf, 0, bytemuck::cast_slice(&w32));
    let radius = detail::blur_radius(sigma) as u32;
    for (axis, from, to) in [(0u32, src, tmp), (1u32, tmp, dst)] {
        let u = SpU { radius, axis, wsum: wsum as f32, ..base(geo) };
        let ub = uniform(c, &u);
        let (fv, tv) = (view(from), view(to));
        let bg = c.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("edp-spatial-blur-bg"),
            layout: &c.pipes.blur_bgl,
            entries: &[bind(0, &fv), bind(1, &tv), buf(2, &ub), buf(3, &wbuf)],
        });
        run(enc, &c.pipes.blur, &bg, geo.size);
    }
}

#[allow(clippy::too_many_arguments)]
fn compose(c: &Ctx, enc: &mut wgpu::CommandEncoder, geo: Geo, cur: &wgpu::Texture, aux: &wgpu::Texture, masks: &wgpu::TextureView, dst: &wgpu::Texture, u: SpU) {
    let ub = uniform(c, &u);
    let (cv, av, dv) = (view(cur), view(aux), view(dst));
    let bg = c.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("edp-spatial-compose-bg"),
        layout: &c.pipes.compose_bgl,
        entries: &[bind(0, &cv), bind(1, &dv), buf(2, &ub), bind(3, &av), bind(4, masks)],
    });
    run(enc, &c.pipes.compose, &bg, geo.size);
}

fn compose_u(geo: Geo, f: &PreparedSpatial, layer: u32, long: f64) -> SpU {
    let (fw, fh) = (geo.full.0 as f64, geo.full.1 as f64);
    let mut u = SpU {
        layer,
        kind: kind_code(f.kind),
        opacity: f.opacity as f32,
        intensity: f.intensity as f32,
        color: [f.color[0] as f32, f.color[1] as f32, f.color[2] as f32, 0.0],
        ..base(geo)
    };
    match f.kind {
        FxType::Rays => {
            u.src = [(f.x / 100.0 * fw) as f32, (f.y / 100.0 * fh) as f32];
            u.lpx = spatial::ray_len_px(f.length, long) as f32;
        }
        FxType::Chroma => {
            // d = intensity · 0,01 · L; kk = d / (L/2) (như `apply_one` của CPU)
            let dist = f.intensity * 0.01 * long;
            u.kk = (dist / (long / 2.0)) as f32;
        }
        _ => {}
    }
    u
}

/// Chạy chuỗi hiệu ứng không gian `list` lên `base` (E, rgba16f, COPY_SRC), ghi phần cắt (`geo.cofs`, `geo.wh`) vào `out` (COPY_DST).
/// Mặt nạ của hiệu ứng thứ k là lớp k của `masks` (cùng thứ tự với `list`).
pub(crate) fn encode_chain(c: &Ctx, enc: &mut wgpu::CommandEncoder, base_tex: &wgpu::Texture, list: &[PreparedSpatial], masks: &wgpu::TextureView, geo: Geo, out: &wgpu::Texture) {
    let (ew, eh) = geo.size;
    let long = geo.full.0.max(geo.full.1) as f64;
    let (f16, f32x4) = (wgpu::TextureFormat::Rgba16Float, wgpu::TextureFormat::Rgba32Float);
    let pp = wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST;
    let ft = wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING;
    let mut cur = texture(c.device, ew, eh, f16, pp);
    let mut other = texture(c.device, ew, eh, f16, pp);
    let hbuf = texture(c.device, ew, eh, f32x4, ft);
    let tmp = texture(c.device, ew, eh, f32x4, ft);
    let bbuf = texture(c.device, ew, eh, f32x4, ft);
    enc.copy_texture_to_texture(at(base_tex, 0, 0), at(&cur, 0, 0), extent(ew, eh));
    for (k, f) in list.iter().enumerate() {
        let layer = k as u32;
        let sigma = spatial::sigma_px(f.radius, long);
        let u = compose_u(geo, f, layer, long);
        match f.kind {
            FxType::Glow | FxType::Halation => {
                extract(c, enc, geo, &cur, &hbuf, threshold(f));
                blur(c, enc, geo, &hbuf, &tmp, &bbuf, sigma);
                compose(c, enc, geo, &cur, &bbuf, masks, &other, u);
            }
            FxType::Rays => {
                extract(c, enc, geo, &cur, &hbuf, threshold(f));
                compose(c, enc, geo, &cur, &hbuf, masks, &other, u);
            }
            FxType::Soft => {
                blur(c, enc, geo, &cur, &tmp, &bbuf, sigma);
                compose(c, enc, geo, &cur, &bbuf, masks, &other, u);
            }
            FxType::Blur => {
                premul(c, enc, geo, &cur, &hbuf, masks, layer);
                blur(c, enc, geo, &hbuf, &tmp, &bbuf, sigma);
                compose(c, enc, geo, &cur, &bbuf, masks, &other, u);
            }
            FxType::Chroma => compose(c, enc, geo, &cur, &cur, masks, &other, u),
            _ => {}
        }
        std::mem::swap(&mut cur, &mut other);
    }
    enc.copy_texture_to_texture(at(&cur, geo.cofs.0, geo.cofs.1), at(out, 0, 0), extent(geo.wh.0, geo.wh.1));
}

#[cfg(test)]
mod tests {
    #[test]
    fn uniform_layout_is_96_bytes_like_the_wgsl_struct() {
        // vec2 ở 0, 8, 16, 24; radius … kk ở 32…92; vec4 màu ở 64 (căn 16): khớp `struct SpU` của WGSL
        assert_eq!(std::mem::size_of::<super::SpU>(), 96);
    }
}
