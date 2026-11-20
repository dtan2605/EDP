//! Sinh lại golden từ GPU chuẩn (NVIDIA Vulkan) cho mọi ca của `cases()` và `denoise_cases()` (ảnh `denoise64`). Chạy: cargo run -p edp-engine --example make_golden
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
    for case in cases() {
        let lut = lut_for(&case.recipe);
        for (iname, img) in golden_images() {
            let out = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
            let name = format!("{}__{iname}.edpg", case.name);
            std::fs::write(dir.join(&name), golden_bytes(&out)).unwrap();
            files.push(name);
        }
    }
    let dimg = denoise_golden_image();
    for (cname, recipe) in denoise_cases() {
        let lut = lut_for(&recipe);
        let out = pollster::block_on(r.render(&recipe, lut.as_ref(), &dimg)).unwrap();
        let name = format!("{cname}__{DENOISE_GOLDEN_NAME}.edpg");
        std::fs::write(dir.join(&name), golden_bytes(&out)).unwrap();
        files.push(name);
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
