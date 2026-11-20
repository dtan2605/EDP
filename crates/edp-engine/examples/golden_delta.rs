//! So hai thư mục golden (cùng tên tệp): với mỗi ảnh thử, số tệp giống hệt, số tệp đổi, ΔE2000 tối đa và trung bình
//! của các tệp đổi. Dùng để ghi lại tác động của một thay đổi có chủ ý của engine (ví dụ gamut mapping, GĐ1b2).
//! Dùng: cargo run -p edp-engine --example golden_delta -- <thư mục cũ> <thư mục mới>
use edp_engine::testutil::{diff, parse_golden};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Default)]
struct Agg {
    same: usize,
    changed: usize,
    only_new: usize,
    max_de: f64,
    sum_mean_de: f64,
    max_level: u32,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let old = PathBuf::from(args.next().expect("cần thư mục golden cũ"));
    let new = PathBuf::from(args.next().expect("cần thư mục golden mới"));
    let mut per_image: BTreeMap<String, Agg> = BTreeMap::new();
    let mut names: Vec<String> = std::fs::read_dir(&new).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.ends_with(".edpg")).collect();
    names.sort();
    for name in names {
        let image = name.trim_end_matches(".edpg").split("__").nth(1).unwrap_or("?").to_string();
        let agg = per_image.entry(image).or_default();
        let newb = std::fs::read(new.join(&name)).unwrap();
        let oldb = match std::fs::read(old.join(&name)) {
            Ok(b) => b,
            Err(_) => {
                agg.only_new += 1;
                continue;
            }
        };
        if oldb == newb {
            agg.same += 1;
            continue;
        }
        let d = diff(&parse_golden(&oldb).unwrap(), &parse_golden(&newb).unwrap());
        agg.changed += 1;
        agg.max_de = agg.max_de.max(d.max_de2000);
        agg.sum_mean_de += d.mean_de2000;
        agg.max_level = agg.max_level.max(d.max_level8);
    }
    println!("{:<12} {:>8} {:>8} {:>9} {:>14} {:>14} {:>10}", "ảnh", "giống", "đổi", "chỉ mới", "ΔE2000 max", "ΔE2000 TB", "8-bit max");
    for (image, a) in &per_image {
        let mean = if a.changed > 0 { a.sum_mean_de / a.changed as f64 } else { 0.0 };
        println!("{image:<12} {:>8} {:>8} {:>9} {:>14.4} {:>14.4} {:>10}", a.same, a.changed, a.only_new, a.max_de, mean, a.max_level);
    }
}
