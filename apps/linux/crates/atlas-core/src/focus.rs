// Port of branch-focus.swift (the extension's graph/focus.ts): keeping one branch in focus, so that its own commits stay at full
// strength and the rest of the graph fades.

use std::collections::{HashMap, HashSet};

use crate::badges::BadgeKind;
use crate::graph_model::{GraphRow, WIP_HASH};
use crate::lane_layout::lane_key;
use crate::read_refs::RefsData;
use crate::refs::{RefKind, RefRecord};
use crate::tlnf;

pub const BASE_NAMES: [&str; 4] = ["main", "master", "develop", "trunk"];

fn by_hash(rows: &[GraphRow]) -> HashMap<&str, &GraphRow> {
    rows.iter().map(|row| (row.hash.as_str(), row)).collect()
}

/// The commits reachable from `start` among the loaded rows, following every parent.
pub fn reachable(rows: &[GraphRow], start: &str) -> HashSet<String> {
    let rows = by_hash(rows);
    let mut seen = HashSet::new();
    let mut stack = vec![start];
    while let Some(hash) = stack.pop() {
        let Some(row) = rows.get(hash) else { continue };
        if seen.insert(hash.to_string()) {
            stack.extend(row.parents.iter().map(String::as_str));
        }
    }
    seen
}

/// The tip of the main branch: the local branch with a common name, which is what a branch is measured against.
pub fn base_tip(refs: &RefsData) -> Option<(&str, &str)> {
    BASE_NAMES.iter().find_map(|name| {
        refs.branches.iter().find(|branch| branch.name == *name).map(|branch| (*name, branch.hash.as_str()))
    })
}

/// The commits that belong to a branch alone: what it has and the main branch does not. The main branch itself, and a branch with
/// nothing of its own, light up along their first parents instead.
pub fn focus_set(rows: &[GraphRow], tip: &str, base: Option<&str>, is_current: bool) -> HashSet<String> {
    let mut set = HashSet::new();
    match base {
        Some(base) if base != tip => {
            let from_base = reachable(rows, base);
            set = reachable(rows, tip).into_iter().filter(|hash| !from_base.contains(hash)).collect();
            if set.is_empty() {
                set.insert(tip.to_string());
            }
        }
        _ => {
            let rows = by_hash(rows);
            let mut row = rows.get(tip);
            while let Some(current) = row {
                if !set.insert(current.hash.clone()) {
                    break;
                }
                row = current.parents.first().and_then(|parent| rows.get(parent.as_str()));
            }
        }
    }
    if is_current && rows.first().is_some_and(|row| row.wip.is_some()) {
        set.insert(WIP_HASH.to_string());
    }
    set
}

pub fn focus_keys(hashes: &HashSet<String>) -> HashSet<String> {
    hashes.iter().map(|hash| lane_key(hash)).collect()
}

/// The branch kept in focus, as the graph needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchFocus {
    pub label: String,
    pub hashes: HashSet<String>,
    pub lanes: HashSet<String>,
    // Commits lit, without the uncommitted row, and every commit loaded.
    pub lit: usize,
    pub total: usize,
}

impl BranchFocus {
    pub fn lights(&self, hash: &str) -> bool {
        self.hashes.contains(hash)
    }

    pub fn text(&self) -> String {
        focus_bar_text(&self.label, self.lit, self.total)
    }
}

pub fn focus_bar_text(label: &str, lit: usize, total: usize) -> String {
    tlnf!(
        "Focused on {label} \u{b7} {lit} of {count} commits at full strength",
        "Focused on {label} \u{b7} {lit} of {count} commits at full strength",
        total,
        label = label,
        lit = lit
    )
}

/// The commits of the branch a badge names, found from the tip the badge sits on; None for a tag or a stash, or when nothing is loaded.
pub fn plan_focus(
    rows: &[GraphRow],
    refs: Option<&RefsData>,
    label: &str,
    kind: BadgeKind,
    tip: &str,
) -> Option<BranchFocus> {
    let refs = refs?;
    if matches!(kind, BadgeKind::Tag | BadgeKind::Stash) || rows.is_empty() {
        return None;
    }
    let hashes = focus_set(rows, tip, base_tip(refs).map(|(_, hash)| hash), kind == BadgeKind::Head);
    let lit = hashes.len() - usize::from(hashes.contains(WIP_HASH));
    let total = rows.iter().filter(|row| row.wip.is_none()).count();
    let lanes = focus_keys(&hashes);
    Some(BranchFocus { label: label.to_string(), hashes, lanes, lit, total })
}

/// What a branch or remote branch of the refs list is, as a badge: the current branch is the head.
pub fn badge_kind(record: &RefRecord) -> BadgeKind {
    match record.kind {
        RefKind::Tag => BadgeKind::Tag,
        RefKind::Remote => BadgeKind::Remote,
        RefKind::Branch if record.current => BadgeKind::Head,
        RefKind::Branch => BadgeKind::Local,
    }
}

/// The focus a record of the refs list stands for, if it can be one.
pub fn plan_focus_for(rows: &[GraphRow], refs: &RefsData, record: &RefRecord) -> Option<BranchFocus> {
    plan_focus(rows, Some(refs), &record.name, badge_kind(record), &record.hash)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph_model::{RowLane, WipSummary};
    use crate::read_refs::HeadInfo;

    fn row(hash: &str, parents: &[&str]) -> GraphRow {
        GraphRow {
            hash: hash.into(),
            parents: parents.iter().map(|p| p.to_string()).collect(),
            subject: String::new(),
            author_name: String::new(),
            avatar: String::new(),
            author_time: 0,
            badges: Vec::new(),
            lane: RowLane { column: 0, color: 0, merge: false, segments: Vec::new() },
            wip: None,
        }
    }

    fn branch(name: &str, hash: &str) -> RefRecord {
        RefRecord {
            full_name: format!("refs/heads/{name}"),
            name: name.into(),
            kind: RefKind::Branch,
            hash: hash.into(),
            current: false,
            upstream: None,
            ahead: 0,
            behind: 0,
            merged: false,
            remote: None,
        }
    }

    fn refs(branches: Vec<RefRecord>) -> RefsData {
        RefsData {
            branches,
            remotes: Vec::new(),
            remote_names: Vec::new(),
            tags: Vec::new(),
            stashes: Vec::new(),
            head: HeadInfo::default(),
            merged_base: None,
        }
    }

    // m3 <- m2 <- m1, with f2 <- f1 forking from m1, and a merge x joining f2 into m3's line.
    fn rows() -> Vec<GraphRow> {
        vec![
            row("x", &["m3", "f2"]),
            row("m3", &["m2"]),
            row("f2", &["f1"]),
            row("m2", &["m1"]),
            row("f1", &["m1"]),
            row("m1", &[]),
        ]
    }

    #[test]
    fn reachable_follows_every_parent_among_the_loaded_rows() {
        let set = reachable(&rows(), "f2");
        assert_eq!(set, ["f2", "f1", "m1"].iter().map(|s| s.to_string()).collect());
        // A parent that is not loaded is simply the end.
        assert_eq!(reachable(&[row("a", &["gone"])], "a").len(), 1);
        assert!(reachable(&rows(), "unknown").is_empty());
    }

    #[test]
    fn the_base_is_the_first_common_name_that_exists() {
        let data = refs(vec![branch("develop", "d"), branch("master", "m"), branch("topic", "t")]);
        assert_eq!(base_tip(&data), Some(("master", "m")));
        assert_eq!(base_tip(&refs(vec![branch("topic", "t")])), None);
    }

    #[test]
    fn a_branch_lights_what_the_base_does_not_have() {
        let set = focus_set(&rows(), "f2", Some("m3"), false);
        assert_eq!(set, ["f2", "f1"].iter().map(|s| s.to_string()).collect());
    }

    #[test]
    fn the_base_itself_and_a_branch_with_nothing_of_its_own_follow_first_parents() {
        let main = focus_set(&rows(), "x", Some("x"), false);
        assert_eq!(main, ["x", "m3", "m2", "m1"].iter().map(|s| s.to_string()).collect());
        let none = focus_set(&rows(), "m2", Some("x"), false);
        assert_eq!(none, ["m2"].iter().map(|s| s.to_string()).collect());
        // No base at all: first parents too.
        assert_eq!(focus_set(&rows(), "f2", None, false).len(), 3);
    }

    #[test]
    fn the_current_branch_also_lights_the_uncommitted_row() {
        let mut rows = rows();
        rows[0].wip = Some(WipSummary { staged: 0, changed: 1, untracked: 0 });
        assert!(focus_set(&rows, "f2", Some("m3"), true).contains(WIP_HASH));
        assert!(!focus_set(&rows, "f2", Some("m3"), false).contains(WIP_HASH));
    }

    #[test]
    fn a_plan_counts_commits_without_the_uncommitted_row_and_skips_tags_and_stashes() {
        let mut rows = rows();
        rows.insert(
            0,
            GraphRow { wip: Some(WipSummary { staged: 0, changed: 1, untracked: 0 }), ..row(WIP_HASH, &["x"]) },
        );
        let data = refs(vec![branch("main", "m3"), branch("topic", "f2")]);
        let plan = plan_focus(&rows, Some(&data), "topic", BadgeKind::Head, "f2").unwrap();
        assert_eq!((plan.lit, plan.total), (2, 6));
        assert!(plan.lights(WIP_HASH) && plan.lights("f1") && !plan.lights("m3"));
        assert_eq!(plan.text(), "Focused on topic \u{b7} 2 of 6 commits at full strength");
        assert!(plan.lanes.contains(&lane_key("f1")));
        assert!(plan_focus(&rows, Some(&data), "v1", BadgeKind::Tag, "f2").is_none());
        assert!(plan_focus(&rows, Some(&data), "stash@{0}", BadgeKind::Stash, "f2").is_none());
        assert!(plan_focus(&rows, None, "topic", BadgeKind::Local, "f2").is_none());
        assert!(plan_focus(&[], Some(&data), "topic", BadgeKind::Local, "f2").is_none());
    }
}
