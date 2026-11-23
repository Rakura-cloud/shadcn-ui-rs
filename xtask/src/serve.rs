//! Two small HTTP servers for scripts/compare.sh, on 127.0.0.1 only: `serve DIR PORT` (the preview folder, which
//! the comparison loads in Firefox) and `slow-server` (/slow.png after 1 s on port 8002, so a reference page can
//! hold its load event, and so the headless screenshot, until components that mount after a measuring pass have
//! rendered).

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use crate::Result;

/// A 1x1 grey PNG.
const PNG: [u8; 68] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4, 0, 0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73,
    68, 65, 84, 120, 218, 99, 100, 96, 0, 0, 0, 6, 0, 2, 48, 129, 208, 47, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

pub fn slow_server() -> Result {
    listen(8002, |_path| {
        std::thread::sleep(Duration::from_secs(1));
        Reply::Ok("image/png", PNG.to_vec())
    })
}

pub fn serve(args: &[String]) -> Result {
    let [dir, port] = args else { return Err("usage: cargo xtask serve DIR PORT".into()) };
    let root = PathBuf::from(dir).canonicalize()?;
    let port = port.parse()?;
    println!("serving {} on http://127.0.0.1:{port}/", root.display());
    listen(port, move |path| file(&root, path))
}

enum Reply {
    Ok(&'static str, Vec<u8>),
    Redirect(String),
    NotFound,
}

/// The file a request path names under `root`: a folder's index.html, and a redirect that adds a folder's
/// missing `/` (so its page's relative links resolve), as `python -m http.server` does.
fn file(root: &Path, path: &str) -> Reply {
    let rel = Path::new(path.trim_start_matches('/'));
    // shortcut: no %XX decoding; the preview's file names are plain ASCII
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Reply::NotFound;
    }
    let mut full = root.join(rel);
    if full.is_dir() {
        if !path.ends_with('/') {
            return Reply::Redirect(format!("{path}/"));
        }
        full.push("index.html");
    }
    let kind = match full.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript",
        "css" => "text/css",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" => "image/svg+xml",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        _ => "application/octet-stream",
    };
    std::fs::read(&full).map_or(Reply::NotFound, |body| Reply::Ok(kind, body))
}

/// Answers each GET on 127.0.0.1:`port` with `reply(path)`, a thread per connection.
fn listen(port: u16, reply: impl Fn(&str) -> Reply + Send + Sync + 'static) -> Result {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let reply = std::sync::Arc::new(reply);
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let reply = reply.clone();
        std::thread::spawn(move || {
            if let Err(e) = answer(stream, reply.as_ref()) {
                eprintln!("xtask: {e}");
            }
        });
    }
    Ok(())
}

fn answer(mut stream: TcpStream, reply: &dyn Fn(&str) -> Reply) -> Result {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    // the headers are not needed: read past them
    let mut line = String::new();
    while reader.read_line(&mut line)? > 2 {
        line.clear();
    }
    let path = request.split_whitespace().nth(1).unwrap_or("/");
    let path = path.split(['?', '#']).next().unwrap_or("/");
    let (status, headers, body) = match reply(path) {
        Reply::Ok(kind, body) => ("200 OK", format!("Content-Type: {kind}\r\n"), body),
        Reply::Redirect(to) => ("301 Moved Permanently", format!("Location: {to}\r\n"), vec![]),
        Reply::NotFound => ("404 Not Found", String::new(), b"not found".to_vec()),
    };
    write!(stream, "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n", body.len())?;
    stream.write_all(&body)?;
    Ok(())
}
