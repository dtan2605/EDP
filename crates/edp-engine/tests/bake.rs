//! GĐ1d2: bake LUT 3D bằng engine (`edp_engine::bake`). Cần GPU NVIDIA qua Vulkan; không có thì test HỎNG (không bỏ qua im lặng).
use edp_core::{ImageBuf, Recipe};
use edp_engine::bake::{bake_lut, identity_grid, lut_from_output, MAX_LUT_SIZE};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::color::delta_e2000_srgb;
use edp_engine::reference::lut::Lut3D;
use edp_engine::Renderer;

fn renderer() -> Renderer {
    pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan")
}

fn max_delta_e(a: &Lut3D, b: &Lut3D) -> f64 {
    assert_eq!(a.size, b.size);
    a.data.chunks(3).zip(b.data.chunks(3)).map(|(x, y)| delta_e2000_srgb([x[0], x[1], x[2]], [y[0], y[1], y[2]])).fold(0.0, f64::max)
}

#[test]
fn grid_size_is_validated() {
    assert!(identity_grid(1).is_err());
    assert!(identity_grid(MAX_LUT_SIZE + 1).is_err());
    let g = identity_grid(17).unwrap();
    assert_eq!((g.width, g.height), (17 * 17, 17));
    // đen là (0,0,0); trắng sRGB (1,1,1) là Rec.2020 tuyến tính (1,1,1) (cùng điểm trắng D65)
    assert_eq!(g.pixel(0, 0), [0.0, 0.0, 0.0]);
    let w = g.pixel(17 * 17 - 1, 16);
    assert!(w.iter().all(|v| (v - 1.0).abs() < 1e-4), "{w:?}");
}

#[test]
fn lut_from_output_uses_r_fastest_order() {
    let size = 5;
    let s = (size - 1) as f32;
    let mut out = ImageBuf::zeros((size * size) as u32, size as u32);
    for g in 0..size {
        for b in 0..size {
            for r in 0..size {
                out.set_pixel((b * size + r) as u32, g as u32, [r as f32 / s, g as f32 / s, b as f32 / s]);
            }
        }
    }
    let lut = lut_from_output(&out, size).unwrap();
    let id = Lut3D::identity(size);
    assert_eq!(lut.data, id.data);
    assert!(lut_from_output(&out, 4).is_err());
}

#[test]
fn empty_recipe_bakes_to_near_identity() {
    // Phát hiện khi thử (spec GĐ1d2 mục 9, R1): gamut mapping gần cusp xanh dương của engine làm lệch các nút sát cạnh xanh dương thuần (mặt r = 0, g nhỏ, b cao)
    // ngay cả với Recipe rỗng (ΔE2000 đến khoảng 5). Đó là hành vi có sẵn của engine (đã ghi ở GĐ1d1b), không do bake: mọi nút còn lại phải gần identity.
    let mut r = renderer();
    let recipe = Recipe::from_json("{}").unwrap();
    for size in [17usize, 33] {
        let lut = pollster::block_on(bake_lut(&mut r, &recipe.look_only(), None, size)).unwrap();
        let id = Lut3D::identity(size);
        let mut worst_other = 0.0f64;
        for b in 0..size {
            for g in 0..size {
                for rr in 0..size {
                    let i = ((b * size + g) * size + rr) * 3;
                    let de = delta_e2000_srgb([lut.data[i], lut.data[i + 1], lut.data[i + 2]], [id.data[i], id.data[i + 1], id.data[i + 2]]);
                    // vùng đo được lệch: mặt r = 0, g tối đa 4/32 và b từ 5/16 trở lên (lệch đến ΔE2000 khoảng 5 ở cạnh xanh dương thuần)
                    let blue_edge = rr == 0 && g * 4 <= size && b * 4 >= size;
                    if !blue_edge {
                        worst_other = worst_other.max(de);
                    }
                }
            }
        }
        assert!(worst_other < 0.25, "size {size}: ΔE2000 tối đa ngoài cạnh xanh dương {worst_other}");
    }
}

#[test]
fn bake_rejects_detail_and_layers() {
    let mut r = renderer();
    let with_detail = Recipe::from_json(r#"{"detail":{"clarity":20}}"#).unwrap();
    assert!(pollster::block_on(bake_lut(&mut r, &with_detail, None, 17)).unwrap_err().contains("look_only"));
    let with_layers = Recipe::from_json(r#"{"layers":[{"id":"a","mask":{"type":"skin"},"adjust":{"exposure":0.5}}]}"#).unwrap();
    assert!(pollster::block_on(bake_lut(&mut r, &with_layers, None, 17)).unwrap_err().contains("look_only"));
    assert!(pollster::block_on(bake_lut(&mut r, &Recipe::from_json("{}").unwrap(), None, 1)).is_err());
}

#[test]
fn bake_changes_with_look_and_cube_text_roundtrips() {
    let mut r = renderer();
    let recipe = Recipe::from_json(r#"{"tone":{"contrast":25,"highlights":-30},"color":{"vibrance":20,"saturation":10}}"#).unwrap();
    let lut = pollster::block_on(bake_lut(&mut r, &recipe.look_only(), None, 17)).unwrap();
    assert!(max_delta_e(&lut, &Lut3D::identity(17)) > 1.0, "look mạnh phải khác identity rõ rệt");
    // khứ hồi văn bản .cube: 10 chữ số thập phân
    let text = lut.to_cube_text("EDP test");
    assert!(text.starts_with("TITLE \"EDP test\"\nLUT_3D_SIZE 17\nDOMAIN_MIN 0.0 0.0 0.0\nDOMAIN_MAX 1.0 1.0 1.0\n"));
    let back = Lut3D::parse_cube(&text).unwrap();
    assert_eq!(back.size, 17);
    let worst = lut.data.iter().zip(&back.data).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    assert!(worst <= 1e-9, "khứ hồi lệch {worst}");
    // tất định: bake lần hai giống từng bit
    let again = pollster::block_on(bake_lut(&mut r, &recipe.look_only(), None, 17)).unwrap();
    assert_eq!(lut.data, again.data);
}
