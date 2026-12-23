// Port of split-diff.swift: a hunk as two columns.

use crate::diff_model::{DiffHunk, DiffLine, DiffLineKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitRow {
    pub left: Option<DiffLine>,
    pub right: Option<DiffLine>,
}

/// A context line on both sides, and a run of removed lines beside the run of added lines that follows it, line for line, with the
/// shorter side left empty. A "no newline" note stays on the side of the line it follows.
pub fn split_rows(hunk: &DiffHunk) -> Vec<SplitRow> {
    let mut rows = Vec::new();
    let (mut removed, mut added): (Vec<DiffLine>, Vec<DiffLine>) = (Vec::new(), Vec::new());

    fn flush(rows: &mut Vec<SplitRow>, removed: &mut Vec<DiffLine>, added: &mut Vec<DiffLine>) {
        for index in 0..removed.len().max(added.len()) {
            rows.push(SplitRow { left: removed.get(index).cloned(), right: added.get(index).cloned() });
        }
        removed.clear();
        added.clear();
    }

    for line in &hunk.lines {
        match line.kind {
            DiffLineKind::Removed => {
                if !added.is_empty() {
                    flush(&mut rows, &mut removed, &mut added);
                }
                removed.push(line.clone());
            }
            DiffLineKind::Added => added.push(line.clone()),
            DiffLineKind::Note => {
                if !added.is_empty() {
                    added.push(line.clone());
                } else if !removed.is_empty() {
                    removed.push(line.clone());
                } else {
                    rows.push(SplitRow { left: Some(line.clone()), right: Some(line.clone()) });
                }
            }
            DiffLineKind::Context | DiffLineKind::Conflict => {
                flush(&mut rows, &mut removed, &mut added);
                rows.push(SplitRow { left: Some(line.clone()), right: Some(line.clone()) });
            }
        }
    }
    flush(&mut rows, &mut removed, &mut added);
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_diff::{MAX_DIFF_LINES, parse_diff};

    fn hunk(text: &str) -> DiffHunk {
        parse_diff(text, "x", None, MAX_DIFF_LINES).hunks.remove(0)
    }

    #[test]
    fn removed_and_added_lines_pair_up_and_the_shorter_side_is_empty() {
        let rows = split_rows(&hunk("@@ -1,4 +1,5 @@\n a\n-b\n-c\n+B\n+C\n+D\n e\n"));
        let left: Vec<_> = rows.iter().map(|r| r.left.as_ref().map(|l| l.text.as_str())).collect();
        let right: Vec<_> = rows.iter().map(|r| r.right.as_ref().map(|l| l.text.as_str())).collect();
        assert_eq!(left, [Some("a"), Some("b"), Some("c"), None, Some("e")]);
        assert_eq!(right, [Some("a"), Some("B"), Some("C"), Some("D"), Some("e")]);
        assert_eq!(rows[1].left.as_ref().unwrap().old_number, Some(2));
        assert_eq!(rows[3].right.as_ref().unwrap().new_number, Some(4));
    }

    #[test]
    fn an_added_file_has_only_a_right_column() {
        let rows = split_rows(&hunk("@@ -0,0 +1,2 @@\n+one\n+two\n"));
        assert!(rows.len() == 2 && rows.iter().all(|r| r.left.is_none()));
    }

    #[test]
    fn the_no_newline_note_stays_on_the_side_of_its_line() {
        let old_side = split_rows(&hunk("@@ -1 +1 @@\n-old\n\\ No newline at end of file\n+new\n"));
        assert_eq!(old_side.len(), 2);
        assert_eq!(old_side[1].left.as_ref().map(|l| l.kind), Some(DiffLineKind::Note));
        assert!(old_side[1].right.is_none());
        let new_side = split_rows(&hunk("@@ -1 +1 @@\n-old\n+new\n\\ No newline at end of file\n"));
        assert_eq!(new_side.len(), 2);
        assert_eq!(new_side[1].right.as_ref().map(|l| l.kind), Some(DiffLineKind::Note));
        assert!(new_side[1].left.is_none());
    }
}
