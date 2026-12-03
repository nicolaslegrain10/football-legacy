//! Local HTTP bridge used to run the React UI in a browser (development,
//! Playwright E2E). Binds to 127.0.0.1 only. The desktop build uses Tauri IPC
//! instead; both call the same `GameApi`.

use fl_game_api::GameApi;
use fl_persistence::SaveStore;
use std::io::Read;
use std::path::Path;

pub fn serve(port: u16, db: &str) -> i32 {
    let store = match SaveStore::open(Path::new(db)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot open save database {db}: {e}");
            return 1;
        }
    };
    let mut api = GameApi::new(store);
    let addr = format!("127.0.0.1:{port}");
    let server = match tiny_http::Server::http(&addr) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot bind {addr}: {e}");
            return 1;
        }
    };
    println!("football-legacy dev bridge listening on http://{addr}/api/command (db: {db})");
    let json_header = tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..])
        .expect("static header");
    for mut req in server.incoming_requests() {
        let url = req.url().to_string();
        let resp = match (req.method(), url.as_str()) {
            (tiny_http::Method::Get, "/api/health") => {
                tiny_http::Response::from_string(r#"{"ok":true}"#)
            }
            (tiny_http::Method::Post, "/api/command") => {
                let mut body = String::new();
                if req
                    .as_reader()
                    .take(1 << 20)
                    .read_to_string(&mut body)
                    .is_err()
                {
                    tiny_http::Response::from_string(
                        r#"{"ok":false,"error":{"code":"bad_request","message":"unreadable body"}}"#,
                    )
                } else {
                    tiny_http::Response::from_string(api.handle_json(&body))
                }
            }
            _ => tiny_http::Response::from_string(
                r#"{"ok":false,"error":{"code":"not_found","message":"unknown route"}}"#,
            )
            .with_status_code(404),
        };
        let _ = req.respond(resp.with_header(json_header.clone()));
    }
    0
}
