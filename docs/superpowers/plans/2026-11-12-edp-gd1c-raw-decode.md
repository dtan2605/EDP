# GĐ1c — Giải mã RAW trong Rust (`edp-raw`): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử trong thư mục thử `E:\tools\probe\gd1c` (t2 đạt 10 test; t1 chạy độc lập đạt 6 test); bạn chép đúng nguyên văn, không "cải thiện".

**Mục tiêu:** crate `crates/edp-raw` giải mã RAW bằng LibRaw 0.22.3 (qua lớp keo C++, link động) thành ảnh tuyến tính Rec.2020 f32 cùng metadata, kèm CLI `edp-raw-cli` và `decode_isolated` (tiến trình con có timeout và giới hạn bộ nhớ), kiểm chứng trên 4 tệp RAW thật so với bản rawpy.

**Kiến trúc:** `edp-raw` chỉ phụ thuộc `edp-core`, không nằm trong đồ thị `wasm32`. `shim/edp_libraw_shim.cpp` (biên dịch bằng crate `cc`) gọi LibRaw bằng tham số cố định giống S-1 và trả cấu trúc phẳng `EdpOut`; `src/ffi.rs` là nơi duy nhất có `unsafe`; `src/lib.rs` là API an toàn; `src/isolated.rs` chạy `edp-raw-cli` như tiến trình con trong Windows Job Object.

**Công nghệ:** Rust 1.99.1 (`x86_64-pc-windows-gnu`), mingw g++ (E:\msys64\mingw64), LibRaw 0.22.3 (gói MSYS2 `mingw-w64-x86_64-libraw`, giấy phép `LGPL-2.1 OR CDDL-1.0`), `cc =1.11.1`, `windows-sys =0.61.2`, `sha2 =0.11.1` (chỉ dev), `bytemuck`, `serde`, `serde_json` theo workspace. Phiên bản đã tra bằng `cargo search` và `cargo info` ngày 2026-11-12.

**Spec:** `docs/superpowers/specs/2026-11-12-edp-gd1c-raw-decode-design.md` (đã duyệt 2026-11-12). Đọc cả spec; spec là căn cứ khi plan và spec có chỗ khác nhau.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6; thư mục chưa phải git repo). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.cpp`, `.h`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM.
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`, và đặt `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test (mỗi test giải mã nhiều ảnh 20 đến 33 MP). Không sửa PATH hay biến môi trường vĩnh viễn.
- Chạy từ thư mục `E:\Project\EDP`. Đầu ra stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished`/`test result`.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Tệp mẫu (`spikes/samples`) có thể chứa ảnh người; test chỉ băm và đếm. Không in thời gian chụp hay GPS ra màn hình hay tài liệu.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là "controller đo". Không chép số từ trí nhớ.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`; không sửa `crates/edp-raw/tests/reference_hashes.json` và `tools/raw-bridge/*.py` (controller đã sinh, chủ dự án quyết định băm tham chiếu); không sửa mã ở `crates/edp-core`, `crates/edp-engine`, `crates/edp-wasm`.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (trạng thái BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Trạng thái có sẵn (controller đã làm trước khi viết plan, 2026-11-12)

- LibRaw 0.22.3 đã cài bằng `pacman -S --noconfirm mingw-w64-x86_64-libraw` vào `E:\msys64` (chủ dự án chọn cách này; gói kéo thêm libjpeg-turbo, lcms2, libgomp và các phụ thuộc). Tiêu đề ở `E:\msys64\mingw64\include\libraw\`, thư viện `libraw.dll.a` ở `E:\msys64\mingw64\lib`, DLL `libraw-25.dll` ở `E:\msys64\mingw64\bin` (đã nằm trong PATH sau `edp-env.ps1`). **Không cài lại.**
- `tools/raw-bridge/make_reference_hashes.py` và `crates/edp-raw/tests/reference_hashes.json` (băm SHA-256 của 4 tệp mẫu do rawpy 0.28.0 / LibRaw 0.22.2 giải mã ở độ phân giải đầy đủ). Thư mục `target/review/c-ref/` chứa tệp f32 rawpy dùng để chẩn đoán (đừng xóa).
- Quyết định của chủ dự án (2026-11-12): giữ kẹp vùng cháy trong (c); CR3 lệch 6 pixel so với rawpy được **chấp nhận và ghi khai báo** (xem bảng bên dưới, điểm 2).

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 3 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Vùng cháy bị kẹp ở 1,0 (`highlight=clip`, 16-bit), trái với color-pipeline mục 3 ("không clip khi decode"; mục đó là đề xuất SRC-004) | giữ kiểm chứng giống từng bit với bản rawpy đã duyệt; phục hồi vùng cháy là (c2), spec riêng | ảnh cháy không phục hồi được chi tiết cho đến (c2); RAW gốc được giữ (BR-002) nên chạy lại ingest sau (c2); `RawInfo.decode_params` ghi `highlight=clip` |
| 2 | CR3 (Canon EOS RP) khác rawpy ở **6 pixel trên 26183520**, chênh tối đa 209 trên thang 65535, hộp bao x 1596..1704, y 4621..4952 (controller đo bằng `E:\tools\tmp\diff_cr3.py` so tệp f32 của CLI với `target/review/c-ref/cr3.f32`); NEF, ARW, CR2 giống từng bit | nguyên nhân chưa xác định (nghi LibRaw 0.22.3 so với 0.22.2; changelog chính thức tra ngày 2026-11-12 không có mục cho 0.22.2 hoặc 0.22.3); chủ dự án chấp nhận | test CR3 so với **băm hồi quy của chính edp-raw** (0.22.3), không so với rawpy; tiêu chí 3 ghi "PASS có điều kiện khai báo" |
| 3 | Bản LibRaw của MSYS2 không bật cờ `LIBRAW_CAPS_UNICODEPATHS` trong `libraw_capabilities()`, nhưng `libraw_open_wfile` hoạt động | kiểm bằng tệp thật: CR2 và CR3 mẫu có tên chứa ký tự ngoài ASCII và giải mã đúng; test `unicode_file_names_open` copy NEF sang tên Unicode | lớp keo không có hàm hỏi cờ khả năng |
| 4 | Lỗi LibRaw `-100007` (UNSUFFICIENT_MEMORY), `-100012` (TOO_BIG), `-100013` (MEMPOOL_OVERFLOW) ánh xạ sang `RAW_DECODE_LIMIT` | dưới giới hạn bộ nhớ của Job Object LibRaw trả `-100013` (đo ở test `tiny_memory_limit_returns_decode_limit`) | các lỗi khác ánh xạ `RAW_UNSUPPORTED` |
| 5 | Tiến trình con được gán vào Job Object ngay sau khi tạo (không tạm dừng khi khởi động) | `std::process` không có cờ `CREATE_SUSPENDED` | giới hạn bộ nhớ áp cho phần cấp phát sau lúc gán |
| 6 | `RawInfo.decoder` là tên hàm unpack của LibRaw (ví dụ `nikon_load_raw()`), không phải chế độ nén | spec "kiểu nén nếu LibRaw báo": chưa đọc trường nén riêng từng hãng | ma trận hỗ trợ RAW chỉ ghi tên bộ giải mã |
| 7 | Chưa đặt giá trị mặc định timeout và giới hạn bộ nhớ (NFR-010 "chốt ở thiết kế") | spec mục 3.5: ghi số đo để chủ dự án chốt khi làm job ingest | `Limits` do nơi gọi chọn |
| 8 | Thời gian đo ở profile `dev` của workspace (`opt-level = 1`); phần giải mã chạy trong LibRaw (mã đã biên dịch sẵn) nên ít chịu ảnh hưởng | số chỉ để ghi nhận (DEC-018) | không so trực tiếp với S-1 (rawpy, một lần đọc) |
| 9 | Chạy `edp-raw-cli.exe` hoặc test cần `E:\msys64\mingw64\bin` trong PATH (`libraw-25.dll` và các DLL phụ thuộc) | link động theo ADR-004 | runbook triển khai cần ghi (việc để sau) |
| 10 | Chỉ Windows; 4 tệp, 4 model, một tệp mỗi model | spec mục 4 | xem spec |

## Cấu trúc tệp

| Tệp (tạo mới trừ khi ghi khác) | Việc |
|---|---|
| `Cargo.toml` (gốc; sửa) | thêm thành viên `crates/edp-raw` |
| `crates/edp-raw/Cargo.toml`, `build.rs` | crate, biên dịch lớp keo, link động LibRaw |
| `crates/edp-raw/shim/edp_libraw_shim.h`, `.cpp` | lớp keo C++ |
| `crates/edp-raw/src/ffi.rs`, `lib.rs` | FFI và API an toàn |
| `crates/edp-raw/src/isolated.rs`, `src/bin/edp-raw-cli.rs` (Task 2) | tiến trình con và CLI |
| `crates/edp-raw/tests/common/mod.rs`, `decode.rs`, `errors.rs`, `isolated.rs` (Task 2) | test |
| `crates/edp-raw/tests/reference_hashes.json` | **đã có, không sửa** |
| `docs/gd1/GD1c-results.md`, `GD1c.json`, `docs/specs/raw-support-matrix.md`, `docs/architecture/architecture.md` (Task 3) | tài liệu |

---

### Task 1: Crate `edp-raw`: lớp keo LibRaw, FFI, `decode_file`, test giải mã và lỗi

**Giao diện:** Produces: `edp_raw::{decode_file(&Path, &DecodeOptions) -> Result<Decoded, RawError>, Decoded{image: ImageBuf, info: RawInfo}, RawInfo, Gps, DecodeOptions, RawError{Unsupported,Limit,Io}, ErrorReport, write_decoded, libraw_version, DECODE_PARAMS}`. Task 2 thêm `decode_isolated`, `Limits`, `Isolated` và CLI. Consumes: `edp_core::ImageBuf::new(width: u32, height: u32, data: Vec<f32>) -> Result<ImageBuf, String>`.

- [ ] **Bước 1: Thêm thành viên vào `Cargo.toml` gốc.** Dùng Edit: đổi dòng `members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm"]` thành `members = ["crates/edp-core", "crates/edp-engine", "crates/edp-wasm", "crates/edp-raw"]`.

- [ ] **Bước 2: Tạo `crates/edp-raw/Cargo.toml`** (ở Task 1 chưa có `[[bin]]` và `windows-sys`; Task 2 ghi đè):

```toml
[package]
name = "edp-raw"
edition.workspace = true
version.workspace = true
license.workspace = true
publish.workspace = true
build = "build.rs"

[lib]
name = "edp_raw"
path = "src/lib.rs"

[dependencies]
edp-core = { path = "../edp-core" }
serde = { workspace = true }
serde_json = { workspace = true }
bytemuck = { workspace = true }

[build-dependencies]
cc = "=1.11.1"

[dev-dependencies]
sha2 = "=0.11.1"
```

- [ ] **Bước 3: Tạo `crates/edp-raw/build.rs`:**

```rust
// Biên dịch lớp keo C++ và link động với LibRaw (ADR-004). LibRaw cài bằng `pacman -S mingw-w64-x86_64-libraw`
// vào E:\msys64\mingw64; đổi thư mục bằng biến môi trường LIBRAW_DIR (thư mục có include\libraw và lib).
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=shim/edp_libraw_shim.cpp");
    println!("cargo:rerun-if-changed=shim/edp_libraw_shim.h");
    println!("cargo:rerun-if-env-changed=LIBRAW_DIR");
    let dir = PathBuf::from(std::env::var("LIBRAW_DIR").unwrap_or_else(|_| r"E:\msys64\mingw64".to_string()));
    let header = dir.join("include").join("libraw").join("libraw.h");
    if !header.exists() {
        panic!(
            "không thấy {}: cài LibRaw bằng `pacman -S mingw-w64-x86_64-libraw` (MSYS2 ở E:\\msys64) hoặc đặt LIBRAW_DIR",
            header.display()
        );
    }
    cc::Build::new()
        .cpp(true)
        .file("shim/edp_libraw_shim.cpp")
        .include(dir.join("include"))
        .warnings(true)
        .compile("edp_libraw_shim");
    println!("cargo:rustc-link-search=native={}", dir.join("lib").display());
    println!("cargo:rustc-link-lib=dylib=raw");
}
```

- [ ] **Bước 4: Tạo `crates/edp-raw/shim/edp_libraw_shim.h`:**

```c
/* Lớp keo giữa Rust và LibRaw: hàm phẳng, cấu trúc kết quả đơn giản (không lộ bố cục bộ nhớ của LibRaw cho Rust). */
#ifndef EDP_LIBRAW_SHIM_H
#define EDP_LIBRAW_SHIM_H

#include <stddef.h>
#include <stdint.h>
#include <wchar.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Kết quả một lần giải mã. Rust có bản sao `#[repr(C)]` cùng thứ tự trường; `edp_out_size()` để Rust kiểm kích thước. */
typedef struct EdpOut {
    int status;          /* 0 = thành công; khác 0 = mã LibRaw (âm) */
    int stage;           /* 0 = khởi tạo, 1 = mở, 2 = unpack, 3 = xử lý, 4 = lấy ảnh */
    char error[160];     /* thông điệp của LibRaw khi lỗi */
    char make[64];       /* điền được ngay cả khi lỗi ở các bước sau mở */
    char model[64];
    char decoder[64];    /* tên hàm unpack của LibRaw */
    float iso;
    float shutter;
    float aperture;
    float focal_len;
    int64_t timestamp;   /* giây Unix; 0 = không rõ */
    int gps_present;
    float gps_latitude[3];   /* độ, phút, giây */
    float gps_longitude[3];
    float gps_altitude;
    int gps_latref;      /* ký tự 'N' hoặc 'S' (0 nếu không có) */
    int gps_longref;     /* 'E' hoặc 'W' */
    int gps_altref;      /* giá trị altref thô của LibRaw */
    int flip;            /* sizes.flip của LibRaw */
    float cam_mul[4];
    unsigned black;
    unsigned data_maximum;
    unsigned maximum;
    float cam_xyz[4][3];
    int width;           /* ảnh đầu ra (sau khi xoay) */
    int height;
    int colors;
    int bits;
    size_t data_size;    /* số byte của `data` */
    const unsigned char *data; /* trỏ vào bộ nhớ do LibRaw giữ; hợp lệ đến khi gọi edp_free */
    void *internal_lr;   /* libraw_data_t* */
    void *internal_img;  /* libraw_processed_image_t* */
} EdpOut;

size_t edp_out_size(void);
const char *edp_libraw_version(void);

/* Giải mã một tệp bằng các tham số cố định của (c) (xem spec mục 3.2). `path` là đường dẫn rộng kết thúc bằng 0.
   Luôn điền `out` (kể cả khi lỗi); luôn phải gọi edp_free(out) sau đó. */
void edp_decode_file(const wchar_t *path, EdpOut *out);
void edp_free(EdpOut *out);

#ifdef __cplusplus
}
#endif
#endif
```

- [ ] **Bước 5: Tạo `crates/edp-raw/shim/edp_libraw_shim.cpp`:**

```cpp
#include "edp_libraw_shim.h"

#include <libraw/libraw.h>

#include <cstring>

namespace {

void copy_str(char *dst, size_t cap, const char *src) {
    if (!src) {
        dst[0] = 0;
        return;
    }
    std::strncpy(dst, src, cap - 1);
    dst[cap - 1] = 0;
}

void fail(EdpOut *out, int stage, int code) {
    out->status = code;
    out->stage = stage;
    copy_str(out->error, sizeof(out->error), libraw_strerror(code));
}

// Chỉ đọc các trường cần cho FR-006/007/008 và DR-001. Không đọc số seri, tên chủ máy, mô tả (CLAUDE.md quy tắc 9).
void fill_ident(EdpOut *out, libraw_data_t *lr) {
    copy_str(out->make, sizeof(out->make), lr->idata.make);
    copy_str(out->model, sizeof(out->model), lr->idata.model);
}

void fill_meta(EdpOut *out, libraw_data_t *lr) {
    copy_str(out->decoder, sizeof(out->decoder), libraw_unpack_function_name(lr));
    out->iso = lr->other.iso_speed;
    out->shutter = lr->other.shutter;
    out->aperture = lr->other.aperture;
    out->focal_len = lr->other.focal_len;
    out->timestamp = (int64_t)lr->other.timestamp;
    const libraw_gps_info_t &g = lr->other.parsed_gps;
    out->gps_present = g.gpsparsed ? 1 : 0;
    if (g.gpsparsed) {
        for (int i = 0; i < 3; i++) {
            out->gps_latitude[i] = g.latitude[i];
            out->gps_longitude[i] = g.longitude[i];
        }
        out->gps_altitude = g.altitude;
        out->gps_latref = (unsigned char)g.latref;
        out->gps_longref = (unsigned char)g.longref;
        out->gps_altref = (unsigned char)g.altref;
    }
    out->flip = lr->sizes.flip;
    for (int i = 0; i < 4; i++) out->cam_mul[i] = lr->color.cam_mul[i];
    out->black = lr->color.black;
    out->data_maximum = lr->color.data_maximum;
    out->maximum = lr->color.maximum;
    for (int i = 0; i < 4; i++)
        for (int j = 0; j < 3; j++) out->cam_xyz[i][j] = lr->color.cam_xyz[i][j];
}

}  // namespace

extern "C" {

size_t edp_out_size(void) { return sizeof(EdpOut); }
const char *edp_libraw_version(void) { return libraw_version(); }

void edp_decode_file(const wchar_t *path, EdpOut *out) {
    std::memset(out, 0, sizeof(*out));
    libraw_data_t *lr = libraw_init(0);
    if (!lr) {
        fail(out, 0, LIBRAW_UNSUFFICIENT_MEMORY);
        return;
    }
    out->internal_lr = lr;

    // Tham số (c), giống S-1 và tools/raw-bridge/raw_to_f32.py: cân bằng trắng của máy, không tự sáng, 16-bit,
    // Rec.2020 (chỉ số 8 của dcraw/LibRaw, cùng giá trị rawpy dùng), gamma tuyến tính (1, 1), demosaic AHD (3),
    // vùng cháy kẹp (highlight 0), hướng ảnh theo tệp (user_flip mặc định -1).
    lr->params.use_camera_wb = 1;
    lr->params.no_auto_bright = 1;
    lr->params.output_bps = 16;
    lr->params.output_color = 8;
    lr->params.gamm[0] = 1.0;
    lr->params.gamm[1] = 1.0;
    lr->params.user_qual = 3;
    lr->params.highlight = 0;

    int rc = libraw_open_wfile(lr, path);
    fill_ident(out, lr);
    if (rc != LIBRAW_SUCCESS) {
        fail(out, 1, rc);
        return;
    }
    rc = libraw_unpack(lr);
    if (rc != LIBRAW_SUCCESS) {
        fail(out, 2, rc);
        return;
    }
    rc = libraw_dcraw_process(lr);
    if (rc != LIBRAW_SUCCESS) {
        fail(out, 3, rc);
        return;
    }
    int errc = 0;
    libraw_processed_image_t *img = libraw_dcraw_make_mem_image(lr, &errc);
    if (!img) {
        fail(out, 4, errc ? errc : LIBRAW_UNSUFFICIENT_MEMORY);
        return;
    }
    out->internal_img = img;
    fill_meta(out, lr);
    out->width = img->width;
    out->height = img->height;
    out->colors = img->colors;
    out->bits = img->bits;
    out->data_size = img->data_size;
    out->data = img->data;
}

void edp_free(EdpOut *out) {
    if (out->internal_img) libraw_dcraw_clear_mem((libraw_processed_image_t *)out->internal_img);
    if (out->internal_lr) libraw_close((libraw_data_t *)out->internal_lr);
    out->internal_img = nullptr;
    out->internal_lr = nullptr;
    out->data = nullptr;
}

}  // extern "C"
```

- [ ] **Bước 6: Tạo `crates/edp-raw/src/ffi.rs`:**

```rust
//! Khai báo FFI cho lớp keo `shim/edp_libraw_shim.h`. Đây là nơi duy nhất của `unsafe` liên quan LibRaw.
//! Thứ tự và kiểu các trường của `EdpOut` phải giống hệt tệp .h; `edp_out_size()` được kiểm ở test.
use std::os::raw::{c_char, c_int, c_uchar, c_uint, c_void};

#[repr(C)]
pub struct EdpOut {
    pub status: c_int,
    pub stage: c_int,
    pub error: [c_char; 160],
    pub make: [c_char; 64],
    pub model: [c_char; 64],
    pub decoder: [c_char; 64],
    pub iso: f32,
    pub shutter: f32,
    pub aperture: f32,
    pub focal_len: f32,
    pub timestamp: i64,
    pub gps_present: c_int,
    pub gps_latitude: [f32; 3],
    pub gps_longitude: [f32; 3],
    pub gps_altitude: f32,
    pub gps_latref: c_int,
    pub gps_longref: c_int,
    pub gps_altref: c_int,
    pub flip: c_int,
    pub cam_mul: [f32; 4],
    pub black: c_uint,
    pub data_maximum: c_uint,
    pub maximum: c_uint,
    pub cam_xyz: [[f32; 3]; 4],
    pub width: c_int,
    pub height: c_int,
    pub colors: c_int,
    pub bits: c_int,
    pub data_size: usize,
    pub data: *const c_uchar,
    pub internal_lr: *mut c_void,
    pub internal_img: *mut c_void,
}

extern "C" {
    pub fn edp_out_size() -> usize;
    pub fn edp_libraw_version() -> *const c_char;
    pub fn edp_decode_file(path: *const u16, out: *mut EdpOut);
    pub fn edp_free(out: *mut EdpOut);
}
```

- [ ] **Bước 7: Tạo `crates/edp-raw/src/lib.rs`:**

```rust
//! `edp-raw`: giải mã RAW bằng LibRaw (qua lớp keo C++, link động; ADR-004) thành ảnh tuyến tính Rec.2020 f32 (ADR-005)
//! cùng metadata. Tham số giải mã cố định, giống S-1 (spec GĐ1c mục 3.2). Vùng cháy bị kẹp ở 1,0 (spec mục 3.4, việc của (c2)).
//! Chỉ hỗ trợ Windows (mở tệp bằng đường dẫn rộng để đọc được tên tệp Unicode).
#[cfg(not(windows))]
compile_error!("edp-raw hiện chỉ hỗ trợ Windows (đường dẫn rộng cho tên tệp Unicode); thêm đường dẫn UTF-8 khi cần Linux");

mod ffi;

use edp_core::ImageBuf;
use serde::{Deserialize, Serialize};
use std::ffi::CStr;
use std::os::raw::c_char;
use std::path::{Path, PathBuf};


/// Chuỗi tham số giải mã ghi vào `RawInfo.decode_params`, để biết ảnh nào cần giải mã lại khi có (c2).
pub const DECODE_PARAMS: &str = "wb=camera;bps=16;color=rec2020;gamma=linear;demosaic=ahd;highlight=clip;flip=file";

/// Tùy chọn giải mã. Rỗng ở (c); (c2) sẽ thêm chế độ vùng cháy mà nơi gọi không phải đổi.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct DecodeOptions {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gps {
    /// độ, phút, giây
    pub latitude: [f32; 3],
    pub latitude_ref: char,
    pub longitude: [f32; 3],
    pub longitude_ref: char,
    pub altitude: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawInfo {
    pub make: String,
    pub model: String,
    pub iso: f32,
    pub shutter_s: f32,
    pub aperture: f32,
    pub focal_length_mm: f32,
    /// giây Unix; `None` nếu tệp không có
    pub capture_time_unix: Option<i64>,
    pub gps: Option<Gps>,
    /// kích thước ảnh đầu ra, sau khi xoay
    pub width: u32,
    pub height: u32,
    /// `sizes.flip` của LibRaw: hướng của tệp, đã áp một lần khi giải mã
    pub orientation_flip: i32,
    /// hệ số cân bằng trắng của máy (4 kênh)
    pub wb_camera_mul: [f32; 4],
    pub black_level: u32,
    pub white_level_data_max: u32,
    pub white_level_max: u32,
    /// `cam_xyz` của LibRaw (4×3), giữ nguyên như LibRaw báo
    pub cam_xyz: [[f32; 3]; 4],
    /// tên hàm unpack của LibRaw
    pub decoder: String,
    pub libraw_version: String,
    /// tỷ lệ pixel có ít nhất một kênh bằng 65535 trong ảnh 16-bit (cùng định nghĩa S-1)
    pub saturated_fraction: f64,
    pub decode_params: String,
}

pub struct Decoded {
    /// tuyến tính Rec.2020, f32 trong [0, 1]
    pub image: ImageBuf,
    pub info: RawInfo,
}

/// Lỗi giải mã. `code()` là mã của API (kiến trúc mục 7).
#[derive(Debug)]
pub enum RawError {
    /// RAW_UNSUPPORTED: không đọc được (định dạng chưa hỗ trợ, tệp hỏng, không phải RAW), kèm hãng và model nếu đọc được (FR-007).
    Unsupported { make: Option<String>, model: Option<String>, detail: String },
    /// RAW_DECODE_LIMIT: vượt thời gian hoặc bộ nhớ.
    Limit { detail: String },
    /// Lỗi đọc tệp (không tồn tại, không có quyền…), không phải mã của API.
    Io(std::io::Error),
}

impl RawError {
    pub fn code(&self) -> Option<&'static str> {
        match self {
            RawError::Unsupported { .. } => Some("RAW_UNSUPPORTED"),
            RawError::Limit { .. } => Some("RAW_DECODE_LIMIT"),
            RawError::Io(_) => None,
        }
    }
}

impl std::fmt::Display for RawError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RawError::Unsupported { make, model, detail } => {
                write!(f, "RAW_UNSUPPORTED ({} {}): {detail}", make.as_deref().unwrap_or("?"), model.as_deref().unwrap_or("?"))
            }
            RawError::Limit { detail } => write!(f, "RAW_DECODE_LIMIT: {detail}"),
            RawError::Io(e) => write!(f, "lỗi đọc tệp: {e}"),
        }
    }
}

impl std::error::Error for RawError {}

/// Dạng JSON của lỗi mà CLI in ra stderr và `decode_isolated` đọc lại.
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorReport {
    /// "RAW_UNSUPPORTED", "RAW_DECODE_LIMIT" hoặc "IO"
    pub code: String,
    pub make: Option<String>,
    pub model: Option<String>,
    pub detail: String,
}

impl RawError {
    pub fn to_report(&self) -> ErrorReport {
        match self {
            RawError::Unsupported { make, model, detail } => ErrorReport {
                code: "RAW_UNSUPPORTED".into(),
                make: make.clone(),
                model: model.clone(),
                detail: detail.clone(),
            },
            RawError::Limit { detail } => ErrorReport { code: "RAW_DECODE_LIMIT".into(), make: None, model: None, detail: detail.clone() },
            RawError::Io(e) => ErrorReport { code: "IO".into(), make: None, model: None, detail: e.to_string() },
        }
    }

    pub fn from_report(r: ErrorReport) -> RawError {
        match r.code.as_str() {
            "RAW_UNSUPPORTED" => RawError::Unsupported { make: r.make, model: r.model, detail: r.detail },
            "RAW_DECODE_LIMIT" => RawError::Limit { detail: r.detail },
            _ => RawError::Io(std::io::Error::new(std::io::ErrorKind::Other, r.detail)),
        }
    }
}

fn cstr(buf: &[c_char]) -> String {
    let bytes: Vec<u8> = buf.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).trim().to_string()
}

fn non_empty(s: String) -> Option<String> {
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Phiên bản LibRaw đang link (ví dụ "0.22.3").
pub fn libraw_version() -> String {
    unsafe { CStr::from_ptr(ffi::edp_libraw_version()) }.to_string_lossy().into_owned()
}

/// Mã lỗi LibRaw thuộc nhóm giới hạn tài nguyên (libraw_const.h): `LIBRAW_UNSUFFICIENT_MEMORY` (-100007), `LIBRAW_TOO_BIG` (-100012)
/// và `LIBRAW_MEMPOOL_OVERFLOW` (-100013, LibRaw trả khi cấp phát thất bại dưới giới hạn bộ nhớ). Ánh xạ sang RAW_DECODE_LIMIT.
fn is_limit_error(status: i32) -> bool {
    matches!(status, -100007 | -100012 | -100013)
}

struct OutGuard(Box<ffi::EdpOut>);

impl Drop for OutGuard {
    fn drop(&mut self) {
        unsafe { ffi::edp_free(&mut *self.0) };
    }
}

/// Giải mã một tệp RAW trong tiến trình hiện tại. Tham số cố định theo spec mục 3.2.
pub fn decode_file(path: &Path, _options: &DecodeOptions) -> Result<Decoded, RawError> {
    use std::os::windows::ffi::OsStrExt;
    // lỗi đọc tệp (không tồn tại, không quyền) trả riêng, không lẫn với RAW_UNSUPPORTED
    std::fs::metadata(path).map_err(RawError::Io)?;
    assert_eq!(unsafe { ffi::edp_out_size() }, std::mem::size_of::<ffi::EdpOut>(), "EdpOut của Rust lệch lớp keo C++");
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY: EdpOut chỉ gồm số, mảng và con trỏ thô; mọi bit 0 hợp lệ. edp_decode_file tự memset rồi điền.
    let mut out = OutGuard(Box::new(unsafe { std::mem::zeroed() }));
    unsafe { ffi::edp_decode_file(wide.as_ptr(), &mut *out.0) };
    let o = &*out.0;
    if o.status != 0 {
        let detail = format!("{} (LibRaw {}, bước {})", cstr(&o.error), o.status, o.stage);
        if is_limit_error(o.status) {
            return Err(RawError::Limit { detail });
        }
        return Err(RawError::Unsupported { make: non_empty(cstr(&o.make)), model: non_empty(cstr(&o.model)), detail });
    }
    let (w, h) = (o.width as usize, o.height as usize);
    let unexpected = |what: &str| RawError::Unsupported {
        make: non_empty(cstr(&o.make)),
        model: non_empty(cstr(&o.model)),
        detail: format!("ảnh LibRaw trả về không như dự kiến: {what}"),
    };
    if o.colors != 3 || o.bits != 16 || o.data.is_null() || o.data_size != w * h * 3 * 2 {
        return Err(unexpected(&format!("colors={}, bits={}, data_size={}, {}x{}", o.colors, o.bits, o.data_size, w, h)));
    }
    // SAFETY: data trỏ vào bộ nhớ LibRaw giữ đến edp_free, dài data_size byte (đã kiểm ở trên).
    let bytes = unsafe { std::slice::from_raw_parts(o.data, o.data_size) };
    let mut data = Vec::with_capacity(w * h * 3);
    let mut saturated = 0u64;
    for px in bytes.chunks_exact(6) {
        let v = [u16::from_le_bytes([px[0], px[1]]), u16::from_le_bytes([px[2], px[3]]), u16::from_le_bytes([px[4], px[5]])];
        if v.iter().any(|&c| c == 65535) {
            saturated += 1;
        }
        for c in v {
            data.push(c as f32 / 65535.0);
        }
    }
    let image = ImageBuf::new(w as u32, h as u32, data).map_err(|e| unexpected(&e))?;
    let gps = if o.gps_present != 0 {
        Some(Gps {
            latitude: o.gps_latitude,
            latitude_ref: char::from_u32(o.gps_latref as u32).unwrap_or('?'),
            longitude: o.gps_longitude,
            longitude_ref: char::from_u32(o.gps_longref as u32).unwrap_or('?'),
            altitude: o.gps_altitude,
        })
    } else {
        None
    };
    let info = RawInfo {
        make: cstr(&o.make),
        model: cstr(&o.model),
        iso: o.iso,
        shutter_s: o.shutter,
        aperture: o.aperture,
        focal_length_mm: o.focal_len,
        capture_time_unix: if o.timestamp > 0 { Some(o.timestamp) } else { None },
        gps,
        width: w as u32,
        height: h as u32,
        orientation_flip: o.flip,
        wb_camera_mul: o.cam_mul,
        black_level: o.black,
        white_level_data_max: o.data_maximum,
        white_level_max: o.maximum,
        cam_xyz: o.cam_xyz,
        decoder: cstr(&o.decoder),
        libraw_version: libraw_version(),
        saturated_fraction: saturated as f64 / (w * h) as f64,
        decode_params: DECODE_PARAMS.to_string(),
    };
    Ok(Decoded { image, info })
}

/// Ghi `<stem>.f32` (RGB f32 little-endian xen kẽ) và `<stem>.json` (`RawInfo`, có `width`, `height`) vào `out_dir`,
/// cùng định dạng cầu nối Python `tools/raw-bridge/raw_to_f32.py`. Trả (đường dẫn .f32, đường dẫn .json).
pub fn write_decoded(out_dir: &Path, stem: &str, d: &Decoded) -> std::io::Result<(PathBuf, PathBuf)> {
    std::fs::create_dir_all(out_dir)?;
    let f32_path = out_dir.join(format!("{stem}.f32"));
    let json_path = out_dir.join(format!("{stem}.json"));
    std::fs::write(&f32_path, bytemuck::cast_slice::<f32, u8>(&d.image.data))?;
    let json = serde_json::to_string(&d.info).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    std::fs::write(&json_path, json)?;
    Ok((f32_path, json_path))
}
```

- [ ] **Bước 8: Tạo `crates/edp-raw/tests/common/mod.rs`:**

```rust
//! Tiện ích chung cho test `edp-raw`: tìm tệp mẫu theo phần mở rộng, đọc băm tham chiếu.
//! Thiếu mẫu hoặc thiếu băm thì test HỎNG (không bỏ qua im lặng).
#![allow(dead_code)]
use serde::Deserialize;
use std::path::PathBuf;

pub const EXTS: [&str; 4] = ["nef", "arw", "cr2", "cr3"];

/// Thư mục mẫu: biến `EDP_RAW_SAMPLES` hoặc `<gốc dự án>/spikes/samples`.
pub fn samples_dir() -> PathBuf {
    match std::env::var_os("EDP_RAW_SAMPLES") {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/samples"),
    }
}

/// Đúng một tệp có phần mở rộng `ext` (không phân biệt hoa thường) trong thư mục mẫu.
pub fn sample(ext: &str) -> PathBuf {
    let dir = samples_dir();
    let rd = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("không đọc được thư mục mẫu {}: {e} (đặt EDP_RAW_SAMPLES)", dir.display()));
    let found: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().map(|x| x.to_string_lossy().eq_ignore_ascii_case(ext)).unwrap_or(false))
        .collect();
    assert_eq!(found.len(), 1, "cần đúng một tệp .{ext} trong {}, thấy {}", dir.display(), found.len());
    found.into_iter().next().unwrap()
}

#[derive(Deserialize)]
pub struct RefFile {
    pub ext: String,
    pub width: u32,
    pub height: u32,
    pub sha256: String,
}

#[derive(Deserialize)]
pub struct RefDoc {
    pub rawpy: String,
    pub libraw: String,
    pub files: Vec<RefFile>,
}

pub fn reference() -> RefDoc {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/reference_hashes.json");
    serde_json::from_slice(&std::fs::read(&p).unwrap_or_else(|e| panic!("thiếu {}: {e}", p.display()))).expect("reference_hashes.json hợp lệ")
}

pub fn reference_for(ext: &str) -> RefFile {
    reference().files.into_iter().find(|f| f.ext == ext).unwrap_or_else(|| panic!("không có băm tham chiếu cho .{ext}"))
}

/// Thư mục tạm trong `target/` (không ghi ra ngoài target).
pub fn scratch(name: &str) -> PathBuf {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/edp-raw-tests").join(name);
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}
```

- [ ] **Bước 9: Tạo `crates/edp-raw/tests/decode.rs`:**

```rust
//! (c): giải mã 4 tệp thật, so băm SHA-256 với bản rawpy (tiêu chí 2, 3), thông tin LibRaw, số đo ghi nhận (tiêu chí 7).
mod common;
use common::*;
use edp_raw::{decode_file, DecodeOptions};
use sha2::{Digest, Sha256};
use std::time::Instant;

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// Băm hồi quy của CR3 với LibRaw 0.22.3: khác bản rawpy (LibRaw 0.22.2) ở 6 pixel trên 26183520, chênh tối đa 209 trên thang
/// 65535, hộp bao x 1596..1704, y 4621..4952 (đo ngày 2026-11-12, `tools/raw-bridge` so với tệp f32 của CLI). Chủ dự án chấp
/// nhận và yêu cầu ghi khai báo (hội thoại 2026-11-12, spec GĐ1c mục 5 tiêu chí 3). NEF, ARW, CR2 giống rawpy từng bit.
const CR3_EDP_RAW_0_22_3_SHA256: &str = "7c45bcf4048b547f98d92ae15667f9b021cc25d7a09c00f12d3bae89dd3ae4b3";

#[test]
fn libraw_version_is_the_verified_one() {
    let v = edp_raw::libraw_version();
    println!("LibRaw {v}");
    // băm hồi quy của CR3 chỉ đúng với bản này; đổi bản LibRaw thì đo lại và cập nhật
    assert!(v.starts_with("0.22.3"), "phiên bản LibRaw bất ngờ: {v}");
}

#[test]
fn unicode_file_names_open() {
    // bản LibRaw của MSYS2 không bật cờ UNICODEPATHS nhưng libraw_open_wfile vẫn dùng được; kiểm bằng tệp thật có tên Unicode
    let dir = scratch("unicode");
    let src = sample("nef");
    let dst = dir.join("ảnh thử nghiệm 原片 (Phạm).nef");
    std::fs::copy(&src, &dst).unwrap();
    let d = decode_file(&dst, &DecodeOptions::default()).expect("tên Unicode phải mở được");
    let refe = reference_for("nef");
    assert_eq!((d.info.width, d.info.height), (refe.width, refe.height));
    let mut h = Sha256::new();
    h.update(bytemuck::cast_slice::<f32, u8>(&d.image.data));
    assert_eq!(hex(&h.finalize()), refe.sha256);
}

#[test]
fn four_samples_decode_and_match_the_rawpy_reference_bit_for_bit() {
    let r = reference();
    println!("tham chiếu: rawpy {} (LibRaw {}); edp-raw dùng LibRaw {}", r.rawpy, r.libraw, edp_raw::libraw_version());
    // hãng và model theo S-1 (docs/spikes/S-1-results.md)
    let expect = [("nef", "Nikon", "Z 30"), ("arw", "Sony", "ILCE-7M4"), ("cr2", "Canon", "EOS 5D Mark II"), ("cr3", "Canon", "EOS RP")];
    let mut mismatches = Vec::new();
    for (ext, make, model) in expect {
        let path = sample(ext);
        let t = Instant::now();
        let d = decode_file(&path, &DecodeOptions::default()).unwrap_or_else(|e| panic!(".{ext}: {e}"));
        let secs = t.elapsed().as_secs_f64();
        let mp = (d.info.width as f64 * d.info.height as f64) / 1e6;
        println!(
            ".{ext}: {} {} | {}x{} | {:.2} MP | {:.3} s ({:.4} s/MP) | bão hòa {:.5} | decoder {} | LibRaw {}",
            d.info.make, d.info.model, d.info.width, d.info.height, mp, secs, secs / mp, d.info.saturated_fraction, d.info.decoder, d.info.libraw_version
        );
        assert!(d.info.make.to_lowercase().contains(&make.to_lowercase()), ".{ext}: hãng {:?}", d.info.make);
        assert!(d.info.model.contains(model), ".{ext}: model {:?}", d.info.model);
        assert_eq!(d.info.decode_params, edp_raw::DECODE_PARAMS);
        let refe = reference_for(ext);
        assert_eq!((d.image.width, d.image.height), (refe.width, refe.height), ".{ext}: kích thước khác rawpy");
        assert_eq!((d.info.width, d.info.height), (refe.width, refe.height));
        let mut h = Sha256::new();
        h.update(bytemuck::cast_slice::<f32, u8>(&d.image.data));
        let got = hex(&h.finalize());
        // CR3: chủ dự án đã chấp nhận lệch 6 pixel so với rawpy (xem hằng số phía trên); giữ băm hồi quy của edp-raw
        let want = if ext == "cr3" { CR3_EDP_RAW_0_22_3_SHA256 } else { refe.sha256.as_str() };
        if got != want {
            mismatches.push(format!(".{ext}: băm {got} khác {want}"));
        }
    }
    assert!(mismatches.is_empty(), "băm khác (spec mục 5 tiêu chí 3: không nới dung sai, báo chủ dự án):\n{}", mismatches.join("\n"));
}
```

- [ ] **Bước 10: Tạo `crates/edp-raw/tests/errors.rs`:**

```rust
//! (c) tiêu chí 4: lỗi có cấu trúc, không panic. Tệp lỗi tạo trong `target/` từ tệp mẫu (cắt cụt) hoặc văn bản.
mod common;
use common::*;
use edp_raw::{decode_file, DecodeOptions, RawError};

#[test]
fn truncated_raw_is_unsupported_with_make_model_when_readable() {
    let dir = scratch("errors");
    let src = std::fs::read(sample("cr2")).unwrap();
    let cut = dir.join("cut.cr2");
    std::fs::write(&cut, &src[..src.len() / 20]).unwrap();
    match decode_file(&cut, &DecodeOptions::default()) {
        Err(RawError::Unsupported { make, model, detail }) => {
            println!("tệp cắt cụt: make={make:?} model={model:?} detail={detail}");
        }
        other => panic!("cần RAW_UNSUPPORTED, được {:?}", other.map(|d| d.info.model)),
    }
}

#[test]
fn text_file_and_empty_file_are_unsupported() {
    let dir = scratch("errors2");
    let txt = dir.join("not_raw.nef");
    std::fs::write(&txt, "đây không phải tệp RAW, chỉ là văn bản.\n".repeat(200)).unwrap();
    let empty = dir.join("empty.arw");
    std::fs::write(&empty, b"").unwrap();
    for p in [&txt, &empty] {
        let e = decode_file(p, &DecodeOptions::default()).err().unwrap_or_else(|| panic!("{} phải lỗi", p.display()));
        assert_eq!(e.code(), Some("RAW_UNSUPPORTED"), "{}: {e}", p.display());
    }
}

#[test]
fn missing_file_is_an_io_error_not_an_api_code() {
    let e = decode_file(std::path::Path::new("không_có_tệp_này.nef"), &DecodeOptions::default()).err().expect("phải lỗi");
    assert!(matches!(e, RawError::Io(_)), "{e}");
    assert_eq!(e.code(), None);
}
```

- [ ] **Bước 11: Build.** Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; cargo build -p edp-raw -j 2`. Kỳ vọng: `Finished`, không có `warning`. Nếu `build.rs` báo không thấy `libraw.h`, dừng và báo controller (LibRaw phải có sẵn, xem "Trạng thái có sẵn").

- [ ] **Bước 12: Chạy test.** Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; $env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; cargo test -p edp-raw -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng: 6 test đạt (`decode`: 3, `errors`: 3), 0 lỗi, không `warning`. Dòng `.nef: Nikon Z 30 | 5600x3728 ...`, `.arw: Sony ILCE-7M4 | 4688x7028`, `.cr2: Canon EOS 5D Mark II | 5634x3752`, `.cr3: Canon EOS RP | 4180x6264`, và `LibRaw 0.22.3-Release`. Ghi lại các dòng đó (không có thời gian chụp hay GPS trong đầu ra).

- [ ] **Bước 13: Báo cáo** vào tệp báo cáo: danh sách tệp đã tạo, hai lệnh trên và kết quả thật (số test, dòng `Finished`), mọi điều bất thường.

---

### Task 2: CLI `edp-raw-cli`, `decode_isolated`, test tiến trình con

**Giao diện:** Consumes: mọi thứ Task 1 tạo. Produces: `edp_raw::{decode_isolated(cli: &Path, raw: &Path, out_dir: &Path, limits: &Limits) -> Result<Isolated, RawError>, Limits{timeout: Duration, max_memory: Option<u64>}, Isolated{info, f32_path, json_path, elapsed, peak_memory_bytes}}`; binary `edp-raw-cli decode <raw> --out <dir>` ghi `<tên>.f32` và `<tên>.json`; lỗi: thoát mã 2 và in một dòng JSON `ErrorReport` ra stderr.

- [ ] **Bước 1: Ghi đè `crates/edp-raw/Cargo.toml`** (thêm `[[bin]]` và `windows-sys`). Đọc tệp hiện có trước khi ghi:

```toml
[package]
name = "edp-raw"
edition.workspace = true
version.workspace = true
license.workspace = true
publish.workspace = true
build = "build.rs"

[lib]
name = "edp_raw"
path = "src/lib.rs"

[[bin]]
name = "edp-raw-cli"
path = "src/bin/edp-raw-cli.rs"

[dependencies]
edp-core = { path = "../edp-core" }
serde = { workspace = true }
serde_json = { workspace = true }
bytemuck = { workspace = true }

[target.'cfg(windows)'.dependencies]
windows-sys = { version = "=0.61.2", features = ["Win32_Foundation", "Win32_Security", "Win32_System_JobObjects", "Win32_System_Threading"] }

[build-dependencies]
cc = "=1.11.1"

[dev-dependencies]
sha2 = "=0.11.1"
```

- [ ] **Bước 2: Ghi đè `crates/edp-raw/src/lib.rs`** (thêm `mod isolated;` và `pub use isolated::...`; phần còn lại giữ nguyên). Đọc tệp hiện có trước khi ghi:

```rust
//! `edp-raw`: giải mã RAW bằng LibRaw (qua lớp keo C++, link động; ADR-004) thành ảnh tuyến tính Rec.2020 f32 (ADR-005)
//! cùng metadata. Tham số giải mã cố định, giống S-1 (spec GĐ1c mục 3.2). Vùng cháy bị kẹp ở 1,0 (spec mục 3.4, việc của (c2)).
//! Chỉ hỗ trợ Windows (mở tệp bằng đường dẫn rộng để đọc được tên tệp Unicode).
#[cfg(not(windows))]
compile_error!("edp-raw hiện chỉ hỗ trợ Windows (đường dẫn rộng cho tên tệp Unicode); thêm đường dẫn UTF-8 khi cần Linux");

mod ffi;
mod isolated;

use edp_core::ImageBuf;
use serde::{Deserialize, Serialize};
use std::ffi::CStr;
use std::os::raw::c_char;
use std::path::{Path, PathBuf};

pub use isolated::{decode_isolated, Isolated, Limits};

/// Chuỗi tham số giải mã ghi vào `RawInfo.decode_params`, để biết ảnh nào cần giải mã lại khi có (c2).
pub const DECODE_PARAMS: &str = "wb=camera;bps=16;color=rec2020;gamma=linear;demosaic=ahd;highlight=clip;flip=file";

/// Tùy chọn giải mã. Rỗng ở (c); (c2) sẽ thêm chế độ vùng cháy mà nơi gọi không phải đổi.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct DecodeOptions {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gps {
    /// độ, phút, giây
    pub latitude: [f32; 3],
    pub latitude_ref: char,
    pub longitude: [f32; 3],
    pub longitude_ref: char,
    pub altitude: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawInfo {
    pub make: String,
    pub model: String,
    pub iso: f32,
    pub shutter_s: f32,
    pub aperture: f32,
    pub focal_length_mm: f32,
    /// giây Unix; `None` nếu tệp không có
    pub capture_time_unix: Option<i64>,
    pub gps: Option<Gps>,
    /// kích thước ảnh đầu ra, sau khi xoay
    pub width: u32,
    pub height: u32,
    /// `sizes.flip` của LibRaw: hướng của tệp, đã áp một lần khi giải mã
    pub orientation_flip: i32,
    /// hệ số cân bằng trắng của máy (4 kênh)
    pub wb_camera_mul: [f32; 4],
    pub black_level: u32,
    pub white_level_data_max: u32,
    pub white_level_max: u32,
    /// `cam_xyz` của LibRaw (4×3), giữ nguyên như LibRaw báo
    pub cam_xyz: [[f32; 3]; 4],
    /// tên hàm unpack của LibRaw
    pub decoder: String,
    pub libraw_version: String,
    /// tỷ lệ pixel có ít nhất một kênh bằng 65535 trong ảnh 16-bit (cùng định nghĩa S-1)
    pub saturated_fraction: f64,
    pub decode_params: String,
}

pub struct Decoded {
    /// tuyến tính Rec.2020, f32 trong [0, 1]
    pub image: ImageBuf,
    pub info: RawInfo,
}

/// Lỗi giải mã. `code()` là mã của API (kiến trúc mục 7).
#[derive(Debug)]
pub enum RawError {
    /// RAW_UNSUPPORTED: không đọc được (định dạng chưa hỗ trợ, tệp hỏng, không phải RAW), kèm hãng và model nếu đọc được (FR-007).
    Unsupported { make: Option<String>, model: Option<String>, detail: String },
    /// RAW_DECODE_LIMIT: vượt thời gian hoặc bộ nhớ.
    Limit { detail: String },
    /// Lỗi đọc tệp (không tồn tại, không có quyền…), không phải mã của API.
    Io(std::io::Error),
}

impl RawError {
    pub fn code(&self) -> Option<&'static str> {
        match self {
            RawError::Unsupported { .. } => Some("RAW_UNSUPPORTED"),
            RawError::Limit { .. } => Some("RAW_DECODE_LIMIT"),
            RawError::Io(_) => None,
        }
    }
}

impl std::fmt::Display for RawError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RawError::Unsupported { make, model, detail } => {
                write!(f, "RAW_UNSUPPORTED ({} {}): {detail}", make.as_deref().unwrap_or("?"), model.as_deref().unwrap_or("?"))
            }
            RawError::Limit { detail } => write!(f, "RAW_DECODE_LIMIT: {detail}"),
            RawError::Io(e) => write!(f, "lỗi đọc tệp: {e}"),
        }
    }
}

impl std::error::Error for RawError {}

/// Dạng JSON của lỗi mà CLI in ra stderr và `decode_isolated` đọc lại.
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorReport {
    /// "RAW_UNSUPPORTED", "RAW_DECODE_LIMIT" hoặc "IO"
    pub code: String,
    pub make: Option<String>,
    pub model: Option<String>,
    pub detail: String,
}

impl RawError {
    pub fn to_report(&self) -> ErrorReport {
        match self {
            RawError::Unsupported { make, model, detail } => ErrorReport {
                code: "RAW_UNSUPPORTED".into(),
                make: make.clone(),
                model: model.clone(),
                detail: detail.clone(),
            },
            RawError::Limit { detail } => ErrorReport { code: "RAW_DECODE_LIMIT".into(), make: None, model: None, detail: detail.clone() },
            RawError::Io(e) => ErrorReport { code: "IO".into(), make: None, model: None, detail: e.to_string() },
        }
    }

    pub fn from_report(r: ErrorReport) -> RawError {
        match r.code.as_str() {
            "RAW_UNSUPPORTED" => RawError::Unsupported { make: r.make, model: r.model, detail: r.detail },
            "RAW_DECODE_LIMIT" => RawError::Limit { detail: r.detail },
            _ => RawError::Io(std::io::Error::new(std::io::ErrorKind::Other, r.detail)),
        }
    }
}

fn cstr(buf: &[c_char]) -> String {
    let bytes: Vec<u8> = buf.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).trim().to_string()
}

fn non_empty(s: String) -> Option<String> {
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Phiên bản LibRaw đang link (ví dụ "0.22.3").
pub fn libraw_version() -> String {
    unsafe { CStr::from_ptr(ffi::edp_libraw_version()) }.to_string_lossy().into_owned()
}

/// Mã lỗi LibRaw thuộc nhóm giới hạn tài nguyên (libraw_const.h): `LIBRAW_UNSUFFICIENT_MEMORY` (-100007), `LIBRAW_TOO_BIG` (-100012)
/// và `LIBRAW_MEMPOOL_OVERFLOW` (-100013, LibRaw trả khi cấp phát thất bại dưới giới hạn bộ nhớ). Ánh xạ sang RAW_DECODE_LIMIT.
fn is_limit_error(status: i32) -> bool {
    matches!(status, -100007 | -100012 | -100013)
}

struct OutGuard(Box<ffi::EdpOut>);

impl Drop for OutGuard {
    fn drop(&mut self) {
        unsafe { ffi::edp_free(&mut *self.0) };
    }
}

/// Giải mã một tệp RAW trong tiến trình hiện tại. Tham số cố định theo spec mục 3.2.
pub fn decode_file(path: &Path, _options: &DecodeOptions) -> Result<Decoded, RawError> {
    use std::os::windows::ffi::OsStrExt;
    // lỗi đọc tệp (không tồn tại, không quyền) trả riêng, không lẫn với RAW_UNSUPPORTED
    std::fs::metadata(path).map_err(RawError::Io)?;
    assert_eq!(unsafe { ffi::edp_out_size() }, std::mem::size_of::<ffi::EdpOut>(), "EdpOut của Rust lệch lớp keo C++");
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY: EdpOut chỉ gồm số, mảng và con trỏ thô; mọi bit 0 hợp lệ. edp_decode_file tự memset rồi điền.
    let mut out = OutGuard(Box::new(unsafe { std::mem::zeroed() }));
    unsafe { ffi::edp_decode_file(wide.as_ptr(), &mut *out.0) };
    let o = &*out.0;
    if o.status != 0 {
        let detail = format!("{} (LibRaw {}, bước {})", cstr(&o.error), o.status, o.stage);
        if is_limit_error(o.status) {
            return Err(RawError::Limit { detail });
        }
        return Err(RawError::Unsupported { make: non_empty(cstr(&o.make)), model: non_empty(cstr(&o.model)), detail });
    }
    let (w, h) = (o.width as usize, o.height as usize);
    let unexpected = |what: &str| RawError::Unsupported {
        make: non_empty(cstr(&o.make)),
        model: non_empty(cstr(&o.model)),
        detail: format!("ảnh LibRaw trả về không như dự kiến: {what}"),
    };
    if o.colors != 3 || o.bits != 16 || o.data.is_null() || o.data_size != w * h * 3 * 2 {
        return Err(unexpected(&format!("colors={}, bits={}, data_size={}, {}x{}", o.colors, o.bits, o.data_size, w, h)));
    }
    // SAFETY: data trỏ vào bộ nhớ LibRaw giữ đến edp_free, dài data_size byte (đã kiểm ở trên).
    let bytes = unsafe { std::slice::from_raw_parts(o.data, o.data_size) };
    let mut data = Vec::with_capacity(w * h * 3);
    let mut saturated = 0u64;
    for px in bytes.chunks_exact(6) {
        let v = [u16::from_le_bytes([px[0], px[1]]), u16::from_le_bytes([px[2], px[3]]), u16::from_le_bytes([px[4], px[5]])];
        if v.iter().any(|&c| c == 65535) {
            saturated += 1;
        }
        for c in v {
            data.push(c as f32 / 65535.0);
        }
    }
    let image = ImageBuf::new(w as u32, h as u32, data).map_err(|e| unexpected(&e))?;
    let gps = if o.gps_present != 0 {
        Some(Gps {
            latitude: o.gps_latitude,
            latitude_ref: char::from_u32(o.gps_latref as u32).unwrap_or('?'),
            longitude: o.gps_longitude,
            longitude_ref: char::from_u32(o.gps_longref as u32).unwrap_or('?'),
            altitude: o.gps_altitude,
        })
    } else {
        None
    };
    let info = RawInfo {
        make: cstr(&o.make),
        model: cstr(&o.model),
        iso: o.iso,
        shutter_s: o.shutter,
        aperture: o.aperture,
        focal_length_mm: o.focal_len,
        capture_time_unix: if o.timestamp > 0 { Some(o.timestamp) } else { None },
        gps,
        width: w as u32,
        height: h as u32,
        orientation_flip: o.flip,
        wb_camera_mul: o.cam_mul,
        black_level: o.black,
        white_level_data_max: o.data_maximum,
        white_level_max: o.maximum,
        cam_xyz: o.cam_xyz,
        decoder: cstr(&o.decoder),
        libraw_version: libraw_version(),
        saturated_fraction: saturated as f64 / (w * h) as f64,
        decode_params: DECODE_PARAMS.to_string(),
    };
    Ok(Decoded { image, info })
}

/// Ghi `<stem>.f32` (RGB f32 little-endian xen kẽ) và `<stem>.json` (`RawInfo`, có `width`, `height`) vào `out_dir`,
/// cùng định dạng cầu nối Python `tools/raw-bridge/raw_to_f32.py`. Trả (đường dẫn .f32, đường dẫn .json).
pub fn write_decoded(out_dir: &Path, stem: &str, d: &Decoded) -> std::io::Result<(PathBuf, PathBuf)> {
    std::fs::create_dir_all(out_dir)?;
    let f32_path = out_dir.join(format!("{stem}.f32"));
    let json_path = out_dir.join(format!("{stem}.json"));
    std::fs::write(&f32_path, bytemuck::cast_slice::<f32, u8>(&d.image.data))?;
    let json = serde_json::to_string(&d.info).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    std::fs::write(&json_path, json)?;
    Ok((f32_path, json_path))
}
```

- [ ] **Bước 3: Tạo `crates/edp-raw/src/isolated.rs`:**

```rust
//! Giải mã trong tiến trình con có giới hạn thời gian và bộ nhớ (ADR-004, NFR-010). Giới hạn bộ nhớ dùng Windows Job Object.
use crate::{ErrorReport, RawError, RawInfo};
use std::io::Read;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
};

/// Giới hạn cho tiến trình con. Giá trị mặc định chưa đặt ở (c) (spec mục 3.5, NFR-010): nơi gọi tự chọn.
#[derive(Debug, Clone)]
pub struct Limits {
    pub timeout: Duration,
    /// byte bộ nhớ cam kết tối đa của tiến trình con; `None` = không giới hạn (vẫn đo bộ nhớ đỉnh)
    pub max_memory: Option<u64>,
}

#[derive(Debug)]
pub struct Isolated {
    pub info: RawInfo,
    pub f32_path: PathBuf,
    pub json_path: PathBuf,
    pub elapsed: Duration,
    /// bộ nhớ cam kết đỉnh của tiến trình con (byte), theo Job Object
    pub peak_memory_bytes: u64,
}

struct Job(windows_sys::Win32::Foundation::HANDLE);

impl Drop for Job {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

fn make_job(max_memory: Option<u64>) -> std::io::Result<Job> {
    unsafe {
        let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if h.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let job = Job(h);
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if let Some(m) = max_memory {
            info.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_PROCESS_MEMORY;
            info.ProcessMemoryLimit = m as usize;
        }
        let ok = SetInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(job)
    }
}

fn peak_memory(job: &Job) -> u64 {
    unsafe {
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        let ok = QueryInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            &mut info as *mut _ as *mut _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            std::ptr::null_mut(),
        );
        if ok == 0 {
            0
        } else {
            info.PeakProcessMemoryUsed as u64
        }
    }
}

/// Chạy `cli decode <raw> --out <out_dir>` như tiến trình con và đọc kết quả. `cli` là đường dẫn `edp-raw-cli.exe`.
/// Vượt `limits.timeout` thì kill và trả `RAW_DECODE_LIMIT`; vượt bộ nhớ thì tiến trình con thất bại, cũng trả `RAW_DECODE_LIMIT`.
/// Lưu ý: tiến trình con được gán vào Job Object ngay sau khi tạo, nên giới hạn áp cho phần cấp phát sau đó.
pub fn decode_isolated(cli: &Path, raw: &Path, out_dir: &Path, limits: &Limits) -> Result<Isolated, RawError> {
    std::fs::metadata(raw).map_err(RawError::Io)?;
    let stem = raw.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
    let job = make_job(limits.max_memory).map_err(RawError::Io)?;
    let start = Instant::now();
    let mut child = Command::new(cli)
        .arg("decode")
        .arg(raw)
        .arg("--out")
        .arg(out_dir)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(RawError::Io)?;
    let assigned = unsafe { AssignProcessToJobObject(job.0, child.as_raw_handle() as _) };
    if assigned == 0 {
        let e = std::io::Error::last_os_error();
        let _ = child.kill();
        let _ = child.wait();
        return Err(RawError::Io(e));
    }
    let mut stderr = child.stderr.take().expect("stderr đã nối ống");
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stderr.read_to_string(&mut s);
        s
    });
    let status = loop {
        match child.try_wait().map_err(RawError::Io)? {
            Some(st) => break st,
            None => {
                if start.elapsed() >= limits.timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = reader.join();
                    return Err(RawError::Limit { detail: format!("quá thời gian {} ms", limits.timeout.as_millis()) });
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    };
    let elapsed = start.elapsed();
    let err_text = reader.join().unwrap_or_default();
    let peak = peak_memory(&job);
    if status.success() {
        let f32_path = out_dir.join(format!("{stem}.f32"));
        let json_path = out_dir.join(format!("{stem}.json"));
        let info: RawInfo = serde_json::from_slice(&std::fs::read(&json_path).map_err(RawError::Io)?)
            .map_err(|e| RawError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)))?;
        return Ok(Isolated { info, f32_path, json_path, elapsed, peak_memory_bytes: peak });
    }
    // CLI thất bại có cấu trúc: dòng JSON cuối ở stderr
    if let Some(r) = err_text.lines().rev().find_map(|l| serde_json::from_str::<ErrorReport>(l.trim()).ok()) {
        return Err(RawError::from_report(r));
    }
    let code = status.code().map(|c| format!("{c:#x}")).unwrap_or_else(|| "?".into());
    if limits.max_memory.is_some() {
        Err(RawError::Limit { detail: format!("tiến trình giải mã thoát bất thường (mã {code}) khi có giới hạn bộ nhớ") })
    } else {
        Err(RawError::Unsupported { make: None, model: None, detail: format!("tiến trình giải mã thoát bất thường (mã {code})") })
    }
}
```

- [ ] **Bước 4: Tạo `crates/edp-raw/src/bin/edp-raw-cli.rs`:**

```rust
//! `edp-raw-cli decode <tệp RAW> --out <thư mục>`: giải mã một tệp, ghi `<tên>.f32` và `<tên>.json`.
//! Lỗi: thoát mã 2 và in một dòng JSON (`ErrorReport`) ra stderr. Dùng như tiến trình con có giới hạn (`decode_isolated`).
use edp_raw::{decode_file, write_decoded, DecodeOptions, RawError};
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(e: &RawError) -> ExitCode {
    eprintln!("{}", serde_json::to_string(&e.to_report()).unwrap_or_else(|_| "{}".into()));
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (raw, out) = match args.as_slice() {
        [cmd, raw, flag, out] if cmd == "decode" && flag == "--out" => (PathBuf::from(raw), PathBuf::from(out)),
        _ => {
            eprintln!("dùng: edp-raw-cli decode <tệp RAW> --out <thư mục>");
            return ExitCode::from(64);
        }
    };
    let stem = raw.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
    match decode_file(&raw, &DecodeOptions::default()) {
        Ok(d) => match write_decoded(&out, &stem, &d) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => fail(&RawError::Io(e)),
        },
        Err(e) => fail(&e),
    }
}
```

- [ ] **Bước 5: Tạo `crates/edp-raw/tests/isolated.rs`:**

```rust
//! (c) tiêu chí 4 và 5: `decode_isolated` giống từng byte với `decode_file`; timeout và giới hạn bộ nhớ trả RAW_DECODE_LIMIT;
//! lỗi của tiến trình con có cấu trúc. Số đo thời gian và bộ nhớ đỉnh ghi nhận (tiêu chí 7).
mod common;
use common::*;
use edp_raw::{decode_file, decode_isolated, DecodeOptions, Limits, RawError};
use std::path::PathBuf;
use std::time::Duration;

fn cli() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_edp-raw-cli"))
}

fn generous() -> Limits {
    Limits { timeout: Duration::from_secs(120), max_memory: None }
}

#[test]
fn isolated_decode_is_byte_identical_to_in_process_decode() {
    for ext in EXTS {
        let path = sample(ext);
        let direct = decode_file(&path, &DecodeOptions::default()).unwrap();
        let out = scratch(&format!("iso_{ext}"));
        let iso = decode_isolated(&cli(), &path, &out, &generous()).unwrap_or_else(|e| panic!(".{ext}: {e}"));
        let got = std::fs::read(&iso.f32_path).unwrap();
        assert!(got == bytemuck::cast_slice::<f32, u8>(&direct.image.data), ".{ext}: tệp .f32 khác decode_file");
        assert_eq!(iso.info, direct.info, ".{ext}: metadata khác");
        println!(
            ".{ext}: tiến trình con {:.3} s, bộ nhớ cam kết đỉnh {:.0} MiB",
            iso.elapsed.as_secs_f64(),
            iso.peak_memory_bytes as f64 / 1048576.0
        );
        assert!(iso.peak_memory_bytes > 0, "Job Object phải báo bộ nhớ đỉnh");
    }
}

#[test]
fn tiny_timeout_returns_decode_limit() {
    let out = scratch("iso_timeout");
    let e = decode_isolated(&cli(), &sample("nef"), &out, &Limits { timeout: Duration::from_millis(1), max_memory: None }).err().expect("phải lỗi");
    assert_eq!(e.code(), Some("RAW_DECODE_LIMIT"), "{e}");
}

#[test]
fn tiny_memory_limit_returns_decode_limit() {
    let out = scratch("iso_memory");
    let e = decode_isolated(&cli(), &sample("nef"), &out, &Limits { timeout: Duration::from_secs(60), max_memory: Some(48 * 1024 * 1024) })
        .err()
        .expect("phải lỗi");
    assert_eq!(e.code(), Some("RAW_DECODE_LIMIT"), "{e}");
}

#[test]
fn isolated_unreadable_file_returns_structured_error() {
    let dir = scratch("iso_bad");
    let bad = dir.join("not_raw.cr2");
    std::fs::write(&bad, "văn bản, không phải RAW\n".repeat(100)).unwrap();
    let e = decode_isolated(&cli(), &bad, &dir.join("out"), &generous()).err().expect("phải lỗi");
    assert!(matches!(e, RawError::Unsupported { .. }), "{e}");
    let missing = decode_isolated(&cli(), std::path::Path::new("không_có.nef"), &dir.join("out2"), &generous()).err().expect("phải lỗi");
    assert!(matches!(missing, RawError::Io(_)), "{missing}");
}
```

- [ ] **Bước 6: Build.** Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; cargo build -p edp-raw -j 2`. Kỳ vọng: `Finished`, không `warning`.

- [ ] **Bước 7: Chạy test.** Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; $env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; cargo test -p edp-raw -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng: 10 test đạt (`decode` 3, `errors` 3, `isolated` 4). Test `isolated_decode_is_byte_identical_to_in_process_decode` in 4 dòng `.nef: tiến trình con ... s, bộ nhớ cam kết đỉnh ... MiB` (ghi lại 4 dòng đó; số dao động giữa các lần chạy). Test `tiny_memory_limit_returns_decode_limit` và `tiny_timeout_returns_decode_limit` đạt.

- [ ] **Bước 8: Báo cáo** vào tệp báo cáo: tệp đã tạo hoặc ghi đè, lệnh, kết quả thật, bốn dòng thời gian và bộ nhớ đỉnh.

---

### Task 3: Kiểm chứng toàn bộ, số đo, tài liệu

**Giao diện:** Consumes: crate `edp-raw` hoàn chỉnh (Task 1 và 2). Produces: `docs/gd1/GD1c-results.md`, `docs/gd1/GD1c.json`; cập nhật `docs/specs/raw-support-matrix.md` và `docs/architecture/architecture.md` (ADR-004). **Không sửa `CLAUDE.md`** (controller làm).

- [ ] **Bước 1: Test toàn workspace** (có thể mất vài phút; dùng timeout 600000 hoặc chạy nền). Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; $env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; cargo test --workspace -j 2 -- --test-threads=1`. Kỳ vọng: mọi binary đạt, 0 lỗi. Ghi số test của từng binary (đọc các dòng `test result` kèm tên binary `Running ...`): edp_core, edp_engine lib, b1_parity, b2_parity, b3_parity, b3b_parity, gamut_parity, golden, gpu_parity, edp_raw (lib, edp-raw-cli, decode, errors, isolated), edp_wasm.

- [ ] **Bước 2: Build wasm32 và kiểm edp-raw ngoài đồ thị wasm.** Lệnh 1: `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`). Lệnh 2: `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String edp-raw` (kỳ vọng không có dòng nào).

- [ ] **Bước 3: Số đo ghi nhận.** Lệnh: `cargo test -p edp-raw --test decode --test isolated -j 2 -- --test-threads=1 --nocapture`. Ghi: mỗi tệp `.nef/.arw/.cr2/.cr3`: hãng, model, kích thước, MP, giây, giây trên MP, tỷ lệ bão hòa, decoder (từ test `decode`); và giây và MiB đỉnh của tiến trình con (từ test `isolated`). Chạy lệnh hai lần, ghi cả hai lần (số dao động).

- [ ] **Bước 4: Giấy phép và phụ thuộc (tiêu chí 6).** Chạy và ghi đầu ra thật:
  1. `& E:\msys64\usr\bin\pacman.exe -Qi mingw-w64-x86_64-libraw | Select-String '^(Name|Version|Licenses|Depends On)'` (kỳ vọng `0.22.3-1`, `spdx:LGPL-2.1 OR CDDL-1.0`).
  2. Công cụ Grep, mẫu `GPL2|GPL3|DEMOSAIC_PACK`, thư mục `E:\msys64\mingw64\include\libraw` (kỳ vọng **không có kết quả**: các tiêu đề chỉ nhắc "LICENSE.LGPL", không khớp mẫu này; không có hằng số gói demosaic GPL).
  3. `Select-String -Path E:\msys64\mingw64\bin\libraw-25.dll -Pattern 'DEMOSAIC_PACK|GPL2|GPL3' -Encoding Default -List` (kỳ vọng không có kết quả).
  4. `& E:\msys64\mingw64\bin\objdump.exe -p target\debug\edp-raw-cli.exe | Select-String 'DLL Name'` (kỳ vọng có `libraw-25.dll`, tức link động).
  5. `cargo tree -p edp-raw --edges normal,build,dev` (ghi danh sách crate) và `cargo info cc`, `cargo info windows-sys`, `cargo info sha2` (ghi dòng `license:` và `version:`; kỳ vọng `MIT OR Apache-2.0`).
  Điều kiện của tiêu chí 6: 1 và 2, 3 như kỳ vọng. Nếu khác, **dừng và báo controller**.

- [ ] **Bước 5: Viết `docs/gd1/GD1c-results.md`** (tiếng Việt, UTF-8 không BOM, công cụ Write), cùng khung với `docs/gd1/GD1b3b-results.md` (đọc tệp đó để theo cấu trúc). Nội dung:
  - Đầu: ngày 2026-11-12; spec; plan; máy (Windows 11, Rust 1.99.1 `x86_64-pc-windows-gnu`, LibRaw 0.22.3 từ gói MSYS2 `mingw-w64-x86_64-libraw` 0.22.3-1, giấy phép gói như Bước 4); phiên bản rawpy dùng cho băm tham chiếu (0.28.0, LibRaw 0.22.2, từ `reference_hashes.json`).
  - **Bảng tiêu chí ra** (spec mục 5), cột `# | Tiêu chí | Kết quả | Bằng chứng`:
    1. `cargo test --workspace` và build wasm32 đạt — PASS nếu Bước 1 và 2 như kỳ vọng.
    2. Cả 4 tệp thật giải mã được, hãng, model, kích thước đúng — PASS nếu test `decode` đạt (hãng, model, kích thước nêu ở Bước 3).
    3. So với rawpy — **PASS có điều kiện khai báo**: NEF, ARW, CR2 giống băm rawpy từng bit; CR3 lệch 6 pixel trên 26183520 (số controller đo, mục Khai báo điểm 2), chủ dự án chấp nhận 2026-11-12; test CR3 dùng băm hồi quy của edp-raw.
    4. Lỗi có cấu trúc — PASS nếu test `errors` và 3 test `isolated` liên quan đạt (cắt cụt, văn bản, rỗng → `RAW_UNSUPPORTED`; timeout 1 ms và giới hạn bộ nhớ 48 MiB → `RAW_DECODE_LIMIT`; thiếu tệp → lỗi đọc tệp).
    5. `decode_isolated` giống từng byte với `decode_file` — PASS nếu test `isolated_decode_is_byte_identical_to_in_process_decode` đạt.
    6. Giấy phép — PASS nếu Bước 4 như kỳ vọng; nêu giấy phép và phiên bản của LibRaw, `cc`, `windows-sys`, `sha2`; lớp keo là mã của dự án (workspace `license = "UNLICENSED"`); NFR-016.
    7. Số đo ghi nhận — chỉ ghi nhận (DEC-018), không có trạng thái PASS/FAIL: bảng số đo (Bước 3).
    8. Tài liệu — PASS khi tệp này, `GD1c.json`, ma trận hỗ trợ RAW và ADR-004 đã cập nhật.
    Dòng "Tổng: 8/8 (tiêu chí 3 có điều kiện khai báo); (c) chờ controller đóng và cập nhật CLAUDE.md."
  - Mục **Kết quả đo**: bảng 4 tệp (hãng, model, kích thước, MP, giây giải mã hai lần chạy, giây trên MP, tỷ lệ bão hòa, decoder, giây và MiB tiến trình con); so sánh: S-1 trung vị 0,064 giây mỗi megapixel qua rawpy (từ `docs/spikes/S-1-results.md`), ghi rõ không so trực tiếp (điểm 8 khai báo). Bảng số test từng binary (Bước 1). Kích thước wasm không đổi vì edp-raw ngoài đồ thị (kết quả `cargo tree`).
  - Mục **Khai báo giới hạn và điểm lệch**: chép nguyên bảng 10 điểm ở mục "Khai báo giới hạn và điểm lệch" của plan này.
  - Mục **Phát hiện**: (1) CR3 lệch 6 pixel (số liệu), nguyên nhân chưa rõ; (2) cờ UNICODEPATHS không bật nhưng mở được tên Unicode; (3) LibRaw trả `-100013` dưới giới hạn bộ nhớ; (4) bộ nhớ đỉnh của tiến trình con (số Bước 3) để chủ dự án chốt NFR-010.
  - Mục **Việc còn mở**: (c2) phục hồi vùng cháy; giá trị mặc định timeout và giới hạn bộ nhớ khi làm job ingest; ghi DLL phụ thuộc (`E:\msys64\mingw64\bin`) vào runbook triển khai; proxy, thumbnail, cache f16, `edp-api`; Nikon D750 và Canon 450D chưa có tệp; Linux (Job Object chỉ Windows); xác định nguyên nhân lệch CR3 nếu cần bit-giống-hệt (biên dịch LibRaw 0.22.2 từ mã nguồn).

- [ ] **Bước 6: Viết `docs/gd1/GD1c.json`** (UTF-8 không BOM, Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd1/GD1c.json',encoding='utf-8'))"`): khóa `phase` ("GD1c"), `date`, `criteria` (c1 đến c8; c3 là `"PASS"` kèm khóa `c3_note` ghi điều kiện), `numbers` (tests theo binary; `libraw_version`; `files` gồm ext, make, model, width, height, seconds hai lần, saturated_fraction, decoder, isolated_seconds, isolated_peak_mib; `cr3_diff` gồm pixels 6, total 26183520, max_level16 209, bbox), `findings`, `pending_owner` (mảng rỗng).

- [ ] **Bước 7: Cập nhật `docs/specs/raw-support-matrix.md`.** Dùng Edit: ngay sau đoạn kết thúc bằng `Các model còn lại vẫn ở mức "—".` (dòng bắt đầu `Cập nhật 2026-11-08 theo spike S-1`), thêm một dòng trống và đoạn:
  `Cập nhật 2026-11-12 theo GĐ1c (docs/gd1/GD1c-results.md): giải mã lại 4 tệp đó bằng crate edp-raw (LibRaw 0.22.3 qua FFI). Nikon Z 30, Sony ILCE-7M4 và Canon EOS 5D Mark II giống bản rawpy (LibRaw 0.22.2) từng bit; Canon EOS RP (CR3) lệch 6 pixel trên 26183520 (chủ dự án chấp nhận). Bộ giải mã LibRaw báo: <decoder của từng tệp từ Bước 3>; chưa đọc riêng chế độ nén. Mức vẫn là B, vẫn chỉ đúng cho đúng 4 tệp.`
  Không đổi các hàng bảng.

- [ ] **Bước 8: Cập nhật `docs/architecture/architecture.md`.** (a) Dùng Edit: `- **Trạng thái:** Proposed\n- **Lý do:** LibRaw bao phủ hầu hết hãng cần thiết;` thành `- **Trạng thái:** Accepted (chủ dự án chọn LibRaw qua FFI, 2026-11-12)\n- **Lý do:** LibRaw bao phủ hầu hết hãng cần thiết;` (chỉ đổi dòng Trạng thái của ADR-004). (b) Ngay sau dòng kết thúc `không dùng gói demosaic GPL3 (xem \`color-pipeline.md\` mục 3).` của ADR-004, thêm dòng: `- **Kiểm chứng GĐ1c (2026-11-12):** crate edp-raw gọi LibRaw 0.22.3 (gói MSYS2, link động, lớp keo C++) giải mã 4 tệp thật; NEF, ARW, CR2 giống rawpy (LibRaw 0.22.2) từng bit, CR3 lệch 6 pixel trên 26183520 (chủ dự án chấp nhận); tiến trình con có timeout và giới hạn bộ nhớ (Job Object) trả RAW_DECODE_LIMIT, lỗi đọc trả RAW_UNSUPPORTED; giữ kẹp vùng cháy (phục hồi ở (c2)). Xem \`docs/gd1/GD1c-results.md\`.`

- [ ] **Bước 9: Kiểm baseline không đổi.** Lệnh: `py -3 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo; controller so với ảnh chụp.

- [ ] **Bước 10: Báo cáo** vào tệp báo cáo: danh sách tài liệu đã tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.
