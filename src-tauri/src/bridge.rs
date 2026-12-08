use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentPayload {
    pub content: String,
    pub file_path: Option<String>,
    pub title: Option<String>,
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewRequest {
    pub content: Option<String>,
    pub file_path: Option<String>,
    pub title: Option<String>,
    #[serde(default = "default_true")]
    pub wait_for_review: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewResult {
    pub status: String,
    pub content: String,
    pub comment: Option<String>,
    pub file_path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ServerInfo {
    pub port: u16,
    pub pid: u32,
}

pub struct AppBridgeState {
    pub initial_doc: Mutex<Option<DocumentPayload>>,
    pub pending_reviews: Arc<Mutex<HashMap<String, mpsc::Sender<ReviewResult>>>>,
}

impl AppBridgeState {
    pub fn new(initial_doc: Option<DocumentPayload>) -> Self {
        Self {
            initial_doc: Mutex::new(initial_doc),
            pending_reviews: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn resolve_review(&self, request_id: &str, result: ReviewResult) -> bool {
        let sender = {
            let mut map = self.pending_reviews.lock().unwrap();
            map.remove(request_id)
        };
        if let Some(tx) = sender {
            let _ = tx.send(result);
            true
        } else {
            false
        }
    }

    pub fn cancel_all_pending(&self) {
        let senders: Vec<_> = {
            let mut map = self.pending_reviews.lock().unwrap();
            map.drain().map(|(_, tx)| tx).collect()
        };
        for tx in senders {
            let _ = tx.send(ReviewResult {
                status: "cancelled".to_string(),
                content: String::new(),
                comment: Some("Window closed before review was submitted.".to_string()),
                file_path: None,
            });
        }
    }
}

pub fn server_info_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    home.join(".mark-review").join("server.json")
}

pub fn read_server_info() -> Option<ServerInfo> {
    let raw = fs::read_to_string(server_info_path()).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn remove_server_info() {
    let _ = fs::remove_file(server_info_path());
}

fn write_server_info(port: u16) -> std::io::Result<()> {
    let path = server_info_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let info = ServerInfo {
        port,
        pid: std::process::id(),
    };
    fs::write(path, serde_json::to_string(&info)?)
}

fn next_request_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("rev-{}-{}", std::process::id(), nanos)
}

pub fn start_http_server(app: AppHandle) -> std::io::Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    write_server_info(port)?;

    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let app_handle = app.clone();
            std::thread::spawn(move || {
                let _ = handle_http_connection(stream, &app_handle);
            });
        }
    });

    Ok(port)
}

fn handle_http_connection(mut stream: TcpStream, app: &AppHandle) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut reader = BufReader::new(stream.try_clone()?);

    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = request_line.trim().split_whitespace().collect();
    if parts.len() < 2 {
        return write_http_response(&mut stream, 400, "Bad Request", r#"{"error":"bad request"}"#);
    }
    let method = parts[0];
    let path = parts[1];

    let mut content_length: usize = 0;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().unwrap_or(0);
            }
        }
    }

    if method == "GET" && path == "/api/health" {
        return write_http_response(&mut stream, 200, "OK", r#"{"ok":true}"#);
    }

    let mut body_bytes = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body_bytes)?;
    }

    if method == "POST" && path == "/api/review" {
        let req: ReviewRequest = match serde_json::from_slice(&body_bytes) {
            Ok(r) => r,
            Err(e) => {
                let msg = serde_json::json!({ "error": format!("invalid json: {e}") }).to_string();
                return write_http_response(&mut stream, 400, "Bad Request", &msg);
            }
        };

        let content = match (req.content, &req.file_path) {
            (Some(c), _) => c,
            (None, Some(fp)) => match fs::read_to_string(fp) {
                Ok(c) => c,
                Err(e) => {
                    let msg = serde_json::json!({ "error": format!("failed to read file {fp}: {e}") }).to_string();
                    return write_http_response(&mut stream, 400, "Bad Request", &msg);
                }
            },
            (None, None) => {
                return write_http_response(
                    &mut stream,
                    400,
                    "Bad Request",
                    r#"{"error":"either content or file_path is required"}"#,
                );
            }
        };

        let state = app.state::<AppBridgeState>();
        let (request_id, rx_opt) = if req.wait_for_review {
            let id = next_request_id();
            let (tx, rx) = mpsc::channel();
            state.pending_reviews.lock().unwrap().insert(id.clone(), tx);
            (Some(id), Some(rx))
        } else {
            (None, None)
        };

        let payload = DocumentPayload {
            content,
            file_path: req.file_path.clone(),
            title: req.title.clone(),
            request_id: request_id.clone(),
        };

        {
            let mut init = state.initial_doc.lock().unwrap();
            *init = Some(payload.clone());
        }

        let _ = app.emit("open-document", &payload);
        let app_for_focus = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(win) = app_for_focus.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
        });

        if let Some(rx) = rx_opt {
            match rx.recv() {
                Ok(result) => {
                    let json = serde_json::to_string(&result).unwrap_or_else(|_| "{}".to_string());
                    return write_http_response(&mut stream, 200, "OK", &json);
                }
                Err(_) => {
                    return write_http_response(
                        &mut stream,
                        500,
                        "Internal Server Error",
                        r#"{"error":"review channel closed"}"#,
                    );
                }
            }
        } else {
            return write_http_response(&mut stream, 200, "OK", r#"{"status":"opened"}"#);
        }
    }

    write_http_response(&mut stream, 404, "Not Found", r#"{"error":"not found"}"#)
}

fn write_http_response(
    stream: &mut TcpStream,
    status_code: u16,
    status_text: &str,
    body: &str,
) -> std::io::Result<()> {
    let bytes = body.as_bytes();
    let header = format!(
        "HTTP/1.1 {status_code} {status_text}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        bytes.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(bytes)?;
    stream.flush()
}

pub fn http_get_health(port: u16) -> bool {
    let Ok(mut stream) = TcpStream::connect_timeout(
        &format!("127.0.0.1:{port}").parse().unwrap(),
        Duration::from_millis(400),
    ) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
    let req = "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n";
    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    resp.starts_with("HTTP/1.1 200") || resp.starts_with("HTTP/1.0 200")
}

pub fn http_post_review(port: u16, body: &ReviewRequest) -> Result<(u16, String), String> {
    let addr = format!("127.0.0.1:{port}")
        .parse()
        .map_err(|e| format!("invalid addr: {e}"))?;
    let mut stream =
        TcpStream::connect_timeout(&addr, Duration::from_secs(2)).map_err(|e| e.to_string())?;
    // Review wait can be arbitrarily long when wait_for_review is true.
    let _ = stream.set_read_timeout(None);

    let json = serde_json::to_string(body).map_err(|e| e.to_string())?;
    let bytes = json.as_bytes();
    let req = format!(
        "POST /api/review HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        bytes.len()
    );
    stream.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    stream.write_all(bytes).map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())?;

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&raw);
    let (head, resp_body) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| "invalid HTTP response from mark-review".to_string())?;
    let status_code = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(500);
    Ok((status_code, resp_body.to_string()))
}
