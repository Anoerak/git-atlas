//! Port of search-args.swift: the git command lines of a search. The text a person types only ever follows an option and an equals
//! sign or sits after `--`, so it cannot pass for an option; the hashes of the second pass are ones git itself printed.

use crate::log_args::revision_args;
use crate::parse_log_body::BODY_FORMAT;
use crate::search_model::{SearchMode, SearchQuery};

const NO_QUOTES: [&str; 2] = ["-c", "core.quotepath=false"];

fn escape_regex(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if ".*+?^${}()|[]\\".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn escape_glob(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if "*?[\\".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The commit-level condition of a message, author or content search.
pub fn match_args(query: &SearchQuery) -> Vec<String> {
    match query.mode {
        SearchMode::Message => vec![format!("--grep={}", query.text)],
        SearchMode::Author => vec![format!("--author={}", query.text)],
        SearchMode::Content if !query.regex && query.match_case => vec![format!("-S{}", query.text)],
        SearchMode::Content => {
            vec![format!("-G{}", if query.regex { query.text.clone() } else { escape_regex(&query.text) })]
        }
        SearchMode::Hash | SearchMode::File => vec![],
    }
}

pub fn pathspecs(query: &SearchQuery) -> Vec<String> {
    if query.mode == SearchMode::File {
        let magic = if query.match_case { ":(glob)" } else { ":(icase)" };
        return vec![format!("{magic}*{}*", escape_glob(&query.text))];
    }
    match query.path.as_deref() {
        Some(path) if !path.is_empty() => vec![path.to_string()],
        _ => vec![],
    }
}

// Case and regular expression switches apply to the query and to the author filter alike.
fn pattern_flags(query: &SearchQuery) -> Vec<String> {
    let mut flags = vec![if query.regex { "--extended-regexp" } else { "--fixed-strings" }.to_string()];
    if !query.match_case {
        flags.push("--regexp-ignore-case".into());
    }
    flags
}

/// Asks for one commit more than `limit`, so that the caller can tell whether there are more matches.
pub fn build_search_args(query: &SearchQuery, limit: usize) -> Vec<String> {
    let mut args: Vec<String> = NO_QUOTES.iter().map(|arg| arg.to_string()).collect();
    args.extend(["log", "-z", "--no-color", "--date-order"].map(String::from));
    args.push(format!("--max-count={}", limit + 1));
    args.push(format!("--format={BODY_FORMAT}"));
    args.extend(match_args(query));
    args.extend(pattern_flags(query));
    if let Some(author) =
        query.author.as_deref().filter(|author| !author.is_empty() && query.mode != SearchMode::Author)
    {
        args.push(format!("--author={author}"));
    }
    if let Some(since) = query.range.since() {
        args.push(format!("--since={since}"));
    }
    args.extend(revision_args(&query.scope));
    args.push("--".into());
    args.extend(pathspecs(query));
    args
}

/// The second pass over the hits: the matching lines of a content search or the matching files of a file search.
pub fn build_match_args(query: &SearchQuery, hashes: &[String]) -> Vec<String> {
    let mut args: Vec<String> = NO_QUOTES.iter().map(|arg| arg.to_string()).collect();
    args.extend(["log", "--no-walk=unsorted", "--no-color", "--no-ext-diff", "--format=%x01%H"].map(String::from));
    if query.mode == SearchMode::File {
        args.push("--name-only".into());
        args.extend(hashes.iter().cloned());
        args.push("--".into());
        args.extend(pathspecs(query));
        return args;
    }
    args.extend(["-p", "-U0"].map(String::from));
    args.extend(match_args(query));
    if !query.match_case {
        args.push("--regexp-ignore-case".into());
    }
    args.extend(hashes.iter().cloned());
    args.push("--".into());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(mode: SearchMode, text: &str) -> SearchQuery {
        SearchQuery { mode, text: text.into(), ..SearchQuery::default() }
    }

    #[test]
    fn each_mode_asks_git_for_its_own_condition() {
        assert_eq!(match_args(&query(SearchMode::Message, "fix")), ["--grep=fix"]);
        assert_eq!(match_args(&query(SearchMode::Author, "ada")), ["--author=ada"]);
        assert_eq!(match_args(&query(SearchMode::Content, "a.b(")), ["-Ga\\.b\\("]);
        assert!(
            match_args(&query(SearchMode::Hash, "abcd")).is_empty()
                && match_args(&query(SearchMode::File, "x")).is_empty()
        );
        let exact = SearchQuery { match_case: true, ..query(SearchMode::Content, "a.b(") };
        assert_eq!(match_args(&exact), ["-Sa.b("]);
        let regex = SearchQuery { regex: true, match_case: true, ..query(SearchMode::Content, "a.b(") };
        assert_eq!(match_args(&regex), ["-Ga.b("], "a regular expression goes to git as typed");
    }

    #[test]
    fn a_file_search_is_a_glob_with_the_text_escaped_and_other_modes_use_the_path_filter() {
        assert_eq!(pathspecs(&query(SearchMode::File, "a*b[1]")), [":(icase)*a\\*b\\[1]*"]);
        let exact = SearchQuery { match_case: true, ..query(SearchMode::File, "x") };
        assert_eq!(pathspecs(&exact), [":(glob)*x*"]);
        let narrowed = SearchQuery { path: Some("src".into()), ..query(SearchMode::Message, "x") };
        assert_eq!(pathspecs(&narrowed), ["src"]);
        assert!(pathspecs(&SearchQuery { path: Some(String::new()), ..query(SearchMode::Message, "x") }).is_empty());
    }

    #[test]
    fn the_command_asks_for_one_more_than_the_limit_and_puts_the_text_after_an_option() {
        let hostile = SearchQuery {
            author: Some("--output=/tmp/x".into()),
            range: crate::search_model::DateRange::Week,
            ..query(SearchMode::Message, "--output=/tmp/y")
        };
        let args = build_search_args(&hostile, 10);
        assert!(args.contains(&"--max-count=11".to_string()) && args.contains(&"--since=1.week.ago".to_string()));
        assert!(
            args.contains(&"--grep=--output=/tmp/y".to_string())
                && args.contains(&"--author=--output=/tmp/x".to_string())
        );
        assert!(
            args.iter().all(|arg| arg != "--output=/tmp/y" && arg != "--output=/tmp/x"),
            "the text never stands alone"
        );
        let dashes = args.iter().position(|arg| arg == "--").unwrap();
        assert_eq!(&args[dashes - 4..dashes], ["--branches", "--remotes", "--tags", "HEAD"]);
        assert!(args.contains(&"--fixed-strings".to_string()) && args.contains(&"--regexp-ignore-case".to_string()));
    }

    #[test]
    fn the_author_filter_is_left_out_of_an_author_search_and_the_second_pass_names_the_hashes() {
        let own = SearchQuery { author: Some("x".into()), ..query(SearchMode::Author, "ada") };
        assert_eq!(build_search_args(&own, 1).iter().filter(|arg| arg.starts_with("--author=")).count(), 1);
        let hashes = vec!["aaa".to_string(), "bbb".to_string()];
        let content = build_match_args(&query(SearchMode::Content, "x"), &hashes);
        assert!(content.contains(&"-p".to_string()) && content.contains(&"-Gx".to_string()));
        assert_eq!(&content[content.len() - 3..], ["aaa", "bbb", "--"]);
        let files = build_match_args(&query(SearchMode::File, "x"), &hashes);
        assert!(files.contains(&"--name-only".to_string()) && files.last().unwrap() == ":(icase)*x*");
    }
}
