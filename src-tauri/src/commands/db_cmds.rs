use std::sync::Mutex;

use tauri::State;

use crate::db::{app_repo, connection, migrations};
use crate::error::{AppError, AppResult};
use crate::models::workspace::{
    AppBootstrap, DataLocationInfo, OpenTabInput, RecentFileRecord, ReviewCommentRecord,
    WorkspaceRecord,
};
use crate::state::AppState;

pub struct InitialCliFiles(pub Mutex<Vec<String>>);

#[tauri::command]
pub fn get_app_bootstrap(
    state: State<'_, AppState>,
    cli_files: State<'_, InitialCliFiles>,
) -> AppResult<AppBootstrap> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let settings = app_repo::get_all_settings(&conn)?;
    let workspaces = app_repo::list_workspaces(&conn)?;
    let recent_files = app_repo::list_recent_files(&conn)?;
    let open_tabs = app_repo::list_open_tabs(&conn)?;

    let initial_files = cli_files
        .0
        .lock()
        .map(|mut guard| std::mem::take(&mut *guard))
        .unwrap_or_default();

    Ok(AppBootstrap {
        settings,
        workspaces,
        recent_files,
        open_tabs,
        initial_files,
    })
}

#[tauri::command]
pub fn save_setting(state: State<'_, AppState>, key: String, value: String) -> AppResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::save_setting(&conn, &key, &value)
}

#[tauri::command]
pub fn upsert_workspace(
    state: State<'_, AppState>,
    root_path: String,
) -> AppResult<WorkspaceRecord> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::upsert_workspace(&conn, &root_path)
}

#[tauri::command]
pub fn toggle_workspace_pin(
    state: State<'_, AppState>,
    id: String,
    is_pinned: bool,
) -> AppResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::toggle_workspace_pin(&conn, &id, is_pinned)
}

#[tauri::command]
pub fn remove_workspace(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::remove_workspace(&conn, &id)
}

#[tauri::command]
pub fn record_recent_file(
    state: State<'_, AppState>,
    file_path: String,
    title: String,
) -> AppResult<RecentFileRecord> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::record_recent_file(&conn, &file_path, &title)
}

#[tauri::command]
pub fn toggle_recent_pin(
    state: State<'_, AppState>,
    id: String,
    is_pinned: bool,
) -> AppResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::toggle_recent_pin(&conn, &id, is_pinned)
}

#[tauri::command]
pub fn remove_recent_file(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::remove_recent_file(&conn, &id)
}

#[tauri::command]
pub fn sync_open_tabs(state: State<'_, AppState>, tabs: Vec<OpenTabInput>) -> AppResult<()> {
    let mut conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::sync_open_tabs(&mut conn, &tabs)?;
    let active_path = tabs
        .iter()
        .find(|t| t.is_active)
        .map(|t| t.file_path.as_str())
        .unwrap_or("");
    app_repo::set_runtime_value(&conn, "active_tab_path", active_path)?;
    Ok(())
}

#[tauri::command]
pub fn update_tab_scroll(
    state: State<'_, AppState>,
    file_path: String,
    scroll_y: f64,
) -> AppResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::update_tab_scroll(&conn, &file_path, scroll_y)
}

#[tauri::command]
pub fn list_review_comments(
    state: State<'_, AppState>,
    file_path: String,
) -> AppResult<Vec<ReviewCommentRecord>> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::list_review_comments(&conn, &file_path)
}

#[tauri::command]
pub fn add_review_comment(
    state: State<'_, AppState>,
    file_path: String,
    heading_text: String,
    selected_text: String,
    tag: String,
    comment_text: String,
) -> AppResult<ReviewCommentRecord> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::add_review_comment(
        &conn,
        &file_path,
        &heading_text,
        &selected_text,
        &tag,
        &comment_text,
    )
}

#[tauri::command]
pub fn delete_review_comment(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::delete_review_comment(&conn, &id)
}

#[tauri::command]
pub fn clear_review_comments(state: State<'_, AppState>, file_path: String) -> AppResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::clear_review_comments(&conn, &file_path)
}

#[tauri::command]
pub fn get_data_location() -> DataLocationInfo {
    let current = connection::resolve_data_dir();
    let default_dir = connection::get_default_data_dir();
    DataLocationInfo {
        is_custom: current != default_dir,
        current_dir: current.to_string_lossy().to_string(),
        default_dir: default_dir.to_string_lossy().to_string(),
    }
}

#[tauri::command]
pub fn change_data_location(
    state: State<'_, AppState>,
    new_dir: Option<String>,
) -> AppResult<DataLocationInfo> {
    let old_dir = connection::resolve_data_dir();
    let target_dir = connection::set_custom_data_dir(new_dir.as_deref())?;

    if old_dir != target_dir {
        let mut conn = state
            .db
            .lock()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");

        let old_db = old_dir.join("august_md.db");
        let new_db = target_dir.join("august_md.db");
        if old_db.exists() && !new_db.exists() {
            std::fs::copy(&old_db, &new_db)?;
        }

        let new_conn = connection::open_connection(&target_dir)?;
        migrations::run_migrations(&new_conn)?;
        *conn = new_conn;
    }

    Ok(get_data_location())
}
