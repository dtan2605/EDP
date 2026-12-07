//! Công cụ duyệt GĐ1d15: áp các thao tác xóa vật thể lên một ảnh f32 tuyến tính Rec.2020 (định dạng của `edp-raw-cli decode`)
//! bằng đúng `edp_inpaint::heal_image` của sản phẩm. Thao tác không có `method` thì chọn bằng `choose_method` (như máy chủ).
//! Dùng: cargo run --release -p edp-inpaint --example heal_review -- <vào.f32> <rộng> <cao> <ops.json> <lama_fp32.onnx> <ra.f32> [ev]
//! ops.json: mảng `[{ "id": "h1", "strokes": [Stroke...], "method"?: "lama"|"smooth" }]`.
use edp_core::{HealMethod, HealOp, ImageBuf, Stroke};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 7 {
        eprintln!("dùng: heal_review <vào.f32> <rộng> <cao> <ops.json> <mô hình> <ra.f32> [ev]");
        std::process::exit(64);
    }
    let (w, h): (u32, u32) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let ev: f64 = a.get(7).map(|s| s.parse().unwrap()).unwrap_or(0.0);
    let bytes = std::fs::read(&a[1]).expect("đọc ảnh");
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let mut img = ImageBuf::new(w, h, data).expect("ImageBuf");
    let raw: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(&a[4]).expect("đọc ops")).expect("JSON ops");
    let mut ops = Vec::new();
    for v in raw {
        let strokes: Vec<Stroke> = serde_json::from_value(v["strokes"].clone()).expect("strokes");
        let method = match v["method"].as_str() {
            Some("lama") => HealMethod::Lama,
            Some("smooth") => HealMethod::Smooth,
            _ => edp_inpaint::choose_method(&img, &strokes, ev),
        };
        println!("{}: {:?}", v["id"].as_str().unwrap_or("?"), method);
        ops.push(HealOp { id: v["id"].as_str().unwrap().to_string(), enabled: true, method, strokes });
    }
    let t = Instant::now();
    let model = edp_inpaint::LamaModel::load(std::path::Path::new(&a[5])).expect("nạp mô hình");
    println!("nạp mô hình {:.1} s", t.elapsed().as_secs_f64());
    let t = Instant::now();
    let rep = edp_inpaint::heal_image(&mut img, &ops, ev, Some(&model)).expect("heal");
    println!("heal {:.1} s; báo cáo {:?}", t.elapsed().as_secs_f64(), rep);
    let out: Vec<u8> = img.data.iter().flat_map(|x| x.to_le_bytes()).collect();
    std::fs::write(&a[6], out).expect("ghi");
}
