# GĐ1b3b — Khử nhiễu (non-local means): Plan triển khai

> **Cho tác tử thực thi:** BẮT BUỘC dùng `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans` để thực hiện plan này từng task. Các bước dùng cú pháp checkbox (`- [ ]`).

**Mục tiêu:** cài giai đoạn 2b khử nhiễu (`detail.denoise.luma`, `detail.denoise.chroma`) vào engine bằng hạ tầng nhiều lượt và halo của (b3a): non-local means trên (L, a, b) của Oklab sau cân bằng trắng và phơi sáng; kiểm chứng bằng bản tham chiếu CPU f64 độc lập, test tính chất trên nhiễu tổng hợp, tile có halo giống từng bit, golden riêng, 3 backend native và hai trình duyệt; kèm sửa lệch gamut mapping có sẵn từ (b2) (Task 4, theo yêu cầu của chủ dự án), số đo hiệu năng 24 MP và công cụ gói ảnh để chủ dự án duyệt bằng mắt.

**Kiến trúc:** khi `luma = 0` và `chroma = 0` thì không thêm lượt nào (mọi golden hiện có giữ giống từng byte). Có khử nhiễu thì chuỗi bắt đầu bằng lượt `Den` (cân bằng trắng, phơi sáng, sang Oklab, ghi `Lab` f32 trên vùng `rect0`) rồi lượt non-local means (đọc `rect0`, ghi `Lab'` trên vùng nhỏ hơn mỗi phía 7 px); các lượt hiện có (`Whole`, `Pre`, `Mid`) đọc `Lab'` đổi lại RGB thay vì ảnh nguồn và bỏ cân bằng trắng cùng phơi sáng. `edp-core` thêm `detail.denoise`; `edp-engine` thêm `reference/denoise.rs`, `Prepared.denoise`, `OpSig.denoise`, `Stage::Den`, `shader::build_nlm`. Task 4 thay giao điểm gamut mapping của shader (đa thức cusp và bước Halley đơn của tác giả) bằng quét 256 bước rồi chia đôi 20 lần, cùng định nghĩa với tham chiếu CPU `clip_bisect`, và sinh lại golden.

**Công nghệ:** như (b3a) (Rust 1.99.1 host gnu, wgpu 30.0.1, WGSL, wasm32, Playwright). Không thêm thư viện.

**Spec:** `docs/superpowers/specs/2026-11-10-edp-gd1b3b-denoise-design.md` (chủ dự án đã duyệt 2026-11-10). Kết quả phần (b3a): `docs/gd1/GD1b3a-results.md`.

**Mã trong plan đã được kiểm chứng:** toàn bộ mã dưới đây được biên dịch và chạy trên máy này ngày 2026-11-10 theo từng giai đoạn (workspace thử `E:\tools\probe\gd1b3b`, bản chụp từng giai đoạn ở `E:\tools\probe\gd1b3b-stages\t0` đến `t5`; t0 là dự án trước (b3b), t5 là bản cuối). Số đo ở dòng "Kỳ vọng" là số quan sát khi kiểm chứng; implementer phải tự chạy lại và ghi số của chính mình. **Lưu ý khi tự kiểm chứng trong workspace thử:** `cargo` dùng chung thư mục `target` giữa các giai đoạn có thể tái dùng bản dựng cũ nếu mtime của tệp nguồn cũ hơn; thực thi trong `/e/Project/EDP` không gặp vấn đề này.

## Quyết định của chủ dự án đã nhận (2026-11-10)

- Tách (b3) thành (b3a) và (b3b); (b3b) là khử nhiễu.
- Luma dùng non-local means (chọn trong hội thoại 2026-11-10); duyệt thiết kế và spec (b3b).
- Thêm vào plan việc sửa lệch gamut mapping có sẵn từ (b2) (yêu cầu ngày 2026-11-10) và hướng dẫn duyệt chroma bằng mắt (`docs/gd1/GD1b3b-huong-dan-duyet-chroma.md`, controller đã viết).

## Chỗ cố ý ngoài spec hoặc đã quyết khi lập plan (khai báo)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Ca khử nhiễu **không** nằm trong `cases()`; có `denoise_cases()` (8 ca) chạy trên ảnh `denoise_golden_image()` = `denoise_image(64, 48)` (tên `denoise64`), golden riêng 8 tệp (golden 378 → 386) | `cases()` chạy trên cả ảnh HDR ngoài gam (`sat_grid`, `noise_hdr`); ở đó GPU và tham chiếu CPU lệch nhau gần cusp xanh dương vì gamut mapping (xem mục 2), việc này có sẵn từ (b2) và không liên quan khử nhiễu | spec mục 4 viết "golden mới cho các ca nhỏ": thực hiện bằng bộ golden riêng; trình duyệt chạy thêm 8 ca (tổng 396) |
| 2 | **Sửa lỗi có sẵn từ (b2) (Task 4), theo yêu cầu của chủ dự án 2026-11-10:** GPU (thuật toán Ottosson, một bước Halley cho giao điểm) và tham chiếu CPU (quét rồi chia đôi) lệch nhau ở dải hue khoảng 263,5° đến 266,5° (cusp của xanh dương sRGB) với màu ngoài gam sRGB: tối đa 46,5 bậc 8-bit trong lưới 7200 màu (hue 263,5 đến 266,49 bước 0,01°; L 0,44 đến 0,50; C 0,30 đến 0,38), 219 màu lệch từ 2 bậc; quét thô 14400 màu (hue bước 0,5°) chỉ lệch tối đa 0,13 bậc | chẩn đoán (controller, ví dụ thử không đưa vào plan): bước Halley đơn cho `t > 1` (điểm nằm ngoài đường chiếu) ở vùng này; `clip_bisect` cho giao điểm đầu tiên trên đường chiếu | sửa: shader tìm giao điểm đầu tiên bằng quét 256 bước rồi chia đôi 20 lần (cùng định nghĩa với `clip_bisect`); test quét màu dày hỏng trước và đạt sau; golden sinh lại (304 trên 386 tệp đổi, ΔE2000 tối đa 0,119, lệch 8-bit tối đa 1 so với golden trước); chi phí tính tăng ở pixel ngoài gam (xem Task 4 Bước 1 và 12); b2 PASS đã dựa trên quét thô nên phần này cần ghi rõ trong kết quả |
| 3 | Test "cạnh màu cùng độ sáng" kiểm ở **chroma 50** (không phải mức mạnh nhất như spec mục 4 test 6): a sát cạnh còn 0,0742 và −0,0744 so với gốc ±0,08; ở chroma 100 còn ±0,034, chỉ kiểm cạnh vẫn rõ (> 0,02) | h của chroma 100 là `DN_H_CHROMA_MAX = 0,08` (khoảng 6σ_a), đủ lớn để trộn một phần qua cạnh màu cực mạnh (Δa = 0,16); đây là hệ quả của tham số, không phải lỗi mã | ghi nhận vào kết quả; chủ dự án chỉnh `DN_H_CHROMA_MAX` theo mắt |
| 4 | Số đo hiệu năng 24 MP: **Vulkan chậm gấp khoảng 10 lần D3D12 trên cùng GPU** (khoảng 5 s so với 0,5 đến 0,7 s mỗi lượt tile 2048 khi kiểm chứng, cả trước và sau Task 4) | chưa điều tra (nghi biên dịch vòng lặp và mảng `pp` của shader khác nhau giữa hai đường); chỉ ghi nhận (DEC-018) | trình duyệt (WebGPU qua D3D12 trên Windows) thuộc đường nhanh; xử lý máy chủ cần quyết định backend; ghi vào kết quả |
| 5 | Số đo bộ nhớ trung gian trong `bench_denoise` là **ước lượng theo công thức** từ kích thước vùng, không phải VRAM đo từ driver; thời gian gồm cả chờ GPU sau mỗi dispatch, không gồm tải lên và đọc về | wgpu không cho đọc VRAM đã dùng | ghi rõ khi báo cáo |
| 6 | Gói ảnh duyệt `review_denoise` cần ảnh RAW chưa thu nhỏ để thấy nhiễu thật; plan chỉ chạy nó trên ảnh tổng hợp `denoise_image(1600, 1066)` | nhiễu mất khi thu nhỏ trung bình khối; plan không chạy `raw_to_f32.py` trên RAW thật | gói trên RAW thật do controller và chủ dự án làm sau |
| 7 | Khi chỉ một trong luma và chroma khác 0, kênh còn lại giữ nguyên từng bit trong Lab nhưng ảnh vẫn qua đổi RGB → Lab → RGB (f32) | để một đường mã | kết quả không giống từng bit với không khử nhiễu; chỉ trường hợp cả hai bằng 0 giống từng bit |
| 8 | `DN_H_LUMA_MAX = 0,035` (spec mục 3.3 ban đầu 0,05) | chủ dự án duyệt gói ảnh NEF ngày 2026-11-12: luma dùng được tối đa cột 4 (luma 70 ứng với 0,05), cột 100 quá mạnh; chọn hạ để thanh 100 bằng mức cột 4 (0,05 × 0,7); chroma giữ `DN_H_CHROMA_MAX = 0,08` (chroma 100 vẫn ổn) | golden khử nhiễu và số đo đã sinh lại và đo lại với giá trị này; gói ảnh tạo với 0,05 nên cần gói mới để chốt lần cuối |
| 9 | Test tính chất trên nhiễu đều ±biên độ (không phải Gaussian) với hạt giống cố định; ngưỡng (giảm ít nhất một nửa độ lệch chuẩn, bậc cạnh còn ít nhất 90% hoặc 0,27 trên 0,3) là của kiểm chứng, không phải chỉ tiêu chất lượng | spec mục 4 để ngưỡng "đặt trước trong plan" | khi kiểm chứng giảm 5 đến 10 lần |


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
- **Golden của (b3b):** golden chỉ sinh lại ở Task 3 (phải giữ 378 tệp cũ giống từng byte, thêm 8 tệp mới) và Task 4 (sau khi sửa gamut mapping; sai khác nhỏ, ghi lại bằng `golden_delta`); sao lưu thư mục golden ra `E:\tools\tmp` trước khi xóa; công cụ so golden là `E:\tools\tmp\golden_cmp.py` (đã có), chạy `py -3 E:/tools/tmp/golden_cmp.py <golden mới> <golden cũ> none`.
- **Không đổi tham số thẩm mỹ** `DN_*` trong `params.rs`; test hỏng với giá trị trong plan thì BLOCKED.
- **Gamut mapping chỉ được sửa ở Task 4** (`reference/gamut.rs` và phần gamut trong `shader.rs`); các task khác không đụng vào.
- **Không đổi** `GAMUT_SCAN_STEPS`, `GAMUT_BISECT_STEPS` và các tham số gamut khác trong `reference/gamut.rs`; test hỏng với giá trị trong plan thì BLOCKED.

---

## Cấu trúc tệp

| Đường dẫn | Việc |
|---|---|
| `crates/edp-core/src/recipe.rs`, `crates/edp-engine/src/{params,testutil}.rs`, `reference/{denoise,mod}.rs` | Task 1: Recipe `detail.denoise`, tham số, non-local means tham chiếu CPU, pipeline CPU, ảnh và ca thử |
| `crates/edp-engine/src/{shader,render}.rs`, `tests/b3b_parity.rs` | Task 2: lượt `Den`, non-local means GPU, halo, test song song và tile |
| `tests/golden.rs`, `examples/{make_golden,export_web_inputs,compare_browser}.rs`, `tests/golden/` | Task 3: golden riêng và trình duyệt |
| `crates/edp-engine/src/{shader,testutil}.rs`, `reference/gamut.rs`, `tests/gamut_parity.rs`, `examples/{export_web_inputs,compare_browser}.rs`, `tests/golden/` | Task 4: sửa lệch gamut mapping, quét màu dày, golden sinh lại |
| `examples/{bench_denoise,review_denoise}.rs` | Task 5: đo hiệu năng và gói ảnh duyệt |
| `docs/gd1/GD1b3b-results.md`, `GD1b3b.json`, `CLAUDE.md`, `docs/architecture/architecture.md`, `docs/gd1/GD1b2-gamut-notes.md` | Task 6: kết quả và bàn giao |

---

### Task 1: Recipe `detail.denoise`, tham số, non-local means tham chiếu CPU, pipeline CPU

**Spec:** mục 3.1 đến 3.3, 4 (test tính chất 1 đến 8 trên CPU). **Files:**
- Tạo: `crates/edp-engine/src/reference/denoise.rs`
- Sửa (thay toàn bộ nội dung): `crates/edp-core/src/recipe.rs`, `crates/edp-engine/src/params.rs`, `crates/edp-engine/src/reference/mod.rs`, `crates/edp-engine/src/testutil.rs`

**Interfaces:**
- Produces: `edp_core::recipe::{Detail.denoise, Denoise {luma, chroma}}`; `params::{DN_SEARCH_R, DN_PATCH_R, DN_H_LUMA_MAX, DN_H_CHROMA_MAX}`; `reference::denoise::denoise_lab(lab, w, h, luma, chroma)`; `reference::{DenoiseOp, Prepared.denoise, pixel_base, pixel_tone}` (`pixel_pre` giữ nguyên chữ ký và nghĩa: `pixel_tone(pixel_base(..))`); `testutil::{denoise_image, denoise_cases, denoise_golden_image, DENOISE_GOLDEN_NAME}`.

- [ ] **Bước 1: Thay `crates/edp-core/src/recipe.rs`** (thêm `Denoise`, kiểm khoảng, test).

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
    pub detail: Detail,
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

/// Chi tiết (GĐ1b3a, GĐ1b3b): clarity, sharpen và khử nhiễu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Detail {
    /// −100…+100, mặc định 0.
    #[serde(default)]
    pub clarity: f64,
    #[serde(default)]
    pub sharpen: Sharpen,
    #[serde(default)]
    pub denoise: Denoise,
}

/// Khử nhiễu (GĐ1b3b): luma và chroma 0…100, mặc định 0 (không khử).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Denoise {
    #[serde(default)]
    pub luma: f64,
    #[serde(default)]
    pub chroma: f64,
}

/// Làm nét: amount 0…150 (mặc định 0), radius 0,5…3 px (mặc định 1,0), masking 0…100 (mặc định 0).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sharpen {
    #[serde(default)]
    pub amount: f64,
    #[serde(default = "default_radius")]
    pub radius: f64,
    #[serde(default)]
    pub masking: f64,
}

fn default_radius() -> f64 {
    1.0
}

impl Default for Sharpen {
    fn default() -> Self {
        Sharpen { amount: 0.0, radius: 1.0, masking: 0.0 }
    }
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
        if !in_range(self.detail.clarity, -100.0, 100.0) {
            return Err(format!("detail.clarity {} ngoài [-100, 100]", self.detail.clarity));
        }
        let sh = &self.detail.sharpen;
        if !in_range(sh.amount, 0.0, 150.0) {
            return Err(format!("detail.sharpen.amount {} ngoài [0, 150]", sh.amount));
        }
        if !in_range(sh.radius, 0.5, 3.0) {
            return Err(format!("detail.sharpen.radius {} ngoài [0.5, 3]", sh.radius));
        }
        if !in_range(sh.masking, 0.0, 100.0) {
            return Err(format!("detail.sharpen.masking {} ngoài [0, 100]", sh.masking));
        }
        let dn = &self.detail.denoise;
        if !in_range(dn.luma, 0.0, 100.0) {
            return Err(format!("detail.denoise.luma {} ngoài [0, 100]", dn.luma));
        }
        if !in_range(dn.chroma, 0.0, 100.0) {
            return Err(format!("detail.denoise.chroma {} ngoài [0, 100]", dn.chroma));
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
        assert_eq!(r.detail, Detail::default());
        assert_eq!((r.detail.clarity, r.detail.sharpen.amount, r.detail.sharpen.radius, r.detail.sharpen.masking), (0.0, 0.0, 1.0, 0.0));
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
    fn parses_detail_with_denoise_and_roundtrips() {
        let j = r#"{"detail":{"clarity":-30,"sharpen":{"amount":80,"radius":1.5,"masking":40},"denoise":{"luma":10,"chroma":20}}}"#;
        let r = Recipe::from_json(j).unwrap();
        assert_eq!(r.detail.clarity, -30.0);
        assert_eq!(r.detail.sharpen, Sharpen { amount: 80.0, radius: 1.5, masking: 40.0 });
        assert_eq!(r.detail.denoise, Denoise { luma: 10.0, chroma: 20.0 });
        assert_eq!(Recipe::from_json(r#"{"detail":{"denoise":{"luma":30}}}"#).unwrap().detail.denoise, Denoise { luma: 30.0, chroma: 0.0 });
        let only = Recipe::from_json(r#"{"detail":{"sharpen":{"amount":50}}}"#).unwrap();
        assert_eq!((only.detail.sharpen.radius, only.detail.sharpen.masking, only.detail.clarity), (1.0, 0.0, 0.0));
        let back = Recipe::from_json(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(r, back);
    }

    #[test]
    fn rejects_out_of_range_detail_values_and_accepts_boundaries() {
        assert!(Recipe::from_json(r#"{"detail":{"clarity":100.1}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"clarity":-100.1}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"clarity":-100}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"amount":150.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"amount":-0.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"amount":150,"radius":3,"masking":100}}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"radius":0.49}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"radius":3.01}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"radius":0.5}}}"#).is_ok());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"masking":100.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"sharpen":{"masking":-0.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"denoise":{"luma":100.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"denoise":{"luma":-0.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"denoise":{"chroma":100.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"denoise":{"chroma":-0.1}}}"#).is_err());
        assert!(Recipe::from_json(r#"{"detail":{"denoise":{"luma":100,"chroma":100}}}"#).is_ok());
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

- [ ] **Bước 2: Thay `crates/edp-engine/src/params.rs`** (thêm tham số `DN_*`).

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
/// Chỉnh lần 1 (2026-11-09, theo nhận xét chủ dự án trên DSC_0995.NEF): da trong ảnh đó nằm ở hue khoảng 0 đến 30 độ,
/// ngoài dải 55 ± 25 độ cũ; nay tâm 35 độ, nửa rộng 45 độ (bảo vệ từ -10 đến 80 độ), mức bảo vệ 0,8.
pub const VIB_SKIN_HUE: f64 = 35.0;
pub const VIB_SKIN_HALF: f64 = 45.0;
pub const VIB_SKIN_PROTECT: f64 = 0.8;

/// Saturation: phía dương chỉ nhân chroma thêm SAT_POS_GAIN * s (s = slider/100), nên +100 là x1,5 thay vì x2 (chỉnh lần 1);
/// phía âm vẫn tuyến tính, -100 về xám.
pub const SAT_POS_GAIN: f64 = 0.5;

/// HSL 8 dải: tâm hue (độ OkLCh) của red, orange, yellow, green, aqua, blue, purple, magenta. ĐO bằng lệnh
/// (test `hsl_centers_match_the_oklch_hue_of_the_reference_colors`) từ các màu sRGB (1,0,0), (1,0.5,0), (1,1,0), (0,1,0),
/// (0,1,1), (0,0,1), (0.5,0,1), (1,0,1) qua chuỗi sRGB -> Rec.2020 -> Oklab của engine.
pub const HSL_CENTERS: [f64; 8] = [29.227136, 52.772466, 109.787449, 142.511173, 194.810828, 264.058541, 293.767875, 328.345955];
/// HSL: slider hue ±100 dịch hue tối đa ±HSL_HUE_RANGE độ; slider lum ±100 NHÂN L của Oklab với (1 ± HSL_LUM_GAIN)
/// (chỉnh lần 1: trước đây cộng 0,15 tuyệt đối làm vùng tối của ảnh thiếu sáng rơi về đen hoặc bị nâng phẳng).
pub const HSL_HUE_RANGE: f64 = 30.0;
pub const HSL_LUM_GAIN: f64 = 0.35;

/// Grading: tâm ranh giới ở L = 0,5 dịch -GRADE_BALANCE_RANGE * balance; hai ranh giới lệch ±GRADE_SPREAD; độ rộng mỗi
/// ranh giới tăng tuyến tính với blending từ GRADE_WIDTH_MIN đến GRADE_WIDTH_MAX; bánh sat 100 cộng GRADE_MAX_CHROMA
/// vào (a, b); bánh lum ±100 cộng ±GRADE_LUM_RANGE vào L.
pub const GRADE_BALANCE_RANGE: f64 = 0.25;
pub const GRADE_SPREAD: f64 = 0.20;
pub const GRADE_WIDTH_MIN: f64 = 0.05;
pub const GRADE_WIDTH_MAX: f64 = 0.25;
pub const GRADE_MAX_CHROMA: f64 = 0.06;
pub const GRADE_LUM_RANGE: f64 = 0.10;

// ---- GĐ1b3a: tham số THẨM MỸ của clarity và sharpen (spec GĐ1b3a mục 3.4, 3.5); đề xuất của trợ lý, chủ dự án chỉnh theo mắt.

/// Clarity: σ của Gaussian = CLARITY_SIGMA_FRAC * cạnh dài của ảnh đang render (0,005 là khoảng 30 px ở ảnh 6000 px).
pub const CLARITY_SIGMA_FRAC: f64 = 0.005;
/// Clarity: chi tiết (L - bản mờ) bị cắt ở ±CLARITY_DETAIL_LIMIT để giảm quầng sáng quanh cạnh mạnh.
pub const CLARITY_DETAIL_LIMIT: f64 = 0.25;
/// Clarity: slider ±100 cộng ±CLARITY_GAIN lần chi tiết ở vùng tông giữa.
pub const CLARITY_GAIN: f64 = 1.0;

/// Sharpen: masking 100 đặt ngưỡng chi tiết (|L - bản mờ|) ở SHARPEN_MASK_THRESHOLD_MAX; mặt nạ chuyển từ 0 lên 1
/// trong khoảng rộng SHARPEN_MASK_WIDTH.
pub const SHARPEN_MASK_THRESHOLD_MAX: f64 = 0.03;
pub const SHARPEN_MASK_WIDTH: f64 = 0.02;

// ---- GĐ1b3b: tham số THẨM MỸ của khử nhiễu non-local means (spec GĐ1b3b mục 3.3, 3.6); đề xuất khởi đầu của trợ lý (căn cứ số đo
// σ của L, a, b ở spec mục 3.6), chủ dự án chỉnh theo mắt.

/// Bán kính cửa sổ tìm (cửa sổ 11x11) và bán kính mảnh (mảnh 5x5), tính bằng pixel.
pub const DN_SEARCH_R: usize = 5;
pub const DN_PATCH_R: usize = 2;
/// Thanh luma 100 ứng với h = DN_H_LUMA_MAX (đơn vị L của Oklab); thanh chroma 100 ứng với h = DN_H_CHROMA_MAX.
pub const DN_H_LUMA_MAX: f64 = 0.035;
pub const DN_H_CHROMA_MAX: f64 = 0.08;
````

- [ ] **Bước 3: Tạo `crates/edp-engine/src/reference/denoise.rs`** (đã có cả 6 test).

**`crates/edp-engine/src/reference/denoise.rs`**

````rust
//! Khử nhiễu non-local means trên (L, a, b) của Oklab (bản tham chiếu f64, spec GĐ1b3b mục 3.3). Công thức là ĐỀ XUẤT của trợ lý
//! (không phải hành vi của phần mềm khác); tham số ở `params`. Viết thẳng từ định nghĩa, không chia sẻ mã với shader.
//!
//! Với mỗi pixel p và mỗi độ lệch o trong cửa sổ tìm [-R_s, R_s]^2: khoảng cách mảnh lấy trung bình trên (2R_p+1)^2 điểm
//! u: `dL2 = mean (L(p+u) - L(p+o+u))^2`, `dC2 = mean (a(p+u) - a(p+o+u))^2 + (b(p+u) - b(p+o+u))^2`. Toạ độ nào ra ngoài ảnh
//! thì kẹp về pixel biên (từng toạ độ một). Giá trị ứng viên là pixel tại p + o (kẹp). Luma: trọng số `exp(-dL2 / h_L^2)`;
//! chroma: trọng số `exp(-(dL2 + dC2) / h_C^2)`. Kết quả mỗi kênh là trung bình có trọng số; điểm giữa (o = 0) có trọng số 1.
use super::color::Vec3;
use crate::params::*;

/// `luma` và `chroma` là slider/100 (0 = không khử kênh đó, giữ nguyên từng bit).
pub fn denoise_lab(lab: &[Vec3], w: usize, h: usize, luma: f64, chroma: f64) -> Vec<Vec3> {
    assert_eq!(lab.len(), w * h);
    let (rs, rp) = (DN_SEARCH_R as i64, DN_PATCH_R as i64);
    let (hl, hc) = (luma * DN_H_LUMA_MAX, chroma * DN_H_CHROMA_MAX);
    let n = ((2 * rp + 1) * (2 * rp + 1)) as f64;
    let at = |x: i64, y: i64| lab[y.clamp(0, h as i64 - 1) as usize * w + x.clamp(0, w as i64 - 1) as usize];
    let mut out = lab.to_vec();
    if luma <= 0.0 && chroma <= 0.0 {
        return out;
    }
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            let (mut swl, mut sl, mut swc, mut sa, mut sb) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for oy in -rs..=rs {
                for ox in -rs..=rs {
                    let (mut dl, mut dc) = (0.0, 0.0);
                    for uy in -rp..=rp {
                        for ux in -rp..=rp {
                            let (p, q) = (at(x + ux, y + uy), at(x + ox + ux, y + oy + uy));
                            dl += (p[0] - q[0]) * (p[0] - q[0]);
                            dc += (p[1] - q[1]) * (p[1] - q[1]) + (p[2] - q[2]) * (p[2] - q[2]);
                        }
                    }
                    let (dl, dc) = (dl / n, dc / n);
                    let c = at(x + ox, y + oy);
                    if luma > 0.0 {
                        let wt = (-dl / (hl * hl)).exp();
                        swl += wt;
                        sl += wt * c[0];
                    }
                    if chroma > 0.0 {
                        let wt = (-(dl + dc) / (hc * hc)).exp();
                        swc += wt;
                        sa += wt * c[1];
                        sb += wt * c[2];
                    }
                }
            }
            let o = &mut out[y as usize * w + x as usize];
            if luma > 0.0 {
                o[0] = sl / swl;
            }
            if chroma > 0.0 {
                o[1] = sa / swc;
                o[2] = sb / swc;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Lcg;

    /// Ảnh Oklab w x h: L, a, b nền cộng nhiễu đều ±amp (hạt giống cố định); `base(x, y)` cho giá trị nền.
    fn noisy(w: usize, h: usize, amp: [f64; 3], seed: u64, base: impl Fn(usize, usize) -> Vec3) -> (Vec<Vec3>, Vec<Vec3>) {
        let mut g = Lcg(seed);
        let (mut clean, mut img) = (Vec::new(), Vec::new());
        for y in 0..h {
            for x in 0..w {
                let b = base(x, y);
                clean.push(b);
                img.push([b[0] + amp[0] * (2.0 * g.next_f32() as f64 - 1.0), b[1] + amp[1] * (2.0 * g.next_f32() as f64 - 1.0), b[2] + amp[2] * (2.0 * g.next_f32() as f64 - 1.0)]);
            }
        }
        (clean, img)
    }

    fn rms(a: &[Vec3], b: &[Vec3], ch: usize) -> f64 {
        (a.iter().zip(b).map(|(p, q)| (p[ch] - q[ch]) * (p[ch] - q[ch])).sum::<f64>() / a.len() as f64).sqrt()
    }

    #[test]
    fn flat_image_is_unchanged() {
        let flat = vec![[0.5, 0.05, -0.03]; 12 * 9];
        let o = denoise_lab(&flat, 12, 9, 1.0, 1.0);
        for (p, q) in flat.iter().zip(&o) {
            for c in 0..3 {
                assert!((p[c] - q[c]).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn zero_sliders_return_the_input_bit_for_bit_and_each_channel_is_independent() {
        let (_, img) = noisy(20, 16, [0.02, 0.02, 0.02], 5, |_, _| [0.5, 0.02, 0.01]);
        assert_eq!(denoise_lab(&img, 20, 16, 0.0, 0.0), img);
        let l_only = denoise_lab(&img, 20, 16, 1.0, 0.0);
        let c_only = denoise_lab(&img, 20, 16, 0.0, 1.0);
        for i in 0..img.len() {
            assert_eq!((l_only[i][1], l_only[i][2]), (img[i][1], img[i][2]), "luma-only đổi a, b ở {i}");
            assert_eq!(c_only[i][0], img[i][0], "chroma-only đổi L ở {i}");
        }
    }

    #[test]
    fn luma_slider_reduces_flat_region_noise_and_is_monotonic() {
        let (clean, img) = noisy(48, 48, [0.02, 0.0, 0.0], 9, |_, _| [0.5, 0.0, 0.0]);
        let before = rms(&img, &clean, 0);
        let errs: Vec<f64> = [0.25, 0.5, 1.0].iter().map(|k| rms(&denoise_lab(&img, 48, 48, *k, 0.0), &clean, 0)).collect();
        println!("RMS sai L so với ảnh sạch: trước {before:.5}, luma 0,25 / 0,5 / 1,0 -> {:.5} / {:.5} / {:.5}", errs[0], errs[1], errs[2]);
        assert!(errs[2] < 0.5 * before, "{} vs {}", errs[2], before);
        assert!(errs[0] >= errs[1] && errs[1] >= errs[2], "{errs:?}");
        assert!(errs[0] < before);
    }

    #[test]
    fn luma_denoise_keeps_a_step_edge() {
        let (clean, img) = noisy(48, 32, [0.02, 0.0, 0.0], 3, |x, _| if x < 24 { [0.3, 0.0, 0.0] } else { [0.6, 0.0, 0.0] });
        let o = denoise_lab(&img, 48, 32, 1.0, 0.0);
        let (before, after) = (rms(&img, &clean, 0), rms(&o, &clean, 0));
        // bậc nhìn từ hai cột sát cạnh, trung bình theo hàng
        let jump: f64 = (0..32).map(|y| o[y * 48 + 24][0] - o[y * 48 + 23][0]).sum::<f64>() / 32.0;
        println!("cạnh bậc: RMS trước {before:.5}, sau {after:.5}; bậc sát cạnh sau khử nhiễu {jump:.4} (gốc 0,3)");
        assert!(after < before);
        assert!(jump > 0.27, "{jump}");
    }

    #[test]
    fn chroma_slider_reduces_ab_noise_and_keeps_l() {
        let (clean, img) = noisy(48, 48, [0.0, 0.03, 0.03], 21, |_, _| [0.5, 0.02, 0.01]);
        let o = denoise_lab(&img, 48, 48, 0.0, 1.0);
        let (ba, bb) = (rms(&img, &clean, 1), rms(&img, &clean, 2));
        let (aa, ab) = (rms(&o, &clean, 1), rms(&o, &clean, 2));
        println!("RMS a: {ba:.5} -> {aa:.5}; RMS b: {bb:.5} -> {ab:.5}");
        assert!(aa < 0.5 * ba && ab < 0.5 * bb);
        for i in 0..img.len() {
            assert_eq!(o[i][0], img[i][0]);
        }
    }

    #[test]
    fn moderate_chroma_does_not_blend_across_an_equal_luminance_color_edge() {
        // trái a = +0,08, phải a = -0,08, cùng L; nhiễu nhỏ
        let (_, img) = noisy(48, 32, [0.005, 0.01, 0.01], 33, |x, _| if x < 24 { [0.5, 0.08, 0.0] } else { [0.5, -0.08, 0.0] });
        let edge = |k: f64| {
            let o = denoise_lab(&img, 48, 32, 0.0, k);
            ((0..32).map(|y| o[y * 48 + 23][1]).sum::<f64>() / 32.0, (0..32).map(|y| o[y * 48 + 24][1]).sum::<f64>() / 32.0)
        };
        let (l50, r50) = edge(0.5);
        let (l100, r100) = edge(1.0);
        println!("a sát cạnh màu (gốc +0,08 và -0,08): chroma 0,5 -> {l50:.4} / {r50:.4}; chroma 1,0 -> {l100:.4} / {r100:.4}");
        assert!(l50 > 0.07 && r50 < -0.07, "{l50} {r50}");
        // ở chroma 1,0 cạnh màu cực mạnh vẫn còn rõ, dù bị trộn một phần (ghi nhận, không phải mục tiêu)
        assert!(l100 > 0.02 && r100 < -0.02, "{l100} {r100}");
    }
}
````

- [ ] **Bước 4: Thay `crates/edp-engine/src/reference/mod.rs`** (đăng ký module, `DenoiseOp`, tách `pixel_pre` thành `pixel_base` và `pixel_tone`, khử nhiễu trong `render_image_impl`, thêm 3 test).

**`crates/edp-engine/src/reference/mod.rs`**

````rust
//! Bản tham chiếu CPU f64 của chuỗi phép GĐ1a, GĐ1b1, GĐ1b2, GĐ1b3a và GĐ1b3b. Viết độc lập với shader để có kiểm tra tuyệt đối.
//! Thứ tự theo docs/specs/recipe-theme.md mục 2: cân bằng trắng -> phơi sáng -> khử nhiễu -> vùng tông -> contrast và đường cong
//! -> clarity -> saturation, vibrance, HSL, grading -> gamut mapping (đích sRGB) -> LUT 3D -> sharpen -> biến đổi đầu ra.
//! Khử nhiễu, clarity và sharpen cần hàng xóm nên chỉ được định nghĩa trên cả ảnh (`render_image`); render một vùng là cắt từ ảnh nguyên.
pub mod color;
pub mod coloradj;
pub mod curve;
pub mod denoise;
pub mod detail;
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
    /// Clarity = slider/100 (None khi 0).
    pub clarity: Option<f64>,
    pub sharpen: Option<SharpenOp>,
    /// Khử nhiễu (None khi luma và chroma đều 0).
    pub denoise: Option<DenoiseOp>,
    pub lut: Option<(&'a Lut3D, f64)>, // (LUT, intensity 0..1)
}

/// Sharpen đã chia thang: amount = slider/100, radius (px của ảnh đầu ra), masking = slider/100.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SharpenOp {
    pub amount: f64,
    pub radius: f64,
    pub masking: f64,
}

/// Khử nhiễu đã chia thang: luma và chroma = slider/100.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DenoiseOp {
    pub luma: f64,
    pub chroma: f64,
}

/// Tùy chọn của một lần render. `scale` là tỉ lệ cạnh dài của ảnh đang render so với ảnh đầu ra đầy đủ (mặc định 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderOpts {
    pub scale: f64,
}

impl Default for RenderOpts {
    fn default() -> Self {
        RenderOpts { scale: 1.0 }
    }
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
    let d = &recipe.detail;
    let clarity = if d.clarity != 0.0 { Some(d.clarity / 100.0) } else { None };
    let sharpen = if d.sharpen.amount != 0.0 { Some(SharpenOp { amount: d.sharpen.amount / 100.0, radius: d.sharpen.radius, masking: d.sharpen.masking / 100.0 }) } else { None };
    let denoise = if d.denoise.luma != 0.0 || d.denoise.chroma != 0.0 { Some(DenoiseOp { luma: d.denoise.luma / 100.0, chroma: d.denoise.chroma / 100.0 }) } else { None };
    Ok(Prepared { wb, exposure_ev: recipe.base.exposure, zones, contrast_g, curve_table, color: color_ops(recipe), clarity, sharpen, denoise, lut })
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

/// Render một pixel: đầu vào linear Rec.2020, đầu ra sRGB mã hóa đã cắt về [0,1]. Chỉ dùng được khi Recipe không có
/// phép cần hàng xóm (clarity, sharpen); dùng `render_image` cho các phép đó.
pub fn render_pixel(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    render_pixel_impl(p, rgb_in, true)
}

/// Như `render_pixel` nhưng thay gamut mapping bằng cắt từng kênh (cách của GĐ1a và GĐ1b1), chỉ để so sánh trong gói ảnh duyệt.
pub fn render_pixel_old_clip(p: &Prepared, rgb_in: [f32; 3]) -> [f64; 3] {
    render_pixel_impl(p, rgb_in, false)
}

fn render_pixel_impl(p: &Prepared, rgb_in: [f32; 3], gamut_map: bool) -> [f64; 3] {
    assert!(p.clarity.is_none() && p.sharpen.is_none() && p.denoise.is_none(), "khử nhiễu, clarity và sharpen cần hàng xóm: dùng render_image");
    let tone = pixel_pre(p, rgb_in);
    let mid = pixel_mid(p, tone, None, gamut_map);
    pixel_post(p, mid, None)
}

/// Cân bằng trắng và phơi sáng của một pixel (trước khử nhiễu).
pub fn pixel_base(p: &Prepared, rgb_in: [f32; 3]) -> Vec3 {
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
    rgb
}

/// Vùng tông, contrast và đường cong của một pixel (sau khử nhiễu).
pub fn pixel_tone(p: &Prepared, rgb_in: Vec3) -> Vec3 {
    let mut rgb = rgb_in;
    // 3. vùng tông
    if let Some(z) = &p.zones {
        rgb = tone::apply_zones(rgb, z);
    }
    // 4. contrast rồi đường cong (chỉ kênh L của Oklab)
    tone::apply_tone(rgb, p.contrast_g, p.curve_table.as_deref())
}

/// Lượt tiền xử lý của một pixel khi không có khử nhiễu: cân bằng trắng, phơi sáng, vùng tông, contrast và đường cong.
pub fn pixel_pre(p: &Prepared, rgb_in: [f32; 3]) -> Vec3 {
    pixel_tone(p, pixel_base(p, rgb_in))
}

/// Lượt giữa của một pixel: clarity (cần L đã làm mờ `clarity_blur`), phép màu, gamut mapping, LUT.
pub fn pixel_mid(p: &Prepared, tone_rgb: Vec3, clarity_blur: Option<f64>, gamut_map: bool) -> Vec3 {
    let mut rgb = tone_rgb;
    // 4b. clarity: chỉ kênh L của Oklab, a và b giữ nguyên
    if let (Some(c), Some(b)) = (p.clarity, clarity_blur) {
        let mut lab = rec2020_to_oklab(rgb);
        lab[0] = detail::apply_clarity(lab[0], b, c);
        rgb = oklab_to_rec2020(lab);
    }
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
    rgb
}

/// Lượt cuối của một pixel: sharpen (cần L đã làm mờ `sharpen_blur`) rồi biến đổi đầu ra (sRGB mã hóa, cắt về [0,1]).
pub fn pixel_post(p: &Prepared, mid_rgb: Vec3, sharpen_blur: Option<f64>) -> [f64; 3] {
    let mut rgb = mid_rgb;
    // 8b. sharpen: chỉ kênh L của Oklab
    if let (Some(sh), Some(b)) = (&p.sharpen, sharpen_blur) {
        let mut lab = rec2020_to_oklab(rgb);
        lab[0] = detail::apply_sharpen(lab[0], b, sh.amount, sh.masking);
        rgb = oklab_to_rec2020(lab);
    }
    // 9. biến đổi đầu ra: sang sRGB, mã hóa, cắt
    let s = mat_vec(&rec2020_to_srgb(), &rgb);
    [srgb_encode(s[0]).clamp(0.0, 1.0), srgb_encode(s[1]).clamp(0.0, 1.0), srgb_encode(s[2]).clamp(0.0, 1.0)]
}

fn l_plane(px: &[Vec3]) -> Vec<f64> {
    px.iter().map(|c| rec2020_to_oklab(*c)[0]).collect()
}

/// Render cả ảnh theo các lượt: tiền xử lý, (blur L và) giữa, (blur L và) cuối. `gamut_map` = false chỉ để so sánh cắt từng kênh cũ.
pub fn render_image_impl(p: &Prepared, image: &ImageBuf, opts: RenderOpts, gamut_map: bool) -> ImageBuf {
    let (w, h) = (image.width as usize, image.height as usize);
    let long_edge = w.max(h) as f64;
    let a: Vec<Vec3> = if let Some(dn) = &p.denoise {
        // 2b. khử nhiễu trên Oklab của ảnh sau cân bằng trắng và phơi sáng, rồi vùng tông và các phép sau
        let lab: Vec<Vec3> = (0..w * h).map(|i| rec2020_to_oklab(pixel_base(p, image.pixel((i % w) as u32, (i / w) as u32)))).collect();
        denoise::denoise_lab(&lab, w, h, dn.luma, dn.chroma).iter().map(|l| pixel_tone(p, oklab_to_rec2020(*l))).collect()
    } else {
        (0..w * h).map(|i| pixel_pre(p, image.pixel((i % w) as u32, (i / w) as u32))).collect()
    };
    let blur1 = p.clarity.map(|_| detail::gaussian_blur(&l_plane(&a), w, h, detail::clarity_sigma(long_edge)));
    let c: Vec<Vec3> = (0..w * h).map(|i| pixel_mid(p, a[i], blur1.as_ref().map(|b| b[i]), gamut_map)).collect();
    let blur2 = p.sharpen.map(|sh| detail::gaussian_blur(&l_plane(&c), w, h, detail::sharpen_sigma(sh.radius, opts.scale)));
    let mut out = ImageBuf::zeros(image.width, image.height);
    for i in 0..w * h {
        let o = pixel_post(p, c[i], blur2.as_ref().map(|b| b[i]));
        out.set_pixel((i % w) as u32, (i / w) as u32, [o[0] as f32, o[1] as f32, o[2] as f32]);
    }
    out
}

/// Render cả ảnh với tùy chọn (hệ số `scale`).
pub fn render_with(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, opts: RenderOpts) -> Result<ImageBuf, String> {
    let prep = prepare(recipe, lut)?;
    Ok(render_image_impl(&prep, image, opts, true))
}

/// Render cả vùng (x, y, w, h) của ảnh với tùy chọn; kết quả là phần cắt của ảnh nguyên (định nghĩa của phép có hàng xóm).
#[allow(clippy::too_many_arguments)]
pub fn render_region_with(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32, opts: RenderOpts) -> Result<ImageBuf, String> {
    if x + w > image.width || y + h > image.height {
        return Err(format!("vùng ({x},{y},{w},{h}) vượt ảnh {}x{}", image.width, image.height));
    }
    let full = render_with(recipe, lut, image, opts)?;
    let mut out = ImageBuf::zeros(w, h);
    for j in 0..h {
        for i in 0..w {
            out.set_pixel(i, j, full.pixel(x + i, y + j));
        }
    }
    Ok(out)
}

/// Render cả vùng (x, y, w, h) của ảnh; đầu ra là ImageBuf kích thước (w, h) với sRGB mã hóa.
pub fn render_region(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> Result<ImageBuf, String> {
    render_region_with(recipe, lut, image, x, y, w, h, RenderOpts::default())
}

/// Như `render` nhưng dùng cắt từng kênh thay gamut mapping (chỉ để so sánh trong gói ảnh duyệt).
pub fn render_old_clip(recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
    let prep = prepare(recipe, lut)?;
    Ok(render_image_impl(&prep, image, RenderOpts::default(), false))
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

    fn pattern(w: u32, h: u32) -> ImageBuf {
        let mut data = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let u = x as f32 / w as f32;
                let v = y as f32 / h as f32;
                let edge = if x > w / 2 { 0.25 } else { 0.0 };
                data.extend_from_slice(&[0.05 + 0.1 * (6.0 * u).sin().abs() + edge, 0.08 + 0.1 * v + edge, 0.06 + 0.05 * ((u + v) * 9.0).cos().abs() + edge]);
            }
        }
        ImageBuf::new(w, h, data).unwrap()
    }

    #[test]
    fn zero_detail_recipes_are_bit_identical_to_plain() {
        let img = pattern(40, 30);
        let plain = render(&r("{}"), None, &img).unwrap();
        let zero = render(&r(r#"{"detail":{"clarity":0,"sharpen":{"amount":0,"radius":2.5,"masking":80}}}"#), None, &img).unwrap();
        assert_eq!(plain.data, zero.data);
    }

    #[test]
    fn flat_image_is_unchanged_by_clarity_and_sharpen() {
        let img = ImageBuf::new(20, 12, vec![0.18; 20 * 12 * 3]).unwrap();
        let plain = render(&r("{}"), None, &img).unwrap();
        let d = render(&r(r#"{"detail":{"clarity":100,"sharpen":{"amount":150,"radius":3,"masking":0}}}"#), None, &img).unwrap();
        for i in 0..plain.data.len() {
            assert!((plain.data[i] - d.data[i]).abs() < 1e-6, "i={i}");
        }
    }

    #[test]
    fn sharpen_and_clarity_increase_local_contrast_across_an_edge() {
        let img = pattern(64, 32);
        let plain = render(&r("{}"), None, &img).unwrap();
        let sharp = render(&r(r#"{"detail":{"sharpen":{"amount":150,"radius":2,"masking":0}}}"#), None, &img).unwrap();
        let clar = render(&r(r#"{"detail":{"clarity":100}}"#), None, &img).unwrap();
        let (x0, y) = (32, 10);
        let jump = |o: &ImageBuf| (o.pixel(x0 + 1, y)[1] - o.pixel(x0 - 1, y)[1]).abs();
        assert!(jump(&sharp) > jump(&plain), "{} vs {}", jump(&sharp), jump(&plain));
        assert!(jump(&clar) > jump(&plain), "{} vs {}", jump(&clar), jump(&plain));
        let neg = render(&r(r#"{"detail":{"clarity":-100}}"#), None, &img).unwrap();
        assert!(jump(&neg) < jump(&plain), "{} vs {}", jump(&neg), jump(&plain));
    }

    #[test]
    fn region_render_with_detail_is_the_slice_of_the_whole_image_render() {
        let img = pattern(48, 36);
        let rc = r(r#"{"detail":{"clarity":60,"sharpen":{"amount":80,"radius":1.5,"masking":20}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 10, 7, 20, 13).unwrap();
        for j in 0..13 {
            for i in 0..20 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 10, j + 7));
            }
        }
    }

    #[test]
    fn scale_makes_a_downscaled_render_close_to_the_downscaled_full_render() {
        // ảnh đầy đủ 128x96 và bản thu nhỏ một nửa bằng trung bình khối 2x2 (trong ánh sáng tuyến tính)
        let big = pattern(128, 96);
        let mut small_data = Vec::new();
        for y in 0..48 {
            for x in 0..64 {
                for c in 0..3 {
                    let mut s = 0.0;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        s += big.pixel(2 * x + dx, 2 * y + dy)[c];
                    }
                    small_data.push(s / 4.0);
                }
            }
        }
        let small = ImageBuf::new(64, 48, small_data).unwrap();
        let rc = r(r#"{"detail":{"sharpen":{"amount":100,"radius":2,"masking":0}}}"#);
        let full_out = render(&rc, None, &big).unwrap();
        let right = render_with(&rc, None, &small, RenderOpts { scale: 0.5 }).unwrap();
        let wrong = render_with(&rc, None, &small, RenderOpts { scale: 1.0 }).unwrap();
        let err = |small_out: &ImageBuf| -> f64 {
            let mut sum = 0.0;
            for y in 0..48 {
                for x in 0..64 {
                    for c in 0..3 {
                        let mut s = 0.0;
                        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            s += full_out.pixel(2 * x + dx, 2 * y + dy)[c] as f64;
                        }
                        sum += (s / 4.0 - small_out.pixel(x, y)[c] as f64).abs();
                    }
                }
            }
            sum / (64.0 * 48.0 * 3.0)
        };
        let (er, ew) = (err(&right), err(&wrong));
        println!("sai khác trung bình khi thu nhỏ: scale đúng {er:.6}, scale sai {ew:.6}");
        assert!(er < ew, "{er} {ew}");
    }

    #[test]
    fn zero_denoise_recipes_are_bit_identical_to_plain() {
        let img = pattern(40, 30);
        let plain = render(&r("{}"), None, &img).unwrap();
        let zero = render(&r(r#"{"detail":{"denoise":{"luma":0,"chroma":0}}}"#), None, &img).unwrap();
        assert_eq!(plain.data, zero.data);
    }

    #[test]
    fn denoise_happens_before_the_tone_ops_and_matches_manual_composition() {
        // khử nhiễu rồi vùng tông: kết quả của pipeline phải bằng ghép tay base -> Lab -> khử nhiễu -> tone -> sau
        let img = crate::testutil::denoise_image(24, 20);
        let rc = r(r#"{"base":{"exposure":1},"tone":{"shadows":40},"detail":{"denoise":{"luma":50,"chroma":50}}}"#);
        let prep = prepare(&rc, None).unwrap();
        let (w, h) = (24usize, 20usize);
        let lab: Vec<Vec3> = (0..w * h).map(|i| rec2020_to_oklab(pixel_base(&prep, img.pixel((i % w) as u32, (i / w) as u32)))).collect();
        let den = denoise::denoise_lab(&lab, w, h, 0.5, 0.5);
        let out = render(&rc, None, &img).unwrap();
        for i in 0..w * h {
            let tone = pixel_tone(&prep, oklab_to_rec2020(den[i]));
            let mid = pixel_mid(&prep, tone, None, true);
            let o = pixel_post(&prep, mid, None);
            let p = out.pixel((i % w) as u32, (i / w) as u32);
            for c in 0..3 {
                assert_eq!(p[c], o[c] as f32, "i={i} c={c}");
            }
        }
        // và thật sự khác ảnh không khử nhiễu
        let plain = render(&r(r#"{"base":{"exposure":1},"tone":{"shadows":40}}"#), None, &img).unwrap();
        assert_ne!(plain.data, out.data);
    }

    #[test]
    fn region_render_with_denoise_is_the_slice_of_the_whole_image_render() {
        let img = crate::testutil::denoise_image(40, 30);
        let rc = r(r#"{"detail":{"clarity":40,"sharpen":{"amount":60,"radius":1,"masking":20},"denoise":{"luma":40,"chroma":40}}}"#);
        let full = render(&rc, None, &img).unwrap();
        let part = render_region(&rc, None, &img, 9, 6, 17, 11).unwrap();
        for j in 0..11 {
            for i in 0..17 {
                assert_eq!(part.pixel(i, j), full.pixel(i + 9, j + 6));
            }
        }
    }

    #[test]
    fn lut_required_when_recipe_has_lut() {
        let img = ImageBuf::new(1, 1, vec![0.1, 0.1, 0.1]).unwrap();
        assert!(render(&r(r#"{"lut":{"id":"x"}}"#), None, &img).is_err());
    }
}
````

- [ ] **Bước 5: Thay `crates/edp-engine/src/testutil.rs`** (thêm `denoise_image`, `denoise_cases`, `denoise_golden_image`; `cases()` KHÔNG đổi).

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

/// Ảnh có chi tiết để thử clarity và sharpen: nền mượt, các ô sọc vuông (cạnh bậc), nhiễu nhỏ cố định hạt giống; mọi kênh
/// trong khoảng 0,02 đến 0,75 (linear Rec.2020).
pub fn detail_image(w: u32, h: u32) -> ImageBuf {
    let mut g = Lcg(77);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32, y as f32);
            let base = 0.18 + 0.08 * (u * 0.05).sin() + 0.06 * (v * 0.07).cos();
            let block = if ((x / 16) + (y / 16)) % 2 == 0 { 0.18 } else { 0.0 };
            let n = 0.02 * (g.next_f32() - 0.5);
            img.set_pixel(x, y, [base + block + n, 0.9 * base + 0.5 * block + 0.01 * (u * 0.02).sin() + n, 0.7 * base + 0.8 * block + 0.05 + n]);
        }
    }
    img
}

/// Các ca thử clarity và sharpen: (tên, Recipe, scale của lần render). Dùng với ảnh đủ lớn (từ 320 px) để nhân Gaussian có nhiều tap.
pub fn detail_cases() -> Vec<(String, Recipe, f64)> {
    let list: Vec<(&str, &str, f64)> = vec![
        ("clarity_p100", r#"{"detail":{"clarity":100}}"#, 1.0),
        ("clarity_m100", r#"{"detail":{"clarity":-100}}"#, 1.0),
        ("clarity_p50", r#"{"detail":{"clarity":50}}"#, 1.0),
        ("sharpen_a100_r1", r#"{"detail":{"sharpen":{"amount":100,"radius":1,"masking":0}}}"#, 1.0),
        ("sharpen_a150_r3", r#"{"detail":{"sharpen":{"amount":150,"radius":3,"masking":0}}}"#, 1.0),
        ("sharpen_a100_r0_5", r#"{"detail":{"sharpen":{"amount":100,"radius":0.5,"masking":0}}}"#, 1.0),
        ("sharpen_a100_mask60", r#"{"detail":{"sharpen":{"amount":100,"radius":1.5,"masking":60}}}"#, 1.0),
        ("sharpen_scale_half", r#"{"detail":{"sharpen":{"amount":100,"radius":2,"masking":20}}}"#, 0.5),
        ("clarity_sharpen", r#"{"detail":{"clarity":60,"sharpen":{"amount":80,"radius":1.5,"masking":30}}}"#, 1.0),
        (
            "all_b3",
            r#"{"base":{"exposure":0.4,"wb":{"mode":"manual","kelvin":5000,"tint":10}},"tone":{"contrast":20,"shadows":30,"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}},"color":{"saturation":20,"vibrance":30,"hsl":{"orange":{"sat":-20}},"grade":{"shadows":{"hue":220,"sat":30},"blending":60}},"detail":{"clarity":-40,"sharpen":{"amount":120,"radius":1,"masking":25}},"lut":{"id":"warm","intensity":50}}"#,
            1.0,
        ),
    ];
    list.into_iter()
        .map(|(n, j, sc)| {
            let r = Recipe::from_json(j).unwrap_or_else(|e| panic!("ca {n}: {e}"));
            (n.to_string(), r, sc)
        })
        .collect()
}

/// Ảnh nhiễu để thử khử nhiễu: nền mượt, ô vuông 24 px (cạnh bậc cả sáng lẫn màu), nhiễu độc lập từng kênh ±0,03 (có cả nhiễu
/// màu), hạt giống cố định; mọi kênh trong khoảng khoảng 0,02 đến 0,8 (linear Rec.2020).
pub fn denoise_image(w: u32, h: u32) -> ImageBuf {
    let mut g = Lcg(2027);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32, y as f32);
            let base = 0.2 + 0.06 * (u * 0.04).sin() + 0.05 * (v * 0.06).cos();
            let block = if ((x / 24) + (y / 24)) % 2 == 0 { 0.2 } else { 0.0 };
            let tint = if (x / 24) % 3 == 0 { [0.0, 0.08, -0.04] } else { [0.05, -0.03, 0.0] };
            let mut px = [0.0f32; 3];
            for c in 0..3 {
                let n = 0.06 * (g.next_f32() - 0.5);
                px[c] = (base * [1.0, 0.9, 0.75][c] + block * [1.0, 0.7, 0.6][c] + tint[c] + 0.05 + n).max(0.01);
            }
            img.set_pixel(x, y, px);
        }
    }
    img
}

/// Các ca thử khử nhiễu: (tên, Recipe). Dùng với `denoise_image` (từ 96 px).
pub fn denoise_cases() -> Vec<(String, Recipe)> {
    let list: Vec<(&str, &str)> = vec![
        ("dn_luma_100", r#"{"detail":{"denoise":{"luma":100}}}"#),
        ("dn_luma_30", r#"{"detail":{"denoise":{"luma":30}}}"#),
        ("dn_chroma_100", r#"{"detail":{"denoise":{"chroma":100}}}"#),
        ("dn_chroma_40", r#"{"detail":{"denoise":{"chroma":40}}}"#),
        ("dn_both_50", r#"{"detail":{"denoise":{"luma":50,"chroma":50}}}"#),
        ("dn_exposure_zones", r#"{"base":{"exposure":1},"tone":{"shadows":40,"contrast":20},"detail":{"denoise":{"luma":40,"chroma":30}}}"#),
        ("dn_theme_detail", r#"{"detail":{"clarity":30,"sharpen":{"amount":60,"radius":1,"masking":20},"denoise":{"luma":15,"chroma":25}}}"#),
        (
            "dn_all_b3b",
            r#"{"base":{"exposure":0.4,"wb":{"mode":"manual","kelvin":5000,"tint":10}},"tone":{"contrast":20,"shadows":30,"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}},"color":{"saturation":20,"vibrance":30,"hsl":{"orange":{"sat":-20}},"grade":{"shadows":{"hue":220,"sat":30},"blending":60}},"detail":{"clarity":-40,"sharpen":{"amount":120,"radius":1,"masking":25},"denoise":{"luma":60,"chroma":70}},"lut":{"id":"warm","intensity":50}}"#,
        ),
    ];
    list.into_iter()
        .map(|(n, j)| {
            let r = Recipe::from_json(j).unwrap_or_else(|e| panic!("ca {n}: {e}"));
            (n.to_string(), r)
        })
        .collect()
}

/// Ảnh golden cho ca khử nhiễu (nhỏ, gọn): `denoise_image(64, 48)`, tên `DENOISE_GOLDEN_NAME`.
pub fn denoise_golden_image() -> ImageBuf {
    denoise_image(64, 48)
}

pub const DENOISE_GOLDEN_NAME: &str = "denoise64";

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

/// Mọi ca thử: Recipe của GĐ1a, ca của GĐ1b1, ca màu của GĐ1b2 và ca clarity, sharpen của GĐ1b3a (chỉ ca có scale 1). Ca khử nhiễu (GĐ1b3b) KHÔNG nằm ở đây mà ở `denoise_cases()` trên ảnh `denoise_golden_image()`: `cases()` chạy trên cả ảnh HDR ngoài gam, nơi gamut mapping GPU (bước Halley đơn của tác giả) và bản tham chiếu chia đôi lệch nhau gần cusp xanh dương (xem docs/gd1/GD1b3b-results.md, mục Phát hiện). (Từ GĐ1b2 không còn hậu tố `_A`/`_B`: phương án B đã xóa; ca `curve_s_A`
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
    for (name, recipe, scale) in detail_cases() {
        if scale == 1.0 {
            out.push(Case { name, recipe });
        }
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
        assert!(cs.iter().any(|c| c.name == "clarity_sharpen") && cs.iter().any(|c| c.name == "all_b3") && !cs.iter().any(|c| c.name == "sharpen_scale_half"));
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
    fn detail_image_and_cases_are_valid() {
        let img = detail_image(64, 48);
        assert!(img.data.iter().all(|v| (0.0..0.8).contains(v)));
        assert_ne!(img.pixel(3, 3), img.pixel(20, 3));
        let cs = detail_cases();
        assert!(cs.len() >= 10 && cs.iter().any(|c| c.0 == "all_b3") && cs.iter().any(|c| c.2 != 1.0));
        for (_, r, _) in &cs {
            if r.lut.is_some() {
                assert!(lut_for(r).is_some());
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

- [ ] **Bước 6: Test.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-core -p edp-engine --lib --release -j 2 -- --test-threads=1 --nocapture 2>&1 | grep -E "test result|FAILED|panicked|^warning|^error|RMS|cạnh bậc|a sát cạnh"
```

Kỳ vọng: `edp-core` `17 passed`; `edp-engine` lib `104 passed` (95 cũ cộng 6 test của `denoise.rs` và 3 test của `reference/mod.rs`), không cảnh báo. Số đo khi kiểm chứng (của controller, implementer tự ghi số của mình): RMS sai L so với ảnh sạch trước 0,01157 và luma 0,25 / 0,5 / 1,0 → 0,00382 / 0,00135 / 0,00119; cạnh bậc: bậc sát cạnh sau khử nhiễu 0,3014 (gốc 0,3); RMS a 0,01720 → 0,00164 và RMS b 0,01737 → 0,00190; a sát cạnh màu: chroma 0,5 → 0,0742 / −0,0744 và chroma 1,0 → 0,0340 / −0,0338.

- [ ] **Bước 7: Kiểm byte và báo cáo Task 1** (trạng thái; đầu ra Bước 6): controller chạy `gd1b3b_tool.py check 1`.


### Task 2: Lượt `Den`, non-local means GPU, halo, test song song và tile

**Spec:** mục 3.1, 3.3, 3.4, 4 (kiểm 0, test 9, so CPU). **Phụ thuộc:** Task 1. **Files:**
- Tạo: `crates/edp-engine/tests/b3b_parity.rs`
- Sửa (thay toàn bộ nội dung): `crates/edp-engine/src/shader.rs`, `crates/edp-engine/src/render.rs`

**Interfaces:**
- Consumes: `reference::{prepare, Prepared.denoise}`, `params::DN_*`, `testutil::{denoise_image, denoise_cases}`.
- Produces: `shader::{OpSig.denoise, Stage::Den, build_nlm}`; `Renderer` tự thêm lượt `Den` và non-local means khi `Prepared.denoise` là `Some` (các hàm công khai không đổi chữ ký).

- [ ] **Bước 1: Thay `crates/edp-engine/src/shader.rs`** (thêm `OpSig.denoise`, `Stage::Den`, `push_src_load`, `push_base_ops`, `build_nlm`, trường `rect0` trong `Params` WGSL, 2 test).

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
    /// Phép có hàng xóm (GĐ1b3a): clarity và sharpen. Khi có một trong hai, pipeline chia lượt (`Stage`).
    pub clarity: bool,
    pub sharpen: bool,
    /// Khử nhiễu (GĐ1b3b): thêm lượt `Den` và lượt non-local means trước các lượt còn lại; các lượt đó đọc `Lab` đã khử nhiễu.
    pub denoise: bool,
}

/// Lượt của pipeline. `Whole` là lượt hợp nhất duy nhất khi không có phép lân cận (giống hệt các giai đoạn trước).
/// Có phép lân cận thì: (chỉ khi khử nhiễu) `Den` -> non-local means -> `Pre` (chỉ khi clarity) -> làm mờ -> `Mid` -> (chỉ khi sharpen)
/// làm mờ -> `Post`. Khi có khử nhiễu, các lượt `Whole`, `Pre`, `Mid` đọc `Lab` đã khử nhiễu (đổi lại RGB) thay vì ảnh nguồn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stage {
    Whole,
    Den,
    Pre,
    Mid,
    Post,
}

impl OpSig {
    /// Chữ ký không có phép nào (chỉ biến đổi đầu ra).
    pub fn none() -> OpSig {
        OpSig { wb: false, exposure: false, zones: false, contrast: false, curve: false, lut: false, sat: false, vib: false, hsl: false, grade: false, clarity: false, sharpen: false, denoise: false }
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

/// Lượt hợp nhất (không có clarity và sharpen).
pub fn build(sig: OpSig) -> String {
    build_stage(sig, Stage::Whole)
}

/// Dựng WGSL cho một lượt.
pub fn build_stage(sig: OpSig, stage: Stage) -> String {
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
    s.push_str(&format!("const HSL_HUE_RANGE: f32 = {};\nconst HSL_LUM_GAIN: f32 = {};\nconst SAT_POS_GAIN: f32 = {};\n", f(HSL_HUE_RANGE), f(HSL_LUM_GAIN), f(SAT_POS_GAIN)));
    s.push_str(&format!(
        "const GRADE_BALANCE_RANGE: f32 = {};\nconst GRADE_SPREAD: f32 = {};\nconst GRADE_WIDTH_MIN: f32 = {};\nconst GRADE_WIDTH_MAX: f32 = {};\nconst GRADE_MAX_CHROMA: f32 = {};\nconst GRADE_LUM_RANGE: f32 = {};\n",
        f(GRADE_BALANCE_RANGE), f(GRADE_SPREAD), f(GRADE_WIDTH_MIN), f(GRADE_WIDTH_MAX), f(GRADE_MAX_CHROMA), f(GRADE_LUM_RANGE)
    ));
    let hc = HSL_CENTERS;
    s.push_str(&format!(
        "const HSL_CENTERS: array<f32, 8> = array<f32, 8>({}, {}, {}, {}, {}, {}, {}, {});\n",
        f(hc[0]), f(hc[1]), f(hc[2]), f(hc[3]), f(hc[4]), f(hc[5]), f(hc[6]), f(hc[7])
    ));
    s.push_str(&format!(
        "const CLARITY_DETAIL_LIMIT: f32 = {};\nconst CLARITY_GAIN: f32 = {};\nconst SHARPEN_MASK_THRESHOLD_MAX: f32 = {};\nconst SHARPEN_MASK_WIDTH: f32 = {};\n",
        f(CLARITY_DETAIL_LIMIT), f(CLARITY_GAIN), f(SHARPEN_MASK_THRESHOLD_MAX), f(SHARPEN_MASK_WIDTH)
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
    rect: vec4<u32>,     // vùng tính mở rộng (halo) x, y, w, h trong ảnh nguồn; các lượt trung gian chạy trên vùng này
    detail: vec4<f32>,   // x: clarity (slider / 100), y: amount sharpen (slider / 100), z: masking sharpen (0..1)
    rect0: vec4<u32>,    // vùng vào của lượt khử nhiễu (rect mở rộng thêm halo khử nhiễu) x, y, w, h trong ảnh nguồn
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba16float, write>;
@group(0) @binding(2) var<uniform> P: Params;
@group(0) @binding(3) var<storage, read> curve_tab: array<f32>;
@group(0) @binding(4) var<storage, read> lut_tab: array<f32>;
@group(0) @binding(5) var out_a: texture_storage_2d<rgba32float, write>;
@group(0) @binding(6) var out_l: texture_storage_2d<r32float, write>;
@group(0) @binding(7) var in_a: texture_2d<f32>;
@group(0) @binding(8) var in_b: texture_2d<f32>;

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
    // atan2(0, 0) không xác định trong WGSL (D3D12 cho giá trị không hợp lệ, Vulkan cho 0); giá trị đó lan ra qua các kết quả trung gian f32 và phép làm mờ
    if (a == 0.0 && b == 0.0) {
        return 0.0;
    }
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
    let l2 = lab.x * (1.0 + g * d.z * HSL_LUM_GAIN);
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
    // phép lân cận (GĐ1b3a): trọng số vùng tông giữa, clarity, mặt nạ và sharpen, theo từng giá trị L
    s.push_str(
        r#"
fn clarity_w(l: f32) -> f32 {
    return clamp(4.0 * l * (1.0 - l), 0.0, 1.0);
}

fn apply_clarity_l(l: f32, b: f32) -> f32 {
    let d = clamp(l - b, -CLARITY_DETAIL_LIMIT, CLARITY_DETAIL_LIMIT);
    return l + P.detail.x * CLARITY_GAIN * clarity_w(l) * d;
}

fn sharpen_mask(ad: f32) -> f32 {
    let m = P.detail.z;
    if (m <= 0.0) {
        return 1.0;
    }
    let lo = SHARPEN_MASK_THRESHOLD_MAX * m;
    return smoothstep(lo, lo + SHARPEN_MASK_WIDTH, ad);
}

fn apply_sharpen_l(l: f32, b: f32) -> f32 {
    let d = l - b;
    return l + P.detail.y * d * sharpen_mask(abs(d));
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
    s.push_str("\n@compute @workgroup_size(8, 8, 1)\nfn main(@builtin(global_invocation_id) gid: vec3<u32>) {\n");
    let gi = "    let gi = vec2<i32>(i32(gid.x), i32(gid.y));\n";
    match stage {
        Stage::Whole => {
            s.push_str("    if (gid.x >= P.region.z || gid.y >= P.region.w) {\n        return;\n    }\n");
            s.push_str(gi);
            push_src_load(&mut s, sig, "P.region");
            push_pre_ops(&mut s, sig);
            push_mid_ops(&mut s, sig);
            push_output_store(&mut s);
        }
        Stage::Den => {
            s.push_str("    if (gid.x >= P.rect0.z || gid.y >= P.rect0.w) {\n        return;\n    }\n");
            s.push_str(gi);
            s.push_str("    let px = vec2<i32>(i32(P.rect0.x + gid.x), i32(P.rect0.y + gid.y));\n    var rgb = textureLoad(src, px, 0).rgb;\n");
            push_base_ops(&mut s, sig);
            s.push_str("    textureStore(out_a, gi, vec4<f32>(to_oklab(rgb), 1.0));\n");
        }
        Stage::Pre => {
            s.push_str("    if (gid.x >= P.rect.z || gid.y >= P.rect.w) {\n        return;\n    }\n");
            s.push_str(gi);
            push_src_load(&mut s, sig, "P.rect");
            push_pre_ops(&mut s, sig);
            s.push_str("    textureStore(out_a, gi, vec4<f32>(rgb, 1.0));\n    textureStore(out_l, gi, vec4<f32>(to_oklab(rgb).x, 0.0, 0.0, 0.0));\n");
        }
        Stage::Mid => {
            let inter = sig.sharpen;
            if inter {
                s.push_str("    if (gid.x >= P.rect.z || gid.y >= P.rect.w) {\n        return;\n    }\n");
            } else {
                s.push_str("    if (gid.x >= P.region.z || gid.y >= P.region.w) {\n        return;\n    }\n");
            }
            s.push_str(gi);
            if sig.clarity {
                if inter {
                    s.push_str("    let q = gi;\n");
                } else {
                    s.push_str("    let q = vec2<i32>(i32(gid.x + P.region.x - P.rect.x), i32(gid.y + P.region.y - P.rect.y));\n");
                }
                s.push_str("    var rgb = textureLoad(in_a, q, 0).rgb;\n    let bl = textureLoad(in_b, q, 0).r;\n");
                s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = apply_clarity_l(lab.x, bl);\n        rgb = from_oklab(lab);\n    }\n");
            } else {
                push_src_load(&mut s, sig, "P.rect");
                push_pre_ops(&mut s, sig);
            }
            push_mid_ops(&mut s, sig);
            if inter {
                s.push_str("    textureStore(out_a, gi, vec4<f32>(rgb, 1.0));\n    textureStore(out_l, gi, vec4<f32>(to_oklab(rgb).x, 0.0, 0.0, 0.0));\n");
            } else {
                push_output_store(&mut s);
            }
        }
        Stage::Post => {
            s.push_str("    if (gid.x >= P.region.z || gid.y >= P.region.w) {\n        return;\n    }\n");
            s.push_str(gi);
            s.push_str("    let q = vec2<i32>(i32(gid.x + P.region.x - P.rect.x), i32(gid.y + P.region.y - P.rect.y));\n");
            s.push_str("    var rgb = textureLoad(in_a, q, 0).rgb;\n    let bl = textureLoad(in_b, q, 0).r;\n");
            s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = apply_sharpen_l(lab.x, bl);\n        rgb = from_oklab(lab);\n    }\n");
            push_output_store(&mut s);
        }
    }
    s.push_str("}\n");
    s
}

/// Đọc pixel nguồn của lượt `Whole`, `Pre`, `Mid`: không khử nhiễu thì từ ảnh nguồn tại `origin` + gid; có khử nhiễu thì từ `Lab`
/// đã khử nhiễu (cùng kích thước với vùng tính của lượt, nên toạ độ là gid), đổi lại RGB tuyến tính.
fn push_src_load(s: &mut String, sig: OpSig, origin: &str) {
    if sig.denoise {
        s.push_str("    var rgb = from_oklab(textureLoad(src, gi, 0).xyz);\n");
    } else {
        s.push_str(&format!("    let px = vec2<i32>(i32({origin}.x + gid.x), i32({origin}.y + gid.y));\n    var rgb = textureLoad(src, px, 0).rgb;\n"));
    }
}

/// Cân bằng trắng và phơi sáng.
fn push_base_ops(s: &mut String, sig: OpSig) {
    if sig.wb {
        s.push_str("    rgb = mulm(P.wb0.xyz, P.wb1.xyz, P.wb2.xyz, rgb);\n");
    }
    if sig.exposure {
        s.push_str("    rgb = rgb * exp2(P.exposure);\n");
    }
}

/// Cân bằng trắng, phơi sáng (trừ khi đã làm ở lượt `Den`), vùng tông, contrast và đường cong (các phép từng pixel trước clarity).
fn push_pre_ops(s: &mut String, sig: OpSig) {
    if !sig.denoise {
        push_base_ops(s, sig);
    }
    if sig.zones {
        s.push_str("    rgb = rgb * exp2(zone_ev(dot(Y_ROW, rgb)));\n");
    }
    if sig.contrast || sig.curve {
        s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = tone_value(lab.x);\n        rgb = from_oklab(lab);\n    }\n");
    }
}

/// Phép màu, gamut mapping và LUT (các phép từng pixel sau clarity).
fn push_mid_ops(s: &mut String, sig: OpSig) {
    if sig.sat || sig.vib || sig.hsl || sig.grade {
        s.push_str("    {\n        var lab = to_oklab(rgb);\n");
        if sig.sat {
            s.push_str("        let ks = select(1.0 + P.color.x, 1.0 + SAT_POS_GAIN * P.color.x, P.color.x > 0.0);\n        lab = vec3<f32>(lab.x, lab.y * ks, lab.z * ks);\n");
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
}

/// Biến đổi đầu ra (sang sRGB, mã hóa, cắt) và ghi vào `dst`.
fn push_output_store(s: &mut String) {
    s.push_str(
        r#"    let so = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    let oc = clamp(vec3<f32>(srgb_encode(so.x), srgb_encode(so.y), srgb_encode(so.z)), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst, gi, vec4<f32>(oc, 1.0));
"#,
    );
}

/// Lượt làm mờ Gaussian tách trục trên một mặt phẳng r32float (spec GĐ1b3a mục 3.3): kẹp biên, chuẩn hóa chia tổng trọng số,
/// thứ tự cộng cố định (i tăng dần) để tile và ảnh nguyên giống từng bit.
pub fn build_blur() -> String {
    r#"
struct BlurParams {
    size: vec2<u32>,
    radius: u32,
    axis: u32,       // 0: ngang, 1: dọc
    sigma: f32,
    pad0: f32,
    pad1: f32,
    pad2: f32,
};

@group(0) @binding(0) var bin: texture_2d<f32>;
@group(0) @binding(1) var bout: texture_storage_2d<r32float, write>;
@group(0) @binding(2) var<uniform> BP: BlurParams;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= BP.size.x || gid.y >= BP.size.y) {
        return;
    }
    let r = i32(BP.radius);
    let inv2s2 = 1.0 / (2.0 * BP.sigma * BP.sigma);
    let maxc = vec2<i32>(i32(BP.size.x) - 1, i32(BP.size.y) - 1);
    var sum = 0.0;
    var wsum = 0.0;
    for (var i = -r; i <= r; i = i + 1) {
        let w = exp(-f32(i * i) * inv2s2);
        var p = vec2<i32>(i32(gid.x), i32(gid.y));
        if (BP.axis == 0u) {
            p.x = clamp(p.x + i, 0, maxc.x);
        } else {
            p.y = clamp(p.y + i, 0, maxc.y);
        }
        sum = sum + w * textureLoad(bin, p, 0).r;
        wsum = wsum + w;
    }
    textureStore(bout, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(sum / wsum, 0.0, 0.0, 0.0));
}
"#
    .to_string()
}

/// Lượt non-local means (spec GĐ1b3b mục 3.3): đọc `Lab` (RGBA f32) của vùng vào, ghi `Lab` đã khử nhiễu của vùng ra (nhỏ hơn mỗi
/// phía DN_SEARCH_R + DN_PATCH_R trừ khi chạm biên ảnh). Toạ độ đọc kẹp về biên vùng vào (trùng biên ảnh ở nơi cần kẹp).
pub fn build_nlm() -> String {
    let (rs, rp) = (DN_SEARCH_R as i32, DN_PATCH_R as i32);
    let side = 2 * rp + 1;
    format!(
        r#"
const RS: i32 = {rs};
const RP: i32 = {rp};
const SIDE: i32 = {side};

struct NlmParams {{
    size: vec2<u32>,    // kích thước vùng ra
    size0: vec2<u32>,   // kích thước vùng vào
    off: vec2<u32>,     // toạ độ góc vùng ra trong vùng vào
    flags: vec2<u32>,   // x: khử luma, y: khử chroma
    h: vec2<f32>,       // h_L, h_C
    pad: vec2<f32>,
}};

@group(0) @binding(0) var nin: texture_2d<f32>;
@group(0) @binding(1) var nout: texture_storage_2d<rgba32float, write>;
@group(0) @binding(2) var<uniform> NP: NlmParams;

fn ld(p: vec2<i32>, maxc: vec2<i32>) -> vec3<f32> {{
    return textureLoad(nin, clamp(p, vec2<i32>(0, 0), maxc), 0).xyz;
}}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {{
    if (gid.x >= NP.size.x || gid.y >= NP.size.y) {{
        return;
    }}
    let maxc = vec2<i32>(i32(NP.size0.x) - 1, i32(NP.size0.y) - 1);
    let p = vec2<i32>(i32(gid.x + NP.off.x), i32(gid.y + NP.off.y));
    var pp: array<vec3<f32>, {n}>;
    for (var j = 0; j < SIDE; j = j + 1) {{
        for (var i = 0; i < SIDE; i = i + 1) {{
            pp[j * SIDE + i] = ld(p + vec2<i32>(i - RP, j - RP), maxc);
        }}
    }}
    let inv_n = 1.0 / {n}.0;
    let hl2 = NP.h.x * NP.h.x;
    let hc2 = NP.h.y * NP.h.y;
    var swl = 0.0;
    var sl = 0.0;
    var swc = 0.0;
    var sa = 0.0;
    var sb = 0.0;
    for (var oy = -RS; oy <= RS; oy = oy + 1) {{
        for (var ox = -RS; ox <= RS; ox = ox + 1) {{
            var dl = 0.0;
            var dc = 0.0;
            for (var j = 0; j < SIDE; j = j + 1) {{
                for (var i = 0; i < SIDE; i = i + 1) {{
                    let e = pp[j * SIDE + i] - ld(p + vec2<i32>(ox + i - RP, oy + j - RP), maxc);
                    dl = dl + e.x * e.x;
                    dc = dc + e.y * e.y + e.z * e.z;
                }}
            }}
            dl = dl * inv_n;
            dc = dc * inv_n;
            let c = ld(p + vec2<i32>(ox, oy), maxc);
            if (NP.flags.x != 0u) {{
                let wt = exp(-dl / hl2);
                swl = swl + wt;
                sl = sl + wt * c.x;
            }}
            if (NP.flags.y != 0u) {{
                let wt = exp(-(dl + dc) / hc2);
                swc = swc + wt;
                sa = sa + wt * c.y;
                sb = sb + wt * c.z;
            }}
        }}
    }}
    var o = ld(p, maxc);
    if (NP.flags.x != 0u) {{
        o.x = sl / swl;
    }}
    if (NP.flags.y != 0u) {{
        o.y = sa / swc;
        o.z = sb / swc;
    }}
    textureStore(nout, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(o, 1.0));
}}
"#,
        n = side * side
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_only_requested_ops() {
        let none = build(OpSig::none());
        assert!(!none.contains("exp2(P.exposure)") && !none.contains("tone_value(lab.x)") && !none.contains("lut_tetra(enc)"));
        assert!(!none.contains("mulm(P.wb0") && !none.contains("zone_ev(dot"));
        let all = build(OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true, clarity: false, sharpen: false, denoise: false });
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
    fn whole_stage_has_no_neighbor_code_paths_executed() {
        let w = build(OpSig::none());
        assert!(!w.contains("apply_clarity_l(lab.x") && !w.contains("apply_sharpen_l(lab.x") && !w.contains("textureStore(out_a"));
    }

    #[test]
    fn stages_split_the_ops_in_spec_order() {
        let all = OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true, clarity: true, sharpen: true, denoise: false };
        let pre = build_stage(all, Stage::Pre);
        assert!(pre.contains("textureStore(out_a") && pre.contains("textureStore(out_l") && pre.contains("tone_value(lab.x)"));
        assert!(!pre.contains("apply_clarity_l(lab.x") && !pre.contains("rgb = gamut_map(rgb)"));
        let mid = build_stage(all, Stage::Mid);
        let (c, col, g, l) = (mid.find("apply_clarity_l(lab.x").unwrap(), mid.find("lab = apply_hsl(lab)").unwrap(), mid.find("rgb = gamut_map(rgb)").unwrap(), mid.find("lut_tetra(enc)").unwrap());
        assert!(c < col && col < g && g < l, "clarity trước phép màu, gamut mapping, LUT");
        assert!(!mid.contains("mulm(P.wb0") && mid.contains("textureStore(out_a") && !mid.contains("textureStore(dst"));
        let post = build_stage(all, Stage::Post);
        assert!(post.contains("apply_sharpen_l(lab.x") && post.contains("textureStore(dst") && !post.contains("rgb = gamut_map(rgb)"));
        // chỉ sharpen: Mid chạy cả các phép tiền xử lý từ ảnh nguồn; chỉ clarity: Mid ghi thẳng đầu ra
        let only_sharp = OpSig { wb: true, sharpen: true, ..OpSig::none() };
        let m2 = build_stage(only_sharp, Stage::Mid);
        assert!(m2.contains("mulm(P.wb0") && m2.contains("textureLoad(src") && !m2.contains("apply_clarity_l(lab.x") && m2.contains("textureStore(out_a"));
        let only_clar = OpSig { clarity: true, ..OpSig::none() };
        let m3 = build_stage(only_clar, Stage::Mid);
        assert!(m3.contains("apply_clarity_l(lab.x") && m3.contains("textureStore(dst") && !m3.contains("textureStore(out_a"));
    }

    #[test]
    fn blur_shader_has_the_documented_loop() {
        let b = build_blur();
        assert!(b.contains("exp(-f32(i * i) * inv2s2)") && b.contains("sum / wsum") && b.contains("clamp(p.x + i, 0, maxc.x)"));
    }

    #[test]
    fn matrices_and_parameters_are_printed_as_f32_literals() {
        let s = build(OpSig::none());
        assert!(s.contains("const M_2020_SRGB_R0: vec3<f32> = vec3<f32>("));
        assert!(s.contains("const SH_LO: f32 = -5.0;") && s.contains("const MID_GRAY: f32 = 0.18;"));
        assert!(!s.contains("NaN") && !s.contains("inf"));
    }
    #[test]
    fn denoise_stages_move_base_ops_to_den_and_read_lab() {
        let sig = OpSig { wb: true, exposure: true, zones: true, denoise: true, ..OpSig::none() };
        let den = build_stage(sig, Stage::Den);
        assert!(den.contains("P.rect0") && den.contains("mulm(P.wb0") && den.contains("exp2(P.exposure)") && den.contains("textureStore(out_a, gi, vec4<f32>(to_oklab(rgb), 1.0))"));
        assert!(!den.contains("zone_ev(dot"));
        let whole = build_stage(sig, Stage::Whole);
        assert!(whole.contains("from_oklab(textureLoad(src, gi, 0).xyz)") && whole.contains("zone_ev(dot"));
        assert!(!whole.contains("mulm(P.wb0") && !whole.contains("exp2(P.exposure)"));
        let plain = build_stage(OpSig { wb: true, exposure: true, ..OpSig::none() }, Stage::Whole);
        assert!(plain.contains("mulm(P.wb0") && plain.contains("textureLoad(src, px, 0)") && !plain.contains("from_oklab(textureLoad(src, gi"));
    }

    #[test]
    fn nlm_shader_uses_the_parameter_constants() {
        let w = build_nlm();
        assert!(w.contains(&format!("const RS: i32 = {DN_SEARCH_R};")) && w.contains(&format!("const RP: i32 = {DN_PATCH_R};")));
        assert!(w.contains("array<vec3<f32>, 25>") && w.contains("exp(-(dl + dc) / hc2)") && w.contains("exp(-dl / hl2)"));
    }
}
````

- [ ] **Bước 2: Thay `crates/edp-engine/src/render.rs`** (trường `rect0`, `NlmParams`, pipeline non-local means, vùng `rect0` mở rộng 7 px, lượt `Den` và non-local means, các lượt sau đọc `Lab'`).

**`crates/edp-engine/src/render.rs`**

````rust
//! Render bằng wgpu: một compute pass hợp nhất cho mỗi vùng (tile); khi có clarity hoặc sharpen thì chia lượt với kết quả trung
//! gian f32 và lề chồng (halo) (spec GĐ1b3a). Ảnh vào/ra là texture `rgba16float` (ADR-005: lưu f16, tính f32 trong shader).
//! Không dùng `shader-f16`. Khử nhiễu (GĐ1b3b) thêm lượt `Den` và lượt non-local means ở đầu chuỗi.
use crate::gpu::{AdapterSelector, Gpu};
use crate::params::{DN_H_CHROMA_MAX, DN_H_LUMA_MAX, DN_PATCH_R, DN_SEARCH_R};
use crate::reference::tone;
use crate::reference::{self, detail, lut::Lut3D, RenderOpts};
use crate::shader::{self, OpSig, Stage};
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
    rect: [u32; 4],
    detail: [f32; 4],
    rect0: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct BlurParams {
    size: [u32; 2],
    radius: u32,
    axis: u32,
    sigma: f32,
    pad: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct NlmParams {
    size: [u32; 2],
    size0: [u32; 2],
    off: [u32; 2],
    flags: [u32; 2],
    h: [f32; 2],
    pad: [f32; 2],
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
    pipelines: HashMap<(OpSig, Stage), Pipeline>,
    blur: Option<Pipeline>,
    nlm: Option<Pipeline>,
}

fn bge(binding: u32, v: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(v) }
}

fn align_up(v: u32, a: u32) -> u32 {
    v.div_ceil(a) * a
}

impl Renderer {
    pub async fn new(selector: &AdapterSelector) -> Result<Renderer, String> {
        Ok(Renderer { gpu: Gpu::request(selector).await?, pipelines: HashMap::new(), blur: None, nlm: None })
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

    fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
        wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::COMPUTE, ty, count: None }
    }

    fn tex_ty() -> wgpu::BindingType {
        wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }
    }

    fn stex_ty(format: wgpu::TextureFormat) -> wgpu::BindingType {
        wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format, view_dimension: wgpu::TextureViewDimension::D2 }
    }

    fn buf_ty(ty: wgpu::BufferBindingType) -> wgpu::BindingType {
        wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None }
    }

    /// Các mục bind group layout của một lượt (phải khớp các binding mà shader của lượt đó dùng).
    fn stage_entries(sig: OpSig, stage: Stage) -> Vec<wgpu::BindGroupLayoutEntry> {
        let (uni, sb) = (Self::buf_ty(wgpu::BufferBindingType::Uniform), Self::buf_ty(wgpu::BufferBindingType::Storage { read_only: true }));
        let (f16, f32x4, r32) = (wgpu::TextureFormat::Rgba16Float, wgpu::TextureFormat::Rgba32Float, wgpu::TextureFormat::R32Float);
        let mut v = vec![Self::entry(2, uni)];
        match stage {
            Stage::Whole => {
                v.extend([Self::entry(0, Self::tex_ty()), Self::entry(1, Self::stex_ty(f16)), Self::entry(3, sb), Self::entry(4, sb)]);
            }
            Stage::Den => {
                v.extend([Self::entry(0, Self::tex_ty()), Self::entry(5, Self::stex_ty(f32x4))]);
            }
            Stage::Pre => {
                v.extend([Self::entry(0, Self::tex_ty()), Self::entry(3, sb), Self::entry(4, sb), Self::entry(5, Self::stex_ty(f32x4)), Self::entry(6, Self::stex_ty(r32))]);
            }
            Stage::Mid => {
                v.extend([Self::entry(3, sb), Self::entry(4, sb)]);
                if sig.clarity {
                    v.extend([Self::entry(7, Self::tex_ty()), Self::entry(8, Self::tex_ty())]);
                } else {
                    v.push(Self::entry(0, Self::tex_ty()));
                }
                if sig.sharpen {
                    v.extend([Self::entry(5, Self::stex_ty(f32x4)), Self::entry(6, Self::stex_ty(r32))]);
                } else {
                    v.push(Self::entry(1, Self::stex_ty(f16)));
                }
            }
            Stage::Post => {
                v.extend([Self::entry(7, Self::tex_ty()), Self::entry(8, Self::tex_ty()), Self::entry(1, Self::stex_ty(f16))]);
            }
        }
        v
    }

    fn make_pipeline(&self, wgsl: String, entries: &[wgpu::BindGroupLayoutEntry]) -> Pipeline {
        let device = &self.gpu.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("edp-shader"), source: wgpu::ShaderSource::Wgsl(Cow::Owned(wgsl)) });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("edp-bgl"), entries });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("edp-pl"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("edp-pipeline"),
            layout: Some(&pl),
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        Pipeline { pipeline, layout }
    }

    fn ensure_pipeline(&mut self, sig: OpSig, stage: Stage) {
        if !self.pipelines.contains_key(&(sig, stage)) {
            let p = self.make_pipeline(shader::build_stage(sig, stage), &Self::stage_entries(sig, stage));
            self.pipelines.insert((sig, stage), p);
        }
    }

    fn ensure_blur(&mut self) {
        if self.blur.is_none() {
            let entries = [
                Self::entry(0, Self::tex_ty()),
                Self::entry(1, Self::stex_ty(wgpu::TextureFormat::R32Float)),
                Self::entry(2, Self::buf_ty(wgpu::BufferBindingType::Uniform)),
            ];
            self.blur = Some(self.make_pipeline(shader::build_blur(), &entries));
        }
    }

    fn ensure_nlm(&mut self) {
        if self.nlm.is_none() {
            let entries = [
                Self::entry(0, Self::tex_ty()),
                Self::entry(1, Self::stex_ty(wgpu::TextureFormat::Rgba32Float)),
                Self::entry(2, Self::buf_ty(wgpu::BufferBindingType::Uniform)),
            ];
            self.nlm = Some(self.make_pipeline(shader::build_nlm(), &entries));
        }
    }

    fn inter_texture(&self, label: &str, w: u32, h: u32, format: wgpu::TextureFormat) -> wgpu::Texture {
        self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    }

    /// Ghi hai lượt làm mờ (ngang rồi dọc) của mặt phẳng `input` ra `output`, dùng `tmp` làm trung gian. Phải gọi `ensure_blur` trước.
    #[allow(clippy::too_many_arguments)]
    fn encode_blur(&self, enc: &mut wgpu::CommandEncoder, input: &wgpu::Texture, tmp: &wgpu::Texture, output: &wgpu::Texture, w: u32, h: u32, sigma: f64) {
        let bp = self.blur.as_ref().expect("blur pipeline");
        let radius = detail::blur_radius(sigma) as u32;
        let view = |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor::default());
        for (axis, from, to) in [(0u32, input, tmp), (1u32, tmp, output)] {
            let params = BlurParams { size: [w, h], radius, axis, sigma: sigma as f32, pad: [0.0; 3] };
            let buf = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("edp-blur-params"),
                size: std::mem::size_of::<BlurParams>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.gpu.queue.write_buffer(&buf, 0, bytemuck::bytes_of(&params));
            let (fv, tv) = (view(from), view(to));
            let bg = self.gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("edp-blur-bg"),
                layout: &bp.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&fv) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&tv) },
                    wgpu::BindGroupEntry { binding: 2, resource: buf.as_entire_binding() },
                ],
            });
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-blur-pass"), timestamp_writes: None });
            pass.set_pipeline(&bp.pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
        }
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
        self.dispatch_with(recipe, lut, src, x, y, w, h, RenderOpts::default())
    }

    /// Như `dispatch` với tùy chọn (hệ số `scale` của sharpen). Có clarity hoặc sharpen thì chạy nhiều lượt trên vùng mở rộng
    /// (halo) và chỉ ghi phần lõi (x, y, w, h) ra.
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch_with(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32, opts: RenderOpts) -> Result<GpuOutput, String> {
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
            clarity: prep.clarity.is_some(),
            sharpen: prep.sharpen.is_some(),
            denoise: prep.denoise.is_some(),
        };
        // halo: tổng bán kính nhân của các phép lân cận; vùng tính mở rộng theo halo (cắt theo biên ảnh)
        let long_edge = src.width.max(src.height) as f64;
        let sigma_c = detail::clarity_sigma(long_edge);
        let sigma_s = prep.sharpen.map_or(0.0, |sh| detail::sharpen_sigma(sh.radius, opts.scale));
        let halo = if sig.clarity { detail::blur_radius(sigma_c) as u32 } else { 0 } + if sig.sharpen { detail::blur_radius(sigma_s) as u32 } else { 0 };
        let (ex0, ey0) = (x.saturating_sub(halo), y.saturating_sub(halo));
        let (ex1, ey1) = ((x + w + halo).min(src.width), (y + h + halo).min(src.height));
        let (ew, eh) = (ex1 - ex0, ey1 - ey0);
        // khử nhiễu: vùng vào của lượt Den mở rộng thêm halo khử nhiễu (cắt theo biên ảnh)
        let dn_halo = if sig.denoise { (DN_SEARCH_R + DN_PATCH_R) as u32 } else { 0 };
        let (dx0, dy0) = (ex0.saturating_sub(dn_halo), ey0.saturating_sub(dn_halo));
        let (dx1, dy1) = ((ex1 + dn_halo).min(src.width), (ey1 + dn_halo).min(src.height));
        let (dw, dh) = (dx1 - dx0, dy1 - dy0);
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
        let mut params = Params {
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
            rect: [x, y, w, h],
            detail: [prep.clarity.unwrap_or(0.0) as f32, prep.sharpen.map_or(0.0, |s| s.amount) as f32, prep.sharpen.map_or(0.0, |s| s.masking) as f32, 0.0],
            rect0: [0; 4],
        };
        params.rect = [ex0, ey0, ew, eh];
        params.rect0 = [dx0, dy0, dw, dh];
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
        let view = |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor::default());
        let (src_view, out_view) = (view(&src.texture), view(&out_tex));
        let device = self.gpu.device.clone();
        let queue = self.gpu.queue.clone();
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("edp-enc") });
        let (g_out, g_inter) = ((w.div_ceil(8), h.div_ceil(8)), (ew.div_ceil(8), eh.div_ceil(8)));
        // khử nhiễu: lượt Den (cân bằng trắng, phơi sáng, sang Oklab) rồi non-local means; các lượt sau đọc Lab đã khử nhiễu
        let lab1_view: Option<wgpu::TextureView> = if let Some(dn) = prep.denoise {
            self.ensure_pipeline(sig, Stage::Den);
            self.ensure_nlm();
            let f32x4 = wgpu::TextureFormat::Rgba32Float;
            let lab0 = self.inter_texture("edp-lab0", dw, dh, f32x4);
            let lab1 = self.inter_texture("edp-lab1", ew, eh, f32x4);
            let (l0v, l1v) = (view(&lab0), view(&lab1));
            {
                let p = &self.pipelines[&(sig, Stage::Den)];
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("edp-bg-den"),
                    layout: &p.layout,
                    entries: &[bge(0, &src_view), wgpu::BindGroupEntry { binding: 2, resource: param_buf.as_entire_binding() }, bge(5, &l0v)],
                });
                let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-den"), timestamp_writes: None });
                pass.set_pipeline(&p.pipeline);
                pass.set_bind_group(0, &bg, &[]);
                pass.dispatch_workgroups(dw.div_ceil(8), dh.div_ceil(8), 1);
            }
            {
                let np = self.nlm.as_ref().expect("nlm pipeline");
                let nparams = NlmParams {
                    size: [ew, eh],
                    size0: [dw, dh],
                    off: [ex0 - dx0, ey0 - dy0],
                    flags: [(dn.luma > 0.0) as u32, (dn.chroma > 0.0) as u32],
                    h: [(dn.luma * DN_H_LUMA_MAX) as f32, (dn.chroma * DN_H_CHROMA_MAX) as f32],
                    pad: [0.0; 2],
                };
                let nbuf = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("edp-nlm-params"),
                    size: std::mem::size_of::<NlmParams>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                queue.write_buffer(&nbuf, 0, bytemuck::bytes_of(&nparams));
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("edp-bg-nlm"),
                    layout: &np.layout,
                    entries: &[bge(0, &l0v), bge(1, &l1v), wgpu::BindGroupEntry { binding: 2, resource: nbuf.as_entire_binding() }],
                });
                let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-nlm"), timestamp_writes: None });
                pass.set_pipeline(&np.pipeline);
                pass.set_bind_group(0, &bg, &[]);
                pass.dispatch_workgroups(g_inter.0, g_inter.1, 1);
            }
            Some(view(&lab1))
        } else {
            None
        };
        let src_in: &wgpu::TextureView = lab1_view.as_ref().unwrap_or(&src_view);
        if !sig.clarity && !sig.sharpen {
            self.ensure_pipeline(sig, Stage::Whole);
            let p = &self.pipelines[&(sig, Stage::Whole)];
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("edp-bg"),
                layout: &p.layout,
                entries: &[bge(0, src_in), bge(1, &out_view), wgpu::BindGroupEntry { binding: 2, resource: param_buf.as_entire_binding() }, wgpu::BindGroupEntry { binding: 3, resource: curve_buf.as_entire_binding() }, wgpu::BindGroupEntry { binding: 4, resource: lut_buf.as_entire_binding() }],
            });
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-pass"), timestamp_writes: None });
            pass.set_pipeline(&p.pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.dispatch_workgroups(g_out.0, g_out.1, 1);
        } else {
            self.ensure_blur();
            for st in [Stage::Pre, Stage::Mid, Stage::Post] {
                if st != Stage::Pre || sig.clarity {
                    if st != Stage::Post || sig.sharpen {
                        self.ensure_pipeline(sig, st);
                    }
                }
            }
            let (f32x4, r32) = (wgpu::TextureFormat::Rgba32Float, wgpu::TextureFormat::R32Float);
            let uni = wgpu::BindGroupEntry { binding: 2, resource: param_buf.as_entire_binding() };
            let cur = wgpu::BindGroupEntry { binding: 3, resource: curve_buf.as_entire_binding() };
            let lutb = wgpu::BindGroupEntry { binding: 4, resource: lut_buf.as_entire_binding() };
            let tmp = self.inter_texture("edp-tmp", ew, eh, r32);
            // lượt tiền xử lý và làm mờ cho clarity
            let (mut a_tex, mut b_tex) = (None, None);
            if sig.clarity {
                let (a, lp, b) = (self.inter_texture("edp-a", ew, eh, f32x4), self.inter_texture("edp-lp", ew, eh, r32), self.inter_texture("edp-b", ew, eh, r32));
                {
                    let p = &self.pipelines[&(sig, Stage::Pre)];
                    let (av, lv) = (view(&a), view(&lp));
                    let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("edp-bg-pre"),
                        layout: &p.layout,
                        entries: &[bge(0, src_in), uni.clone(), cur.clone(), lutb.clone(), bge(5, &av), bge(6, &lv)],
                    });
                    let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-pre"), timestamp_writes: None });
                    pass.set_pipeline(&p.pipeline);
                    pass.set_bind_group(0, &bg, &[]);
                    pass.dispatch_workgroups(g_inter.0, g_inter.1, 1);
                }
                self.encode_blur(&mut enc, &lp, &tmp, &b, ew, eh, sigma_c);
                a_tex = Some(a);
                b_tex = Some(b);
            }
            // lượt giữa
            let (mut c_tex, mut lc_tex) = (None, None);
            if sig.sharpen {
                c_tex = Some(self.inter_texture("edp-c", ew, eh, f32x4));
                lc_tex = Some(self.inter_texture("edp-lc", ew, eh, r32));
            }
            {
                let p = &self.pipelines[&(sig, Stage::Mid)];
                let in_views: Vec<wgpu::TextureView> = match (&a_tex, &b_tex) {
                    (Some(a), Some(b)) => vec![view(a), view(b)],
                    _ => Vec::new(),
                };
                let out_views: Vec<wgpu::TextureView> = match (&c_tex, &lc_tex) {
                    (Some(c), Some(l)) => vec![view(c), view(l)],
                    _ => Vec::new(),
                };
                let mut entries: Vec<wgpu::BindGroupEntry> = vec![uni.clone(), cur.clone(), lutb.clone()];
                if sig.clarity {
                    entries.extend([bge(7, &in_views[0]), bge(8, &in_views[1])]);
                } else {
                    entries.push(bge(0, src_in));
                }
                if sig.sharpen {
                    entries.extend([bge(5, &out_views[0]), bge(6, &out_views[1])]);
                } else {
                    entries.push(bge(1, &out_view));
                }
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("edp-bg-mid"), layout: &p.layout, entries: &entries });
                let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-mid"), timestamp_writes: None });
                pass.set_pipeline(&p.pipeline);
                pass.set_bind_group(0, &bg, &[]);
                let g = if sig.sharpen { g_inter } else { g_out };
                pass.dispatch_workgroups(g.0, g.1, 1);
            }
            // làm mờ cho sharpen và lượt cuối
            if sig.sharpen {
                let (c, lc) = (c_tex.as_ref().unwrap(), lc_tex.as_ref().unwrap());
                let b2 = self.inter_texture("edp-b2", ew, eh, r32);
                self.encode_blur(&mut enc, lc, &tmp, &b2, ew, eh, sigma_s);
                let p = &self.pipelines[&(sig, Stage::Post)];
                let (cv, bv) = (view(c), view(&b2));
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("edp-bg-post"),
                    layout: &p.layout,
                    entries: &[uni.clone(), bge(7, &cv), bge(8, &bv), bge(1, &out_view)],
                });
                let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("edp-post"), timestamp_writes: None });
                pass.set_pipeline(&p.pipeline);
                pass.set_bind_group(0, &bg, &[]);
                pass.dispatch_workgroups(g_out.0, g_out.1, 1);
            }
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
        self.render_region_with(recipe, lut, src, x, y, w, h, RenderOpts::default()).await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn render_region_with(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, src: &GpuImage, x: u32, y: u32, w: u32, h: u32, opts: RenderOpts) -> Result<ImageBuf, String> {
        let out = self.dispatch_with(recipe, lut, src, x, y, w, h, opts)?;
        self.readback(&out).await
    }

    /// Render cả ảnh một lần.
    pub async fn render(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf) -> Result<ImageBuf, String> {
        self.render_with(recipe, lut, image, RenderOpts::default()).await
    }

    pub async fn render_with(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, opts: RenderOpts) -> Result<ImageBuf, String> {
        let src = self.upload(image)?;
        self.render_region_with(recipe, lut, &src, 0, 0, image.width, image.height, opts).await
    }

    /// Render theo tile `tile_w` x `tile_h` rồi ghép lại (tile cuối có thể nhỏ hơn).
    pub async fn render_tiled(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, tile_w: u32, tile_h: u32) -> Result<ImageBuf, String> {
        self.render_tiled_with(recipe, lut, image, tile_w, tile_h, RenderOpts::default()).await
    }

    pub async fn render_tiled_with(&mut self, recipe: &Recipe, lut: Option<&Lut3D>, image: &ImageBuf, tile_w: u32, tile_h: u32, opts: RenderOpts) -> Result<ImageBuf, String> {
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
                let tile = self.render_region_with(recipe, lut, &src, x, y, w, h, opts).await?;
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

- [ ] **Bước 3: Tạo `crates/edp-engine/tests/b3b_parity.rs`.**

**`crates/edp-engine/tests/b3b_parity.rs`**

````rust
//! GĐ1b3b: so GPU với bản tham chiếu CPU f64 cho khử nhiễu (non-local means) trên ảnh nhiễu; render theo tile có halo giống từng
//! bit với render nguyên ảnh; vài tính chất đo trực tiếp trên GPU. Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{self, RenderOpts};
use edp_engine::testutil::*;
use edp_engine::Renderer;

fn backends() -> Vec<(&'static str, AdapterSelector)> {
    vec![
        ("nvidia_vulkan", AdapterSelector::nvidia_vulkan()),
        ("nvidia_dx12", AdapterSelector::nvidia_dx12()),
        ("warp", AdapterSelector::warp()),
    ]
}

fn renderer() -> Renderer {
    pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap()
}

#[test]
fn b3b_gpu_matches_cpu_reference_for_denoise_cases_on_every_backend() {
    let img = denoise_image(160, 100);
    let cases = denoise_cases();
    // tham chiếu CPU nhận ảnh vào đã qua f16 (hợp đồng lưu f16 của engine), tính một lần cho mọi backend
    let cpu: Vec<ImageBuf> = cases
        .iter()
        .map(|(_, r)| {
            let lut = lut_for(r);
            reference::render_with(r, lut.as_ref(), &img.quantize_f16(), RenderOpts::default()).unwrap()
        })
        .collect();
    for (bname, sel) in backends() {
        let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        let (mut worst_de, mut worst_lv, mut worst_case) = (0.0f64, 0u32, String::new());
        for (i, (name, r)) in cases.iter().enumerate() {
            let lut = lut_for(r);
            let gpu = pollster::block_on(rd.render_with(r, lut.as_ref(), &img, RenderOpts::default())).unwrap();
            let d = diff(&gpu, &cpu[i]);
            if d.max_de2000 > worst_de {
                worst_de = d.max_de2000;
                worst_case = name.clone();
            }
            worst_lv = worst_lv.max(d.max_level8);
            assert!(within_tolerance(&d), "{bname} / {name}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
        }
        println!("backend {bname}: {} ca khử nhiễu trên 160x100, ΔE2000 tối đa {worst_de:.6} (ca {worst_case}), lệch 8-bit tối đa {worst_lv}", cases.len());
    }
}

#[test]
fn b3b_tiled_render_with_halo_is_bit_identical_to_whole_render() {
    let img = denoise_image(96, 64);
    for (bname, sel) in backends() {
        let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (name, r) in denoise_cases() {
            let lut = lut_for(&r);
            let whole = pollster::block_on(rd.render_with(&r, lut.as_ref(), &img, RenderOpts::default())).unwrap();
            // gồm tile hẹp hơn halo khử nhiễu (7 px) và tile không chia hết
            for (tw, th) in [(37u32, 23u32), (101, 16), (5, 64)] {
                let tiled = pollster::block_on(rd.render_tiled_with(&r, lut.as_ref(), &img, tw, th, RenderOpts::default())).unwrap();
                assert_eq!(tiled.data, whole.data, "{bname} / {name} / tile {tw}x{th} khác render nguyên ảnh");
            }
        }
    }
}

#[test]
fn b3b_zero_denoise_recipes_are_bit_identical_to_the_plain_render() {
    let mut rd = renderer();
    let img = denoise_image(96, 64);
    let plain = pollster::block_on(rd.render(&Recipe::from_json("{}").unwrap(), None, &img)).unwrap();
    let zero = Recipe::from_json(r#"{"detail":{"denoise":{"luma":0,"chroma":0}}}"#).unwrap();
    let o = pollster::block_on(rd.render(&zero, None, &img)).unwrap();
    assert_eq!(o.data, plain.data);
}

#[test]
fn b3b_gpu_denoise_reduces_flat_noise_keeps_edges_and_leaves_flat_images_alone() {
    let mut rd = renderer();
    // ảnh phẳng không đổi
    let flat = ImageBuf::new(40, 30, vec![0.2; 40 * 30 * 3]).unwrap();
    let strong = Recipe::from_json(r#"{"detail":{"denoise":{"luma":100,"chroma":100}}}"#).unwrap();
    let plain = pollster::block_on(rd.render(&Recipe::from_json("{}").unwrap(), None, &flat)).unwrap();
    let o = pollster::block_on(rd.render(&strong, None, &flat)).unwrap();
    for i in 0..plain.data.len() {
        assert!((plain.data[i] - o.data[i]).abs() < 2e-3, "i={i}: {} vs {}", plain.data[i], o.data[i]);
    }
    // vùng phẳng có nhiễu: độ lệch chuẩn của kênh xanh (đã mã hóa) giảm rõ; cạnh bậc giữ nguyên
    let (w, h) = (64u32, 40u32);
    let mut g = Lcg(41);
    let mut data = Vec::new();
    for _y in 0..h {
        for x in 0..w {
            let base = if x < 32 { 0.1 } else { 0.4 };
            for _c in 0..3 {
                data.push(base + 0.03 * (g.next_f32() - 0.5));
            }
        }
    }
    let noisy = ImageBuf::new(w, h, data).unwrap();
    let before = pollster::block_on(rd.render(&Recipe::from_json("{}").unwrap(), None, &noisy)).unwrap();
    let after = pollster::block_on(rd.render(&Recipe::from_json(r#"{"detail":{"denoise":{"luma":100,"chroma":100}}}"#).unwrap(), None, &noisy)).unwrap();
    let std = |img: &ImageBuf, x0: u32, x1: u32| -> f64 {
        let v: Vec<f64> = (4..h - 4).flat_map(|y| (x0..x1).map(move |x| (y, x))).map(|(y, x)| img.pixel(x, y)[1] as f64).collect();
        let m = v.iter().sum::<f64>() / v.len() as f64;
        (v.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / v.len() as f64).sqrt()
    };
    let (sb, sa) = (std(&before, 4, 28), std(&after, 4, 28));
    println!("độ lệch chuẩn vùng phẳng tối (kênh G mã hóa): trước {sb:.5}, sau {sa:.5}");
    assert!(sa < 0.5 * sb, "{sa} vs {sb}");
    let jump_before = before.pixel(34, 20)[1] - before.pixel(29, 20)[1];
    let jump_after = after.pixel(34, 20)[1] - after.pixel(29, 20)[1];
    assert!(jump_after > 0.9 * jump_before, "bậc cạnh {jump_after} vs {jump_before}");
}
````

- [ ] **Bước 4: Test lib và song song.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-core -p edp-engine --lib --release -j 2 -- --test-threads=1 2>&1 | grep -E "test result|FAILED|panicked|^warning|^error"
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-engine --test b3b_parity --release -j 2 -- --test-threads=1 --nocapture 2>&1 | grep -E "Running|test result|FAILED|panicked|backend .*: [0-9]+ ca|độ lệch chuẩn"
```

Kỳ vọng: `edp-core` 17, `edp-engine` lib `106 passed` (104 cộng 2 test shader); `b3b_parity` `4 passed`; mỗi backend `8 ca khử nhiễu trên 160x100, ΔE2000 tối đa 0.093731 (ca dn_luma_100), lệch 8-bit tối đa 1` (khi kiểm chứng; cả ba backend cùng số); dòng `độ lệch chuẩn vùng phẳng tối (kênh G mã hóa): trước 0.01641, sau 0.00182`. Tile 37×23, 101×16, 5×64 giống từng bit với ảnh nguyên trên 3 backend (test `b3b_tiled_render_with_halo_is_bit_identical_to_whole_render` đạt).

- [ ] **Bước 5: Kiểm 0 ở mức mã (golden cũ vẫn đạt).** (`cases()` và golden chưa đổi ở task này.)

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-engine --test b1_parity --test b2_parity --test b3_parity --test golden --test gpu_parity --release -j 2 -- --test-threads=1 --nocapture 2>&1 | grep -E "Running|test result|FAILED|panicked|so sánh golden|backend .*: [0-9]+ ca|lệch giữa"
```

Kỳ vọng: mọi test đạt; `b1_parity` 63 ca ΔE2000 tối đa 0.105503 lệch 1 bậc; `b3_parity` 10 ca ΔE2000 tối đa 0.111346; `golden` `1134 so sánh golden, ΔE2000 tối đa 0.147242`, `lệch giữa backend ... 0.147267`.

- [ ] **Bước 6: Kiểm byte và báo cáo Task 2** (trạng thái; đầu ra Bước 4 và 5): controller chạy `gd1b3b_tool.py check 2`.


### Task 3: Golden riêng và trình duyệt

**Spec:** mục 4 (kiểm 0, golden, so CPU và giữa backend, trình duyệt). **Phụ thuộc:** Task 2. **Files:**
- Sửa (thay toàn bộ nội dung): `crates/edp-engine/tests/golden.rs`, `crates/edp-engine/examples/make_golden.rs`, `crates/edp-engine/examples/export_web_inputs.rs`, `crates/edp-engine/examples/compare_browser.rs`
- Golden: sinh lại (386 tệp, gồm 378 cũ phải giống từng byte); bản trước sao lưu ra `E:\tools\tmp\golden_b3b_t2`.

- [ ] **Bước 1: Thay `crates/edp-engine/tests/golden.rs`** (thêm test golden khử nhiễu).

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

#[test]
fn denoise_cases_match_stored_golden_on_every_backend_and_agree_between_backends() {
    let img = denoise_golden_image();
    let mut reference = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).unwrap();
    let (mut worst, mut worst_level, mut worst_between, mut count) = (0.0f64, 0u32, 0.0f64, 0);
    for (bname, sel) in backends() {
        let mut r = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (name, recipe) in denoise_cases() {
            let lut = lut_for(&recipe);
            let path = golden_dir().join(format!("{name}__{DENOISE_GOLDEN_NAME}.edpg"));
            let golden = parse_golden(&std::fs::read(&path).unwrap_or_else(|e| panic!("thiếu golden {}: {e}", path.display()))).unwrap();
            let out = pollster::block_on(r.render(&recipe, lut.as_ref(), &img)).unwrap();
            let d = diff(&out, &golden);
            worst = worst.max(d.max_de2000);
            worst_level = worst_level.max(d.max_level8);
            count += 1;
            assert!(within_tolerance(&d), "{bname} / {name}: ΔE2000 max {:.5}, lệch 8-bit {}", d.max_de2000, d.max_level8);
            let a = pollster::block_on(reference.render(&recipe, lut.as_ref(), &img)).unwrap();
            let db = diff(&out, &a);
            worst_between = worst_between.max(db.max_de2000);
            assert!(within_tolerance(&db), "{bname} vs nvidia_vulkan / {name}: ΔE2000 max {:.5}, lệch 8-bit {}", db.max_de2000, db.max_level8);
        }
    }
    println!("{count} so sánh golden khử nhiễu, ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}; giữa backend {worst_between:.6}");
}
````

- [ ] **Bước 2: Thay `crates/edp-engine/examples/make_golden.rs`.**

**`crates/edp-engine/examples/make_golden.rs`**

````rust
//! Sinh lại golden từ GPU chuẩn (NVIDIA Vulkan) cho mọi ca của `cases()` và `denoise_cases()` (ảnh `denoise64`). Chạy: cargo run -p edp-engine --example make_golden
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
    let dimg = denoise_golden_image();
    for (cname, recipe) in denoise_cases() {
        let lut = lut_for(&recipe);
        let out = pollster::block_on(r.render(&recipe, lut.as_ref(), &dimg)).unwrap();
        let name = format!("{cname}__{DENOISE_GOLDEN_NAME}.edpg");
        std::fs::write(dir.join(&name), golden_bytes(&out)).unwrap();
        files.push(name);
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

- [ ] **Bước 3: Thay `crates/edp-engine/examples/export_web_inputs.rs`.**

**`crates/edp-engine/examples/export_web_inputs.rs`**

````rust
//! Xuất đầu vào thử cho trình duyệt: ảnh (.f32 little-endian), LUT (.cube) và manifest.json, cho mọi ca của `cases()` trên các ảnh
//! golden cho mọi ca của `detail_cases()` trên ảnh `detail640` (640x400, nhân Gaussian có nhiều tap; không có golden) và cho mọi ca của `denoise_cases()` trên ảnh `denoise64` (có golden).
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
                "scale": 1.0,
            }));
        }
    }
    // ca clarity và sharpen trên ảnh lớn (so với tham chiếu CPU, không có golden)
    let big = detail_image(640, 400);
    let big_bytes: Vec<u8> = big.data.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(dir.join("detail640.f32"), big_bytes).unwrap();
    for (name, recipe, scale) in detail_cases() {
        let cube_name = recipe.lut.as_ref().map(|l| format!("{}.cube", l.id));
        if let (Some(cn), Some(lut)) = (&cube_name, lut_for(&recipe)) {
            if written.insert(cn.clone()) {
                std::fs::write(dir.join(cn), lut.to_cube_text(cn)).unwrap();
            }
        }
        cases_json.push(json!({
            "key": format!("{name}__detail640"),
            "width": big.width,
            "height": big.height,
            "input": "detail640.f32",
            "recipe": serde_json::to_string(&recipe).unwrap(),
            "cube": cube_name.unwrap_or_default(),
            "scale": scale,
        }));
    }
    // ca khử nhiễu trên ảnh `denoise64` (có golden)
    let dimg = denoise_golden_image();
    let dbytes: Vec<u8> = dimg.data.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(dir.join(format!("{DENOISE_GOLDEN_NAME}.f32")), dbytes).unwrap();
    for (name, recipe) in denoise_cases() {
        let cube_name = recipe.lut.as_ref().map(|l| format!("{}.cube", l.id));
        if let (Some(cn), Some(lut)) = (&cube_name, lut_for(&recipe)) {
            if written.insert(cn.clone()) {
                std::fs::write(dir.join(cn), lut.to_cube_text(cn)).unwrap();
            }
        }
        cases_json.push(json!({
            "key": format!("{name}__{DENOISE_GOLDEN_NAME}"),
            "width": dimg.width,
            "height": dimg.height,
            "input": format!("{DENOISE_GOLDEN_NAME}.f32"),
            "recipe": serde_json::to_string(&recipe).unwrap(),
            "cube": cube_name.unwrap_or_default(),
            "scale": 1.0,
        }));
    }
    std::fs::write(dir.join("manifest.json"), serde_json::to_string_pretty(&json!({ "cases": cases_json })).unwrap()).unwrap();
    println!("đã ghi {} ca thử vào {}", cases_json.len(), dir.display());
}
````

- [ ] **Bước 4: Thay `crates/edp-engine/examples/compare_browser.rs`.**

**`crates/edp-engine/examples/compare_browser.rs`**

````rust
//! So kết quả render của trình duyệt (tệp .f32 sRGB mã hóa) với golden đã lưu VÀ trực tiếp với bản tham chiếu CPU f64
//! (ảnh vào qua f16, đúng hợp đồng lưu f16 của engine), trên mọi ca của `cases()`.
//! Dùng: cargo run -p edp-engine --example compare_browser -- <thư mục kết quả trình duyệt>
//! Gồm cả ca clarity và sharpen trên ảnh `detail640` (chỉ so với tham chiếu CPU, không có golden) và ca khử nhiễu trên ảnh `denoise64` (golden và CPU).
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
    // ca clarity và sharpen trên ảnh lớn: chỉ so với tham chiếu CPU f64 (ảnh vào qua f16)
    let big = detail_image(640, 400);
    for (name, recipe, scale) in detail_cases() {
        let key = format!("{name}__detail640");
        let lut = lut_for(&recipe);
        let bytes = match std::fs::read(dir.join(format!("{key}.f32"))) {
            Ok(b) => b,
            Err(e) => {
                println!("THIẾU {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let out = match ImageBuf::new(big.width, big.height, data) {
            Ok(o) => o,
            Err(e) => {
                println!("SAI KÍCH THƯỚC {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let cpu = edp_engine::reference::render_with(&recipe, lut.as_ref(), &big.quantize_f16(), edp_engine::reference::RenderOpts { scale }).unwrap();
        let dc = diff(&out, &cpu);
        worst_cpu = worst_cpu.max(dc.max_de2000);
        worst_cpu_level = worst_cpu_level.max(dc.max_level8);
        if !within_tolerance(&dc) {
            bad += 1;
            println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
        }
        count += 1;
    }
    // ca khử nhiễu trên ảnh `denoise64`: so với golden và tham chiếu CPU f64
    let dimg = denoise_golden_image();
    for (name, recipe) in denoise_cases() {
        let key = format!("{name}__{DENOISE_GOLDEN_NAME}");
        let lut = lut_for(&recipe);
        let golden = parse_golden(&std::fs::read(golden_dir.join(format!("{key}.edpg"))).expect("thiếu golden")).unwrap();
        let bytes = match std::fs::read(dir.join(format!("{key}.f32"))) {
            Ok(b) => b,
            Err(e) => {
                println!("THIẾU {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let out = match ImageBuf::new(dimg.width, dimg.height, data) {
            Ok(o) => o,
            Err(e) => {
                println!("SAI KÍCH THƯỚC {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let d = diff(&out, &golden);
        let cpu = edp_engine::reference::render(&recipe, lut.as_ref(), &dimg.quantize_f16()).unwrap();
        let dc = diff(&out, &cpu);
        worst = worst.max(d.max_de2000);
        worst_level = worst_level.max(d.max_level8);
        worst_cpu = worst_cpu.max(dc.max_de2000);
        worst_cpu_level = worst_cpu_level.max(dc.max_level8);
        if !within_tolerance(&d) {
            bad += 1;
            println!("NGOÀI DUNG SAI {key}: ΔE2000 max {:.5}, lệch 8-bit {}", d.max_de2000, d.max_level8);
        }
        if !within_tolerance(&dc) {
            bad += 1;
            println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
        }
        count += 1;
    }
    println!("{count} ca so sánh, {bad} lỗi; so với golden: ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}; so với tham chiếu CPU f64: ΔE2000 tối đa {worst_cpu:.6}, lệch 8-bit tối đa {worst_cpu_level}");
    std::process::exit(if bad == 0 && count > 0 { 0 } else { 1 });
}
````

- [ ] **Bước 5: Sao lưu rồi sinh lại golden; kiểm 0.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && mkdir -p /e/tools/tmp/golden_b3b_t2 && cp -r /e/Project/EDP/crates/edp-engine/tests/golden/. /e/tools/tmp/golden_b3b_t2/ && cargo run --release -j 2 -p edp-engine --example make_golden 2>&1 | tail -1 && py -3 E:/tools/tmp/golden_cmp.py /e/Project/EDP/crates/edp-engine/tests/golden /e/tools/tmp/golden_b3b_t2 none
```

Kỳ vọng: `đã ghi 386 golden ... từ NVIDIA GeForce RTX 3050 Laptop GPU (Vulkan)`; `golden mới: 386; giống từng byte với bản cũ tương ứng: 378; khác hoặc thiếu: 8` và danh sách 8 ca `dn_*` (`dn_all_b3b`, `dn_both_50`, `dn_chroma_100`, `dn_chroma_40`, `dn_exposure_zones`, `dn_luma_100`, `dn_luma_30`, `dn_theme_detail`). Nếu 378 tệp cũ KHÔNG giống từng byte thì BLOCKED (kiểm 0 hỏng).

- [ ] **Bước 6: Test golden và toàn bộ test GPU.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-engine --test golden --release -j 2 -- --test-threads=1 --nocapture 2>&1 | grep -E "Running|test result|FAILED|panicked|so sánh golden|lệch giữa"
```

Kỳ vọng: `golden` `3 passed`; `1134 so sánh golden, ΔE2000 tối đa 0.147242`; `24 so sánh golden khử nhiễu, ΔE2000 tối đa 0.083521, lệch 8-bit tối đa 1; giữa backend 0.083598`; `lệch giữa backend ... 0.147267`.

- [ ] **Bước 7: Build wasm, lắp thư mục web, xuất đầu vào và chạy hai trình duyệt.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo build -j 2 -p edp-wasm --target wasm32-unknown-unknown --release 2>&1 | tail -1 && rm -rf /e/Project/EDP/target/web-test && mkdir -p target/web-test && cp tools/browser-test/index.html target/web-test/ && wasm-bindgen --target web --out-dir target/web-test/pkg --out-name edp_wasm target/wasm32-unknown-unknown/release/edp_wasm.wasm && cargo run --release -j 2 -q -p edp-engine --example export_web_inputs -- target/web-test/inputs 2>&1 | tail -1
cd /e/Project/EDP && spikes/.venv/Scripts/python.exe tools/browser-test/run_browsers.py target/web-test
```

Kỳ vọng: `Finished release`; `đã ghi 396 ca thử vào target/web-test/inputs`; hai dòng JSON (chrome và msedge; khi kiểm chứng chrome 157.0.8103.78 và msedge 157.0.4341.46), `"error": null`, `adapter_webgpu_info` có `"vendor":"nvidia","architecture":"ampere"`.

- [ ] **Bước 8: So với golden và với tham chiếu CPU f64.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && for b in chrome msedge; do echo "== $b"; cargo run --release -j 2 -q -p edp-engine --example compare_browser -- target/web-test/out/$b; echo "exit: $?"; done
```

Kỳ vọng: mỗi trình duyệt `396 ca so sánh, 0 lỗi; so với golden: ΔE2000 tối đa nhỏ hơn 1, lệch 8-bit tối đa 1; so với tham chiếu CPU f64: ΔE2000 tối đa nhỏ hơn 1, lệch 8-bit tối đa 1` và `exit: 0` (khi kiểm chứng: 0.123537 so với golden, 0.111346 so với CPU, 1 bậc, cho cả hai).

- [ ] **Bước 9: Kiểm byte và báo cáo Task 3** (trạng thái; đầu ra Bước 5 đến 8; nội dung `out/chrome.json` và `out/msedge.json`): controller chạy `gd1b3b_tool.py check 3` (so cả thư mục golden).


### Task 4: Sửa lệch gamut mapping gần cusp xanh dương (có sẵn từ (b2))

**Spec:** mục 3.8, 4 (test gamut mapping, golden sinh lại), 5 (tiêu chí 7). **Phụ thuộc:** Task 3. **Files:**
- Tạo: `crates/edp-engine/tests/gamut_parity.rs`
- Sửa (thay toàn bộ nội dung): `crates/edp-engine/src/shader.rs`, `crates/edp-engine/src/reference/gamut.rs`, `crates/edp-engine/src/testutil.rs`, `crates/edp-engine/examples/export_web_inputs.rs`, `crates/edp-engine/examples/compare_browser.rs`
- Golden: sinh lại (386 tệp); bản trước sao lưu ra `E:\tools\tmp\golden_b3b_t3`.

**Interfaces:**
- Consumes: `reference::gamut::clip_bisect` (tham chiếu CPU, không đổi), `testutil::{diff, within_tolerance}`.
- Produces: `reference::gamut::{GAMUT_SCAN_STEPS (256), GAMUT_BISECT_STEPS (20)}`; `testutil::{gamut_sweep_wide, gamut_sweep_blue}`; WGSL `g_ray_inside`, `g_intersection` (quét rồi chia đôi) thay `g_max_saturation`, `g_cusp`, `g_channel_t` và hằng `CUSP_STEPS` của shader; `reference::gamut::CUSP_STEPS` và `clip_halley` giữ nguyên (chỉ dùng cho kiểm và chẩn đoán).

**Bối cảnh (đã đo khi lập plan, controller):** ở dải hue 263,5° đến 266,5°, màu ngoài gam sRGB, GPU (bước Halley đơn của tác giả) cho `t > 1` và lệch tham chiếu CPU tối đa 46,5 bậc 8-bit. Không sửa phần khác của gamut mapping.

- [ ] **Bước 1: Đo thời gian trước khi sửa** (chỉ ghi nhận; không chạy việc nào khác trên GPU khi đo).

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo run --release -q -j 2 -p edp-engine --example bench 2>&1 | grep -E '"image": "24MP|"image": "2MP' | cut -c1-210
```

Ghi lại `compute_ms` của `neutral` và `all_ops` ở 24 MP và 2 MP cho từng backend (số "trước"). Ảnh thử của `bench` là nhiễu đều trong Rec.2020 nên gần như toàn pixel nằm ngoài gam sRGB: trường hợp xấu nhất cho gamut mapping.

- [ ] **Bước 2: Thay `crates/edp-engine/src/testutil.rs`** (thêm `gamut_sweep_wide`, `gamut_sweep_blue`).

**`crates/edp-engine/src/testutil.rs`**

````rust
//! Công cụ dùng chung cho test và golden: ảnh thử tổng hợp, bộ Recipe thử, và đo sai khác.
//! Chỉ ảnh tổng hợp, không dùng ảnh người (spec GĐ1a mục 5).
use crate::reference::color::{delta_e2000_srgb, oklab_to_rec2020};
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

/// Ảnh có chi tiết để thử clarity và sharpen: nền mượt, các ô sọc vuông (cạnh bậc), nhiễu nhỏ cố định hạt giống; mọi kênh
/// trong khoảng 0,02 đến 0,75 (linear Rec.2020).
pub fn detail_image(w: u32, h: u32) -> ImageBuf {
    let mut g = Lcg(77);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32, y as f32);
            let base = 0.18 + 0.08 * (u * 0.05).sin() + 0.06 * (v * 0.07).cos();
            let block = if ((x / 16) + (y / 16)) % 2 == 0 { 0.18 } else { 0.0 };
            let n = 0.02 * (g.next_f32() - 0.5);
            img.set_pixel(x, y, [base + block + n, 0.9 * base + 0.5 * block + 0.01 * (u * 0.02).sin() + n, 0.7 * base + 0.8 * block + 0.05 + n]);
        }
    }
    img
}

/// Các ca thử clarity và sharpen: (tên, Recipe, scale của lần render). Dùng với ảnh đủ lớn (từ 320 px) để nhân Gaussian có nhiều tap.
pub fn detail_cases() -> Vec<(String, Recipe, f64)> {
    let list: Vec<(&str, &str, f64)> = vec![
        ("clarity_p100", r#"{"detail":{"clarity":100}}"#, 1.0),
        ("clarity_m100", r#"{"detail":{"clarity":-100}}"#, 1.0),
        ("clarity_p50", r#"{"detail":{"clarity":50}}"#, 1.0),
        ("sharpen_a100_r1", r#"{"detail":{"sharpen":{"amount":100,"radius":1,"masking":0}}}"#, 1.0),
        ("sharpen_a150_r3", r#"{"detail":{"sharpen":{"amount":150,"radius":3,"masking":0}}}"#, 1.0),
        ("sharpen_a100_r0_5", r#"{"detail":{"sharpen":{"amount":100,"radius":0.5,"masking":0}}}"#, 1.0),
        ("sharpen_a100_mask60", r#"{"detail":{"sharpen":{"amount":100,"radius":1.5,"masking":60}}}"#, 1.0),
        ("sharpen_scale_half", r#"{"detail":{"sharpen":{"amount":100,"radius":2,"masking":20}}}"#, 0.5),
        ("clarity_sharpen", r#"{"detail":{"clarity":60,"sharpen":{"amount":80,"radius":1.5,"masking":30}}}"#, 1.0),
        (
            "all_b3",
            r#"{"base":{"exposure":0.4,"wb":{"mode":"manual","kelvin":5000,"tint":10}},"tone":{"contrast":20,"shadows":30,"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}},"color":{"saturation":20,"vibrance":30,"hsl":{"orange":{"sat":-20}},"grade":{"shadows":{"hue":220,"sat":30},"blending":60}},"detail":{"clarity":-40,"sharpen":{"amount":120,"radius":1,"masking":25}},"lut":{"id":"warm","intensity":50}}"#,
            1.0,
        ),
    ];
    list.into_iter()
        .map(|(n, j, sc)| {
            let r = Recipe::from_json(j).unwrap_or_else(|e| panic!("ca {n}: {e}"));
            (n.to_string(), r, sc)
        })
        .collect()
}

/// Ảnh nhiễu để thử khử nhiễu: nền mượt, ô vuông 24 px (cạnh bậc cả sáng lẫn màu), nhiễu độc lập từng kênh ±0,03 (có cả nhiễu
/// màu), hạt giống cố định; mọi kênh trong khoảng khoảng 0,02 đến 0,8 (linear Rec.2020).
pub fn denoise_image(w: u32, h: u32) -> ImageBuf {
    let mut g = Lcg(2027);
    let mut img = ImageBuf::zeros(w, h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32, y as f32);
            let base = 0.2 + 0.06 * (u * 0.04).sin() + 0.05 * (v * 0.06).cos();
            let block = if ((x / 24) + (y / 24)) % 2 == 0 { 0.2 } else { 0.0 };
            let tint = if (x / 24) % 3 == 0 { [0.0, 0.08, -0.04] } else { [0.05, -0.03, 0.0] };
            let mut px = [0.0f32; 3];
            for c in 0..3 {
                let n = 0.06 * (g.next_f32() - 0.5);
                px[c] = (base * [1.0, 0.9, 0.75][c] + block * [1.0, 0.7, 0.6][c] + tint[c] + 0.05 + n).max(0.01);
            }
            img.set_pixel(x, y, px);
        }
    }
    img
}

/// Các ca thử khử nhiễu: (tên, Recipe). Dùng với `denoise_image` (từ 96 px).
pub fn denoise_cases() -> Vec<(String, Recipe)> {
    let list: Vec<(&str, &str)> = vec![
        ("dn_luma_100", r#"{"detail":{"denoise":{"luma":100}}}"#),
        ("dn_luma_30", r#"{"detail":{"denoise":{"luma":30}}}"#),
        ("dn_chroma_100", r#"{"detail":{"denoise":{"chroma":100}}}"#),
        ("dn_chroma_40", r#"{"detail":{"denoise":{"chroma":40}}}"#),
        ("dn_both_50", r#"{"detail":{"denoise":{"luma":50,"chroma":50}}}"#),
        ("dn_exposure_zones", r#"{"base":{"exposure":1},"tone":{"shadows":40,"contrast":20},"detail":{"denoise":{"luma":40,"chroma":30}}}"#),
        ("dn_theme_detail", r#"{"detail":{"clarity":30,"sharpen":{"amount":60,"radius":1,"masking":20},"denoise":{"luma":15,"chroma":25}}}"#),
        (
            "dn_all_b3b",
            r#"{"base":{"exposure":0.4,"wb":{"mode":"manual","kelvin":5000,"tint":10}},"tone":{"contrast":20,"shadows":30,"curve":{"points":[[0,0],[0.25,0.15],[0.5,0.5],[0.75,0.85],[1,1]]}},"color":{"saturation":20,"vibrance":30,"hsl":{"orange":{"sat":-20}},"grade":{"shadows":{"hue":220,"sat":30},"blending":60}},"detail":{"clarity":-40,"sharpen":{"amount":120,"radius":1,"masking":25},"denoise":{"luma":60,"chroma":70}},"lut":{"id":"warm","intensity":50}}"#,
        ),
    ];
    list.into_iter()
        .map(|(n, j)| {
            let r = Recipe::from_json(j).unwrap_or_else(|e| panic!("ca {n}: {e}"));
            (n.to_string(), r)
        })
        .collect()
}

/// Quét màu theo (hue, L, C) của Oklab, đổi sang linear Rec.2020 (nhiều màu ngoài gam sRGB, có thể âm); ảnh n x 1.
fn gamut_sweep(hues: impl Iterator<Item = f64>, ls: &[f64], cs: &[f64]) -> ImageBuf {
    let mut data = Vec::new();
    for hue in hues {
        for &l in ls {
            for &c in cs {
                let rgb = oklab_to_rec2020([l, c * hue.to_radians().cos(), c * hue.to_radians().sin()]);
                data.extend_from_slice(&[rgb[0] as f32, rgb[1] as f32, rgb[2] as f32]);
            }
        }
    }
    let n = (data.len() / 3) as u32;
    ImageBuf::new(n, 1, data).unwrap()
}

/// Quét rộng để thử gamut mapping: hue 0 đến 359,5 (bước 0,5 độ), 5 mức L, 4 mức C (14400 màu).
pub fn gamut_sweep_wide() -> ImageBuf {
    gamut_sweep((0..720).map(|i| i as f64 * 0.5), &[0.2, 0.35, 0.5, 0.65, 0.8], &[0.1, 0.2, 0.3, 0.4])
}

/// Quét hẹp quanh cusp xanh dương sRGB (hue 263,5 đến 266,49 độ, bước 0,01 độ; 4 mức L quanh 0,46; 6 mức C; 7200 màu). Ở đây GPU dùng bước
/// Halley đơn từng lệch tham chiếu CPU tới 46,5 bậc 8-bit (GĐ1b3b).
pub fn gamut_sweep_blue() -> ImageBuf {
    gamut_sweep((0..300).map(|i| 263.5 + i as f64 * 0.01), &[0.44, 0.46, 0.482, 0.50], &[0.30, 0.32, 0.34, 0.35, 0.36, 0.38])
}

/// Ảnh golden cho ca khử nhiễu (nhỏ, gọn): `denoise_image(64, 48)`, tên `DENOISE_GOLDEN_NAME`.
pub fn denoise_golden_image() -> ImageBuf {
    denoise_image(64, 48)
}

pub const DENOISE_GOLDEN_NAME: &str = "denoise64";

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

/// Mọi ca thử: Recipe của GĐ1a, ca của GĐ1b1, ca màu của GĐ1b2 và ca clarity, sharpen của GĐ1b3a (chỉ ca có scale 1). Ca khử nhiễu (GĐ1b3b) KHÔNG nằm ở đây mà ở `denoise_cases()` trên ảnh `denoise_golden_image()`: `cases()` chạy trên cả ảnh HDR ngoài gam, nơi gamut mapping GPU (bước Halley đơn của tác giả) và bản tham chiếu chia đôi lệch nhau gần cusp xanh dương (xem docs/gd1/GD1b3b-results.md, mục Phát hiện). (Từ GĐ1b2 không còn hậu tố `_A`/`_B`: phương án B đã xóa; ca `curve_s_A`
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
    for (name, recipe, scale) in detail_cases() {
        if scale == 1.0 {
            out.push(Case { name, recipe });
        }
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
        assert!(cs.iter().any(|c| c.name == "clarity_sharpen") && cs.iter().any(|c| c.name == "all_b3") && !cs.iter().any(|c| c.name == "sharpen_scale_half"));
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
    fn detail_image_and_cases_are_valid() {
        let img = detail_image(64, 48);
        assert!(img.data.iter().all(|v| (0.0..0.8).contains(v)));
        assert_ne!(img.pixel(3, 3), img.pixel(20, 3));
        let cs = detail_cases();
        assert!(cs.len() >= 10 && cs.iter().any(|c| c.0 == "all_b3") && cs.iter().any(|c| c.2 != 1.0));
        for (_, r, _) in &cs {
            if r.lut.is_some() {
                assert!(lut_for(r).is_some());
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

- [ ] **Bước 3: Tạo `crates/edp-engine/tests/gamut_parity.rs`.**

**`crates/edp-engine/tests/gamut_parity.rs`**

````rust
//! GĐ1b3b: gamut mapping của GPU khớp bản tham chiếu CPU f64 (quét rồi chia đôi) trên lưới màu dày, gồm dải hue quanh cusp xanh dương sRGB
//! nơi bước Halley đơn của tác giả từng lệch tới 46,5 bậc 8-bit. Không có adapter khớp thì test HỎNG (không bỏ qua im lặng).
use edp_core::Recipe;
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
fn gamut_mapping_matches_the_cpu_reference_on_dense_hue_sweeps_on_every_backend() {
    let r = Recipe::from_json("{}").unwrap();
    for (sname, img) in [("rộng 14400 màu", gamut_sweep_wide()), ("xanh dương 7200 màu", gamut_sweep_blue())] {
        let cpu = reference::render(&r, None, &img.quantize_f16()).unwrap();
        for (bname, sel) in backends() {
            let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
            let gpu = pollster::block_on(rd.render(&r, None, &img)).unwrap();
            let d = diff(&gpu, &cpu);
            println!("{bname} / quét {sname}: ΔE2000 tối đa {:.6}, lệch 8-bit tối đa {}", d.max_de2000, d.max_level8);
            assert!(within_tolerance(&d), "{bname} / quét {sname}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
        }
    }
}
````

- [ ] **Bước 4: Chạy test TRƯỚC khi sửa shader; test phải HỎNG ở quét xanh dương.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-engine --test gamut_parity --release -j 2 -- --test-threads=1 --nocapture 2>&1 | grep -E "^error|quét|test result|panicked"
```

Kỳ vọng: quét rộng 14400 màu đạt (ΔE2000 tối đa 0.059033, lệch 1 bậc); quét xanh dương 7200 màu **hỏng**: `nvidia_vulkan / quét xanh dương 7200 màu: max_de2000=4.98649 max_level8=47`, `test result: FAILED`. Nếu test này đạt thì BLOCKED (test không bắt được lỗi, hoặc lỗi đã được sửa ở nơi khác).

- [ ] **Bước 5: Thay `crates/edp-engine/src/reference/gamut.rs`** (thêm hằng số quét và chia đôi cho shader; thay đoạn chú thích đầu tệp).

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
//! - `clip_halley`: bản chép đúng thuật toán của tác giả (f64), chỉ dùng để kiểm và để chẩn đoán. Từ GĐ1b3b shader KHÔNG còn dùng bước
//!   Halley cho giao điểm mà quét rồi chia đôi như `clip_bisect` (xem `GAMUT_SCAN_STEPS`).
use super::color::*;

/// alpha của adaptive L0 (tác giả: "a good default choice would be adaptive L0 with alpha = 0.05").
pub const GAMUT_ALPHA: f64 = 0.05;
/// Một pixel có mọi kênh sRGB tuyến tính trong [-GAMUT_EPS_IN, 1 + GAMUT_EPS_IN] được coi là trong gam và giữ nguyên
/// (tránh kích hoạt nhánh vì nhiễu làm tròn float; đầu ra vẫn được cắt về [0,1] ở bước cuối).
pub const GAMUT_EPS_IN: f64 = 1e-6;
/// Số bước Halley cho độ bão hòa tối đa của cusp. Tác giả dùng 1 và viết "otherwise do two/three steps"; ở đây dùng 2
/// vì đã đo: 1 bước cho sai khác đầu ra tới 6.2e-3 so với tham chiếu chia đôi, 2 bước còn 2.5e-5 (test `halley_agrees_...`).
pub const CUSP_STEPS: usize = 2;
/// Giao điểm của shader (GĐ1b3b): quét `GAMUT_SCAN_STEPS` bước đều trên đường chiếu để tìm t đầu tiên ra ngoài gam, rồi chia đôi
/// `GAMUT_BISECT_STEPS` lần trong đoạn đó (cùng định nghĩa "giao điểm đầu tiên" với `clip_bisect`, tham chiếu của dự án, chỉ khác bước quét
/// 256 thay vì 512). Thay bước Halley đơn của tác giả, vốn cho t > 1 (sai) ở dải hue 263,5 đến 266,5 độ gần cusp xanh dương: xem
/// docs/gd1/GD1b3b-results.md.
pub const GAMUT_SCAN_STEPS: usize = 256;
pub const GAMUT_BISECT_STEPS: usize = 20;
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

- [ ] **Bước 6: Thay `crates/edp-engine/src/shader.rs`** (giao điểm bằng quét rồi chia đôi; bỏ đa thức cusp, bước Halley và hằng `CUSP_STEPS` khỏi shader).

**`crates/edp-engine/src/shader.rs`**

````rust
//! Dựng mã WGSL cho một chuỗi phép. Mỗi phép là một đoạn trong một entry point duy nhất, giá trị giữ ở f32 trong
//! thanh ghi giữa các phép (không cắt giữa các giai đoạn, color-pipeline.md mục 1.3). Hằng số ma trận lấy từ
//! `reference::color` (cùng một nguồn số liệu) và in ra với độ chính xác f32; tham số thẩm mỹ lấy từ `params`.
use crate::params::*;
use crate::reference::color::*;
use crate::reference::gamut::{GAMUT_ALPHA, GAMUT_BISECT_STEPS, GAMUT_C_EPS, GAMUT_EPS_IN, GAMUT_SCAN_STEPS, LMSP_FROM_LAB_O, LMS_FROM_SRGB_O, SRGB_FROM_LMS_O};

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
    /// Phép có hàng xóm (GĐ1b3a): clarity và sharpen. Khi có một trong hai, pipeline chia lượt (`Stage`).
    pub clarity: bool,
    pub sharpen: bool,
    /// Khử nhiễu (GĐ1b3b): thêm lượt `Den` và lượt non-local means trước các lượt còn lại; các lượt đó đọc `Lab` đã khử nhiễu.
    pub denoise: bool,
}

/// Lượt của pipeline. `Whole` là lượt hợp nhất duy nhất khi không có phép lân cận (giống hệt các giai đoạn trước).
/// Có phép lân cận thì: (chỉ khi khử nhiễu) `Den` -> non-local means -> `Pre` (chỉ khi clarity) -> làm mờ -> `Mid` -> (chỉ khi sharpen)
/// làm mờ -> `Post`. Khi có khử nhiễu, các lượt `Whole`, `Pre`, `Mid` đọc `Lab` đã khử nhiễu (đổi lại RGB) thay vì ảnh nguồn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stage {
    Whole,
    Den,
    Pre,
    Mid,
    Post,
}

impl OpSig {
    /// Chữ ký không có phép nào (chỉ biến đổi đầu ra).
    pub fn none() -> OpSig {
        OpSig { wb: false, exposure: false, zones: false, contrast: false, curve: false, lut: false, sat: false, vib: false, hsl: false, grade: false, clarity: false, sharpen: false, denoise: false }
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

/// Lượt hợp nhất (không có clarity và sharpen).
pub fn build(sig: OpSig) -> String {
    build_stage(sig, Stage::Whole)
}

/// Dựng WGSL cho một lượt.
pub fn build_stage(sig: OpSig, stage: Stage) -> String {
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
    s.push_str(&format!("const GAMUT_SCAN_STEPS: i32 = {GAMUT_SCAN_STEPS};\nconst GAMUT_BISECT_STEPS: i32 = {GAMUT_BISECT_STEPS};\n"));
    s.push_str(&format!(
        "const COLOR_GATE_C: f32 = {};\nconst VIB_C_LO: f32 = {};\nconst VIB_C_HI: f32 = {};\nconst VIB_SKIN_HUE: f32 = {};\nconst VIB_SKIN_HALF: f32 = {};\nconst VIB_SKIN_PROTECT: f32 = {};\n",
        f(COLOR_GATE_C), f(VIB_C_LO), f(VIB_C_HI), f(VIB_SKIN_HUE), f(VIB_SKIN_HALF), f(VIB_SKIN_PROTECT)
    ));
    s.push_str(&format!("const HSL_HUE_RANGE: f32 = {};\nconst HSL_LUM_GAIN: f32 = {};\nconst SAT_POS_GAIN: f32 = {};\n", f(HSL_HUE_RANGE), f(HSL_LUM_GAIN), f(SAT_POS_GAIN)));
    s.push_str(&format!(
        "const GRADE_BALANCE_RANGE: f32 = {};\nconst GRADE_SPREAD: f32 = {};\nconst GRADE_WIDTH_MIN: f32 = {};\nconst GRADE_WIDTH_MAX: f32 = {};\nconst GRADE_MAX_CHROMA: f32 = {};\nconst GRADE_LUM_RANGE: f32 = {};\n",
        f(GRADE_BALANCE_RANGE), f(GRADE_SPREAD), f(GRADE_WIDTH_MIN), f(GRADE_WIDTH_MAX), f(GRADE_MAX_CHROMA), f(GRADE_LUM_RANGE)
    ));
    let hc = HSL_CENTERS;
    s.push_str(&format!(
        "const HSL_CENTERS: array<f32, 8> = array<f32, 8>({}, {}, {}, {}, {}, {}, {}, {});\n",
        f(hc[0]), f(hc[1]), f(hc[2]), f(hc[3]), f(hc[4]), f(hc[5]), f(hc[6]), f(hc[7])
    ));
    s.push_str(&format!(
        "const CLARITY_DETAIL_LIMIT: f32 = {};\nconst CLARITY_GAIN: f32 = {};\nconst SHARPEN_MASK_THRESHOLD_MAX: f32 = {};\nconst SHARPEN_MASK_WIDTH: f32 = {};\n",
        f(CLARITY_DETAIL_LIMIT), f(CLARITY_GAIN), f(SHARPEN_MASK_THRESHOLD_MAX), f(SHARPEN_MASK_WIDTH)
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
    rect: vec4<u32>,     // vùng tính mở rộng (halo) x, y, w, h trong ảnh nguồn; các lượt trung gian chạy trên vùng này
    detail: vec4<f32>,   // x: clarity (slider / 100), y: amount sharpen (slider / 100), z: masking sharpen (0..1)
    rect0: vec4<u32>,    // vùng vào của lượt khử nhiễu (rect mở rộng thêm halo khử nhiễu) x, y, w, h trong ảnh nguồn
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba16float, write>;
@group(0) @binding(2) var<uniform> P: Params;
@group(0) @binding(3) var<storage, read> curve_tab: array<f32>;
@group(0) @binding(4) var<storage, read> lut_tab: array<f32>;
@group(0) @binding(5) var out_a: texture_storage_2d<rgba32float, write>;
@group(0) @binding(6) var out_l: texture_storage_2d<r32float, write>;
@group(0) @binding(7) var in_a: texture_2d<f32>;
@group(0) @binding(8) var in_b: texture_2d<f32>;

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
    // atan2(0, 0) không xác định trong WGSL (D3D12 cho giá trị không hợp lệ, Vulkan cho 0); giá trị đó lan ra qua các kết quả trung gian f32 và phép làm mờ
    if (a == 0.0 && b == 0.0) {
        return 0.0;
    }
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
    let l2 = lab.x * (1.0 + g * d.z * HSL_LUM_GAIN);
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

// ---- Gamut mapping (spec GĐ1b2 mục 3.8): Björn Ottosson, "sRGB gamut clipping", adaptive L0 (xem reference/gamut.rs, giấy phép MIT
// cho công thức L0). Khác tác giả: hướng (a, b) luôn là vector đơn vị; từ GĐ1b3b giao điểm với biên gam tìm bằng quét rồi chia đôi
// (như tham chiếu CPU) thay cho đa thức cusp và bước Halley đơn, vốn cho t > 1 (sai) gần cusp xanh dương.
fn g_to_lab(rgb: vec3<f32>) -> vec3<f32> {
    let lms = mulm(G_LMS_FROM_SRGB_R0, G_LMS_FROM_SRGB_R1, G_LMS_FROM_SRGB_R2, rgb);
    let lp = vec3<f32>(cbrt_s(lms.x), cbrt_s(lms.y), cbrt_s(lms.z));
    return mulm(M_LAB_FROM_LMSP_R0, M_LAB_FROM_LMSP_R1, M_LAB_FROM_LMSP_R2, lp);
}

fn g_from_lab(lab: vec3<f32>) -> vec3<f32> {
    let lp = mulm(G_LMSP_FROM_LAB_R0, G_LMSP_FROM_LAB_R1, G_LMSP_FROM_LAB_R2, lab);
    return mulm(G_SRGB_FROM_LMS_R0, G_SRGB_FROM_LMS_R1, G_SRGB_FROM_LMS_R2, lp * lp * lp);
}

// Điểm t của đường chiếu L = L0 (1 - t) + t L1, C = t C1 (hướng đơn vị (a, b)) có nằm trong gam sRGB không.
fn g_ray_inside(a: f32, b: f32, l1: f32, c1: f32, l0: f32, t: f32) -> bool {
    let o = g_from_lab(vec3<f32>(l0 * (1.0 - t) + t * l1, t * c1 * a, t * c1 * b));
    return all(o >= vec3<f32>(0.0)) && all(o <= vec3<f32>(1.0));
}

// Giao điểm đầu tiên (từ phía trục xám) của đường chiếu với biên gam: quét GAMUT_SCAN_STEPS bước đều tìm t đầu tiên ra ngoài, rồi
// chia đôi GAMUT_BISECT_STEPS lần; trả về cận phía trong gam. Cùng định nghĩa với `clip_bisect` của bản tham chiếu CPU.
fn g_intersection(a: f32, b: f32, l1: f32, c1: f32, l0: f32) -> f32 {
    var lo = 0.0;
    var hi = 1.0;
    for (var i = 1; i <= GAMUT_SCAN_STEPS; i = i + 1) {
        let t = f32(i) / f32(GAMUT_SCAN_STEPS);
        if (!g_ray_inside(a, b, l1, c1, l0, t)) {
            hi = t;
            lo = f32(i - 1) / f32(GAMUT_SCAN_STEPS);
            break;
        }
    }
    for (var k = 0; k < GAMUT_BISECT_STEPS; k = k + 1) {
        let mid = 0.5 * (lo + hi);
        if (g_ray_inside(a, b, l1, c1, l0, mid)) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    return lo;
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
    // phép lân cận (GĐ1b3a): trọng số vùng tông giữa, clarity, mặt nạ và sharpen, theo từng giá trị L
    s.push_str(
        r#"
fn clarity_w(l: f32) -> f32 {
    return clamp(4.0 * l * (1.0 - l), 0.0, 1.0);
}

fn apply_clarity_l(l: f32, b: f32) -> f32 {
    let d = clamp(l - b, -CLARITY_DETAIL_LIMIT, CLARITY_DETAIL_LIMIT);
    return l + P.detail.x * CLARITY_GAIN * clarity_w(l) * d;
}

fn sharpen_mask(ad: f32) -> f32 {
    let m = P.detail.z;
    if (m <= 0.0) {
        return 1.0;
    }
    let lo = SHARPEN_MASK_THRESHOLD_MAX * m;
    return smoothstep(lo, lo + SHARPEN_MASK_WIDTH, ad);
}

fn apply_sharpen_l(l: f32, b: f32) -> f32 {
    let d = l - b;
    return l + P.detail.y * d * sharpen_mask(abs(d));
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
    s.push_str("\n@compute @workgroup_size(8, 8, 1)\nfn main(@builtin(global_invocation_id) gid: vec3<u32>) {\n");
    let gi = "    let gi = vec2<i32>(i32(gid.x), i32(gid.y));\n";
    match stage {
        Stage::Whole => {
            s.push_str("    if (gid.x >= P.region.z || gid.y >= P.region.w) {\n        return;\n    }\n");
            s.push_str(gi);
            push_src_load(&mut s, sig, "P.region");
            push_pre_ops(&mut s, sig);
            push_mid_ops(&mut s, sig);
            push_output_store(&mut s);
        }
        Stage::Den => {
            s.push_str("    if (gid.x >= P.rect0.z || gid.y >= P.rect0.w) {\n        return;\n    }\n");
            s.push_str(gi);
            s.push_str("    let px = vec2<i32>(i32(P.rect0.x + gid.x), i32(P.rect0.y + gid.y));\n    var rgb = textureLoad(src, px, 0).rgb;\n");
            push_base_ops(&mut s, sig);
            s.push_str("    textureStore(out_a, gi, vec4<f32>(to_oklab(rgb), 1.0));\n");
        }
        Stage::Pre => {
            s.push_str("    if (gid.x >= P.rect.z || gid.y >= P.rect.w) {\n        return;\n    }\n");
            s.push_str(gi);
            push_src_load(&mut s, sig, "P.rect");
            push_pre_ops(&mut s, sig);
            s.push_str("    textureStore(out_a, gi, vec4<f32>(rgb, 1.0));\n    textureStore(out_l, gi, vec4<f32>(to_oklab(rgb).x, 0.0, 0.0, 0.0));\n");
        }
        Stage::Mid => {
            let inter = sig.sharpen;
            if inter {
                s.push_str("    if (gid.x >= P.rect.z || gid.y >= P.rect.w) {\n        return;\n    }\n");
            } else {
                s.push_str("    if (gid.x >= P.region.z || gid.y >= P.region.w) {\n        return;\n    }\n");
            }
            s.push_str(gi);
            if sig.clarity {
                if inter {
                    s.push_str("    let q = gi;\n");
                } else {
                    s.push_str("    let q = vec2<i32>(i32(gid.x + P.region.x - P.rect.x), i32(gid.y + P.region.y - P.rect.y));\n");
                }
                s.push_str("    var rgb = textureLoad(in_a, q, 0).rgb;\n    let bl = textureLoad(in_b, q, 0).r;\n");
                s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = apply_clarity_l(lab.x, bl);\n        rgb = from_oklab(lab);\n    }\n");
            } else {
                push_src_load(&mut s, sig, "P.rect");
                push_pre_ops(&mut s, sig);
            }
            push_mid_ops(&mut s, sig);
            if inter {
                s.push_str("    textureStore(out_a, gi, vec4<f32>(rgb, 1.0));\n    textureStore(out_l, gi, vec4<f32>(to_oklab(rgb).x, 0.0, 0.0, 0.0));\n");
            } else {
                push_output_store(&mut s);
            }
        }
        Stage::Post => {
            s.push_str("    if (gid.x >= P.region.z || gid.y >= P.region.w) {\n        return;\n    }\n");
            s.push_str(gi);
            s.push_str("    let q = vec2<i32>(i32(gid.x + P.region.x - P.rect.x), i32(gid.y + P.region.y - P.rect.y));\n");
            s.push_str("    var rgb = textureLoad(in_a, q, 0).rgb;\n    let bl = textureLoad(in_b, q, 0).r;\n");
            s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = apply_sharpen_l(lab.x, bl);\n        rgb = from_oklab(lab);\n    }\n");
            push_output_store(&mut s);
        }
    }
    s.push_str("}\n");
    s
}

/// Đọc pixel nguồn của lượt `Whole`, `Pre`, `Mid`: không khử nhiễu thì từ ảnh nguồn tại `origin` + gid; có khử nhiễu thì từ `Lab`
/// đã khử nhiễu (cùng kích thước với vùng tính của lượt, nên toạ độ là gid), đổi lại RGB tuyến tính.
fn push_src_load(s: &mut String, sig: OpSig, origin: &str) {
    if sig.denoise {
        s.push_str("    var rgb = from_oklab(textureLoad(src, gi, 0).xyz);\n");
    } else {
        s.push_str(&format!("    let px = vec2<i32>(i32({origin}.x + gid.x), i32({origin}.y + gid.y));\n    var rgb = textureLoad(src, px, 0).rgb;\n"));
    }
}

/// Cân bằng trắng và phơi sáng.
fn push_base_ops(s: &mut String, sig: OpSig) {
    if sig.wb {
        s.push_str("    rgb = mulm(P.wb0.xyz, P.wb1.xyz, P.wb2.xyz, rgb);\n");
    }
    if sig.exposure {
        s.push_str("    rgb = rgb * exp2(P.exposure);\n");
    }
}

/// Cân bằng trắng, phơi sáng (trừ khi đã làm ở lượt `Den`), vùng tông, contrast và đường cong (các phép từng pixel trước clarity).
fn push_pre_ops(s: &mut String, sig: OpSig) {
    if !sig.denoise {
        push_base_ops(s, sig);
    }
    if sig.zones {
        s.push_str("    rgb = rgb * exp2(zone_ev(dot(Y_ROW, rgb)));\n");
    }
    if sig.contrast || sig.curve {
        s.push_str("    {\n        var lab = to_oklab(rgb);\n        lab.x = tone_value(lab.x);\n        rgb = from_oklab(lab);\n    }\n");
    }
}

/// Phép màu, gamut mapping và LUT (các phép từng pixel sau clarity).
fn push_mid_ops(s: &mut String, sig: OpSig) {
    if sig.sat || sig.vib || sig.hsl || sig.grade {
        s.push_str("    {\n        var lab = to_oklab(rgb);\n");
        if sig.sat {
            s.push_str("        let ks = select(1.0 + P.color.x, 1.0 + SAT_POS_GAIN * P.color.x, P.color.x > 0.0);\n        lab = vec3<f32>(lab.x, lab.y * ks, lab.z * ks);\n");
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
}

/// Biến đổi đầu ra (sang sRGB, mã hóa, cắt) và ghi vào `dst`.
fn push_output_store(s: &mut String) {
    s.push_str(
        r#"    let so = mulm(M_2020_SRGB_R0, M_2020_SRGB_R1, M_2020_SRGB_R2, rgb);
    let oc = clamp(vec3<f32>(srgb_encode(so.x), srgb_encode(so.y), srgb_encode(so.z)), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst, gi, vec4<f32>(oc, 1.0));
"#,
    );
}

/// Lượt làm mờ Gaussian tách trục trên một mặt phẳng r32float (spec GĐ1b3a mục 3.3): kẹp biên, chuẩn hóa chia tổng trọng số,
/// thứ tự cộng cố định (i tăng dần) để tile và ảnh nguyên giống từng bit.
pub fn build_blur() -> String {
    r#"
struct BlurParams {
    size: vec2<u32>,
    radius: u32,
    axis: u32,       // 0: ngang, 1: dọc
    sigma: f32,
    pad0: f32,
    pad1: f32,
    pad2: f32,
};

@group(0) @binding(0) var bin: texture_2d<f32>;
@group(0) @binding(1) var bout: texture_storage_2d<r32float, write>;
@group(0) @binding(2) var<uniform> BP: BlurParams;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= BP.size.x || gid.y >= BP.size.y) {
        return;
    }
    let r = i32(BP.radius);
    let inv2s2 = 1.0 / (2.0 * BP.sigma * BP.sigma);
    let maxc = vec2<i32>(i32(BP.size.x) - 1, i32(BP.size.y) - 1);
    var sum = 0.0;
    var wsum = 0.0;
    for (var i = -r; i <= r; i = i + 1) {
        let w = exp(-f32(i * i) * inv2s2);
        var p = vec2<i32>(i32(gid.x), i32(gid.y));
        if (BP.axis == 0u) {
            p.x = clamp(p.x + i, 0, maxc.x);
        } else {
            p.y = clamp(p.y + i, 0, maxc.y);
        }
        sum = sum + w * textureLoad(bin, p, 0).r;
        wsum = wsum + w;
    }
    textureStore(bout, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(sum / wsum, 0.0, 0.0, 0.0));
}
"#
    .to_string()
}

/// Lượt non-local means (spec GĐ1b3b mục 3.3): đọc `Lab` (RGBA f32) của vùng vào, ghi `Lab` đã khử nhiễu của vùng ra (nhỏ hơn mỗi
/// phía DN_SEARCH_R + DN_PATCH_R trừ khi chạm biên ảnh). Toạ độ đọc kẹp về biên vùng vào (trùng biên ảnh ở nơi cần kẹp).
pub fn build_nlm() -> String {
    let (rs, rp) = (DN_SEARCH_R as i32, DN_PATCH_R as i32);
    let side = 2 * rp + 1;
    format!(
        r#"
const RS: i32 = {rs};
const RP: i32 = {rp};
const SIDE: i32 = {side};

struct NlmParams {{
    size: vec2<u32>,    // kích thước vùng ra
    size0: vec2<u32>,   // kích thước vùng vào
    off: vec2<u32>,     // toạ độ góc vùng ra trong vùng vào
    flags: vec2<u32>,   // x: khử luma, y: khử chroma
    h: vec2<f32>,       // h_L, h_C
    pad: vec2<f32>,
}};

@group(0) @binding(0) var nin: texture_2d<f32>;
@group(0) @binding(1) var nout: texture_storage_2d<rgba32float, write>;
@group(0) @binding(2) var<uniform> NP: NlmParams;

fn ld(p: vec2<i32>, maxc: vec2<i32>) -> vec3<f32> {{
    return textureLoad(nin, clamp(p, vec2<i32>(0, 0), maxc), 0).xyz;
}}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {{
    if (gid.x >= NP.size.x || gid.y >= NP.size.y) {{
        return;
    }}
    let maxc = vec2<i32>(i32(NP.size0.x) - 1, i32(NP.size0.y) - 1);
    let p = vec2<i32>(i32(gid.x + NP.off.x), i32(gid.y + NP.off.y));
    var pp: array<vec3<f32>, {n}>;
    for (var j = 0; j < SIDE; j = j + 1) {{
        for (var i = 0; i < SIDE; i = i + 1) {{
            pp[j * SIDE + i] = ld(p + vec2<i32>(i - RP, j - RP), maxc);
        }}
    }}
    let inv_n = 1.0 / {n}.0;
    let hl2 = NP.h.x * NP.h.x;
    let hc2 = NP.h.y * NP.h.y;
    var swl = 0.0;
    var sl = 0.0;
    var swc = 0.0;
    var sa = 0.0;
    var sb = 0.0;
    for (var oy = -RS; oy <= RS; oy = oy + 1) {{
        for (var ox = -RS; ox <= RS; ox = ox + 1) {{
            var dl = 0.0;
            var dc = 0.0;
            for (var j = 0; j < SIDE; j = j + 1) {{
                for (var i = 0; i < SIDE; i = i + 1) {{
                    let e = pp[j * SIDE + i] - ld(p + vec2<i32>(ox + i - RP, oy + j - RP), maxc);
                    dl = dl + e.x * e.x;
                    dc = dc + e.y * e.y + e.z * e.z;
                }}
            }}
            dl = dl * inv_n;
            dc = dc * inv_n;
            let c = ld(p + vec2<i32>(ox, oy), maxc);
            if (NP.flags.x != 0u) {{
                let wt = exp(-dl / hl2);
                swl = swl + wt;
                sl = sl + wt * c.x;
            }}
            if (NP.flags.y != 0u) {{
                let wt = exp(-(dl + dc) / hc2);
                swc = swc + wt;
                sa = sa + wt * c.y;
                sb = sb + wt * c.z;
            }}
        }}
    }}
    var o = ld(p, maxc);
    if (NP.flags.x != 0u) {{
        o.x = sl / swl;
    }}
    if (NP.flags.y != 0u) {{
        o.y = sa / swc;
        o.z = sb / swc;
    }}
    textureStore(nout, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(o, 1.0));
}}
"#,
        n = side * side
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_only_requested_ops() {
        let none = build(OpSig::none());
        assert!(!none.contains("exp2(P.exposure)") && !none.contains("tone_value(lab.x)") && !none.contains("lut_tetra(enc)"));
        assert!(!none.contains("mulm(P.wb0") && !none.contains("zone_ev(dot"));
        let all = build(OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true, clarity: false, sharpen: false, denoise: false });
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
    fn whole_stage_has_no_neighbor_code_paths_executed() {
        let w = build(OpSig::none());
        assert!(!w.contains("apply_clarity_l(lab.x") && !w.contains("apply_sharpen_l(lab.x") && !w.contains("textureStore(out_a"));
    }

    #[test]
    fn stages_split_the_ops_in_spec_order() {
        let all = OpSig { wb: true, exposure: true, zones: true, contrast: true, curve: true, lut: true, sat: true, vib: true, hsl: true, grade: true, clarity: true, sharpen: true, denoise: false };
        let pre = build_stage(all, Stage::Pre);
        assert!(pre.contains("textureStore(out_a") && pre.contains("textureStore(out_l") && pre.contains("tone_value(lab.x)"));
        assert!(!pre.contains("apply_clarity_l(lab.x") && !pre.contains("rgb = gamut_map(rgb)"));
        let mid = build_stage(all, Stage::Mid);
        let (c, col, g, l) = (mid.find("apply_clarity_l(lab.x").unwrap(), mid.find("lab = apply_hsl(lab)").unwrap(), mid.find("rgb = gamut_map(rgb)").unwrap(), mid.find("lut_tetra(enc)").unwrap());
        assert!(c < col && col < g && g < l, "clarity trước phép màu, gamut mapping, LUT");
        assert!(!mid.contains("mulm(P.wb0") && mid.contains("textureStore(out_a") && !mid.contains("textureStore(dst"));
        let post = build_stage(all, Stage::Post);
        assert!(post.contains("apply_sharpen_l(lab.x") && post.contains("textureStore(dst") && !post.contains("rgb = gamut_map(rgb)"));
        // chỉ sharpen: Mid chạy cả các phép tiền xử lý từ ảnh nguồn; chỉ clarity: Mid ghi thẳng đầu ra
        let only_sharp = OpSig { wb: true, sharpen: true, ..OpSig::none() };
        let m2 = build_stage(only_sharp, Stage::Mid);
        assert!(m2.contains("mulm(P.wb0") && m2.contains("textureLoad(src") && !m2.contains("apply_clarity_l(lab.x") && m2.contains("textureStore(out_a"));
        let only_clar = OpSig { clarity: true, ..OpSig::none() };
        let m3 = build_stage(only_clar, Stage::Mid);
        assert!(m3.contains("apply_clarity_l(lab.x") && m3.contains("textureStore(dst") && !m3.contains("textureStore(out_a"));
    }

    #[test]
    fn blur_shader_has_the_documented_loop() {
        let b = build_blur();
        assert!(b.contains("exp(-f32(i * i) * inv2s2)") && b.contains("sum / wsum") && b.contains("clamp(p.x + i, 0, maxc.x)"));
    }

    #[test]
    fn matrices_and_parameters_are_printed_as_f32_literals() {
        let s = build(OpSig::none());
        assert!(s.contains("const M_2020_SRGB_R0: vec3<f32> = vec3<f32>("));
        assert!(s.contains("const SH_LO: f32 = -5.0;") && s.contains("const MID_GRAY: f32 = 0.18;"));
        assert!(!s.contains("NaN") && !s.contains("inf"));
    }
    #[test]
    fn denoise_stages_move_base_ops_to_den_and_read_lab() {
        let sig = OpSig { wb: true, exposure: true, zones: true, denoise: true, ..OpSig::none() };
        let den = build_stage(sig, Stage::Den);
        assert!(den.contains("P.rect0") && den.contains("mulm(P.wb0") && den.contains("exp2(P.exposure)") && den.contains("textureStore(out_a, gi, vec4<f32>(to_oklab(rgb), 1.0))"));
        assert!(!den.contains("zone_ev(dot"));
        let whole = build_stage(sig, Stage::Whole);
        assert!(whole.contains("from_oklab(textureLoad(src, gi, 0).xyz)") && whole.contains("zone_ev(dot"));
        assert!(!whole.contains("mulm(P.wb0") && !whole.contains("exp2(P.exposure)"));
        let plain = build_stage(OpSig { wb: true, exposure: true, ..OpSig::none() }, Stage::Whole);
        assert!(plain.contains("mulm(P.wb0") && plain.contains("textureLoad(src, px, 0)") && !plain.contains("from_oklab(textureLoad(src, gi"));
    }

    #[test]
    fn nlm_shader_uses_the_parameter_constants() {
        let w = build_nlm();
        assert!(w.contains(&format!("const RS: i32 = {DN_SEARCH_R};")) && w.contains(&format!("const RP: i32 = {DN_PATCH_R};")));
        assert!(w.contains("array<vec3<f32>, 25>") && w.contains("exp(-(dl + dc) / hc2)") && w.contains("exp(-dl / hl2)"));
    }
}
````

- [ ] **Bước 7: Test lib, gamut và toàn bộ test GPU trước golden.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-core -p edp-engine --lib --release -j 2 -- --test-threads=1 2>&1 | grep -E "test result|FAILED|panicked|^warning|^error"
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-engine --test gamut_parity --test b1_parity --test b2_parity --test b3_parity --test b3b_parity --test gpu_parity --release -j 2 -- --test-threads=1 --nocapture 2>&1 | grep -E "Running|test result|FAILED|panicked|quét|backend .*: [0-9]+ ca"
```

Kỳ vọng: `edp-core` 17, `edp-engine` lib `106 passed`; `gamut_parity` `1 passed` với quét xanh dương 7200 màu: ΔE2000 tối đa `0.022648` (Vulkan), `0.022649` (D3D12 và WARP), lệch 1 bậc; quét rộng `0.059036`/`0.059035`, lệch 1 bậc; `b1_parity` 63 ca `0.105503`; `b3_parity` 10 ca `0.111346`; `b3b_parity` 8 ca `0.093731`; mọi test đạt. Golden chưa sinh lại nên chưa chạy `golden`.

- [ ] **Bước 8: Thay hai ví dụ trình duyệt** (thêm hai ca quét màu, chỉ so với tham chiếu CPU).

**`crates/edp-engine/examples/export_web_inputs.rs`**

````rust
//! Xuất đầu vào thử cho trình duyệt: ảnh (.f32 little-endian), LUT (.cube) và manifest.json, cho mọi ca của `cases()` trên các ảnh
//! golden cho mọi ca của `detail_cases()` trên ảnh `detail640` (640x400, nhân Gaussian có nhiều tap; không có golden) cho mọi ca của `denoise_cases()` trên ảnh `denoise64` (có golden) và cho hai ảnh quét màu `gamut_wide`, `gamut_blue` với Recipe rỗng (không có golden).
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
                "scale": 1.0,
            }));
        }
    }
    // ca clarity và sharpen trên ảnh lớn (so với tham chiếu CPU, không có golden)
    let big = detail_image(640, 400);
    let big_bytes: Vec<u8> = big.data.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(dir.join("detail640.f32"), big_bytes).unwrap();
    for (name, recipe, scale) in detail_cases() {
        let cube_name = recipe.lut.as_ref().map(|l| format!("{}.cube", l.id));
        if let (Some(cn), Some(lut)) = (&cube_name, lut_for(&recipe)) {
            if written.insert(cn.clone()) {
                std::fs::write(dir.join(cn), lut.to_cube_text(cn)).unwrap();
            }
        }
        cases_json.push(json!({
            "key": format!("{name}__detail640"),
            "width": big.width,
            "height": big.height,
            "input": "detail640.f32",
            "recipe": serde_json::to_string(&recipe).unwrap(),
            "cube": cube_name.unwrap_or_default(),
            "scale": scale,
        }));
    }
    // ca khử nhiễu trên ảnh `denoise64` (có golden)
    let dimg = denoise_golden_image();
    let dbytes: Vec<u8> = dimg.data.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(dir.join(format!("{DENOISE_GOLDEN_NAME}.f32")), dbytes).unwrap();
    for (name, recipe) in denoise_cases() {
        let cube_name = recipe.lut.as_ref().map(|l| format!("{}.cube", l.id));
        if let (Some(cn), Some(lut)) = (&cube_name, lut_for(&recipe)) {
            if written.insert(cn.clone()) {
                std::fs::write(dir.join(cn), lut.to_cube_text(cn)).unwrap();
            }
        }
        cases_json.push(json!({
            "key": format!("{name}__{DENOISE_GOLDEN_NAME}"),
            "width": dimg.width,
            "height": dimg.height,
            "input": format!("{DENOISE_GOLDEN_NAME}.f32"),
            "recipe": serde_json::to_string(&recipe).unwrap(),
            "cube": cube_name.unwrap_or_default(),
            "scale": 1.0,
        }));
    }
    // quét màu để thử gamut mapping (Recipe rỗng; chỉ so với tham chiếu CPU, không có golden)
    for (name, img) in [("gamut_wide", gamut_sweep_wide()), ("gamut_blue", gamut_sweep_blue())] {
        let bytes: Vec<u8> = img.data.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(dir.join(format!("{name}.f32")), bytes).unwrap();
        cases_json.push(json!({
            "key": format!("{name}__sweep"),
            "width": img.width,
            "height": img.height,
            "input": format!("{name}.f32"),
            "recipe": "{}",
            "cube": "",
            "scale": 1.0,
        }));
    }
    std::fs::write(dir.join("manifest.json"), serde_json::to_string_pretty(&json!({ "cases": cases_json })).unwrap()).unwrap();
    println!("đã ghi {} ca thử vào {}", cases_json.len(), dir.display());
}
````

**`crates/edp-engine/examples/compare_browser.rs`**

````rust
//! So kết quả render của trình duyệt (tệp .f32 sRGB mã hóa) với golden đã lưu VÀ trực tiếp với bản tham chiếu CPU f64
//! (ảnh vào qua f16, đúng hợp đồng lưu f16 của engine), trên mọi ca của `cases()`.
//! Dùng: cargo run -p edp-engine --example compare_browser -- <thư mục kết quả trình duyệt>
//! Gồm cả ca clarity và sharpen trên ảnh `detail640` (chỉ so với tham chiếu CPU, không có golden) ca khử nhiễu trên ảnh `denoise64` (golden và CPU) và hai ảnh quét màu gamut (chỉ so với CPU).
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
    // ca clarity và sharpen trên ảnh lớn: chỉ so với tham chiếu CPU f64 (ảnh vào qua f16)
    let big = detail_image(640, 400);
    for (name, recipe, scale) in detail_cases() {
        let key = format!("{name}__detail640");
        let lut = lut_for(&recipe);
        let bytes = match std::fs::read(dir.join(format!("{key}.f32"))) {
            Ok(b) => b,
            Err(e) => {
                println!("THIẾU {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let out = match ImageBuf::new(big.width, big.height, data) {
            Ok(o) => o,
            Err(e) => {
                println!("SAI KÍCH THƯỚC {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let cpu = edp_engine::reference::render_with(&recipe, lut.as_ref(), &big.quantize_f16(), edp_engine::reference::RenderOpts { scale }).unwrap();
        let dc = diff(&out, &cpu);
        worst_cpu = worst_cpu.max(dc.max_de2000);
        worst_cpu_level = worst_cpu_level.max(dc.max_level8);
        if !within_tolerance(&dc) {
            bad += 1;
            println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
        }
        count += 1;
    }
    // ca khử nhiễu trên ảnh `denoise64`: so với golden và tham chiếu CPU f64
    let dimg = denoise_golden_image();
    for (name, recipe) in denoise_cases() {
        let key = format!("{name}__{DENOISE_GOLDEN_NAME}");
        let lut = lut_for(&recipe);
        let golden = parse_golden(&std::fs::read(golden_dir.join(format!("{key}.edpg"))).expect("thiếu golden")).unwrap();
        let bytes = match std::fs::read(dir.join(format!("{key}.f32"))) {
            Ok(b) => b,
            Err(e) => {
                println!("THIẾU {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let out = match ImageBuf::new(dimg.width, dimg.height, data) {
            Ok(o) => o,
            Err(e) => {
                println!("SAI KÍCH THƯỚC {key}: {e}");
                bad += 1;
                continue;
            }
        };
        let d = diff(&out, &golden);
        let cpu = edp_engine::reference::render(&recipe, lut.as_ref(), &dimg.quantize_f16()).unwrap();
        let dc = diff(&out, &cpu);
        worst = worst.max(d.max_de2000);
        worst_level = worst_level.max(d.max_level8);
        worst_cpu = worst_cpu.max(dc.max_de2000);
        worst_cpu_level = worst_cpu_level.max(dc.max_level8);
        if !within_tolerance(&d) {
            bad += 1;
            println!("NGOÀI DUNG SAI {key}: ΔE2000 max {:.5}, lệch 8-bit {}", d.max_de2000, d.max_level8);
        }
        if !within_tolerance(&dc) {
            bad += 1;
            println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
        }
        count += 1;
    }
    // quét màu để thử gamut mapping (Recipe rỗng): chỉ so với tham chiếu CPU f64
    let empty = edp_core::Recipe::from_json("{}").unwrap();
    for (name, img) in [("gamut_wide", gamut_sweep_wide()), ("gamut_blue", gamut_sweep_blue())] {
        let key = format!("{name}__sweep");
        let bytes = match std::fs::read(dir.join(format!("{key}.f32"))) {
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
        let cpu = edp_engine::reference::render(&empty, None, &img.quantize_f16()).unwrap();
        let dc = diff(&out, &cpu);
        worst_cpu = worst_cpu.max(dc.max_de2000);
        worst_cpu_level = worst_cpu_level.max(dc.max_level8);
        if !within_tolerance(&dc) {
            bad += 1;
            println!("NGOÀI DUNG SAI SO VỚI CPU {key}: ΔE2000 max {:.5}, lệch 8-bit {}", dc.max_de2000, dc.max_level8);
        }
        count += 1;
    }
    println!("{count} ca so sánh, {bad} lỗi; so với golden: ΔE2000 tối đa {worst:.6}, lệch 8-bit tối đa {worst_level}; so với tham chiếu CPU f64: ΔE2000 tối đa {worst_cpu:.6}, lệch 8-bit tối đa {worst_cpu_level}");
    std::process::exit(if bad == 0 && count > 0 { 0 } else { 1 });
}
````

- [ ] **Bước 9: Sao lưu rồi sinh lại golden; ghi sai khác so với golden trước.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && mkdir -p /e/tools/tmp/golden_b3b_t3 && cp -r /e/Project/EDP/crates/edp-engine/tests/golden/. /e/tools/tmp/golden_b3b_t3/ && cargo run --release -q -j 2 -p edp-engine --example make_golden 2>&1 | tail -1 && cargo run --release -q -j 2 -p edp-engine --example golden_delta -- /e/tools/tmp/golden_b3b_t3 /e/Project/EDP/crates/edp-engine/tests/golden 2>&1 | tail -9
```

Kỳ vọng khi kiểm chứng: `đã ghi 386 golden`; bảng `golden_delta` cho từng ảnh (chart24, denoise64, gradient, gray_ramp, noise_hdr, noise_unit, sat_grid) với ΔE2000 tối đa trên các tệp đổi trong khoảng 0,06 đến 0,12 (lớn nhất 0.1192 ở `noise_hdr`) và 8-bit tối đa 1 (0 ở `gray_ramp`); khoảng 82 tệp giống từng byte và 304 tệp đổi. Nếu sai khác 8-bit tối đa lớn hơn 1 hoặc ΔE2000 tối đa lớn hơn 0,5 ở bất kỳ ảnh nào thì BLOCKED.

- [ ] **Bước 10: Test golden.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test -p edp-engine --test golden --release -j 2 -- --test-threads=1 --nocapture 2>&1 | grep -E "Running|test result|FAILED|panicked|so sánh golden|lệch giữa"
```

Kỳ vọng: `golden` `3 passed`; `1134 so sánh golden, ΔE2000 tối đa 0.154387`; `24 so sánh golden khử nhiễu, ΔE2000 tối đa 0.118834, lệch 8-bit tối đa 1; giữa backend 0.118928`; `lệch giữa backend ... 0.154380`.

- [ ] **Bước 11: Build wasm, xuất đầu vào và chạy lại hai trình duyệt** (lệnh như Task 3 Bước 7 và 8).

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo build -j 2 -p edp-wasm --target wasm32-unknown-unknown --release 2>&1 | tail -1 && rm -rf /e/Project/EDP/target/web-test && mkdir -p target/web-test && cp tools/browser-test/index.html target/web-test/ && wasm-bindgen --target web --out-dir target/web-test/pkg --out-name edp_wasm target/wasm32-unknown-unknown/release/edp_wasm.wasm && cargo run --release -j 2 -q -p edp-engine --example export_web_inputs -- target/web-test/inputs 2>&1 | tail -1
cd /e/Project/EDP && spikes/.venv/Scripts/python.exe tools/browser-test/run_browsers.py target/web-test
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && for b in chrome msedge; do echo "== $b"; cargo run --release -j 2 -q -p edp-engine --example compare_browser -- target/web-test/out/$b; echo "exit: $?"; done
```

Kỳ vọng: `đã ghi 398 ca thử`; hai trình duyệt `"error": null`; mỗi trình duyệt `398 ca so sánh, 0 lỗi; so với golden: ΔE2000 tối đa 0.101297, lệch 8-bit tối đa 1; so với tham chiếu CPU f64: ΔE2000 tối đa 0.111346, lệch 8-bit tối đa 1` và `exit: 0`.

- [ ] **Bước 12: Đo thời gian sau khi sửa** (cùng lệnh Bước 1) và ghi số "sau". Khi kiểm chứng: Vulkan 24 MP `neutral` khoảng 100 ms (trước: chưa đo bằng `bench`; ở `bench_denoise` tile 2048 trước khi sửa là 4,7 ms và sau khi sửa 95,8 ms), D3D12 24 MP `neutral` khoảng 150 ms (trước khi sửa: khoảng 5,9 ms ở tile 2048). Chỉ ghi nhận (DEC-018); đây là trường hợp xấu nhất (gần như toàn pixel ngoài gam).

- [ ] **Bước 13: Kiểm byte và báo cáo Task 4** (trạng thái; đầu ra Bước 1, 4, 7, 9, 10, 11, 12; nội dung `out/chrome.json` và `out/msedge.json`): controller chạy `gd1b3b_tool.py check 4` (so cả thư mục golden).


### Task 5: Đo hiệu năng 24 MP và công cụ gói ảnh duyệt

**Spec:** mục 3.7, 4 (đo hiệu năng). **Phụ thuộc:** Task 4. **Files:** tạo `crates/edp-engine/examples/bench_denoise.rs`, `crates/edp-engine/examples/review_denoise.rs`.

- [ ] **Bước 1: Tạo `crates/edp-engine/examples/bench_denoise.rs`.**

**`crates/edp-engine/examples/bench_denoise.rs`**

````rust
//! Số đo hiệu năng của khử nhiễu trên ảnh 24 MP (chỉ ghi nhận, không phải chỉ tiêu; Q-009 và DEC-018 vẫn hoãn).
//! Dùng: cargo run --release -p edp-engine --example bench_denoise -- [số lần đo, mặc định 2] [whole]
//! Mỗi Recipe được đo theo tile 2048x2048 (render cả ảnh rồi chờ GPU xong, không tính tải lên và đọc về); thêm đối số `whole`
//! thì đo cả ảnh một lần (tốn rất nhiều bộ nhớ trung gian và thời gian). In kèm ước lượng bộ nhớ trung gian f32 của một lần
//! dispatch (công thức từ kích thước vùng, không đo VRAM thật).
use edp_core::Recipe;
use edp_engine::gpu::AdapterSelector;
use edp_engine::params::{DN_PATCH_R, DN_SEARCH_R};
use edp_engine::reference::detail;
use edp_engine::testutil::noise;
use edp_engine::Renderer;
use std::time::Instant;

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// Số byte trung gian f32 của một lần dispatch: Lab vào (rgba32f trên vùng dw x dh), Lab ra (rgba32f trên vùng ew x eh), cộng phần của
/// clarity (A, L, B) và sharpen (C, Lc, B2) và tmp trên vùng ew x eh.
fn inter_bytes(clarity: bool, sharpen: bool, ew: u64, eh: u64, dw: u64, dh: u64) -> u64 {
    let px = ew * eh;
    let mut b = dw * dh * 16 + px * 16;
    if clarity {
        b += px * (16 + 4 + 4);
    }
    if sharpen {
        b += px * (16 + 4 + 4);
    }
    if clarity || sharpen {
        b += px * 4;
    }
    b
}

fn main() {
    let mut args = std::env::args().skip(1);
    let runs: usize = args.next().map(|s| s.parse().expect("số lần đo")).unwrap_or(2);
    let whole = args.next().as_deref() == Some("whole");
    let (w, h) = (6000u32, 4000u32);
    let img = noise(w, h, 0.0, 1.0, 99);
    let recipes: Vec<(&str, &str)> = vec![
        ("neutral", "{}"),
        ("denoise_luma_100", r#"{"detail":{"denoise":{"luma":100}}}"#),
        ("denoise_chroma_100", r#"{"detail":{"denoise":{"chroma":100}}}"#),
        ("denoise_50_50", r#"{"detail":{"denoise":{"luma":50,"chroma":50}}}"#),
        ("theme_clarity_sharpen_denoise", r#"{"detail":{"clarity":30,"sharpen":{"amount":60,"radius":1,"masking":20},"denoise":{"luma":15,"chroma":25}}}"#),
    ];
    let long_edge = w.max(h) as f64;
    let dn_halo = (DN_SEARCH_R + DN_PATCH_R) as u64;
    println!("{{\"image\": \"24MP (6000x4000)\", \"runs\": {runs}, \"dn_halo_px\": {dn_halo}, \"results\": [");
    let mut first = true;
    for (bname, sel) in [("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12())] {
        let mut r = pollster::block_on(Renderer::new(&sel)).expect(bname);
        let src = r.upload(&img).unwrap();
        r.flush();
        for (name, json) in &recipes {
            let recipe = Recipe::from_json(json).unwrap();
            let (c, s) = (recipe.detail.clarity != 0.0, recipe.detail.sharpen.amount != 0.0);
            let dn = recipe.detail.denoise.luma != 0.0 || recipe.detail.denoise.chroma != 0.0;
            let halo = (if c { detail::blur_radius(detail::clarity_sigma(long_edge)) } else { 0 } + if s { detail::blur_radius(detail::sharpen_sigma(recipe.detail.sharpen.radius, 1.0)) } else { 0 }) as u64;
            let mut results = Vec::new();
            let modes: Vec<(&str, u32, u32)> = if whole { vec![("whole", w, h), ("tiles_2048", 2048, 2048)] } else { vec![("tiles_2048", 2048, 2048)] };
            for (mode, tw, th) in modes {
                let go = |r: &mut Renderer| -> Result<(), String> {
                    let mut y = 0;
                    while y < h {
                        let hh = th.min(h - y);
                        let mut x = 0;
                        while x < w {
                            let ww = tw.min(w - x);
                            let _ = r.dispatch(&recipe, None, &src, x, y, ww, hh)?;
                            r.wait_idle();
                            x += ww;
                        }
                        y += hh;
                    }
                    Ok(())
                };
                if let Err(e) = go(&mut r) {
                    results.push(format!("{{\"mode\": \"{mode}\", \"error\": \"{e}\"}}"));
                    continue;
                }
                let mut ms = Vec::new();
                for _ in 0..runs {
                    let t = Instant::now();
                    go(&mut r).unwrap();
                    ms.push(t.elapsed().as_secs_f64() * 1e3);
                }
                let (ew, eh) = ((tw as u64 + 2 * halo).min(w as u64), (th as u64 + 2 * halo).min(h as u64));
                let dh_ = if dn { dn_halo } else { 0 };
                let (dw, dh) = ((ew + 2 * dh_).min(w as u64), (eh + 2 * dh_).min(h as u64));
                let mb = if dn { inter_bytes(c, s, ew, eh, dw, dh) } else if c || s { inter_bytes(c, s, ew, eh, 0, 0) - ew * eh * 16 } else { 0 };
                results.push(format!("{{\"mode\": \"{mode}\", \"compute_ms\": {:.1}, \"intermediate_mb\": {:.1}}}", median(&mut ms), mb as f64 / 1048576.0));
            }
            println!("{} {{\"backend\": \"{bname}\", \"adapter\": \"{}\", \"recipe\": \"{name}\", \"halo_px\": {}, \"runs\": [{}]}}", if first { " " } else { "," }, r.gpu.summary.name, halo + if dn { dn_halo } else { 0 }, results.join(", "));
            first = false;
        }
    }
    println!("]}}");
}
````

- [ ] **Bước 2: Tạo `crates/edp-engine/examples/review_denoise.rs`.**

**`crates/edp-engine/examples/review_denoise.rs`**

````rust
//! Gói ảnh duyệt gọn cho khử nhiễu (spec GĐ1b3b mục 3.7). Mỗi tệp PNG là một hàng các ô; mọi ô là một vùng cắt của cùng một ảnh đã
//! render ở độ phân giải đầy đủ của ảnh nguồn (render theo vùng, nên cũng thử luôn đường halo). Nhiễu chỉ thấy đúng ở độ phân giải
//! gốc, nên dùng ảnh RAW chưa thu nhỏ (`tools/raw-bridge/raw_to_f32.py` KHÔNG có `--long-edge`).
//! Dùng: cargo run --release -p edp-engine --example review_denoise -- <thư mục đích> [tệp.f32 [exposure_ev [x y]]]
//! Không có tệp .f32 thì dùng ảnh tổng hợp `denoise_image(1600, 1066)`. `x y` là góc trên trái của vùng cắt 400x300 (mặc định: giữa ảnh).
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::testutil::denoise_image;
use edp_engine::Renderer;
use std::path::{Path, PathBuf};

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
    let data: Vec<f32> = std::fs::read(path).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// Một hàng ô: mỗi Recipe JSON được render theo vùng (x, y, cw, ch) của `src`, rồi phóng `zoom` lần (gần nhất) và ghép.
#[allow(clippy::too_many_arguments)]
fn row(r: &mut Renderer, src: &edp_engine::GpuImage, jsons: &[String], region: (u32, u32, u32, u32), zoom: u32, path: &Path) {
    let (x, y, cw, ch) = region;
    let gap = 6u32;
    let (tw, th) = (cw * zoom, ch * zoom);
    let n = jsons.len() as u32;
    let (w, h) = (n * tw + (n + 1) * gap, th + 2 * gap);
    let mut canvas = vec![32u8; (w * h * 3) as usize];
    for (i, j) in jsons.iter().enumerate() {
        let recipe = Recipe::from_json(j).unwrap();
        let out = pollster::block_on(r.render_region_with(&recipe, None, src, x, y, cw, ch, RenderOpts::default())).unwrap();
        let px = to_rgb8(&out);
        let x0 = gap + i as u32 * (tw + gap);
        for yy in 0..th {
            for xx in 0..tw {
                let s = (((yy / zoom) * cw + xx / zoom) * 3) as usize;
                let d = (((gap + yy) * w + x0 + xx) * 3) as usize;
                canvas[d..d + 3].copy_from_slice(&px[s..s + 3]);
            }
        }
    }
    write_png(path, w, h, &canvas);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("cần thư mục đích"));
    let (mut img, label) = match args.next() {
        Some(p) => (read_raw_f32(&PathBuf::from(&p)), p),
        None => (denoise_image(1600, 1066), "ảnh tổng hợp denoise_image(1600, 1066)".to_string()),
    };
    let ev: f64 = args.next().map(|s| s.parse().expect("exposure_ev là số")).unwrap_or(0.0);
    let k = 2f64.powf(ev) as f32;
    img = ImageBuf::new(img.width, img.height, img.data.iter().map(|v| v * k).collect()).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let src = r.upload(&img).unwrap();
    let (cw, ch) = (400.min(img.width), 300.min(img.height));
    let (rx, ry) = match (args.next(), args.next()) {
        (Some(a), Some(b)) => (a.parse::<u32>().expect("x").min(img.width - cw), b.parse::<u32>().expect("y").min(img.height - ch)),
        _ => ((img.width - cw) / 2, (img.height - ch) / 2),
    };
    let region = (rx, ry, cw, ch);
    let dn = |l: i32, c: i32| format!(r#"{{"detail":{{"denoise":{{"luma":{l},"chroma":{c}}}}}}}"#);
    row(&mut r, &src, &[dn(0, 0), dn(20, 0), dn(40, 0), dn(70, 0), dn(100, 0)], region, 1, &out.join("1_luma.png"));
    row(&mut r, &src, &[dn(0, 0), dn(0, 20), dn(0, 40), dn(0, 70), dn(0, 100)], region, 1, &out.join("2_chroma.png"));
    row(&mut r, &src, &[dn(0, 0), dn(10, 20), dn(20, 25), dn(50, 50), dn(100, 100)], region, 1, &out.join("3_chu_de_va_ket_hop.png"));
    let zoom_region = (region.0 + cw / 2 - 80.min(cw / 2), region.1 + ch / 2 - 60.min(ch / 2), 160.min(cw), 120.min(ch));
    row(&mut r, &src, &[dn(0, 0), dn(40, 0), dn(100, 0), dn(0, 70), dn(70, 70)], zoom_region, 3, &out.join("4_zoom_x3_luma40_luma100_chroma70_ca_hai70.png"));
    let both = r#"{"detail":{"clarity":30,"sharpen":{"amount":60,"radius":1,"masking":20},"denoise":{"luma":20,"chroma":25}}}"#.to_string();
    let no_dn = r#"{"detail":{"clarity":30,"sharpen":{"amount":60,"radius":1,"masking":20}}}"#.to_string();
    row(&mut r, &src, &[dn(0, 0), no_dn, both], region, 1, &out.join("5_cung_clarity_sharpen.png"));
    let md = format!(
        "# Gói ảnh duyệt gọn GĐ1b3b (khử nhiễu)\n\nNguồn: {label}; tăng sáng {ev:+} EV. Mỗi tệp là một hàng ô; mọi ô cắt từ cùng một vùng {cw}x{ch} tại ({rx}, {ry}) (tệp 4 phóng 3 lần vùng giữa), ảnh render ở độ phân giải đầy đủ của nguồn ({}x{}).\n\n\
- `1_luma.png`: luma 0 (gốc), 20, 40, 70, 100 (chroma 0).\n\
- `2_chroma.png`: chroma 0 (gốc), 20, 40, 70, 100 (luma 0): nhìn vệt màu và màu có bị nhạt hay tràn qua cạnh.\n\
- `3_chu_de_va_ket_hop.png`: gốc, (luma 10, chroma 20), (20, 25) là khoảng của các chủ đề, (50, 50), (100, 100).\n\
- `4_zoom_x3_...png`: vùng giữa phóng 3 lần: gốc, luma 40, luma 100, chroma 70, cả hai 70. Nhìn hạt nhiễu, chi tiết da và cạnh.\n\
- `5_cung_clarity_sharpen.png`: gốc, clarity 30 cộng sharpen (60, 1, 20) không khử nhiễu, và cùng clarity cộng sharpen có khử nhiễu (20, 25): khử nhiễu chạy trước nên clarity và sharpen không khuếch đại nhiễu.\n\nHướng dẫn chấm chroma (cần thấy, không được thấy, cách chọn cột): docs/gd1/GD1b3b-huong-dan-duyet-chroma.md.\n",
        img.width, img.height
    );
    std::fs::write(out.join("README.md"), md).unwrap();
    println!("đã ghi 5 ảnh và README.md vào {}", out.display());
}
````

- [ ] **Bước 3: Đo hiệu năng** (không chạy việc nào khác trên GPU khi đang đo; mất vài phút).

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo run --release -q -j 2 -p edp-engine --example bench_denoise -- 2 2>&1
```

Kỳ vọng khi kiểm chứng (chỉ ghi nhận, không phải ngưỡng; sau khi sửa gamut mapping ở Task 4): nvidia_vulkan tile 2048: neutral khoảng 96 ms (ảnh thử gần như toàn pixel ngoài gam); `denoise_luma_100`, `denoise_chroma_100`, `denoise_50_50` khoảng 5250 ms; `theme_clarity_sharpen_denoise` khoảng 6260 ms; bộ nhớ trung gian ước lượng 128,9 MB (khử nhiễu) và 400,8 MB (cùng clarity và sharpen). nvidia_dx12: neutral khoảng 112 ms; khoảng 700 ms (khử nhiễu) và 1125 ms (cùng clarity và sharpen). (Trước khi sửa gamut mapping: Vulkan neutral 4,7 ms, khử nhiễu khoảng 5000 ms, cùng clarity và sharpen khoảng 5750 ms; D3D12 neutral 5,9 ms, khoảng 535 ms và 773 ms.) Implementer ghi số của mình; nếu Vulkan không chậm hơn D3D12 khoảng 10 lần thì ghi nhận đúng số đo.

- [ ] **Bước 4: Tạo gói ảnh duyệt trên ảnh tổng hợp** (chỉ để kiểm công cụ chạy; gói trên ảnh RAW thật do controller làm).

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo run --release -q -j 2 -p edp-engine --example review_denoise -- target/review/b3b-synthetic 2>&1 | tail -1 && ls -l target/review/b3b-synthetic
```

Kỳ vọng: `đã ghi 5 ảnh và README.md vào target/review/b3b-synthetic`; 5 tệp PNG và `README.md`. Mở được và xem được ảnh tổng hợp (ảnh do mã sinh ra, được phép xem): trong `1_luma.png`, nhiễu giảm dần từ trái sang phải, cạnh ô vuông vẫn rõ.

- [ ] **Bước 5: Kiểm byte và báo cáo Task 5** (trạng thái; đầu ra Bước 3 và 4; đưa số đo hiệu năng vào báo cáo): controller chạy `gd1b3b_tool.py check 5`.


### Task 6: Kết quả, tài liệu và bàn giao duyệt bằng mắt

**Spec:** mục 5 (tiêu chí 1 đến 4, 6, 7). **Phụ thuộc:** Task 5. **Files:** tạo `docs/gd1/GD1b3b-results.md`, `docs/gd1/GD1b3b.json`; sửa `CLAUDE.md`, `docs/architecture/architecture.md` (dòng ghi chú, không đổi trạng thái ADR).

- [ ] **Bước 1: Chạy toàn bộ test và ghi số.**

```bash
source /e/tools/edp-env.sh && export CARGO_INCREMENTAL=0 && cd /e/Project/EDP && cargo test --workspace -j 2 -- --test-threads=1 2>&1 | grep -E "Running|running [0-9]+ tests|test result|FAILED|panicked"
```

Kỳ vọng: `edp_core` 17; `edp_engine` lib 106; `b1_parity` 4; `b2_parity` 5; `b3_parity` 4; `b3b_parity` 4; `gamut_parity` 1; `golden` 3; `gpu_parity` 3; `edp_wasm` 0; không lỗi. Nếu gặp `os error 1455` thì chạy lại tối đa 2 lần và ghi vào mục Phát hiện.

- [ ] **Bước 2: Đo kích thước wasm** (`ls -l` trên `target/wasm32-unknown-unknown/release/edp_wasm.wasm` và `target/web-test/pkg/edp_wasm_bg.wasm`).

- [ ] **Bước 3: Viết `docs/gd1/GD1b3b-results.md`** (tiếng Việt; mọi số lấy từ lệnh của Task 1 đến 5, ghi tên lệnh). Cấu trúc bắt buộc:

```markdown
# GĐ1b3b — Kết quả: khử nhiễu (non-local means)

Ngày: <ngày>. Spec: docs/superpowers/specs/2026-11-10-edp-gd1b3b-denoise-design.md. Plan: docs/superpowers/plans/2026-11-10-edp-gd1b3b-denoise.md.

Máy: <như GD1b3a-results.md>.

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | cargo test --workspace và build wasm32 đạt | PASS/FAIL/BLOCKED | <số test theo binary, Task 6 Bước 1; wasm Task 4 Bước 11> |
| 2 | Kiểm 0: 378 golden giữ giống từng byte | PASS/FAIL/BLOCKED | <Task 3 Bước 5: 378 giống, 8 mới> |
| 3 | Test tính chất đạt trên CPU và GPU, gồm tile có halo giống từng bit | PASS/FAIL/BLOCKED | <tên test: denoise.rs (6), reference/mod.rs (3), b3b_parity (4)> |
| 4 | GPU khớp CPU f64 trên 5 backend trong dung sai | PASS/FAIL/BLOCKED | <ΔE2000 và lệch 8-bit theo backend: Task 2 Bước 4; golden khử nhiễu 24 so sánh: Task 3 Bước 6; trình duyệt 396 ca: Task 3 Bước 8> |
| 5 | Chủ dự án duyệt bằng mắt gói ảnh và chốt tham số | PENDING_OWNER | gói ảnh trên ảnh RAW chưa tạo; gói tổng hợp ở target/review/b3b-synthetic |
| 6 | Tài liệu này và GD1b3b.json | PASS | tệp này |
| 7 | Lệch gamut mapping gần cusp xanh dương được sửa | PASS/FAIL/BLOCKED | <Task 4 Bước 4 (hỏng trước), Bước 7 (đạt sau, 5 backend), Bước 9 (golden đổi), Bước 11 (trình duyệt 398 ca)> |

Tổng: <số PASS>/7; tiêu chí 5 đang PENDING_OWNER nên (b3b) CHƯA được tuyên bố đóng.

## Kết quả đo
<bảng theo backend: ΔE2000 tối đa, lệch 8-bit tối đa, số ca; golden (1134 và 24 so sánh); trình duyệt; kích thước wasm; số đo test tính chất (RMS, bậc cạnh, a sát cạnh màu)>

## Hiệu năng 24 MP (chỉ ghi nhận, không có ngưỡng đạt)
<bảng từ Task 5 Bước 3, hai backend; nêu rõ bộ nhớ trung gian là ước lượng theo công thức, không phải VRAM đo; nêu chênh lệch Vulkan và D3D12>

## Phát hiện
1. Lệch gamut mapping gần cusp xanh dương (có sẵn từ (b2)), đã sửa ở Task 4: <mô tả theo mục khai báo số 2 của plan; số đo 46,5 bậc / 219 màu trên 7200 là của controller ở workspace thử, còn số 4,98649 ΔE2000 và 47 bậc là của implementer ở Task 4 Bước 4; nêu golden đổi (số tệp, ΔE2000 tối đa, lệch 8-bit tối đa), chi phí tính tăng (số trước và sau) và việc b2 PASS trước đó dựa trên quét thô>.
2. Chroma 100 trộn một phần qua cạnh màu cực mạnh: <mục khai báo số 3>.
3. <mọi điều quan sát khác; chỉ ghi điều đo được>

## Khai báo giới hạn và điểm lệch
<chép 9 điểm "Chỗ cố ý ngoài spec" của plan (điểm 2 đã được sửa), kèm giới hạn của spec mục 3.5: khử nhiễu trên ảnh đã demosaic của rawpy, không phải nhiễu thô cảm biến; chroma một lượt có thể chưa hết vệt màu to; mới kiểm trên ảnh tổng hợp, chưa trên ảnh RAW thật>

## Việc chờ chủ dự án
1. Gói ảnh gọn trên ảnh RAW chưa thu nhỏ (`DSC_0995.NEF` +2 EV, và `KIM09957 BANG LANG TIM.arw` +0,5 EV) bằng `review_denoise`; chủ dự án xem và nêu tham số cần chỉnh (DN_H_LUMA_MAX, DN_H_CHROMA_MAX, cửa sổ tìm, mảnh).
2. Quyết định về lệch gamut mapping gần xanh dương (sửa GPU hay đổi tham chiếu): việc riêng ngoài (b3b).
```

- [ ] **Bước 4: Viết `docs/gd1/GD1b3b.json`** (UTF-8, không BOM, công cụ Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd1/GD1b3b.json',encoding='utf-8'))"`): khóa `phase` ("GD1b3b"), `date`, `criteria` (c1 đến c6, giá trị `PASS`/`FAIL`/`BLOCKED`/`PENDING_OWNER`), `numbers` (tests theo binary; `max_de2000` và `max_level8` theo backend; trình duyệt; `bench` các số của Task 4; `wasm_bytes`), `findings`, `pending_owner`.
- [ ] **Bước 5: Sửa `docs/gd1/GD1b2-gamut-notes.md`:** thêm cuối tệp mục `## Cập nhật GĐ1b3b` (tiếng Việt, 6 đến 10 dòng): shader không còn dùng đa thức cusp và bước Halley, giao điểm tìm bằng quét 256 bước rồi chia đôi 20 lần (cùng định nghĩa với `clip_bisect`); lý do (lệch tới 46,5 bậc ở dải hue 263,5° đến 266,5°, quét thô của (b2) không thấy); `clip_halley` và `CUSP_STEPS` còn ở `reference/gamut.rs` chỉ để chẩn đoán; golden sinh lại; trỏ tới `docs/gd1/GD1b3b-results.md`. Không sửa các mục có sẵn.
- [ ] **Bước 5b: Sửa `CLAUDE.md`:** thêm một dòng trạng thái GĐ1b3b (kết quả, tiêu chí 5 PENDING_OWNER, đường dẫn `docs/gd1/GD1b3b-results.md`); thêm vào bảng bản đồ tài liệu một dòng "Spec GĐ1b3b (khử nhiễu non-local means): đã duyệt 2026-11-10; plan: docs/superpowers/plans/2026-11-10-edp-gd1b3b-denoise.md; kết quả: docs/gd1/GD1b3b-results.md" kèm liên kết spec, plan, kết quả và [hướng dẫn duyệt chroma](docs/gd1/GD1b3b-huong-dan-duyet-chroma.md) theo cùng định dạng các dòng GĐ1b3a. Không sửa dòng nào khác.
- [ ] **Bước 6: Sửa `docs/architecture/architecture.md`:** cuối ADR-005 thêm một dòng bắt đầu `- **Kiểm chứng GĐ1b3b (<ngày>):**` nêu: khử nhiễu non-local means (luma và chroma) trong chuỗi nhiều lượt f32 với halo đã chạy trên 5 backend (số), tile có halo giống từng bit, giao điểm gamut mapping của shader đổi sang quét rồi chia đôi (sửa lệch gần cusp xanh dương), tiêu chí duyệt bằng mắt đang PENDING_OWNER. **Không đổi dòng `Trạng thái`.**
- [ ] **Bước 7: Báo cáo Task 6** (trạng thái; tệp đã tạo/sửa; đầu ra Bước 1).

---

## Tự rà soát plan (người lập plan)

1. **Phủ spec:** mục 2 (1) → Task 1; (2), (3) → Task 2; (4) → Task 1, 2, 3; (5) → Task 5; (6) → Task 4; mục 3.1, 3.2 → Task 1, 2; 3.3 → Task 1 (tham chiếu), 2 (GPU); 3.4 → Task 2; 3.5, 3.6 → Task 5 (khai báo); 3.7 → Task 5; 3.8 → Task 4; mục 4 (kiểm 0, test tính chất, tile halo, so CPU, golden, trình duyệt, hiệu năng) → Task 1 đến 4; mục 5 → Task 6; mục 6 → bảng khai báo.
2. **Chỗ cố ý ngoài spec:** chín điểm ở bảng khai báo đầu plan; điểm 1 (golden riêng) và điểm 3 (test cạnh màu ở chroma 50) khác spec mục 4; điểm 2 (lệch gamut mapping có sẵn từ (b2)) là phát hiện mới, sửa ở Task 4 theo yêu cầu của chủ dự án.
3. **Kiểu và tên:** `OpSig.denoise`, `Stage::Den`, `build_nlm`, `Prepared.denoise`, `DenoiseOp`, `pixel_base`, `pixel_tone`, `denoise_lab`, `denoise_image`, `denoise_cases`, `denoise_golden_image`, `DENOISE_GOLDEN_NAME`, `DN_*`, `gamut_sweep_wide`, `gamut_sweep_blue`, `GAMUT_SCAN_STEPS`, `GAMUT_BISECT_STEPS` dùng nhất quán (đã biên dịch cùng nhau theo từng giai đoạn).
