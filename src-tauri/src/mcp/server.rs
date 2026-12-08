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

fn open_db(data_dir: &PathBuf) -> Result<Connection, String> {
    let conn = connection::open_connection(data_dir).map_err(|e| e.to_string())?;
    migrations::run_migrations(&conn).map_err(|e| e.to_string())?;
    Ok(conn)
}

fn send_bridge_command(
    conn: &Connection,
    payload: &Value,
    launch_if_closed: bool,
    file_arg: Option<&str>,
) {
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
        let file_buf = PathBuf::from(&abs);
        let title = title_opt
            .map(ToString::to_string)
            .unwrap_or_else(|| {
                file_buf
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
                "name": "present_markdown",
                "description": "Open a Markdown file or raw Markdown content in August Md. Use mode='read' to display reports/diagrams, mode='review' to wait for user Approve/Feedback, or mode='diff' to highlight changes.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Absolute path to the .md file" },
                        "content": { "type": "string", "description": "Raw Markdown content (optional if path is provided)" },
                        "title": { "type": "string", "description": "Document or review title" },
                        "mode": {
                            "type": "string",
                            "enum": ["read", "review", "diff"],
                            "description": "Display mode: 'read' (default), 'review' (waits for user approval/notes), or 'diff'"
                        },
                        "before_content": { "type": "string", "description": "Optional previous content when mode='diff'" },
                        "timeout_seconds": { "type": "integer", "description": "Max seconds to wait when mode='review' (default 180)" }
                    }
                }
            },
            {
                "name": "get_user_feedback",
                "description": "Get the active document in August Md, all inline review notes for a file, or the status of a review session.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Optional .md file path (defaults to the active tab in August Md)" },
                        "review_id": { "type": "string", "description": "Optional review_id from present_markdown(mode='review')" }
                    }
                }
            },
            {
                "name": "clear_feedback",
                "description": "Clear resolved inline review notes for a Markdown file after addressing them.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Absolute path to the .md file" }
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
        "present_markdown" => {
            let mode = args.get("mode").and_then(Value::as_str).unwrap_or("read");
            let (path, title) = materialize_markdown_arg(
                data_dir,
                args.get("path").and_then(Value::as_str),
                args.get("content").and_then(Value::as_str),
                args.get("title").and_then(Value::as_str),
            )?;

            if mode == "diff" {
                let before_content = args.get("before_content").and_then(Value::as_str);
                send_bridge_command(
                    &conn,
                    &json!({ "cmd": "diff", "path": path, "beforeContent": before_content }),
                    true,
                    Some(&path),
                );
                return Ok(json!({ "opened": true, "mode": "diff", "path": path }));
            }

            if mode == "review" {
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
                    if let Some(current) = app_repo::get_review_session(&conn, &session.id)
                        .map_err(|e| e.to_string())?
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
                return Ok(json!({
                    "reviewId": session.id,
                    "status": "timeout_pending",
                    "path": path,
                    "message": "User is still reviewing. Call get_user_feedback with this reviewId to check again.",
                    "comments": comments,
                }));
            }

            send_bridge_command(
                &conn,
                &json!({ "cmd": "open", "path": path, "focus": true }),
                true,
                Some(&path),
            );
            Ok(json!({ "opened": true, "mode": "read", "path": path, "title": title }))
        }
        "get_user_feedback" => {
            if let Some(review_id) = args.get("review_id").and_then(Value::as_str) {
                let current = app_repo::get_review_session(&conn, review_id)
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| format!("Review session not found: {}", review_id))?;
                let comments = app_repo::list_review_comments(&conn, &current.file_path)
                    .map_err(|e| e.to_string())?;
                let formatted = format_comments_prompt(&current.file_path, &comments);
                return Ok(json!({
                    "reviewId": current.id,
                    "status": current.status,
                    "path": current.file_path,
                    "summaryNote": current.summary_note,
                    "userEdited": current.user_edited,
                    "comments": comments,
                    "formattedPrompt": formatted,
                }));
            }

            let active_path = app_repo::get_runtime_value(&conn, "active_tab_path")
                .filter(|s| !s.is_empty());
            let target_path = args
                .get("path")
                .and_then(Value::as_str)
                .map(ToString::to_string)
                .or_else(|| active_path.clone());

            let comments = if let Some(ref p) = target_path {
                app_repo::list_review_comments(&conn, p).map_err(|e| e.to_string())?
            } else {
                Vec::new()
            };
            let formatted = target_path
                .as_deref()
                .map(|p| format_comments_prompt(p, &comments))
                .unwrap_or_default();
            let tabs = app_repo::list_open_tabs(&conn).map_err(|e| e.to_string())?;

            Ok(json!({
                "activePath": active_path,
                "targetPath": target_path,
                "count": comments.len(),
                "comments": comments,
                "formattedPrompt": formatted,
                "openTabs": tabs.into_iter().map(|t| t.file_path).collect::<Vec<_>>(),
            }))
        }
        "clear_feedback" => {
            let path = args
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing path".to_string())?;
            app_repo::clear_review_comments(&conn, path).map_err(|e| e.to_string())?;
            Ok(json!({ "cleared": true, "path": path }))
        }
        _ => Err(format!("Unknown tool: {}", name)),
    }
}

pub fn run_mcp_stdio() {
    let data_dir = connection::resolve_data_dir();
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
