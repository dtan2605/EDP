//! Sinh bảng số và ảnh mẫu màu (tổng hợp, không có ảnh người) cho tài liệu hướng dẫn tham số GĐ1b2
//! (`docs/gd1/GD1b2-thong-so-ky-thuat.md` và `GD1b2-thong-so-de-hieu.md`). Mọi số lấy từ chính engine (bản tham chiếu CPU).
//! Dùng: cargo run --release -p edp-engine --example param_guide -- <thư mục ảnh đích>
use edp_core::{ImageBuf, Recipe};
use edp_engine::params::*;
use edp_engine::reference::coloradj::{grade_weights, hsl_weights, vibrance_gain};
use edp_engine::reference::{self, color::*};
use std::path::Path;

fn lin_px(c: [u8; 3]) -> ImageBuf {
    let lin = [srgb_decode(c[0] as f64 / 255.0), srgb_decode(c[1] as f64 / 255.0), srgb_decode(c[2] as f64 / 255.0)];
    let o = mat_vec(&srgb_to_rec2020(), &lin);
    ImageBuf::new(1, 1, vec![o[0] as f32, o[1] as f32, o[2] as f32]).unwrap()
}

fn through(c: [u8; 3], json: &str) -> [u8; 3] {
    let r = Recipe::from_json(json).unwrap();
    let o = reference::render(&r, None, &lin_px(c)).unwrap();
    [(o.data[0] * 255.0).round() as u8, (o.data[1] * 255.0).round() as u8, (o.data[2] * 255.0).round() as u8]
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

fn write_png(path: &Path, w: u32, h: u32, rgb: &[u8]) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut enc = png::Encoder::new(file, w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgb).unwrap();
}

/// Lưới ô màu: rows[hàng][cột], mỗi ô cell x cell pixel, viền gap.
fn swatch_png(path: &Path, rows: &[Vec<[u8; 3]>], cell: u32) {
    let gap = 4u32;
    let cols = rows.iter().map(|r| r.len()).max().unwrap() as u32;
    let (w, h) = (cols * cell + (cols + 1) * gap, rows.len() as u32 * cell + (rows.len() as u32 + 1) * gap);
    let mut buf = vec![40u8; (w * h * 3) as usize];
    for (ri, row) in rows.iter().enumerate() {
        for (ci, c) in row.iter().enumerate() {
            let (x0, y0) = (gap + ci as u32 * (cell + gap), gap + ri as u32 * (cell + gap));
            for y in 0..cell {
                for x in 0..cell {
                    let i = (((y0 + y) * w + x0 + x) * 3) as usize;
                    buf[i..i + 3].copy_from_slice(c);
                }
            }
        }
    }
    write_png(path, w, h, &buf);
}

fn gray_of_l(l: f64) -> u8 {
    (srgb_encode(l * l * l) * 255.0).round().clamp(0.0, 255.0) as u8
}

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("cần thư mục đích"));
    std::fs::create_dir_all(&out).unwrap();

    println!("## A. L của Oklab so với xám sRGB 8-bit (xám trung tính)");
    println!("| L | 0 | 0.1 | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 | 1.0 |\n|---|---|---|---|---|---|---|---|---|---|---|---|");
    print!("| xám 8-bit |");
    for i in 0..=10 {
        print!(" {} |", gray_of_l(i as f64 / 10.0));
    }
    println!();

    println!("\n## B. Hệ số nhân chroma của vibrance +100 (và -100) theo chroma và hue");
    let hues = [(VIB_SKIN_HUE, "tâm dải da"), (110.0, "vàng (110°)"), (195.0, "aqua (195°)"), (264.0, "lam (264°)")];
    let chromas = [0.0, 0.02, 0.04, 0.08, 0.12, 0.16, 0.20, 0.26];
    print!("| chroma C |");
    for (_, n) in &hues {
        print!(" {n} +100 | {n} -100 |");
    }
    println!();
    print!("|---|");
    for _ in &hues {
        print!("---|---|");
    }
    println!();
    for c in chromas {
        print!("| {c:.2} |");
        for (h, _) in &hues {
            print!(" ×{:.3} | ×{:.3} |", vibrance_gain(c, *h, 1.0), vibrance_gain(c, *h, -1.0));
        }
        println!();
    }

    println!("\n## C. Dải HSL: tâm hue, vùng ảnh hưởng và tâm của dải kề");
    let names = ["red", "orange", "yellow", "green", "aqua", "blue", "purple", "magenta"];
    println!("| dải | tâm (độ) | ảnh hưởng từ (≥50%) | đến (≥50%) | trải rộng (0%→100%→0%) từ | đến |\n|---|---|---|---|---|---|");
    for k in 0..8 {
        let prev = HSL_CENTERS[(k + 7) % 8] - if k == 0 { 360.0 } else { 0.0 };
        let next = HSL_CENTERS[(k + 1) % 8] + if k == 7 { 360.0 } else { 0.0 };
        let c = HSL_CENTERS[k];
        let n = |x: f64| x.rem_euclid(360.0);
        println!("| {} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |", names[k], c, n((prev + c) / 2.0), n((c + next) / 2.0), n(prev), n(next));
    }
    println!("\nVí dụ trọng số ở vài hue (các dải còn lại bằng 0):");
    println!("| hue của pixel | dải 1 | trọng số | dải 2 | trọng số |\n|---|---|---|---|---|");
    for h in [29.2, 40.0, 52.8, 80.0, 109.8, 125.0, 142.5, 170.0, 195.0, 230.0, 264.0, 280.0, 300.0, 328.3, 350.0, 10.0] {
        let w = hsl_weights(h);
        let mut idx: Vec<usize> = (0..8).filter(|k| w[*k] > 1e-9).collect();
        idx.sort_by(|a, b| w[*b].partial_cmp(&w[*a]).unwrap());
        let (a, b) = (idx[0], idx.get(1).copied());
        match b {
            Some(b) => println!("| {h} | {} | {:.2} | {} | {:.2} |", names[a], w[a], names[b], w[b]),
            None => println!("| {h} | {} | {:.2} | | |", names[a], w[a]),
        }
    }

    println!("\n## D. Trọng số của ba bánh grading theo độ sáng L");
    for (bl, ba) in [(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (0.5, -1.0), (0.5, 1.0)] {
        println!("\nblending {:.0}, balance {:+.0}:", bl * 100.0, ba * 100.0);
        println!("| L | 0.1 | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 |\n|---|---|---|---|---|---|---|---|---|---|");
        for (name, pick) in [("shadows", 0usize), ("midtones", 1), ("highlights", 2)] {
            print!("| {name} |");
            for i in 1..=9 {
                let (s, m, h) = grade_weights(i as f64 / 10.0, bl, ba);
                print!(" {:.2} |", [s, m, h][pick]);
            }
            println!();
        }
    }

    // ---- ảnh mẫu màu: saturation và vibrance
    let samples: [([u8; 3], &str); 6] = [
        ([232, 190, 172], "da sáng"),
        ([198, 134, 66], "da ngăm"),
        ([160, 190, 130], "lá nhạt"),
        ([150, 190, 230], "trời nhạt"),
        ([220, 30, 30], "đỏ bão hòa"),
        ([30, 180, 60], "lục bão hòa"),
    ];
    let levels = [-100, -50, 0, 50, 100];
    println!("\n## E. Màu mẫu qua saturation và vibrance (hex sRGB)");
    for (field, file) in [("saturation", "sat_mau.png"), ("vibrance", "vib_mau.png")] {
        println!("\n{field}: cột -100, -50, 0, +50, +100");
        println!("| màu mẫu | -100 | -50 | 0 | +50 | +100 |\n|---|---|---|---|---|---|");
        let mut rows = Vec::new();
        for (c, n) in samples {
            let row: Vec<[u8; 3]> = levels.iter().map(|v| through(c, &format!(r#"{{"color":{{"{field}":{v}}}}}"#))).collect();
            println!("| {n} {} | {} |", hex(c), row.iter().map(|x| hex(*x)).collect::<Vec<_>>().join(" | "));
            rows.push(row);
        }
        swatch_png(&out.join(file), &rows, 56);
    }

    // ---- HSL: màu đại diện từng dải
    println!("\n## F. Màu đại diện từng dải HSL qua hue, sat, lum (hex sRGB)");
    let band_colors: [[u8; 3]; 8] = [[255, 0, 0], [255, 128, 0], [255, 255, 0], [0, 255, 0], [0, 255, 255], [0, 0, 255], [128, 0, 255], [255, 0, 255]];
    let mut rows = Vec::new();
    println!("| dải (màu gốc) | hue -100 | hue +100 | sat -100 | sat +100 | lum -100 | lum +100 |\n|---|---|---|---|---|---|---|");
    for (k, c) in band_colors.iter().enumerate() {
        let mut row = vec![*c];
        for (field, v) in [("hue", -100), ("hue", 100), ("sat", -100), ("sat", 100), ("lum", -100), ("lum", 100)] {
            row.push(through(*c, &format!(r#"{{"color":{{"hsl":{{"{}":{{"{field}":{v}}}}}}}}}"#, names[k])));
        }
        println!("| {} {} | {} |", names[k], hex(*c), row[1..].iter().map(|x| hex(*x)).collect::<Vec<_>>().join(" | "));
        rows.push(row);
    }
    swatch_png(&out.join("hsl_mau.png"), &rows, 48);

    // ---- grading: các mức xám qua bánh xe
    println!("\n## G. Xám qua grading (hex sRGB), mỗi bánh ở sat 100 (hoặc 60 cho ví dụ đầu)");
    let grays: [u8; 5] = [gray_of_l(0.15), gray_of_l(0.3), gray_of_l(0.5), gray_of_l(0.7), gray_of_l(0.9)];
    let defs: [(&str, String); 4] = [
        ("shadows hue 200 sat 60", r#"{"color":{"grade":{"shadows":{"hue":200,"sat":60}}}}"#.into()),
        ("highlights hue 40 sat 50", r#"{"color":{"grade":{"highlights":{"hue":40,"sat":50}}}}"#.into()),
        ("midtones hue 320 sat 40", r#"{"color":{"grade":{"midtones":{"hue":320,"sat":40}}}}"#.into()),
        ("split: shadows 250/80 + highlights 30/80", r#"{"color":{"grade":{"shadows":{"hue":250,"sat":80},"highlights":{"hue":30,"sat":80}}}}"#.into()),
    ];
    println!("| xám gốc | {} |", defs.iter().map(|d| d.0).collect::<Vec<_>>().join(" | "));
    println!("|---|{}", "---|".repeat(defs.len()));
    let mut rows = vec![grays.iter().map(|g| [*g, *g, *g]).collect::<Vec<_>>()];
    for (_, j) in &defs {
        rows.push(grays.iter().map(|g| through([*g, *g, *g], j)).collect());
    }
    for gi in 0..5 {
        let g = grays[gi];
        println!("| {} | {} |", hex([g, g, g]), defs.iter().map(|(_, j)| hex(through([g, g, g], j))).collect::<Vec<_>>().join(" | "));
    }
    // transposed for the image: mỗi hàng một cấu hình, mỗi cột một mức xám
    swatch_png(&out.join("grade_mau.png"), &rows, 56);
    println!("\nđã ghi ảnh mẫu vào {}", out.display());
}
