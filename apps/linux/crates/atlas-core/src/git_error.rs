use std::fmt;

use crate::git_message::{clean_output, git_message};
use crate::tlf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// git ran and exited with a non-zero code, or was ended by a signal it did not cause.
    Exited,
    /// The program could not be started; `stderr` holds the system's words.
    Spawn,
    TimedOut,
    Cancelled,
    TooMuchOutput,
}

#[derive(Debug)]
pub struct GitError {
    pub args: Vec<String>,
    pub stdout: String,
    pub stderr: String,
    pub code: Option<i32>,
    pub failure: Failure,
}

impl GitError {
    fn verb(&self) -> &str {
        self.args.first().map_or("", String::as_str)
    }

    /// The line that says what went wrong: a hook's report or git's own error.
    pub fn message(&self) -> String {
        match self.failure {
            Failure::TimedOut => tlf!("git {command} took too long and was stopped", command = self.verb()),
            Failure::Cancelled => tlf!("git {command} was cancelled", command = self.verb()),
            Failure::TooMuchOutput => {
                tlf!("git {command} printed more than it can hold and was stopped", command = self.verb())
            }
            Failure::Spawn => self.stderr.trim().to_string(),
            Failure::Exited => {
                let said = git_message(&self.stderr);
                if !said.is_empty() {
                    return said;
                }
                let out_said = git_message(&self.stdout);
                if out_said.is_empty() { tlf!("git {command} failed", command = self.verb()) } else { out_said }
            }
        }
    }

    /// Everything git and its hooks printed, as a terminal would have shown it.
    pub fn output(&self) -> String {
        let parts: Vec<&str> =
            [self.stderr.as_str(), self.stdout.as_str()].into_iter().filter(|part| !part.trim().is_empty()).collect();
        clean_output(&parts.join("\n"))
    }
}

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

impl std::error::Error for GitError {}
