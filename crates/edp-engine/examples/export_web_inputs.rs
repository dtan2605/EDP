//! Xuất đầu vào thử cho trình duyệt: ảnh (.f32 little-endian), LUT (.cube) và manifest.json, cho mọi ca của `cases()` trên các ảnh
//! golden cho mọi ca của `detail_cases()` trên ảnh `detail640` (640x400, nhân Gaussian có nhiều tap; không có golden) cho mọi ca của `denoise_cases()` trên ảnh `denoise64` (có golden) và cho hai ảnh quét màu `gamut_wide`, `gamut_blue` với Recipe rỗng (không có golden).
//! Dùng: cargo run -p edp-engine --example export_web_inputs -- <thư mục đích>
use edp_engine::testutil::*;
use serde_json::json;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("cần đường dẫn thư mục đích"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut written = std::collections::BTreeSet::new();
    let mut cases_json = Vec::new();
    for case in cases() {
        let cube_name = case.recipe.lut.as_ref().map(|l| format!("{}.cube", l.id));
        if let (Some(name), Some(lut)) = (&cube_name, lut_for(&case.recipe)) {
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
            cases_json.push(json!({
                "key": format!("{}__{iname}", case.name),
                "width": img.width,
                "height": img.height,
                "input": fname,
                "recipe": serde_json::to_string(&case.recipe).unwrap(),
                "cube": cube_name.clone().unwrap_or_default(),
                "scale": 1.0,
            }));
        }
    }
    // ca clarity và sharpen trên ảnh lớn (so với tham chiếu CPU, không có golden)
    let big = detail_image(640, 400);
    let big_bytes: Vec<u8> = big.data.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(dir.join("detail640.f32"), big_bytes).unwrap();
    for (name, recipe, scale) in detail_cases() {
        let cube_name = recipe.lut.as_ref().map(|l| format!("{}.cube", l.id));
        if let (Some(cn), Some(lut)) = (&cube_name, lut_for(&recipe)) {
            if written.insert(cn.clone()) {
                std::fs::write(dir.join(cn), lut.to_cube_text(cn)).unwrap();
            }
        }
        cases_json.push(json!({
            "key": format!("{name}__detail640"),
            "width": big.width,
            "height": big.height,
            "input": "detail640.f32",
            "recipe": serde_json::to_string(&recipe).unwrap(),
            "cube": cube_name.unwrap_or_default(),
            "scale": scale,
        }));
    }
    // ca khử nhiễu trên ảnh `denoise64` (có golden)
    let dimg = denoise_golden_image();
    let dbytes: Vec<u8> = dimg.data.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(dir.join(format!("{DENOISE_GOLDEN_NAME}.f32")), dbytes).unwrap();
    for (name, recipe) in denoise_cases() {
        let cube_name = recipe.lut.as_ref().map(|l| format!("{}.cube", l.id));
        if let (Some(cn), Some(lut)) = (&cube_name, lut_for(&recipe)) {
            if written.insert(cn.clone()) {
                std::fs::write(dir.join(cn), lut.to_cube_text(cn)).unwrap();
            }
        }
        cases_json.push(json!({
            "key": format!("{name}__{DENOISE_GOLDEN_NAME}"),
            "width": dimg.width,
            "height": dimg.height,
            "input": format!("{DENOISE_GOLDEN_NAME}.f32"),
            "recipe": serde_json::to_string(&recipe).unwrap(),
            "cube": cube_name.unwrap_or_default(),
            "scale": 1.0,
        }));
    }
    // quét màu để thử gamut mapping (Recipe rỗng; chỉ so với tham chiếu CPU, không có golden)
    for (name, img) in [("gamut_wide", gamut_sweep_wide()), ("gamut_blue", gamut_sweep_blue())] {
        let bytes: Vec<u8> = img.data.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(dir.join(format!("{name}.f32")), bytes).unwrap();
        cases_json.push(json!({
            "key": format!("{name}__sweep"),
            "width": img.width,
            "height": img.height,
            "input": format!("{name}.f32"),
            "recipe": "{}",
            "cube": "",
            "scale": 1.0,
        }));
    }
    std::fs::write(dir.join("manifest.json"), serde_json::to_string_pretty(&json!({ "cases": cases_json })).unwrap()).unwrap();
    println!("đã ghi {} ca thử vào {}", cases_json.len(), dir.display());
}
