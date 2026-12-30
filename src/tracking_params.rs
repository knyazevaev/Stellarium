use url::Url;

/// Remove common advertising/click attribution parameters from a URL.
/// This is opt-in and only applied to URLs entered through the browser address bar.
pub fn clean(input: &str) -> String {
    let Ok(mut url) = Url::parse(input) else { return input.to_string() };
    let tracking_keys = ["gclid", "dclid", "fbclid", "msclkid", "yclid", "igshid", "mc_cid", "mc_eid"];
    let kept: Vec<(String, String)> = url.query_pairs()
        .filter(|(key, _)| {
            let lower = key.to_ascii_lowercase();
            !lower.starts_with("utm_") && !tracking_keys.iter().any(|known| lower == *known)
        })
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    url.set_query(None);
    if !kept.is_empty() { url.query_pairs_mut().extend_pairs(kept); }
    url.to_string()
}
