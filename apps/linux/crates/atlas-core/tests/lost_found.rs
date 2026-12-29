mod support;

use atlas_core::lost_found::{LostCommit, branch_name, detail, find, find_deep, keep, parse, tips};
use support::Repo;

fn head(repo: &Repo) -> String {
    repo.sh(&["rev-parse", "HEAD"]).trim().to_string()
}

fn commit(hash: &str, parents: &[&str], time: i64) -> LostCommit {
    LostCommit {
        hash: hash.into(),
        parents: parents.iter().map(|parent| parent.to_string()).collect(),
        time,
        author: "a".into(),
        subject: hash.into(),
    }
}

fn subjects(found: &[atlas_core::lost_found::LostTip]) -> Vec<(String, usize)> {
    found.iter().map(|tip| (tip.commit.subject.clone(), tip.commits)).collect()
}

#[test]
fn a_hard_reset_leaves_the_commits_it_dropped_as_one_line_with_the_newest_as_its_tip() {
    let repo = Repo::new();
    repo.commit("one");
    repo.commit("two");
    repo.commit("three");
    let before = head(&repo);
    repo.sh(&["reset", "-q", "--hard", "HEAD~2"]);
    let found = find(&repo.git()).unwrap();
    assert_eq!(subjects(&found), [("three".to_string(), 2)]);
    assert_eq!(found[0].commit.hash, before);
    assert_eq!(found[0].commit.author, "Ada Lovelace");
}

#[test]
fn a_history_with_nothing_dropped_finds_nothing_and_so_does_a_repository_with_no_commit() {
    let repo = Repo::new();
    assert!(find(&repo.git()).unwrap().is_empty(), "no commit yet");
    repo.commit("one");
    repo.commit("two");
    repo.sh(&["checkout", "-q", "-b", "feat"]);
    repo.commit("feat one");
    repo.sh(&["checkout", "-q", "main"]);
    assert!(find(&repo.git()).unwrap().is_empty());
}

#[test]
fn an_amended_commit_and_the_old_side_of_a_rebase_are_found_and_a_commit_a_tag_or_a_stash_keeps_is_not() {
    let repo = Repo::new();
    repo.commit("one");
    repo.commit("two");
    repo.sh(&["commit", "-q", "--amend", "--allow-empty", "-m", "two amended"]);
    repo.sh(&["tag", "kept"]);
    repo.sh(&["reset", "-q", "--hard", "HEAD~1"]);
    // "two amended" is reached by the tag, and the first "two" by no one.
    assert_eq!(subjects(&find(&repo.git()).unwrap()), [("two".to_string(), 1)]);
    repo.write("wip.txt", "wip\n");
    repo.sh(&["add", "-A"]);
    repo.sh(&["stash", "push", "-q", "-m", "mine"]);
    assert_eq!(subjects(&find(&repo.git()).unwrap()), [("two".to_string(), 1)], "a stash is kept by refs/stash");
    // An older stash is only in the reflog of refs/stash, and is as alive as the newest.
    repo.write("wip2.txt", "more\n");
    repo.sh(&["add", "-A"]);
    repo.sh(&["stash", "push", "-q", "-m", "newer"]);
    assert_eq!(subjects(&find(&repo.git()).unwrap()), [("two".to_string(), 1)], "both stashes are on the list");
    repo.sh(&["stash", "drop", "-q", "stash@{1}"]);
    assert_eq!(subjects(&find(&repo.git()).unwrap()), [("two".to_string(), 1)], "a dropped stash is in no reflog");
}

#[test]
fn a_deleted_branch_is_found_by_the_reflog_while_it_remembers_and_by_the_deep_search_after_that() {
    let repo = Repo::new();
    repo.commit("one");
    repo.sh(&["checkout", "-q", "-b", "feat"]);
    repo.commit("feat one");
    repo.commit("feat two");
    repo.sh(&["checkout", "-q", "main"]);
    repo.sh(&["branch", "-D", "feat"]);
    assert_eq!(subjects(&find(&repo.git()).unwrap()), [("feat two".to_string(), 2)]);
    repo.sh(&["reflog", "expire", "--expire=now", "--all"]);
    assert!(find(&repo.git()).unwrap().is_empty(), "the reflogs forgot");
    assert_eq!(subjects(&find_deep(&repo.git()).unwrap()), [("feat two".to_string(), 2)]);
}

#[test]
fn the_deep_search_finds_a_dropped_stash() {
    let repo = Repo::new();
    repo.commit("one");
    repo.write("wip.txt", "wip\n");
    repo.sh(&["add", "-A"]);
    repo.sh(&["stash", "push", "-q", "-m", "half done"]);
    repo.sh(&["stash", "drop", "-q"]);
    let found = find_deep(&repo.git()).unwrap();
    assert!(found.iter().any(|tip| tip.commit.subject.contains("half done")), "{found:?}");
}

#[test]
fn keeping_a_commit_gives_it_a_branch_and_moves_nothing_else() {
    let repo = Repo::new();
    repo.commit("one");
    repo.commit("Fix the parser, again!");
    let lost = head(&repo);
    repo.sh(&["reset", "-q", "--hard", "HEAD~1"]);
    let (checked_out, main) = (repo.sh(&["branch", "--show-current"]), head(&repo));
    let name = keep(&repo.git(), &lost, "Fix the parser, again!").unwrap();
    assert_eq!(name, "recovered/fix-the-parser-again");
    assert_eq!(repo.sh(&["rev-parse", &format!("refs/heads/{name}")]).trim(), lost);
    assert_eq!((repo.sh(&["branch", "--show-current"]), head(&repo)), (checked_out, main), "the checkout did not move");
    assert!(find(&repo.git()).unwrap().is_empty(), "kept, so no longer lost");
    // The same subject again gets the next free name.
    repo.sh(&["branch", "-D", &name]);
    let again = keep(&repo.git(), &lost, "Fix the parser, again!").unwrap();
    let twice = keep(&repo.git(), &lost, "Fix the parser, again!").unwrap();
    assert_eq!(
        (again.as_str(), twice.as_str()),
        ("recovered/fix-the-parser-again", "recovered/fix-the-parser-again-2")
    );
}

#[test]
fn the_detail_of_a_commit_is_its_message_and_the_files_it_changed_and_a_merge_lists_none() {
    let repo = Repo::new();
    repo.commit_file("one", "a.txt", "a\n");
    repo.write("b.txt", "b\n");
    repo.write("a.txt", "a changed\n");
    repo.sh(&["add", "-A"]);
    repo.sh(&["commit", "-q", "-m", "two\n\nA longer explanation."]);
    let two = head(&repo);
    let found = detail(&repo.git(), &two).unwrap();
    assert_eq!(found.message, "two\n\nA longer explanation.");
    assert_eq!(found.files, [('M', "a.txt".to_string()), ('A', "b.txt".to_string())]);
    assert!(!found.merge && found.more == 0);
    let root = repo.sh(&["rev-list", "--max-parents=0", "HEAD"]);
    assert_eq!(
        detail(&repo.git(), root.trim()).unwrap().files,
        [('A', "a.txt".to_string())],
        "a root commit has no parent to compare with"
    );

    repo.sh(&["checkout", "-q", "-b", "side", "HEAD~1"]);
    repo.commit_file("side", "s.txt", "s\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.sh(&["merge", "-q", "--no-ff", "-m", "join", "side"]);
    let merged = detail(&repo.git(), &head(&repo)).unwrap();
    assert!(merged.merge && merged.files.is_empty());
}

#[test]
fn the_words_of_a_subject_make_a_branch_name_that_git_accepts_and_a_taken_one_gets_a_number() {
    let none = |_: &str| false;
    assert_eq!(branch_name("Add the bucket", "0123456789abcdef", none), "recovered/add-the-bucket");
    assert_eq!(branch_name("  [WIP] fix: a/b  ", "0123456789abcdef", none), "recovered/wip-fix-a-b");
    assert_eq!(branch_name("", "0123456789abcdef", none), "recovered/0123456");
    assert_eq!(branch_name("\u{4fee}\u{6b63}", "0123456789abcdef", none), "recovered/0123456", "no ASCII word to use");
    let long = branch_name(&"word ".repeat(30), "0123456789abcdef", none);
    assert!(long.len() <= "recovered/".len() + 40 && !long.ends_with('-'), "{long}");
    let taken = |name: &str| name == "recovered/x" || name == "recovered/x-2";
    assert_eq!(branch_name("x", "0123456789abcdef", taken), "recovered/x-3");
}

#[test]
fn lines_of_history_are_grouped_under_their_newest_commit_and_a_fork_gives_two_tips() {
    // a <- b <- c, and b <- d: two tips sharing a and b.
    let set = vec![
        commit("aaaaaaa", &["root000"], 10),
        commit("bbbbbbb", &["aaaaaaa"], 20),
        commit("ccccccc", &["bbbbbbb"], 30),
        commit("ddddddd", &["bbbbbbb"], 40),
    ];
    let found = tips(set);
    let view: Vec<(&str, usize)> = found.iter().map(|tip| (tip.commit.hash.as_str(), tip.commits)).collect();
    assert_eq!(view, [("ddddddd", 3), ("ccccccc", 3)], "newest first; a parent outside the set is not counted");
}

#[test]
fn a_line_of_the_scan_that_is_not_a_commit_is_skipped() {
    let text = "0123456789abcdef\u{1f}fedcba9876543210 0011223\u{1f}1700000000\u{1f}Ann\u{1f}A subject\nnot a hash\u{1f}\u{1f}1\u{1f}x\u{1f}y\n\n0123abc\u{1f}\u{1f}oops\u{1f}x\u{1f}y\n";
    let found = parse(text);
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].parents.len(), found[0].time, found[0].author.as_str(), found[0].subject.as_str()),
        (2, 1_700_000_000, "Ann", "A subject")
    );
}
