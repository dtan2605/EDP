//! Công cụ duyệt tỷ lệ da (spec GĐ2d mục 3.5): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → `analyze` (EV chuẩn hóa) → `edp-mask` (`skin_fraction`, bản đồ lớp) →
//! `auto_edit` không có và có `skin_fraction` cho một chủ đề → thu nhỏ trong không gian tuyến tính (`edp_export::resize_linear`) → render GPU (đích sRGB) → PNG 8-bit.
//! Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example skin_review -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> <tệp model .onnx> [--names nef,arw,cr2,cr3,r6,white] [--theme neutral-muse] [--long-edge 1280]
//! Với mỗi ảnh `<tên>` ghi bảng ghép `<thư mục đích>/contact_<tên>.png` (lưới 3 cột × 1 hàng, mỗi ô cạnh dài bằng nửa `--long-edge`; thứ tự: chủ đề KHÔNG có `skin_fraction`,
//! chủ đề CÓ `skin_fraction`, ảnh sau cùng với vùng da tô hồng 40% từ bản đồ lớp 256 × 256) và `<tên>/<chủ đề>_no_skin.recipe.json`, `<tên>/<chủ đề>_skin.recipe.json`.
//! `<thư mục đích>/report.json`: EV, `skin_fraction`, trạng thái luật `protect-skin`, ghi chú, thời gian suy luận.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_mask::{SkinModel, INPUT_SIZE, SKIN_CLASSES};
use edp_theme::{auto_edit, auto_edit_with_skin, builtin_themes, RuleStatus};
use serde_json::json;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).expect("không đọc được .f32").chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn render(r: &mut Renderer, recipe: &Recipe, small: &ImageBuf, scale: f64) -> ImageBuf {
    pollster::block_on(r.render_with(recipe, None, small, RenderOpts { scale, output: OutputSpace::Srgb })).expect("render")
}

fn png(img: &ImageBuf) -> Vec<u8> {
    export(img, &ExportMeta::default(), &ExportOptions { format: Format::png(PngDepth::Eight), color_space: ColorSpace::Srgb }).expect("xuất PNG")
}

/// Tô hồng 40% các pixel có ô lớp (kéo giãn 256 × 256 về cỡ ảnh) thuộc lớp da.
fn overlay(tile: &ImageBuf, class_map: &[u8]) -> ImageBuf {
    let mut out = tile.clone();
    for y in 0..tile.height {
        for x in 0..tile.width {
            let (cx, cy) = ((x as usize * INPUT_SIZE) / tile.width as usize, (y as usize * INPUT_SIZE) / tile.height as usize);
            if SKIN_CLASSES.contains(&class_map[cy * INPUT_SIZE + cx]) {
                let p = tile.pixel(x, y);
                let pink = [1.0f32, 0.2, 0.6];
                out.set_pixel(x, y, [0, 1, 2].map(|c| 0.6 * p[c] + 0.4 * pink[c]));
            }
        }
    }
    out
}

/// Ghép các ảnh (đã mã hóa sRGB) vào lưới 3 cột × 1 hàng; mỗi ô là hình vuông `cell`, ảnh đặt giữa ô, nền xám đậm.
fn sheet(tiles: &[ImageBuf], cell: u32) -> ImageBuf {
    let cols = 3u32;
    let mut out = ImageBuf::zeros(cols * cell, cell);
    for y in 0..out.height {
        for x in 0..out.width {
            out.set_pixel(x, y, [0.12, 0.12, 0.12]);
        }
    }
    for (i, t) in tiles.iter().enumerate() {
        let (ox, oy) = (i as u32 * cell + (cell - t.width) / 2, (cell - t.height) / 2);
        for y in 0..t.height {
            for x in 0..t.width {
                out.set_pixel(ox + x, oy + y, t.pixel(x, y));
            }
        }
    }
    out
}

fn status_json(s: &RuleStatus) -> serde_json::Value {
    match s {
        RuleStatus::Applied => json!("applied"),
        RuleStatus::NotMatched => json!("not_matched"),
        RuleStatus::Skipped(why) => json!({"skipped": why}),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    let model_path = PathBuf::from(args.next().expect("cần tệp model .onnx"));
    let mut names: Vec<String> = ["nef", "arw", "cr2", "cr3", "r6", "white"].iter().map(|s| s.to_string()).collect();
    let mut theme_id = "neutral-muse".to_string();
    let mut long_edge = 1280u32;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = args.next().expect("thiếu danh sách tên").split(',').map(|s| s.to_string()).collect(),
            "--theme" => theme_id = args.next().expect("thiếu id chủ đề"),
            "--long-edge" => long_edge = args.next().expect("thiếu số").parse().expect("--long-edge phải là số"),
            other => panic!("tham số lạ: {other}"),
        }
    }
    let theme = builtin_themes().expect("đọc 5 chủ đề có sẵn").into_iter().find(|t| t.id == theme_id).unwrap_or_else(|| panic!("không có chủ đề {theme_id}"));
    let t_load = Instant::now();
    let model = SkinModel::load(&model_path).expect("nạp model da");
    println!("nạp model: {:.2} s", t_load.elapsed().as_secs_f64());
    std::fs::create_dir_all(&out).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let mut report = serde_json::Map::new();
    for name in &names {
        let dst = out.join(name);
        std::fs::create_dir_all(&dst).unwrap();
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let long = img.width.max(img.height);
        let half = (long_edge / 2).min(long);
        let half_img = resize_linear(&img, half).expect("resize");
        let ev = analyze(&img, &NormalizeParams { mid_gray_luma: theme.normalize.targets.mid_gray_luma, ..NormalizeParams::default() }).expect("analyze").exposure_ev;
        let infer = Instant::now();
        let class_map: RefCell<Vec<u8>> = RefCell::new(Vec::new());
        let with = auto_edit_with_skin(&img, &theme, |i, e| {
            let est = model.estimate(i, e).map_err(|x| x.to_string())?;
            *class_map.borrow_mut() = est.class_map.clone();
            Ok(est.skin_fraction)
        })
        .unwrap_or_else(|e| panic!("{name}/{theme_id}: {e}"));
        let infer_s = infer.elapsed().as_secs_f64();
        let without = auto_edit(&img, &theme).unwrap_or_else(|e| panic!("{name}/{theme_id}: {e}"));
        let (iw, ih) = (img.width, img.height);
        drop(img);
        std::fs::write(dst.join(format!("{theme_id}_no_skin.recipe.json")), serde_json::to_string_pretty(&without.recipe).unwrap()).unwrap();
        std::fs::write(dst.join(format!("{theme_id}_skin.recipe.json")), serde_json::to_string_pretty(&with.recipe).unwrap()).unwrap();
        let scale = half as f64 / long as f64;
        let t_without = render(&mut r, &without.recipe, &half_img, scale);
        let t_with = render(&mut r, &with.recipe, &half_img, scale);
        let t_overlay = overlay(&t_with, &class_map.borrow());
        std::fs::write(out.join(format!("contact_{name}.png")), png(&sheet(&[t_without, t_with, t_overlay], half))).unwrap();
        let skin = with.analysis.skin_fraction;
        let protect = with.rules.iter().find(|o| o.id == "protect-skin").map(|o| o.status.clone());
        println!(
            "{name}: nguồn {iw}x{ih}; EV {ev:+.4}; skin_fraction {}; protect-skin {:?}; recipe orange.sat {:+.2} (không skin) và {:+.2} (có skin); tách và suy luận {infer_s:.2} s",
            skin.map_or("vắng".to_string(), |f| format!("{f:.4}")),
            protect,
            without.recipe.color.hsl.orange.sat,
            with.recipe.color.hsl.orange.sat
        );
        report.insert(
            name.clone(),
            json!({
                "width": iw, "height": ih, "exposure_ev": ev, "theme": theme_id,
                "sheet_order": ["no_skin", "skin", "skin_overlay"],
                "skin_fraction": skin,
                "protect_skin": protect.as_ref().map(status_json),
                "orange_sat_no_skin": without.recipe.color.hsl.orange.sat,
                "orange_sat_skin": with.recipe.color.hsl.orange.sat,
                "notes": with.notes,
                "estimate_seconds": infer_s,
            }),
        );
    }
    std::fs::write(out.join("report.json"), serde_json::to_string_pretty(&serde_json::Value::Object(report)).unwrap()).unwrap();
    println!("đã ghi {}", out.join("report.json").display());
}
