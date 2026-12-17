
//! server.rs — local HTTP server, 127.0.0.1 only, std-only.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use crate::{demo, explore, json};
use crate::web::PAGINA_HTML;
pub const PORTA_PADRAO: u16 = 13230;
pub const VERSAO: &str = "1.0.0";

fn respond(stream: &mut TcpStream, code: u16, ctype: &str, body: &str) {
    let reason = match code { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let _ = write!(stream, "HTTP/1.1 {code} {reason}\r\nContent-Type: {ctype}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}
fn handle(mut stream: TcpStream) {
    let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
    let mut header_end = None; let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => { buf.extend_from_slice(&chunk[..n]);
                if header_end.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        header_end = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0).min(1_000_000);
                            }
                        }
                    }
                }
                if let Some(he) = header_end { if buf.len() >= he + content_length { break; } }
                if buf.len() > 1_100_000 { break; }
            }
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut it = head.split_whitespace();
    let (method, path) = (it.next().unwrap_or(""), it.next().unwrap_or("/"));
    match (method, path) {
        ("GET", "/") => respond(&mut stream, 200, "text/html", PAGINA_HTML),
        ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
            &json::obj(vec![("ok", json::Value::Bool(true)), ("agente", json::s("ara1323")), ("porta", json::n(PORTA_PADRAO as f64))]).stringify()),
        ("GET", "/api/demo") => respond(&mut stream, 200, "application/json", &demo().stringify()),
        ("POST", "/api/explore") => match json::parse(body).and_then(|v| explore(&v)) {
            Ok(v) => respond(&mut stream, 200, "application/json", &v.stringify()),
            Err(e) => respond(&mut stream, 400, "application/json",
                &json::obj(vec![("error", json::s(&e))]).stringify()),
        },
        _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
    }
}
pub fn serve_on(listener: TcpListener) {
    for stream in listener.incoming() { if let Ok(s) = stream { handle(s); } }
}
pub fn serve(port: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("ARA 1323 at http://127.0.0.1:{port}/ (local only)");
    serve_on(listener);
    Ok(())
}
