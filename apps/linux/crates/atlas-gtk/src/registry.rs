use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk::prelude::Cast;

use crate::session::Group;
use crate::window::{Ui, UiWeak};

type Entry = (PathBuf, UiWeak);

/// Which window shows which repositories, in the order they were opened. Entries of closed windows drop out on their own.
#[derive(Clone, Default)]
pub struct Registry(Rc<RefCell<Vec<Entry>>>);

/// The paths of each window, windows in the order of their first path and paths in the order given.
fn by_window<K: PartialEq>(entries: Vec<(K, PathBuf)>) -> Vec<(K, Vec<PathBuf>)> {
    let mut windows: Vec<(K, Vec<PathBuf>)> = Vec::new();
    for (key, path) in entries {
        match windows.iter_mut().find(|(known, _)| *known == key) {
            Some((_, paths)) => paths.push(path),
            None => windows.push((key, vec![path])),
        }
    }
    windows
}

impl Registry {
    pub fn find(&self, root: &Path) -> Option<Ui> {
        self.0.borrow().iter().find(|(path, _)| path == root).and_then(|(_, ui)| ui.upgrade())
    }

    /// The repositories that have a window.
    pub fn paths(&self) -> Vec<PathBuf> {
        self.0.borrow().iter().filter(|(_, ui)| ui.upgrade().is_some()).map(|(path, _)| path.clone()).collect()
    }

    /// A repository shows in one window: a second entry for the same folder replaces the first.
    pub fn add(&self, ui: &Ui, root: PathBuf) {
        let mut entries = self.0.borrow_mut();
        entries.retain(|(path, _)| *path != root);
        entries.push((root, ui.downgrade()));
    }

    pub fn remove(&self, root: &Path) {
        self.0.borrow_mut().retain(|(path, _)| path != root);
    }

    /// The folder turned out to be inside a repository: the entry stays where it stands, under the repository's own path.
    pub fn rekey(&self, from: &Path, to: PathBuf) {
        let mut entries = self.0.borrow_mut();
        if let Some(entry) = entries.iter_mut().find(|(path, _)| path == from) {
            entry.0 = to;
        }
    }

    /// Every repository a closed window held.
    pub fn clear(&self, ui: &Ui) {
        self.0.borrow_mut().retain(|(_, held)| held.upgrade().is_some_and(|held| !held.same(ui)));
    }

    /// How many other windows hold a repository and are still open. A closed window can outlive its closing for a while, held by
    /// what it started, so `open` is the application's own list of windows.
    pub fn others(&self, ui: &Ui, open: &[gtk::Window]) -> usize {
        let held: Vec<Ui> = self
            .0
            .borrow()
            .iter()
            .filter_map(|(_, held)| held.upgrade())
            .filter(|held| !held.same(ui) && open.contains(held.window.upcast_ref()))
            .collect();
        let mut distinct: Vec<&Ui> = Vec::new();
        for ui in &held {
            if !distinct.iter().any(|known| known.same(ui)) {
                distinct.push(ui);
            }
        }
        distinct.len()
    }

    /// What is open, a block for each window, as the session file keeps it.
    pub fn groups(&self) -> Vec<Group> {
        let entries: Vec<(Ui, PathBuf)> =
            self.0.borrow().iter().filter_map(|(path, ui)| ui.upgrade().map(|ui| (ui, path.clone()))).collect();
        by_window(entries.iter().map(|(ui, path)| (ui.id(), path.clone())).collect())
            .into_iter()
            .map(|(id, paths)| {
                let selected = entries
                    .iter()
                    .find(|(ui, _)| ui.id() == id)
                    .and_then(|(ui, _)| ui.current_root())
                    .filter(|root| paths.contains(root));
                Group { paths, selected }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(list: &[(u32, &str)]) -> Vec<(u32, PathBuf)> {
        list.iter().map(|(window, path)| (*window, PathBuf::from(path))).collect()
    }

    #[test]
    fn repositories_are_grouped_by_window_in_the_order_they_were_opened() {
        let grouped = by_window(entries(&[(1, "/a"), (2, "/b"), (1, "/c"), (2, "/d"), (3, "/e")]));
        assert_eq!(
            grouped,
            vec![
                (1, vec![PathBuf::from("/a"), PathBuf::from("/c")]),
                (2, vec![PathBuf::from("/b"), PathBuf::from("/d")]),
                (3, vec![PathBuf::from("/e")]),
            ]
        );
    }

    #[test]
    fn nothing_open_is_no_window() {
        assert!(by_window::<u32>(Vec::new()).is_empty());
    }
}
