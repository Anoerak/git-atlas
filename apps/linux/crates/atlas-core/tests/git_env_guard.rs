//! A git that a test starts by hand must not inherit the repository variables of whoever runs the tests. A hook sets them (GIT_DIR,
//! GIT_INDEX_FILE and the rest), and then `git init`, `git remote add` and `git commit` in a temporary folder act on the real
//! repository instead. These checks keep every place that starts git, in every crate, from forgetting to clear them.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::git::{REPO_ENV, without_repo_env};

fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn every_place_that_starts_git_by_hand_clears_the_repository_variables() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the crates folder");
    let mut files = Vec::new();
    for krate in fs::read_dir(crates).expect("crates").flatten() {
        for part in ["src", "tests"] {
            rust_files(&krate.path().join(part), &mut files);
        }
    }
    assert!(files.len() > 50, "the scan found the sources: {}", files.len());
    let mut spawns = 0;
    let mut bare = Vec::new();
    for file in files.iter().filter(|file| !file.ends_with("git_env_guard.rs")) {
        let text = fs::read_to_string(file).expect("a source file");
        let lines: Vec<_> = text.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            if line.contains(r#"Command::new("git")"#) {
                spawns += 1;
                if !lines[at..(at + 4).min(lines.len())].iter().any(|next| next.contains("without_repo_env")) {
                    bare.push(format!("{}:{}", file.display(), at + 1));
                }
            }
        }
    }
    assert!(spawns >= 5, "the scan found the places that start git: {spawns}");
    assert!(bare.is_empty(), "these start git without without_repo_env (see git.rs): {bare:?}");
}

#[test]
fn the_list_has_every_variable_git_says_is_local_to_a_repository_except_the_config_ones() {
    let out =
        Command::new("git").args(["rev-parse", "--local-env-vars"]).env_remove("GIT_DIR").output().expect("git to run");
    assert!(out.status.success());
    let theirs = String::from_utf8_lossy(&out.stdout);
    for name in theirs.lines().filter(|name| !name.starts_with("GIT_CONFIG")) {
        assert!(REPO_ENV.contains(&name), "{name} is local to a repository for this git and is not in REPO_ENV");
    }
}

#[test]
fn a_command_comes_out_with_none_of_them() {
    let mut command = Command::new("git");
    for name in REPO_ENV {
        command.env(name, "/somewhere/else");
    }
    without_repo_env(&mut command);
    for (name, value) in command.get_envs() {
        assert!(value.is_none(), "{name:?} is still set for the child");
    }
    for name in REPO_ENV {
        assert!(command.get_envs().any(|(key, value)| key == name && value.is_none()), "{name} is not removed");
    }
}

#[test]
fn a_repository_made_in_a_temporary_folder_is_made_there_whatever_the_environment_says() {
    // A decoy that stands for the real repository: GIT_DIR points at it, and it must come out as it went in.
    let base = std::env::temp_dir().join(format!("atlas-env-guard-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let (decoy, target) = (base.join("decoy"), base.join("target"));
    fs::create_dir_all(&decoy).expect("a folder");
    fs::create_dir_all(&target).expect("a folder");
    let git = |dir: &Path, args: &[&str], leaking: bool| {
        let mut command = Command::new("git");
        if leaking {
            command.env("GIT_DIR", decoy.join(".git"));
        }
        without_repo_env(&mut command);
        command
            .args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .output()
            .expect("git to run")
    };
    assert!(git(&decoy, &["init", "-q"], false).status.success());
    let before = fs::read_to_string(decoy.join(".git").join("config")).expect("config");
    assert!(git(&target, &["init", "-q"], true).status.success());
    assert!(git(&target, &["remote", "add", "origin", "https://example.invalid/x.git"], true).status.success());
    assert!(target.join(".git").join("config").exists(), "the repository was made in the folder it was asked for");
    assert_eq!(
        fs::read_to_string(decoy.join(".git").join("config")).expect("config"),
        before,
        "the decoy was not touched"
    );
    let _ = fs::remove_dir_all(&base);
}
