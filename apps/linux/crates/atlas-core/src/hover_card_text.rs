//! The words of the hover cards, apart from the widgets that show them.

use crate::hover_cards::{BranchCard, BranchTrack, ContainingRefs, LocalState, MergeCheck};
use crate::status::FileChange;
use crate::text::{n_, tl};
use crate::{tlf, tlnf};

/// The files a commit card lists, the biggest changes first.
pub const CARD_FILES: usize = 4;
/// The branch names a commit card lists before it counts the rest.
pub const CARD_BRANCHES: usize = 8;

pub fn branch_kind_text(card: &BranchCard) -> String {
    if card.is_remote {
        tl("Remote branch, as last fetched")
    } else if let Some(upstream) = &card.upstream {
        tlf!("Local branch \u{b7} tracks {name}", name = upstream.name)
    } else {
        tl("Local branch \u{b7} not pushed")
    }
}

/// "\u{2191}2 ahead \u{2193}1 behind main".
pub fn counts_text(ahead: usize, behind: usize, tail: &str) -> String {
    tlf!("\u{2191}{ahead} ahead \u{2193}{behind} behind {tail}", ahead = ahead, behind = behind, tail = tail)
}

pub fn upstream_text(upstream: &BranchTrack) -> String {
    if upstream.gone {
        tlf!("{name} no longer exists on the remote", name = upstream.name)
    } else if upstream.ahead == 0 && upstream.behind == 0 {
        tlf!("In step with {name}", name = upstream.name)
    } else {
        counts_text(upstream.ahead as usize, upstream.behind as usize, &upstream.name)
    }
}

pub fn local_text(local: &LocalState) -> String {
    let stashes = tlnf!("{count} stash", "{count} stashes", local.stashes);
    let parts = [
        (local.staged > 0).then(|| tlnf!("{count} staged", "{count} staged", local.staged)),
        (local.changed > 0).then(|| tlnf!("{count} changed", "{count} changed", local.changed)),
        (local.untracked > 0).then(|| tlnf!("{count} untracked", "{count} untracked", local.untracked)),
        (local.stashes > 0).then_some(stashes),
    ];
    let text = parts.into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ");
    if text.is_empty() { tl("Clean") } else { text }
}

pub fn activity_text(total: usize) -> String {
    if total == 0 { tl("No commits") } else { tlnf!("{count} commit", "{count} commits", total) }
}

/// "3 commits after it left main", once the start is known; the caller puts the age in front.
pub fn started_tail(base: &str, ahead: usize) -> String {
    tlnf!("{count} commit after it left {base}", "{count} commits after it left {base}", ahead, base = base)
}

pub struct MergeRow {
    /// Conflicts are a warning.
    pub warn: bool,
    pub text: String,
    pub note: Option<&'static str>,
}

const MERGE_NOTE: &str = n_("git merge-tree, nothing is changed");

pub fn merge_row(card: &BranchCard) -> Option<MergeRow> {
    let base = card.base.as_deref()?;
    match card.merge {
        MergeCheck::Itself | MergeCheck::Unknown => None,
        MergeCheck::Merged => {
            Some(MergeRow { warn: false, text: tlf!("Already merged into {base}", base = base), note: None })
        }
        MergeCheck::Clean => Some(MergeRow {
            warn: false,
            text: tlf!("Merges cleanly into {base}", base = base),
            note: Some(MERGE_NOTE),
        }),
        MergeCheck::Conflict => {
            let first = card.conflicts.first().map_or("", String::as_str);
            let count = card.conflicts.len();
            let text = if count > 1 {
                tlnf!(
                    "{count} conflict in {first} and {more} more",
                    "{count} conflicts in {first} and {more} more",
                    count,
                    first = first,
                    more = count - 1
                )
            } else {
                tlnf!("{count} conflict in {first}", "{count} conflicts in {first}", count, first = first)
            };
            Some(MergeRow { warn: true, text, note: Some(MERGE_NOTE) })
        }
    }
}

pub struct FileSummary<'a> {
    pub shown: Vec<&'a FileChange>,
    pub total: usize,
    pub added: u32,
    pub removed: u32,
    pub more: usize,
}

fn size(file: &FileChange) -> u32 {
    file.additions.unwrap_or(0) + file.deletions.unwrap_or(0)
}

/// The biggest changes first; files of the same size stay in the order git listed them.
pub fn file_summary(files: &[FileChange]) -> FileSummary<'_> {
    let mut sorted: Vec<&FileChange> = files.iter().collect();
    sorted.sort_by_key(|file| std::cmp::Reverse(size(file)));
    FileSummary {
        total: files.len(),
        added: files.iter().map(|file| file.additions.unwrap_or(0)).sum(),
        removed: files.iter().map(|file| file.deletions.unwrap_or(0)).sum(),
        more: files.len().saturating_sub(CARD_FILES),
        shown: sorted.into_iter().take(CARD_FILES).collect(),
    }
}

/// (heading, names with whether each is a remote branch, how many more there are).
pub fn branch_names(refs: &ContainingRefs) -> (String, Vec<(String, bool)>, usize) {
    let all: Vec<(String, bool)> = refs
        .branches
        .iter()
        .map(|name| (name.clone(), false))
        .chain(refs.remotes.iter().map(|name| (name.clone(), true)))
        .collect();
    let heading = tlnf!("{count} branch", "{count} branches", all.len());
    let more = all.len().saturating_sub(CARD_BRANCHES);
    (heading, all.into_iter().take(CARD_BRANCHES).collect(), more)
}

pub fn first_tag_text(refs: &ContainingRefs) -> String {
    refs.tags.first().map_or_else(|| tl("Not in any tag yet"), |tag| tlf!("First in {tag}", tag = tag))
}

/// The last folder of a path before the file, for the grey text after the name.
pub fn directory_of(path: &str) -> &str {
    path.rfind('/').map_or("", |at| &path[..at])
}

pub fn file_name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::ChangeStatus;

    fn file(path: &str, added: u32, removed: u32) -> FileChange {
        FileChange {
            path: path.into(),
            old_path: None,
            status: ChangeStatus::M,
            additions: Some(added),
            deletions: Some(removed),
        }
    }

    fn card() -> BranchCard {
        BranchCard {
            name: "topic".into(),
            is_remote: false,
            current: false,
            hash: "a".repeat(40),
            subject: "Add it".into(),
            author: "Ada".into(),
            time: 0,
            upstream: None,
            local: None,
            activity: vec![0; 7],
            activity_total: 0,
            base: Some("main".into()),
            base_ahead: Some(2),
            base_behind: Some(1),
            started_time: None,
            merge: MergeCheck::Clean,
            conflicts: vec![],
        }
    }

    #[test]
    fn a_branch_says_what_kind_it_is_and_how_it_stands_against_its_upstream() {
        let mut card = card();
        assert_eq!(branch_kind_text(&card), "Local branch \u{b7} not pushed");
        card.upstream = Some(BranchTrack { name: "origin/topic".into(), ahead: 2, behind: 0, gone: false });
        assert_eq!(branch_kind_text(&card), "Local branch \u{b7} tracks origin/topic");
        assert_eq!(upstream_text(card.upstream.as_ref().unwrap()), "\u{2191}2 ahead \u{2193}0 behind origin/topic");
        assert_eq!(
            upstream_text(&BranchTrack { ahead: 0, ..card.upstream.clone().unwrap() }),
            "In step with origin/topic"
        );
        assert_eq!(
            upstream_text(&BranchTrack { gone: true, ..card.upstream.clone().unwrap() }),
            "origin/topic no longer exists on the remote"
        );
        card.is_remote = true;
        assert_eq!(branch_kind_text(&card), "Remote branch, as last fetched");
    }

    #[test]
    fn the_working_tree_and_the_fortnight_are_told_in_few_words() {
        assert_eq!(local_text(&LocalState { staged: 0, changed: 0, untracked: 0, stashes: 0 }), "Clean");
        assert_eq!(
            local_text(&LocalState { staged: 2, changed: 1, untracked: 0, stashes: 1 }),
            "2 staged \u{b7} 1 changed \u{b7} 1 stash"
        );
        assert_eq!(
            local_text(&LocalState { staged: 0, changed: 0, untracked: 3, stashes: 2 }),
            "3 untracked \u{b7} 2 stashes"
        );
        assert_eq!(
            (activity_text(0).as_str(), activity_text(1).as_str(), activity_text(5).as_str()),
            ("No commits", "1 commit", "5 commits")
        );
        assert_eq!(started_tail("main", 1), "1 commit after it left main");
        assert_eq!(counts_text(2, 1, "main"), "\u{2191}2 ahead \u{2193}1 behind main");
    }

    #[test]
    fn the_merge_check_row_is_there_only_when_it_says_something() {
        let mut card = card();
        let clean = merge_row(&card).unwrap();
        assert_eq!(
            (clean.warn, clean.text.as_str(), clean.note),
            (false, "Merges cleanly into main", Some("git merge-tree, nothing is changed"))
        );
        card.merge = MergeCheck::Merged;
        assert_eq!(merge_row(&card).map(|row| (row.text, row.note)), Some(("Already merged into main".into(), None)));
        card.merge = MergeCheck::Conflict;
        card.conflicts = vec!["a.txt".into(), "b.txt".into(), "c.txt".into()];
        let conflict = merge_row(&card).unwrap();
        assert_eq!((conflict.warn, conflict.text.as_str()), (true, "3 conflicts in a.txt and 2 more"));
        card.conflicts.truncate(1);
        assert_eq!(merge_row(&card).unwrap().text, "1 conflict in a.txt");
        for check in [MergeCheck::Itself, MergeCheck::Unknown] {
            card.merge = check;
            assert!(merge_row(&card).is_none());
        }
        card.merge = MergeCheck::Clean;
        card.base = None;
        assert!(merge_row(&card).is_none());
    }

    #[test]
    fn a_commit_card_lists_the_biggest_files_and_counts_the_rest() {
        let files: Vec<FileChange> = (0..6).map(|index| file(&format!("dir/f{index}.rs"), index, 1)).collect();
        let summary = file_summary(&files);
        assert_eq!((summary.total, summary.added, summary.removed, summary.more), (6, 15, 6, 2));
        assert_eq!(
            summary.shown.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(),
            ["dir/f5.rs", "dir/f4.rs", "dir/f3.rs", "dir/f2.rs"]
        );
        assert_eq!(
            (file_name_of("dir/sub/f.rs"), directory_of("dir/sub/f.rs"), file_name_of("f.rs"), directory_of("f.rs")),
            ("f.rs", "dir/sub", "f.rs", "")
        );
    }

    #[test]
    fn the_branches_that_reach_a_commit_are_listed_eight_at_most() {
        let refs = ContainingRefs {
            branches: (0..7).map(|index| format!("b{index}")).collect(),
            remotes: vec!["origin/a".into(), "origin/b".into(), "origin/c".into()],
            tags: vec![],
        };
        let (heading, names, more) = branch_names(&refs);
        assert_eq!(
            (heading.as_str(), names.len(), more, names[7].clone()),
            ("10 branches", 8, 2, ("origin/a".to_string(), true))
        );
        assert_eq!(
            branch_names(&ContainingRefs { branches: vec!["main".into()], ..ContainingRefs::default() }).0,
            "1 branch"
        );
        assert_eq!(first_tag_text(&refs), "Not in any tag yet");
        assert_eq!(
            first_tag_text(&ContainingRefs { tags: vec!["v1".into(), "v2".into()], ..ContainingRefs::default() }),
            "First in v1"
        );
    }
}
