//! Port of parse-matches.swift and the matching half of search-text.swift: the files and lines that made a commit match, and where
//! a query matches inside a text, for drawing marks.

use std::collections::HashMap;
use std::ops::Range;

use crate::search_model::{CommitWithBody, SearchMatch, SearchMode, SearchQuery};

const MAX_FILES: usize = 3;
const MAX_LINE: usize = 160;
const MAX_SNIPPET: usize = 140;
const MARKER: char = '\u{1}';

/// Whether a changed line is one the query matched.
pub type LineTest = Box<dyn Fn(&str) -> bool>;

fn clip(line: &str, max: usize) -> String {
    if line.chars().count() > max {
        format!("{}…", line.chars().take(max).collect::<String>())
    } else {
        line.trim_end().to_string()
    }
}

fn clean_path(path: &str) -> String {
    let text = path.split('\t').next().unwrap_or(path);
    text.strip_prefix("a/").or_else(|| text.strip_prefix("b/")).unwrap_or(text).to_string()
}

/// The test git ran, applied to a line of the patch to find the first line that matched. None for a regular expression: the core has
/// no engine for one, and git does not say which line matched, so those matches name the file only.
pub fn line_test(query: &SearchQuery) -> Option<LineTest> {
    if query.regex {
        return None;
    }
    let needle = if query.match_case { query.text.clone() } else { query.text.to_lowercase() };
    let case = query.match_case;
    Some(Box::new(move |line| if case { line.contains(&needle) } else { line.to_lowercase().contains(&needle) }))
}

fn add(found: &mut HashMap<String, Vec<SearchMatch>>, hash: &str, path: &str, line: Option<String>) {
    let list = found.entry(hash.to_string()).or_default();
    if list.len() < MAX_FILES && !list.iter().any(|known| known.path == path) {
        list.push(SearchMatch { path: path.to_string(), line });
    }
}

/// Reads `git log -p -U0 --format=%x01%H`: per commit, the first matching changed line of up to three files.
pub fn parse_patch_matches(output: &str, test: Option<&dyn Fn(&str) -> bool>) -> HashMap<String, Vec<SearchMatch>> {
    let mut found = HashMap::new();
    let (mut hash, mut old_path, mut file) = (String::new(), String::new(), None::<String>);
    let mut in_header = false;
    for line in output.split('\n') {
        if let Some(rest) = line.strip_prefix(MARKER) {
            hash = rest.trim().to_string();
            file = None;
            in_header = false;
        } else if line.starts_with("diff --git ") {
            in_header = true;
        } else if line.starts_with("@@") {
            in_header = false;
        } else if in_header && line.starts_with("--- ") {
            old_path = clean_path(&line[4..]);
        } else if in_header && line.starts_with("+++ ") {
            let path = if line[4..].starts_with("/dev/null") { old_path.clone() } else { clean_path(&line[4..]) };
            if test.is_none() && !hash.is_empty() {
                add(&mut found, &hash, &path, None);
            }
            file = Some(path);
        } else if !in_header
            && !hash.is_empty()
            && matches!(line.chars().next(), Some('+' | '-'))
            && let (Some(path), Some(test)) = (&file, test)
            && test(&line[1..])
        {
            add(&mut found, &hash, path, Some(clip(line, MAX_LINE)));
        }
    }
    found
}

/// Reads `git log --name-only --format=%x01%H`.
pub fn parse_name_matches(output: &str) -> HashMap<String, Vec<SearchMatch>> {
    let mut found = HashMap::new();
    let mut hash = String::new();
    for line in output.split('\n') {
        if let Some(rest) = line.strip_prefix(MARKER) {
            hash = rest.trim().to_string();
        } else if !hash.is_empty() && !line.trim().is_empty() {
            add(&mut found, &hash, line, None);
        }
    }
    found
}

fn same_char(a: char, b: char, match_case: bool) -> bool {
    a == b || (!match_case && a.to_lowercase().eq(b.to_lowercase()))
}

/// Where the query matches inside `text`, as byte ranges for marks. A regular expression is not drawn (no engine); a hash or file
/// query matches the text as typed.
pub fn match_ranges(text: &str, query: &SearchQuery) -> Vec<Range<usize>> {
    let literal = !query.regex || matches!(query.mode, SearchMode::Hash | SearchMode::File);
    let needle: Vec<char> = query.text.chars().collect();
    if needle.is_empty() || !literal {
        return vec![];
    }
    let haystack: Vec<(usize, char)> = text.char_indices().collect();
    let mut ranges = Vec::new();
    let mut start = 0;
    while start + needle.len() <= haystack.len() {
        if needle.iter().enumerate().all(|(offset, c)| same_char(haystack[start + offset].1, *c, query.match_case)) {
            let end = haystack.get(start + needle.len()).map_or(text.len(), |(index, _)| *index);
            ranges.push(haystack[start].0..end);
            start += needle.len();
        } else {
            start += 1;
        }
    }
    ranges
}

/// The first line of the body that matched, for a message search whose subject did not.
pub fn body_snippet(commit: &CommitWithBody, query: &SearchQuery) -> Option<String> {
    if query.mode != SearchMode::Message || !match_ranges(&commit.record.subject, query).is_empty() {
        return None;
    }
    let row = commit.body.split('\n').find(|line| !match_ranges(line, query).is_empty())?.trim();
    Some(if row.chars().count() > MAX_SNIPPET {
        format!("{}…", row.chars().take(MAX_SNIPPET).collect::<String>())
    } else {
        row.to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commit::CommitRecord;

    fn query(text: &str) -> SearchQuery {
        SearchQuery { text: text.into(), ..SearchQuery::default() }
    }

    #[test]
    fn the_first_changed_line_that_matches_is_kept_for_up_to_three_files_a_commit() {
        let patch = "\u{1}aaa\ndiff --git a/x.txt b/x.txt\n--- a/x.txt\n+++ b/x.txt\n@@ -1 +1 @@\n-old\n+New Value here\n+Value again\n\
                     diff --git a/gone.txt b/gone.txt\n--- a/gone.txt\n+++ /dev/null\n@@ -1 +0,0 @@\n-a value was here\n\
                     diff --git a/c.txt b/c.txt\n--- a/c.txt\n+++ b/c.txt\n@@ -1 +1 @@\n+nothing\n\
                     diff --git a/d.txt b/d.txt\n--- a/d.txt\n+++ b/d.txt\n@@ -1 +1 @@\n+value d\n\
                     diff --git a/e.txt b/e.txt\n--- a/e.txt\n+++ b/e.txt\n@@ -1 +1 @@\n+value e\n\u{1}bbb\n";
        let test = line_test(&query("value")).unwrap();
        let found = parse_patch_matches(patch, Some(&*test));
        let list = &found["aaa"];
        assert_eq!(
            list.iter().map(|m| m.path.as_str()).collect::<Vec<_>>(),
            ["x.txt", "gone.txt", "d.txt"],
            "three files at most, the deleted one by its old path"
        );
        assert_eq!(list[0].line.as_deref(), Some("+New Value here"));
        assert!(!found.contains_key("bbb"));
        let exact = line_test(&SearchQuery { match_case: true, ..query("Value") }).unwrap();
        let only = &parse_patch_matches(patch, Some(&*exact))["aaa"];
        assert_eq!(
            only.iter().map(|m| (m.path.as_str(), m.line.as_deref())).collect::<Vec<_>>(),
            [("x.txt", Some("+New Value here"))]
        );
    }

    #[test]
    fn a_regular_expression_names_the_files_and_no_line() {
        let patch = "\u{1}aaa\ndiff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n+text\n";
        assert!(line_test(&SearchQuery { regex: true, ..query("t.xt") }).is_none());
        assert_eq!(parse_patch_matches(patch, None)["aaa"], [SearchMatch { path: "x".into(), line: None }]);
    }

    #[test]
    fn a_name_search_lists_the_paths_of_each_commit() {
        let found = parse_name_matches("\u{1}aaa\n\nsrc/a.rs\nsrc/b.rs\n\u{1}bbb\n\nz.rs\n");
        assert_eq!(found["aaa"].iter().map(|m| m.path.as_str()).collect::<Vec<_>>(), ["src/a.rs", "src/b.rs"]);
        assert_eq!(found["bbb"][0].path, "z.rs");
    }

    #[test]
    fn marks_cover_every_match_ignoring_case_unless_asked_and_land_on_character_boundaries() {
        assert_eq!(match_ranges("Fix the fix", &query("fix")), [0..3, 8..11]);
        let exact = match_ranges("Fix the fix", &SearchQuery { match_case: true, ..query("fix") });
        assert_eq!(exact.iter().map(|range| (range.start, range.end)).collect::<Vec<_>>(), [(8, 11)]);
        assert_eq!(match_ranges("café au café", &query("é")), [3..5, 12..14]);
        assert!(match_ranges("abc", &query("")).is_empty());
        assert!(
            match_ranges("abc", &SearchQuery { regex: true, ..query("a.c") }).is_empty(),
            "no engine to draw a pattern with"
        );
        let hash = SearchQuery { regex: true, mode: SearchMode::Hash, ..query("ab") };
        assert_eq!(match_ranges("abab", &hash), [0..2, 2..4]);
    }

    #[test]
    fn the_body_line_that_matched_is_the_snippet_only_when_the_subject_did_not() {
        let commit = |subject: &str, body: &str| CommitWithBody {
            record: CommitRecord {
                hash: "a".into(),
                parents: vec![],
                author_name: "A".into(),
                author_email: "a@x".into(),
                author_time: 1,
                subject: subject.into(),
            },
            body: body.into(),
        };
        assert_eq!(
            body_snippet(&commit("other", "first\n  the Needle is here  \nlast"), &query("needle")).as_deref(),
            Some("the Needle is here")
        );
        assert_eq!(body_snippet(&commit("a needle", "the needle again"), &query("needle")), None);
        let author = SearchQuery { mode: SearchMode::Author, ..query("needle") };
        assert_eq!(body_snippet(&commit("other", "needle"), &author), None);
        let long = format!("{} needle", "x".repeat(200));
        assert!(body_snippet(&commit("s", &long), &query("needle")).unwrap().ends_with('…'));
    }
}
