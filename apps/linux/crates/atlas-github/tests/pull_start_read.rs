use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::Git;
use atlas_github::pull_start_read::{commits_ahead, read_start_facts};

fn folder(name: &str) -> PathBuf {
    let base = std::env::var_os("TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let path = base.join(format!("atlas-start-{}-{name}", std::process::id()));
    assert!(!path.exists(), "a fresh folder was expected");
    std::fs::create_dir_all(&path).expect("made");
    path
}

fn git(dir: &Path, args: &[&str]) {
    let mut command = Command::new("git");
    atlas_core::git::without_repo_env(&mut command);
    let done = command
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Ada")
        .env("GIT_AUTHOR_EMAIL", "ada@example.com")
        .env("GIT_COMMITTER_NAME", "Ada")
        .env("GIT_COMMITTER_EMAIL", "ada@example.com")
        .status()
        .expect("git runs");
    assert!(done.success(), "git {args:?}");
}

fn commit(dir: &Path, message: &str) {
    std::fs::write(dir.join("file.txt"), message).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", message]);
}

/// main with its remote copy, feature/x one commit ahead and on the remote, and wip that is nowhere.
fn repository(name: &str) -> PathBuf {
    let dir = folder(name);
    git(&dir, &["init", "-q", "-b", "main"]);
    git(&dir, &["remote", "add", "origin", "git@github.com:acme/app.git"]);
    commit(&dir, "First");
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&dir, &["switch", "-q", "-c", "feature/x"]);
    commit(&dir, "Add the limiter\n\nWhy it is there.");
    git(&dir, &["update-ref", "refs/remotes/origin/feature/x", "HEAD"]);
    git(&dir, &["branch", "-q", "--set-upstream-to=origin/feature/x", "feature/x"]);
    git(&dir, &["switch", "-q", "-c", "wip", "main"]);
    commit(&dir, "Work in progress");
    dir
}

#[test]
fn a_pushed_branch_is_read_with_its_remote_its_commit_and_the_branches_to_choose_a_base_from() {
    let dir = repository("pushed");
    let facts = read_start_facts(&Git::new(&dir), &dir, "feature/x", "github.com").unwrap();
    assert_eq!((facts.remote.as_str(), facts.repo.as_str(), facts.head.as_str()), ("origin", "acme/app", "feature/x"));
    assert!(facts.pushed);
    assert_eq!(facts.remote_branches, ["feature/x", "main"]);
    assert_eq!((facts.subject.as_str(), facts.body.as_str()), ("Add the limiter", "Why it is there."));
    assert_eq!(facts.template, None);
    assert_eq!(commits_ahead(&Git::new(&dir), "origin", "main", "feature/x"), 1);
    assert_eq!(
        commits_ahead(&Git::new(&dir), "origin", "nope", "feature/x"),
        2,
        "a base that was never fetched counts as more than one"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_branch_that_is_not_on_the_remote_says_so_and_a_remote_on_another_host_is_refused() {
    let dir = repository("unpushed");
    let facts = read_start_facts(&Git::new(&dir), &dir, "wip", "github.com").unwrap();
    assert!(!facts.pushed);
    assert_eq!(facts.head, "wip");
    assert_eq!(
        read_start_facts(&Git::new(&dir), &dir, "wip", "git.example.org"),
        Err("This repository has no remote on git.example.org.".into())
    );
    assert!(read_start_facts(&Git::new(&dir), &dir, "-x", "github.com").is_err());
    assert!(read_start_facts(&Git::new(&dir), &dir, "", "github.com").is_err());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_template_is_a_plain_file_of_the_repository_and_never_a_link_or_a_long_file() {
    let dir = repository("template");
    std::fs::create_dir_all(dir.join(".github")).unwrap();
    std::fs::write(dir.join(".github/pull_request_template.md"), "## What\n\n## Why\n").unwrap();
    let facts = read_start_facts(&Git::new(&dir), &dir, "wip", "github.com").unwrap();
    assert_eq!(facts.template.as_deref(), Some("## What\n\n## Why\n"));
    // A link to a file elsewhere is not followed.
    std::fs::remove_file(dir.join(".github/pull_request_template.md")).unwrap();
    std::fs::write(dir.join("secret.txt"), "not a template").unwrap();
    std::os::unix::fs::symlink(dir.join("secret.txt"), dir.join(".github/pull_request_template.md")).unwrap();
    assert_eq!(read_start_facts(&Git::new(&dir), &dir, "wip", "github.com").unwrap().template, None);
    // A file past the limit is not read, and the next place is tried.
    std::fs::remove_file(dir.join(".github/pull_request_template.md")).unwrap();
    std::fs::write(dir.join(".github/pull_request_template.md"), "x".repeat(70_000)).unwrap();
    std::fs::write(dir.join("pull_request_template.md"), "short one").unwrap();
    assert_eq!(
        read_start_facts(&Git::new(&dir), &dir, "wip", "github.com").unwrap().template.as_deref(),
        Some("short one")
    );
    let _ = std::fs::remove_dir_all(dir);
}
