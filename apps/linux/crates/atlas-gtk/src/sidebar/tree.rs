//! Ref names as a tree: a name is cut at its slashes, and a part that several names share becomes a folder.

#[derive(Debug, PartialEq, Eq)]
pub enum Item {
    /// `path` is the folder's names joined by slashes, from the top; `leaves` how many names are below it.
    Folder { path: String, name: String, leaves: usize },
    /// `index` is the place of the name in the list the tree was made from.
    Leaf { index: usize, name: String },
}

#[derive(Debug, PartialEq, Eq)]
pub struct Line {
    pub depth: usize,
    pub item: Item,
}

#[derive(Default)]
struct Node {
    folders: Vec<(String, Node)>,
    leaves: Vec<(String, usize)>,
}

impl Node {
    fn insert(&mut self, parts: &[&str], index: usize) {
        match parts {
            [] => {}
            [last] => self.leaves.push(((*last).to_string(), index)),
            [first, rest @ ..] => {
                let at = match self.folders.iter().position(|(name, _)| name == first) {
                    Some(at) => at,
                    None => {
                        self.folders.push(((*first).to_string(), Node::default()));
                        self.folders.len() - 1
                    }
                };
                self.folders[at].1.insert(rest, index);
            }
        }
    }

    fn count(&self) -> usize {
        self.leaves.len() + self.folders.iter().map(|(_, node)| node.count()).sum::<usize>()
    }

    fn lines(&mut self, parent: &str, depth: usize, out: &mut Vec<Line>) {
        self.folders.sort_by_key(|(name, _)| (name.to_lowercase(), name.clone()));
        self.leaves.sort_by_key(|(name, _)| (name.to_lowercase(), name.clone()));
        for (name, node) in &mut self.folders {
            let path = if parent.is_empty() { name.clone() } else { format!("{parent}/{name}") };
            out.push(Line {
                depth,
                item: Item::Folder { path: path.clone(), name: name.clone(), leaves: node.count() },
            });
            node.lines(&path, depth + 1, out);
        }
        for (name, index) in &self.leaves {
            out.push(Line { depth, item: Item::Leaf { index: *index, name: name.clone() } });
        }
    }
}

/// The lines of the tree of `names`, in the order they are shown: at each level the folders, then the names, each by name without
/// regard to case. A name with no slash is a name at the top.
pub fn lines(names: &[&str]) -> Vec<Line> {
    let mut root = Node::default();
    for (index, name) in names.iter().enumerate() {
        let parts: Vec<&str> = name.split('/').filter(|part| !part.is_empty()).collect();
        if parts.is_empty() {
            root.leaves.push(((*name).to_string(), index));
        } else {
            root.insert(&parts, index);
        }
    }
    let mut out = Vec::new();
    root.lines("", 0, &mut out);
    out
}

/// The same names as one list: every name whole, at the top, in the order of the tree's names (without regard to case).
pub fn flat_lines(names: &[&str]) -> Vec<Line> {
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by_key(|&index| (names[index].to_lowercase(), names[index]));
    order
        .into_iter()
        .map(|index| Line { depth: 0, item: Item::Leaf { index, name: names[index].to_string() } })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_list_keeps_the_whole_names_in_one_level_by_name() {
        let names = ["main", "feature/b", "Feature/a", "dev"];
        let got: Vec<(usize, usize, String)> = flat_lines(&names)
            .into_iter()
            .map(|line| match line.item {
                Item::Leaf { index, name } => (line.depth, index, name),
                Item::Folder { .. } => panic!("no folders in a flat list"),
            })
            .collect();
        assert_eq!(
            got,
            [(0, 3, "dev".into()), (0, 2, "Feature/a".into()), (0, 1, "feature/b".into()), (0, 0, "main".into())]
        );
    }

    fn shape(names: &[&str]) -> Vec<String> {
        lines(names)
            .into_iter()
            .map(|line| {
                let pad = "  ".repeat(line.depth);
                match line.item {
                    Item::Folder { name, leaves, .. } => format!("{pad}{name}/ ({leaves})"),
                    Item::Leaf { index, name } => format!("{pad}{name} #{index}"),
                }
            })
            .collect()
    }

    #[test]
    fn a_shared_part_is_a_folder_and_names_with_none_stay_at_the_top() {
        let shown = shape(&["main", "feature/b", "feature/a", "feature/x/y", "dev"]);
        assert_eq!(shown, ["feature/ (3)", "  x/ (1)", "    y #3", "  a #2", "  b #1", "dev #4", "main #0"]);
    }

    #[test]
    fn every_segment_is_a_folder_even_with_one_name_below_it() {
        let shown = shape(&["anørak/feature/linux/graph-changes-and-settings"]);
        assert_eq!(shown, ["anørak/ (1)", "  feature/ (1)", "    linux/ (1)", "      graph-changes-and-settings #0"]);
    }

    #[test]
    fn folders_come_before_names_and_both_ignore_case() {
        let shown = shape(&["Zed", "alpha", "Beta/one", "alpha2/two", "beta/three"]);
        assert_eq!(
            shown,
            ["alpha2/ (1)", "  two #3", "Beta/ (1)", "  one #2", "beta/ (1)", "  three #4", "alpha #1", "Zed #0"]
        );
    }

    #[test]
    fn a_folder_remembers_its_whole_path() {
        let found: Vec<String> = lines(&["a/b/c", "a/d"])
            .into_iter()
            .filter_map(|line| match line.item {
                Item::Folder { path, .. } => Some(path),
                Item::Leaf { .. } => None,
            })
            .collect();
        assert_eq!(found, ["a", "a/b"]);
    }

    #[test]
    fn nothing_gives_nothing_and_odd_names_do_no_harm() {
        assert!(lines(&[]).is_empty());
        assert_eq!(shape(&["/", "a//b", ""]), ["a/ (1)", "  b #1", " #2", "/ #0"]);
    }
}
