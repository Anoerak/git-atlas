// Port of graph-rows.swift: commits, refs and the uncommitted summary into the rows a graph shows.

use crate::badges::{badges_for, index_badges};
use crate::commit::CommitRecord;
use crate::graph_model::{GraphData, GraphRow, RowLane, WIP_HASH, WipSummary};
use crate::lane_layout::{LayoutEntry, PALETTE_SIZE, layout_graph};
use crate::read_refs::RefsData;

pub struct RowsInput<'a> {
    pub commits: &'a [CommitRecord],
    pub refs: &'a RefsData,
    pub wip: Option<WipSummary>,
    pub has_more: bool,
    pub show_tags: bool,
    pub show_stashes: bool,
    // Lays the graph out with the first parent of each commit only, to match a log that was asked for first parents.
    pub first_parent: bool,
    pub avatar_key: &'a dyn Fn(&str) -> String,
}

pub fn build_graph_rows(input: &RowsInput) -> GraphData {
    let head_hash = input.refs.head.hash.clone();
    let mut entries: Vec<LayoutEntry> = input
        .commits
        .iter()
        .map(|commit| LayoutEntry {
            hash: commit.hash.clone(),
            parents: if input.first_parent {
                commit.parents.iter().take(1).cloned().collect()
            } else {
                commit.parents.clone()
            },
            wip: false,
        })
        .collect();
    let wip_parents: Vec<String> = head_hash.iter().cloned().collect();
    if input.wip.is_some() {
        entries.insert(0, LayoutEntry { hash: WIP_HASH.into(), parents: wip_parents.clone(), wip: true });
    }

    let layout = layout_graph(&entries, PALETTE_SIZE);
    let index = index_badges(input.refs, input.show_tags, input.show_stashes);
    let mut lanes = layout.rows.into_iter();
    let mut rows: Vec<GraphRow> = Vec::with_capacity(entries.len());

    if let Some(wip) = input.wip {
        let lane: RowLane = lanes.next().expect("the layout has the uncommitted row");
        rows.push(GraphRow {
            hash: WIP_HASH.into(),
            parents: wip_parents,
            subject: String::new(),
            author_name: String::new(),
            avatar: String::new(),
            author_time: 0,
            badges: Vec::new(),
            lane,
            wip: Some(wip),
        });
    }
    for (commit, lane) in input.commits.iter().zip(lanes) {
        rows.push(GraphRow {
            hash: commit.hash.clone(),
            parents: commit.parents.clone(),
            subject: commit.subject.clone(),
            author_name: commit.author_name.clone(),
            avatar: (input.avatar_key)(&commit.author_email),
            author_time: commit.author_time,
            badges: badges_for(&commit.hash, &index),
            lane,
            wip: None,
        });
    }
    GraphData {
        rows,
        lane_count: layout.lane_count,
        has_more: input.has_more,
        head_hash,
        head_name: input.refs.head.name.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_refs::HeadInfo;
    use crate::refs::{RefKind, RefRecord};

    fn branch(name: &str, hash: &str, current: bool) -> RefRecord {
        RefRecord {
            full_name: String::new(),
            name: name.into(),
            kind: RefKind::Branch,
            hash: hash.into(),
            current,
            upstream: None,
            ahead: 0,
            behind: 0,
            merged: false,
            remote: None,
        }
    }

    fn refs() -> RefsData {
        RefsData {
            branches: vec![branch("main", "h1", true)],
            head: HeadInfo { name: Some("main".into()), hash: Some("h1".into()) },
            ..RefsData::default()
        }
    }

    fn commit(hash: &str, parents: &[&str], subject: &str, email: &str) -> CommitRecord {
        CommitRecord {
            hash: hash.into(),
            parents: parents.iter().map(|p| p.to_string()).collect(),
            author_name: "Ada".into(),
            author_email: email.into(),
            author_time: 100,
            subject: subject.into(),
        }
    }

    fn input<'a>(
        commits: &'a [CommitRecord],
        refs: &'a RefsData,
        wip: Option<WipSummary>,
        key: &'a dyn Fn(&str) -> String,
    ) -> RowsInput<'a> {
        RowsInput {
            commits,
            refs,
            wip,
            has_more: false,
            show_tags: true,
            show_stashes: true,
            first_parent: false,
            avatar_key: key,
        }
    }

    #[test]
    fn the_uncommitted_row_comes_first_and_the_rows_carry_badges() {
        let data = refs();
        let commits = [commit("h1", &["h2"], "Top", ""), commit("h2", &[], "Root", "")];
        let wip = WipSummary { staged: 1, changed: 0, untracked: 2 };
        let built = build_graph_rows(&input(&commits, &data, Some(wip), &|_| String::new()));
        assert_eq!(built.rows.len(), 3);
        assert_eq!(built.rows[0].wip.map(|w| w.untracked), Some(2));
        assert_eq!(built.rows[1].badges[0].label, "main");
        assert_eq!(built.head_hash.as_deref(), Some("h1"));
    }

    #[test]
    fn a_repository_without_commits_still_gets_its_uncommitted_row() {
        let unborn = RefsData { head: HeadInfo { name: Some("main".into()), hash: None }, ..RefsData::default() };
        let key = |_: &str| String::new();
        let built =
            build_graph_rows(&input(&[], &unborn, Some(WipSummary { staged: 0, changed: 0, untracked: 1 }), &key));
        assert_eq!(built.rows.len(), 1);
        assert!(built.rows[0].parents.is_empty());
        assert_eq!(built.rows[0].lane.column, 0);
        assert!(build_graph_rows(&input(&[], &unborn, None, &key)).rows.is_empty());
    }

    #[test]
    fn rows_carry_the_avatar_key_of_the_author_and_none_for_the_uncommitted_row() {
        let data = refs();
        let commits = [commit("h1", &[], "Only", "Ada@Example.com")];
        let key = |email: &str| format!("key:{email}");
        let built =
            build_graph_rows(&input(&commits, &data, Some(WipSummary { staged: 1, changed: 0, untracked: 0 }), &key));
        assert_eq!(built.rows[0].avatar, "");
        assert_eq!(built.rows[1].avatar, "key:Ada@Example.com");
    }

    #[test]
    fn a_first_parent_layout_drops_the_merged_in_parents() {
        let data = refs();
        let commits = [commit("m", &["a", "b"], "Merge", ""), commit("a", &[], "A", "")];
        let key = |_: &str| String::new();
        let mut asked = input(&commits, &data, None, &key);
        assert!(build_graph_rows(&asked).rows[0].lane.merge);
        asked.first_parent = true;
        let built = build_graph_rows(&asked);
        assert!(!built.rows[0].lane.merge);
        assert_eq!(built.lane_count, 1);
        // The row itself still lists both parents, as the log gave them.
        assert_eq!(built.rows[0].parents, ["a", "b"]);
    }
}
