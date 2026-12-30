mod support;

use std::os::unix::ffi::OsStrExt;
use std::sync::mpsc;
use std::time::Duration;

use atlas_core::diff_model::{DiffLineKind, DiffTarget, FileDiff};
use atlas_core::parse_diff::MAX_DIFF_LINES;
use atlas_core::read_diff::read_diff;
use atlas_core::status::{ChangeStatus, FileChange, read_parsed_status};
use support::{Repo, conflict};

fn file(path: &str, old: Option<&str>, status: ChangeStatus) -> FileChange {
    FileChange { path: path.into(), old_path: old.map(String::from), status, additions: None, deletions: None }
}

fn changed_texts(diff: &FileDiff) -> Vec<&str> {
    diff.hunks
        .iter()
        .flat_map(|hunk| &hunk.lines)
        .filter(|line| line.kind != DiffLineKind::Context)
        .map(|line| line.text.as_str())
        .collect()
}

fn base() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\ntwo\nthree\n");
    repo
}

#[test]
fn each_side_is_the_one_the_extension_compares() {
    let repo = base();
    repo.write("a.txt", "one\n2\nthree\n");
    repo.sh(&["add", "a.txt"]);
    repo.write("a.txt", "one\n2\nthree\nfour\n");
    let change = file("a.txt", None, ChangeStatus::M);
    let staged = read_diff(&repo.git(), &DiffTarget::Staged(change.clone())).unwrap();
    assert_eq!(changed_texts(&staged), ["two", "2"]);
    let unstaged = read_diff(&repo.git(), &DiffTarget::Unstaged(change)).unwrap();
    assert_eq!(changed_texts(&unstaged), ["four"]);
    assert_eq!((staged.additions, staged.deletions), (1, 1));
}

#[test]
fn a_remote_file_is_never_read_from_git_or_the_working_tree() {
    let repo = base();
    repo.write("a.txt", "changed in the working tree\n");
    let target = DiffTarget::Remote { origin: "Pull request #4".into(), file: file("a.txt", None, ChangeStatus::M) };
    let diff = read_diff(&repo.git(), &target).unwrap();
    assert!(diff.hunks.is_empty());
    assert_eq!(diff.note.as_deref(), Some("This file is read from the host, not from git"));
}

#[test]
fn a_rename_is_followed_when_both_paths_are_given() {
    let repo = Repo::new();
    repo.commit_file("base", "old.txt", "a\nb\nc\nd\n");
    repo.sh(&["mv", "old.txt", "new.txt"]);
    repo.write("new.txt", "a\nb\nc\nD\n");
    repo.sh(&["add", "new.txt"]);
    let diff = read_diff(&repo.git(), &DiffTarget::Staged(file("new.txt", Some("old.txt"), ChangeStatus::R))).unwrap();
    assert_eq!((diff.additions, diff.deletions), (1, 1));
    assert_eq!(diff.old_path.as_deref(), Some("old.txt"));
}

#[test]
fn a_deleted_file_is_all_removed_and_a_name_with_a_space_or_accent_is_found() {
    let repo = base();
    repo.commit_file("odd", "caf\u{e9} au lait.txt", "x\ny\n");
    std::fs::remove_file(repo.path.join("caf\u{e9} au lait.txt")).unwrap();
    let diff =
        read_diff(&repo.git(), &DiffTarget::Unstaged(file("caf\u{e9} au lait.txt", None, ChangeStatus::D))).unwrap();
    assert_eq!((diff.additions, diff.deletions), (0, 2));
}

#[test]
fn an_untracked_file_is_all_added_and_a_binary_one_is_not_shown() {
    let repo = base();
    repo.write("n.txt", "one\ntwo\n");
    std::fs::write(repo.path.join("p.bin"), [0x89, 0x50, 0x00, 0x01]).unwrap();
    repo.write("one.txt", "just one\n");
    let text = read_diff(&repo.git(), &DiffTarget::Untracked(file("n.txt", None, ChangeStatus::U))).unwrap();
    assert_eq!(text.additions, 2);
    assert_eq!(text.hunks[0].header, "New file, 2 lines");
    let single = read_diff(&repo.git(), &DiffTarget::Untracked(file("one.txt", None, ChangeStatus::U))).unwrap();
    assert_eq!(single.hunks[0].header, "New file, 1 line");
    assert_eq!(text.hunks[0].lines.iter().map(|l| l.new_number).collect::<Vec<_>>(), [Some(1), Some(2)]);
    let binary = read_diff(&repo.git(), &DiffTarget::Untracked(file("p.bin", None, ChangeStatus::U))).unwrap();
    assert!(binary.binary && binary.hunks.is_empty());
    let gone = read_diff(&repo.git(), &DiffTarget::Untracked(file("missing.txt", None, ChangeStatus::U))).unwrap();
    assert_eq!(gone.note.as_deref(), Some("The file is not in the working tree"));
}

#[test]
fn an_empty_file_a_folder_and_a_too_large_file_say_so() {
    let repo = base();
    repo.write("empty.txt", "");
    std::fs::create_dir(repo.path.join("dir")).unwrap();
    std::fs::write(repo.path.join("huge.txt"), vec![b'x'; 2 * 1024 * 1024 + 1]).unwrap();
    let note =
        |path: &str| read_diff(&repo.git(), &DiffTarget::Untracked(file(path, None, ChangeStatus::U))).unwrap().note;
    assert_eq!(note("empty.txt").as_deref(), Some("Empty file"));
    assert_eq!(note("dir").as_deref(), Some("A folder"));
    assert_eq!(note("huge.txt").as_deref(), Some("File too large to show"));
}

#[test]
fn a_file_longer_than_the_panel_draws_is_cut_and_still_counted() {
    let repo = base();
    let lines = MAX_DIFF_LINES + 100;
    repo.write("long.txt", &"line\n".repeat(lines));
    let diff = read_diff(&repo.git(), &DiffTarget::Untracked(file("long.txt", None, ChangeStatus::U))).unwrap();
    assert!(diff.truncated);
    assert_eq!(diff.hunks[0].lines.len(), MAX_DIFF_LINES);
    assert_eq!(diff.additions as usize, lines);
    // The same cut for a tracked file that changed this much.
    repo.commit_file("long", "tracked.txt", &"a\n".repeat(lines));
    repo.write("tracked.txt", &"b\n".repeat(lines));
    let tracked = read_diff(&repo.git(), &DiffTarget::Unstaged(file("tracked.txt", None, ChangeStatus::M))).unwrap();
    assert!(tracked.truncated);
    assert_eq!(tracked.hunks.iter().map(|h| h.lines.len()).sum::<usize>(), MAX_DIFF_LINES);
}

// A pipe is never opened, since reading one blocks until something writes to it, and a link shows where it points instead of what
// is there: that file may lie outside the repository.
#[test]
fn a_pipe_is_not_opened_and_a_link_is_not_followed() {
    let repo = base();
    let fifo = std::ffi::CString::new(repo.path.join("pipe").as_os_str().as_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o644) }, 0);
    std::fs::write(repo.root.join("outside.txt"), "secret\n").unwrap();
    std::os::unix::fs::symlink("../outside.txt", repo.path.join("link")).unwrap();

    let git = repo.git();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let read = |path: &str| read_diff(&git, &DiffTarget::Untracked(file(path, None, ChangeStatus::U))).unwrap();
        let _ = tx.send((read("pipe"), read("link")));
    });
    let (pipe, link) = rx.recv_timeout(Duration::from_secs(10)).expect("reading a pipe must not block");
    assert_eq!(pipe.note.as_deref(), Some("Not a regular file"));
    let shown: Vec<&str> = link.hunks.iter().flat_map(|h| &h.lines).map(|l| l.text.as_str()).collect();
    assert_eq!(shown, ["../outside.txt"]);
}

#[test]
fn a_conflicted_file_shows_its_markers() {
    let repo = conflict("merge");
    let status = read_parsed_status(&repo.git()).unwrap();
    let conflicted = status.conflicted.first().expect("a conflicted file").clone();
    let diff = read_diff(&repo.git(), &DiffTarget::Conflicted(conflicted)).unwrap();
    let lines: Vec<_> = diff.hunks.iter().flat_map(|h| &h.lines).collect();
    let marked: Vec<String> =
        lines.iter().filter(|l| l.kind == DiffLineKind::Conflict).map(|l| l.text.chars().take(7).collect()).collect();
    assert_eq!(marked, ["<<<<<<<", "=======", ">>>>>>>"]);
    assert!(lines.iter().any(|l| l.kind == DiffLineKind::Context));
    assert_eq!(diff.additions, 0);
}

#[test]
fn a_folder_that_is_not_a_repository_is_an_error_not_an_empty_diff() {
    let dir = std::env::temp_dir().join(format!("atlas-notrepo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let result = read_diff(
        &atlas_core::Git::new(&dir).with_env("GIT_CEILING_DIRECTORIES", "/"),
        &DiffTarget::Unstaged(file("a.txt", None, ChangeStatus::M)),
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(result.is_err());
}
