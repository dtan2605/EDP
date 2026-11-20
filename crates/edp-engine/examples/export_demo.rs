//! Chuỗi xuất đầy đủ từ ảnh RAW đã giải mã (spec GĐ1d mục 3.8 điểm 3): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → chuẩn hóa phơi sáng (`edp-analyze`)
//! → thu nhỏ trong không gian tuyến tính (`edp_export::resize_linear`) → render bằng engine với `RenderOpts.scale` → xuất TIFF 16-bit, PNG-8, PNG-16, JPEG, WebP.
//! Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example export_demo -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> [--names nef,arw,cr2,cr3,r6] [--long-edge 2048] [--space srgb|p3|adobe|prophoto|rec2020]
//! `--space` (mặc định sRGB): render và xuất theo không gian màu đã chọn; định dạng 8-bit mà đích không hỗ trợ (ProPhoto, Rec.2020) bị bỏ qua và ghi rõ.
//! `.json` là tệp của `edp-raw-cli` (make, model, iso, shutter_s, aperture, focal_length_mm, capture_time_unix, gps); thiếu trường thì để trống.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use std::path::PathBuf;
use std::time::Instant;

fn read_f32(path: &std::path::Path) -> (ImageBuf, serde_json::Value) {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    (ImageBuf::new(w, h, data).unwrap(), meta)
}

fn f(v: &serde_json::Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

fn dms(v: &serde_json::Value) -> [f32; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn ch(v: &serde_json::Value) -> char {
    v.as_str().and_then(|s| s.chars().next()).unwrap_or('\0')
}

/// Metadata từ JSON của `edp-raw-cli`. GPS giữ nguyên như trong JSON; `edp-export` tự bỏ GPS không hợp lệ (ví dụ ký tự hướng NUL của tệp không có GPS).
fn export_meta(j: &serde_json::Value) -> ExportMeta {
    let gps = j.get("gps").filter(|g| g.is_object()).map(|g| Gps {
        latitude: dms(&g["latitude"]),
        latitude_ref: ch(&g["latitude_ref"]),
        longitude: dms(&g["longitude"]),
        longitude_ref: ch(&g["longitude_ref"]),
        altitude: f(&g["altitude"]),
    });
    ExportMeta {
        make: j["make"].as_str().unwrap_or("").to_string(),
        model: j["model"].as_str().unwrap_or("").to_string(),
        iso: f(&j["iso"]),
        shutter_s: f(&j["shutter_s"]),
        aperture: f(&j["aperture"]),
        focal_length_mm: f(&j["focal_length_mm"]),
        capture_time_unix: j["capture_time_unix"].as_i64(),
        gps,
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6"].iter().map(|s| s.to_string()).collect();
    let mut long_edge = 2048u32;
    let mut space = OutputSpace::Srgb;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = args.next().expect("thiếu danh sách tên").split(',').map(|s| s.to_string()).collect(),
            "--long-edge" => long_edge = args.next().expect("thiếu số").parse().expect("--long-edge phải là số"),
            "--space" => space = OutputSpace::parse(&args.next().expect("thiếu tên không gian màu")).expect("--space: srgb, p3, adobe, prophoto hoặc rec2020"),
            other => panic!("tham số lạ: {other}"),
        }
    }
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    for name in &names {
        let dst = out.join(name);
        std::fs::create_dir_all(&dst).unwrap();
        let (img, j) = read_f32(&dir.join(format!("{name}.f32")));
        let meta = export_meta(&j);
        let t = Instant::now();
        let ev = analyze(&img, &NormalizeParams::default()).expect("analyze").exposure_ev;
        let t_an = t.elapsed().as_secs_f64();
        let long = img.width.max(img.height);
        let target = long_edge.min(long);
        let t = Instant::now();
        let small = resize_linear(&img, target).expect("resize_linear");
        let t_rs = t.elapsed().as_secs_f64();
        let (iw, ih) = (img.width, img.height);
        drop(img);
        let recipe = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev}}}}}"#)).unwrap();
        let t = Instant::now();
        let rendered = pollster::block_on(r.render_with(&recipe, None, &small, RenderOpts { scale: target as f64 / long as f64, output: space })).expect("render");
        let t_rd = t.elapsed().as_secs_f64();
        println!("{name}: nguồn {iw}x{ih} → {}x{}; EV {ev:+.4}; analyze {t_an:.2} s, resize {t_rs:.2} s, render {t_rd:.2} s; GPS trong metadata: {}", rendered.width, rendered.height, meta.gps.as_ref().is_some_and(|g| matches!(g.latitude_ref, 'N' | 'S')));
        let files: [(&str, Format); 5] = [
            ("out.tif", Format::tiff16()),
            ("out8.png", Format::png(PngDepth::Eight)),
            ("out16.png", Format::png(PngDepth::Sixteen)),
            ("out.jpg", Format::jpeg()),
            ("out.webp", Format::webp()),
        ];
        for (file, format) in files {
            if check_color_space(&format, space).is_err() {
                println!("  {file}: bỏ qua ({} không hỗ trợ định dạng 8-bit)", space.name());
                continue;
            }
            let t = Instant::now();
            let bytes = export(&rendered, &meta, &ExportOptions { format, color_space: space }).unwrap_or_else(|e| panic!("{name}/{file}: {e}"));
            std::fs::write(dst.join(file), &bytes).unwrap();
            println!("  {file}: {} byte, {:.2} s", bytes.len(), t.elapsed().as_secs_f64());
        }
    }
}
