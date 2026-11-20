//! So kết quả render của trình duyệt (tệp .f32 sRGB mã hóa) với golden đã lưu VÀ trực tiếp với bản tham chiếu CPU f64
//! (ảnh vào qua f16, đúng hợp đồng lưu f16 của engine), trên mọi ca của `cases()`.
//! Dùng: cargo run -p edp-engine --example compare_browser -- <thư mục kết quả trình duyệt>
//! Gồm cả ca clarity và sharpen trên ảnh `detail640` (chỉ so với tham chiếu CPU, không có golden) ca khử nhiễu trên ảnh `denoise64` (golden và CPU) và hai ảnh quét màu gamut (chỉ so với CPU).
//! Thoát mã 0 nếu mọi ca nằm trong dung sai (ΔE2000 tối đa < 1, lệch 8-bit tối đa 1), mã 1 nếu không.
use edp_core::ImageBuf;
use edp_engine::testutil::*;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("cần thư mục kết quả trình duyệt"));
    let golden_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden");
    let (mut count, mut bad, mut worst, mut worst_level) = (0, 0, 0.0f64, 0u32);
    let (mut worst_cpu, mut worst_cpu_level) = (0.0f64, 0u32);
    for case in cases() {
        let lut = lut_for(&case.recipe);
        for (iname, img) in golden_images() {
            let key = format!("{}__{iname}", case.name);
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
            let cpu = edp_engine::reference::render(&case.recipe, lut.as_ref(), &img.quantize_f16()).unwrap();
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
    // ca clarity và sharpen trên ảnh lớn: chỉ so với tham chiếu CPU f64 (ảnh vào qua f16)
    let big = detail_image(640, 400);
    for (name, recipe, scale) in detail_cases() {
        let key = format!("{name}__detail640");
        let lut = lut_for(&recipe);
        let bytes = match std::fs::read(dir.join(format!("{key}.f32"))) {
            Ok(b) => b,
            Err(e) => {
                println!("THIẾU {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let out = match ImageBuf::new(big.width, big.height, data) {
            Ok(o) => o,
            Err(e) => {
                println!("SAI KÍCH THƯỚC {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let cpu = edp_engine::reference::render_with(&recipe, lut.as_ref(), &big.quantize_f16(), edp_engine::reference::RenderOpts { scale, ..Default::default() }).unwrap();
        let dc = diff(&out, &cpu);
        worst_cpu = worst_cpu.max(dc.max_de2000);
        worst_cpu_level = worst_cpu_level.max(dc.max_level8);
        if !within_tolerance(&dc) {
            bad += 1;
            println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
        }
        count += 1;
    }
    // ca khử nhiễu trên ảnh `denoise64`: so với golden và tham chiếu CPU f64
    let dimg = denoise_golden_image();
    for (name, recipe) in denoise_cases() {
        let key = format!("{name}__{DENOISE_GOLDEN_NAME}");
        let lut = lut_for(&recipe);
        let golden = parse_golden(&std::fs::read(golden_dir.join(format!("{key}.edpg"))).expect("thiếu golden")).unwrap();
        let bytes = match std::fs::read(dir.join(format!("{key}.f32"))) {
            Ok(b) => b,
            Err(e) => {
                println!("THIẾU {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let out = match ImageBuf::new(dimg.width, dimg.height, data) {
            Ok(o) => o,
            Err(e) => {
                println!("SAI KÍCH THƯỚC {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let d = diff(&out, &golden);
        let cpu = edp_engine::reference::render(&recipe, lut.as_ref(), &dimg.quantize_f16()).unwrap();
        let dc = diff(&out, &cpu);
        worst = worst.max(d.max_de2000);
        worst_level = worst_level.max(d.max_level8);
        worst_cpu = worst_cpu.max(dc.max_de2000);
        worst_cpu_level = worst_cpu_level.max(dc.max_level8);
        if !within_tolerance(&d) {
            bad += 1;
            println!("NGOÀI DUNG SAI {key}: ΔE2000 max {:.5}, lệch 8-bit {}", d.max_de2000, d.max_level8);
        }
        if !within_tolerance(&dc) {
            bad += 1;
            println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
        }
        count += 1;
    }
    // quét màu để thử gamut mapping (Recipe rỗng): chỉ so với tham chiếu CPU f64
    let empty = edp_core::Recipe::from_json("{}").unwrap();
    for (name, img) in [("gamut_wide", gamut_sweep_wide()), ("gamut_blue", gamut_sweep_blue())] {
        let key = format!("{name}__sweep");
        let bytes = match std::fs::read(dir.join(format!("{key}.f32"))) {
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
        let cpu = edp_engine::reference::render(&empty, None, &img.quantize_f16()).unwrap();
        let dc = diff(&out, &cpu);
        worst_cpu = worst_cpu.max(dc.max_de2000);
        worst_cpu_level = worst_cpu_level.max(dc.max_level8);
        if !within_tolerance(&dc) {
            bad += 1;
            println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
        }
        count += 1;
    }
    println!("{count} ca so sánh, {bad} lỗi; so với golden: ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}; so với tham chiếu CPU f64: ΔE2000 tối đa {worst_cpu:.6}, lệch 8-bit tối đa {worst_cpu_level}");
    std::process::exit(if bad == 0 && count > 0 { 0 } else { 1 });
}
