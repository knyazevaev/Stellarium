use std::{fs, io, path::PathBuf};

fn path() -> io::Result<PathBuf> {
    let dirs = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Не удалось определить папку STELARIUM"))?;
    Ok(dirs.data_local_dir().join("pinned-tabs.json"))
}

pub fn load() -> Vec<String> {
    let Ok(path) = path() else { return Vec::new() };
    let mut urls = fs::read(path).ok()
        .and_then(|bytes| serde_json::from_slice::<Vec<String>>(&bytes).ok())
        .unwrap_or_default();
    urls.retain(|url| (url.starts_with("https://") || url.starts_with("http://")) && url.len() <= 4096);
    urls.sort();
    urls.dedup();
    urls.truncate(30);
    urls
}

pub fn set(url: &str, pinned: bool) -> io::Result<Vec<String>> {
    if !(url.starts_with("https://") || url.starts_with("http://")) || url.len() > 4096 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Недопустимый адрес вкладки"));
    }
    let mut urls = load();
    if pinned {
        if !urls.iter().any(|item| item == url) && urls.len() < 30 { urls.push(url.to_string()); }
    } else {
        urls.retain(|item| item != url);
    }
    let dirs = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Не удалось определить папку STELARIUM"))?;
    fs::create_dir_all(dirs.data_local_dir())?;
    fs::write(dirs.data_local_dir().join("pinned-tabs.json"), serde_json::to_vec_pretty(&urls)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?)?;
    Ok(urls)
}

pub fn rename_url(old: &str, new: &str) {
    if old == new || !(new.starts_with("https://") || new.starts_with("http://")) || new.len() > 4096 { return; }
    let mut urls = load();
    if let Some(index) = urls.iter().position(|item| item == old) {
        urls.remove(index);
        if !urls.iter().any(|item| item == new) { urls.push(new.to_string()); }
        if let Some(dirs) = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM") {
            let _ = fs::create_dir_all(dirs.data_local_dir());
            if let Ok(bytes) = serde_json::to_vec_pretty(&urls) { let _ = fs::write(dirs.data_local_dir().join("pinned-tabs.json"), bytes); }
        }
    }
}
