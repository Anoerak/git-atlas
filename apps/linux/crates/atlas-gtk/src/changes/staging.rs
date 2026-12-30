//! Stage and unstage requests from the Changes list: a button on a row, "Stage all" on a group header, S and U on the list.

use std::cell::RefCell;
use std::rc::Rc;

use crate::i18n::n_;
use atlas_core::diff_model::ChangeGroup;
use atlas_core::status::FileChange;
use atlas_core::worktree_actions::DiscardTarget;

/// What the person asked for. A staged rename names both its paths, so that unstaging puts both sides back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub stage: bool,
    pub paths: Vec<String>,
}

/// What a row's button or menu entry was pressed for; the page turns it into a request from the status it holds.
/// A folder is named by its path with the trailing slash, as the tree gives it.
#[derive(Clone)]
pub enum Ask {
    File(ChangeGroup, FileChange),
    Group(ChangeGroup),
    Folder(ChangeGroup, String),
    DiscardFile(ChangeGroup, FileChange),
    DiscardGroup(ChangeGroup),
    DiscardFolder(ChangeGroup, String),
    /// Opens a closed folder and closes an open one.
    Fold(ChangeGroup, String),
    /// Closes every folder (true) or opens every folder (false), in each group.
    FoldAll(bool),
}

pub type Callback = Rc<RefCell<Option<Box<dyn Fn(Ask)>>>>;

pub fn ask(callback: &Callback, ask: Ask) {
    if let Some(f) = callback.borrow().as_ref() {
        f(ask);
    }
}

fn unstage_paths(file: &FileChange) -> Vec<String> {
    file.old_path.iter().chain([&file.path]).cloned().collect()
}

/// The request that moves one file to the other side: a staged file is unstaged, any other is staged.
pub fn toggle(group: ChangeGroup, file: &FileChange) -> Request {
    if group == ChangeGroup::Staged {
        Request { stage: false, paths: unstage_paths(file) }
    } else {
        Request { stage: true, paths: vec![file.path.clone()] }
    }
}

/// The request for a whole group; conflicts have none, they are staged one by one once resolved.
pub fn all(group: ChangeGroup, files: &[FileChange]) -> Option<Request> {
    match group {
        ChangeGroup::Conflicted => None,
        ChangeGroup::Staged => Some(Request { stage: false, paths: files.iter().flat_map(unstage_paths).collect() }),
        ChangeGroup::Changed | ChangeGroup::Untracked => {
            Some(Request { stage: true, paths: files.iter().map(|file| file.path.clone()).collect() })
        }
    }
}

/// The files of a group that are inside a folder, at any depth.
pub fn in_folder(files: &[FileChange], dir: &str) -> Vec<FileChange> {
    files.iter().filter(|file| file.path.starts_with(dir)).cloned().collect()
}

/// S stages and U unstages the selected file; the key that matches where it already is does nothing.
pub fn by_key(group: ChangeGroup, file: &FileChange, stage: bool) -> Option<Request> {
    ((group == ChangeGroup::Staged) != stage).then(|| toggle(group, file))
}

/// Only what is changed or untracked can be thrown away: a staged file is unstaged first, a conflict is resolved.
pub fn can_discard(group: ChangeGroup) -> bool {
    matches!(group, ChangeGroup::Changed | ChangeGroup::Untracked)
}

/// The files of a group a discard would name; none for a group that has no discard.
pub fn discard_targets(group: ChangeGroup, files: &[FileChange]) -> Vec<DiscardTarget> {
    if !can_discard(group) {
        return Vec::new();
    }
    files.iter().map(|file| DiscardTarget::new(file, group == ChangeGroup::Untracked)).collect()
}

pub fn has_all(group: ChangeGroup) -> bool {
    group != ChangeGroup::Conflicted
}

pub fn label(group: ChangeGroup) -> &'static str {
    if group == ChangeGroup::Staged { n_("Unstage all") } else { n_("Stage all") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::status::ChangeStatus;

    fn file(path: &str, old: Option<&str>) -> FileChange {
        FileChange {
            path: path.into(),
            old_path: old.map(String::from),
            status: ChangeStatus::R,
            additions: None,
            deletions: None,
        }
    }

    #[test]
    fn unstaging_a_rename_names_both_paths_and_staging_only_the_new_one() {
        let renamed = file("b.txt", Some("a.txt"));
        assert_eq!(
            toggle(ChangeGroup::Staged, &renamed),
            Request { stage: false, paths: vec!["a.txt".into(), "b.txt".into()] }
        );
        assert_eq!(toggle(ChangeGroup::Changed, &renamed), Request { stage: true, paths: vec!["b.txt".into()] });
        assert!(toggle(ChangeGroup::Conflicted, &renamed).stage, "a resolved file is staged");
    }

    #[test]
    fn a_group_stages_all_of_its_files_and_conflicts_have_no_such_button() {
        let files = [file("a", None), file("c", Some("b"))];
        assert_eq!(all(ChangeGroup::Untracked, &files).unwrap().paths, ["a", "c"]);
        assert_eq!(
            all(ChangeGroup::Staged, &files).unwrap(),
            Request { stage: false, paths: vec!["a".into(), "b".into(), "c".into()] }
        );
        assert_eq!(all(ChangeGroup::Conflicted, &files), None);
        assert_eq!(label(ChangeGroup::Staged), "Unstage all");
        assert_eq!(label(ChangeGroup::Changed), "Stage all");
    }

    #[test]
    fn only_changed_and_untracked_files_can_be_discarded_and_untracked_ones_are_marked() {
        let files = [file("a", None), file("b", None)];
        assert!(discard_targets(ChangeGroup::Staged, &files).is_empty());
        assert!(discard_targets(ChangeGroup::Conflicted, &files).is_empty());
        let changed = discard_targets(ChangeGroup::Changed, &files);
        assert_eq!(
            changed.iter().map(|target| (target.path.as_str(), target.untracked)).collect::<Vec<_>>(),
            [("a", false), ("b", false)]
        );
        assert!(discard_targets(ChangeGroup::Untracked, &files).iter().all(|target| target.untracked));
        assert!(can_discard(ChangeGroup::Changed) && !can_discard(ChangeGroup::Staged));
        let renamed = discard_targets(ChangeGroup::Changed, &[file("b", Some("a"))]);
        assert_eq!((renamed[0].added, renamed[0].old_path.as_deref()), (true, Some("a")));
    }

    #[test]
    fn a_folder_takes_the_files_below_it_and_not_a_sibling_that_starts_with_the_same_letters() {
        let files = [file("src/a.rs", None), file("src/deep/b.rs", None), file("src2/c.rs", None), file("z.rs", None)];
        let inside: Vec<String> = in_folder(&files, "src/").into_iter().map(|f| f.path).collect();
        assert_eq!(inside, ["src/a.rs", "src/deep/b.rs"]);
        assert_eq!(all(ChangeGroup::Changed, &in_folder(&files, "src/deep/")).unwrap().paths, ["src/deep/b.rs"]);
        assert_eq!(discard_targets(ChangeGroup::Untracked, &in_folder(&files, "src/")).len(), 2);
        assert!(in_folder(&files, "nothing/").is_empty());
    }

    #[test]
    fn a_key_that_matches_where_the_file_already_is_does_nothing() {
        let f = file("a", None);
        assert_eq!(by_key(ChangeGroup::Staged, &f, true), None);
        assert_eq!(by_key(ChangeGroup::Changed, &f, false), None);
        assert!(by_key(ChangeGroup::Changed, &f, true).unwrap().stage);
        assert!(!by_key(ChangeGroup::Staged, &f, false).unwrap().stage);
    }
}
