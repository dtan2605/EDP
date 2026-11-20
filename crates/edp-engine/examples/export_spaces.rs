//! Sinh bộ tệp xuất đa không gian màu để kiểm chứng độc lập (`tools/export/verify_colorspaces.py`) và để chủ dự án thử trong Affinity (spec GĐ1d1b mục 3.7).
//! Ảnh nguồn là lưới 8×8 ô (mỗi ô 8×8 pixel, ảnh 64×64) màu tuyến tính Rec.2020: dốc xám, màu trong gam sRGB, màu ngoài gam sRGB nhưng trong gam đích
//! (đỏ, xanh lá, xanh dương thuần của Display P3, AdobeRGB, ProPhoto), primaries Rec.2020 và vòng màu bão hòa. Recipe trung tính (mọi trường mặc định, không LUT):
//! chỉ có gamut mapping theo đích và mã hóa theo đích, nên màu trong gam đích phải giữ đúng như nguồn.
//! Dùng: cargo run --release -p edp-engine --example export_spaces -- <thư mục đích> [--source-srgb <đường dẫn nguồn không đuôi>]
//! Với `--source-srgb`: nguồn là ảnh sRGB đã mã hóa (`<nguồn>.f32` và `.json`, ví dụ bảng màu S-3 qua `tools/export/chart_to_f32.py`), đổi sang tuyến tính Rec.2020
//! thay cho lưới ô thử; dùng cho phép thử Affinity.
//! Ghi `source.f32` và `source.json` (nguồn tuyến tính Rec.2020, f32 xen kẽ RGB) và với mỗi không gian màu: `<tên>_tiff16.tif`, `<tên>_png16.png`
//! (mọi đích) và `<tên>_png8.png` (chỉ sRGB, Display P3, AdobeRGB).
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::color::{dest_to_rec2020, mat_vec, srgb_decode, srgb_to_rec2020};
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use std::path::PathBuf;

const CELL: u32 = 8;
const GRID: u32 = 8;

/// Màu tuyến tính Rec.2020 của 64 ô.
fn patches() -> Vec<[f32; 3]> {
    let to2020 = |space: OutputSpace, lin: [f64; 3]| -> [f32; 3] {
        let o = mat_vec(&dest_to_rec2020(space), &lin);
        [o[0] as f32, o[1] as f32, o[2] as f32]
    };
    let mut v: Vec<[f32; 3]> = Vec::new();
    // 0..8: dốc xám trung tính
    for g in [0.01f32, 0.03, 0.1, 0.18, 0.3, 0.5, 0.7, 0.9] {
        v.push([g, g, g]);
    }
    // 8..20: màu hẳn trong gam sRGB (tuyến tính sRGB; các kênh thấp lùi khỏi biên 0,03)
    for c in [
        [0.5, 0.03, 0.03],
        [0.03, 0.5, 0.03],
        [0.03, 0.03, 0.5],
        [0.5, 0.5, 0.03],
        [0.03, 0.5, 0.5],
        [0.5, 0.03, 0.5],
        [0.3, 0.2, 0.1],
        [0.1, 0.3, 0.2],
        [0.2, 0.1, 0.3],
        [0.6, 0.5, 0.4],
        [0.15, 0.15, 0.5],
        [0.8, 0.3, 0.1],
    ] {
        v.push(to2020(OutputSpace::Srgb, c));
    }
    // 20..29: primaries của P3, AdobeRGB, ProPhoto ở độ sáng tuyến tính 0,5 (ngoài gam sRGB, trong gam của chính đích đó)
    for space in [OutputSpace::DisplayP3, OutputSpace::AdobeRgb, OutputSpace::ProPhoto] {
        for k in 0..3 {
            let mut c = [0.0f64; 3];
            c[k] = 0.5;
            v.push(to2020(space, c));
        }
    }
    // 29..35: primaries Rec.2020 ở 0,5 và 0,2
    for lv in [0.5f32, 0.2] {
        for k in 0..3 {
            let mut c = [0.0f32; 3];
            c[k] = lv;
            v.push(c);
        }
    }
    // 35..64: vòng màu bão hòa ở độ sáng 0,3 (tuyến tính Rec.2020): pha trộn xác định của ba primaries
    let n = 64 - v.len();
    for i in 0..n {
        let t = i as f32 / n as f32 * 6.0;
        let (r, g, b) = match t as u32 {
            0 => (1.0, t.fract(), 0.0),
            1 => (1.0 - t.fract(), 1.0, 0.0),
            2 => (0.0, 1.0, t.fract()),
            3 => (0.0, 1.0 - t.fract(), 1.0),
            4 => (t.fract(), 0.0, 1.0),
            _ => (1.0, 0.0, 1.0 - t.fract()),
        };
        v.push([0.3 * r, 0.3 * g, 0.3 * b]);
    }
    assert_eq!(v.len(), 64);
    v
}

fn source_image() -> ImageBuf {
    let (w, h) = (CELL * GRID, CELL * GRID);
    let p = patches();
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            img.set_pixel(x, y, p[((y / CELL) * GRID + x / CELL) as usize]);
        }
    }
    img
}

/// Đọc ảnh sRGB mã hóa (f32 xen kẽ RGB, `.json` có width và height) rồi đổi sang tuyến tính Rec.2020.
fn read_srgb_source(base: &std::path::Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(base.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let raw: Vec<f32> = std::fs::read(base.with_extension("f32")).expect("thiếu .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let to2020 = srgb_to_rec2020();
    let mut data = Vec::with_capacity(raw.len());
    for px in raw.chunks_exact(3) {
        let lin = [srgb_decode(px[0] as f64), srgb_decode(px[1] as f64), srgb_decode(px[2] as f64)];
        let o = mat_vec(&to2020, &lin);
        data.extend_from_slice(&[o[0] as f32, o[1] as f32, o[2] as f32]);
    }
    ImageBuf::new(w, h, data).unwrap()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    std::fs::create_dir_all(&out).unwrap();
    let mut source: Option<String> = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--source-srgb" => source = Some(args.next().expect("thiếu đường dẫn sau --source-srgb")),
            other => panic!("tham số lạ: {other}"),
        }
    }
    let img = match &source {
        Some(b) => read_srgb_source(std::path::Path::new(b)),
        None => source_image(),
    };
    let bytes: Vec<u8> = img.data.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(out.join("source.f32"), bytes).unwrap();
    std::fs::write(out.join("source.json"), format!("{{\"width\":{},\"height\":{}}}", img.width, img.height)).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let recipe = Recipe::from_json("{}").unwrap();
    let meta = ExportMeta::default();
    for space in OutputSpace::ALL {
        let rendered = pollster::block_on(r.render_with(&recipe, None, &img, RenderOpts { output: space, ..Default::default() })).expect("render");
        let mut files: Vec<(String, Format)> = vec![(format!("{}_tiff16.tif", space.name()), Format::tiff16()), (format!("{}_png16.png", space.name()), Format::png(PngDepth::Sixteen))];
        if space.supports_8bit() {
            files.push((format!("{}_png8.png", space.name()), Format::png(PngDepth::Eight)));
        }
        for (name, format) in files {
            let data = export(&rendered, &meta, &ExportOptions { format, color_space: space }).unwrap_or_else(|e| panic!("{name}: {e}"));
            std::fs::write(out.join(&name), &data).unwrap();
            println!("{name}: {} byte", data.len());
        }
    }
}
