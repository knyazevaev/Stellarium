//! Persistent per-site page zoom, adapted from Axiom's site zoom storage.
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::PathBuf};
use url::Url;

const MAX_SITES: usize = 500;
const MIN_ZOOM: f64 = 0.25;
const MAX_ZOOM: f64 = 5.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SiteZoom {
    entries: BTreeMap<String, f64>,
}

impl SiteZoom {
    pub fn load() -> Self {
        let Some(path) = path() else { return Self::default() };
        let Ok(bytes) = fs::read(path) else { return Self::default() };
        if bytes.len() > 128 * 1024 { return Self::default(); }
        let Ok(mut value) = serde_json::from_slice::<Self>(&bytes) else { return Self::default() };
        value.entries.retain(|host, zoom| valid_host(host) && valid_zoom(*zoom) && (*zoom - 1.0).abs() > 0.001);
        while value.entries.len() > MAX_SITES {
            if let Some(key) = value.entries.keys().next().cloned() {
                value.entries.remove(&key);
            }
        }
        value
    }

    pub fn get(&self, url: &str) -> f64 {
        site_host(url).and_then(|host| self.entries.get(&host).copied()).unwrap_or(1.0)
    }

    pub fn set(&mut self, url: &str, zoom: f64) -> bool {
        let Some(host) = site_host(url) else { return false };
        if !valid_zoom(zoom) { return false; }
        if (self.entries.get(&host).copied().unwrap_or(1.0) - zoom).abs() <= 0.001 {
            return false;
        }
        if (zoom - 1.0).abs() <= 0.001 {
            self.entries.remove(&host);
        } else {
            self.entries.insert(host, zoom);
            while self.entries.len() > MAX_SITES {
                if let Some(key) = self.entries.keys().next().cloned() {
                    self.entries.remove(&key);
                }
            }
        }
        true
    }

    pub fn save(&self) -> io::Result<()> {
        let path = path().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "profile directory unavailable"))?;
        let parent = path.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid zoom path"))?;
        fs::create_dir_all(parent)?;
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        fs::write(path, bytes)
    }
}

fn path() -> Option<PathBuf> {
    directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .map(|project| project.data_local_dir().join("site-zoom.json"))
}

fn site_host(value: &str) -> Option<String> {
    let url = Url::parse(value).ok()?;
    if !matches!(url.scheme(), "http" | "https") { return None; }
    url.host_str().map(str::to_ascii_lowercase)
}

fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-[]:".contains(&b))
}

fn valid_zoom(zoom: f64) -> bool {
    zoom.is_finite() && (MIN_ZOOM..=MAX_ZOOM).contains(&zoom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_zoom_by_site_and_resets_to_default() {
        let mut zoom = SiteZoom::default();
        assert_eq!(zoom.get("https://example.com/a"), 1.0);
        assert!(zoom.set("https://example.com/a", 1.25));
        assert_eq!(zoom.get("https://example.com/other"), 1.25);
        assert_eq!(zoom.get("https://sub.example.com/"), 1.0);
        assert!(zoom.set("https://example.com", 1.0));
        assert_eq!(zoom.get("https://example.com"), 1.0);
    }

    #[test]
    fn rejects_invalid_urls_and_zoom_values() {
        let mut zoom = SiteZoom::default();
        assert!(!zoom.set("file:///tmp/test", 1.5));
        assert!(!zoom.set("https://example.com", f64::NAN));
        assert!(!zoom.set("https://example.com", 4.0));
        assert_eq!(zoom.get("https://example.com"), 1.0);
    }
}
