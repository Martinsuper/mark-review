pub mod bridge;
pub mod mcp;

use bridge::{
    http_get_health, http_post_review, read_server_info, remove_server_info, start_http_server,
    AppBridgeState, DocumentPayload, ReviewRequest, ReviewResult,
};
use std::fs;
use std::path::PathBuf;
use tauri::{menu::Menu, Manager, RunEvent, State, WindowEvent};

struct CliArgs {
    wait: bool,
    file_path: Option<String>,
}

fn parse_cli_args() -> CliArgs {
    let mut wait = false;
    let mut file_path = None;

    for arg in std::env::args().skip(1) {
        if arg.starts_with("-psn_") {
            continue;
        }
        if arg == "--wait" || arg == "-w" {
            wait = true;
            continue;
        }
        if arg.starts_with('-') {
            continue;
        }
        let p = PathBuf::from(&arg);
        let abs = if p.is_absolute() {
            p
        } else if let Ok(cwd) = std::env::current_dir() {
            cwd.join(p)
        } else {
            p
        };
        file_path = Some(abs.to_string_lossy().to_string());
    }

    CliArgs { wait, file_path }
}

#[tauri::command]
fn get_initial_document(state: State<AppBridgeState>) -> Option<DocumentPayload> {
    state.initial_doc.lock().unwrap().clone()
}

#[tauri::command]
fn open_file_from_path(path: String) -> Result<DocumentPayload, String> {
    let content = fs::read_to_string(&path).map_err(|e| format!("Failed to read {path}: {e}"))?;
    let title = PathBuf::from(&path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string());
    Ok(DocumentPayload {
        content,
        file_path: Some(path),
        title,
        request_id: None,
    })
}

#[tauri::command]
fn save_file_to_path(path: String, content: String) -> Result<(), String> {
    fs::write(&path, content).map_err(|e| format!("Failed to write {path}: {e}"))
}

#[tauri::command]
fn toggle_fullscreen(window: tauri::WebviewWindow) -> Result<bool, String> {
    let current = window.is_fullscreen().map_err(|e| e.to_string())?;
    let next = !current;
    window.set_fullscreen(next).map_err(|e| e.to_string())?;
    Ok(next)
}

#[tauri::command]
fn is_fullscreen(window: tauri::WebviewWindow) -> Result<bool, String> {
    window.is_fullscreen().map_err(|e| e.to_string())
}

#[tauri::command]
fn submit_review(
    state: State<AppBridgeState>,
    request_id: String,
    status: String,
    content: String,
    comment: Option<String>,
    file_path: Option<String>,
) -> Result<(), String> {
    if let Some(ref fp) = file_path {
        if status == "approved" {
            let _ = fs::write(fp, &content);
        }
    }

    let resolved = state.resolve_review(
        &request_id,
        ReviewResult {
            status,
            content,
            comment,
            file_path,
        },
    );
    if !resolved {
        return Err("No pending review found for this request_id".to_string());
    }

    let mut init = state.initial_doc.lock().unwrap();
    if let Some(doc) = init.as_mut() {
        if doc.request_id.as_deref() == Some(&request_id) {
            doc.request_id = None;
        }
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let cli = parse_cli_args();

    // If a file path was passed via CLI and an instance is already running,
    // forward the request to the existing window instead of spawning a second one.
    if let Some(ref fp) = cli.file_path {
        if let Some(info) = read_server_info() {
            if http_get_health(info.port) {
                let req = ReviewRequest {
                    content: None,
                    file_path: Some(fp.clone()),
                    title: PathBuf::from(fp)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string()),
                    wait_for_review: cli.wait,
                };
                match http_post_review(info.port, &req) {
                    Ok((status, body)) if status < 400 => {
                        if cli.wait {
                            println!("{body}");
                        }
                        return;
                    }
                    _ => {}
                }
            }
        }
    }

    let initial_doc = cli.file_path.as_ref().and_then(|fp| {
        let content = fs::read_to_string(fp).ok()?;
        let title = PathBuf::from(fp)
            .file_name()
            .map(|n| n.to_string_lossy().to_string());
        Some(DocumentPayload {
            content,
            file_path: Some(fp.clone()),
            title,
            request_id: None,
        })
    });

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppBridgeState::new(initial_doc))
        .invoke_handler(tauri::generate_handler![
            get_initial_document,
            open_file_from_path,
            save_file_to_path,
            submit_review,
            toggle_fullscreen,
            is_fullscreen
        ])
        .setup(|app| {
            let menu = Menu::default(app.handle())?;
            app.set_menu(menu)?;
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            if let Err(e) = start_http_server(app.handle().clone()) {
                log::warn!("Failed to start mark-review local HTTP bridge: {e}");
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { .. } = event {
                let state = window.state::<AppBridgeState>();
                state.cancel_all_pending();
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            let state = app_handle.state::<AppBridgeState>();
            state.cancel_all_pending();
            remove_server_info();
        }
    });
}
