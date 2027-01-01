//! What goes to an assistant for a commit message: the staged changes (or the amended commit), cut to a size that fits, with lock files
//! and files that may hold secrets left out, and the text that tells the person what is in it before it is sent.

use crate::action_error::ActionError;
use crate::action_support::current_branch;
use crate::assist_left_out::{LeftOutReason, left_out_line, left_out_reason, left_out_text};
use crate::assist_prompt::{
    FittedPatches, PATCH_BUDGET, PATCH_PER_FILE, PromptInput, RECENT_SUBJECTS, build_commit_prompt, fit_patches,
    split_patch,
};
use crate::diff_files::{empty_tree, read_diff_files};
use crate::git::Git;
use crate::status::FileChange;
use crate::text::tl;
use crate::{tlf, tlnf};

/// The most paths one diff is asked for.
const MAX_PATHS: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOutFile {
    pub path: String,
    pub status: String,
    pub reason: LeftOutReason,
}

/// What is sent, and the text that tells the person about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitMessageJob {
    pub prompt: String,
    pub consent: String,
}

/// `to` is who gets it, as the sentence names them.
pub fn consent_text(sending: &str, shown: usize, chars: usize, recent: usize, left_out: &[LeftOutFile]) -> String {
    let kilobytes = ((chars as f64 / 1024.0).round() as usize).max(1);
    let mut lines = vec![
        sending.to_string(),
        tlnf!(
            "- the changes of {count} staged file (about {size} KB)",
            "- the changes of {count} staged files (about {size} KB)",
            shown,
            size = kilobytes
        ),
        tlnf!("- the subjects of your last {count} commit", "- the subjects of your last {count} commits", recent),
    ];
    if !left_out.is_empty() {
        let reasons: Vec<LeftOutReason> = left_out.iter().map(|file| file.reason).collect();
        lines.extend([String::new(), left_out_line(&reasons)]);
    }
    lines.extend([String::new(), tl("Nothing else leaves your computer.")]);
    lines.join("\n")
}

// What goes into the commit: the index against HEAD, or against the parent of HEAD when the last commit is being amended.
fn diff_base(git: &Git, amend: bool) -> Result<Vec<String>, ActionError> {
    if !amend {
        return Ok(vec!["--cached".to_string()]);
    }
    let parent =
        git.probe(&["rev-parse", "--verify", "-q", "HEAD^"]).map(|text| text.trim().to_string()).unwrap_or_default();
    Ok(vec!["--cached".to_string(), if parent.is_empty() { empty_tree(git)? } else { parent }])
}

fn paths(files: &[&FileChange]) -> Vec<String> {
    files.iter().flat_map(|file| file.old_path.iter().chain(std::iter::once(&file.path)).cloned()).collect()
}

fn status_letter(file: &FileChange) -> String {
    format!("{:?}", file.status)
}

/// Reads the staged changes and builds what is sent. Lock files and files that may hold secrets stay out. `sending` says who gets it: the
/// first line of the text shown before it is sent.
pub fn prepare_commit_message(git: &Git, amend: bool, sending: &str) -> Result<CommitMessageJob, ActionError> {
    let base = diff_base(git, amend)?;
    let base_args: Vec<&str> = base.iter().map(String::as_str).collect();
    let files = read_diff_files(git, &base_args)?;
    if files.is_empty() {
        return Err(ActionError::refused(if amend {
            tl("This commit has no changes to describe.")
        } else {
            tl("Nothing is staged. Stage some changes first.")
        }));
    }
    let mut left_out: Vec<LeftOutFile> = Vec::new();
    let mut included: Vec<&FileChange> = Vec::new();
    for file in &files {
        match left_out_reason(&file.path) {
            Some(reason) => left_out.push(LeftOutFile { path: file.path.clone(), status: status_letter(file), reason }),
            None => included.push(file),
        }
    }
    included.truncate(MAX_PATHS);
    let reasons: Vec<LeftOutReason> = left_out.iter().map(|file| file.reason).collect();
    let patches = if included.is_empty() {
        Vec::new()
    } else {
        let mut args = vec!["--literal-pathspecs", "diff", "--no-color", "--no-ext-diff", "-M", "-U2"];
        args.extend(base_args.iter().copied());
        args.push("--");
        let listed = paths(&included);
        args.extend(listed.iter().map(String::as_str));
        split_patch(&git.run(&args)?)
    };
    if patches.is_empty() {
        return Err(ActionError::refused(tlf!(
            "Git Atlas does not send {what}, and that is all that is staged. Write this message yourself.",
            what = tl(left_out_text(&reasons))
        )));
    }
    let fitted: FittedPatches = fit_patches(&patches, PATCH_BUDGET, PATCH_PER_FILE);
    let mut lines: Vec<String> = included.iter().map(|file| format!("{} {}", status_letter(file), file.path)).collect();
    lines.extend(left_out.iter().map(|file| format!("{} {} (changes not shown)", file.status, file.path)));
    let recent: Vec<String> = git
        .probe(&["log", &format!("--max-count={RECENT_SUBJECTS}"), "--format=%s"])
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect();
    let amending =
        if amend { git.probe(&["log", "-1", "--format=%B"]).map(|text| text.trim().to_string()) } else { None };
    let branch = current_branch(git);
    let prompt = build_commit_prompt(&PromptInput {
        branch: branch.as_deref(),
        recent: &recent,
        files: &lines,
        patches: &fitted,
        amending: amending.as_deref(),
    });
    let consent = consent_text(sending, fitted.shown, fitted.text.encode_utf16().count(), recent.len(), &left_out);
    Ok(CommitMessageJob { prompt, consent })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_consent_text_says_what_is_sent_and_what_is_left_out() {
        let left = vec![LeftOutFile { path: "Cargo.lock".into(), status: "M".into(), reason: LeftOutReason::Lock }];
        let sending = "Git Atlas sends these to a GitHub Copilot model to write the message:";
        let text = consent_text(sending, 3, 2048, 1, &left);
        assert_eq!(
            text,
            "Git Atlas sends these to a GitHub Copilot model to write the message:\n- the changes of 3 staged files (about 2 KB)\n- the subjects of your last 1 commit\n\n1 file left out: lock files and minified files.\n\nNothing else leaves your computer."
        );
        assert!(
            consent_text("x", 1, 10, 12, &[]).contains("about 1 KB")
                && !consent_text("x", 1, 10, 12, &[]).contains("left out")
        );
    }
}
