//! The files of a commit as the rows the details column lists: a folder tree or a flat list, as in the Changes page.

use std::collections::HashSet;

use atlas_core::file_tree::{DirNode, TreeNode, build_file_tree, dir_key, natural_cmp, visible_rows};
use atlas_core::status::FileChange;

use crate::settings::FileView;

const SCOPE: &str = "commit";

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Line {
    Dir { path: String, name: String, depth: usize, folded: bool, additions: Option<u32>, deletions: Option<u32> },
    File { file: FileChange, depth: usize, tree: bool },
}

/// A folder is named by its path, so that one folded in a commit stays folded in the next.
pub fn folder_key(path: &str) -> String {
    dir_key(SCOPE, path)
}

pub fn lines(files: &[FileChange], view: FileView, folded: &HashSet<String>) -> Vec<Line> {
    match view {
        FileView::List => {
            let mut sorted = files.to_vec();
            sorted.sort_by(|a, b| natural_cmp(&a.path, &b.path));
            sorted.into_iter().map(|file| Line::File { file, depth: 0, tree: false }).collect()
        }
        FileView::Tree => {
            let tree = build_file_tree(files);
            let is_folded = |dir: &DirNode| folded.contains(&folder_key(&dir.path));
            visible_rows(&tree, &is_folded, 0)
                .into_iter()
                .map(|row| match row.node {
                    TreeNode::Dir(dir) => Line::Dir {
                        folded: is_folded(&dir),
                        path: dir.path,
                        name: dir.name,
                        depth: row.depth,
                        additions: dir.additions,
                        deletions: dir.deletions,
                    },
                    TreeNode::File(node) => Line::File { file: node.file, depth: row.depth, tree: true },
                })
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::status::ChangeStatus;

    fn file(path: &str, additions: u32) -> FileChange {
        FileChange {
            path: path.into(),
            old_path: None,
            status: ChangeStatus::M,
            additions: Some(additions),
            deletions: Some(0),
        }
    }

    fn names(lines: &[Line]) -> Vec<String> {
        lines
            .iter()
            .map(|line| match line {
                Line::Dir { name, depth, folded, .. } => format!("{depth}{}{name}", if *folded { "+" } else { "-" }),
                Line::File { file, depth, .. } => format!("{depth} {}", file.path),
            })
            .collect()
    }

    #[test]
    fn a_tree_lists_folders_before_their_files_and_a_folded_folder_hides_its_content() {
        let files = [file("src/a.rs", 1), file("src/deep/b.rs", 2), file("README.md", 3)];
        assert_eq!(
            names(&lines(&files, FileView::Tree, &HashSet::new())),
            ["0-src", "1-deep", "2 src/deep/b.rs", "1 src/a.rs", "0 README.md"]
        );
        let closed: HashSet<String> = [folder_key("src/deep/")].into();
        assert_eq!(names(&lines(&files, FileView::Tree, &closed)), ["0-src", "1+deep", "1 src/a.rs", "0 README.md"]);
    }

    #[test]
    fn a_folder_carries_the_counts_of_everything_under_it() {
        let files = [file("src/a.rs", 1), file("src/deep/b.rs", 2)];
        let rows = lines(&files, FileView::Tree, &HashSet::new());
        assert!(matches!(&rows[0], Line::Dir { additions: Some(3), .. }));
    }

    #[test]
    fn a_flat_list_is_in_natural_order_with_no_folders() {
        let files = [file("b10.txt", 1), file("b2.txt", 1), file("a/z.txt", 1)];
        let rows = lines(&files, FileView::List, &HashSet::new());
        assert_eq!(names(&rows), ["0 a/z.txt", "0 b2.txt", "0 b10.txt"]);
        assert!(rows.iter().all(|line| matches!(line, Line::File { tree: false, .. })));
    }

    #[test]
    fn no_files_make_no_rows() {
        assert!(lines(&[], FileView::Tree, &HashSet::new()).is_empty());
        assert!(lines(&[], FileView::List, &HashSet::new()).is_empty());
    }
}
