# GĐ1c2 — Phục hồi vùng cháy khi giải mã RAW: kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. Mã trong plan đã được controller chạy thử trong thư mục thử `E:\tools\probe\gd1c2` (edp-raw: 19 test đạt; edp-engine: test cửa sổ và test GPU so CPU trên dữ liệu thật đạt); bạn chép đúng nguyên văn, không "cải thiện".

**Mục tiêu:** thêm chế độ phục hồi vùng cháy cho `edp-raw`: `HighlightMode::{Clip, Rebuild(3..=9)}` (rebuild của LibRaw rồi chia lại hệ số `gain = max ÷ min` của hệ số cân bằng trắng), ảnh ra f32 có thể vượt 1,0; CLI nhận `--highlight`; kiểm chứng so với rawpy trên 5 tệp mẫu, bằng GPU so CPU trên dữ liệu thật vượt 1,0, và sinh gói ảnh để chủ dự án chọn mức n bằng mắt.

**Kiến trúc:** chỉ đổi `crates/edp-raw` (lớp keo C++ nhận tham số `highlight`; `lib.rs` tính `gain` và chia lại; `isolated.rs` và CLI chuyển chế độ) và thêm phần hỗ trợ test cho `crates/edp-engine` (hai hàm chọn cửa sổ trong `testutil`, một test, một ví dụ sinh gói ảnh). **Không đổi hành vi của engine.**

**Công nghệ:** như GĐ1c (Rust 1.99.1 `x86_64-pc-windows-gnu`, LibRaw 0.22.3 link động, `cc`, `windows-sys`, `sha2`, `bytemuck`, `serde`).

**Spec:** `docs/superpowers/specs/2026-11-12-edp-gd1c2-highlight-recovery-design.md` (đã duyệt 2026-11-12). Đọc cả spec; spec là căn cứ khi plan và spec có chỗ khác nhau.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)**; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.cpp`, `.h`, `.toml`, `.json`, `.md`, `.py` (chèn BOM; CLAUDE.md quy tắc 8). Tệp UTF-8 không BOM, xuống dòng LF (Write và Edit giữ đúng).
- Mỗi phiên PowerShell trước khi chạy `cargo`: `. E:\tools\edp-env.ps1`, rồi `$env:CARGO_INCREMENTAL="0"`, và `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"`. Dùng `-j 2` cho cargo và `-- --test-threads=1` cho test. Không sửa PATH hay biến môi trường vĩnh viễn.
- Chạy từ thư mục `E:\Project\EDP`. Stderr của cargo trong PowerShell 5.1 có thể hiện `NativeCommandError`; đó chỉ là cách PowerShell hiển thị stderr, hãy đọc dòng `Finished` và `test result`.
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Tệp mẫu (`spikes/samples`, `spikes/samples/highlights`) có thể chứa ảnh người; chỉ băm, đếm và đo số. Gói ảnh duyệt sinh ra chỉ để **chủ dự án** xem: bạn không mở các tệp PNG; chỉ chạy script thống kê số mà plan ghi. Không in thời gian chụp hay GPS.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** (kèm tên lệnh) hoặc từ giá trị plan ghi rõ là "controller đo". Không chép số từ trí nhớ.
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`; không sửa `crates/edp-raw/tests/reference_hashes.json`, `crates/edp-raw/tests/reference_highlight_hashes.json` và `tools/raw-bridge/*.py` (controller đã sinh; chủ dự án quyết định băm tham chiếu); không sửa `crates/edp-core`, `crates/edp-wasm`, `Cargo.toml`.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.

## Trạng thái có sẵn (controller đã làm trước khi viết plan, 2026-11-12)

- (c) đã đóng; `crates/edp-raw` đang ở trạng thái cuối của (c) (10 test). LibRaw 0.22.3 đã cài (`E:\msys64`). **Không cài lại.**
- Mẫu vùng cháy do chủ dự án thêm: `spikes/samples/highlights/` (một tệp Canon EOS R6, đã chuyển khỏi thư mục gốc `samples` để các test của (c) vẫn thấy đúng một tệp mỗi đuôi) và một dòng ở `spikes/samples/manifest.csv`.
- `tools/raw-bridge/make_reference_highlight_hashes.py` và `crates/edp-raw/tests/reference_highlight_hashes.json` (băm SHA-256 của f32 do rawpy 0.28.0 / LibRaw 0.22.2 giải mã ở chế độ rebuild 3, 5, 7, 9 cho 5 tệp, khóa `nef`, `arw`, `cr2`, `cr3`, `r6`, cùng công thức `f32(v)/65535 × gain`); ba script đo `tools/raw-bridge/highlight_clip_stats.py`, `highlight_synth.py`, `highlight_scale_check.py`; script thống kê gói ảnh `E:\tools\tmp\pack_stats.py`; thư mục `E:\tools\tmp\arw_only` (một bản sao tệp ARW mẫu cho `highlight_synth.py` và `highlight_scale_check.py`).
- Controller đã kiểm trong thư mục thử: cả 20 băm rebuild (5 tệp × 4 mức) giống rawpy từng bit; thang đo được khớp `gain` dưới 4e-4; GPU so CPU trên cửa sổ 512×512 của ảnh R6 đã phục hồi: ΔE2000 tối đa 0,110848, lệch 8-bit tối đa 1 trên 3 backend.

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 3 chép vào kết quả)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | `HighlightMode` chỉ có `Clip` và `Rebuild(3..=9)`; không có unclip và blend | bài thử có đối chứng (spec mục 2): unclip và blend kém hẳn rebuild | không có |
| 2 | `DecodeOptions::default()` vẫn là `Clip` cho đến khi chủ dự án chọn n; Task 4 đổi mặc định | giữ hash của (c) không đổi trong lúc thực thi; chủ dự án muốn bật cho mọi ảnh vào | các test truyền chế độ rõ ràng nên không phụ thuộc mặc định |
| 3 | `saturated_fraction` ở chế độ rebuild đo độ chạm trần của bộ đệm 16-bit LibRaw (pixel có kênh bằng 65535), không phải độ cháy theo nghĩa kẹp | cùng định nghĩa với (c) | không dùng để so với chế độ `Clip` |
| 4 | serde_json mặc định có thể lệch 1 bit khi đọc lại số thực f64, nên test so metadata qua JSON cho phép `saturated_fraction` lệch tối đa 1e-12 (các trường khác giống hệt) | tránh đổi cấu hình serde_json của cả workspace (sẽ ảnh hưởng đọc Recipe của engine) | chỉ ở test `isolated.rs` |
| 5 | Thời gian rebuild tăng rất nhanh theo n và theo số pixel cần dựng lại (controller đo ở thư mục thử, profile dev): NEF 20,88 MP 1,6; 2,6; 6,8; 21,1 s cho n = 3, 5, 7, 9 so với khoảng 1,1 s của `Clip`; ARW 32,95 MP 2,0; 3,7; 10,4; 32,0 s; R6 20,17 MP 1,2; 1,9; 4,1; 6,8 s | tính toán của LibRaw | chỉ ghi nhận (DEC-018); chủ dự án cân nhắc khi chọn n |
| 6 | Pixel cháy hẳn cả ba kênh chỉ lên được đến trần dữ liệu thật (= `gain`, R6 1,763); ở R6 từ phân vị 90 của vùng cháy đã chạm trần | không có thông tin vượt trần cảm biến | không dựng lại vượt trần (spec mục 4) |
| 7 | Hai hàm `brightest_window`, `edge_window` thêm vào `edp_engine::testutil` (mô-đun công khai dùng cho test và ví dụ); `testutil` ghi "chỉ ảnh tổng hợp": hai hàm chỉ nhận một `ImageBuf` bất kỳ, ảnh thật chỉ đọc trong test và ví dụ qua đường dẫn bên ngoài | cần dùng chung giữa test và ví dụ | không đổi hành vi engine |
| 8 | Bài thử có đối chứng `highlight_synth.py` chỉ trên **một ảnh ARW** (`half_size`), vùng cắt giả lập | spec mục 5 điểm 1 | bằng chứng mô tả, không phải chỉ tiêu chất lượng |
| 9 | Test `highlight.rs` giải mã 20 lần ở profile dev (khoảng 4 phút); `highlight_parity` của engine cần biến `EDP_HIGHLIGHT_F32` trỏ tới tệp `.f32` rebuild (thiếu thì **hỏng**, cùng quy ước các test cần mẫu) | quy ước dự án | `cargo test --workspace` cần chuẩn bị tệp `.f32` trước (Task 3 Bước 1) |
| 10 | Gói ảnh duyệt từ ảnh R6 có thể chứa người | mẫu do chủ dự án cung cấp | chỉ chủ dự án xem; subagent không mở |

## Cấu trúc tệp

| Tệp | Việc |
|---|---|
| `crates/edp-raw/shim/edp_libraw_shim.h`, `.cpp` (ghi đè) | tham số `highlight` của lớp keo |
| `crates/edp-raw/src/ffi.rs`, `lib.rs`, `isolated.rs`, `src/bin/edp-raw-cli.rs` (ghi đè) | API `HighlightMode`, `gain`, metadata, CLI `--highlight`, `decode_isolated` nhận `DecodeOptions` |
| `crates/edp-raw/tests/common/mod.rs`, `decode.rs`, `isolated.rs` (ghi đè), `highlight.rs` (mới) | test |
| `crates/edp-raw/Cargo.toml`, `build.rs`, `tests/errors.rs`, hai tệp JSON tham chiếu | **giữ nguyên** |
| `crates/edp-engine/src/testutil.rs` (sửa), `tests/highlight_parity.rs`, `examples/review_highlight.rs` (mới) | phần hỗ trợ test và gói ảnh |
| `docs/gd1/GD1c2-results.md`, `GD1c2.json` (Task 3); cập nhật tài liệu (Task 4) | tài liệu |

---

### Task 1: `edp-raw`: chế độ vùng cháy, hệ số, metadata, CLI, test

**Giao diện:** Produces: `edp_raw::{HighlightMode::{Clip, Rebuild(RebuildLevel)}, RebuildLevel::{new(u8)->Option, get}, HighlightMode::{rebuild(u8)->Option<HighlightMode>, name()->String}, FromStr/Display cho HighlightMode, highlight_gain([f32;4], HighlightMode)->Option<f32>, decode_params(HighlightMode)->String, DecodeOptions{highlight}::{default() = Clip, with_highlight}, RawInfo{highlight_mode: String, highlight_gain: f32 (thêm vào), ...}, decode_file(&Path, &DecodeOptions), decode_isolated(cli, raw, out_dir, &DecodeOptions, &Limits)}`; CLI `edp-raw-cli decode <raw> --out <dir> [--highlight clip|rebuild3..rebuild9]`; mã thoát 64 khi tham số sai. Consumes: mọi thứ của (c).

- [ ] **Bước 1: Ghi đè `crates/edp-raw/shim/edp_libraw_shim.h`.** Đọc tệp hiện có trước khi ghi:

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

/* Giải mã một tệp bằng các tham số cố định của (c) (xem spec GĐ1c mục 3.2), trừ chế độ vùng cháy `highlight`
   (0 = kẹp; 3..9 = rebuild n của LibRaw; spec GĐ1c2 mục 3.1). `path` là đường dẫn rộng kết thúc bằng 0.
   Luôn điền `out` (kể cả khi lỗi); luôn phải gọi edp_free(out) sau đó. */
void edp_decode_file(const wchar_t *path, int highlight, EdpOut *out);
void edp_free(EdpOut *out);

#ifdef __cplusplus
}
#endif
#endif
```

- [ ] **Bước 2: Ghi đè `crates/edp-raw/shim/edp_libraw_shim.cpp`:**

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

void edp_decode_file(const wchar_t *path, int highlight, EdpOut *out) {
    std::memset(out, 0, sizeof(*out));
    libraw_data_t *lr = libraw_init(0);
    if (!lr) {
        fail(out, 0, LIBRAW_UNSUFFICIENT_MEMORY);
        return;
    }
    out->internal_lr = lr;

    // Tham số (c), giống S-1 và tools/raw-bridge/raw_to_f32.py: cân bằng trắng của máy, không tự sáng, 16-bit,
    // Rec.2020 (chỉ số 8 của dcraw/LibRaw, cùng giá trị rawpy dùng), gamma tuyến tính (1, 1), demosaic AHD (3),
    // hướng ảnh theo tệp (user_flip mặc định -1). Chế độ vùng cháy do người gọi chọn (0 = kẹp, 3..9 = rebuild n).
    lr->params.use_camera_wb = 1;
    lr->params.no_auto_bright = 1;
    lr->params.output_bps = 16;
    lr->params.output_color = 8;
    lr->params.gamm[0] = 1.0;
    lr->params.gamm[1] = 1.0;
    lr->params.user_qual = 3;
    lr->params.highlight = highlight;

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

- [ ] **Bước 3: Ghi đè `crates/edp-raw/src/ffi.rs`:**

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
    pub fn edp_decode_file(path: *const u16, highlight: c_int, out: *mut EdpOut);
    pub fn edp_free(out: *mut EdpOut);
}
```

- [ ] **Bước 4: Ghi đè `crates/edp-raw/src/lib.rs`:**

```rust
//! `edp-raw`: giải mã RAW bằng LibRaw (qua lớp keo C++, link động; ADR-004) thành ảnh tuyến tính Rec.2020 f32 (ADR-005)
//! cùng metadata. Tham số giải mã cố định, giống S-1 (spec GĐ1c mục 3.2), trừ chế độ vùng cháy (spec GĐ1c2 mục 3.1): `Clip` kẹp ở 1,0
//! như (c); `Rebuild(n)` dùng chế độ rebuild n của LibRaw rồi chia lại hệ số để vùng không cháy giữ độ sáng như `Clip`, giá trị ra có thể
//! lớn hơn 1,0 (tới `highlight_gain`).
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
use std::str::FromStr;

pub use isolated::{decode_isolated, Isolated, Limits};

/// Mức rebuild của LibRaw: 3 đến 9 (spec GĐ1c2 mục 3.1). Không tạo được giá trị ngoài khoảng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebuildLevel(u8);

impl RebuildLevel {
    pub fn new(n: u8) -> Option<Self> {
        if (3..=9).contains(&n) {
            Some(RebuildLevel(n))
        } else {
            None
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

/// Chế độ vùng cháy khi giải mã.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightMode {
    /// Kẹp ở 1,0 (như (c)).
    Clip,
    /// Rebuild n của LibRaw rồi chia lại hệ số; giá trị ra có thể vượt 1,0.
    Rebuild(RebuildLevel),
}

impl HighlightMode {
    /// `Rebuild(n)` nếu n trong 3..=9.
    pub fn rebuild(n: u8) -> Option<Self> {
        RebuildLevel::new(n).map(HighlightMode::Rebuild)
    }

    /// Tên dùng trong `RawInfo`, `decode_params` và đối số CLI: `clip` hoặc `rebuild3` đến `rebuild9`.
    pub fn name(self) -> String {
        match self {
            HighlightMode::Clip => "clip".to_string(),
            HighlightMode::Rebuild(l) => format!("rebuild{}", l.get()),
        }
    }

    fn libraw_value(self) -> i32 {
        match self {
            HighlightMode::Clip => 0,
            HighlightMode::Rebuild(l) => l.get() as i32,
        }
    }
}

impl std::fmt::Display for HighlightMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

impl FromStr for HighlightMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        if s == "clip" {
            return Ok(HighlightMode::Clip);
        }
        if let Some(n) = s.strip_prefix("rebuild").and_then(|d| d.parse::<u8>().ok()) {
            if let Some(m) = HighlightMode::rebuild(n) {
                return Ok(m);
            }
        }
        Err(format!("chế độ vùng cháy không hợp lệ: {s:?} (dùng clip hoặc rebuild3 đến rebuild9)"))
    }
}

/// Hệ số chia lại: `max(R, G, B) / min(R, G, B)` của hệ số cân bằng trắng của máy (f32) ở chế độ rebuild, 1 ở chế độ `Clip`
/// (spec GĐ1c2 mục 3.2). `None` nếu hệ số không hợp lệ (không dương hoặc không hữu hạn).
pub fn highlight_gain(cam_mul: [f32; 4], mode: HighlightMode) -> Option<f32> {
    match mode {
        HighlightMode::Clip => Some(1.0),
        HighlightMode::Rebuild(_) => {
            let m = [cam_mul[0], cam_mul[1], cam_mul[2]];
            if !m.iter().all(|x| x.is_finite() && *x > 0.0) {
                return None;
            }
            let lo = m.iter().cloned().fold(f32::INFINITY, f32::min);
            let hi = m.iter().cloned().fold(0.0f32, f32::max);
            Some(hi / lo)
        }
    }
}

/// Chuỗi tham số giải mã ghi vào `RawInfo.decode_params`, để biết ảnh nào cần giải mã lại khi đổi chế độ.
pub fn decode_params(mode: HighlightMode) -> String {
    format!("wb=camera;bps=16;color=rec2020;gamma=linear;demosaic=ahd;highlight={};flip=file", mode.name())
}

/// Tùy chọn giải mã. Mặc định hiện là `Clip` (như (c)); (c2) đổi mặc định sau khi chủ dự án chọn mức rebuild.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct DecodeOptions {
    pub highlight: HighlightMode,
}

impl Default for DecodeOptions {
    fn default() -> Self {
        DecodeOptions { highlight: HighlightMode::Clip }
    }
}

impl DecodeOptions {
    pub fn with_highlight(mut self, highlight: HighlightMode) -> Self {
        self.highlight = highlight;
        self
    }
}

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
    /// tỷ lệ pixel có ít nhất một kênh bằng 65535 trong ảnh 16-bit của LibRaw (cùng định nghĩa S-1). Ở chế độ rebuild đây là độ chạm
    /// trần của bộ đệm LibRaw, không phải độ cháy theo nghĩa kẹp.
    pub saturated_fraction: f64,
    pub decode_params: String,
    /// `clip` hoặc `rebuild3` đến `rebuild9`
    pub highlight_mode: String,
    /// hệ số đã nhân vào ảnh ra (1 ở chế độ `clip`)
    pub highlight_gain: f32,
}

pub struct Decoded {
    /// tuyến tính Rec.2020, f32; trong [0, 1] ở chế độ `Clip`, có thể tới `highlight_gain` ở chế độ rebuild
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

/// Giải mã một tệp RAW trong tiến trình hiện tại. Tham số cố định theo spec GĐ1c mục 3.2; chế độ vùng cháy theo `options`.
pub fn decode_file(path: &Path, options: &DecodeOptions) -> Result<Decoded, RawError> {
    use std::os::windows::ffi::OsStrExt;
    // lỗi đọc tệp (không tồn tại, không quyền) trả riêng, không lẫn với RAW_UNSUPPORTED
    std::fs::metadata(path).map_err(RawError::Io)?;
    assert_eq!(unsafe { ffi::edp_out_size() }, std::mem::size_of::<ffi::EdpOut>(), "EdpOut của Rust lệch lớp keo C++");
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY: EdpOut chỉ gồm số, mảng và con trỏ thô; mọi bit 0 hợp lệ. edp_decode_file tự memset rồi điền.
    let mut out = OutGuard(Box::new(unsafe { std::mem::zeroed() }));
    unsafe { ffi::edp_decode_file(wide.as_ptr(), options.highlight.libraw_value(), &mut *out.0) };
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
    let gain = highlight_gain(o.cam_mul, options.highlight).ok_or_else(|| unexpected(&format!("hệ số cân bằng trắng không hợp lệ {:?}", o.cam_mul)))?;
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
            // thứ tự cố định (chia rồi nhân) để giống từng bit với tham chiếu rawpy (spec GĐ1c2 mục 3.2)
            data.push(c as f32 / 65535.0 * gain);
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
        decode_params: decode_params(options.highlight),
        highlight_mode: options.highlight.name(),
        highlight_gain: gain,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebuild_level_accepts_only_3_to_9() {
        for n in 0..=255u8 {
            assert_eq!(RebuildLevel::new(n).is_some(), (3..=9).contains(&n), "n={n}");
        }
        assert_eq!(HighlightMode::rebuild(9).unwrap().name(), "rebuild9");
        assert!(HighlightMode::rebuild(2).is_none() && HighlightMode::rebuild(10).is_none());
    }

    #[test]
    fn highlight_mode_parses_and_prints_round_trip() {
        assert_eq!("clip".parse::<HighlightMode>().unwrap(), HighlightMode::Clip);
        for n in 3..=9u8 {
            let m = HighlightMode::rebuild(n).unwrap();
            assert_eq!(m.to_string().parse::<HighlightMode>().unwrap(), m);
        }
        for bad in ["", "Clip", "rebuild", "rebuild2", "rebuild10", "rebuild3x", "unclip", "blend"] {
            assert!(bad.parse::<HighlightMode>().is_err(), "{bad:?} phải bị từ chối");
        }
    }

    #[test]
    fn gain_is_one_for_clip_and_max_over_min_for_rebuild() {
        let cam = [1805.0, 1024.0, 1689.0, 1024.0];
        assert_eq!(highlight_gain(cam, HighlightMode::Clip), Some(1.0));
        assert_eq!(highlight_gain(cam, HighlightMode::rebuild(9).unwrap()), Some(1805.0 / 1024.0));
        // kênh G2 (chỉ số 3) không tham gia
        assert_eq!(highlight_gain([2.0, 1.0, 1.5, 9.0], HighlightMode::rebuild(5).unwrap()), Some(2.0));
        for bad in [[0.0, 1.0, 1.0, 1.0], [1.0, -1.0, 1.0, 1.0], [f32::NAN, 1.0, 1.0, 1.0], [f32::INFINITY, 1.0, 1.0, 1.0]] {
            assert_eq!(highlight_gain(bad, HighlightMode::rebuild(5).unwrap()), None, "{bad:?}");
        }
    }

    #[test]
    fn decode_params_names_the_mode_and_default_is_clip() {
        assert!(decode_params(HighlightMode::Clip).contains("highlight=clip"));
        assert!(decode_params(HighlightMode::rebuild(7).unwrap()).contains("highlight=rebuild7"));
        assert_eq!(DecodeOptions::default().highlight, HighlightMode::Clip);
        assert_eq!(DecodeOptions::default().with_highlight(HighlightMode::rebuild(3).unwrap()).highlight.name(), "rebuild3");
    }
}
```

- [ ] **Bước 5: Ghi đè `crates/edp-raw/src/isolated.rs`:**

```rust
//! Giải mã trong tiến trình con có giới hạn thời gian và bộ nhớ (ADR-004, NFR-010). Giới hạn bộ nhớ dùng Windows Job Object.
use crate::{DecodeOptions, ErrorReport, RawError, RawInfo};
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

/// Chạy `cli decode <raw> --out <out_dir> --highlight <chế độ>` như tiến trình con và đọc kết quả. `cli` là đường dẫn `edp-raw-cli.exe`.
/// Vượt `limits.timeout` thì kill và trả `RAW_DECODE_LIMIT`; vượt bộ nhớ thì tiến trình con thất bại, cũng trả `RAW_DECODE_LIMIT`.
/// Lưu ý: tiến trình con được gán vào Job Object ngay sau khi tạo, nên giới hạn áp cho phần cấp phát sau đó.
pub fn decode_isolated(cli: &Path, raw: &Path, out_dir: &Path, options: &DecodeOptions, limits: &Limits) -> Result<Isolated, RawError> {
    std::fs::metadata(raw).map_err(RawError::Io)?;
    let stem = raw.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
    let job = make_job(limits.max_memory).map_err(RawError::Io)?;
    let start = Instant::now();
    let mut child = Command::new(cli)
        .arg("decode")
        .arg(raw)
        .arg("--out")
        .arg(out_dir)
        .arg("--highlight")
        .arg(options.highlight.name())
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

- [ ] **Bước 6: Ghi đè `crates/edp-raw/src/bin/edp-raw-cli.rs`:**

```rust
//! `edp-raw-cli decode <tệp RAW> --out <thư mục> [--highlight clip|rebuild3|…|rebuild9]`: giải mã một tệp, ghi `<tên>.f32` và
//! `<tên>.json`. Không có `--highlight` thì dùng `DecodeOptions::default()`.
//! Lỗi: thoát mã 2 và in một dòng JSON (`ErrorReport`) ra stderr. Dùng như tiến trình con có giới hạn (`decode_isolated`).
use edp_raw::{decode_file, write_decoded, DecodeOptions, HighlightMode, RawError};
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(e: &RawError) -> ExitCode {
    eprintln!("{}", serde_json::to_string(&e.to_report()).unwrap_or_else(|_| "{}".into()));
    ExitCode::from(2)
}

fn usage() -> ExitCode {
    eprintln!("dùng: edp-raw-cli decode <tệp RAW> --out <thư mục> [--highlight clip|rebuild3|...|rebuild9]");
    ExitCode::from(64)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (raw, out, highlight) = match args.as_slice() {
        [cmd, raw, flag, out] if cmd == "decode" && flag == "--out" => (PathBuf::from(raw), PathBuf::from(out), None),
        [cmd, raw, flag, out, hflag, mode] if cmd == "decode" && flag == "--out" && hflag == "--highlight" => match mode.parse::<HighlightMode>() {
            Ok(m) => (PathBuf::from(raw), PathBuf::from(out), Some(m)),
            Err(e) => {
                eprintln!("{e}");
                return usage();
            }
        },
        _ => return usage(),
    };
    let options = match highlight {
        Some(m) => DecodeOptions::default().with_highlight(m),
        None => DecodeOptions::default(),
    };
    let stem = raw.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
    match decode_file(&raw, &options) {
        Ok(d) => match write_decoded(&out, &stem, &d) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => fail(&RawError::Io(e)),
        },
        Err(e) => fail(&e),
    }
}
```

- [ ] **Bước 7: Ghi đè `crates/edp-raw/tests/common/mod.rs`:**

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

fn only_one_in(dir: &std::path::Path, ext: Option<&str>) -> PathBuf {
    let rd = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("không đọc được thư mục mẫu {}: {e} (đặt EDP_RAW_SAMPLES)", dir.display()));
    let found: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && ext.map(|x| p.extension().map(|e| e.to_string_lossy().eq_ignore_ascii_case(x)).unwrap_or(false)).unwrap_or(true))
        .collect();
    assert_eq!(found.len(), 1, "cần đúng một tệp{} trong {}, thấy {}", ext.map(|x| format!(" .{x}")).unwrap_or_default(), dir.display(), found.len());
    found.into_iter().next().unwrap()
}

/// Đúng một tệp có phần mở rộng `ext` (không phân biệt hoa thường) trong thư mục mẫu.
pub fn sample(ext: &str) -> PathBuf {
    only_one_in(&samples_dir(), Some(ext))
}

/// Mẫu vùng cháy (Canon EOS R6): đúng một tệp trong thư mục con `highlights` của thư mục mẫu.
pub fn highlight_sample() -> PathBuf {
    only_one_in(&samples_dir().join("highlights"), None)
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

#[derive(Deserialize)]
pub struct HlMode {
    pub sha256: String,
    pub gain: f32,
}

#[derive(Deserialize)]
pub struct HlFile {
    pub key: String,
    pub width: u32,
    pub height: u32,
    pub modes: std::collections::BTreeMap<String, HlMode>,
}

#[derive(Deserialize)]
pub struct HlDoc {
    pub rawpy: String,
    pub libraw: String,
    pub files: Vec<HlFile>,
}

/// Băm tham chiếu rebuild do rawpy sinh (`tools/raw-bridge/make_reference_highlight_hashes.py`); khóa nef, arw, cr2, cr3, r6.
pub fn highlight_reference() -> HlDoc {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/reference_highlight_hashes.json");
    serde_json::from_slice(&std::fs::read(&p).unwrap_or_else(|e| panic!("thiếu {}: {e}", p.display()))).expect("reference_highlight_hashes.json hợp lệ")
}

/// Thư mục tạm trong `target/` (không ghi ra ngoài target).
pub fn scratch(name: &str) -> PathBuf {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/edp-raw-tests").join(name);
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}
```

- [ ] **Bước 8: Ghi đè `crates/edp-raw/tests/decode.rs`:**

```rust
//! (c): giải mã 4 tệp thật ở chế độ `Clip`, so băm SHA-256 với bản rawpy (tiêu chí 2, 3 của (c); tiêu chí 2 của (c2): hồi quy),
//! thông tin LibRaw, số đo ghi nhận. Các test truyền chế độ vùng cháy rõ ràng, không dựa vào `DecodeOptions::default()`.
mod common;
use common::*;
use edp_raw::{decode_file, decode_params, DecodeOptions, HighlightMode};
use sha2::{Digest, Sha256};
use std::time::Instant;

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn clip() -> DecodeOptions {
    DecodeOptions::default().with_highlight(HighlightMode::Clip)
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
    let d = decode_file(&dst, &clip()).expect("tên Unicode phải mở được");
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
        let d = decode_file(&path, &clip()).unwrap_or_else(|e| panic!(".{ext}: {e}"));
        let secs = t.elapsed().as_secs_f64();
        let mp = (d.info.width as f64 * d.info.height as f64) / 1e6;
        println!(
            ".{ext}: {} {} | {}x{} | {:.2} MP | {:.3} s ({:.4} s/MP) | bão hòa {:.5} | decoder {} | LibRaw {}",
            d.info.make, d.info.model, d.info.width, d.info.height, mp, secs, secs / mp, d.info.saturated_fraction, d.info.decoder, d.info.libraw_version
        );
        assert!(d.info.make.to_lowercase().contains(&make.to_lowercase()), ".{ext}: hãng {:?}", d.info.make);
        assert!(d.info.model.contains(model), ".{ext}: model {:?}", d.info.model);
        assert_eq!(d.info.decode_params, decode_params(HighlightMode::Clip));
        assert_eq!((d.info.highlight_mode.as_str(), d.info.highlight_gain), ("clip", 1.0));
        assert!(d.image.data.iter().all(|&v| v <= 1.0), ".{ext}: chế độ Clip phải kẹp ở 1,0");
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

- [ ] **Bước 9: Ghi đè `crates/edp-raw/tests/isolated.rs`:**

```rust
//! (c) tiêu chí 4 và 5, (c2) tiêu chí 2: `decode_isolated` giống từng byte với `decode_file` ở cả hai chế độ vùng cháy; timeout và
//! giới hạn bộ nhớ trả RAW_DECODE_LIMIT; lỗi của tiến trình con có cấu trúc; CLI từ chối chế độ vùng cháy sai. Số đo thời gian và bộ nhớ
//! đỉnh ghi nhận.
mod common;
use common::*;
use edp_raw::{decode_file, decode_isolated, DecodeOptions, HighlightMode, Limits, RawError};
use std::path::PathBuf;
use std::time::Duration;

fn cli() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_edp-raw-cli"))
}

fn generous() -> Limits {
    Limits { timeout: Duration::from_secs(120), max_memory: None }
}

fn clip() -> DecodeOptions {
    DecodeOptions::default().with_highlight(HighlightMode::Clip)
}

/// So metadata đi qua JSON với bản trong tiến trình: mọi trường giống hệt, riêng `saturated_fraction` (f64) cho phép lệch tối đa 1e-12
/// vì serde_json mặc định có thể lệch 1 bit khi đọc lại số thực.
fn assert_same_info(a: &edp_raw::RawInfo, b: &edp_raw::RawInfo, what: &str) {
    assert!((a.saturated_fraction - b.saturated_fraction).abs() <= 1e-12, "{what}: saturated_fraction khác: {} so với {}", a.saturated_fraction, b.saturated_fraction);
    let (mut x, mut y) = (a.clone(), b.clone());
    x.saturated_fraction = 0.0;
    y.saturated_fraction = 0.0;
    assert_eq!(x, y, "{what}: metadata khác");
}

#[test]
fn isolated_decode_is_byte_identical_to_in_process_decode() {
    for ext in EXTS {
        let path = sample(ext);
        let direct = decode_file(&path, &clip()).unwrap();
        let out = scratch(&format!("iso_{ext}"));
        let iso = decode_isolated(&cli(), &path, &out, &clip(), &generous()).unwrap_or_else(|e| panic!(".{ext}: {e}"));
        let got = std::fs::read(&iso.f32_path).unwrap();
        assert!(got == bytemuck::cast_slice::<f32, u8>(&direct.image.data), ".{ext}: tệp .f32 khác decode_file");
        assert_same_info(&iso.info, &direct.info, ext);
        println!(
            ".{ext}: tiến trình con {:.3} s, bộ nhớ cam kết đỉnh {:.0} MiB",
            iso.elapsed.as_secs_f64(),
            iso.peak_memory_bytes as f64 / 1048576.0
        );
        assert!(iso.peak_memory_bytes > 0, "Job Object phải báo bộ nhớ đỉnh");
    }
}

#[test]
fn isolated_rebuild_is_byte_identical_to_in_process_rebuild() {
    let rebuild9 = DecodeOptions::default().with_highlight(HighlightMode::rebuild(9).unwrap());
    for (name, path) in [("nef", sample("nef")), ("r6", highlight_sample())] {
        let direct = decode_file(&path, &rebuild9).unwrap();
        let out = scratch(&format!("iso_rebuild_{name}"));
        let iso = decode_isolated(&cli(), &path, &out, &rebuild9, &generous()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(std::fs::read(&iso.f32_path).unwrap() == bytemuck::cast_slice::<f32, u8>(&direct.image.data), "{name}: tệp .f32 khác decode_file");
        assert_same_info(&iso.info, &direct.info, name);
        assert_eq!(iso.info.highlight_mode, "rebuild9");
        println!("{name} rebuild9: tiến trình con {:.3} s, bộ nhớ cam kết đỉnh {:.0} MiB", iso.elapsed.as_secs_f64(), iso.peak_memory_bytes as f64 / 1048576.0);
    }
}

#[test]
fn cli_rejects_an_invalid_highlight_mode() {
    let dir = scratch("cli_bad_mode");
    for mode in ["rebuild2", "unclip", ""] {
        let st = std::process::Command::new(cli())
            .args(["decode", "x.nef", "--out"])
            .arg(&dir)
            .args(["--highlight", mode])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap();
        assert_eq!(st.code(), Some(64), "chế độ {mode:?} phải bị từ chối với mã 64");
    }
}

#[test]
fn tiny_timeout_returns_decode_limit() {
    let out = scratch("iso_timeout");
    let e = decode_isolated(&cli(), &sample("nef"), &out, &clip(), &Limits { timeout: Duration::from_millis(1), max_memory: None }).err().expect("phải lỗi");
    assert_eq!(e.code(), Some("RAW_DECODE_LIMIT"), "{e}");
}

#[test]
fn tiny_memory_limit_returns_decode_limit() {
    let out = scratch("iso_memory");
    let e = decode_isolated(&cli(), &sample("nef"), &out, &clip(), &Limits { timeout: Duration::from_secs(60), max_memory: Some(48 * 1024 * 1024) })
        .err()
        .expect("phải lỗi");
    assert_eq!(e.code(), Some("RAW_DECODE_LIMIT"), "{e}");
}

#[test]
fn isolated_unreadable_file_returns_structured_error() {
    let dir = scratch("iso_bad");
    let bad = dir.join("not_raw.cr2");
    std::fs::write(&bad, "văn bản, không phải RAW\n".repeat(100)).unwrap();
    let e = decode_isolated(&cli(), &bad, &dir.join("out"), &clip(), &generous()).err().expect("phải lỗi");
    assert!(matches!(e, RawError::Unsupported { .. }), "{e}");
    let missing = decode_isolated(&cli(), std::path::Path::new("không_có.nef"), &dir.join("out2"), &clip(), &generous()).err().expect("phải lỗi");
    assert!(matches!(missing, RawError::Io(_)), "{missing}");
}
```

- [ ] **Bước 10: Tạo `crates/edp-raw/tests/highlight.rs`:**

```rust
//! (c2): phục hồi vùng cháy. So băm với rawpy ở chế độ rebuild 3, 5, 7, 9 trên 5 tệp (tiêu chí 3), hệ số chia lại khớp thang đo được của
//! LibRaw (tiêu chí 4), tính chất ảnh ra và metadata. Thiếu mẫu thì test HỎNG.
mod common;
use common::*;
use edp_raw::{decode_file, highlight_gain, DecodeOptions, HighlightMode};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn rebuild(n: u8) -> DecodeOptions {
    DecodeOptions::default().with_highlight(HighlightMode::rebuild(n).unwrap())
}

fn clip() -> DecodeOptions {
    DecodeOptions::default().with_highlight(HighlightMode::Clip)
}

/// (khóa tham chiếu, đường dẫn) của 5 tệp mẫu.
fn five() -> Vec<(&'static str, PathBuf)> {
    vec![("nef", sample("nef")), ("arw", sample("arw")), ("cr2", sample("cr2")), ("cr3", sample("cr3")), ("r6", highlight_sample())]
}

#[test]
fn rebuild_matches_the_rawpy_reference_bit_for_bit() {
    let doc = highlight_reference();
    println!("tham chiếu: rawpy {} (LibRaw {}); edp-raw dùng LibRaw {}", doc.rawpy, doc.libraw, edp_raw::libraw_version());
    let mut mismatches = Vec::new();
    for (key, path) in five() {
        let refile = doc.files.iter().find(|f| f.key == key).unwrap_or_else(|| panic!("không có băm tham chiếu cho {key}"));
        for n in [3u8, 5, 7, 9] {
            let t = std::time::Instant::now();
            let d = decode_file(&path, &rebuild(n)).unwrap_or_else(|e| panic!("{key} rebuild{n}: {e}"));
            let secs = t.elapsed().as_secs_f64();
            let mp = d.image.width as f64 * d.image.height as f64 / 1e6;
            println!("{key} rebuild{n}: {secs:.3} s ({:.4} s/MP), {mp:.2} MP", secs / mp);
            assert_eq!((d.image.width, d.image.height), (refile.width, refile.height), "{key}: kích thước khác rawpy");
            let want = &refile.modes[&n.to_string()];
            assert_eq!(d.info.highlight_gain, want.gain, "{key} rebuild{n}: gain khác rawpy");
            let mut h = Sha256::new();
            h.update(bytemuck::cast_slice::<f32, u8>(&d.image.data));
            let got = hex(&h.finalize());
            println!("{key} rebuild{n}: {}", if got == want.sha256 { "giống từng bit" } else { "KHÁC" });
            if got != want.sha256 {
                mismatches.push(format!("{key} rebuild{n}: băm {got} khác {}", want.sha256));
            }
        }
    }
    assert!(mismatches.is_empty(), "băm khác rawpy (spec GĐ1c2 tiêu chí 3: không nới dung sai, báo chủ dự án):\n{}", mismatches.join("\n"));
}

/// Trung vị của (rebuild9 / clip) trên các pixel ở vùng giữa (kênh lớn nhất của clip trong (0,03; 0,6)), lấy mẫu mỗi 7 pixel.
/// Vì ảnh rebuild đã nhân `gain`, trung vị phải bằng 1 nếu thang của LibRaw đúng bằng 1/gain (spec GĐ1c2 mục 3.2).
fn median_ratio(clip_img: &[f32], reb: &[f32]) -> f64 {
    let mut v: Vec<f64> = Vec::new();
    for i in (0..clip_img.len() / 3).step_by(7) {
        let c = &clip_img[i * 3..i * 3 + 3];
        let m = c[0].max(c[1]).max(c[2]);
        if m > 0.03 && m < 0.6 {
            let r = &reb[i * 3..i * 3 + 3];
            for k in 0..3 {
                if c[k] > 0.0 {
                    v.push(r[k] as f64 / c[k] as f64);
                }
            }
        }
    }
    assert!(v.len() > 1000, "quá ít pixel vùng giữa: {}", v.len());
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

#[test]
fn gain_matches_the_measured_libraw_scale_within_1e_3() {
    for (key, path) in five() {
        let c = decode_file(&path, &clip()).unwrap();
        let r = decode_file(&path, &rebuild(9)).unwrap();
        let med = median_ratio(&c.image.data, &r.image.data);
        println!("{key}: gain {} ; trung vị (rebuild9 đã nhân gain / clip) ở vùng giữa = {med:.5}", r.info.highlight_gain);
        assert!((med - 1.0).abs() < 1e-3, "{key}: thang đo được lệch gain quá 1e-3: {med}");
        assert_eq!(highlight_gain(r.info.wb_camera_mul, HighlightMode::rebuild(9).unwrap()), Some(r.info.highlight_gain));
    }
}

#[test]
fn rebuild_on_the_highlight_sample_keeps_values_above_one_and_records_the_mode() {
    let path = highlight_sample();
    let c = decode_file(&path, &clip()).unwrap();
    let r = decode_file(&path, &rebuild(9)).unwrap();
    let n = (c.image.width as usize) * (c.image.height as usize);
    let at_one = c.image.data.chunks_exact(3).filter(|p| p[0].max(p[1]).max(p[2]) >= 0.9999).count();
    let over_one = r.image.data.chunks_exact(3).filter(|p| p[0].max(p[1]).max(p[2]) > 1.0).count();
    let max = r.image.data.iter().cloned().fold(0.0f32, f32::max);
    println!(
        "R6 {} {}: clip chạm 1,0 ở {:.5} pixel; rebuild9 vượt 1,0 ở {:.5} pixel; giá trị lớn nhất {max:.4}; gain {}",
        r.info.make, r.info.model, at_one as f64 / n as f64, over_one as f64 / n as f64, r.info.highlight_gain
    );
    assert!(c.image.data.iter().all(|&v| v <= 1.0));
    assert!(over_one as f64 >= 0.99 * at_one as f64, "mọi pixel bị kẹp phải còn ≥ 1,0 sau phục hồi: {over_one} so với {at_one}");
    assert!(at_one > 0 && max > 1.0, "mẫu vùng cháy phải có pixel vượt 1,0 sau phục hồi");
    assert!(max <= r.info.highlight_gain * (1.0 + 1e-6), "không được vượt trần gain: {max}");
    assert_eq!(r.info.highlight_mode, "rebuild9");
    assert!(r.info.decode_params.contains("highlight=rebuild9"), "{}", r.info.decode_params);
    assert!(r.info.highlight_gain > 1.0);
    assert_eq!(c.info.highlight_mode, "clip");
    assert_eq!(c.info.highlight_gain, 1.0);
}
```

- [ ] **Bước 11: Build.** Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; cargo build -p edp-raw -j 2`. Kỳ vọng: `Finished`, không `warning`.

- [ ] **Bước 12: Test đơn vị.** Lệnh: `cargo test -p edp-raw --lib -j 2`. Kỳ vọng: 4 test đạt (`rebuild_level_accepts_only_3_to_9`, `highlight_mode_parses_and_prints_round_trip`, `gain_is_one_for_clip_and_max_over_min_for_rebuild`, `decode_params_names_the_mode_and_default_is_clip`).

- [ ] **Bước 13: Toàn bộ test của edp-raw** (khoảng 6 đến 7 phút; dùng timeout 900000 hoặc chạy nền). Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; $env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; cargo test -p edp-raw -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng: lib 4, `decode` 3, `errors` 3, `highlight` 3, `isolated` 6, tổng 19 test đạt, 0 lỗi, không `warning`. Trong đầu ra: 20 dòng `<khóa> rebuild<n>: giống từng bit` (khóa nef, arw, cr2, cr3, r6 với n = 3, 5, 7, 9) và **không** có dòng `KHÁC`; năm dòng `<khóa>: gain ...; trung vị ... = 0.999xx` (mỗi trung vị trong khoảng 0,999 đến 1,001); dòng `R6 Canon EOS R6: clip chạm 1,0 ở ... pixel; rebuild9 vượt 1,0 ở ... pixel`. Nếu có dòng `KHÁC` hoặc test hỏng: **dừng và báo**. Ghi lại: các dòng thời gian `<khóa> rebuild<n>: <giây> s (<s/MP> s/MP), <MP> MP`, các dòng gain và trung vị, dòng R6, các dòng thời gian tiến trình con.

- [ ] **Bước 14: Báo cáo** vào tệp báo cáo: danh sách tệp ghi đè hoặc tạo, các lệnh và kết quả thật (số test từng binary), bảng thời gian rebuild, mọi bất thường.

---

### Task 2: `edp-engine`: hàm chọn cửa sổ, test GPU so CPU trên dữ liệu thật, ví dụ sinh gói ảnh

**Giao diện:** Consumes: `edp_engine::{Renderer, gpu::AdapterSelector, reference, testutil::{diff, within_tolerance}}`. Produces: `edp_engine::testutil::{brightest_window(&ImageBuf, win_w: u32, win_h: u32, step: u32) -> (u32, u32), edge_window(...) -> (u32, u32)}`; test `highlight_parity` (cần biến `EDP_HIGHLIGHT_F32`); ví dụ `review_highlight <thư mục đích> <thư mục có clip.f32 rebuild3.f32 rebuild5.f32 rebuild7.f32 rebuild9.f32>`.

- [ ] **Bước 1: Sửa `crates/edp-engine/src/testutil.rs`** bằng một lần Edit (đọc tệp trước). `old_string` là ba dòng:

```
#[cfg(test)]
mod tests {
    use super::*;
```

  `new_string` gồm đúng ba phần nối liền: (a) khối A bên dưới, một dòng trống, (b) lại ba dòng `old_string` ở trên, một dòng trống, (c) khối B bên dưới, rồi tiếp tục (dòng trống và các test cũ của tệp giữ nguyên). **Khối A** (hai hàm công khai và hàm trợ giúp, đặt ngay trước `#[cfg(test)]`):

```rust
/// Tìm cửa sổ `win_w` × `win_h` (căn theo ô `step` × `step`) có điểm cao nhất, điểm = `score(s, area)` với `s` là số pixel vượt 1,0 (kênh lớn nhất > 1,0)
/// trong cửa sổ và `area` là số pixel của cửa sổ. Xác định: hòa thì lấy cửa sổ đầu tiên theo thứ tự hàng rồi cột; ảnh không lớn hơn cửa sổ thì trả (0, 0).
fn window_by(img: &ImageBuf, win_w: u32, win_h: u32, step: u32, score: impl Fn(u64, u64) -> u64) -> (u32, u32) {
    assert!(step > 0 && win_w >= step && win_h >= step);
    if img.width <= win_w || img.height <= win_h {
        return (0, 0);
    }
    let (cw, ch) = ((img.width / step) as usize, (img.height / step) as usize);
    let mut cells = vec![0u32; cw * ch];
    for y in 0..ch * step as usize {
        for x in 0..cw * step as usize {
            let i = (y * img.width as usize + x) * 3;
            if img.data[i].max(img.data[i + 1]).max(img.data[i + 2]) > 1.0 {
                cells[(y / step as usize) * cw + x / step as usize] += 1;
            }
        }
    }
    let (wc, hc) = ((win_w / step) as usize, (win_h / step) as usize);
    let area = (wc * hc) as u64 * (step as u64) * (step as u64);
    let mut best = (0u64, 0usize, 0usize);
    for cy in 0..=ch.saturating_sub(hc) {
        for cx in 0..=cw.saturating_sub(wc) {
            let mut s = 0u64;
            for yy in cy..cy + hc {
                for xx in cx..cx + wc {
                    s += cells[yy * cw + xx] as u64;
                }
            }
            let sc = score(s, area);
            if sc > best.0 {
                best = (sc, cx, cy);
            }
        }
    }
    (best.1 as u32 * step, best.2 as u32 * step)
}

/// Góc trên trái (x, y) của cửa sổ có nhiều pixel vượt 1,0 nhất (lưới ô `step`). Dùng chọn vùng cắt cho test engine với dữ liệu đã phục hồi
/// vùng cháy (spec GĐ1c2 mục 3.5): đảm bảo cửa sổ chứa dữ liệu vượt 1,0.
pub fn brightest_window(img: &ImageBuf, win_w: u32, win_h: u32, step: u32) -> (u32, u32) {
    window_by(img, win_w, win_h, step, |s, _| s)
}

/// Góc trên trái của cửa sổ có biên giữa vùng vượt 1,0 và vùng không vượt (điểm = min(số pixel vượt, số pixel không vượt)): dùng cho gói ảnh duyệt,
/// nơi cần thấy cả biên vùng cháy lẫn độ chuyển sắc.
pub fn edge_window(img: &ImageBuf, win_w: u32, win_h: u32, step: u32) -> (u32, u32) {
    window_by(img, win_w, win_h, step, |s, area| s.min(area - s))
}
```

  **Khối B** (hai test, đặt ngay sau dòng `use super::*;` trong mô-đun `tests`):

```rust
    #[test]
    fn brightest_window_finds_the_block_with_most_pixels_above_one() {
        let (w, h) = (256u32, 192u32);
        let mut data = vec![0.5f32; (w * h * 3) as usize];
        // một khối 64x64 tại (128, 64) có mọi pixel > 1,0; vài pixel lẻ ở nơi khác
        for y in 64..128u32 {
            for x in 128..192u32 {
                data[((y * w + x) * 3) as usize + 1] = 1.5;
            }
        }
        data[0] = 2.0;
        let img = ImageBuf::new(w, h, data).unwrap();
        assert_eq!(brightest_window(&img, 64, 64, 32), (128, 64));
        let (bx, by) = brightest_window(&img, 128, 128, 32);
        assert!(bx <= 128 && bx + 128 > 128 && by <= 64 && by + 128 > 64, "cửa sổ 128x128 phải phủ khối sáng: ({bx}, {by})");
        // ảnh không có pixel vượt 1,0: trả (0, 0)
        let flat = ImageBuf::new(w, h, vec![0.5; (w * h * 3) as usize]).unwrap();
        assert_eq!(brightest_window(&flat, 64, 64, 32), (0, 0));
        // ảnh nhỏ hơn cửa sổ
        assert_eq!(brightest_window(&img, 512, 512, 64), (0, 0));
    }

    #[test]
    fn edge_window_prefers_a_window_split_between_bright_and_not_bright() {
        let (w, h) = (256u32, 128u32);
        let mut data = vec![0.5f32; (w * h * 3) as usize];
        // nửa phải (x >= 128) toàn pixel vượt 1,0: biên dọc tại x = 128
        for y in 0..h {
            for x in 128..w {
                data[((y * w + x) * 3) as usize] = 1.4;
            }
        }
        let img = ImageBuf::new(w, h, data).unwrap();
        let (x, _y) = edge_window(&img, 64, 64, 32);
        assert_eq!(x, 96, "cửa sổ 64 rộng quanh biên x = 128 phải bắt đầu ở x = 96");
        // brightest_window thì chọn cửa sổ hoàn toàn trong vùng sáng (đầu tiên theo thứ tự quét)
        let (bx, _) = brightest_window(&img, 64, 64, 32);
        assert!(bx >= 128, "{bx}");
    }
```

- [ ] **Bước 2: Tạo `crates/edp-engine/tests/highlight_parity.rs`:**

```rust
//! GĐ1c2: engine với dữ liệu thật vượt 1,0. Đọc ảnh đã phục hồi vùng cháy (`.f32` cùng `.json`) do `edp-raw-cli decode ... --highlight
//! rebuildN` sinh (đường dẫn trong biến môi trường `EDP_HIGHLIGHT_F32`), cắt cửa sổ 512x512 quanh vùng cháy lớn nhất, rồi so GPU với tham
//! chiếu CPU f64 trên 3 backend native. Thiếu biến hoặc thiếu tệp thì test HỎNG (không bỏ qua im lặng). Ảnh thật có thể chứa người: test chỉ đếm
//! và so số, không ghi ảnh ra đâu.
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::{self, RenderOpts};
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::path::PathBuf;

fn read_f32(path: &std::path::Path) -> ImageBuf {
    let meta: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path.with_extension("json")).unwrap_or_else(|e| panic!("thiếu tệp .json cùng tên với {}: {e}", path.display()))).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("không đọc được {}: {e}", path.display()));
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn crop(img: &ImageBuf, x: u32, y: u32, w: u32, h: u32) -> ImageBuf {
    let mut data = Vec::with_capacity((w * h * 3) as usize);
    for yy in y..y + h {
        let s = ((yy * img.width + x) * 3) as usize;
        data.extend_from_slice(&img.data[s..s + (w * 3) as usize]);
    }
    ImageBuf::new(w, h, data).unwrap()
}

#[test]
fn gpu_matches_cpu_reference_on_real_recovered_highlights_on_every_backend() {
    let path = PathBuf::from(std::env::var("EDP_HIGHLIGHT_F32").expect("đặt EDP_HIGHLIGHT_F32 = tệp .f32 do edp-raw-cli decode --highlight rebuildN sinh"));
    let full = read_f32(&path);
    let (x, y) = brightest_window(&full, 512, 512, 64);
    let img = crop(&full, x, y, 512.min(full.width), 512.min(full.height));
    let over = img.data.chunks_exact(3).filter(|p| p[0].max(p[1]).max(p[2]) > 1.0).count();
    let max = img.data.iter().cloned().fold(0.0f32, f32::max);
    println!("ảnh {}x{}; cửa sổ {}x{} tại ({x}, {y}): {over} pixel vượt 1,0 trên {}; giá trị lớn nhất {max:.4}", full.width, full.height, img.width, img.height, img.width * img.height);
    assert!(over > 0 && max > 1.0, "cửa sổ phải chứa dữ liệu vượt 1,0 (ảnh phải ở chế độ rebuild)");
    let recipes = [
        ("exp_-1", r#"{"base":{"exposure":-1}}"#),
        ("exp_-1_highlights_-50", r#"{"base":{"exposure":-1},"tone":{"highlights":-50,"whites":-20}}"#),
        ("exp_-2_highlights_-80", r#"{"base":{"exposure":-2},"tone":{"highlights":-80,"whites":-30,"contrast":15}}"#),
    ];
    let cpu: Vec<ImageBuf> = recipes
        .iter()
        .map(|(_, j)| {
            let r = Recipe::from_json(j).unwrap();
            reference::render_with(&r, None, &img.quantize_f16(), RenderOpts::default()).unwrap()
        })
        .collect();
    for (bname, sel) in [("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12()), ("warp", AdapterSelector::warp())] {
        let mut rd = pollster::block_on(Renderer::new(&sel)).unwrap_or_else(|e| panic!("{bname}: {e}"));
        for (i, (name, j)) in recipes.iter().enumerate() {
            let r = Recipe::from_json(j).unwrap();
            let gpu = pollster::block_on(rd.render_with(&r, None, &img, RenderOpts::default())).unwrap();
            let d = diff(&gpu, &cpu[i]);
            println!("{bname} / {name}: ΔE2000 tối đa {:.6}, lệch 8-bit tối đa {}", d.max_de2000, d.max_level8);
            assert!(within_tolerance(&d), "{bname} / {name}: max_de2000={:.5} max_level8={}", d.max_de2000, d.max_level8);
        }
    }
}
```

- [ ] **Bước 3: Tạo `crates/edp-engine/examples/review_highlight.rs`:**

```rust
//! Gói ảnh duyệt gọn cho phục hồi vùng cháy (spec GĐ1c2 mục 3.5). Mỗi tệp PNG là một hàng 5 ô: Clip, Rebuild 3, 5, 7, 9; mọi ô là cùng một vùng
//! cắt (cửa sổ 400x300) quanh biên của vùng cháy lớn nhất của ảnh, render ở độ phân giải đầy đủ. Ảnh thật có thể chứa người: chỉ chủ dự án xem.
//! Dùng: cargo run --release -p edp-engine --example review_highlight -- <thư mục đích> <thư mục có clip.f32 rebuild3.f32 rebuild5.f32 rebuild7.f32 rebuild9.f32>
//! (mỗi `.f32` có `.json` cùng tên; sinh bằng `edp-raw-cli decode <raw> --out <thư mục> --highlight <chế độ>` rồi đổi tên tệp theo chế độ).
use edp_core::{ImageBuf, Recipe};
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::RenderOpts;
use edp_engine::testutil::edge_window;
use edp_engine::{GpuImage, Renderer};
use std::path::{Path, PathBuf};

const NAMES: [&str; 5] = ["clip", "rebuild3", "rebuild5", "rebuild7", "rebuild9"];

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

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).expect("thiếu tệp .json cùng tên")).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(path).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// Một hàng ô: mỗi ô là nguồn `i` render theo vùng `region` bằng cùng Recipe JSON, phóng `zoom` lần (gần nhất), ghép ngang.
fn row(r: &mut Renderer, srcs: &[GpuImage], json: &str, region: (u32, u32, u32, u32), zoom: u32, path: &Path) {
    let (x, y, cw, ch) = region;
    let gap = 6u32;
    let (tw, th) = (cw * zoom, ch * zoom);
    let n = srcs.len() as u32;
    let (w, h) = (n * tw + (n + 1) * gap, th + 2 * gap);
    let mut canvas = vec![32u8; (w * h * 3) as usize];
    let recipe = Recipe::from_json(json).unwrap();
    for (i, src) in srcs.iter().enumerate() {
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
    let dir = PathBuf::from(args.next().expect("cần thư mục chứa các tệp .f32"));
    std::fs::create_dir_all(&out).unwrap();
    // chọn vùng cắt từ ảnh rebuild9: cửa sổ có biên giữa vùng vượt 1,0 và vùng không vượt (cần thấy cả biên lẫn độ chuyển sắc)
    let last = read_f32(&dir.join("rebuild9.f32"));
    let (cw, ch) = (400.min(last.width), 300.min(last.height));
    let (rx, ry) = edge_window(&last, cw, ch, 50.min(cw).min(ch));
    let (iw, ih) = (last.width, last.height);
    drop(last);
    let mut r = pollster::block_on(Renderer::new(&AdapterSelector::nvidia_vulkan())).expect("cần NVIDIA Vulkan");
    let srcs: Vec<GpuImage> = NAMES
        .iter()
        .map(|n| {
            let img = read_f32(&dir.join(format!("{n}.f32")));
            assert_eq!((img.width, img.height), (iw, ih), "{n}: kích thước khác rebuild9");
            r.upload(&img).unwrap()
        })
        .collect();
    let region = (rx, ry, cw, ch);
    let exp = |ev: f64| format!(r#"{{"base":{{"exposure":{ev}}}}}"#);
    let exp_hi = |ev: f64, hi: i32| format!(r#"{{"base":{{"exposure":{ev}}},"tone":{{"highlights":{hi}}}}}"#);
    row(&mut r, &srcs, &exp(0.0), region, 1, &out.join("1_phoi_sang_0.png"));
    row(&mut r, &srcs, &exp(-1.0), region, 1, &out.join("2_giam_1EV.png"));
    row(&mut r, &srcs, &exp(-2.0), region, 1, &out.join("3_giam_2EV.png"));
    row(&mut r, &srcs, &exp_hi(-1.0, -60), region, 1, &out.join("4_giam_1EV_highlights_am60.png"));
    let zoom_region = (rx + cw / 2 - 80.min(cw / 2), ry + ch / 2 - 60.min(ch / 2), 160.min(cw), 120.min(ch));
    row(&mut r, &srcs, &exp(-1.0), zoom_region, 3, &out.join("5_zoom_x3_giam_1EV.png"));
    let md = format!(
        "# Gói ảnh duyệt phục hồi vùng cháy GĐ1c2\n\nNguồn: ảnh {iw}x{ih}; mỗi tệp là một hàng 5 ô, từ trái sang phải: **Clip** (cột 1, chế độ hiện tại, kẹp ở 1,0), **Rebuild 3, 5, 7, 9** (cột 2 đến 5). \
Mọi ô cắt từ cùng một vùng {cw}x{ch} tại ({rx}, {ry}), chọn tự động là vùng có biên giữa vùng vượt 1,0 (cháy khi kẹp) và vùng không vượt (tệp 5 phóng 3 lần vùng giữa).\n\n\
- `1_phoi_sang_0.png`: không đổi phơi sáng. Năm ô gần như giống nhau (màn hình chỉ hiện tới 1,0).\n\
- `2_giam_1EV.png`: giảm phơi sáng 1 EV. Cột 1 (Clip) vùng cháy thành xám phẳng; cột 2 đến 5 nên hiện lại độ chuyển sắc.\n\
- `3_giam_2EV.png`: giảm 2 EV, kiểm tra mạnh hơn.\n\
- `4_giam_1EV_highlights_am60.png`: giảm 1 EV và kéo thanh highlights xuống 60.\n\
- `5_zoom_x3_giam_1EV.png`: vùng giữa phóng 3 lần ở giảm 1 EV: nhìn viền vùng cháy, ám màu, vệt hay răng cưa.\n\n\
Hướng dẫn chấm: docs/gd1/GD1c2-huong-dan-duyet-vung-chay.md. Lưu ý thời gian giải mã tăng nhanh theo mức (xem docs/gd1/GD1c2-results.md).\n"
    );
    std::fs::write(out.join("README.md"), md).unwrap();
    println!("đã ghi 5 ảnh và README.md vào {}", out.display());
}
```

- [ ] **Bước 4: Build ở profile release** (lần đầu khoảng 3 đến 4 phút; dùng timeout 1800000). Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; cargo build -p edp-engine --tests --examples --release -j 2`. Kỳ vọng: `Finished`, không `warning`.

- [ ] **Bước 5: Test đơn vị của engine.** Lệnh: `cargo test --release -p edp-engine --lib -j 2 -- --test-threads=1`. Kỳ vọng: 108 test đạt (106 có sẵn cộng `brightest_window_finds_the_block_with_most_pixels_above_one` và `edge_window_prefers_a_window_split_between_bright_and_not_bright`).

- [ ] **Bước 6: Báo cáo** vào tệp báo cáo: tệp đã sửa hoặc tạo, lệnh và kết quả thật. Test `highlight_parity` và ví dụ được chạy ở Task 3.

---

### Task 3: Dữ liệu, kiểm chứng, gói ảnh, số đo và kết quả (tiêu chí 7 còn `PENDING_OWNER`)

**Giao diện:** Consumes: Task 1 và 2. Produces: `target/review/c2/{clip,rebuild3,rebuild5,rebuild7,rebuild9}.{f32,json}` và `target/review/c2/pack/*` (cho chủ dự án xem); `docs/gd1/GD1c2-results.md`, `docs/gd1/GD1c2.json`. **Không sửa** `CLAUDE.md`, ma trận hỗ trợ RAW, `color-pipeline.md`, `architecture.md` (Task 4 và controller làm).

- [ ] **Bước 1: Sinh 5 tệp `.f32` của ảnh R6** (một chế độ mỗi lần, đổi tên theo chế độ) và ghi thời gian từng lệnh. Lệnh (PowerShell, từ `E:\Project\EDP`):

```
. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"
cargo build -p edp-raw --bin edp-raw-cli -j 2
$cli = "E:\Project\EDP\target\debug\edp-raw-cli.exe"
$src = (Get-ChildItem -LiteralPath E:\Project\EDP\spikes\samples\highlights -File | Select-Object -First 1).FullName
$d = "E:\Project\EDP\target\review\c2"; New-Item -ItemType Directory -Force $d | Out-Null
foreach ($m in 'clip','rebuild3','rebuild5','rebuild7','rebuild9') {
  $t = "$d\tmp_$m"; New-Item -ItemType Directory -Force $t | Out-Null
  $sw = [Diagnostics.Stopwatch]::StartNew(); & $cli decode $src --out $t --highlight $m; $e = $LASTEXITCODE; $sw.Stop()
  Get-ChildItem $t -File | ForEach-Object { Move-Item -LiteralPath $_.FullName -Destination "$d\$m$($_.Extension)" -Force }
  Remove-Item $t
  "$m exit=$e $([math]::Round($sw.Elapsed.TotalSeconds,1)) s"
}
Get-ChildItem $d -File | Select-Object Name,Length
```

  Kỳ vọng: 5 dòng `exit=0`, 10 tệp (`*.f32` mỗi tệp 242043840 byte, `*.json`).

- [ ] **Bước 2: Test GPU so CPU trên dữ liệu thật.** Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; cargo test --release -p edp-engine --test highlight_parity -j 2 -- --test-threads=1 --nocapture`. Kỳ vọng: 1 test đạt; dòng `cửa sổ 512x512 tại (...)`; 9 dòng `<backend> / <recipe>: ΔE2000 tối đa ..., lệch 8-bit tối đa ...` (3 backend × 3 recipe) với ΔE2000 dưới 1 và lệch tối đa 1. Ghi cả 9 dòng.

- [ ] **Bước 3: Sinh gói ảnh duyệt.** Lệnh: `cargo run --release -p edp-engine --example review_highlight -j 2 -- target\review\c2\pack target\review\c2` (cùng môi trường như trên). Kỳ vọng: dòng `đã ghi 5 ảnh và README.md vào ...target\review\c2\pack`; thư mục có 5 tệp PNG và `README.md`. **Không mở các tệp PNG.**

- [ ] **Bước 4: Thống kê số trên gói ảnh (không xem ảnh).** Lệnh: `spikes\.venv\Scripts\python.exe -X utf8 E:\tools\tmp\pack_stats.py target\review\c2\pack`. Ghi toàn bộ đầu ra (luma trung bình, lệch chuẩn, số màu khác nhau, tỷ lệ pixel sáng của từng ô). Đây là kiểm tra hợp lý, không phải tiêu chí.

- [ ] **Bước 5: Chạy lại ba script đo** (mỗi lệnh khoảng 1 đến 3 phút; môi trường Python: `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"`). Ghi toàn bộ đầu ra:
  1. `spikes\.venv\Scripts\python.exe -X utf8 tools\raw-bridge\highlight_clip_stats.py spikes\samples\highlights`
  2. `spikes\.venv\Scripts\python.exe -X utf8 tools\raw-bridge\highlight_scale_check.py E:\tools\tmp\arw_only spikes\samples\highlights`
  3. `spikes\.venv\Scripts\python.exe -X utf8 tools\raw-bridge\highlight_synth.py E:\tools\tmp\arw_only`
  Kỳ vọng: các số trùng các số trong spec mục 2 (ví dụ R6: hệ số WB chuẩn hóa `[1.763, 1.0, 1.649]`, 34,8% pixel chạm 1,0 ở chế độ kẹp; thang đo được 0,5673 và 0,4262; bảng giả lập: ở phơi dư 2 EV sai số tương đối trung vị kẹp 0,504 và rebuild 3, 5, 7, 9: 0,089, 0,086, 0,082, 0,081). Nếu khác ở chữ số thứ ba trở đi, **dừng và báo**.

- [ ] **Bước 6: Toàn workspace** (có thể mất 15 phút; timeout 900000 hoặc chạy nền). Lệnh: `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; $env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"; $env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"; cargo test --workspace -j 2 -- --test-threads=1`. Kỳ vọng: mọi binary `test result: ok`, 0 lỗi. Ghi số test từng binary (edp_core, edp_engine lib 108, b1_parity, b2_parity, b3_parity, b3b_parity, gamut_parity, golden, gpu_parity, highlight_parity, edp_raw lib/decode/errors/highlight/isolated, edp_wasm). Sau đó: `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` (kỳ vọng `Finished`); `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String edp-raw` (kỳ vọng không có dòng); `(Get-Item target\wasm32-unknown-unknown\release\edp_wasm.wasm).Length` (ghi số byte).

- [ ] **Bước 7: Viết `docs/gd1/GD1c2-results.md`** (tiếng Việt, UTF-8 không BOM, công cụ Write), cùng khung với `docs/gd1/GD1c-results.md` (đọc tệp đó để theo cấu trúc). Nội dung:
  - Đầu: ngày 2026-11-12; spec; plan; máy; LibRaw 0.22.3, rawpy 0.28.0 (LibRaw 0.22.2).
  - **Bảng tiêu chí ra** (spec mục 6), cột `# | Tiêu chí | Kết quả | Bằng chứng`:
    1. test workspace và wasm32 — PASS nếu Bước 6 như kỳ vọng.
    2. Hồi quy chế độ `Clip` giống (c) (4 băm `decode.rs` đạt) và `decode_isolated` giống từng byte ở cả hai chế độ (`isolated` 6 test đạt) — PASS nếu Task 1 Bước 13 như kỳ vọng.
    3. So với rawpy: 20 băm rebuild giống từng bit (5 tệp × 4 mức) — PASS nếu Bước 13 của Task 1 đúng 20 dòng "giống từng bit"; nêu rõ CR3 của EOS RP giống từng bit ở chế độ rebuild (khác với chế độ `Clip` ở (c)).
    4. Hệ số: thang đo được so với `gain` khớp dưới 1e-3 trên 5 tệp — PASS nếu năm trung vị trong khoảng 0,999 đến 1,001 (ghi 5 số).
    5. Bảng giả lập ghi trong kết quả (Bước 5.3) — ghi nhận; nêu rằng rebuild có sai số trung vị thấp hơn kẹp ở cả 1 EV và 2 EV theo bảng.
    6. Engine: GPU so CPU trên cửa sổ thật vượt 1,0 — PASS nếu Bước 2 đạt (ghi ΔE2000 tối đa và lệch 8-bit tối đa).
    7. Chủ dự án duyệt bằng mắt, chọn n, xác nhận mặc định — **PENDING_OWNER** (gói ở `target/review/c2/pack`, hướng dẫn `docs/gd1/GD1c2-huong-dan-duyet-vung-chay.md` do controller viết).
    8. Tài liệu — để trống đến Task 4 ("chờ Task 4").
    Dòng tổng: "6/8 PASS; tiêu chí 7 PENDING_OWNER; tiêu chí 8 chờ Task 4; (c2) chưa đóng."
  - Mục **Kết quả đo**: bảng thời gian giải mã từng chế độ trên 5 tệp (Task 1 Bước 13), thời gian CLI 5 chế độ trên R6 (Bước 1), bộ nhớ đỉnh tiến trình con của NEF và R6 ở rebuild9 (Task 1 Bước 13), thống kê gói ảnh (Bước 4), kết quả ba script đo (Bước 5), số test (Bước 6), kích thước wasm.
  - Mục **Khai báo giới hạn và điểm lệch**: chép nguyên bảng 10 điểm của plan.
  - Mục **Phát hiện**: (1) thời gian rebuild tăng nhanh theo n (số đo); (2) rebuild 3 so với 9: số màu khác nhau và độ lệch chuẩn ở ô giảm 1 EV (từ Bước 4); (3) serde_json lệch 1 bit f64; (4) cờ lệch của CR3 EOS RP ở (c) không còn ở rebuild.
  - Mục **Việc chờ chủ dự án**: duyệt gói ảnh, chọn n, xác nhận bật mặc định.

- [ ] **Bước 8: Viết `docs/gd1/GD1c2.json`** (UTF-8 không BOM, Write; kiểm hợp lệ bằng `py -3 -c "import json;json.load(open('docs/gd1/GD1c2.json',encoding='utf-8'))"`): khóa `phase` ("GD1c2"), `date`, `criteria` (c1 đến c8; c7 là `"PENDING_OWNER"`, c8 là `"PENDING"` ghi chú chờ Task 4), `numbers` (tests theo binary; thời gian rebuild theo tệp và mức; parity engine; thang đo được; wasm byte), `findings`, `pending_owner` (mảng: duyệt gói ảnh và chọn n).

- [ ] **Bước 9: Kiểm baseline không đổi.** Lệnh: `py -3 -c "import hashlib,glob;print([ (f, hashlib.sha256(open(f,'rb').read()).hexdigest()[:12]) for f in sorted(glob.glob('docs/brd/*.md')+glob.glob('docs/srs/*.md')+glob.glob('docs/diagrams/*.md'))])"` và báo.

- [ ] **Bước 10: Báo cáo** vào tệp báo cáo: danh sách tệp tạo hoặc sửa, mọi lệnh và kết quả, mọi bất thường.

---

## Cổng duyệt của chủ dự án (controller làm, không giao cho subagent)

Sau Task 3, controller kiểm lại độc lập, viết `docs/gd1/GD1c2-huong-dan-duyet-vung-chay.md`, mời chủ dự án xem `target/review/c2/pack` (5 tệp PNG, cột 1 = Clip, cột 2 đến 5 = Rebuild 3, 5, 7, 9) và **chọn n**. Task 4 chỉ chạy sau khi chủ dự án chọn n; controller điền giá trị đã chọn vào **{N}** ở Task 4 trước khi giao (đây là biến quyết định, không phải chỗ trống chưa nghĩ tới).

---

### Task 4 (chạy sau khi chủ dự án chọn n = {N}): đổi mặc định và đóng tài liệu

**Giao diện:** Consumes: Task 1 đến 3. Produces: `DecodeOptions::default()` = `Rebuild({N})`; tài liệu cập nhật. Không đổi API khác. Mỗi lần Edit dưới đây: `old_string` là đúng khối "Thay" và `new_string` là đúng khối "Bằng" (không kèm dòng rào ```).

- [ ] **Bước 1: Sửa `crates/edp-raw/src/lib.rs`** (đọc tệp trước) bằng bốn lần Edit.

  Edit 1. Thay:

```
/// Tùy chọn giải mã. Mặc định hiện là `Clip` (như (c)); (c2) đổi mặc định sau khi chủ dự án chọn mức rebuild.
```

  Bằng:

```
/// Tùy chọn giải mã. Mặc định là `Rebuild({N})` (chủ dự án chọn bằng mắt ở gói ảnh GĐ1c2, bật cho mọi ảnh vào); truyền `Clip` rõ ràng để giữ kết quả như (c).
```

  Edit 2. Thay:

```
        DecodeOptions { highlight: HighlightMode::Clip }
```

  Bằng:

```
        DecodeOptions { highlight: HighlightMode::rebuild({N}).expect("mức rebuild hợp lệ") }
```

  Edit 3. Thay:

```
    fn decode_params_names_the_mode_and_default_is_clip() {
```

  Bằng:

```
    fn decode_params_names_the_mode_and_default_is_the_chosen_rebuild() {
```

  Edit 4. Thay:

```
        assert_eq!(DecodeOptions::default().highlight, HighlightMode::Clip);
```

  Bằng:

```
        assert_eq!(DecodeOptions::default().highlight, HighlightMode::rebuild({N}).unwrap());
```

- [ ] **Bước 2: Build và test.** `. E:\tools\edp-env.ps1; $env:CARGO_INCREMENTAL="0"; $env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"`; `cargo build -p edp-raw -j 2` (không `warning`); `cargo test -p edp-raw --lib -j 2` (4 test đạt); rồi toàn bộ test edp-raw như Task 1 Bước 13 (19 test đạt, 20 dòng "giống từng bit", không dòng `KHÁC`; các test `decode`, `isolated` truyền chế độ rõ ràng nên giữ kết quả). Kiểm CLI không có `--highlight` dùng mặc định mới: giải mã tệp mẫu `.nef` bằng `target\debug\edp-raw-cli.exe decode <tệp .nef> --out E:\tools\tmp\c2_default_check` rồi chạy `py -3 -c "import json,glob;print(json.load(open(glob.glob(r'E:\tools\tmp\c2_default_check\*.json')[0],encoding='utf-8'))['highlight_mode'])"` (chỉ in `highlight_mode`; kỳ vọng `rebuild{N}`), rồi xóa thư mục `E:\tools\tmp\c2_default_check`.

- [ ] **Bước 3: Cập nhật `docs/gd1/GD1c2-results.md` và `GD1c2.json`:** tiêu chí 7 thành `PASS` (chủ dự án chọn n = {N} ngày <ngày chốt, controller cho trong brief> và xác nhận bật mặc định; điều kiện khai báo nếu có do controller ghi trong brief); tiêu chí 8 `PASS`; dòng tổng 8/8; thay mục "Việc chờ chủ dự án" bằng mục "Việc còn mở" (hướng B và C chỉ khi cần; chống cháy sáng theo chủ đề ở GĐ2; thêm ảnh cháy và model; thời gian rebuild cao, xem khai báo điểm 5); `pending_owner` trong JSON thành mảng rỗng, `c7` và `c8` thành `"PASS"`.

- [ ] **Bước 4: Cập nhật `docs/specs/color-pipeline.md` mục 3.** Dùng Edit. Thay dòng bảng:

```
| Highlight | Không clip khi decode; giữ giá trị > 1.0 trong f16 để phục hồi ở giai đoạn tone |
```

  Bằng:

```
| Highlight | Đã cài ở GĐ1c2 (spec `docs/superpowers/specs/2026-11-12-edp-gd1c2-highlight-recovery-design.md`): chế độ rebuild n của LibRaw (mặc định n = {N}, chủ dự án chọn) rồi chia lại hệ số `max ÷ min` của hệ số cân bằng trắng; giá trị ra có thể vượt 1,0 (trần = hệ số đó, ví dụ 1,763 ở EOS R6); chế độ `Clip` (kẹp ở 1,0) vẫn có |
```

- [ ] **Bước 5: Cập nhật `docs/specs/raw-support-matrix.md`.** Dùng Edit: tìm đoạn bắt đầu bằng `Cập nhật 2026-11-12 theo GĐ1c (` (đoạn cuối của phần "2. Mức hỗ trợ"; đọc tệp để lấy nguyên văn cả đoạn làm `old_string`), và thêm sau đoạn đó một dòng trống cùng đoạn mới (`new_string` = đoạn cũ, dòng trống, đoạn mới):

```
Cập nhật 2026-11-12 theo GĐ1c2 (`docs/gd1/GD1c2-results.md`): thêm mẫu vùng cháy Canon EOS R6 (`spikes/samples/highlights/`, 1 tệp, bộ giải mã `crxLoadRaw()`) giải mã được bằng edp-raw ở mức B; chế độ vùng cháy rebuild (mặc định n = {N}) giống rawpy từng bit trên 5 tệp (4 model đã có cộng EOS R6) ở mọi mức 3, 5, 7, 9. Mức vẫn chỉ đúng cho đúng các tệp đã thử.
```

  Không đổi các hàng bảng.

- [ ] **Bước 6: Cập nhật `docs/architecture/architecture.md`.** Dùng Edit: ngay sau dòng bắt đầu `- **Kiểm chứng GĐ1c (2026-11-12):**` của ADR-004 (đọc tệp để lấy nguyên văn dòng làm `old_string`), thêm một dòng (`new_string` = dòng cũ, xuống dòng, dòng mới):

```
- **Kiểm chứng GĐ1c2 (2026-11-12):** chế độ vùng cháy rebuild (LibRaw) cộng chia lại hệ số cho ảnh f32 vượt 1,0 (trần = hệ số cân bằng trắng lớn nhất ÷ nhỏ nhất); 20 băm (5 tệp × rebuild 3, 5, 7, 9) giống rawpy từng bit; engine so GPU với CPU trên dữ liệu thật vượt 1,0 trên 3 backend native (số đo ở kết quả); chủ dự án chọn n = {N}. Xem `docs/gd1/GD1c2-results.md`.
```

  (Điền số đo ΔE2000 và lệch 8-bit từ kết quả Task 3 Bước 2 vào chỗ "số đo ở kết quả".)

- [ ] **Bước 7: Kiểm baseline không đổi** (lệnh như Task 3 Bước 9) và **báo cáo** vào tệp báo cáo.
