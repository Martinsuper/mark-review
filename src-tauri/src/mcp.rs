use crate::bridge::{http_get_health, http_post_review, read_server_info, ReviewRequest};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn ensure_gui_running() -> Result<u16, String> {
    if let Some(info) = read_server_info() {
        if http_get_health(info.port) {
            return Ok(info.port);
        }
    }

    let exe = std::env::current_exe().map_err(|e| format!("failed to locate current_exe: {e}"))?;
    Command::new(&exe)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("failed to launch mark-review GUI: {e}"))?;

    let deadline = Instant::now() + Duration::from_secs(12);
    while Instant::now() < deadline {
        if let Some(info) = read_server_info() {
            if http_get_health(info.port) {
                return Ok(info.port);
            }
        }
        std::thread::sleep(Duration::from_millis(150));
    }

    Err("timed out waiting for mark-review GUI to start".to_string())
}

fn send_json(out: &mut impl Write, val: &Value) {
    if let Ok(line) = serde_json::to_string(val) {
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    }
}

fn handle_tool_call(name: &str, args: &Value) -> Result<Value, String> {
    let port = ensure_gui_running()?;
    match name {
        "review_markdown" => {
            let content = args.get("content").and_then(|v| v.as_str()).map(String::from);
            let file_path = args.get("file_path").and_then(|v| v.as_str()).map(String::from);
            let title = args.get("title").and_then(|v| v.as_str()).map(String::from);
            let wait_for_review = args
                .get("wait_for_review")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);

            if content.is_none() && file_path.is_none() {
                return Err("Either `content` or `file_path` must be provided.".to_string());
            }

            let req = ReviewRequest {
                content,
                file_path,
                title,
                wait_for_review,
            };
            let (status, resp_body) = http_post_review(port, &req)?;
            if status >= 400 {
                return Err(format!("mark-review returned HTTP {status}: {resp_body}"));
            }
            Ok(json!({
                "content": [
                    {
                        "type": "text",
                        "text": resp_body
                    }
                ]
            }))
        }
        "open_markdown_file" => {
            let file_path = args
                .get("file_path")
                .and_then(|v| v.as_str())
                .map(String::from)
                .ok_or_else(|| "`file_path` is required.".to_string())?;
            let title = args.get("title").and_then(|v| v.as_str()).map(String::from);

            let req = ReviewRequest {
                content: None,
                file_path: Some(file_path),
                title,
                wait_for_review: false,
            };
            let (status, resp_body) = http_post_review(port, &req)?;
            if status >= 400 {
                return Err(format!("mark-review returned HTTP {status}: {resp_body}"));
            }
            Ok(json!({
                "content": [
                    {
                        "type": "text",
                        "text": resp_body
                    }
                ]
            }))
        }
        _ => Err(format!("Unknown tool: {name}")),
    }
}

pub fn run_mcp_server() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();

    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(msg) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };

        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");

        // Notifications have no id and expect no response.
        let Some(req_id) = id else {
            continue;
        };

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": {}
                    },
                    "serverInfo": {
                        "name": "mark-review",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "ping" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {}
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "tools": [
                        {
                            "name": "review_markdown",
                            "description": "Open Markdown content or a Markdown file in the Mark Review desktop app (with full math, Mermaid, and PlantUML rendering) for the user to read, edit, and approve or request changes.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "content": {
                                        "type": "string",
                                        "description": "Markdown content to render and review. Optional if file_path is provided."
                                    },
                                    "file_path": {
                                        "type": "string",
                                        "description": "Absolute path to a Markdown file to open and review."
                                    },
                                    "title": {
                                        "type": "string",
                                        "description": "Optional title displayed in the review window header."
                                    },
                                    "wait_for_review": {
                                        "type": "boolean",
                                        "description": "If true (default), wait until the user clicks Approve or Request Changes and return the final Markdown and decision.",
                                        "default": true
                                    }
                                }
                            }
                        },
                        {
                            "name": "open_markdown_file",
                            "description": "Open a local Markdown file in Mark Review without waiting for a review decision.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "file_path": {
                                        "type": "string",
                                        "description": "Absolute path to the Markdown file."
                                    },
                                    "title": {
                                        "type": "string",
                                        "description": "Optional display title."
                                    }
                                },
                                "required": ["file_path"]
                            }
                        }
                    ]
                }
            }),
            "tools/call" => {
                let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                match handle_tool_call(name, &args) {
                    Ok(result) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": result
                    }),
                    Err(err_msg) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "content": [{ "type": "text", "text": err_msg }],
                            "isError": true
                        }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "error": {
                    "code": -32601,
                    "message": format!("Method not found: {method}")
                }
            }),
        };

        send_json(&mut out, &response);
    }
}
