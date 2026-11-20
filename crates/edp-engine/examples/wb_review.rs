//! Công cụ duyệt cân bằng trắng tự động (spec GĐ2c mục 3.7): `.f32` của `edp-raw-cli` (tuyến tính Rec.2020) → `analyze` (EV chuẩn hóa và `estimate_wb`) →
//! so SÁNH `as_shot` với cân bằng trắng tự động, ở mức mốc (chỉ chuẩn hóa phơi sáng) và với một chủ đề → thu nhỏ trong không gian tuyến tính
//! (`edp_export::resize_linear`) → render GPU (đích sRGB) → PNG 8-bit. Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example wb_review -- <thư mục đích> <thư mục có <tên>.f32 và <tên>.json> [--names nef,arw,cr2,cr3,r6,white] [--theme neutral-muse] [--long-edge 1280]
//! Với mỗi ảnh `<tên>` ghi vào `<thư mục đích>/<tên>/`: `baseline_as_shot.png`, `baseline_auto.png`, `<chủ đề>_as_shot.png`, `<chủ đề>_auto.png` và hai Recipe `<chủ đề>_as_shot.recipe.json`,
//! `<chủ đề>_auto.recipe.json`; bảng ghép `contact_<tên>.png` (lưới 2 cột × 2 hàng, mỗi ô cạnh dài bằng nửa `--long-edge`; cột trái `as_shot`, cột phải tự động;
//! hàng trên mốc, hàng dưới chủ đề). `<thư mục đích>/report.json`: EV và ước lượng cân bằng trắng từng ảnh. Khi ước lượng không áp (`applied` false) hai cột giống hệt nhau.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::{ImageBuf, OutputSpace, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::Renderer;
use edp_export::*;
use edp_theme::{auto_edit, builtin_themes, WbSetting};
use serde_json::json;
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

/// Ghép bốn ảnh (đã mã hóa sRGB) vào lưới 2 cột × 2 hàng; mỗi ô là hình vuông `cell`, ảnh đặt giữa ô, nền xám đậm.
fn sheet(tiles: &[ImageBuf], cell: u32) -> ImageBuf {
    let (cols, rows) = (2u32, 2u32);
    let mut out = ImageBuf::zeros(cols * cell, rows * cell);
    for y in 0..out.height {
        for x in 0..out.width {
            out.set_pixel(x, y, [0.12, 0.12, 0.12]);
        }
    }
    for (i, t) in tiles.iter().enumerate() {
        let (ox, oy) = ((i as u32 % cols) * cell + (cell - t.width) / 2, (i as u32 / cols) * cell + (cell - t.height) / 2);
        for y in 0..t.height {
            for x in 0..t.width {
                out.set_pixel(ox + x, oy + y, t.pixel(x, y));
            }
        }
    }
    out
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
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
    let theme_auto = builtin_themes().expect("đọc 5 chủ đề có sẵn").into_iter().find(|t| t.id == theme_id).unwrap_or_else(|| panic!("không có chủ đề {theme_id}"));
    assert_eq!(theme_auto.normalize.wb, WbSetting::Auto, "chủ đề {theme_id} phải đặt normalize.wb = auto");
    let mut theme_as_shot = theme_auto.clone();
    theme_as_shot.normalize.wb = WbSetting::AsShot;
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let mut report = serde_json::Map::new();
    for name in &names {
        let dst = out.join(name);
        std::fs::create_dir_all(&dst).unwrap();
        let img = read_f32(&dir.join(format!("{name}.f32")));
        let long = img.width.max(img.height);
        let t = Instant::now();
        let analysis = analyze(&img, &NormalizeParams::default()).expect("analyze");
        let (ev, wb) = (analysis.exposure_ev, analysis.wb);
        let big = long_edge.min(long);
        let half = (long_edge / 2).min(long);
        let (big_img, half_img) = (resize_linear(&img, big).expect("resize"), resize_linear(&img, half).expect("resize"));
        let res_auto = auto_edit(&img, &theme_auto).unwrap_or_else(|e| panic!("{name}/{theme_id}: {e}"));
        let res_as_shot = auto_edit(&img, &theme_as_shot).unwrap_or_else(|e| panic!("{name}/{theme_id}: {e}"));
        let (iw, ih) = (img.width, img.height);
        drop(img);
        let base_as_shot = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev}}}}}"#)).unwrap();
        let base_auto = if wb.applied {
            Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev},"wb":{{"mode":"auto","kelvin":{},"tint":{}}}}}}}"#, wb.kelvin, wb.tint)).unwrap()
        } else {
            base_as_shot.clone()
        };
        let variants = [
            ("baseline_as_shot", &base_as_shot),
            ("baseline_auto", &base_auto),
            (&format!("{theme_id}_as_shot") as &str, &res_as_shot.recipe),
            (&format!("{theme_id}_auto") as &str, &res_auto.recipe),
        ];
        let mut tiles = Vec::new();
        for (label, recipe) in variants {
            std::fs::write(dst.join(format!("{label}.png")), png(&render(&mut r, recipe, &big_img, big as f64 / long as f64))).unwrap();
            if label.starts_with(&theme_id) {
                std::fs::write(dst.join(format!("{label}.recipe.json")), serde_json::to_string_pretty(recipe).unwrap()).unwrap();
            }
            tiles.push(render(&mut r, recipe, &half_img, half as f64 / long as f64));
        }
        std::fs::write(out.join(format!("contact_{name}.png")), png(&sheet(&tiles, half))).unwrap();
        println!(
            "{name}: nguồn {iw}x{ih}; EV {ev:+.4}; cân bằng trắng: {:?}, {} điểm trung tính ({:.2}%), nghiệm kelvin {:.0} tint {:+.1} (lệch {:+.1} mired); ghi vào Recipe: kelvin {:.0} tint {:+.1}{}; {:.1} s",
            wb.reason,
            wb.neutral_count,
            wb.neutral_fraction * 100.0,
            wb.raw_kelvin,
            wb.raw_tint,
            wb.cast_mired,
            wb.kelvin,
            wb.tint,
            if wb.clamped { " (đã kẹp)" } else { "" },
            t.elapsed().as_secs_f64()
        );
        report.insert(
            name.clone(),
            json!({
                "width": iw, "height": ih, "exposure_ev": ev, "theme": theme_id,
                "sheet_order": ["baseline_as_shot", "baseline_auto", format!("{theme_id}_as_shot"), format!("{theme_id}_auto")],
                "wb": {"applied": wb.applied, "clamped": wb.clamped, "reason": format!("{:?}", wb.reason), "kelvin": wb.kelvin, "tint": wb.tint, "raw_kelvin": wb.raw_kelvin,
                       "raw_tint": wb.raw_tint, "cast_mired": wb.cast_mired, "neutral_count": wb.neutral_count, "neutral_fraction": wb.neutral_fraction},
                "theme_notes": res_auto.notes,
            }),
        );
    }
    std::fs::write(out.join("report.json"), serde_json::to_string_pretty(&serde_json::Value::Object(report)).unwrap()).unwrap();
    println!("đã ghi {}", out.join("report.json").display());
}
