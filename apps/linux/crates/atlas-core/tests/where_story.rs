mod support;

use atlas_core::where_story::read_where;
use support::Repo;

fn rev(repo: &Repo, name: &str) -> String {
    repo.sh(&["rev-parse", name]).trim().to_string()
}

const NOW: i64 = 1_900_000_000;

#[test]
fn a_commit_written_on_a_branch_and_merged_into_main_tells_where_it_went_and_that_no_tag_has_it() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "1\n");
    repo.sh(&["tag", "v1"]);
    repo.sh(&["checkout", "-q", "-b", "feature/x"]);
    repo.commit_file("feature work", "f.txt", "f\n");
    let work = rev(&repo, "HEAD");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("main moves on", "m.txt", "m\n");
    repo.sh(&["merge", "-q", "--no-ff", "-m", "Merge pull request #7 from a/feature-x", "feature/x"]);
    repo.sh(&["branch", "other", &work]);

    let story = read_where(&repo.git(), &work, NOW).unwrap();
    let words: Vec<String> = story.steps.iter().map(|step| format!("{}{}", step.strong, step.rest)).collect();
    assert_eq!(words[0], "Written on", "{words:?}");
    assert_eq!(story.steps[0].chip.as_deref(), Some("feature/x"));
    assert_eq!(words[1], "Merged into main by pull request #7");
    assert_eq!(story.pull_request, Some(7));
    let last = story.steps.last().unwrap();
    assert_eq!(last.strong, "Not in a release yet");
    assert!(
        last.pending && last.detail.contains("The latest tag, v1,") && last.detail.contains("before this was merged"),
        "{}",
        last.detail
    );
    assert!(story.have.contains(&"main".to_string()) && story.have.contains(&"feature/x".to_string()));
    assert!(story.text.starts_with("Where did ") && story.text.contains("Branches that have it: "), "{}", story.text);
}

#[test]
fn a_commit_made_on_main_is_committed_there_and_the_first_tag_that_has_it_is_named() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "1\n");
    repo.commit_file("fix the thing", "b.txt", "2\n");
    let fix = rev(&repo, "HEAD");
    repo.sh(&["tag", "v2"]);
    repo.commit_file("later", "c.txt", "3\n");
    repo.sh(&["tag", "v3"]);
    let story = read_where(&repo.git(), &fix, NOW).unwrap();
    assert_eq!((story.steps[0].strong.as_str(), story.steps[0].chip.as_deref()), ("Committed", Some("main")));
    let release = story.steps.last().unwrap();
    assert_eq!((release.strong.as_str(), release.pending), ("First released in v2", false));
    assert_eq!(story.tags, 2);
}

#[test]
fn a_repository_without_tags_says_so_and_an_unknown_commit_is_an_error() {
    let repo = Repo::new();
    repo.commit_file("only", "a.txt", "1\n");
    let story = read_where(&repo.git(), &rev(&repo, "HEAD"), NOW).unwrap();
    assert_eq!(story.steps.last().unwrap().detail, "This repository has no tags.");
    assert!(read_where(&repo.git(), "0000000000000000000000000000000000000000", NOW).is_err());
}
