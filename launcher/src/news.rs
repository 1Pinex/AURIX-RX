//! What each version brought, for the red marks (AURIX 0.4.7): after an update, the pages with
//! something the player has not seen yet carry its count in the rail, and the option itself a
//! "new" tag. Seen once it was on the screen for a moment ([`SEEN_AFTER_S`]).
//!
//! Two hidden choices of `launcher.ini` keep it: `news_from`, the version the player came from
//! (everything newer is new), and `news_seen`, the keys already seen.

use crate::settings::Settings;
use crate::update::version_of;

/// Something a version brought: the page it is on (a page's id), the key of its row, the text
/// key of its line in the list on the Play page.
pub struct Item {
    pub version: &'static str,
    pub page: &'static str,
    pub key: &'static str,
    pub line: &'static str,
}

/// The newest first. A new version adds its lines here; nothing else is needed.
pub const ITEMS: &[Item] = &[
    Item { version: "0.4.7", page: "advanced", key: "shaders", line: "nw_shaders" },
    Item { version: "0.4.7", page: "upscaling", key: "upscaler", line: "nw_upscaler" },
    Item { version: "0.4.7", page: "upscaling", key: "frame_generation", line: "nw_framegen" },
    Item { version: "0.4.7", page: "tools", key: "ui_language", line: "nw_languages" },
    Item { version: "0.4.7", page: "tools", key: "parts", line: "nw_parts" },
];

/// How long a row is on the screen before it counts as seen.
pub const SEEN_AFTER_S: f64 = 1.5;

/// The version a folder without `news_from` came from: the last one that did not keep it.
const BEFORE: &str = "0.4.6";

/// At the start: a new folder has nothing new (all of it is); one updated from an older version
/// has what came after it.
pub fn begin(s: &mut Settings, first_open: bool, mine: &str) {
    if s.get("news_from").is_empty() {
        s.set("news_from", if first_open { mine } else { BEFORE });
    }
    settle(s, mine);
}

/// What the player has not seen yet.
pub fn fresh(s: &Settings) -> Vec<&'static Item> {
    let from = version_of(s.get("news_from")).unwrap_or((0, 0, 0));
    let seen: Vec<&str> = s.get("news_seen").split(',').collect();
    ITEMS.iter().filter(|i| version_of(i.version).is_some_and(|v| v > from) && !seen.contains(&i.key)).collect()
}

pub fn is_fresh(s: &Settings, key: &str) -> bool {
    fresh(s).iter().any(|i| i.key == key)
}

/// `key` was seen; once nothing is left, the whole version is.
pub fn mark(s: &mut Settings, key: &str, mine: &str) {
    if !is_fresh(s, key) {
        return;
    }
    let mut seen = s.get("news_seen").to_owned();
    if !seen.is_empty() {
        seen.push(',');
    }
    seen.push_str(key);
    s.set("news_seen", seen);
    settle(s, mine);
}

/// Everything seen at once.
pub fn mark_all(s: &mut Settings, mine: &str) {
    s.set("news_from", mine);
    s.set("news_seen", "");
}

fn settle(s: &mut Settings, mine: &str) {
    if fresh(s).is_empty() {
        mark_all(s, mine);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_folder_has_no_news_and_an_updated_one_has_them_until_seen() {
        let mut s = Settings::default();
        begin(&mut s, true, "0.4.7");
        assert!(fresh(&s).is_empty());

        let mut s = Settings::default();
        begin(&mut s, false, "0.4.7");
        let n = fresh(&s).len();
        assert_eq!(n, ITEMS.iter().filter(|i| version_of(i.version) > version_of(BEFORE)).count());
        mark(&mut s, ITEMS[0].key, "0.4.7");
        assert_eq!(fresh(&s).len(), n - 1);
        assert!(!is_fresh(&s, ITEMS[0].key));
        for i in ITEMS {
            mark(&mut s, i.key, "0.4.7");
        }
        assert!(fresh(&s).is_empty());
        assert_eq!((s.get("news_from"), s.get("news_seen")), ("0.4.7", ""));
    }

    #[test]
    fn no_item_is_of_a_later_version_than_this_one() {
        let mine = version_of(crate::paths::AURIX_VERSION);
        assert!(ITEMS.iter().all(|i| version_of(i.version) <= mine));
    }
}
