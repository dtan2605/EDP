//! Toàn bộ lời gọi wgpu liên quan đến chọn adapter và tạo thiết bị nằm ở đây.
//! Các module khác chỉ dùng `Gpu`, `AdapterSelector` và các hàm của module này.

/// Chọn adapter. `backends` giới hạn backend; `name_contains` (không phân biệt hoa thường) giới hạn theo tên adapter.
#[derive(Clone, Debug)]
pub struct AdapterSelector {
    pub backends: wgpu::Backends,
    pub name_contains: Option<String>,
}

impl AdapterSelector {
    /// NVIDIA qua Vulkan: adapter chuẩn so sánh (ADR-009).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn nvidia_vulkan() -> Self {
        Self { backends: wgpu::Backends::VULKAN, name_contains: Some("nvidia".into()) }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn nvidia_dx12() -> Self {
        Self { backends: wgpu::Backends::DX12, name_contains: Some("nvidia".into()) }
    }
    /// WARP (Microsoft Basic Render Driver, D3D12): CPU fallback trên Windows.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn warp() -> Self {
        Self { backends: wgpu::Backends::DX12, name_contains: Some("microsoft basic render".into()) }
    }
    /// WebGPU của trình duyệt (chỉ có nghĩa trên wasm32).
    pub fn browser() -> Self {
        Self { backends: wgpu::Backends::BROWSER_WEBGPU, name_contains: None }
    }
}

/// Mô tả một adapter tìm thấy, để ghi log và báo cáo.
#[derive(Clone, Debug)]
pub struct AdapterSummary {
    pub name: String,
    pub backend: String,
    pub device_type: String,
    pub max_texture_dimension_2d: u32,
    pub max_buffer_size: u64,
    pub max_storage_buffer_binding_size: u64,
    pub rgba16float_storage_write: bool,
    pub rgba32float_storage_write: bool,
}

fn storage_write_ok(adapter: &wgpu::Adapter, format: wgpu::TextureFormat) -> bool {
    adapter
        .get_texture_format_features(format)
        .allowed_usages
        .contains(wgpu::TextureUsages::STORAGE_BINDING)
}

fn summarize(adapter: &wgpu::Adapter) -> AdapterSummary {
    let info = adapter.get_info();
    let limits = adapter.limits();
    AdapterSummary {
        name: info.name.clone(),
        backend: format!("{:?}", info.backend),
        device_type: format!("{:?}", info.device_type),
        max_texture_dimension_2d: limits.max_texture_dimension_2d,
        max_buffer_size: limits.max_buffer_size,
        max_storage_buffer_binding_size: limits.max_storage_buffer_binding_size as u64,
        rgba16float_storage_write: storage_write_ok(adapter, wgpu::TextureFormat::Rgba16Float),
        rgba32float_storage_write: storage_write_ok(adapter, wgpu::TextureFormat::Rgba32Float),
    }
}

fn new_instance(backends: wgpu::Backends) -> wgpu::Instance {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = backends;
    wgpu::Instance::new(desc)
}

/// Liệt kê mọi adapter (native: mọi backend; trình duyệt: adapter WebGPU).
pub async fn list_adapters() -> Vec<AdapterSummary> {
    let backends = if cfg!(target_arch = "wasm32") { wgpu::Backends::BROWSER_WEBGPU } else { wgpu::Backends::all() };
    let instance = new_instance(backends);
    let adapters = instance.enumerate_adapters(backends).await;
    adapters.iter().map(summarize).collect()
}

/// Thiết bị đã mở, kèm mô tả adapter đã chọn.
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub summary: AdapterSummary,
}

impl Gpu {
    /// Mở thiết bị theo bộ chọn. Lỗi nếu không có adapter khớp. Không bật `shader-f16` (S-2: D3D12 không có).
    pub async fn request(selector: &AdapterSelector) -> Result<Gpu, String> {
        let instance = new_instance(selector.backends);
        let adapter = if cfg!(target_arch = "wasm32") {
            instance
                .request_adapter(&wgpu::RequestAdapterOptions::default())
                .await
                .map_err(|e| format!("không có adapter WebGPU: {e}"))?
        } else {
            let all = instance.enumerate_adapters(selector.backends).await;
            let needle = selector.name_contains.as_ref().map(|s| s.to_lowercase());
            all.into_iter()
                .find(|a| match &needle {
                    Some(n) => a.get_info().name.to_lowercase().contains(n),
                    None => true,
                })
                .ok_or_else(|| format!("không tìm thấy adapter khớp {:?}", selector))?
        };
        let summary = summarize(&adapter);
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("edp-engine"),
                required_features: wgpu::Features::empty(),
                required_limits: adapter.limits(),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("request_device lỗi: {e}"))?;
        Ok(Gpu { device, queue, summary })
    }
}
