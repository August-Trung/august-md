use std::fs;
use std::path::PathBuf;

use serde_json::Value;
use tauri::State;

use crate::db::app_repo;
use crate::error::{AppError, AppResult};
use crate::models::workspace::AgentConfigStatus;
use crate::state::AppState;

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

fn check_json_connected(path: &PathBuf) -> bool {
    let Ok(raw) = fs::read_to_string(path) else {
        return false;
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return false;
    };
    val.get("mcpServers")
        .and_then(|s| s.get("august-md"))
        .is_some()
}

fn check_toml_connected(path: &PathBuf) -> bool {
    let Ok(raw) = fs::read_to_string(path) else {
        return false;
    };
    raw.contains("[mcp_servers.august-md]")
}

#[tauri::command]
pub fn submit_review_decision(
    state: State<'_, AppState>,
    review_id: String,
    status: String,
    summary_note: String,
    user_edited: bool,
) -> AppResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    app_repo::update_review_session(&conn, &review_id, &status, &summary_note, user_edited)
}

#[tauri::command]
pub fn detect_agent_configs() -> Vec<AgentConfigStatus> {
    let Some(home) = home_dir() else {
        return Vec::new();
    };

    let antigravity = home.join(".gemini").join("antigravity").join("mcp_config.json");
    let claude = home.join(".claude.json");
    let cursor = home.join(".cursor").join("mcp.json");
    let codex = home.join(".codex").join("config.toml");

    vec![
        AgentConfigStatus {
            id: "antigravity".to_string(),
            name: "Antigravity".to_string(),
            config_path: antigravity.to_string_lossy().to_string(),
            detected: antigravity.parent().is_some_and(|p| p.exists()),
            connected: check_json_connected(&antigravity),
        },
        AgentConfigStatus {
            id: "claude".to_string(),
            name: "Claude Code".to_string(),
            config_path: claude.to_string_lossy().to_string(),
            detected: claude.exists() || home.join(".claude").exists(),
            connected: check_json_connected(&claude),
        },
        AgentConfigStatus {
            id: "cursor".to_string(),
            name: "Cursor".to_string(),
            config_path: cursor.to_string_lossy().to_string(),
            detected: home.join(".cursor").exists(),
            connected: check_json_connected(&cursor),
        },
        AgentConfigStatus {
            id: "codex".to_string(),
            name: "Codex CLI".to_string(),
            config_path: codex.to_string_lossy().to_string(),
            detected: home.join(".codex").exists(),
            connected: check_toml_connected(&codex),
        },
    ]
}

#[tauri::command]
pub fn install_mcp_for_agent(agent_id: String) -> AppResult<String> {
    let home = home_dir().ok_or_else(|| AppError::Internal("Cannot resolve home directory".to_string()))?;
    let exe_path = std::env::current_exe()
        .map_err(|e| AppError::Internal(e.to_string()))?
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .to_string();

    if agent_id == "codex" {
        let codex_path = home.join(".codex").join("config.toml");
        if let Some(parent) = codex_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let existing = fs::read_to_string(&codex_path).unwrap_or_default();
        if !existing.contains("[mcp_servers.august-md]") {
            let escaped_exe = exe_path.replace('\\', "\\\\");
            let block = format!(
                "\n[mcp_servers.august-md]\ncommand = \"{}\"\nargs = [\"--mcp\"]\n",
                escaped_exe
            );
            fs::write(&codex_path, format!("{}{}", existing, block))?;
        }
        return Ok(codex_path.to_string_lossy().to_string());
    }

    let target_path = match agent_id.as_str() {
        "antigravity" => home.join(".gemini").join("antigravity").join("mcp_config.json"),
        "claude" => home.join(".claude.json"),
        "cursor" => home.join(".cursor").join("mcp.json"),
        _ => return Err(AppError::InvalidPath(format!("Unsupported agent: {}", agent_id))),
    };

    if let Some(parent) = target_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut root: Value = if target_path.exists() {
        let raw = fs::read_to_string(&target_path)?;
        if raw.trim().is_empty() {
            serde_json::json!({})
        } else {
            serde_json::from_str(&raw).map_err(|e| AppError::Internal(e.to_string()))?
        }
    } else {
        serde_json::json!({})
    };

    if !root.is_object() {
        root = serde_json::json!({});
    }
    let obj = root.as_object_mut().unwrap();
    if !obj.contains_key("mcpServers") || !obj["mcpServers"].is_object() {
        obj.insert("mcpServers".to_string(), serde_json::json!({}));
    }
    let servers = obj["mcpServers"].as_object_mut().unwrap();
    servers.insert(
        "august-md".to_string(),
        serde_json::json!({
            "command": exe_path,
            "args": ["--mcp"]
        }),
    );

    let formatted = serde_json::to_string_pretty(&root)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    fs::write(&target_path, formatted)?;
    Ok(target_path.to_string_lossy().to_string())
}
