use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::error::AppResult;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileChangedEvent {
    pub path: String,
}

pub struct WatcherManager {
    watcher: Option<RecommendedWatcher>,
    watched_paths: HashSet<PathBuf>,
}

impl WatcherManager {
    pub fn new(app: AppHandle) -> AppResult<Self> {
        let (tx, rx) = mpsc::channel::<notify::Result<Event>>();

        let watcher = notify::recommended_watcher(move |res| {
            let _ = tx.send(res);
        })?;

        thread::spawn(move || {
            let mut last_emitted: std::collections::HashMap<PathBuf, Instant> =
                std::collections::HashMap::new();

            for res in rx {
                let Ok(event) = res else {
                    continue;
                };
                if !matches!(
                    event.kind,
                    EventKind::Modify(_) | EventKind::Create(_)
                ) {
                    continue;
                }

                let now = Instant::now();
                for path in event.paths {
                    let should_emit = match last_emitted.get(&path) {
                        Some(prev) => now.duration_since(*prev) > Duration::from_millis(180),
                        None => true,
                    };
                    if should_emit {
                        last_emitted.insert(path.clone(), now);
                        let _ = app.emit(
                            "file-changed",
                            FileChangedEvent {
                                path: path.to_string_lossy().to_string(),
                            },
                        );
                    }
                }
            }
        });

        Ok(Self {
            watcher: Some(watcher),
            watched_paths: HashSet::new(),
        })
    }

    pub fn set_watched_files(&mut self, paths: Vec<String>) -> AppResult<()> {
        let Some(watcher) = self.watcher.as_mut() else {
            return Ok(());
        };

        let next_set: HashSet<PathBuf> = paths
            .into_iter()
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .collect();

        for old_path in self.watched_paths.difference(&next_set) {
            let _ = watcher.unwatch(old_path);
        }

        for new_path in next_set.difference(&self.watched_paths) {
            let _ = watcher.watch(new_path, RecursiveMode::NonRecursive);
        }

        self.watched_paths = next_set;
        Ok(())
    }
}
