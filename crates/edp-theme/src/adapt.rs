//! Chủ đề thích ứng (GĐ1d17, spec mục 3.3 và 3.4): đo ảnh KẾT QUẢ, chỉnh vài tham số Recipe rồi đo lại, tối đa `MAX_ROUNDS` vòng.
//! Chỉ chạy khi chủ đề có `target`; không có thì Recipe giữ nguyên như trước (`adapt` trả báo cáo rỗng, không gọi `render`).
use crate::apply::{apply_subject, auto_edit_subject_inner, ThemeError, ThemeResult};
use crate::model::{Subject, Theme};
use edp_analyze::{noise_sigma, output_metrics, OutputMetrics};
use edp_core::recipe::{Wb, WbMode};
use edp_core::{ImageBuf, LayerMasks, Recipe, SubjectMasks};

/// Số vòng chỉnh tối đa; mỗi vòng đo một lần, nên tối đa `MAX_ROUNDS + 1` lần render.
pub const MAX_ROUNDS: usize = 3;
pub const EV_STEP_MAX: f64 = 1.0;
pub const EV_TOTAL_MAX: f64 = 1.5;
pub const EV_CLIP_STEP: f64 = 0.25;
pub const CONTRAST_STEP_MAX: f64 = 20.0;
pub const CONTRAST_TOTAL_MAX: f64 = 30.0;
pub const VIBRANCE_STEP_MAX: f64 = 20.0;
pub const VIBRANCE_TOTAL_MAX: f64 = 30.0;
pub const MIRED_STEP_MAX: f64 = 15.0;
pub const MIRED_TOTAL_MAX: f64 = 25.0;
// ponytail: độ dốc khởi đầu tạm; secant cập nhật sau mỗi vòng. Task 4 thay bằng số đo.
pub const GAIN_CONTRAST: f64 = 0.00146; // Δl_spread / 1 đơn vị contrast: trung vị gains.csv, nửa hiệu chuẩn GĐ1d17 (P25 0,00107, P75 0,00164)
pub const GAIN_VIBRANCE: f64 = 0.000288; // Δchroma_mean / 1 đơn vị vibrance: trung vị (P25 0,000222, P75 0,000353)
pub const GAIN_WARMTH: f64 = -0.0003; // Δwarmth / 1 mired: trung vị (P25 −0,000399, P75 −0,000215)

/// Số đo ảnh kết quả và thay đổi áp SAU lần đo đó (mục cuối: 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptRound {
    pub metrics: OutputMetrics,
    pub d_ev: f64,
    pub d_contrast: f64,
    pub d_vibrance: f64,
    pub d_mired: f64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct AdaptReport {
    /// Mỗi lần đo một mục; thay đổi ghi trong mục là thay đổi áp SAU lần đo đó (mục cuối: 0).
    pub rounds: Vec<AdaptRound>,
    pub final_metrics: Option<OutputMetrics>,
    /// Số đo còn ngoài khoảng sau vòng cuối, dạng "l_spread 0.41 ngoài [0.45, 0.55]".
    pub out_of_range: Vec<String>,
    pub noise_sigma: Option<f64>,
    pub denoise: Option<[f64; 2]>,
    pub sharpen: Option<f64>,
    /// Tổng đã chỉnh: [ev, contrast, vibrance, mired].
    pub totals: [f64; 4],
}

impl AdaptReport {
    /// Khối `adapt` của báo cáo JSON (GĐ1d17 mục 3.6): số đo từng vòng, phần còn ngoài khoảng, tổng đã chỉnh.
    pub fn to_json(&self) -> serde_json::Value {
        use serde_json::json;
        let rounds: Vec<_> = self
            .rounds
            .iter()
            .map(|r| {
                let m = &r.metrics;
                json!({"l_median": m.l_median, "l_spread": m.l_spread, "chroma_mean": m.chroma_mean, "warmth": m.warmth, "clip_hi": m.clip_hi,
                       "d_ev": r.d_ev, "d_contrast": r.d_contrast, "d_vibrance": r.d_vibrance, "d_mired": r.d_mired})
            })
            .collect();
        json!({"rounds": rounds, "out_of_range": self.out_of_range, "noise_sigma": self.noise_sigma, "denoise": self.denoise, "sharpen": self.sharpen, "totals": self.totals})
    }
}

/// Dịch cân bằng trắng theo `dm` mired (dương là lạnh hơn). `AsShot` được coi là 6500 K trước khi dịch.
fn shift_wb(wb: Wb, dm: f64) -> Wb {
    if dm == 0.0 {
        return wb;
    }
    let (k0, tint, mode) = if wb.mode == WbMode::AsShot { (6500.0, 0.0, WbMode::Manual) } else { (wb.kelvin, wb.tint, wb.mode) };
    let kelvin = (1e6 / (1e6 / k0 + dm)).clamp(2000.0, 50000.0);
    Wb { mode, kelvin, tint }
}

fn within(v: f64, r: [f64; 2]) -> bool {
    v >= r[0] && v <= r[1]
}

fn mid(r: [f64; 2]) -> f64 {
    (r[0] + r[1]) / 2.0
}

/// Giới hạn cháy thực dùng: ảnh vốn đã cháy quá `cap` từ chuẩn hóa (GĐ2a/GĐ2f cho phép tới 15%) thì vòng này được thêm tối đa `cap` so với mức ban đầu.
fn eff_cap(cap: f64, clip0: f64) -> f64 {
    if clip0 > cap { clip0 + cap } else { cap }
}

/// Kẹp tổng: trả về phần thay đổi `d` đã cắt để `total + d` nằm trong ±`max`.
fn clamp_total(total: f64, d: f64, max: f64) -> f64 {
    (total + d).clamp(-max, max) - total
}

/// Chỉnh thích ứng: đo `render(recipe, masks)` rồi sửa `base.exposure`, `tone.contrast`, `color.vibrance`, `base.wb` (chỉ khi `target` có).
/// Không có `target` thì trả báo cáo rỗng, không gọi `render` và không đổi Recipe.
pub fn adapt<R>(result: &mut ThemeResult, theme: &Theme, img: &ImageBuf, masks: Option<&SubjectMasks>, mut render: R) -> Result<AdaptReport, ThemeError>
where
    R: FnMut(&Recipe, &LayerMasks) -> Result<ImageBuf, String>,
{
    let mut report = AdaptReport::default();
    let Some(t) = &theme.target else {
        return Ok(report);
    };
    if let Some(nt) = &t.noise {
        let sigma = noise_sigma(img, result.recipe.base.exposure).map_err(ThemeError::Analyze)?;
        let k = ((sigma - nt.sigma_lo) / (nt.sigma_hi - nt.sigma_lo)).clamp(0.0, 1.0);
        let lerp = |a: f64, b: f64| a + (b - a) * k;
        let d = &mut result.recipe.detail.denoise;
        d.luma = d.luma.max(lerp(d.luma, nt.denoise_luma_max));
        d.chroma = d.chroma.max(lerp(d.chroma, nt.denoise_chroma_max));
        report.denoise = Some([d.luma, d.chroma]);
        let s = &mut result.recipe.detail.sharpen;
        s.amount = s.amount.min(lerp(s.amount, nt.sharpen_min));
        report.sharpen = Some(s.amount);
        report.noise_sigma = Some(sigma);
    }

    let wb0 = result.recipe.base.wb.clone();
    let mut totals = [0.0f64; 4];
    let (mut kc, mut kv, mut kw) = (GAIN_CONTRAST, GAIN_VIBRANCE, GAIN_WARMTH);
    let mut prev: Option<(OutputMetrics, f64, f64, f64)> = None;
    // mức cháy của lần đo đầu (trước khi vòng này nâng gì)
    let mut clip0_cell: Option<f64> = None;
    for round in 0..=MAX_ROUNDS {
        let out = render(&result.recipe, &result.masks).map_err(ThemeError::Internal)?;
        let m = output_metrics(&out).map_err(ThemeError::Analyze)?;
        let clip0 = *clip0_cell.get_or_insert(m.clip_hi);
        if let Some((pm, dc, dv, dm)) = prev {
            // Độ dốc secant từ hai lần đo; chỉ nhận khi cùng dấu với độ dốc hiện tại và đủ lớn.
            if dc != 0.0 {
                let g = (m.l_spread - pm.l_spread) / dc;
                if g.signum() == kc.signum() && g.abs() > 1e-5 {
                    kc = g;
                }
            }
            if dv != 0.0 {
                let g = (m.chroma_mean - pm.chroma_mean) / dv;
                if g.signum() == kv.signum() && g.abs() > 1e-6 {
                    kv = g;
                }
            }
            if let (Some(w), Some(pw)) = (m.warmth, pm.warmth) {
                if dm != 0.0 {
                    let g = (w - pw) / dm;
                    if g.signum() == kw.signum() && g.abs() > 1e-7 {
                        kw = g;
                    }
                }
            }
        }

        // Lưu ý: chỉ xét cận dưới của l_median; không bao giờ hạ ảnh sáng (spec 3.4).
        let ok = t.l_median.is_none_or(|r| m.l_median >= r[0])
            && t.l_spread.is_none_or(|r| within(m.l_spread, r))
            && t.chroma_mean.is_none_or(|r| within(m.chroma_mean, r))
            && match (t.warmth, m.warmth) {
                (Some(r), Some(w)) => within(w, r),
                _ => true,
            }
            // cháy chỉ là lỗi khi chính vòng này đã nâng phơi sáng (totals[0] > 0): chuẩn hóa GĐ2a/GĐ2f đã cân cháy và chủ thể, vòng này không hạ dưới mức đó
            && t.clip_hi_max.is_none_or(|c| m.clip_hi <= eff_cap(c, clip0) || totals[0] <= 0.0);
        if ok || round == MAX_ROUNDS {
            report.rounds.push(AdaptRound { metrics: m, d_ev: 0.0, d_contrast: 0.0, d_vibrance: 0.0, d_mired: 0.0 });
            report.final_metrics = Some(m);
            break;
        }

        // Phơi sáng: cháy trước, rồi mới nâng tới khoảng của l_median.
        let mut d_ev = 0.0;
        if let Some(cmax) = t.clip_hi_max {
            let cap = eff_cap(cmax, clip0);
            if m.clip_hi > cap && totals[0] > 0.0 {
                // chỉ rút lại phần đã nâng ở các vòng trước, không hạ dưới phơi sáng chuẩn hóa
                d_ev = -(EV_CLIP_STEP * if m.clip_hi > 2.0 * cap { 2.0 } else { 1.0 }).min(totals[0]);
            }
        }
        if d_ev == 0.0 {
            if let Some(r) = t.l_median {
                if m.l_median < r[0] && m.l_median > 1e-4 {
                    d_ev = (3.0 * (mid(r) / m.l_median).log2()).min(EV_STEP_MAX);
                }
            }
        }
        d_ev = clamp_total(totals[0], d_ev, EV_TOTAL_MAX);

        let mut dc = 0.0;
        if let Some(r) = t.l_spread {
            if !within(m.l_spread, r) {
                dc = ((mid(r) - m.l_spread) / kc).clamp(-CONTRAST_STEP_MAX, CONTRAST_STEP_MAX);
            }
        }
        dc = clamp_total(totals[1], dc, CONTRAST_TOTAL_MAX);

        let mut dv = 0.0;
        if let Some(r) = t.chroma_mean {
            if !within(m.chroma_mean, r) {
                dv = ((mid(r) - m.chroma_mean) / kv).clamp(-VIBRANCE_STEP_MAX, VIBRANCE_STEP_MAX);
            }
        }
        dv = clamp_total(totals[2], dv, VIBRANCE_TOTAL_MAX);

        let mut dm = 0.0;
        if let (Some(r), Some(w)) = (t.warmth, m.warmth) {
            if !within(w, r) {
                dm = ((mid(r) - w) / kw).clamp(-MIRED_STEP_MAX, MIRED_STEP_MAX);
            }
        }
        dm = clamp_total(totals[3], dm, MIRED_TOTAL_MAX);

        if d_ev == 0.0 && dc == 0.0 && dv == 0.0 && dm == 0.0 {
            // Không tiến được nữa (mọi bước đã chạm trần).
            report.rounds.push(AdaptRound { metrics: m, d_ev: 0.0, d_contrast: 0.0, d_vibrance: 0.0, d_mired: 0.0 });
            report.final_metrics = Some(m);
            break;
        }

        result.recipe.base.exposure += d_ev;
        totals[0] += d_ev;
        if d_ev != 0.0 {
            if let (Some(s), Some(mk)) = (&theme.subject, masks) {
                reapply_subject(result, s, img, mk)?;
            }
        }
        result.recipe.tone.contrast += dc;
        totals[1] += dc;
        result.recipe.color.vibrance += dv;
        totals[2] += dv;
        totals[3] += dm;
        result.recipe.base.wb = shift_wb(wb0.clone(), totals[3]);
        report.rounds.push(AdaptRound { metrics: m, d_ev, d_contrast: dc, d_vibrance: dv, d_mired: dm });
        prev = Some((m, dc, dv, dm));
    }

    report.totals = totals;
    if let Some(m) = report.final_metrics {
        if let Some(r) = t.l_median {
            if m.l_median < r[0] {
                report.out_of_range.push(format!("l_median {:.2} ngoài [{:.2}, {:.2}]", m.l_median, r[0], r[1]));
            } else if m.l_median > r[1] {
                report.out_of_range.push(format!("l_median {:.2} ngoài [{:.2}, {:.2}] (không hạ ảnh sáng)", m.l_median, r[0], r[1]));
            }
        }
        if let Some(r) = t.l_spread {
            if !within(m.l_spread, r) {
                report.out_of_range.push(format!("l_spread {:.2} ngoài [{:.2}, {:.2}]", m.l_spread, r[0], r[1]));
            }
        }
        if let Some(r) = t.chroma_mean {
            if !within(m.chroma_mean, r) {
                report.out_of_range.push(format!("chroma_mean {:.3} ngoài [{:.3}, {:.3}]", m.chroma_mean, r[0], r[1]));
            }
        }
        if let (Some(r), Some(w)) = (t.warmth, m.warmth) {
            if !within(w, r) {
                report.out_of_range.push(format!("warmth {:.3} ngoài [{:.3}, {:.3}]", w, r[0], r[1]));
            }
        }
        if let Some(c) = t.clip_hi_max {
            if m.clip_hi > c {
                let why = if totals[0] <= 0.0 { " (cháy từ chuẩn hóa phơi sáng, không hạ thêm)" } else { "" };
                report.out_of_range.push(format!("clip_hi {:.4} vượt {:.4}{why}", m.clip_hi, c));
            }
        }
    }
    result.clamped.extend(result.recipe.clamp_to_ranges());
    result.recipe.validate().map_err(ThemeError::Internal)?;
    Ok(report)
}

/// Tính lại lớp vùng sau khi phơi sáng đổi; ghi chú của lần tính đầu đã có nên bỏ bản sao.
fn reapply_subject(result: &mut ThemeResult, s: &Subject, img: &ImageBuf, masks: &SubjectMasks) -> Result<(), ThemeError> {
    let n = result.notes.len();
    apply_subject(result, s, img, masks)?;
    result.notes.truncate(n);
    Ok(())
}

/// Chuỗi đầy đủ có thích ứng: như `auto_edit_with_subject` rồi `adapt`. `masks(ảnh, EV)` và `render` như trong `adapt`.
pub fn auto_edit_adaptive<F, R>(img: &ImageBuf, theme: &Theme, masks: F, render: R) -> Result<(ThemeResult, AdaptReport), ThemeError>
where
    F: FnOnce(&ImageBuf, f64) -> Result<(f64, SubjectMasks), String>,
    R: FnMut(&Recipe, &LayerMasks) -> Result<ImageBuf, String>,
{
    let (mut result, got) = auto_edit_subject_inner(img, theme, masks)?;
    let report = adapt(&mut result, theme, img, got.as_ref(), render)?;
    Ok((result, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_edit;

    /// Ảnh giả: hai nửa xám mã hóa sRGB theo Recipe; `clip` đặt 30% điểm bằng 1,0 khi phơi sáng dương.
    fn fake(r: &Recipe, clip: bool) -> ImageBuf {
        let e = r.base.exposure;
        let c = r.tone.contrast;
        let s = 2f64.powf(e / 3.0);
        let v1 = (0.25 * s * (1.0 - c / 400.0)).clamp(0.0, 1.0) as f32;
        let v2 = (0.25 * s * (1.0 + c / 400.0)).clamp(0.0, 1.0) as f32;
        let hot = clip && e > 0.0;
        let mut data = Vec::new();
        for y in 0..64usize {
            for x in 0..64usize {
                let idx = y * 64 + x;
                let v = if hot && idx % 10 < 3 {
                    1.0
                } else if x < 32 {
                    v1
                } else {
                    v2
                };
                data.extend_from_slice(&[v, v, v]);
            }
        }
        ImageBuf::new(64, 64, data).unwrap()
    }

    /// Ảnh vào phẳng 0,18 (tuyến tính) cộng nhiễu Gauss σ tất định (tổng 12 số đều trừ 6).
    fn noisy(sigma: f32) -> ImageBuf {
        let mut seed: u64 = 12345;
        let mut uni = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((seed >> 11) as f64) / ((1u64 << 53) as f64)
        };
        let mut data = Vec::new();
        for _ in 0..64 * 64 {
            let g: f64 = (0..12).map(|_| uni()).sum::<f64>() - 6.0;
            let v = (0.18 + sigma as f64 * g).clamp(0.0, 1.0) as f32;
            data.extend_from_slice(&[v, v, v]);
        }
        ImageBuf::new(64, 64, data).unwrap()
    }

    fn flat() -> ImageBuf {
        ImageBuf::new(64, 64, vec![0.18f32; 64 * 64 * 3]).unwrap()
    }

    fn theme_with_target(target: &str, base: &str) -> Theme {
        let j = format!(r#"{{"id":"t","version":1,"name":{{"en":"T","vi":"T"}},"base_recipe":{base},"target":{target}}}"#);
        Theme::from_json(&j).unwrap()
    }

    fn base_result(theme: &Theme, img: &ImageBuf) -> ThemeResult {
        auto_edit(img, theme).unwrap()
    }

    #[test]
    fn no_target_keeps_recipe_and_skips_render() {
        let theme = Theme::from_json(r#"{"id":"t","version":1,"name":{"en":"T","vi":"T"},"base_recipe":{}}"#).unwrap();
        let img = flat();
        let mut result = base_result(&theme, &img);
        let before = result.recipe.clone();
        let mut calls = 0usize;
        let report = adapt(&mut result, &theme, &img, None, |r, _| {
            calls += 1;
            Ok(fake(r, false))
        })
        .unwrap();
        assert_eq!(calls, 0);
        assert_eq!(result.recipe, before);
        assert_eq!(report, AdaptReport::default());
    }

    #[test]
    fn l_median_is_lifted_within_rounds_and_render_count_is_bounded() {
        let theme = theme_with_target(r#"{"l_median":[0.45,0.55]}"#, "{}");
        let img = flat();
        let mut result = base_result(&theme, &img);
        let mut calls = 0usize;
        let report = adapt(&mut result, &theme, &img, None, |r, _| {
            calls += 1;
            Ok(fake(r, false))
        })
        .unwrap();
        let fm = report.final_metrics.unwrap();
        assert!(fm.l_median >= 0.45 || (report.totals[0] - EV_TOTAL_MAX).abs() < 1e-9, "l_median {} ev {}", fm.l_median, report.totals[0]);
        assert!(calls <= 4, "số lần render {calls}");
        assert!(report.totals[0] > 0.0);
    }

    #[test]
    fn bright_image_is_not_darkened() {
        let theme = theme_with_target(r#"{"l_median":[0.3,0.4]}"#, "{}");
        let img = flat();
        let mut result = base_result(&theme, &img);
        result.recipe.base.exposure = 2.0;
        let report = adapt(&mut result, &theme, &img, None, |r, _| Ok(fake(r, false))).unwrap();
        assert_eq!(report.totals[0], 0.0);
        assert_eq!(result.recipe.base.exposure, 2.0);
    }

    #[test]
    fn clipping_pulls_exposure_down() {
        let theme = theme_with_target(r#"{"l_median":[0.2,0.6],"clip_hi_max":0.01}"#, "{}");
        let img = flat();
        let mut result = base_result(&theme, &img);
        // cháy có sẵn từ chuẩn hóa (vòng chưa nâng gì): không hạ thêm, ghi lý do
        result.recipe.base.exposure = 1.0;
        let report = adapt(&mut result, &theme, &img, None, |r, _| Ok(fake(r, true))).unwrap();
        assert_eq!(report.totals[0], 0.0, "ev {}", report.totals[0]);
        assert!(report.out_of_range.iter().any(|s| s.contains("không hạ thêm")), "{:?}", report.out_of_range);
    }

    #[test]
    fn image_already_clipping_from_normalization_can_still_be_lifted() {
        // 7% điểm cháy có sẵn ở mọi mức (cửa sổ chói), thêm 0,5% mỗi EV vòng này nâng: vẫn được nâng (lỗi Task 3 tìm ra: nâng rồi rút hết)
        let theme = theme_with_target(r#"{"l_median":[0.45,0.6],"clip_hi_max":0.01}"#, "{}");
        let img = flat();
        let mut result = base_result(&theme, &img);
        let e0 = result.recipe.base.exposure;
        let render = |r: &Recipe, _: &LayerMasks| {
            let mut out = fake(r, false);
            let hot = ((0.07 + 0.005 * (r.base.exposure - e0).max(0.0)) * 4096.0) as usize;
            for px in out.data.chunks_exact_mut(3).take(hot) {
                px.fill(1.0);
            }
            Ok(out)
        };
        let report = adapt(&mut result, &theme, &img, None, render).unwrap();
        assert!(report.totals[0] > 0.3, "ev {} {:?}", report.totals[0], report.rounds);
    }

    #[test]
    fn clipping_caused_by_the_loop_is_pulled_back_but_not_below_zero() {
        // ảnh tối: vòng đầu nâng, ảnh giả cháy khi e > 0, vòng sau rút lại một phần; tổng không âm
        let theme = theme_with_target(r#"{"l_median":[0.45,0.6],"clip_hi_max":0.01}"#, "{}");
        let img = flat();
        let mut result = base_result(&theme, &img);
        result.recipe.base.exposure = 0.0;
        let report = adapt(&mut result, &theme, &img, None, |r, _| Ok(fake(r, true))).unwrap();
        assert!(report.rounds.iter().any(|r| r.d_ev < 0.0), "{:?}", report.rounds);
        assert!(report.totals[0] >= 0.0, "ev {}", report.totals[0]);
    }

    #[test]
    fn spread_target_moves_contrast() {
        let theme = theme_with_target(r#"{"l_spread":[0.2,0.3]}"#, "{}");
        let img = flat();
        let mut result = base_result(&theme, &img);
        let report = adapt(&mut result, &theme, &img, None, |r, _| Ok(fake(r, false))).unwrap();
        assert!(report.totals[1] != 0.0, "contrast {}", report.totals[1]);
        assert!(report.totals[1].abs() <= CONTRAST_TOTAL_MAX);
    }

    #[test]
    fn adaptive_result_is_deterministic() {
        let theme = theme_with_target(r#"{"l_median":[0.45,0.55],"l_spread":[0.2,0.3]}"#, "{}");
        let img = flat();
        let run = || {
            let mut result = base_result(&theme, &img);
            let report = adapt(&mut result, &theme, &img, None, |r, _| Ok(fake(r, false))).unwrap();
            (result.recipe, report)
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn noise_drives_denoise_and_sharpen() {
        let theme = theme_with_target(r#"{"noise":{"sigma_lo":0.005,"sigma_hi":0.015,"denoise_luma_max":40,"denoise_chroma_max":30,"sharpen_min":0}}"#, r#"{"detail":{"sharpen":{"amount":60}}}"#);
        let img = noisy(0.03);
        let mut result = base_result(&theme, &img);
        let report = adapt(&mut result, &theme, &img, None, |r, _| Ok(fake(r, false))).unwrap();
        assert_eq!(result.recipe.detail.denoise.luma, 40.0);
        assert_eq!(result.recipe.detail.sharpen.amount, 0.0);
        assert!(report.noise_sigma.unwrap() > 0.015);
    }

    #[test]
    fn target_parsing_rejects_bad_ranges_and_unknown_fields() {
        let bad_range = r#"{"id":"t","version":1,"name":{"en":"T","vi":"T"},"base_recipe":{},"target":{"l_median":[0.6,0.4]}}"#;
        let err = Theme::from_json(bad_range).unwrap_err();
        assert!(err.contains("target.l_median"), "{err}");
        let unknown = r#"{"id":"t","version":1,"name":{"en":"T","vi":"T"},"base_recipe":{},"target":{"l_median":[0.4,0.6],"lạ":1}}"#;
        assert!(Theme::from_json(unknown).is_err());
    }
}
