use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use atlas_core::{Git, RefKind, read_refs};

static COUNTER: AtomicU32 = AtomicU32::new(0);

// A folder of throwaway repositories, removed when it goes out of scope.
struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "atlas-core-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn dir(&self, name: &str) -> PathBuf {
        let path = self.root.join(name);
        fs::create_dir_all(&path).unwrap();
        path
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn sh(dir: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    atlas_core::git::without_repo_env(&mut command);
    let output = command
        .args(["-c", "user.name=Ada Lovelace", "-c", "user.email=ada@example.com"])
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false", "-c", "protocol.file.allow=always"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn commit(dir: &Path, file: &str, message: &str) {
    fs::write(dir.join(file), format!("{message}\n")).unwrap();
    sh(dir, &["add", "-A"]);
    sh(dir, &["commit", "-m", message]);
}

#[test]
fn reads_branches_remotes_tags_and_tracking() {
    let fixture = Fixture::new();
    let bare = fixture.dir("origin.git");
    let bare_path = bare.to_str().unwrap();
    sh(&bare, &["init", "--bare", "-b", "main"]);

    let repo = fixture.dir("repo");
    sh(&repo, &["init", "-b", "main"]);
    commit(&repo, "a.txt", "base");
    sh(&repo, &["branch", "old"]);
    sh(&repo, &["remote", "add", "origin", bare_path]);
    sh(&repo, &["push", "-u", "origin", "main"]);
    sh(&repo, &["remote", "set-head", "origin", "main"]);

    // Another clone moves origin/main on by one commit.
    let other = fixture.dir("other");
    sh(&other, &["clone", bare_path, "."]);
    commit(&other, "b.txt", "upstream");
    sh(&other, &["push", "origin", "main"]);

    commit(&repo, "c.txt", "local");
    sh(&repo, &["fetch", "origin"]);
    sh(&repo, &["checkout", "-b", "wip"]);
    commit(&repo, "d.txt", "wip work");
    sh(&repo, &["checkout", "main"]);
    sh(&repo, &["tag", "v1"]);
    sh(&repo, &["tag", "-a", "v2", "-m", "second"]);

    let data = read_refs(&Git::new(&repo)).unwrap();

    let names: Vec<&str> = data.branches.iter().map(|branch| branch.name.as_str()).collect();
    assert_eq!(names, ["main", "old", "wip"]);
    let [main, old, wip] = &data.branches[..] else { panic!("three branches") };
    assert!(main.current && !old.current && !wip.current);
    assert_eq!(main.upstream.as_deref(), Some("origin/main"));
    assert_eq!((main.ahead, main.behind), (1, 1));
    assert!(!main.merged, "the current branch is never marked merged");
    assert!(old.merged && old.upstream.is_none());
    assert!(!wip.merged, "wip has a commit that HEAD does not");

    assert_eq!(data.remote_names, ["origin"]);
    assert_eq!(data.remotes.len(), 1, "origin/HEAD is not a branch");
    assert_eq!((data.remotes[0].name.as_str(), data.remotes[0].remote.as_deref()), ("origin/main", Some("origin")));

    let tags: Vec<&str> = data.tags.iter().map(|tag| tag.name.as_str()).collect();
    assert_eq!(tags, ["v1", "v2"]);
    assert!(data.tags.iter().all(|tag| tag.kind == RefKind::Tag));
    let commit_of_v2 = sh(&repo, &["rev-parse", "v2^{commit}"]);
    assert_eq!(data.tags[1].hash, commit_of_v2, "an annotated tag shows its commit");
    assert_ne!(data.tags[1].hash, sh(&repo, &["rev-parse", "v2"]));

    assert_eq!(data.head.name.as_deref(), Some("main"));
    assert_eq!(data.head.hash, Some(sh(&repo, &["rev-parse", "HEAD"])));
}

#[test]
fn an_empty_repository_has_a_head_name_and_no_refs() {
    let fixture = Fixture::new();
    let repo = fixture.dir("repo");
    sh(&repo, &["init", "-b", "main"]);
    let data = read_refs(&Git::new(&repo)).unwrap();
    assert!(data.branches.is_empty() && data.remotes.is_empty() && data.tags.is_empty());
    assert_eq!(data.head.name.as_deref(), Some("main"));
    assert_eq!(data.head.hash, None);
}

#[test]
fn a_plain_folder_is_refused_in_words() {
    let fixture = Fixture::new();
    let error = read_refs(&Git::new(fixture.dir("plain"))).unwrap_err();
    assert!(error.to_string().contains("not a git repository"), "{error}");
}

#[test]
fn merged_means_merged_into_the_main_branch_not_the_branch_checked_out() {
    let fixture = Fixture::new();
    let bare = fixture.dir("origin.git");
    let bare_path = bare.to_str().unwrap();
    sh(&bare, &["init", "--bare", "-b", "main"]);

    let repo = fixture.dir("repo");
    sh(&repo, &["init", "-b", "main"]);
    commit(&repo, "a.txt", "base");
    sh(&repo, &["remote", "add", "origin", bare_path]);
    sh(&repo, &["push", "-u", "origin", "main"]);
    sh(&repo, &["remote", "set-head", "origin", "main"]);
    sh(&repo, &["branch", "old"]);

    // A pull request: `done` goes into origin/main with a merge commit, and the local main stays behind.
    sh(&repo, &["checkout", "-b", "done"]);
    commit(&repo, "d.txt", "done work");
    sh(&repo, &["checkout", "-b", "integrate", "main"]);
    sh(&repo, &["merge", "--no-ff", "done", "-m", "merge done"]);
    sh(&repo, &["push", "origin", "integrate:main"]);
    sh(&repo, &["checkout", "main"]);
    sh(&repo, &["branch", "-D", "integrate"]);

    sh(&repo, &["branch", "fresh", "origin/main"]);
    sh(&repo, &["checkout", "-b", "ahead", "origin/main"]);
    commit(&repo, "e.txt", "ahead work");

    // The branch checked out has a commit of its own, and `mine` is made from it.
    sh(&repo, &["checkout", "-b", "side", "main"]);
    commit(&repo, "s.txt", "side work");
    sh(&repo, &["branch", "mine"]);

    let data = read_refs(&Git::new(&repo)).unwrap();
    let merged = |name: &str| data.branches.iter().find(|branch| branch.name == name).unwrap().merged;

    assert_eq!(data.merged_base.as_deref(), Some("origin/main"));
    assert!(merged("done"), "done is in origin/main, though not in the branch checked out");
    assert!(merged("old"), "old is an ancestor of origin/main");
    assert!(!merged("mine"), "mine is in the branch checked out and not in origin/main");
    assert!(!merged("fresh"), "a branch at the commit of origin/main has nothing merged yet");
    assert!(!merged("ahead"), "ahead has a commit that origin/main does not");
    assert!(!merged("main"), "the main branch is behind origin/main and is still not called merged");
    assert!(!merged("side"), "the branch checked out is never merged");
}

#[test]
fn a_local_main_branch_is_the_base_when_there_is_no_remote() {
    let fixture = Fixture::new();
    let repo = fixture.dir("repo");
    sh(&repo, &["init", "-b", "trunk"]);
    commit(&repo, "a.txt", "base");
    sh(&repo, &["branch", "old"]);
    commit(&repo, "b.txt", "next");
    sh(&repo, &["checkout", "-b", "work"]);

    let data = read_refs(&Git::new(&repo)).unwrap();
    let merged = |name: &str| data.branches.iter().find(|branch| branch.name == name).unwrap().merged;
    assert_eq!(data.merged_base.as_deref(), Some("trunk"));
    assert!(merged("old") && !merged("trunk") && !merged("work"));
}

#[test]
fn nothing_is_merged_when_no_main_branch_is_found() {
    let fixture = Fixture::new();
    let repo = fixture.dir("repo");
    sh(&repo, &["init", "-b", "work"]);
    commit(&repo, "a.txt", "base");
    sh(&repo, &["branch", "old"]);
    commit(&repo, "b.txt", "next");

    let data = read_refs(&Git::new(&repo)).unwrap();
    assert_eq!(data.merged_base, None);
    assert!(data.branches.iter().all(|branch| !branch.merged), "no base, so nothing can be called merged");
}
