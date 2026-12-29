// Runs the VS Code extension's own readCommit (through apps/macos/tools/dump-core.mts, read only) on a repository and compares what
// it reads with what this crate reads: the message, the parents, and the files with their status and counts.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::commit_detail::CommitView;

use super::parity::{available as extension_available, list, quote};

const FILTER: &str = r#"{"branches":"all","remotes":true,"tags":true,"stashes":true,"firstParent":false}"#;

const COMPARE: &str = r#"
const fs = require('fs'), assert = require('assert')
const strip = v => Array.isArray(v) ? v.map(strip)
  : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).filter(([, x]) => x !== null && x !== undefined).map(([k, x]) => [k, strip(x)]))
  : v
const [dump, ours] = process.argv.slice(1)
assert.deepStrictEqual(strip(JSON.parse(fs.readFileSync(ours, 'utf8'))), strip(JSON.parse(fs.readFileSync(dump, 'utf8')).commits))
"#;

pub fn available() -> bool {
    extension_available()
}

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize().unwrap()
}

fn node(args: &[&str]) -> std::process::Output {
    let mut command = Command::new("node");
    atlas_core::git::without_repo_env(&mut command);
    command
        .args(["--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"])
        .args(args)
        .envs(super::ENV.iter().copied())
        .env("GIT_ATLAS_EXTENSION", project().join("apps/vscode"))
        .env("GIT_BINARY", "/usr/bin/git")
        .output()
        .unwrap()
}

fn number(value: Option<u32>) -> String {
    value.map_or_else(|| "null".to_string(), |n| n.to_string())
}

pub fn commit_json(view: &CommitView) -> String {
    let d = &view.detail;
    let files = list(
        view.files
            .iter()
            .map(|file| {
                let old = file.old_path.as_deref().map_or_else(|| "null".to_string(), quote);
                format!(
                    "{{\"path\":{},\"oldPath\":{old},\"status\":\"{:?}\",\"additions\":{},\"deletions\":{}}}",
                    quote(&file.path),
                    file.status,
                    number(file.additions),
                    number(file.deletions)
                )
            })
            .collect(),
    );
    let parents = list(d.parents.iter().map(|parent| quote(parent)).collect());
    format!(
        "{{\"detail\":{{\"hash\":{},\"parents\":{parents},\"authorName\":{},\"authorEmail\":{},\"authorTime\":{},\"subject\":{},\"committerName\":{},\"committerTime\":{},\"body\":{}}},\"files\":{files},\"authorAvatar\":{}}}",
        quote(&d.hash),
        quote(&d.author_name),
        quote(&d.author_email),
        d.author_time,
        quote(&d.subject),
        quote(&d.committer_name),
        d.committer_time,
        quote(&d.body),
        quote(&view.author_avatar)
    )
}

/// Panics with the difference when the extension reads any of these commits differently.
pub fn same_commits(repo: &Path, views: &[CommitView], label: &str) {
    let work = std::env::temp_dir().join(format!(
        "atlas-commit-parity-{}-{}",
        std::process::id(),
        label.replace([' ', '/'], "-")
    ));
    std::fs::create_dir_all(&work).unwrap();
    let hashes: Vec<&str> = views.iter().map(|view| view.detail.hash.as_str()).collect();
    let script = project().join("apps/macos/tools/dump-core.mts");
    let dump = node(&[script.to_str().unwrap(), repo.to_str().unwrap(), FILTER, "50", &hashes.join(",")]);
    assert!(dump.status.success(), "{label}: the extension failed: {}", String::from_utf8_lossy(&dump.stderr));
    let ours = format!(
        "{{{}}}",
        views
            .iter()
            .map(|view| format!("{}:{}", quote(&view.detail.hash), commit_json(view)))
            .collect::<Vec<_>>()
            .join(",")
    );
    let (theirs_file, ours_file) = (work.join("dump.json"), work.join("ours.json"));
    std::fs::write(&theirs_file, &dump.stdout).unwrap();
    std::fs::write(&ours_file, ours).unwrap();
    let compare = node(&["-e", COMPARE, theirs_file.to_str().unwrap(), ours_file.to_str().unwrap()]);
    let ok = compare.status.success();
    let said = String::from_utf8_lossy(&compare.stderr).into_owned();
    if ok {
        let _ = std::fs::remove_dir_all(&work);
    }
    assert!(ok, "{label}: differs from the extension (files in {}):\n{said}", work.display());
}
