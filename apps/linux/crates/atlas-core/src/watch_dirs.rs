// The folders that carry an inotify watch. inotify watches one folder, not a tree, so the tree is walked and each folder
// that matters gets its own watch, and new folders get theirs when they appear.

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

pub struct Dirs {
    watched: BTreeSet<PathBuf>,
    limit: usize,
    incomplete: bool,
}

impl Dirs {
    pub fn new(limit: usize) -> Self {
        Dirs { watched: BTreeSet::new(), limit, incomplete: false }
    }

    pub fn len(&self) -> usize {
        self.watched.len()
    }

    /// Some folder could not be watched because the limit, or the system's, was reached: changes there will not be seen.
    pub fn incomplete(&self) -> bool {
        self.incomplete
    }

    /// A new pass over the tree starts with a clean slate: only what it cannot watch now counts.
    pub fn forget_incomplete(&mut self) {
        self.incomplete = false;
    }

    pub fn contains(&self, dir: &Path) -> bool {
        self.watched.contains(dir)
    }

    /// True when the folder was not watched before and is now.
    pub fn add(&mut self, watcher: &mut RecommendedWatcher, dir: &Path) -> bool {
        if self.watched.contains(dir) {
            return false;
        }
        if self.watched.len() >= self.limit {
            self.incomplete = true;
            return false;
        }
        match watcher.watch(dir, RecursiveMode::NonRecursive) {
            Ok(()) => {
                self.watched.insert(dir.to_path_buf());
                true
            }
            Err(error) => {
                // A folder that is gone again is no loss; the system's limit is.
                if matches!(error.kind, notify::ErrorKind::MaxFilesWatch) {
                    self.incomplete = true;
                }
                false
            }
        }
    }

    /// The folder was removed or moved away, and so were the ones below it: the system dropped their watches.
    pub fn forget(&mut self, path: &Path) {
        let below: Vec<PathBuf> =
            self.watched.range(path.to_path_buf()..).take_while(|dir| dir.starts_with(path)).cloned().collect();
        for dir in below {
            self.watched.remove(&dir);
        }
    }

    /// `root` and every folder below it except the ones named in `skip` and any `.git`.
    pub fn add_tree(&mut self, watcher: &mut RecommendedWatcher, root: &Path, skip: &HashSet<PathBuf>) {
        let mut pending = vec![root.to_path_buf()];
        while let Some(dir) = pending.pop() {
            // A folder that could not be watched (the limit, or gone again) is not walked either.
            if skip.contains(&dir) || !self.add(watcher, &dir) && !self.contains(&dir) {
                continue;
            }
            pending.extend(subfolders(&dir).filter(|child| child.file_name().is_some_and(|name| name != ".git")));
        }
    }

    /// `root` and every folder below it, for the refs, which hold a folder per branch name part.
    pub fn add_all(&mut self, watcher: &mut RecommendedWatcher, root: &Path) {
        self.add_tree(watcher, root, &HashSet::new());
    }
}

// Real folders only: a link to a folder is not followed, so a cycle or a link out of the repository cannot be walked.
pub fn subfolders(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
}
