//! Phiên làm việc và xử lý từng ảnh (spec GĐ2e mục 3.1, 3.2): giải mã trong tiến trình con, phân tích và áp chủ đề, render nguyên độ phân giải theo tile,
//! xuất nhiều định dạng, bản xem trước, Recipe và báo cáo. Chỉ native; cần GPU NVIDIA qua Vulkan (ADR-009).
use crate::cube::{clipped_fraction, cube_groups, CubeInfo};
use crate::options::{extension, format_name, output_path, stem_of};
use crate::report::{build_report, OutputInfo, PreviewInfo, Status, SummaryRow, Timings};
use edp_core::{ImageBuf, LayerMasks, Recipe};
use edp_engine::bake::bake_lut;
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{render_for_measure, shrink_for_measure, RenderOpts, MEASURE_LONG_EDGE};
use edp_engine::Renderer;
use edp_export::{export, resize_linear, Chroma, ColorSpace, ExportMeta, ExportOptions, Format, Gps};
use edp_mask::SkinModel;
use edp_raw::{decode_isolated, DecodeOptions, HighlightMode, Limits, RawInfo};
use edp_theme::{adapt, auto_edit, auto_edit_adaptive, auto_edit_with_skin, auto_edit_with_subject, AdaptReport, Theme, ThemeResult};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Tên tệp model tỷ lệ da trong thư mục model.
pub const MODEL_FILE: &str = "selfie_multiclass_256x256.onnx";
/// Bản xem trước: JPEG sRGB, chất lượng 85, 4:4:4, không progressive.
pub const PREVIEW_FORMAT: Format = Format::Jpeg { quality: 85, chroma: Chroma::C444, progressive: false };

#[derive(Debug, Clone, PartialEq)]
pub enum AutoError {
    Gpu(String),
    Model(String),
    Io(String),
}

impl std::fmt::Display for AutoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AutoError::Gpu(s) => write!(f, "không khởi tạo được GPU NVIDIA qua Vulkan: {s}"),
            AutoError::Model(s) => write!(f, "không nạp được model tỷ lệ da: {s}"),
            AutoError::Io(s) => write!(f, "lỗi tệp: {s}"),
        }
    }
}

impl std::error::Error for AutoError {}

pub struct SessionOptions {
    pub raw_cli: PathBuf,
    /// `None` = không dùng model da.
    pub models_dir: Option<PathBuf>,
    /// `true` thì nạp model lỗi là lỗi của phiên; `false` thì chạy tiếp không có `skin_fraction` và ghi chú.
    pub models_required: bool,
    pub tmp_dir: PathBuf,
}

pub struct Session {
    renderer: Renderer,
    skin: Option<SkinModel>,
    skin_note: Option<String>,
    raw_cli: PathBuf,
    tmp_dir: PathBuf,
}

pub struct Job {
    pub theme: Theme,
    pub out_dir: PathBuf,
    /// ít nhất một, đuôi tệp khác nhau (đã kiểm ở `parse_formats`)
    pub formats: Vec<Format>,
    pub space: ColorSpace,
    pub preview_long_edge: Option<u32>,
    pub with_baseline: bool,
    pub overwrite: bool,
    pub use_skin: bool,
    /// Thêm lớp vùng tự động theo `theme.subject` khi có model da (GĐ2g).
    pub use_layers: bool,
    /// Chỉnh thích ứng theo `target` của chủ đề (GĐ1d17); `false` là `--no-adapt`.
    pub use_adapt: bool,
    /// `Some(kích thước LUT)`: xuất thêm `.cube` và ảnh nền `.base.tif` (GĐ1d2).
    pub cube: Option<usize>,
    pub highlight: HighlightMode,
    pub tile: u32,
    pub limits: Limits,
}

pub struct Outcome {
    pub status: Status,
    pub stem: String,
    /// nội dung `report.json`
    pub report: Value,
    pub files: Vec<PathBuf>,
    pub summary: SummaryRow,
}

struct Fail {
    code: String,
    detail: String,
}

fn fail(code: &str, detail: impl ToString) -> Fail {
    Fail { code: code.to_string(), detail: detail.to_string() }
}

#[derive(Default)]
struct State {
    timings: Timings,
    source: Option<RawInfo>,
    peak: Option<u64>,
    theme_result: Option<ThemeResult>,
    /// Báo cáo chỉnh thích ứng; `None` khi `--no-adapt` hoặc ảnh lỗi trước bước phân tích.
    adapt: Option<AdaptReport>,
    outputs: Vec<OutputInfo>,
    preview: Option<PreviewInfo>,
    baseline: Option<PreviewInfo>,
    cube: Option<CubeInfo>,
    files: Vec<PathBuf>,
}

/// Mọi tệp mà một lần xử lý sẽ ghi cho `stem` (định dạng đã chọn, Recipe, báo cáo, bản xem trước, bản "trước").
pub fn planned_outputs(job: &Job, stem: &str) -> Vec<PathBuf> {
    let t = &job.theme.id;
    let mut v: Vec<PathBuf> = job.formats.iter().map(|f| output_path(&job.out_dir, stem, t, extension(f))).collect();
    if job.cube.is_some() {
        v.push(output_path(&job.out_dir, stem, t, "cube"));
        v.push(output_path(&job.out_dir, stem, t, "base.tif"));
    }
    v.push(output_path(&job.out_dir, stem, t, "recipe.json"));
    v.push(output_path(&job.out_dir, stem, t, "report.json"));
    if job.preview_long_edge.is_some() {
        v.push(output_path(&job.out_dir, stem, t, "preview.jpg"));
        if job.with_baseline {
            v.push(output_path(&job.out_dir, stem, t, "baseline.preview.jpg"));
        }
    }
    v
}

pub(crate) fn export_meta(i: &RawInfo) -> ExportMeta {
    ExportMeta {
        make: i.make.clone(),
        model: i.model.clone(),
        iso: i.iso,
        shutter_s: i.shutter_s,
        aperture: i.aperture,
        focal_length_mm: i.focal_length_mm,
        capture_time_unix: i.capture_time_unix,
        gps: i.gps.as_ref().map(|g| Gps { latitude: g.latitude, latitude_ref: g.latitude_ref, longitude: g.longitude, longitude_ref: g.longitude_ref, altitude: g.altitude }),
    }
}

pub(crate) fn read_f32_image(path: &Path, w: u32, h: u32) -> Result<ImageBuf, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data)
}

impl Session {
    /// Khởi tạo GPU và nạp model da một lần.
    pub fn new(o: &SessionOptions) -> Result<Session, AutoError> {
        let renderer = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).map_err(AutoError::Gpu)?;
        let (skin, skin_note) = match &o.models_dir {
            None => (None, None),
            Some(dir) => {
                let p = dir.join(MODEL_FILE);
                match SkinModel::load(&p) {
                    Ok(m) => (Some(m), None),
                    Err(e) if o.models_required => return Err(AutoError::Model(format!("{}: {e}", p.display()))),
                    Err(e) => (None, Some(format!("model da không nạp được ({e}); không có skin_fraction"))),
                }
            }
        };
        std::fs::create_dir_all(&o.tmp_dir).map_err(|e| AutoError::Io(format!("{}: {e}", o.tmp_dir.display())))?;
        Ok(Session { renderer, skin, skin_note, raw_cli: o.raw_cli.clone(), tmp_dir: o.tmp_dir.clone() })
    }

    /// `true` nếu phiên có model da.
    pub fn has_skin_model(&self) -> bool {
        self.skin.is_some()
    }

    /// Xử lý một ảnh; không panic (panic bên trong thành `Failed` với mã `AUTO_PANIC`).
    pub fn process(&mut self, input: &Path, job: &Job) -> Outcome {
        let total = Instant::now();
        let stem = stem_of(input);
        if !job.overwrite && planned_outputs(job, &stem).iter().any(|p| p.exists()) {
            let summary = SummaryRow {
                stem: stem.clone(),
                status: Status::SkippedExists,
                error_code: String::new(),
                formats: job.formats.iter().map(format_name).collect::<Vec<_>>().join(";"),
                width: 0,
                height: 0,
                skin_fraction: None,
                exposure_ev: None,
                wb_applied: None,
                total_seconds: 0.0,
                layers: String::new(),
                cube: String::new(),
            };
            return Outcome { status: Status::SkippedExists, stem, report: json!({"status": "skipped_exists"}), files: Vec::new(), summary };
        }
        let mut st = State::default();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run(input, &stem, job, &mut st)));
        let result = match r {
            Ok(r) => r,
            Err(p) => {
                let msg = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_else(|| "panic không rõ".to_string());
                Err(fail("AUTO_PANIC", msg))
            }
        };
        st.timings.total = total.elapsed().as_secs_f64();
        self.finish(&stem, job, st, result)
    }

    fn run(&mut self, input: &Path, stem: &str, job: &Job, st: &mut State) -> Result<(), Fail> {
        std::fs::create_dir_all(&job.out_dir).map_err(|e| fail("AUTO_IO", format!("{}: {e}", job.out_dir.display())))?;
        // 1. giải mã trong tiến trình con có giới hạn
        let t = Instant::now();
        let iso = decode_isolated(&self.raw_cli, input, &self.tmp_dir, &DecodeOptions::default().with_highlight(job.highlight), &job.limits)
            .map_err(|e| fail(e.code().unwrap_or("AUTO_IO"), e))?;
        st.peak = iso.peak_memory_bytes.into();
        st.source = Some(iso.info.clone());
        let read = read_f32_image(&iso.f32_path, iso.info.width, iso.info.height);
        let _ = std::fs::remove_file(&iso.f32_path);
        let _ = std::fs::remove_file(&iso.json_path);
        let image = read.map_err(|d| fail("AUTO_IO", d))?;
        st.timings.decode = t.elapsed().as_secs_f64();
        let info = iso.info;
        // 2. phân tích và chủ đề (tỷ lệ da nếu có model), rồi chỉnh thích ứng theo `target` (GĐ1d17) đo trên bản thu nhỏ bằng engine CPU
        let t = Instant::now();
        let small = shrink_for_measure(&image, MEASURE_LONG_EDGE);
        let long = image.width.max(image.height);
        let mut measure = |r: &Recipe, m: &LayerMasks| render_for_measure(r, &small, long, m);
        let use_model = job.use_skin && self.skin.is_some();
        let mut adapt_report: Option<AdaptReport> = None;
        let mut tr = if use_model && job.use_layers && job.use_adapt {
            let m = self.skin.as_ref().expect("đã kiểm có model");
            auto_edit_adaptive(&image, &job.theme, |i, ev| m.estimate_masks(i, ev).map(|(e, masks)| (e.skin_fraction, masks)).map_err(|e| e.to_string()), &mut measure)
                .map(|(t, r)| {
                    adapt_report = Some(r);
                    t
                })
        } else if use_model && job.use_layers {
            let m = self.skin.as_ref().expect("đã kiểm có model");
            auto_edit_with_subject(&image, &job.theme, |i, ev| m.estimate_masks(i, ev).map(|(e, masks)| (e.skin_fraction, masks)).map_err(|e| e.to_string()))
        } else if use_model {
            let m = self.skin.as_ref().expect("đã kiểm có model");
            auto_edit_with_skin(&image, &job.theme, |i, ev| m.estimate(i, ev).map(|e| e.skin_fraction).map_err(|e| e.to_string()))
        } else {
            auto_edit(&image, &job.theme)
        }
        .map_err(|e| fail("AUTO_ANALYZE", e))?;
        // các nhánh không có mặt nạ da/nền: chỉnh thích ứng ở đây (không có lớp `subject` để áp lại)
        if job.use_adapt && adapt_report.is_none() {
            adapt_report = Some(adapt(&mut tr, &job.theme, &image, None, &mut measure).map_err(|e| fail("AUTO_ANALYZE", e))?);
        }
        if job.use_skin && !use_model {
            if let Some(n) = &self.skin_note {
                tr.notes.push(n.clone());
            }
        }
        st.timings.analyze = t.elapsed().as_secs_f64();
        let recipe = tr.recipe.clone();
        let masks = tr.masks.clone();
        let ev = tr.analysis.exposure_ev;
        st.theme_result = Some(tr);
        st.adapt = adapt_report;
        let recipe_path = output_path(&job.out_dir, stem, &job.theme.id, "recipe.json");
        std::fs::write(&recipe_path, serde_json::to_string_pretty(&recipe).map_err(|e| fail("AUTO_IO", e))?).map_err(|e| fail("AUTO_IO", e))?;
        st.files.push(recipe_path);
        // 3. render nguyên độ phân giải theo tile rồi xuất từng định dạng
        let meta = export_meta(&info);
        let t = Instant::now();
        let rendered = pollster::block_on(self.renderer.render_tiled_with_masks(&recipe, None, &image, job.tile, job.tile, RenderOpts { scale: 1.0, output: job.space }, &masks)).map_err(|e| fail("AUTO_RENDER", e))?;
        st.timings.render = t.elapsed().as_secs_f64();
        let t = Instant::now();
        for f in &job.formats {
            let bytes = export(&rendered, &meta, &ExportOptions { format: *f, color_space: job.space }).map_err(|e| fail(e.code(), e))?;
            let path = output_path(&job.out_dir, stem, &job.theme.id, extension(f));
            std::fs::write(&path, &bytes).map_err(|e| fail("AUTO_IO", format!("{}: {e}", path.display())))?;
            st.outputs.push(OutputInfo {
                format: format_name(f).to_string(),
                color_space: job.space.name().to_string(),
                width: rendered.width,
                height: rendered.height,
                bytes: bytes.len() as u64,
                file: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            });
            st.files.push(path);
        }
        drop(rendered);
        // 3b. .cube và ảnh nền (GĐ1d2)
        if let Some(size) = job.cube {
            let info = self.write_cube(&image, &recipe, size, job, stem, &meta, &mut st.files)?;
            st.cube = Some(info);
        }
        st.timings.export = t.elapsed().as_secs_f64();
        // 4. bản xem trước (và bản "trước")
        if let Some(n) = job.preview_long_edge {
            let t = Instant::now();
            let long = image.width.max(image.height);
            let n = n.min(long);
            let small = resize_linear(&image, n).map_err(|e| fail("AUTO_PREVIEW", e))?;
            let scale = n as f64 / long as f64;
            let p = output_path(&job.out_dir, stem, &job.theme.id, "preview.jpg");
            st.preview = Some(self.render_preview(&recipe, &small, scale, &meta, &p, &masks)?);
            st.files.push(p);
            if job.with_baseline {
                let base = Recipe::from_json(&format!(r#"{{"base":{{"exposure":{ev}}}}}"#)).map_err(|e| fail("AUTO_PREVIEW", e))?;
                let p = output_path(&job.out_dir, stem, &job.theme.id, "baseline.preview.jpg");
                st.baseline = Some(self.render_preview(&base, &small, scale, &meta, &p, &LayerMasks::new())?);
                st.files.push(p);
            }
            st.timings.preview = t.elapsed().as_secs_f64();
        }
        drop(image);
        Ok(())
    }

    /// Ảnh nền (chỉ phơi sáng và cân bằng trắng, luôn sRGB, TIFF 16-bit) và LUT 3D của phần look (spec GĐ1d2 mục 3.2 đến 3.4).
    #[allow(clippy::too_many_arguments)]
    fn write_cube(&mut self, image: &ImageBuf, recipe: &Recipe, size: usize, job: &Job, stem: &str, meta: &ExportMeta, files: &mut Vec<PathBuf>) -> Result<CubeInfo, Fail> {
        let base = pollster::block_on(self.renderer.render_tiled_with(&recipe.base_only(), None, image, job.tile, job.tile, RenderOpts { scale: 1.0, output: ColorSpace::Srgb })).map_err(|e| fail("AUTO_CUBE", e))?;
        let clipped = clipped_fraction(&base);
        let bytes = export(&base, meta, &ExportOptions { format: Format::tiff16(), color_space: ColorSpace::Srgb }).map_err(|e| fail(e.code(), e))?;
        drop(base);
        let base_path = output_path(&job.out_dir, stem, &job.theme.id, "base.tif");
        std::fs::write(&base_path, &bytes).map_err(|e| fail("AUTO_IO", format!("{}: {e}", base_path.display())))?;
        files.push(base_path.clone());
        let lut = pollster::block_on(bake_lut(&mut self.renderer, &recipe.look_only(), None, size)).map_err(|e| fail("AUTO_CUBE", e))?;
        let cube_path = output_path(&job.out_dir, stem, &job.theme.id, "cube");
        std::fs::write(&cube_path, lut.to_cube_text(&format!("EDP {} v{}", job.theme.id, job.theme.version))).map_err(|e| fail("AUTO_IO", format!("{}: {e}", cube_path.display())))?;
        files.push(cube_path.clone());
        let (in_base, baked, skipped) = cube_groups(recipe);
        let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        Ok(CubeInfo { size, file: name(&cube_path), base_file: name(&base_path), clipped_fraction: clipped, in_base, baked, skipped })
    }

    fn render_preview(&mut self, recipe: &Recipe, small: &ImageBuf, scale: f64, meta: &ExportMeta, path: &Path, masks: &LayerMasks) -> Result<PreviewInfo, Fail> {
        let out = pollster::block_on(self.renderer.render_with_masks(recipe, None, small, RenderOpts { scale, output: ColorSpace::Srgb }, masks)).map_err(|e| fail("AUTO_RENDER", e))?;
        let bytes = export(&out, meta, &ExportOptions { format: PREVIEW_FORMAT, color_space: ColorSpace::Srgb }).map_err(|e| fail(e.code(), e))?;
        std::fs::write(path, &bytes).map_err(|e| fail("AUTO_IO", format!("{}: {e}", path.display())))?;
        Ok(PreviewInfo { file: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), width: out.width, height: out.height, bytes: bytes.len() as u64 })
    }

    fn finish(&mut self, stem: &str, job: &Job, st: State, result: Result<(), Fail>) -> Outcome {
        let status = if result.is_ok() { Status::Ok } else { Status::Failed };
        let (rules, notes, clamped, analysis) = match &st.theme_result {
            Some(t) => (t.rules.as_slice(), t.notes.as_slice(), t.clamped.as_slice(), Some(&t.analysis)),
            None => (&[][..], &[][..], &[][..], None),
        };
        let err = result.as_ref().err().map(|f| (f.code.as_str(), f.detail.as_str()));
        let layer_ids: Vec<String> = st.theme_result.as_ref().map(|t| t.recipe.layers.iter().map(|l| l.id.clone()).collect()).unwrap_or_default();
        let mut report = build_report(&crate::report::ReportInput {
            status,
            theme_id: &job.theme.id,
            theme_version: job.theme.version,
            source: st.source.as_ref(),
            peak_memory_bytes: st.peak,
            analysis,
            rules,
            notes,
            clamped,
            outputs: &st.outputs,
            preview: st.preview.as_ref(),
            baseline_preview: st.baseline.as_ref(),
            timings: &st.timings,
            subject: st.theme_result.as_ref().and_then(|t| t.subject.as_ref()),
            layer_ids: &layer_ids,
            cube: st.cube.as_ref(),
            error: err,
        });
        // khóa `adapt` chỉ thêm vào cuối báo cáo (GĐ1d17): null khi `--no-adapt`
        report["adapt"] = st.adapt.as_ref().map_or(Value::Null, |a| a.to_json());
        let mut files = st.files.clone();
        let rp = output_path(&job.out_dir, stem, &job.theme.id, "report.json");
        if std::fs::create_dir_all(&job.out_dir).is_ok() && std::fs::write(&rp, serde_json::to_string_pretty(&report).unwrap_or_default()).is_ok() {
            files.push(rp);
        }
        let summary = SummaryRow {
            stem: stem.to_string(),
            status,
            error_code: err.map(|e| e.0.to_string()).unwrap_or_default(),
            formats: job.formats.iter().map(format_name).collect::<Vec<_>>().join(";"),
            width: st.source.as_ref().map_or(0, |i| i.width),
            height: st.source.as_ref().map_or(0, |i| i.height),
            skin_fraction: analysis.and_then(|a| a.skin_fraction),
            exposure_ev: analysis.map(|a| a.exposure_ev),
            wb_applied: analysis.map(|a| a.wb.applied),
            total_seconds: st.timings.total,
            layers: layer_ids.join(";"),
            cube: if st.cube.is_some() { "ok".to_string() } else { String::new() },
        };
        Outcome { status, stem: stem.to_string(), report, files, summary }
    }
}
