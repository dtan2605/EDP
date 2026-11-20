//! So kết quả render của từng backend native với golden đã lưu (sinh từ NVIDIA Vulkan), và các backend với nhau.
//! Chạy trên mọi ca của `cases()`.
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
        for case in cases() {
            let lut = lut_for(&case.recipe);
            for (iname, img) in golden_images() {
                let path = golden_dir().join(format!("{}__{iname}.edpg", case.name));
                let golden = parse_golden(&std::fs::read(&path).unwrap_or_else(|e| panic!("thiếu golden {}: {e}", path.display()))).unwrap();
                let out = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                let d = diff(&out, &golden);
                worst = worst.max(d.max_de2000);
                worst_level = worst_level.max(d.max_level8);
                count += 1;
                assert!(within_tolerance(&d), "{bname} / {} / {iname}: ΔE2000 max {:.5}, lệch 8-bit {}", case.name, d.max_de2000, d.max_level8);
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
        for case in cases() {
            let lut = lut_for(&case.recipe);
            for (iname, img) in golden_images() {
                let a = pollster::block_on(reference.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                let b = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                let d = diff(&a, &b);
                worst = worst.max(d.max_de2000);
                worst_level = worst_level.max(d.max_level8);
                assert!(within_tolerance(&d), "{bname} vs nvidia_vulkan / {} / {iname}: ΔE2000 max {:.5}, lệch 8-bit {}", case.name, d.max_de2000, d.max_level8);
            }
        }
    }
    println!("lệch giữa backend và NVIDIA Vulkan: ΔE2000 tối đa {worst:.6}, 8-bit tối đa {worst_level}");
}

#[test]
fn denoise_cases_match_stored_golden_on_every_backend_and_agree_between_backends() {
    let img = denoise_golden_image();
    let mut reference = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let (mut worst, mut worst_level, mut worst_between, mut count) = (0.0f64, 0u32, 0.0f64, 0);
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (name, recipe) in denoise_cases() {
            let lut = lut_for(&recipe);
            let path = golden_dir().join(format!("{name}__{DENOISE_GOLDEN_NAME}.edpg"));
            let golden = parse_golden(&std::fs::read(&path).unwrap_or_else(|e| panic!("thiếu golden {}: {e}", path.display()))).unwrap();
            let out = pollster::block_on(r.render(&recipe, lut.as_ref(), &img)).unwrap();
            let d = diff(&out, &golden);
            worst = worst.max(d.max_de2000);
            worst_level = worst_level.max(d.max_level8);
            count += 1;
            assert!(within_tolerance(&d), "{bname} / {name}: ΔE2000 max {:.5}, lệch 8-bit {}", d.max_de2000, d.max_level8);
            let a = pollster::block_on(reference.render(&recipe, lut.as_ref(), &img)).unwrap();
            let db = diff(&out, &a);
            worst_between = worst_between.max(db.max_de2000);
            assert!(within_tolerance(&db), "{bname} vs nvidia_vulkan / {name}: ΔE2000 max {:.5}, lệch 8-bit {}", db.max_de2000, db.max_level8);
        }
    }
    println!("{count} so sánh golden khử nhiễu, ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}; giữa backend {worst_between:.6}");
}
