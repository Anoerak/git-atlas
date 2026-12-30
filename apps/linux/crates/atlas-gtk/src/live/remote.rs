//! What the shell widget asks of a repository that has a window: stage, unstage and commit. The repository is named by its folder and
//! must be one that is open; a file must be in its current status. The work is the window's own, queued like the buttons' work.

use std::path::Path;
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::diff_model::ChangeGroup;
use atlas_core::status::ParsedStatus;

use super::{ALL, Live, actions};
use crate::changes::Request;
use crate::changes::staging;

const FAILURE_CHARS: usize = 200;

fn open_at(root: &str) -> Option<Rc<Live>> {
    if !Path::new(root).is_absolute() {
        return None;
    }
    ALL.with(|all| all.borrow().values().find(|live| live.root == Path::new(root)).cloned())
}

/// The request for one file, or for every file that can still move when `file` is empty: staging takes the changed and the untracked
/// ones, unstaging the staged ones. None when there is nothing to move.
pub(super) fn request_for(status: &ParsedStatus, file: &str, stage: bool) -> Option<Request> {
    let groups: &[(ChangeGroup, &[atlas_core::status::FileChange])] = if stage {
        &[
            (ChangeGroup::Conflicted, &status.conflicted),
            (ChangeGroup::Changed, &status.changed),
            (ChangeGroup::Untracked, &status.untracked),
        ]
    } else {
        &[(ChangeGroup::Staged, &status.staged)]
    };
    if file.is_empty() {
        let paths: Vec<String> = groups
            .iter()
            .filter_map(|(group, files)| staging::all(*group, files))
            .flat_map(|request| request.paths)
            .collect();
        return (!paths.is_empty()).then_some(Request { stage, paths });
    }
    groups.iter().find_map(|(group, files)| {
        files.iter().find(|candidate| candidate.path == file).map(|found| staging::toggle(*group, found))
    })
}

pub fn stage_for(root: &str, file: &str, stage: bool) -> Result<(), &'static str> {
    let live = open_at(root).ok_or("That repository is not open.")?;
    let request = request_for(&live.shown.borrow().0.status, file, stage).ok_or("There is nothing to move.")?;
    actions::enqueue(&live, actions::Job::Stage(request));
    Ok(())
}

/// Continues the operation git is stopped in, or asks whether to abort it. The question shows on the window of the repository, which
/// comes forward so that it is seen; Continue is queued, and the core refuses it while files are in conflict.
pub(super) fn operation_in(live: &Rc<Live>, abort: bool) -> Result<(), &'static str> {
    let kind = live.shown.borrow().0.status.operation.ok_or("Nothing is stopped there.")?;
    if abort {
        live.ui.window.present();
        actions::abort(live, kind);
    } else {
        actions::enqueue(live, actions::Job::Continue(kind));
    }
    Ok(())
}

pub fn operation_for(root: &str, abort: bool) -> Result<(), &'static str> {
    operation_in(&open_at(root).ok_or("That repository is not open.")?, abort)
}

pub fn commit_for(root: &str, message: String, amend: bool) -> Result<(), &'static str> {
    let live = open_at(root).ok_or("That repository is not open.")?;
    actions::enqueue(&live, actions::Job::Commit { message, amend });
    Ok(())
}

/// The first line of what git said, cut to a length the bar can hold.
pub(super) fn short_failure(message: &str) -> String {
    let line = message.lines().find(|line| !line.trim().is_empty()).unwrap_or("").trim();
    if line.chars().count() <= FAILURE_CHARS {
        return line.to_string();
    }
    let cut: String = line.chars().take(FAILURE_CHARS - 1).collect();
    format!("{cut}…")
}

#[cfg(test)]
mod tests {
    use atlas_core::status::{ChangeStatus, FileChange};

    use super::*;

    fn file(path: &str, old: Option<&str>, status: ChangeStatus) -> FileChange {
        FileChange { path: path.into(), old_path: old.map(String::from), status, additions: None, deletions: None }
    }

    fn status() -> ParsedStatus {
        ParsedStatus {
            staged: vec![file("b.txt", Some("a.txt"), ChangeStatus::R), file("both.rs", None, ChangeStatus::M)],
            changed: vec![file("both.rs", None, ChangeStatus::M), file("c.rs", None, ChangeStatus::M)],
            untracked: vec![file("new.rs", None, ChangeStatus::A)],
            conflicted: vec![file("x.rs", None, ChangeStatus::U)],
            ..ParsedStatus::default()
        }
    }

    #[test]
    fn one_file_moves_to_the_other_side_and_a_staged_rename_takes_both_paths() {
        let status = status();
        assert_eq!(request_for(&status, "c.rs", true), Some(Request { stage: true, paths: vec!["c.rs".into()] }));
        assert_eq!(
            request_for(&status, "b.txt", false),
            Some(Request { stage: false, paths: vec!["a.txt".into(), "b.txt".into()] })
        );
        assert_eq!(
            request_for(&status, "x.rs", true),
            Some(Request { stage: true, paths: vec!["x.rs".into()] }),
            "a resolved file is staged"
        );
        assert_eq!(
            request_for(&status, "both.rs", true).map(|r| r.stage),
            Some(true),
            "a file in both lists is staged from the changed one"
        );
        assert_eq!(request_for(&status, "both.rs", false).map(|r| r.stage), Some(false));
    }

    #[test]
    fn a_file_that_is_not_there_or_is_on_the_wrong_side_is_refused() {
        let status = status();
        assert_eq!(request_for(&status, "nowhere.rs", true), None);
        assert_eq!(request_for(&status, "c.rs", false), None, "a file that is not staged cannot be unstaged");
        assert_eq!(request_for(&status, "../../etc/passwd", true), None);
        assert_eq!(request_for(&status, "new.rs", false), None);
    }

    #[test]
    fn all_takes_what_can_move_and_leaves_the_conflicts_out() {
        let status = status();
        let staged = request_for(&status, "", true).expect("something to stage");
        assert_eq!(
            staged.paths,
            ["both.rs", "c.rs", "new.rs"],
            "the changed and the untracked files, the conflicted ones one by one"
        );
        let unstaged = request_for(&status, "", false).expect("something to unstage");
        assert_eq!(unstaged.paths, ["a.txt", "b.txt", "both.rs"]);
        assert_eq!(request_for(&ParsedStatus::default(), "", true), None);
        assert_eq!(request_for(&ParsedStatus::default(), "", false), None);
    }

    #[test]
    fn a_folder_that_is_not_open_or_not_absolute_is_refused() {
        assert_eq!(stage_for("/nowhere/at/all", "a", true), Err("That repository is not open."));
        assert_eq!(commit_for("relative/path", "m".into(), false), Err("That repository is not open."));
    }

    #[test]
    fn a_failure_is_its_first_line_cut_to_fit() {
        assert_eq!(short_failure("\n  hook said no\nmore detail"), "hook said no");
        assert_eq!(short_failure(""), "");
        let long = "x".repeat(500);
        let cut = short_failure(&long);
        assert_eq!(cut.chars().count(), 200);
        assert!(cut.ends_with('…'));
    }
}
