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


#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn removes_common_tracking_parameters() {
        let input = "https://example.com/page?utm_source=newsletter&gclid=abc&keep=1#section";
        assert_eq!(clean(input), "https://example.com/page?keep=1#section");
    }

    #[test]
    fn matching_is_case_insensitive() {
        let input = "https://example.com/?UTM_campaign=spring&FBCLID=xyz&item=book";
        assert_eq!(clean(input), "https://example.com/?item=book");
    }

    #[test]
    fn preserves_non_tracking_query_parameters() {
        let input = "https://example.com/search?q=rust&page=2";
        assert_eq!(clean(input), input);
    }

    #[test]
    fn leaves_invalid_urls_unchanged() {
        let input = "not a valid absolute URL";
        assert_eq!(clean(input), input);
    }
}
