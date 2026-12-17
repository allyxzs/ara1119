//! Local HTTP server, 127.0.0.1 only, standard library only.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::nucleo::{build_plan, demo_plan, parse_plan_json, plan_json};
use crate::web::PAGE;
use crate::PORTA;

fn respond(stream: &mut TcpStream, status: u16, ctype: &str, body: &str) {
    let reason = match status { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let _ = write!(
        stream,
        "HTTP/1.1 {} {}\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
        status, reason, ctype, body.len(), body
    );
}

fn json_error(stream: &mut TcpStream, status: u16, msg: &str) {
    let safe = msg.replace('\\', " ").replace('"', "'");
    respond(stream, status, "application/json; charset=utf-8",
            &format!("{{\"ok\":false,\"error\":\"{}\"}}", safe));
}

pub fn handle(mut stream: TcpStream) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut header_end = None;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if header_end.is_none() {
                    header_end = buf.windows(4).position(|w| w == b"\r\n\r\n").map(|i| i + 4);
                }
                if let Some(he) = header_end {
                    let head = String::from_utf8_lossy(&buf[..he]).to_lowercase();
                    let len: usize = head.lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                    if buf.len() >= he + len { break; }
                }
                if buf.len() > 1_100_000 { break; }
            }
            Err(_) => return,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.lines().next().unwrap_or("").split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("/").split('?').next().unwrap_or("/");
    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") =>
            respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(&mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara1119\",\"porta\":{}}}", PORTA)),
        ("GET", "/api/demo") => respond(&mut stream, 200, "application/json; charset=utf-8",
            &plan_json(&demo_plan())),
        ("POST", "/api/plan") => {
            if body.len() > 1_000_000 {
                json_error(&mut stream, 400, "request body too large (max 1 MB)");
                return;
            }
            match parse_plan_json(body).and_then(build_plan) {
                Ok(plan) => respond(&mut stream, 200, "application/json; charset=utf-8", &plan_json(&plan)),
                Err(e) => json_error(&mut stream, 400, &e),
            }
        }
        _ => json_error(&mut stream, 404, "not found"),
    }
}

pub fn serve_on(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s));
        }
    }
}

pub fn serve(port: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("ARA 1119 Mental Health Plan at http://127.0.0.1:{}/ (local only)", port);
    serve_on(listener);
    Ok(())
}
