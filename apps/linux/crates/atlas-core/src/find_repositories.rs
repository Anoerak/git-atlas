//! The git repositories under a folder, found without running git: a folder with a `.git` inside (a folder, or the file of a worktree or a
//! submodule) is one, and nothing below it is searched. Port of find-repositories.swift. Hidden folders, the usual heavy ones and symbolic
//! links are skipped, and `depth` counts the levels below the folder itself.

use std::fs;
use std::path::{Path, PathBuf};

use crate::file_tree::natural_cmp;

/// How far down the folder scan looks: the folder that holds the projects, one for the group, one for the project.
pub const SCAN_DEPTH: usize = 3;

const SKIPPED: [&str; 6] = ["node_modules", "Pods", "DerivedData", "build", "target", "vendor"];

pub fn find_repositories(root: &Path, depth: usize) -> Vec<PathBuf> {
    let mut found = Vec::new();
    visit(root, depth, &mut found);
    found
}

fn visit(folder: &Path, left: usize, found: &mut Vec<PathBuf>) {
    if folder.join(".git").exists() {
        found.push(folder.to_path_buf());
        return;
    }
    if left == 0 {
        return;
    }
    let Ok(entries) = fs::read_dir(folder) else { return };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.') && !SKIPPED.contains(&name.as_str()))
        .collect();
    names.sort_by(|a, b| natural_cmp(&a.to_lowercase(), &b.to_lowercase()).then_with(|| a.cmp(b)));
    for name in names {
        visit(&folder.join(name), left - 1, found);
    }
}
