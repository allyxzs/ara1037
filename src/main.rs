use ara1037::*;
use std::io::{Read, Write};
use std::net::TcpListener;
mod pagina;
fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = if code == 200 { "OK" } else if code == 400 { "Bad Request" } else { "Not Found" };
    let _ = write!(stream, "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, status, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:10370");
    println!("ARA 1037 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 16384]; let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or(""); let path = parts.next().unwrap_or("");
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match (method, path) {
                ("GET", "/") => respond(&mut s, 200, "text/html; charset=utf-8", pagina::PAGE),
                ("GET", "/api/health") => respond(&mut s, 200, "application/json", &health_json()),
                ("GET", "/api/demo") => respond(&mut s, 200, "application/json", &demo_json()),
                ("POST", "/api/lookup") | ("POST", "/api/consultar") => {
                    let region = json_str(body, "region").unwrap_or_default();
                    let kwp = json_num(body, "kwp").unwrap_or(0.0);
                    match lookup(&region, kwp) {
                        Ok(l) => respond(&mut s, 200, "application/json", &lookup_json(&l)),
                        Err(e) => respond(&mut s, 400, "application/json", &format!("{{\"error\":\"{}\"}}", e)),
                    }
                }
                _ => respond(&mut s, 404, "application/json", "{\"error\":\"not found\"}"),
            }
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "--version" | "-V" => println!("ara1037 1.0.0"),
        "demo" => println!("{}", demo_json()),
        "serve" => serve(),
        "grafico" => {
            let svg = grafico_svg();
            if let Some(p) = args.get(1) { std::fs::write(p, svg).expect("write grafico"); }
            else { print!("{}", svg); }
        }
        "lookup" | "consultar" => {
            let path = args.get(1).expect("usage: ara1037 lookup <file.json>");
            let body = std::fs::read_to_string(path).expect("read input file");
            let region = json_str(&body, "region").unwrap_or_default();
            let kwp = json_num(&body, "kwp").unwrap_or(0.0);
            match lookup(&region, kwp) {
                Ok(l) => println!("{}", lookup_json(&l)),
                Err(e) => { eprintln!("error: {}", e); std::process::exit(2); }
            }
        }
        _ => { eprintln!("usage: ara1037 [--version] demo|lookup <file>|grafico [path]|serve"); std::process::exit(2); }
    }
}
