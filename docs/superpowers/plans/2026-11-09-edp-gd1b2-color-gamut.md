# GĐ1b2 — Màu (saturation, vibrance, HSL, grading) và gamut mapping: Plan triển khai

> **Cho tác tử thực thi:** BẮT BUỘC dùng `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans` để thực hiện plan này từng task. Các bước dùng cú pháp checkbox (`- [ ]`).

**Mục tiêu:** xóa phương án B của (b1), thêm vào engine saturation, vibrance, HSL 8 dải, color grading trong OkLCh và gamut mapping giữ hue (Ottosson adaptive L0, đích sRGB) thay cho cắt từng kênh; mọi phép được kiểm chứng bằng bản tham chiếu CPU f64 độc lập, test tính chất, golden trên 3 backend native và hai trình duyệt; kèm gói ảnh để chủ dự án duyệt bằng mắt.

**Kiến trúc:** giữ một compute pass hợp nhất. `edp-core` mở rộng `Recipe` (`color.{saturation, vibrance, hsl, grade}`). `edp-engine` thêm `reference/gamut.rs` (thuật toán Ottosson và tham chiếu chia đôi độc lập), `reference/coloradj.rs` (các phép màu), tham số thẩm mỹ trong `params.rs`; shader thêm phép màu (theo cờ `OpSig`) và gamut mapping luôn bật trước LUT. Không còn `ToneSpace`.

**Công nghệ:** như (b1) (Rust 1.99.1 host gnu, wgpu 30.0.1, WGSL, wasm32, Playwright). Không thêm thư viện.

**Spec:** `docs/superpowers/specs/2026-11-09-edp-gd1b2-color-gamut-design.md` (chủ dự án đã duyệt 2026-11-09). Kết quả phần (b1): `docs/gd1/GD1b1-results.md`.

**Mã trong plan đã được kiểm chứng:** toàn bộ mã dưới đây được biên dịch và chạy trên máy này ngày 2026-11-09 theo từng giai đoạn (workspace thử `E:\tools\probe\gd1b2`, bản chụp từng giai đoạn ở `E:\tools\probe\gd1b2-stages\t1` đến `t7`). Số đo ghi ở dòng "Kỳ vọng" là số quan sát khi kiểm chứng; implementer phải tự chạy lại và ghi số của chính mình.

## Quyết định của chủ dự án đã nhận (2026-11-09)

- Chọn phương án A (Oklab L) cho contrast và đường cong; phương án B bị xóa (Task 1).
- Gamut mapping dùng thuật toán Ottosson adaptive L0 (L0 = 0,5, alpha 0,05), đích sRGB.
- Duyệt thiết kế và spec (3.3 đến 3.10).

## Nguồn số liệu mới

| Số liệu | Nguồn | Cách kiểm |
|---|---|---|
| Thuật toán và hằng số gamut clipping (ma trận Oklab-sRGB, hệ số cusp, công thức L0 và giao điểm) | Björn Ottosson, "sRGB gamut clipping", https://bottosson.github.io/posts/gamutclipping/ (đăng 25 tháng 1 năm 2021), đọc 2026-11-09 qua công cụ đọc web (không tải trực tiếp, mã bị mất xuống dòng và thụt lề nên được dựng lại) | giấy phép MIT ghi trong `reference/gamut.rs`; test: nghịch đảo ma trận, độ bão hòa tối đa tìm bằng chia đôi trên 720 hue, so với tham chiếu chia đôi độc lập trên 875 pixel ngoài gam |
| Hue OkLCh của 8 màu sRGB tham chiếu (tâm dải HSL) | đo bằng chuỗi sRGB -> Rec.2020 -> Oklab của engine | test `hsl_centers_match_the_oklch_hue_of_the_reference_colors` |

## Chỗ cố ý ngoài spec hoặc đã quyết khi lập plan (khai báo)

| # | Điểm | Lý do đã đo | Ảnh hưởng |
|---|---|---|---|
| 1 | Hướng (a, b) của gamut mapping luôn là vector đơn vị (hướng (1, 0) nếu chroma bằng 0); mã gốc của tác giả chia cho max(eps, C) | với pixel gần xám bị cháy sáng (C < eps), mã gốc cho độ bão hòa tối đa vô nghĩa: đo được t = 1e30 và đầu ra cỡ 1e89 với rgb = (-0.2, -0.2, -0.2) | sửa so với tác giả; test màu cực trị |
| 2 | Cusp dùng 2 bước Halley (`CUSP_STEPS = 2`), tác giả dùng 1 và cho phép 2 đến 3 | 1 bước: sai khác đầu ra tới 6.2e-3 so với tham chiếu chia đôi; 2 bước: 2.5e-5 | chi phí shader thêm một vòng lặp nhỏ |
| 3 | Pixel có mọi kênh sRGB tuyến tính trong [-1e-6, 1 + 1e-6] được coi là trong gam và giữ nguyên (spec ghi "bit-exact") | tránh nhánh khác nhau giữa CPU và GPU do nhiễu làm tròn float; đầu ra liên tục qua ngưỡng | bit-exact chỉ trong dung sai 1e-6 |
| 4 | Tham chiếu chia đôi quét 512 mẫu rồi chia đôi 80 lần | quét 4096 mẫu làm bộ test CPU quá chậm | không đổi kết quả đo |
| 5 | Ma trận Oklab của tác giả cho sRGB lệch ma trận suy ra từ M1 của dự án tối đa 3.02e-4 (đo) | khác cách làm tròn | gamut mapping dùng ma trận của tác giả để tự nhất quán |
| 6 | Thêm ảnh thử `sat_grid` (216 màu bão hòa và HDR) vào bộ golden; bỏ ca `curve_s_A` trùng hệt `curve_s`; ca không còn hậu tố `_A` | cần ảnh có nhiều pixel ngoài gam; golden 225 tệp (45 ca x 5 ảnh) thành 190 (38 ca x 5 ảnh) sau Task 1, 228 (38 x 6) sau Task 4, 324 (54 x 6) sau Task 5 | số tệp golden đổi |
| 7 | Gamut mapping làm đổi golden của mọi ca (mọi ca có ít nhất một ảnh thử với pixel ngoài gam sRGB); ΔE2000 giữa golden cũ và mới tới 56.9 ở ảnh `noise_hdr` | đúng hệ quả spec mục 3.8; bảng đo ở Task 4 | golden sinh lại, bản cũ giữ ở `E:\tools\tmp` |
| 8 | Sau Task 5, 22 tệp golden cũ lệch tối đa một đơn vị f16 so với trước (ΔE2000 tối đa 0.084, 8-bit 0) | mã shader đổi làm trình biên dịch GPU xếp lại làm tròn; không phải thay đổi ngữ nghĩa | ghi ở Task 5 |
| 9 | `review_pack` được viết lại cho gói (b2); `tone_diag` bị xóa cùng phương án B | gói (b1) và `tone_diag` chỉ phục vụ so A/B | gói (b1) cũ vẫn ở `target/review/b1` |
| 10 | Tham chiếu CPU `clip_bisect` dùng chung công thức `L0` với tác giả | chỉ công thức đơn giản dùng chung; phần dễ chép sai (đa thức, Halley, cusp) được kiểm độc lập | khai báo ở kết quả |


## Ràng buộc chung (áp cho mọi task)

- **Không `git init`, không commit.** Thư mục dự án không phải git repo (CLAUDE.md quy tắc 6). Báo cáo từng task là bản ghi duy nhất của đầu ra, ghi đủ.
- **Tạo và sửa tệp `.rs`, `.wgsl`, `.toml`, `.md`, `.html`, `.py` chỉ bằng công cụ Write/Edit.** Không dùng `Set-Content`, `Out-File` hay `>` của PowerShell (chèn BOM, từng làm hỏng shader ở GĐ0). Sao chép tệp nhị phân (`.cube` trong `tests/fixtures`) bằng `cp`/`Copy-Item`.
- **Chạy lệnh Rust trong công cụ Bash**, mở đầu mỗi lệnh bằng `source /e/tools/edp-env.sh` (đặt Rust, gcc, TEMP về ổ E; không sửa PATH vĩnh viễn). Không chạy `cargo` trong PowerShell 5.1 (stderr bị báo thành lỗi giả).
- **Không cài hay tải gì vào ổ C** (ổ C còn khoảng 4,7 GB). Mọi cài đặt thêm phải nằm ở ổ E, và chỉ khi plan nói rõ.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams` (v0.10 APPROVED); không sửa các bản chụp `*-v0.9.md`, `*-v0.10.md`.
- **Chỉ dùng ảnh tổng hợp.** Không dùng, không mở ảnh người; không gửi ảnh ra ngoài máy.
- **Không tự nới dung sai, không tự sửa test cho khớp.** Dung sai (`color-pipeline.md` mục 8): ΔE2000 tối đa nhỏ hơn 1 và lệch tối đa 1 bậc 8-bit giữa backend và so với tham chiếu; render theo tile so với nguyên ảnh phải giống từng bit. Nếu một lệnh cho kết quả khác dòng "Kỳ vọng" (số test, giá trị vượt dung sai, lỗi biên dịch không phải lỗi gõ nhầm), **dừng và báo trạng thái `BLOCKED` kèm toàn bộ đầu ra**, không tự đổi hành vi.
- **Phiên bản đã ghim.** Không đổi phiên bản crate. wgpu 30.0.1 có API khác nhiều bản cũ; nếu cần tra, đọc mã nguồn ở `E:\tools\cargo\registry\src\index.crates.io-*\wgpu-30.0.1`, không viết từ trí nhớ. Một lỗi biên dịch do gõ sai so với mã trong plan thì sửa cho khớp plan.
- **Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`** (CLAUDE.md quy tắc 4). Mọi con số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task, kèm tên lệnh; không chép số từ plan.
- Script Python in tiếng Việt phải gọi `sys.stdout.reconfigure(encoding="utf-8")` (đã có trong mã).
- Văn bản tài liệu bằng tiếng Việt; ID, tên trường, giá trị trạng thái giữ tiếng Anh.
- **Ảnh người:** không mở, không xem, không gửi đi bất kỳ ảnh nào do chủ dự án cung cấp. Ảnh tổng hợp (do mã sinh ra) được phép xem. Plan này **không** chạy `raw_to_f32.py` trên tệp RAW thật; việc đó chỉ làm khi chủ dự án chọn tệp.
- **Tham số thẩm mỹ** trong `params.rs` là đề xuất; không tự đổi giá trị. Nếu test tính chất (đơn điệu, v.v.) hỏng với giá trị trong plan thì BLOCKED, không tự chỉnh.
- Mọi lệnh Rust chạy ở thư mục `/e/Project/EDP` (workspace gốc), mở đầu bằng `source /e/tools/edp-env.sh`.
- **Môi trường biên dịch:** luôn `export CARGO_INCREMENTAL=0` và thêm `-j 2` cho mọi lệnh `cargo` (đã gặp rustc thoát `STATUS_STACK_BUFFER_OVERRUN` và `os error 1455` khi bộ nhớ ảo gần cạn). Nếu vẫn gặp lỗi tạm đó, chạy lại lệnh tối đa 2 lần rồi mới báo BLOCKED; không đổi cấu hình hệ thống.
- **Test GPU chạy tuần tự:** thêm `-- --test-threads=1` cho `cargo test` có test GPU (chạy song song làm mất adapter).
- **Xóa tệp:** chỉ dùng đường dẫn tuyệt đối viết thẳng (không dùng biến shell trong `rm`).
- **Golden:** golden chỉ sinh lại ở bước plan nói rõ, bằng `make_golden`, trên NVIDIA Vulkan; luôn sao lưu thư mục golden cũ ra `E:\tools\tmp` trước khi xóa.
- **Tham số thẩm mỹ** (mọi hằng số `VIB_*`, `HSL_*`, `GRADE_*`, `COLOR_GATE_C` trong `params.rs`) là đề xuất; không tự đổi giá trị. Test tính chất hỏng với giá trị trong plan thì BLOCKED.
- **Kiểm byte:** sau mỗi task, controller chạy công cụ so toàn bộ cây dự án với giai đoạn đã kiểm chứng; implementer phải tạo tệp đúng từng byte như khối mã trong plan.

---

## Cấu trúc tệp

| Đường dẫn | Việc |
|---|---|
| `crates/edp-engine/src/{shader,render,lib,testutil}.rs`, `reference/{tone,mod}.rs`, `tests/{b1_parity,golden}.rs`, `examples/{make_golden,export_web_inputs,compare_browser}.rs`, `crates/edp-wasm/src/lib.rs`, `tools/browser-test/index.html` | Task 1: xóa phương án B |
| `crates/edp-engine/src/reference/gamut.rs` | Task 2: gamut mapping tham chiếu (Ottosson và chia đôi) |
| `crates/edp-core/src/recipe.rs`, `crates/edp-engine/src/params.rs`, `reference/coloradj.rs` | Task 3: Recipe màu, tham số, phép màu tham chiếu |
| `shader.rs`, `reference/mod.rs`, `testutil.rs`, `examples/golden_delta.rs`, `tests/golden/` | Task 4: gamut mapping vào pipeline và golden |
| `shader.rs`, `render.rs`, `reference/mod.rs`, `testutil.rs`, `tests/b2_parity.rs`, `tests/golden/` | Task 5: phép màu vào pipeline, ca thử, golden |
| (không tệp) | Task 6: trình duyệt |
| `examples/review_pack.rs`, `reference/mod.rs` | Task 7: gói ảnh duyệt |
| `docs/gd1/GD1b2-results.md`, `GD1b2.json`, `CLAUDE.md`, `docs/architecture/architecture.md`, `docs/gd1/GD1b2-gamut-notes.md` | Task 8: kết quả và bàn giao |

---

### Task 1: Xóa phương án B

**Spec:** mục 2 (1), mục 4 (kiểm 0). **Files:**
- Sửa (thay toàn bộ nội dung): `crates/edp-engine/examples/compare_browser.rs`, `crates/edp-engine/examples/export_web_inputs.rs`, `crates/edp-engine/examples/make_golden.rs`, `crates/edp-engine/examples/review_pack.rs`, `crates/edp-engine/src/lib.rs`, `crates/edp-engine/src/reference/mod.rs`, `crates/edp-engine/src/reference/tone.rs`, `crates/edp-engine/src/render.rs`, `crates/edp-engine/src/shader.rs`, `crates/edp-engine/src/testutil.rs`, `crates/edp-engine/tests/b1_parity.rs`, `crates/edp-engine/tests/golden.rs`, `crates/edp-wasm/src/lib.rs`, `tools/browser-test/index.html`
- Xóa: `crates/edp-engine/examples/tone_diag.rs`
- Golden: `crates/edp-engine/tests/golden/` được sinh lại (190 tệp), bản cũ sao lưu ra `E:\tools\tmp\golden_b1`.

**Interfaces:**
- Produces: `Renderer` không còn trường `tone_space`; `reference::prepare(recipe, lut)`, `reference::render(recipe, lut, image)`, `reference::render_region(...)`; `tone::pivot() -> f64`; `tone::apply_tone(rgb, contrast_g, table)`; `testutil::Case { name, recipe }`; wasm `render_rgb(width, height, rgb, recipe_json, cube_text)`.

- [ ] **Bước 1: Sao lưu golden cũ và dựng công cụ so golden.**

```bash
cp -r /e/Project/EDP/crates/edp-engine/tests/golden /e/tools/tmp/golden_b1 && ls /e/tools/tmp/golden_b1 | wc -l
```

Kỳ vọng: `226` (225 tệp `.edpg` và `manifest.json`). Nếu thư mục `/e/tools/tmp/golden_b1` đã tồn tại thì lệnh `cp` sai chỗ: dừng và báo.

Tạo `E:\tools\tmp\golden_cmp.py` (công cụ ngoài dự án, bằng công cụ Write):

````python
import hashlib
import os
import sys

sys.stdout.reconfigure(encoding="utf-8")
new = sys.argv[1]
old = sys.argv[2]
mode = sys.argv[3] if len(sys.argv) > 3 else "strip_A"


def h(p):
    return hashlib.sha256(open(p, "rb").read()).hexdigest()


n_ok = 0
bad = []
for f in sorted(os.listdir(new)):
    if not f.endswith(".edpg"):
        continue
    case, img = f[:-5].split("__")
    cand = f
    if mode == "strip_A" and os.path.exists(os.path.join(old, case + "_A__" + img + ".edpg")):
        cand = case + "_A__" + img + ".edpg"
    o = os.path.join(old, cand)
    if os.path.exists(o) and h(o) == h(os.path.join(new, f)):
        n_ok += 1
    else:
        bad.append(f)
newn = [f for f in os.listdir(new) if f.endswith(".edpg")]
oldn = [f for f in os.listdir(old) if f.endswith(".edpg")]
print(f"golden mới: {len(newn)}; giống từng byte với bản cũ tương ứng: {n_ok}; khác hoặc thiếu: {len(bad)}; golden cũ: {len(oldn)}")
cases_bad = sorted({f.split('__')[0] for f in bad})
print("ca có tệp khác hoặc mới:", cases_bad)
````

- [ ] **Bước 2: Thay các tệp sau bằng đúng nội dung dưới đây (công cụ Write), rồi xóa `tone_diag.rs`.**

**`crates/edp-engine/examples/compare_browser.rs`**

````rust
//! So kết quả render của trình duyệt (tệp .f32 sRGB mã hóa) với golden đã lưu VÀ trực tiếp với bản tham chiếu CPU f64
//! (ảnh vào qua f16, đúng hợp đồng lưu f16 của engine), trên mọi ca của `cases()`.
//! Dùng: cargo run -p edp-engine --example compare_browser -- <thư mục kết quả trình duyệt>
//! Thoát mã 0 nếu mọi ca nằm trong dung sai (ΔE2000 tối đa < 1, lệch 8-bit tối đa 1), mã 1 nếu không.
use edp_core::ImageBuf;
use edp_engine::testutil::*;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("cần thư mục kết quả trình duyệt"));
    let golden_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden");
    let (mut count, mut bad, mut worst, mut worst_level) = (0, 0, 0.0f64, 0u32);
    let (mut worst_cpu, mut worst_cpu_level) = (0.0f64, 0u32);
    for case in cases() {
        let lut = lut_for(&case.recipe);
        for (iname, img) in golden_images() {
            let key = format!("{}__{iname}", case.name);
            let golden = parse_golden(&std::fs::read(golden_dir.join(format!("{key}.edpg"))).expect("thiếu golden")).unwrap();
            let path = dir.join(format!("{key}.f32"));
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(e) => {
                    println!("THIẾU {key}: {e}");
                    bad += 1;
                    continue;
                }
            };
            let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            let out = match ImageBuf::new(img.width, img.height, data) {
                Ok(o) => o,
                Err(e) => {
                    println!("SAI KÍCH THƯỚC {key}: {e}");
                    bad += 1;
                    continue;
                }
            };
            let d = diff(&out, &golden);
            let cpu = edp_engine::reference::render(&case.recipe, lut.as_ref(), &img.quantize_f16()).unwrap();
            let dc = diff(&out, &cpu);
            worst_cpu = worst_cpu.max(dc.max_de2000);
            worst_cpu_level = worst_cpu_level.max(dc.max_level8);
            if !within_tolerance(&dc) {
                bad += 1;
                println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
            }
            count += 1;
            worst = worst.max(d.max_de2000);
            worst_level = worst_level.max(d.max_level8);
            if !within_tolerance(&d) {
                bad += 1;
                println!("NGOÀI DUNG SAI {key}: ΔE2000 max {:.5}, lệch 8-bit {}", d.max_de2000, d.max_level8);
            }
        }
    }
    println!("{count} ca so sánh, {bad} lỗi; so với golden: ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}; so với tham chiếu CPU f64: ΔE2000 tối đa {worst_cpu:.6}, lệch 8-bit tối đa {worst_cpu_level}");
    std::process::exit(if bad == 0 && count > 0 { 0 } else { 1 });
}
````

**`crates/edp-engine/examples/export_web_inputs.rs`**

````rust
//! Xuất đầu vào thử cho trình duyệt: ảnh (.f32 little-endian), LUT (.cube) và manifest.json, cho mọi ca của `cases()`.
//! Dùng: cargo run -p edp-engine --example export_web_inputs -- <thư mục đích>
use edp_engine::testutil::*;
use serde_json::json;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("cần đường dẫn thư mục đích"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut written = std::collections::BTreeSet::new();
    let mut cases_json = Vec::new();
    for case in cases() {
        let cube_name = case.recipe.lut.as_ref().map(|l| format!("{}.cube", l.id));
        if let (Some(name), Some(lut)) = (&cube_name, lut_for(&case.recipe)) {
            if written.insert(name.clone()) {
                std::fs::write(dir.join(name), lut.to_cube_text(name)).unwrap();
            }
        }
        for (iname, img) in golden_images() {
            let fname = format!("{iname}.f32");
            if written.insert(fname.clone()) {
                let bytes: Vec<u8> = img.data.iter().flat_map(|v| v.to_le_bytes()).collect();
                std::fs::write(dir.join(&fname), bytes).unwrap();
            }
            cases_json.push(json!({
                "key": format!("{}__{iname}", case.name),
                "width": img.width,
                "height": img.height,
                "input": fname,
                "recipe": serde_json::to_string(&case.recipe).unwrap(),
                "cube": cube_name.clone().unwrap_or_default(),
            }));
        }
    }
    std::fs::write(dir.join("manifest.json"), serde_json::to_string_pretty(&json!({ "cases": cases_json })).unwrap()).unwrap();
    println!("đã ghi {} ca thử vào {}", cases_json.len(), dir.display());
}
````

**`crates/edp-engine/examples/make_golden.rs`**

````rust
//! Sinh lại golden từ GPU chuẩn (NVIDIA Vulkan) cho mọi ca của `cases()`. Chạy: cargo run -p edp-engine --example make_golden
//! Đổi cố ý ngữ nghĩa shader thì chạy lại và ghi lý do trong docs/gd1/ (test-plan.md mục 3, bước 4).
use edp_engine::gpu::AdapterSelector;
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden");
    std::fs::create_dir_all(&dir).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let adapter = format!("{} ({})", r.gpu.summary.name, r.gpu.summary.backend);
    let mut files = Vec::new();
    for case in cases() {
        let lut = lut_for(&case.recipe);
        for (iname, img) in golden_images() {
            let out = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
            let name = format!("{}__{iname}.edpg", case.name);
            std::fs::write(dir.join(&name), golden_bytes(&out)).unwrap();
            files.push(name);
        }
    }
    let manifest = format!(
        "{{\n  \"engine_version\": \"{}\",\n  \"adapter\": \"{}\",\n  \"format\": \"EDPG: 'EDPG', width u32 LE, height u32 LE, then u16 LE sRGB-encoded RGB (round(v*65535))\",\n  \"files\": {}\n}}\n",
        env!("CARGO_PKG_VERSION"),
        adapter,
        format!("[{}]", files.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", "))
    );
    std::fs::write(dir.join("manifest.json"), manifest).unwrap();
    println!("đã ghi {} golden vào {} từ {adapter}", files.len(), dir.display());
}
````

**`crates/edp-engine/examples/review_pack.rs`**

````rust
//! Gói ảnh duyệt bằng mắt (spec GĐ1b1 mục 3.8): mỗi thanh ở 5 mức trên ảnh tổng hợp và ảnh RAW do chủ dự án chọn.
//! Dùng: cargo run --release -p edp-engine --example review_pack -- <thư mục đích> [--raw <tệp.f32>]...
//! Mỗi tệp .f32 (linear Rec.2020, RGB float32 xen kẽ) cần một tệp .json cùng tên chứa {"width":..,"height":..}
//! (do tools/raw-bridge/raw_to_f32.py sinh ra). Kết quả là PNG 8-bit sRGB và README.md mô tả cột và hàng.
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::params;
use edp_engine::testutil::{chart24, gradient, gray_ramp, lut_for};
use edp_engine::Renderer;
use std::path::{Path, PathBuf};

struct Spec {
    name: &'static str,
    title: &'static str,
    labels: [&'static str; 5],
    json: fn(usize) -> String,
}

const SLIDER_LABELS: [&str; 5] = ["-100", "-50", "0", "+50", "+100"];
const KELVIN: [f64; 5] = [3000.0, 4500.0, 6500.0, 9000.0, 12000.0];
const TINT: [f64; 5] = [-150.0, -75.0, 0.0, 75.0, 150.0];
const SLIDER: [f64; 5] = [-100.0, -50.0, 0.0, 50.0, 100.0];
const CURVE_D: [f64; 5] = [-0.10, -0.05, 0.0, 0.05, 0.10];

fn specs() -> Vec<Spec> {
    vec![
        Spec { name: "wb_kelvin", title: "Cân bằng trắng: kelvin (tint 0); 6500 là không đổi", labels: ["3000", "4500", "6500", "9000", "12000"],
               json: |i| format!(r#"{{"base":{{"wb":{{"mode":"manual","kelvin":{},"tint":0}}}}}}"#, KELVIN[i]) },
        Spec { name: "wb_tint", title: "Cân bằng trắng: tint (kelvin 6500); dương về magenta", labels: SLIDER_LABELS,
               json: |i| format!(r#"{{"base":{{"wb":{{"mode":"manual","kelvin":6500,"tint":{}}}}}}}"#, TINT[i]) },
        Spec { name: "shadows", title: "Shadows", labels: SLIDER_LABELS, json: |i| format!(r#"{{"tone":{{"shadows":{}}}}}"#, SLIDER[i]) },
        Spec { name: "highlights", title: "Highlights", labels: SLIDER_LABELS, json: |i| format!(r#"{{"tone":{{"highlights":{}}}}}"#, SLIDER[i]) },
        Spec { name: "whites", title: "Whites", labels: SLIDER_LABELS, json: |i| format!(r#"{{"tone":{{"whites":{}}}}}"#, SLIDER[i]) },
        Spec { name: "blacks", title: "Blacks", labels: SLIDER_LABELS, json: |i| format!(r#"{{"tone":{{"blacks":{}}}}}"#, SLIDER[i]) },
        Spec { name: "contrast", title: "Contrast (chỉ đổi L của Oklab)", labels: SLIDER_LABELS,
               json: |i| format!(r#"{{"tone":{{"contrast":{}}}}}"#, SLIDER[i]) },
        Spec { name: "curve_s", title: "Đường cong chữ S (độ lệch d ở hai điểm 0,25 và 0,75)", labels: ["-0.10", "-0.05", "0", "+0.05", "+0.10"],
               json: |i| {
                   let d = CURVE_D[i];
                   format!(r#"{{"tone":{{"curve":{{"points":[[0,0],[0.25,{}],[0.75,{}],[1,1]]}}}}}}"#, 0.25 - d, 0.75 + d)
               } },
    ]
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
            let rows = [()];
            let (cw, ch) = (img.width, img.height);
            let (w, h) = (5 * cw + 6 * gap, rows.len() as u32 * ch + (rows.len() as u32 + 1) * gap);
            let mut canvas = vec![32u8; (w * h * 3) as usize];
            for (ri, _) in rows.iter().enumerate() {
                for ci in 0..5 {
                    let recipe = Recipe::from_json(&(spec.json)(ci)).unwrap();
                    let lut = lut_for(&recipe);
                    let out = pollster::block_on(r.render(&recipe, lut.as_ref(), img)).unwrap();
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
            index.push((file, spec.title, spec.labels, rows.len()));
        }
    }
    let mut md = String::from("# Gói ảnh duyệt bằng mắt GĐ1b1\n\n");
    md.push_str("Mỗi tệp PNG là một thanh trên một ảnh nguồn. Năm cột là năm mức theo thứ tự trái sang phải (nhãn dưới đây). ");
    md.push_str("Contrast và đường cong chỉ đổi kênh L của Oklab (phương án A, chủ dự án chọn 2026-11-09). ");
    md.push_str("Ảnh nguồn: `gray_ramp`, `gradient`, `chart24` là ảnh tổng hợp; `raw_*` là ảnh RAW do chủ dự án chọn (đã thu nhỏ). Cột giữa của thanh có giá trị 0 hoặc 6500/0 luôn là ảnh gốc.\n\n");
    md.push_str("## Tham số thẩm mỹ đang dùng (đề xuất, chỉnh theo mắt chủ dự án; `crates/edp-engine/src/params.rs`)\n\n");
    md.push_str(&format!("- Tint ±150 tương ứng |Duv| = {}\n- Contrast ±100 tương ứng gain g = 2^(±{})\n", params::WB_TINT_DUV_AT_150, params::CONTRAST_RANGE));
    for (n, z) in [("Shadows", params::SHADOWS), ("Highlights", params::HIGHLIGHTS), ("Whites", params::WHITES), ("Blacks", params::BLACKS)] {
        md.push_str(&format!("- {n}: cửa sổ theo u = log2(Y/0,18) từ {} đến {}, biên độ {} stop\n", z.lo, z.hi, z.range_ev));
    }
    md.push_str(&format!("- Kelvin được kẹp vào [{}, {}] K (giới hạn của công thức Planckian đã dùng)\n\n", params::WB_MODEL_MIN_KELVIN, params::WB_MODEL_MAX_KELVIN));
    md.push_str("## Danh sách tệp\n\n");
    for (file, title, labels, rows) in &index {
        md.push_str(&format!("- `{file}`: {title}; cột: {}; {} hàng\n", labels.join(" | "), rows));
    }
    std::fs::write(out_dir.join("README.md"), md).unwrap();
    println!("đã ghi {} ảnh và README.md vào {}", index.len(), out_dir.display());
}
````

**`crates/edp-engine/src/lib.rs`**

````rust
//! edp-engine: toàn bộ biến đổi màu của EDP. Chạy native và wasm32.
pub mod gpu;
pub mod params;
pub mod reference;
pub mod render;
pub mod shader;
pub mod testutil;

pub use render::{GpuImage, GpuOutput, Renderer};
````

**`crates/edp-engine/src/reference/mod.rs`**

````rust
//! Bản tham chiếu CPU f64 của chuỗi phép GĐ1a và GĐ1b1. Viết độc lập với shader để có kiểm tra tuyệt đối.
//! Thứ tự theo docs/specs/recipe-theme.md mục 2: cân bằng trắng -> phơi sáng -> vùng tông -> contrast và đường cong
//! -> LUT 3D -> biến đổi đầu ra.
pub mod color;
pub mod curve;
pub mod lut;
pub mod tone;
pub mod wb;

use crate::params::WB_REFERENCE_KELVIN;
use color::*;
use edp_core::recipe::WbMode;
use edp_core::{ImageBuf, Recipe};
use lut::Lut3D;
use tone::Zones;

/// Dữ liệu đã chuẩn bị từ Recipe: ma trận cân bằng trắng, bảng đường cong, LUT. Dùng chung cho CPU và GPU.
/// Mỗi phép chỉ có mặt (Some) khi nó thật sự đổi ảnh, để Recipe mặc định cho kết quả giống hệt GĐ1a.
pub struct Prepared<'a> {
    pub wb: Option<Mat3>,
    pub exposure_ev: f64,
    pub zones: Option<Zones>,
    pub contrast_g: Option<f64>,
    pub curve_table: Option<Vec<f64>>,
    pub lut: Option<(&'a Lut3D, f64)>, // (LUT, intensity 0..1)
}

pub fn prepare<'a>(recipe: &Recipe, lut: Option<&'a Lut3D>) -> Result<Prepared<'a>, String> {
    recipe.validate()?;
    let curve_table = recipe.tone.curve.as_ref().map(|c| curve::build_table(&c.points));
    let lut = match (&recipe.lut, lut) {
        (Some(l), Some(t)) => Some((t, l.intensity / 100.0)),
        (Some(_), None) => return Err("Recipe có lut nhưng không có dữ liệu LUT".into()),
        (None, _) => None,
    };
    let w = &recipe.base.wb;
    let wb = if w.mode == WbMode::Manual && (w.kelvin != WB_REFERENCE_KELVIN || w.tint != 0.0) {
        Some(wb::wb_matrix(w.kelvin, w.tint))
    } else {
        None
    };
    let t = &recipe.tone;
    let zones = Zones { shadows: t.shadows / 100.0, highlights: t.highlights / 100.0, whites: t.whites / 100.0, blacks: t.blacks / 100.0 };
    let zones = if zones.is_zero() { None } else { Some(zones) };
    let contrast_g = if t.contrast != 0.0 { Some(tone::contrast_gain(t.contrast)) } else { None };
    Ok(Prepared { wb, exposure_ev: recipe.base.exposure, zones, contrast_g, curve_table, lut })
}

/// Render một pixel: đầu vào linear Rec.2020, đầu ra sRGB mã hóa đã cắt về [0,1].
pub fn render_pixel(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    let mut rgb: Vec3 = [rgb_in[0] as f64, rgb_in[1] as f64, rgb_in[2] as f64];
    // 1. cân bằng trắng
    if let Some(m) = &p.wb {
        rgb = mat_vec(m, &rgb);
    }
    // 2. phơi sáng
    if p.exposure_ev != 0.0 {
        let k = 2f64.powf(p.exposure_ev);
        rgb = [rgb[0] * k, rgb[1] * k, rgb[2] * k];
    }
    // 3. vùng tông
    if let Some(z) = &p.zones {
        rgb = tone::apply_zones(rgb, z);
    }
    // 4. contrast rồi đường cong (chỉ kênh L của Oklab)
    rgb = tone::apply_tone(rgb, p.contrast_g, p.curve_table.as_deref());
    // 7. LUT 3D trong không gian sRGB mã hóa; P2: cắt từng kênh về [0,1] trước khi tra
    if let Some((lut, k)) = &p.lut {
        let s = mat_vec(&rec2020_to_srgb(), &rgb);
        let enc = [srgb_encode(s[0].clamp(0.0, 1.0)), srgb_encode(s[1].clamp(0.0, 1.0)), srgb_encode(s[2].clamp(0.0, 1.0))];
        let l = lut.sample_tetra(enc);
        let mixed = [enc[0] * (1.0 - k) + l[0] * k, enc[1] * (1.0 - k) + l[1] * k, enc[2] * (1.0 - k) + l[2] * k];
        let lin = [srgb_decode(mixed[0]), srgb_decode(mixed[1]), srgb_decode(mixed[2])];
        rgb = mat_vec(&srgb_to_rec2020(), &lin);
    }
    // 9. biến đổi đầu ra: sang sRGB, mã hóa, cắt
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    [srgb_encode(s[0]).clamp(0.0, 1.0), srgb_encode(s[1]).clamp(0.0, 1.0), srgb_encode(s[2]).clamp(0.0, 1.0)]
}

/// Render cả vùng (x, y, w, h) của ảnh; đầu ra là ImageBuf kích thước (w, h) với sRGB mã hóa.
pub fn render_region(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
    if x + w > image.width || y + h > image.height {
        return Err(format!("vùng ({x},{y},{w},{h}) vượt ảnh {}x{}", image.width, image.height));
    }
    let prep = prepare(recipe, lut)?;
    let mut out = ImageBuf::zeros(w, h);
    for j in 0..h {
        for i in 0..w {
            let o = render_pixel(&prep, image.pixel(x + i, y + j));
            out.set_pixel(i, j, [o[0] as f32, o[1] as f32, o[2] as f32]);
        }
    }
    Ok(out)
}

pub fn render(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
    render_region(recipe, lut, image, 0, 0, image.width, image.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(json: &str) -> Recipe {
        Recipe::from_json(json).unwrap()
    }

    #[test]
    fn neutral_recipe_is_srgb_encode_of_converted_input() {
        let img = ImageBuf::new(1, 1, vec![0.18, 0.18, 0.18]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        // xám trung tính Rec.2020 -> xám sRGB: mỗi kênh = encode(0.18)
        let e = srgb_encode(0.18) as f32;
        for c in 0..3 {
            assert!((o.data[c] - e).abs() < 1e-6, "{:?}", o.data);
        }
    }

    #[test]
    fn exposure_plus_one_stop_doubles_linear_value() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        let o = render(&r(r#"{"base":{"exposure":1}}"#), None, &img).unwrap();
        assert!((o.data[0] as f64 - srgb_encode(0.2)).abs() < 1e-6);
    }

    #[test]
    fn diagonal_curve_does_not_change_result() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.9, 0.3]).unwrap();
        let a = render(&r("{}"), None, &img).unwrap();
        let b = render(&r(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}}}"#), None, &img).unwrap();
        for i in 0..a.data.len() {
            assert!((a.data[i] - b.data[i]).abs() < 1e-5, "i={i}");
        }
    }

    #[test]
    fn identity_lut_at_any_intensity_does_not_change_in_gamut_result() {
        let lut = Lut3D::identity(33);
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.3, 0.3]).unwrap();
        let base = render(&r("{}"), None, &img).unwrap();
        for k in [0, 50, 100] {
            let j = format!(r#"{{"lut":{{"id":"id.cube","intensity":{k}}}}}"#);
            let o = render(&r(&j), Some(&lut), &img).unwrap();
            for i in 0..base.data.len() {
                assert!((base.data[i] - o.data[i]).abs() < 1e-5, "k={k} i={i}: {} vs {}", base.data[i], o.data[i]);
            }
        }
    }

    #[test]
    fn lut_intensity_zero_equals_no_lut_and_hundred_equals_full() {
        // LUT đảo kênh (r<->b) để thấy khác biệt rõ.
        let size = 5;
        let mut lut = Lut3D::identity(size);
        for b in 0..size {
            for g in 0..size {
                for rr in 0..size {
                    let s = (size - 1) as f64;
                    let i = ((b * size + g) * size + rr) * 3;
                    lut.data[i..i + 3].copy_from_slice(&[b as f64 / s, g as f64 / s, rr as f64 / s]);
                }
            }
        }
        let img = ImageBuf::new(1, 1, vec![0.3, 0.2, 0.1]).unwrap();
        let none = render(&r("{}"), None, &img).unwrap();
        let z = render(&r(r#"{"lut":{"id":"x","intensity":0}}"#), Some(&lut), &img).unwrap();
        let full = render(&r(r#"{"lut":{"id":"x","intensity":100}}"#), Some(&lut), &img).unwrap();
        let half = render(&r(r#"{"lut":{"id":"x","intensity":50}}"#), Some(&lut), &img).unwrap();
        for c in 0..3 {
            assert!((none.data[c] - z.data[c]).abs() < 1e-5);
        }
        assert!((full.data[0] - none.data[2]).abs() < 0.02 && (full.data[2] - none.data[0]).abs() < 0.02, "{:?} {:?}", full.data, none.data);
        assert!(half.data[0] > full.data[0].min(none.data[0]) - 1e-3 && half.data[0] < full.data[0].max(none.data[0]) + 1e-3);
    }

    #[test]
    fn output_is_clamped_to_unit_interval() {
        let img = ImageBuf::new(1, 1, vec![5.0, -0.3, 0.2]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        for c in 0..3 {
            assert!((0.0..=1.0).contains(&o.data[c]), "{:?}", o.data);
        }
    }

    #[test]
    fn region_render_equals_slice_of_full_render() {
        let mut data = Vec::new();
        for i in 0..(7 * 5) {
            let v = (i as f32) / 35.0;
            data.extend_from_slice(&[v, 1.0 - v, (v * 3.0).fract()]);
        }
        let img = ImageBuf::new(7, 5, data).unwrap();
        let rc = r(r#"{"base":{"exposure":0.5},"tone":{"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 2, 1, 4, 3).unwrap();
        for j in 0..3 {
            for i in 0..4 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 2, j + 1));
            }
        }
        assert!(render_region(&rc, None, &img, 5, 0, 4, 1).is_err());
    }

    #[test]
    fn lut_required_when_recipe_has_lut() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        assert!(render(&r(r#"{"lut":{"id":"x"}}"#), None, &img).is_err());
    }
}
````

**`crates/edp-engine/src/reference/tone.rs`**

````rust
//! Vùng tông (highlights, shadows, whites, blacks), contrast và đường cong (bản tham chiếu f64). Contrast và đường cong
//! chỉ biến đổi kênh L của Oklab (phương án A, chủ dự án chọn 2026-11-09; phương án B đã xóa ở GĐ1b2).
//! Mọi công thức là ĐỀ XUẤT của trợ lý (spec GĐ1b1 mục 3.4 đến 3.6); tham số ở `params`.
use super::color::*;
use super::curve;
use crate::params::*;

pub fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Độ sáng Y của linear Rec.2020 (hàng Y của ma trận sang XYZ).
pub fn luminance(rgb: Vec3) -> f64 {
    let m = rec2020_to_xyz();
    m[1][0] * rgb[0] + m[1][1] * rgb[1] + m[1][2] * rgb[2]
}

/// Giá trị bốn thanh vùng tông, mỗi thanh là slider/100 trong [-1, 1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Zones {
    pub shadows: f64,
    pub highlights: f64,
    pub whites: f64,
    pub blacks: f64,
}

impl Zones {
    pub fn is_zero(&self) -> bool {
        self.shadows == 0.0 && self.highlights == 0.0 && self.whites == 0.0 && self.blacks == 0.0
    }
}

/// Số stop gain tại độ sáng `y`.
pub fn zone_ev(y: f64, z: &Zones) -> f64 {
    let u = (y.max(1e-6) / MID_GRAY).log2();
    SHADOWS.range_ev * z.shadows * (1.0 - smoothstep(SHADOWS.lo, SHADOWS.hi, u))
        + HIGHLIGHTS.range_ev * z.highlights * smoothstep(HIGHLIGHTS.lo, HIGHLIGHTS.hi, u)
        + WHITES.range_ev * z.whites * smoothstep(WHITES.lo, WHITES.hi, u)
        + BLACKS.range_ev * z.blacks * (1.0 - smoothstep(BLACKS.lo, BLACKS.hi, u))
}

/// Nhân đều ba kênh bằng 2^ev: giữ tỉ lệ kênh (không lệch hue, xám giữ trung tính).
pub fn apply_zones(rgb: Vec3, z: &Zones) -> Vec3 {
    let k = 2f64.powf(zone_ev(luminance(rgb), z));
    [rgb[0] * k, rgb[1] * k, rgb[2] * k]
}

/// Gain của contrast: g = 2^(CONTRAST_RANGE * slider/100).
pub fn contrast_gain(slider: f64) -> f64 {
    2f64.powf(CONTRAST_RANGE * slider / 100.0)
}

/// Điểm trụ `m` của contrast: L của xám 18 % trong Oklab.
pub fn pivot() -> f64 {
    MID_GRAY.cbrt()
}

/// Đường cong tông: f(0)=0, f(m)=m, f(1)=1, đạo hàm tại m bằng g từ hai phía; ngoài [0,1] giữ độ dốc 1.
pub fn tone_f(x: f64, m: f64, g: f64) -> f64 {
    if x <= 0.0 || x >= 1.0 {
        x
    } else if x < m {
        m * (x / m).powf(g)
    } else {
        1.0 - (1.0 - m) * ((1.0 - x) / (1.0 - m)).powf(g)
    }
}

/// Áp contrast (nếu có) rồi đường cong (nếu có) lên một giá trị tông.
fn tone_value(x: f64, m: f64, contrast_g: Option<f64>, table: Option<&[f64]>) -> f64 {
    let mut v = x;
    if let Some(g) = contrast_g {
        v = tone_f(v, m, g);
    }
    if let Some(t) = table {
        v = curve::lookup(t, v);
    }
    v
}

/// Áp contrast và đường cong lên kênh L của Oklab, giữ nguyên a và b. Không có cả hai thì trả nguyên đầu vào.
pub fn apply_tone(rgb: Vec3, contrast_g: Option<f64>, table: Option<&[f64]>) -> Vec3 {
    if contrast_g.is_none() && table.is_none() {
        return rgb;
    }
    let mut lab = rec2020_to_oklab(rgb);
    lab[0] = tone_value(lab[0], pivot(), contrast_g, table);
    oklab_to_rec2020(lab)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    fn all_zone_combos() -> Vec<Zones> {
        let v = [-1.0, 0.0, 1.0];
        let mut out = Vec::new();
        for &s in &v {
            for &h in &v {
                for &w in &v {
                    for &b in &v {
                        out.push(Zones { shadows: s, highlights: h, whites: w, blacks: b });
                    }
                }
            }
        }
        out
    }

    #[test]
    fn zones_at_zero_are_identity() {
        let z = Zones::default();
        assert!(z.is_zero());
        for rgb in [[0.2, 0.4, 0.6], [5.0, 3.0, 1.0], [0.0, 0.0, 0.0], [0.001, 0.002, 0.0005]] {
            assert_eq!(apply_zones(rgb, &z), rgb);
        }
    }

    #[test]
    fn zones_keep_channel_ratios_so_gray_stays_gray_and_hue_is_kept() {
        let z = Zones { shadows: 0.7, highlights: -0.4, whites: 1.0, blacks: -1.0 };
        for rgb in [[0.5, 0.5, 0.5], [0.02, 0.02, 0.02], [3.0, 3.0, 3.0]] {
            let o = apply_zones(rgb, &z);
            assert!(close(o[0], o[1], 1e-12) && close(o[1], o[2], 1e-12));
        }
        let rgb = [0.6, 0.3, 0.1];
        let o = apply_zones(rgb, &z);
        assert!(close(o[0] / o[1], rgb[0] / rgb[1], 1e-12) && close(o[1] / o[2], rgb[1] / rgb[2], 1e-12));
    }

    #[test]
    fn each_zone_brightens_with_positive_slider_and_darkens_with_negative() {
        // ở độ sáng mà trọng số của vùng đó đáng kể
        let cases: [(&str, f64, fn(f64) -> Zones); 4] = [
            ("shadows", 0.02, |s| Zones { shadows: s, ..Default::default() }),
            ("highlights", 0.9, |s| Zones { highlights: s, ..Default::default() }),
            ("whites", 2.5, |s| Zones { whites: s, ..Default::default() }),
            ("blacks", 0.002, |s| Zones { blacks: s, ..Default::default() }),
        ];
        for (name, y, make) in cases {
            let up = zone_ev(y, &make(1.0));
            let half = zone_ev(y, &make(0.5));
            let down = zone_ev(y, &make(-1.0));
            assert!(up > half && half > 0.0 && down < 0.0, "{name}: {up} {half} {down}");
        }
    }

    #[test]
    fn zones_total_gain_is_bounded_by_the_ranges() {
        let bound = SHADOWS.range_ev + HIGHLIGHTS.range_ev + WHITES.range_ev + BLACKS.range_ev;
        for z in all_zone_combos() {
            let mut y = 1e-6;
            while y < 1e3 {
                assert!(zone_ev(y, &z).abs() <= bound + 1e-12);
                y *= 1.1;
            }
        }
    }

    #[test]
    fn output_luminance_never_decreases_with_input_luminance_for_every_slider_combination() {
        // Tính đơn điệu của đường cong độ sáng tổng hợp ở ±100 (spec mục 4, 3).
        for z in all_zone_combos() {
            let mut prev = 0.0f64;
            let mut y = 1e-5;
            while y < 100.0 {
                let out = y * 2f64.powf(zone_ev(y, &z));
                assert!(out >= prev - 1e-15, "không đơn điệu tại y={y}, zones={z:?}: {out} < {prev}");
                prev = out;
                y *= 1.0005;
            }
        }
    }

    #[test]
    fn smoothstep_basics() {
        assert_eq!(smoothstep(0.0, 1.0, -1.0), 0.0);
        assert_eq!(smoothstep(0.0, 1.0, 2.0), 1.0);
        assert!(close(smoothstep(0.0, 1.0, 0.5), 0.5, 1e-15));
    }

    #[test]
    fn contrast_curve_properties() {
        let m = pivot();
        assert!(m > 0.0 && m < 1.0);
        for slider in [-100.0, -50.0, 0.0, 30.0, 100.0] {
            let g = contrast_gain(slider);
            assert!(close(tone_f(0.0, m, g), 0.0, 1e-15) && close(tone_f(1.0, m, g), 1.0, 1e-15));
            assert!(close(tone_f(m, m, g), m, 1e-12), "f(m)=m, slider={slider}");
            let mut prev = -1.0;
            for i in 0..=1000 {
                let y = tone_f(i as f64 / 1000.0, m, g);
                assert!(y >= prev, "không đơn điệu, slider={slider}");
                prev = y;
            }
            // ngoài [0,1] giữ độ dốc 1
            assert_eq!(tone_f(1.7, m, g), 1.7);
            assert_eq!(tone_f(-0.3, m, g), -0.3);
        }
        assert_eq!(contrast_gain(0.0), 1.0);
        for i in 0..=100 {
            let x = i as f64 / 100.0;
            assert!(close(tone_f(x, m, 1.0), x, 1e-12), "g=1 phải là phép đồng nhất");
        }
        // contrast dương làm tối vùng dưới điểm trụ và sáng vùng trên điểm trụ
        let g = contrast_gain(100.0);
        assert!(tone_f(m * 0.5, m, g) < m * 0.5 && tone_f(m + (1.0 - m) * 0.5, m, g) > m + (1.0 - m) * 0.5);
    }

    #[test]
    fn pivot_value_matches_definition() {
        assert!(close(pivot(), 0.18f64.cbrt(), 1e-15));
        // xám 18 % tuyến tính có L của Oklab bằng cbrt(0.18) (hàng của M2 cộng bằng 1)
        let lab = rec2020_to_oklab([0.18, 0.18, 0.18]);
        assert!(close(lab[0], pivot(), 1e-6), "{}", lab[0]);
    }

    #[test]
    fn no_contrast_and_no_curve_returns_the_input() {
        let rgb = [0.3, 0.1, 5.0];
        assert_eq!(apply_tone(rgb, None, None), rgb);
    }

    #[test]
    fn tone_keeps_oklab_a_and_b_and_changes_only_lightness() {
        let g = contrast_gain(80.0);
        for rgb in [[0.1, 0.3, 0.2], [0.5, 0.2, 0.1], [0.05, 0.04, 0.3]] {
            let before = rec2020_to_oklab(rgb);
            let after = rec2020_to_oklab(apply_tone(rgb, Some(g), None));
            assert!(close(before[1], after[1], 1e-9) && close(before[2], after[2], 1e-9), "{rgb:?}");
            assert!(!close(before[0], after[0], 1e-6), "L phải đổi: {rgb:?}");
        }
    }

    #[test]
    fn values_outside_the_unit_range_are_not_clipped() {
        let g = contrast_gain(100.0);
        // HDR sáng: L của Oklab lớn hơn 1 nên giữ nguyên
        let rgb = [8.0, 6.0, 5.0];
        let o = apply_tone(rgb, Some(g), None);
        for c in 0..3 {
            assert!(o[c].is_finite() && close(o[c], rgb[c], 1e-9), "{o:?}");
        }
    }
}
````

**`crates/edp-engine/src/render.rs`**

````rust
//! Render bằng wgpu: một compute pass hợp nhất cho mỗi vùng (tile). Ảnh vào/ra là texture `rgba16float`
//! (ADR-005: lưu f16, tính f32 trong shader). Không dùng `shader-f16`.
use crate::gpu::{AdapterSelector, Gpu};
use crate::reference::tone;
use crate::reference::{self, lut::Lut3D};
use crate::shader::{self, OpSig};
use edp_core::{ImageBuf, Recipe};
use std::borrow::Cow;
use std::collections::HashMap;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    region: [u32; 4],
    exposure: f32,
    lut_intensity: f32,
    lut_size: u32,
    curve_n: u32,
    wb: [[f32; 4]; 3],
    zones: [f32; 4],
    tone: [f32; 4],
}

struct Pipeline {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

/// Ảnh nguồn đã tải lên GPU (linear Rec.2020, f16).
pub struct GpuImage {
    texture: wgpu::Texture,
    pub width: u32,
    pub height: u32,
}

/// Kết quả một lần dispatch (sRGB mã hóa, f16), chưa đọc về CPU.
pub struct GpuOutput {
    texture: wgpu::Texture,
    pub width: u32,
    pub height: u32,
}

pub struct Renderer {
    pub gpu: Gpu,
    pipelines: HashMap<OpSig, Pipeline>,
}

fn align_up(v: u32, a: u32) -> u32 {
    v.div_ceil(a) * a
}

impl Renderer {
    pub async fn new(selector: &AdapterSelector) -> Result<Renderer, String> {
        Ok(Renderer { gpu: Gpu::request(selector).await?, pipelines: HashMap::new() })
    }

    pub fn upload(&self, image: &ImageBuf) -> Result<GpuImage, String> {
        let limit = self.gpu.device.limits().max_texture_dimension_2d;
        if image.width == 0 || image.height == 0 || image.width > limit || image.height > limit {
            return Err(format!("kích thước ảnh {}x{} ngoài giới hạn texture {limit}", image.width, image.height));
        }
        let extent = wgpu::Extent3d { width: image.width, height: image.height, depth_or_array_layers: 1 };
        let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("edp-src"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let bits = image.to_rgba_f16_bits();
        self.gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&bits),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(image.width * 8), rows_per_image: Some(image.height) },
            extent,
        );
        Ok(GpuImage { texture, width: image.width, height: image.height })
    }

    fn pipeline(&mut self, sig: OpSig) -> &Pipeline {
        if !self.pipelines.contains_key(&sig) {
            let device = &self.gpu.device;
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("edp-shader"),
                source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader::build(sig))),
            });
            let storage = |binding: u32| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            };
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("edp-bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::StorageTexture {
                            access: wgpu::StorageTextureAccess::WriteOnly,
                            format: wgpu::TextureFormat::Rgba16Float,
                            view_dimension: wgpu::TextureViewDimension::D2,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    storage(3),
                    storage(4),
                ],
            });
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("edp-pl"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("edp-pipeline"),
                layout: Some(&pl),
                module: &module,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });
            self.pipelines.insert(sig, Pipeline { pipeline, layout });
        }
        &self.pipelines[&sig]
    }

    fn storage_buffer(&self, label: &str, data: &[f32]) -> wgpu::Buffer {
        // buffer storage không được rỗng: dùng 4 phần tử 0 khi không có dữ liệu
        let dummy = [0.0f32; 4];
        let data = if data.is_empty() { &dummy[..] } else { data };
        let buf = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (data.len() * 4) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.gpu.queue.write_buffer(&buf, 0, bytemuck::cast_slice(data));
        buf
    }

    /// Gửi lệnh render vùng (x, y, w, h) của `src`. Không chờ GPU xong.
    pub fn dispatch(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32) -> Result<GpuOutput, String> {
        if w == 0 || h == 0 || x + w > src.width || y + h > src.height {
            return Err(format!("vùng ({x},{y},{w},{h}) không hợp lệ với ảnh {}x{}", src.width, src.height));
        }
        let prep = reference::prepare(recipe, lut)?;
        let sig = OpSig {
            wb: prep.wb.is_some(),
            exposure: prep.exposure_ev != 0.0,
            zones: prep.zones.is_some(),
            contrast: prep.contrast_g.is_some(),
            curve: prep.curve_table.is_some(),
            lut: prep.lut.is_some(),
        };
        let curve_f32: Vec<f32> = prep.curve_table.as_ref().map(|t| t.iter().map(|v| *v as f32).collect()).unwrap_or_default();
        let (lut_f32, lut_size, lut_k): (Vec<f32>, u32, f32) = match prep.lut {
            Some((l, k)) => (l.data.iter().map(|v| *v as f32).collect(), l.size as u32, k as f32),
            None => (Vec::new(), 0, 0.0),
        };
        let wb_rows = match &prep.wb {
            Some(m) => [
                [m[0][0] as f32, m[0][1] as f32, m[0][2] as f32, 0.0],
                [m[1][0] as f32, m[1][1] as f32, m[1][2] as f32, 0.0],
                [m[2][0] as f32, m[2][1] as f32, m[2][2] as f32, 0.0],
            ],
            None => [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
        };
        let zones = prep.zones.unwrap_or_default();
        let params = Params {
            region: [x, y, w, h],
            exposure: prep.exposure_ev as f32,
            lut_intensity: lut_k,
            lut_size,
            curve_n: curve_f32.len() as u32,
            wb: wb_rows,
            zones: [zones.shadows as f32, zones.highlights as f32, zones.whites as f32, zones.blacks as f32],
            tone: [prep.contrast_g.unwrap_or(1.0) as f32, tone::pivot() as f32, 0.0, 0.0],
        };
        let curve_buf = self.storage_buffer("edp-curve", &curve_f32);
        let lut_buf = self.storage_buffer("edp-lut", &lut_f32);
        let param_buf = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("edp-params"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.gpu.queue.write_buffer(&param_buf, 0, bytemuck::bytes_of(&params));
        let out_tex = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("edp-out"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let src_view = src.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let out_view = out_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let device = self.gpu.device.clone();
        let queue = self.gpu.queue.clone();
        let p = self.pipeline(sig);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("edp-bg"),
            layout: &p.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&src_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&out_view) },
                wgpu::BindGroupEntry { binding: 2, resource: param_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: curve_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: lut_buf.as_entire_binding() },
            ],
        });
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-enc") });
        {
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-pass"), timestamp_writes: None });
            pass.set_pipeline(&p.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
        }
        queue.submit([enc.finish()]);
        Ok(GpuOutput { texture: out_tex, width: w, height: h })
    }

    /// Chờ GPU xong mọi việc đã gửi (chỉ có nghĩa trên native; trên trình duyệt không làm gì).
    pub fn wait_idle(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = self.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        }
    }

    /// Đẩy các lệnh tải lên đang chờ và chờ GPU xong (để đo riêng thời gian tải lên; chỉ có nghĩa trên native).
    pub fn flush(&self) {
        self.gpu.queue.submit(std::iter::empty());
        self.wait_idle();
    }

    /// Đọc kết quả về CPU thành ImageBuf (sRGB mã hóa, f32 từ f16).
    pub async fn readback(&self, out: &GpuOutput) -> Result<ImageBuf, String> {
        let (w, h) = (out.width, out.height);
        let bpr = align_up(w * 8, 256);
        let buffer = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("edp-readback"),
            size: bpr as u64 * h as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-rb-enc") });
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &out.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(h) },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.gpu.queue.submit([enc.finish()]);
        let (tx, rx) = futures_channel::oneshot::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.wait_idle();
        rx.await.map_err(|_| "kênh map bị hủy".to_string())?.map_err(|e| format!("map_async lỗi: {e}"))?;
        let mut bits: Vec<u16> = Vec::with_capacity(w as usize * h as usize * 4);
        {
            let view = buffer.slice(..).get_mapped_range().map_err(|e| format!("get_mapped_range lỗi: {e}"))?;
            let bytes: &[u8] = &view;
            for row in 0..h as usize {
                let start = row * bpr as usize;
                let row_bytes = &bytes[start..start + w as usize * 8];
                bits.extend(row_bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])));
            }
        }
        buffer.unmap();
        ImageBuf::from_rgba_f16_bits(w, h, &bits)
    }

    pub async fn render_region(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
        let out = self.dispatch(recipe, lut, src, x, y, w, h)?;
        self.readback(&out).await
    }

    /// Render cả ảnh một lần.
    pub async fn render(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
        let src = self.upload(image)?;
        self.render_region(recipe, lut, &src, 0, 0, image.width, image.height).await
    }

    /// Render theo tile `tile_w` x `tile_h` rồi ghép lại (tile cuối có thể nhỏ hơn).
    pub async fn render_tiled(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, tile_w: u32, tile_h: u32) -> Result<ImageBuf, String> {
        if tile_w == 0 || tile_h == 0 {
            return Err("kích thước tile bằng 0".into());
        }
        let src = self.upload(image)?;
        let mut out = ImageBuf::zeros(image.width, image.height);
        let mut y = 0;
        while y < image.height {
            let h = tile_h.min(image.height - y);
            let mut x = 0;
            while x < image.width {
                let w = tile_w.min(image.width - x);
                let tile = self.render_region(recipe, lut, &src, x, y, w, h).await?;
                for j in 0..h {
                    for i in 0..w {
                        out.set_pixel(x + i, y + j, tile.pixel(i, j));
                    }
                }
                x += w;
            }
            y += h;
        }
        Ok(out)
    }
}
````

**`crates/edp-engine/src/shader.rs`**

````rust
//! Dựng mã WGSL cho một chuỗi phép. Mỗi phép là một đoạn trong một entry point duy nhất, giá trị giữ ở f32 trong
//! thanh ghi giữa các phép (không cắt giữa các giai đoạn, color-pipeline.md mục 1.3). Hằng số ma trận lấy từ
//! `reference::color` (cùng một nguồn số liệu) và in ra với độ chính xác f32; tham số thẩm mỹ lấy từ `params`.
use crate::params::*;
use crate::reference::color::*;

/// Chữ ký các phép có mặt; dùng làm khóa cache pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OpSig {
    pub wb: bool,
    pub exposure: bool,
    pub zones: bool,
    pub contrast: bool,
    pub curve: bool,
    pub lut: bool,
}

impl OpSig {
    /// Chữ ký không có phép nào (chỉ biến đổi đầu ra).
    pub fn none() -> OpSig {
        OpSig { wb: false, exposure: false, zones: false, contrast: false, curve: false, lut: false }
    }
}

fn f(v: f64) -> String {
    format!("{:?}", v as f32)
}

fn rows(name: &str, m: &Mat3) -> String {
    let mut s = String::new();
    for (i, r) in m.iter().enumerate() {
        s.push_str(&format!("const {name}_R{i}: vec3<f32> = vec3<f32>({}, {}, {});\n", f(r[0]), f(r[1]), f(r[2])));
    }
    s
}

fn zone_consts(prefix: &str, z: &Zone) -> String {
    format!("const {prefix}_LO: f32 = {};\nconst {prefix}_HI: f32 = {};\nconst {prefix}_R: f32 = {};\n", f(z.lo), f(z.hi), f(z.range_ev))
}

pub fn build(sig: OpSig) -> String {
    let m_2020_lms = rec2020_to_lms();
    let m_lms_2020 = mat_inv(&m_2020_lms);
    let m_2020_srgb = rec2020_to_srgb();
    let m_srgb_2020 = srgb_to_rec2020();
    let y_row = rec2020_to_xyz()[1];
    let mut s = String::new();
    s.push_str(&rows("M_2020_LMS", &m_2020_lms));
    s.push_str(&rows("M_LMS_2020", &m_lms_2020));
    s.push_str(&rows("M_LAB_FROM_LMSP", &OKLAB_M2));
    s.push_str(&rows("M_LMSP_FROM_LAB", &mat_inv(&OKLAB_M2)));
    s.push_str(&rows("M_2020_SRGB", &m_2020_srgb));
    s.push_str(&rows("M_SRGB_2020", &m_srgb_2020));
    s.push_str(&format!("const Y_ROW: vec3<f32> = vec3<f32>({}, {}, {});\n", f(y_row[0]), f(y_row[1]), f(y_row[2])));
    s.push_str(&format!("const MID_GRAY: f32 = {};\n", f(MID_GRAY)));
    s.push_str(&zone_consts("SH", &SHADOWS));
    s.push_str(&zone_consts("HI", &HIGHLIGHTS));
    s.push_str(&zone_consts("WH", &WHITES));
    s.push_str(&zone_consts("BL", &BLACKS));
    s.push_str(
        r#"
struct Params {
    region: vec4<u32>,   // x, y, w, h của vùng cần render trong ảnh nguồn
    exposure: f32,       // EV
    lut_intensity: f32,  // 0..1
    lut_size: u32,
    curve_n: u32,
    wb0: vec4<f32>,      // ba hàng của ma trận cân bằng trắng (Rec.2020 -> Rec.2020)
    wb1: vec4<f32>,
    wb2: vec4<f32>,
    zones: vec4<f32>,    // shadows, highlights, whites, blacks (slider / 100)
    tone: vec4<f32>,     // x: gain contrast g, y: điểm trụ m
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba16float, write>;
@group(0) @binding(2) var<uniform> P: Params;
@group(0) @binding(3) var<storage, read> curve_tab: array<f32>;
@group(0) @binding(4) var<storage, read> lut_tab: array<f32>;

fn mulm(r0: vec3<f32>, r1: vec3<f32>, r2: vec3<f32>, v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(r0, v), dot(r1, v), dot(r2, v));
}

fn srgb_encode(v: f32) -> f32 {
    let a = abs(v);
    let s = select(1.0, -1.0, v < 0.0);
    if (a > 0.0031308) {
        return s * (1.055 * pow(a, 1.0 / 2.4) - 0.055);
    }
    return 12.92 * v;
}

fn srgb_decode(v: f32) -> f32 {
    let a = abs(v);
    let s = select(1.0, -1.0, v < 0.0);
    if (a <= 0.04045) {
        return v / 12.92;
    }
    return s * pow((a + 0.055) / 1.055, 2.4);
}

fn cbrt_s(x: f32) -> f32 {
    let a = abs(x);
    if (a < 1.0e-30) {
        return 0.0;
    }
    return select(1.0, -1.0, x < 0.0) * pow(a, 1.0 / 3.0);
}

fn to_oklab(rgb: vec3<f32>) -> vec3<f32> {
    let lms = mulm(M_2020_LMS_R0, M_2020_LMS_R1, M_2020_LMS_R2, rgb);
    let lp = vec3<f32>(cbrt_s(lms.x), cbrt_s(lms.y), cbrt_s(lms.z));
    return mulm(M_LAB_FROM_LMSP_R0, M_LAB_FROM_LMSP_R1, M_LAB_FROM_LMSP_R2, lp);
}

fn from_oklab(lab: vec3<f32>) -> vec3<f32> {
    let lp = mulm(M_LMSP_FROM_LAB_R0, M_LMSP_FROM_LAB_R1, M_LMSP_FROM_LAB_R2, lab);
    let lms = lp * lp * lp;
    return mulm(M_LMS_2020_R0, M_LMS_2020_R1, M_LMS_2020_R2, lms);
}

fn curve_lookup(l: f32) -> f32 {
    let c = clamp(l, 0.0, 1.0);
    let n = P.curve_n;
    let t = c * f32(n - 1u);
    let i0 = min(u32(floor(t)), n - 2u);
    let fr = t - f32(i0);
    return curve_tab[i0] * (1.0 - fr) + curve_tab[i0 + 1u] * fr + (l - c);
}

fn zone_ev(y: f32) -> f32 {
    let u = log2(max(y, 1.0e-6) / MID_GRAY);
    return SH_R * P.zones.x * (1.0 - smoothstep(SH_LO, SH_HI, u))
         + HI_R * P.zones.y * smoothstep(HI_LO, HI_HI, u)
         + WH_R * P.zones.z * smoothstep(WH_LO, WH_HI, u)
         + BL_R * P.zones.w * (1.0 - smoothstep(BL_LO, BL_HI, u));
}

fn tone_f(x: f32, m: f32, g: f32) -> f32 {
    if (x <= 0.0 || x >= 1.0) {
        return x;
    }
    if (x < m) {
        return m * pow(x / m, g);
    }
    return 1.0 - (1.0 - m) * pow((1.0 - x) / (1.0 - m), g);
}

fn lut_at(r: u32, g: u32, b: u32) -> vec3<f32> {
    let i = ((b * P.lut_size + g) * P.lut_size + r) * 3u;
    return vec3<f32>(lut_tab[i], lut_tab[i + 1u], lut_tab[i + 2u]);
}

fn lut_tetra(rgb: vec3<f32>) -> vec3<f32> {
    let n = P.lut_size;
    let s = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)) * f32(n - 1u);
    let i0 = min(vec3<u32>(floor(s)), vec3<u32>(n - 2u));
    let fv = s - vec3<f32>(i0);
    let r = i0.x;
    let g = i0.y;
    let b = i0.z;
    let c000 = lut_at(r, g, b);
    let c100 = lut_at(r + 1u, g, b);
    let c010 = lut_at(r, g + 1u, b);
    let c001 = lut_at(r, g, b + 1u);
    let c110 = lut_at(r + 1u, g + 1u, b);
    let c101 = lut_at(r + 1u, g, b + 1u);
    let c011 = lut_at(r, g + 1u, b + 1u);
    let c111 = lut_at(r + 1u, g + 1u, b + 1u);
    let fr = fv.x;
    let fg = fv.y;
    let fb = fv.z;
    var o: vec3<f32>;
    if (fr >= fg) {
        if (fg >= fb) {
            o = c000 + fr * (c100 - c000) + fg * (c110 - c100) + fb * (c111 - c110);
        } else if (fr >= fb) {
            o = c000 + fr * (c100 - c000) + fb * (c101 - c100) + fg * (c111 - c101);
        } else {
            o = c000 + fb * (c001 - c000) + fr * (c101 - c001) + fg * (c111 - c101);
        }
    } else if (fr >= fb) {
        o = c000 + fg * (c010 - c000) + fr * (c110 - c010) + fb * (c111 - c110);
    } else if (fg >= fb) {
        o = c000 + fg * (c010 - c000) + fb * (c011 - c010) + fr * (c111 - c011);
    } else {
        o = c000 + fb * (c001 - c000) + fg * (c011 - c001) + fr * (c111 - c011);
    }
    return o;
}
"#,
    );
    // contrast rồi đường cong trên một giá trị tông (chỉ khi có ít nhất một trong hai)
    if sig.contrast || sig.curve {
        s.push_str("\nfn tone_value(x: f32) -> f32 {\n    var v = x;\n");
        if sig.contrast {
            s.push_str("    v = tone_f(v, P.tone.y, P.tone.x);\n");
        }
        if sig.curve {
            s.push_str("    v = curve_lookup(v);\n");
        }
        s.push_str("    return v;\n}\n");
    }
    s.push_str(
        r#"
@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= P.region.z || gid.y >= P.region.w) {
        return;
    }
    let px = vec2<i32>(i32(P.region.x + gid.x), i32(P.region.y + gid.y));
    var rgb = textureLoad(src, px, 0).rgb;
"#,
    );
    if sig.wb {
        s.push_str("    rgb = mulm(P.wb0.xyz, P.wb1.xyz, P.wb2.xyz, rgb);\n");
    }
    if sig.exposure {
        s.push_str("    rgb = rgb * exp2(P.exposure);\n");
    }
    if sig.zones {
        s.push_str("    rgb = rgb * exp2(zone_ev(dot(Y_ROW, rgb)));\n");
    }
    if sig.contrast || sig.curve {
        s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = tone_value(lab.x);\n        rgb = from_oklab(lab);\n    }\n");
    }
    if sig.lut {
        s.push_str(
            r#"    {
        let sl = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
        let enc = vec3<f32>(srgb_encode(clamp(sl.x, 0.0, 1.0)), srgb_encode(clamp(sl.y, 0.0, 1.0)), srgb_encode(clamp(sl.z, 0.0, 1.0)));
        let l = lut_tetra(enc);
        let k = P.lut_intensity;
        let mixed = enc * (1.0 - k) + l * k;
        let lin = vec3<f32>(srgb_decode(mixed.x), srgb_decode(mixed.y), srgb_decode(mixed.z));
        rgb = mulm(M_SRGB_2020_R0, M_SRGB_2020_R1, M_SRGB_2020_R2, lin);
    }
"#,
        );
    }
    s.push_str(
        r#"    let so = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    let oc = clamp(vec3<f32>(srgb_encode(so.x), srgb_encode(so.y), srgb_encode(so.z)), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(oc, 1.0));
}
"#,
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_only_requested_ops() {
        let none = build(OpSig::none());
        assert!(!none.contains("exp2(P.exposure)") && !none.contains("tone_value(lab.x)") && !none.contains("lut_tetra(enc)"));
        assert!(!none.contains("mulm(P.wb0") && !none.contains("zone_ev(dot"));
        let all = build(OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true });
        let pos = |needle: &str| all.find(needle).unwrap_or_else(|| panic!("thiếu {needle}"));
        let (w, e, z, c, l) = (pos("mulm(P.wb0"), pos("exp2(P.exposure)"), pos("exp2(zone_ev(dot"), pos("tone_value(lab.x)"), pos("lut_tetra(enc)"));
        // thứ tự: cân bằng trắng, phơi sáng, vùng tông, contrast và đường cong, LUT (recipe-theme.md mục 2)
        assert!(w < e && e < z && z < c && c < l);
    }

    #[test]
    fn tone_value_has_only_requested_stages_in_order() {
        let both = build(OpSig { contrast: true, curve: true, ..OpSig::none() });
        let (a, b) = (both.find("tone_f(v, P.tone.y, P.tone.x)").unwrap(), both.find("curve_lookup(v)").unwrap());
        assert!(a < b, "contrast phải trước đường cong");
        let only_curve = build(OpSig { curve: true, ..OpSig::none() });
        assert!(!only_curve.contains("tone_f(v, P.tone.y"));
        let only_contrast = build(OpSig { contrast: true, ..OpSig::none() });
        assert!(!only_contrast.contains("curve_lookup(v)"));
    }

    #[test]
    fn tone_is_applied_only_to_oklab_lightness() {
        let a = build(OpSig { contrast: true, ..OpSig::none() });
        assert!(a.contains("tone_value(lab.x)") && !a.contains("tone_value(srgb_encode"));
    }

    #[test]
    fn matrices_and_parameters_are_printed_as_f32_literals() {
        let s = build(OpSig::none());
        assert!(s.contains("const M_2020_SRGB_R0: vec3<f32> = vec3<f32>("));
        assert!(s.contains("const SH_LO: f32 = -5.0;") && s.contains("const MID_GRAY: f32 = 0.18;"));
        assert!(!s.contains("NaN") && !s.contains("inf"));
    }
}
````

**`crates/edp-engine/src/testutil.rs`**

````rust
//! Công cụ dùng chung cho test và golden: ảnh thử tổng hợp, bộ Recipe thử, và đo sai khác.
//! Chỉ ảnh tổng hợp, không dùng ảnh người (spec GĐ1a mục 5).
use crate::reference::color::delta_e2000_srgb;
use crate::reference::lut::Lut3D;
use edp_core::{ImageBuf, Recipe};

/// Bộ sinh số giả ngẫu nhiên cố định hạt giống (LCG 64-bit), tái lập tuyệt đối.
pub struct Lcg(pub u64);
impl Lcg {
    pub fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

/// Dải xám linear: w x h, cột chạy 0..1 (mũ 2.2 để phủ cả vùng tối).
pub fn gray_ramp(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let t = x as f32 / (w - 1).max(1) as f32;
            let v = t.powf(2.2);
            img.set_pixel(x, y, [v, v, v]);
        }
    }
    img
}

/// Bảng 24 màu số (6x4 ô) trong linear Rec.2020, mỗi ô `cell` pixel vuông.
/// Giá trị ô: dải xám 6 mức, rồi 18 màu lấy từ lưới (r,g,b) cố định, gồm vài màu bão hòa.
pub fn chart24(cell: u32) -> ImageBuf {
    let mut patches: Vec<[f32; 3]> = Vec::new();
    for i in 0..6 {
        let v = (i as f32 / 5.0).powf(2.2);
        patches.push([v, v, v]);
    }
    let levels = [0.02f32, 0.18, 0.5, 0.9];
    let mut seed = Lcg(2026);
    for _ in 0..18 {
        let pick = |s: &mut Lcg| levels[(s.next_f32() * 4.0) as usize % 4];
        patches.push([pick(&mut seed), pick(&mut seed), pick(&mut seed)]);
    }
    let (w, h) = (6 * cell, 4 * cell);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let idx = (y / cell * 6 + x / cell) as usize;
            img.set_pixel(x, y, patches[idx]);
        }
    }
    img
}

/// Gradient hai chiều trong gam (r theo x, g theo y, b chéo), linear Rec.2020 trong [0, 1].
pub fn gradient(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / (w - 1).max(1) as f32;
            let v = y as f32 / (h - 1).max(1) as f32;
            img.set_pixel(x, y, [u * u, v * v, ((u + v) / 2.0) * ((u + v) / 2.0)]);
        }
    }
    img
}

/// Nhiễu đều trong [lo, hi] mỗi kênh, hạt giống cố định; có thể ra ngoài [0, 1] để thử HDR (hi > 1).
pub fn noise(w: u32, h: u32, lo: f32, hi: f32, seed: u64) -> ImageBuf {
    let mut g = Lcg(seed);
    let data = (0..w as usize * h as usize * 3).map(|_| lo + (hi - lo) * g.next_f32()).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// LUT thử: "warm" của S-3 (R x 1.06 kẹp 1, B x 0.94) kích thước `size`.
pub fn warm_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        p[0] = (p[0] * 1.06).min(1.0);
        p[2] *= 0.94;
    }
    l
}

/// LUT phi tuyến thử: đảo kênh và bóp mềm để tetrahedral khác trilinear rõ.
pub fn twist_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        let (r, g, b) = (p[0], p[1], p[2]);
        p[0] = (0.6 * g + 0.4 * b * b).min(1.0);
        p[1] = (r * r * 0.7 + 0.3 * b).min(1.0);
        p[2] = (0.5 * r + 0.5 * g * g).min(1.0);
    }
    l
}

/// Các Recipe thử (tên, JSON). Gồm biên theo spec mục 8: exposure ±5, đường cong 2 và 32 điểm, LUT intensity 0/50/100.
pub fn recipes() -> Vec<(String, Recipe)> {
    let mut v: Vec<(String, String)> = vec![
        ("neutral".into(), "{}".into()),
        ("exp_plus1".into(), r#"{"base":{"exposure":1}}"#.into()),
        ("exp_minus2_5".into(), r#"{"base":{"exposure":-2.5}}"#.into()),
        ("exp_plus5".into(), r#"{"base":{"exposure":5}}"#.into()),
        ("exp_minus5".into(), r#"{"base":{"exposure":-5}}"#.into()),
        ("curve_2pts".into(), r#"{"tone":{"curve":{"points":[[0,0.05],[1,0.95]]}}}"#.into()),
        ("curve_s".into(), r#"{"tone":{"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}}}"#.into()),
    ];
    let pts: Vec<String> = (0..32)
        .map(|i| {
            let x = i as f64 / 31.0;
            let y = x + 0.08 * (6.0 * x).sin() * (1.0 - x) * x * 4.0;
            format!("[{x},{}]", y.clamp(0.0, 1.0))
        })
        .collect();
    v.push(("curve_32pts".into(), format!(r#"{{"tone":{{"curve":{{"points":[{}]}}}}}}"#, pts.join(","))));
    for k in [0, 50, 100] {
        v.push((format!("lut_warm_{k}"), format!(r#"{{"lut":{{"id":"warm","intensity":{k}}}}}"#)));
    }
    v.push((
        "all_ops".into(),
        r#"{"base":{"exposure":0.7},"tone":{"curve":{"points":[[0,0],[0.3,0.2],[0.7,0.85],[1,1]]}},"lut":{"id":"twist","intensity":75}}"#.into(),
    ));
    v.into_iter()
        .map(|(n, j)| {
            let r = Recipe::from_json(&j).unwrap_or_else(|e| panic!("recipe {n}: {e}"));
            (n, r)
        })
        .collect()
}

/// Một ca thử đầy đủ: tên (dùng làm tên tệp golden) và Recipe.
#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    pub recipe: Recipe,
}

/// Mọi ca thử: Recipe của GĐ1a và ca của GĐ1b1. (Từ GĐ1b2 không còn hậu tố `_A`/`_B`: phương án B đã xóa; ca `curve_s_A`
/// trùng hệt ca `curve_s` của GĐ1a nên bị bỏ.)
pub fn cases() -> Vec<Case> {
    let mut out: Vec<Case> = recipes().into_iter().map(|(name, recipe)| Case { name, recipe }).collect();
    let curve_s = r#""curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}"#;
    let list: Vec<(&str, String)> = vec![
        ("wb_manual_ref", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":0}}}"#.into()),
        ("wb_k2000", r#"{"base":{"wb":{"mode":"manual","kelvin":2000,"tint":0}}}"#.into()),
        ("wb_k3000", r#"{"base":{"wb":{"mode":"manual","kelvin":3000,"tint":0}}}"#.into()),
        ("wb_k12000", r#"{"base":{"wb":{"mode":"manual","kelvin":12000,"tint":0}}}"#.into()),
        ("wb_k25000", r#"{"base":{"wb":{"mode":"manual","kelvin":25000,"tint":0}}}"#.into()),
        ("wb_k50000", r#"{"base":{"wb":{"mode":"manual","kelvin":50000,"tint":0}}}"#.into()),
        ("wb_tint_p150", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":150}}}"#.into()),
        ("wb_tint_m150", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":-150}}}"#.into()),
        ("wb_k4500_tint_p75", r#"{"base":{"wb":{"mode":"manual","kelvin":4500,"tint":75}}}"#.into()),
        ("wb_as_shot_ignored", r#"{"base":{"wb":{"mode":"as_shot","kelvin":3000,"tint":100}}}"#.into()),
        ("zone_shadows_p100", r#"{"tone":{"shadows":100}}"#.into()),
        ("zone_shadows_m100", r#"{"tone":{"shadows":-100}}"#.into()),
        ("zone_highlights_p100", r#"{"tone":{"highlights":100}}"#.into()),
        ("zone_highlights_m100", r#"{"tone":{"highlights":-100}}"#.into()),
        ("zone_whites_p100", r#"{"tone":{"whites":100}}"#.into()),
        ("zone_whites_m100", r#"{"tone":{"whites":-100}}"#.into()),
        ("zone_blacks_p100", r#"{"tone":{"blacks":100}}"#.into()),
        ("zone_blacks_m100", r#"{"tone":{"blacks":-100}}"#.into()),
        ("zones_all_p100", r#"{"tone":{"shadows":100,"highlights":100,"whites":100,"blacks":100}}"#.into()),
        ("zones_all_m100", r#"{"tone":{"shadows":-100,"highlights":-100,"whites":-100,"blacks":-100}}"#.into()),
        ("zones_mixed", r#"{"base":{"exposure":0.5},"tone":{"shadows":60,"highlights":-70,"whites":30,"blacks":-40}}"#.into()),
        ("contrast_p100", r#"{"tone":{"contrast":100}}"#.into()),
        ("contrast_m100", r#"{"tone":{"contrast":-100}}"#.into()),
        ("contrast_p50", r#"{"tone":{"contrast":50}}"#.into()),
        ("contrast_curve", format!(r#"{{"tone":{{"contrast":40,{curve_s}}}}}"#)),
        (
            "all_b1",
            format!(
                r#"{{"base":{{"exposure":0.5,"wb":{{"mode":"manual","kelvin":4500,"tint":20}}}},"tone":{{"contrast":30,"shadows":40,"highlights":-30,{curve_s}}},"lut":{{"id":"twist","intensity":60}}}}"#
            ),
        ),
    ];
    for (name, json) in list {
        let recipe = Recipe::from_json(&json).unwrap_or_else(|e| panic!("ca {name}: {e}"));
        out.push(Case { name: name.to_string(), recipe });
    }
    out
}

/// LUT ứng với `lut.id` của các Recipe thử.
pub fn lut_for(recipe: &Recipe) -> Option<Lut3D> {
    recipe.lut.as_ref().map(|l| match l.id.as_str() {
        "warm" => warm_lut(33),
        "twist" => twist_lut(17),
        other => panic!("lut.id thử không biết: {other}"),
    })
}

/// Lưu ảnh sRGB mã hóa dạng 16-bit (làm tròn v*65535) để làm golden: "EDPG", rộng u32, cao u32, rồi u16 little-endian.
pub fn golden_bytes(img: &ImageBuf) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + img.data.len() * 2);
    out.extend_from_slice(b"EDPG");
    out.extend_from_slice(&img.width.to_le_bytes());
    out.extend_from_slice(&img.height.to_le_bytes());
    for v in &img.data {
        out.extend_from_slice(&((v.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes());
    }
    out
}

pub fn parse_golden(bytes: &[u8]) -> Result<ImageBuf, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"EDPG" {
        return Err("không phải tệp golden EDPG".into());
    }
    let w = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let h = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    let n = w as usize * h as usize * 3;
    if bytes.len() != 12 + n * 2 {
        return Err(format!("độ dài {} khác kỳ vọng {}", bytes.len(), 12 + n * 2));
    }
    let data = bytes[12..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as f32 / 65535.0).collect();
    ImageBuf::new(w, h, data)
}

/// Các ảnh thử dùng cho golden: (tên, ảnh). Kích thước nhỏ để golden gọn.
pub fn golden_images() -> Vec<(&'static str, ImageBuf)> {
    vec![
        ("gray_ramp", gray_ramp(128, 4)),
        ("chart24", chart24(6)),
        ("gradient", gradient(61, 47)),
        ("noise_unit", noise(53, 41, 0.0, 1.0, 11)),
        ("noise_hdr", noise(37, 29, -0.05, 3.0, 12)),
    ]
}

/// Số đo sai khác giữa hai ảnh sRGB mã hóa cùng kích thước.
#[derive(Clone, Debug, Default)]
pub struct Diff {
    pub max_de2000: f64,
    pub mean_de2000: f64,
    pub max_level8: u32,
    pub pixels: usize,
}

pub fn diff(a: &ImageBuf, b: &ImageBuf) -> Diff {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let n = a.width as usize * a.height as usize;
    let mut d = Diff { pixels: n, ..Default::default() };
    let mut sum = 0.0;
    for i in 0..n {
        let pa = [a.data[i * 3] as f64, a.data[i * 3 + 1] as f64, a.data[i * 3 + 2] as f64];
        let pb = [b.data[i * 3] as f64, b.data[i * 3 + 1] as f64, b.data[i * 3 + 2] as f64];
        let de = delta_e2000_srgb(pa, pb);
        sum += de;
        d.max_de2000 = d.max_de2000.max(de);
        for c in 0..3 {
            let (qa, qb) = ((pa[c] * 255.0).round() as i32, (pb[c] * 255.0).round() as i32);
            d.max_level8 = d.max_level8.max((qa - qb).unsigned_abs());
        }
    }
    d.mean_de2000 = sum / n as f64;
    d
}

/// Dung sai giữa các backend và so với tham chiếu CPU (color-pipeline.md mục 8): ΔE2000 tối đa < 1, lệch 8-bit tối đa 1.
pub fn within_tolerance(d: &Diff) -> bool {
    d.max_de2000 < 1.0 && d.max_level8 <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcg_is_deterministic_and_in_range() {
        let mut a = Lcg(5);
        let mut b = Lcg(5);
        for _ in 0..1000 {
            let (x, y) = (a.next_f32(), b.next_f32());
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn cases_have_unique_names() {
        let cs = cases();
        let mut names: Vec<&str> = cs.iter().map(|c| c.name.as_str()).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "tên ca trùng");
        assert!(cs.iter().any(|c| c.name == "wb_k50000") && cs.iter().any(|c| c.name == "all_b1") && cs.iter().any(|c| c.name == "contrast_p100"));
        // mọi ca của GĐ1a vẫn có mặt với tên cũ
        for (name, _) in recipes() {
            assert!(cs.iter().any(|c| c.name == name), "{name}");
        }
        for c in &cs {
            if c.recipe.lut.is_some() {
                assert!(lut_for(&c.recipe).is_some());
            }
        }
    }

    #[test]
    fn chart_and_recipes_build() {
        let c = chart24(4);
        assert_eq!((c.width, c.height), (24, 16));
        assert_eq!(c.pixel(0, 0), c.pixel(3, 3)); // cùng một ô
        let rs = recipes();
        assert!(rs.len() >= 12);
        assert!(rs.iter().any(|(n, _)| n == "curve_32pts"));
        for (_, r) in &rs {
            if r.lut.is_some() {
                assert!(lut_for(r).is_some());
            }
        }
    }

    #[test]
    fn diff_of_identical_images_is_zero() {
        let img = noise(8, 8, 0.0, 1.0, 3);
        let d = diff(&img, &img);
        assert_eq!(d.max_de2000, 0.0);
        assert_eq!(d.max_level8, 0);
        assert!(within_tolerance(&d));
    }

    #[test]
    fn golden_roundtrip_within_16bit_quantization() {
        let img = noise(9, 7, 0.0, 1.0, 5);
        let back = parse_golden(&golden_bytes(&img)).unwrap();
        assert_eq!((back.width, back.height), (9, 7));
        for (a, b) in img.data.iter().zip(back.data.iter()) {
            assert!((a - b).abs() <= 0.5 / 65535.0 + 1e-7);
        }
        assert!(parse_golden(b"XXXX").is_err());
        let mut bad = golden_bytes(&img);
        bad.pop();
        assert!(parse_golden(&bad).is_err());
    }

    #[test]
    fn diff_detects_difference() {
        let a = noise(8, 8, 0.2, 0.8, 3);
        let mut b = a.clone();
        b.data[0] += 0.1;
        let d = diff(&a, &b);
        assert!(d.max_level8 >= 25 && !within_tolerance(&d));
    }
}
````

**`crates/edp-engine/tests/b1_parity.rs`**

````rust
//! GĐ1b1: so GPU với bản tham chiếu CPU f64 cho mọi ca của `cases()` (cân bằng trắng, vùng tông, contrast,
//! đường cong) trên từng backend native; render theo tile; vài tính chất đo trực tiếp trên GPU.
//! Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference;
use edp_engine::testutil::*;
use edp_engine::Renderer;

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![
        ("nvidia_vulkan", AdapterSelector::nvidia_vulkan()),
        ("nvidia_dx12", AdapterSelector::nvidia_dx12()),
        ("warp", AdapterSelector::warp()),
    ]
}

#[test]
fn b1_gpu_matches_cpu_reference_for_every_case_on_every_backend() {
    let cases = cases();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        for case in &cases {
            let lut = lut_for(&case.recipe);
            for (iname, img) in golden_images() {
                let gpu = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                // tham chiếu nhận ảnh vào đã qua f16, đúng hợp đồng lưu f16 của engine (như GĐ1a)
                let cpu = reference::render(&case.recipe, lut.as_ref(), &img.quantize_f16()).unwrap();
                let d = diff(&gpu, &cpu);
                if d.max_de2000 > worst_de {
                    worst_de = d.max_de2000;
                    worst_case = format!("{} / {iname}", case.name);
                }
                worst_lv = worst_lv.max(d.max_level8);
                assert!(
                    within_tolerance(&d),
                    "{bname} / {} / {iname}: max_de2000={:.5} max_level8={}",
                    case.name,
                    d.max_de2000,
                    d.max_level8
                );
            }
        }
        println!("backend {bname}: {} ca, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", cases.len());
    }
}

#[test]
fn b1_tiled_render_is_bit_identical_to_whole_render_for_every_case() {
    let img = noise(100, 60, 0.0, 1.5, 21);
    let cases = cases();
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for case in &cases {
            let lut = lut_for(&case.recipe);
            let whole = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
            for (tw, th) in [(37u32, 23u32), (100, 7)] {
                let tiled = pollster::block_on(r.render_tiled(&case.recipe, lut.as_ref(), &img, tw, th)).unwrap();
                assert_eq!(tiled.data, whole.data, "{bname} / {} / tile {tw}x{th} khác render nguyên ảnh", case.name);
            }
        }
    }
}

#[test]
fn b1_default_and_noop_wb_recipes_are_bit_identical_to_the_plain_render() {
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let all = cases();
    let get = |n: &str| all.iter().find(|c| c.name == n).unwrap().recipe.clone();
    for (iname, img) in golden_images() {
        let plain = pollster::block_on(r.render(&get("neutral"), None, &img)).unwrap();
        for name in ["wb_manual_ref", "wb_as_shot_ignored"] {
            let o = pollster::block_on(r.render(&get(name), None, &img)).unwrap();
            assert_eq!(o.data, plain.data, "{name} / {iname} phải giống hệt Recipe rỗng");
        }
    }
}

#[test]
fn b1_gpu_white_balance_and_tone_directions() {
    let (_, sel) = backends().remove(0);
    let mut r = pollster::block_on(Renderer::new(&sel)).unwrap();
    let all = cases();
    let get = |n: &str| all.iter().find(|c| c.name == n).unwrap().recipe.clone();
    let ramp = gray_ramp(128, 4);
    let mid = |img: &edp_core::ImageBuf| img.pixel(80, 1);
    let neutral = pollster::block_on(r.render(&get("neutral"), None, &ramp)).unwrap();
    let cool = pollster::block_on(r.render(&get("wb_k3000"), None, &ramp)).unwrap();
    let warm = pollster::block_on(r.render(&get("wb_k12000"), None, &ramp)).unwrap();
    let magenta = pollster::block_on(r.render(&get("wb_tint_p150"), None, &ramp)).unwrap();
    let (c, w, m, n) = (mid(&cool), mid(&warm), mid(&magenta), mid(&neutral));
    assert!(c[2] > c[0], "kelvin 3000 phải xanh hơn: {c:?}");
    assert!(w[0] > w[2], "kelvin 12000 phải ấm hơn: {w:?}");
    assert!(m[1] < m[0] && m[1] < m[2], "tint +150 phải về magenta: {m:?}");
    assert!(n[0] == n[1] && n[1] == n[2], "xám trung tính phải giữ nguyên: {n:?}");
    // vùng tông: thanh dương làm sáng, thanh âm làm tối ở đúng vùng (dải xám, mọi kênh bằng nhau)
    let lum = |p: [f32; 3]| p[0];
    let at = |img: &edp_core::ImageBuf, x: u32| lum(img.pixel(x, 1));
    let sh_p = pollster::block_on(r.render(&get("zone_shadows_p100"), None, &ramp)).unwrap();
    let sh_m = pollster::block_on(r.render(&get("zone_shadows_m100"), None, &ramp)).unwrap();
    let hi_p = pollster::block_on(r.render(&get("zone_highlights_p100"), None, &ramp)).unwrap();
    let hi_m = pollster::block_on(r.render(&get("zone_highlights_m100"), None, &ramp)).unwrap();
    assert!(at(&sh_p, 24) > at(&neutral, 24) && at(&sh_m, 24) < at(&neutral, 24), "shadows ở vùng tối");
    assert!(at(&hi_p, 100) >= at(&neutral, 100) && at(&hi_m, 100) < at(&neutral, 100), "highlights ở vùng sáng");
    let cs = all.iter().find(|c| c.name == "contrast_p100").unwrap();
    let o = pollster::block_on(r.render(&cs.recipe, None, &ramp)).unwrap();
    assert!(at(&o, 24) < at(&neutral, 24), "contrast dương làm tối vùng dưới điểm trụ");
    assert!(at(&o, 110) > at(&neutral, 110), "contrast dương làm sáng vùng trên điểm trụ");
}
````

**`crates/edp-engine/tests/golden.rs`**

````rust
//! So kết quả render của từng backend native với golden đã lưu (sinh từ NVIDIA Vulkan), và các backend với nhau.
//! Chạy trên mọi ca của `cases()`.
use edp_engine::gpu::AdapterSelector;
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::path::PathBuf;

fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden")
}

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![
        ("nvidia_vulkan", AdapterSelector::nvidia_vulkan()),
        ("nvidia_dx12", AdapterSelector::nvidia_dx12()),
        ("warp", AdapterSelector::warp()),
    ]
}

#[test]
fn every_backend_matches_stored_golden() {
    let mut worst = 0.0f64;
    let mut worst_level = 0u32;
    let mut count = 0;
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for case in cases() {
            let lut = lut_for(&case.recipe);
            for (iname, img) in golden_images() {
                let path = golden_dir().join(format!("{}__{iname}.edpg", case.name));
                let golden = parse_golden(&std::fs::read(&path).unwrap_or_else(|e| panic!("thiếu golden {}: {e}", path.display()))).unwrap();
                let out = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                let d = diff(&out, &golden);
                worst = worst.max(d.max_de2000);
                worst_level = worst_level.max(d.max_level8);
                count += 1;
                assert!(within_tolerance(&d), "{bname} / {} / {iname}: ΔE2000 max {:.5}, lệch 8-bit {}", case.name, d.max_de2000, d.max_level8);
            }
        }
    }
    println!("{count} so sánh golden, ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}");
}

#[test]
fn backends_agree_with_the_reference_backend_within_tolerance() {
    let mut reference = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let mut worst = 0.0f64;
    let mut worst_level = 0;
    for (bname, sel) in backends().into_iter().skip(1) {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for case in cases() {
            let lut = lut_for(&case.recipe);
            for (iname, img) in golden_images() {
                let a = pollster::block_on(reference.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                let b = pollster::block_on(r.render(&case.recipe, lut.as_ref(), &img)).unwrap();
                let d = diff(&a, &b);
                worst = worst.max(d.max_de2000);
                worst_level = worst_level.max(d.max_level8);
                assert!(within_tolerance(&d), "{bname} vs nvidia_vulkan / {} / {iname}: ΔE2000 max {:.5}, lệch 8-bit {}", case.name, d.max_de2000, d.max_level8);
            }
        }
    }
    println!("lệch giữa backend và NVIDIA Vulkan: ΔE2000 tối đa {worst:.6}, 8-bit tối đa {worst_level}");
}
````

**`crates/edp-wasm/src/lib.rs`**

````rust
//! edp-wasm: binding wasm-bindgen của edp-engine cho trình duyệt (WebGPU).
//! Chỉ có nội dung trên target wasm32; trên native crate này rỗng để workspace vẫn build được.
#![cfg(target_arch = "wasm32")]

use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::{list_adapters, AdapterSelector};
use edp_engine::reference::lut::Lut3D;
use edp_engine::Renderer;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    /// Một Renderer dùng lại cho mọi lần gọi: tạo thiết bị WebGPU mới cho mỗi lần render làm Dawn/D3D12 hết bộ nhớ
    /// (`E_OUTOFMEMORY` ở `requestDevice`) sau khoảng 64 lần gọi (quan sát ở GĐ1b1).
    static RENDERER: RefCell<Option<Renderer>> = const { RefCell::new(None) };
}

async fn take_renderer() -> Result<Renderer, String> {
    if let Some(r) = RENDERER.with(|c| c.borrow_mut().take()) {
        return Ok(r);
    }
    Renderer::new(&AdapterSelector::browser()).await
}

/// Tên adapter WebGPU và giới hạn, dạng văn bản một dòng, để ghi vào báo cáo.
#[wasm_bindgen]
pub async fn adapter_info() -> Result<String, JsValue> {
    let list = list_adapters().await;
    let a = list.first().ok_or_else(|| JsValue::from_str("không có adapter WebGPU"))?;
    Ok(format!(
        "{} | {} | tex2d_max={} | buffer_max={} | rgba16float_storage_write={}",
        a.name, a.backend, a.max_texture_dimension_2d, a.max_buffer_size, a.rgba16float_storage_write
    ))
}

/// Render ảnh RGB float32 xen kẽ (linear Rec.2020) theo Recipe JSON; `cube_text` rỗng nếu Recipe không có LUT.
/// Trả về RGB float32 xen kẽ (sRGB mã hóa, 0..1). Các lần gọi phải tuần tự (không gọi chồng nhau).
#[wasm_bindgen]
pub async fn render_rgb(width: u32, height: u32, rgb: Vec<f32>, recipe_json: String, cube_text: String) -> Result<Vec<f32>, JsValue> {
    let err = |e: String| JsValue::from_str(&e);
    let recipe = Recipe::from_json(&recipe_json).map_err(err)?;
    let image = ImageBuf::new(width, height, rgb).map_err(err)?;
    let lut = if cube_text.trim().is_empty() { None } else { Some(Lut3D::parse_cube(&cube_text).map_err(err)?) };
    let mut r = take_renderer().await.map_err(err)?;
    let out = r.render(&recipe, lut.as_ref(), &image).await;
    RENDERER.with(|c| *c.borrow_mut() = Some(r));
    Ok(out.map_err(err)?.data)
}
````

**`tools/browser-test/index.html`**

````html
<!doctype html>
<html lang="vi">
<head><meta charset="utf-8"><title>EDP GĐ1a browser test</title></head>
<body>
<pre id="log">đang chạy...</pre>
<script type="module">
  window.__done = false;
  window.__error = null;
  window.__adapter = null;
  const log = (m) => { document.getElementById('log').textContent += '\n' + m; };
  (async () => {
    try {
      const params = new URLSearchParams(location.search);
      const browser = params.get('name');
      if (!/^[a-z0-9_]+$/.test(browser || '')) throw new Error('thiếu hoặc sai tham số name');
      const { default: init, adapter_info, render_rgb } = await import('./pkg/edp_wasm.js');
      await init();
      window.__adapter = await adapter_info();
      // Trình duyệt không đưa tên adapter qua wgpu; đọc thẳng từ WebGPU để biết GPU nào được dùng.
      const a = await navigator.gpu.requestAdapter();
      const i = a && a.info ? a.info : {};
      window.__adapter_js = JSON.stringify({ vendor: i.vendor, architecture: i.architecture, device: i.device, description: i.description });
      const manifest = await (await fetch('inputs/manifest.json')).json();
      const inputs = new Map();
      const cubes = new Map();
      let n = 0;
      for (const c of manifest.cases) {
        if (!inputs.has(c.input)) {
          inputs.set(c.input, new Float32Array(await (await fetch('inputs/' + c.input)).arrayBuffer()));
        }
        let cube = '';
        if (c.cube) {
          if (!cubes.has(c.cube)) cubes.set(c.cube, await (await fetch('inputs/' + c.cube)).text());
          cube = cubes.get(c.cube);
        }
        const out = await render_rgb(c.width, c.height, inputs.get(c.input), c.recipe, cube);
        const resp = await fetch('/result?name=' + browser + '&key=' + encodeURIComponent(c.key), { method: 'POST', body: new Uint8Array(out.buffer, out.byteOffset, out.byteLength) });
        if (!resp.ok) throw new Error('POST thất bại cho ' + c.key + ': ' + resp.status);
        n++;
      }
      log('xong ' + n + ' ca');
      window.__done = true;
    } catch (e) {
      window.__error = String(e && e.stack ? e.stack : e);
      log('LỖI: ' + window.__error);
    }
  })();
</script>
</body>
</html>
````

Xóa: `rm /e/Project/EDP/crates/edp-engine/examples/tone_diag.rs`

- [ ] **Bước 3: Build mọi target.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo build --workspace --all-targets -j 2 2>&1 | grep -E "^(warning|error)" -A8 | head -30; echo build-xong
```

Kỳ vọng: không có dòng `warning` hay `error`, chỉ `build-xong`.

- [ ] **Bước 4: Test thư viện.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-core -p edp-engine --lib -j 2 -- --test-threads=1 2>&1 | grep -E "test result|FAILED|panicked"
```

Kỳ vọng: `edp-core` `13 passed`; `edp-engine` lib `60 passed`.

- [ ] **Bước 5: Sinh lại golden và so từng byte với bản cũ.**

```bash
rm -f /e/Project/EDP/crates/edp-engine/tests/golden/*.edpg /e/Project/EDP/crates/edp-engine/tests/golden/manifest.json
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo run --release -j 2 -q -p edp-engine --example make_golden 2>&1 | tail -1 && py -3 /e/tools/tmp/golden_cmp.py /e/Project/EDP/crates/edp-engine/tests/golden /e/tools/tmp/golden_b1 strip_A
```

Kỳ vọng: `đã ghi 190 golden vào ...`; rồi `golden mới: 190; giống từng byte với bản cũ tương ứng: 190; khác hoặc thiếu: 0; golden cũ: 225` và `ca có tệp khác hoặc mới: []`. (Kiểm 0 của spec: golden của các ca A giữ giống từng byte; 35 tệp cũ biến mất vì là ca B hoặc ca trùng `curve_s_A`.) Nếu có tệp khác: **BLOCKED**, báo kèm đầu ra.

- [ ] **Bước 6: Toàn bộ test và wasm.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test --workspace --release -j 2 -- --test-threads=1 --nocapture 2>&1 | grep -E "Running|test result|FAILED|panicked|so sánh golden|backend .*: [0-9]+ ca|lệch giữa"
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo build -j 2 -p edp-wasm --target wasm32-unknown-unknown --release 2>&1 | tail -1
```

Kỳ vọng (khi kiểm chứng): `edp_core` 13; `edp_engine` lib 60; `b1_parity` 4 (mỗi backend `38 ca`, ΔE2000 tối đa nhỏ hơn 1, lệch 8-bit tối đa 1; ghi số của bạn); `golden` 2 (`570 so sánh golden`, ΔE2000 tối đa nhỏ hơn 1, lệch 1); `gpu_parity` 3 (0.099952, 1 bậc); wasm `Finished release`.

- [ ] **Bước 7: Báo cáo Task 1** (trạng thái; đầu ra từng bước; số tệp golden; kết quả so byte).


### Task 2: Gamut mapping tham chiếu (`reference/gamut.rs`)

**Spec:** mục 3.8, 3.9, 4 (kiểm gamut mapping). **Phụ thuộc:** Task 1. **Files:**
- Tạo: `crates/edp-engine/src/reference/gamut.rs`
- Sửa: `crates/edp-engine/src/reference/mod.rs` (thêm đúng một dòng `pub mod gamut;` ngay sau dòng `pub mod curve;`)

**Interfaces:**
- Produces: `edp_engine::reference::gamut::{GAMUT_ALPHA, GAMUT_EPS_IN, GAMUT_C_EPS, CUSP_STEPS, LMS_FROM_SRGB_O, LMSP_FROM_LAB_O, SRGB_FROM_LMS_O, srgb_to_oklab_o, oklab_o_to_srgb, in_gamut, polar, adaptive_l0, clip_bisect, max_saturation_halley, find_cusp, find_gamut_intersection, clip_halley, map_rec2020_to_srgb_gamut}`. `map_rec2020_to_srgb_gamut(rgb) -> Vec3` là hàm dùng ở Task 4: pixel trong gam trả nguyên giá trị.

- [ ] **Bước 1: Tạo `crates/edp-engine/src/reference/gamut.rs`** (đã có cả test; giấy phép MIT của mã Ottosson nằm ở đầu tệp, giữ nguyên).

**`crates/edp-engine/src/reference/gamut.rs`**

````rust
//! Gamut mapping cho đích sRGB: đưa màu ngoài gam sRGB về trong gam, giữ hue (spec GĐ1b2 mục 3.8).
//!
//! Thuật toán: Björn Ottosson, "sRGB gamut clipping", https://bottosson.github.io/posts/gamutclipping/
//! (đăng 25 tháng 1 năm 2021), phương pháp "adaptive L0, độc lập hue" với alpha = 0.05 (giá trị tác giả khuyến nghị).
//! Mã nguồn trên trang đó theo giấy phép MIT:
//!
//!   Copyright (c) 2021 Björn Ottosson
//!   Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
//!   documentation files (the "Software"), to deal in the Software without restriction, including without limitation
//!   the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and
//!   to permit persons to whom the Software is furnished to do so, subject to the following conditions:
//!   The above copyright notice and this permission notice shall be included in all copies or substantial portions of
//!   the Software.
//!   THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO
//!   THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//!   AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
//!   TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//!
//! Các hằng số dưới đây được chép từ trang đó qua công cụ đọc web (không tải trực tiếp); độ đúng được kiểm bằng test
//! (nghịch đảo ma trận, độ bão hòa tối đa tìm bằng chia đôi, so với tham chiếu chia đôi).
//!
//! Hai bản cài đặt trong tệp này:
//! - `clip_bisect`: THAM CHIẾU của dự án. Tìm giao điểm với biên gam bằng quét và chia đôi, không dùng đa thức, bước
//!   Halley hay công thức cusp. Chỉ công thức `L0` dùng chung với tác giả.
//! - `clip_halley`: bản chép đúng thuật toán của tác giả (f64), chỉ dùng để kiểm và để chẩn đoán shader.
use super::color::*;

/// alpha của adaptive L0 (tác giả: "a good default choice would be adaptive L0 with alpha = 0.05").
pub const GAMUT_ALPHA: f64 = 0.05;
/// Một pixel có mọi kênh sRGB tuyến tính trong [-GAMUT_EPS_IN, 1 + GAMUT_EPS_IN] được coi là trong gam và giữ nguyên
/// (tránh kích hoạt nhánh vì nhiễu làm tròn float; đầu ra vẫn được cắt về [0,1] ở bước cuối).
pub const GAMUT_EPS_IN: f64 = 1e-6;
/// Số bước Halley cho độ bão hòa tối đa của cusp. Tác giả dùng 1 và viết "otherwise do two/three steps"; ở đây dùng 2
/// vì đã đo: 1 bước cho sai khác đầu ra tới 6.2e-3 so với tham chiếu chia đôi, 2 bước còn 2.5e-5 (test `halley_agrees_...`).
pub const CUSP_STEPS: usize = 2;
/// Chroma tối thiểu khi chuẩn hóa hướng (a, b) (tác giả dùng 0.00001).
pub const GAMUT_C_EPS: f64 = 1e-5;

/// Ma trận linear sRGB -> LMS của tác giả (trước căn bậc ba).
pub const LMS_FROM_SRGB_O: Mat3 = [
    [0.4122214708, 0.5363325363, 0.0514459929],
    [0.2119034982, 0.6806995451, 0.1073969566],
    [0.0883024619, 0.2817188376, 0.6299787005],
];
/// Ma trận LMS' (sau căn bậc ba) <- Lab của tác giả: l' = L + 0.3963377774 a + 0.2158037573 b, ...
pub const LMSP_FROM_LAB_O: Mat3 = [
    [1.0, 0.3963377774, 0.2158037573],
    [1.0, -0.1055613458, -0.0638541728],
    [1.0, -0.0894841775, -1.2914855480],
];
/// Ma trận LMS -> linear sRGB của tác giả.
pub const SRGB_FROM_LMS_O: Mat3 = [
    [4.0767416621, -3.3077115913, 0.2309699292],
    [-1.2684380046, 2.6097574011, -0.3413193965],
    [-0.0041960863, -0.7034186147, 1.7076147010],
];

/// linear sRGB -> Oklab theo ma trận của tác giả (dùng cùng hằng số với các hệ số giao điểm).
pub fn srgb_to_oklab_o(rgb: Vec3) -> Vec3 {
    let lms = mat_vec(&LMS_FROM_SRGB_O, &rgb);
    mat_vec(&OKLAB_M2, &[lms[0].cbrt(), lms[1].cbrt(), lms[2].cbrt()])
}

/// Oklab -> linear sRGB theo ma trận của tác giả.
pub fn oklab_o_to_srgb(lab: Vec3) -> Vec3 {
    let lp = mat_vec(&LMSP_FROM_LAB_O, &lab);
    mat_vec(&SRGB_FROM_LMS_O, &[lp[0] * lp[0] * lp[0], lp[1] * lp[1] * lp[1], lp[2] * lp[2] * lp[2]])
}

pub fn in_gamut(rgb: &Vec3) -> bool {
    rgb.iter().all(|v| *v >= -GAMUT_EPS_IN && *v <= 1.0 + GAMUT_EPS_IN)
}

fn sgn(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// (L, C dùng cho đường chiếu, a, b hướng ĐƠN VỊ). SỬA SO VỚI MÃ CỦA TÁC GIẢ: mã gốc chia (a, b) cho max(eps, C),
/// nên với màu gần xám (C < eps, ví dụ trắng cháy sáng) (a, b) không còn là vector đơn vị và các hệ số giao điểm cho
/// kết quả vô nghĩa (đã đo: t = 1e30, đầu ra cỡ 1e89 với rgb = (-0.2, -0.2, -0.2)). Ở đây hướng luôn là vector đơn vị
/// (hướng (1, 0) nếu chroma bằng 0); C dùng cho đường chiếu vẫn là max(C, GAMUT_C_EPS) như tác giả.
pub fn polar(rgb: Vec3) -> (f64, f64, f64, f64) {
    let lab = srgb_to_oklab_o(rgb);
    let c_raw = (lab[1] * lab[1] + lab[2] * lab[2]).sqrt();
    let (a_, b_) = if c_raw > 1e-30 { (lab[1] / c_raw, lab[2] / c_raw) } else { (1.0, 0.0) };
    (lab[0], c_raw.max(GAMUT_C_EPS), a_, b_)
}

/// L0 của phương pháp adaptive L0 độc lập hue (công thức của tác giả).
pub fn adaptive_l0(l1: f64, c1: f64, alpha: f64) -> f64 {
    let ld = l1 - 0.5;
    let e1 = 0.5 + ld.abs() + alpha * c1;
    0.5 * (1.0 + sgn(ld) * (e1 - (e1 * e1 - 2.0 * ld.abs()).sqrt()))
}

/// THAM CHIẾU: đưa `rgb` (linear sRGB) về trong gam bằng quét rồi chia đôi trên đường chiếu
/// L = L0 (1 - t) + t L1, C = t C1, giữ nguyên hướng (a, b). Pixel trong gam trả về nguyên giá trị.
pub fn clip_bisect(rgb: Vec3, alpha: f64) -> Vec3 {
    if in_gamut(&rgb) {
        return rgb;
    }
    let (l1, c1, a_, b_) = polar(rgb);
    let l0 = adaptive_l0(l1, c1, alpha);
    let at = |t: f64| oklab_o_to_srgb([l0 * (1.0 - t) + t * l1, t * c1 * a_, t * c1 * b_]);
    let inside = |v: &Vec3| v.iter().all(|x| *x >= 0.0 && *x <= 1.0);
    // quét tìm t đầu tiên (từ phía trục xám) mà điểm ra ngoài gam, rồi chia đôi trong đoạn đó
    let n = 512;
    let (mut lo, mut hi) = (0.0, 1.0);
    for i in 1..=n {
        let t = i as f64 / n as f64;
        if !inside(&at(t)) {
            hi = t;
            lo = (i - 1) as f64 / n as f64;
            break;
        }
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if inside(&at(mid)) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(lo)
}

/// Độ bão hòa tối đa S = C/L của một hue (a, b CHUẨN HÓA ĐƠN VỊ) còn nằm trong sRGB: đa thức rồi `steps` bước Halley.
/// Tác giả dùng 1 bước ("should be sufficient for most applications, otherwise do two/three steps").
pub fn max_saturation_halley(a: f64, b: f64, steps: usize) -> f64 {
    let (k, w): ([f64; 5], [f64; 3]) = if -1.88170328 * a - 0.80936493 * b > 1.0 {
        ([1.19086277, 1.76576728, 0.59662641, 0.75515197, 0.56771245], [4.0767416621, -3.3077115913, 0.2309699292])
    } else if 1.81444104 * a - 1.19445276 * b > 1.0 {
        ([0.73956515, -0.45954404, 0.08285427, 0.12541070, 0.14503204], [-1.2684380046, 2.6097574011, -0.3413193965])
    } else {
        ([1.35733652, -0.00915799, -1.15130210, -0.50559606, 0.00692167], [-0.0041960863, -0.7034186147, 1.7076147010])
    };
    let mut s = k[0] + k[1] * a + k[2] * b + k[3] * a * a + k[4] * a * b;
    let k_l = 0.3963377774 * a + 0.2158037573 * b;
    let k_m = -0.1055613458 * a - 0.0638541728 * b;
    let k_s = -0.0894841775 * a - 1.2914855480 * b;
    for _ in 0..steps {
        let (l_, m_, s_) = (1.0 + s * k_l, 1.0 + s * k_m, 1.0 + s * k_s);
        let (l, m, ss) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
        let (l_ds, m_ds, s_ds) = (3.0 * k_l * l_ * l_, 3.0 * k_m * m_ * m_, 3.0 * k_s * s_ * s_);
        let (l_ds2, m_ds2, s_ds2) = (6.0 * k_l * k_l * l_, 6.0 * k_m * k_m * m_, 6.0 * k_s * k_s * s_);
        let f = w[0] * l + w[1] * m + w[2] * ss;
        let f1 = w[0] * l_ds + w[1] * m_ds + w[2] * s_ds;
        let f2 = w[0] * l_ds2 + w[1] * m_ds2 + w[2] * s_ds2;
        s -= f * f1 / (f1 * f1 - 0.5 * f * f2);
    }
    s
}

/// (L_cusp, C_cusp) của một hue (a, b chuẩn hóa).
pub fn find_cusp(a: f64, b: f64) -> (f64, f64) {
    let s_cusp = max_saturation_halley(a, b, CUSP_STEPS);
    let rgb = oklab_o_to_srgb([1.0, s_cusp * a, s_cusp * b]);
    let l_cusp = (1.0 / rgb[0].max(rgb[1]).max(rgb[2])).cbrt();
    (l_cusp, l_cusp * s_cusp)
}

/// Giao điểm của đường L = L0 (1 - t) + t L1, C = t C1 với biên gam sRGB (tác giả).
pub fn find_gamut_intersection(a: f64, b: f64, l1: f64, c1: f64, l0: f64) -> f64 {
    let (cusp_l, cusp_c) = find_cusp(a, b);
    if (l1 - l0) * cusp_c - (cusp_l - l0) * c1 <= 0.0 {
        return cusp_c * l0 / (c1 * cusp_l + cusp_c * (l0 - l1));
    }
    let mut t = cusp_c * (l0 - 1.0) / (c1 * (cusp_l - 1.0) + cusp_c * (l0 - l1));
    let (dl, dc) = (l1 - l0, c1);
    let k_l = 0.3963377774 * a + 0.2158037573 * b;
    let k_m = -0.1055613458 * a - 0.0638541728 * b;
    let k_s = -0.0894841775 * a - 1.2914855480 * b;
    let (l_dt, m_dt, s_dt) = (dl + dc * k_l, dl + dc * k_m, dl + dc * k_s);
    let l = l0 * (1.0 - t) + t * l1;
    let c = t * c1;
    let (l_, m_, s_) = (l + c * k_l, l + c * k_m, l + c * k_s);
    let (lc, mc, sc) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    let (ldt, mdt, sdt) = (3.0 * l_dt * l_ * l_, 3.0 * m_dt * m_ * m_, 3.0 * s_dt * s_ * s_);
    let (ldt2, mdt2, sdt2) = (6.0 * l_dt * l_dt * l_, 6.0 * m_dt * m_dt * m_, 6.0 * s_dt * s_dt * s_);
    let comp = |w: [f64; 3]| -> f64 {
        let r = w[0] * lc + w[1] * mc + w[2] * sc - 1.0;
        let r1 = w[0] * ldt + w[1] * mdt + w[2] * sdt;
        let r2 = w[0] * ldt2 + w[1] * mdt2 + w[2] * sdt2;
        let u = r1 / (r1 * r1 - 0.5 * r * r2);
        if u >= 0.0 {
            -r * u
        } else {
            1e30
        }
    };
    let t_r = comp([4.0767416621, -3.3077115913, 0.2309699292]);
    let t_g = comp([-1.2684380046, 2.6097574011, -0.3413193965]);
    let t_b = comp([-0.0041960863, -0.7034186147, 1.7076147010]);
    t += t_r.min(t_g.min(t_b));
    t
}

/// Bản chép thuật toán của tác giả (f64): chỉ để kiểm và chẩn đoán shader, KHÔNG phải tham chiếu của dự án.
pub fn clip_halley(rgb: Vec3, alpha: f64) -> Vec3 {
    if in_gamut(&rgb) {
        return rgb;
    }
    let (l1, c1, a_, b_) = polar(rgb);
    let l0 = adaptive_l0(l1, c1, alpha);
    let t = find_gamut_intersection(a_, b_, l1, c1, l0);
    let lc = l0 * (1.0 - t) + t * l1;
    let cc = t * c1;
    oklab_o_to_srgb([lc, cc * a_, cc * b_])
}

/// Gamut mapping cho một pixel linear Rec.2020 (đích sRGB), dùng tham chiếu chia đôi. Pixel trong gam trả nguyên.
pub fn map_rec2020_to_srgb_gamut(rgb: Vec3) -> Vec3 {
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    if in_gamut(&s) {
        return rgb;
    }
    mat_vec(&srgb_to_rec2020(), &clip_bisect(s, GAMUT_ALPHA))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hue_dir(rgb: Vec3) -> (f64, f64) {
        let lab = srgb_to_oklab_o(rgb);
        let c = (lab[1] * lab[1] + lab[2] * lab[2]).sqrt();
        (lab[1] / c, lab[2] / c)
    }

    fn max_abs_diff_mat(a: &Mat3, b: &Mat3) -> f64 {
        let mut m: f64 = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                m = m.max((a[i][j] - b[i][j]).abs());
            }
        }
        m
    }

    #[test]
    fn author_matrices_are_consistent_inverses() {
        // ma trận của tác giả có 10 chữ số: nghịch đảo của nhau trong sai số làm tròn
        let d = max_abs_diff_mat(&mat_inv(&LMS_FROM_SRGB_O), &SRGB_FROM_LMS_O);
        assert!(d < 2e-7, "sRGB<->LMS: {d}");
        let d2 = max_abs_diff_mat(&mat_inv(&OKLAB_M2), &LMSP_FROM_LAB_O);
        assert!(d2 < 2e-7, "Lab<->LMS': {d2}");
    }

    #[test]
    fn author_srgb_matrix_matches_project_derivation_within_declared_error() {
        // M1 (XYZ -> LMS) nhân sRGB -> XYZ suy ra từ primaries: cùng định nghĩa, khác cách làm tròn
        let derived = mat_mul(&OKLAB_M1, &srgb_to_xyz());
        let d = max_abs_diff_mat(&derived, &LMS_FROM_SRGB_O);
        assert!(d < 5e-4, "lệch ma trận sRGB->LMS giữa tác giả và dự án: {d}");
        println!("lệch tối đa ma trận sRGB->LMS (tác giả so với suy ra từ M1 và primaries): {d:e}");
    }

    #[test]
    fn max_saturation_matches_brute_force_over_all_hues() {
        // độ bão hòa tối đa S: lớn nhất sao cho oklab(L=1, S a, S b) còn có mọi kênh sRGB >= 0
        let mut worst: f64 = 0.0;
        let mut worst_h = 0.0;
        for h in 0..720 {
            let ang = (h as f64 * 0.5).to_radians();
            let (a, b) = (ang.cos(), ang.sin());
            let ok = |s: f64| oklab_o_to_srgb([1.0, s * a, s * b]).iter().all(|v| *v >= 0.0);
            let (mut lo, mut hi) = (0.0, 5.0);
            for _ in 0..100 {
                let mid = 0.5 * (lo + hi);
                if ok(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let e = (max_saturation_halley(a, b, CUSP_STEPS) - lo).abs();
            if e > worst {
                worst = e;
                worst_h = h as f64 * 0.5;
            }
        }
        println!("sai lệch tối đa của độ bão hòa tối đa (Halley so với chia đôi): {worst:e} tại hue {worst_h} độ");
        assert!(worst < 2e-4, "{worst} tại {worst_h}");
    }

    #[test]
    fn in_gamut_pixels_are_returned_unchanged() {
        for rgb in [[0.2, 0.5, 0.9], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [1.0000005, 0.3, -0.0000005]] {
            assert_eq!(clip_bisect(rgb, GAMUT_ALPHA), rgb);
            assert_eq!(clip_halley(rgb, GAMUT_ALPHA), rgb);
        }
    }

    #[test]
    fn bisect_output_is_in_gamut_and_keeps_hue() {
        let mut n = 0;
        for r in [-0.3, -0.05, 0.0, 0.4, 1.0, 1.6, 4.0] {
            for g in [-0.3, -0.05, 0.0, 0.4, 1.0, 1.6, 4.0] {
                for b in [-0.3, -0.05, 0.0, 0.4, 1.0, 1.6, 4.0] {
                    let rgb = [r, g, b];
                    if in_gamut(&rgb) {
                        continue;
                    }
                    let o = clip_bisect(rgb, GAMUT_ALPHA);
                    assert!(o.iter().all(|v| v.is_finite() && *v >= -1e-12 && *v <= 1.0 + 1e-12), "{rgb:?} -> {o:?}");
                    let lab = srgb_to_oklab_o(rgb);
                    if (lab[1] * lab[1] + lab[2] * lab[2]).sqrt() > 1e-3 {
                        let (a0, b0) = hue_dir(rgb);
                        let lab_o = srgb_to_oklab_o(o);
                        let co = (lab_o[1] * lab_o[1] + lab_o[2] * lab_o[2]).sqrt();
                        if co > 1e-3 {
                            let (a1, b1) = (lab_o[1] / co, lab_o[2] / co);
                            assert!((a0 - a1).abs() < 1e-4 && (b0 - b1).abs() < 1e-4, "hue đổi: {rgb:?} -> {o:?}");
                        }
                    }
                    n += 1;
                }
            }
        }
        assert!(n > 100, "{n}");
    }

    #[test]
    fn halley_agrees_with_bisect_reference() {
        let mut worst: f64 = 0.0;
        let mut worst_in = [0.0; 3];
        let mut n = 0;
        let vals = [-0.2, -0.02, 0.0, 0.1, 0.5, 0.9, 1.0, 1.3, 2.0, 6.0];
        for &r in &vals {
            for &g in &vals {
                for &b in &vals {
                    let rgb = [r, g, b];
                    if in_gamut(&rgb) {
                        continue;
                    }
                    let (x, y) = (clip_bisect(rgb, GAMUT_ALPHA), clip_halley(rgb, GAMUT_ALPHA));
                    let d = (0..3).map(|c| (x[c] - y[c]).abs()).fold(0.0, f64::max);
                    if d > worst {
                        worst = d;
                        worst_in = rgb;
                    }
                    n += 1;
                }
            }
        }
        println!("{n} pixel ngoài gam: sai khác tối đa Halley so với chia đôi {worst:e} tại {worst_in:?}");
        assert!(worst < 1e-4, "{worst} tại {worst_in:?}");
    }

    #[test]
    fn continuous_across_the_gamut_boundary() {
        // đi từ trong gam ra ngoài theo một đường: đầu ra không nhảy
        let a = [0.9, 0.2, 0.1];
        let b = [1.6, -0.1, 0.05];
        let mut prev = clip_bisect(a, GAMUT_ALPHA);
        let mut worst: f64 = 0.0;
        for i in 1..=20000 {
            let t = i as f64 / 20000.0;
            let p = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])];
            let o = clip_bisect(p, GAMUT_ALPHA);
            let d = (0..3).map(|c| (o[c] - prev[c]).abs()).fold(0.0, f64::max);
            worst = worst.max(d);
            prev = o;
        }
        println!("bước nhảy lớn nhất khi đi qua biên gam: {worst:e}");
        assert!(worst < 5e-3, "{worst}");
    }

    #[test]
    fn extreme_inputs_give_finite_in_gamut_output() {
        for rgb in [[1e4, 1e4, 1e4], [1e6, 0.0, 0.0], [-5.0, -5.0, -5.0], [3.0, 3.0, 3.0], [0.0, 1e-9, 7.0], [-1e-3, -1e-3, 2.0], [1e-12, 2.0, 1e-12]] {
            for f in [clip_bisect as fn(Vec3, f64) -> Vec3, clip_halley as fn(Vec3, f64) -> Vec3] {
                let o = f(rgb, GAMUT_ALPHA);
                assert!(o.iter().all(|v| v.is_finite()), "{rgb:?} -> {o:?}");
            }
            let o = clip_bisect(rgb, GAMUT_ALPHA);
            assert!(o.iter().all(|v| *v >= -1e-12 && *v <= 1.0 + 1e-12), "{rgb:?} -> {o:?}");
        }
    }

    #[test]
    fn rec2020_wrapper_keeps_in_gamut_pixels_bit_exact_and_maps_saturated_ones() {
        let inside = [0.2, 0.3, 0.1];
        assert_eq!(map_rec2020_to_srgb_gamut(inside), inside);
        // xanh lục bão hòa của Rec.2020 nằm ngoài sRGB
        let sat = [0.0, 0.8, 0.0];
        let o = map_rec2020_to_srgb_gamut(sat);
        let s = mat_vec(&rec2020_to_srgb(), &o);
        assert!(s.iter().all(|v| *v >= -1e-9 && *v <= 1.0 + 1e-9), "{s:?}");
        assert_ne!(o, sat);
    }
}
````

- [ ] **Bước 2: Chạy test TRƯỚC khi đăng ký module (phải không thấy test nào của gamut), rồi đăng ký.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-engine --lib -j 2 -- --test-threads=1 2>&1 | grep -E "test result|gamut"
```

Kỳ vọng: `60 passed` và không có dòng `gamut` (tệp chưa thuộc crate).

Thêm một dòng `pub mod gamut;` vào `crates/edp-engine/src/reference/mod.rs` ngay sau dòng `pub mod curve;` (công cụ Edit).

- [ ] **Bước 3: Chạy test gamut và ghi số đo.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-engine --lib gamut -j 2 -- --nocapture --test-threads=1 2>&1 | grep -E "lệch|sai|bước nhảy|pixel ngoài|test result|FAILED|panicked"
```

Kỳ vọng: `11 passed` (bộ lọc `gamut` khớp 9 test của `reference::gamut` và 2 test sẵn có có chữ `gamut` trong tên); số đo (khi kiểm chứng): lệch ma trận sRGB->LMS `3.0217e-4`; sai lệch độ bão hòa tối đa `8.6069e-5` tại hue 264 độ; `875 pixel ngoài gam: sai khác tối đa Halley so với chia đôi 2.4890e-5`; bước nhảy lớn nhất qua biên gam `3.5e-5`. Mọi bất đẳng thức trong test phải đạt; số của bạn có thể khác nhẹ nhưng phải nhỏ hơn ngưỡng trong test (ghi số vào báo cáo).

- [ ] **Bước 4: Test toàn thư viện.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-engine --lib -j 2 -- --test-threads=1 2>&1 | grep -E "test result|FAILED|panicked|^warning|^error"
```

Kỳ vọng: `69 passed`.

- [ ] **Bước 5: Báo cáo Task 2** (trạng thái; đầu ra Bước 2 đến 4; số đo).


### Task 3: Recipe màu, tham số và phép màu tham chiếu

**Spec:** mục 3.2 đến 3.7, 4 (test tính chất 1 đến 5, 7). **Phụ thuộc:** Task 2. **Files:**
- Sửa (thay toàn bộ): `crates/edp-core/src/recipe.rs`, `crates/edp-engine/src/params.rs`
- Tạo: `crates/edp-engine/src/reference/coloradj.rs`
- Sửa: `crates/edp-engine/src/reference/mod.rs` (thêm đúng một dòng `pub mod coloradj;` ngay sau dòng `pub mod color;`)

**Interfaces:**
- Produces: `edp_core::recipe::{Color, Hsl, HslBand, GradeWheel, Grade}` và `Recipe.color`; `params::{COLOR_GATE_C, VIB_*, HSL_CENTERS, HSL_HUE_RANGE, HSL_LUM_RANGE, GRADE_*}`; `reference::coloradj::{HslBand, Wheel, Grade, ColorOps, gate, apply_saturation, vibrance_gain, apply_vibrance, hsl_weights, apply_hsl, grade_weights, apply_grade, apply_color}`.

- [ ] **Bước 1: Thay `crates/edp-core/src/recipe.rs`** (thêm cấu trúc màu và `validate()` cho màu; test cũ giữ nguyên).

**`crates/edp-core/src/recipe.rs`**

````rust
use serde::{Deserialize, Serialize};

/// Recipe của GĐ1a, GĐ1b1 và GĐ1b2, trùng tên trường trong docs/specs/recipe.schema.json.
/// Các trường khác của schema (detail, layers...) bị bỏ qua khi đọc JSON (serde mặc định),
/// vì chưa phép nào dùng chúng.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub base: Base,
    #[serde(default)]
    pub tone: Tone,
    #[serde(default)]
    pub color: Color,
    #[serde(default)]
    pub lut: Option<Lut>,
}

fn default_version() -> u32 {
    1
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Base {
    /// Đơn vị stop (EV), khoảng −5…+5, mặc định 0. Nhân linear 2^ev.
    #[serde(default)]
    pub exposure: f64,
    #[serde(default)]
    pub wb: Wb,
}

/// Chế độ cân bằng trắng. `AsShot` và `Auto` là phép không đổi ở GĐ1b1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WbMode {
    #[default]
    AsShot,
    Auto,
    Manual,
}

/// Cân bằng trắng. `kelvin` và `tint` chỉ có tác dụng khi `mode` là `Manual`.
/// Thanh tương đối: kelvin 6500 và tint 0 là không đổi (spec GĐ1b1 mục 3.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wb {
    #[serde(default)]
    pub mode: WbMode,
    /// 2000…50000, mặc định 6500.
    #[serde(default = "default_kelvin")]
    pub kelvin: f64,
    /// −150…+150, mặc định 0. Dương là về phía magenta, âm là về phía xanh lá.
    #[serde(default)]
    pub tint: f64,
}

fn default_kelvin() -> f64 {
    6500.0
}

impl Default for Wb {
    fn default() -> Self {
        Wb { mode: WbMode::AsShot, kelvin: 6500.0, tint: 0.0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tone {
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub contrast: f64,
    #[serde(default)]
    pub highlights: f64,
    #[serde(default)]
    pub shadows: f64,
    #[serde(default)]
    pub whites: f64,
    #[serde(default)]
    pub blacks: f64,
    /// None nghĩa là đường chéo (không đổi).
    #[serde(default)]
    pub curve: Option<Curve>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Curve {
    /// 2…32 điểm (x, y) trong [0, 1], x tăng ngặt.
    pub points: Vec<[f64; 2]>,
}

/// Màu (GĐ1b2): saturation, vibrance, HSL 8 dải và color grading. Mọi giá trị vắng mặt là 0 (riêng `grade.blending` là 50).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Color {
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub vibrance: f64,
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub saturation: f64,
    #[serde(default)]
    pub hsl: Hsl,
    #[serde(default)]
    pub grade: Grade,
}

/// Một dải HSL: mỗi giá trị −100…+100, mặc định 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HslBand {
    #[serde(default)]
    pub hue: f64,
    #[serde(default)]
    pub sat: f64,
    #[serde(default)]
    pub lum: f64,
}

/// Tám dải HSL theo thứ tự hue tăng dần.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hsl {
    #[serde(default)]
    pub red: HslBand,
    #[serde(default)]
    pub orange: HslBand,
    #[serde(default)]
    pub yellow: HslBand,
    #[serde(default)]
    pub green: HslBand,
    #[serde(default)]
    pub aqua: HslBand,
    #[serde(default)]
    pub blue: HslBand,
    #[serde(default)]
    pub purple: HslBand,
    #[serde(default)]
    pub magenta: HslBand,
}

impl Hsl {
    /// Tên và giá trị của tám dải theo thứ tự hue tăng dần (red, orange, yellow, green, aqua, blue, purple, magenta).
    pub fn bands(&self) -> [(&'static str, HslBand); 8] {
        [
            ("red", self.red),
            ("orange", self.orange),
            ("yellow", self.yellow),
            ("green", self.green),
            ("aqua", self.aqua),
            ("blue", self.blue),
            ("purple", self.purple),
            ("magenta", self.magenta),
        ]
    }
}

/// Một bánh xe grading: hue 0…360, sat 0…100, lum −100…+100; mặc định 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GradeWheel {
    #[serde(default)]
    pub hue: f64,
    #[serde(default)]
    pub sat: f64,
    #[serde(default)]
    pub lum: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grade {
    #[serde(default)]
    pub shadows: GradeWheel,
    #[serde(default)]
    pub midtones: GradeWheel,
    #[serde(default)]
    pub highlights: GradeWheel,
    /// 0…100, mặc định 50.
    #[serde(default = "default_blending")]
    pub blending: f64,
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub balance: f64,
}

fn default_blending() -> f64 {
    50.0
}

impl Default for Grade {
    fn default() -> Self {
        Grade { shadows: GradeWheel::default(), midtones: GradeWheel::default(), highlights: GradeWheel::default(), blending: 50.0, balance: 0.0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lut {
    /// Ở GĐ1a: tên tệp .cube thử, không phải kho LUT.
    pub id: String,
    /// 0…100, mặc định 100.
    #[serde(default = "default_intensity")]
    pub intensity: f64,
}

fn default_intensity() -> f64 {
    100.0
}

fn in_range(v: f64, lo: f64, hi: f64) -> bool {
    !v.is_nan() && v >= lo && v <= hi
}

impl Recipe {
    pub fn from_json(s: &str) -> Result<Self, String> {
        let r: Recipe = serde_json::from_str(s).map_err(|e| format!("JSON Recipe sai: {e}"))?;
        r.validate()?;
        Ok(r)
    }

    /// Kiểm tra khoảng giá trị theo docs/specs/recipe-theme.md mục 3.
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!("version {} không được hỗ trợ (chỉ 1)", self.version));
        }
        if !in_range(self.base.exposure, -5.0, 5.0) {
            return Err(format!("base.exposure {} ngoài [-5, 5]", self.base.exposure));
        }
        if !in_range(self.base.wb.kelvin, 2000.0, 50000.0) {
            return Err(format!("base.wb.kelvin {} ngoài [2000, 50000]", self.base.wb.kelvin));
        }
        if !in_range(self.base.wb.tint, -150.0, 150.0) {
            return Err(format!("base.wb.tint {} ngoài [-150, 150]", self.base.wb.tint));
        }
        for (name, v) in [
            ("tone.contrast", self.tone.contrast),
            ("tone.highlights", self.tone.highlights),
            ("tone.shadows", self.tone.shadows),
            ("tone.whites", self.tone.whites),
            ("tone.blacks", self.tone.blacks),
        ] {
            if !in_range(v, -100.0, 100.0) {
                return Err(format!("{name} {v} ngoài [-100, 100]"));
            }
        }
        for (name, v) in [("color.vibrance", self.color.vibrance), ("color.saturation", self.color.saturation)] {
            if !in_range(v, -100.0, 100.0) {
                return Err(format!("{name} {v} ngoài [-100, 100]"));
            }
        }
        for (band, b) in self.color.hsl.bands() {
            for (field, v) in [("hue", b.hue), ("sat", b.sat), ("lum", b.lum)] {
                if !in_range(v, -100.0, 100.0) {
                    return Err(format!("color.hsl.{band}.{field} {v} ngoài [-100, 100]"));
                }
            }
        }
        let g = &self.color.grade;
        for (zone, w) in [("shadows", g.shadows), ("midtones", g.midtones), ("highlights", g.highlights)] {
            if !in_range(w.hue, 0.0, 360.0) {
                return Err(format!("color.grade.{zone}.hue {} ngoài [0, 360]", w.hue));
            }
            if !in_range(w.sat, 0.0, 100.0) {
                return Err(format!("color.grade.{zone}.sat {} ngoài [0, 100]", w.sat));
            }
            if !in_range(w.lum, -100.0, 100.0) {
                return Err(format!("color.grade.{zone}.lum {} ngoài [-100, 100]", w.lum));
            }
        }
        if !in_range(g.blending, 0.0, 100.0) {
            return Err(format!("color.grade.blending {} ngoài [0, 100]", g.blending));
        }
        if !in_range(g.balance, -100.0, 100.0) {
            return Err(format!("color.grade.balance {} ngoài [-100, 100]", g.balance));
        }
        if let Some(c) = &self.tone.curve {
            let n = c.points.len();
            if !(2..=32).contains(&n) {
                return Err(format!("tone.curve.points có {n} điểm, cần 2 đến 32"));
            }
            for (i, p) in c.points.iter().enumerate() {
                if !(0.0..=1.0).contains(&p[0]) || !(0.0..=1.0).contains(&p[1]) {
                    return Err(format!("điểm {i} {:?} ngoài [0, 1]", p));
                }
                if i > 0 && p[0] <= c.points[i - 1][0] {
                    return Err(format!("x của điểm {i} không tăng ngặt"));
                }
            }
        }
        if let Some(l) = &self.lut {
            if l.id.is_empty() {
                return Err("lut.id rỗng".into());
            }
            if !in_range(l.intensity, 0.0, 100.0) {
                return Err(format!("lut.intensity {} ngoài [0, 100]", l.intensity));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_object_gives_defaults() {
        let r = Recipe::from_json("{}").unwrap();
        assert_eq!(r.version, 1);
        assert_eq!(r.base.exposure, 0.0);
        assert_eq!(r.base.wb, Wb { mode: WbMode::AsShot, kelvin: 6500.0, tint: 0.0 });
        assert_eq!((r.tone.contrast, r.tone.highlights, r.tone.shadows, r.tone.whites, r.tone.blacks), (0.0, 0.0, 0.0, 0.0, 0.0));
        assert!(r.tone.curve.is_none());
        assert!(r.lut.is_none());
        assert_eq!(r.color, Color::default());
        assert_eq!(r.color.grade.blending, 50.0);
        assert_eq!((r.color.vibrance, r.color.saturation), (0.0, 0.0));
    }

    #[test]
    fn parses_subset_and_ignores_other_fields() {
        let j = r#"{"version":1,"base":{"exposure":1.5,"wb":{"mode":"manual","kelvin":4500,"tint":-20}},
                    "tone":{"contrast":10,"highlights":-30,"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}},
                    "color":{"vibrance":20},
                    "lut":{"id":"warm_33.cube","intensity":50}}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!(r.base.exposure, 1.5);
        assert_eq!(r.base.wb, Wb { mode: WbMode::Manual, kelvin: 4500.0, tint: -20.0 });
        assert_eq!((r.tone.contrast, r.tone.highlights), (10.0, -30.0));
        assert_eq!(r.tone.curve.as_ref().unwrap().points.len(), 3);
        assert_eq!(r.lut.as_ref().unwrap().intensity, 50.0);
    }

    #[test]
    fn json_roundtrip_keeps_everything() {
        let j = r#"{"base":{"exposure":-1,"wb":{"mode":"manual","kelvin":9000,"tint":50}},
                    "tone":{"contrast":-40,"shadows":25,"whites":-10,"blacks":100,"curve":{"points":[[0,0],[1,1]]}},
                    "lut":{"id":"x.cube","intensity":10}}"#;
        let r = Recipe::from_json(j).unwrap();
        let back = Recipe::from_json(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(r, back);
    }

    #[test]
    fn lut_intensity_defaults_to_100() {
        let r = Recipe::from_json(r#"{"lut":{"id":"x.cube"}}"#).unwrap();
        assert_eq!(r.lut.unwrap().intensity, 100.0);
    }

    #[test]
    fn rejects_out_of_range_and_bad_curves() {
        assert!(Recipe::from_json(r#"{"base":{"exposure":5.01}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"exposure":-5.01}}"#).is_err());
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0]]}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[0,1]]}}}"#).is_err()); // x không tăng ngặt
        assert!(Recipe::from_json(r#"{"tone":{"curve":{"points":[[0,0],[1,1.2]]}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"lut":{"id":"a.cube","intensity":101}}"#).is_err());
        assert!(Recipe::from_json(r#"{"lut":{"id":""}}"#).is_err());
        assert!(Recipe::from_json(r#"{"version":2}"#).is_err());
    }

    #[test]
    fn rejects_out_of_range_wb_and_tone_sliders() {
        assert!(Recipe::from_json(r#"{"base":{"wb":{"kelvin":1999.9}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"kelvin":50000.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"tint":150.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"tint":-150.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"mode":"sunny"}}}"#).is_err());
        for f in ["contrast", "highlights", "shadows", "whites", "blacks"] {
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":100.1}}}}"#)).is_err(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":-100.1}}}}"#)).is_err(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":100}}}}"#)).is_ok(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"tone":{{"{f}":-100}}}}"#)).is_ok(), "{f}");
        }
    }

    #[test]
    fn rejects_more_than_32_points() {
        let pts: Vec<String> = (0..33).map(|i| format!("[{},{}]", i as f64 / 32.0, i as f64 / 32.0)).collect();
        let j = format!(r#"{{"tone":{{"curve":{{"points":[{}]}}}}}}"#, pts.join(","));
        assert!(Recipe::from_json(&j).is_err());
    }

    #[test]
    fn parses_color_and_roundtrips() {
        let j = r#"{"color":{"vibrance":20,"saturation":-10,
                    "hsl":{"orange":{"sat":-8,"lum":8},"green":{"hue":10}},
                    "grade":{"shadows":{"hue":340,"sat":8},"highlights":{"lum":-5},"blending":70,"balance":-20}}}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!((r.color.vibrance, r.color.saturation), (20.0, -10.0));
        assert_eq!(r.color.hsl.orange, HslBand { hue: 0.0, sat: -8.0, lum: 8.0 });
        assert_eq!(r.color.hsl.green.hue, 10.0);
        assert_eq!(r.color.hsl.red, HslBand::default());
        assert_eq!(r.color.grade.shadows, GradeWheel { hue: 340.0, sat: 8.0, lum: 0.0 });
        assert_eq!((r.color.grade.blending, r.color.grade.balance), (70.0, -20.0));
        let back = Recipe::from_json(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(r, back);
        assert_eq!(r.color.hsl.bands()[1].0, "orange");
    }

    #[test]
    fn rejects_out_of_range_color_values_and_accepts_boundaries() {
        for f in ["vibrance", "saturation"] {
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"{f}":100.1}}}}"#)).is_err(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"{f}":-100.1}}}}"#)).is_err(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"{f}":100}}}}"#)).is_ok(), "{f}");
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"{f}":-100}}}}"#)).is_ok(), "{f}");
        }
        for band in ["red", "orange", "yellow", "green", "aqua", "blue", "purple", "magenta"] {
            for field in ["hue", "sat", "lum"] {
                assert!(Recipe::from_json(&format!(r#"{{"color":{{"hsl":{{"{band}":{{"{field}":100.1}}}}}}}}"#)).is_err(), "{band}.{field}");
                assert!(Recipe::from_json(&format!(r#"{{"color":{{"hsl":{{"{band}":{{"{field}":-100.1}}}}}}}}"#)).is_err(), "{band}.{field}");
                assert!(Recipe::from_json(&format!(r#"{{"color":{{"hsl":{{"{band}":{{"{field}":-100}}}}}}}}"#)).is_ok(), "{band}.{field}");
            }
        }
        for zone in ["shadows", "midtones", "highlights"] {
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"hue":360.1}}}}}}}}"#)).is_err());
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"hue":-0.1}}}}}}}}"#)).is_err());
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"hue":360,"sat":100,"lum":-100}}}}}}}}"#)).is_ok());
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"sat":100.1}}}}}}}}"#)).is_err());
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"sat":-0.1}}}}}}}}"#)).is_err());
            assert!(Recipe::from_json(&format!(r#"{{"color":{{"grade":{{"{zone}":{{"lum":100.1}}}}}}}}"#)).is_err());
        }
        assert!(Recipe::from_json(r#"{"color":{"grade":{"blending":100.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"color":{"grade":{"blending":-0.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"color":{"grade":{"balance":100.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"color":{"grade":{"blending":0,"balance":-100}}}"#).is_ok());
    }

    #[test]
    fn accepts_boundary_values() {
        assert!(Recipe::from_json(r#"{"base":{"exposure":5},"lut":{"id":"a.cube","intensity":0}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"base":{"exposure":-5,"wb":{"mode":"manual","kelvin":2000,"tint":-150}}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"base":{"wb":{"mode":"manual","kelvin":50000,"tint":150}}}"#).is_ok());
    }
}
````

- [ ] **Bước 2: Test `edp-core`.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-core -j 2 2>&1 | grep -E "test result|FAILED|panicked"
```

Kỳ vọng: `15 passed`.

- [ ] **Bước 3: Thay `crates/edp-engine/src/params.rs`** (thêm tham số màu; phần cũ giữ nguyên).

**`crates/edp-engine/src/params.rs`**

````rust
//! Tham số của GĐ1b1. Có hai loại, tách bạch:
//! 1. Giới hạn của mô hình có nguồn công bố (dải hợp lệ của hàm Planckian locus).
//! 2. Tham số THẨM MỸ do trợ lý đề xuất, chưa có nguồn; chủ dự án chỉnh theo mắt ở bước duyệt gói ảnh
//!    (spec GĐ1b1 mục 3.4, 3.5, 3.8). Đổi tham số ở đây là đổi cả bản tham chiếu CPU lẫn shader.

/// Xám trung bình 18 %, mốc của cửa sổ vùng tông và điểm trụ của contrast.
pub const MID_GRAY: f64 = 0.18;

/// Kelvin mà tại đó thanh cân bằng trắng là "không đổi" (thanh tương đối, spec mục 3.3).
pub const WB_REFERENCE_KELVIN: f64 = 6500.0;

/// Dải hợp lệ của xấp xỉ Planckian locus của Kim và cộng sự (CIE 1931 xy):
/// https://en.wikipedia.org/wiki/Planckian_locus mục "Approximation" (đọc 2026-11-09).
/// Recipe cho kelvin 2000 đến 50000; nhiệt độ trên giới hạn này bị KẸP ở đây vì chưa có nguồn cho 25000 đến 50000 K.
pub const WB_MODEL_MIN_KELVIN: f64 = 1667.0;
pub const WB_MODEL_MAX_KELVIN: f64 = 25000.0;

/// THẨM MỸ: |Duv| (khoảng cách trong CIE 1960 uv) ứng với tint = ±150.
pub const WB_TINT_DUV_AT_150: f64 = 0.015;

/// THẨM MỸ: contrast = ±100 ứng với gain g = 2^(±CONTRAST_RANGE).
pub const CONTRAST_RANGE: f64 = 0.75;

/// Một vùng tông: trọng số là smoothstep theo u = log2(Y / MID_GRAY) giữa `lo` và `hi`;
/// `range_ev` là số stop mà thanh ±100 đổi độ sáng ở nơi trọng số bằng 1. THẨM MỸ.
#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub lo: f64,
    pub hi: f64,
    pub range_ev: f64,
}

/// Trọng số = 1 - smoothstep(lo, hi, u): mạnh ở vùng tối.
pub const SHADOWS: Zone = Zone { lo: -5.0, hi: 0.5, range_ev: 1.5 };
/// Trọng số = smoothstep(lo, hi, u): mạnh ở vùng sáng.
pub const HIGHLIGHTS: Zone = Zone { lo: -0.5, hi: 4.0, range_ev: 1.5 };
/// Trọng số = smoothstep(lo, hi, u): chỉ vùng sáng nhất.
pub const WHITES: Zone = Zone { lo: 1.5, hi: 3.5, range_ev: 0.6 };
/// Trọng số = 1 - smoothstep(lo, hi, u): chỉ vùng tối nhất.
pub const BLACKS: Zone = Zone { lo: -7.0, hi: -3.0, range_ev: 1.0 };

// ---- GĐ1b2: tham số THẨM MỸ của các phép màu (spec GĐ1b2 mục 3.3 đến 3.7); đề xuất của trợ lý, chủ dự án chỉnh theo mắt.

/// Cổng chroma của OkLCh: smoothstep(0, COLOR_GATE_C, C) tắt dần các phép dựa trên hue khi gần xám.
pub const COLOR_GATE_C: f64 = 0.02;

/// Vibrance: tác động mạnh ở chroma thấp, giảm dần về 0 giữa VIB_C_LO và VIB_C_HI (chroma Oklab).
pub const VIB_C_LO: f64 = 0.04;
pub const VIB_C_HI: f64 = 0.20;
/// Vibrance: bảo vệ dải hue da, tâm VIB_SKIN_HUE (độ OkLCh), nửa rộng VIB_SKIN_HALF, mức giảm tối đa VIB_SKIN_PROTECT.
pub const VIB_SKIN_HUE: f64 = 55.0;
pub const VIB_SKIN_HALF: f64 = 25.0;
pub const VIB_SKIN_PROTECT: f64 = 0.5;

/// HSL 8 dải: tâm hue (độ OkLCh) của red, orange, yellow, green, aqua, blue, purple, magenta. ĐO bằng lệnh
/// (test `hsl_centers_match_the_oklch_hue_of_the_reference_colors`) từ các màu sRGB (1,0,0), (1,0.5,0), (1,1,0), (0,1,0),
/// (0,1,1), (0,0,1), (0.5,0,1), (1,0,1) qua chuỗi sRGB -> Rec.2020 -> Oklab của engine.
pub const HSL_CENTERS: [f64; 8] = [29.227136, 52.772466, 109.787449, 142.511173, 194.810828, 264.058541, 293.767875, 328.345955];
/// HSL: slider hue ±100 dịch hue tối đa ±HSL_HUE_RANGE độ; slider lum ±100 cộng ±HSL_LUM_RANGE vào L của Oklab.
pub const HSL_HUE_RANGE: f64 = 30.0;
pub const HSL_LUM_RANGE: f64 = 0.15;

/// Grading: tâm ranh giới ở L = 0,5 dịch -GRADE_BALANCE_RANGE * balance; hai ranh giới lệch ±GRADE_SPREAD; độ rộng mỗi
/// ranh giới tăng tuyến tính với blending từ GRADE_WIDTH_MIN đến GRADE_WIDTH_MAX; bánh sat 100 cộng GRADE_MAX_CHROMA
/// vào (a, b); bánh lum ±100 cộng ±GRADE_LUM_RANGE vào L.
pub const GRADE_BALANCE_RANGE: f64 = 0.25;
pub const GRADE_SPREAD: f64 = 0.20;
pub const GRADE_WIDTH_MIN: f64 = 0.05;
pub const GRADE_WIDTH_MAX: f64 = 0.25;
pub const GRADE_MAX_CHROMA: f64 = 0.06;
pub const GRADE_LUM_RANGE: f64 = 0.10;
````

- [ ] **Bước 4: Tạo `crates/edp-engine/src/reference/coloradj.rs`** (đã có cả test).

**`crates/edp-engine/src/reference/coloradj.rs`**

````rust
//! Các phép màu trong OkLCh (bản tham chiếu f64): saturation, vibrance, HSL 8 dải, color grading (spec GĐ1b2 mục 3.3
//! đến 3.7). Mọi công thức là ĐỀ XUẤT của trợ lý (không phải hành vi của phần mềm khác); tham số ở `params`.
//! Mỗi phép là hàm thuần của (L, a, b) và tham số, để GĐ3 trộn theo mask mà không viết lại.
use super::color::*;
use super::tone::smoothstep;
use crate::params::*;
use std::f64::consts::PI;

/// Một dải HSL: mỗi giá trị là slider/100 trong [-1, 1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HslBand {
    pub hue: f64,
    pub sat: f64,
    pub lum: f64,
}

/// Một bánh xe grading: hue theo độ (OkLCh), sat trong [0, 1], lum trong [-1, 1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wheel {
    pub hue_deg: f64,
    pub sat: f64,
    pub lum: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grade {
    pub shadows: Wheel,
    pub midtones: Wheel,
    pub highlights: Wheel,
    /// 0..1 (slider/100).
    pub blending: f64,
    /// -1..1 (slider/100).
    pub balance: f64,
}

impl Grade {
    /// Không bánh xe nào có tác động (sat và lum đều 0).
    pub fn is_zero(&self) -> bool {
        [self.shadows, self.midtones, self.highlights].iter().all(|w| w.sat == 0.0 && w.lum == 0.0)
    }
}

/// Mọi phép màu của một Recipe. `hsl` và `grade` là `None` khi không có tác động.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorOps {
    /// slider/100.
    pub saturation: f64,
    /// slider/100.
    pub vibrance: f64,
    pub hsl: Option<[HslBand; 8]>,
    pub grade: Option<Grade>,
}

impl ColorOps {
    pub fn is_identity(&self) -> bool {
        self.saturation == 0.0 && self.vibrance == 0.0 && self.hsl.is_none() && self.grade.is_none()
    }
}

fn chroma_hue(lab: Vec3) -> (f64, f64) {
    let c = (lab[1] * lab[1] + lab[2] * lab[2]).sqrt();
    (c, lab[2].atan2(lab[1]).to_degrees().rem_euclid(360.0))
}

fn from_chroma_hue(l: f64, c: f64, h_deg: f64) -> Vec3 {
    let h = h_deg.to_radians();
    [l, c * h.cos(), c * h.sin()]
}

/// Cổng chroma: gần xám thì hue không có nghĩa nên các phép dựa trên hue tắt dần về 0.
pub fn gate(c: f64) -> f64 {
    smoothstep(0.0, COLOR_GATE_C, c)
}

/// Saturation: chroma nhân (1 + s). L và hue giữ nguyên.
pub fn apply_saturation(lab: Vec3, s: f64) -> Vec3 {
    let k = 1.0 + s;
    [lab[0], lab[1] * k, lab[2] * k]
}

/// Hiệu hue theo vòng tròn trong (-180, 180].
fn hue_diff(a: f64, b: f64) -> f64 {
    (a - b + 540.0).rem_euclid(360.0) - 180.0
}

fn bump(d: f64, half: f64) -> f64 {
    if d.abs() < half {
        0.5 * (1.0 + (PI * d / half).cos())
    } else {
        0.0
    }
}

/// Hệ số nhân chroma của vibrance tại chroma `c` và hue `h_deg` cho slider v = slider/100.
pub fn vibrance_gain(c: f64, h_deg: f64, v: f64) -> f64 {
    let w_c = 1.0 - smoothstep(VIB_C_LO, VIB_C_HI, c);
    let w_h = 1.0 - VIB_SKIN_PROTECT * bump(hue_diff(h_deg, VIB_SKIN_HUE), VIB_SKIN_HALF);
    1.0 + v * w_c * w_h
}

pub fn apply_vibrance(lab: Vec3, v: f64) -> Vec3 {
    let (c, h) = chroma_hue(lab);
    let k = vibrance_gain(c, h, v);
    [lab[0], lab[1] * k, lab[2] * k]
}

/// Trọng số của 8 dải theo hue: hai tâm kề nhau chia sẻ theo nửa cosin; tổng luôn bằng 1.
pub fn hsl_weights(h_deg: f64) -> [f64; 8] {
    let hs = HSL_CENTERS;
    let mut hh = h_deg.rem_euclid(360.0);
    if hh < hs[0] {
        hh += 360.0;
    }
    let mut i = 7;
    for k in 0..7 {
        if hh >= hs[k] && hh < hs[k + 1] {
            i = k;
            break;
        }
    }
    let (a, b) = if i == 7 { (hs[7], hs[0] + 360.0) } else { (hs[i], hs[i + 1]) };
    let t = (hh - a) / (b - a);
    let wi = 0.5 * (1.0 + (PI * t).cos());
    let mut w = [0.0; 8];
    w[i] = wi;
    w[(i + 1) % 8] = 1.0 - wi;
    w
}

pub fn apply_hsl(lab: Vec3, bands: &[HslBand; 8]) -> Vec3 {
    let (c, h) = chroma_hue(lab);
    let w = hsl_weights(h);
    let g = gate(c);
    let (mut dh, mut ds, mut dl) = (0.0, 0.0, 0.0);
    for k in 0..8 {
        dh += w[k] * bands[k].hue;
        ds += w[k] * bands[k].sat;
        dl += w[k] * bands[k].lum;
    }
    let h2 = h + g * dh * HSL_HUE_RANGE;
    let c2 = c * (1.0 + ds);
    let l2 = lab[0] + g * dl * HSL_LUM_RANGE;
    from_chroma_hue(l2, c2, h2)
}

/// Trọng số (shadows, midtones, highlights) theo L; blending 0..1, balance -1..1.
pub fn grade_weights(l: f64, blending: f64, balance: f64) -> (f64, f64, f64) {
    let c = 0.5 - GRADE_BALANCE_RANGE * balance;
    let width = GRADE_WIDTH_MIN + (GRADE_WIDTH_MAX - GRADE_WIDTH_MIN) * blending;
    let (cs, ch) = (c - GRADE_SPREAD, c + GRADE_SPREAD);
    let s1 = smoothstep(cs - width, cs + width, l);
    let s2 = smoothstep(ch - width, ch + width, l);
    let ws = 1.0 - s1;
    let wh = s2;
    let wm = (1.0 - ws - wh).clamp(0.0, 1.0);
    (ws, wm, wh)
}

pub fn apply_grade(lab: Vec3, g: &Grade) -> Vec3 {
    let (ws, wm, wh) = grade_weights(lab[0], g.blending, g.balance);
    let (mut l, mut a, mut b) = (lab[0], lab[1], lab[2]);
    for (w, wheel) in [(ws, &g.shadows), (wm, &g.midtones), (wh, &g.highlights)] {
        let h = wheel.hue_deg.to_radians();
        a += GRADE_MAX_CHROMA * wheel.sat * w * h.cos();
        b += GRADE_MAX_CHROMA * wheel.sat * w * h.sin();
        l += GRADE_LUM_RANGE * wheel.lum * w;
    }
    [l, a, b]
}

/// Áp mọi phép màu theo thứ tự saturation, vibrance, HSL, grading lên một pixel linear Rec.2020.
/// Không có phép nào thì trả nguyên đầu vào.
pub fn apply_color(rgb: Vec3, ops: &ColorOps) -> Vec3 {
    if ops.is_identity() {
        return rgb;
    }
    let mut lab = rec2020_to_oklab(rgb);
    if ops.saturation != 0.0 {
        lab = apply_saturation(lab, ops.saturation);
    }
    if ops.vibrance != 0.0 {
        lab = apply_vibrance(lab, ops.vibrance);
    }
    if let Some(b) = &ops.hsl {
        lab = apply_hsl(lab, b);
    }
    if let Some(g) = &ops.grade {
        lab = apply_grade(lab, g);
    }
    oklab_to_rec2020(lab)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    fn lab_of(r: f64, g: f64, b: f64) -> Vec3 {
        rec2020_to_oklab([r, g, b])
    }

    #[test]
    fn hsl_centers_match_the_oklch_hue_of_the_reference_colors() {
        // tâm 8 dải = hue OkLCh của 8 màu sRGB tham chiếu (spec mục 3.6), đo bằng chính chuỗi chuyển đổi của engine
        let cols: [[f64; 3]; 8] = [[1.0, 0.0, 0.0], [1.0, 0.5, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 1.0, 1.0], [0.0, 0.0, 1.0], [0.5, 0.0, 1.0], [1.0, 0.0, 1.0]];
        for (k, c) in cols.iter().enumerate() {
            let lin = [srgb_decode(c[0]), srgb_decode(c[1]), srgb_decode(c[2])];
            let lab = rec2020_to_oklab(mat_vec(&srgb_to_rec2020(), &lin));
            let h = lab[2].atan2(lab[1]).to_degrees().rem_euclid(360.0);
            assert!(close(h, HSL_CENTERS[k], 1e-4), "dải {k}: đo {h}, hằng số {}", HSL_CENTERS[k]);
        }
        for k in 0..7 {
            assert!(HSL_CENTERS[k] < HSL_CENTERS[k + 1], "tâm phải tăng dần");
        }
    }

    #[test]
    fn default_ops_are_the_identity() {
        let ops = ColorOps::default();
        assert!(ops.is_identity());
        for rgb in [[0.2, 0.4, 0.6], [5.0, 3.0, 1.0], [0.0, 0.0, 0.0]] {
            assert_eq!(apply_color(rgb, &ops), rgb);
        }
    }

    #[test]
    fn saturation_minus_100_gives_gray_and_keeps_lightness_and_hue() {
        for rgb in [[0.5, 0.2, 0.1], [0.05, 0.3, 0.2], [0.1, 0.1, 0.4]] {
            let lab = lab_of(rgb[0], rgb[1], rgb[2]);
            let o = apply_saturation(lab, -1.0);
            assert!(o[1].abs() < 1e-15 && o[2].abs() < 1e-15 && o[0] == lab[0]);
            let o2 = apply_saturation(lab, 0.5);
            let (c0, h0) = chroma_hue(lab);
            let (c2, h2) = chroma_hue(o2);
            assert!(close(c2, 1.5 * c0, 1e-12) && close(h0, h2, 1e-9) && o2[0] == lab[0]);
        }
        assert_eq!(apply_saturation([0.5, 0.1, -0.2], 0.0), [0.5, 0.1, -0.2]);
    }

    #[test]
    fn vibrance_gain_is_non_negative_decreases_with_chroma_and_protects_skin() {
        let mut h = 0.0;
        while h < 360.0 {
            let mut c = 0.0;
            while c < 0.4 {
                assert!(vibrance_gain(c, h, -1.0) >= 0.0, "gain âm tại C={c} h={h}");
                assert!(vibrance_gain(c, h, 1.0) >= 1.0);
                c += 0.005;
            }
            // tác động (gain - 1) không tăng theo chroma
            let mut prev = f64::INFINITY;
            let mut c2 = 0.0;
            while c2 < 0.4 {
                let g = vibrance_gain(c2, h, 1.0) - 1.0;
                assert!(g <= prev + 1e-12, "tác động tăng theo chroma tại h={h}");
                prev = g;
                c2 += 0.005;
            }
            h += 5.0;
        }
        // tại hue da tác động nhỏ hơn hue xa da, cùng chroma
        assert!(vibrance_gain(0.05, VIB_SKIN_HUE, 1.0) < vibrance_gain(0.05, VIB_SKIN_HUE + 120.0, 1.0));
        // xám không đổi
        let gray = lab_of(0.3, 0.3, 0.3);
        let o = apply_vibrance(gray, 1.0);
        // a, b của xám Rec.2020 qua Oklab của dự án cỡ 1e-4 (sai khác đã biết ở trắng, xem GD1a-results.md); nhân tối đa 2
        // vẫn dưới 5e-4
        assert!(close(o[1], gray[1], 5e-4) && close(o[2], gray[2], 5e-4) && o[0] == gray[0], "{gray:?} -> {o:?}");
    }

    #[test]
    fn hsl_weights_sum_to_one_are_unit_bounded_and_peak_at_centers() {
        let mut h = 0.0;
        while h < 360.0 {
            let w = hsl_weights(h);
            let sum: f64 = w.iter().sum();
            assert!(close(sum, 1.0, 1e-12), "tổng {sum} tại {h}");
            assert!(w.iter().all(|x| (0.0..=1.0).contains(x)));
            h += 0.01;
        }
        for k in 0..8 {
            let w = hsl_weights(HSL_CENTERS[k]);
            assert!(close(w[k], 1.0, 1e-12), "tâm {k}: {w:?}");
            for j in 0..8 {
                if j != k {
                    assert!(w[j].abs() < 1e-12, "tâm {k}, dải {j}: {}", w[j]);
                }
            }
        }
    }

    fn only_band(k: usize, band: HslBand) -> [HslBand; 8] {
        let mut b = [HslBand::default(); 8];
        b[k] = band;
        b
    }

    fn at_center(k: usize, c: f64, l: f64) -> Vec3 {
        from_chroma_hue(l, c, HSL_CENTERS[k])
    }

    #[test]
    fn hsl_only_the_set_band_changes_gray_is_untouched() {
        let bands = only_band(3, HslBand { hue: 0.5, sat: -0.4, lum: 0.3 }); // green
        let red = at_center(0, 0.2, 0.6);
        let o = apply_hsl(red, &bands);
        assert!(close(o[0], red[0], 1e-12) && close(o[1], red[1], 1e-12) && close(o[2], red[2], 1e-12), "{o:?}");
        let gray = [0.5, 0.0, 0.0];
        assert_eq!(apply_hsl(gray, &bands), gray);
        let green = at_center(3, 0.2, 0.6);
        let og = apply_hsl(green, &bands);
        assert!(!close(og[0], green[0], 1e-6) && !close(og[1], green[1], 1e-6));
    }

    #[test]
    fn hsl_sliders_act_on_the_right_quantity_and_direction() {
        let base = at_center(5, 0.15, 0.5); // blue, chroma đủ lớn: cổng = 1
        let (c0, h0) = chroma_hue(base);
        let hue_up = apply_hsl(base, &only_band(5, HslBand { hue: 1.0, sat: 0.0, lum: 0.0 }));
        let (c1, h1) = chroma_hue(hue_up);
        assert!(close(h1 - h0, HSL_HUE_RANGE, 1e-9) && close(c1, c0, 1e-12) && close(hue_up[0], base[0], 1e-12));
        let sat_up = apply_hsl(base, &only_band(5, HslBand { hue: 0.0, sat: 0.5, lum: 0.0 }));
        let (c2, h2) = chroma_hue(sat_up);
        assert!(close(c2, 1.5 * c0, 1e-12) && close(h2, h0, 1e-9) && close(sat_up[0], base[0], 1e-12));
        let lum_up = apply_hsl(base, &only_band(5, HslBand { hue: 0.0, sat: 0.0, lum: 1.0 }));
        let (c3, h3) = chroma_hue(lum_up);
        assert!(close(lum_up[0] - base[0], HSL_LUM_RANGE, 1e-12) && close(c3, c0, 1e-12) && close(h3, h0, 1e-9));
    }

    #[test]
    fn grade_weights_are_bounded_and_blending_and_balance_act_in_the_right_direction() {
        let mut l = -0.5;
        while l < 1.5 {
            for bl in [0.0, 0.25, 0.5, 1.0] {
                for ba in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                    let (s, m, h) = grade_weights(l, bl, ba);
                    assert!((0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&m) && (0.0..=1.0).contains(&h), "{s} {m} {h}");
                    assert!(s + h <= 1.0 + 1e-12, "{s}+{h} > 1 tại l={l} bl={bl} ba={ba}");
                }
            }
            l += 0.01;
        }
        // vùng tối nhất là shadows, sáng nhất là highlights, giữa là midtones
        let (s, _, h) = grade_weights(0.0, 0.5, 0.0);
        assert!(close(s, 1.0, 1e-12) && h == 0.0);
        let (s, _, h) = grade_weights(1.0, 0.5, 0.0);
        assert!(s == 0.0 && close(h, 1.0, 1e-12));
        let (_, m, _) = grade_weights(0.5, 0.5, 0.0);
        assert!(m > 0.99);
        // blending lớn làm shadows lan rộng hơn ngay trên ranh giới
        let cs = 0.5 - GRADE_SPREAD;
        assert!(grade_weights(cs + 0.1, 1.0, 0.0).0 > grade_weights(cs + 0.1, 0.0, 0.0).0);
        // balance dương làm highlights mạnh hơn, âm làm yếu đi (ở L = 0.65, trong vùng chuyển của highlights)
        assert!(grade_weights(0.65, 0.5, 1.0).2 > grade_weights(0.65, 0.5, 0.0).2);
        assert!(grade_weights(0.65, 0.5, -1.0).2 < grade_weights(0.65, 0.5, 0.0).2);
    }

    #[test]
    fn grade_zero_wheels_do_nothing_and_a_wheel_tints_gray_toward_its_hue() {
        let zero = Grade { blending: 0.5, ..Default::default() };
        assert!(zero.is_zero());
        let gray = [0.2, 0.0, 0.0];
        assert_eq!(apply_grade(gray, &zero), gray);
        let g = Grade { shadows: Wheel { hue_deg: 30.0, sat: 1.0, lum: 0.0 }, blending: 0.5, ..Default::default() };
        let o = apply_grade(gray, &g);
        let (c, h) = chroma_hue(o);
        assert!(close(h, 30.0, 1e-9) && c > 0.05, "hue {h}, chroma {c}");
        // chỉ vùng tối bị tô: L = 0.9 gần như không đổi
        let bright = apply_grade([0.9, 0.0, 0.0], &g);
        assert!(chroma_hue(bright).0 < 1e-9);
        // lum của bánh đổi L đúng chiều
        let gl = Grade { highlights: Wheel { hue_deg: 0.0, sat: 0.0, lum: 1.0 }, blending: 0.5, ..Default::default() };
        assert!(apply_grade([0.9, 0.0, 0.0], &gl)[0] > 0.9 && close(apply_grade([0.1, 0.0, 0.0], &gl)[0], 0.1, 1e-9));
    }

    #[test]
    fn apply_color_runs_the_stages_in_order_and_hdr_is_finite() {
        let ops = ColorOps {
            saturation: 0.3,
            vibrance: 0.5,
            hsl: Some(only_band(1, HslBand { hue: 0.2, sat: 0.2, lum: 0.1 })),
            grade: Some(Grade { shadows: Wheel { hue_deg: 200.0, sat: 0.5, lum: -0.2 }, blending: 0.5, ..Default::default() }),
        };
        for rgb in [[0.2, 0.1, 0.05], [8.0, 6.0, 5.0], [0.0, 0.0, 0.0], [-0.05, 0.3, 0.2], [0.01, 0.01, 0.01]] {
            let o = apply_color(rgb, &ops);
            assert!(o.iter().all(|v| v.is_finite()), "{rgb:?} -> {o:?}");
        }
    }
}
````

- [ ] **Bước 5: Đăng ký module và chạy test.**

Thêm một dòng `pub mod coloradj;` vào `crates/edp-engine/src/reference/mod.rs` ngay sau dòng `pub mod color;` (công cụ Edit).

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-core -p edp-engine --lib -j 2 -- --test-threads=1 2>&1 | grep -E "test result|FAILED|panicked|^warning|^error"
```

Kỳ vọng: `edp-core` `15 passed`; `edp-engine` lib `79 passed` (69 cũ cộng 10 test của `coloradj`), không cảnh báo. Test `hsl_centers_match_the_oklch_hue_of_the_reference_colors` kiểm hằng số `HSL_CENTERS` bằng phép đo; nếu hỏng thì **BLOCKED**.

- [ ] **Bước 6: Báo cáo Task 3** (trạng thái; đầu ra; số test).


### Task 4: Gamut mapping vào pipeline (CPU và GPU) và golden

**Spec:** mục 3.8, 3.9, 4 (kiểm 0b). **Phụ thuộc:** Task 3. **Files:**
- Tạo: `crates/edp-engine/examples/golden_delta.rs`
- Sửa (thay toàn bộ nội dung): `crates/edp-engine/src/reference/mod.rs`, `crates/edp-engine/src/shader.rs`, `crates/edp-engine/src/testutil.rs`
- Golden: sinh lại (228 tệp), bản cũ sao lưu ra `E:\tools\tmp\golden_t3`.

**Interfaces:**
- Consumes: `reference::gamut::map_rec2020_to_srgb_gamut` (Task 2).
- Produces: `render_pixel` có bước gamut mapping luôn bật giữa tone và LUT; shader có `gamut_map(rgb)`; `testutil::sat_grid(cell)` và ảnh golden `sat_grid`; ví dụ `golden_delta`.

- [ ] **Bước 1: Sao lưu golden hiện tại.**

```bash
cp -r /e/Project/EDP/crates/edp-engine/tests/golden /e/tools/tmp/golden_t3 && ls /e/tools/tmp/golden_t3 | wc -l
```

Kỳ vọng: `191` (190 tệp `.edpg` và `manifest.json`).

- [ ] **Bước 2: Thay các tệp sau bằng đúng nội dung dưới đây.**

**`crates/edp-engine/src/reference/mod.rs`**

````rust
//! Bản tham chiếu CPU f64 của chuỗi phép GĐ1a, GĐ1b1 và GĐ1b2. Viết độc lập với shader để có kiểm tra tuyệt đối.
//! Thứ tự theo docs/specs/recipe-theme.md mục 2: cân bằng trắng -> phơi sáng -> vùng tông -> contrast và đường cong
//! -> gamut mapping (đích sRGB) -> LUT 3D -> biến đổi đầu ra.
pub mod color;
pub mod coloradj;
pub mod curve;
pub mod gamut;
pub mod lut;
pub mod tone;
pub mod wb;

use crate::params::WB_REFERENCE_KELVIN;
use color::*;
use edp_core::recipe::WbMode;
use edp_core::{ImageBuf, Recipe};
use lut::Lut3D;
use tone::Zones;

/// Dữ liệu đã chuẩn bị từ Recipe: ma trận cân bằng trắng, bảng đường cong, LUT. Dùng chung cho CPU và GPU.
/// Mỗi phép chỉ có mặt (Some) khi nó thật sự đổi ảnh, để Recipe mặc định cho kết quả giống hệt GĐ1a.
pub struct Prepared<'a> {
    pub wb: Option<Mat3>,
    pub exposure_ev: f64,
    pub zones: Option<Zones>,
    pub contrast_g: Option<f64>,
    pub curve_table: Option<Vec<f64>>,
    pub lut: Option<(&'a Lut3D, f64)>, // (LUT, intensity 0..1)
}

pub fn prepare<'a>(recipe: &Recipe, lut: Option<&'a Lut3D>) -> Result<Prepared<'a>, String> {
    recipe.validate()?;
    let curve_table = recipe.tone.curve.as_ref().map(|c| curve::build_table(&c.points));
    let lut = match (&recipe.lut, lut) {
        (Some(l), Some(t)) => Some((t, l.intensity / 100.0)),
        (Some(_), None) => return Err("Recipe có lut nhưng không có dữ liệu LUT".into()),
        (None, _) => None,
    };
    let w = &recipe.base.wb;
    let wb = if w.mode == WbMode::Manual && (w.kelvin != WB_REFERENCE_KELVIN || w.tint != 0.0) {
        Some(wb::wb_matrix(w.kelvin, w.tint))
    } else {
        None
    };
    let t = &recipe.tone;
    let zones = Zones { shadows: t.shadows / 100.0, highlights: t.highlights / 100.0, whites: t.whites / 100.0, blacks: t.blacks / 100.0 };
    let zones = if zones.is_zero() { None } else { Some(zones) };
    let contrast_g = if t.contrast != 0.0 { Some(tone::contrast_gain(t.contrast)) } else { None };
    Ok(Prepared { wb, exposure_ev: recipe.base.exposure, zones, contrast_g, curve_table, lut })
}

/// Render một pixel: đầu vào linear Rec.2020, đầu ra sRGB mã hóa đã cắt về [0,1].
pub fn render_pixel(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    let mut rgb: Vec3 = [rgb_in[0] as f64, rgb_in[1] as f64, rgb_in[2] as f64];
    // 1. cân bằng trắng
    if let Some(m) = &p.wb {
        rgb = mat_vec(m, &rgb);
    }
    // 2. phơi sáng
    if p.exposure_ev != 0.0 {
        let k = 2f64.powf(p.exposure_ev);
        rgb = [rgb[0] * k, rgb[1] * k, rgb[2] * k];
    }
    // 3. vùng tông
    if let Some(z) = &p.zones {
        rgb = tone::apply_zones(rgb, z);
    }
    // 4. contrast rồi đường cong (chỉ kênh L của Oklab)
    rgb = tone::apply_tone(rgb, p.contrast_g, p.curve_table.as_deref());
    // 6b. gamut mapping về trong gam sRGB, giữ hue (Ottosson adaptive L0); luôn bật; pixel trong gam không đổi
    rgb = gamut::map_rec2020_to_srgb_gamut(rgb);
    // 7. LUT 3D trong không gian sRGB mã hóa; cắt từng kênh về [0,1] trước khi tra chỉ còn là bảo vệ sai số làm tròn
    if let Some((lut, k)) = &p.lut {
        let s = mat_vec(&rec2020_to_srgb(), &rgb);
        let enc = [srgb_encode(s[0].clamp(0.0, 1.0)), srgb_encode(s[1].clamp(0.0, 1.0)), srgb_encode(s[2].clamp(0.0, 1.0))];
        let l = lut.sample_tetra(enc);
        let mixed = [enc[0] * (1.0 - k) + l[0] * k, enc[1] * (1.0 - k) + l[1] * k, enc[2] * (1.0 - k) + l[2] * k];
        let lin = [srgb_decode(mixed[0]), srgb_decode(mixed[1]), srgb_decode(mixed[2])];
        rgb = mat_vec(&srgb_to_rec2020(), &lin);
    }
    // 9. biến đổi đầu ra: sang sRGB, mã hóa, cắt
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    [srgb_encode(s[0]).clamp(0.0, 1.0), srgb_encode(s[1]).clamp(0.0, 1.0), srgb_encode(s[2]).clamp(0.0, 1.0)]
}

/// Render cả vùng (x, y, w, h) của ảnh; đầu ra là ImageBuf kích thước (w, h) với sRGB mã hóa.
pub fn render_region(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
    if x + w > image.width || y + h > image.height {
        return Err(format!("vùng ({x},{y},{w},{h}) vượt ảnh {}x{}", image.width, image.height));
    }
    let prep = prepare(recipe, lut)?;
    let mut out = ImageBuf::zeros(w, h);
    for j in 0..h {
        for i in 0..w {
            let o = render_pixel(&prep, image.pixel(x + i, y + j));
            out.set_pixel(i, j, [o[0] as f32, o[1] as f32, o[2] as f32]);
        }
    }
    Ok(out)
}

pub fn render(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
    render_region(recipe, lut, image, 0, 0, image.width, image.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(json: &str) -> Recipe {
        Recipe::from_json(json).unwrap()
    }

    #[test]
    fn neutral_recipe_is_srgb_encode_of_converted_input() {
        let img = ImageBuf::new(1, 1, vec![0.18, 0.18, 0.18]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        // xám trung tính Rec.2020 -> xám sRGB: mỗi kênh = encode(0.18)
        let e = srgb_encode(0.18) as f32;
        for c in 0..3 {
            assert!((o.data[c] - e).abs() < 1e-6, "{:?}", o.data);
        }
    }

    #[test]
    fn exposure_plus_one_stop_doubles_linear_value() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        let o = render(&r(r#"{"base":{"exposure":1}}"#), None, &img).unwrap();
        assert!((o.data[0] as f64 - srgb_encode(0.2)).abs() < 1e-6);
    }

    #[test]
    fn diagonal_curve_does_not_change_result() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.9, 0.3]).unwrap();
        let a = render(&r("{}"), None, &img).unwrap();
        let b = render(&r(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}}}"#), None, &img).unwrap();
        for i in 0..a.data.len() {
            assert!((a.data[i] - b.data[i]).abs() < 1e-5, "i={i}");
        }
    }

    #[test]
    fn identity_lut_at_any_intensity_does_not_change_in_gamut_result() {
        let lut = Lut3D::identity(33);
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.3, 0.3]).unwrap();
        let base = render(&r("{}"), None, &img).unwrap();
        for k in [0, 50, 100] {
            let j = format!(r#"{{"lut":{{"id":"id.cube","intensity":{k}}}}}"#);
            let o = render(&r(&j), Some(&lut), &img).unwrap();
            for i in 0..base.data.len() {
                assert!((base.data[i] - o.data[i]).abs() < 1e-5, "k={k} i={i}: {} vs {}", base.data[i], o.data[i]);
            }
        }
    }

    #[test]
    fn lut_intensity_zero_equals_no_lut_and_hundred_equals_full() {
        // LUT đảo kênh (r<->b) để thấy khác biệt rõ.
        let size = 5;
        let mut lut = Lut3D::identity(size);
        for b in 0..size {
            for g in 0..size {
                for rr in 0..size {
                    let s = (size - 1) as f64;
                    let i = ((b * size + g) * size + rr) * 3;
                    lut.data[i..i + 3].copy_from_slice(&[b as f64 / s, g as f64 / s, rr as f64 / s]);
                }
            }
        }
        let img = ImageBuf::new(1, 1, vec![0.3, 0.2, 0.1]).unwrap();
        let none = render(&r("{}"), None, &img).unwrap();
        let z = render(&r(r#"{"lut":{"id":"x","intensity":0}}"#), Some(&lut), &img).unwrap();
        let full = render(&r(r#"{"lut":{"id":"x","intensity":100}}"#), Some(&lut), &img).unwrap();
        let half = render(&r(r#"{"lut":{"id":"x","intensity":50}}"#), Some(&lut), &img).unwrap();
        for c in 0..3 {
            assert!((none.data[c] - z.data[c]).abs() < 1e-5);
        }
        assert!((full.data[0] - none.data[2]).abs() < 0.02 && (full.data[2] - none.data[0]).abs() < 0.02, "{:?} {:?}", full.data, none.data);
        assert!(half.data[0] > full.data[0].min(none.data[0]) - 1e-3 && half.data[0] < full.data[0].max(none.data[0]) + 1e-3);
    }

    #[test]
    fn output_is_clamped_to_unit_interval() {
        let img = ImageBuf::new(1, 1, vec![5.0, -0.3, 0.2]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        for c in 0..3 {
            assert!((0.0..=1.0).contains(&o.data[c]), "{:?}", o.data);
        }
    }

    #[test]
    fn region_render_equals_slice_of_full_render() {
        let mut data = Vec::new();
        for i in 0..(7 * 5) {
            let v = (i as f32) / 35.0;
            data.extend_from_slice(&[v, 1.0 - v, (v * 3.0).fract()]);
        }
        let img = ImageBuf::new(7, 5, data).unwrap();
        let rc = r(r#"{"base":{"exposure":0.5},"tone":{"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 2, 1, 4, 3).unwrap();
        for j in 0..3 {
            for i in 0..4 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 2, j + 1));
            }
        }
        assert!(render_region(&rc, None, &img, 5, 0, 4, 1).is_err());
    }

    #[test]
    fn lut_required_when_recipe_has_lut() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        assert!(render(&r(r#"{"lut":{"id":"x"}}"#), None, &img).is_err());
    }
}
````

**`crates/edp-engine/src/shader.rs`**

````rust
//! Dựng mã WGSL cho một chuỗi phép. Mỗi phép là một đoạn trong một entry point duy nhất, giá trị giữ ở f32 trong
//! thanh ghi giữa các phép (không cắt giữa các giai đoạn, color-pipeline.md mục 1.3). Hằng số ma trận lấy từ
//! `reference::color` (cùng một nguồn số liệu) và in ra với độ chính xác f32; tham số thẩm mỹ lấy từ `params`.
use crate::params::*;
use crate::reference::color::*;
use crate::reference::gamut::{CUSP_STEPS, GAMUT_ALPHA, GAMUT_C_EPS, GAMUT_EPS_IN, LMSP_FROM_LAB_O, LMS_FROM_SRGB_O, SRGB_FROM_LMS_O};

/// Chữ ký các phép có mặt; dùng làm khóa cache pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OpSig {
    pub wb: bool,
    pub exposure: bool,
    pub zones: bool,
    pub contrast: bool,
    pub curve: bool,
    pub lut: bool,
}

impl OpSig {
    /// Chữ ký không có phép nào (chỉ biến đổi đầu ra).
    pub fn none() -> OpSig {
        OpSig { wb: false, exposure: false, zones: false, contrast: false, curve: false, lut: false }
    }
}

fn f(v: f64) -> String {
    format!("{:?}", v as f32)
}

fn rows(name: &str, m: &Mat3) -> String {
    let mut s = String::new();
    for (i, r) in m.iter().enumerate() {
        s.push_str(&format!("const {name}_R{i}: vec3<f32> = vec3<f32>({}, {}, {});\n", f(r[0]), f(r[1]), f(r[2])));
    }
    s
}

fn zone_consts(prefix: &str, z: &Zone) -> String {
    format!("const {prefix}_LO: f32 = {};\nconst {prefix}_HI: f32 = {};\nconst {prefix}_R: f32 = {};\n", f(z.lo), f(z.hi), f(z.range_ev))
}

pub fn build(sig: OpSig) -> String {
    let m_2020_lms = rec2020_to_lms();
    let m_lms_2020 = mat_inv(&m_2020_lms);
    let m_2020_srgb = rec2020_to_srgb();
    let m_srgb_2020 = srgb_to_rec2020();
    let y_row = rec2020_to_xyz()[1];
    let mut s = String::new();
    s.push_str(&rows("M_2020_LMS", &m_2020_lms));
    s.push_str(&rows("M_LMS_2020", &m_lms_2020));
    s.push_str(&rows("M_LAB_FROM_LMSP", &OKLAB_M2));
    s.push_str(&rows("M_LMSP_FROM_LAB", &mat_inv(&OKLAB_M2)));
    s.push_str(&rows("M_2020_SRGB", &m_2020_srgb));
    s.push_str(&rows("M_SRGB_2020", &m_srgb_2020));
    s.push_str(&rows("G_LMS_FROM_SRGB", &LMS_FROM_SRGB_O));
    s.push_str(&rows("G_LMSP_FROM_LAB", &LMSP_FROM_LAB_O));
    s.push_str(&rows("G_SRGB_FROM_LMS", &SRGB_FROM_LMS_O));
    s.push_str(&format!("const GAMUT_EPS_IN: f32 = {};\nconst GAMUT_C_EPS: f32 = {};\nconst GAMUT_ALPHA: f32 = {};\n", f(GAMUT_EPS_IN), f(GAMUT_C_EPS), f(GAMUT_ALPHA)));
    s.push_str(&format!("const CUSP_STEPS: i32 = {CUSP_STEPS};\n"));
    s.push_str(&format!("const Y_ROW: vec3<f32> = vec3<f32>({}, {}, {});\n", f(y_row[0]), f(y_row[1]), f(y_row[2])));
    s.push_str(&format!("const MID_GRAY: f32 = {};\n", f(MID_GRAY)));
    s.push_str(&zone_consts("SH", &SHADOWS));
    s.push_str(&zone_consts("HI", &HIGHLIGHTS));
    s.push_str(&zone_consts("WH", &WHITES));
    s.push_str(&zone_consts("BL", &BLACKS));
    s.push_str(
        r#"
struct Params {
    region: vec4<u32>,   // x, y, w, h của vùng cần render trong ảnh nguồn
    exposure: f32,       // EV
    lut_intensity: f32,  // 0..1
    lut_size: u32,
    curve_n: u32,
    wb0: vec4<f32>,      // ba hàng của ma trận cân bằng trắng (Rec.2020 -> Rec.2020)
    wb1: vec4<f32>,
    wb2: vec4<f32>,
    zones: vec4<f32>,    // shadows, highlights, whites, blacks (slider / 100)
    tone: vec4<f32>,     // x: gain contrast g, y: điểm trụ m
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba16float, write>;
@group(0) @binding(2) var<uniform> P: Params;
@group(0) @binding(3) var<storage, read> curve_tab: array<f32>;
@group(0) @binding(4) var<storage, read> lut_tab: array<f32>;

fn mulm(r0: vec3<f32>, r1: vec3<f32>, r2: vec3<f32>, v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(r0, v), dot(r1, v), dot(r2, v));
}

fn srgb_encode(v: f32) -> f32 {
    let a = abs(v);
    let s = select(1.0, -1.0, v < 0.0);
    if (a > 0.0031308) {
        return s * (1.055 * pow(a, 1.0 / 2.4) - 0.055);
    }
    return 12.92 * v;
}

fn srgb_decode(v: f32) -> f32 {
    let a = abs(v);
    let s = select(1.0, -1.0, v < 0.0);
    if (a <= 0.04045) {
        return v / 12.92;
    }
    return s * pow((a + 0.055) / 1.055, 2.4);
}

fn cbrt_s(x: f32) -> f32 {
    let a = abs(x);
    if (a < 1.0e-30) {
        return 0.0;
    }
    return select(1.0, -1.0, x < 0.0) * pow(a, 1.0 / 3.0);
}

fn to_oklab(rgb: vec3<f32>) -> vec3<f32> {
    let lms = mulm(M_2020_LMS_R0, M_2020_LMS_R1, M_2020_LMS_R2, rgb);
    let lp = vec3<f32>(cbrt_s(lms.x), cbrt_s(lms.y), cbrt_s(lms.z));
    return mulm(M_LAB_FROM_LMSP_R0, M_LAB_FROM_LMSP_R1, M_LAB_FROM_LMSP_R2, lp);
}

fn from_oklab(lab: vec3<f32>) -> vec3<f32> {
    let lp = mulm(M_LMSP_FROM_LAB_R0, M_LMSP_FROM_LAB_R1, M_LMSP_FROM_LAB_R2, lab);
    let lms = lp * lp * lp;
    return mulm(M_LMS_2020_R0, M_LMS_2020_R1, M_LMS_2020_R2, lms);
}

fn curve_lookup(l: f32) -> f32 {
    let c = clamp(l, 0.0, 1.0);
    let n = P.curve_n;
    let t = c * f32(n - 1u);
    let i0 = min(u32(floor(t)), n - 2u);
    let fr = t - f32(i0);
    return curve_tab[i0] * (1.0 - fr) + curve_tab[i0 + 1u] * fr + (l - c);
}

fn zone_ev(y: f32) -> f32 {
    let u = log2(max(y, 1.0e-6) / MID_GRAY);
    return SH_R * P.zones.x * (1.0 - smoothstep(SH_LO, SH_HI, u))
         + HI_R * P.zones.y * smoothstep(HI_LO, HI_HI, u)
         + WH_R * P.zones.z * smoothstep(WH_LO, WH_HI, u)
         + BL_R * P.zones.w * (1.0 - smoothstep(BL_LO, BL_HI, u));
}

fn tone_f(x: f32, m: f32, g: f32) -> f32 {
    if (x <= 0.0 || x >= 1.0) {
        return x;
    }
    if (x < m) {
        return m * pow(x / m, g);
    }
    return 1.0 - (1.0 - m) * pow((1.0 - x) / (1.0 - m), g);
}

fn lut_at(r: u32, g: u32, b: u32) -> vec3<f32> {
    let i = ((b * P.lut_size + g) * P.lut_size + r) * 3u;
    return vec3<f32>(lut_tab[i], lut_tab[i + 1u], lut_tab[i + 2u]);
}

fn lut_tetra(rgb: vec3<f32>) -> vec3<f32> {
    let n = P.lut_size;
    let s = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)) * f32(n - 1u);
    let i0 = min(vec3<u32>(floor(s)), vec3<u32>(n - 2u));
    let fv = s - vec3<f32>(i0);
    let r = i0.x;
    let g = i0.y;
    let b = i0.z;
    let c000 = lut_at(r, g, b);
    let c100 = lut_at(r + 1u, g, b);
    let c010 = lut_at(r, g + 1u, b);
    let c001 = lut_at(r, g, b + 1u);
    let c110 = lut_at(r + 1u, g + 1u, b);
    let c101 = lut_at(r + 1u, g, b + 1u);
    let c011 = lut_at(r, g + 1u, b + 1u);
    let c111 = lut_at(r + 1u, g + 1u, b + 1u);
    let fr = fv.x;
    let fg = fv.y;
    let fb = fv.z;
    var o: vec3<f32>;
    if (fr >= fg) {
        if (fg >= fb) {
            o = c000 + fr * (c100 - c000) + fg * (c110 - c100) + fb * (c111 - c110);
        } else if (fr >= fb) {
            o = c000 + fr * (c100 - c000) + fb * (c101 - c100) + fg * (c111 - c101);
        } else {
            o = c000 + fb * (c001 - c000) + fr * (c101 - c001) + fg * (c111 - c101);
        }
    } else if (fr >= fb) {
        o = c000 + fg * (c010 - c000) + fr * (c110 - c010) + fb * (c111 - c110);
    } else if (fg >= fb) {
        o = c000 + fg * (c010 - c000) + fb * (c011 - c010) + fr * (c111 - c011);
    } else {
        o = c000 + fb * (c001 - c000) + fg * (c011 - c001) + fr * (c111 - c011);
    }
    return o;
}

// ---- Gamut mapping (spec GĐ1b2 mục 3.8): Björn Ottosson, "sRGB gamut clipping", adaptive L0 (L0 = 0.5), giấy phép MIT
// (xem reference/gamut.rs). Chép thuật toán của tác giả; khác tác giả: hướng (a, b) luôn là vector đơn vị, CUSP_STEPS bước
// Halley cho cusp.
fn g_to_lab(rgb: vec3<f32>) -> vec3<f32> {
    let lms = mulm(G_LMS_FROM_SRGB_R0, G_LMS_FROM_SRGB_R1, G_LMS_FROM_SRGB_R2, rgb);
    let lp = vec3<f32>(cbrt_s(lms.x), cbrt_s(lms.y), cbrt_s(lms.z));
    return mulm(M_LAB_FROM_LMSP_R0, M_LAB_FROM_LMSP_R1, M_LAB_FROM_LMSP_R2, lp);
}

fn g_from_lab(lab: vec3<f32>) -> vec3<f32> {
    let lp = mulm(G_LMSP_FROM_LAB_R0, G_LMSP_FROM_LAB_R1, G_LMSP_FROM_LAB_R2, lab);
    return mulm(G_SRGB_FROM_LMS_R0, G_SRGB_FROM_LMS_R1, G_SRGB_FROM_LMS_R2, lp * lp * lp);
}

fn g_max_saturation(a: f32, b: f32) -> f32 {
    var k0: f32;
    var k1: f32;
    var k2: f32;
    var k3: f32;
    var k4: f32;
    var w: vec3<f32>;
    if (-1.88170328 * a - 0.80936493 * b > 1.0) {
        k0 = 1.19086277; k1 = 1.76576728; k2 = 0.59662641; k3 = 0.75515197; k4 = 0.56771245;
        w = vec3<f32>(4.0767416621, -3.3077115913, 0.2309699292);
    } else if (1.81444104 * a - 1.19445276 * b > 1.0) {
        k0 = 0.73956515; k1 = -0.45954404; k2 = 0.08285427; k3 = 0.12541070; k4 = 0.14503204;
        w = vec3<f32>(-1.2684380046, 2.6097574011, -0.3413193965);
    } else {
        k0 = 1.35733652; k1 = -0.00915799; k2 = -1.15130210; k3 = -0.50559606; k4 = 0.00692167;
        w = vec3<f32>(-0.0041960863, -0.7034186147, 1.7076147010);
    }
    var s = k0 + k1 * a + k2 * b + k3 * a * a + k4 * a * b;
    let kl = 0.3963377774 * a + 0.2158037573 * b;
    let km = -0.1055613458 * a - 0.0638541728 * b;
    let ks = -0.0894841775 * a - 1.2914855480 * b;
    for (var i = 0; i < CUSP_STEPS; i = i + 1) {
        let l_ = 1.0 + s * kl;
        let m_ = 1.0 + s * km;
        let s_ = 1.0 + s * ks;
        let l = l_ * l_ * l_;
        let m = m_ * m_ * m_;
        let ss = s_ * s_ * s_;
        let f = w.x * l + w.y * m + w.z * ss;
        let f1 = w.x * (3.0 * kl * l_ * l_) + w.y * (3.0 * km * m_ * m_) + w.z * (3.0 * ks * s_ * s_);
        let f2 = w.x * (6.0 * kl * kl * l_) + w.y * (6.0 * km * km * m_) + w.z * (6.0 * ks * ks * s_);
        s = s - f * f1 / (f1 * f1 - 0.5 * f * f2);
    }
    return s;
}

fn g_cusp(a: f32, b: f32) -> vec2<f32> {
    let s_cusp = g_max_saturation(a, b);
    let rgb = g_from_lab(vec3<f32>(1.0, s_cusp * a, s_cusp * b));
    let l_cusp = pow(1.0 / max(max(rgb.x, rgb.y), rgb.z), 1.0 / 3.0);
    return vec2<f32>(l_cusp, l_cusp * s_cusp);
}

fn g_channel_t(w: vec3<f32>, lc: f32, mc: f32, sc: f32, ldt: f32, mdt: f32, sdt: f32, ldt2: f32, mdt2: f32, sdt2: f32) -> f32 {
    let r = w.x * lc + w.y * mc + w.z * sc - 1.0;
    let r1 = w.x * ldt + w.y * mdt + w.z * sdt;
    let r2 = w.x * ldt2 + w.y * mdt2 + w.z * sdt2;
    let u = r1 / (r1 * r1 - 0.5 * r * r2);
    if (u >= 0.0) {
        return -r * u;
    }
    return 1.0e30;
}

fn g_intersection(a: f32, b: f32, l1: f32, c1: f32, l0: f32) -> f32 {
    let cusp = g_cusp(a, b);
    if ((l1 - l0) * cusp.y - (cusp.x - l0) * c1 <= 0.0) {
        return cusp.y * l0 / (c1 * cusp.x + cusp.y * (l0 - l1));
    }
    var t = cusp.y * (l0 - 1.0) / (c1 * (cusp.x - 1.0) + cusp.y * (l0 - l1));
    let dl = l1 - l0;
    let kl = 0.3963377774 * a + 0.2158037573 * b;
    let km = -0.1055613458 * a - 0.0638541728 * b;
    let ks = -0.0894841775 * a - 1.2914855480 * b;
    let l_dt = dl + c1 * kl;
    let m_dt = dl + c1 * km;
    let s_dt = dl + c1 * ks;
    let l = l0 * (1.0 - t) + t * l1;
    let c = t * c1;
    let l_ = l + c * kl;
    let m_ = l + c * km;
    let s_ = l + c * ks;
    let lc = l_ * l_ * l_;
    let mc = m_ * m_ * m_;
    let sc = s_ * s_ * s_;
    let ldt = 3.0 * l_dt * l_ * l_;
    let mdt = 3.0 * m_dt * m_ * m_;
    let sdt = 3.0 * s_dt * s_ * s_;
    let ldt2 = 6.0 * l_dt * l_dt * l_;
    let mdt2 = 6.0 * m_dt * m_dt * m_;
    let sdt2 = 6.0 * s_dt * s_dt * s_;
    let t_r = g_channel_t(vec3<f32>(4.0767416621, -3.3077115913, 0.2309699292), lc, mc, sc, ldt, mdt, sdt, ldt2, mdt2, sdt2);
    let t_g = g_channel_t(vec3<f32>(-1.2684380046, 2.6097574011, -0.3413193965), lc, mc, sc, ldt, mdt, sdt, ldt2, mdt2, sdt2);
    let t_b = g_channel_t(vec3<f32>(-0.0041960863, -0.7034186147, 1.7076147010), lc, mc, sc, ldt, mdt, sdt, ldt2, mdt2, sdt2);
    t = t + min(t_r, min(t_g, t_b));
    return t;
}

// Đưa pixel linear Rec.2020 về trong gam sRGB; pixel trong gam (kể cả sai số GAMUT_EPS_IN) trả về nguyên giá trị.
fn gamut_map(rgb: vec3<f32>) -> vec3<f32> {
    let s = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    if (all(s >= vec3<f32>(-GAMUT_EPS_IN)) && all(s <= vec3<f32>(1.0 + GAMUT_EPS_IN))) {
        return rgb;
    }
    let lab = g_to_lab(s);
    let c_raw = sqrt(lab.y * lab.y + lab.z * lab.z);
    var a_ = 1.0;
    var b_ = 0.0;
    if (c_raw > 1.0e-30) {
        a_ = lab.y / c_raw;
        b_ = lab.z / c_raw;
    }
    let c1 = max(c_raw, GAMUT_C_EPS);
    let l1 = lab.x;
    let ld = l1 - 0.5;
    let e1 = 0.5 + abs(ld) + GAMUT_ALPHA * c1;
    let sg = select(select(0.0, -1.0, ld < 0.0), 1.0, ld > 0.0);
    let l0 = 0.5 * (1.0 + sg * (e1 - sqrt(max(e1 * e1 - 2.0 * abs(ld), 0.0))));
    let t = g_intersection(a_, b_, l1, c1, l0);
    let lc = l0 * (1.0 - t) + t * l1;
    let cc = t * c1;
    let o = g_from_lab(vec3<f32>(lc, cc * a_, cc * b_));
    return mulm(M_SRGB_2020_R0, M_SRGB_2020_R1, M_SRGB_2020_R2, o);
}
"#,
    );
    // contrast rồi đường cong trên một giá trị tông (chỉ khi có ít nhất một trong hai)
    if sig.contrast || sig.curve {
        s.push_str("\nfn tone_value(x: f32) -> f32 {\n    var v = x;\n");
        if sig.contrast {
            s.push_str("    v = tone_f(v, P.tone.y, P.tone.x);\n");
        }
        if sig.curve {
            s.push_str("    v = curve_lookup(v);\n");
        }
        s.push_str("    return v;\n}\n");
    }
    s.push_str(
        r#"
@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= P.region.z || gid.y >= P.region.w) {
        return;
    }
    let px = vec2<i32>(i32(P.region.x + gid.x), i32(P.region.y + gid.y));
    var rgb = textureLoad(src, px, 0).rgb;
"#,
    );
    if sig.wb {
        s.push_str("    rgb = mulm(P.wb0.xyz, P.wb1.xyz, P.wb2.xyz, rgb);\n");
    }
    if sig.exposure {
        s.push_str("    rgb = rgb * exp2(P.exposure);\n");
    }
    if sig.zones {
        s.push_str("    rgb = rgb * exp2(zone_ev(dot(Y_ROW, rgb)));\n");
    }
    if sig.contrast || sig.curve {
        s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = tone_value(lab.x);\n        rgb = from_oklab(lab);\n    }\n");
    }
    s.push_str("    rgb = gamut_map(rgb);\n");
    if sig.lut {
        s.push_str(
            r#"    {
        let sl = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
        let enc = vec3<f32>(srgb_encode(clamp(sl.x, 0.0, 1.0)), srgb_encode(clamp(sl.y, 0.0, 1.0)), srgb_encode(clamp(sl.z, 0.0, 1.0)));
        let l = lut_tetra(enc);
        let k = P.lut_intensity;
        let mixed = enc * (1.0 - k) + l * k;
        let lin = vec3<f32>(srgb_decode(mixed.x), srgb_decode(mixed.y), srgb_decode(mixed.z));
        rgb = mulm(M_SRGB_2020_R0, M_SRGB_2020_R1, M_SRGB_2020_R2, lin);
    }
"#,
        );
    }
    s.push_str(
        r#"    let so = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    let oc = clamp(vec3<f32>(srgb_encode(so.x), srgb_encode(so.y), srgb_encode(so.z)), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(oc, 1.0));
}
"#,
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_only_requested_ops() {
        let none = build(OpSig::none());
        assert!(!none.contains("exp2(P.exposure)") && !none.contains("tone_value(lab.x)") && !none.contains("lut_tetra(enc)"));
        assert!(!none.contains("mulm(P.wb0") && !none.contains("zone_ev(dot"));
        let all = build(OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true });
        let pos = |needle: &str| all.find(needle).unwrap_or_else(|| panic!("thiếu {needle}"));
        let (w, e, z, c, g, l) = (pos("mulm(P.wb0"), pos("exp2(P.exposure)"), pos("exp2(zone_ev(dot"), pos("tone_value(lab.x)"), pos("rgb = gamut_map(rgb)"), pos("lut_tetra(enc)"));
        // thứ tự: cân bằng trắng, phơi sáng, vùng tông, contrast và đường cong, gamut mapping, LUT (recipe-theme.md mục 2)
        assert!(w < e && e < z && z < c && c < g && g < l);
        // gamut mapping luôn có mặt, kể cả khi không có phép nào khác
        assert!(none.contains("rgb = gamut_map(rgb)") && none.contains("fn g_intersection"));
    }

    #[test]
    fn tone_value_has_only_requested_stages_in_order() {
        let both = build(OpSig { contrast: true, curve: true, ..OpSig::none() });
        let (a, b) = (both.find("tone_f(v, P.tone.y, P.tone.x)").unwrap(), both.find("curve_lookup(v)").unwrap());
        assert!(a < b, "contrast phải trước đường cong");
        let only_curve = build(OpSig { curve: true, ..OpSig::none() });
        assert!(!only_curve.contains("tone_f(v, P.tone.y"));
        let only_contrast = build(OpSig { contrast: true, ..OpSig::none() });
        assert!(!only_contrast.contains("curve_lookup(v)"));
    }

    #[test]
    fn tone_is_applied_only_to_oklab_lightness() {
        let a = build(OpSig { contrast: true, ..OpSig::none() });
        assert!(a.contains("tone_value(lab.x)") && !a.contains("tone_value(srgb_encode"));
    }

    #[test]
    fn matrices_and_parameters_are_printed_as_f32_literals() {
        let s = build(OpSig::none());
        assert!(s.contains("const M_2020_SRGB_R0: vec3<f32> = vec3<f32>("));
        assert!(s.contains("const SH_LO: f32 = -5.0;") && s.contains("const MID_GRAY: f32 = 0.18;"));
        assert!(!s.contains("NaN") && !s.contains("inf"));
    }
}
````

**`crates/edp-engine/src/testutil.rs`**

````rust
//! Công cụ dùng chung cho test và golden: ảnh thử tổng hợp, bộ Recipe thử, và đo sai khác.
//! Chỉ ảnh tổng hợp, không dùng ảnh người (spec GĐ1a mục 5).
use crate::reference::color::delta_e2000_srgb;
use crate::reference::lut::Lut3D;
use edp_core::{ImageBuf, Recipe};

/// Bộ sinh số giả ngẫu nhiên cố định hạt giống (LCG 64-bit), tái lập tuyệt đối.
pub struct Lcg(pub u64);
impl Lcg {
    pub fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

/// Dải xám linear: w x h, cột chạy 0..1 (mũ 2.2 để phủ cả vùng tối).
pub fn gray_ramp(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let t = x as f32 / (w - 1).max(1) as f32;
            let v = t.powf(2.2);
            img.set_pixel(x, y, [v, v, v]);
        }
    }
    img
}

/// Bảng 24 màu số (6x4 ô) trong linear Rec.2020, mỗi ô `cell` pixel vuông.
/// Giá trị ô: dải xám 6 mức, rồi 18 màu lấy từ lưới (r,g,b) cố định, gồm vài màu bão hòa.
pub fn chart24(cell: u32) -> ImageBuf {
    let mut patches: Vec<[f32; 3]> = Vec::new();
    for i in 0..6 {
        let v = (i as f32 / 5.0).powf(2.2);
        patches.push([v, v, v]);
    }
    let levels = [0.02f32, 0.18, 0.5, 0.9];
    let mut seed = Lcg(2026);
    for _ in 0..18 {
        let pick = |s: &mut Lcg| levels[(s.next_f32() * 4.0) as usize % 4];
        patches.push([pick(&mut seed), pick(&mut seed), pick(&mut seed)]);
    }
    let (w, h) = (6 * cell, 4 * cell);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let idx = (y / cell * 6 + x / cell) as usize;
            img.set_pixel(x, y, patches[idx]);
        }
    }
    img
}

/// Lưới 216 màu (6 x 6 x 6 giá trị mỗi kênh, gồm màu bão hòa và HDR) trong linear Rec.2020, nhiều màu nằm ngoài gam sRGB;
/// 18 cột x 12 hàng ô, mỗi ô `cell` pixel vuông. Dùng để thử gamut mapping.
pub fn sat_grid(cell: u32) -> ImageBuf {
    let levels = [0.0f32, 0.05, 0.3, 0.7, 1.2, 3.0];
    let (w, h) = (18 * cell, 12 * cell);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let idx = ((y / cell) * 18 + x / cell) as usize;
            img.set_pixel(x, y, [levels[idx / 36], levels[(idx / 6) % 6], levels[idx % 6]]);
        }
    }
    img
}

/// Gradient hai chiều trong gam (r theo x, g theo y, b chéo), linear Rec.2020 trong [0, 1].
pub fn gradient(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / (w - 1).max(1) as f32;
            let v = y as f32 / (h - 1).max(1) as f32;
            img.set_pixel(x, y, [u * u, v * v, ((u + v) / 2.0) * ((u + v) / 2.0)]);
        }
    }
    img
}

/// Nhiễu đều trong [lo, hi] mỗi kênh, hạt giống cố định; có thể ra ngoài [0, 1] để thử HDR (hi > 1).
pub fn noise(w: u32, h: u32, lo: f32, hi: f32, seed: u64) -> ImageBuf {
    let mut g = Lcg(seed);
    let data = (0..w as usize * h as usize * 3).map(|_| lo + (hi - lo) * g.next_f32()).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// LUT thử: "warm" của S-3 (R x 1.06 kẹp 1, B x 0.94) kích thước `size`.
pub fn warm_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        p[0] = (p[0] * 1.06).min(1.0);
        p[2] *= 0.94;
    }
    l
}

/// LUT phi tuyến thử: đảo kênh và bóp mềm để tetrahedral khác trilinear rõ.
pub fn twist_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        let (r, g, b) = (p[0], p[1], p[2]);
        p[0] = (0.6 * g + 0.4 * b * b).min(1.0);
        p[1] = (r * r * 0.7 + 0.3 * b).min(1.0);
        p[2] = (0.5 * r + 0.5 * g * g).min(1.0);
    }
    l
}

/// Các Recipe thử (tên, JSON). Gồm biên theo spec mục 8: exposure ±5, đường cong 2 và 32 điểm, LUT intensity 0/50/100.
pub fn recipes() -> Vec<(String, Recipe)> {
    let mut v: Vec<(String, String)> = vec![
        ("neutral".into(), "{}".into()),
        ("exp_plus1".into(), r#"{"base":{"exposure":1}}"#.into()),
        ("exp_minus2_5".into(), r#"{"base":{"exposure":-2.5}}"#.into()),
        ("exp_plus5".into(), r#"{"base":{"exposure":5}}"#.into()),
        ("exp_minus5".into(), r#"{"base":{"exposure":-5}}"#.into()),
        ("curve_2pts".into(), r#"{"tone":{"curve":{"points":[[0,0.05],[1,0.95]]}}}"#.into()),
        ("curve_s".into(), r#"{"tone":{"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}}}"#.into()),
    ];
    let pts: Vec<String> = (0..32)
        .map(|i| {
            let x = i as f64 / 31.0;
            let y = x + 0.08 * (6.0 * x).sin() * (1.0 - x) * x * 4.0;
            format!("[{x},{}]", y.clamp(0.0, 1.0))
        })
        .collect();
    v.push(("curve_32pts".into(), format!(r#"{{"tone":{{"curve":{{"points":[{}]}}}}}}"#, pts.join(","))));
    for k in [0, 50, 100] {
        v.push((format!("lut_warm_{k}"), format!(r#"{{"lut":{{"id":"warm","intensity":{k}}}}}"#)));
    }
    v.push((
        "all_ops".into(),
        r#"{"base":{"exposure":0.7},"tone":{"curve":{"points":[[0,0],[0.3,0.2],[0.7,0.85],[1,1]]}},"lut":{"id":"twist","intensity":75}}"#.into(),
    ));
    v.into_iter()
        .map(|(n, j)| {
            let r = Recipe::from_json(&j).unwrap_or_else(|e| panic!("recipe {n}: {e}"));
            (n, r)
        })
        .collect()
}

/// Một ca thử đầy đủ: tên (dùng làm tên tệp golden) và Recipe.
#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    pub recipe: Recipe,
}

/// Mọi ca thử: Recipe của GĐ1a và ca của GĐ1b1. (Từ GĐ1b2 không còn hậu tố `_A`/`_B`: phương án B đã xóa; ca `curve_s_A`
/// trùng hệt ca `curve_s` của GĐ1a nên bị bỏ.)
pub fn cases() -> Vec<Case> {
    let mut out: Vec<Case> = recipes().into_iter().map(|(name, recipe)| Case { name, recipe }).collect();
    let curve_s = r#""curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}"#;
    let list: Vec<(&str, String)> = vec![
        ("wb_manual_ref", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":0}}}"#.into()),
        ("wb_k2000", r#"{"base":{"wb":{"mode":"manual","kelvin":2000,"tint":0}}}"#.into()),
        ("wb_k3000", r#"{"base":{"wb":{"mode":"manual","kelvin":3000,"tint":0}}}"#.into()),
        ("wb_k12000", r#"{"base":{"wb":{"mode":"manual","kelvin":12000,"tint":0}}}"#.into()),
        ("wb_k25000", r#"{"base":{"wb":{"mode":"manual","kelvin":25000,"tint":0}}}"#.into()),
        ("wb_k50000", r#"{"base":{"wb":{"mode":"manual","kelvin":50000,"tint":0}}}"#.into()),
        ("wb_tint_p150", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":150}}}"#.into()),
        ("wb_tint_m150", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":-150}}}"#.into()),
        ("wb_k4500_tint_p75", r#"{"base":{"wb":{"mode":"manual","kelvin":4500,"tint":75}}}"#.into()),
        ("wb_as_shot_ignored", r#"{"base":{"wb":{"mode":"as_shot","kelvin":3000,"tint":100}}}"#.into()),
        ("zone_shadows_p100", r#"{"tone":{"shadows":100}}"#.into()),
        ("zone_shadows_m100", r#"{"tone":{"shadows":-100}}"#.into()),
        ("zone_highlights_p100", r#"{"tone":{"highlights":100}}"#.into()),
        ("zone_highlights_m100", r#"{"tone":{"highlights":-100}}"#.into()),
        ("zone_whites_p100", r#"{"tone":{"whites":100}}"#.into()),
        ("zone_whites_m100", r#"{"tone":{"whites":-100}}"#.into()),
        ("zone_blacks_p100", r#"{"tone":{"blacks":100}}"#.into()),
        ("zone_blacks_m100", r#"{"tone":{"blacks":-100}}"#.into()),
        ("zones_all_p100", r#"{"tone":{"shadows":100,"highlights":100,"whites":100,"blacks":100}}"#.into()),
        ("zones_all_m100", r#"{"tone":{"shadows":-100,"highlights":-100,"whites":-100,"blacks":-100}}"#.into()),
        ("zones_mixed", r#"{"base":{"exposure":0.5},"tone":{"shadows":60,"highlights":-70,"whites":30,"blacks":-40}}"#.into()),
        ("contrast_p100", r#"{"tone":{"contrast":100}}"#.into()),
        ("contrast_m100", r#"{"tone":{"contrast":-100}}"#.into()),
        ("contrast_p50", r#"{"tone":{"contrast":50}}"#.into()),
        ("contrast_curve", format!(r#"{{"tone":{{"contrast":40,{curve_s}}}}}"#)),
        (
            "all_b1",
            format!(
                r#"{{"base":{{"exposure":0.5,"wb":{{"mode":"manual","kelvin":4500,"tint":20}}}},"tone":{{"contrast":30,"shadows":40,"highlights":-30,{curve_s}}},"lut":{{"id":"twist","intensity":60}}}}"#
            ),
        ),
    ];
    for (name, json) in list {
        let recipe = Recipe::from_json(&json).unwrap_or_else(|e| panic!("ca {name}: {e}"));
        out.push(Case { name: name.to_string(), recipe });
    }
    out
}

/// LUT ứng với `lut.id` của các Recipe thử.
pub fn lut_for(recipe: &Recipe) -> Option<Lut3D> {
    recipe.lut.as_ref().map(|l| match l.id.as_str() {
        "warm" => warm_lut(33),
        "twist" => twist_lut(17),
        other => panic!("lut.id thử không biết: {other}"),
    })
}

/// Lưu ảnh sRGB mã hóa dạng 16-bit (làm tròn v*65535) để làm golden: "EDPG", rộng u32, cao u32, rồi u16 little-endian.
pub fn golden_bytes(img: &ImageBuf) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + img.data.len() * 2);
    out.extend_from_slice(b"EDPG");
    out.extend_from_slice(&img.width.to_le_bytes());
    out.extend_from_slice(&img.height.to_le_bytes());
    for v in &img.data {
        out.extend_from_slice(&((v.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes());
    }
    out
}

pub fn parse_golden(bytes: &[u8]) -> Result<ImageBuf, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"EDPG" {
        return Err("không phải tệp golden EDPG".into());
    }
    let w = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let h = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    let n = w as usize * h as usize * 3;
    if bytes.len() != 12 + n * 2 {
        return Err(format!("độ dài {} khác kỳ vọng {}", bytes.len(), 12 + n * 2));
    }
    let data = bytes[12..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as f32 / 65535.0).collect();
    ImageBuf::new(w, h, data)
}

/// Các ảnh thử dùng cho golden: (tên, ảnh). Kích thước nhỏ để golden gọn.
pub fn golden_images() -> Vec<(&'static str, ImageBuf)> {
    vec![
        ("gray_ramp", gray_ramp(128, 4)),
        ("chart24", chart24(6)),
        ("gradient", gradient(61, 47)),
        ("noise_unit", noise(53, 41, 0.0, 1.0, 11)),
        ("noise_hdr", noise(37, 29, -0.05, 3.0, 12)),
        ("sat_grid", sat_grid(2)),
    ]
}

/// Số đo sai khác giữa hai ảnh sRGB mã hóa cùng kích thước.
#[derive(Clone, Debug, Default)]
pub struct Diff {
    pub max_de2000: f64,
    pub mean_de2000: f64,
    pub max_level8: u32,
    pub pixels: usize,
}

pub fn diff(a: &ImageBuf, b: &ImageBuf) -> Diff {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let n = a.width as usize * a.height as usize;
    let mut d = Diff { pixels: n, ..Default::default() };
    let mut sum = 0.0;
    for i in 0..n {
        let pa = [a.data[i * 3] as f64, a.data[i * 3 + 1] as f64, a.data[i * 3 + 2] as f64];
        let pb = [b.data[i * 3] as f64, b.data[i * 3 + 1] as f64, b.data[i * 3 + 2] as f64];
        let de = delta_e2000_srgb(pa, pb);
        sum += de;
        d.max_de2000 = d.max_de2000.max(de);
        for c in 0..3 {
            let (qa, qb) = ((pa[c] * 255.0).round() as i32, (pb[c] * 255.0).round() as i32);
            d.max_level8 = d.max_level8.max((qa - qb).unsigned_abs());
        }
    }
    d.mean_de2000 = sum / n as f64;
    d
}

/// Dung sai giữa các backend và so với tham chiếu CPU (color-pipeline.md mục 8): ΔE2000 tối đa < 1, lệch 8-bit tối đa 1.
pub fn within_tolerance(d: &Diff) -> bool {
    d.max_de2000 < 1.0 && d.max_level8 <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcg_is_deterministic_and_in_range() {
        let mut a = Lcg(5);
        let mut b = Lcg(5);
        for _ in 0..1000 {
            let (x, y) = (a.next_f32(), b.next_f32());
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn cases_have_unique_names() {
        let cs = cases();
        let mut names: Vec<&str> = cs.iter().map(|c| c.name.as_str()).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "tên ca trùng");
        assert!(cs.iter().any(|c| c.name == "wb_k50000") && cs.iter().any(|c| c.name == "all_b1") && cs.iter().any(|c| c.name == "contrast_p100"));
        // mọi ca của GĐ1a vẫn có mặt với tên cũ
        for (name, _) in recipes() {
            assert!(cs.iter().any(|c| c.name == name), "{name}");
        }
        for c in &cs {
            if c.recipe.lut.is_some() {
                assert!(lut_for(&c.recipe).is_some());
            }
        }
    }

    #[test]
    fn sat_grid_has_216_distinct_cells_and_many_out_of_srgb_pixels() {
        let g = sat_grid(2);
        assert_eq!((g.width, g.height), (36, 24));
        assert_eq!(g.pixel(0, 0), g.pixel(1, 1));
        let mut cells = std::collections::BTreeSet::new();
        let mut outside = 0;
        for cy in 0..12 {
            for cx in 0..18 {
                let p = g.pixel(cx * 2, cy * 2);
                cells.insert(p.map(|v| v.to_bits()));
                let s = crate::reference::color::mat_vec(&crate::reference::color::rec2020_to_srgb(), &p.map(|v| v as f64));
                if s.iter().any(|v| *v < 0.0 || *v > 1.0) {
                    outside += 1;
                }
            }
        }
        assert_eq!(cells.len(), 216);
        assert!(outside > 100, "{outside}");
    }

    #[test]
    fn chart_and_recipes_build() {
        let c = chart24(4);
        assert_eq!((c.width, c.height), (24, 16));
        assert_eq!(c.pixel(0, 0), c.pixel(3, 3)); // cùng một ô
        let rs = recipes();
        assert!(rs.len() >= 12);
        assert!(rs.iter().any(|(n, _)| n == "curve_32pts"));
        for (_, r) in &rs {
            if r.lut.is_some() {
                assert!(lut_for(r).is_some());
            }
        }
    }

    #[test]
    fn diff_of_identical_images_is_zero() {
        let img = noise(8, 8, 0.0, 1.0, 3);
        let d = diff(&img, &img);
        assert_eq!(d.max_de2000, 0.0);
        assert_eq!(d.max_level8, 0);
        assert!(within_tolerance(&d));
    }

    #[test]
    fn golden_roundtrip_within_16bit_quantization() {
        let img = noise(9, 7, 0.0, 1.0, 5);
        let back = parse_golden(&golden_bytes(&img)).unwrap();
        assert_eq!((back.width, back.height), (9, 7));
        for (a, b) in img.data.iter().zip(back.data.iter()) {
            assert!((a - b).abs() <= 0.5 / 65535.0 + 1e-7);
        }
        assert!(parse_golden(b"XXXX").is_err());
        let mut bad = golden_bytes(&img);
        bad.pop();
        assert!(parse_golden(&bad).is_err());
    }

    #[test]
    fn diff_detects_difference() {
        let a = noise(8, 8, 0.2, 0.8, 3);
        let mut b = a.clone();
        b.data[0] += 0.1;
        let d = diff(&a, &b);
        assert!(d.max_level8 >= 25 && !within_tolerance(&d));
    }
}
````

**`crates/edp-engine/examples/golden_delta.rs`**

````rust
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
````

- [ ] **Bước 3: Build và test thư viện.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo build --workspace --all-targets -j 2 2>&1 | grep -E "^(warning|error)" -A8 | head -30; cargo test -p edp-engine --lib --release -j 2 -- --test-threads=1 2>&1 | grep -E "test result|FAILED|panicked"
```

Kỳ vọng: không cảnh báo; lib `80 passed` (thêm test `sat_grid_has_216_distinct_cells_and_many_out_of_srgb_pixels` và test shader `contains_only_requested_ops` đã mở rộng).

- [ ] **Bước 4: So GPU với tham chiếu CPU (golden cũ sẽ chưa khớp, chưa chạy `golden`).**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test --release -j 2 -p edp-engine --test gpu_parity --test b1_parity -- --nocapture --test-threads=1 2>&1 | grep -E "test result|FAILED|panicked|backend"
```

Kỳ vọng: mọi test đạt; `b1_parity`: mỗi backend `38 ca`, ΔE2000 tối đa nhỏ hơn 1 và lệch 8-bit tối đa 1 (khi kiểm chứng: 0.103986 trên NVIDIA Vulkan và D3D12, 0.104178 trên WARP); `gpu_parity` ba backend đạt (so tham chiếu ảnh vào qua f16: 0.103986 hoặc 0.104178, 1 bậc). Đây là bằng chứng GPU khớp tham chiếu chia đôi độc lập.

- [ ] **Bước 5: Sinh lại golden và đo tác động.**

```bash
rm -f /e/Project/EDP/crates/edp-engine/tests/golden/*.edpg /e/Project/EDP/crates/edp-engine/tests/golden/manifest.json
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo run --release -j 2 -q -p edp-engine --example make_golden 2>&1 | tail -1 && cargo run --release -j 2 -q -p edp-engine --example golden_delta -- /e/tools/tmp/golden_t3 crates/edp-engine/tests/golden 2>&1 | tail -8
```

Kỳ vọng: `đã ghi 228 golden ...`; bảng `golden_delta` (khi kiểm chứng):

| ảnh | giống | đổi | chỉ mới | ΔE2000 max | ΔE2000 TB | 8-bit max |
|---|---|---|---|---|---|---|
| chart24 | 0 | 38 | 0 | 47.5223 | 5.5885 | 253 |
| gradient | 0 | 38 | 0 | 41.2611 | 4.1481 | 253 |
| gray_ramp | 20 | 18 | 0 | 23.3796 | 1.1167 | 228 |
| noise_hdr | 0 | 38 | 0 | 56.8525 | 12.2427 | 255 |
| noise_unit | 0 | 38 | 0 | 55.2005 | 3.8422 | 254 |
| sat_grid | 0 | 0 | 38 | 0.0000 | 0.0000 | 0 |

Số của bạn phải trùng (golden sinh tất định trên cùng GPU); nếu khác: ghi rõ và hỏi controller. Đây là tác động có chủ ý của gamut mapping (spec mục 3.8): ca nào có pixel ngoài gam sRGB đổi.

- [ ] **Bước 6: Toàn bộ test.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test --workspace --release -j 2 -- --test-threads=1 --nocapture 2>&1 | grep -E "Running|test result|FAILED|panicked|so sánh golden|backend .*: [0-9]+ ca|lệch giữa"
```

Kỳ vọng (khi kiểm chứng): core 15, lib 80, `b1_parity` 4, `golden` 2 (`684 so sánh golden, ΔE2000 tối đa 0.123537, lệch 8-bit tối đa 1`; `lệch giữa backend và NVIDIA Vulkan: ΔE2000 tối đa 0.123612`), `gpu_parity` 3.

- [ ] **Bước 7: Báo cáo Task 4** (trạng thái; đầu ra từng bước; bảng `golden_delta` đã đo).


### Task 5: Phép màu vào pipeline (CPU và GPU), ca thử và golden

**Spec:** mục 3.1, 3.4 đến 3.7, 3.9, 4. **Phụ thuộc:** Task 4. **Files:**
- Tạo: `crates/edp-engine/tests/b2_parity.rs`
- Sửa (thay toàn bộ nội dung): `crates/edp-engine/src/reference/mod.rs`, `crates/edp-engine/src/render.rs`, `crates/edp-engine/src/shader.rs`, `crates/edp-engine/src/testutil.rs`
- Golden: sinh lại (324 tệp), bản cũ sao lưu ra `E:\tools\tmp\golden_t4`.

**Interfaces:**
- Consumes: `reference::coloradj::{ColorOps, apply_color, ...}`, `Recipe.color`, `params` màu.
- Produces: `reference::color_ops(recipe) -> Option<ColorOps>`; `Prepared.color`; `OpSig { sat, vib, hsl, grade, .. }`; `Params` GPU thêm `color`, `hsl[8]`, `grade[3]`; 16 ca thử màu trong `cases()` (tổng 54 ca).

- [ ] **Bước 1: Sao lưu golden hiện tại.**

```bash
cp -r /e/Project/EDP/crates/edp-engine/tests/golden /e/tools/tmp/golden_t4 && ls /e/tools/tmp/golden_t4 | wc -l
```

Kỳ vọng: `229` (228 tệp `.edpg` và `manifest.json`).

- [ ] **Bước 2: Thay các tệp sau bằng đúng nội dung dưới đây.**

**`crates/edp-engine/src/reference/mod.rs`**

````rust
//! Bản tham chiếu CPU f64 của chuỗi phép GĐ1a, GĐ1b1 và GĐ1b2. Viết độc lập với shader để có kiểm tra tuyệt đối.
//! Thứ tự theo docs/specs/recipe-theme.md mục 2: cân bằng trắng -> phơi sáng -> vùng tông -> contrast và đường cong
//! -> saturation, vibrance, HSL, grading -> gamut mapping (đích sRGB) -> LUT 3D -> biến đổi đầu ra.
pub mod color;
pub mod coloradj;
pub mod curve;
pub mod gamut;
pub mod lut;
pub mod tone;
pub mod wb;

use crate::params::WB_REFERENCE_KELVIN;
use color::*;
use coloradj::{ColorOps, Grade, HslBand, Wheel};
use edp_core::recipe::WbMode;
use edp_core::{ImageBuf, Recipe};
use lut::Lut3D;
use tone::Zones;

/// Dữ liệu đã chuẩn bị từ Recipe: ma trận cân bằng trắng, bảng đường cong, LUT. Dùng chung cho CPU và GPU.
/// Mỗi phép chỉ có mặt (Some) khi nó thật sự đổi ảnh, để Recipe mặc định cho kết quả giống hệt GĐ1a.
pub struct Prepared<'a> {
    pub wb: Option<Mat3>,
    pub exposure_ev: f64,
    pub zones: Option<Zones>,
    pub contrast_g: Option<f64>,
    pub curve_table: Option<Vec<f64>>,
    pub color: Option<ColorOps>,
    pub lut: Option<(&'a Lut3D, f64)>, // (LUT, intensity 0..1)
}

pub fn prepare<'a>(recipe: &Recipe, lut: Option<&'a Lut3D>) -> Result<Prepared<'a>, String> {
    recipe.validate()?;
    let curve_table = recipe.tone.curve.as_ref().map(|c| curve::build_table(&c.points));
    let lut = match (&recipe.lut, lut) {
        (Some(l), Some(t)) => Some((t, l.intensity / 100.0)),
        (Some(_), None) => return Err("Recipe có lut nhưng không có dữ liệu LUT".into()),
        (None, _) => None,
    };
    let w = &recipe.base.wb;
    let wb = if w.mode == WbMode::Manual && (w.kelvin != WB_REFERENCE_KELVIN || w.tint != 0.0) {
        Some(wb::wb_matrix(w.kelvin, w.tint))
    } else {
        None
    };
    let t = &recipe.tone;
    let zones = Zones { shadows: t.shadows / 100.0, highlights: t.highlights / 100.0, whites: t.whites / 100.0, blacks: t.blacks / 100.0 };
    let zones = if zones.is_zero() { None } else { Some(zones) };
    let contrast_g = if t.contrast != 0.0 { Some(tone::contrast_gain(t.contrast)) } else { None };
    Ok(Prepared { wb, exposure_ev: recipe.base.exposure, zones, contrast_g, curve_table, color: color_ops(recipe), lut })
}

/// Các phép màu của Recipe (slider chia 100); `None` khi không có phép nào tác động.
pub fn color_ops(recipe: &Recipe) -> Option<ColorOps> {
    let c = &recipe.color;
    let bands: Vec<HslBand> = c.hsl.bands().iter().map(|(_, b)| HslBand { hue: b.hue / 100.0, sat: b.sat / 100.0, lum: b.lum / 100.0 }).collect();
    let hsl: [HslBand; 8] = bands.try_into().expect("8 dải");
    let hsl = if hsl.iter().all(|b| *b == HslBand::default()) { None } else { Some(hsl) };
    let wheel = |w: &edp_core::recipe::GradeWheel| Wheel { hue_deg: w.hue, sat: w.sat / 100.0, lum: w.lum / 100.0 };
    let g = &c.grade;
    let grade = Grade { shadows: wheel(&g.shadows), midtones: wheel(&g.midtones), highlights: wheel(&g.highlights), blending: g.blending / 100.0, balance: g.balance / 100.0 };
    let ops = ColorOps { saturation: c.saturation / 100.0, vibrance: c.vibrance / 100.0, hsl, grade: if grade.is_zero() { None } else { Some(grade) } };
    if ops.is_identity() {
        None
    } else {
        Some(ops)
    }
}

/// Render một pixel: đầu vào linear Rec.2020, đầu ra sRGB mã hóa đã cắt về [0,1].
pub fn render_pixel(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    render_pixel_impl(p, rgb_in, true)
}

fn render_pixel_impl(p: &Prepared, rgb_in: [f32; 3], gamut_map: bool) -> [f64; 3] {
    let mut rgb: Vec3 = [rgb_in[0] as f64, rgb_in[1] as f64, rgb_in[2] as f64];
    // 1. cân bằng trắng
    if let Some(m) = &p.wb {
        rgb = mat_vec(m, &rgb);
    }
    // 2. phơi sáng
    if p.exposure_ev != 0.0 {
        let k = 2f64.powf(p.exposure_ev);
        rgb = [rgb[0] * k, rgb[1] * k, rgb[2] * k];
    }
    // 3. vùng tông
    if let Some(z) = &p.zones {
        rgb = tone::apply_zones(rgb, z);
    }
    // 4. contrast rồi đường cong (chỉ kênh L của Oklab)
    rgb = tone::apply_tone(rgb, p.contrast_g, p.curve_table.as_deref());
    // 5. phép màu trong OkLCh: saturation, vibrance, HSL, grading
    if let Some(c) = &p.color {
        rgb = coloradj::apply_color(rgb, c);
    }
    // 6b. gamut mapping về trong gam sRGB, giữ hue (Ottosson adaptive L0); luôn bật; pixel trong gam không đổi
    if gamut_map {
        rgb = gamut::map_rec2020_to_srgb_gamut(rgb);
    }
    // 7. LUT 3D trong không gian sRGB mã hóa; cắt từng kênh về [0,1] trước khi tra chỉ còn là bảo vệ sai số làm tròn
    if let Some((lut, k)) = &p.lut {
        let s = mat_vec(&rec2020_to_srgb(), &rgb);
        let enc = [srgb_encode(s[0].clamp(0.0, 1.0)), srgb_encode(s[1].clamp(0.0, 1.0)), srgb_encode(s[2].clamp(0.0, 1.0))];
        let l = lut.sample_tetra(enc);
        let mixed = [enc[0] * (1.0 - k) + l[0] * k, enc[1] * (1.0 - k) + l[1] * k, enc[2] * (1.0 - k) + l[2] * k];
        let lin = [srgb_decode(mixed[0]), srgb_decode(mixed[1]), srgb_decode(mixed[2])];
        rgb = mat_vec(&srgb_to_rec2020(), &lin);
    }
    // 9. biến đổi đầu ra: sang sRGB, mã hóa, cắt
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    [srgb_encode(s[0]).clamp(0.0, 1.0), srgb_encode(s[1]).clamp(0.0, 1.0), srgb_encode(s[2]).clamp(0.0, 1.0)]
}

/// Render cả vùng (x, y, w, h) của ảnh; đầu ra là ImageBuf kích thước (w, h) với sRGB mã hóa.
pub fn render_region(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
    if x + w > image.width || y + h > image.height {
        return Err(format!("vùng ({x},{y},{w},{h}) vượt ảnh {}x{}", image.width, image.height));
    }
    let prep = prepare(recipe, lut)?;
    let mut out = ImageBuf::zeros(w, h);
    for j in 0..h {
        for i in 0..w {
            let o = render_pixel(&prep, image.pixel(x + i, y + j));
            out.set_pixel(i, j, [o[0] as f32, o[1] as f32, o[2] as f32]);
        }
    }
    Ok(out)
}

pub fn render(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
    render_region(recipe, lut, image, 0, 0, image.width, image.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(json: &str) -> Recipe {
        Recipe::from_json(json).unwrap()
    }

    #[test]
    fn neutral_recipe_is_srgb_encode_of_converted_input() {
        let img = ImageBuf::new(1, 1, vec![0.18, 0.18, 0.18]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        // xám trung tính Rec.2020 -> xám sRGB: mỗi kênh = encode(0.18)
        let e = srgb_encode(0.18) as f32;
        for c in 0..3 {
            assert!((o.data[c] - e).abs() < 1e-6, "{:?}", o.data);
        }
    }

    #[test]
    fn exposure_plus_one_stop_doubles_linear_value() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        let o = render(&r(r#"{"base":{"exposure":1}}"#), None, &img).unwrap();
        assert!((o.data[0] as f64 - srgb_encode(0.2)).abs() < 1e-6);
    }

    #[test]
    fn diagonal_curve_does_not_change_result() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.9, 0.3]).unwrap();
        let a = render(&r("{}"), None, &img).unwrap();
        let b = render(&r(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}}}"#), None, &img).unwrap();
        for i in 0..a.data.len() {
            assert!((a.data[i] - b.data[i]).abs() < 1e-5, "i={i}");
        }
    }

    #[test]
    fn identity_lut_at_any_intensity_does_not_change_in_gamut_result() {
        let lut = Lut3D::identity(33);
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.3, 0.3]).unwrap();
        let base = render(&r("{}"), None, &img).unwrap();
        for k in [0, 50, 100] {
            let j = format!(r#"{{"lut":{{"id":"id.cube","intensity":{k}}}}}"#);
            let o = render(&r(&j), Some(&lut), &img).unwrap();
            for i in 0..base.data.len() {
                assert!((base.data[i] - o.data[i]).abs() < 1e-5, "k={k} i={i}: {} vs {}", base.data[i], o.data[i]);
            }
        }
    }

    #[test]
    fn lut_intensity_zero_equals_no_lut_and_hundred_equals_full() {
        // LUT đảo kênh (r<->b) để thấy khác biệt rõ.
        let size = 5;
        let mut lut = Lut3D::identity(size);
        for b in 0..size {
            for g in 0..size {
                for rr in 0..size {
                    let s = (size - 1) as f64;
                    let i = ((b * size + g) * size + rr) * 3;
                    lut.data[i..i + 3].copy_from_slice(&[b as f64 / s, g as f64 / s, rr as f64 / s]);
                }
            }
        }
        let img = ImageBuf::new(1, 1, vec![0.3, 0.2, 0.1]).unwrap();
        let none = render(&r("{}"), None, &img).unwrap();
        let z = render(&r(r#"{"lut":{"id":"x","intensity":0}}"#), Some(&lut), &img).unwrap();
        let full = render(&r(r#"{"lut":{"id":"x","intensity":100}}"#), Some(&lut), &img).unwrap();
        let half = render(&r(r#"{"lut":{"id":"x","intensity":50}}"#), Some(&lut), &img).unwrap();
        for c in 0..3 {
            assert!((none.data[c] - z.data[c]).abs() < 1e-5);
        }
        assert!((full.data[0] - none.data[2]).abs() < 0.02 && (full.data[2] - none.data[0]).abs() < 0.02, "{:?} {:?}", full.data, none.data);
        assert!(half.data[0] > full.data[0].min(none.data[0]) - 1e-3 && half.data[0] < full.data[0].max(none.data[0]) + 1e-3);
    }

    #[test]
    fn output_is_clamped_to_unit_interval() {
        let img = ImageBuf::new(1, 1, vec![5.0, -0.3, 0.2]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        for c in 0..3 {
            assert!((0.0..=1.0).contains(&o.data[c]), "{:?}", o.data);
        }
    }

    #[test]
    fn region_render_equals_slice_of_full_render() {
        let mut data = Vec::new();
        for i in 0..(7 * 5) {
            let v = (i as f32) / 35.0;
            data.extend_from_slice(&[v, 1.0 - v, (v * 3.0).fract()]);
        }
        let img = ImageBuf::new(7, 5, data).unwrap();
        let rc = r(r#"{"base":{"exposure":0.5},"tone":{"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 2, 1, 4, 3).unwrap();
        for j in 0..3 {
            for i in 0..4 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 2, j + 1));
            }
        }
        assert!(render_region(&rc, None, &img, 5, 0, 4, 1).is_err());
    }

    #[test]
    fn lut_required_when_recipe_has_lut() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        assert!(render(&r(r#"{"lut":{"id":"x"}}"#), None, &img).is_err());
    }
}
````

**`crates/edp-engine/src/render.rs`**

````rust
//! Render bằng wgpu: một compute pass hợp nhất cho mỗi vùng (tile). Ảnh vào/ra là texture `rgba16float`
//! (ADR-005: lưu f16, tính f32 trong shader). Không dùng `shader-f16`.
use crate::gpu::{AdapterSelector, Gpu};
use crate::reference::tone;
use crate::reference::{self, lut::Lut3D};
use crate::shader::{self, OpSig};
use edp_core::{ImageBuf, Recipe};
use std::borrow::Cow;
use std::collections::HashMap;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    region: [u32; 4],
    exposure: f32,
    lut_intensity: f32,
    lut_size: u32,
    curve_n: u32,
    wb: [[f32; 4]; 3],
    zones: [f32; 4],
    tone: [f32; 4],
    color: [f32; 4],
    hsl: [[f32; 4]; 8],
    grade: [[f32; 4]; 3],
}

struct Pipeline {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

/// Ảnh nguồn đã tải lên GPU (linear Rec.2020, f16).
pub struct GpuImage {
    texture: wgpu::Texture,
    pub width: u32,
    pub height: u32,
}

/// Kết quả một lần dispatch (sRGB mã hóa, f16), chưa đọc về CPU.
pub struct GpuOutput {
    texture: wgpu::Texture,
    pub width: u32,
    pub height: u32,
}

pub struct Renderer {
    pub gpu: Gpu,
    pipelines: HashMap<OpSig, Pipeline>,
}

fn align_up(v: u32, a: u32) -> u32 {
    v.div_ceil(a) * a
}

impl Renderer {
    pub async fn new(selector: &AdapterSelector) -> Result<Renderer, String> {
        Ok(Renderer { gpu: Gpu::request(selector).await?, pipelines: HashMap::new() })
    }

    pub fn upload(&self, image: &ImageBuf) -> Result<GpuImage, String> {
        let limit = self.gpu.device.limits().max_texture_dimension_2d;
        if image.width == 0 || image.height == 0 || image.width > limit || image.height > limit {
            return Err(format!("kích thước ảnh {}x{} ngoài giới hạn texture {limit}", image.width, image.height));
        }
        let extent = wgpu::Extent3d { width: image.width, height: image.height, depth_or_array_layers: 1 };
        let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("edp-src"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let bits = image.to_rgba_f16_bits();
        self.gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&bits),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(image.width * 8), rows_per_image: Some(image.height) },
            extent,
        );
        Ok(GpuImage { texture, width: image.width, height: image.height })
    }

    fn pipeline(&mut self, sig: OpSig) -> &Pipeline {
        if !self.pipelines.contains_key(&sig) {
            let device = &self.gpu.device;
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("edp-shader"),
                source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader::build(sig))),
            });
            let storage = |binding: u32| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            };
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("edp-bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::StorageTexture {
                            access: wgpu::StorageTextureAccess::WriteOnly,
                            format: wgpu::TextureFormat::Rgba16Float,
                            view_dimension: wgpu::TextureViewDimension::D2,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    storage(3),
                    storage(4),
                ],
            });
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("edp-pl"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("edp-pipeline"),
                layout: Some(&pl),
                module: &module,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });
            self.pipelines.insert(sig, Pipeline { pipeline, layout });
        }
        &self.pipelines[&sig]
    }

    fn storage_buffer(&self, label: &str, data: &[f32]) -> wgpu::Buffer {
        // buffer storage không được rỗng: dùng 4 phần tử 0 khi không có dữ liệu
        let dummy = [0.0f32; 4];
        let data = if data.is_empty() { &dummy[..] } else { data };
        let buf = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (data.len() * 4) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.gpu.queue.write_buffer(&buf, 0, bytemuck::cast_slice(data));
        buf
    }

    /// Gửi lệnh render vùng (x, y, w, h) của `src`. Không chờ GPU xong.
    pub fn dispatch(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32) -> Result<GpuOutput, String> {
        if w == 0 || h == 0 || x + w > src.width || y + h > src.height {
            return Err(format!("vùng ({x},{y},{w},{h}) không hợp lệ với ảnh {}x{}", src.width, src.height));
        }
        let prep = reference::prepare(recipe, lut)?;
        let sig = OpSig {
            wb: prep.wb.is_some(),
            exposure: prep.exposure_ev != 0.0,
            zones: prep.zones.is_some(),
            contrast: prep.contrast_g.is_some(),
            curve: prep.curve_table.is_some(),
            lut: prep.lut.is_some(),
            sat: prep.color.as_ref().is_some_and(|c| c.saturation != 0.0),
            vib: prep.color.as_ref().is_some_and(|c| c.vibrance != 0.0),
            hsl: prep.color.as_ref().is_some_and(|c| c.hsl.is_some()),
            grade: prep.color.as_ref().is_some_and(|c| c.grade.is_some()),
        };
        let curve_f32: Vec<f32> = prep.curve_table.as_ref().map(|t| t.iter().map(|v| *v as f32).collect()).unwrap_or_default();
        let (lut_f32, lut_size, lut_k): (Vec<f32>, u32, f32) = match prep.lut {
            Some((l, k)) => (l.data.iter().map(|v| *v as f32).collect(), l.size as u32, k as f32),
            None => (Vec::new(), 0, 0.0),
        };
        let wb_rows = match &prep.wb {
            Some(m) => [
                [m[0][0] as f32, m[0][1] as f32, m[0][2] as f32, 0.0],
                [m[1][0] as f32, m[1][1] as f32, m[1][2] as f32, 0.0],
                [m[2][0] as f32, m[2][1] as f32, m[2][2] as f32, 0.0],
            ],
            None => [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
        };
        let zones = prep.zones.unwrap_or_default();
        let mut color = [0.0f32; 4];
        let mut hsl = [[0.0f32; 4]; 8];
        let mut grade = [[0.0f32; 4]; 3];
        color[2] = 0.5;
        if let Some(c) = &prep.color {
            color[0] = c.saturation as f32;
            color[1] = c.vibrance as f32;
            if let Some(bands) = &c.hsl {
                for (k, b) in bands.iter().enumerate() {
                    hsl[k] = [b.hue as f32, b.sat as f32, b.lum as f32, 0.0];
                }
            }
            if let Some(g) = &c.grade {
                color[2] = g.blending as f32;
                color[3] = g.balance as f32;
                for (k, w) in [g.shadows, g.midtones, g.highlights].iter().enumerate() {
                    grade[k] = [w.hue_deg.to_radians() as f32, w.sat as f32, w.lum as f32, 0.0];
                }
            }
        }
        let params = Params {
            region: [x, y, w, h],
            exposure: prep.exposure_ev as f32,
            lut_intensity: lut_k,
            lut_size,
            curve_n: curve_f32.len() as u32,
            wb: wb_rows,
            zones: [zones.shadows as f32, zones.highlights as f32, zones.whites as f32, zones.blacks as f32],
            tone: [prep.contrast_g.unwrap_or(1.0) as f32, tone::pivot() as f32, 0.0, 0.0],
            color,
            hsl,
            grade,
        };
        let curve_buf = self.storage_buffer("edp-curve", &curve_f32);
        let lut_buf = self.storage_buffer("edp-lut", &lut_f32);
        let param_buf = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("edp-params"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.gpu.queue.write_buffer(&param_buf, 0, bytemuck::bytes_of(&params));
        let out_tex = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("edp-out"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let src_view = src.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let out_view = out_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let device = self.gpu.device.clone();
        let queue = self.gpu.queue.clone();
        let p = self.pipeline(sig);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("edp-bg"),
            layout: &p.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&src_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&out_view) },
                wgpu::BindGroupEntry { binding: 2, resource: param_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: curve_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: lut_buf.as_entire_binding() },
            ],
        });
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-enc") });
        {
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-pass"), timestamp_writes: None });
            pass.set_pipeline(&p.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
        }
        queue.submit([enc.finish()]);
        Ok(GpuOutput { texture: out_tex, width: w, height: h })
    }

    /// Chờ GPU xong mọi việc đã gửi (chỉ có nghĩa trên native; trên trình duyệt không làm gì).
    pub fn wait_idle(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = self.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        }
    }

    /// Đẩy các lệnh tải lên đang chờ và chờ GPU xong (để đo riêng thời gian tải lên; chỉ có nghĩa trên native).
    pub fn flush(&self) {
        self.gpu.queue.submit(std::iter::empty());
        self.wait_idle();
    }

    /// Đọc kết quả về CPU thành ImageBuf (sRGB mã hóa, f32 từ f16).
    pub async fn readback(&self, out: &GpuOutput) -> Result<ImageBuf, String> {
        let (w, h) = (out.width, out.height);
        let bpr = align_up(w * 8, 256);
        let buffer = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("edp-readback"),
            size: bpr as u64 * h as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-rb-enc") });
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &out.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(h) },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.gpu.queue.submit([enc.finish()]);
        let (tx, rx) = futures_channel::oneshot::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.wait_idle();
        rx.await.map_err(|_| "kênh map bị hủy".to_string())?.map_err(|e| format!("map_async lỗi: {e}"))?;
        let mut bits: Vec<u16> = Vec::with_capacity(w as usize * h as usize * 4);
        {
            let view = buffer.slice(..).get_mapped_range().map_err(|e| format!("get_mapped_range lỗi: {e}"))?;
            let bytes: &[u8] = &view;
            for row in 0..h as usize {
                let start = row * bpr as usize;
                let row_bytes = &bytes[start..start + w as usize * 8];
                bits.extend(row_bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])));
            }
        }
        buffer.unmap();
        ImageBuf::from_rgba_f16_bits(w, h, &bits)
    }

    pub async fn render_region(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
        let out = self.dispatch(recipe, lut, src, x, y, w, h)?;
        self.readback(&out).await
    }

    /// Render cả ảnh một lần.
    pub async fn render(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
        let src = self.upload(image)?;
        self.render_region(recipe, lut, &src, 0, 0, image.width, image.height).await
    }

    /// Render theo tile `tile_w` x `tile_h` rồi ghép lại (tile cuối có thể nhỏ hơn).
    pub async fn render_tiled(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, tile_w: u32, tile_h: u32) -> Result<ImageBuf, String> {
        if tile_w == 0 || tile_h == 0 {
            return Err("kích thước tile bằng 0".into());
        }
        let src = self.upload(image)?;
        let mut out = ImageBuf::zeros(image.width, image.height);
        let mut y = 0;
        while y < image.height {
            let h = tile_h.min(image.height - y);
            let mut x = 0;
            while x < image.width {
                let w = tile_w.min(image.width - x);
                let tile = self.render_region(recipe, lut, &src, x, y, w, h).await?;
                for j in 0..h {
                    for i in 0..w {
                        out.set_pixel(x + i, y + j, tile.pixel(i, j));
                    }
                }
                x += w;
            }
            y += h;
        }
        Ok(out)
    }
}
````

**`crates/edp-engine/src/shader.rs`**

````rust
//! Dựng mã WGSL cho một chuỗi phép. Mỗi phép là một đoạn trong một entry point duy nhất, giá trị giữ ở f32 trong
//! thanh ghi giữa các phép (không cắt giữa các giai đoạn, color-pipeline.md mục 1.3). Hằng số ma trận lấy từ
//! `reference::color` (cùng một nguồn số liệu) và in ra với độ chính xác f32; tham số thẩm mỹ lấy từ `params`.
use crate::params::*;
use crate::reference::color::*;
use crate::reference::gamut::{CUSP_STEPS, GAMUT_ALPHA, GAMUT_C_EPS, GAMUT_EPS_IN, LMSP_FROM_LAB_O, LMS_FROM_SRGB_O, SRGB_FROM_LMS_O};

/// Chữ ký các phép có mặt; dùng làm khóa cache pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OpSig {
    pub wb: bool,
    pub exposure: bool,
    pub zones: bool,
    pub contrast: bool,
    pub curve: bool,
    pub lut: bool,
    pub sat: bool,
    pub vib: bool,
    pub hsl: bool,
    pub grade: bool,
}

impl OpSig {
    /// Chữ ký không có phép nào (chỉ biến đổi đầu ra).
    pub fn none() -> OpSig {
        OpSig { wb: false, exposure: false, zones: false, contrast: false, curve: false, lut: false, sat: false, vib: false, hsl: false, grade: false }
    }
}

fn f(v: f64) -> String {
    format!("{:?}", v as f32)
}

fn rows(name: &str, m: &Mat3) -> String {
    let mut s = String::new();
    for (i, r) in m.iter().enumerate() {
        s.push_str(&format!("const {name}_R{i}: vec3<f32> = vec3<f32>({}, {}, {});\n", f(r[0]), f(r[1]), f(r[2])));
    }
    s
}

fn zone_consts(prefix: &str, z: &Zone) -> String {
    format!("const {prefix}_LO: f32 = {};\nconst {prefix}_HI: f32 = {};\nconst {prefix}_R: f32 = {};\n", f(z.lo), f(z.hi), f(z.range_ev))
}

pub fn build(sig: OpSig) -> String {
    let m_2020_lms = rec2020_to_lms();
    let m_lms_2020 = mat_inv(&m_2020_lms);
    let m_2020_srgb = rec2020_to_srgb();
    let m_srgb_2020 = srgb_to_rec2020();
    let y_row = rec2020_to_xyz()[1];
    let mut s = String::new();
    s.push_str(&rows("M_2020_LMS", &m_2020_lms));
    s.push_str(&rows("M_LMS_2020", &m_lms_2020));
    s.push_str(&rows("M_LAB_FROM_LMSP", &OKLAB_M2));
    s.push_str(&rows("M_LMSP_FROM_LAB", &mat_inv(&OKLAB_M2)));
    s.push_str(&rows("M_2020_SRGB", &m_2020_srgb));
    s.push_str(&rows("M_SRGB_2020", &m_srgb_2020));
    s.push_str(&rows("G_LMS_FROM_SRGB", &LMS_FROM_SRGB_O));
    s.push_str(&rows("G_LMSP_FROM_LAB", &LMSP_FROM_LAB_O));
    s.push_str(&rows("G_SRGB_FROM_LMS", &SRGB_FROM_LMS_O));
    s.push_str(&format!("const GAMUT_EPS_IN: f32 = {};\nconst GAMUT_C_EPS: f32 = {};\nconst GAMUT_ALPHA: f32 = {};\n", f(GAMUT_EPS_IN), f(GAMUT_C_EPS), f(GAMUT_ALPHA)));
    s.push_str(&format!("const CUSP_STEPS: i32 = {CUSP_STEPS};\n"));
    s.push_str(&format!(
        "const COLOR_GATE_C: f32 = {};\nconst VIB_C_LO: f32 = {};\nconst VIB_C_HI: f32 = {};\nconst VIB_SKIN_HUE: f32 = {};\nconst VIB_SKIN_HALF: f32 = {};\nconst VIB_SKIN_PROTECT: f32 = {};\n",
        f(COLOR_GATE_C), f(VIB_C_LO), f(VIB_C_HI), f(VIB_SKIN_HUE), f(VIB_SKIN_HALF), f(VIB_SKIN_PROTECT)
    ));
    s.push_str(&format!("const HSL_HUE_RANGE: f32 = {};\nconst HSL_LUM_RANGE: f32 = {};\n", f(HSL_HUE_RANGE), f(HSL_LUM_RANGE)));
    s.push_str(&format!(
        "const GRADE_BALANCE_RANGE: f32 = {};\nconst GRADE_SPREAD: f32 = {};\nconst GRADE_WIDTH_MIN: f32 = {};\nconst GRADE_WIDTH_MAX: f32 = {};\nconst GRADE_MAX_CHROMA: f32 = {};\nconst GRADE_LUM_RANGE: f32 = {};\n",
        f(GRADE_BALANCE_RANGE), f(GRADE_SPREAD), f(GRADE_WIDTH_MIN), f(GRADE_WIDTH_MAX), f(GRADE_MAX_CHROMA), f(GRADE_LUM_RANGE)
    ));
    let hc = HSL_CENTERS;
    s.push_str(&format!(
        "const HSL_CENTERS: array<f32, 8> = array<f32, 8>({}, {}, {}, {}, {}, {}, {}, {});\n",
        f(hc[0]), f(hc[1]), f(hc[2]), f(hc[3]), f(hc[4]), f(hc[5]), f(hc[6]), f(hc[7])
    ));
    s.push_str(&format!("const Y_ROW: vec3<f32> = vec3<f32>({}, {}, {});\n", f(y_row[0]), f(y_row[1]), f(y_row[2])));
    s.push_str(&format!("const MID_GRAY: f32 = {};\n", f(MID_GRAY)));
    s.push_str(&zone_consts("SH", &SHADOWS));
    s.push_str(&zone_consts("HI", &HIGHLIGHTS));
    s.push_str(&zone_consts("WH", &WHITES));
    s.push_str(&zone_consts("BL", &BLACKS));
    s.push_str(
        r#"
struct Params {
    region: vec4<u32>,   // x, y, w, h của vùng cần render trong ảnh nguồn
    exposure: f32,       // EV
    lut_intensity: f32,  // 0..1
    lut_size: u32,
    curve_n: u32,
    wb0: vec4<f32>,      // ba hàng của ma trận cân bằng trắng (Rec.2020 -> Rec.2020)
    wb1: vec4<f32>,
    wb2: vec4<f32>,
    zones: vec4<f32>,    // shadows, highlights, whites, blacks (slider / 100)
    tone: vec4<f32>,     // x: gain contrast g, y: điểm trụ m
    color: vec4<f32>,    // x: saturation, y: vibrance (slider / 100), z: blending (0..1), w: balance (-1..1)
    hsl: array<vec4<f32>, 8>,   // 8 dải theo thứ tự hue tăng dần: x hue, y sat, z lum (slider / 100)
    grade: array<vec4<f32>, 3>, // shadows, midtones, highlights: x hue (radian), y sat (0..1), z lum (-1..1)
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba16float, write>;
@group(0) @binding(2) var<uniform> P: Params;
@group(0) @binding(3) var<storage, read> curve_tab: array<f32>;
@group(0) @binding(4) var<storage, read> lut_tab: array<f32>;

fn mulm(r0: vec3<f32>, r1: vec3<f32>, r2: vec3<f32>, v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(r0, v), dot(r1, v), dot(r2, v));
}

fn srgb_encode(v: f32) -> f32 {
    let a = abs(v);
    let s = select(1.0, -1.0, v < 0.0);
    if (a > 0.0031308) {
        return s * (1.055 * pow(a, 1.0 / 2.4) - 0.055);
    }
    return 12.92 * v;
}

fn srgb_decode(v: f32) -> f32 {
    let a = abs(v);
    let s = select(1.0, -1.0, v < 0.0);
    if (a <= 0.04045) {
        return v / 12.92;
    }
    return s * pow((a + 0.055) / 1.055, 2.4);
}

fn cbrt_s(x: f32) -> f32 {
    let a = abs(x);
    if (a < 1.0e-30) {
        return 0.0;
    }
    return select(1.0, -1.0, x < 0.0) * pow(a, 1.0 / 3.0);
}

fn to_oklab(rgb: vec3<f32>) -> vec3<f32> {
    let lms = mulm(M_2020_LMS_R0, M_2020_LMS_R1, M_2020_LMS_R2, rgb);
    let lp = vec3<f32>(cbrt_s(lms.x), cbrt_s(lms.y), cbrt_s(lms.z));
    return mulm(M_LAB_FROM_LMSP_R0, M_LAB_FROM_LMSP_R1, M_LAB_FROM_LMSP_R2, lp);
}

fn from_oklab(lab: vec3<f32>) -> vec3<f32> {
    let lp = mulm(M_LMSP_FROM_LAB_R0, M_LMSP_FROM_LAB_R1, M_LMSP_FROM_LAB_R2, lab);
    let lms = lp * lp * lp;
    return mulm(M_LMS_2020_R0, M_LMS_2020_R1, M_LMS_2020_R2, lms);
}

fn curve_lookup(l: f32) -> f32 {
    let c = clamp(l, 0.0, 1.0);
    let n = P.curve_n;
    let t = c * f32(n - 1u);
    let i0 = min(u32(floor(t)), n - 2u);
    let fr = t - f32(i0);
    return curve_tab[i0] * (1.0 - fr) + curve_tab[i0 + 1u] * fr + (l - c);
}

fn zone_ev(y: f32) -> f32 {
    let u = log2(max(y, 1.0e-6) / MID_GRAY);
    return SH_R * P.zones.x * (1.0 - smoothstep(SH_LO, SH_HI, u))
         + HI_R * P.zones.y * smoothstep(HI_LO, HI_HI, u)
         + WH_R * P.zones.z * smoothstep(WH_LO, WH_HI, u)
         + BL_R * P.zones.w * (1.0 - smoothstep(BL_LO, BL_HI, u));
}

fn tone_f(x: f32, m: f32, g: f32) -> f32 {
    if (x <= 0.0 || x >= 1.0) {
        return x;
    }
    if (x < m) {
        return m * pow(x / m, g);
    }
    return 1.0 - (1.0 - m) * pow((1.0 - x) / (1.0 - m), g);
}

fn lut_at(r: u32, g: u32, b: u32) -> vec3<f32> {
    let i = ((b * P.lut_size + g) * P.lut_size + r) * 3u;
    return vec3<f32>(lut_tab[i], lut_tab[i + 1u], lut_tab[i + 2u]);
}

fn lut_tetra(rgb: vec3<f32>) -> vec3<f32> {
    let n = P.lut_size;
    let s = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)) * f32(n - 1u);
    let i0 = min(vec3<u32>(floor(s)), vec3<u32>(n - 2u));
    let fv = s - vec3<f32>(i0);
    let r = i0.x;
    let g = i0.y;
    let b = i0.z;
    let c000 = lut_at(r, g, b);
    let c100 = lut_at(r + 1u, g, b);
    let c010 = lut_at(r, g + 1u, b);
    let c001 = lut_at(r, g, b + 1u);
    let c110 = lut_at(r + 1u, g + 1u, b);
    let c101 = lut_at(r + 1u, g, b + 1u);
    let c011 = lut_at(r, g + 1u, b + 1u);
    let c111 = lut_at(r + 1u, g + 1u, b + 1u);
    let fr = fv.x;
    let fg = fv.y;
    let fb = fv.z;
    var o: vec3<f32>;
    if (fr >= fg) {
        if (fg >= fb) {
            o = c000 + fr * (c100 - c000) + fg * (c110 - c100) + fb * (c111 - c110);
        } else if (fr >= fb) {
            o = c000 + fr * (c100 - c000) + fb * (c101 - c100) + fg * (c111 - c101);
        } else {
            o = c000 + fb * (c001 - c000) + fr * (c101 - c001) + fg * (c111 - c101);
        }
    } else if (fr >= fb) {
        o = c000 + fg * (c010 - c000) + fr * (c110 - c010) + fb * (c111 - c110);
    } else if (fg >= fb) {
        o = c000 + fg * (c010 - c000) + fb * (c011 - c010) + fr * (c111 - c011);
    } else {
        o = c000 + fb * (c001 - c000) + fg * (c011 - c001) + fr * (c111 - c011);
    }
    return o;
}

// ---- Phép màu trong OkLCh (spec GĐ1b2 mục 3.3 đến 3.7). Bản dịch từng công thức của reference/coloradj.rs.
const PI_F: f32 = 3.14159265358979;

fn hue_deg_of(a: f32, b: f32) -> f32 {
    var h = atan2(b, a) * 57.29577951308232;
    if (h < 0.0) {
        h = h + 360.0;
    }
    return h;
}

fn hue_diff(a: f32, b: f32) -> f32 {
    return ((a - b + 540.0) % 360.0) - 180.0;
}

fn vib_gain(c: f32, h: f32, v: f32) -> f32 {
    let w_c = 1.0 - smoothstep(VIB_C_LO, VIB_C_HI, c);
    let d = hue_diff(h, VIB_SKIN_HUE);
    var bump = 0.0;
    if (abs(d) < VIB_SKIN_HALF) {
        bump = 0.5 * (1.0 + cos(PI_F * d / VIB_SKIN_HALF));
    }
    return 1.0 + v * w_c * (1.0 - VIB_SKIN_PROTECT * bump);
}

fn apply_hsl(lab: vec3<f32>) -> vec3<f32> {
    let c = sqrt(lab.y * lab.y + lab.z * lab.z);
    let h = hue_deg_of(lab.y, lab.z);
    var hs = HSL_CENTERS;
    var hh = h;
    if (hh < hs[0]) {
        hh = hh + 360.0;
    }
    var i = 7u;
    for (var k = 0u; k < 7u; k = k + 1u) {
        if (hh >= hs[k] && hh < hs[k + 1u]) {
            i = k;
            break;
        }
    }
    var lo = hs[7];
    var hi = hs[0] + 360.0;
    if (i < 7u) {
        lo = hs[i];
        hi = hs[i + 1u];
    }
    let t = (hh - lo) / (hi - lo);
    let wi = 0.5 * (1.0 + cos(PI_F * t));
    let j = (i + 1u) % 8u;
    let d = P.hsl[i].xyz * wi + P.hsl[j].xyz * (1.0 - wi);
    let g = smoothstep(0.0, COLOR_GATE_C, c);
    let h2 = (h + g * d.x * HSL_HUE_RANGE) * 0.017453292519943295;
    let c2 = c * (1.0 + d.y);
    let l2 = lab.x + g * d.z * HSL_LUM_RANGE;
    return vec3<f32>(l2, c2 * cos(h2), c2 * sin(h2));
}

fn apply_grade(lab: vec3<f32>) -> vec3<f32> {
    let cen = 0.5 - GRADE_BALANCE_RANGE * P.color.w;
    let width = GRADE_WIDTH_MIN + (GRADE_WIDTH_MAX - GRADE_WIDTH_MIN) * P.color.z;
    let cs = cen - GRADE_SPREAD;
    let ch = cen + GRADE_SPREAD;
    let ws = 1.0 - smoothstep(cs - width, cs + width, lab.x);
    let wh = smoothstep(ch - width, ch + width, lab.x);
    let wm = clamp(1.0 - ws - wh, 0.0, 1.0);
    var l = lab.x;
    var a = lab.y;
    var b = lab.z;
    for (var k = 0u; k < 3u; k = k + 1u) {
        var w = ws;
        if (k == 1u) {
            w = wm;
        } else if (k == 2u) {
            w = wh;
        }
        let wheel = P.grade[k];
        a = a + GRADE_MAX_CHROMA * wheel.y * w * cos(wheel.x);
        b = b + GRADE_MAX_CHROMA * wheel.y * w * sin(wheel.x);
        l = l + GRADE_LUM_RANGE * wheel.z * w;
    }
    return vec3<f32>(l, a, b);
}

// ---- Gamut mapping (spec GĐ1b2 mục 3.8): Björn Ottosson, "sRGB gamut clipping", adaptive L0 (L0 = 0.5), giấy phép MIT
// (xem reference/gamut.rs). Chép thuật toán của tác giả; khác tác giả: hướng (a, b) luôn là vector đơn vị, CUSP_STEPS bước
// Halley cho cusp.
fn g_to_lab(rgb: vec3<f32>) -> vec3<f32> {
    let lms = mulm(G_LMS_FROM_SRGB_R0, G_LMS_FROM_SRGB_R1, G_LMS_FROM_SRGB_R2, rgb);
    let lp = vec3<f32>(cbrt_s(lms.x), cbrt_s(lms.y), cbrt_s(lms.z));
    return mulm(M_LAB_FROM_LMSP_R0, M_LAB_FROM_LMSP_R1, M_LAB_FROM_LMSP_R2, lp);
}

fn g_from_lab(lab: vec3<f32>) -> vec3<f32> {
    let lp = mulm(G_LMSP_FROM_LAB_R0, G_LMSP_FROM_LAB_R1, G_LMSP_FROM_LAB_R2, lab);
    return mulm(G_SRGB_FROM_LMS_R0, G_SRGB_FROM_LMS_R1, G_SRGB_FROM_LMS_R2, lp * lp * lp);
}

fn g_max_saturation(a: f32, b: f32) -> f32 {
    var k0: f32;
    var k1: f32;
    var k2: f32;
    var k3: f32;
    var k4: f32;
    var w: vec3<f32>;
    if (-1.88170328 * a - 0.80936493 * b > 1.0) {
        k0 = 1.19086277; k1 = 1.76576728; k2 = 0.59662641; k3 = 0.75515197; k4 = 0.56771245;
        w = vec3<f32>(4.0767416621, -3.3077115913, 0.2309699292);
    } else if (1.81444104 * a - 1.19445276 * b > 1.0) {
        k0 = 0.73956515; k1 = -0.45954404; k2 = 0.08285427; k3 = 0.12541070; k4 = 0.14503204;
        w = vec3<f32>(-1.2684380046, 2.6097574011, -0.3413193965);
    } else {
        k0 = 1.35733652; k1 = -0.00915799; k2 = -1.15130210; k3 = -0.50559606; k4 = 0.00692167;
        w = vec3<f32>(-0.0041960863, -0.7034186147, 1.7076147010);
    }
    var s = k0 + k1 * a + k2 * b + k3 * a * a + k4 * a * b;
    let kl = 0.3963377774 * a + 0.2158037573 * b;
    let km = -0.1055613458 * a - 0.0638541728 * b;
    let ks = -0.0894841775 * a - 1.2914855480 * b;
    for (var i = 0; i < CUSP_STEPS; i = i + 1) {
        let l_ = 1.0 + s * kl;
        let m_ = 1.0 + s * km;
        let s_ = 1.0 + s * ks;
        let l = l_ * l_ * l_;
        let m = m_ * m_ * m_;
        let ss = s_ * s_ * s_;
        let f = w.x * l + w.y * m + w.z * ss;
        let f1 = w.x * (3.0 * kl * l_ * l_) + w.y * (3.0 * km * m_ * m_) + w.z * (3.0 * ks * s_ * s_);
        let f2 = w.x * (6.0 * kl * kl * l_) + w.y * (6.0 * km * km * m_) + w.z * (6.0 * ks * ks * s_);
        s = s - f * f1 / (f1 * f1 - 0.5 * f * f2);
    }
    return s;
}

fn g_cusp(a: f32, b: f32) -> vec2<f32> {
    let s_cusp = g_max_saturation(a, b);
    let rgb = g_from_lab(vec3<f32>(1.0, s_cusp * a, s_cusp * b));
    let l_cusp = pow(1.0 / max(max(rgb.x, rgb.y), rgb.z), 1.0 / 3.0);
    return vec2<f32>(l_cusp, l_cusp * s_cusp);
}

fn g_channel_t(w: vec3<f32>, lc: f32, mc: f32, sc: f32, ldt: f32, mdt: f32, sdt: f32, ldt2: f32, mdt2: f32, sdt2: f32) -> f32 {
    let r = w.x * lc + w.y * mc + w.z * sc - 1.0;
    let r1 = w.x * ldt + w.y * mdt + w.z * sdt;
    let r2 = w.x * ldt2 + w.y * mdt2 + w.z * sdt2;
    let u = r1 / (r1 * r1 - 0.5 * r * r2);
    if (u >= 0.0) {
        return -r * u;
    }
    return 1.0e30;
}

fn g_intersection(a: f32, b: f32, l1: f32, c1: f32, l0: f32) -> f32 {
    let cusp = g_cusp(a, b);
    if ((l1 - l0) * cusp.y - (cusp.x - l0) * c1 <= 0.0) {
        return cusp.y * l0 / (c1 * cusp.x + cusp.y * (l0 - l1));
    }
    var t = cusp.y * (l0 - 1.0) / (c1 * (cusp.x - 1.0) + cusp.y * (l0 - l1));
    let dl = l1 - l0;
    let kl = 0.3963377774 * a + 0.2158037573 * b;
    let km = -0.1055613458 * a - 0.0638541728 * b;
    let ks = -0.0894841775 * a - 1.2914855480 * b;
    let l_dt = dl + c1 * kl;
    let m_dt = dl + c1 * km;
    let s_dt = dl + c1 * ks;
    let l = l0 * (1.0 - t) + t * l1;
    let c = t * c1;
    let l_ = l + c * kl;
    let m_ = l + c * km;
    let s_ = l + c * ks;
    let lc = l_ * l_ * l_;
    let mc = m_ * m_ * m_;
    let sc = s_ * s_ * s_;
    let ldt = 3.0 * l_dt * l_ * l_;
    let mdt = 3.0 * m_dt * m_ * m_;
    let sdt = 3.0 * s_dt * s_ * s_;
    let ldt2 = 6.0 * l_dt * l_dt * l_;
    let mdt2 = 6.0 * m_dt * m_dt * m_;
    let sdt2 = 6.0 * s_dt * s_dt * s_;
    let t_r = g_channel_t(vec3<f32>(4.0767416621, -3.3077115913, 0.2309699292), lc, mc, sc, ldt, mdt, sdt, ldt2, mdt2, sdt2);
    let t_g = g_channel_t(vec3<f32>(-1.2684380046, 2.6097574011, -0.3413193965), lc, mc, sc, ldt, mdt, sdt, ldt2, mdt2, sdt2);
    let t_b = g_channel_t(vec3<f32>(-0.0041960863, -0.7034186147, 1.7076147010), lc, mc, sc, ldt, mdt, sdt, ldt2, mdt2, sdt2);
    t = t + min(t_r, min(t_g, t_b));
    return t;
}

// Đưa pixel linear Rec.2020 về trong gam sRGB; pixel trong gam (kể cả sai số GAMUT_EPS_IN) trả về nguyên giá trị.
fn gamut_map(rgb: vec3<f32>) -> vec3<f32> {
    let s = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    if (all(s >= vec3<f32>(-GAMUT_EPS_IN)) && all(s <= vec3<f32>(1.0 + GAMUT_EPS_IN))) {
        return rgb;
    }
    let lab = g_to_lab(s);
    let c_raw = sqrt(lab.y * lab.y + lab.z * lab.z);
    var a_ = 1.0;
    var b_ = 0.0;
    if (c_raw > 1.0e-30) {
        a_ = lab.y / c_raw;
        b_ = lab.z / c_raw;
    }
    let c1 = max(c_raw, GAMUT_C_EPS);
    let l1 = lab.x;
    let ld = l1 - 0.5;
    let e1 = 0.5 + abs(ld) + GAMUT_ALPHA * c1;
    let sg = select(select(0.0, -1.0, ld < 0.0), 1.0, ld > 0.0);
    let l0 = 0.5 * (1.0 + sg * (e1 - sqrt(max(e1 * e1 - 2.0 * abs(ld), 0.0))));
    let t = g_intersection(a_, b_, l1, c1, l0);
    let lc = l0 * (1.0 - t) + t * l1;
    let cc = t * c1;
    let o = g_from_lab(vec3<f32>(lc, cc * a_, cc * b_));
    return mulm(M_SRGB_2020_R0, M_SRGB_2020_R1, M_SRGB_2020_R2, o);
}
"#,
    );
    // contrast rồi đường cong trên một giá trị tông (chỉ khi có ít nhất một trong hai)
    if sig.contrast || sig.curve {
        s.push_str("\nfn tone_value(x: f32) -> f32 {\n    var v = x;\n");
        if sig.contrast {
            s.push_str("    v = tone_f(v, P.tone.y, P.tone.x);\n");
        }
        if sig.curve {
            s.push_str("    v = curve_lookup(v);\n");
        }
        s.push_str("    return v;\n}\n");
    }
    s.push_str(
        r#"
@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= P.region.z || gid.y >= P.region.w) {
        return;
    }
    let px = vec2<i32>(i32(P.region.x + gid.x), i32(P.region.y + gid.y));
    var rgb = textureLoad(src, px, 0).rgb;
"#,
    );
    if sig.wb {
        s.push_str("    rgb = mulm(P.wb0.xyz, P.wb1.xyz, P.wb2.xyz, rgb);\n");
    }
    if sig.exposure {
        s.push_str("    rgb = rgb * exp2(P.exposure);\n");
    }
    if sig.zones {
        s.push_str("    rgb = rgb * exp2(zone_ev(dot(Y_ROW, rgb)));\n");
    }
    if sig.contrast || sig.curve {
        s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = tone_value(lab.x);\n        rgb = from_oklab(lab);\n    }\n");
    }
    if sig.sat || sig.vib || sig.hsl || sig.grade {
        s.push_str("    {\n        var lab = to_oklab(rgb);\n");
        if sig.sat {
            s.push_str("        let ks = 1.0 + P.color.x;\n        lab = vec3<f32>(lab.x, lab.y * ks, lab.z * ks);\n");
        }
        if sig.vib {
            s.push_str(
                "        {\n            let c = sqrt(lab.y * lab.y + lab.z * lab.z);\n            let k = vib_gain(c, hue_deg_of(lab.y, lab.z), P.color.y);\n            lab = vec3<f32>(lab.x, lab.y * k, lab.z * k);\n        }\n",
            );
        }
        if sig.hsl {
            s.push_str("        lab = apply_hsl(lab);\n");
        }
        if sig.grade {
            s.push_str("        lab = apply_grade(lab);\n");
        }
        s.push_str("        rgb = from_oklab(lab);\n    }\n");
    }
    s.push_str("    rgb = gamut_map(rgb);\n");
    if sig.lut {
        s.push_str(
            r#"    {
        let sl = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
        let enc = vec3<f32>(srgb_encode(clamp(sl.x, 0.0, 1.0)), srgb_encode(clamp(sl.y, 0.0, 1.0)), srgb_encode(clamp(sl.z, 0.0, 1.0)));
        let l = lut_tetra(enc);
        let k = P.lut_intensity;
        let mixed = enc * (1.0 - k) + l * k;
        let lin = vec3<f32>(srgb_decode(mixed.x), srgb_decode(mixed.y), srgb_decode(mixed.z));
        rgb = mulm(M_SRGB_2020_R0, M_SRGB_2020_R1, M_SRGB_2020_R2, lin);
    }
"#,
        );
    }
    s.push_str(
        r#"    let so = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    let oc = clamp(vec3<f32>(srgb_encode(so.x), srgb_encode(so.y), srgb_encode(so.z)), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(oc, 1.0));
}
"#,
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_only_requested_ops() {
        let none = build(OpSig::none());
        assert!(!none.contains("exp2(P.exposure)") && !none.contains("tone_value(lab.x)") && !none.contains("lut_tetra(enc)"));
        assert!(!none.contains("mulm(P.wb0") && !none.contains("zone_ev(dot"));
        let all = build(OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true });
        let pos = |needle: &str| all.find(needle).unwrap_or_else(|| panic!("thiếu {needle}"));
        let (w, e, z, c, g, l) = (pos("mulm(P.wb0"), pos("exp2(P.exposure)"), pos("exp2(zone_ev(dot"), pos("tone_value(lab.x)"), pos("rgb = gamut_map(rgb)"), pos("lut_tetra(enc)"));
        // thứ tự: cân bằng trắng, phơi sáng, vùng tông, contrast và đường cong, gamut mapping, LUT (recipe-theme.md mục 2)
        assert!(w < e && e < z && z < c && c < g && g < l);
        // gamut mapping luôn có mặt, kể cả khi không có phép nào khác
        assert!(none.contains("rgb = gamut_map(rgb)") && none.contains("fn g_intersection"));
    }

    #[test]
    fn tone_value_has_only_requested_stages_in_order() {
        let both = build(OpSig { contrast: true, curve: true, ..OpSig::none() });
        let (a, b) = (both.find("tone_f(v, P.tone.y, P.tone.x)").unwrap(), both.find("curve_lookup(v)").unwrap());
        assert!(a < b, "contrast phải trước đường cong");
        let only_curve = build(OpSig { curve: true, ..OpSig::none() });
        assert!(!only_curve.contains("tone_f(v, P.tone.y"));
        let only_contrast = build(OpSig { contrast: true, ..OpSig::none() });
        assert!(!only_contrast.contains("curve_lookup(v)"));
    }

    #[test]
    fn tone_is_applied_only_to_oklab_lightness() {
        let a = build(OpSig { contrast: true, ..OpSig::none() });
        assert!(a.contains("tone_value(lab.x)") && !a.contains("tone_value(srgb_encode"));
    }

    #[test]
    fn matrices_and_parameters_are_printed_as_f32_literals() {
        let s = build(OpSig::none());
        assert!(s.contains("const M_2020_SRGB_R0: vec3<f32> = vec3<f32>("));
        assert!(s.contains("const SH_LO: f32 = -5.0;") && s.contains("const MID_GRAY: f32 = 0.18;"));
        assert!(!s.contains("NaN") && !s.contains("inf"));
    }
}
````

**`crates/edp-engine/src/testutil.rs`**

````rust
//! Công cụ dùng chung cho test và golden: ảnh thử tổng hợp, bộ Recipe thử, và đo sai khác.
//! Chỉ ảnh tổng hợp, không dùng ảnh người (spec GĐ1a mục 5).
use crate::reference::color::delta_e2000_srgb;
use crate::reference::lut::Lut3D;
use edp_core::{ImageBuf, Recipe};

/// Bộ sinh số giả ngẫu nhiên cố định hạt giống (LCG 64-bit), tái lập tuyệt đối.
pub struct Lcg(pub u64);
impl Lcg {
    pub fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

/// Dải xám linear: w x h, cột chạy 0..1 (mũ 2.2 để phủ cả vùng tối).
pub fn gray_ramp(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let t = x as f32 / (w - 1).max(1) as f32;
            let v = t.powf(2.2);
            img.set_pixel(x, y, [v, v, v]);
        }
    }
    img
}

/// Bảng 24 màu số (6x4 ô) trong linear Rec.2020, mỗi ô `cell` pixel vuông.
/// Giá trị ô: dải xám 6 mức, rồi 18 màu lấy từ lưới (r,g,b) cố định, gồm vài màu bão hòa.
pub fn chart24(cell: u32) -> ImageBuf {
    let mut patches: Vec<[f32; 3]> = Vec::new();
    for i in 0..6 {
        let v = (i as f32 / 5.0).powf(2.2);
        patches.push([v, v, v]);
    }
    let levels = [0.02f32, 0.18, 0.5, 0.9];
    let mut seed = Lcg(2026);
    for _ in 0..18 {
        let pick = |s: &mut Lcg| levels[(s.next_f32() * 4.0) as usize % 4];
        patches.push([pick(&mut seed), pick(&mut seed), pick(&mut seed)]);
    }
    let (w, h) = (6 * cell, 4 * cell);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let idx = (y / cell * 6 + x / cell) as usize;
            img.set_pixel(x, y, patches[idx]);
        }
    }
    img
}

/// Lưới 216 màu (6 x 6 x 6 giá trị mỗi kênh, gồm màu bão hòa và HDR) trong linear Rec.2020, nhiều màu nằm ngoài gam sRGB;
/// 18 cột x 12 hàng ô, mỗi ô `cell` pixel vuông. Dùng để thử gamut mapping.
pub fn sat_grid(cell: u32) -> ImageBuf {
    let levels = [0.0f32, 0.05, 0.3, 0.7, 1.2, 3.0];
    let (w, h) = (18 * cell, 12 * cell);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let idx = ((y / cell) * 18 + x / cell) as usize;
            img.set_pixel(x, y, [levels[idx / 36], levels[(idx / 6) % 6], levels[idx % 6]]);
        }
    }
    img
}

/// Gradient hai chiều trong gam (r theo x, g theo y, b chéo), linear Rec.2020 trong [0, 1].
pub fn gradient(w: u32, h: u32) -> ImageBuf {
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / (w - 1).max(1) as f32;
            let v = y as f32 / (h - 1).max(1) as f32;
            img.set_pixel(x, y, [u * u, v * v, ((u + v) / 2.0) * ((u + v) / 2.0)]);
        }
    }
    img
}

/// Nhiễu đều trong [lo, hi] mỗi kênh, hạt giống cố định; có thể ra ngoài [0, 1] để thử HDR (hi > 1).
pub fn noise(w: u32, h: u32, lo: f32, hi: f32, seed: u64) -> ImageBuf {
    let mut g = Lcg(seed);
    let data = (0..w as usize * h as usize * 3).map(|_| lo + (hi - lo) * g.next_f32()).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// LUT thử: "warm" của S-3 (R x 1.06 kẹp 1, B x 0.94) kích thước `size`.
pub fn warm_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        p[0] = (p[0] * 1.06).min(1.0);
        p[2] *= 0.94;
    }
    l
}

/// LUT phi tuyến thử: đảo kênh và bóp mềm để tetrahedral khác trilinear rõ.
pub fn twist_lut(size: usize) -> Lut3D {
    let mut l = Lut3D::identity(size);
    for p in l.data.chunks_mut(3) {
        let (r, g, b) = (p[0], p[1], p[2]);
        p[0] = (0.6 * g + 0.4 * b * b).min(1.0);
        p[1] = (r * r * 0.7 + 0.3 * b).min(1.0);
        p[2] = (0.5 * r + 0.5 * g * g).min(1.0);
    }
    l
}

/// Các Recipe thử (tên, JSON). Gồm biên theo spec mục 8: exposure ±5, đường cong 2 và 32 điểm, LUT intensity 0/50/100.
pub fn recipes() -> Vec<(String, Recipe)> {
    let mut v: Vec<(String, String)> = vec![
        ("neutral".into(), "{}".into()),
        ("exp_plus1".into(), r#"{"base":{"exposure":1}}"#.into()),
        ("exp_minus2_5".into(), r#"{"base":{"exposure":-2.5}}"#.into()),
        ("exp_plus5".into(), r#"{"base":{"exposure":5}}"#.into()),
        ("exp_minus5".into(), r#"{"base":{"exposure":-5}}"#.into()),
        ("curve_2pts".into(), r#"{"tone":{"curve":{"points":[[0,0.05],[1,0.95]]}}}"#.into()),
        ("curve_s".into(), r#"{"tone":{"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}}}"#.into()),
    ];
    let pts: Vec<String> = (0..32)
        .map(|i| {
            let x = i as f64 / 31.0;
            let y = x + 0.08 * (6.0 * x).sin() * (1.0 - x) * x * 4.0;
            format!("[{x},{}]", y.clamp(0.0, 1.0))
        })
        .collect();
    v.push(("curve_32pts".into(), format!(r#"{{"tone":{{"curve":{{"points":[{}]}}}}}}"#, pts.join(","))));
    for k in [0, 50, 100] {
        v.push((format!("lut_warm_{k}"), format!(r#"{{"lut":{{"id":"warm","intensity":{k}}}}}"#)));
    }
    v.push((
        "all_ops".into(),
        r#"{"base":{"exposure":0.7},"tone":{"curve":{"points":[[0,0],[0.3,0.2],[0.7,0.85],[1,1]]}},"lut":{"id":"twist","intensity":75}}"#.into(),
    ));
    v.into_iter()
        .map(|(n, j)| {
            let r = Recipe::from_json(&j).unwrap_or_else(|e| panic!("recipe {n}: {e}"));
            (n, r)
        })
        .collect()
}

/// Một ca thử đầy đủ: tên (dùng làm tên tệp golden) và Recipe.
#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    pub recipe: Recipe,
}

/// Mọi ca thử: Recipe của GĐ1a, ca của GĐ1b1 và ca màu của GĐ1b2. (Từ GĐ1b2 không còn hậu tố `_A`/`_B`: phương án B đã xóa; ca `curve_s_A`
/// trùng hệt ca `curve_s` của GĐ1a nên bị bỏ.)
pub fn cases() -> Vec<Case> {
    let mut out: Vec<Case> = recipes().into_iter().map(|(name, recipe)| Case { name, recipe }).collect();
    let curve_s = r#""curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}"#;
    let list: Vec<(&str, String)> = vec![
        ("wb_manual_ref", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":0}}}"#.into()),
        ("wb_k2000", r#"{"base":{"wb":{"mode":"manual","kelvin":2000,"tint":0}}}"#.into()),
        ("wb_k3000", r#"{"base":{"wb":{"mode":"manual","kelvin":3000,"tint":0}}}"#.into()),
        ("wb_k12000", r#"{"base":{"wb":{"mode":"manual","kelvin":12000,"tint":0}}}"#.into()),
        ("wb_k25000", r#"{"base":{"wb":{"mode":"manual","kelvin":25000,"tint":0}}}"#.into()),
        ("wb_k50000", r#"{"base":{"wb":{"mode":"manual","kelvin":50000,"tint":0}}}"#.into()),
        ("wb_tint_p150", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":150}}}"#.into()),
        ("wb_tint_m150", r#"{"base":{"wb":{"mode":"manual","kelvin":6500,"tint":-150}}}"#.into()),
        ("wb_k4500_tint_p75", r#"{"base":{"wb":{"mode":"manual","kelvin":4500,"tint":75}}}"#.into()),
        ("wb_as_shot_ignored", r#"{"base":{"wb":{"mode":"as_shot","kelvin":3000,"tint":100}}}"#.into()),
        ("zone_shadows_p100", r#"{"tone":{"shadows":100}}"#.into()),
        ("zone_shadows_m100", r#"{"tone":{"shadows":-100}}"#.into()),
        ("zone_highlights_p100", r#"{"tone":{"highlights":100}}"#.into()),
        ("zone_highlights_m100", r#"{"tone":{"highlights":-100}}"#.into()),
        ("zone_whites_p100", r#"{"tone":{"whites":100}}"#.into()),
        ("zone_whites_m100", r#"{"tone":{"whites":-100}}"#.into()),
        ("zone_blacks_p100", r#"{"tone":{"blacks":100}}"#.into()),
        ("zone_blacks_m100", r#"{"tone":{"blacks":-100}}"#.into()),
        ("zones_all_p100", r#"{"tone":{"shadows":100,"highlights":100,"whites":100,"blacks":100}}"#.into()),
        ("zones_all_m100", r#"{"tone":{"shadows":-100,"highlights":-100,"whites":-100,"blacks":-100}}"#.into()),
        ("zones_mixed", r#"{"base":{"exposure":0.5},"tone":{"shadows":60,"highlights":-70,"whites":30,"blacks":-40}}"#.into()),
        ("contrast_p100", r#"{"tone":{"contrast":100}}"#.into()),
        ("contrast_m100", r#"{"tone":{"contrast":-100}}"#.into()),
        ("contrast_p50", r#"{"tone":{"contrast":50}}"#.into()),
        ("contrast_curve", format!(r#"{{"tone":{{"contrast":40,{curve_s}}}}}"#)),
        // GĐ1b2: phép màu
        ("sat_p100", r#"{"color":{"saturation":100}}"#.into()),
        ("sat_m100", r#"{"color":{"saturation":-100}}"#.into()),
        ("sat_p50", r#"{"color":{"saturation":50}}"#.into()),
        ("vib_p100", r#"{"color":{"vibrance":100}}"#.into()),
        ("vib_m100", r#"{"color":{"vibrance":-100}}"#.into()),
        ("vib_p50", r#"{"color":{"vibrance":50}}"#.into()),
        ("hsl_red_hue_p100", r#"{"color":{"hsl":{"red":{"hue":100}}}}"#.into()),
        ("hsl_orange_sat_m100", r#"{"color":{"hsl":{"orange":{"sat":-100}}}}"#.into()),
        ("hsl_green_lum_p100", r#"{"color":{"hsl":{"green":{"lum":100}}}}"#.into()),
        ("hsl_blue_sat_p100_hue_m50", r#"{"color":{"hsl":{"blue":{"sat":100,"hue":-50}}}}"#.into()),
        (
            "hsl_all_mixed",
            r#"{"color":{"hsl":{"red":{"hue":30,"sat":20},"orange":{"sat":-30,"lum":10},"yellow":{"hue":-40},"green":{"sat":50,"lum":-20},"aqua":{"lum":30},"blue":{"hue":60,"sat":-40},"purple":{"sat":80},"magenta":{"hue":-70,"lum":15}}}}"#.into(),
        ),
        ("grade_shadows_teal", r#"{"color":{"grade":{"shadows":{"hue":200,"sat":60,"lum":-20}}}}"#.into()),
        ("grade_highlights_orange", r#"{"color":{"grade":{"highlights":{"hue":40,"sat":50,"lum":15}}}}"#.into()),
        ("grade_midtones_lum", r#"{"color":{"grade":{"midtones":{"hue":120,"sat":30,"lum":60}}}}"#.into()),
        (
            "grade_balance_blend",
            r#"{"color":{"grade":{"shadows":{"hue":250,"sat":80},"highlights":{"hue":30,"sat":80},"blending":20,"balance":60}}}"#.into(),
        ),
        (
            "color_all",
            r#"{"base":{"exposure":0.3},"tone":{"contrast":25,"shadows":20},"color":{"saturation":15,"vibrance":30,"hsl":{"orange":{"sat":-20},"blue":{"hue":20}},"grade":{"shadows":{"hue":220,"sat":30},"highlights":{"hue":50,"sat":25},"blending":60}},"lut":{"id":"warm","intensity":40}}"#.into(),
        ),
        (
            "all_b1",
            format!(
                r#"{{"base":{{"exposure":0.5,"wb":{{"mode":"manual","kelvin":4500,"tint":20}}}},"tone":{{"contrast":30,"shadows":40,"highlights":-30,{curve_s}}},"lut":{{"id":"twist","intensity":60}}}}"#
            ),
        ),
    ];
    for (name, json) in list {
        let recipe = Recipe::from_json(&json).unwrap_or_else(|e| panic!("ca {name}: {e}"));
        out.push(Case { name: name.to_string(), recipe });
    }
    out
}

/// LUT ứng với `lut.id` của các Recipe thử.
pub fn lut_for(recipe: &Recipe) -> Option<Lut3D> {
    recipe.lut.as_ref().map(|l| match l.id.as_str() {
        "warm" => warm_lut(33),
        "twist" => twist_lut(17),
        other => panic!("lut.id thử không biết: {other}"),
    })
}

/// Lưu ảnh sRGB mã hóa dạng 16-bit (làm tròn v*65535) để làm golden: "EDPG", rộng u32, cao u32, rồi u16 little-endian.
pub fn golden_bytes(img: &ImageBuf) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + img.data.len() * 2);
    out.extend_from_slice(b"EDPG");
    out.extend_from_slice(&img.width.to_le_bytes());
    out.extend_from_slice(&img.height.to_le_bytes());
    for v in &img.data {
        out.extend_from_slice(&((v.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes());
    }
    out
}

pub fn parse_golden(bytes: &[u8]) -> Result<ImageBuf, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"EDPG" {
        return Err("không phải tệp golden EDPG".into());
    }
    let w = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let h = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    let n = w as usize * h as usize * 3;
    if bytes.len() != 12 + n * 2 {
        return Err(format!("độ dài {} khác kỳ vọng {}", bytes.len(), 12 + n * 2));
    }
    let data = bytes[12..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as f32 / 65535.0).collect();
    ImageBuf::new(w, h, data)
}

/// Các ảnh thử dùng cho golden: (tên, ảnh). Kích thước nhỏ để golden gọn.
pub fn golden_images() -> Vec<(&'static str, ImageBuf)> {
    vec![
        ("gray_ramp", gray_ramp(128, 4)),
        ("chart24", chart24(6)),
        ("gradient", gradient(61, 47)),
        ("noise_unit", noise(53, 41, 0.0, 1.0, 11)),
        ("noise_hdr", noise(37, 29, -0.05, 3.0, 12)),
        ("sat_grid", sat_grid(2)),
    ]
}

/// Số đo sai khác giữa hai ảnh sRGB mã hóa cùng kích thước.
#[derive(Clone, Debug, Default)]
pub struct Diff {
    pub max_de2000: f64,
    pub mean_de2000: f64,
    pub max_level8: u32,
    pub pixels: usize,
}

pub fn diff(a: &ImageBuf, b: &ImageBuf) -> Diff {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let n = a.width as usize * a.height as usize;
    let mut d = Diff { pixels: n, ..Default::default() };
    let mut sum = 0.0;
    for i in 0..n {
        let pa = [a.data[i * 3] as f64, a.data[i * 3 + 1] as f64, a.data[i * 3 + 2] as f64];
        let pb = [b.data[i * 3] as f64, b.data[i * 3 + 1] as f64, b.data[i * 3 + 2] as f64];
        let de = delta_e2000_srgb(pa, pb);
        sum += de;
        d.max_de2000 = d.max_de2000.max(de);
        for c in 0..3 {
            let (qa, qb) = ((pa[c] * 255.0).round() as i32, (pb[c] * 255.0).round() as i32);
            d.max_level8 = d.max_level8.max((qa - qb).unsigned_abs());
        }
    }
    d.mean_de2000 = sum / n as f64;
    d
}

/// Dung sai giữa các backend và so với tham chiếu CPU (color-pipeline.md mục 8): ΔE2000 tối đa < 1, lệch 8-bit tối đa 1.
pub fn within_tolerance(d: &Diff) -> bool {
    d.max_de2000 < 1.0 && d.max_level8 <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcg_is_deterministic_and_in_range() {
        let mut a = Lcg(5);
        let mut b = Lcg(5);
        for _ in 0..1000 {
            let (x, y) = (a.next_f32(), b.next_f32());
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn cases_have_unique_names() {
        let cs = cases();
        let mut names: Vec<&str> = cs.iter().map(|c| c.name.as_str()).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "tên ca trùng");
        assert!(cs.iter().any(|c| c.name == "wb_k50000") && cs.iter().any(|c| c.name == "all_b1") && cs.iter().any(|c| c.name == "contrast_p100"));
        assert!(cs.iter().any(|c| c.name == "hsl_all_mixed") && cs.iter().any(|c| c.name == "color_all") && cs.iter().any(|c| c.name == "grade_balance_blend"));
        // mọi ca của GĐ1a vẫn có mặt với tên cũ
        for (name, _) in recipes() {
            assert!(cs.iter().any(|c| c.name == name), "{name}");
        }
        for c in &cs {
            if c.recipe.lut.is_some() {
                assert!(lut_for(&c.recipe).is_some());
            }
        }
    }

    #[test]
    fn sat_grid_has_216_distinct_cells_and_many_out_of_srgb_pixels() {
        let g = sat_grid(2);
        assert_eq!((g.width, g.height), (36, 24));
        assert_eq!(g.pixel(0, 0), g.pixel(1, 1));
        let mut cells = std::collections::BTreeSet::new();
        let mut outside = 0;
        for cy in 0..12 {
            for cx in 0..18 {
                let p = g.pixel(cx * 2, cy * 2);
                cells.insert(p.map(|v| v.to_bits()));
                let s = crate::reference::color::mat_vec(&crate::reference::color::rec2020_to_srgb(), &p.map(|v| v as f64));
                if s.iter().any(|v| *v < 0.0 || *v > 1.0) {
                    outside += 1;
                }
            }
        }
        assert_eq!(cells.len(), 216);
        assert!(outside > 100, "{outside}");
    }

    #[test]
    fn chart_and_recipes_build() {
        let c = chart24(4);
        assert_eq!((c.width, c.height), (24, 16));
        assert_eq!(c.pixel(0, 0), c.pixel(3, 3)); // cùng một ô
        let rs = recipes();
        assert!(rs.len() >= 12);
        assert!(rs.iter().any(|(n, _)| n == "curve_32pts"));
        for (_, r) in &rs {
            if r.lut.is_some() {
                assert!(lut_for(r).is_some());
            }
        }
    }

    #[test]
    fn diff_of_identical_images_is_zero() {
        let img = noise(8, 8, 0.0, 1.0, 3);
        let d = diff(&img, &img);
        assert_eq!(d.max_de2000, 0.0);
        assert_eq!(d.max_level8, 0);
        assert!(within_tolerance(&d));
    }

    #[test]
    fn golden_roundtrip_within_16bit_quantization() {
        let img = noise(9, 7, 0.0, 1.0, 5);
        let back = parse_golden(&golden_bytes(&img)).unwrap();
        assert_eq!((back.width, back.height), (9, 7));
        for (a, b) in img.data.iter().zip(back.data.iter()) {
            assert!((a - b).abs() <= 0.5 / 65535.0 + 1e-7);
        }
        assert!(parse_golden(b"XXXX").is_err());
        let mut bad = golden_bytes(&img);
        bad.pop();
        assert!(parse_golden(&bad).is_err());
    }

    #[test]
    fn diff_detects_difference() {
        let a = noise(8, 8, 0.2, 0.8, 3);
        let mut b = a.clone();
        b.data[0] += 0.1;
        let d = diff(&a, &b);
        assert!(d.max_level8 >= 25 && !within_tolerance(&d));
    }
}
````

**`crates/edp-engine/tests/b2_parity.rs`**

````rust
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
````

- [ ] **Bước 3: Build, test thư viện và test GPU.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo build --workspace --all-targets -j 2 2>&1 | grep -E "^(warning|error)" -A8 | head -30; cargo test --release -j 2 -p edp-engine --lib -- --test-threads=1 2>&1 | grep -E "test result|FAILED|panicked"; cargo test --release -j 2 -p edp-engine --test b2_parity --test b1_parity -- --nocapture --test-threads=1 2>&1 | grep -E "test result|FAILED|panicked|backend"
```

Kỳ vọng: không cảnh báo; lib `80 passed`; `b2_parity` `5 passed`; `b1_parity` `4 passed` với mỗi backend `54 ca`, ΔE2000 tối đa nhỏ hơn 1 và lệch 8-bit tối đa 1 (khi kiểm chứng: `0.105429` trên cả ba backend, ca `vib_m100 / gradient`).

- [ ] **Bước 4: Sinh lại golden, so với bản cũ và đo.**

```bash
rm -f /e/Project/EDP/crates/edp-engine/tests/golden/*.edpg /e/Project/EDP/crates/edp-engine/tests/golden/manifest.json
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo run --release -j 2 -q -p edp-engine --example make_golden 2>&1 | tail -1 && cargo run --release -j 2 -q -p edp-engine --example golden_delta -- /e/tools/tmp/golden_t4 crates/edp-engine/tests/golden 2>&1 | tail -8
```

Kỳ vọng: `đã ghi 324 golden ...`; bảng `golden_delta` (khi kiểm chứng; "chỉ mới" là 16 ca màu mỗi ảnh):

| ảnh | giống | đổi | chỉ mới | ΔE2000 max | 8-bit max |
|---|---|---|---|---|---|
| chart24 | 38 | 0 | 16 | 0.0000 | 0 |
| gradient | 31 | 7 | 16 | 0.0337 | 0 |
| gray_ramp | 38 | 0 | 16 | 0.0000 | 0 |
| noise_hdr | 32 | 6 | 16 | 0.0625 | 0 |
| noise_unit | 31 | 7 | 16 | 0.0839 | 0 |
| sat_grid | 36 | 2 | 16 | 0.0624 | 0 |

(22 tệp golden cũ lệch tối đa một đơn vị f16, xem mục khai báo 8; ca cũ không đổi ngữ nghĩa.) Nếu có tệp cũ lệch ΔE2000 lớn hơn 0.2 hoặc lệch 8-bit khác 0: **BLOCKED**.

- [ ] **Bước 5: Toàn bộ test và wasm.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test --workspace --release -j 2 -- --test-threads=1 --nocapture 2>&1 | grep -E "Running|test result|FAILED|panicked|so sánh golden|backend .*: [0-9]+ ca|lệch giữa"
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo build -j 2 -p edp-wasm --target wasm32-unknown-unknown --release 2>&1 | tail -1
```

Kỳ vọng (khi kiểm chứng): core 15; lib 80; `b1_parity` 4; `b2_parity` 5; `golden` 2 (`972 so sánh golden, ΔE2000 tối đa 0.147242, lệch 8-bit tối đa 1`; `lệch giữa backend và NVIDIA Vulkan: 0.147267`); `gpu_parity` 3; wasm `Finished release`.

- [ ] **Bước 6: Báo cáo Task 5** (trạng thái; đầu ra từng bước; bảng `golden_delta`).


### Task 6: Chạy trên Chrome và Edge (không đổi mã)

**Spec:** mục 4 (trình duyệt), tiêu chí 4. **Phụ thuộc:** Task 5. **Files:** không tạo hay sửa tệp mã.

- [ ] **Bước 1: Build wasm, lắp thư mục web và xuất đầu vào.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo build -j 2 -p edp-wasm --target wasm32-unknown-unknown --release 2>&1 | tail -1 && rm -rf /e/Project/EDP/target/web-test && mkdir -p /e/Project/EDP/target/web-test && cp tools/browser-test/index.html target/web-test/ && wasm-bindgen --target web --out-dir target/web-test/pkg --out-name edp_wasm target/wasm32-unknown-unknown/release/edp_wasm.wasm && cargo run --release -j 2 -q -p edp-engine --example export_web_inputs -- target/web-test/inputs 2>&1 | tail -1
```

Kỳ vọng: `Finished release`; `đã ghi 324 ca thử vào target/web-test/inputs`. (Lệnh `rm -rf` ở đây dùng đường dẫn tuyệt đối viết thẳng, chỉ xóa thư mục `target/web-test` sinh ra bởi chính task này.)

- [ ] **Bước 2: Chạy hai trình duyệt.**

```bash
cd /e/Project/EDP && spikes/.venv/Scripts/python.exe tools/browser-test/run_browsers.py target/web-test
```

Kỳ vọng: hai dòng JSON (chrome 156, msedge 157), `"error": null`, `adapter_webgpu_info` có `"vendor":"nvidia","architecture":"ampere"`.

- [ ] **Bước 3: So với golden và với tham chiếu CPU f64.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && for b in chrome msedge; do echo "== $b"; cargo run --release -j 2 -q -p edp-engine --example compare_browser -- target/web-test/out/$b; echo "exit: $?"; done
```

Kỳ vọng: mỗi trình duyệt `324 ca so sánh, 0 lỗi; so với golden: ΔE2000 tối đa nhỏ hơn 1, lệch 8-bit tối đa 1; so với tham chiếu CPU f64: ΔE2000 tối đa nhỏ hơn 1, lệch 8-bit tối đa 1` và `exit: 0` (khi kiểm chứng: 0.123537 so với golden và 0.105429 so với CPU, 1 bậc, cho cả hai).

- [ ] **Bước 4: Báo cáo Task 6** (trạng thái; đầu ra Bước 1 đến 3; nội dung `target/web-test/out/chrome.json` và `msedge.json`).


### Task 7: Gói ảnh duyệt bằng mắt (b2)

**Spec:** mục 3.10. **Phụ thuộc:** Task 6. **Files:**
- Sửa (thay toàn bộ nội dung): `crates/edp-engine/examples/review_pack.rs`, `crates/edp-engine/src/reference/mod.rs`

**Interfaces:**
- Produces: `reference::render_pixel_old_clip`, `reference::render_old_clip` (chỉ để so sánh cắt từng kênh cũ trong gói ảnh); `review_pack <thư mục đích> [--raw <tệp.f32>]...` ghi PNG cho 15 nhóm thanh trên mỗi ảnh nguồn (saturation, vibrance, 8 dải HSL, 3 bánh grading, grading balance, gamut) và `README.md`.

- [ ] **Bước 1: Thay các tệp sau bằng đúng nội dung dưới đây.**

**`crates/edp-engine/examples/review_pack.rs`**

````rust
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
    md.push_str(&format!("- HSL: tâm 8 dải (độ OkLCh) {:?}; hue ±100 dịch ±{} độ; lum ±100 cộng ±{} vào L\n", params::HSL_CENTERS, params::HSL_HUE_RANGE, params::HSL_LUM_RANGE));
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
````

**`crates/edp-engine/src/reference/mod.rs`**

````rust
//! Bản tham chiếu CPU f64 của chuỗi phép GĐ1a, GĐ1b1 và GĐ1b2. Viết độc lập với shader để có kiểm tra tuyệt đối.
//! Thứ tự theo docs/specs/recipe-theme.md mục 2: cân bằng trắng -> phơi sáng -> vùng tông -> contrast và đường cong
//! -> saturation, vibrance, HSL, grading -> gamut mapping (đích sRGB) -> LUT 3D -> biến đổi đầu ra.
pub mod color;
pub mod coloradj;
pub mod curve;
pub mod gamut;
pub mod lut;
pub mod tone;
pub mod wb;

use crate::params::WB_REFERENCE_KELVIN;
use color::*;
use coloradj::{ColorOps, Grade, HslBand, Wheel};
use edp_core::recipe::WbMode;
use edp_core::{ImageBuf, Recipe};
use lut::Lut3D;
use tone::Zones;

/// Dữ liệu đã chuẩn bị từ Recipe: ma trận cân bằng trắng, bảng đường cong, LUT. Dùng chung cho CPU và GPU.
/// Mỗi phép chỉ có mặt (Some) khi nó thật sự đổi ảnh, để Recipe mặc định cho kết quả giống hệt GĐ1a.
pub struct Prepared<'a> {
    pub wb: Option<Mat3>,
    pub exposure_ev: f64,
    pub zones: Option<Zones>,
    pub contrast_g: Option<f64>,
    pub curve_table: Option<Vec<f64>>,
    pub color: Option<ColorOps>,
    pub lut: Option<(&'a Lut3D, f64)>, // (LUT, intensity 0..1)
}

pub fn prepare<'a>(recipe: &Recipe, lut: Option<&'a Lut3D>) -> Result<Prepared<'a>, String> {
    recipe.validate()?;
    let curve_table = recipe.tone.curve.as_ref().map(|c| curve::build_table(&c.points));
    let lut = match (&recipe.lut, lut) {
        (Some(l), Some(t)) => Some((t, l.intensity / 100.0)),
        (Some(_), None) => return Err("Recipe có lut nhưng không có dữ liệu LUT".into()),
        (None, _) => None,
    };
    let w = &recipe.base.wb;
    let wb = if w.mode == WbMode::Manual && (w.kelvin != WB_REFERENCE_KELVIN || w.tint != 0.0) {
        Some(wb::wb_matrix(w.kelvin, w.tint))
    } else {
        None
    };
    let t = &recipe.tone;
    let zones = Zones { shadows: t.shadows / 100.0, highlights: t.highlights / 100.0, whites: t.whites / 100.0, blacks: t.blacks / 100.0 };
    let zones = if zones.is_zero() { None } else { Some(zones) };
    let contrast_g = if t.contrast != 0.0 { Some(tone::contrast_gain(t.contrast)) } else { None };
    Ok(Prepared { wb, exposure_ev: recipe.base.exposure, zones, contrast_g, curve_table, color: color_ops(recipe), lut })
}

/// Các phép màu của Recipe (slider chia 100); `None` khi không có phép nào tác động.
pub fn color_ops(recipe: &Recipe) -> Option<ColorOps> {
    let c = &recipe.color;
    let bands: Vec<HslBand> = c.hsl.bands().iter().map(|(_, b)| HslBand { hue: b.hue / 100.0, sat: b.sat / 100.0, lum: b.lum / 100.0 }).collect();
    let hsl: [HslBand; 8] = bands.try_into().expect("8 dải");
    let hsl = if hsl.iter().all(|b| *b == HslBand::default()) { None } else { Some(hsl) };
    let wheel = |w: &edp_core::recipe::GradeWheel| Wheel { hue_deg: w.hue, sat: w.sat / 100.0, lum: w.lum / 100.0 };
    let g = &c.grade;
    let grade = Grade { shadows: wheel(&g.shadows), midtones: wheel(&g.midtones), highlights: wheel(&g.highlights), blending: g.blending / 100.0, balance: g.balance / 100.0 };
    let ops = ColorOps { saturation: c.saturation / 100.0, vibrance: c.vibrance / 100.0, hsl, grade: if grade.is_zero() { None } else { Some(grade) } };
    if ops.is_identity() {
        None
    } else {
        Some(ops)
    }
}

/// Render một pixel: đầu vào linear Rec.2020, đầu ra sRGB mã hóa đã cắt về [0,1].
pub fn render_pixel(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    render_pixel_impl(p, rgb_in, true)
}

/// Như `render_pixel` nhưng thay gamut mapping bằng cắt từng kênh (cách của GĐ1a và GĐ1b1), chỉ để so sánh trong gói ảnh duyệt.
pub fn render_pixel_old_clip(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    render_pixel_impl(p, rgb_in, false)
}

fn render_pixel_impl(p: &Prepared, rgb_in: [f32; 3], gamut_map: bool) -> [f64; 3] {
    let mut rgb: Vec3 = [rgb_in[0] as f64, rgb_in[1] as f64, rgb_in[2] as f64];
    // 1. cân bằng trắng
    if let Some(m) = &p.wb {
        rgb = mat_vec(m, &rgb);
    }
    // 2. phơi sáng
    if p.exposure_ev != 0.0 {
        let k = 2f64.powf(p.exposure_ev);
        rgb = [rgb[0] * k, rgb[1] * k, rgb[2] * k];
    }
    // 3. vùng tông
    if let Some(z) = &p.zones {
        rgb = tone::apply_zones(rgb, z);
    }
    // 4. contrast rồi đường cong (chỉ kênh L của Oklab)
    rgb = tone::apply_tone(rgb, p.contrast_g, p.curve_table.as_deref());
    // 5. phép màu trong OkLCh: saturation, vibrance, HSL, grading
    if let Some(c) = &p.color {
        rgb = coloradj::apply_color(rgb, c);
    }
    // 6b. gamut mapping về trong gam sRGB, giữ hue (Ottosson adaptive L0); luôn bật; pixel trong gam không đổi
    if gamut_map {
        rgb = gamut::map_rec2020_to_srgb_gamut(rgb);
    }
    // 7. LUT 3D trong không gian sRGB mã hóa; cắt từng kênh về [0,1] trước khi tra chỉ còn là bảo vệ sai số làm tròn
    if let Some((lut, k)) = &p.lut {
        let s = mat_vec(&rec2020_to_srgb(), &rgb);
        let enc = [srgb_encode(s[0].clamp(0.0, 1.0)), srgb_encode(s[1].clamp(0.0, 1.0)), srgb_encode(s[2].clamp(0.0, 1.0))];
        let l = lut.sample_tetra(enc);
        let mixed = [enc[0] * (1.0 - k) + l[0] * k, enc[1] * (1.0 - k) + l[1] * k, enc[2] * (1.0 - k) + l[2] * k];
        let lin = [srgb_decode(mixed[0]), srgb_decode(mixed[1]), srgb_decode(mixed[2])];
        rgb = mat_vec(&srgb_to_rec2020(), &lin);
    }
    // 9. biến đổi đầu ra: sang sRGB, mã hóa, cắt
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    [srgb_encode(s[0]).clamp(0.0, 1.0), srgb_encode(s[1]).clamp(0.0, 1.0), srgb_encode(s[2]).clamp(0.0, 1.0)]
}

/// Render cả vùng (x, y, w, h) của ảnh; đầu ra là ImageBuf kích thước (w, h) với sRGB mã hóa.
pub fn render_region(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
    if x + w > image.width || y + h > image.height {
        return Err(format!("vùng ({x},{y},{w},{h}) vượt ảnh {}x{}", image.width, image.height));
    }
    let prep = prepare(recipe, lut)?;
    let mut out = ImageBuf::zeros(w, h);
    for j in 0..h {
        for i in 0..w {
            let o = render_pixel(&prep, image.pixel(x + i, y + j));
            out.set_pixel(i, j, [o[0] as f32, o[1] as f32, o[2] as f32]);
        }
    }
    Ok(out)
}

/// Như `render` nhưng dùng `render_pixel_old_clip` (chỉ để so sánh trong gói ảnh duyệt).
pub fn render_old_clip(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
    let prep = prepare(recipe, lut)?;
    let mut out = ImageBuf::zeros(image.width, image.height);
    for j in 0..image.height {
        for i in 0..image.width {
            let o = render_pixel_old_clip(&prep, image.pixel(i, j));
            out.set_pixel(i, j, [o[0] as f32, o[1] as f32, o[2] as f32]);
        }
    }
    Ok(out)
}

pub fn render(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
    render_region(recipe, lut, image, 0, 0, image.width, image.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(json: &str) -> Recipe {
        Recipe::from_json(json).unwrap()
    }

    #[test]
    fn neutral_recipe_is_srgb_encode_of_converted_input() {
        let img = ImageBuf::new(1, 1, vec![0.18, 0.18, 0.18]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        // xám trung tính Rec.2020 -> xám sRGB: mỗi kênh = encode(0.18)
        let e = srgb_encode(0.18) as f32;
        for c in 0..3 {
            assert!((o.data[c] - e).abs() < 1e-6, "{:?}", o.data);
        }
    }

    #[test]
    fn exposure_plus_one_stop_doubles_linear_value() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        let o = render(&r(r#"{"base":{"exposure":1}}"#), None, &img).unwrap();
        assert!((o.data[0] as f64 - srgb_encode(0.2)).abs() < 1e-6);
    }

    #[test]
    fn diagonal_curve_does_not_change_result() {
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.9, 0.3]).unwrap();
        let a = render(&r("{}"), None, &img).unwrap();
        let b = render(&r(r#"{"tone":{"curve":{"points":[[0,0],[1,1]]}}}"#), None, &img).unwrap();
        for i in 0..a.data.len() {
            assert!((a.data[i] - b.data[i]).abs() < 1e-5, "i={i}");
        }
    }

    #[test]
    fn identity_lut_at_any_intensity_does_not_change_in_gamut_result() {
        let lut = Lut3D::identity(33);
        let img = ImageBuf::new(2, 1, vec![0.2, 0.4, 0.6, 0.05, 0.3, 0.3]).unwrap();
        let base = render(&r("{}"), None, &img).unwrap();
        for k in [0, 50, 100] {
            let j = format!(r#"{{"lut":{{"id":"id.cube","intensity":{k}}}}}"#);
            let o = render(&r(&j), Some(&lut), &img).unwrap();
            for i in 0..base.data.len() {
                assert!((base.data[i] - o.data[i]).abs() < 1e-5, "k={k} i={i}: {} vs {}", base.data[i], o.data[i]);
            }
        }
    }

    #[test]
    fn lut_intensity_zero_equals_no_lut_and_hundred_equals_full() {
        // LUT đảo kênh (r<->b) để thấy khác biệt rõ.
        let size = 5;
        let mut lut = Lut3D::identity(size);
        for b in 0..size {
            for g in 0..size {
                for rr in 0..size {
                    let s = (size - 1) as f64;
                    let i = ((b * size + g) * size + rr) * 3;
                    lut.data[i..i + 3].copy_from_slice(&[b as f64 / s, g as f64 / s, rr as f64 / s]);
                }
            }
        }
        let img = ImageBuf::new(1, 1, vec![0.3, 0.2, 0.1]).unwrap();
        let none = render(&r("{}"), None, &img).unwrap();
        let z = render(&r(r#"{"lut":{"id":"x","intensity":0}}"#), Some(&lut), &img).unwrap();
        let full = render(&r(r#"{"lut":{"id":"x","intensity":100}}"#), Some(&lut), &img).unwrap();
        let half = render(&r(r#"{"lut":{"id":"x","intensity":50}}"#), Some(&lut), &img).unwrap();
        for c in 0..3 {
            assert!((none.data[c] - z.data[c]).abs() < 1e-5);
        }
        assert!((full.data[0] - none.data[2]).abs() < 0.02 && (full.data[2] - none.data[0]).abs() < 0.02, "{:?} {:?}", full.data, none.data);
        assert!(half.data[0] > full.data[0].min(none.data[0]) - 1e-3 && half.data[0] < full.data[0].max(none.data[0]) + 1e-3);
    }

    #[test]
    fn output_is_clamped_to_unit_interval() {
        let img = ImageBuf::new(1, 1, vec![5.0, -0.3, 0.2]).unwrap();
        let o = render(&r("{}"), None, &img).unwrap();
        for c in 0..3 {
            assert!((0.0..=1.0).contains(&o.data[c]), "{:?}", o.data);
        }
    }

    #[test]
    fn region_render_equals_slice_of_full_render() {
        let mut data = Vec::new();
        for i in 0..(7 * 5) {
            let v = (i as f32) / 35.0;
            data.extend_from_slice(&[v, 1.0 - v, (v * 3.0).fract()]);
        }
        let img = ImageBuf::new(7, 5, data).unwrap();
        let rc = r(r#"{"base":{"exposure":0.5},"tone":{"curve":{"points":[[0,0],[0.5,0.6],[1,1]]}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 2, 1, 4, 3).unwrap();
        for j in 0..3 {
            for i in 0..4 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 2, j + 1));
            }
        }
        assert!(render_region(&rc, None, &img, 5, 0, 4, 1).is_err());
    }

    #[test]
    fn lut_required_when_recipe_has_lut() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        assert!(render(&r(r#"{"lut":{"id":"x"}}"#), None, &img).is_err());
    }
}
````

- [ ] **Bước 2: Build, test và tạo gói ảnh tổng hợp.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo build --workspace --all-targets -j 2 2>&1 | grep -E "^(warning|error)" -A8 | head -30; cargo test --release -j 2 -p edp-engine --lib -- --test-threads=1 2>&1 | grep -E "test result|FAILED|panicked"
```

Kỳ vọng: không cảnh báo; lib `80 passed`.

```bash
test -f target/review/b1/raw/selftest_sample.f32 || spikes/.venv/Scripts/python.exe tools/raw-bridge/raw_to_f32.py --selftest target/review/b1/raw
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo run --release -j 2 -q -p edp-engine --example review_pack -- target/review/b2 --raw target/review/b1/raw/selftest_sample.f32 2>&1 | tail -2 && ls target/review/b2 | wc -l
```

Kỳ vọng: `đã ghi 75 ảnh và README.md vào target/review/b2` và `76`. (5 nguồn: 4 ảnh tổng hợp và mẫu selftest; 15 nhóm thanh. **Plan này không chạy `raw_to_f32.py` trên tệp RAW thật**: gói RAW chỉ tạo khi chủ dự án chọn tệp.)

- [ ] **Bước 3: Xem hai ảnh tổng hợp** (ảnh do mã sinh ra, được phép xem): `target/review/b2/sat_grid__gamut.png` và `target/review/b2/chart24__hsl_green.png`. Mô tả ngắn điều thấy. Kỳ vọng: ở `sat_grid__gamut.png` hàng trên (cắt từng kênh cũ) và hàng dưới (gamut mapping mới) khác nhau rõ ở các ô bão hòa và sáng; ở `chart24__hsl_green.png` hàng hue dịch màu lục sang vàng hoặc lục lam, hàng sat làm màu lục mất bão hòa về xám, hàng lum làm lục tối hoặc sáng, các ô không lục (xanh dương, hồng) giữ nguyên.

- [ ] **Bước 4: Báo cáo Task 7** (trạng thái; đầu ra; mô tả hai ảnh).


### Task 8: Kết quả, tài liệu và bàn giao duyệt bằng mắt

**Spec:** mục 5 (tiêu chí 1 đến 5, 7). **Phụ thuộc:** Task 7. **Files:** tạo `docs/gd1/GD1b2-results.md`, `docs/gd1/GD1b2.json`, `docs/gd1/GD1b2-gamut-notes.md`; sửa `CLAUDE.md`, `docs/architecture/architecture.md` (dòng ghi chú, không đổi trạng thái ADR).

- [ ] **Bước 1: Chạy toàn bộ test và ghi số.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test --workspace -j 2 -- --test-threads=1 2>&1 | grep -E "Running|running [0-9]+ tests|test result|FAILED|panicked"
```

Kỳ vọng: `edp_core` 15; `edp_engine` lib 80; `b1_parity` 4; `b2_parity` 5; `golden` 2; `gpu_parity` 3; `edp_wasm` 0; không lỗi. Nếu gặp `os error 1455` thì chạy lại tối đa 2 lần và ghi vào mục Phát hiện.

- [ ] **Bước 2: Đo kích thước wasm** (`ls -l` trên `target/wasm32-unknown-unknown/release/edp_wasm.wasm` và `target/web-test/pkg/edp_wasm_bg.wasm`).

- [ ] **Bước 3: Viết `docs/gd1/GD1b2-gamut-notes.md`** (tiếng Việt, ngắn): ghi nguồn Ottosson (URL, ngày đăng, giấy phép MIT và nơi nó nằm trong mã), cách đọc nguồn (qua công cụ đọc web, mã bị dựng lại), ba điểm lệch so với mã tác giả (hướng đơn vị, 2 bước Halley, ngưỡng trong gam 1e-6; số đo ở mục khai báo 1, 2, 3 của plan), cách kiểm độc lập (tham chiếu chia đôi, 720 hue, 875 pixel) và các số đo của Task 2 (lệch ma trận 3.02e-4; sai lệch độ bão hòa tối đa 8.6e-5; sai khác 2.5e-5; bước nhảy 3.5e-5), cùng hạn chế (chỉ đích sRGB; công thức `L0` dùng chung giữa tham chiếu và tác giả). Mọi số lấy từ báo cáo Task 2 và lệnh bạn chạy.

- [ ] **Bước 4: Viết `docs/gd1/GD1b2-results.md`** (tiếng Việt; mọi số lấy từ lệnh của Task 1 đến 8, ghi tên lệnh). Cấu trúc bắt buộc:

```markdown
# GĐ1b2 — Kết quả: màu (saturation, vibrance, HSL, grading) và gamut mapping

Ngày: <ngày>. Spec: docs/superpowers/specs/2026-11-09-edp-gd1b2-color-gamut-design.md. Plan: docs/superpowers/plans/2026-11-09-edp-gd1b2-color-gamut.md.

Máy: <như GD1b1-results.md: Windows, GPU, WARP, Chrome 156, Edge 157>.

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Phương án B đã xóa; kiểm 0 và 0b đạt và được ghi | PASS/FAIL/BLOCKED | <Task 1 Bước 5: 190/190 giống từng byte; Task 4 bảng golden_delta> |
| 2 | cargo test --workspace và build wasm32 đạt | PASS/FAIL/BLOCKED | <số test theo binary, Task 8 Bước 1; wasm Task 5 Bước 5> |
| 3 | Test tính chất đạt trên CPU và GPU | PASS/FAIL/BLOCKED | <tên test: gamut, coloradj, b2_parity, b1_parity> |
| 4 | GPU khớp CPU f64 trên 5 backend; tile giống từng bit | PASS/FAIL/BLOCKED | <ΔE2000 và lệch 8-bit theo backend, 54 ca; trình duyệt 324 ca> |
| 5 | Nguồn gamut mapping có URL, giấy phép ghi trong mã và tài liệu; hằng số đã đối chiếu độc lập | PASS/FAIL/BLOCKED | <GD1b2-gamut-notes.md, test Task 2> |
| 6 | Chủ dự án duyệt bằng mắt gói ảnh và chốt tham số | PENDING_OWNER | gói ảnh ở target/review/b2 (README.md) |
| 7 | Tài liệu này và GD1b2.json | PASS | tệp này |

Tổng: <số PASS>/7; tiêu chí 6 đang PENDING_OWNER nên (b2) CHƯA được tuyên bố đóng.

## Kết quả đo
<bảng theo backend: ΔE2000 tối đa, lệch 8-bit tối đa, số ca; golden (972 so sánh); trình duyệt so với golden và so với CPU; kích thước wasm>

## Tác động của gamut mapping lên golden cũ
<bảng golden_delta của Task 4 và nhận xét: đúng hệ quả có chủ ý; 22 tệp golden cũ lệch một đơn vị f16 sau Task 5 (bảng Task 5)>

## Phát hiện
1. Mã gamut clipping của tác giả hỏng với màu gần xám bị cháy sáng: <số đo ở GD1b2-gamut-notes.md>.
2. <mọi điều quan sát khác; chỉ ghi điều đo được; lỗi tạm `os error 1455` nếu gặp>

## Khai báo giới hạn và điểm lệch
<chép 10 điểm "Chỗ cố ý ngoài spec" của plan, kèm giới hạn: chỉ đích sRGB; tham chiếu và tác giả dùng chung công thức L0; tile chỉ trên ảnh nhiễu 100x60 native; mã Ottosson đọc qua công cụ web; tham số thẩm mỹ (VIB_*, HSL_*, GRADE_*) là đề xuất chưa được mắt chủ dự án duyệt; tâm hue da 55 độ là giả định; quy ước hue bánh grading là hue OkLCh; chưa có số trên ảnh RAW thật>

## Việc chờ chủ dự án
1. Chọn tệp RAW dùng cho gói ảnh (mặc định: không tệp nào).
2. Xem gói ảnh `target/review/b2/`, nêu tham số cần chỉnh (vibrance, HSL, grading, gamut mapping).
```

- [ ] **Bước 5: Viết `docs/gd1/GD1b2.json`** (UTF-8, không BOM, công cụ Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd1/GD1b2.json',encoding='utf-8'))"`): khóa `phase` ("GD1b2"), `date`, `criteria` (c1 đến c7, giá trị `PASS`/`FAIL`/`BLOCKED`/`PENDING_OWNER`), `numbers` (tests theo binary; `max_de2000` và `max_level8` theo backend; trình duyệt; `golden_delta` theo ảnh; `gamut` các số đo Task 2; `wasm_bytes`), `findings`, `pending_owner` (mảng hai việc ở trên).
- [ ] **Bước 6: Sửa `CLAUDE.md`:** thêm một dòng trạng thái GĐ1b2 (kết quả, tiêu chí 6 PENDING_OWNER, đường dẫn `docs/gd1/GD1b2-results.md` và `target/review/b2/README.md`); đổi dòng spec GĐ1b2 trong bảng bản đồ tài liệu thành "đã duyệt 2026-11-09; plan: docs/superpowers/plans/2026-11-09-edp-gd1b2-color-gamut.md; kết quả: docs/gd1/GD1b2-results.md". Không sửa dòng nào khác.
- [ ] **Bước 7: Sửa `docs/architecture/architecture.md`:** cuối ADR-005 thêm một dòng bắt đầu `- **Kiểm chứng GĐ1b2 (<ngày>):**` nêu: saturation, vibrance, HSL, grading và gamut mapping Ottosson (MIT) đã chạy trên 5 backend (số), phương án B đã xóa, tiêu chí duyệt bằng mắt đang PENDING_OWNER. **Không đổi dòng `Trạng thái`.**
- [ ] **Bước 8: Báo cáo Task 8** (trạng thái; tệp đã tạo/sửa; đầu ra Bước 1; đường dẫn gói ảnh `target/review/b2/`).

---

## Tự rà soát plan (người lập plan)

1. **Phủ spec:** mục 2 (1) -> Task 1; (2) -> Task 3; (3) -> Task 3, 5; (4) -> Task 2, 4; (5) -> Task 4, 5, 6; (6) -> Task 7; mục 3.2 -> Task 3; 3.3 đến 3.7 -> Task 3, 5; 3.8 -> Task 2, 4; 3.9 -> Task 4, 5; 3.10 -> Task 7; mục 4 (kiểm 0, 0b, test tính chất, so CPU, golden, trình duyệt) -> Task 1 đến 6; mục 5 -> Task 8; mục 6 -> bảng khai báo.
2. **Chỗ cố ý ngoài spec:** mười điểm ở bảng khai báo đầu plan; các điểm 1 đến 3 sửa hoặc nới điều spec mục 3.8 ghi (hướng, một bước Halley, bit-exact) và được khai báo để chủ dự án biết.
3. **Kiểu và tên:** `ColorOps`, `HslBand`, `Wheel`, `Grade`, `Prepared.color`, `OpSig {sat, vib, hsl, grade}`, `map_rec2020_to_srgb_gamut`, `render_old_clip` dùng nhất quán (đã biên dịch cùng nhau theo từng giai đoạn).
