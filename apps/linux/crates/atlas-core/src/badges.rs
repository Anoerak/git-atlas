// Port of ref-badges.swift and RefBadge: the labels shown beside a commit.

use std::collections::{HashMap, HashSet};

use crate::read_refs::RefsData;
use crate::refs::{RefKind, RefRecord};
use crate::stash::StashRecord;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeKind {
    Head,
    Local,
    Remote,
    Tag,
    Stash,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefBadge {
    pub label: String,
    pub kind: BadgeKind,
    // A local branch and its upstream on the same commit, shown as one badge.
    pub both: bool,
    pub remote: Option<String>,
}

impl RefBadge {
    fn new(label: &str, kind: BadgeKind) -> Self {
        Self { label: label.to_string(), kind, both: false, remote: None }
    }
}

pub struct BadgeIndex<'a> {
    refs: HashMap<&'a str, Vec<&'a RefRecord>>,
    stashes: HashMap<&'a str, Vec<&'a StashRecord>>,
    detached_hash: Option<&'a str>,
}

pub fn index_badges(data: &RefsData, show_tags: bool, show_stashes: bool) -> BadgeIndex<'_> {
    let mut refs: HashMap<&str, Vec<&RefRecord>> = HashMap::new();
    let tags: &[RefRecord] = if show_tags { &data.tags } else { &[] };
    for record in data.branches.iter().chain(&data.remotes).chain(tags) {
        refs.entry(record.hash.as_str()).or_default().push(record);
    }
    let mut stashes: HashMap<&str, Vec<&StashRecord>> = HashMap::new();
    if show_stashes {
        for stash in &data.stashes {
            stashes.entry(stash.base.as_str()).or_default().push(stash);
        }
    }
    let detached_hash = if data.head.name.is_none() { data.head.hash.as_deref() } else { None };
    BadgeIndex { refs, stashes, detached_hash }
}

pub fn badges_for(hash: &str, index: &BadgeIndex) -> Vec<RefBadge> {
    let here: &[&RefRecord] = index.refs.get(hash).map_or(&[], Vec::as_slice);
    let remote_names: HashSet<&str> =
        here.iter().filter(|r| r.kind == RefKind::Remote).map(|r| r.name.as_str()).collect();
    let mut paired: HashSet<&str> = HashSet::new();
    let mut badges = Vec::new();

    if index.detached_hash == Some(hash) {
        badges.push(RefBadge::new("HEAD", BadgeKind::Head));
    }
    for record in here.iter().filter(|r| r.kind == RefKind::Branch) {
        let upstream = record.upstream.as_deref();
        let both = upstream.is_some_and(|name| remote_names.contains(name));
        if let (true, Some(name)) = (both, upstream) {
            paired.insert(name);
        }
        let kind = if record.current { BadgeKind::Head } else { BadgeKind::Local };
        badges.push(RefBadge { both, ..RefBadge::new(&record.name, kind) });
    }
    for record in here.iter().filter(|r| r.kind == RefKind::Remote && !paired.contains(r.name.as_str())) {
        badges.push(RefBadge { remote: record.remote.clone(), ..RefBadge::new(&record.name, BadgeKind::Remote) });
    }
    for record in here.iter().filter(|r| r.kind == RefKind::Tag) {
        badges.push(RefBadge::new(&record.name, BadgeKind::Tag));
    }
    for stash in index.stashes.get(hash).map_or(&[][..], Vec::as_slice) {
        badges.push(RefBadge::new(&stash.reference, BadgeKind::Stash));
    }
    // Heads first, the rest in the order they were added: a stable partition.
    let (heads, rest): (Vec<_>, Vec<_>) = badges.into_iter().partition(|badge| badge.kind == BadgeKind::Head);
    heads.into_iter().chain(rest).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_refs::HeadInfo;

    fn record(
        name: &str,
        kind: RefKind,
        hash: &str,
        current: bool,
        upstream: Option<&str>,
        remote: Option<&str>,
    ) -> RefRecord {
        RefRecord {
            full_name: String::new(),
            name: name.into(),
            kind,
            hash: hash.into(),
            current,
            upstream: upstream.map(String::from),
            ahead: 0,
            behind: 0,
            merged: false,
            remote: remote.map(String::from),
        }
    }

    fn refs() -> RefsData {
        RefsData {
            branches: vec![
                record("main", RefKind::Branch, "h1", true, Some("origin/main"), None),
                record("topic", RefKind::Branch, "h2", false, None, None),
            ],
            remotes: vec![
                record("origin/main", RefKind::Remote, "h1", false, None, Some("origin")),
                record("origin/only", RefKind::Remote, "h2", false, None, Some("origin")),
            ],
            remote_names: vec!["origin".into()],
            tags: vec![record("v1", RefKind::Tag, "h1", false, None, None)],
            stashes: vec![StashRecord {
                reference: "stash@{0}".into(),
                hash: "s".into(),
                base: "h2".into(),
                message: "WIP".into(),
                time: 1,
            }],
            head: HeadInfo { name: Some("main".into()), hash: Some("h1".into()) },
            merged_base: None,
        }
    }

    fn labels(badges: &[RefBadge]) -> Vec<&str> {
        badges.iter().map(|b| b.label.as_str()).collect()
    }

    #[test]
    fn a_local_branch_and_its_upstream_on_one_commit_become_a_single_badge() {
        let data = refs();
        let badges = badges_for("h1", &index_badges(&data, true, true));
        assert_eq!(labels(&badges), ["main", "v1"]);
        assert_eq!(badges.iter().map(|b| b.kind).collect::<Vec<_>>(), [BadgeKind::Head, BadgeKind::Tag]);
        assert!(badges[0].both);
    }

    #[test]
    fn remote_only_branches_and_stashes_keep_their_own_badges_and_tags_can_be_hidden() {
        let data = refs();
        let kinds: Vec<BadgeKind> =
            badges_for("h2", &index_badges(&data, false, true)).iter().map(|b| b.kind).collect();
        assert_eq!(kinds, [BadgeKind::Local, BadgeKind::Remote, BadgeKind::Stash]);
        assert!(badges_for("h1", &index_badges(&data, false, false)).iter().all(|b| b.kind != BadgeKind::Tag));
    }

    #[test]
    fn a_detached_head_gets_a_head_badge_on_its_commit() {
        let mut data = refs();
        data.branches.clear();
        data.head = HeadInfo { name: None, hash: Some("h2".into()) };
        assert_eq!(badges_for("h2", &index_badges(&data, true, true))[0].label, "HEAD");
    }
}
