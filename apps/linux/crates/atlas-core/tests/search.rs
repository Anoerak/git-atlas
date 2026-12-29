mod support;

use atlas_core::git::RunOptions;
use atlas_core::read_search::read_search;
use atlas_core::search_model::{DateRange, SEARCH_LIMIT, SearchMode, SearchQuery};
use support::Repo;

/// "Fix the parser" (Ada, with a body line), "Add Widget" (Bob, new file), "Rename it" (Ada, changes a file's text).
fn history() -> Repo {
    let repo = Repo::new();
    repo.write("parser.txt", "token = 1\n");
    repo.sh(&["add", "-A"]);
    repo.sh(&["commit", "-q", "-m", "Fix the parser", "-m", "The tokenizer lost a Needle on empty input."]);
    repo.write("src/widget.rs", "fn widget() {}\n");
    repo.sh(&["add", "-A"]);
    repo.commit_as("Add Widget", "Bob Builder", "bob@example.com");
    repo.write("parser.txt", "token = 2\nneedle = true\n");
    repo.sh(&["add", "-A"]);
    repo.commit("Rename it");
    repo
}

fn ask(repo: &Repo, mode: SearchMode, text: &str) -> atlas_core::search_model::SearchResult {
    read_search(&repo.git(), &SearchQuery { mode, text: text.into(), ..SearchQuery::default() })
}

fn subjects(result: &atlas_core::search_model::SearchResult) -> Vec<&str> {
    result.hits.iter().map(|hit| hit.subject.as_str()).collect()
}

#[test]
fn a_message_search_finds_the_subject_or_the_body_and_names_the_line_of_the_body() {
    let repo = history();
    assert_eq!(subjects(&ask(&repo, SearchMode::Message, "parser")), ["Fix the parser"]);
    let body = ask(&repo, SearchMode::Message, "needle");
    assert_eq!(subjects(&body), ["Fix the parser"]);
    assert_eq!(body.hits[0].snippet.as_deref(), Some("The tokenizer lost a Needle on empty input."));
    assert_eq!(body.scanned, 3);
    let exact = read_search(
        &repo.git(),
        &SearchQuery { mode: SearchMode::Message, text: "needle".into(), match_case: true, ..SearchQuery::default() },
    );
    assert!(exact.hits.is_empty(), "the body says Needle");
    let regex = read_search(
        &repo.git(),
        &SearchQuery { mode: SearchMode::Message, text: "^Add .idget$".into(), regex: true, ..SearchQuery::default() },
    );
    assert_eq!(subjects(&regex), ["Add Widget"]);
    assert!(ask(&repo, SearchMode::Message, "   ").hits.is_empty());
}

#[test]
fn an_author_search_and_the_author_filter_narrow_the_other_modes() {
    let repo = history();
    assert_eq!(subjects(&ask(&repo, SearchMode::Author, "bob@example")), ["Add Widget"]);
    assert_eq!(ask(&repo, SearchMode::Author, "Ada").hits.len(), 2);
    let both = read_search(
        &repo.git(),
        &SearchQuery {
            mode: SearchMode::Message,
            text: "i".into(),
            author: Some("Ada".into()),
            ..SearchQuery::default()
        },
    );
    assert_eq!(subjects(&both), ["Rename it", "Fix the parser"]);
    assert_eq!(ask(&repo, SearchMode::Message, "i").hits.len(), 3, "every subject has an i without the filter");
    let past = read_search(
        &repo.git(),
        &SearchQuery {
            mode: SearchMode::Message,
            text: "Fix".into(),
            range: DateRange::Week,
            ..SearchQuery::default()
        },
    );
    assert!(past.hits.is_empty(), "the fixture's dates are old");
}

#[test]
fn a_hash_search_takes_the_start_of_a_hash_and_ignores_anything_shorter_or_not_hexadecimal() {
    let repo = history();
    let full = repo.sh(&["rev-parse", "HEAD~1"]).trim().to_string();
    assert_eq!(subjects(&ask(&repo, SearchMode::Hash, &full[..8].to_uppercase())), ["Add Widget"]);
    assert!(ask(&repo, SearchMode::Hash, &full[..3]).hits.is_empty());
    assert!(ask(&repo, SearchMode::Hash, "zzzzzz").hits.is_empty());
    assert!(ask(&repo, SearchMode::Hash, "--output=/tmp/x").hits.is_empty());
}

#[test]
fn a_content_search_names_the_files_and_the_first_line_that_changed_with_the_text() {
    let repo = history();
    let found = ask(&repo, SearchMode::Content, "NEEDLE");
    assert_eq!(subjects(&found), ["Rename it"], "the body of another commit says Needle, but its content does not");
    assert_eq!(found.hits[0].matches.len(), 1);
    assert_eq!(
        (found.hits[0].matches[0].path.as_str(), found.hits[0].matches[0].line.as_deref()),
        ("parser.txt", Some("+needle = true"))
    );
    let exact = read_search(
        &repo.git(),
        &SearchQuery { mode: SearchMode::Content, text: "NEEDLE".into(), match_case: true, ..SearchQuery::default() },
    );
    assert!(exact.hits.is_empty());
    let dotted = ask(&repo, SearchMode::Content, "fn widget(");
    assert_eq!(subjects(&dotted), ["Add Widget"], "a bracket in the text is not a pattern unless asked");
    let regex = read_search(
        &repo.git(),
        &SearchQuery { mode: SearchMode::Content, text: "token = [12]".into(), regex: true, ..SearchQuery::default() },
    );
    assert_eq!(subjects(&regex), ["Rename it", "Fix the parser"]);
    assert!(
        regex.hits.iter().all(|hit| hit.matches.len() == 1 && hit.matches[0].line.is_none()),
        "a pattern names the file only"
    );
}

#[test]
fn a_file_search_matches_the_path_and_the_path_filter_narrows_the_others() {
    let repo = history();
    let found = ask(&repo, SearchMode::File, "WIDGET.rs");
    assert_eq!(subjects(&found), ["Add Widget"]);
    assert_eq!(found.hits[0].matches[0].path, "src/widget.rs");
    assert!(ask(&repo, SearchMode::File, "*").hits.is_empty(), "a star is a character to look for, not a wildcard");
    let narrowed = read_search(
        &repo.git(),
        &SearchQuery {
            mode: SearchMode::Message,
            text: "it".into(),
            path: Some("parser.txt".into()),
            ..SearchQuery::default()
        },
    );
    assert_eq!(subjects(&narrowed), ["Rename it"]);
}

#[test]
fn a_pattern_git_cannot_read_is_reported_on_its_first_line_and_hostile_text_changes_nothing() {
    let repo = history();
    let broken = read_search(
        &repo.git(),
        &SearchQuery { mode: SearchMode::Message, text: "(".into(), regex: true, ..SearchQuery::default() },
    );
    assert!(
        broken.hits.is_empty()
            && broken
                .error
                .as_deref()
                .is_some_and(|text| !text.is_empty() && !text.contains('\n') && !text.starts_with("fatal: ")),
        "{:?}",
        broken.error
    );
    let target = repo.root.join("created-by-option");
    let hostile = format!("--output={}", target.display());
    for mode in SearchMode::ALL {
        let found = ask(&repo, mode, &hostile);
        assert!(found.error.is_none() || mode == SearchMode::Hash, "{mode:?}: {:?}", found.error);
    }
    assert!(!target.exists(), "text typed into the box was taken for an option");
}

#[test]
fn only_the_newest_matches_are_listed_and_the_rest_is_said_to_exist() {
    let repo = Repo::new();
    repo.commit_file("first", "a.txt", "x\n");
    // Many commits at once through fast-import: a commit each through git would take most of a minute.
    let mut input = String::new();
    for n in 0..SEARCH_LIMIT + 2 {
        let message = format!("commit {n}");
        input.push_str(&format!(
            "commit refs/heads/main\ncommitter Ada <a@x> {} +0000\ndata {}\n{message}\n",
            1_700_000_000 + n,
            message.len()
        ));
        if n == 0 {
            input.push_str("from refs/heads/main^0\n");
        }
        input.push('\n');
    }
    let options = RunOptions { stdin: Some(input.into_bytes()), ..RunOptions::default() };
    repo.git().run_with(&["fast-import", "--quiet", "--force"], options).unwrap();
    let found = ask(&repo, SearchMode::Message, "commit ");
    assert_eq!((found.hits.len(), found.truncated, found.scanned), (SEARCH_LIMIT, true, SEARCH_LIMIT + 3));
    assert_eq!(found.hits[0].subject, format!("commit {}", SEARCH_LIMIT + 1), "the newest first");
}
