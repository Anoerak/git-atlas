//! Runs `git rebase -i` with a plan as its todo, so hooks, conflicts and stops behave as in a terminal. Port of rebase-run.swift.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::action_error::ActionError;
use crate::action_support::{REBASE_STOPPED, guard_no_operation, is_conflict, network, require_branch, said};
use crate::git::Git;
use crate::operation::{OperationKind, absolute_git_dir, read_operation};
use crate::rebase_model::{PlanStep, RebaseAction, RebaseOptions};
use crate::rebase_source::free_backup_name;
use crate::rebase_todo::{Todo, build_todo, shell_quote};
use crate::status::read_parsed_status;
use crate::text::{n_, tl};
use crate::{tlf, tlnf};

const FOLDER: &str = "git-atlas-rebase";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebaseRun {
    /// The commit to rebase onto, and how the user named it.
    pub onto: String,
    pub label: String,
    /// The tip the plan was made for.
    pub head: String,
    pub steps: Vec<PlanStep>,
    pub options: RebaseOptions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebaseOutcome {
    pub message: String,
    /// The rebase waits for the person: a conflict, an edit stop or a failed command.
    pub stopped: bool,
}

/// Inside the git directory, so nothing shows up in the work tree and it goes with the repository.
pub fn rebase_folder(git: &Git) -> Option<PathBuf> {
    absolute_git_dir(git).map(|dir| dir.join(FOLDER))
}

pub fn remove_rebase_files(git: &Git) {
    if let Some(dir) = rebase_folder(git) {
        let _ = fs::remove_dir_all(dir);
    }
}

fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, text)?;
    fs::rename(&temporary, path)
}

/// The todo and the messages it reads, fresh for this rebase. The rebase can stop and be continued much later, so they stay until
/// it ends.
fn write_rebase_files(todo: &Todo, dir: &Path) -> io::Result<PathBuf> {
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir)?;
    let path = dir.join("todo");
    write_atomic(&path, &todo.text)?;
    for file in &todo.files {
        write_atomic(&dir.join(&file.name), &file.text)?;
    }
    Ok(path)
}

fn is_hash(text: &str) -> bool {
    matches!(text.len(), 40 | 64) && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn bad_plan(run: &RebaseRun) -> Option<&'static str> {
    if !is_hash(&run.onto) || !is_hash(&run.head) {
        return Some(n_("The rebase base is not a commit."));
    }
    if run.steps.is_empty() {
        return Some(n_("There is nothing to rebase."));
    }
    run.steps.iter().any(|step| !is_hash(&step.hash)).then_some(n_("The plan holds a line git would not understand."))
}

/// What to tell after a rebase that ended: the branch is rewritten, so the upstream may now be behind it in git's eyes.
fn afterwards(git: &Git, label: &str, kept: usize) -> String {
    let mut notes = vec![tlnf!(
        "Rebased {count} commit onto {label}.",
        "Rebased {count} commits onto {label}.",
        kept,
        label = label
    )];
    let behind: usize =
        git.probe(&["rev-list", "--count", "HEAD..@{u}"]).and_then(|text| text.trim().parse().ok()).unwrap_or(0);
    if behind > 0 {
        notes.push(tl("Commits that were already on the upstream branch changed, so the branch needs a force push."));
    }
    if read_parsed_status(git).is_ok_and(|status| !status.conflicted.is_empty()) {
        notes.push(tl("Your stashed changes conflict with the result. They are still in the stash."));
    }
    notes.join(" ")
}

pub fn run_rebase(git: &Git, run: &RebaseRun) -> Result<RebaseOutcome, ActionError> {
    if let Some(invalid) = bad_plan(run) {
        return Err(ActionError::refused(tl(invalid)));
    }
    guard_no_operation(git)?;
    let branch = require_branch(git, n_("Check out a branch before rebasing it."))?;
    if git.run(&["rev-parse", "HEAD"])?.trim() != run.head {
        return Err(ActionError::refused(tlf!(
            "{branch} changed since the editor opened. Close it and open it again.",
            branch = branch
        )));
    }

    let dir = rebase_folder(git).ok_or_else(|| ActionError::refused(tl("This folder is not a git repository.")))?;
    let todo = build_todo(&run.steps, &dir.to_string_lossy(), &git.binary().to_string_lossy());
    let todo_path = write_rebase_files(&todo, &dir)
        .map_err(|error| ActionError::refused(tlf!("The plan could not be written: {error}.", error = error)))?;
    let backup = if run.options.backup {
        let name = free_backup_name(git, &branch);
        git.run(&["branch", &name, "HEAD"])?;
        Some(name)
    } else {
        None
    };

    let kept = run.steps.iter().filter(|step| step.action != RebaseAction::Drop && !step.action.melts()).count();
    let mut options = network();
    options.env.push(("GIT_SEQUENCE_EDITOR".to_string(), format!("cp {}", shell_quote(&todo_path.to_string_lossy()))));
    let autostash = if run.options.autostash { "--autostash" } else { "--no-autostash" };
    let result = git.run_with(&["rebase", "-i", autostash, "--no-autosquash", &run.onto], options);

    if let Err(error) = result {
        if read_operation(git) != Some(OperationKind::Rebase) {
            // It never started: nothing to keep, and the backup points at the commit the branch still has.
            remove_rebase_files(git);
            if let Some(name) = &backup {
                let _ = git.run(&["branch", "-d", name]);
            }
            if said(&error, &["cannot rebase"]) {
                return Err(ActionError::refused(tl(
                    "Rebase needs a clean working tree. Commit or stash your local changes, then try again.",
                )));
            }
            return Err(error.into());
        }
        let message = if is_conflict(&error) {
            tl(REBASE_STOPPED)
        } else {
            tlf!(
                "The rebase stopped: {error}. Fix it in the Changes page, then continue or abort.",
                error = error.message().trim_end_matches('.')
            )
        };
        return Ok(RebaseOutcome { message, stopped: true });
    }
    if read_operation(git) == Some(OperationKind::Rebase) {
        return Ok(RebaseOutcome {
            message: tl("The rebase stopped to let you edit a commit. Amend it, then continue from the Changes page."),
            stopped: true,
        });
    }
    remove_rebase_files(git);
    let note =
        backup.map(|name| format!(" {}", tlf!("The old branch is kept as {name}.", name = name))).unwrap_or_default();
    Ok(RebaseOutcome { message: format!("{}{note}", afterwards(git, &run.label, kept)), stopped: false })
}
