use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::Git;
use atlas_github::assist_pull::{PullTextRequest, prepare_pull_text};

fn folder(name: &str) -> PathBuf {
    let base = std::env::var_os("TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let path = base.join(format!("atlas-assist-pull-{}-{name}", std::process::id()));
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

fn commit(dir: &Path, file: &str, text: &str, message: &str) {
    std::fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", message]);
}

/// main with its remote copy, and feature/x two commits ahead of it.
fn repository(name: &str) -> PathBuf {
    let dir = folder(name);
    git(&dir, &["init", "-q", "-b", "main"]);
    commit(&dir, "a.txt", "one\n", "First");
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&dir, &["switch", "-q", "-c", "feature/x"]);
    commit(&dir, "a.txt", "one\ntwo\n", "Add the limiter\n\nIt protects the API.");
    commit(&dir, "Cargo.lock", "# lock\n", "Update the lock file");
    dir
}

fn request<'a>(labels: &'a [(String, String)], milestones: &'a [String]) -> PullTextRequest<'a> {
    PullTextRequest {
        remote: "origin",
        base: "main",
        branch: "feature/x",
        template: Some("## Why\n\n## Testing\n"),
        labels,
        milestones,
        sending: "Git Atlas sends these to a GitHub Copilot model to write the pull request:",
    }
}

#[test]
fn the_commits_and_the_changes_of_a_branch_go_into_the_prompt_with_what_the_repository_offers() {
    let dir = repository("prompt");
    let labels = vec![("bug".to_string(), "Something is broken".to_string()), ("docs".to_string(), String::new())];
    let milestones = vec!["v1.0".to_string()];
    let job = prepare_pull_text(&Git::new(&dir), &request(&labels, &milestones)).unwrap();
    for part in [
        "Branch: feature/x into main",
        "Template of the description:\n## Why",
        "Labels:\n- bug: Something is broken\n- docs",
        "Milestones:\n- v1.0",
        "Commits (2):",
        "- Add the limiter\n  It protects the API.",
        "- Update the lock file",
        "M a.txt",
        "A Cargo.lock (changes not shown)",
        "+two",
    ] {
        assert!(job.prompt.contains(part), "{part}\n{}", job.prompt);
    }
    assert!(!job.prompt.contains("# lock"), "a lock file never reaches the prompt");
    assert!(
        job.consent.contains("the changes of 1 file between main and feature/x")
            && job.consent.contains("the messages of its 2 commits")
            && job.consent.contains("1 file left out"),
        "{}",
        job.consent
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_branch_with_nothing_new_a_base_that_is_unknown_or_only_kept_out_files_each_say_what_to_do() {
    let dir = repository("refusals");
    let none: [(String, String); 0] = [];
    let same = PullTextRequest { branch: "main", ..request(&none, &[]) };
    assert!(prepare_pull_text(&Git::new(&dir), &same).unwrap_err().contains("nothing to describe"));
    let unknown = PullTextRequest { base: "gone", ..request(&none, &[]) };
    assert!(prepare_pull_text(&Git::new(&dir), &unknown).unwrap_err().contains("Fetch first"));
    let option = PullTextRequest { branch: "-x", ..request(&none, &[]) };
    assert_eq!(prepare_pull_text(&Git::new(&dir), &option), Err("That is not a branch.".into()));
    git(&dir, &["switch", "-q", "-c", "locks", "main"]);
    commit(&dir, "Cargo.lock", "# lock\n", "Update the lock file");
    let only = PullTextRequest { branch: "locks", ..request(&none, &[]) };
    assert!(
        prepare_pull_text(&Git::new(&dir), &only)
            .unwrap_err()
            .contains("lock files and minified files, and that is all this branch changes")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
