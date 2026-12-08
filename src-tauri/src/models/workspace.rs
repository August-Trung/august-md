use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceRecord {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub is_pinned: bool,
    pub last_opened_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentFileRecord {
    pub id: String,
    pub file_path: String,
    pub title: String,
    pub is_pinned: bool,
    pub last_scroll_y: f64,
    pub last_opened_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenTabRecord {
    pub id: String,
    pub file_path: String,
    pub tab_order: i64,
    pub scroll_y: f64,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenTabInput {
    pub id: String,
    pub file_path: String,
    pub tab_order: i64,
    pub scroll_y: f64,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewCommentRecord {
    pub id: String,
    pub file_path: String,
    pub heading_text: String,
    pub selected_text: String,
    pub tag: String,
    pub comment_text: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSessionRecord {
    pub id: String,
    pub file_path: String,
    pub title: String,
    pub status: String,
    pub summary_note: String,
    pub user_edited: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentConfigStatus {
    pub id: String,
    pub name: String,
    pub config_path: String,
    pub detected: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataLocationInfo {
    pub current_dir: String,
    pub default_dir: String,
    pub is_custom: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBootstrap {
    pub settings: HashMap<String, String>,
    pub workspaces: Vec<WorkspaceRecord>,
    pub recent_files: Vec<RecentFileRecord>,
    pub open_tabs: Vec<OpenTabRecord>,
    pub initial_files: Vec<String>,
}
