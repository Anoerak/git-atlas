mod support;

use atlas_core::compare_model::{CompareMode, merge_banner};
use atlas_core::diff_model::DiffTarget;
use atlas_core::read_compare::{read_compare, read_merge_preview};
use atlas_core::read_diff::read_diff;
use support::Repo;

/// main: base, then "main only" (m.txt); topic: base, then two commits (t.txt, a.txt changed).
fn diverged() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\ntwo\n");
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    repo.commit_file("topic file", "t.txt", "t1\nt2\nt3\n");
    repo.commit_file("topic edit", "a.txt", "one\ntwo\nthree\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("main only", "m.txt", "m\n");
    repo
}

fn names(files: &[atlas_core::status::FileChange]) -> Vec<&str> {
    let mut paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    paths.sort();
    paths
}

#[test]
fn each_side_lists_the_commits_the_other_lacks_and_counts_them() {
    let repo = diverged();
    let data = read_compare(&repo.git(), "main", "topic", CompareMode::Tips).unwrap();
    assert_eq!(
        data.only_in_target.iter().map(|c| c.subject.as_str()).collect::<Vec<_>>(),
        ["topic edit", "topic file"]
    );
    assert_eq!(data.only_in_base.iter().map(|c| c.subject.as_str()).collect::<Vec<_>>(), ["main only"]);
    assert_eq!((data.target_count, data.base_count), (2, 1));
    assert_eq!(data.merge_base.as_deref(), Some(repo.sh(&["rev-parse", "main~1"]).trim()));
}

#[test]
fn the_mode_decides_which_files_are_listed_and_the_lines_are_summed() {
    let repo = diverged();
    let git = repo.git();
    let tips = read_compare(&git, "main", "topic", CompareMode::Tips).unwrap();
    assert_eq!(names(&tips.files), ["a.txt", "m.txt", "t.txt"], "tips: the two trees differ in all three");
    let since = read_compare(&git, "main", "topic", CompareMode::MergeBase).unwrap();
    assert_eq!(names(&since.files), ["a.txt", "t.txt"], "since the split: only what topic changed");
    assert_eq!((since.additions, since.deletions), (4, 0));
    repo.write("m.txt", "m\nmore\n");
    repo.write("new.txt", "untracked\n");
    let tree = read_compare(&git, "topic", "main", CompareMode::WorkingTree).unwrap();
    assert!(names(&tree.files).contains(&"m.txt"), "{:?}", names(&tree.files));
}

#[test]
fn names_that_are_not_refs_are_refused_before_git_is_asked_to_diff_them() {
    let repo = diverged();
    let git = repo.git();
    for bad in ["--output=/tmp/x", "-p", "nowhere", "", "a b", "topic\n"] {
        let error = read_compare(&git, bad, "topic", CompareMode::Tips).unwrap_err();
        assert!(error.message().starts_with("fatal: Not a valid ref"), "{bad:?}: {}", error.message());
        assert!(read_merge_preview(&git, "main", bad).is_err(), "{bad:?}");
    }
    let hash = repo.sh(&["rev-parse", "topic"]).trim().to_string();
    assert!(read_compare(&git, "main", &hash, CompareMode::Tips).is_ok(), "a commit is a ref too");
    repo.sh(&["tag", "v1", "topic"]);
    assert!(read_compare(&git, "main", "v1", CompareMode::Tips).is_ok());
}

#[test]
fn a_clean_merge_is_previewed_with_what_comes_in_and_the_repository_is_not_touched() {
    let repo = diverged();
    let before = repo.sh(&["status", "--porcelain=v1", "--branch"]);
    let preview = read_merge_preview(&repo.git(), "main", "topic").unwrap();
    assert!(preview.supported && preview.conflicts.is_empty() && preview.error.is_none());
    assert_eq!((preview.incoming_count, preview.incoming.len(), preview.files, preview.fast_forward), (2, 2, 2, false));
    assert_eq!((preview.additions, preview.deletions), (4, 0));
    assert_eq!(merge_banner(&preview).unwrap().title, "Merges cleanly");
    assert_eq!(repo.sh(&["status", "--porcelain=v1", "--branch"]), before);
    assert!(repo.sh(&["branch", "--list"]).contains("topic"));
}

#[test]
fn a_merge_that_would_conflict_names_the_files_and_a_fast_forward_needs_no_trial() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    repo.commit_file("topic change", "a.txt", "topic\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("main change", "a.txt", "main\n");
    let preview = read_merge_preview(&repo.git(), "main", "topic").unwrap();
    assert_eq!(preview.conflicts, ["a.txt"]);
    let banner = merge_banner(&preview).unwrap();
    assert_eq!((banner.warns, banner.title.as_str()), (true, "Would conflict in 1 file"));

    let ahead = Repo::new();
    ahead.commit_file("base", "a.txt", "one\n");
    ahead.sh(&["checkout", "-q", "-b", "next"]);
    ahead.commit_file("more", "b.txt", "two\n");
    ahead.sh(&["checkout", "-q", "main"]);
    let forward = read_merge_preview(&ahead.git(), "main", "next").unwrap();
    assert!(forward.fast_forward && forward.conflicts.is_empty());
    assert_eq!((forward.incoming_count, forward.files), (1, 1));
}

#[test]
fn unrelated_histories_say_why_and_uncommitted_files_that_the_merge_touches_are_listed() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "--orphan", "other"]);
    repo.sh(&["rm", "-rf", "-q", "."]);
    repo.commit_file("separate", "z.txt", "z\n");
    repo.sh(&["checkout", "-q", "main"]);
    let preview = read_merge_preview(&repo.git(), "main", "other").unwrap();
    let banner = merge_banner(&preview).unwrap();
    assert_eq!((banner.warns, banner.title.as_str()), (true, "Cannot be merged"));
    assert!(preview.error.as_deref().is_some_and(|text| text.contains("unrelated histories")), "{:?}", preview.error);

    let dirty = diverged();
    dirty.write("a.txt", "mine\n");
    dirty.write("loose.txt", "x\n");
    dirty.sh(&["add", "a.txt"]);
    let preview = read_merge_preview(&dirty.git(), "main", "topic").unwrap();
    assert_eq!(preview.overlap, ["a.txt"]);
    assert_eq!((preview.staged.as_slice(), preview.uncommitted), (["a.txt".to_string()].as_slice(), 2));
}

#[test]
fn the_diff_of_a_file_between_two_sides_is_read_by_hash_and_refuses_a_name() {
    let repo = diverged();
    let git = repo.git();
    let data = read_compare(&git, "main", "topic", CompareMode::MergeBase).unwrap();
    let (base, head) = data.range().unwrap();
    assert_eq!(Some(base.as_str()), data.merge_base.as_deref());
    let file = data.files.iter().find(|file| file.path == "a.txt").unwrap().clone();
    let diff = read_diff(&git, &DiffTarget::Range { base, head, file: file.clone() }).unwrap();
    let added: Vec<&str> = diff
        .hunks
        .iter()
        .flat_map(|hunk| hunk.lines.iter())
        .filter(|line| line.text == "three")
        .map(|line| line.text.as_str())
        .collect();
    assert_eq!(added, ["three"]);

    repo.write("a.txt", "one\ntwo\nlocal\n");
    let tree = read_compare(&git, "topic", "main", CompareMode::WorkingTree).unwrap();
    let (base, head) = tree.range().unwrap();
    assert_eq!((base.as_str(), head.as_deref()), (tree.base_hash.as_str(), None));
    let file = tree.files.iter().find(|file| file.path == "a.txt").unwrap().clone();
    let diff = read_diff(&git, &DiffTarget::Range { base, head, file: file.clone() }).unwrap();
    assert!(diff.hunks.iter().flat_map(|hunk| hunk.lines.iter()).any(|line| line.text == "local"));

    let named = DiffTarget::Range { base: "main".into(), head: Some("topic".into()), file };
    assert_eq!(read_diff(&git, &named).unwrap_err().message(), "fatal: Commit main was not found.");
}
