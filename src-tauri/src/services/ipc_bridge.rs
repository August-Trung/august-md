use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::thread;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::error::AppResult;

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "camelCase")]
enum BridgeCommand {
    Open {
        path: String,
        #[serde(default = "default_true")]
        focus: bool,
    },
    Review {
        #[serde(rename = "reviewId")]
        review_id: String,
        path: String,
        title: String,
    },
    Diff {
        path: String,
        #[serde(rename = "beforeContent")]
        before_content: Option<String>,
    },
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenFilePayload {
    path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ReviewRequestPayload {
    review_id: String,
    path: String,
    title: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DiffRequestPayload {
    path: String,
    before_content: Option<String>,
}

fn focus_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

pub fn start_ipc_bridge(app: AppHandle) -> AppResult<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();

    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let reader = BufReader::new(stream);
            for line in reader.lines().map_while(Result::ok) {
                if line.trim().is_empty() {
                    continue;
                }
                let Ok(cmd) = serde_json::from_str::<BridgeCommand>(&line) else {
                    continue;
                };
                match cmd {
                    BridgeCommand::Open { path, focus } => {
                        if focus {
                            focus_main_window(&app);
                        }
                        let _ = app.emit("open-file-request", OpenFilePayload { path });
                    }
                    BridgeCommand::Review {
                        review_id,
                        path,
                        title,
                    } => {
                        focus_main_window(&app);
                        let _ = app.emit(
                            "review-request",
                            ReviewRequestPayload {
                                review_id,
                                path,
                                title,
                            },
                        );
                    }
                    BridgeCommand::Diff {
                        path,
                        before_content,
                    } => {
                        focus_main_window(&app);
                        let _ = app.emit(
                            "show-diff-request",
                            DiffRequestPayload {
                                path,
                                before_content,
                            },
                        );
                    }
                }
            }
        }
    });

    Ok(port)
}
