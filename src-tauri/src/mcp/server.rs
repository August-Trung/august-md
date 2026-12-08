use std::fs;
use std::io::{self, BufRead, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::db::{app_repo, connection, migrations};
use crate::models::workspace::ReviewCommentRecord;

fn resolve_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("com.august.md");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("com.august.md");
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("com.august.md");
    }
    PathBuf::from(".").join("august_md_data")
}

fn open_db(data_dir: &PathBuf) -> Result<Connection, String> {
    let conn = connection::open_connection(data_dir).map_err(|e| e.to_string())?;
    migrations::run_migrations(&conn).map_err(|e| e.to_string())?;
    Ok(conn)
}

fn send_bridge_command(conn: &Connection, payload: &Value, launch_if_closed: bool, file_arg: Option<&str>) {
    if let Some(port_str) = app_repo::get_runtime_value(conn, "ipc_port") {
        if let Ok(port) = port_str.parse::<u16>() {
            if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) {
                let line = format!("{}\n", payload);
                if stream.write_all(line.as_bytes()).is_ok() {
                    let _ = stream.flush();
                    return;
                }
            }
        }
    }

    if launch_if_closed {
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = Command::new(exe);
            if let Some(p) = file_arg {
                cmd.arg(p);
            }
            let _ = cmd.spawn();
            // Wait briefly for GUI bridge to bind and then deliver command
            for _ in 0..25 {
                thread::sleep(Duration::from_millis(200));
                if let Some(port_str) = app_repo::get_runtime_value(conn, "ipc_port") {
                    if let Ok(port) = port_str.parse::<u16>() {
                        if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) {
                            let line = format!("{}\n", payload);
                            let _ = stream.write_all(line.as_bytes());
                            let _ = stream.flush();
                            break;
                        }
                    }
                }
            }
        }
    }
}

fn materialize_markdown_arg(
    data_dir: &PathBuf,
    path_opt: Option<&str>,
    content_opt: Option<&str>,
    title_opt: Option<&str>,
) -> Result<(String, String), String> {
    if let Some(p) = path_opt {
        let pb = PathBuf::from(p);
        let abs = pb
            .canonicalize()
            .unwrap_or(pb)
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .to_string();
        if let Some(content) = content_opt {
            if let Some(parent) = PathBuf::from(&abs).parent() {
                let _ = fs::create_dir_all(parent);
            }
            fs::write(&abs, content.as_bytes()).map_err(|e| e.to_string())?;
        }
        let title = title_opt
            .map(ToString::to_string)
            .unwrap_or_else(|| {
                PathBuf::from(&abs)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Markdown Document")
                    .to_string()
            });
        return Ok((abs, title));
    }

    let content = content_opt
        .ok_or_else(|| "Either 'path' or 'content' must be provided".to_string())?;
    let title = title_opt.unwrap_or("Agent Document").to_string();
    let slug: String = title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let scratch_dir = data_dir.join("scratch");
    fs::create_dir_all(&scratch_dir).map_err(|e| e.to_string())?;
    let file_name = format!("{}-{}.md", slug.trim_matches('-'), chrono::Utc::now().timestamp());
    let dest = scratch_dir.join(file_name);
    fs::write(&dest, content.as_bytes()).map_err(|e| e.to_string())?;
    Ok((dest.to_string_lossy().to_string(), title))
}

fn format_comments_prompt(file_path: &str, comments: &[ReviewCommentRecord]) -> String {
    if comments.is_empty() {
        return String::new();
    }
    let file_path_buf = PathBuf::from(file_path);
    let file_name = file_path_buf
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(file_path);
    let mut lines = vec![
        format!("Please update `{}` based on the following review notes:", file_name),
        String::new(),
    ];
    for (idx, c) in comments.iter().enumerate() {
        let sec = if c.heading_text.is_empty() {
            String::new()
        } else {
            format!(" (Section: `{}`)", c.heading_text)
        };
        let quote = c.selected_text.split_whitespace().collect::<Vec<_>>().join(" ");
        lines.push(format!("{}. **[{}]**{}", idx + 1, c.tag, sec));
        lines.push(format!("   > \"{}\"", quote));
        lines.push(format!("   Comment: {}", c.comment_text.trim()));
        lines.push(String::new());
    }
    lines.join("\n")
}

fn tools_schema() -> Value {
    json!({
        "tools": [
            {
                "name": "open_markdown",
                "description": "Open a Markdown file (or raw Markdown content) in the August Md desktop viewer for the user to read cleanly.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Absolute path to the .md file" },
                        "content": { "type": "string", "description": "Raw Markdown content (optional if path is provided)" },
                        "title": { "type": "string", "description": "Document title when passing raw content" },
                        "focus": { "type": "boolean", "description": "Focus the August Md window (default true)" }
                    }
                }
            },
            {
                "name": "review_plan",
                "description": "Open a Markdown plan or spec in August Md and wait for the user to Approve or Request Changes with inline review notes.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Absolute path to the plan/spec .md file" },
                        "content": { "type": "string", "description": "Raw Markdown content (optional if path is provided)" },
                        "title": { "type": "string", "description": "Title shown in the review banner" },
                        "timeout_seconds": { "type": "integer", "description": "Max seconds to wait for review (default 180)" }
                    }
                }
            },
            {
                "name": "get_review_status",
                "description": "Check the current status and comments of a previously started review_plan session (useful if review_plan timed out).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "review_id": { "type": "string", "description": "Review session ID returned by review_plan" }
                    },
                    "required": ["review_id"]
                }
            },
            {
                "name": "get_active_document",
                "description": "Get the currently active Markdown document path, open tabs, and review note count in August Md.",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "get_review_notes",
                "description": "Read all inline review notes/comments that the user added to a Markdown file in August Md.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Absolute path to the .md file" }
                    },
                    "required": ["path"]
                }
            },
            {
                "name": "clear_review_notes",
                "description": "Clear resolved inline review notes for a Markdown file after addressing them.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Absolute path to the .md file" }
                    },
                    "required": ["path"]
                }
            },
            {
                "name": "show_diff",
                "description": "Open Diff View in August Md for a Markdown file so the user can inspect recent edits.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Absolute path to the .md file" },
                        "before_content": { "type": "string", "description": "Optional previous Markdown content to diff against" }
                    },
                    "required": ["path"]
                }
            }
        ]
    })
}

fn handle_tool_call(data_dir: &PathBuf, name: &str, args: &Value) -> Result<Value, String> {
    let conn = open_db(data_dir)?;

    match name {
        "open_markdown" => {
            let (path, title) = materialize_markdown_arg(
                data_dir,
                args.get("path").and_then(Value::as_str),
                args.get("content").and_then(Value::as_str),
                args.get("title").and_then(Value::as_str),
            )?;
            let focus = args.get("focus").and_then(Value::as_bool).unwrap_or(true);
            send_bridge_command(
                &conn,
                &json!({ "cmd": "open", "path": path, "focus": focus }),
                true,
                Some(&path),
            );
            Ok(json!({ "opened": true, "path": path, "title": title }))
        }
        "review_plan" => {
            let (path, title) = materialize_markdown_arg(
                data_dir,
                args.get("path").and_then(Value::as_str),
                args.get("content").and_then(Value::as_str),
                args.get("title").and_then(Value::as_str),
            )?;
            let timeout_secs = args
                .get("timeout_seconds")
                .and_then(Value::as_u64)
                .unwrap_or(180)
                .clamp(10, 600);

            let session = app_repo::create_review_session(&conn, &path, &title)
                .map_err(|e| e.to_string())?;

            send_bridge_command(
                &conn,
                &json!({
                    "cmd": "review",
                    "reviewId": session.id,
                    "path": path,
                    "title": title,
                }),
                true,
                Some(&path),
            );

            let deadline = Instant::now() + Duration::from_secs(timeout_secs);
            while Instant::now() < deadline {
                if let Some(current) =
                    app_repo::get_review_session(&conn, &session.id).map_err(|e| e.to_string())?
                {
                    if current.status != "pending" {
                        let comments = app_repo::list_review_comments(&conn, &path)
                            .map_err(|e| e.to_string())?;
                        let formatted = format_comments_prompt(&path, &comments);
                        return Ok(json!({
                            "reviewId": current.id,
                            "status": current.status,
                            "path": path,
                            "summaryNote": current.summary_note,
                            "userEdited": current.user_edited,
                            "comments": comments,
                            "formattedPrompt": formatted,
                        }));
                    }
                }
                thread::sleep(Duration::from_millis(350));
            }

            let comments =
                app_repo::list_review_comments(&conn, &path).map_err(|e| e.to_string())?;
            Ok(json!({
                "reviewId": session.id,
                "status": "timeout_pending",
                "path": path,
                "message": "User has not finished reviewing yet. Call get_review_status with this reviewId to check again.",
                "comments": comments,
            }))
        }
        "get_review_status" => {
            let review_id = args
                .get("review_id")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing review_id".to_string())?;
            let current = app_repo::get_review_session(&conn, review_id)
                .map_err(|e| e.to_string())?
                .ok_or_else(|| format!("Review session not found: {}", review_id))?;
            let comments = app_repo::list_review_comments(&conn, &current.file_path)
                .map_err(|e| e.to_string())?;
            let formatted = format_comments_prompt(&current.file_path, &comments);
            Ok(json!({
                "reviewId": current.id,
                "status": current.status,
                "path": current.file_path,
                "summaryNote": current.summary_note,
                "userEdited": current.user_edited,
                "comments": comments,
                "formattedPrompt": formatted,
            }))
        }
        "get_active_document" => {
            let active_path = app_repo::get_runtime_value(&conn, "active_tab_path");
            let tabs = app_repo::list_open_tabs(&conn).map_err(|e| e.to_string())?;
            let note_count = if let Some(ref p) = active_path {
                app_repo::list_review_comments(&conn, p)
                    .map(|c| c.len())
                    .unwrap_or(0)
            } else {
                0
            };
            Ok(json!({
                "activePath": active_path,
                "reviewNotesCount": note_count,
                "openTabs": tabs.into_iter().map(|t| t.file_path).collect::<Vec<_>>(),
            }))
        }
        "get_review_notes" => {
            let path = args
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing path".to_string())?;
            let comments = app_repo::list_review_comments(&conn, path).map_err(|e| e.to_string())?;
            let formatted = format_comments_prompt(path, &comments);
            Ok(json!({
                "path": path,
                "count": comments.len(),
                "comments": comments,
                "formattedPrompt": formatted,
            }))
        }
        "clear_review_notes" => {
            let path = args
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing path".to_string())?;
            app_repo::clear_review_comments(&conn, path).map_err(|e| e.to_string())?;
            Ok(json!({ "cleared": true, "path": path }))
        }
        "show_diff" => {
            let path = args
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing path".to_string())?;
            let before_content = args.get("before_content").and_then(Value::as_str);
            send_bridge_command(
                &conn,
                &json!({ "cmd": "diff", "path": path, "beforeContent": before_content }),
                true,
                Some(path),
            );
            Ok(json!({ "diffOpened": true, "path": path }))
        }
        _ => Err(format!("Unknown tool: {}", name)),
    }
}

pub fn run_mcp_stdio() {
    let data_dir = resolve_data_dir();
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line_res in stdin.lock().lines() {
        let Ok(line) = line_res else {
            break;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let id = req.get("id").cloned();
        let method = req.get("method").and_then(Value::as_str).unwrap_or("");

        // Notifications have no id and expect no response
        if id.is_none() {
            continue;
        }
        let req_id = id.unwrap();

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
                        "name": "august-md",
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
                "result": tools_schema()
            }),
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or(Value::Null);
                let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let tool_args = params.get("arguments").cloned().unwrap_or(json!({}));

                match handle_tool_call(&data_dir, tool_name, &tool_args) {
                    Ok(payload) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "content": [
                                {
                                    "type": "text",
                                    "text": serde_json::to_string_pretty(&payload).unwrap_or_default()
                                }
                            ]
                        }
                    }),
                    Err(err) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "isError": true,
                            "content": [
                                {
                                    "type": "text",
                                    "text": err
                                }
                            ]
                        }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "error": {
                    "code": -32601,
                    "message": format!("Method not found: {}", method)
                }
            }),
        };

        let out_line = serde_json::to_string(&response).unwrap_or_default();
        let _ = writeln!(stdout, "{}", out_line);
        let _ = stdout.flush();
    }
}
