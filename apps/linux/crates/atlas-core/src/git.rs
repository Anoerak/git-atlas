use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug)]
pub struct GitError {
    pub args: Vec<String>,
    pub stderr: String,
    pub code: Option<i32>,
}

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let said = self.stderr.trim();
        if said.is_empty() {
            write!(f, "git {} failed", self.args.join(" "))
        } else {
            write!(f, "{said}")
        }
    }
}

impl std::error::Error for GitError {}

#[derive(Clone, Debug)]
pub struct Git {
    cwd: PathBuf,
}

impl Git {
    pub fn new(cwd: impl Into<PathBuf>) -> Self {
        Self { cwd: cwd.into() }
    }

    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    // GIT_OPTIONAL_LOCKS keeps reads from writing the index, which a file watcher would see as a change.
    // Blocking and without a timeout for now: the async runner with cancellation is the next piece.
    pub fn run(&self, args: &[&str]) -> Result<String, GitError> {
        let fail = |stderr: String, code: Option<i32>| GitError {
            args: args.iter().map(|arg| arg.to_string()).collect(),
            stderr,
            code,
        };
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.cwd)
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_EDITOR", "true")
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .map_err(|error| fail(error.to_string(), None))?;
        if !output.status.success() {
            return Err(fail(String::from_utf8_lossy(&output.stderr).into_owned(), output.status.code()));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    // None instead of an error, for probes where failure is an answer.
    pub fn probe(&self, args: &[&str]) -> Option<String> {
        self.run(args).ok()
    }
}
