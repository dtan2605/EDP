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
