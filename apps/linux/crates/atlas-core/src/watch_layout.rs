// Where a repository keeps its work tree and its state, as real paths.

use std::path::{Path, PathBuf};

use crate::git::Git;
use crate::watch_error::WatchError;

#[derive(Debug, Clone)]
pub struct Layout {
    pub work: PathBuf,
    pub git: PathBuf,
    // The folder that holds the refs: the same as `git`, except in a linked work tree.
    pub common: PathBuf,
}

fn real(path: &str) -> PathBuf {
    let path = Path::new(path);
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

impl Layout {
    pub fn read(git: &Git) -> Result<Layout, WatchError> {
        let text =
            git.run(&["rev-parse", "--path-format=absolute", "--show-toplevel", "--git-dir", "--git-common-dir"])?;
        let lines: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
        let [work, git_dir, common] = lines[..] else {
            return Err(WatchError("git rev-parse gave an unexpected answer".into()));
        };
        Ok(Layout { work: real(work), git: real(git_dir), common: real(common) })
    }

    /// The git directories to test paths against: just one unless this is a linked work tree.
    pub fn git_dirs(&self) -> Vec<&Path> {
        if self.common == self.git { vec![&self.git] } else { vec![&self.git, &self.common] }
    }
}
