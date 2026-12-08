use std::fs;
use std::path::PathBuf;

use rusqlite::Connection;

use crate::error::AppResult;

pub fn get_default_data_dir() -> PathBuf {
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

pub fn pointer_file_path() -> PathBuf {
    get_default_data_dir().join("storage_location.txt")
}

pub fn resolve_data_dir() -> PathBuf {
    let ptr = pointer_file_path();
    if let Ok(raw) = fs::read_to_string(&ptr) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    get_default_data_dir()
}

pub fn set_custom_data_dir(new_dir: Option<&str>) -> AppResult<PathBuf> {
    let default_dir = get_default_data_dir();
    fs::create_dir_all(&default_dir)?;
    let ptr = pointer_file_path();

    match new_dir {
        Some(dir) if !dir.trim().is_empty() => {
            let target = PathBuf::from(dir.trim());
            fs::create_dir_all(&target)?;
            fs::write(&ptr, dir.trim().as_bytes())?;
            Ok(target)
        }
        _ => {
            if ptr.exists() {
                let _ = fs::remove_file(&ptr);
            }
            Ok(default_dir)
        }
    }
}

pub fn open_connection(data_dir: &PathBuf) -> AppResult<Connection> {
    fs::create_dir_all(data_dir)?;
    let db_path = data_dir.join("august_md.db");
    let conn = Connection::open(db_path)?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA foreign_keys = ON;
        ",
    )?;
    Ok(conn)
}
