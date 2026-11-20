//! Công cụ đo `.cube` (spec GĐ1d2 mục 3.5): LUT 3D bake từ phần "look" của Recipe, áp lên ảnh nền, so với pipeline đầy đủ (phần toàn cục).
//! Dùng: cargo run --release -p edp-engine --example cube_check -- <thư mục .f32> <thư mục ra> <mã1,mã2,...> [--themes id1,id2,...] [--size 33] [--long-edge 1280]
//! Mỗi ảnh `<mã>.f32` (linear Rec.2020, kèm `<mã>.json` có width, height) và mỗi chủ đề: `auto_edit` trên ảnh đầy đủ, rồi thu nhỏ (`resize_linear`) và
//!   B = render(Recipe::base_only), L = bake_lut(Recipe::look_only), A = L áp (tetrahedral) lên B, R = render(Recipe gốc bỏ detail và layers); ΔE2000 giữa A và R từng điểm.
//! Điểm "bị kẹp" khi kênh lớn nhất của B ≥ 0,999 (giới hạn của định nghĩa này: spec mục 3.5). Ghi `<mã>.<chủ đề>.{cube,base.tif,ref.tif,lutapplied.tif}` (`lutapplied.tif` = A, để kiểm độc lập) và `results.json`.
//! Ảnh thật có thể chứa người: chỉ ghi số và tệp, không mở ảnh.
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::bake::bake_lut;
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::color::delta_e2000_srgb;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_theme::{auto_edit, builtin_themes};
use serde_json::json;
use std::path::{Path, PathBuf};

const CLIP: f32 = 0.999;

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn tiff(img: &ImageBuf) -> Vec<u8> {
    export(img, &ExportMeta::default(), &ExportOptions { format: Format::tiff16(), color_space: ColorSpace::Srgb }).expect("xuất TIFF")
}

fn stats(mut v: Vec<f64>) -> serde_json::Value {
    if v.is_empty() {
        return json!({"n": 0});
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    let at = |q: f64| v[((n - 1) as f64 * q).round() as usize];
    let over1 = v.iter().filter(|x| **x > 1.0).count() as f64 / n as f64;
    json!({"n": n, "mean": v.iter().sum::<f64>() / n as f64, "p95": at(0.95), "p99": at(0.99), "max": v[n - 1], "fraction_over_1": over1})
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("dùng: cube_check <thư mục .f32> <thư mục ra> <mã1,mã2,...> [--themes id1,id2,...] [--size 33] [--long-edge 1280]");
        std::process::exit(64);
    }
    let (dir, out) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]));
    let names: Vec<String> = args[2].split(',').map(|s| s.to_string()).collect();
    let opt = |k: &str| args.iter().position(|a| a == k).map(|i| args[i + 1].clone());
    let size: usize = opt("--size").map(|s| s.parse().expect("--size phải là số")).unwrap_or(33);
    let long_edge: u32 = opt("--long-edge").map(|s| s.parse().expect("--long-edge phải là số")).unwrap_or(1280);
    let all = builtin_themes().expect("đọc 5 chủ đề có sẵn");
    let themes: Vec<_> = match opt("--themes") {
        Some(l) => l.split(',').map(|id| all.iter().find(|t| t.id == id).unwrap_or_else(|| panic!("không có chủ đề {id}")).clone()).collect(),
        None => all.clone(),
    };
    std::fs::create_dir_all(&out).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let render = |r: &mut Renderer, recipe: &Recipe, img: &ImageBuf, scale: f64| pollster::block_on(r.render_with(recipe, None, img, RenderOpts { scale, output: OutputSpace::Srgb })).expect("render");
    let mut results = serde_json::Map::new();
    for name in &names {
        let full = read_f32(&dir.join(format!("{name}.f32")));
        let long = full.width.max(full.height);
        let n = long_edge.min(long);
        let small = resize_linear(&full, n).expect("resize");
        let scale = n as f64 / long as f64;
        for theme in &themes {
            let recipe = auto_edit(&full, theme).expect("auto_edit").recipe;
            let b = render(&mut r, &recipe.base_only(), &small, scale);
            let lut = pollster::block_on(bake_lut(&mut r, &recipe.look_only(), None, size)).expect("bake");
            let mut reference = recipe.clone();
            reference.detail = Default::default();
            reference.layers.clear();
            let rf = render(&mut r, &reference, &small, scale);
            let (mut keep, mut clip) = (Vec::new(), Vec::new());
            let mut applied = ImageBuf::zeros(b.width, b.height);
            for y in 0..b.height {
                for x in 0..b.width {
                    let (pb, pr) = (b.pixel(x, y), rf.pixel(x, y));
                    let a = lut.sample_tetra([pb[0] as f64, pb[1] as f64, pb[2] as f64]);
                    applied.set_pixel(x, y, [a[0] as f32, a[1] as f32, a[2] as f32]);
                    let de = delta_e2000_srgb(a, [pr[0] as f64, pr[1] as f64, pr[2] as f64]);
                    if pb[0].max(pb[1]).max(pb[2]) >= CLIP {
                        clip.push(de);
                    } else {
                        keep.push(de);
                    }
                }
            }
            let total = (keep.len() + clip.len()) as f64;
            let key = format!("{name}.{}", theme.id);
            let entry = json!({"size": size, "width": b.width, "height": b.height, "clipped_fraction": clip.len() as f64 / total, "not_clipped": stats(keep), "clipped": stats(clip)});
            println!("{key}: {entry}");
            results.insert(key.clone(), entry);
            std::fs::write(out.join(format!("{key}.cube")), lut.to_cube_text(&format!("EDP {} v{}", theme.id, theme.version))).unwrap();
            std::fs::write(out.join(format!("{key}.base.tif")), tiff(&b)).unwrap();
            std::fs::write(out.join(format!("{key}.ref.tif")), tiff(&rf)).unwrap();
            std::fs::write(out.join(format!("{key}.lutapplied.tif")), tiff(&applied)).unwrap();
        }
    }
    std::fs::write(out.join("results.json"), serde_json::to_string_pretty(&results).unwrap()).unwrap();
}
