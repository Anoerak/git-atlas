mod support;

use atlas_core::avatar_key::avatar_key;
use atlas_core::commit_detail::{CommitView, read_commit};
use atlas_core::diff_model::{DiffLineKind, DiffTarget};
use atlas_core::read_diff::read_diff;
use atlas_core::status::{ChangeStatus, FileChange};
use support::Repo;
use support::commit_parity::{available, same_commits};

struct Fixture {
    repo: Repo,
    root: String,
    second: String,
    merge: String,
    empty: String,
}

fn head(repo: &Repo) -> String {
    repo.sh(&["rev-parse", "HEAD"]).trim().to_string()
}

// A root commit with a multi-line message, then one that modifies, renames, deletes, adds and changes a binary file, a merge, and an
// empty commit.
fn fixture() -> Fixture {
    let repo = Repo::new();
    repo.write("a.txt", "one\ntwo\n");
    repo.write("dir/b.txt", &(0..20).map(|n| format!("line {n}\n")).collect::<String>());
    repo.write("caf\u{e9} au lait.txt", "bye\n");
    repo.write("-dash.txt", "starts with a dash\n");
    std::fs::write(repo.path.join("bin.dat"), [0u8, 1, 2]).unwrap();
    repo.sh(&["add", "-A"]);
    repo.sh(&["commit", "-q", "-m", "Add the files", "-m", "A body with\ntwo lines.\n\n- and a list"]);
    let root = head(&repo);

    repo.write("a.txt", "one\ntwo\nthree\nfour\n");
    repo.sh(&["mv", "dir/b.txt", "dir/renamed.txt"]);
    repo.write(
        "dir/renamed.txt",
        &(0..20).map(|n| if n == 5 { "changed\n".to_string() } else { format!("line {n}\n") }).collect::<String>(),
    );
    repo.sh(&["rm", "-q", "caf\u{e9} au lait.txt"]);
    repo.write("new.txt", "fresh\n");
    std::fs::write(repo.path.join("bin.dat"), [0u8, 9, 9, 9]).unwrap();
    repo.sh(&["add", "-A"]);
    repo.sh(&["commit", "-q", "-m", "Change a bit of everything"]);
    let second = head(&repo);

    repo.sh(&["checkout", "-q", "-b", "feature"]);
    repo.commit_file("Feature work", "feature.txt", "from the side\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("Main work", "main.txt", "from main\n");
    repo.sh(&["merge", "-q", "--no-ff", "-m", "Merge feature", "feature"]);
    let merge = head(&repo);

    repo.sh(&["commit", "-q", "--allow-empty", "-m", "Nothing changed"]);
    let empty = head(&repo);
    Fixture { repo, root, second, merge, empty }
}

fn view(fixture: &Fixture, hash: &str) -> CommitView {
    read_commit(&fixture.repo.git(), hash).unwrap()
}

fn find<'a>(view: &'a CommitView, path: &str) -> &'a FileChange {
    view.files
        .iter()
        .find(|file| file.path == path)
        .unwrap_or_else(|| panic!("{path} is not in {:?}", view.files.iter().map(|f| &f.path).collect::<Vec<_>>()))
}

#[test]
fn a_root_commit_lists_every_file_as_added_against_the_empty_tree() {
    let f = fixture();
    let root = view(&f, &f.root);
    assert!(root.detail.parents.is_empty());
    assert_eq!(root.detail.subject, "Add the files");
    assert_eq!(root.detail.body, "A body with\ntwo lines.\n\n- and a list");
    assert_eq!(
        (root.detail.author_name.as_str(), root.detail.committer_name.as_str()),
        ("Ada Lovelace", "Ada Lovelace")
    );
    assert_eq!(root.author_avatar, avatar_key("ada@example.com"));
    assert_eq!(root.files.len(), 5);
    assert!(root.files.iter().all(|file| file.status == ChangeStatus::A));
    let a = find(&root, "a.txt");
    assert_eq!((a.additions, a.deletions), (Some(2), Some(0)));
    assert_eq!(find(&root, "caf\u{e9} au lait.txt").additions, Some(1));
    assert_eq!(find(&root, "-dash.txt").additions, Some(1));
    let binary = find(&root, "bin.dat");
    assert_eq!((binary.additions, binary.deletions), (None, None));
}

#[test]
fn a_later_commit_shows_modified_renamed_deleted_added_and_binary_files_against_its_parent() {
    let f = fixture();
    let second = view(&f, &f.second);
    assert_eq!(second.detail.parents, std::slice::from_ref(&f.root));
    assert_eq!(second.detail.body, "");
    let a = find(&second, "a.txt");
    assert_eq!((a.status, a.additions, a.deletions), (ChangeStatus::M, Some(2), Some(0)));
    let renamed = find(&second, "dir/renamed.txt");
    assert_eq!((renamed.status, renamed.old_path.as_deref()), (ChangeStatus::R, Some("dir/b.txt")));
    assert_eq!((renamed.additions, renamed.deletions), (Some(1), Some(1)));
    assert_eq!(find(&second, "caf\u{e9} au lait.txt").status, ChangeStatus::D);
    assert_eq!(find(&second, "new.txt").status, ChangeStatus::A);
    let binary = find(&second, "bin.dat");
    assert_eq!((binary.status, binary.additions), (ChangeStatus::M, None));
    assert!(
        second.files.iter().all(|file| file.path != "dir/b.txt"),
        "the old name of a rename is not a file of its own"
    );
}

#[test]
fn a_merge_is_shown_against_its_first_parent_and_an_empty_commit_has_no_files() {
    let f = fixture();
    let merge = view(&f, &f.merge);
    assert_eq!(merge.detail.parents.len(), 2);
    assert_eq!(merge.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(), ["feature.txt"]);
    assert_eq!(merge.files[0].status, ChangeStatus::A);
    assert!(view(&f, &f.empty).files.is_empty());
}

#[test]
fn a_name_that_is_not_a_commit_is_an_error_and_an_option_is_never_run() {
    let f = fixture();
    let git = f.repo.git();
    assert!(read_commit(&git, &"0".repeat(40)).is_err());
    let marker = f.repo.root.join("must-not-exist");
    let option = format!("--output={}", marker.display());
    assert!(read_commit(&git, &option).is_err());
    let file = find(&view(&f, &f.second), "a.txt").clone();
    let target = DiffTarget::Commit { hash: option, parent: None, file: file.clone() };
    assert!(read_diff(&git, &target).is_err());
    let target = DiffTarget::Commit { hash: f.second.clone(), parent: Some("--output=x".into()), file };
    assert!(read_diff(&git, &target).is_err());
    assert!(!marker.exists());
}

#[test]
fn the_diff_of_a_commit_file_is_against_the_parent_or_the_empty_tree() {
    let f = fixture();
    let git = f.repo.git();
    let second = view(&f, &f.second);
    let on = |parent: Option<&str>, hash: &str, file: &FileChange| {
        read_diff(&git, &DiffTarget::Commit { hash: hash.into(), parent: parent.map(String::from), file: file.clone() })
            .unwrap()
    };

    let modified = on(Some(&f.root), &f.second, find(&second, "a.txt"));
    assert_eq!((modified.additions, modified.deletions), (2, 0));
    let added: Vec<&str> = modified
        .hunks
        .iter()
        .flat_map(|hunk| &hunk.lines)
        .filter(|line| line.kind == DiffLineKind::Added)
        .map(|line| line.text.as_str())
        .collect();
    assert_eq!(added, ["three", "four"]);

    // Both names are asked for, so git pairs the rename and the diff is the one change inside it.
    let renamed = on(Some(&f.root), &f.second, find(&second, "dir/renamed.txt"));
    assert_eq!((renamed.additions, renamed.deletions), (1, 1));

    let binary = on(Some(&f.root), &f.second, find(&second, "bin.dat"));
    assert!(binary.binary);

    let root = view(&f, &f.root);
    let first = on(None, &f.root, find(&root, "a.txt"));
    assert_eq!((first.additions, first.deletions), (2, 0));
    assert!(
        first
            .hunks
            .iter()
            .flat_map(|hunk| &hunk.lines)
            .all(|line| line.kind == DiffLineKind::Added || line.kind == DiffLineKind::Note)
    );
    let unicode = on(None, &f.root, find(&root, "caf\u{e9} au lait.txt"));
    assert_eq!(unicode.additions, 1);
}

#[test]
fn commits_equal_what_the_extension_reads() {
    if !available() {
        return;
    }
    let f = fixture();
    let views: Vec<CommitView> = [&f.root, &f.second, &f.merge, &f.empty].iter().map(|hash| view(&f, hash)).collect();
    same_commits(&f.repo.path, &views, "commit details");
    let busy = support::busy();
    let git = busy.git();
    let hashes: Vec<String> = busy.sh(&["rev-list", "--all", "--max-count=12"]).lines().map(String::from).collect();
    let views: Vec<CommitView> = hashes.iter().map(|hash| read_commit(&git, hash).unwrap()).collect();
    same_commits(&busy.path, &views, "busy repository");
}
