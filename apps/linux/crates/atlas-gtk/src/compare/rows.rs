//! The rows of the Compare list: the commits only one side has, then the files that differ.

use std::collections::HashSet;

use atlas_core::commit::CommitRecord;
use atlas_core::compare_model::CompareData;

use crate::details::files::{Line, lines};
use crate::i18n::{tr, tr_f, tr_nf};
use crate::settings::FileView;

#[derive(Clone, PartialEq, Eq)]
pub enum Row {
    Section {
        title: String,
        detail: String,
    },
    Note(String),
    Commit(CommitRecord),
    /// A file or a folder of the files that differ; `conflict` marks a file that a merge would stop on.
    Line {
        line: Line,
        conflict: bool,
    },
}

fn commits(rows: &mut Vec<Row>, side: &str, list: &[CommitRecord], total: usize) {
    rows.push(Row::Section {
        title: tr_f!("Only on {side}", side = side),
        detail: tr_nf!("{count} commit", "{count} commits", total),
    });
    if list.is_empty() {
        rows.push(Row::Note(tr("Nothing")));
    }
    rows.extend(list.iter().cloned().map(Row::Commit));
    if total > list.len() {
        rows.push(Row::Note(tr_f!("{count} more not listed", count = total - list.len())));
    }
}

pub fn rows(data: &CompareData, view: FileView, folded: &HashSet<String>, conflicts: &[String]) -> Vec<Row> {
    let mut rows = Vec::new();
    commits(&mut rows, &data.target, &data.only_in_target, data.target_count);
    commits(&mut rows, &data.base, &data.only_in_base, data.base_count);
    rows.push(Row::Section {
        title: tr("Files changed"),
        detail: format!(
            "{} · +{} -{}",
            tr_nf!("{count} file", "{count} files", data.files.len()),
            data.additions,
            data.deletions
        ),
    });
    if data.files.is_empty() {
        rows.push(Row::Note(tr("No files differ.")));
    }
    for line in lines(&data.files, view, folded) {
        let conflict = matches!(&line, Line::File { file, .. } if conflicts.contains(&file.path));
        rows.push(Row::Line { line, conflict });
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::compare_model::CompareMode;
    use atlas_core::status::{ChangeStatus, FileChange};

    fn commit(subject: &str) -> CommitRecord {
        CommitRecord {
            hash: "a".repeat(40),
            parents: vec![],
            author_name: "Ada".into(),
            author_email: "a@x".into(),
            author_time: 1,
            subject: subject.into(),
        }
    }

    fn data(files: Vec<FileChange>) -> CompareData {
        CompareData {
            base: "main".into(),
            target: "topic".into(),
            base_hash: "b".repeat(40),
            target_hash: "c".repeat(40),
            mode: CompareMode::Tips,
            merge_base: None,
            only_in_target: vec![commit("one"), commit("two")],
            only_in_base: vec![],
            target_count: 5,
            base_count: 0,
            additions: files.iter().map(|file| file.additions.unwrap_or(0)).sum(),
            deletions: 0,
            files,
        }
    }

    fn file(path: &str) -> FileChange {
        FileChange {
            path: path.into(),
            old_path: None,
            status: ChangeStatus::M,
            additions: Some(2),
            deletions: Some(0),
        }
    }

    #[test]
    fn each_side_is_a_section_with_its_commits_a_note_for_none_and_one_for_those_not_listed() {
        let rows = rows(&data(vec![]), FileView::List, &HashSet::new(), &[]);
        let text: Vec<String> = rows
            .iter()
            .map(|row| match row {
                Row::Section { title, detail } => format!("# {title} ({detail})"),
                Row::Note(text) => format!("- {text}"),
                Row::Commit(commit) => format!("* {}", commit.subject),
                Row::Line { .. } => "file".into(),
            })
            .collect();
        assert_eq!(
            text,
            [
                "# Only on topic (5 commits)",
                "* one",
                "* two",
                "- 3 more not listed",
                "# Only on main (0 commits)",
                "- Nothing",
                "# Files changed (0 files · +0 -0)",
                "- No files differ."
            ]
        );
    }

    #[test]
    fn the_files_follow_with_their_totals_and_a_file_a_merge_would_stop_on_is_marked() {
        let rows =
            rows(&data(vec![file("a.txt"), file("src/b.txt")]), FileView::Tree, &HashSet::new(), &["src/b.txt".into()]);
        assert!(rows.iter().any(|row| matches!(row, Row::Section { detail, .. } if detail == "2 files · +4 -0")));
        let marks: Vec<(String, bool)> = rows
            .iter()
            .filter_map(|row| match row {
                Row::Line { line: Line::File { file, .. }, conflict } => Some((file.path.clone(), *conflict)),
                _ => None,
            })
            .collect();
        assert_eq!(marks, [("src/b.txt".to_string(), true), ("a.txt".to_string(), false)]);
    }
}
