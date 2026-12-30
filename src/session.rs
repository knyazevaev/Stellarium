use serde::{Deserialize, Serialize};
use std::{fs, io, time::SystemTime};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionState {
    pub tabs: Vec<String>,
    pub active_tab: usize,
}

impl Default for SessionState {
    fn default() -> Self {
        Self { tabs: vec!["https://www.google.com".into()], active_tab: 0 }
    }
}

fn path() -> io::Result<std::path::PathBuf> {
    let dirs = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Не удалось определить папку сессии"))?;
    Ok(dirs.data_local_dir().join("session.json"))
}

pub fn load() -> SessionState {
    let Ok(path) = path() else { return SessionState::default() };
    let mut state = fs::read(path).ok()
        .and_then(|bytes| serde_json::from_slice::<SessionState>(&bytes).ok())
        .unwrap_or_default();
    state.tabs.retain(|url| (url.starts_with("https://") || url.starts_with("http://")) && url.len() <= 4096);
    state.tabs.truncate(50);
    if state.tabs.is_empty() { state.tabs.push("https://www.google.com".into()); }
    state.active_tab = state.active_tab.min(state.tabs.len() - 1);
    state
}

pub fn save(tabs: &[String], active_tab: usize) -> io::Result<()> {
    let dirs = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Не удалось определить папку сессии"))?;
    fs::create_dir_all(dirs.data_local_dir())?;
    let state = SessionState { tabs: tabs.iter().take(50).cloned().collect(), active_tab };
    let bytes = serde_json::to_vec_pretty(&state)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    fs::write(dirs.data_local_dir().join("session.json"), bytes)
}
