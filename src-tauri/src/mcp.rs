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

    let exe = std::env::current_exe().map_err(|e| format!("无法定位当前可执行文件：{e}"))?;
    Command::new(&exe)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("无法启动 Mark Review 界面：{e}"))?;

    let deadline = Instant::now() + Duration::from_secs(12);
    while Instant::now() < deadline {
        if let Some(info) = read_server_info() {
            if http_get_health(info.port) {
                return Ok(info.port);
            }
        }
        std::thread::sleep(Duration::from_millis(150));
    }

    Err("等待 Mark Review 界面启动超时".to_string())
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
                return Err("必须提供 `content` 或 `file_path` 之一。".to_string());
            }

            let req = ReviewRequest {
                content,
                file_path,
                title,
                wait_for_review,
            };
            let (status, resp_body) = http_post_review(port, &req)?;
            if status >= 400 {
                return Err(format!("Mark Review 返回 HTTP {status}：{resp_body}"));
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
                .ok_or_else(|| "缺少必填参数 `file_path`。".to_string())?;
            let title = args.get("title").and_then(|v| v.as_str()).map(String::from);

            let req = ReviewRequest {
                content: None,
                file_path: Some(file_path),
                title,
                wait_for_review: false,
            };
            let (status, resp_body) = http_post_review(port, &req)?;
            if status >= 400 {
                return Err(format!("Mark Review 返回 HTTP {status}：{resp_body}"));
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
        _ => Err(format!("未知工具：{name}")),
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
                            "description": "在 Mark Review 桌面应用中打开 Markdown 内容或 Markdown 文件（完整支持数学公式、Mermaid 与 PlantUML 渲染），供用户阅读、编辑，并选择「确认通过」或「提出修改」。",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "content": {
                                        "type": "string",
                                        "description": "要渲染并审阅的 Markdown 内容。若已提供 file_path 则可省略。"
                                    },
                                    "file_path": {
                                        "type": "string",
                                        "description": "要打开审阅的 Markdown 文件绝对路径。"
                                    },
                                    "title": {
                                        "type": "string",
                                        "description": "可选，显示在审阅窗口标题栏的标题。"
                                    },
                                    "wait_for_review": {
                                        "type": "boolean",
                                        "description": "为 true（默认）时阻塞等待用户点击「确认通过」或「提出修改」，并返回最终 Markdown 与审阅结论。",
                                        "default": true
                                    }
                                }
                            }
                        },
                        {
                            "name": "open_markdown_file",
                            "description": "在 Mark Review 中打开本地 Markdown 文件，不等待审阅结论。",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "file_path": {
                                        "type": "string",
                                        "description": "Markdown 文件的绝对路径。"
                                    },
                                    "title": {
                                        "type": "string",
                                        "description": "可选，显示标题。"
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
                    "message": format!("未找到方法：{method}")
                }
            }),
        };

        send_json(&mut out, &response);
    }
}
