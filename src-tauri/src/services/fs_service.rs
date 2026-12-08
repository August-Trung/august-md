use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;

use std::time::UNIX_EPOCH;
use chrono::{DateTime, Utc};
use walkdir::WalkDir;

use crate::error::{AppError, AppResult};
use crate::models::fs::{
    AgentArtifactItem, MarkdownFilePayload, SearchFileResult, SearchMatchLine, TreeNode,
};

const MAX_FILE_BYTES: u64 = 50 * 1024 * 1024;
const IGNORED_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    ".next",
    ".nuxt",
    ".vscode",
    ".idea",
    "__pycache__",
    "$Recycle.Bin",
    "System Volume Information",
    "Windows",
    "Recovery",
    "ProgramData",
    "WinSxS",
];

pub fn is_markdown_file(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "md" | "markdown" | "mdx" | "mkd" | "mdown"
    )
}

pub fn read_markdown_file(path_str: &str) -> AppResult<MarkdownFilePayload> {
    let path = Path::new(path_str);
    if !path.exists() {
        return Err(AppError::NotFound(format!("File not found: {}", path_str)));
    }
    if !path.is_file() {
        return Err(AppError::InvalidPath(format!(
            "Path is not a file: {}",
            path_str
        )));
    }

    let meta = fs::metadata(path)?;
    let size_bytes = meta.len();
    if size_bytes > MAX_FILE_BYTES {
        return Err(AppError::UnsupportedFile(format!(
            "File exceeds 50 MB limit ({} bytes)",
            size_bytes
        )));
    }

    let bytes = fs::read(path)?;
    let content_raw = String::from_utf8(bytes).map_err(|_| {
        AppError::UnsupportedFile("File is not valid UTF-8 text".to_string())
    })?;
    let content = content_raw.strip_prefix('\u{FEFF}').unwrap_or(&content_raw).to_string();
    let line_count = content.lines().count();

    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path_str)
        .to_string();
    let dir_path = path
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    let modified_at = meta
        .modified()
        .ok()
        .map(|t| {
            let dt: DateTime<Utc> = t.into();
            dt.to_rfc3339()
        })
        .unwrap_or_else(|| Utc::now().to_rfc3339());

    Ok(MarkdownFilePayload {
        path: path_str.to_string(),
        file_name,
        dir_path,
        content,
        size_bytes,
        modified_at,
        line_count,
    })
}

pub fn scan_workspace_tree(root_path: &str) -> AppResult<Vec<TreeNode>> {
    let root = Path::new(root_path);
    if !root.exists() || !root.is_dir() {
        return Err(AppError::NotFound(format!(
            "Workspace folder not found: {}",
            root_path
        )));
    }

    let mut visited = 0usize;
    build_dir_children(root, 0, &mut visited)
}

fn build_dir_children(dir: &Path, depth: usize, visited: &mut usize) -> AppResult<Vec<TreeNode>> {
    if depth > 8 || *visited > 20_000 {
        return Ok(Vec::new());
    }

    let entries = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(err) => {
            if depth == 0 {
                return Err(err.into());
            }
            return Ok(Vec::new());
        }
    };
    let mut dirs: Vec<TreeNode> = Vec::new();
    let mut files: Vec<TreeNode> = Vec::new();

    for entry_res in entries {
        *visited += 1;
        if *visited > 20_000 {
            break;
        }
        let Ok(entry) = entry_res else {
            continue;
        };
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };

        if (name.starts_with('.') && name != ".github") || name.starts_with('$') {
            continue;
        }

        let Ok(ft) = entry.file_type() else {
            continue;
        };

        if ft.is_dir() {
            if IGNORED_DIRS.iter().any(|ignored| ignored.eq_ignore_ascii_case(name)) {
                continue;
            }
            let children = build_dir_children(&path, depth + 1, visited)?;
            if !children.is_empty() {
                dirs.push(TreeNode {
                    name: name.to_string(),
                    path: path.to_string_lossy().to_string(),
                    is_dir: true,
                    children,
                });
            }
        } else if ft.is_file() && is_markdown_file(&path) {
            files.push(TreeNode {
                name: name.to_string(),
                path: path.to_string_lossy().to_string(),
                is_dir: false,
                children: Vec::new(),
            });
        }
    }

    dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    dirs.extend(files);
    Ok(dirs)
}

pub fn search_workspace(
    root_path: &str,
    query: &str,
    max_results: usize,
) -> AppResult<Vec<SearchFileResult>> {
    let root = Path::new(root_path);
    if !root.exists() || !root.is_dir() {
        return Err(AppError::NotFound(format!(
            "Workspace folder not found: {}",
            root_path
        )));
    }

    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Ok(Vec::new());
    }

    let mut results: Vec<SearchFileResult> = Vec::new();

    let walker = WalkDir::new(root)
        .max_depth(14)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            if e.file_type().is_dir() {
                if name.starts_with('.') && name != ".github" && e.depth() > 0 {
                    return false;
                }
                return !IGNORED_DIRS.contains(&name.as_ref());
            }
            true
        });

    for entry in walker.flatten() {
        if !entry.file_type().is_file() || !is_markdown_file(entry.path()) {
            continue;
        }

        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.len() > 10 * 1024 * 1024 {
            continue;
        }

        let Ok(file) = fs::File::open(entry.path()) else {
            continue;
        };
        let reader = BufReader::new(file);
        let mut matches = Vec::new();

        for (idx, line_res) in reader.lines().enumerate() {
            let Ok(line) = line_res else {
                continue;
            };
            if line.to_lowercase().contains(&q) {
                let trimmed = line.trim();
                let preview = if trimmed.chars().count() > 160 {
                    format!("{}…", trimmed.chars().take(160).collect::<String>())
                } else {
                    trimmed.to_string()
                };
                matches.push(SearchMatchLine {
                    line_number: idx + 1,
                    line_text: preview,
                });
                if matches.len() >= 15 {
                    break;
                }
            }
        }

        if !matches.is_empty() {
            let file_path = entry.path().to_string_lossy().to_string();
            let file_name = entry
                .path()
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&file_path)
                .to_string();
            let relative_path = entry
                .path()
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| file_name.clone());

            results.push(SearchFileResult {
                file_path,
                file_name,
                relative_path,
                matches,
            });

            if results.len() >= max_results {
                break;
            }
        }
    }

    Ok(results)
}

pub fn export_html_file(path_str: &str, html_content: &str) -> AppResult<()> {
    fs::write(path_str, html_content.as_bytes())?;
    Ok(())
}

pub fn save_markdown_file(path_str: &str, content: &str) -> AppResult<()> {
    fs::write(path_str, content.as_bytes())?;
    Ok(())
}

pub fn scan_agent_artifacts(extra_roots: Vec<String>) -> AppResult<Vec<AgentArtifactItem>> {
    let mut roots: Vec<(String, std::path::PathBuf)> = Vec::new();

    if let Some(home) = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
    {
        roots.push(("Antigravity".to_string(), home.join(".gemini").join("antigravity").join("brain")));
        roots.push(("Claude".to_string(), home.join(".claude")));
        roots.push(("Codex".to_string(), home.join(".codex")));
        roots.push(("Cursor".to_string(), home.join(".cursor")));
    }

    for extra in extra_roots {
        let p = std::path::PathBuf::from(&extra);
        let label = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Workspace")
            .to_string();
        roots.push((label, p));
    }

    let mut items: Vec<AgentArtifactItem> = Vec::new();
    let mut seen_paths = std::collections::HashSet::new();

    for (source, root) in roots {
        if !root.exists() || !root.is_dir() {
            continue;
        }
        let walker = WalkDir::new(&root)
            .max_depth(4)
            .into_iter()
            .filter_entry(|e| {
                let name = e.file_name().to_string_lossy();
                if e.file_type().is_dir() {
                    return !matches!(
                        name.as_ref(),
                        ".system_generated" | ".git" | "node_modules" | "target" | "dist"
                    );
                }
                true
            });

        for entry in walker.flatten() {
            if !entry.file_type().is_file() || !is_markdown_file(entry.path()) {
                continue;
            }
            let path_str = entry.path().to_string_lossy().to_string();
            let key = path_str.to_lowercase();
            if !seen_paths.insert(key) {
                continue;
            }

            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let modified = meta.modified().ok();
            let modified_ms = modified
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            let modified_at = modified
                .map(|t| {
                    let dt: DateTime<Utc> = t.into();
                    dt.to_rfc3339()
                })
                .unwrap_or_else(|| Utc::now().to_rfc3339());

            let file_name = entry
                .path()
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&path_str)
                .to_string();

            items.push(AgentArtifactItem {
                path: path_str,
                file_name,
                source: source.clone(),
                modified_at,
                modified_ms,
                size_bytes: meta.len(),
            });
        }
    }

    items.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms));
    items.truncate(60);
    Ok(items)
}
