use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::document::OpenedDocument;

const LIMIT: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentFile {
    pub path: String,
    pub name: String,
    pub format: String,
    pub size: u64,
    pub opened_at: u64,
}

pub fn load(app: &AppHandle) -> Vec<RecentFile> {
    let Some(path) = store_path(app) else {
        return Vec::new();
    };
    let Ok(data) = fs::read(&path) else {
        return migrate_legacy(app);
    };
    let Ok(mut entries) = serde_json::from_slice::<Vec<RecentFile>>(&data) else {
        return Vec::new();
    };
    entries.retain(|entry| std::path::Path::new(&entry.path).is_file());
    entries.truncate(LIMIT);
    entries
}

pub fn record(app: &AppHandle, document: &OpenedDocument) -> Result<(), String> {
    let Some(path) = store_path(app) else {
        return Ok(());
    };
    let mut entries = load(app);
    entries.retain(|entry| !entry.path.eq_ignore_ascii_case(&document.path));
    entries.insert(
        0,
        RecentFile {
            path: document.path.clone(),
            name: document.name.clone(),
            format: document.format.clone(),
            size: document.size,
            opened_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs())
                .unwrap_or_default(),
        },
    );
    entries.truncate(LIMIT);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let data = serde_json::to_vec_pretty(&entries).map_err(|error| error.to_string())?;
    fs::write(path, data).map_err(|error| error.to_string())
}

pub fn clear(app: &AppHandle) {
    if let Some(path) = store_path(app) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, b"[]");
    }
}

fn store_path(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_config_dir().ok()?;
    Some(dir.join("recent.json"))
}

fn migrate_legacy(app: &AppHandle) -> Vec<RecentFile> {
    let Some(dir) = app.path().app_config_dir().ok() else {
        return Vec::new();
    };
    let Some(parent) = dir.parent() else {
        return Vec::new();
    };
    let legacy = parent.join("PageDock").join("recent.json");
    let Ok(data) = fs::read(legacy) else {
        return Vec::new();
    };
    #[derive(Deserialize)]
    struct Legacy {
        path: String,
        name: String,
        time: u64,
    }
    let Ok(entries) = serde_json::from_slice::<Vec<Legacy>>(&data) else {
        return Vec::new();
    };
    entries
        .into_iter()
        .filter(|entry| std::path::Path::new(&entry.path).is_file())
        .map(|entry| {
            let format = std::path::Path::new(&entry.path)
                .extension()
                .and_then(|value| value.to_str())
                .map(|value| match value.to_ascii_lowercase().as_str() {
                    "ofd" => "OFD",
                    "pdf" => "PDF",
                    _ => "CAJ",
                })
                .unwrap_or("PDF")
                .to_string();
            RecentFile {
                path: entry.path,
                name: entry.name,
                format,
                size: 0,
                opened_at: entry.time,
            }
        })
        .take(LIMIT)
        .collect()
}
