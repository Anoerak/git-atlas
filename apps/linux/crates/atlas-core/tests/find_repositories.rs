use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use atlas_core::find_repositories::{SCAN_DEPTH, find_repositories};

static COUNTER: AtomicU32 = AtomicU32::new(0);

// A folder of plain directories; `.git` is made as an empty folder or as a file, which is all the finder looks for.
struct Tree(PathBuf);

impl Tree {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "atlas-find-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&root).unwrap();
        Tree(root)
    }

    fn repo(&self, path: &str) {
        fs::create_dir_all(self.0.join(path).join(".git")).unwrap();
    }

    fn worktree(&self, path: &str) {
        fs::create_dir_all(self.0.join(path)).unwrap();
        fs::write(self.0.join(path).join(".git"), "gitdir: /elsewhere\n").unwrap();
    }

    fn dir(&self, path: &str) {
        fs::create_dir_all(self.0.join(path)).unwrap();
    }

    fn found(&self, depth: usize) -> Vec<String> {
        find_repositories(&self.0, depth)
            .iter()
            .map(|path| path.strip_prefix(&self.0).unwrap_or(Path::new("?")).display().to_string())
            .collect()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn repositories_are_found_three_levels_down_in_name_order_and_nothing_inside_one_is_searched() {
    let tree = Tree::new();
    tree.repo("b-app");
    tree.repo("A-lib");
    tree.repo("group/inner");
    tree.repo("group/deeper/third");
    tree.repo("one/two/three/four");
    tree.repo("b-app/vendored/inside");
    assert_eq!(tree.found(SCAN_DEPTH), ["A-lib", "b-app", "group/deeper/third", "group/inner"]);
    assert_eq!(tree.found(1), ["A-lib", "b-app"]);
    assert_eq!(tree.found(4), ["A-lib", "b-app", "group/deeper/third", "group/inner", "one/two/three/four"]);
}

#[test]
fn hidden_and_heavy_folders_are_skipped_and_a_git_file_counts() {
    let tree = Tree::new();
    tree.repo(".hidden/repo");
    tree.repo("node_modules/pkg");
    tree.repo("target/debug");
    tree.repo("kept/node_modules/pkg");
    tree.worktree("linked");
    tree.dir("empty");
    assert_eq!(tree.found(SCAN_DEPTH), ["linked"]);
}

#[test]
fn the_folder_itself_may_be_the_repository_and_a_missing_folder_has_none() {
    let tree = Tree::new();
    tree.repo("");
    tree.repo("inner");
    assert_eq!(tree.found(SCAN_DEPTH), [""]);
    assert!(find_repositories(&tree.0.join("nothing here"), SCAN_DEPTH).is_empty());
}

#[cfg(unix)]
#[test]
fn a_link_to_a_folder_is_not_followed() {
    let tree = Tree::new();
    tree.repo("real");
    std::os::unix::fs::symlink(tree.0.join("real"), tree.0.join("link")).unwrap();
    assert_eq!(tree.found(SCAN_DEPTH), ["real"]);
}
