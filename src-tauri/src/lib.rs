pub mod commands;
pub mod db;
pub mod error;
pub mod mcp;
pub mod models;
pub mod services;
pub mod state;

use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{Emitter, Manager};

use commands::db_cmds::InitialCliFiles;
use services::fs_service::is_markdown_file;
use services::watcher_service::WatcherManager;
use state::AppState;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenFileRequestEvent {
    path: String,
}

fn collect_markdown_args(args: &[String]) -> Vec<String> {
    args.iter()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .filter_map(|arg| {
            let p = Path::new(arg);
            if p.exists() && p.is_file() && is_markdown_file(p) {
                Some(
                    p.canonicalize()
                        .unwrap_or_else(|_| p.to_path_buf())
                        .to_string_lossy()
                        .trim_start_matches(r"\\?\")
                        .to_string(),
                )
            } else {
                None
            }
        })
        .collect()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_args: Vec<String> = std::env::args().collect();
    let initial_files = collect_markdown_args(&initial_args);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
            for file_path in collect_markdown_args(&args) {
                let _ = app.emit("open-file-request", OpenFileRequestEvent { path: file_path });
            }
        }))
        .manage(InitialCliFiles(Mutex::new(initial_files)))
        .setup(|app| {
            let data_dir = db::connection::resolve_data_dir();

            let conn = db::connection::open_connection(&data_dir)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            db::migrations::run_migrations(&conn)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

            let watcher = WatcherManager::new(app.handle().clone())
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

            if let Ok(port) = services::ipc_bridge::start_ipc_bridge(app.handle().clone()) {
                let _ = db::app_repo::set_runtime_value(&conn, "ipc_port", &port.to_string());
            }

            app.manage(AppState {
                db: Mutex::new(conn),
                data_dir,
                watcher: Mutex::new(watcher),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::fs_cmds::read_markdown_file,
            commands::fs_cmds::scan_workspace_tree,
            commands::fs_cmds::search_workspace,
            commands::fs_cmds::export_html_file,
            commands::fs_cmds::save_markdown_file,
            commands::fs_cmds::watch_paths,
            commands::fs_cmds::check_path_type,
            commands::fs_cmds::scan_agent_artifacts,
            commands::fs_cmds::show_in_explorer,
            commands::fs_cmds::open_external_url,
            commands::db_cmds::get_app_bootstrap,
            commands::db_cmds::save_setting,
            commands::db_cmds::upsert_workspace,
            commands::db_cmds::toggle_workspace_pin,
            commands::db_cmds::remove_workspace,
            commands::db_cmds::record_recent_file,
            commands::db_cmds::toggle_recent_pin,
            commands::db_cmds::remove_recent_file,
            commands::db_cmds::sync_open_tabs,
            commands::db_cmds::update_tab_scroll,
            commands::db_cmds::list_review_comments,
            commands::db_cmds::add_review_comment,
            commands::db_cmds::delete_review_comment,
            commands::db_cmds::clear_review_comments,
            commands::db_cmds::get_data_location,
            commands::db_cmds::change_data_location,
            commands::mcp_cmds::submit_review_decision,
            commands::mcp_cmds::detect_agent_configs,
            commands::mcp_cmds::install_mcp_for_agent,
        ])
        .run(tauri::generate_context!())
        .expect("error while running August Md");
}

pub fn run_mcp() {
    mcp::server::run_mcp_stdio();
}
