//! Sinh bộ tệp xuất để kiểm chứng độc lập (`tools/export/verify_export.py`) và để chủ dự án thử trong Affinity (spec GĐ1d mục 3.8).
//! Dùng: cargo run --release -p edp-export --example export_files -- <thư mục đích> [<đường dẫn nguồn không đuôi>] [--long-edge N]
//! Không có nguồn: dùng ảnh tổng hợp xác định. Có nguồn: đọc `<nguồn>.f32` (sRGB đã mã hóa, f32 xen kẽ RGB) và `<nguồn>.json` (width, height).
//! Ghi `source.f32`, `source.json`, `meta.json` và các tệp xuất vào thư mục đích. Metadata thử có GPS để kiểm quy tắc BR-003.
//! Với `--long-edge N`: coi nguồn như ảnh tuyến tính, ghi thêm `resized.f32` và `resized.json` (kết quả `resize_linear`) để so với Pillow.
use edp_core::ImageBuf;
use edp_export::*;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn synthetic() -> ImageBuf {
    let (w, h) = (256u32, 160u32);
    let mut data = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h {
        for x in 0..w {
            let (r, g, b) = if x < 16 && y < 16 {
                (0.0, 0.0, 0.0) // ô đen đúng
            } else if x >= w - 16 && y < 16 {
                (1.0, 1.0, 1.0) // ô trắng đúng
            } else {
                (x as f32 / (w - 1) as f32, y as f32 / (h - 1) as f32, ((x + y) % 64) as f32 / 63.0)
            };
            data.extend_from_slice(&[r, g, b]);
        }
    }
    ImageBuf::new(w, h, data).unwrap()
}

fn read_source(base: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(base.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(base.with_extension("f32")).expect("thiếu .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn meta() -> ExportMeta {
    ExportMeta {
        make: "Canon".into(),
        model: "EOS R6".into(),
        iso: 100.0,
        shutter_s: 0.0125,
        aperture: 2.8,
        focal_length_mm: 50.0,
        capture_time_unix: Some(1_599_970_874),
        gps: Some(Gps { latitude: [10.0, 46.0, 30.5], latitude_ref: 'N', longitude: [106.0, 41.0, 59.25], longitude_ref: 'E', altitude: 12.34 }),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    std::fs::create_dir_all(&out).unwrap();
    let mut source: Option<String> = None;
    let mut long_edge: Option<u32> = None;
    while let Some(a) = args.next() {
        if a == "--long-edge" {
            long_edge = Some(args.next().expect("thiếu số sau --long-edge").parse().expect("--long-edge phải là số"));
        } else {
            source = Some(a);
        }
    }
    let img = match source {
        Some(b) => read_source(Path::new(&b)),
        None => synthetic(),
    };
    let m = meta();
    let mut no_gps = m.clone();
    no_gps.gps = None;
    let bytes: Vec<u8> = img.data.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(out.join("source.f32"), bytes).unwrap();
    std::fs::write(out.join("source.json"), format!("{{\"width\":{},\"height\":{}}}", img.width, img.height)).unwrap();
    let g = m.gps.as_ref().unwrap();
    std::fs::write(
        out.join("meta.json"),
        format!(
            "{{\"make\":\"{}\",\"model\":\"{}\",\"iso\":{},\"shutter_s\":{},\"aperture\":{},\"focal_length_mm\":{},\"capture_time_unix\":{},\"gps\":{{\"latitude\":{:?},\"latitude_ref\":\"{}\",\"longitude\":{:?},\"longitude_ref\":\"{}\",\"altitude\":{}}}}}",
            m.make, m.model, m.iso, m.shutter_s, m.aperture, m.focal_length_mm, m.capture_time_unix.unwrap(), g.latitude, g.latitude_ref, g.longitude, g.longitude_ref, g.altitude
        ),
    )
    .unwrap();
    let tiff = |compression, big_tiff| Format::Tiff16 { compression, big_tiff };
    let files: Vec<(&str, Format, &ExportMeta)> = vec![
        ("tiff_none.tif", tiff(TiffCompression::None, BigTiff::Never), &m),
        ("tiff_lzw.tif", tiff(TiffCompression::Lzw, BigTiff::Never), &m),
        ("tiff_deflate.tif", tiff(TiffCompression::Deflate, BigTiff::Never), &m),
        ("tiff_big.tif", tiff(TiffCompression::None, BigTiff::Always), &m),
        ("tiff_nogps.tif", tiff(TiffCompression::None, BigTiff::Never), &no_gps),
        ("png8.png", Format::png(PngDepth::Eight), &m),
        ("png16.png", Format::png(PngDepth::Sixteen), &m),
        ("jpeg444.jpg", Format::jpeg(), &m),
        ("jpeg420.jpg", Format::Jpeg { quality: 92, chroma: Chroma::C420, progressive: true }, &m),
        ("webp.webp", Format::webp(), &m),
    ];
    println!("ảnh {}x{}", img.width, img.height);
    if let Some(l) = long_edge {
        let r = resize_linear(&img, l).expect("resize_linear");
        let rb: Vec<u8> = r.data.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(out.join("resized.f32"), rb).unwrap();
        std::fs::write(out.join("resized.json"), format!("{{\"width\":{},\"height\":{}}}", r.width, r.height)).unwrap();
        println!("resized: {}x{}", r.width, r.height);
    }
    for (name, format, meta) in files {
        let t = Instant::now();
        let data = export(&img, meta, &ExportOptions { format, color_space: ColorSpace::Srgb }).unwrap_or_else(|e| panic!("{name}: {e}"));
        std::fs::write(out.join(name), &data).unwrap();
        println!("{name}: {} byte, {:.1} ms", data.len(), t.elapsed().as_secs_f64() * 1000.0);
    }
}
