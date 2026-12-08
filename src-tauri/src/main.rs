// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().any(|arg| arg == "--mcp") {
        mark_review_lib::mcp::run_mcp_server();
        return;
    }
    mark_review_lib::run();
}
