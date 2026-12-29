mod support;

use atlas_core::release_notes::{NotesOptions, build_release_notes, read_notes};
use support::Repo;

#[test]
fn notes_between_a_tag_and_main_group_a_real_merge_under_its_pull_request() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "1\n");
    repo.sh(&["tag", "v1"]);
    repo.sh(&["checkout", "-q", "-b", "feature-x"]);
    repo.commit_file("add exporter", "x.txt", "x\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("main fix", "m.txt", "m\n");
    repo.sh(&[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "Merge pull request #9 from lumen/feature-x",
        "-m",
        "Export to CSV.",
        "feature-x",
    ]);
    let data = read_notes(&repo.git(), "v1", "main").unwrap();
    assert_eq!((data.commits.len(), data.truncated), (3, false));
    let result = build_release_notes(&data, &NotesOptions { hash: false, author: false, ..NotesOptions::default() });
    assert!(
        result.markdown.starts_with("## v1...main\n\n### Export to CSV (#9)\n\n- add exporter\n"),
        "{}",
        result.markdown
    );
    assert!(result.markdown.contains("### Other changes\n\n- main fix\n"), "{}", result.markdown);
    assert_eq!(result.summary.pull_requests, 1);
}

#[test]
fn an_unknown_ref_or_one_that_looks_like_an_option_is_an_error_and_an_empty_range_is_empty() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "1\n");
    assert!(read_notes(&repo.git(), "nothing", "main").is_err());
    assert!(read_notes(&repo.git(), "--output=x", "main").is_err());
    assert!(read_notes(&repo.git(), "main", "-x").is_err());
    assert!(read_notes(&repo.git(), "main", "main").unwrap().commits.is_empty());
}
