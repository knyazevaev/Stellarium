use serde::{Deserialize, Serialize};
use std::{fs, io, time::{SystemTime, UNIX_EPOCH}};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry { pub url: String, pub visited_at: u64 }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark { pub url: String, pub title: String, pub created_at: u64 }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BrowserData { pub history: Vec<HistoryEntry>, pub bookmarks: Vec<Bookmark> }

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}
fn data_path() -> io::Result<std::path::PathBuf> {
    let project = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Не удалось определить папку данных"))?;
    Ok(project.data_local_dir().join("browser-data.json"))
}
pub fn load() -> BrowserData {
    let Ok(path) = data_path() else { return BrowserData::default() };
    fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn save(data: &BrowserData) -> io::Result<()> {
    let path = data_path()?;
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let bytes = serde_json::to_vec_pretty(data).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, bytes)
}
fn valid_url(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://")) && url.len() <= 4096 && !url.chars().any(char::is_control)
}
pub fn record_visit(url: &str) -> io::Result<()> {
    if !valid_url(url) { return Ok(()); }
    let mut data = load();
    let timestamp = now();
    if let Some(entry) = data.history.iter_mut().rev().find(|e| e.url == url) { entry.visited_at = timestamp; }
    else { data.history.push(HistoryEntry { url: url.into(), visited_at: timestamp }); }
    data.history.sort_by(|a,b| b.visited_at.cmp(&a.visited_at));
    data.history.truncate(5000);
    save(&data)
}
pub fn add_bookmark(url: &str, title: &str) -> io::Result<()> {
    if !valid_url(url) { return Ok(()); }
    let mut data = load();
    if !data.bookmarks.iter().any(|b| b.url == url) {
        let safe: String = title.chars().filter(|c| !c.is_control()).take(160).collect();
        data.bookmarks.push(Bookmark { url: url.into(), title: if safe.trim().is_empty() { url.into() } else { safe }, created_at: now() });
        data.bookmarks.sort_by(|a,b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        save(&data)?;
    }
    Ok(())
}
pub fn remove_bookmark(url: &str) -> io::Result<()> {
    let mut data = load(); data.bookmarks.retain(|b| b.url != url); save(&data)
}
pub fn clear_history() -> io::Result<()> {
    let mut data = load(); data.history.clear(); save(&data)
}
