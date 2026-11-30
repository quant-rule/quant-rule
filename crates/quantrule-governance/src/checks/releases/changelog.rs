//! Changelog release headings and dates.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::tags::is_date;

pub(super) fn changelog_releases(root: &Path) -> BTreeMap<String, String> {
    let Ok(text) = fs::read_to_string(root.join("CHANGELOG.md")) else {
        return BTreeMap::new();
    };
    text.lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("## [")?;
            let close = rest.find(']')?;
            let version = &rest[..close];
            let date = rest[close + 1..].strip_prefix(" - ")?.trim();
            is_date(date).then(|| (version.to_owned(), date.to_owned()))
        })
        .collect()
}
