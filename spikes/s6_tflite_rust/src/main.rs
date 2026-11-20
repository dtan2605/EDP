// S-6: chạy model .tflite bằng tract-tflite (Rust thuần, CPU).
// Mã spike ném đi. Dùng: s6_run <model> <thư mục vào .f32> <thư mục ra .f32>
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use tract_tflite::prelude::*;
use tract_tflite::tflite;

fn read_f32(path: &Path) -> Vec<f32> {
    let bytes = fs::read(path).unwrap_or_else(|e| panic!("đọc {}: {e}", path.display()));
    bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

fn write_f32(path: &Path, data: &[f32]) {
    let mut out = Vec::with_capacity(data.len() * 4);
    for v in data {
        out.extend_from_slice(&v.to_le_bytes());
    }
    fs::write(path, out).unwrap_or_else(|e| panic!("ghi {}: {e}", path.display()));
}

fn main() -> TractResult<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("cách dùng: s6_run <model> <thư mục vào> <thư mục ra>");
        std::process::exit(2);
    }
    let model_path = Path::new(&args[1]);
    let in_dir = Path::new(&args[2]);
    let out_dir = Path::new(&args[3]);
    fs::create_dir_all(out_dir)?;

    let t0 = Instant::now();
    let model = tflite().model_for_path(model_path)?;
    let input_shape: Vec<usize> = model.input_fact(0)?.shape.as_concrete().unwrap().to_vec();
    println!("nạp model: {:?} (shape đầu vào {:?})", t0.elapsed(), input_shape);

    let t1 = Instant::now();
    let runnable = model.into_optimized()?.into_runnable()?;
    println!("tối ưu hóa + runnable: {:?}", t1.elapsed());

    let n_in: usize = input_shape.iter().product();

    let mut names: Vec<PathBuf> = fs::read_dir(in_dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|x| x == "f32").unwrap_or(false))
        .collect();
    names.sort();

    let mut times_ms: Vec<f64> = Vec::with_capacity(names.len());
    let mut out_shape_printed = false;
    for p in &names {
        let data = read_f32(p);
        if data.len() != n_in {
            panic!("{}: {} phần tử, kỳ vọng {}", p.display(), data.len(), n_in);
        }
        let input = Tensor::from_shape(&input_shape, &data)?;
        let t = Instant::now();
        let outputs = runnable.run(tvec!(input.into()))?;
        times_ms.push(t.elapsed().as_secs_f64() * 1000.0);

        let out = outputs[0].to_plain_array_view::<f32>()?;
        if !out_shape_printed {
            println!("shape đầu ra: {:?} (dtype f32)", out.shape());
            out_shape_printed = true;
        }
        let flat: Vec<f32> = out.iter().copied().collect();
        let name = p.file_name().unwrap();
        write_f32(&out_dir.join(name), &flat);
    }

    if times_ms.is_empty() {
        println!("không có tệp .f32 trong {}", in_dir.display());
        return Ok(());
    }
    let mut sorted = times_ms.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = sorted[sorted.len() / 2];
    println!("số lần chạy: {}", times_ms.len());
    println!("độ trễ median (ms, CPU): {:.3}", median);
    Ok(())
}
