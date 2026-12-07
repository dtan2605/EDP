//! Máy chủ giả đóng vai `llama-server` cho test (GĐ1d10d). CHỈ ĐỂ TEST, không dùng khi vận hành.
//! Nhận `--port N` (các tham số khác như `-m`, `-c`, `-ngl`, `--host` được bỏ qua trừ `-m`). Mỗi lần khởi động ghi thêm một dòng vào `<đường dẫn -m>.starts`
//! để test đếm số lần khởi động. `GET /health` trả 200; `POST /v1/chat/completions` trả 500 nếu thân yêu cầu có `FAKE_500`, không thì trả nội dung cố định.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

const REPLY: &str = r#"{"choices":[{"message":{"content":"{\"analysis\":\"fake\",\"edits\":[],\"unsupported\":[],\"neutral\":true}"}}]}"#;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let port: u16 = arg("--port").and_then(|p| p.parse().ok()).expect("thiếu --port");
    if let Some(model) = arg("-m") {
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(format!("{model}.starts")).expect("mở tệp đếm");
        writeln!(f, "start").expect("ghi tệp đếm");
    }
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("bind 127.0.0.1");
    for stream in listener.incoming().flatten() {
        std::thread::spawn(move || handle(stream));
    }
}

fn handle(mut s: TcpStream) {
    let Ok(clone) = s.try_clone() else { return };
    let mut reader = BufReader::new(clone);
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
    let mut len = 0usize;
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).unwrap_or(0) == 0 {
            break;
        }
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                len = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0u8; len];
    let _ = reader.read_exact(&mut body);
    let body = String::from_utf8_lossy(&body).into_owned();
    let (status, text) = match (method.as_str(), path.as_str()) {
        ("GET", "/health") => (200, r#"{"status":"ok"}"#.to_string()),
        ("POST", "/v1/chat/completions") if body.contains("FAKE_500") => (500, r#"{"error":"fake"}"#.to_string()),
        ("POST", "/v1/chat/completions") => (200, REPLY.to_string()),
        _ => (404, "{}".to_string()),
    };
    let resp = format!("HTTP/1.1 {status} fake\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len());
    let _ = s.write_all(resp.as_bytes());
}
