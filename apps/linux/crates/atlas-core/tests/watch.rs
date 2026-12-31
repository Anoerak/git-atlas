// The watcher is written for inotify. kqueue, which it is built on for the tests on a Mac, reports changes differently.
#![cfg(target_os = "linux")]

mod support;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

use atlas_core::{Git, GraphFilter, RepoWatcher, read_graph};
use support::{Repo, busy};

const DEBOUNCE: Duration = Duration::from_millis(100);
const SETTLE: Duration = Duration::from_millis(500);

struct Calls(Arc<AtomicUsize>);

impl Calls {
    fn new() -> Self {
        Calls(Arc::new(AtomicUsize::new(0)))
    }

    fn callback(&self) -> impl Fn() + Send + 'static {
        let count = self.0.clone();
        move || {
            count.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }

    // Waits for a call beyond `than`, up to three seconds.
    fn grows_past(&self, than: usize) -> bool {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(3) {
            if self.count() > than {
                return true;
            }
            sleep(Duration::from_millis(20));
        }
        false
    }

    // The count once nothing has happened for a while.
    fn settled(&self) -> usize {
        sleep(SETTLE);
        self.count()
    }
}

fn watch(git: &Git, calls: &Calls) -> RepoWatcher {
    RepoWatcher::start_with(git, DEBOUNCE, 20_000, calls.callback()).unwrap()
}

fn repo_with_base() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "deep/er/a.txt", "x\n");
    repo
}

#[test]
fn a_burst_of_file_changes_is_one_call_after_the_quiet_period() {
    let repo = repo_with_base();
    let calls = Calls::new();
    let _watcher = watch(&repo.git(), &calls);
    for i in 0..20 {
        repo.write(&format!("burst/{i}.txt"), "x\n");
    }
    assert!(calls.grows_past(0));
    assert_eq!(calls.settled(), 1);
}

#[test]
fn a_call_comes_after_the_debounce_not_before() {
    let repo = repo_with_base();
    let calls = Calls::new();
    let _watcher = watch(&repo.git(), &calls);
    let started = Instant::now();
    repo.write("one.txt", "x\n");
    assert!(calls.grows_past(0));
    assert!(started.elapsed() >= DEBOUNCE, "{:?}", started.elapsed());
}

#[test]
fn a_change_deep_in_the_tree_is_seen() {
    let repo = repo_with_base();
    let calls = Calls::new();
    let _watcher = watch(&repo.git(), &calls);
    repo.write("deep/er/a.txt", "changed\n");
    assert!(calls.grows_past(0));
}

#[test]
fn reading_the_repository_is_not_a_change_and_git_add_commit_and_switch_are() {
    let repo = repo_with_base();
    let git = repo.git();
    let calls = Calls::new();
    let _watcher = watch(&git, &calls);
    read_graph(&git, &GraphFilter::default(), 10).unwrap();
    git.run(&["diff"]).unwrap();
    git.run(&["log", "--stat"]).unwrap();
    git.run(&["status", "--porcelain=v2"]).unwrap();
    assert_eq!(calls.settled(), 0, "reading the repository made events");

    repo.write("a.txt", "x\n");
    repo.sh(&["add", "a.txt"]);
    assert!(calls.grows_past(0));
    let after_stage = calls.settled();
    repo.sh(&["commit", "-q", "-m", "Add a"]);
    assert!(calls.grows_past(after_stage));
    let after_commit = calls.settled();
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    assert!(calls.grows_past(after_commit));
}

#[test]
fn a_branch_with_a_slash_makes_a_folder_in_refs_and_the_next_branch_in_it_is_seen() {
    let repo = repo_with_base();
    let calls = Calls::new();
    let _watcher = watch(&repo.git(), &calls);
    repo.sh(&["branch", "feature/one"]);
    assert!(calls.grows_past(0));
    let first = calls.settled();
    repo.sh(&["branch", "feature/two"]);
    assert!(calls.grows_past(first));
    let second = calls.settled();
    // A ref that is packed moves from refs/ to packed-refs.
    repo.sh(&["pack-refs", "--all"]);
    assert!(calls.grows_past(second));
}

#[test]
fn stopping_ends_the_calls() {
    let repo = repo_with_base();
    let calls = Calls::new();
    let watcher = watch(&repo.git(), &calls);
    drop(watcher);
    repo.write("later.txt", "x\n");
    assert_eq!(calls.settled(), 0);
}

#[test]
fn a_subfolder_of_the_repository_finds_the_same_work_tree() {
    let repo = repo_with_base();
    let calls = Calls::new();
    let _watcher = watch(&Git::new(repo.path.join("deep/er")), &calls);
    repo.write("top.txt", "x\n");
    assert!(calls.grows_past(0));
    assert_eq!(calls.settled(), 1);
}

#[test]
fn a_folder_made_after_the_start_is_watched_from_then_on() {
    let repo = repo_with_base();
    let calls = Calls::new();
    let _watcher = watch(&repo.git(), &calls);
    std::fs::create_dir_all(repo.path.join("x/y/z")).unwrap();
    assert!(calls.grows_past(0));
    let before = calls.settled();
    repo.write("x/y/z/file.txt", "x\n");
    assert!(calls.grows_past(before), "a file in a folder made after the start was missed");
}

#[test]
fn a_folder_moved_in_with_its_subfolders_is_watched() {
    let repo = repo_with_base();
    let outside = repo.root.join("outside/a/b");
    std::fs::create_dir_all(&outside).unwrap();
    let calls = Calls::new();
    let _watcher = watch(&repo.git(), &calls);
    std::fs::rename(repo.root.join("outside/a"), repo.path.join("moved")).unwrap();
    assert!(calls.grows_past(0));
    let before = calls.settled();
    repo.write("moved/b/file.txt", "x\n");
    assert!(calls.grows_past(before));
}

#[test]
fn ignored_folders_have_no_watch_and_make_no_calls() {
    let repo = repo_with_base();
    repo.write(".gitignore", "target/\nbuild-*/\n");
    std::fs::create_dir_all(repo.path.join("target/debug/deps")).unwrap();
    for i in 0..30 {
        std::fs::create_dir_all(repo.path.join(format!("target/debug/deps/d{i}"))).unwrap();
    }
    let calls = Calls::new();
    let watcher = watch(&repo.git(), &calls);
    assert!(watcher.directories() < 20, "{} folders watched, the ignored ones included", watcher.directories());

    repo.write("target/debug/deps/file.o", "x\n");
    repo.write("target/debug/deps/d3/file.o", "x\n");
    assert_eq!(calls.settled(), 0, "an ignored folder made a call");

    // A new folder that the rules ignore, and a file in it.
    std::fs::create_dir_all(repo.path.join("build-1/sub")).unwrap();
    sleep(SETTLE);
    repo.write("build-1/sub/file.o", "x\n");
    assert_eq!(calls.settled(), 0, "a new ignored folder made a call");
    let known = watcher.directories();

    repo.write("src/real.rs", "x\n");
    assert!(calls.grows_past(0));
    assert!(watcher.directories() >= known);
}

#[test]
fn changing_the_ignore_rules_brings_a_folder_into_the_watch() {
    let repo = repo_with_base();
    repo.write(".gitignore", "logs/\n");
    std::fs::create_dir_all(repo.path.join("logs/old")).unwrap();
    let calls = Calls::new();
    let _watcher = watch(&repo.git(), &calls);
    repo.write("logs/a.txt", "x\n");
    assert_eq!(calls.settled(), 0);

    repo.write(".gitignore", "");
    assert!(calls.grows_past(0));
    let before = calls.settled();
    repo.write("logs/old/b.txt", "x\n");
    assert!(calls.grows_past(before), "the folder is not ignored any more but still not watched");
}

#[test]
fn past_the_limit_the_watcher_says_so_and_keeps_the_git_folder() {
    let repo = repo_with_base();
    for i in 0..10 {
        std::fs::create_dir_all(repo.path.join(format!("d{i}/e"))).unwrap();
    }
    let calls = Calls::new();
    let watcher = RepoWatcher::start_with(&repo.git(), DEBOUNCE, 6, calls.callback()).unwrap();
    assert!(watcher.incomplete());
    assert_eq!(watcher.directories(), 6);
    // The git folder comes first, so branch and commit changes are seen even when the work tree is not covered.
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    assert!(calls.grows_past(0));

    let roomy = RepoWatcher::start_with(&repo.git(), DEBOUNCE, 20_000, || {}).unwrap();
    assert!(!roomy.incomplete());
}

#[test]
fn a_linked_work_tree_sees_refs_made_in_the_main_one_and_its_own_commits() {
    let repo = repo_with_base();
    let linked = repo.root.join("linked");
    repo.sh(&["worktree", "add", "-q", "-b", "wtbranch", linked.to_str().unwrap()]);
    let calls = Calls::new();
    let _watcher = watch(&Git::new(&linked), &calls);
    repo.sh(&["branch", "made-in-main"]);
    assert!(calls.grows_past(0), "a ref made in the main work tree");
    let first = calls.settled();
    repo.sh_in(&linked, &["commit", "-q", "--allow-empty", "-m", "in the linked one"]);
    assert!(calls.grows_past(first), "a commit in the linked work tree");
    let second = calls.settled();
    std::fs::write(linked.join("new.txt"), "x\n").unwrap();
    assert!(calls.grows_past(second), "a file in the linked work tree");
}

#[test]
fn a_git_folder_outside_the_work_tree_is_watched() {
    let root = std::env::temp_dir().join(format!("atlas-separate-{}", std::process::id()));
    let (work, gd) = (root.join("work"), root.join("gd"));
    std::fs::create_dir_all(&work).unwrap();
    let guard = support::Cleanup(root.clone());
    let run = |args: &[&str], dir: &Path| {
        let mut command = std::process::Command::new("git");
        atlas_core::git::without_repo_env(&mut command);
        let out = command.args(args).current_dir(dir).envs(support::ENV).output().unwrap();
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    run(&["init", "-q", "-b", "main", &format!("--separate-git-dir={}", gd.display()), work.to_str().unwrap()], &root);
    std::fs::write(work.join("a.txt"), "x\n").unwrap();
    run(&["add", "-A"], &work);
    run(&["commit", "-q", "-m", "one"], &work);
    let calls = Calls::new();
    let _watcher = watch(&Git::new(&work), &calls);
    run(&["branch", "other"], &work);
    assert!(calls.grows_past(0), "a ref");
    let first = calls.settled();
    std::fs::write(work.join("b.txt"), "x\n").unwrap();
    assert!(calls.grows_past(first), "a file");
    drop(guard);
}

#[test]
fn a_rebase_that_stops_and_its_progress_files_are_seen() {
    let repo = support::conflict_setup();
    let calls = Calls::new();
    let _watcher = watch(&repo.git(), &calls);
    repo.sh(&["checkout", "-q", "other"]);
    let before = calls.settled();
    repo.attempt(&["rebase", "main"]);
    assert!(calls.grows_past(before));
    let stopped = calls.settled();
    // git keeps its progress in rebase-merge: a folder that did not exist when the watch started.
    let done = repo.path.join(".git/rebase-merge/done");
    assert!(done.exists(), "the rebase did not stop");
    std::fs::write(&done, "pick x\n").unwrap();
    assert!(calls.grows_past(stopped), "a change inside rebase-merge");
    let progress = calls.settled();
    repo.attempt(&["rebase", "--abort"]);
    assert!(calls.grows_past(progress));
}

#[test]
fn a_busy_repository_with_a_stash_and_remotes_starts_and_is_complete() {
    let repo = busy();
    let calls = Calls::new();
    let watcher = watch(&repo.git(), &calls);
    assert!(!watcher.incomplete());
    assert!(watcher.directories() > 5);
    repo.sh(&["stash", "push", "-q", "-m", "again", "--include-untracked"]);
    assert!(calls.grows_past(0));
}

#[test]
fn a_folder_that_is_not_a_repository_cannot_be_watched() {
    let dir = std::env::temp_dir().join(format!("atlas-notrepo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let _guard = support::Cleanup(dir.clone());
    let error = RepoWatcher::start(&Git::new(&dir).with_env("GIT_CEILING_DIRECTORIES", "/tmp"), || {})
        .err()
        .expect("not a repository");
    assert!(!error.to_string().is_empty());
}
