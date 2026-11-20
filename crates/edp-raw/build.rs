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
