//! The rebase as the editor holds it: the order of the rows, an action for each commit git replays, and the messages the user wrote.
//! Port of rebase-plan.swift.

use std::collections::HashMap;

use crate::rebase_model::{CommitIndex, RebaseAction, RebaseCommit, RebaseKind, index_commits};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebasePlan {
    /// What is on screen, newest first, and it includes the rows git does not replay.
    pub order: Vec<String>,
    /// Every replayed commit has an action.
    pub actions: HashMap<String, RebaseAction>,
    /// Messages the user wrote, by the commit that holds them: the one that is reworded, or the first of a squash.
    pub messages: HashMap<String, String>,
}

impl RebasePlan {
    pub fn new(commits: &[RebaseCommit], autosquash: bool) -> Self {
        let actions = commits
            .iter()
            .filter(|commit| commit.kind == RebaseKind::Pick)
            .map(|commit| (commit.hash.clone(), RebaseAction::Pick))
            .collect();
        let plan = Self {
            order: commits.iter().map(|commit| commit.hash.clone()).collect(),
            actions,
            messages: HashMap::new(),
        };
        if autosquash { plan.autosquashed(&index_commits(commits)) } else { plan }
    }

    pub fn setting_action(&self, action: RebaseAction, hash: &str) -> Self {
        let mut copy = self.clone();
        if let Some(current) = copy.actions.get_mut(hash) {
            *current = action;
        }
        copy
    }

    /// An absent or blank message takes the edit back.
    pub fn setting_message(&self, message: Option<&str>, hash: &str) -> Self {
        let text = message.map_or("", str::trim);
        let mut copy = self.clone();
        if text.is_empty() {
            copy.messages.remove(hash);
        } else {
            copy.messages.insert(hash.to_string(), text.to_string());
        }
        copy
    }

    /// Puts a row just above `before`, or at the bottom when there is none. An unknown row or place changes nothing.
    pub fn moving(&self, hash: &str, before: Option<&str>) -> Self {
        if Some(hash) == before || !self.order.iter().any(|row| row == hash) {
            return self.clone();
        }
        let mut rest: Vec<String> = self.order.iter().filter(|row| row.as_str() != hash).cloned().collect();
        let at = match before {
            None => rest.len(),
            Some(place) => match rest.iter().position(|row| row == place) {
                Some(at) => at,
                None => return self.clone(),
            },
        };
        rest.insert(at, hash.to_string());
        Self { order: rest, ..self.clone() }
    }

    /// The replayed rows, oldest first: the order git applies them in.
    pub fn replay_order(&self) -> Vec<String> {
        self.order.iter().filter(|hash| self.actions.contains_key(*hash)).rev().cloned().collect()
    }

    /// What `git rebase --autosquash` does: every `fixup!` and `squash!` commit goes right after the commit it names and melts into
    /// it. The rows git does not replay keep their places.
    pub fn autosquashed(&self, index: &CommitIndex) -> Self {
        let replayed = self.replay_order();
        let mut attached: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut root: HashMap<&str, &str> = HashMap::new();
        let mut actions = self.actions.clone();
        for (at, hash) in replayed.iter().enumerate() {
            let Some((squash, text)) = index.get(hash).and_then(|commit| squash_marker(&commit.subject)) else {
                continue;
            };
            let Some(target) = target_of(text, &replayed[..at], index) else { continue };
            let top = root.get(target).copied().unwrap_or(target);
            root.insert(hash, top);
            attached.entry(top).or_default().push(hash);
            actions.insert(hash.clone(), if squash { RebaseAction::Squash } else { RebaseAction::Fixup });
        }
        if attached.is_empty() {
            return self.clone();
        }
        let sequence: Vec<&str> = replayed
            .iter()
            .map(String::as_str)
            .filter(|hash| !root.contains_key(hash))
            .flat_map(|hash| std::iter::once(hash).chain(attached.get(hash).into_iter().flatten().copied()))
            .collect();
        let mut fresh = sequence.into_iter().rev();
        let order = self
            .order
            .iter()
            .map(|hash| match self.actions.contains_key(hash) {
                true => fresh.next().map_or_else(|| hash.clone(), str::to_string),
                false => hash.clone(),
            })
            .collect();
        Self { order, actions, messages: self.messages.clone() }
    }
}

/// `fixup! text` or `squash! text`: whether it is a squash, and the text after it.
fn squash_marker(subject: &str) -> Option<(bool, &str)> {
    let (squash, text) = match subject.strip_prefix("fixup! ") {
        Some(text) => (false, text),
        None => (true, subject.strip_prefix("squash! ")?),
    };
    (!text.is_empty() && !text.contains('\n')).then_some((squash, text))
}

/// The commit a `fixup! text` belongs to: the latest earlier one whose subject starts with the text, or whose hash does.
fn target_of<'a>(text: &str, earlier: &'a [String], index: &CommitIndex) -> Option<&'a str> {
    earlier.iter().rev().map(String::as_str).find(|hash| {
        index.get(*hash).is_some_and(|commit| commit.subject.starts_with(text) || commit.hash.starts_with(text))
    })
}
