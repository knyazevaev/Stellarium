use serde::{Deserialize, Serialize};
use std::{fs, io, time::{SystemTime, UNIX_EPOCH}};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadEntry {
    pub url: String,
    pub path: String,
    pub status: String,
    pub started_at: u64,
    pub completed_at: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DownloadStore { pub items: Vec<DownloadEntry> }

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }
fn path() -> io::Result<std::path::PathBuf> {
    let dirs = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Не удалось определить папку загрузок"))?;
    Ok(dirs.data_local_dir().join("downloads.json"))
}
pub fn load() -> DownloadStore {
    let Ok(path) = path() else { return DownloadStore::default() };
    fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn save(store: &DownloadStore) -> io::Result<()> {
    let path = path()?;
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let bytes = serde_json::to_vec_pretty(store).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, bytes)
}
pub fn started(url: &str, path: &str) -> io::Result<()> {
    let mut store = load();
    store.items.push(DownloadEntry { url: url.into(), path: path.into(), status: "downloading".into(), started_at: now(), completed_at: None });
    store.items.truncate(500);
    save(&store)
}
pub fn finished(url: &str, path: Option<&str>, success: bool) -> io::Result<()> {
    let mut store = load();
    if let Some(item) = store.items.iter_mut().rev().find(|item| item.url == url && item.status == "downloading") {
        if let Some(path) = path { item.path = path.into(); }
        item.status = if success { "completed" } else { "failed" }.into();
        item.completed_at = Some(now());
    }
    save(&store)
}
pub fn clear() -> io::Result<()> {
    let mut store = load();
    store.items.retain(|item| item.status == "downloading");
    save(&store)
}
