mod support;

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::process::Command;

use atlas_core::status::read_parsed_status;
use atlas_core::worktree_actions::{DiscardTarget, commit, commit_message, discard, discard_question, stage, unstage};
use atlas_core::{ActionError, CancelToken, Git};
use support::Repo;

fn paths(list: &[&str]) -> Vec<String> {
    list.iter().map(|path| path.to_string()).collect()
}

fn staged(repo: &Repo) -> Vec<String> {
    let mut names: Vec<String> =
        read_parsed_status(&repo.git()).unwrap().staged.into_iter().map(|file| file.path).collect();
    names.sort();
    names
}

fn head(repo: &Repo) -> String {
    repo.sh(&["rev-parse", "HEAD"]).trim().to_string()
}

fn refused(result: Result<(), ActionError>) -> String {
    match result {
        Err(ActionError::Refused(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn hook(repo: &Repo, name: &str, script: &str) {
    let file = repo.path.join(".git/hooks").join(name);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, format!("#!/bin/sh\n{script}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
}

fn base() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo
}

#[test]
fn names_with_pattern_characters_are_staged_as_themselves() {
    let repo = base();
    for name in [
        "*.rs",
        "x.rs",
        "a[1].txt",
        "a1.txt",
        ":colon",
        "-dash",
        "with space.txt",
        "\u{e9}t\u{e9}.txt",
        "two\nlines.txt",
    ] {
        repo.write(name, "x\n");
    }
    let chosen =
        paths(&["*.rs", "a[1].txt", ":colon", "-dash", "with space.txt", "\u{e9}t\u{e9}.txt", "two\nlines.txt"]);
    stage(&repo.git(), &chosen).unwrap();
    let mut expected = chosen.clone();
    expected.sort();
    assert_eq!(staged(&repo), expected, "x.rs and a1.txt were not chosen");
    unstage(&repo.git(), &paths(&["*.rs", "a[1].txt"])).unwrap();
    let left = staged(&repo);
    assert!(!left.contains(&"*.rs".to_string()) && !left.contains(&"a[1].txt".to_string()), "{left:?}");
    assert!(left.contains(&"-dash".to_string()) && left.contains(&":colon".to_string()), "{left:?}");
}

#[test]
fn a_pattern_stages_one_file_not_everything_it_would_match() {
    let repo = base();
    repo.write("*.rs", "x\n");
    repo.write("other.rs", "x\n");
    repo.write("a1.txt", "x\n");
    repo.write("a[1].txt", "x\n");
    stage(&repo.git(), &paths(&["*.rs"])).unwrap();
    assert_eq!(staged(&repo), ["*.rs"]);
    stage(&repo.git(), &paths(&["a[1].txt"])).unwrap();
    assert_eq!(staged(&repo), ["*.rs", "a[1].txt"]);
}

#[test]
fn a_deleted_file_is_staged_as_a_deletion_and_an_empty_list_does_nothing() {
    let repo = base();
    fs::remove_file(repo.path.join("a.txt")).unwrap();
    stage(&repo.git(), &[]).unwrap();
    assert!(staged(&repo).is_empty());
    stage(&repo.git(), &paths(&["a.txt"])).unwrap();
    assert_eq!(staged(&repo), ["a.txt"]);
    unstage(&repo.git(), &[]).unwrap();
    assert_eq!(staged(&repo), ["a.txt"]);
}

#[test]
fn a_rename_is_put_back_by_unstaging_both_of_its_paths() {
    let repo = base();
    repo.sh(&["mv", "a.txt", "b.txt"]);
    let status = read_parsed_status(&repo.git()).unwrap();
    assert_eq!((status.staged[0].path.as_str(), status.staged[0].old_path.as_deref()), ("b.txt", Some("a.txt")));
    unstage(&repo.git(), &paths(&["b.txt"])).unwrap();
    assert_eq!(staged(&repo), ["a.txt"], "the new name alone leaves the deletion staged");
    unstage(&repo.git(), &paths(&["a.txt", "b.txt"])).unwrap();
    assert!(staged(&repo).is_empty());
}

#[test]
fn unstaging_works_before_the_first_commit() {
    let repo = Repo::new();
    repo.write("first.txt", "x\n");
    stage(&repo.git(), &paths(&["first.txt"])).unwrap();
    assert_eq!(staged(&repo), ["first.txt"]);
    unstage(&repo.git(), &paths(&["first.txt"])).unwrap();
    assert!(staged(&repo).is_empty());
}

#[test]
fn a_list_longer_than_the_limit_on_arguments_is_staged() {
    let repo = base();
    let limit: usize = String::from_utf8(Command::new("getconf").arg("ARG_MAX").output().unwrap().stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap_or(2 << 20);
    let long = "x".repeat(190);
    let count = limit / (long.len() + 8) + 500;
    let names: Vec<String> = (0..count).map(|n| format!("d/{n:06}_{long}")).collect();
    fs::create_dir_all(repo.path.join("d")).unwrap();
    for name in &names {
        fs::write(repo.path.join(name), "").unwrap();
    }
    assert!(names.iter().map(|name| name.len() + 1).sum::<usize>() > limit, "the list must be longer than the limit");
    stage(&repo.git(), &names).unwrap();
    assert_eq!(staged(&repo).len(), count);
    unstage(&repo.git(), &names).unwrap();
    assert!(staged(&repo).is_empty());
}

#[test]
fn a_commit_needs_a_message_and_something_staged() {
    let repo = base();
    repo.write("b.txt", "b\n");
    stage(&repo.git(), &paths(&["b.txt"])).unwrap();
    assert_eq!(refused(commit(&repo.git(), "  \n ", false)), "Enter a commit message.");
    repo.sh(&["reset", "-q"]);
    assert_eq!(refused(commit(&repo.git(), "message", false)), "Nothing is staged. Stage some changes first.");
    assert_eq!(repo.sh(&["rev-list", "--count", "HEAD"]).trim(), "1");
}

#[test]
fn a_commit_keeps_the_message_as_written_and_leaves_what_is_not_staged() {
    let repo = base();
    repo.write("b.txt", "b\n");
    repo.write("c.txt", "c\n");
    repo.write("a.txt", "changed\n");
    stage(&repo.git(), &paths(&["b.txt"])).unwrap();
    commit(&repo.git(), "\n  Subject line\n\n# not a comment\nbody\n\n\n", false).unwrap();
    assert_eq!(commit_message(&repo.git(), "HEAD").unwrap(), "Subject line\n\n# not a comment\nbody");
    assert_eq!(repo.sh(&["show", "--name-only", "--format=", "HEAD"]).trim(), "b.txt");
    let status = read_parsed_status(&repo.git()).unwrap();
    assert!(status.staged.is_empty());
    assert_eq!(status.changed.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["a.txt"]);
    assert_eq!(status.untracked.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["c.txt"]);
}

#[test]
fn the_first_commit_of_an_unborn_branch_is_made() {
    let repo = Repo::new();
    repo.write("first.txt", "x\n");
    stage(&repo.git(), &paths(&["first.txt"])).unwrap();
    commit(&repo.git(), "root", false).unwrap();
    assert_eq!(commit_message(&repo.git(), "HEAD").unwrap(), "root");
}

#[test]
fn amending_with_an_empty_message_keeps_the_old_one_and_with_a_message_replaces_it() {
    let repo = base();
    repo.write("b.txt", "b\n");
    stage(&repo.git(), &paths(&["b.txt"])).unwrap();
    let before = head(&repo);
    commit(&repo.git(), "", true).unwrap();
    assert_ne!(head(&repo), before, "the commit was made again with b.txt in it");
    assert_eq!(commit_message(&repo.git(), "HEAD").unwrap(), "base");
    assert_eq!(repo.sh(&["rev-list", "--count", "HEAD"]).trim(), "1");
    commit(&repo.git(), "new words\n\nmore", true).unwrap();
    assert_eq!(commit_message(&repo.git(), "HEAD").unwrap(), "new words\n\nmore");
    assert_eq!(repo.sh(&["rev-list", "--count", "HEAD"]).trim(), "1");
}

#[test]
fn a_failing_hook_stops_the_commit_and_what_it_printed_comes_back() {
    let repo = base();
    repo.write("b.txt", "b\n");
    stage(&repo.git(), &paths(&["b.txt"])).unwrap();
    hook(&repo, "pre-commit", "echo 'lint: line one' >&2\necho 'lint: line two' >&2\nexit 1");
    let before = head(&repo);
    let error = commit(&repo.git(), "will not happen", false).unwrap_err();
    assert!(matches!(error, ActionError::Git(_)));
    let output = error.output().expect("more than one line was printed");
    assert!(output.contains("lint: line one") && output.contains("lint: line two"), "{output}");
    assert!(!error.message().is_empty());
    assert_eq!(head(&repo), before);
    assert_eq!(staged(&repo), ["b.txt"], "the staged file stays staged");
}

#[test]
fn a_commit_without_an_identity_says_so_instead_of_guessing_one() {
    let repo = base();
    repo.write("b.txt", "b\n");
    stage(&repo.git(), &paths(&["b.txt"])).unwrap();
    let nobody = Git::new(&repo.path)
        .with_env("GIT_CONFIG_GLOBAL", "/dev/null")
        .with_env("GIT_CONFIG_SYSTEM", "/dev/null")
        .with_env("GIT_CONFIG_COUNT", "1")
        .with_env("GIT_CONFIG_KEY_0", "user.useConfigOnly")
        .with_env("GIT_CONFIG_VALUE_0", "true");
    let error = commit(&nobody, "no author", false).unwrap_err();
    assert!(matches!(error, ActionError::Git(_)), "{error}");
    assert!(
        error.output().is_some_and(|text| text.contains("user.email")),
        "git's hint on how to set an identity: {:?}",
        error.output()
    );
    assert_eq!(repo.sh(&["rev-list", "--count", "HEAD"]).trim(), "1");
}

#[test]
fn a_commit_stops_when_the_window_is_closed() {
    let repo = base();
    repo.write("b.txt", "b\n");
    stage(&repo.git(), &paths(&["b.txt"])).unwrap();
    hook(&repo, "pre-commit", "sleep 20");
    let token = CancelToken::new();
    let git = repo.git().with_cancel(token.clone());
    let started = std::time::Instant::now();
    let worker = std::thread::spawn(move || commit(&git, "slow", false));
    std::thread::sleep(std::time::Duration::from_millis(400));
    token.cancel();
    let error = worker.join().unwrap().unwrap_err();
    assert!(error.is_cancelled(), "{error}");
    assert!(started.elapsed().as_secs() < 5, "the hook was stopped, not waited for");
    assert_eq!(repo.sh(&["rev-list", "--count", "HEAD"]).trim(), "1");
}

fn target(path: &str, untracked: bool) -> DiscardTarget {
    DiscardTarget { path: path.into(), untracked, added: false, old_path: None }
}

// The targets as the Changes list makes them, from git's own status.
fn changes(repo: &Repo) -> Vec<DiscardTarget> {
    let status = read_parsed_status(&repo.git()).unwrap();
    status.changed.iter().map(|file| DiscardTarget::new(file, false)).collect()
}

fn porcelain(repo: &Repo) -> String {
    repo.sh(&["status", "--porcelain", "--untracked-files=all"])
}

#[test]
fn a_discard_deletes_a_file_that_was_added_with_intent_to_add() {
    let repo = base();
    repo.write("new/deep/n.txt", "new\n");
    repo.write("*.txt", "odd\n");
    repo.sh(&["--literal-pathspecs", "add", "-N", "new/deep/n.txt", "*.txt"]);
    repo.write("a.txt", "edited\n");
    let targets: Vec<DiscardTarget> = changes(&repo).into_iter().filter(|target| target.path != "a.txt").collect();
    assert_eq!(targets.len(), 2);
    discard(&repo.git(), &targets).unwrap();
    assert!(!repo.path.join("new/deep/n.txt").exists(), "deleted, not left empty");
    assert!(!repo.path.join("*.txt").exists());
    assert_eq!(porcelain(&repo), " M a.txt\n", "the `*` did not match its neighbours");
}

#[test]
fn a_discard_gives_a_file_renamed_with_intent_to_add_its_old_name_back() {
    let repo = base();
    fs::rename(repo.path.join("a.txt"), repo.path.join("b.txt")).unwrap();
    repo.sh(&["add", "-N", "b.txt"]);
    let targets = changes(&repo);
    assert_eq!((targets[0].path.as_str(), targets[0].old_path.as_deref()), ("b.txt", Some("a.txt")));
    discard(&repo.git(), &targets).unwrap();
    assert!(!repo.path.join("b.txt").exists());
    assert_eq!(fs::read_to_string(repo.path.join("a.txt")).unwrap(), "one\n");
    assert_eq!(porcelain(&repo), "");
}

#[test]
fn a_discard_of_a_copy_deletes_the_copy_and_leaves_its_source() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\ntwo\nthree\n");
    repo.sh(&["config", "status.renames", "copies"]);
    repo.write("c.txt", "one\ntwo\nthree\n");
    repo.write("a.txt", "one\ntwo\nthree\nfour\n");
    repo.sh(&["add", "-N", "c.txt"]);
    let targets: Vec<DiscardTarget> = changes(&repo).into_iter().filter(|target| target.path == "c.txt").collect();
    assert!(targets[0].added && targets[0].old_path.is_none(), "{targets:?}");
    discard(&repo.git(), &targets).unwrap();
    assert!(!repo.path.join("c.txt").exists());
    assert_eq!(porcelain(&repo), " M a.txt\n");
}

#[test]
fn a_discard_of_an_edit_after_a_staged_rename_keeps_the_rename() {
    let repo = base();
    repo.sh(&["mv", "a.txt", "b.txt"]);
    repo.write("b.txt", "one\nand more\n");
    discard(&repo.git(), &changes(&repo)).unwrap();
    assert_eq!(fs::read_to_string(repo.path.join("b.txt")).unwrap(), "one\n");
    assert!(!repo.path.join("a.txt").exists());
    assert_eq!(porcelain(&repo), "R  a.txt -> b.txt\n");
}

#[test]
fn a_discard_does_not_delete_a_folder_standing_at_a_renamed_files_old_name() {
    let repo = base();
    repo.commit_file("second", "notes.txt", "notes\n");
    fs::rename(repo.path.join("a.txt"), repo.path.join("b.txt")).unwrap();
    repo.sh(&["add", "-N", "b.txt"]);
    repo.write("a.txt/mine.txt", "mine\n");
    repo.write("notes.txt", "edited\n");
    assert_eq!(
        refused(discard(&repo.git(), &changes(&repo))),
        "Nothing was discarded: restoring a.txt would delete the folder now at a.txt. Move it first."
    );
    assert_eq!(fs::read_to_string(repo.path.join("a.txt/mine.txt")).unwrap(), "mine\n");
    assert_eq!(fs::read_to_string(repo.path.join("notes.txt")).unwrap(), "edited\n", "nothing else is touched");
    assert_eq!(fs::read_to_string(repo.path.join("b.txt")).unwrap(), "one\n");

    fs::rename(repo.path.join("a.txt"), repo.path.join("moved away")).unwrap();
    discard(&repo.git(), &changes(&repo)).unwrap();
    assert_eq!(fs::read_to_string(repo.path.join("a.txt")).unwrap(), "one\n");
    assert_eq!(fs::read_to_string(repo.path.join("notes.txt")).unwrap(), "notes\n");
    assert!(!repo.path.join("b.txt").exists());
}

#[test]
fn a_discard_does_not_delete_what_stands_where_a_folder_of_the_old_name_was() {
    for link in [false, true] {
        let repo = Repo::new();
        repo.commit_file("base", "dir/sub/in.txt", "in\n");
        fs::rename(repo.path.join("dir/sub/in.txt"), repo.path.join("moved.txt")).unwrap();
        fs::remove_dir(repo.path.join("dir/sub")).unwrap();
        if link {
            // The folder it points to holds the same name: the link is not followed.
            repo.write_in(&repo.root, "other/in.txt", "theirs\n");
            symlink(repo.root.join("other"), repo.path.join("dir/sub")).unwrap();
        } else {
            repo.write("dir/sub", "mine\n");
        }
        repo.sh(&["add", "-N", "moved.txt"]);
        assert_eq!(
            refused(discard(&repo.git(), &changes(&repo))),
            "Nothing was discarded: restoring dir/sub/in.txt would delete the file now at dir/sub. Move it first.",
            "link: {link}"
        );
        let standing = fs::symlink_metadata(repo.path.join("dir/sub")).unwrap();
        assert!(!standing.is_dir() && standing.file_type().is_symlink() == link);
        assert_eq!(fs::read_to_string(repo.path.join("moved.txt")).unwrap(), "in\n");
    }
}

#[test]
fn a_discard_does_not_delete_what_stands_in_the_way_of_a_deleted_file() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.commit_file("second", "dir/in.txt", "in\n");
    fs::remove_file(repo.path.join("a.txt")).unwrap();
    repo.write("a.txt/mine.txt", "mine\n");
    assert_eq!(
        refused(discard(&repo.git(), &changes(&repo))),
        "Nothing was discarded: restoring a.txt would delete the folder now at a.txt. Move it first."
    );
    assert_eq!(fs::read_to_string(repo.path.join("a.txt/mine.txt")).unwrap(), "mine\n");

    fs::rename(repo.path.join("a.txt"), repo.path.join("moved away")).unwrap();
    fs::remove_dir_all(repo.path.join("dir")).unwrap();
    repo.write("dir", "mine\n");
    assert_eq!(
        refused(discard(&repo.git(), &changes(&repo))),
        "Nothing was discarded: restoring dir/in.txt would delete the file now at dir. Move it first."
    );
    assert_eq!(fs::read_to_string(repo.path.join("dir")).unwrap(), "mine\n");
    assert!(!repo.path.join("a.txt").exists(), "nothing else is touched");
}

#[test]
fn a_discard_is_not_stopped_by_a_submodule_which_is_a_folder_by_nature() {
    let library = base();
    let repo = base();
    let from = library.path.to_str().unwrap();
    repo.sh(&["-c", "protocol.file.allow=always", "submodule", "add", "-q", from, "sub"]);
    repo.sh(&["commit", "-q", "-m", "add sub"]);
    repo.sh_in(&repo.path.join("sub"), &["commit", "-q", "--allow-empty", "-m", "ahead"]);
    repo.write("a.txt", "edited\n");
    let targets = changes(&repo);
    assert_eq!(targets.len(), 2, "{targets:?}");
    discard(&repo.git(), &targets).unwrap();
    assert_eq!(fs::read_to_string(repo.path.join("a.txt")).unwrap(), "one\n");
    assert!(repo.path.join("sub/a.txt").exists(), "the submodule stays as it is");
}

#[test]
fn a_discard_does_not_empty_a_folder_that_has_taken_an_untracked_files_place() {
    let repo = base();
    repo.write("n", "new\n");
    repo.write("a.txt", "edited\n");
    // The list was read while `n` was a file.
    let listed = [target("a.txt", false), target("n", true)];
    fs::remove_file(repo.path.join("n")).unwrap();
    repo.write("n/kept.txt", "kept\n");
    assert_eq!(
        refused(discard(&repo.git(), &listed)),
        "Nothing was discarded: n is a folder now. Look at it again before discarding."
    );
    assert_eq!(fs::read_to_string(repo.path.join("n/kept.txt")).unwrap(), "kept\n");
    assert_eq!(fs::read_to_string(repo.path.join("a.txt")).unwrap(), "edited\n", "nothing else is touched");
}

#[test]
fn a_discard_does_not_delete_through_a_folder_of_an_added_file_that_became_a_link() {
    let repo = base();
    repo.write("dir/n.txt", "new\n");
    repo.sh(&["add", "-N", "dir/n.txt"]);
    repo.write("a.txt", "edited\n");
    // The list was read while `dir` was a folder.
    let listed = changes(&repo);
    repo.write_in(&repo.root, "other/n.txt", "theirs\n");
    fs::remove_dir_all(repo.path.join("dir")).unwrap();
    symlink(repo.root.join("other"), repo.path.join("dir")).unwrap();
    let result = discard(&repo.git(), &listed);
    assert_eq!(fs::read_to_string(repo.root.join("other/n.txt")).ok().as_deref(), Some("theirs\n"));
    assert_eq!(refused(result), "Nothing was discarded: dir is a file now. Look at it again before discarding.");
    assert_eq!(fs::read_to_string(repo.path.join("a.txt")).unwrap(), "edited\n", "nothing else is touched");
}

#[test]
fn a_discard_touches_nothing_when_a_folder_has_taken_an_added_files_place() {
    let repo = base();
    repo.write("n", "new\n");
    repo.sh(&["add", "-N", "n"]);
    repo.write("a.txt", "edited\n");
    let listed = changes(&repo);
    fs::remove_file(repo.path.join("n")).unwrap();
    repo.write("n/kept.txt", "kept\n");
    let result = discard(&repo.git(), &listed);
    assert_eq!(fs::read_to_string(repo.path.join("a.txt")).unwrap(), "edited\n", "nothing else is touched");
    assert_eq!(refused(result), "Nothing was discarded: n is a folder now. Look at it again before discarding.");
    assert_eq!(fs::read_to_string(repo.path.join("n/kept.txt")).unwrap(), "kept\n");
}

#[test]
fn a_discard_takes_a_repository_of_its_own_which_clean_leaves_alone() {
    let repo = base();
    repo.sh(&["init", "-q", "nested"]);
    repo.write("nested/k.txt", "kept\n");
    let untracked = read_parsed_status(&repo.git()).unwrap().untracked;
    let targets: Vec<DiscardTarget> = untracked.iter().map(|file| DiscardTarget::new(file, true)).collect();
    assert_eq!(targets[0].path, "nested/");
    discard(&repo.git(), &targets).unwrap();
    assert!(repo.path.join("nested/k.txt").exists());
}

#[test]
fn a_discard_refuses_an_old_name_that_leaves_the_repository() {
    let repo = base();
    fs::rename(repo.path.join("a.txt"), repo.path.join("b.txt")).unwrap();
    repo.sh(&["add", "-N", "b.txt"]);
    for bad in ["../outside.txt", "/etc/hostname", ".git/config", ""] {
        let mut targets = changes(&repo);
        targets[0].old_path = Some(bad.into());
        let _ = refused(discard(&repo.git(), &targets));
    }
    assert!(repo.path.join("b.txt").exists(), "nothing is done when one name is refused");
}

#[test]
fn a_discard_puts_tracked_files_back_and_deletes_untracked_ones() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.commit_file("second", "gone.txt", "kept\n");
    repo.write("a.txt", "changed\n");
    fs::remove_file(repo.path.join("gone.txt")).unwrap();
    repo.write("new/deep/n.txt", "new\n");
    repo.write("keep.txt", "not asked for\n");
    discard(&repo.git(), &[target("a.txt", false), target("gone.txt", false), target("new/deep/n.txt", true)]).unwrap();
    assert_eq!(fs::read_to_string(repo.path.join("a.txt")).unwrap(), "one\n");
    assert_eq!(fs::read_to_string(repo.path.join("gone.txt")).unwrap(), "kept\n", "a deleted file comes back");
    assert!(!repo.path.join("new/deep/n.txt").exists());
    assert!(repo.path.join("keep.txt").exists(), "a file that was not named stays");
}

#[test]
fn a_discard_keeps_what_is_staged() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.write("a.txt", "staged\n");
    repo.sh(&["add", "a.txt"]);
    repo.write("a.txt", "staged\nand more\n");
    discard(&repo.git(), &[target("a.txt", false)]).unwrap();
    assert_eq!(
        fs::read_to_string(repo.path.join("a.txt")).unwrap(),
        "staged\n",
        "the unstaged edit goes, the staged one stays"
    );
    assert_eq!(staged(&repo), ["a.txt"]);
}

#[test]
fn a_name_with_glob_characters_is_one_file() {
    let repo = Repo::new();
    repo.commit_file("base", "a.rs", "tracked\n");
    repo.write("a.rs", "edited\n");
    repo.write("*.rs", "odd\n");
    repo.write("b.rs", "untracked sibling\n");
    discard(&repo.git(), &[target("*.rs", true)]).unwrap();
    assert!(!repo.path.join("*.rs").exists());
    assert!(repo.path.join("b.rs").exists(), "the `*` did not match its neighbours");
    assert_eq!(fs::read_to_string(repo.path.join("a.rs")).unwrap(), "edited\n");
}

#[test]
fn many_untracked_files_are_all_deleted() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    let names: Vec<String> = (0..250).map(|n| format!("u/file-{n}.txt")).collect();
    for name in &names {
        repo.write(name, "x\n");
    }
    let targets: Vec<DiscardTarget> = names.iter().map(|name| target(name, true)).collect();
    discard(&repo.git(), &targets).unwrap();
    assert!(names.iter().all(|name| !repo.path.join(name).exists()));
}

#[test]
fn a_discard_refuses_a_path_that_leaves_the_repository_or_names_gits_folder() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    let outside = repo.path.parent().unwrap().join("outside.txt");
    fs::write(&outside, "mine\n").unwrap();
    for bad in ["../outside.txt", "/etc/hostname", ".git/config", "a/../../outside.txt", ""] {
        let message = refused(discard(&repo.git(), &[target("a.txt", false), target(bad, true)]));
        assert!(message.contains("not touched") || message.contains("no usable name"), "{bad}: {message}");
    }
    assert_eq!(fs::read_to_string(&outside).unwrap(), "mine\n");
    repo.write("a.txt", "edited\n");
    let _ = refused(discard(&repo.git(), &[target("a.txt", false), target("../outside.txt", true)]));
    assert_eq!(
        fs::read_to_string(repo.path.join("a.txt")).unwrap(),
        "edited\n",
        "nothing is done when one name is refused"
    );
}

#[test]
fn the_question_names_the_files_and_says_what_cannot_be_undone() {
    let one = discard_question(&[target("src/a.rs", false)]);
    assert_eq!(one, ("Discard changes to src/a.rs?".to_string(), "This cannot be undone.".to_string()));
    let untracked = discard_question(&[target("n.txt", true)]);
    assert_eq!(untracked.1, "Untracked files are deleted. This cannot be undone.");
    let added = DiscardTarget { added: true, ..target("n.txt", false) };
    assert_eq!(discard_question(std::slice::from_ref(&added)).1, "New files are deleted. This cannot be undone.");
    let mixed = discard_question(&[target("a.txt", false), added]).1;
    assert_eq!(mixed, "a.txt\nn.txt (new)\n\nNew files are deleted. This cannot be undone.");
    let many: Vec<DiscardTarget> = (0..11).map(|n| target(&format!("f{n}"), n == 1)).collect();
    let (heading, body) = discard_question(&many);
    assert_eq!(heading, "Discard changes to 11 files?");
    let lines: Vec<&str> = body.lines().collect();
    assert_eq!(&lines[..3], ["f0", "f1 (untracked)", "f2"]);
    assert_eq!(lines[8], "and 3 more", "eight are named and the rest counted");
    assert_eq!(*lines.last().unwrap(), "Untracked files are deleted. This cannot be undone.");
}
