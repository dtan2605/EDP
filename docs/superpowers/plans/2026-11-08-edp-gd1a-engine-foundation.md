# GĐ1a — Nền engine và bộ golden image: Plan triển khai

> **Cho tác tử thực thi:** BẮT BUỘC dùng `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans` để thực hiện plan này từng task. Các bước dùng cú pháp checkbox (`- [ ]`).

**Mục tiêu:** có workspace Rust (`edp-core`, `edp-engine`, `edp-wasm`) với khung engine wgpu chạy chuỗi 4 phép đại diện (phơi sáng, đường cong 1D qua Oklab, LUT 3D tetrahedral, biến đổi đầu ra sRGB), được kiểm chứng bằng bản tham chiếu CPU f64, bộ golden image trên 3 backend native và 2 trình duyệt WebGPU, render theo tile khớp từng bit, build được `wasm32`, và có số đo nền.

**Kiến trúc:** `edp-core` giữ kiểu dữ liệu (`ImageBuf`, `Recipe`). `edp-engine` có `reference/` (toán màu và chuỗi phép bằng f64, độc lập với shader), `shader.rs` (ghép WGSL cho một compute pass hợp nhất), `render.rs` (wgpu), `gpu.rs` (chọn adapter, mọi lời gọi tạo thiết bị). `edp-wasm` là binding wasm-bindgen. Ảnh vào/ra là texture `rgba16float`, tính toán f32 trong shader (ADR-005); bảng LUT 1D/3D nằm trong storage buffer và được nội suy bằng mã tự viết (không dùng bộ lọc phần cứng).

**Công nghệ:** Rust stable 1.99.1 (host `x86_64-pc-windows-gnu`, đã cài ở `E:\tools`), wgpu 30.0.1, bytemuck 1.25.2, half 2.7.1, serde 1.0.229, serde_json 1.0.154, futures-channel 0.3.34, pollster 1.0.1 (chỉ test/ví dụ native), wasm-bindgen 0.2.130 và wasm-bindgen-futures 0.4.80 (chỉ wasm32), Playwright của Python (venv `spikes\.venv`) cho Chrome 156 và Edge 157.

**Spec:** `docs/superpowers/specs/2026-11-08-edp-gd1a-engine-foundation-design.md` (chủ dự án đã duyệt 2026-11-08). Thiết kế tổng thể: `docs/superpowers/specs/2026-11-08-edp-auto-edit-design.md`.

**Mã trong plan đã được kiểm chứng:** toàn bộ mã Rust, WGSL, HTML và Python dưới đây đã được biên dịch và chạy trên máy này ngày 2026-11-08 (workspace thử `E:\tools\probe\gd1a`): `cargo test --workspace` đạt, 60 ca golden đạt trên NVIDIA Vulkan, NVIDIA D3D12 và WARP, Chrome 156 và Edge 157 đạt cả 60 ca. Số đếm test trong từng task là số đã quan sát khi kiểm chứng.

## Ràng buộc chung (áp cho mọi task)

- **Không `git init`, không commit.** Thư mục dự án không phải git repo (CLAUDE.md quy tắc 6). Báo cáo từng task là bản ghi duy nhất của đầu ra, ghi đủ.
- **Tạo và sửa tệp `.rs`, `.wgsl`, `.toml`, `.md`, `.html`, `.py` chỉ bằng công cụ Write/Edit.** Không dùng `Set-Content`, `Out-File` hay `>` của PowerShell (chèn BOM, từng làm hỏng shader ở GĐ0). Sao chép tệp nhị phân (`.cube` trong `tests/fixtures`) bằng `cp`/`Copy-Item`.
- **Chạy lệnh Rust trong công cụ Bash**, mở đầu mỗi lệnh bằng `source /e/tools/edp-env.sh` (đặt Rust, gcc, TEMP về ổ E; không sửa PATH vĩnh viễn). Không chạy `cargo` trong PowerShell 5.1 (stderr bị báo thành lỗi giả).
- **Không cài hay tải gì vào ổ C** (ổ C còn khoảng 4,7 GB). Mọi cài đặt thêm phải nằm ở ổ E, và chỉ khi plan nói rõ.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams` (v0.10 APPROVED); không sửa các bản chụp `*-v0.9.md`, `*-v0.10.md`.
- **Chỉ dùng ảnh tổng hợp.** Không dùng, không mở ảnh người; không gửi ảnh ra ngoài máy.
- **Không tự nới dung sai, không tự sửa test cho khớp.** Dung sai (`color-pipeline.md` mục 8): ΔE2000 tối đa nhỏ hơn 1 và lệch tối đa 1 bậc 8-bit giữa backend và so với tham chiếu; render theo tile so với nguyên ảnh phải giống từng bit. Nếu một lệnh cho kết quả khác dòng "Kỳ vọng" (số test, giá trị vượt dung sai, lỗi biên dịch không phải lỗi gõ nhầm), **dừng và báo trạng thái `BLOCKED` kèm toàn bộ đầu ra**, không tự đổi hành vi.
- **Phiên bản đã ghim.** Không đổi phiên bản crate. wgpu 30.0.1 có API khác nhiều bản cũ; nếu cần tra, đọc mã nguồn ở `E:\tools\cargo\registry\src\index.crates.io-*\wgpu-30.0.1`, không viết từ trí nhớ. Một lỗi biên dịch do gõ sai so với mã trong plan thì sửa cho khớp plan.
- **Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`** (CLAUDE.md quy tắc 4). Mọi con số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task, kèm tên lệnh; không chép số từ plan.
- Script Python in tiếng Việt phải gọi `sys.stdout.reconfigure(encoding="utf-8")` (đã có trong mã).
- Văn bản tài liệu bằng tiếng Việt; ID, tên trường, giá trị trạng thái giữ tiếng Anh.

## Cấu trúc tệp

| Đường dẫn | Việc |
|---|---|
| `Cargo.toml` | workspace, phiên bản ghim |
| `crates/edp-core/src/{lib,image,recipe}.rs` | `ImageBuf` (RGB f32, đổi sang/từ f16), `Recipe` tối thiểu |
| `crates/edp-engine/src/gpu.rs` | chọn adapter, tạo thiết bị, liệt kê adapter |
| `crates/edp-engine/src/reference/{mod,color,curve,lut}.rs` | bản tham chiếu CPU f64 |
| `crates/edp-engine/src/shader.rs` | ghép WGSL theo chữ ký phép |
| `crates/edp-engine/src/render.rs` | `Renderer`: tải lên, dispatch, đọc về, tile |
| `crates/edp-engine/src/testutil.rs` | ảnh thử, Recipe thử, đo sai khác, định dạng golden |
| `crates/edp-engine/examples/*.rs` | `gpu_info`, `make_golden`, `export_web_inputs`, `compare_browser`, `bench` |
| `crates/edp-engine/tests/{gpu_parity,golden}.rs`, `tests/fixtures/`, `tests/golden/` | test tích hợp, LUT thử, golden |
| `crates/edp-wasm/` | binding wasm-bindgen |
| `tools/browser-test/{index.html,run_browsers.py}` | chạy trang thử trên Chrome và Edge |
| `docs/gd1/` | kết quả và bằng chứng của GĐ1a |

---
### Task 1: Workspace, toolchain và đo thiết bị (`gpu.rs`)

**Spec:** mục 2 (1, 2), 3.1, 3.4, 3.6, 9.

**Files:**
- Tạo: `Cargo.toml`, `crates/edp-core/Cargo.toml`, `crates/edp-core/src/lib.rs`, `crates/edp-engine/Cargo.toml`, `crates/edp-engine/src/lib.rs`, `crates/edp-engine/src/gpu.rs`, `crates/edp-engine/examples/gpu_info.rs`, `docs/gd1/GD1a-device-facts.md`

**Interfaces:**
- Produces: `edp_engine::gpu::{AdapterSelector, AdapterSummary, Gpu, list_adapters}` với `AdapterSelector::{nvidia_vulkan, nvidia_dx12, warp, browser}`, `Gpu::request(&AdapterSelector) -> Result<Gpu, String>` (async), các trường `Gpu { device, queue, summary }`.

- [ ] **Bước 1: Kiểm tra toolchain.** Chạy trong Bash:

```bash
source /e/tools/edp-env.sh && rustc --version && cargo --version && rustup target list --installed && wasm-bindgen --version
```

Kỳ vọng: `rustc 1.99.1`, `cargo 1.99.1`, danh sách target có `wasm32-unknown-unknown` và `x86_64-pc-windows-gnu`, `wasm-bindgen 0.2.130`. Nếu thiếu `wasm-bindgen`: `source /e/tools/edp-env.sh && CARGO_TARGET_DIR=/e/tools/probe/target-cli cargo install wasm-bindgen-cli --version 0.2.130 --locked` (mất vài phút; chỉ cài ở ổ E). Nếu phiên bản khác kỳ vọng: BLOCKED.

- [ ] **Bước 2: Tạo `Cargo.toml` gốc** (lúc này chỉ có 2 crate; `edp-wasm` thêm ở Task 7).

```toml
[workspace]
resolver = "2"
members = ["crates/edp-core", "crates/edp-engine"]

[workspace.package]
edition = "2021"
version = "0.1.0"
license = "UNLICENSED"
publish = false

# Phiên bản ghim đúng bản đã kiểm chứng ngày 2026-11-08 (kết quả `cargo search` và Cargo.lock).
[workspace.dependencies]
wgpu = "=30.0.1"
pollster = "=1.0.1"
bytemuck = { version = "=1.25.2", features = ["derive"] }
half = "=2.7.1"
serde = { version = "=1.0.229", features = ["derive"] }
serde_json = "=1.0.154"
futures-channel = "=0.3.34"

[profile.dev]
opt-level = 1

[profile.release]
opt-level = 3
```

- [ ] **Bước 3: Tạo `crates/edp-core/Cargo.toml` và `crates/edp-core/src/lib.rs` (bản tạm, Task 2 thay thế).**

```toml
[package]
name = "edp-core"
edition.workspace = true
version.workspace = true
license.workspace = true
publish.workspace = true

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
half = { workspace = true }
```

```rust
//! edp-core: kiểu dữ liệu dùng chung. Không I/O, không GPU. (Bản tạm của Task 1.)
```

- [ ] **Bước 4: Tạo `crates/edp-engine/Cargo.toml`.**

```toml
[package]
name = "edp-engine"
edition.workspace = true
version.workspace = true
license.workspace = true
publish.workspace = true

[dependencies]
edp-core = { path = "../edp-core" }
wgpu = { workspace = true }
bytemuck = { workspace = true }
half = { workspace = true }
futures-channel = { workspace = true }
serde_json = { workspace = true }

[target.'cfg(not(target_arch = "wasm32"))'.dev-dependencies]
pollster = { workspace = true }
```

- [ ] **Bước 5: Tạo `crates/edp-engine/src/lib.rs` (bản của Task 1) và `crates/edp-engine/src/gpu.rs`.**

```rust
//! edp-engine: toàn bộ biến đổi màu của EDP. Chạy native và wasm32.
pub mod gpu;
```

```rust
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
```

- [ ] **Bước 6: Tạo ví dụ `crates/edp-engine/examples/gpu_info.rs`.**

```rust
//! In danh sách adapter và các giới hạn liên quan. Dùng làm bằng chứng cho Task 2.
use edp_engine::gpu::list_adapters;

fn main() {
    let adapters = pollster::block_on(list_adapters());
    println!("tìm thấy {} adapter", adapters.len());
    for a in &adapters {
        println!(
            "- {} | {} | {} | tex2d_max={} | buffer_max={} | storage_binding_max={} | rgba16float_storage_write={} | rgba32float_storage_write={}",
            a.name, a.backend, a.device_type, a.max_texture_dimension_2d, a.max_buffer_size,
            a.max_storage_buffer_binding_size, a.rgba16float_storage_write, a.rgba32float_storage_write
        );
    }
}
```

- [ ] **Bước 7: Build và chạy.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo run -p edp-engine --example gpu_info 2>&1 | tail -20
```

Kỳ vọng: build thành công (lần đầu mất vài phút vì biên dịch wgpu); in `tìm thấy N adapter` và mỗi adapter một dòng. Trên máy này đã thấy 6 adapter: NVIDIA RTX 3050 qua Vulkan, AMD Radeon qua Vulkan, NVIDIA RTX 3050 qua Dx12, AMD Radeon qua Dx12, Microsoft Basic Render Driver qua Dx12 (loại Cpu), và NVIDIA qua Gl. Cả 6 báo `rgba16float_storage_write=true`. Nếu adapter NVIDIA Vulkan, NVIDIA Dx12 hoặc Microsoft Basic Render Driver **không** xuất hiện, hoặc báo `rgba16float_storage_write=false`: dừng và báo `BLOCKED` kèm đầu ra (spec mục 9: có đường lùi `rgba32float` nhưng cần quyết định).

- [ ] **Bước 8: Ghi `docs/gd1/GD1a-device-facts.md`.** Tạo thư mục `docs/gd1/` nếu chưa có. Nội dung (điền số từ đầu ra của Bước 7, không chép từ plan):

```markdown
# GĐ1a — Thông tin thiết bị (đo bằng `gpu_info`)

Ngày chạy: <ngày hôm nay>. Lệnh: `cargo run -p edp-engine --example gpu_info`. wgpu 30.0.1.

| Adapter | Backend | Loại | tex2d_max | buffer_max | storage_binding_max | rgba16float ghi storage | rgba32float ghi storage |
|---|---|---|---|---|---|---|---|
<một dòng cho mỗi adapter, lấy đúng từ đầu ra>

Ghi chú: <ví dụ: adapter nào thiếu giới hạn nào; chỉ ghi điều quan sát được, không suy diễn nguyên nhân>
```

- [ ] **Bước 9: Báo cáo Task 1** (trạng thái, đầu ra Bước 1 và Bước 7, đường dẫn tệp đã tạo).

---
### Task 2: `edp-core` — `ImageBuf` và `Recipe`

**Spec:** mục 3.1, 3.2. **Phụ thuộc:** Task 1.

**Files:**
- Tạo: `crates/edp-core/src/image.rs`, `crates/edp-core/src/recipe.rs`
- Sửa: `crates/edp-core/src/lib.rs` (thay bản tạm)

**Interfaces:**
- Produces: `edp_core::ImageBuf { width, height, data: Vec<f32> }` với `new`, `zeros`, `pixel`, `set_pixel`, `to_rgba_f16_bits`, `from_rgba_f16_bits`, `quantize_f16`; `edp_core::Recipe` (`Recipe::from_json`, `validate`) với các trường `version`, `base.exposure`, `tone.curve.points`, `lut.{id, intensity}`.

- [ ] **Bước 1: Thay `crates/edp-core/src/lib.rs`.**

```rust
//! edp-core: kiểu dữ liệu dùng chung. Không I/O, không GPU.
pub mod image;
pub mod recipe;

pub use image::ImageBuf;
pub use recipe::{Base, Curve, Lut, Recipe, Tone};
```

- [ ] **Bước 2: Chạy test, kỳ vọng HỎNG** (thiếu module):

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-core 2>&1 | tail -15
```

Kỳ vọng: lỗi biên dịch `file not found for module image` (và `recipe`).

- [ ] **Bước 3: Tạo `crates/edp-core/src/image.rs`.**

```rust
use half::f16;

/// Ảnh RGB float32 xen kẽ (r,g,b,r,g,b...), không alpha.
/// Dùng ở hai nơi: ảnh vào là linear Rec.2020 (ADR-005), ảnh ra là sRGB đã mã hóa, đều trong ImageBuf này.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageBuf {
    pub width: u32,
    pub height: u32,
    /// Độ dài bằng width * height * 3.
    pub data: Vec<f32>,
}

impl ImageBuf {
    pub fn new(width: u32, height: u32, data: Vec<f32>) -> Result<Self, String> {
        let expected = width as usize * height as usize * 3;
        if data.len() != expected {
            return Err(format!("độ dài dữ liệu {} khác kỳ vọng {}", data.len(), expected));
        }
        Ok(Self { width, height, data })
    }

    pub fn zeros(width: u32, height: u32) -> Self {
        Self { width, height, data: vec![0.0; width as usize * height as usize * 3] }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [f32; 3] {
        let i = (y as usize * self.width as usize + x as usize) * 3;
        [self.data[i], self.data[i + 1], self.data[i + 2]]
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, p: [f32; 3]) {
        let i = (y as usize * self.width as usize + x as usize) * 3;
        self.data[i..i + 3].copy_from_slice(&p);
    }

    /// Chuyển sang RGBA f16 (alpha = 1), trả về các bit u16 theo thứ tự r,g,b,a mỗi pixel.
    /// Đây là dạng lưu f16 của ADR-005 dùng cho texture `rgba16float`.
    pub fn to_rgba_f16_bits(&self) -> Vec<u16> {
        let n = self.width as usize * self.height as usize;
        let mut out = Vec::with_capacity(n * 4);
        for i in 0..n {
            out.push(f16::from_f32(self.data[i * 3]).to_bits());
            out.push(f16::from_f32(self.data[i * 3 + 1]).to_bits());
            out.push(f16::from_f32(self.data[i * 3 + 2]).to_bits());
            out.push(f16::from_f32(1.0).to_bits());
        }
        out
    }

    /// Ảnh sau khi lưu qua f16 rồi đọc lại: đúng những giá trị mà engine thấy sau khi tải lên texture `rgba16float`.
    pub fn quantize_f16(&self) -> ImageBuf {
        let data = self.data.iter().map(|v| f16::from_f32(*v).to_f32()).collect();
        ImageBuf { width: self.width, height: self.height, data }
    }

    /// Ngược lại của `to_rgba_f16_bits` (bỏ alpha).
    pub fn from_rgba_f16_bits(width: u32, height: u32, bits: &[u16]) -> Result<Self, String> {
        let n = width as usize * height as usize;
        if bits.len() != n * 4 {
            return Err(format!("độ dài bit {} khác kỳ vọng {}", bits.len(), n * 4));
        }
        let mut data = Vec::with_capacity(n * 3);
        for i in 0..n {
            for c in 0..3 {
                data.push(f16::from_bits(bits[i * 4 + c]).to_f32());
            }
        }
        Ok(Self { width, height, data })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_rejects_wrong_length() {
        assert!(ImageBuf::new(2, 2, vec![0.0; 11]).is_err());
        assert!(ImageBuf::new(2, 2, vec![0.0; 12]).is_ok());
    }

    #[test]
    fn f16_roundtrip_is_exact_for_f16_representable_values() {
        // 0.5, 0.25, 1.0, 2.0, 0.0, 0.125 đều biểu diễn chính xác trong f16.
        let img = ImageBuf::new(2, 1, vec![0.5, 0.25, 1.0, 2.0, 0.0, 0.125]).unwrap();
        let bits = img.to_rgba_f16_bits();
        assert_eq!(bits.len(), 8);
        assert_eq!(f16::from_bits(bits[3]).to_f32(), 1.0); // alpha
        let back = ImageBuf::from_rgba_f16_bits(2, 1, &bits).unwrap();
        assert_eq!(back, img);
    }

    #[test]
    fn f16_roundtrip_error_is_small_for_arbitrary_values() {
        let img = ImageBuf::new(1, 1, vec![0.123_456, 0.654_321, 0.999]).unwrap();
        let back = ImageBuf::from_rgba_f16_bits(1, 1, &img.to_rgba_f16_bits()).unwrap();
        for c in 0..3 {
            assert!((back.data[c] - img.data[c]).abs() < 5e-4, "kênh {c}");
        }
    }

    #[test]
    fn quantize_f16_matches_bits_roundtrip() {
        let img = ImageBuf::new(2, 1, vec![0.123_456, 2.9, -0.05, 0.001, 0.5, 100000.0]).unwrap();
        let via_bits = ImageBuf::from_rgba_f16_bits(2, 1, &img.to_rgba_f16_bits()).unwrap();
        assert_eq!(img.quantize_f16(), via_bits);
        assert_eq!(img.quantize_f16().quantize_f16(), img.quantize_f16()); // lũy đẳng
    }

    #[test]
    fn pixel_accessors() {
        let mut img = ImageBuf::zeros(3, 2);
        img.set_pixel(2, 1, [0.1, 0.2, 0.3]);
        assert_eq!(img.pixel(2, 1), [0.1, 0.2, 0.3]);
        assert_eq!(img.pixel(0, 0), [0.0, 0.0, 0.0]);
    }
}
```

- [ ] **Bước 4: Tạo `crates/edp-core/src/recipe.rs`.**

```rust
use serde::{Deserialize, Serialize};

/// Recipe tối thiểu của GĐ1a, trùng tên trường trong docs/specs/recipe.schema.json.
/// Các trường khác của schema (wb, contrast, hsl, grade, layers...) bị bỏ qua khi đọc JSON (serde mặc định),
/// vì chưa phép nào của GĐ1a dùng chúng.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub base: Base,
    #[serde(default)]
    pub tone: Tone,
    #[serde(default)]
    pub lut: Option<Lut>,
}

fn default_version() -> u32 {
    1
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Base {
    /// Đơn vị stop (EV), khoảng −5…+5, mặc định 0. Nhân linear 2^ev.
    #[serde(default)]
    pub exposure: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tone {
    /// None nghĩa là đường chéo (không đổi).
    #[serde(default)]
    pub curve: Option<Curve>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Curve {
    /// 2…32 điểm (x, y) trong [0, 1], x tăng ngặt.
    pub points: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lut {
    /// Ở GĐ1a: tên tệp .cube thử, không phải kho LUT.
    pub id: String,
    /// 0…100, mặc định 100.
    #[serde(default = "default_intensity")]
    pub intensity: f64,
}

fn default_intensity() -> f64 {
    100.0
}

impl Recipe {
    pub fn from_json(s: &str) -> Result<Self, String> {
        let r: Recipe = serde_json::from_str(s).map_err(|e| format!("JSON Recipe sai: {e}"))?;
        r.validate()?;
        Ok(r)
    }

    /// Kiểm tra khoảng giá trị theo docs/specs/recipe-theme.md mục 3.
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!("version {} không được hỗ trợ (chỉ 1)", self.version));
        }
        if !(-5.0..=5.0).contains(&self.base.exposure) || self.base.exposure.is_nan() {
            return Err(format!("base.exposure {} ngoài [-5, 5]", self.base.exposure));
        }
        if let Some(c) = &self.tone.curve {
            let n = c.points.len();
            if !(2..=32).contains(&n) {
                return Err(format!("tone.curve.points có {n} điểm, cần 2 đến 32"));
            }
            for (i, p) in c.points.iter().enumerate() {
                if !(0.0..=1.0).contains(&p[0]) || !(0.0..=1.0).contains(&p[1]) {
                    return Err(format!("điểm {i} {:?} ngoài [0, 1]", p));
                }
                if i > 0 && p[0] <= c.points[i - 1][0] {
                    return Err(format!("x của điểm {i} không tăng ngặt"));
                }
            }
        }
        if let Some(l) = &self.lut {
            if l.id.is_empty() {
                return Err("lut.id rỗng".into());
            }
            if !(0.0..=100.0).contains(&l.intensity) || l.intensity.is_nan() {
                return Err(format!("lut.intensity {} ngoài [0, 100]", l.intensity));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_object_gives_defaults() {
        let r = Recipe::from_json("{}").unwrap();
        assert_eq!(r.version, 1);
        assert_eq!(r.base.exposure, 0.0);
        assert!(r.tone.curve.is_none());
        assert!(r.lut.is_none());
    }

    #[test]
    fn parses_subset_and_ignores_other_fields() {
        let j = r#"{"version":1,"base":{"exposure":1.5,"wb":{"mode":"as_shot"}},
                    "tone":{"contrast":10,"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}},
                    "color":{"vibrance":20},
                    "lut":{"id":"warm_33.cube","intensity":50}}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!(r.base.exposure, 1.5);
        assert_eq!(r.tone.curve.as_ref().unwrap().points.len(), 3);
        assert_eq!(r.lut.as_ref().unwrap().intensity, 50.0);
    }

    #[test]
    fn lut_intensity_defaults_to_100() {
        let r = Recipe::from_json(r#"{"lut":{"id":"x.cube"}}"#).unwrap();
        assert_eq!(r.lut.unwrap().intensity, 100.0);
    }

    #[test]
    fn rejects_out_of_range_and_bad_curves() {
        assert!(Recipe::from_json(r#"{"base":{"exposure":5.01}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"exposure":-5.01}}"#).is_err());
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0]]}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[0,1]]}}}"#).is_err()); // x không tăng ngặt
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[1,1.2]]}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"lut":{"id":"a.cube","intensity":101}}"#).is_err());
        assert!(Recipe::from_json(r#"{"lut":{"id":""}}"#).is_err());
        assert!(Recipe::from_json(r#"{"version":2}"#).is_err());
    }

    #[test]
    fn rejects_more_than_32_points() {
        let pts: Vec<String> = (0..33).map(|i| format!("[{},{}]", i as f64 / 32.0, i as f64 / 32.0)).collect();
        let j = format!(r#"{{"tone":{{"curve":{{"points":[{}]}}}}}}"#, pts.join(","));
        assert!(Recipe::from_json(&j).is_err());
    }

    #[test]
    fn accepts_boundary_values() {
        assert!(Recipe::from_json(r#"{"base":{"exposure":5},"lut":{"id":"a.cube","intensity":0}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"base":{"exposure":-5}}"#).is_ok());
    }
}
```

- [ ] **Bước 5: Chạy test, kỳ vọng ĐẠT.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-core 2>&1 | tail -25
```

Kỳ vọng: `running 11 tests` ... `test result: ok. 11 passed; 0 failed`.

- [ ] **Bước 6: Báo cáo Task 2** (trạng thái, đầu ra Bước 2 và Bước 5).

---
### Task 3: Toán màu tham chiếu f64 (`reference/color.rs`)

**Spec:** mục 3.3, 5, 8 (tiêu chí 2). **Phụ thuộc:** Task 2.

Bản tham chiếu độc lập với shader. Mọi số liệu trong mã có nguồn chính thức đã đọc ngày 2026-11-08 (ghi ở đầu tệp): primaries BT.2020 (ITU-R BT.2020-2, Table 3), primaries và hàm truyền sRGB (W3C CSS Color 4), Oklab M1/M2 (Ottosson), dữ liệu kiểm thử ΔE2000 của Sharma, Wu, Dalal. **Không đổi bất kỳ hằng số nào.**

**Files:**
- Tạo: `crates/edp-engine/src/reference/mod.rs` (bản tạm), `crates/edp-engine/src/reference/color.rs`
- Sửa: `crates/edp-engine/src/lib.rs`

**Interfaces:**
- Produces: `edp_engine::reference::color::{Mat3, Vec3, rec2020_to_xyz, srgb_to_xyz, rec2020_to_srgb, srgb_to_rec2020, rec2020_to_lms, OKLAB_M1, OKLAB_M2, mat_mul, mat_vec, mat_inv, srgb_encode, srgb_decode, rec2020_to_oklab, oklab_to_rec2020, xyz_to_oklab, srgb_encoded_to_lab, delta_e2000_lab, delta_e2000_srgb}`.

- [ ] **Bước 1: Thay `crates/edp-engine/src/lib.rs`.**

```rust
//! edp-engine: toàn bộ biến đổi màu của EDP. Chạy native và wasm32.
pub mod gpu;
pub mod reference;
```

- [ ] **Bước 2: Tạo `crates/edp-engine/src/reference/mod.rs` (bản tạm, Task 4 thay thế).**

```rust
//! Bản tham chiếu CPU f64. (Bản tạm của Task 3: mới có color.)
pub mod color;
```

- [ ] **Bước 3: Tạo `crates/edp-engine/src/reference/color.rs`** (chứa cả test, gồm 34 hàng dữ liệu Sharma).

```rust
//! Toán màu độ chính xác f64 cho bản tham chiếu CPU. Không dùng chung mã với shader.
//! Nguồn số liệu (đã đọc từ nguồn chính thức ngày 2026-11-08):
//! - Primaries và trắng của BT.2020: ITU-R BT.2020-2, Table 3, https://www.itu.int/rec/R-REC-BT.2020 (R 0.708,0.292; G 0.170,0.797; B 0.131,0.046; D65 0.3127,0.3290).
//! - Primaries sRGB (R 0.640,0.330; G 0.300,0.600; B 0.150,0.060) và hàm truyền sRGB (ngưỡng 0.04045 và 0.0031308,
//!   12.92, 1.055, 2.4, 0.055): W3C CSS Color 4, https://www.w3.org/TR/css-color-4/ mục 10.2 và 19.
//! - Oklab M1, M2: Björn Ottosson, https://bottosson.github.io/posts/oklab/ (M1 nhận XYZ D65 với Y=1 cho trắng).
//! - Lab và hằng số epsilon/kappa: CIE 15 (ISO 11664-4), 216/24389 và 24389/27.

pub type Mat3 = [[f64; 3]; 3];
pub type Vec3 = [f64; 3];

pub const D65_XY: [f64; 2] = [0.3127, 0.3290];
pub const BT2020_PRIMARIES: [[f64; 2]; 3] = [[0.708, 0.292], [0.170, 0.797], [0.131, 0.046]];
pub const SRGB_PRIMARIES: [[f64; 2]; 3] = [[0.640, 0.330], [0.300, 0.600], [0.150, 0.060]];

/// Oklab M1: XYZ (D65, Y=1) -> LMS. Nguyên văn từ trang của Ottosson.
pub const OKLAB_M1: Mat3 = [
    [0.8189330101, 0.3618667424, -0.1288597137],
    [0.0329845436, 0.9293118715, 0.0361456387],
    [0.0482003018, 0.2643662691, 0.6338517070],
];
/// Oklab M2: LMS' (sau căn bậc ba) -> Lab. Nguyên văn từ trang của Ottosson.
pub const OKLAB_M2: Mat3 = [
    [0.2104542553, 0.7936177850, -0.0040720468],
    [1.9779984951, -2.4285922050, 0.4505937099],
    [0.0259040371, 0.7827717662, -0.8086757660],
];

pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut o = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    o
}

pub fn mat_vec(m: &Mat3, v: &Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

pub fn mat_inv(m: &Mat3) -> Mat3 {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    assert!(det.abs() > 1e-14, "ma trận suy biến");
    let d = 1.0 / det;
    [
        [
            (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * d,
            (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * d,
            (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * d,
        ],
        [
            (m[1][2] * m[2][0] - m[1][0] * m[2][2]) * d,
            (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * d,
            (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * d,
        ],
        [
            (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * d,
            (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * d,
            (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * d,
        ],
    ]
}

/// Ma trận RGB tuyến tính -> XYZ suy ra từ tọa độ primaries và điểm trắng (Y trắng = 1).
pub fn rgb_to_xyz_from_primaries(p: &[[f64; 2]; 3], white_xy: [f64; 2]) -> Mat3 {
    let col = |xy: [f64; 2]| -> Vec3 { [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]] };
    let (r, g, b) = (col(p[0]), col(p[1]), col(p[2]));
    let m: Mat3 = [[r[0], g[0], b[0]], [r[1], g[1], b[1]], [r[2], g[2], b[2]]];
    let s = mat_vec(&mat_inv(&m), &col(white_xy));
    [
        [m[0][0] * s[0], m[0][1] * s[1], m[0][2] * s[2]],
        [m[1][0] * s[0], m[1][1] * s[1], m[1][2] * s[2]],
        [m[2][0] * s[0], m[2][1] * s[1], m[2][2] * s[2]],
    ]
}

pub fn rec2020_to_xyz() -> Mat3 {
    rgb_to_xyz_from_primaries(&BT2020_PRIMARIES, D65_XY)
}
pub fn srgb_to_xyz() -> Mat3 {
    rgb_to_xyz_from_primaries(&SRGB_PRIMARIES, D65_XY)
}
/// linear Rec.2020 -> linear sRGB.
pub fn rec2020_to_srgb() -> Mat3 {
    mat_mul(&mat_inv(&srgb_to_xyz()), &rec2020_to_xyz())
}
/// linear sRGB -> linear Rec.2020.
pub fn srgb_to_rec2020() -> Mat3 {
    mat_inv(&rec2020_to_srgb())
}
/// linear Rec.2020 -> LMS (Oklab, trước căn bậc ba).
pub fn rec2020_to_lms() -> Mat3 {
    mat_mul(&OKLAB_M1, &rec2020_to_xyz())
}

/// Hàm giải mã sRGB mở rộng (đối xứng cho giá trị âm), theo W3C CSS Color 4.
pub fn srgb_decode(v: f64) -> f64 {
    let a = v.abs();
    let s = if v < 0.0 { -1.0 } else { 1.0 };
    if a <= 0.04045 {
        v / 12.92
    } else {
        s * ((a + 0.055) / 1.055).powf(2.4)
    }
}

/// Hàm mã hóa sRGB mở rộng, theo W3C CSS Color 4.
pub fn srgb_encode(v: f64) -> f64 {
    let a = v.abs();
    let s = if v < 0.0 { -1.0 } else { 1.0 };
    if a > 0.0031308 {
        s * (1.055 * a.powf(1.0 / 2.4) - 0.055)
    } else {
        12.92 * v
    }
}

fn cbrt_signed(x: f64) -> f64 {
    x.cbrt() // f64::cbrt giữ dấu
}

/// XYZ (D65, Y=1) -> Oklab.
pub fn xyz_to_oklab(xyz: Vec3) -> Vec3 {
    let lms = mat_vec(&OKLAB_M1, &xyz);
    let l = [cbrt_signed(lms[0]), cbrt_signed(lms[1]), cbrt_signed(lms[2])];
    mat_vec(&OKLAB_M2, &l)
}

/// linear Rec.2020 -> Oklab.
pub fn rec2020_to_oklab(rgb: Vec3) -> Vec3 {
    let lms = mat_vec(&rec2020_to_lms(), &rgb);
    let l = [cbrt_signed(lms[0]), cbrt_signed(lms[1]), cbrt_signed(lms[2])];
    mat_vec(&OKLAB_M2, &l)
}

/// Oklab -> linear Rec.2020.
pub fn oklab_to_rec2020(lab: Vec3) -> Vec3 {
    let lp = mat_vec(&mat_inv(&OKLAB_M2), &lab);
    let lms = [lp[0] * lp[0] * lp[0], lp[1] * lp[1] * lp[1], lp[2] * lp[2] * lp[2]];
    mat_vec(&mat_inv(&rec2020_to_lms()), &lms)
}

/// sRGB mã hóa (0..1) -> CIE Lab (D65, Y=1), dùng để đo ΔE2000.
pub fn srgb_encoded_to_lab(rgb: Vec3) -> Vec3 {
    let lin = [srgb_decode(rgb[0]), srgb_decode(rgb[1]), srgb_decode(rgb[2])];
    let xyz = mat_vec(&srgb_to_xyz(), &lin);
    let w = [D65_XY[0] / D65_XY[1], 1.0, (1.0 - D65_XY[0] - D65_XY[1]) / D65_XY[1]];
    let eps = 216.0 / 24389.0;
    let kappa = 24389.0 / 27.0;
    let f = |t: f64| if t > eps { t.cbrt() } else { (kappa * t + 16.0) / 116.0 };
    let (fx, fy, fz) = (f(xyz[0] / w[0]), f(xyz[1] / w[1]), f(xyz[2] / w[2]));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// CIEDE2000 theo Sharma, Wu, Dalal (2005), kg = kl = kc = kh = 1.
pub fn delta_e2000_lab(lab1: Vec3, lab2: Vec3) -> f64 {
    let (l1, a1, b1) = (lab1[0], lab1[1], lab1[2]);
    let (l2, a2, b2) = (lab2[0], lab2[1], lab2[2]);
    let pi = std::f64::consts::PI;
    let c1 = (a1 * a1 + b1 * b1).sqrt();
    let c2 = (a2 * a2 + b2 * b2).sqrt();
    let cbar = (c1 + c2) / 2.0;
    let cbar7 = cbar.powi(7);
    let g = 0.5 * (1.0 - (cbar7 / (cbar7 + 25f64.powi(7))).sqrt());
    let a1p = (1.0 + g) * a1;
    let a2p = (1.0 + g) * a2;
    let c1p = (a1p * a1p + b1 * b1).sqrt();
    let c2p = (a2p * a2p + b2 * b2).sqrt();
    let hp = |b: f64, ap: f64| -> f64 {
        if b == 0.0 && ap == 0.0 {
            0.0
        } else {
            let h = b.atan2(ap);
            if h < 0.0 { h + 2.0 * pi } else { h }
        }
    };
    let h1p = hp(b1, a1p);
    let h2p = hp(b2, a2p);
    let dlp = l2 - l1;
    let dcp = c2p - c1p;
    let dhp = if c1p * c2p == 0.0 {
        0.0
    } else {
        let d = h2p - h1p;
        if d.abs() <= pi {
            d
        } else if d > pi {
            d - 2.0 * pi
        } else {
            d + 2.0 * pi
        }
    };
    let dhp_big = 2.0 * (c1p * c2p).sqrt() * (dhp / 2.0).sin();
    let lbarp = (l1 + l2) / 2.0;
    let cbarp = (c1p + c2p) / 2.0;
    let hbarp = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= pi {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 2.0 * pi {
        (h1p + h2p + 2.0 * pi) / 2.0
    } else {
        (h1p + h2p - 2.0 * pi) / 2.0
    };
    let deg = pi / 180.0;
    let t = 1.0 - 0.17 * (hbarp - 30.0 * deg).cos() + 0.24 * (2.0 * hbarp).cos() + 0.32 * (3.0 * hbarp + 6.0 * deg).cos()
        - 0.20 * (4.0 * hbarp - 63.0 * deg).cos();
    let dtheta = 30.0 * deg * (-(((hbarp / deg - 275.0) / 25.0).powi(2))).exp();
    let cbarp7 = cbarp.powi(7);
    let rc = 2.0 * (cbarp7 / (cbarp7 + 25f64.powi(7))).sqrt();
    let sl = 1.0 + 0.015 * (lbarp - 50.0).powi(2) / (20.0 + (lbarp - 50.0).powi(2)).sqrt();
    let sc = 1.0 + 0.045 * cbarp;
    let sh = 1.0 + 0.015 * cbarp * t;
    let rt = -(2.0 * dtheta).sin() * rc;
    ((dlp / sl).powi(2) + (dcp / sc).powi(2) + (dhp_big / sh).powi(2) + rt * (dcp / sc) * (dhp_big / sh)).sqrt()
}

/// ΔE2000 giữa hai màu sRGB mã hóa trong [0,1].
pub fn delta_e2000_srgb(a: Vec3, b: Vec3) -> f64 {
    delta_e2000_lab(srgb_encoded_to_lab(a), srgb_encoded_to_lab(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    /// Dữ liệu kiểm thử công bố của Sharma, Wu, Dalal: 34 hàng L1 a1 b1 L2 a2 b2 dE,
    /// https://hajim.rochester.edu/ece/sites/gsharma/ciede2000/dataNprograms/ciede2000testdata.txt (đọc 2026-11-08).
    const SHARMA: [[f64; 7]; 34] = [
        [50.0000, 2.6772, -79.7751, 50.0000, 0.0000, -82.7485, 2.0425],
        [50.0000, 3.1571, -77.2803, 50.0000, 0.0000, -82.7485, 2.8615],
        [50.0000, 2.8361, -74.0200, 50.0000, 0.0000, -82.7485, 3.4412],
        [50.0000, -1.3802, -84.2814, 50.0000, 0.0000, -82.7485, 1.0000],
        [50.0000, -1.1848, -84.8006, 50.0000, 0.0000, -82.7485, 1.0000],
        [50.0000, -0.9009, -85.5211, 50.0000, 0.0000, -82.7485, 1.0000],
        [50.0000, 0.0000, 0.0000, 50.0000, -1.0000, 2.0000, 2.3669],
        [50.0000, -1.0000, 2.0000, 50.0000, 0.0000, 0.0000, 2.3669],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0009, 7.1792],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0010, 7.1792],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0011, 7.2195],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0012, 7.2195],
        [50.0000, -0.0010, 2.4900, 50.0000, 0.0009, -2.4900, 4.8045],
        [50.0000, -0.0010, 2.4900, 50.0000, 0.0010, -2.4900, 4.8045],
        [50.0000, -0.0010, 2.4900, 50.0000, 0.0011, -2.4900, 4.7461],
        [50.0000, 2.5000, 0.0000, 50.0000, 0.0000, -2.5000, 4.3065],
        [50.0000, 2.5000, 0.0000, 73.0000, 25.0000, -18.0000, 27.1492],
        [50.0000, 2.5000, 0.0000, 61.0000, -5.0000, 29.0000, 22.8977],
        [50.0000, 2.5000, 0.0000, 56.0000, -27.0000, -3.0000, 31.9030],
        [50.0000, 2.5000, 0.0000, 58.0000, 24.0000, 15.0000, 19.4535],
        [50.0000, 2.5000, 0.0000, 50.0000, 3.1736, 0.5854, 1.0000],
        [50.0000, 2.5000, 0.0000, 50.0000, 3.2972, 0.0000, 1.0000],
        [50.0000, 2.5000, 0.0000, 50.0000, 1.8634, 0.5757, 1.0000],
        [50.0000, 2.5000, 0.0000, 50.0000, 3.2592, 0.3350, 1.0000],
        [60.2574, -34.0099, 36.2677, 60.4626, -34.1751, 39.4387, 1.2644],
        [63.0109, -31.0961, -5.8663, 62.8187, -29.7946, -4.0864, 1.2630],
        [61.2901, 3.7196, -5.3901, 61.4292, 2.2480, -4.9620, 1.8731],
        [35.0831, -44.1164, 3.7933, 35.0232, -40.0716, 1.5901, 1.8645],
        [22.7233, 20.0904, -46.6940, 23.0331, 14.9730, -42.5619, 2.0373],
        [36.4612, 47.8580, 18.3852, 36.2715, 50.5065, 21.2231, 1.4146],
        [90.8027, -2.0831, 1.4410, 91.1528, -1.6435, 0.0447, 1.4441],
        [90.9257, -0.5406, -0.9208, 88.6381, -0.8985, -0.7239, 1.5381],
        [6.7747, -0.2908, -2.4247, 5.8714, -0.0985, -2.2286, 0.6377],
        [2.0776, 0.0795, -1.1350, 0.9033, -0.0636, -0.5514, 0.9082],
    ];

    #[test]
    fn delta_e2000_matches_sharma_published_test_data() {
        for (i, r) in SHARMA.iter().enumerate() {
            let de = delta_e2000_lab([r[0], r[1], r[2]], [r[3], r[4], r[5]]);
            assert!(close(de, r[6], 5e-5), "hàng {}: tính {de}, công bố {}", i + 1, r[6]);
            // đối xứng
            let de2 = delta_e2000_lab([r[3], r[4], r[5]], [r[0], r[1], r[2]]);
            assert!(close(de, de2, 1e-9), "hàng {} không đối xứng", i + 1);
        }
    }

    #[test]
    fn primaries_matrices_match_w3c_published_fractions() {
        // W3C CSS Color 4 mục 19, lin_sRGB_to_XYZ và lin_2020_to_XYZ (phân số nguyên văn).
        let srgb: Mat3 = [
            [506752.0 / 1228815.0, 87881.0 / 245763.0, 12673.0 / 70218.0],
            [87098.0 / 409605.0, 175762.0 / 245763.0, 12673.0 / 175545.0],
            [7918.0 / 409605.0, 87881.0 / 737289.0, 1001167.0 / 1053270.0],
        ];
        let rec2020: Mat3 = [
            [63426534.0 / 99577255.0, 20160776.0 / 139408157.0, 47086771.0 / 278816314.0],
            [26158966.0 / 99577255.0, 472592308.0 / 697040785.0, 8267143.0 / 139408157.0],
            [0.0, 19567812.0 / 697040785.0, 295819943.0 / 278816314.0],
        ];
        let (s, r) = (srgb_to_xyz(), rec2020_to_xyz());
        for i in 0..3 {
            for j in 0..3 {
                assert!(close(s[i][j], srgb[i][j], 1e-9), "sRGB [{i}][{j}] {} vs {}", s[i][j], srgb[i][j]);
                assert!(close(r[i][j], rec2020[i][j], 1e-9), "Rec2020 [{i}][{j}] {} vs {}", r[i][j], rec2020[i][j]);
            }
        }
    }

    #[test]
    fn white_maps_to_white_between_spaces() {
        let w = mat_vec(&rec2020_to_srgb(), &[1.0, 1.0, 1.0]);
        for c in w {
            assert!(close(c, 1.0, 1e-9), "{w:?}");
        }
        let back = mat_vec(&srgb_to_rec2020(), &[1.0, 1.0, 1.0]);
        for c in back {
            assert!(close(c, 1.0, 1e-9));
        }
    }

    #[test]
    fn srgb_transfer_roundtrip_and_known_points() {
        for i in 0..=100 {
            let x = i as f64 / 100.0;
            assert!(close(srgb_decode(srgb_encode(x)), x, 1e-12));
        }
        assert!(close(srgb_encode(0.0), 0.0, 1e-15));
        assert!(close(srgb_encode(1.0), 1.0, 1e-12));
        // ngưỡng nối: 0.0031308 * 12.92 = 0.04044...
        assert!(close(srgb_encode(0.0031308), 12.92 * 0.0031308, 1e-6));
        // đối xứng mở rộng
        assert!(close(srgb_encode(-0.5), -srgb_encode(0.5), 1e-15));
    }

    #[test]
    fn oklab_matches_ottosson_published_samples() {
        // Bảng "example XYZ and Oklab pairs" của Ottosson, làm tròn 3 chữ số.
        let cases: [([f64; 3], [f64; 3]); 4] = [
            ([0.950, 1.000, 1.089], [1.000, 0.000, 0.000]),
            ([1.000, 0.000, 0.000], [0.450, 1.236, -0.019]),
            ([0.000, 1.000, 0.000], [0.922, -0.671, 0.263]),
            ([0.000, 0.000, 1.000], [0.153, -1.415, -0.449]),
        ];
        for (xyz, lab) in cases {
            let got = xyz_to_oklab(xyz);
            for c in 0..3 {
                assert!(close(got[c], lab[c], 1.5e-3), "xyz {xyz:?}: kênh {c} tính {} công bố {}", got[c], lab[c]);
            }
        }
    }

    #[test]
    fn rec2020_white_is_oklab_white() {
        // Quan sát: L=0.99999880, a=-2.2e-5, b=-1.2e-4 (trắng suy từ xy 0.3127,0.3290). Ottosson chỉ công bố
        // "D65 -> L=1, a=0, b=0"; bảng mẫu của ông làm tròn 3 chữ số, nên dùng dung sai 5e-4. Nguyên nhân độ lệch
        // 1e-4 chưa được điều tra.
        let lab = rec2020_to_oklab([1.0, 1.0, 1.0]);
        assert!(close(lab[0], 1.0, 5e-4) && close(lab[1], 0.0, 5e-4) && close(lab[2], 0.0, 5e-4), "{lab:?}");
    }

    #[test]
    fn oklab_roundtrip_including_out_of_gamut() {
        for rgb in [[0.2, 0.4, 0.6], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.5, 0.1, 0.05], [-0.05, 0.3, 0.2]] {
            let back = oklab_to_rec2020(rec2020_to_oklab(rgb));
            for c in 0..3 {
                assert!(close(back[c], rgb[c], 1e-9), "{rgb:?} -> {back:?}");
            }
        }
    }

    #[test]
    fn lab_of_white_and_black() {
        let w = srgb_encoded_to_lab([1.0, 1.0, 1.0]);
        assert!(close(w[0], 100.0, 1e-6) && close(w[1], 0.0, 1e-4) && close(w[2], 0.0, 1e-4), "{w:?}");
        let k = srgb_encoded_to_lab([0.0, 0.0, 0.0]);
        assert!(close(k[0], 0.0, 1e-9));
    }

    #[test]
    fn delta_e_of_identical_is_zero_and_grows_with_difference() {
        assert_eq!(delta_e2000_srgb([0.3, 0.5, 0.7], [0.3, 0.5, 0.7]), 0.0);
        let small = delta_e2000_srgb([0.5, 0.5, 0.5], [0.51, 0.5, 0.5]);
        let big = delta_e2000_srgb([0.5, 0.5, 0.5], [0.6, 0.5, 0.5]);
        assert!(small > 0.0 && big > small);
    }
}
```

- [ ] **Bước 4: Chạy test, kỳ vọng ĐẠT.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --lib reference::color 2>&1 | tail -20
```

Kỳ vọng: `running 9 tests` ... `9 passed`, trong đó `delta_e2000_matches_sharma_published_test_data`, `primaries_matrices_match_w3c_published_fractions` và `oklab_matches_ottosson_published_samples` đạt. Nếu một test dữ liệu công bố hỏng: **dừng, BLOCKED**, không sửa hằng số hay dung sai.

- [ ] **Bước 5: Báo cáo Task 3** (trạng thái, đầu ra Bước 4).

---
### Task 4: Tham chiếu CPU — đường cong, LUT 3D, chuỗi phép

**Spec:** mục 3.3 (gồm P1, P2), 5. **Phụ thuộc:** Task 3.

**Files:**
- Tạo: `crates/edp-engine/src/reference/curve.rs`, `crates/edp-engine/src/reference/lut.rs`, `crates/edp-engine/tests/fixtures/identity_33.cube`, `crates/edp-engine/tests/fixtures/warm_33.cube`
- Sửa (thay bản tạm): `crates/edp-engine/src/reference/mod.rs`

**Interfaces:**
- Produces: `reference::curve::{eval_curve, build_table, identity_table, lookup, CURVE_TABLE_SIZE}`; `reference::lut::Lut3D { size, data }` với `parse_cube`, `to_cube_text`, `identity`, `sample_tetra`; `reference::{Prepared, prepare, render_pixel, render_region, render}`.
- Điểm tạm thời có ghi chú trong mã: **P1** (đường cong áp lên L của Oklab, chỉ để thử hạ tầng) và **P2** (cắt từng kênh về [0,1] trước khi tra LUT).

- [ ] **Bước 1: Sao chép hai LUT thử do spike S-3 sinh ra** (đã được Affinity 3.3.3 áp đúng):

```bash
mkdir -p /e/Project/EDP/crates/edp-engine/tests/fixtures && cp /e/Project/EDP/spikes/out/s3/identity_33.cube /e/Project/EDP/spikes/out/s3/warm_33.cube /e/Project/EDP/crates/edp-engine/tests/fixtures/ && ls -l /e/Project/EDP/crates/edp-engine/tests/fixtures/
```

Kỳ vọng: hai tệp mỗi tệp khoảng 970 KB.

- [ ] **Bước 2: Tạo `reference/curve.rs`.**

```rust
//! Đường cong tone: nội suy monotone cubic (Fritsch-Carlson), dựng thành bảng 1D để dùng chung cho CPU và GPU.
//! Nguồn thuật toán: Fritsch và Carlson (1980); mô tả ở https://en.wikipedia.org/wiki/Monotone_cubic_interpolation
//! Ngoài khoảng [x đầu, x cuối] đường cong giữ giá trị hằng của điểm đầu/cuối (quy ước của GĐ1a).

/// Kích thước bảng 1D (tham số thử của GĐ1a).
pub const CURVE_TABLE_SIZE: usize = 1024;

/// Hàm đường cong chính xác (f64) qua các điểm (x tăng ngặt).
pub fn eval_curve(points: &[[f64; 2]], x: f64) -> f64 {
    let n = points.len();
    assert!(n >= 2);
    let xs: Vec<f64> = points.iter().map(|p| p[0]).collect();
    let ys: Vec<f64> = points.iter().map(|p| p[1]).collect();
    if x <= xs[0] {
        return ys[0];
    }
    if x >= xs[n - 1] {
        return ys[n - 1];
    }
    let h: Vec<f64> = (0..n - 1).map(|k| xs[k + 1] - xs[k]).collect();
    let delta: Vec<f64> = (0..n - 1).map(|k| (ys[k + 1] - ys[k]) / h[k]).collect();
    // tiếp tuyến ban đầu
    let mut m = vec![0.0; n];
    m[0] = delta[0];
    m[n - 1] = delta[n - 2];
    for k in 1..n - 1 {
        m[k] = if delta[k - 1] * delta[k] <= 0.0 { 0.0 } else { (delta[k - 1] + delta[k]) / 2.0 };
    }
    // điều kiện đơn điệu của Fritsch-Carlson
    for k in 0..n - 1 {
        if delta[k] == 0.0 {
            m[k] = 0.0;
            m[k + 1] = 0.0;
        } else {
            let a = m[k] / delta[k];
            let b = m[k + 1] / delta[k];
            let s = a * a + b * b;
            if s > 9.0 {
                let tau = 3.0 / s.sqrt();
                m[k] = tau * a * delta[k];
                m[k + 1] = tau * b * delta[k];
            }
        }
    }
    // tìm đoạn chứa x
    let mut k = 0;
    while k < n - 2 && x >= xs[k + 1] {
        k += 1;
    }
    let t = (x - xs[k]) / h[k];
    let (t2, t3) = (t * t, t * t * t);
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    h00 * ys[k] + h10 * h[k] * m[k] + h01 * ys[k + 1] + h11 * h[k] * m[k + 1]
}

/// Bảng 1D gồm `CURVE_TABLE_SIZE` giá trị tại x = i / (N-1).
pub fn build_table(points: &[[f64; 2]]) -> Vec<f64> {
    (0..CURVE_TABLE_SIZE).map(|i| eval_curve(points, i as f64 / (CURVE_TABLE_SIZE - 1) as f64)).collect()
}

/// Bảng của đường chéo (đường cong "không đổi").
pub fn identity_table() -> Vec<f64> {
    build_table(&[[0.0, 0.0], [1.0, 1.0]])
}

/// Áp bảng lên L (nội suy tuyến tính, tự viết giống shader). Ngoài [0,1] giữ độ dốc 1:
/// kết quả = bảng(clamp(l)) + (l - clamp(l)); không cắt giá trị (color-pipeline.md mục 1.3).
pub fn lookup(table: &[f64], l: f64) -> f64 {
    let n = table.len();
    let c = l.clamp(0.0, 1.0);
    let t = c * (n - 1) as f64;
    let i0 = (t.floor() as usize).min(n - 2);
    let f = t - i0 as f64;
    table[i0] * (1.0 - f) + table[i0 + 1] * f + (l - c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_is_identity() {
        let t = identity_table();
        for i in 0..=200 {
            let x = i as f64 / 200.0;
            assert!((lookup(&t, x) - x).abs() < 1e-9, "x={x}");
        }
    }

    #[test]
    fn passes_through_control_points() {
        let pts = [[0.0, 0.0], [0.25, 0.4], [0.6, 0.55], [1.0, 1.0]];
        for p in pts {
            assert!((eval_curve(&pts, p[0]) - p[1]).abs() < 1e-12, "{p:?}");
        }
    }

    #[test]
    fn is_monotone_for_monotone_data_including_flat_and_steep_segments() {
        let pts = [[0.0, 0.0], [0.1, 0.0], [0.2, 0.9], [0.5, 0.95], [1.0, 1.0]];
        let mut prev = -1.0;
        for i in 0..=2000 {
            let y = eval_curve(&pts, i as f64 / 2000.0);
            assert!(y >= prev - 1e-12, "không đơn điệu tại i={i}: {y} < {prev}");
            prev = y;
        }
    }

    #[test]
    fn constant_outside_the_point_range() {
        let pts = [[0.2, 0.3], [0.8, 0.7]];
        assert_eq!(eval_curve(&pts, 0.0), 0.3);
        assert_eq!(eval_curve(&pts, 1.0), 0.7);
    }

    #[test]
    fn table_lookup_close_to_exact_curve() {
        let pts = [[0.0, 0.0], [0.3, 0.2], [0.7, 0.85], [1.0, 1.0]];
        let t = build_table(&pts);
        for i in 0..=1000 {
            let x = i as f64 / 1000.0;
            assert!((lookup(&t, x) - eval_curve(&pts, x)).abs() < 1e-5, "x={x}");
        }
    }

    #[test]
    fn lookup_keeps_slope_one_outside_unit_interval() {
        let t = build_table(&[[0.0, 0.0], [0.5, 0.7], [1.0, 1.0]]);
        // curve(1) = 1 và curve(0) = 0 => ngoài [0,1] là đường chéo
        assert!((lookup(&t, 1.5) - 1.5).abs() < 1e-9);
        assert!((lookup(&t, -0.25) - (-0.25)).abs() < 1e-9);
        // nếu điểm cuối y=0.9 thì ngoài khoảng dịch 0.9-1.0
        let t2 = build_table(&[[0.0, 0.0], [1.0, 0.9]]);
        assert!((lookup(&t2, 1.5) - (0.9 + 0.5)).abs() < 1e-9);
    }
}
```

- [ ] **Bước 3: Tạo `reference/lut.rs`.**

```rust
//! LUT 3D: đọc tệp .cube và nội suy tetrahedral (bản tham chiếu f64).
//! Quy ước (docs/specs/recipe-theme.md mục 6): .cube 3D, miền [0,1], R chạy nhanh nhất, nội suy tetrahedral.

#[derive(Clone, Debug)]
pub struct Lut3D {
    pub size: usize,
    /// Độ dài size^3 * 3; chỉ số ((b * size + g) * size + r) * 3.
    pub data: Vec<f64>,
}

impl Lut3D {
    /// Đọc văn bản .cube. Chỉ hỗ trợ LUT_3D_SIZE và miền mặc định 0..1; mọi thứ khác là lỗi, không đoán.
    pub fn parse_cube(text: &str) -> Result<Lut3D, String> {
        let mut size: Option<usize> = None;
        let mut data: Vec<f64> = Vec::new();
        for (ln, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("TITLE") {
                continue;
            }
            let mut it = line.split_whitespace();
            let first = it.next().unwrap();
            match first {
                "LUT_3D_SIZE" => {
                    let n: usize = it
                        .next()
                        .ok_or_else(|| format!("dòng {}: thiếu giá trị LUT_3D_SIZE", ln + 1))?
                        .parse()
                        .map_err(|_| format!("dòng {}: LUT_3D_SIZE không phải số nguyên", ln + 1))?;
                    if !(2..=256).contains(&n) {
                        return Err(format!("LUT_3D_SIZE {n} ngoài [2, 256]"));
                    }
                    size = Some(n);
                }
                "LUT_1D_SIZE" => return Err("LUT 1D trong .cube chưa được hỗ trợ".into()),
                "DOMAIN_MIN" | "DOMAIN_MAX" => {
                    let want = if first == "DOMAIN_MIN" { 0.0 } else { 1.0 };
                    for _ in 0..3 {
                        let v: f64 = it
                            .next()
                            .ok_or_else(|| format!("dòng {}: thiếu giá trị {first}", ln + 1))?
                            .parse()
                            .map_err(|_| format!("dòng {}: {first} không phải số", ln + 1))?;
                        if (v - want).abs() > 1e-12 {
                            return Err(format!("{first} khác {want} chưa được hỗ trợ"));
                        }
                    }
                }
                _ => {
                    let r: f64 = first.parse().map_err(|_| format!("dòng {}: không hiểu '{}'", ln + 1, first))?;
                    let g: f64 = it.next().ok_or_else(|| format!("dòng {}: thiếu kênh g", ln + 1))?.parse().map_err(|_| format!("dòng {}: g không phải số", ln + 1))?;
                    let b: f64 = it.next().ok_or_else(|| format!("dòng {}: thiếu kênh b", ln + 1))?.parse().map_err(|_| format!("dòng {}: b không phải số", ln + 1))?;
                    data.extend_from_slice(&[r, g, b]);
                }
            }
        }
        let size = size.ok_or("thiếu LUT_3D_SIZE")?;
        if data.len() != size * size * size * 3 {
            return Err(format!("số dòng dữ liệu {} khác kỳ vọng {}", data.len() / 3, size * size * size));
        }
        Ok(Lut3D { size, data })
    }

    /// LUT identity kích thước `size` (R chạy nhanh nhất).
    pub fn identity(size: usize) -> Lut3D {
        let mut data = Vec::with_capacity(size * size * size * 3);
        let s = (size - 1) as f64;
        for b in 0..size {
            for g in 0..size {
                for r in 0..size {
                    data.extend_from_slice(&[r as f64 / s, g as f64 / s, b as f64 / s]);
                }
            }
        }
        Lut3D { size, data }
    }

    /// Văn bản .cube (R chạy nhanh nhất, miền 0..1), 10 chữ số thập phân để khứ hồi gần như chính xác.
    pub fn to_cube_text(&self, title: &str) -> String {
        let mut s = format!("TITLE \"{title}\"
LUT_3D_SIZE {}
DOMAIN_MIN 0.0 0.0 0.0
DOMAIN_MAX 1.0 1.0 1.0
", self.size);
        for p in self.data.chunks(3) {
            s.push_str(&format!("{:.10} {:.10} {:.10}
", p[0], p[1], p[2]));
        }
        s
    }

    fn at(&self, r: usize, g: usize, b: usize) -> [f64; 3] {
        let i = ((b * self.size + g) * self.size + r) * 3;
        [self.data[i], self.data[i + 1], self.data[i + 2]]
    }

    /// Nội suy tetrahedral. Đầu vào được cắt về [0,1].
    pub fn sample_tetra(&self, rgb: [f64; 3]) -> [f64; 3] {
        let n = self.size;
        let mut idx = [0usize; 3];
        let mut f = [0.0f64; 3];
        for c in 0..3 {
            let s = rgb[c].clamp(0.0, 1.0) * (n - 1) as f64;
            idx[c] = (s.floor() as usize).min(n - 2);
            f[c] = s - idx[c] as f64;
        }
        let (r, g, b) = (idx[0], idx[1], idx[2]);
        let c000 = self.at(r, g, b);
        let c100 = self.at(r + 1, g, b);
        let c010 = self.at(r, g + 1, b);
        let c001 = self.at(r, g, b + 1);
        let c110 = self.at(r + 1, g + 1, b);
        let c101 = self.at(r + 1, g, b + 1);
        let c011 = self.at(r, g + 1, b + 1);
        let c111 = self.at(r + 1, g + 1, b + 1);
        let (fr, fg, fb) = (f[0], f[1], f[2]);
        // (c_a, w_a), (c_b, w_b), (c_c, w_c): c000 + wa*(ca-c000?)... viết tường minh từng nhánh
        let mut out = [0.0; 3];
        for ch in 0..3 {
            out[ch] = if fr >= fg {
                if fg >= fb {
                    c000[ch] + fr * (c100[ch] - c000[ch]) + fg * (c110[ch] - c100[ch]) + fb * (c111[ch] - c110[ch])
                } else if fr >= fb {
                    c000[ch] + fr * (c100[ch] - c000[ch]) + fb * (c101[ch] - c100[ch]) + fg * (c111[ch] - c101[ch])
                } else {
                    c000[ch] + fb * (c001[ch] - c000[ch]) + fr * (c101[ch] - c001[ch]) + fg * (c111[ch] - c101[ch])
                }
            } else if fr >= fb {
                c000[ch] + fg * (c010[ch] - c000[ch]) + fr * (c110[ch] - c010[ch]) + fb * (c111[ch] - c110[ch])
            } else if fg >= fb {
                c000[ch] + fg * (c010[ch] - c000[ch]) + fb * (c011[ch] - c010[ch]) + fr * (c111[ch] - c011[ch])
            } else {
                c000[ch] + fb * (c001[ch] - c000[ch]) + fg * (c011[ch] - c001[ch]) + fr * (c111[ch] - c011[ch])
            };
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: &mut u64) -> f64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((*seed >> 11) as f64) / ((1u64 << 53) as f64)
    }

    #[test]
    fn identity_lut_returns_input() {
        let lut = Lut3D::identity(33);
        let mut seed = 1;
        for _ in 0..2000 {
            let p = [lcg(&mut seed), lcg(&mut seed), lcg(&mut seed)];
            let o = lut.sample_tetra(p);
            for c in 0..3 {
                assert!((o[c] - p[c]).abs() < 1e-12, "{p:?} -> {o:?}");
            }
        }
    }

    #[test]
    fn exact_for_affine_lut_in_every_tetrahedron() {
        // Hàm affine: tetrahedral phải chính xác (trilinear cũng vậy); thử nhiều điểm để phủ cả 6 tứ diện.
        let size = 9;
        let mut lut = Lut3D::identity(size);
        let f = |p: [f64; 3]| [0.2 + 0.5 * p[0] - 0.1 * p[1] + 0.3 * p[2], 0.1 * p[0] + 0.8 * p[1], 0.9 - 0.4 * p[2] + 0.05 * p[0]];
        for b in 0..size {
            for g in 0..size {
                for r in 0..size {
                    let s = (size - 1) as f64;
                    let o = f([r as f64 / s, g as f64 / s, b as f64 / s]);
                    let i = ((b * size + g) * size + r) * 3;
                    lut.data[i..i + 3].copy_from_slice(&o);
                }
            }
        }
        let mut seed = 7;
        for _ in 0..5000 {
            let p = [lcg(&mut seed), lcg(&mut seed), lcg(&mut seed)];
            let (o, e) = (lut.sample_tetra(p), f(p));
            for c in 0..3 {
                assert!((o[c] - e[c]).abs() < 1e-12, "{p:?}: {o:?} vs {e:?}");
            }
        }
    }

    #[test]
    fn continuous_across_tetrahedron_boundaries() {
        // LUT phi tuyến: kiểm tra liên tục khi dịch một đoạn rất nhỏ qua các mặt fr=fg, fg=fb, fr=fb.
        let size = 5;
        let mut lut = Lut3D::identity(size);
        for (i, v) in lut.data.iter_mut().enumerate() {
            *v = ((i as f64 * 0.37).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        }
        let eps = 1e-9;
        for base in [[0.3, 0.3, 0.3], [0.41, 0.41, 0.2], [0.2, 0.55, 0.55], [0.6, 0.2, 0.6], [0.35, 0.35, 0.35]] {
            let a = lut.sample_tetra(base);
            for d in [[eps, 0.0, 0.0], [0.0, eps, 0.0], [0.0, 0.0, eps], [-eps, 0.0, 0.0]] {
                let p = [base[0] + d[0], base[1] + d[1], base[2] + d[2]];
                let b = lut.sample_tetra(p);
                for c in 0..3 {
                    assert!((a[c] - b[c]).abs() < 1e-6, "gián đoạn tại {base:?}");
                }
            }
        }
    }

    #[test]
    fn cube_text_roundtrip_is_near_exact() {
        let mut lut = Lut3D::identity(5);
        for (i, v) in lut.data.iter_mut().enumerate() {
            *v = ((i as f64 * 0.77).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        }
        let back = Lut3D::parse_cube(&lut.to_cube_text("t")).unwrap();
        assert_eq!(back.size, 5);
        for (a, b) in lut.data.iter().zip(back.data.iter()) {
            assert!((a - b).abs() < 1e-9);
        }
    }

    #[test]
    fn corners_are_exact_and_input_is_clamped() {
        let lut = Lut3D::identity(33);
        assert_eq!(lut.sample_tetra([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
        assert_eq!(lut.sample_tetra([1.0, 1.0, 1.0]), [1.0, 1.0, 1.0]);
        let o = lut.sample_tetra([2.0, -1.0, 0.5]);
        assert!((o[0] - 1.0).abs() < 1e-12 && o[1].abs() < 1e-12 && (o[2] - 0.5).abs() < 1e-12);
    }

    #[test]
    fn parse_cube_roundtrip_and_errors() {
        let id = Lut3D::identity(3);
        let mut text = String::from("TITLE \"t\"\n# nhận xét\nLUT_3D_SIZE 3\nDOMAIN_MIN 0.0 0.0 0.0\nDOMAIN_MAX 1.0 1.0 1.0\n");
        for p in id.data.chunks(3) {
            text.push_str(&format!("{:.6} {:.6} {:.6}\n", p[0], p[1], p[2]));
        }
        let parsed = Lut3D::parse_cube(&text).unwrap();
        assert_eq!(parsed.size, 3);
        for (a, b) in parsed.data.iter().zip(id.data.iter()) {
            assert!((a - b).abs() < 1e-6);
        }
        assert!(Lut3D::parse_cube("LUT_3D_SIZE 2\n0 0 0\n").is_err()); // thiếu dòng
        assert!(Lut3D::parse_cube("LUT_1D_SIZE 4\n").is_err());
        assert!(Lut3D::parse_cube("DOMAIN_MAX 2 2 2\nLUT_3D_SIZE 2\n").is_err());
        assert!(Lut3D::parse_cube("0 0 0\n").is_err()); // thiếu size
    }

    #[test]
    fn parses_the_s3_spike_cube_fixtures() {
        // Tệp thử do spike S-3 sinh ra (33^3), đã được Affinity 3.3.3 áp đúng; chép vào tests/fixtures.
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let id = Lut3D::parse_cube(&std::fs::read_to_string(base.join("identity_33.cube")).unwrap()).unwrap();
        assert_eq!(id.size, 33);
        let warm = Lut3D::parse_cube(&std::fs::read_to_string(base.join("warm_33.cube")).unwrap()).unwrap();
        assert_eq!(warm.size, 33);
        // warm_lut của spike: R nhân 1.06 (kẹp 1), B nhân 0.94. Kiểm tra tại điểm giữa.
        let o = warm.sample_tetra([0.5, 0.5, 0.5]);
        assert!((o[0] - 0.53).abs() < 1e-5 && (o[1] - 0.5).abs() < 1e-5 && (o[2] - 0.47).abs() < 1e-5, "{o:?}");
        let o = id.sample_tetra([0.3, 0.6, 0.9]);
        assert!((o[0] - 0.3).abs() < 1e-5 && (o[1] - 0.6).abs() < 1e-5 && (o[2] - 0.9).abs() < 1e-5, "{o:?}");
    }
}
```

- [ ] **Bước 4: Thay `reference/mod.rs`** bằng bản đầy đủ (chuỗi phép và test).

```rust
//! Bản tham chiếu CPU f64 của chuỗi phép GĐ1a. Viết độc lập với shader để có kiểm tra tuyệt đối.
//! Thứ tự theo docs/specs/recipe-theme.md mục 2: phơi sáng -> đường cong -> LUT 3D -> biến đổi đầu ra.
pub mod color;
pub mod curve;
pub mod lut;

use color::*;
use edp_core::{ImageBuf, Recipe};
use lut::Lut3D;

/// Dữ liệu đã chuẩn bị từ Recipe: bảng đường cong và LUT. Dùng chung cho CPU và GPU.
pub struct Prepared<'a> {
    pub exposure_ev: f64,
    pub curve_table: Option<Vec<f64>>,
    pub lut: Option<(&'a Lut3D, f64)>, // (LUT, intensity 0..1)
}

pub fn prepare<'a>(recipe: &Recipe, lut: Option<&'a Lut3D>) -> Result<Prepared<'a>, String> {
    recipe.validate()?;
    let curve_table = recipe.tone.curve.as_ref().map(|c| curve::build_table(&c.points));
    let lut = match (&recipe.lut, lut) {
        (Some(l), Some(t)) => Some((t, l.intensity / 100.0)),
        (Some(_), None) => return Err("Recipe có lut nhưng không có dữ liệu LUT".into()),
        (None, _) => None,
    };
    Ok(Prepared { exposure_ev: recipe.base.exposure, curve_table, lut })
}

/// Render một pixel: đầu vào linear Rec.2020, đầu ra sRGB mã hóa đã cắt về [0,1].
pub fn render_pixel(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    let mut rgb: Vec3 = [rgb_in[0] as f64, rgb_in[1] as f64, rgb_in[2] as f64];
    // 2. phơi sáng
    if p.exposure_ev != 0.0 {
        let k = 2f64.powf(p.exposure_ev);
        rgb = [rgb[0] * k, rgb[1] * k, rgb[2] * k];
    }
    // 4. đường cong trên L của Oklab (P1: chỉ để thử hạ tầng)
    if let Some(table) = &p.curve_table {
        let mut lab = rec2020_to_oklab(rgb);
        lab[0] = curve::lookup(table, lab[0]);
        rgb = oklab_to_rec2020(lab);
    }
    // 7. LUT 3D trong không gian sRGB mã hóa; P2: cắt từng kênh về [0,1] trước khi tra
    if let Some((lut, k)) = &p.lut {
        let s = mat_vec(&rec2020_to_srgb(), &rgb);
        let enc = [srgb_encode(s[0].clamp(0.0, 1.0)), srgb_encode(s[1].clamp(0.0, 1.0)), srgb_encode(s[2].clamp(0.0, 1.0))];
        let l = lut.sample_tetra(enc);
        let mixed = [enc[0] * (1.0 - k) + l[0] * k, enc[1] * (1.0 - k) + l[1] * k, enc[2] * (1.0 - k) + l[2] * k];
        let lin = [srgb_decode(mixed[0]), srgb_decode(mixed[1]), srgb_decode(mixed[2])];
        rgb = mat_vec(&srgb_to_rec2020(), &lin);
    }
    // 9. biến đổi đầu ra: sang sRGB, mã hóa, cắt
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    [srgb_encode(s[0]).clamp(0.0, 1.0), srgb_encode(s[1]).clamp(0.0, 1.0), srgb_encode(s[2]).clamp(0.0, 1.0)]
}

/// Render cả vùng (x, y, w, h) của ảnh; đầu ra là ImageBuf kích thước (w, h) với sRGB mã hóa.
pub fn render_region(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
    if x + w > image.width || y + h > image.height {
        return Err(format!("vùng ({x},{y},{w},{h}) vượt ảnh {}x{}", image.width, image.height));
    }
    let prep = prepare(recipe, lut)?;
    let mut out = ImageBuf::zeros(w, h);
    for j in 0..h {
        for i in 0..w {
            let o = render_pixel(&prep, image.pixel(x + i, y + j));
            out.set_pixel(i, j, [o[0] as f32, o[1] as f32, o[2] as f32]);
        }
    }
    Ok(out)
}

pub fn render(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
    render_region(recipe, lut, image, 0, 0, image.width, image.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(json: &str) -> Recipe {
        Recipe::from_json(json).unwrap()
    }

    #[test]
    fn neutral_recipe_is_srgb_encode_of_converted_input() {
        let img = ImageBuf::new(1, 1, vec![0.18, 0.18, 0.18]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        // xám trung tính Rec.2020 -> xám sRGB: mỗi kênh = encode(0.18)
        let e = srgb_encode(0.18) as f32;
        for c in 0..3 {
            assert!((o.data[c] - e).abs() < 1e-6, "{:?}", o.data);
        }
    }

    #[test]
    fn exposure_plus_one_stop_doubles_linear_value() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        let o = render(&r(r#"{"base":{"exposure":1}}"#), None, &img).unwrap();
        assert!((o.data[0] as f64 - srgb_encode(0.2)).abs() < 1e-6);
    }

    #[test]
    fn diagonal_curve_does_not_change_result() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.9, 0.3]).unwrap();
        let a = render(&r("{}"), None, &img).unwrap();
        let b = render(&r(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}}}"#), None, &img).unwrap();
        for i in 0..a.data.len() {
            assert!((a.data[i] - b.data[i]).abs() < 1e-5, "i={i}");
        }
    }

    #[test]
    fn identity_lut_at_any_intensity_does_not_change_in_gamut_result() {
        let lut = Lut3D::identity(33);
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.3, 0.3]).unwrap();
        let base = render(&r("{}"), None, &img).unwrap();
        for k in [0, 50, 100] {
            let j = format!(r#"{{"lut":{{"id":"id.cube","intensity":{k}}}}}"#);
            let o = render(&r(&j), Some(&lut), &img).unwrap();
            for i in 0..base.data.len() {
                assert!((base.data[i] - o.data[i]).abs() < 1e-5, "k={k} i={i}: {} vs {}", base.data[i], o.data[i]);
            }
        }
    }

    #[test]
    fn lut_intensity_zero_equals_no_lut_and_hundred_equals_full() {
        // LUT đảo kênh (r<->b) để thấy khác biệt rõ.
        let size = 5;
        let mut lut = Lut3D::identity(size);
        for b in 0..size {
            for g in 0..size {
                for rr in 0..size {
                    let s = (size - 1) as f64;
                    let i = ((b * size + g) * size + rr) * 3;
                    lut.data[i..i + 3].copy_from_slice(&[b as f64 / s, g as f64 / s, rr as f64 / s]);
                }
            }
        }
        let img = ImageBuf::new(1, 1, vec![0.3, 0.2, 0.1]).unwrap();
        let none = render(&r("{}"), None, &img).unwrap();
        let z = render(&r(r#"{"lut":{"id":"x","intensity":0}}"#), Some(&lut), &img).unwrap();
        let full = render(&r(r#"{"lut":{"id":"x","intensity":100}}"#), Some(&lut), &img).unwrap();
        let half = render(&r(r#"{"lut":{"id":"x","intensity":50}}"#), Some(&lut), &img).unwrap();
        for c in 0..3 {
            assert!((none.data[c] - z.data[c]).abs() < 1e-5);
        }
        assert!((full.data[0] - none.data[2]).abs() < 0.02 && (full.data[2] - none.data[0]).abs() < 0.02, "{:?} {:?}", full.data, none.data);
        assert!(half.data[0] > full.data[0].min(none.data[0]) - 1e-3 && half.data[0] < full.data[0].max(none.data[0]) + 1e-3);
    }

    #[test]
    fn output_is_clamped_to_unit_interval() {
        let img = ImageBuf::new(1, 1, vec![5.0, -0.3, 0.2]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        for c in 0..3 {
            assert!((0.0..=1.0).contains(&o.data[c]), "{:?}", o.data);
        }
    }

    #[test]
    fn region_render_equals_slice_of_full_render() {
        let mut data = Vec::new();
        for i in 0..(7 * 5) {
            let v = (i as f32) / 35.0;
            data.extend_from_slice(&[v, 1.0 - v, (v * 3.0).fract()]);
        }
        let img = ImageBuf::new(7, 5, data).unwrap();
        let rc = r(r#"{"base":{"exposure":0.5},"tone":{"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 2, 1, 4, 3).unwrap();
        for j in 0..3 {
            for i in 0..4 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 2, j + 1));
            }
        }
        assert!(render_region(&rc, None, &img, 5, 0, 4, 1).is_err());
    }

    #[test]
    fn lut_required_when_recipe_has_lut() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        assert!(render(&r(r#"{"lut":{"id":"x"}}"#), None, &img).is_err());
    }
}
```

- [ ] **Bước 5: Chạy test, kỳ vọng ĐẠT.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --lib 2>&1 | tail -45
```

Kỳ vọng: `running 30 tests` ... `30 passed` (color 9, curve 6, lut 7, chuỗi phép 8).

- [ ] **Bước 6: Báo cáo Task 4** (trạng thái, đầu ra Bước 1 và Bước 5).

---
### Task 5: Shader hợp nhất, `Renderer` và test GPU so với tham chiếu

**Spec:** mục 3.4, 3.5, 5, 8 (tiêu chí 3, 4). **Phụ thuộc:** Task 4.

**Files:**
- Tạo: `crates/edp-engine/src/shader.rs`, `crates/edp-engine/src/render.rs`, `crates/edp-engine/src/testutil.rs`, `crates/edp-engine/tests/gpu_parity.rs`
- Sửa: `crates/edp-engine/src/lib.rs`

**Interfaces:**
- Consumes: `Gpu`, `AdapterSelector` (Task 1); `reference::{prepare, color::*, lut::Lut3D}` (Task 3, 4); `edp_core::{ImageBuf, Recipe}` (Task 2).
- Produces: `shader::{OpSig, build}`; `Renderer::{new, upload, dispatch, wait_idle, flush, readback, render_region, render, render_tiled}`, `GpuImage`, `GpuOutput`; `testutil::{gray_ramp, chart24, gradient, noise, warm_lut, twist_lut, recipes, lut_for, golden_images, golden_bytes, parse_golden, Diff, diff, within_tolerance, Lcg}`.

Quy ước kỹ thuật cần giữ (đã kiểm chứng): một compute pass hợp nhất cho mỗi vùng; giá trị giữ f32 trong thanh ghi; ảnh vào/ra `rgba16float`; bảng LUT 1D/3D trong storage buffer với nội suy tự viết; không dùng `shader-f16`; tham chiếu CPU của test nhận **ảnh vào đã qua f16** (`quantize_f16`) vì engine lưu ảnh vào ở f16 (ADR-005).

- [ ] **Bước 1: Tạo `testutil.rs`** (ảnh thử tổng hợp, Recipe thử gồm các ca biên, đo sai khác, định dạng golden `EDPG`).

```rust
//! Công cụ dùng chung cho test và golden: ảnh thử tổng hợp, bộ Recipe thử, và đo sai khác.
//! Chỉ ảnh tổng hợp, không dùng ảnh người (spec GĐ1a mục 5).
use crate::reference::color::delta_e2000_srgb;
use crate::reference::lut::Lut3D;
use edp_core::{ImageBuf, Recipe};

/// Bộ sinh số giả ngẫu nhiên cố định hạt giống (LCG 64-bit), tái lập tuyệt đối.
pub struct Lcg(pub u64);
impl Lcg {
    pub fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

/// Dải xám linear: w x h, cột chạy 0..1 (mũ 2.2 để phủ cả vùng tối).
pub fn gray_ramp(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let t = x as f32 / (w - 1).max(1) as f32;
            let v = t.powf(2.2);
            img.set_pixel(x, y, [v, v, v]);
        }
    }
    img
}

/// Bảng 24 màu số (6x4 ô) trong linear Rec.2020, mỗi ô `cell` pixel vuông.
/// Giá trị ô: dải xám 6 mức, rồi 18 màu lấy từ lưới (r,g,b) cố định, gồm vài màu bão hòa.
pub fn chart24(cell: u32) -> ImageBuf {
    let mut patches: Vec<[f32; 3]> = Vec::new();
    for i in 0..6 {
        let v = (i as f32 / 5.0).powf(2.2);
        patches.push([v, v, v]);
    }
    let levels = [0.02f32, 0.18, 0.5, 0.9];
    let mut seed = Lcg(2026);
    for _ in 0..18 {
        let pick = |s: &mut Lcg| levels[(s.next_f32() * 4.0) as usize % 4];
        patches.push([pick(&mut seed), pick(&mut seed), pick(&mut seed)]);
    }
    let (w, h) = (6 * cell, 4 * cell);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let idx = (y / cell * 6 + x / cell) as usize;
            img.set_pixel(x, y, patches[idx]);
        }
    }
    img
}

/// Gradient hai chiều trong gam (r theo x, g theo y, b chéo), linear Rec.2020 trong [0, 1].
pub fn gradient(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / (w - 1).max(1) as f32;
            let v = y as f32 / (h - 1).max(1) as f32;
            img.set_pixel(x, y, [u * u, v * v, ((u + v) / 2.0) * ((u + v) / 2.0)]);
        }
    }
    img
}

/// Nhiễu đều trong [lo, hi] mỗi kênh, hạt giống cố định; có thể ra ngoài [0, 1] để thử HDR (hi > 1).
pub fn noise(w: u32, h: u32, lo: f32, hi: f32, seed: u64) -> ImageBuf {
    let mut g = Lcg(seed);
    let data = (0..w as usize * h as usize * 3).map(|_| lo + (hi - lo) * g.next_f32()).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// LUT thử: "warm" của S-3 (R x 1.06 kẹp 1, B x 0.94) kích thước `size`.
pub fn warm_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        p[0] = (p[0] * 1.06).min(1.0);
        p[2] *= 0.94;
    }
    l
}

/// LUT phi tuyến thử: đảo kênh và bóp mềm để tetrahedral khác trilinear rõ.
pub fn twist_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        let (r, g, b) = (p[0], p[1], p[2]);
        p[0] = (0.6 * g + 0.4 * b * b).min(1.0);
        p[1] = (r * r * 0.7 + 0.3 * b).min(1.0);
        p[2] = (0.5 * r + 0.5 * g * g).min(1.0);
    }
    l
}

/// Các Recipe thử (tên, JSON). Gồm biên theo spec mục 8: exposure ±5, đường cong 2 và 32 điểm, LUT intensity 0/50/100.
pub fn recipes() -> Vec<(String, Recipe)> {
    let mut v: Vec<(String, String)> = vec![
        ("neutral".into(), "{}".into()),
        ("exp_plus1".into(), r#"{"base":{"exposure":1}}"#.into()),
        ("exp_minus2_5".into(), r#"{"base":{"exposure":-2.5}}"#.into()),
        ("exp_plus5".into(), r#"{"base":{"exposure":5}}"#.into()),
        ("exp_minus5".into(), r#"{"base":{"exposure":-5}}"#.into()),
        ("curve_2pts".into(), r#"{"tone":{"curve":{"points":[[0,0.05],[1,0.95]]}}}"#.into()),
        ("curve_s".into(), r#"{"tone":{"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}}}"#.into()),
    ];
    let pts: Vec<String> = (0..32)
        .map(|i| {
            let x = i as f64 / 31.0;
            let y = x + 0.08 * (6.0 * x).sin() * (1.0 - x) * x * 4.0;
            format!("[{x},{}]", y.clamp(0.0, 1.0))
        })
        .collect();
    v.push(("curve_32pts".into(), format!(r#"{{"tone":{{"curve":{{"points":[{}]}}}}}}"#, pts.join(","))));
    for k in [0, 50, 100] {
        v.push((format!("lut_warm_{k}"), format!(r#"{{"lut":{{"id":"warm","intensity":{k}}}}}"#)));
    }
    v.push((
        "all_ops".into(),
        r#"{"base":{"exposure":0.7},"tone":{"curve":{"points":[[0,0],[0.3,0.2],[0.7,0.85],[1,1]]}},"lut":{"id":"twist","intensity":75}}"#.into(),
    ));
    v.into_iter()
        .map(|(n, j)| {
            let r = Recipe::from_json(&j).unwrap_or_else(|e| panic!("recipe {n}: {e}"));
            (n, r)
        })
        .collect()
}

/// LUT ứng với `lut.id` của các Recipe thử.
pub fn lut_for(recipe: &Recipe) -> Option<Lut3D> {
    recipe.lut.as_ref().map(|l| match l.id.as_str() {
        "warm" => warm_lut(33),
        "twist" => twist_lut(17),
        other => panic!("lut.id thử không biết: {other}"),
    })
}


/// Lưu ảnh sRGB mã hóa dạng 16-bit (làm tròn v*65535) để làm golden: "EDPG", rộng u32, cao u32, rồi u16 little-endian.
pub fn golden_bytes(img: &ImageBuf) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + img.data.len() * 2);
    out.extend_from_slice(b"EDPG");
    out.extend_from_slice(&img.width.to_le_bytes());
    out.extend_from_slice(&img.height.to_le_bytes());
    for v in &img.data {
        out.extend_from_slice(&((v.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes());
    }
    out
}

pub fn parse_golden(bytes: &[u8]) -> Result<ImageBuf, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"EDPG" {
        return Err("không phải tệp golden EDPG".into());
    }
    let w = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let h = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    let n = w as usize * h as usize * 3;
    if bytes.len() != 12 + n * 2 {
        return Err(format!("độ dài {} khác kỳ vọng {}", bytes.len(), 12 + n * 2));
    }
    let data = bytes[12..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as f32 / 65535.0).collect();
    ImageBuf::new(w, h, data)
}

/// Các ảnh thử dùng cho golden: (tên, ảnh). Kích thước nhỏ để golden gọn.
pub fn golden_images() -> Vec<(&'static str, ImageBuf)> {
    vec![
        ("gray_ramp", gray_ramp(128, 4)),
        ("chart24", chart24(6)),
        ("gradient", gradient(61, 47)),
        ("noise_unit", noise(53, 41, 0.0, 1.0, 11)),
        ("noise_hdr", noise(37, 29, -0.05, 3.0, 12)),
    ]
}

/// Số đo sai khác giữa hai ảnh sRGB mã hóa cùng kích thước.
#[derive(Clone, Debug, Default)]
pub struct Diff {
    pub max_de2000: f64,
    pub mean_de2000: f64,
    pub max_level8: u32,
    pub pixels: usize,
}

pub fn diff(a: &ImageBuf, b: &ImageBuf) -> Diff {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let n = a.width as usize * a.height as usize;
    let mut d = Diff { pixels: n, ..Default::default() };
    let mut sum = 0.0;
    for i in 0..n {
        let pa = [a.data[i * 3] as f64, a.data[i * 3 + 1] as f64, a.data[i * 3 + 2] as f64];
        let pb = [b.data[i * 3] as f64, b.data[i * 3 + 1] as f64, b.data[i * 3 + 2] as f64];
        let de = delta_e2000_srgb(pa, pb);
        sum += de;
        d.max_de2000 = d.max_de2000.max(de);
        for c in 0..3 {
            let (qa, qb) = ((pa[c] * 255.0).round() as i32, (pb[c] * 255.0).round() as i32);
            d.max_level8 = d.max_level8.max((qa - qb).unsigned_abs());
        }
    }
    d.mean_de2000 = sum / n as f64;
    d
}

/// Dung sai giữa các backend và so với tham chiếu CPU (color-pipeline.md mục 8): ΔE2000 tối đa < 1, lệch 8-bit tối đa 1.
pub fn within_tolerance(d: &Diff) -> bool {
    d.max_de2000 < 1.0 && d.max_level8 <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcg_is_deterministic_and_in_range() {
        let mut a = Lcg(5);
        let mut b = Lcg(5);
        for _ in 0..1000 {
            let (x, y) = (a.next_f32(), b.next_f32());
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn chart_and_recipes_build() {
        let c = chart24(4);
        assert_eq!((c.width, c.height), (24, 16));
        assert_eq!(c.pixel(0, 0), c.pixel(3, 3)); // cùng một ô
        let rs = recipes();
        assert!(rs.len() >= 12);
        assert!(rs.iter().any(|(n, _)| n == "curve_32pts"));
        for (_, r) in &rs {
            if r.lut.is_some() {
                assert!(lut_for(r).is_some());
            }
        }
    }

    #[test]
    fn diff_of_identical_images_is_zero() {
        let img = noise(8, 8, 0.0, 1.0, 3);
        let d = diff(&img, &img);
        assert_eq!(d.max_de2000, 0.0);
        assert_eq!(d.max_level8, 0);
        assert!(within_tolerance(&d));
    }

    #[test]
    fn golden_roundtrip_within_16bit_quantization() {
        let img = noise(9, 7, 0.0, 1.0, 5);
        let back = parse_golden(&golden_bytes(&img)).unwrap();
        assert_eq!((back.width, back.height), (9, 7));
        for (a, b) in img.data.iter().zip(back.data.iter()) {
            assert!((a - b).abs() <= 0.5 / 65535.0 + 1e-7);
        }
        assert!(parse_golden(b"XXXX").is_err());
        let mut bad = golden_bytes(&img);
        bad.pop();
        assert!(parse_golden(&bad).is_err());
    }

    #[test]
    fn diff_detects_difference() {
        let a = noise(8, 8, 0.2, 0.8, 3);
        let mut b = a.clone();
        b.data[0] += 0.1;
        let d = diff(&a, &b);
        assert!(d.max_level8 >= 25 && !within_tolerance(&d));
    }
}
```

- [ ] **Bước 2: Thay `crates/edp-engine/src/lib.rs` bằng bản cuối.**

```rust
//! edp-engine: toàn bộ biến đổi màu của EDP. Chạy native và wasm32.
pub mod gpu;
pub mod reference;
pub mod render;
pub mod shader;
pub mod testutil;

pub use render::{GpuImage, GpuOutput, Renderer};
```

- [ ] **Bước 3: Tạo `tests/gpu_parity.rs`** (viết test trước phần cài đặt GPU).

```rust
//! So kết quả GPU với bản tham chiếu CPU f64 trên từng backend native, và render theo tile với nguyên ảnh.
//! Không có adapter khớp thì test HỎNG (không bỏ qua im lặng): thiếu adapter là kết quả cần biết.
use edp_core::ImageBuf;
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference;
use edp_engine::testutil::*;
use edp_engine::Renderer;

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![
        ("nvidia_vulkan", AdapterSelector::nvidia_vulkan()),
        ("nvidia_dx12", AdapterSelector::nvidia_dx12()),
        ("warp", AdapterSelector::warp()),
    ]
}

fn images() -> Vec<(&'static str, ImageBuf)> {
    vec![
        ("gray_ramp", gray_ramp(128, 4)),
        ("chart24", chart24(6)),
        ("gradient", gradient(61, 47)),
        ("noise_unit", noise(53, 41, 0.0, 1.0, 11)),
        ("noise_hdr", noise(37, 29, -0.05, 3.0, 12)),
    ]
}

#[test]
fn gpu_matches_cpu_reference_on_every_backend() {
    // Tham chiếu CPU nhận ảnh vào đã qua f16, đúng với hợp đồng lưu f16 của engine (ADR-005).
    // `worst_f32_input` chỉ để ghi nhận: ảnh hưởng của việc lưu ảnh vào ở f16 so với giữ f32.
    let (mut worst, mut worst_level, mut worst_f32_input, mut worst_f32_input_level) = (0.0f64, 0u32, 0.0f64, 0u32);
    let mut worst_f32_case = String::new();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        println!("backend {bname}: {} ({})", r.gpu.summary.name, r.gpu.summary.backend);
        let (mut b_de, mut b_lv, mut b32_de, mut b32_lv) = (0.0f64, 0u32, 0.0f64, 0u32);
        for (rname, recipe) in recipes() {
            let lut = lut_for(&recipe);
            for (iname, img) in images() {
                let gpu = pollster::block_on(r.render(&recipe, lut.as_ref(), &img)).unwrap();
                let cpu = reference::render(&recipe, lut.as_ref(), &img.quantize_f16()).unwrap();
                let d = diff(&gpu, &cpu);
                worst = worst.max(d.max_de2000);
                worst_level = worst_level.max(d.max_level8);
                b_de = b_de.max(d.max_de2000);
                b_lv = b_lv.max(d.max_level8);
                assert!(
                    within_tolerance(&d),
                    "{bname} / {rname} / {iname}: max_de2000={:.5} max_level8={}",
                    d.max_de2000,
                    d.max_level8
                );
                let cpu32 = reference::render(&recipe, lut.as_ref(), &img).unwrap();
                let d32 = diff(&gpu, &cpu32);
                if d32.max_level8 > worst_f32_input_level {
                    worst_f32_case = format!("{bname} / {rname} / {iname}");
                }
                worst_f32_input = worst_f32_input.max(d32.max_de2000);
                worst_f32_input_level = worst_f32_input_level.max(d32.max_level8);
                b32_de = b32_de.max(d32.max_de2000);
                b32_lv = b32_lv.max(d32.max_level8);
            }
        }
        println!("backend {bname}: so với tham chiếu (ảnh vào qua f16) ΔE2000 tối đa {b_de:.6}, lệch 8-bit tối đa {b_lv}; so với tham chiếu ảnh vào f32 (chỉ ghi nhận) ΔE2000 tối đa {b32_de:.6}, lệch 8-bit tối đa {b32_lv}");
    }
    println!("GPU so với tham chiếu (ảnh vào qua f16): ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}");
    println!("GPU so với tham chiếu ảnh vào f32 (chỉ ghi nhận): ΔE2000 tối đa {worst_f32_input:.6}, lệch 8-bit tối đa {worst_f32_input_level}");
    println!("ca đầu tiên đạt lệch 8-bit lớn nhất so với tham chiếu ảnh vào f32: {worst_f32_case}");
}

#[test]
fn tiled_render_is_bit_identical_to_whole_render() {
    let img = noise(100, 60, 0.0, 1.5, 21);
    let recipes = recipes();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (rname, recipe) in &recipes {
            let lut = lut_for(recipe);
            let whole = pollster::block_on(r.render(recipe, lut.as_ref(), &img)).unwrap();
            // 16x16 và 37x23 không chia hết cả hai chiều của ảnh 100x60; 100x7 vừa khít chiều rộng, 7 không chia hết 60
            for (tw, th) in [(16u32, 16u32), (37, 23), (100, 7)] {
                let tiled = pollster::block_on(r.render_tiled(recipe, lut.as_ref(), &img, tw, th)).unwrap();
                assert_eq!(tiled.data, whole.data, "{bname} / {rname} / tile {tw}x{th} khác render nguyên ảnh");
            }
        }
    }
}

#[test]
fn rejects_bad_region_and_oversized_input() {
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let img = gradient(10, 10);
    let src = r.upload(&img).unwrap();
    let recipe = edp_core::Recipe::default();
    assert!(r.dispatch(&recipe, None, &src, 5, 5, 6, 1).is_err());
    assert!(r.dispatch(&recipe, None, &src, 0, 0, 0, 1).is_err());
    let too_wide = ImageBuf::zeros(r.gpu.device.limits().max_texture_dimension_2d + 1, 1);
    assert!(r.upload(&too_wide).is_err());
}
```

- [ ] **Bước 4: Chạy, kỳ vọng HỎNG** (chưa có `shader` và `render`):

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --test gpu_parity 2>&1 | tail -15
```

Kỳ vọng: lỗi biên dịch `file not found for module shader` / `render`.

- [ ] **Bước 5: Tạo `shader.rs`** (ghép WGSL; hằng số ma trận lấy từ `reference::color`).

```rust
//! Dựng mã WGSL cho một chuỗi phép. Mỗi phép là một đoạn trong một entry point duy nhất, giá trị giữ ở f32 trong
//! thanh ghi giữa các phép (không cắt giữa các giai đoạn, color-pipeline.md mục 1.3). Hằng số ma trận lấy từ
//! `reference::color` (cùng một nguồn số liệu) và in ra với độ chính xác f32.
use crate::reference::color::*;

/// Chữ ký các phép có mặt; dùng làm khóa cache pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OpSig {
    pub exposure: bool,
    pub curve: bool,
    pub lut: bool,
}

fn f(v: f64) -> String {
    format!("{:?}", v as f32)
}

fn rows(name: &str, m: &Mat3) -> String {
    let mut s = String::new();
    for (i, r) in m.iter().enumerate() {
        s.push_str(&format!("const {name}_R{i}: vec3<f32> = vec3<f32>({}, {}, {});\n", f(r[0]), f(r[1]), f(r[2])));
    }
    s
}

pub fn build(sig: OpSig) -> String {
    let m_2020_lms = rec2020_to_lms();
    let m_lms_2020 = mat_inv(&m_2020_lms);
    let m_2020_srgb = rec2020_to_srgb();
    let m_srgb_2020 = srgb_to_rec2020();
    let mut s = String::new();
    s.push_str(&rows("M_2020_LMS", &m_2020_lms));
    s.push_str(&rows("M_LMS_2020", &m_lms_2020));
    s.push_str(&rows("M_LAB_FROM_LMSP", &OKLAB_M2));
    s.push_str(&rows("M_LMSP_FROM_LAB", &mat_inv(&OKLAB_M2)));
    s.push_str(&rows("M_2020_SRGB", &m_2020_srgb));
    s.push_str(&rows("M_SRGB_2020", &m_srgb_2020));
    s.push_str(
        r#"
struct Params {
    region: vec4<u32>,   // x, y, w, h của vùng cần render trong ảnh nguồn
    exposure: f32,       // EV
    lut_intensity: f32,  // 0..1
    lut_size: u32,
    curve_n: u32,
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba16float, write>;
@group(0) @binding(2) var<uniform> P: Params;
@group(0) @binding(3) var<storage, read> curve_tab: array<f32>;
@group(0) @binding(4) var<storage, read> lut_tab: array<f32>;

fn mulm(r0: vec3<f32>, r1: vec3<f32>, r2: vec3<f32>, v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(r0, v), dot(r1, v), dot(r2, v));
}

fn srgb_encode(v: f32) -> f32 {
    let a = abs(v);
    let s = select(1.0, -1.0, v < 0.0);
    if (a > 0.0031308) {
        return s * (1.055 * pow(a, 1.0 / 2.4) - 0.055);
    }
    return 12.92 * v;
}

fn srgb_decode(v: f32) -> f32 {
    let a = abs(v);
    let s = select(1.0, -1.0, v < 0.0);
    if (a <= 0.04045) {
        return v / 12.92;
    }
    return s * pow((a + 0.055) / 1.055, 2.4);
}

fn cbrt_s(x: f32) -> f32 {
    let a = abs(x);
    if (a < 1.0e-30) {
        return 0.0;
    }
    return select(1.0, -1.0, x < 0.0) * pow(a, 1.0 / 3.0);
}

fn to_oklab(rgb: vec3<f32>) -> vec3<f32> {
    let lms = mulm(M_2020_LMS_R0, M_2020_LMS_R1, M_2020_LMS_R2, rgb);
    let lp = vec3<f32>(cbrt_s(lms.x), cbrt_s(lms.y), cbrt_s(lms.z));
    return mulm(M_LAB_FROM_LMSP_R0, M_LAB_FROM_LMSP_R1, M_LAB_FROM_LMSP_R2, lp);
}

fn from_oklab(lab: vec3<f32>) -> vec3<f32> {
    let lp = mulm(M_LMSP_FROM_LAB_R0, M_LMSP_FROM_LAB_R1, M_LMSP_FROM_LAB_R2, lab);
    let lms = lp * lp * lp;
    return mulm(M_LMS_2020_R0, M_LMS_2020_R1, M_LMS_2020_R2, lms);
}

fn curve_lookup(l: f32) -> f32 {
    let c = clamp(l, 0.0, 1.0);
    let n = P.curve_n;
    let t = c * f32(n - 1u);
    let i0 = min(u32(floor(t)), n - 2u);
    let fr = t - f32(i0);
    return curve_tab[i0] * (1.0 - fr) + curve_tab[i0 + 1u] * fr + (l - c);
}

fn lut_at(r: u32, g: u32, b: u32) -> vec3<f32> {
    let i = ((b * P.lut_size + g) * P.lut_size + r) * 3u;
    return vec3<f32>(lut_tab[i], lut_tab[i + 1u], lut_tab[i + 2u]);
}

fn lut_tetra(rgb: vec3<f32>) -> vec3<f32> {
    let n = P.lut_size;
    let s = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)) * f32(n - 1u);
    let i0 = min(vec3<u32>(floor(s)), vec3<u32>(n - 2u));
    let fv = s - vec3<f32>(i0);
    let r = i0.x;
    let g = i0.y;
    let b = i0.z;
    let c000 = lut_at(r, g, b);
    let c100 = lut_at(r + 1u, g, b);
    let c010 = lut_at(r, g + 1u, b);
    let c001 = lut_at(r, g, b + 1u);
    let c110 = lut_at(r + 1u, g + 1u, b);
    let c101 = lut_at(r + 1u, g, b + 1u);
    let c011 = lut_at(r, g + 1u, b + 1u);
    let c111 = lut_at(r + 1u, g + 1u, b + 1u);
    let fr = fv.x;
    let fg = fv.y;
    let fb = fv.z;
    var o: vec3<f32>;
    if (fr >= fg) {
        if (fg >= fb) {
            o = c000 + fr * (c100 - c000) + fg * (c110 - c100) + fb * (c111 - c110);
        } else if (fr >= fb) {
            o = c000 + fr * (c100 - c000) + fb * (c101 - c100) + fg * (c111 - c101);
        } else {
            o = c000 + fb * (c001 - c000) + fr * (c101 - c001) + fg * (c111 - c101);
        }
    } else if (fr >= fb) {
        o = c000 + fg * (c010 - c000) + fr * (c110 - c010) + fb * (c111 - c110);
    } else if (fg >= fb) {
        o = c000 + fg * (c010 - c000) + fb * (c011 - c010) + fr * (c111 - c011);
    } else {
        o = c000 + fb * (c001 - c000) + fg * (c011 - c001) + fr * (c111 - c011);
    }
    return o;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= P.region.z || gid.y >= P.region.w) {
        return;
    }
    let px = vec2<i32>(i32(P.region.x + gid.x), i32(P.region.y + gid.y));
    var rgb = textureLoad(src, px, 0).rgb;
"#,
    );
    if sig.exposure {
        s.push_str("    rgb = rgb * exp2(P.exposure);\n");
    }
    if sig.curve {
        s.push_str(
            "    {\n        var lab = to_oklab(rgb);\n        lab.x = curve_lookup(lab.x);\n        rgb = from_oklab(lab);\n    }\n",
        );
    }
    if sig.lut {
        s.push_str(
            r#"    {
        let sl = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
        let enc = vec3<f32>(srgb_encode(clamp(sl.x, 0.0, 1.0)), srgb_encode(clamp(sl.y, 0.0, 1.0)), srgb_encode(clamp(sl.z, 0.0, 1.0)));
        let l = lut_tetra(enc);
        let k = P.lut_intensity;
        let mixed = enc * (1.0 - k) + l * k;
        let lin = vec3<f32>(srgb_decode(mixed.x), srgb_decode(mixed.y), srgb_decode(mixed.z));
        rgb = mulm(M_SRGB_2020_R0, M_SRGB_2020_R1, M_SRGB_2020_R2, lin);
    }
"#,
        );
    }
    s.push_str(
        r#"    let so = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    let oc = clamp(vec3<f32>(srgb_encode(so.x), srgb_encode(so.y), srgb_encode(so.z)), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(oc, 1.0));
}
"#,
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_only_requested_ops() {
        let none = build(OpSig { exposure: false, curve: false, lut: false });
        assert!(!none.contains("exp2(P.exposure)") && !none.contains("curve_lookup(lab.x)") && !none.contains("lut_tetra(enc)"));
        let all = build(OpSig { exposure: true, curve: true, lut: true });
        let (e, c, l) = (all.find("exp2(P.exposure)").unwrap(), all.find("curve_lookup(lab.x)").unwrap(), all.find("lut_tetra(enc)").unwrap());
        // thứ tự: phơi sáng, đường cong, LUT (recipe-theme.md mục 2)
        assert!(e < c && c < l);
    }

    #[test]
    fn matrices_are_printed_as_f32_literals() {
        let s = build(OpSig { exposure: false, curve: false, lut: false });
        assert!(s.contains("const M_2020_SRGB_R0: vec3<f32> = vec3<f32>("));
        assert!(!s.contains("NaN") && !s.contains("inf"));
    }
}
```

- [ ] **Bước 6: Tạo `render.rs`.**

```rust
//! Render bằng wgpu: một compute pass hợp nhất cho mỗi vùng (tile). Ảnh vào/ra là texture `rgba16float`
//! (ADR-005: lưu f16, tính f32 trong shader). Không dùng `shader-f16`.
use crate::gpu::{AdapterSelector, Gpu};
use crate::reference::{self, lut::Lut3D};
use crate::shader::{self, OpSig};
use edp_core::{ImageBuf, Recipe};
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
    pipelines: HashMap<OpSig, Pipeline>,
}

fn align_up(v: u32, a: u32) -> u32 {
    v.div_ceil(a) * a
}

impl Renderer {
    pub async fn new(selector: &AdapterSelector) -> Result<Renderer, String> {
        Ok(Renderer { gpu: Gpu::request(selector).await?, pipelines: HashMap::new() })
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

    fn pipeline(&mut self, sig: OpSig) -> &Pipeline {
        if !self.pipelines.contains_key(&sig) {
            let device = &self.gpu.device;
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("edp-shader"),
                source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader::build(sig))),
            });
            let storage = |binding: u32| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            };
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("edp-bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::StorageTexture {
                            access: wgpu::StorageTextureAccess::WriteOnly,
                            format: wgpu::TextureFormat::Rgba16Float,
                            view_dimension: wgpu::TextureViewDimension::D2,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    storage(3),
                    storage(4),
                ],
            });
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("edp-pl"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("edp-pipeline"),
                layout: Some(&pl),
                module: &module,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });
            self.pipelines.insert(sig, Pipeline { pipeline, layout });
        }
        &self.pipelines[&sig]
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
        if w == 0 || h == 0 || x + w > src.width || y + h > src.height {
            return Err(format!("vùng ({x},{y},{w},{h}) không hợp lệ với ảnh {}x{}", src.width, src.height));
        }
        let prep = reference::prepare(recipe, lut)?;
        let sig = OpSig { exposure: prep.exposure_ev != 0.0, curve: prep.curve_table.is_some(), lut: prep.lut.is_some() };
        let curve_f32: Vec<f32> = prep.curve_table.as_ref().map(|t| t.iter().map(|v| *v as f32).collect()).unwrap_or_default();
        let (lut_f32, lut_size, lut_k): (Vec<f32>, u32, f32) = match prep.lut {
            Some((l, k)) => (l.data.iter().map(|v| *v as f32).collect(), l.size as u32, k as f32),
            None => (Vec::new(), 0, 0.0),
        };
        let params = Params {
            region: [x, y, w, h],
            exposure: prep.exposure_ev as f32,
            lut_intensity: lut_k,
            lut_size,
            curve_n: curve_f32.len() as u32,
        };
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
        let src_view = src.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let out_view = out_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let device = self.gpu.device.clone();
        let queue = self.gpu.queue.clone();
        let p = self.pipeline(sig);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("edp-bg"),
            layout: &p.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&src_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&out_view) },
                wgpu::BindGroupEntry { binding: 2, resource: param_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: curve_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: lut_buf.as_entire_binding() },
            ],
        });
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-enc") });
        {
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-pass"), timestamp_writes: None });
            pass.set_pipeline(&p.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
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
        let out = self.dispatch(recipe, lut, src, x, y, w, h)?;
        self.readback(&out).await
    }

    /// Render cả ảnh một lần.
    pub async fn render(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
        let src = self.upload(image)?;
        self.render_region(recipe, lut, &src, 0, 0, image.width, image.height).await
    }

    /// Render theo tile `tile_w` x `tile_h` rồi ghép lại (tile cuối có thể nhỏ hơn).
    pub async fn render_tiled(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, tile_w: u32, tile_h: u32) -> Result<ImageBuf, String> {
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
                let tile = self.render_region(recipe, lut, &src, x, y, w, h).await?;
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
```

- [ ] **Bước 7: Chạy test lib và test GPU, kỳ vọng ĐẠT.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --lib 2>&1 | tail -8 && cargo test -p edp-engine --test gpu_parity -- --nocapture --test-threads=1 2>&1 | tail -20
```

Kỳ vọng:
- test lib: `running 37 tests` ... `37 passed`;
- `gpu_parity`: `running 3 tests` ... `3 passed`; in `backend nvidia_vulkan: NVIDIA GeForce RTX 3050 Laptop GPU (Vulkan)`, `backend nvidia_dx12: ...`, `backend warp: Microsoft Basic Render Driver (Dx12)`;
- dòng `GPU so với tham chiếu (ảnh vào qua f16): ΔE2000 tối đa <số nhỏ hơn 1>, lệch 8-bit tối đa <không quá 1>` (khi kiểm chứng: 0.0999 và 1);
- mỗi backend in một dòng `backend <tên>: so với tham chiếu (ảnh vào qua f16) ΔE2000 tối đa <số>, lệch 8-bit tối đa <số>; so với tham chiếu ảnh vào f32 (chỉ ghi nhận) ...` (khi kiểm chứng cả 3 backend cùng cho 0.099952 và 1 bậc; 0.703840 và 8 bậc) và dòng `ca đầu tiên đạt lệch 8-bit lớn nhất so với tham chiếu ảnh vào f32: <backend / recipe / ảnh>` (khi kiểm chứng: `nvidia_vulkan / exp_plus5 / noise_hdr`); ghi cả hai vào báo cáo;
- dòng `GPU so với tham chiếu ảnh vào f32 (chỉ ghi nhận): ...` **không có kỳ vọng đạt** (khi kiểm chứng: ΔE2000 0.70 và 8 bậc trên nhiễu HDR cực đoan). **Ghi lại hai số này vào báo cáo**: đây là phát hiện về ảnh hưởng của việc lưu ảnh vào ở f16 (ADR-005) cho Task 8.
- `tiled_render_is_bit_identical_to_whole_render` đạt trên cả 3 backend.

Nếu test `gpu_matches_cpu_reference_on_every_backend` hỏng vì vượt dung sai: **BLOCKED**, báo tổ hợp (backend / recipe / ảnh) và số đo; không nới dung sai.

- [ ] **Bước 8: Báo cáo Task 5** (trạng thái, đầu ra Bước 4 và Bước 7, hai số "chỉ ghi nhận").

---
### Task 6: Bộ golden và so sánh giữa các backend

**Spec:** mục 5, 8 (tiêu chí 3, 4). **Phụ thuộc:** Task 5.

**Files:**
- Tạo: `crates/edp-engine/examples/make_golden.rs`, `crates/edp-engine/tests/golden.rs`, `crates/edp-engine/tests/golden/*.edpg` (60 tệp) và `manifest.json` (do `make_golden` sinh, không gõ tay)

**Interfaces:**
- Consumes: `Renderer`, `testutil::{recipes, lut_for, golden_images, golden_bytes, parse_golden, diff, within_tolerance}`.
- Golden được sinh từ NVIDIA Vulkan (adapter chuẩn so sánh, ADR-009). Đổi cố ý ngữ nghĩa shader thì chạy lại `make_golden` và ghi lý do (`test-plan.md` mục 3 bước 4).

- [ ] **Bước 1: Tạo `tests/golden.rs`** (viết test trước).

```rust
//! So kết quả render của từng backend native với golden đã lưu (sinh từ NVIDIA Vulkan), và các backend với nhau.
use edp_engine::gpu::AdapterSelector;
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::path::PathBuf;

fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden")
}

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![
        ("nvidia_vulkan", AdapterSelector::nvidia_vulkan()),
        ("nvidia_dx12", AdapterSelector::nvidia_dx12()),
        ("warp", AdapterSelector::warp()),
    ]
}

#[test]
fn every_backend_matches_stored_golden() {
    let mut worst = 0.0f64;
    let mut worst_level = 0u32;
    let mut count = 0;
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (rname, recipe) in recipes() {
            let lut = lut_for(&recipe);
            for (iname, img) in golden_images() {
                let path = golden_dir().join(format!("{rname}__{iname}.edpg"));
                let golden = parse_golden(&std::fs::read(&path).unwrap_or_else(|e| panic!("thiếu golden {}: {e}", path.display()))).unwrap();
                let out = pollster::block_on(r.render(&recipe, lut.as_ref(), &img)).unwrap();
                let d = diff(&out, &golden);
                worst = worst.max(d.max_de2000);
                worst_level = worst_level.max(d.max_level8);
                count += 1;
                assert!(within_tolerance(&d), "{bname} / {rname} / {iname}: ΔE2000 max {:.5}, lệch 8-bit {}", d.max_de2000, d.max_level8);
            }
        }
    }
    println!("{count} so sánh golden, ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}");
}

#[test]
fn backends_agree_with_the_reference_backend_within_tolerance() {
    let mut reference = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let mut worst = 0.0f64;
    let mut worst_level = 0;
    for (bname, sel) in backends().into_iter().skip(1) {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (rname, recipe) in recipes() {
            let lut = lut_for(&recipe);
            for (iname, img) in golden_images() {
                let a = pollster::block_on(reference.render(&recipe, lut.as_ref(), &img)).unwrap();
                let b = pollster::block_on(r.render(&recipe, lut.as_ref(), &img)).unwrap();
                let d = diff(&a, &b);
                worst = worst.max(d.max_de2000);
                worst_level = worst_level.max(d.max_level8);
                assert!(within_tolerance(&d), "{bname} vs nvidia_vulkan / {rname} / {iname}: ΔE2000 max {:.5}, lệch 8-bit {}", d.max_de2000, d.max_level8);
            }
        }
    }
    println!("lệch giữa backend và NVIDIA Vulkan: ΔE2000 tối đa {worst:.6}, 8-bit tối đa {worst_level}");
}
```

- [ ] **Bước 2: Chạy, kỳ vọng HỎNG** (chưa có golden):

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --test golden 2>&1 | tail -12
```

Kỳ vọng: test `every_backend_matches_stored_golden` panic `thiếu golden ...`.

- [ ] **Bước 3: Tạo `examples/make_golden.rs`.**

```rust
//! Sinh lại golden từ GPU chuẩn (NVIDIA Vulkan). Chạy: cargo run -p edp-engine --example make_golden
//! Đổi cố ý ngữ nghĩa shader thì chạy lại và ghi lý do trong docs/gd1/ (test-plan.md mục 3, bước 4).
use edp_engine::gpu::AdapterSelector;
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden");
    std::fs::create_dir_all(&dir).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let adapter = format!("{} ({})", r.gpu.summary.name, r.gpu.summary.backend);
    let mut files = Vec::new();
    for (rname, recipe) in recipes() {
        let lut = lut_for(&recipe);
        for (iname, img) in golden_images() {
            let out = pollster::block_on(r.render(&recipe, lut.as_ref(), &img)).unwrap();
            let name = format!("{rname}__{iname}.edpg");
            std::fs::write(dir.join(&name), golden_bytes(&out)).unwrap();
            files.push(name);
        }
    }
    let manifest = format!(
        "{{\n  \"engine_version\": \"{}\",\n  \"adapter\": \"{}\",\n  \"format\": \"EDPG: 'EDPG', width u32 LE, height u32 LE, then u16 LE sRGB-encoded RGB (round(v*65535))\",\n  \"files\": {}\n}}\n",
        env!("CARGO_PKG_VERSION"),
        adapter,
        format!("[{}]", files.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", "))
    );
    std::fs::write(dir.join("manifest.json"), manifest).unwrap();
    println!("đã ghi {} golden vào {} từ {adapter}", files.len(), dir.display());
}
```

- [ ] **Bước 4: Sinh golden.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo run -p edp-engine --example make_golden 2>&1 | tail -5 && ls crates/edp-engine/tests/golden | wc -l && du -sk crates/edp-engine/tests/golden
```

Kỳ vọng: `đã ghi 60 golden ... từ NVIDIA GeForce RTX 3050 Laptop GPU (Vulkan)`; thư mục có 61 tệp (60 `.edpg` và `manifest.json`), khoảng 530 KB.

- [ ] **Bước 5: Chạy test golden, kỳ vọng ĐẠT.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test -p edp-engine --test golden -- --nocapture --test-threads=1 2>&1 | tail -10
```

Kỳ vọng: `running 2 tests` ... `2 passed`; in `180 so sánh golden, ΔE2000 tối đa <nhỏ hơn 1>, lệch 8-bit tối đa <không quá 1>` (khi kiểm chứng: 0.091163 và 1) và `lệch giữa backend và NVIDIA Vulkan: ΔE2000 tối đa <nhỏ hơn 1>, 8-bit tối đa <không quá 1>` (khi kiểm chứng: 0.0913 và 1).

- [ ] **Bước 6: Báo cáo Task 6** (trạng thái, đầu ra Bước 2, 4, 5).

---
### Task 7: `edp-wasm` và chạy trên Chrome, Edge (WebGPU)

**Spec:** mục 6, 8 (tiêu chí 1, 3). **Phụ thuộc:** Task 6.

**Files:**
- Tạo: `crates/edp-wasm/Cargo.toml`, `crates/edp-wasm/src/lib.rs`, `crates/edp-engine/examples/export_web_inputs.rs`, `crates/edp-engine/examples/compare_browser.rs`, `tools/browser-test/index.html`, `tools/browser-test/run_browsers.py`
- Sửa: `Cargo.toml` (thêm thành viên `crates/edp-wasm`)

**Interfaces:**
- Produces (wasm): `adapter_info() -> Promise<string>`, `render_rgb(width, height, Float32Array, recipe_json, cube_text) -> Promise<Float32Array>`.
- Tệp trung gian nằm trong `target/web-test/` (thư mục `target/` do cargo quản lý, không đưa vào tài liệu).

- [ ] **Bước 1: Sửa `Cargo.toml` gốc:** đổi dòng `members` thành:

```toml
members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm"]
```

- [ ] **Bước 2: Tạo `crates/edp-wasm/Cargo.toml` và `crates/edp-wasm/src/lib.rs`.**

```toml
[package]
name = "edp-wasm"
edition.workspace = true
version.workspace = true
license.workspace = true
publish.workspace = true

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
edp-core = { path = "../edp-core" }
edp-engine = { path = "../edp-engine" }

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen = "=0.2.130"
wasm-bindgen-futures = "=0.4.80"
```

```rust
//! edp-wasm: binding wasm-bindgen của edp-engine cho trình duyệt (WebGPU).
//! Chỉ có nội dung trên target wasm32; trên native crate này rỗng để workspace vẫn build được.
#![cfg(target_arch = "wasm32")]

use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::{list_adapters, AdapterSelector};
use edp_engine::reference::lut::Lut3D;
use edp_engine::Renderer;
use wasm_bindgen::prelude::*;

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
/// Trả về RGB float32 xen kẽ (sRGB mã hóa, 0..1).
#[wasm_bindgen]
pub async fn render_rgb(width: u32, height: u32, rgb: Vec<f32>, recipe_json: String, cube_text: String) -> Result<Vec<f32>, JsValue> {
    let err = |e: String| JsValue::from_str(&e);
    let recipe = Recipe::from_json(&recipe_json).map_err(err)?;
    let image = ImageBuf::new(width, height, rgb).map_err(err)?;
    let lut = if cube_text.trim().is_empty() { None } else { Some(Lut3D::parse_cube(&cube_text).map_err(err)?) };
    let mut r = Renderer::new(&AdapterSelector::browser()).await.map_err(err)?;
    let out = r.render(&recipe, lut.as_ref(), &image).await.map_err(err)?;
    Ok(out.data)
}
```

- [ ] **Bước 3: Build sang `wasm32`.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo build -p edp-wasm --target wasm32-unknown-unknown --release 2>&1 | tail -8 && ls -l target/wasm32-unknown-unknown/release/edp_wasm.wasm
```

Kỳ vọng: `Finished release`, tệp `edp_wasm.wasm` khoảng 1,6 MB (khi kiểm chứng: 1673135 byte). Lỗi biên dịch: BLOCKED kèm đầu ra.

- [ ] **Bước 4: Kiểm tra cũng build native** (crate wasm rỗng trên native):

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo build --workspace 2>&1 | tail -3
```

- [ ] **Bước 5: Tạo ví dụ xuất đầu vào và ví dụ so sánh.**

```rust
//! Xuất đầu vào thử cho trình duyệt: ảnh (.f32 little-endian), LUT (.cube) và manifest.json.
//! Dùng: cargo run -p edp-engine --example export_web_inputs -- <thư mục đích>
use edp_engine::testutil::*;
use serde_json::json;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("cần đường dẫn thư mục đích"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut written = std::collections::BTreeSet::new();
    let mut cases = Vec::new();
    for (rname, recipe) in recipes() {
        let cube_name = recipe.lut.as_ref().map(|l| format!("{}.cube", l.id));
        if let (Some(name), Some(lut)) = (&cube_name, lut_for(&recipe)) {
            if written.insert(name.clone()) {
                std::fs::write(dir.join(name), lut.to_cube_text(name)).unwrap();
            }
        }
        for (iname, img) in golden_images() {
            let fname = format!("{iname}.f32");
            if written.insert(fname.clone()) {
                let bytes: Vec<u8> = img.data.iter().flat_map(|v| v.to_le_bytes()).collect();
                std::fs::write(dir.join(&fname), bytes).unwrap();
            }
            cases.push(json!({
                "key": format!("{rname}__{iname}"),
                "width": img.width,
                "height": img.height,
                "input": fname,
                "recipe": serde_json::to_string(&recipe).unwrap(),
                "cube": cube_name.clone().unwrap_or_default(),
            }));
        }
    }
    std::fs::write(dir.join("manifest.json"), serde_json::to_string_pretty(&json!({ "cases": cases })).unwrap()).unwrap();
    println!("đã ghi {} ca thử vào {}", cases.len(), dir.display());
}
```

```rust
//! So kết quả render của trình duyệt (tệp .f32 sRGB mã hóa) với golden đã lưu VÀ trực tiếp với bản tham chiếu CPU f64
//! (ảnh vào qua f16, đúng hợp đồng lưu f16 của engine), theo spec GĐ1a mục 8 tiêu chí 3.
//! Dùng: cargo run -p edp-engine --example compare_browser -- <thư mục kết quả trình duyệt>
//! Thoát mã 0 nếu mọi ca nằm trong dung sai (ΔE2000 tối đa < 1, lệch 8-bit tối đa 1), mã 1 nếu không.
use edp_core::ImageBuf;
use edp_engine::testutil::*;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("cần thư mục kết quả trình duyệt"));
    let golden_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden");
    let (mut count, mut bad, mut worst, mut worst_level) = (0, 0, 0.0f64, 0u32);
    let (mut worst_cpu, mut worst_cpu_level) = (0.0f64, 0u32);
    for (rname, recipe) in recipes() {
        let lut = lut_for(&recipe);
        for (iname, img) in golden_images() {
            let key = format!("{rname}__{iname}");
            let golden = parse_golden(&std::fs::read(golden_dir.join(format!("{key}.edpg"))).expect("thiếu golden")).unwrap();
            let path = dir.join(format!("{key}.f32"));
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(e) => {
                    println!("THIẾU {key}: {e}");
                    bad += 1;
                    continue;
                }
            };
            let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            let out = match ImageBuf::new(img.width, img.height, data) {
                Ok(o) => o,
                Err(e) => {
                    println!("SAI KÍCH THƯỚC {key}: {e}");
                    bad += 1;
                    continue;
                }
            };
            let d = diff(&out, &golden);
            let cpu = edp_engine::reference::render(&recipe, lut.as_ref(), &img.quantize_f16()).unwrap();
            let dc = diff(&out, &cpu);
            worst_cpu = worst_cpu.max(dc.max_de2000);
            worst_cpu_level = worst_cpu_level.max(dc.max_level8);
            if !within_tolerance(&dc) {
                bad += 1;
                println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
            }
            count += 1;
            worst = worst.max(d.max_de2000);
            worst_level = worst_level.max(d.max_level8);
            if !within_tolerance(&d) {
                bad += 1;
                println!("NGOÀI DUNG SAI {key}: ΔE2000 max {:.5}, lệch 8-bit {}", d.max_de2000, d.max_level8);
            }
        }
    }
    println!("{count} ca so sánh, {bad} lỗi; so với golden: ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}; so với tham chiếu CPU f64: ΔE2000 tối đa {worst_cpu:.6}, lệch 8-bit tối đa {worst_cpu_level}");
    std::process::exit(if bad == 0 && count > 0 { 0 } else { 1 });
}
```

- [ ] **Bước 6: Tạo trang thử và bộ chạy Playwright.**

```html
<!doctype html>
<html lang="vi">
<head><meta charset="utf-8"><title>EDP GĐ1a browser test</title></head>
<body>
<pre id="log">đang chạy...</pre>
<script type="module">
  window.__done = false;
  window.__error = null;
  window.__adapter = null;
  const log = (m) => { document.getElementById('log').textContent += '\n' + m; };
  (async () => {
    try {
      const params = new URLSearchParams(location.search);
      const browser = params.get('name');
      if (!/^[a-z0-9_]+$/.test(browser || '')) throw new Error('thiếu hoặc sai tham số name');
      const { default: init, adapter_info, render_rgb } = await import('./pkg/edp_wasm.js');
      await init();
      window.__adapter = await adapter_info();
      // Trình duyệt không đưa tên adapter qua wgpu; đọc thẳng từ WebGPU để biết GPU nào được dùng.
      const a = await navigator.gpu.requestAdapter();
      const i = a && a.info ? a.info : {};
      window.__adapter_js = JSON.stringify({ vendor: i.vendor, architecture: i.architecture, device: i.device, description: i.description });
      const manifest = await (await fetch('inputs/manifest.json')).json();
      const inputs = new Map();
      const cubes = new Map();
      let n = 0;
      for (const c of manifest.cases) {
        if (!inputs.has(c.input)) {
          inputs.set(c.input, new Float32Array(await (await fetch('inputs/' + c.input)).arrayBuffer()));
        }
        let cube = '';
        if (c.cube) {
          if (!cubes.has(c.cube)) cubes.set(c.cube, await (await fetch('inputs/' + c.cube)).text());
          cube = cubes.get(c.cube);
        }
        const out = await render_rgb(c.width, c.height, inputs.get(c.input), c.recipe, cube);
        const resp = await fetch('/result?name=' + browser + '&key=' + encodeURIComponent(c.key), { method: 'POST', body: new Uint8Array(out.buffer, out.byteOffset, out.byteLength) });
        if (!resp.ok) throw new Error('POST thất bại cho ' + c.key + ': ' + resp.status);
        n++;
      }
      log('xong ' + n + ' ca');
      window.__done = true;
    } catch (e) {
      window.__error = String(e && e.stack ? e.stack : e);
      log('LỖI: ' + window.__error);
    }
  })();
</script>
</body>
</html>
```

```python
"""Chạy trang thử WebGPU trên Chrome và Edge bằng Playwright, lưu kết quả để so với golden.

Dùng (từ thư mục gốc workspace, bằng venv của spikes):
    spikes\\.venv\\Scripts\\python.exe tools\\browser-test\\run_browsers.py <thư mục web> [chrome msedge]
<thư mục web> phải có index.html, pkg/ (đầu ra wasm-bindgen --target web) và inputs/ (export_web_inputs).
Kết quả mỗi trình duyệt nằm ở <thư mục web>/out/<tên>/<key>.f32 và <thư mục web>/out/<tên>.json (thông tin).
"""
import http.server
import json
import re
import sys
import threading
from pathlib import Path

from playwright.sync_api import sync_playwright

PORT = 8766
NAME_RE = re.compile(r"^[a-z0-9_]+$")
KEY_RE = re.compile(r"^[A-Za-z0-9_]+$")
CHANNELS = {"chrome": "chrome", "msedge": "msedge"}
MAX_BODY = 64 * 1024 * 1024


def make_handler(web: Path):
    web = web.resolve()
    ctypes = {".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json"}

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            rel = self.path.split("?")[0].lstrip("/") or "index.html"
            f = (web / rel).resolve()
            if web not in f.parents and f != web or not f.is_file():
                self.send_response(404)
                self.end_headers()
                return
            body = f.read_bytes()
            self.send_response(200)
            self.send_header("Content-Type", ctypes.get(f.suffix, "application/octet-stream"))
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            m = re.match(r"^/result\?name=([a-z0-9_]+)&key=([A-Za-z0-9_%]+)$", self.path)
            if not m:
                self.send_response(404)
                self.end_headers()
                return
            name, key = m.group(1), m.group(2)
            if not NAME_RE.match(name) or not KEY_RE.match(key):
                self.send_response(400)
                self.end_headers()
                return
            n = int(self.headers.get("Content-Length", "0"))
            if n <= 0 or n > MAX_BODY:
                self.send_response(413)
                self.end_headers()
                return
            body = self.rfile.read(n)
            out = web / "out" / name
            out.mkdir(parents=True, exist_ok=True)
            (out / f"{key}.f32").write_bytes(body)
            self.send_response(204)
            self.end_headers()

        def log_message(self, *a):
            pass

    return Handler


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    web = Path(sys.argv[1])
    names = sys.argv[2:] or list(CHANNELS)
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), make_handler(web))
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    ok = True
    with sync_playwright() as p:
        for name in names:
            info = {"browser": name}
            try:
                b = p.chromium.launch(channel=CHANNELS[name], headless=True)
                page = b.new_page()
                page.goto(f"http://127.0.0.1:{PORT}/?name={name}")
                page.wait_for_function("window.__done === true || window.__error !== null", timeout=300000)
                info["version"] = b.version
                info["adapter"] = page.evaluate("window.__adapter")
                info["adapter_webgpu_info"] = page.evaluate("window.__adapter_js")
                info["error"] = page.evaluate("window.__error")
                b.close()
            except Exception as e:  # noqa: BLE001
                info["error"] = repr(e)[:500]
            ok = ok and not info.get("error")
            (web / "out").mkdir(parents=True, exist_ok=True)
            (web / "out" / f"{name}.json").write_text(json.dumps(info, ensure_ascii=False, indent=2), encoding="utf-8")
            print(json.dumps(info, ensure_ascii=False))
    srv.shutdown()
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
```

- [ ] **Bước 7: Lắp thư mục web và chạy trình duyệt.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && rm -rf target/web-test && mkdir -p target/web-test && cp tools/browser-test/index.html target/web-test/ && wasm-bindgen --target web --out-dir target/web-test/pkg --out-name edp_wasm target/wasm32-unknown-unknown/release/edp_wasm.wasm && cargo run -q -p edp-engine --example export_web_inputs -- target/web-test/inputs && ls target/web-test/pkg
```

Kỳ vọng: thư mục `pkg` có `edp_wasm.js`, `edp_wasm_bg.wasm`, `edp_wasm.d.ts`, `edp_wasm_bg.wasm.d.ts`; `đã ghi 60 ca thử vào target/web-test/inputs`.

```bash
cd /e/Project/EDP && spikes/.venv/Scripts/python.exe tools/browser-test/run_browsers.py target/web-test
```

Kỳ vọng: hai dòng JSON (chrome 156, msedge 157), `"error": null`, `adapter_webgpu_info` có `"vendor":"nvidia","architecture":"ampere"`; thư mục `target/web-test/out/chrome` và `out/msedge` mỗi nơi 60 tệp `.f32`. Nếu một trình duyệt lỗi hoặc không dùng GPU NVIDIA: ghi nguyên văn, trạng thái `BLOCKED`, không đổi cờ trình duyệt.

- [ ] **Bước 8: So với golden.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && for b in chrome msedge; do echo "== $b"; cargo run -q -p edp-engine --example compare_browser -- target/web-test/out/$b; echo "exit: $?"; done
```

Kỳ vọng: mỗi trình duyệt in `60 ca so sánh, 0 lỗi; so với golden: ΔE2000 tối đa <nhỏ hơn 1>, lệch 8-bit tối đa <không quá 1>; so với tham chiếu CPU f64: ΔE2000 tối đa <nhỏ hơn 1>, lệch 8-bit tối đa <không quá 1>` và `exit: 0` (khi kiểm chứng: so với golden 0.091163 và 1; so với tham chiếu CPU f64 0.099952 và 1, cho cả hai trình duyệt). Phép so trực tiếp với tham chiếu CPU f64 là điều spec mục 8 tiêu chí 3 yêu cầu cho cả 5 backend.

- [ ] **Bước 9: Báo cáo Task 7** (trạng thái, kích thước wasm, đầu ra Bước 3, 7, 8, nội dung `out/chrome.json` và `out/msedge.json`).

---
### Task 8: Số đo nền, kết quả và cập nhật tài liệu

**Spec:** mục 7, 8 (tiêu chí 5). **Phụ thuộc:** Task 7.

**Files:**
- Tạo: `crates/edp-engine/examples/bench.rs`, `docs/gd1/GD1a-results.md`, `docs/gd1/GD1a.json`
- Sửa: `docs/architecture/architecture.md` (ghi chú kiểm chứng ở ADR-003, ADR-005), `docs/spikes/GD0-summary.md` (mục "Chưa kiểm chứng ở GĐ0"), `CLAUDE.md` (trạng thái)

- [ ] **Bước 1: Tạo `examples/bench.rs`.**

```rust
//! Số đo nền (chỉ ghi nhận, không phải chỉ tiêu; Q-009 và DEC-018 vẫn hoãn).
//! Dùng: cargo run --release -p edp-engine --example bench -- [số lần đo, mặc định 5]
//! Tách ba phần: tải lên (CPU -> GPU), tính (compute pass), đọc về (GPU -> CPU), bằng trung vị của N lần.
use edp_engine::gpu::AdapterSelector;
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::time::Instant;

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn main() {
    let runs: usize = std::env::args().nth(1).map(|s| s.parse().expect("số lần đo")).unwrap_or(5);
    let sizes = [("24MP (6000x4000)", 6000u32, 4000u32), ("2MP proxy (1600x1250)", 1600, 1250)];
    let recipe_names = ["neutral", "all_ops"];
    let all = recipes();
    println!("{{\"runs\": {runs}, \"results\": [");
    let mut first = true;
    for (bname, sel) in [("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12())] {
        let mut r = pollster::block_on(Renderer::new(&sel)).expect(bname);
        for (label, w, h) in sizes {
            let img = noise(w, h, 0.0, 1.0, 99);
            for rn in recipe_names {
                let recipe = all.iter().find(|(n, _)| n == rn).unwrap().1.clone();
                let lut = lut_for(&recipe);
                // khởi động: biên dịch pipeline, cấp phát
                let src = r.upload(&img).unwrap();
                r.flush();
                let _ = pollster::block_on(r.render_region(&recipe, lut.as_ref(), &src, 0, 0, w, h)).unwrap();
                let (mut up, mut comp, mut rb) = (Vec::new(), Vec::new(), Vec::new());
                for _ in 0..runs {
                    let t = Instant::now();
                    let src = r.upload(&img).unwrap();
                    r.flush();
                    up.push(t.elapsed().as_secs_f64() * 1e3);
                    let t = Instant::now();
                    let out = r.dispatch(&recipe, lut.as_ref(), &src, 0, 0, w, h).unwrap();
                    r.wait_idle();
                    comp.push(t.elapsed().as_secs_f64() * 1e3);
                    let t = Instant::now();
                    let _img = pollster::block_on(r.readback(&out)).unwrap();
                    rb.push(t.elapsed().as_secs_f64() * 1e3);
                }
                let (u, c, d) = (median(&mut up), median(&mut comp), median(&mut rb));
                println!(
                    "{}  {{\"backend\": \"{bname}\", \"adapter\": \"{}\", \"image\": \"{label}\", \"recipe\": \"{rn}\", \"upload_ms\": {u:.2}, \"compute_ms\": {c:.2}, \"readback_ms\": {d:.2}, \"total_ms\": {:.2}}}",
                    if first { " " } else { "," },
                    r.gpu.summary.name,
                    u + c + d
                );
                first = false;
            }
        }
    }
    println!("]}}");
}
```

- [ ] **Bước 2: Chạy đo (bản release).**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo run --release -q -p edp-engine --example bench -- 5 2>&1 | tail -15
```

Kỳ vọng: 8 dòng kết quả (2 backend NVIDIA × 2 cỡ ảnh × 2 Recipe) với `upload_ms`, `compute_ms`, `readback_ms`, `total_ms`. Khi kiểm chứng (ảnh 6000×4000 là 24,0 MP; nhãn plan ban đầu ghi nhầm 26 MP): tính 11 đến 17 ms trên Vulkan, D3D12 dao động giữa các lần chạy (một lần 82 đến 95 ms ở ca neutral, lần khác khoảng 14 ms), tải lên khoảng 280 đến 330 ms, đọc về khoảng 290 đến 355 ms; proxy 2 MP tổng khoảng 42 đến 56 ms. Số của bạn có thể khác; ghi số của bạn. `upload_ms` gồm cả chuyển f32 sang f16 trên CPU và `readback_ms` gồm cả chuyển f16 sang f32 trên CPU (đây là chỗ đo, không phải lỗi).

- [ ] **Bước 3: Chạy lại toàn bộ test để lấy bằng chứng cuối.**

```bash
source /e/tools/edp-env.sh && cd /e/Project/EDP && cargo test --workspace -- --test-threads=1 2>&1 | grep -E "Running|running [0-9]+ tests|test result|FAILED|panicked"
```

Kỳ vọng: `edp_core` 11 đạt; `edp_engine` lib 37 đạt; `golden` 2 đạt; `gpu_parity` 3 đạt; `edp_wasm` 0 test.

- [ ] **Bước 4: Viết `docs/gd1/GD1a-results.md`** (tiếng Việt). Cấu trúc bắt buộc, mọi số lấy từ lệnh của Task 1 đến 8 và ghi tên lệnh:

```markdown
# GĐ1a — Kết quả: nền engine và bộ golden image

Ngày: <ngày>. Máy: <CPU/GPU/hệ điều hành lấy từ docs/spikes/00-environment.md>. Rust 1.99.1 (host x86_64-pc-windows-gnu), wgpu 30.0.1.
Spec: docs/superpowers/specs/2026-11-08-edp-gd1a-engine-foundation-design.md.

## Tiêu chí ra (spec mục 8)

| # | Tiêu chí | Kết quả | Bằng chứng (lệnh, số đo) |
|---|---|---|---|
| 1 | `cargo build`, `cargo test` thành công; build `wasm32` thành công | PASS/FAIL/BLOCKED | <số test, kích thước wasm> |
| 2 | ΔE2000 đúng dữ liệu công bố; hằng số Oklab và primaries có nguồn | PASS/FAIL/BLOCKED | <test của Task 3> |
| 3 | GPU khớp tham chiếu CPU f64 trên 5 backend với mọi Recipe thử (gồm ca biên) | PASS/FAIL/BLOCKED | <ΔE2000 tối đa, lệch 8-bit tối đa, theo từng backend; 3 backend native từ `gpu_parity`, 2 trình duyệt từ `compare_browser` (so với tham chiếu CPU f64)> |
| 4 | Giữa backend khớp nhau trong dung sai; tile so với nguyên ảnh giống từng bit trên 3 cỡ tile | PASS/FAIL/BLOCKED | <số> |
| 5 | Có tài liệu này và GD1a.json với số đo | PASS | tệp này |

## Backend đã chạy
<bảng: NVIDIA Vulkan, NVIDIA D3D12, WARP, Chrome 156, Edge 157; adapter, ΔE2000 tối đa, lệch 8-bit tối đa, số ca>

## Phát hiện
1. Ảnh vào lưu f16 (ADR-005): so với tham chiếu CPU giữ ảnh vào f32, GPU lệch tối đa ΔE2000 <số Task 5> và <số> bậc 8-bit trên nhiễu HDR cực đoan (giá trị -0,05 đến 3,0, kênh ngẫu nhiên); khi tham chiếu cũng nhận ảnh vào qua f16 thì lệch tối đa <số> và <số> bậc. Nghĩa là sai khác do lưu f16 chứ không do shader; cần theo dõi ở phần (b) với ảnh thật.
2. Storage texture rgba16float ghi được trên <liệt kê adapter đã đo>; không cần đường lùi rgba32float.
3. WebGPU không đưa tên adapter qua wgpu (chuỗi rỗng); dùng `navigator.gpu` đọc vendor/architecture: <kết quả>.
4. <thêm mọi điều quan sát khác, chỉ ghi điều đo được, không suy diễn nguyên nhân>

## Số đo nền (chỉ ghi nhận; Q-009 và DEC-018 vẫn hoãn)
<bảng 8 dòng từ bench: backend, ảnh, Recipe, upload_ms, compute_ms, readback_ms, total_ms; ghi chú về thành phần của upload và readback>

## Điểm tạm thời (chuyển cho phần (b))
- P1: đường cong áp lên L của Oklab chỉ để thử hạ tầng; chưa phải quyết định công thức tone.
- P2: cắt từng kênh về [0,1] trước khi tra LUT; thuật toán gamut mapping chưa chốt.

## Chưa kiểm chứng
- Ảnh thật (chỉ ảnh tổng hợp ở (a)); công thức WB, tone, HSL, grading; halo cho phép lân cận; ảnh lớn hơn 26 MP và 100 MP; tải đồng thời nhiều job; Photoshop.
- Hiệu năng trình duyệt: chưa đo.
```

- [ ] **Bước 5: Viết `docs/gd1/GD1a.json`** (UTF-8, không BOM, tạo bằng công cụ Write) với các khóa: `phase` ("GD1a"), `date`, `criteria` (đối tượng `c1` đến `c5`, mỗi giá trị `PASS`/`FAIL`/`BLOCKED`), `numbers` (đối tượng gồm `tests` {core, engine_lib, golden, gpu_parity}, `max_de2000` và `max_level8` theo từng backend, `tile_bit_identical` (true/false), `wasm_bytes`, `bench` (mảng 8 dòng từ Bước 2)), `findings` (mảng chuỗi ngắn).

- [ ] **Bước 6: Cập nhật `docs/architecture/architecture.md`:** thêm vào cuối ADR-003 và cuối ADR-005, mỗi nơi một dòng bắt đầu bằng `- **Kiểm chứng GĐ1a (<ngày>):**` tóm tắt kết quả đo ở bước 4 (ADR-003: cùng shader WGSL chạy đúng trên wgpu native 3 backend và WebGPU Chrome/Edge, kèm số; ADR-005: storage texture rgba16float và phát hiện về ảnh vào f16, kèm số). **Không đổi dòng `Trạng thái` của hai ADR.**

- [ ] **Bước 7: Cập nhật `docs/spikes/GD0-summary.md`:** trong mục "Chưa kiểm chứng ở GĐ0", thêm hậu tố vào các dòng đã được GĐ1a trả lời, dạng ` (GĐ1a <ngày>: <kết quả ngắn>, xem docs/gd1/GD1a-results.md)`: build `wasm32`; render theo tile; hành vi float16 trên GPU thật; HSL/đường cong/LUT (chỉ đường cong, LUT; HSL vẫn chưa). Không sửa chữ gốc của các dòng.

- [ ] **Bước 8: Cập nhật `CLAUDE.md`:** trong mục "Trạng thái hiện tại và bước tiếp theo", thêm một dòng về kết quả GĐ1a (tiêu chí PASS/FAIL, đường dẫn `docs/gd1/GD1a-results.md`) và đặt bước tiếp theo là sub-project (b). Cập nhật dòng "Spec GĐ1a ... (nháp chờ duyệt)" trong bảng bản đồ tài liệu thành "đã duyệt 2026-11-08; plan: docs/superpowers/plans/2026-11-08-edp-gd1a-engine-foundation.md; kết quả: docs/gd1/GD1a-results.md".

- [ ] **Bước 9: Báo cáo Task 8** (trạng thái; đường dẫn các tệp đã tạo/sửa; toàn bộ đầu ra Bước 2 và 3).

---

## Tự rà soát plan (người lập plan)

1. **Phủ spec:** mục 2 (1 đến 7) → Task 1, 2, 3 đến 5, 5, 6, 7, 8; mục 3.1 → Task 1, 2, 7; 3.2 → Task 2; 3.3 → Task 3, 4, 5; 3.4 → Task 5; 3.5 → Task 5; 3.6 → Task 1; mục 5 → Task 3, 4, 5, 6; mục 6 → Task 7; mục 7 → Task 8; mục 8 (1 đến 5) → Task 3, 5, 6, 7, 8; mục 9 (rủi ro) → các bước kiểm tra ở Task 1, 3, 5, 7.
2. **Chỗ cố ý ngoài spec (cập nhật sau review cuối):** (d) golden sinh từ GPU NVIDIA Vulkan chứ không từ tham chiếu CPU như spec mục 5; (e) module `reference` nằm trong thư viện và `Renderer` dùng chung `reference::prepare` (bảng đường cong, intensity) nên phần đó không được so độc lập; (f) ảnh ra `rgba16float` đặt sàn độ chính xác f16; (g) ảnh lớn đo là 6000×4000 = 24,0 MP chứ không phải 26 MP như spec ghi. Các mục này được khai báo trong `docs/gd1/GD1a-results.md`. Mục ban đầu: (a) test so sánh với tham chiếu CPU dùng ảnh vào qua f16 (spec 3.4 ghi lưu f16 nhưng chưa nói tham chiếu phải mô phỏng; phát hiện khi kiểm chứng, ghi ở Task 5 và Task 8); (b) golden dùng định dạng nhị phân `EDPG` 16-bit tự định nghĩa thay vì PNG/TIFF (spec 5 chỉ nói "16-bit"; tránh thêm phụ thuộc); (c) thư mục `tools/browser-test/` và `docs/gd1/` là tên đường dẫn do plan chọn.
3. **Kiểu và tên:** `Renderer::{upload, dispatch, readback, render_region, render, render_tiled, flush, wait_idle}`, `OpSig`, `AdapterSelector::{nvidia_vulkan, nvidia_dx12, warp, browser}` dùng nhất quán ở các task (đã biên dịch cùng nhau).
