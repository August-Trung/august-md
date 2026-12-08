use std::path::Path;
use tauri::State;

use crate::error::AppResult;
use crate::models::fs::{AgentArtifactItem, MarkdownFilePayload, SearchFileResult, TreeNode};
use crate::services::fs_service;
use crate::state::AppState;

#[tauri::command]
pub fn read_markdown_file(path: String) -> AppResult<MarkdownFilePayload> {
    fs_service::read_markdown_file(&path)
}

#[tauri::command]
pub async fn scan_workspace_tree(root_path: String) -> AppResult<Vec<TreeNode>> {
    tauri::async_runtime::spawn_blocking(move || fs_service::scan_workspace_tree(&root_path))
        .await
        .map_err(|e| crate::error::AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub async fn search_workspace(
    root_path: String,
    query: String,
    max_results: Option<usize>,
) -> AppResult<Vec<SearchFileResult>> {
    tauri::async_runtime::spawn_blocking(move || {
        fs_service::search_workspace(&root_path, &query, max_results.unwrap_or(50))
    })
    .await
    .map_err(|e| crate::error::AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub fn export_html_file(path: String, html_content: String) -> AppResult<()> {
    fs_service::export_html_file(&path, &html_content)
}

#[tauri::command]
pub fn save_markdown_file(path: String, content: String) -> AppResult<()> {
    fs_service::save_markdown_file(&path, &content)
}

#[tauri::command]
pub fn watch_paths(state: State<'_, AppState>, paths: Vec<String>) -> AppResult<()> {
    let mut watcher = state
        .watcher
        .lock()
        .map_err(|e| crate::error::AppError::Internal(e.to_string()))?;
    watcher.set_watched_files(paths)
}

#[tauri::command]
pub fn check_path_type(path: String) -> String {
    let p = Path::new(&path);
    if p.is_dir() {
        "dir".to_string()
    } else if p.is_file() && fs_service::is_markdown_file(p) {
        "markdown".to_string()
    } else {
        "other".to_string()
    }
}

#[tauri::command]
pub async fn scan_agent_artifacts(extra_roots: Vec<String>) -> AppResult<Vec<AgentArtifactItem>> {
    tauri::async_runtime::spawn_blocking(move || fs_service::scan_agent_artifacts(extra_roots))
        .await
        .map_err(|e| crate::error::AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub fn show_in_explorer(path: String) -> AppResult<()> {
    #[cfg(target_os = "windows")]
    {
        let normalized = path.replace('/', "\\");
        std::process::Command::new("explorer")
            .args(["/select,", &normalized])
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R", &path])
            .spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(parent) = Path::new(&path).parent() {
            std::process::Command::new("xdg-open")
                .arg(parent)
                .spawn()?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn open_external_url(url: String) -> AppResult<()> {
    let lower = url.trim().to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")) {
        return Err(crate::error::AppError::InvalidPath(
            "Unsupported URL protocol".to_string(),
        ));
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(&url).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(&url).spawn()?;
    }
    Ok(())
}
