use std::fs;
use std::path::PathBuf;

use rusqlite::Connection;

use crate::error::AppResult;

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
