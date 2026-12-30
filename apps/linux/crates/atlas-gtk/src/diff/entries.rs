//! What the diff list holds: for each hunk a header line and its lines, one by one or in pairs for the side by side layout.

use crate::i18n::tr;
use atlas_core::diff_model::{DiffLine, FileDiff};
use atlas_core::split_diff::{SplitRow, split_rows};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Inline,
    Split,
}

#[derive(Clone, PartialEq, Eq)]
pub enum Entry {
    Hunk(String),
    Line(DiffLine),
    Pair(SplitRow),
    Truncated,
}

pub fn entries(diff: &FileDiff, layout: Layout) -> Vec<Entry> {
    let mut out = Vec::new();
    for hunk in &diff.hunks {
        out.push(Entry::Hunk(if hunk.section.is_empty() {
            hunk.header.clone()
        } else {
            format!("{} {}", hunk.header, hunk.section)
        }));
        match layout {
            Layout::Inline => out.extend(hunk.lines.iter().cloned().map(Entry::Line)),
            Layout::Split => out.extend(split_rows(hunk).into_iter().map(Entry::Pair)),
        }
    }
    if diff.truncated {
        out.push(Entry::Truncated);
    }
    out
}

/// What the panel says in place of the lines: a file git has no lines to show for, or one that could not be read.
pub fn message(diff: &FileDiff) -> Option<String> {
    if !diff.hunks.is_empty() {
        return None;
    }
    Some(diff.note.clone().unwrap_or_else(|| tr("No differences").to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::diff_model::{DiffHunk, DiffLineKind};

    fn line(kind: DiffLineKind, text: &str) -> DiffLine {
        DiffLine { kind, old_number: None, new_number: None, text: text.into() }
    }

    fn diff() -> FileDiff {
        let mut diff = FileDiff::new("a.txt", None);
        diff.hunks.push(DiffHunk {
            header: "@@ -1,2 +1,2 @@".into(),
            section: "fn main".into(),
            lines: vec![
                line(DiffLineKind::Context, "keep"),
                line(DiffLineKind::Removed, "old"),
                line(DiffLineKind::Added, "new"),
            ],
        });
        diff
    }

    #[test]
    fn a_hunk_header_carries_its_section_and_inline_lists_every_line() {
        let list = entries(&diff(), Layout::Inline);
        assert_eq!(list.len(), 4);
        assert!(matches!(&list[0], Entry::Hunk(text) if text == "@@ -1,2 +1,2 @@ fn main"));
    }

    #[test]
    fn side_by_side_pairs_a_removed_line_with_the_added_one_after_it() {
        let list = entries(&diff(), Layout::Split);
        assert_eq!(list.len(), 3);
        let Entry::Pair(pair) = &list[2] else { panic!("a pair") };
        assert_eq!(
            (pair.left.as_ref().map(|l| l.text.as_str()), pair.right.as_ref().map(|l| l.text.as_str())),
            (Some("old"), Some("new"))
        );
    }

    #[test]
    fn a_cut_diff_ends_with_the_notice_and_a_diff_without_hunks_has_a_message() {
        let mut cut = diff();
        cut.truncated = true;
        assert!(matches!(entries(&cut, Layout::Inline).last(), Some(Entry::Truncated)));
        assert_eq!(message(&diff()), None);
        let mut empty = FileDiff::new("b", None);
        assert_eq!(message(&empty).as_deref(), Some("No differences"));
        empty.note = Some("Binary file, not shown".into());
        assert_eq!(message(&empty).as_deref(), Some("Binary file, not shown"));
    }
}
