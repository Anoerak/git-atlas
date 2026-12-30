//! What the Changes list holds, from the status: for each of the four groups a header, then its files as a folder tree or a flat list.

use std::collections::HashSet;

use atlas_core::diff_model::ChangeGroup;
use atlas_core::file_tree::{DirNode, TreeNode, build_file_tree, dir_key, visible_rows};
use atlas_core::status::{FileChange, ParsedStatus};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Tree,
    List,
}

#[derive(Clone, PartialEq, Eq)]
pub enum Entry {
    Group {
        group: ChangeGroup,
        count: usize,
        open: bool,
    },
    Dir {
        group: ChangeGroup,
        path: String,
        name: String,
        depth: usize,
        folded: bool,
        additions: Option<u32>,
        deletions: Option<u32>,
    },
    File {
        group: ChangeGroup,
        file: FileChange,
        depth: usize,
        tree: bool,
    },
}

/// Which groups and folders the user closed. Kept across reads: a folder is named by its group and path.
#[derive(Default)]
pub struct Closed {
    pub groups: HashSet<&'static str>,
    pub folders: HashSet<String>,
}

pub fn folder_key(group: ChangeGroup, path: &str) -> String {
    dir_key(group.title(), path)
}

pub fn entries(status: &ParsedStatus, mode: Mode, closed: &Closed) -> Vec<Entry> {
    let mut out = Vec::new();
    for group in ChangeGroup::ALL {
        let files = group.files(status);
        if files.is_empty() {
            continue;
        }
        let open = !closed.groups.contains(group.title());
        out.push(Entry::Group { group, count: files.len(), open });
        if !open {
            continue;
        }
        match mode {
            Mode::List => {
                out.extend(sorted(files).into_iter().map(|file| Entry::File { group, file, depth: 0, tree: false }))
            }
            Mode::Tree => {
                let tree = build_file_tree(files);
                let folded = |dir: &DirNode| closed.folders.contains(&folder_key(group, &dir.path));
                for row in visible_rows(&tree, &folded, 0) {
                    out.push(match row.node {
                        TreeNode::Dir(dir) => Entry::Dir {
                            group,
                            folded: folded(&dir),
                            path: dir.path,
                            name: dir.name,
                            depth: row.depth,
                            additions: dir.additions,
                            deletions: dir.deletions,
                        },
                        TreeNode::File(node) => Entry::File { group, file: node.file, depth: row.depth, tree: true },
                    });
                }
            }
        }
    }
    out
}

// The flat list sorts by path the way the folder tree does.
fn sorted(files: &[FileChange]) -> Vec<FileChange> {
    let mut files = files.to_vec();
    files.sort_by(|a, b| atlas_core::file_tree::natural_cmp(&a.path, &b.path));
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::status::ChangeStatus;

    fn file(path: &str) -> FileChange {
        FileChange {
            path: path.into(),
            old_path: None,
            status: ChangeStatus::M,
            additions: Some(1),
            deletions: Some(0),
        }
    }

    fn status() -> ParsedStatus {
        ParsedStatus {
            staged: vec![file("b.txt")],
            changed: vec![file("src/a.rs"), file("src/b.rs"), file("z.rs")],
            ..ParsedStatus::default()
        }
    }

    fn kinds(list: &[Entry]) -> Vec<String> {
        list.iter()
            .map(|entry| match entry {
                Entry::Group { group, count, open } => format!("{} {count} {open}", group.title()),
                Entry::Dir { path, depth, folded, .. } => format!("{depth} dir {path} {folded}"),
                Entry::File { file, depth, tree, .. } => format!("{depth} file {} {tree}", file.path),
            })
            .collect()
    }

    #[test]
    fn a_group_with_no_files_has_no_header_and_the_groups_come_in_order() {
        let list = entries(&status(), Mode::List, &Closed::default());
        assert_eq!(
            kinds(&list),
            [
                "Staged 1 true",
                "0 file b.txt false",
                "Changes 3 true",
                "0 file src/a.rs false",
                "0 file src/b.rs false",
                "0 file z.rs false"
            ]
        );
    }

    #[test]
    fn the_tree_puts_folders_before_files_and_indents_what_is_in_them() {
        let list = entries(&status(), Mode::Tree, &Closed::default());
        assert_eq!(
            &kinds(&list)[2..],
            ["Changes 3 true", "0 dir src/ false", "1 file src/a.rs true", "1 file src/b.rs true", "0 file z.rs true"]
        );
    }

    #[test]
    fn a_closed_group_shows_only_its_header_and_a_folded_folder_hides_what_is_in_it() {
        let mut closed = Closed::default();
        closed.groups.insert("Staged");
        closed.folders.insert(folder_key(ChangeGroup::Changed, "src/"));
        let list = entries(&status(), Mode::Tree, &closed);
        assert_eq!(kinds(&list), ["Staged 1 false", "Changes 3 true", "0 dir src/ true", "0 file z.rs true"]);
    }

    #[test]
    fn the_same_folder_in_two_groups_folds_on_its_own() {
        let both =
            ParsedStatus { staged: vec![file("src/a.rs")], changed: vec![file("src/a.rs")], ..ParsedStatus::default() };
        let mut closed = Closed::default();
        closed.folders.insert(folder_key(ChangeGroup::Staged, "src/"));
        assert_eq!(
            kinds(&entries(&both, Mode::Tree, &closed)),
            ["Staged 1 true", "0 dir src/ true", "Changes 1 true", "0 dir src/ false", "1 file src/a.rs true"]
        );
    }
}
