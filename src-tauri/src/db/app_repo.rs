use std::collections::HashMap;
use std::path::Path;

use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::workspace::{
    OpenTabInput, OpenTabRecord, RecentFileRecord, ReviewCommentRecord, ReviewSessionRecord,
    WorkspaceRecord,
};

pub fn get_all_settings(conn: &Connection) -> AppResult<HashMap<String, String>> {
    let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;

    let mut map = HashMap::new();
    for row in rows {
        let (k, v) = row?;
        map.insert(k, v);
    }
    Ok(map)
}

pub fn save_setting(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

pub fn list_workspaces(conn: &Connection) -> AppResult<Vec<WorkspaceRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, root_path, is_pinned, last_opened_at
         FROM workspaces
         ORDER BY is_pinned DESC, last_opened_at DESC
         LIMIT 25",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(WorkspaceRecord {
            id: row.get(0)?,
            name: row.get(1)?,
            root_path: row.get(2)?,
            is_pinned: row.get::<_, i64>(3)? != 0,
            last_opened_at: row.get(4)?,
        })
    })?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn upsert_workspace(conn: &Connection, root_path: &str) -> AppResult<WorkspaceRecord> {
    let now = Utc::now().to_rfc3339();
    let trimmed = root_path.trim_end_matches(['\\', '/']);
    let name = Path::new(root_path)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(if trimmed.is_empty() { root_path } else { trimmed })
        .to_string();

    let existing_id: Option<String> = conn
        .query_row(
            "SELECT id FROM workspaces WHERE root_path = ?1",
            params![root_path],
            |row| row.get(0),
        )
        .ok();

    let id = existing_id.unwrap_or_else(|| Uuid::new_v4().to_string());

    conn.execute(
        "INSERT INTO workspaces (id, name, root_path, is_pinned, last_opened_at)
         VALUES (?1, ?2, ?3, 0, ?4)
         ON CONFLICT(root_path) DO UPDATE SET
           name = excluded.name,
           last_opened_at = excluded.last_opened_at",
        params![id, name, root_path, now],
    )?;

    let record = conn.query_row(
        "SELECT id, name, root_path, is_pinned, last_opened_at FROM workspaces WHERE root_path = ?1",
        params![root_path],
        |row| {
            Ok(WorkspaceRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                root_path: row.get(2)?,
                is_pinned: row.get::<_, i64>(3)? != 0,
                last_opened_at: row.get(4)?,
            })
        },
    )?;

    Ok(record)
}

pub fn toggle_workspace_pin(conn: &Connection, id: &str, is_pinned: bool) -> AppResult<()> {
    conn.execute(
        "UPDATE workspaces SET is_pinned = ?1 WHERE id = ?2",
        params![if is_pinned { 1 } else { 0 }, id],
    )?;
    Ok(())
}

pub fn remove_workspace(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM workspaces WHERE id = ?1 OR lower(root_path) = lower(?1)",
        params![id],
    )?;
    Ok(())
}

pub fn list_recent_files(conn: &Connection) -> AppResult<Vec<RecentFileRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, file_path, title, is_pinned, last_scroll_y, last_opened_at
         FROM recent_files
         ORDER BY is_pinned DESC, last_opened_at DESC
         LIMIT 50",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(RecentFileRecord {
            id: row.get(0)?,
            file_path: row.get(1)?,
            title: row.get(2)?,
            is_pinned: row.get::<_, i64>(3)? != 0,
            last_scroll_y: row.get(4)?,
            last_opened_at: row.get(5)?,
        })
    })?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn record_recent_file(
    conn: &Connection,
    file_path: &str,
    title: &str,
) -> AppResult<RecentFileRecord> {
    let now = Utc::now().to_rfc3339();
    let existing_id: Option<String> = conn
        .query_row(
            "SELECT id FROM recent_files WHERE file_path = ?1",
            params![file_path],
            |row| row.get(0),
        )
        .ok();

    let id = existing_id.unwrap_or_else(|| Uuid::new_v4().to_string());

    conn.execute(
        "INSERT INTO recent_files (id, file_path, title, is_pinned, last_scroll_y, last_opened_at)
         VALUES (?1, ?2, ?3, 0, 0, ?4)
         ON CONFLICT(file_path) DO UPDATE SET
           title = excluded.title,
           last_opened_at = excluded.last_opened_at",
        params![id, file_path, title, now],
    )?;

    let record = conn.query_row(
        "SELECT id, file_path, title, is_pinned, last_scroll_y, last_opened_at
         FROM recent_files WHERE file_path = ?1",
        params![file_path],
        |row| {
            Ok(RecentFileRecord {
                id: row.get(0)?,
                file_path: row.get(1)?,
                title: row.get(2)?,
                is_pinned: row.get::<_, i64>(3)? != 0,
                last_scroll_y: row.get(4)?,
                last_opened_at: row.get(5)?,
            })
        },
    )?;

    Ok(record)
}

pub fn toggle_recent_pin(conn: &Connection, id: &str, is_pinned: bool) -> AppResult<()> {
    conn.execute(
        "UPDATE recent_files SET is_pinned = ?1 WHERE id = ?2",
        params![if is_pinned { 1 } else { 0 }, id],
    )?;
    Ok(())
}

pub fn remove_recent_file(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM recent_files WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn list_open_tabs(conn: &Connection) -> AppResult<Vec<OpenTabRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, file_path, tab_order, scroll_y, is_active
         FROM open_tabs
         ORDER BY tab_order ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(OpenTabRecord {
            id: row.get(0)?,
            file_path: row.get(1)?,
            tab_order: row.get(2)?,
            scroll_y: row.get(3)?,
            is_active: row.get::<_, i64>(4)? != 0,
        })
    })?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn sync_open_tabs(conn: &mut Connection, tabs: &[OpenTabInput]) -> AppResult<()> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM open_tabs", [])?;
    {
        let mut stmt = tx.prepare(
            "INSERT INTO open_tabs (id, file_path, tab_order, scroll_y, is_active)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for tab in tabs {
            stmt.execute(params![
                tab.id,
                tab.file_path,
                tab.tab_order,
                tab.scroll_y,
                if tab.is_active { 1 } else { 0 }
            ])?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn update_tab_scroll(conn: &Connection, file_path: &str, scroll_y: f64) -> AppResult<()> {
    conn.execute(
        "UPDATE open_tabs SET scroll_y = ?1 WHERE file_path = ?2",
        params![scroll_y, file_path],
    )?;
    conn.execute(
        "UPDATE recent_files SET last_scroll_y = ?1 WHERE file_path = ?2",
        params![scroll_y, file_path],
    )?;
    Ok(())
}

pub fn list_review_comments(
    conn: &Connection,
    file_path: &str,
) -> AppResult<Vec<ReviewCommentRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, file_path, heading_text, selected_text, tag, comment_text, created_at
         FROM review_comments
         WHERE lower(file_path) = lower(?1)
         ORDER BY created_at ASC",
    )?;
    let rows = stmt.query_map(params![file_path], |row| {
        Ok(ReviewCommentRecord {
            id: row.get(0)?,
            file_path: row.get(1)?,
            heading_text: row.get(2)?,
            selected_text: row.get(3)?,
            tag: row.get(4)?,
            comment_text: row.get(5)?,
            created_at: row.get(6)?,
        })
    })?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn add_review_comment(
    conn: &Connection,
    file_path: &str,
    heading_text: &str,
    selected_text: &str,
    tag: &str,
    comment_text: &str,
) -> AppResult<ReviewCommentRecord> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO review_comments (id, file_path, heading_text, selected_text, tag, comment_text, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![id, file_path, heading_text, selected_text, tag, comment_text, now],
    )?;

    Ok(ReviewCommentRecord {
        id,
        file_path: file_path.to_string(),
        heading_text: heading_text.to_string(),
        selected_text: selected_text.to_string(),
        tag: tag.to_string(),
        comment_text: comment_text.to_string(),
        created_at: now,
    })
}

pub fn delete_review_comment(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM review_comments WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn clear_review_comments(conn: &Connection, file_path: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM review_comments WHERE lower(file_path) = lower(?1)",
        params![file_path],
    )?;
    Ok(())
}

pub fn set_runtime_value(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO app_runtime (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

pub fn get_runtime_value(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row(
        "SELECT value FROM app_runtime WHERE key = ?1",
        params![key],
        |row| row.get(0),
    )
    .ok()
}

pub fn create_review_session(
    conn: &Connection,
    file_path: &str,
    title: &str,
) -> AppResult<ReviewSessionRecord> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO review_sessions (id, file_path, title, status, summary_note, user_edited, created_at, updated_at)
         VALUES (?1, ?2, ?3, 'pending', '', 0, ?4, ?4)",
        params![id, file_path, title, now],
    )?;
    Ok(ReviewSessionRecord {
        id,
        file_path: file_path.to_string(),
        title: title.to_string(),
        status: "pending".to_string(),
        summary_note: String::new(),
        user_edited: false,
        created_at: now.clone(),
        updated_at: now,
    })
}

pub fn get_review_session(conn: &Connection, id: &str) -> AppResult<Option<ReviewSessionRecord>> {
    let res = conn.query_row(
        "SELECT id, file_path, title, status, summary_note, user_edited, created_at, updated_at
         FROM review_sessions WHERE id = ?1",
        params![id],
        |row| {
            Ok(ReviewSessionRecord {
                id: row.get(0)?,
                file_path: row.get(1)?,
                title: row.get(2)?,
                status: row.get(3)?,
                summary_note: row.get(4)?,
                user_edited: row.get::<_, i64>(5)? != 0,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        },
    );
    match res {
        Ok(rec) => Ok(Some(rec)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn update_review_session(
    conn: &Connection,
    id: &str,
    status: &str,
    summary_note: &str,
    user_edited: bool,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE review_sessions
         SET status = ?1, summary_note = ?2, user_edited = ?3, updated_at = ?4
         WHERE id = ?5",
        params![status, summary_note, if user_edited { 1 } else { 0 }, now, id],
    )?;
    Ok(())
}
