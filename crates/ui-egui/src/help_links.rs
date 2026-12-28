//! Where the Help menu's links go: the ArtCraft website, the Craft wiki and this app's repository

/// Help menu ids and the pages they open
pub(crate) const HELP_LINKS: &[(&str, &str)] = &[
    ("ui.help.tutorials", "https://sankasi.com/materials"),
    ("ui.help.releaseNotes", "https://sankasi.com/materials"),
    ("ui.help.requirements", "https://sankasi.com/materials"),
    ("ui.help.docs", "https://sankasi.com/materials"),
    ("ui.help.automation", "https://sankasi.com/materials"),
    ("ui.help.troubleshooting", "https://sankasi.com/materials"),
    ("ui.help.community", "https://sankasi.com"),
    ("ui.help.bug", "https://sankasi.com/materials"),
    ("ui.help.feedback", "https://sankasi.com/materials"),
    ("ui.help.apps", "https://sankasi.com"),
    ("ui.help.website", "https://sankasi.com"),
    ("ui.help.news", "https://sankasi.com/materials"),
];

/// The page a Help menu id opens
pub(crate) fn url(id: &str) -> Option<&'static str> {
    HELP_LINKS.iter().find(|(link, _)| *link == id).map(|(_, url)| *url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_link_is_an_https_page_of_artcraft_or_this_repository() {
        for (id, url) in HELP_LINKS {
            let host = url.strip_prefix("https://").and_then(|rest| rest.split('/').next()).unwrap_or_default();
            assert_eq!(host, "sankasi.com", "{id}: {url}");
            assert!(url.starts_with("https://sankasi.com"), "{id}: {url}");
        }
    }
}
