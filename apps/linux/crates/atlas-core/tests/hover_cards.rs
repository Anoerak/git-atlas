mod support;

use atlas_core::hover_cards::{MergeCheck, read_branch_card, read_commit_card};
use support::Repo;

const NOW: i64 = 1_800_000_000;

#[test]
fn a_commit_card_has_the_detail_the_files_and_the_refs_that_reach_it() {
    let repo = Repo::new();
    repo.commit_file("Start the project", "a.txt", "one\n");
    repo.sh(&["tag", "v1"]);
    repo.commit_file("Add the second file", "b.txt", "two\n");
    let first = repo.git().run(&["rev-parse", "HEAD~1"]).unwrap().trim().to_string();
    let card = read_commit_card(&repo.git(), &first).unwrap();
    assert_eq!(card.view.detail.subject, "Start the project");
    assert_eq!(card.view.files.len(), 1);
    assert_eq!(
        (card.refs.branches.as_slice(), card.refs.tags.as_slice()),
        (&["main".to_string()][..], &["v1".to_string()][..])
    );
    assert!(read_commit_card(&repo.git(), "--bad").is_err());
}

#[test]
fn a_branch_card_says_where_the_branch_stands_against_the_main_one_and_whether_it_would_merge() {
    let repo = Repo::new();
    repo.commit_file("Start the project", "a.txt", "one\n");
    repo.sh(&["switch", "-q", "-c", "clean"]);
    repo.commit_file("Add a clean file", "c.txt", "c\n");
    repo.sh(&["switch", "-q", "main"]);
    repo.sh(&["switch", "-q", "-c", "clash"]);
    repo.commit_file("Change a", "a.txt", "clash\n");
    repo.sh(&["switch", "-q", "main"]);
    repo.commit_file("Main changes a", "a.txt", "main\n");
    repo.sh(&["branch", "merged", "HEAD~1"]);
    let git = repo.git();

    let clean = read_branch_card(&git, "clean", NOW).unwrap();
    assert_eq!(
        (clean.merge, clean.base.as_deref(), clean.base_ahead, clean.base_behind),
        (MergeCheck::Clean, Some("main"), Some(1), Some(1))
    );
    assert_eq!(
        (clean.is_remote, clean.current, clean.subject.as_str(), clean.upstream.is_none()),
        (false, false, "Add a clean file", true)
    );
    assert!(clean.started_time.is_some() && clean.local.is_none());

    let clash = read_branch_card(&git, "clash", NOW).unwrap();
    assert_eq!((clash.merge, clash.conflicts.as_slice()), (MergeCheck::Conflict, &["a.txt".to_string()][..]));

    let merged = read_branch_card(&git, "merged", NOW).unwrap();
    assert_eq!((merged.merge, merged.base_ahead, merged.base_behind), (MergeCheck::Merged, Some(0), Some(1)));
    assert!(merged.started_time.is_none(), "a branch with nothing of its own has no start");

    let main = read_branch_card(&git, "main", NOW).unwrap();
    assert_eq!((main.merge, main.current, main.base_ahead), (MergeCheck::Itself, true, None));
    assert_eq!(
        main.local.map(|local| (local.staged, local.changed, local.untracked, local.stashes)),
        Some((0, 0, 0, 0)),
        "the checked-out branch carries the state of the working tree"
    );
}

#[test]
fn a_branch_card_refuses_what_is_not_a_branch_and_reads_a_remote_branch_as_one() {
    let repo = Repo::new();
    repo.commit_file("Start the project", "a.txt", "one\n");
    repo.sh(&["branch", "feature/x"]);
    repo.sh(&["remote", "add", "origin", "https://example.invalid/r.git"]);
    repo.sh(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let git = repo.git();
    assert_eq!(read_branch_card(&git, "feature/x", NOW).unwrap().name, "feature/x");
    let remote = read_branch_card(&git, "origin/main", NOW).unwrap();
    assert_eq!((remote.is_remote, remote.current, remote.hash.len() >= 40), (true, false, true));
    for name in ["", "-x", "nothing", "feature", "bad name"] {
        assert!(read_branch_card(&git, name, NOW).is_err(), "{name:?}: a folder is not a branch either");
    }
}
