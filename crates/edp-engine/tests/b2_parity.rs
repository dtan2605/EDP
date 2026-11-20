//! GĐ1b2: tính chất đo trực tiếp trên GPU của các phép màu và gamut mapping (so GPU với tham chiếu CPU cho mọi ca
//! nằm ở `b1_parity.rs`, vì `cases()` đã gồm ca màu). Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::color::{mat_vec, rec2020_to_srgb, srgb_decode, srgb_to_rec2020};
use edp_engine::testutil::*;
use edp_engine::Renderer;

fn renderer() -> Renderer {
    pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap()
}

fn recipe(json: &str) -> Recipe {
    Recipe::from_json(json).unwrap()
}

/// Pixel linear Rec.2020 từ màu sRGB mã hóa.
fn rec2020_from_srgb(c: [f64; 3]) -> [f32; 3] {
    let lin = [srgb_decode(c[0]), srgb_decode(c[1]), srgb_decode(c[2])];
    let o = mat_vec(&srgb_to_rec2020(), &lin);
    [o[0] as f32, o[1] as f32, o[2] as f32]
}

fn image_of(pixels: &[[f32; 3]]) -> ImageBuf {
    ImageBuf::new(pixels.len() as u32, 1, pixels.iter().flatten().copied().collect()).unwrap()
}

#[test]
fn b2_default_color_fields_are_bit_identical_to_the_plain_render() {
    let mut r = renderer();
    let plain = recipe("{}");
    let zeros = recipe(r#"{"color":{"vibrance":0,"saturation":0,"hsl":{"red":{"hue":0,"sat":0,"lum":0}},"grade":{"blending":50,"balance":0,"shadows":{"hue":200,"sat":0,"lum":0}}}}"#);
    for (iname, img) in golden_images() {
        let a = pollster::block_on(r.render(&plain, None, &img)).unwrap();
        let b = pollster::block_on(r.render(&zeros, None, &img)).unwrap();
        assert_eq!(a.data, b.data, "{iname}: trường màu bằng 0 phải giống hệt Recipe rỗng");
    }
}

#[test]
fn b2_gpu_saturation_minus_100_gives_neutral_output() {
    let mut r = renderer();
    let img = chart24(6);
    let out = pollster::block_on(r.render(&recipe(r#"{"color":{"saturation":-100}}"#), None, &img)).unwrap();
    let mut worst = 0.0f32;
    for i in 0..(out.width * out.height) as usize {
        let (a, b, c) = (out.data[i * 3], out.data[i * 3 + 1], out.data[i * 3 + 2]);
        worst = worst.max((a - b).abs()).max((b - c).abs());
    }
    // xám Rec.2020 qua Oklab của dự án còn chroma cỡ 1e-4 (sai khác đã biết), nên cho phép vài bậc 8-bit
    assert!(worst < 4.0 / 255.0, "chênh kênh tối đa {worst}");
}

#[test]
fn b2_gpu_grade_tints_shadows_toward_the_wheel_hue_and_not_highlights() {
    let mut r = renderer();
    let ramp = gray_ramp(128, 4);
    let neutral = pollster::block_on(r.render(&recipe("{}"), None, &ramp)).unwrap();
    let teal = pollster::block_on(r.render(&recipe(r#"{"color":{"grade":{"shadows":{"hue":200,"sat":60}}}}"#), None, &ramp)).unwrap();
    let (n, t) = (neutral.pixel(24, 1), teal.pixel(24, 1));
    assert!(t[0] < n[0], "bóng tối phải bớt đỏ (hue 200 độ): {n:?} -> {t:?}");
    let (nb, tb) = (neutral.pixel(125, 1), teal.pixel(125, 1));
    assert!((nb[0] - tb[0]).abs() < 2.0 / 255.0 && (nb[2] - tb[2]).abs() < 2.0 / 255.0, "vùng sáng không bị tô: {nb:?} -> {tb:?}");
}

#[test]
fn b2_gpu_hsl_changes_only_the_selected_band() {
    let mut r = renderer();
    let red = rec2020_from_srgb([0.8, 0.1, 0.1]);
    let green = rec2020_from_srgb([0.1, 0.7, 0.1]);
    let img = image_of(&[red, green]);
    let base = pollster::block_on(r.render(&recipe("{}"), None, &img)).unwrap();
    let out = pollster::block_on(r.render(&recipe(r#"{"color":{"hsl":{"green":{"sat":-100}}}}"#), None, &img)).unwrap();
    let (r0, r1) = (base.pixel(0, 0), out.pixel(0, 0));
    for c in 0..3 {
        assert!((r0[c] - r1[c]).abs() < 2.0 / 255.0, "pixel đỏ không được đổi: {r0:?} -> {r1:?}");
    }
    let (g0, g1) = (base.pixel(1, 0), out.pixel(1, 0));
    let spread = |p: [f32; 3]| p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2]);
    assert!(spread(g1) < spread(g0) * 0.5, "pixel lục phải mất bão hòa: {g0:?} -> {g1:?}");
}

#[test]
fn b2_gpu_gamut_mapping_keeps_hue_where_per_channel_clipping_does_not() {
    // xanh lục bão hòa của Rec.2020 nằm ngoài sRGB: cắt từng kênh cho (0, 1, 0) thuần túy; gamut mapping giữ hue và độ
    // sáng nên ra màu nằm trên biên gam (đỏ bằng 0) nhưng có thêm xanh dương
    let mut r = renderer();
    let img = image_of(&[[0.0, 0.8, 0.0], [0.1, 0.6, 0.9]]);
    let out = pollster::block_on(r.render(&recipe("{}"), None, &img)).unwrap();
    for x in 0..2 {
        let p = out.pixel(x, 0);
        assert!(p.iter().all(|v| (0.0..=1.0).contains(v)), "{p:?}");
    }
    let g = out.pixel(0, 0);
    assert!(g[0] < 0.01 && g[2] > 0.1 && g[1] < 0.95, "gamut mapping khác cắt từng kênh (0, 1, 0): {g:?}");
    // đối chiếu với phép tính độc lập
    let lin = mat_vec(&rec2020_to_srgb(), &[0.0, 0.8, 0.0]);
    assert!(lin[0] < 0.0, "ca thử phải nằm ngoài gam sRGB: {lin:?}");
}
