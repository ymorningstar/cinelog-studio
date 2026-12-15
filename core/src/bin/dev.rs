//! Real Rust core exposed over HTTP for the browser UI and Playwright demo.
use cinelog_core::{Store, generate, import_zip, letterboxd_url};
use serde_json::json;
use std::{fs, io::{Read, Write}, net::TcpListener, path::Path, sync::Arc, thread};
use std::sync::Mutex;

fn response(mut stream: std::net::TcpStream, status: &str, content_type: &str, body: Vec<u8>) {
    let head = format!("HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n", body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&body);
}
fn query(path: &str, key: &str) -> Option<String> {
    let q = path.split('?').nth(1)?;
    for pair in q.split('&') { let mut it=pair.splitn(2,'='); if it.next()==Some(key) { return it.next().map(|v| v.replace("%20"," ").replace('+'," ")); } }
    None
}
fn main() {
    let db_path = std::env::var("CINELOG_DB").unwrap_or("cinelog-dev.db".into());
    let _ = fs::remove_file(&db_path);
    let store = Arc::new(Mutex::new(Store::open(&db_path).expect("db")));
    let zip = std::env::var("CINELOG_ZIP").unwrap_or("tests-fixtures/letterboxd.zip".into());
    if Path::new(&zip).exists() { let s=store.lock().unwrap(); let _=import_zip(&*s,&zip); }
    let port = std::env::var("CINELOG_PORT").unwrap_or("4180".into());
    let listener = TcpListener::bind(format!("127.0.0.1:{port}")).expect("bind");
    println!("cinelog dev server on http://127.0.0.1:{port}");
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let store = store.clone();
        thread::spawn(move || {
            let mut buf = [0u8; 16384]; let n = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = request.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");
            if path.starts_with("/api/films") {
                let s=store.lock().unwrap(); let search=query(path,"search");
                let films=s.films(search.as_deref(),false,4000).unwrap_or_default();
                let body=json!({"films":films,"count":films.len()}); return response(stream,"200 OK","application/json",serde_json::to_vec(&body).unwrap());
            }
            if path.starts_with("/api/stats") {
                let s=store.lock().unwrap(); let stats=s.stats().unwrap_or_default();
                return response(stream,"200 OK","application/json",serde_json::to_vec(&stats).unwrap());
            }
            if path.starts_with("/api/drafts") {
                let film_id=query(path,"film_id").unwrap_or_default();
                let stars=query(path,"stars").and_then(|v|v.parse().ok()).unwrap_or(4.0);
                let lang=query(path,"lang").unwrap_or("en".into()); let spoiler=query(path,"spoiler").as_deref()==Some("1");
                let s=store.lock().unwrap();
                if let Some(film)=s.film(&film_id).unwrap_or(None) {
                    let drafts=generate(&film,stars,&lang,spoiler);
                    return response(stream,"200 OK","application/json",serde_json::to_vec(&json!({"drafts":drafts,"letterboxd":film.imdb_id.as_deref().map(letterboxd_url)})).unwrap());
                }
                return response(stream,"404 Not Found","application/json",b"{\"error\":\"film\"}".to_vec());
            }
            let ui = Path::new("ui/dist");
            let relative = path.trim_start_matches('/').split('?').next().unwrap_or("");
            let file = if relative.is_empty() { ui.join("index.html") } else if relative.starts_with("assets/") { ui.join(relative) } else { ui.join("index.html") };
            if let Ok(body)=fs::read(&file) {
                let ct=if file.extension().and_then(|e|e.to_str())==Some("js"){"text/javascript"}else if file.extension().and_then(|e|e.to_str())==Some("css"){"text/css"}else{"text/html"};
                return response(stream,"200 OK",ct,body);
            }
            response(stream,"404 Not Found","text/plain",b"not found".to_vec());
        });
    }
}
