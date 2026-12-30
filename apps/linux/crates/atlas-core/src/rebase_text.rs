//! The words of the editor's summary: the headline over the rows and the tags under it. Port of rebase-text.swift.

use crate::commit::short_hash;
use crate::rebase_check::{RebaseCheck, StepState};
use crate::rebase_groups::PlanSummary;
use crate::rebase_model::{CommitIndex, PlanStep, RebaseAction};
use crate::rebase_rows::files_list;
use crate::text::tl;
use crate::{tlf, tlnf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Warn,
    Squash,
    Reword,
}

impl Tone {
    pub fn name(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Warn => "warn",
            Self::Squash => "squash",
            Self::Reword => "reword",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryTag {
    /// The kind of icon: merge, edit, trash, file, check, warn, sync or cloud.
    pub icon: &'static str,
    pub tone: Tone,
    pub text: String,
}

pub fn headline(summary: &PlanSummary) -> String {
    if summary.result == summary.total {
        tlnf!("{count} commit", "{count} commits", summary.total)
    } else {
        tlnf!(
            "{count} commit becomes {result}",
            "{count} commits become {result}",
            summary.total,
            result = summary.result
        )
    }
}

/// The first step the check says would stop the rebase, as a sentence.
pub fn stop_text(check: Option<&RebaseCheck>, steps: &[PlanStep], index: &CommitIndex) -> Option<String> {
    let stopped = check?.steps.iter().find(|step| step.state == StepState::Conflict)?;
    let last = steps.iter().rev().find(|step| step.action != RebaseAction::Drop);
    let files = files_list(&stopped.files);
    if last.is_some_and(|last| last.hash == stopped.hash) {
        return Some(if files.is_empty() {
            tl("Would stop at the last commit")
        } else {
            tlf!("Would stop at the last commit: {files}", files = files)
        });
    }
    let place = index.get(&stopped.hash).map_or_else(|| short_hash(&stopped.hash).to_string(), |c| c.subject.clone());
    Some(if files.is_empty() {
        tlf!("Would stop at {place}", place = place)
    } else {
        tlf!("Would stop at {place}: {files}", place = place, files = files)
    })
}

pub struct SummaryInput<'a> {
    pub summary: PlanSummary,
    pub check: Option<&'a RebaseCheck>,
    pub checking: bool,
    pub steps: &'a [PlanStep],
    pub index: &'a CommitIndex,
    /// How many of the commits the upstream branch already has.
    pub pushed: usize,
    pub upstream: Option<&'a str>,
    pub edited: bool,
}

fn tag(icon: &'static str, tone: Tone, text: String) -> SummaryTag {
    SummaryTag { icon, tone, text }
}

pub fn summary_tags(input: &SummaryInput) -> Vec<SummaryTag> {
    let summary = &input.summary;
    let mut tags = Vec::new();
    if summary.squashed > 0 {
        tags.push(tag("merge", Tone::Squash, tlf!("{count} squashed", count = summary.squashed)));
    }
    if summary.reworded > 0 {
        tags.push(tag("edit", Tone::Reword, tlf!("{count} reworded", count = summary.reworded)));
    }
    if summary.dropped > 0 {
        tags.push(tag("trash", Tone::Neutral, tlf!("{count} dropped", count = summary.dropped)));
    }
    if summary.edits > 0 {
        tags.push(tag("file", Tone::Neutral, tlnf!("{count} stop to edit", "{count} stops to edit", summary.edits)));
    }
    if !input.edited {
        tags.push(tag("check", Tone::Neutral, tl("No change to the plan yet")));
    }
    if let Some(stop) = stop_text(input.check, input.steps, input.index) {
        tags.push(tag("warn", Tone::Warn, stop));
    } else if input.checking {
        tags.push(tag("sync", Tone::Neutral, tl("Checking for conflicts")));
    } else if input.check.is_some_and(|check| !check.supported) {
        tags.push(tag("warn", Tone::Neutral, tl("This version of git cannot check for conflicts")));
    } else if let Some(error) = input.check.and_then(|check| check.error.as_ref()) {
        tags.push(tag("warn", Tone::Warn, error.clone()));
    } else if input.check.is_some() {
        tags.push(tag("check", Tone::Neutral, tl("No conflicts expected")));
    }
    if let (true, Some(upstream)) = (input.pushed > 0, input.upstream) {
        let remote = upstream.split('/').next().unwrap_or(upstream);
        tags.push(tag(
            "cloud",
            Tone::Neutral,
            tlnf!("{count} is already on {remote}", "{count} are already on {remote}", input.pushed, remote = remote),
        ));
    }
    tags
}
