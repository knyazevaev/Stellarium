use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabGroup {
    pub name: String,
    pub color: String,
    pub urls: Vec<String>,
}

fn path() -> io::Result<PathBuf> {
    let dirs = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Не удалось определить папку STELARIUM"))?;
    Ok(dirs.data_local_dir().join("tab-groups.json"))
}

pub fn load() -> Vec<TabGroup> {
    let Ok(path) = path() else { return Vec::new() };
    let mut groups = fs::read(path).ok()
        .and_then(|bytes| serde_json::from_slice::<Vec<TabGroup>>(&bytes).ok())
        .unwrap_or_default();
    groups.truncate(20);
    for group in &mut groups {
        let colors = ["#a78bfa", "#78a9ff", "#64c9ad", "#f0a36d", "#e58aaa", "#e5c76b"];
        if !colors.contains(&group.color.as_str()) { group.color = colors[0].to_string(); }
        group.name = group.name.chars().filter(|c| !c.is_control()).take(32).collect();
        group.urls.retain(|url| (url.starts_with("https://") || url.starts_with("http://")) && url.len() <= 4096);
        group.urls.sort();
        group.urls.dedup();
        group.urls.truncate(50);
    }
    groups.retain(|group| !group.name.trim().is_empty());
    groups
}

fn save(groups: &[TabGroup]) -> io::Result<()> {
    let dirs = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Не удалось определить папку STELARIUM"))?;
    fs::create_dir_all(dirs.data_local_dir())?;
    let bytes = serde_json::to_vec_pretty(groups)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    fs::write(dirs.data_local_dir().join("tab-groups.json"), bytes)
}

pub fn create(name: &str, color: &str) -> io::Result<Vec<TabGroup>> {
    let name: String = name.chars().filter(|c| !c.is_control()).take(32).collect();
    if name.trim().is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Название группы пустое"));
    }
    let colors = ["#a78bfa", "#78a9ff", "#64c9ad", "#f0a36d", "#e58aaa", "#e5c76b"];
    let color = if colors.contains(&color) { color } else { colors[0] };
    let mut groups = load();
    if groups.len() >= 20 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Достигнут лимит групп"));
    }
    if groups.iter().any(|group| group.name.eq_ignore_ascii_case(&name)) {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "Группа с таким названием уже существует"));
    }
    groups.push(TabGroup { name, color: color.to_string(), urls: Vec::new() });
    save(&groups)?;
    Ok(groups)
}

pub fn assign(url: &str, name: Option<&str>) -> io::Result<Vec<TabGroup>> {
    if !(url.starts_with("https://") || url.starts_with("http://")) || url.len() > 4096 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Недопустимый адрес вкладки"));
    }
    let mut groups = load();
    for group in &mut groups { group.urls.retain(|item| item != url); }
    if let Some(name) = name {
        let group = groups.iter_mut().find(|group| group.name == name)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Группа не найдена"))?;
        if group.urls.len() < 50 { group.urls.push(url.to_string()); }
    }
    save(&groups)?;
    Ok(groups)
}

pub fn rename_url(old: &str, new: &str) {
    if old == new || !(new.starts_with("https://") || new.starts_with("http://")) || new.len() > 4096 { return; }
    let mut groups = load();
    let mut changed = false;
    for group in &mut groups {
        if let Some(index) = group.urls.iter().position(|item| item == old) {
            group.urls.remove(index);
            if !group.urls.iter().any(|item| item == new) { group.urls.push(new.to_string()); }
            changed = true;
        }
    }
    if changed { let _ = save(&groups); }
}
