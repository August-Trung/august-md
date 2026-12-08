use rusqlite::Connection;

use crate::error::AppResult;

pub fn run_migrations(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER PRIMARY KEY
        );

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

        CREATE TABLE IF NOT EXISTS review_comments (
            id TEXT PRIMARY KEY,
            file_path TEXT NOT NULL,
            heading_text TEXT NOT NULL DEFAULT '',
            selected_text TEXT NOT NULL,
            tag TEXT NOT NULL DEFAULT 'FIX',
            comment_text TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS review_sessions (
            id TEXT PRIMARY KEY,
            file_path TEXT NOT NULL,
            title TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'pending',
            summary_note TEXT NOT NULL DEFAULT '',
            user_edited INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS app_runtime (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        ",
    )?;

    let current_version: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_version",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    if current_version < 1 {
        conn.execute("INSERT OR IGNORE INTO schema_version (version) VALUES (1)", [])?;
    }

    Ok(())
}
