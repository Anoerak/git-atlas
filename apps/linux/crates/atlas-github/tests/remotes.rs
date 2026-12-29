use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::Git;
use atlas_github::repo_names::read_remote_slugs;

fn folder(name: &str) -> PathBuf {
    let base = std::env::var_os("TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let path = base.join(format!("atlas-remotes-{}-{name}", std::process::id()));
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
        .status()
        .expect("git runs");
    assert!(done.success(), "git {args:?}");
}

#[test]
fn every_remote_on_the_host_is_listed_once_however_it_is_spelled() {
    let dir = folder("many");
    git(&dir, &["init", "-q"]);
    git(&dir, &["remote", "add", "origin", "git@github.com:Lumen-Labs/Harbor-API.git"]);
    git(&dir, &["remote", "add", "mirror", "https://www.github.com/lumen-labs/harbor-api.git/"]);
    git(&dir, &["remote", "add", "fork", "ssh://git@ssh.github.com:443/mira-k/harbor-api.git"]);
    git(&dir, &["remote", "add", "work", "git@acme.ghe.com:team/tool.git"]);
    git(&dir, &["remote", "add", "plain", "/srv/git/local.git"]);
    let slugs = read_remote_slugs(&Git::new(&dir), "github.com");
    assert_eq!(slugs, ["Lumen-Labs/Harbor-API", "mira-k/harbor-api"]);
    assert_eq!(read_remote_slugs(&Git::new(&dir), "acme.ghe.com"), ["team/tool"]);
    assert!(read_remote_slugs(&Git::new(&dir), "git.example.org").is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_repository_with_no_remote_or_no_repository_gives_nothing() {
    let dir = folder("none");
    git(&dir, &["init", "-q"]);
    assert!(read_remote_slugs(&Git::new(&dir), "github.com").is_empty());
    let empty = folder("nogit");
    assert!(read_remote_slugs(&Git::new(&empty), "github.com").is_empty());
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(empty);
}
