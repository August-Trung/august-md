use std::path::PathBuf;
use std::sync::Mutex;

use rusqlite::Connection;

use crate::services::watcher_service::WatcherManager;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub data_dir: PathBuf,
    pub watcher: Mutex<WatcherManager>,
}
