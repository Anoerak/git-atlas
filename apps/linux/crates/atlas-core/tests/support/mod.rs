// A repository in a temporary folder, built with fixed names and dates so that two runs make the same history.
// The folder goes away with the object.
#![allow(dead_code)]

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use atlas_core::Git;

pub mod commit_parity;
pub mod diff_parity;
pub mod list_rows_parity;
pub mod parity;
pub mod reflog_parity;

static COUNTER: AtomicU32 = AtomicU32::new(0);

pub const ENV: [(&str, &str); 6] = [
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_SYSTEM", "/dev/null"),
    ("GIT_AUTHOR_NAME", "Ada Lovelace"),
    ("GIT_AUTHOR_EMAIL", "ada@example.com"),
    ("GIT_COMMITTER_NAME", "Ada Lovelace"),
    ("GIT_COMMITTER_EMAIL", "ada@example.com"),
];

// Removes a folder when dropped, also when an assertion fails.
pub struct Cleanup(pub PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub struct Repo {
    pub root: PathBuf,
    pub path: PathBuf,
    clock: Cell<u64>,
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Repo {
    pub fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "atlas-fixture-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        let path = root.join("repo");
        fs::create_dir_all(&path).unwrap();
        let repo = Repo { root, path, clock: Cell::new(1_700_000_000) };
        repo.sh(&["init", "-q", "-b", "main"]);
        repo
    }

    pub fn git(&self) -> Git {
        ENV.iter().fold(Git::new(&self.path), |git, (key, value)| git.with_env(*key, *value))
    }

    fn run_in(&self, dir: &Path, args: &[&str], extra: &[(&str, &str)]) -> std::process::Output {
        let when = format!("{} +0000", self.clock.get());
        self.clock.set(self.clock.get() + 60);
        let mut command = Command::new("git");
        atlas_core::git::without_repo_env(&mut command);
        command
            .args(args)
            .current_dir(dir)
            .envs(ENV)
            .env("GIT_AUTHOR_DATE", &when)
            .env("GIT_COMMITTER_DATE", &when)
            .envs(extra.iter().copied())
            .output()
            .unwrap()
    }

    pub fn sh(&self, args: &[&str]) -> String {
        self.sh_in(&self.path, args)
    }

    pub fn sh_in(&self, dir: &Path, args: &[&str]) -> String {
        let out = self.run_in(dir, args, &[]);
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    // For commands that are meant to stop on a conflict.
    pub fn attempt(&self, args: &[&str]) {
        self.run_in(&self.path, args, &[]);
    }

    // The same, with extra environment, such as an editor that edits the todo list of an interactive rebase.
    pub fn attempt_with(&self, args: &[&str], extra: &[(&str, &str)]) {
        self.run_in(&self.path, args, extra);
    }

    pub fn write(&self, file: &str, text: &str) {
        self.write_in(&self.path, file, text);
    }

    pub fn write_in(&self, dir: &Path, file: &str, text: &str) {
        let target = dir.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }

    pub fn commit(&self, message: &str) {
        self.commit_file(message, &(message.replace(' ', "-") + ".txt"), &format!("{message}\n"));
    }

    pub fn commit_file(&self, message: &str, file: &str, text: &str) {
        self.write(file, text);
        self.sh(&["add", "-A"]);
        self.sh(&["commit", "-q", "-m", message]);
    }

    // A commit by someone else, for authors whose address is not already in the form the avatar key uses.
    pub fn commit_as(&self, message: &str, name: &str, email: &str) {
        self.write(&(message.replace(' ', "-") + ".txt"), &format!("{message}\n"));
        self.sh(&["add", "-A"]);
        let who = [("GIT_AUTHOR_NAME", name), ("GIT_AUTHOR_EMAIL", email)];
        let out = self.run_in(&self.path, &["commit", "-q", "-m", message], &who);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }

    pub fn commit_in(&self, dir: &Path, message: &str) {
        self.write_in(dir, &(message.replace(' ', "-") + ".txt"), &format!("{message}\n"));
        self.sh_in(dir, &["add", "-A"]);
        self.sh_in(dir, &["commit", "-q", "-m", message]);
    }
}

// Branches, a merge, tags, a remote that is ahead and behind, a stash and a dirty tree.
pub fn busy() -> Repo {
    let r = Repo::new();
    r.commit_file("root", "a.txt", "one\n");
    r.sh(&["tag", "v1"]);
    r.sh(&["checkout", "-q", "-b", "feature"]);
    r.commit("feature one");
    r.commit("feature two");
    r.sh(&["checkout", "-q", "main"]);
    r.commit("main one");
    r.sh(&["merge", "-q", "--no-ff", "-m", "Merge feature", "feature"]);
    r.sh(&["branch", "topic", "HEAD~1"]);
    r.sh(&["branch", "old", "v1"]);
    r.sh(&["tag", "-a", "v2", "-m", "release 2"]);

    let origin = r.root.join("origin.git");
    r.sh(&["clone", "-q", "--bare", r.path.to_str().unwrap(), origin.to_str().unwrap()]);
    r.sh(&["remote", "add", "origin", origin.to_str().unwrap()]);
    r.sh(&["fetch", "-q", "origin"]);
    r.sh(&["branch", "-q", "-u", "origin/main", "main"]);
    let other = r.root.join("other");
    r.sh(&["clone", "-q", origin.to_str().unwrap(), other.to_str().unwrap()]);
    r.commit_in(&other, "pushed by someone else");
    r.sh_in(&other, &["push", "-q", "origin", "main"]);
    r.sh(&["fetch", "-q", "origin"]);
    r.commit("local only");

    r.write("a.txt", "parked\n");
    r.sh(&["stash", "push", "-q", "-m", "parked"]);
    r.commit("after the stash");

    r.write("a.txt", "modified\nline\n");
    r.write("new.txt", "staged\n");
    r.sh(&["add", "new.txt"]);
    r.sh(&["mv", "feature-one.txt", "renamed.txt"]);
    r.write("loose file.txt", "untracked\n");
    r
}

// The repository stops in `kind` with c.txt in conflict.
pub fn conflict(kind: &str) -> Repo {
    let r = Repo::new();
    r.commit_file("base", "c.txt", "base\n");
    r.sh(&["checkout", "-q", "-b", "other"]);
    r.commit_file("other change", "c.txt", "other\n");
    r.commit_file("other two", "d.txt", "d\n");
    r.sh(&["checkout", "-q", "main"]);
    r.commit_file("main change", "c.txt", "main\n");
    match kind {
        "merge" => r.attempt(&["merge", "other"]),
        "rebase" => {
            r.sh(&["checkout", "-q", "other"]);
            r.attempt(&["rebase", "main"]);
        }
        "cherry-pick" => r.attempt(&["cherry-pick", "other~1"]),
        "revert" => {
            r.commit_file("main later", "c.txt", "later\n");
            r.attempt(&["revert", "--no-edit", "HEAD~1"]);
        }
        other => panic!("unknown operation {other}"),
    }
    r
}

// A rebase of `other` onto `main` that stopped, the way `how` names: "conflict" is the default one, "apply" the same with the apply
// backend, "autostash" with a dirty file put away, "edit" at a commit to amend, "exec" at a command that failed.
pub fn rebase_stop(how: &str) -> Repo {
    let r = conflict_setup();
    r.sh(&["checkout", "-q", "other"]);
    // A suffix right after -i is the one in-place form that both GNU and BSD sed take.
    let todo = [("GIT_SEQUENCE_EDITOR", "sed -i.bak 1s/^pick/edit/")];
    match how {
        "conflict" => r.attempt(&["rebase", "main"]),
        "apply" => r.attempt(&["rebase", "--apply", "main"]),
        "autostash" => {
            r.write("d.txt", "dirty\n");
            r.attempt(&["rebase", "--autostash", "main"]);
        }
        "edit" => {
            r.sh(&["checkout", "-q", "-B", "other", "main"]);
            r.commit_file("o1", "o1.txt", "1\n");
            r.commit_file("o2", "o2.txt", "2\n");
            r.sh(&["branch", "-f", "main", "HEAD~2"]);
            r.attempt_with(&["rebase", "-i", "main"], &todo);
        }
        "exec" => {
            r.sh(&["checkout", "-q", "-B", "other", "main"]);
            r.commit_file("o1", "o1.txt", "1\n");
            r.attempt_with(&["rebase", "-i", "--exec", "false", "HEAD~1"], &[("GIT_SEQUENCE_EDITOR", "true")]);
        }
        other => panic!("unknown way to stop {other}"),
    }
    r
}

// Eight branches open at once, an octopus merge and an author whose address has capitals: more lanes than colours.
pub fn wide() -> Repo {
    let r = Repo::new();
    r.commit_file("root", "a.txt", "one\n");
    for n in 0..8 {
        r.sh(&["checkout", "-q", "-b", &format!("b{n}"), "main"]);
        r.commit(&format!("branch {n}"));
        r.sh(&["checkout", "-q", "main"]);
    }
    r.commit_as("by Grace", "Grace Hopper", " Grace@Navy.MIL");
    r.sh(&["merge", "-q", "--no-ff", "-m", "Octopus", "b0", "b1", "b2"]);
    for n in 3..8 {
        r.sh(&["merge", "-q", "--no-ff", "-m", &format!("Merge b{n}"), &format!("b{n}")]);
    }
    r
}

// base, an `other` branch and a `main` that change c.txt differently: rebasing one on the other stops.
pub fn conflict_setup() -> Repo {
    let r = Repo::new();
    r.commit_file("base", "c.txt", "base\n");
    r.sh(&["checkout", "-q", "-b", "other"]);
    r.commit_file("other change", "c.txt", "other\n");
    r.commit_file("other two", "d.txt", "d\n");
    r.sh(&["checkout", "-q", "main"]);
    r.commit_file("main change", "c.txt", "main\n");
    r
}
