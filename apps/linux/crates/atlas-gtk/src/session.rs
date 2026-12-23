//! The repositories that have a window, kept in the state folder so that the next start opens them again.
//! The file holds one absolute path per line. A window adds its repository when it opens, and takes it out when it is closed while
//! another repository is still open: the last one to be closed stays, and so does everything when the app is quit.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

use adw::prelude::*;
use gtk::glib;

use crate::registry::Registry;

pub struct Session {
    file: PathBuf,
    quitting: Cell<bool>,
}

// `$XDG_STATE_HOME`, else `~/.local/state`: glib has no call for it before 2.72, and the crate does not ask for that version.
/// The folder the app keeps its own state in.
pub fn state_dir() -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).filter(|base| base.is_absolute());
    base.unwrap_or_else(|| glib::home_dir().join(".local").join("state")).join("git-atlas")
}

fn state_file() -> PathBuf {
    state_dir().join("session")
}

/// Whether closing a window takes its repository out of the list: not when the whole app is being quit, and not for the last one.
fn should_forget(quitting: bool, other_windows: usize) -> bool {
    !quitting && other_windows > 0
}

fn remember(list: &mut Vec<PathBuf>, path: &Path) -> bool {
    if list.iter().any(|known| known == path) {
        return false;
    }
    list.push(path.to_path_buf());
    true
}

fn forget(list: &mut Vec<PathBuf>, path: &Path) -> bool {
    let before = list.len();
    list.retain(|known| known != path);
    list.len() != before
}

/// What the file says, without any check that it is still there. A line that is not an absolute path is not ours and is dropped.
fn read(file: &Path) -> Vec<PathBuf> {
    let Ok(bytes) = fs::read(file) else { return Vec::new() };
    let text = String::from_utf8_lossy(&bytes);
    let mut list = Vec::new();
    for line in text.lines().map(str::trim_end).filter(|line| line.starts_with('/')) {
        remember(&mut list, Path::new(line));
    }
    list
}

/// A path with a line break in it cannot be told apart from two lines, so it is not kept.
fn write(file: &Path, list: &[PathBuf]) -> std::io::Result<()> {
    let mut text = String::new();
    for path in list.iter().filter_map(|path| path.to_str()).filter(|path| !path.contains(['\n', '\r'])) {
        text.push_str(path);
        text.push('\n');
    }
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    // Written beside the file and renamed over it, so that a start never reads half a list.
    let partial = file.with_extension("partial");
    fs::write(&partial, text)?;
    fs::rename(&partial, file)
}

/// What is worth opening: still there as a repository (a folder or a linked worktree has a `.git`).
fn usable(list: Vec<PathBuf>) -> Vec<PathBuf> {
    list.into_iter().filter(|path| path.join(".git").exists()).collect()
}

impl Session {
    pub fn new() -> Self {
        Self::at(state_file())
    }

    pub fn at(file: PathBuf) -> Self {
        Session { file, quitting: Cell::new(false) }
    }

    /// The repositories to open again at start. One that is gone is dropped from the file too, so the list does not grow for ever.
    pub fn saved(&self) -> Vec<PathBuf> {
        let listed = read(&self.file);
        let found = usable(listed.clone());
        if found.len() != listed.len() {
            let _ = write(&self.file, &found);
        }
        found
    }

    pub fn remember(&self, path: &Path) {
        self.edit(|list| remember(list, path));
    }

    pub fn forget(&self, path: &Path) {
        self.edit(|list| forget(list, path));
    }

    /// Called when a window is asked to close.
    pub fn closing(&self, registry: &Registry, window: &adw::ApplicationWindow) {
        let open = window.application().map(|app| app.windows()).unwrap_or_default();
        if let Some(path) = registry.path_of(window)
            && should_forget(self.quitting.get(), registry.others(window, &open))
        {
            self.forget(&path);
        }
    }

    /// Closes every window and keeps the list as it is, so that the next start brings them all back. The app ends even when something
    /// holds it, such as the setting to keep running.
    pub fn quit(&self, app: &adw::Application) {
        self.quitting.set(true);
        for window in app.windows() {
            window.close();
        }
        app.quit();
    }

    // The list is a convenience: a folder that cannot be written costs the restore and nothing else.
    fn edit(&self, change: impl FnOnce(&mut Vec<PathBuf>) -> bool) {
        let mut list = read(&self.file);
        if change(&mut list) {
            let _ = write(&self.file, &list);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("atlas-session-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder to test in");
        folder
    }

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn a_repository_is_added_once_and_taken_out_where_it_stands() {
        let mut list = paths(&["/a", "/b"]);
        assert!(!remember(&mut list, Path::new("/a")));
        assert!(remember(&mut list, Path::new("/c")));
        assert_eq!(list, paths(&["/a", "/b", "/c"]));
        assert!(forget(&mut list, Path::new("/b")));
        assert!(!forget(&mut list, Path::new("/b")));
        assert_eq!(list, paths(&["/a", "/c"]));
    }

    #[test]
    fn closing_takes_a_repository_out_only_while_another_is_open_and_never_when_quitting() {
        assert!(should_forget(false, 1));
        assert!(should_forget(false, 3));
        assert!(!should_forget(false, 0), "the last one stays");
        assert!(!should_forget(true, 3), "quitting keeps them all");
        assert!(!should_forget(true, 0));
    }

    #[test]
    fn a_list_survives_a_write_with_spaces_unicode_and_hashes_in_the_paths() {
        let folder = folder("round");
        let file = folder.join("state").join("session");
        let list = paths(&["/home/s/My Projects/a b", "/home/s/anørak/dépôt", "/tmp/#1;two\\three"]);
        write(&file, &list).unwrap();
        assert_eq!(read(&file), list);
        assert!(!file.with_extension("partial").exists(), "the partial file is renamed away");
        write(&file, &[]).unwrap();
        assert_eq!(read(&file), Vec::<PathBuf>::new());
    }

    #[test]
    fn a_path_with_a_line_break_is_not_kept_and_does_not_split_into_two() {
        let folder = folder("lines");
        let file = folder.join("session");
        write(&file, &paths(&["/ok", "/two\nlines", "/also ok"])).unwrap();
        assert_eq!(read(&file), paths(&["/ok", "/also ok"]));
    }

    #[test]
    fn a_missing_or_damaged_file_gives_an_empty_list_or_only_the_absolute_lines() {
        let folder = folder("damaged");
        assert!(read(&folder.join("none")).is_empty());
        let file = folder.join("session");
        fs::write(&file, b"relative/path\n\n  \n/real/one\n\xff\xfe\n/real/one\n# note\n/other\r\n").unwrap();
        assert_eq!(read(&file), paths(&["/real/one", "/other"]));
        fs::write(&file, b"").unwrap();
        assert!(read(&file).is_empty());
    }

    #[test]
    fn only_a_folder_that_is_still_a_repository_is_worth_opening() {
        let folder = folder("usable");
        let (plain, repo, linked, gone) = (folder.join("plain"), folder.join("repo"), folder.join("linked"), folder.join("gone"));
        fs::create_dir_all(&plain).unwrap();
        fs::create_dir_all(repo.join(".git")).unwrap();
        fs::create_dir_all(&linked).unwrap();
        fs::write(linked.join(".git"), "gitdir: /elsewhere\n").unwrap();
        assert_eq!(usable(vec![plain, repo.clone(), gone, linked.clone()]), vec![repo, linked]);
    }

    #[test]
    fn the_session_adds_and_removes_through_the_file_and_leaves_what_it_did_not_write() {
        let folder = folder("session");
        let file = folder.join("session");
        fs::write(&file, "/earlier\n").unwrap();
        let session = Session::at(file.clone());
        session.remember(Path::new("/one"));
        session.remember(Path::new("/two"));
        session.remember(Path::new("/one"));
        session.forget(Path::new("/one"));
        session.forget(Path::new("/never-there"));
        assert_eq!(read(&file), paths(&["/earlier", "/two"]));
    }

    #[test]
    fn a_repository_that_is_gone_is_left_out_of_the_restore_and_out_of_the_file() {
        let folder = folder("gone");
        let (here, gone) = (folder.join("here"), folder.join("gone"));
        fs::create_dir_all(here.join(".git")).unwrap();
        let file = folder.join("state").join("session");
        write(&file, &[gone.clone(), here.clone()]).unwrap();
        let session = Session::at(file.clone());
        assert_eq!(session.saved(), vec![here.clone()]);
        assert_eq!(read(&file), vec![here], "the stale line is gone from the file");
    }

    #[test]
    fn a_folder_that_cannot_be_written_costs_nothing_but_the_restore() {
        let folder = folder("readonly");
        // A file where the state folder should be: the folder cannot be made.
        let blocker = folder.join("blocker");
        fs::write(&blocker, "x").unwrap();
        let session = Session::at(blocker.join("inside").join("session"));
        session.remember(Path::new("/one"));
        assert!(session.saved().is_empty());
    }
}
