// Port of file-tree.swift (the extension's core/format/file-tree.ts): a change list as a folder tree. Folders first, then files, each
// by name; a folder that holds only one folder reads as one row ("src/rate-limit"), except at the top.

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::status::FileChange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileNode {
    pub file: FileChange,
    // Position of the file in the list the tree was built from.
    pub index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirNode {
    pub name: String,
    // Path of the deepest folder of the chain, with a trailing slash.
    pub path: String,
    pub children: Vec<TreeNode>,
    // Every file below, in tree order.
    pub file_indexes: Vec<usize>,
    // None when no file below has line counts (binary files).
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeNode {
    Dir(DirNode),
    File(FileNode),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRow {
    pub node: TreeNode,
    pub depth: usize,
}

impl TreeRow {
    /// A key that tells the row from every other of its list.
    pub fn id(&self) -> String {
        match &self.node {
            TreeNode::Dir(dir) => format!("d:{}", dir.path),
            TreeNode::File(file) => format!("f:{}", file.index),
        }
    }
}

struct Draft {
    name: String,
    path: String,
    // In the order they first appear, which breaks ties between folders that only differ in case.
    dirs: Vec<Draft>,
    by_name: HashMap<String, usize>,
    files: Vec<FileNode>,
}

impl Draft {
    fn new(name: &str, path: &str) -> Self {
        Self { name: name.into(), path: path.into(), dirs: Vec::new(), by_name: HashMap::new(), files: Vec::new() }
    }
}

fn name_of(path: &str) -> &str {
    path.rfind('/').map_or(path, |at| &path[at + 1..])
}

// What a collator that ignores case and accents sees of a character: where it sorts among spaces, punctuation, digits and letters.
const PUNCTUATION: &str = "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";

fn fold(c: char) -> char {
    let lower = c.to_lowercase().next().unwrap_or(c);
    match lower {
        '\u{e0}'..='\u{e5}' => 'a',
        '\u{e7}' => 'c',
        '\u{e8}'..='\u{eb}' => 'e',
        '\u{ec}'..='\u{ef}' => 'i',
        '\u{f1}' => 'n',
        '\u{f2}'..='\u{f6}' | '\u{f8}' => 'o',
        '\u{f9}'..='\u{fc}' => 'u',
        '\u{fd}' | '\u{ff}' => 'y',
        other => other,
    }
}

// Spaces, then punctuation in the collator's order, then symbols, digits and letters.
fn weight(c: char) -> (u8, u32) {
    let c = fold(c);
    if c.is_whitespace() {
        (0, 0)
    } else if let Some(at) = PUNCTUATION.find(c) {
        (1, at as u32)
    } else if c.is_ascii_digit() {
        (3, c as u32)
    } else if c.is_alphabetic() {
        (4, c as u32)
    } else {
        (2, c as u32)
    }
}

/// Numbers count as numbers, case and accents do not matter.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let run = |chars: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut digits = String::new();
                    while let Some(d) = chars.peek().copied().filter(char::is_ascii_digit) {
                        digits.push(d);
                        chars.next();
                    }
                    digits.trim_start_matches('0').to_string()
                };
                let (left, right) = (run(&mut a), run(&mut b));
                let order = left.len().cmp(&right.len()).then_with(|| left.cmp(&right));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(x), Some(y)) => {
                let order = weight(x).cmp(&weight(y));
                if order != Ordering::Equal {
                    return order;
                }
                a.next();
                b.next();
            }
        }
    }
}

// A stable sort, so equal names keep the order they came in.
fn sorted<T>(mut items: Vec<T>, key: impl Fn(&T) -> &str) -> Vec<T> {
    items.sort_by(|a, b| natural_cmp(key(a), key(b)));
    items
}

fn sum(values: impl Iterator<Item = Option<u32>>) -> Option<u32> {
    values.flatten().fold(None, |total, value| Some(total.unwrap_or(0) + value))
}

fn children_of(draft: Draft) -> Vec<TreeNode> {
    let dirs = sorted(draft.dirs.into_iter().map(finish).collect(), |dir: &DirNode| dir.name.as_str());
    let files = sorted(draft.files, |file: &FileNode| name_of(&file.file.path));
    dirs.into_iter().map(TreeNode::Dir).chain(files.into_iter().map(TreeNode::File)).collect()
}

fn finish(draft: Draft) -> DirNode {
    let (name, path) = (draft.name.clone(), draft.path.clone());
    let mut nodes = children_of(draft);
    if nodes.len() == 1 && matches!(nodes[0], TreeNode::Dir(_)) {
        let Some(TreeNode::Dir(mut only)) = nodes.pop() else { unreachable!() };
        only.name = format!("{name}/{}", only.name);
        return only;
    }
    let mut indexes = Vec::new();
    for node in &nodes {
        match node {
            TreeNode::Dir(dir) => indexes.extend(&dir.file_indexes),
            TreeNode::File(file) => indexes.push(file.index),
        }
    }
    let counts = |pick: fn(&FileChange) -> Option<u32>, dir: fn(&DirNode) -> Option<u32>| {
        sum(nodes.iter().map(|node| match node {
            TreeNode::Dir(d) => dir(d),
            TreeNode::File(f) => pick(&f.file),
        }))
    };
    let additions = counts(|file| file.additions, |dir| dir.additions);
    let deletions = counts(|file| file.deletions, |dir| dir.deletions);
    DirNode { name, path, children: nodes, file_indexes: indexes, additions, deletions }
}

pub fn build_file_tree(files: &[FileChange]) -> Vec<TreeNode> {
    let mut root = Draft::new("", "");
    for (index, file) in files.iter().enumerate() {
        let mut parts: Vec<&str> = file.path.split('/').collect();
        parts.pop();
        let mut at = &mut root;
        let mut path = String::new();
        for part in parts {
            path.push_str(part);
            path.push('/');
            let slot = match at.by_name.get(part) {
                Some(slot) => *slot,
                None => {
                    at.dirs.push(Draft::new(part, &path));
                    at.by_name.insert(part.to_string(), at.dirs.len() - 1);
                    at.dirs.len() - 1
                }
            };
            at = &mut at.dirs[slot];
        }
        at.files.push(FileNode { file: file.clone(), index });
    }
    children_of(root)
}

/// The rows to draw: everything, except what sits inside a folded folder.
pub fn visible_rows(nodes: &[TreeNode], is_folded: &dyn Fn(&DirNode) -> bool, depth: usize) -> Vec<TreeRow> {
    let mut rows = Vec::new();
    for node in nodes {
        rows.push(TreeRow { node: node.clone(), depth });
        if let TreeNode::Dir(dir) = node
            && !is_folded(dir)
        {
            rows.extend(visible_rows(&dir.children, is_folded, depth + 1));
        }
    }
    rows
}

pub fn dir_paths(nodes: &[TreeNode]) -> Vec<String> {
    nodes
        .iter()
        .flat_map(|node| match node {
            TreeNode::Dir(dir) => std::iter::once(dir.path.clone()).chain(dir_paths(&dir.children)).collect(),
            TreeNode::File(_) => Vec::new(),
        })
        .collect()
}

/// Folders are told apart per list, so a folder folded in one list stays open in another.
pub fn dir_key(scope: &str, path: &str) -> String {
    format!("{scope}|{path}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::ChangeStatus;

    fn change(path: &str, added: Option<u32>, removed: Option<u32>) -> FileChange {
        FileChange { path: path.into(), old_path: None, status: ChangeStatus::M, additions: added, deletions: removed }
    }

    fn plain(path: &str) -> FileChange {
        change(path, None, None)
    }

    fn folder(tree: &[TreeNode], index: usize) -> &DirNode {
        match &tree[index] {
            TreeNode::Dir(dir) => dir,
            TreeNode::File(_) => panic!("a file, not a folder"),
        }
    }

    #[test]
    fn a_chain_of_single_folders_is_one_row_except_at_the_top() {
        let tree = build_file_tree(&[plain("a/b/c/only.ts"), plain("top.ts")]);
        let dir = folder(&tree, 0);
        assert_eq!((dir.name.as_str(), dir.path.as_str(), dir.file_indexes.as_slice()), ("a/b/c", "a/b/c/", &[0][..]));
    }

    #[test]
    fn a_folder_with_a_file_and_a_folder_is_not_merged() {
        let tree = build_file_tree(&[plain("src/a.ts"), plain("src/deep/b.ts")]);
        assert_eq!((folder(&tree, 0).name.as_str(), folder(&tree, 0).children.len()), ("src", 2));
    }

    #[test]
    fn totals_skip_files_without_counts_and_stay_none_when_none_have_them() {
        let tree = build_file_tree(&[change("x/a.ts", Some(3), Some(1)), plain("x/b.png"), plain("y/c.png")]);
        assert_eq!((folder(&tree, 0).additions, folder(&tree, 0).deletions), (Some(3), Some(1)));
        assert_eq!((folder(&tree, 1).additions, folder(&tree, 1).deletions), (None, None));
    }

    #[test]
    fn rows_list_folders_before_files_and_numbers_by_value() {
        let tree = build_file_tree(&[plain("b.ts"), plain("2.ts"), plain("10.ts"), plain("d/x.ts")]);
        let rows = visible_rows(&tree, &|_| false, 0);
        assert_eq!(rows.iter().map(TreeRow::id).collect::<Vec<_>>(), ["d:d/", "f:3", "f:1", "f:2", "f:0"]);
    }

    #[test]
    fn folders_are_keyed_per_list() {
        assert_eq!(dir_key("staged", "src/"), "staged|src/");
    }

    #[test]
    fn names_compare_by_number_then_without_case_or_accents() {
        assert_eq!(natural_cmp("file2", "file10"), Ordering::Less);
        assert_eq!(natural_cmp("file02", "file2"), Ordering::Equal);
        assert_eq!(natural_cmp("B", "a"), Ordering::Greater);
        assert_eq!(natural_cmp("\u{e9}", "e"), Ordering::Equal);
        assert_eq!(natural_cmp("a_b", "a.b"), Ordering::Less);
        assert_eq!(natural_cmp("a", "a1"), Ordering::Less);
        assert_eq!(natural_cmp("", "a"), Ordering::Less);
        assert_eq!(natural_cmp("99999999999999999999999", "100000000000000000000000"), Ordering::Less);
    }
}
