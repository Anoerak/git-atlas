//! What the inbox gathers and what it shows: the mode of the request, the reasons and the places left out of the list, and which threads the
//! count of what needs the user counts. Pure: the window reads the four settings and builds one of these.

use std::collections::BTreeSet;

use crate::notification::Notification;

/// What is asked of GitHub.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InboxMode {
    /// Read and unread, without the ones marked as done: the inbox as github.com shows it.
    #[default]
    NotDone,
    /// Only the unread ones, which is what GitHub answers with no `all` parameter.
    Unread,
    /// GitHub's own filter: threads the user takes part in or is mentioned in, read or not.
    Participating,
}

pub const MODES: [InboxMode; 3] = [InboxMode::NotDone, InboxMode::Unread, InboxMode::Participating];

impl InboxMode {
    pub fn key(self) -> &'static str {
        match self {
            Self::NotDone => "all",
            Self::Unread => "unread",
            Self::Participating => "participating",
        }
    }

    /// A key that is not one of the three is the default: a settings file from another version must not stop the inbox.
    pub fn from_key(text: &str) -> Self {
        MODES.into_iter().find(|mode| mode.key() == text.trim()).unwrap_or_default()
    }

    /// The query of the request. `is_done=false` needs `all=true`, otherwise only unread threads would come back.
    pub fn query(self) -> &'static str {
        match self {
            Self::NotDone => "all=true&is_done=false",
            Self::Unread => "",
            Self::Participating => "all=true&is_done=false&participating=true",
        }
    }
}

/// The reasons of a thread that ask something of the person: what "count only what needs you" counts.
pub const NEEDS_YOU: [&str; 4] = ["review_requested", "mention", "team_mention", "assign"];

const MAX_ENTRIES: usize = 200;
const MAX_NAME: usize = 100;

/// "owner" or "owner/name" in lower case, or none when the text cannot be one. A pasted address of the repository on the web is taken as
/// what it names.
pub fn place_of(text: &str) -> Option<String> {
    let mut text = text.trim().trim_end_matches('/');
    for prefix in ["https://github.com/", "http://github.com/"] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest;
        }
    }
    let text = text.strip_suffix(".git").unwrap_or(text).to_ascii_lowercase();
    let parts: Vec<&str> = text.split('/').collect();
    let fine = |part: &&str| {
        !part.is_empty()
            && part.len() <= MAX_NAME
            && !part.starts_with('.')
            && part.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (matches!(parts.len(), 1 | 2) && parts.iter().all(fine)).then_some(text)
}

fn split(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c == ',' || c.is_whitespace()).filter(|part| !part.is_empty())
}

/// The places of a comma separated text, each valid, once, in the order given.
pub fn places_of(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in split(text) {
        if let Some(place) = place_of(part)
            && !out.contains(&place)
            && out.len() < MAX_ENTRIES
        {
            out.push(place);
        }
    }
    out
}

/// The reasons of a comma separated text: GitHub's are lower case words joined by underscores.
pub fn reasons_of(text: &str) -> BTreeSet<String> {
    split(text)
        .map(str::to_ascii_lowercase)
        .filter(|reason| {
            reason.len() <= 40 && reason.chars().all(|c| c.is_ascii_lowercase() || c == '_') && !reason.starts_with('_')
        })
        .take(MAX_ENTRIES)
        .collect()
}

/// What is saved: the list as one text.
pub fn list_text<S: AsRef<str>>(items: impl IntoIterator<Item = S>) -> String {
    items.into_iter().map(|item| item.as_ref().to_string()).collect::<Vec<_>>().join(",")
}

fn place_matches(place: &str, repo: &str) -> bool {
    let repo = repo.to_ascii_lowercase();
    if place.contains('/') { repo == place } else { repo.split('/').next() == Some(place) }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InboxScope {
    pub mode: InboxMode,
    pub hidden_reasons: BTreeSet<String>,
    pub hidden_places: Vec<String>,
    /// Count only the threads of `NEEDS_YOU`, instead of every unread thread that is shown.
    pub count_own: bool,
}

impl InboxScope {
    pub fn new(mode: &str, hidden_reasons: &str, hidden_places: &str, count_own: bool) -> Self {
        Self {
            mode: InboxMode::from_key(mode),
            hidden_reasons: reasons_of(hidden_reasons),
            hidden_places: places_of(hidden_places),
            count_own,
        }
    }

    pub fn hides(&self, item: &Notification) -> bool {
        self.hidden_reasons.contains(&item.reason)
            || self.hidden_places.iter().any(|place| place_matches(place, &item.repo))
    }

    /// Whether the unread thread is in the count: shown, and with the narrow count on, one that asks something of the person.
    pub fn counts(&self, item: &Notification) -> bool {
        !self.hides(item) && (!self.count_own || NEEDS_YOU.contains(&item.reason.as_str()))
    }

    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn shown(&self, items: &[Notification]) -> Vec<Notification> {
        items.iter().filter(|item| !self.hides(item)).cloned().collect()
    }

    pub fn counted(&self, items: &[Notification]) -> Vec<Notification> {
        items.iter().filter(|item| self.counts(item)).cloned().collect()
    }

    pub fn hidden_count(&self, items: &[Notification]) -> usize {
        items.iter().filter(|item| self.hides(item)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thread(repo: &str, reason: &str) -> Notification {
        Notification {
            id: format!("{repo}:{reason}"),
            unread: true,
            reason: reason.into(),
            updated_at: "2026-12-29T10:00:00Z".into(),
            title: "t".into(),
            subject_type: "Issue".into(),
            repo: repo.into(),
            web_url: "https://github.com/x".into(),
            number: Some(1),
        }
    }

    #[test]
    fn a_mode_has_a_key_that_comes_back_and_a_key_that_is_unknown_is_the_default() {
        for mode in MODES {
            assert_eq!(InboxMode::from_key(mode.key()), mode);
        }
        for odd in ["", "everything", "ALL", "participating,all"] {
            assert_eq!(InboxMode::from_key(odd), InboxMode::NotDone, "{odd:?}");
        }
        assert_eq!(InboxMode::from_key(" unread "), InboxMode::Unread);
        assert_eq!(InboxMode::default().query(), "all=true&is_done=false");
        assert_eq!(InboxMode::Unread.query(), "");
        assert_eq!(InboxMode::Participating.query(), "all=true&is_done=false&participating=true");
    }

    #[test]
    fn a_place_is_an_owner_or_an_owner_and_a_name_in_lower_case_and_nothing_else() {
        assert_eq!(place_of(" Acme "), Some("acme".into()));
        assert_eq!(place_of("Acme/Harbor-API"), Some("acme/harbor-api".into()));
        assert_eq!(place_of("https://github.com/Acme/app.git"), Some("acme/app".into()));
        assert_eq!(place_of("https://github.com/acme/"), Some("acme".into()));
        assert_eq!(place_of("acme/"), Some("acme".into()), "a trailing slash is taken off");
        for odd in [
            "",
            " ",
            "a/b/c",
            "../x",
            "a b",
            "/a",
            ".hidden/x",
            "a\u{e9}",
            "a;b",
            "https://evil.example/a/b",
            &"n".repeat(101),
        ] {
            assert_eq!(place_of(odd), None, "{odd:?}");
        }
    }

    #[test]
    fn lists_are_cleaned_deduplicated_and_kept_in_order() {
        assert_eq!(places_of("Acme, acme/app  ACME\nbad/path/x,, lumen"), ["acme", "acme/app", "lumen"]);
        assert_eq!(list_text(places_of("b,a,b")), "b,a");
        let reasons = reasons_of("Mention, ci_activity bogus! _x review_requested,mention");
        assert_eq!(reasons.into_iter().collect::<Vec<_>>(), ["ci_activity", "mention", "review_requested"]);
        assert!(places_of(&(0..500).map(|n| format!("o{n}")).collect::<Vec<_>>().join(",")).len() <= MAX_ENTRIES);
    }

    #[test]
    fn a_reason_or_a_place_hides_a_thread_and_an_owner_is_not_a_prefix() {
        let scope = InboxScope::new("all", "ci_activity", "acme,lumen/harbor", false);
        assert!(scope.hides(&thread("o/r", "ci_activity")));
        assert!(
            scope.hides(&thread("Acme/app", "mention")),
            "an owner hides all of its repositories, whatever the case"
        );
        assert!(scope.hides(&thread("lumen/Harbor", "mention")));
        assert!(!scope.hides(&thread("lumen/other", "mention")));
        assert!(!scope.hides(&thread("acme-labs/app", "mention")), "acme is not acme-labs");
        let items = [thread("o/r", "ci_activity"), thread("acme/a", "mention"), thread("o/r", "mention")];
        assert_eq!(scope.shown(&items).len(), 1);
        assert_eq!(scope.hidden_count(&items), 2);
    }

    #[test]
    fn the_count_follows_the_list_and_the_narrow_count_keeps_only_what_asks_something() {
        let items = [
            thread("o/r", "review_requested"),
            thread("o/r", "mention"),
            thread("o/r", "assign"),
            thread("o/r", "team_mention"),
            thread("o/r", "comment"),
            thread("o/r", "ci_activity"),
            thread("hidden/r", "review_requested"),
        ];
        let wide = InboxScope::new("all", "", "hidden", false);
        assert_eq!(wide.counted(&items).len(), 6, "everything shown");
        let narrow = InboxScope { count_own: true, ..wide.clone() };
        assert_eq!(narrow.counted(&items).len(), 4, "the four reasons, and not the hidden place");
        assert_eq!(narrow.shown(&items).len(), 6, "the list is not narrowed by it");
        assert!(InboxScope::default().is_default() && !narrow.is_default());
    }
}
