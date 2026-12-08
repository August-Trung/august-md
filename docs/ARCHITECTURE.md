# August Md — Architecture

## 1. System Overview
August Md uses a strict separation between **Rust Native Backend** (file I/O, directory traversal, full-text search, file watching, SQLite persistence, single-instance/CLI handling) and **Vue 3 Frontend** (state management, progressive Markdown rendering, reading UI).

```
┌──────────────────────────────────────────────────────────┐
│                   Vue 3 + Vuetify 3 UI                   │
│  Tabs │ Workspace Tree │ Reading Canvas │ TOC & Search   │
│  Pinia Stores (uiStore, workspaceStore, readerStore)     │
└───────────────────────────┬──────────────────────────────┘
                            │ Tauri IPC (invoke / events)
┌───────────────────────────▼──────────────────────────────┐
│                    Rust Backend (Tauri 2)                │
│  commands/ -> services/ -> db/ (SQLite Mutex<Connection>)│
│  fs_service (read, tree, search) │ watcher (notify)      │
└──────────────────────────────────────────────────────────┘
```

## 2. SQLite Schema (`august_md.db`)
Single `Mutex<Connection>` managed in `AppState`:

```sql
CREATE TABLE IF NOT EXISTS workspaces (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    root_path TEXT NOT NULL UNIQUE,
    is_pinned INTEGER NOT NULL DEFAULT 0,
    last_opened_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS recent_files (
    id TEXT PRIMARY KEY,
    file_path TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    is_pinned INTEGER NOT NULL DEFAULT 0,
    last_scroll_y REAL NOT NULL DEFAULT 0,
    last_opened_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS open_tabs (
    id TEXT PRIMARY KEY,
    file_path TEXT NOT NULL UNIQUE,
    tab_order INTEGER NOT NULL,
    scroll_y REAL NOT NULL DEFAULT 0,
    is_active INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
```

## 3. Tauri IPC Contract
- **File & Workspace Commands:**
  - `read_markdown_file(path: String) -> MarkdownFilePayload` (content, fileName, path, sizeBytes, modifiedAt, lineCount)
  - `scan_workspace_tree(rootPath: String) -> Vec<TreeNode>`
  - `search_workspace(rootPath: String, query: String, maxResults: Option<usize>) -> Vec<SearchFileResult>`
  - `export_html_file(path: String, htmlContent: String) -> ()`
  - `watch_paths(paths: Vec<String>) -> ()`
- **Persistence Commands:**
  - `get_app_bootstrap() -> AppBootstrap` (settings, workspaces, recentFiles, openTabs)
  - `save_setting(key: String, value: String) -> ()`
  - `upsert_workspace(rootPath: String) -> WorkspaceRecord`
  - `toggle_workspace_pin(id: String, isPinned: bool) -> ()`
  - `remove_workspace(id: String) -> ()`
  - `record_recent_file(filePath: String, title: String) -> RecentFileRecord`
  - `toggle_recent_pin(id: String, isPinned: bool) -> ()`
  - `remove_recent_file(id: String) -> ()`
  - `sync_open_tabs(tabs: Vec<OpenTabInput>) -> ()`
  - `update_tab_scroll(filePath: String, scrollY: f64) -> ()`
- **Events:**
  - `file-changed` (`{ path: String }`) emitted by Rust `notify` watcher.
  - `open-file-request` (`{ path: String }`) emitted from CLI args / single-instance handler.
