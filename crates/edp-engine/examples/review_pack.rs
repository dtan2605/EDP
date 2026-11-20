//! Gói ảnh duyệt bằng mắt (spec GĐ1b2 mục 3.10): các phép màu (saturation, vibrance, HSL 8 dải, color grading) và gamut
//! mapping trên ảnh tổng hợp và ảnh RAW do chủ dự án chọn. Mỗi tệp PNG gồm 5 cột (các mức) và một hoặc nhiều hàng.
//! Dùng: cargo run --release -p edp-engine --example review_pack -- <thư mục đích> [--raw <tệp.f32>]...
//! Mỗi tệp .f32 (linear Rec.2020, RGB float32 xen kẽ) cần một tệp .json cùng tên chứa {"width":..,"height":..}
//! (do tools/raw-bridge/raw_to_f32.py sinh ra). Kết quả là PNG 8-bit sRGB và README.md mô tả cột và hàng.
use edp_core::recipe::Hsl;
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::params;
use edp_engine::reference;
use edp_engine::testutil::{chart24, gradient, gray_ramp, sat_grid};
use edp_engine::Renderer;
use std::path::{Path, PathBuf};

struct Row {
    label: String,
    json: Box<dyn Fn(usize) -> String>,
    /// Dựng bằng bản tham chiếu CPU với phép cắt từng kênh cũ thay cho gamut mapping (chỉ để so sánh).
    old_clip: bool,
}

struct Spec {
    name: String,
    title: String,
    labels: [String; 5],
    rows: Vec<Row>,
}

const SLIDERS: [f64; 5] = [-100.0, -50.0, 0.0, 50.0, 100.0];
const SLIDER_LABELS: [&str; 5] = ["-100", "-50", "0", "+50", "+100"];
const SAT_LEVELS: [f64; 5] = [0.0, 25.0, 50.0, 75.0, 100.0];
const BALANCE_LEVELS: [f64; 5] = [-100.0, -50.0, 0.0, 50.0, 100.0];
const CONTRAST_LEVELS: [f64; 5] = [0.0, 25.0, 50.0, 75.0, 100.0];

fn labels(l: [&str; 5]) -> [String; 5] {
    l.map(|s| s.to_string())
}

fn row(label: &str, json: impl Fn(usize) -> String + 'static, old_clip: bool) -> Row {
    Row { label: label.to_string(), json: Box::new(json), old_clip }
}

fn specs() -> Vec<Spec> {
    let mut v = vec![
        Spec {
            name: "saturation".into(),
            title: "Saturation".into(),
            labels: labels(SLIDER_LABELS),
            rows: vec![row("saturation", |i| format!(r#"{{"color":{{"saturation":{}}}}}"#, SLIDERS[i]), false)],
        },
        Spec {
            name: "vibrance".into(),
            title: "Vibrance (bảo vệ màu đã bão hòa và dải hue da)".into(),
            labels: labels(SLIDER_LABELS),
            rows: vec![row("vibrance", |i| format!(r#"{{"color":{{"vibrance":{}}}}}"#, SLIDERS[i]), false)],
        },
    ];
    for (band, _) in Hsl::default().bands() {
        let make = |field: &'static str| move |i: usize| format!(r#"{{"color":{{"hsl":{{"{band}":{{"{field}":{}}}}}}}}}"#, SLIDERS[i]);
        v.push(Spec {
            name: format!("hsl_{band}"),
            title: format!("HSL dải {band}: hàng trên hue, giữa sat, dưới lum"),
            labels: labels(SLIDER_LABELS),
            rows: vec![row("hue", make("hue"), false), row("sat", make("sat"), false), row("lum", make("lum"), false)],
        });
    }
    for zone in ["shadows", "midtones", "highlights"] {
        let make = move |hue: f64| move |i: usize| format!(r#"{{"color":{{"grade":{{"{zone}":{{"hue":{hue},"sat":{}}}}}}}}}"#, SAT_LEVELS[i]);
        v.push(Spec {
            name: format!("grade_{zone}"),
            title: format!("Grading bánh {zone}: cột là sat 0 đến 100; hàng là hue 30, 120, 210, 300 độ"),
            labels: labels(["0", "25", "50", "75", "100"]),
            rows: vec![row("hue 30", make(30.0), false), row("hue 120", make(120.0), false), row("hue 210", make(210.0), false), row("hue 300", make(300.0), false)],
        });
    }
    v.push(Spec {
        name: "grade_balance".into(),
        title: "Grading: balance từ -100 đến +100; shadows hue 250 sat 80, highlights hue 30 sat 80; hàng là blending 0, 50, 100".into(),
        labels: labels(SLIDER_LABELS),
        rows: [0.0, 50.0, 100.0]
            .into_iter()
            .map(|bl| {
                row(
                    &format!("blending {bl}"),
                    move |i| format!(r#"{{"color":{{"grade":{{"shadows":{{"hue":250,"sat":80}},"highlights":{{"hue":30,"sat":80}},"blending":{bl},"balance":{}}}}}}}"#, BALANCE_LEVELS[i]),
                    false,
                )
            })
            .collect(),
    });
    v.push(Spec {
        name: "gamut".into(),
        title: "Gamut mapping khi contrast tăng dần (cột 0 đến +100): hàng trên cắt từng kênh (cũ), hàng dưới Ottosson adaptive L0 (mới)".into(),
        labels: labels(["0", "+25", "+50", "+75", "+100"]),
        rows: vec![
            row("cắt từng kênh (cũ)", |i| format!(r#"{{"tone":{{"contrast":{}}}}}"#, CONTRAST_LEVELS[i]), true),
            row("gamut mapping (mới)", |i| format!(r#"{{"tone":{{"contrast":{}}}}}"#, CONTRAST_LEVELS[i]), false),
        ],
    });
    v
}

fn to_rgb8(img: &ImageBuf) -> Vec<u8> {
    img.data.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect()
}

fn write_png(path: &Path, w: u32, h: u32, rgb8: &[u8]) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut enc = png::Encoder::new(file, w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgb8).unwrap();
}

fn read_raw_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu tệp .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap();
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out_dir = PathBuf::from(args.next().expect("cần thư mục đích"));
    let mut sources: Vec<(String, ImageBuf)> = vec![
        ("gray_ramp".into(), gray_ramp(512, 64)),
        ("gradient".into(), gradient(384, 256)),
        ("chart24".into(), chart24(48)),
        ("sat_grid".into(), sat_grid(24)),
    ];
    while let Some(a) = args.next() {
        assert_eq!(a, "--raw", "tham số không biết: {a}");
        let p = PathBuf::from(args.next().expect("--raw cần đường dẫn"));
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        sources.push((format!("raw_{name}"), read_raw_f32(&p)));
    }
    std::fs::create_dir_all(&out_dir).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let gap = 8u32;
    let mut index = Vec::new();
    for (sname, img) in &sources {
        for spec in specs() {
            let (cw, ch) = (img.width, img.height);
            let nrows = spec.rows.len() as u32;
            let (w, h) = (5 * cw + 6 * gap, nrows * ch + (nrows + 1) * gap);
            let mut canvas = vec![32u8; (w * h * 3) as usize];
            for (ri, rw) in spec.rows.iter().enumerate() {
                for ci in 0..5 {
                    let recipe = Recipe::from_json(&(rw.json)(ci)).unwrap();
                    let out = if rw.old_clip {
                        reference::render_old_clip(&recipe, None, &img.quantize_f16()).unwrap()
                    } else {
                        pollster::block_on(r.render(&recipe, None, img)).unwrap()
                    };
                    let px = to_rgb8(&out);
                    let (x0, y0) = (gap + ci as u32 * (cw + gap), gap + ri as u32 * (ch + gap));
                    for y in 0..ch {
                        let src = (y * cw * 3) as usize;
                        let dst = (((y0 + y) * w + x0) * 3) as usize;
                        canvas[dst..dst + (cw * 3) as usize].copy_from_slice(&px[src..src + (cw * 3) as usize]);
                    }
                }
            }
            let file = format!("{sname}__{}.png", spec.name);
            write_png(&out_dir.join(&file), w, h, &canvas);
            index.push((file, spec.title.clone(), spec.labels.join(" | "), spec.rows.iter().map(|r| r.label.clone()).collect::<Vec<_>>().join(" / ")));
        }
    }
    let mut md = String::from("# Gói ảnh duyệt bằng mắt GĐ1b2\n\n");
    md.push_str("Mỗi tệp PNG là một nhóm thanh trên một ảnh nguồn. Năm cột là năm mức theo thứ tự trái sang phải (nhãn dưới đây); các hàng theo thứ tự từ trên xuống (nhãn dưới đây). ");
    md.push_str("Ảnh nguồn: `gray_ramp`, `gradient`, `chart24`, `sat_grid` (216 màu bão hòa và HDR, nhiều màu ngoài gam sRGB) là ảnh tổng hợp; `raw_*` là ảnh RAW do chủ dự án chọn (đã thu nhỏ). ");
    md.push_str("Cột giữa của thanh có giá trị 0 luôn là ảnh gốc. Tệp `*__gamut.png` so cách cắt từng kênh cũ với gamut mapping mới.\n\n");
    md.push_str("## Tham số thẩm mỹ đang dùng (đề xuất, chỉnh theo mắt chủ dự án; `crates/edp-engine/src/params.rs`)\n\n");
    md.push_str(&format!("- Cổng chroma gần xám: {}\n", params::COLOR_GATE_C));
    md.push_str(&format!(
        "- Vibrance: tác động giảm dần từ chroma {} đến {}; bảo vệ hue da quanh {} độ (nửa rộng {} độ, giảm tối đa {})\n",
        params::VIB_C_LO,
        params::VIB_C_HI,
        params::VIB_SKIN_HUE,
        params::VIB_SKIN_HALF,
        params::VIB_SKIN_PROTECT
    ));
    md.push_str(&format!("- HSL: tâm 8 dải (độ OkLCh) {:?}; hue ±100 dịch ±{} độ; lum ±100 nhân L với 1 ± {}\n", params::HSL_CENTERS, params::HSL_HUE_RANGE, params::HSL_LUM_GAIN));
    md.push_str(&format!(
        "- Grading: ranh giới ở L = 0,5 dịch {} theo balance, lệch ±{}; độ rộng {} đến {} theo blending; sat 100 cộng chroma {}; lum ±100 cộng ±{} vào L\n",
        params::GRADE_BALANCE_RANGE,
        params::GRADE_SPREAD,
        params::GRADE_WIDTH_MIN,
        params::GRADE_WIDTH_MAX,
        params::GRADE_MAX_CHROMA,
        params::GRADE_LUM_RANGE
    ));
    md.push_str("- Gamut mapping: Ottosson adaptive L0 = 0,5, alpha 0,05, đích sRGB (`crates/edp-engine/src/reference/gamut.rs`)\n\n");
    md.push_str("## Danh sách tệp\n\n");
    for (file, title, cols, rows) in &index {
        md.push_str(&format!("- `{file}`: {title}; cột: {cols}; hàng: {rows}\n"));
    }
    std::fs::write(out_dir.join("README.md"), md).unwrap();
    println!("đã ghi {} ảnh và README.md vào {}", index.len(), out_dir.display());
}
