use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub theme: String,
    pub accent: String,
    pub engine: String,
    pub setup_done: bool,
    pub last_settings_tab: String,
    pub density: String,
    pub animations: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            accent: "#a78bfa".into(),
            engine: "duckduckgo".into(),
            setup_done: false,
            last_settings_tab: "appearance".into(),
            density: "comfortable".into(),
            animations: true,
        }
    }
}

fn preferences_path() -> io::Result<PathBuf> {
    let project = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Не удалось определить папку настроек"))?;
    Ok(project.config_dir().join("preferences.json"))
}

pub fn load() -> Preferences {
    let Ok(path) = preferences_path() else { return Preferences::default() };
    let mut preferences = fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Preferences>(&bytes).ok())
        .unwrap_or_default();
    if preferences.engine == "google" { preferences.engine = "duckduckgo".into(); }
    preferences
}

pub fn save(preferences: &Preferences) -> io::Result<()> {
    let path = preferences_path()?;
    let parent = path.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Некорректный путь настроек"))?;
    fs::create_dir_all(parent)?;
    let bytes = serde_json::to_vec_pretty(preferences)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    fs::write(path, bytes)
}
