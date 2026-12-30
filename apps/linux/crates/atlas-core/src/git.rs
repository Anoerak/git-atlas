use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::cancel::CancelToken;
use crate::git_error::{Failure, GitError};
use crate::process::{Finished, execute};

pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

// For a run whose messages the code reads for something other than showing them. Only the message category changes: LC_ALL, which
// would win over it, becomes LC_CTYPE, so the encoding of file names and commit text stays what the user has.
fn english_messages(command: &mut Command) {
    if let Some(all) = std::env::var_os("LC_ALL").filter(|value| !value.is_empty()) {
        command.env("LC_CTYPE", all);
    }
    command.env_remove("LC_ALL").env_remove("LANGUAGE").env("LC_MESSAGES", "C");
}

/// The variables that point git at a repository, its index or its objects. git sets some of them for its own hooks, and a shell can
/// carry the rest. A handle names its repository by its folder, so a run does not inherit them: an index path left in the
/// environment would send a linked worktree, or another repository, to the wrong index.
pub const REPO_ENV: [&str; 13] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_PREFIX",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
    "GIT_GRAFT_FILE",
    "GIT_NO_REPLACE_OBJECTS",
    "GIT_REPLACE_REF_BASE",
    "GIT_SHALLOW_FILE",
];

/// Takes `REPO_ENV` out of the environment `command` will start with. For a git a test starts by hand.
pub fn without_repo_env(command: &mut Command) -> &mut Command {
    for key in REPO_ENV {
        command.env_remove(key);
    }
    command
}

/// What differs per run. `timeout: None` waits for ever, for operations that wait on the network or a hook.
#[derive(Clone, Debug)]
pub struct RunOptions {
    pub stdin: Option<Vec<u8>>,
    pub timeout: Option<Duration>,
    /// Added to the environment of this command only.
    pub env: Vec<(String, String)>,
    /// Overrides the token of the `Git` handle.
    pub cancel: Option<CancelToken>,
    /// Git's own messages in English, whatever the user's language. Off by default: what git says is shown to the user in their
    /// language. Set it on a run whose message text the code matches (a conflict, "nothing to commit"), not on a format-controlled read.
    pub english: bool,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self { stdin: None, timeout: Some(DEFAULT_TIMEOUT), env: Vec::new(), cancel: None, english: false }
    }
}

#[derive(Clone, Debug)]
pub struct Git {
    cwd: PathBuf,
    binary: OsString,
    cancel: Option<CancelToken>,
    env: Vec<(String, String)>,
}

impl Git {
    /// Runs `git` as found on PATH.
    pub fn new(cwd: impl Into<PathBuf>) -> Self {
        Self { cwd: cwd.into(), binary: OsString::from("git"), cancel: None, env: Vec::new() }
    }

    /// Runs another program in place of git, for tests that need a fake one.
    pub fn with_binary(mut self, binary: impl Into<OsString>) -> Self {
        self.binary = binary.into();
        self
    }

    /// The same handle (program, environment, token) working in another folder.
    pub fn at(&self, cwd: impl Into<PathBuf>) -> Self {
        Self { cwd: cwd.into(), ..self.clone() }
    }

    /// Added to the environment of every run of this handle, before the env of a single run.
    pub fn with_env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    /// Every run of this handle stops when the token is cancelled.
    pub fn with_cancel(mut self, token: CancelToken) -> Self {
        self.cancel = Some(token);
        self
    }

    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    /// The program this handle runs, as given.
    pub fn binary(&self) -> &OsStr {
        &self.binary
    }

    pub fn run(&self, args: &[&str]) -> Result<String, GitError> {
        self.run_with(args, RunOptions::default())
    }

    // GIT_OPTIONAL_LOCKS keeps reads from writing the index, which a file watcher would see as a change.
    pub fn run_with(&self, args: &[&str], options: RunOptions) -> Result<String, GitError> {
        let fail = |failure: Failure, stdout: String, stderr: String, code: Option<i32>| GitError {
            args: args.iter().map(|arg| arg.to_string()).collect(),
            stdout,
            stderr,
            code,
            failure,
        };
        let mut command = Command::new(&self.binary);
        command.args(args).current_dir(&self.cwd);
        without_repo_env(&mut command);
        command.env("GIT_OPTIONAL_LOCKS", "0").env("GIT_EDITOR", "true").env("GIT_TERMINAL_PROMPT", "0");
        if options.english {
            english_messages(&mut command);
        }
        command.envs(self.env.iter().map(|(key, value)| (OsStr::new(key), OsStr::new(value))));
        command.envs(options.env.iter().map(|(key, value)| (OsStr::new(key), OsStr::new(value))));
        let cancel = options.cancel.as_ref().or(self.cancel.as_ref());
        let finished = execute(command, options.stdin, options.timeout, cancel)
            .map_err(|error| fail(Failure::Spawn, String::new(), error.to_string(), None))?;
        let Finished { code, stdout, stderr, stop } = finished;
        let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
        match (stop, code) {
            (Some(Failure::TooMuchOutput), _) => Err(fail(Failure::TooMuchOutput, String::new(), text(stderr), code)),
            (Some(why), _) => Err(fail(why, text(stdout), text(stderr), code)),
            (None, Some(0)) => Ok(text(stdout)),
            (None, _) => Err(fail(Failure::Exited, text(stdout), text(stderr), code)),
        }
    }

    // None instead of an error, for probes where failure is an answer.
    pub fn probe(&self, args: &[&str]) -> Option<String> {
        self.run(args).ok()
    }

    /// The root of the working tree that holds `cwd`.
    pub fn toplevel(&self) -> Result<PathBuf, GitError> {
        self.run(&["rev-parse", "--show-toplevel"]).map(|text| PathBuf::from(text.trim_end_matches('\n')))
    }
}
