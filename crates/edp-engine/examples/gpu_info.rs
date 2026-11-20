//! In danh sách adapter và các giới hạn liên quan. Dùng làm bằng chứng cho Task 2.
use edp_engine::gpu::list_adapters;

fn main() {
    let adapters = pollster::block_on(list_adapters());
    println!("tìm thấy {} adapter", adapters.len());
    for a in &adapters {
        println!(
            "- {} | {} | {} | tex2d_max={} | buffer_max={} | storage_binding_max={} | rgba16float_storage_write={} | rgba32float_storage_write={}",
            a.name, a.backend, a.device_type, a.max_texture_dimension_2d, a.max_buffer_size,
            a.max_storage_buffer_binding_size, a.rgba16float_storage_write, a.rgba32float_storage_write
        );
    }
}
