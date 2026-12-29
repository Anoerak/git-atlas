//! Port of search-models.swift and the text half of search-text.swift: what a search asks, what it finds and how it is described.

use crate::commit::CommitRecord;
use crate::graph_filter::GraphFilter;
use crate::text::{n_, tl};
use crate::{tlf, tlnf};

/// Hits listed at most; one more is asked for, to know whether there are others.
pub const SEARCH_LIMIT: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SearchMode {
    #[default]
    Message,
    Author,
    Hash,
    Content,
    File,
}

impl SearchMode {
    pub const ALL: [SearchMode; 5] = [Self::Message, Self::Author, Self::Hash, Self::Content, Self::File];

    pub fn label(self) -> &'static str {
        match self {
            Self::Message => n_("Message"),
            Self::Author => n_("Author"),
            Self::Hash => n_("Hash"),
            Self::Content => n_("Content"),
            Self::File => n_("File"),
        }
    }

    /// What each mode looks at, shown next to the filters.
    pub fn note(self) -> &'static str {
        match self {
            Self::Message => n_("Message finds commits whose subject or body contains this text."),
            Self::Author => n_("Author finds commits by author name or email."),
            Self::Hash => n_("Hash finds commits by the start of their hash, four characters or more."),
            Self::Content => n_("Content finds commits that added or removed this text (git log -S)."),
            Self::File => n_("File finds commits that touched a file whose path contains this text."),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DateRange {
    #[default]
    Any,
    Week,
    Month,
    Quarter,
    Year,
}

impl DateRange {
    pub const ALL: [DateRange; 5] = [Self::Any, Self::Week, Self::Month, Self::Quarter, Self::Year];

    pub fn label(self) -> &'static str {
        match self {
            Self::Any => n_("Any time"),
            Self::Week => n_("Past week"),
            Self::Month => n_("Past month"),
            Self::Quarter => n_("Past 3 months"),
            Self::Year => n_("Past year"),
        }
    }

    /// The value of git's `--since`.
    pub fn since(self) -> Option<&'static str> {
        match self {
            Self::Any => None,
            Self::Week => Some("1.week.ago"),
            Self::Month => Some("1.month.ago"),
            Self::Quarter => Some("3.months.ago"),
            Self::Year => Some("12.months.ago"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchQuery {
    pub text: String,
    pub mode: SearchMode,
    pub match_case: bool,
    pub regex: bool,
    /// Narrows every mode except Author.
    pub author: Option<String>,
    pub range: DateRange,
    pub path: Option<String>,
    pub scope: GraphFilter,
}

/// A file that made a content or file search match, with the first matching line for content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    pub path: String,
    pub line: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub hash: String,
    pub subject: String,
    pub author_name: String,
    pub avatar: String,
    pub author_time: i64,
    /// The part of the message body that matched, when the subject did not.
    pub snippet: Option<String>,
    pub matches: Vec<SearchMatch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchResult {
    pub hits: Vec<SearchHit>,
    /// Commits in the searched history.
    pub scanned: usize,
    pub truncated: bool,
    pub error: Option<String>,
}

/// A commit with its message body, for the searches that read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitWithBody {
    pub record: CommitRecord,
    pub body: String,
}

/// 1234567 as "1,234,567".
fn number(value: usize) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn commits(value: usize) -> String {
    tlnf!("{total} commit", "{total} commits", value, total = number(value))
}

/// The line under the search box: how much history was searched and how much of it is on screen.
pub fn describe_search(result: Option<&SearchResult>, loaded: usize, loading: bool) -> String {
    let Some(result) = result else {
        return if loading { tl("Searching the whole history...") } else { String::new() };
    };
    if let Some(error) = &result.error {
        return error.clone();
    }
    if result.hits.is_empty() {
        return tlnf!(
            "No commits match in the whole history of {total} commit.",
            "No commits match in the whole history of {total} commits.",
            result.scanned,
            total = number(result.scanned)
        );
    }
    let shown = if result.truncated {
        tlf!("The newest {count} matches", count = number(result.hits.len()))
    } else {
        commits(result.hits.len())
    };
    tlf!(
        "{shown} in the whole history of all branches, not only the {loaded} loaded in the graph.",
        shown = shown,
        loaded = number(loaded)
    )
}

pub fn describe_search_foot(result: Option<&SearchResult>) -> String {
    match result {
        Some(result) if result.error.is_none() && !result.hits.is_empty() && result.truncated => {
            tlf!(
                "{commits} or more in {scanned}. Press a result, or Return, to show its commit in the graph.",
                commits = commits(result.hits.len()),
                scanned = number(result.scanned)
            )
        }
        Some(result) if result.error.is_none() && !result.hits.is_empty() => {
            tlf!(
                "{commits} in {scanned}. Press a result, or Return, to show its commit in the graph.",
                commits = commits(result.hits.len()),
                scanned = number(result.scanned)
            )
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit() -> SearchHit {
        SearchHit {
            hash: "a".into(),
            subject: "s".into(),
            author_name: "Ada".into(),
            avatar: "x".into(),
            author_time: 1,
            snippet: None,
            matches: vec![],
        }
    }

    #[test]
    fn numbers_get_a_comma_every_three_digits() {
        assert_eq!([number(0), number(999), number(1000), number(1_234_567)], ["0", "999", "1,000", "1,234,567"]);
    }

    #[test]
    fn the_line_under_the_box_says_what_was_searched() {
        assert_eq!(describe_search(None, 10, true), "Searching the whole history...");
        assert_eq!(describe_search(None, 10, false), "");
        let none = SearchResult { scanned: 1500, ..SearchResult::default() };
        assert_eq!(describe_search(Some(&none), 10, false), "No commits match in the whole history of 1,500 commits.");
        let one = SearchResult { hits: vec![hit()], scanned: 5, ..SearchResult::default() };
        assert_eq!(
            describe_search(Some(&one), 3, false),
            "1 commit in the whole history of all branches, not only the 3 loaded in the graph."
        );
        let cut = SearchResult { hits: vec![hit(), hit()], scanned: 5, truncated: true, error: None };
        assert!(describe_search(Some(&cut), 3, false).starts_with("The newest 2 matches in the whole history"));
        let failed = SearchResult { error: Some("bad pattern".into()), ..SearchResult::default() };
        assert_eq!(describe_search(Some(&failed), 3, false), "bad pattern");
    }

    #[test]
    fn the_foot_is_empty_unless_there_are_hits_and_says_when_there_may_be_more() {
        assert_eq!(describe_search_foot(None), "");
        assert_eq!(describe_search_foot(Some(&SearchResult::default())), "");
        let cut = SearchResult { hits: vec![hit()], scanned: 2000, truncated: true, error: None };
        assert!(describe_search_foot(Some(&cut)).starts_with("1 commit or more in 2,000."));
    }
}
