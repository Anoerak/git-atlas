//! The repositories that are open, kept in the state folder so that the next start opens them again.
//! The file holds one absolute path per line, a window to a block: a blank line starts the next window, and a path with a star in
//! front of it is the one the window showed. A file from before a window held several repositories has no blank lines and is one
//! window. Every change to what is open writes the file again; closing a window takes its block out while another window is open,
//! and the last window, or quitting, leaves the file as it is.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

use adw::prelude::*;
use gtk::glib;

/// The repositories of one window, in the order of its list, and the one that was shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Group {
    pub paths: Vec<PathBuf>,
    pub selected: Option<PathBuf>,
}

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

/// Whether closing a window takes its repositories out of the file: not when the whole app is being quit, and not for the last one.
pub fn should_forget(quitting: bool, other_windows: usize) -> bool {
    !quitting && other_windows > 0
}

/// What the file says, without any check that it is still there. A line that is not an absolute path is not ours and is dropped, and
/// a repository is in one window only: the first one that names it.
fn read(file: &Path) -> Vec<Group> {
    let Ok(bytes) = fs::read(file) else { return Vec::new() };
    let text = String::from_utf8_lossy(&bytes);
    let mut groups = Vec::new();
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut current = Group::default();
    let close = |current: &mut Group, groups: &mut Vec<Group>| {
        let done = std::mem::take(current);
        if !done.paths.is_empty() {
            groups.push(done);
        }
    };
    for line in text.lines().map(str::trim_end) {
        if line.trim().is_empty() {
            close(&mut current, &mut groups);
            continue;
        }
        let (star, path) = match line.strip_prefix('*') {
            Some(rest) => (true, rest),
            None => (false, line),
        };
        if !path.starts_with('/') {
            continue;
        }
        let path = PathBuf::from(path);
        if seen.contains(&path) {
            continue;
        }
        seen.push(path.clone());
        if star {
            current.selected = Some(path.clone());
        }
        current.paths.push(path);
    }
    close(&mut current, &mut groups);
    groups
}

/// A path with a line break in it cannot be told apart from two lines, so it is not kept.
fn write(file: &Path, groups: &[Group]) -> std::io::Result<()> {
    let mut blocks = Vec::new();
    for group in groups {
        let mut block = String::new();
        for path in group.paths.iter().filter_map(|path| path.to_str()).filter(|path| !path.contains(['\n', '\r'])) {
            if group.selected.as_deref().and_then(Path::to_str) == Some(path) {
                block.push('*');
            }
            block.push_str(path);
            block.push('\n');
        }
        if !block.is_empty() {
            blocks.push(block);
        }
    }
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    // Written beside the file and renamed over it, so that a start never reads half a list.
    let partial = file.with_extension("partial");
    fs::write(&partial, blocks.join("\n"))?;
    fs::rename(&partial, file)
}

/// What is worth opening: still there as a repository (a folder or a linked worktree has a `.git`). The one that was shown is kept
/// only while it is still in the list.
fn usable(groups: Vec<Group>) -> Vec<Group> {
    groups
        .into_iter()
        .map(|group| {
            let paths: Vec<PathBuf> = group.paths.into_iter().filter(|path| path.join(".git").exists()).collect();
            let selected = group.selected.filter(|selected| paths.contains(selected));
            Group { paths, selected }
        })
        .filter(|group| !group.paths.is_empty())
        .collect()
}

fn count(groups: &[Group]) -> usize {
    groups.iter().map(|group| group.paths.len()).sum()
}

impl Session {
    pub fn new() -> Self {
        Self::at(state_file())
    }

    pub fn at(file: PathBuf) -> Self {
        Session { file, quitting: Cell::new(false) }
    }

    /// The windows to open again at start. A repository that is gone is dropped from the file too, so the list does not grow for ever.
    pub fn saved(&self) -> Vec<Group> {
        let listed = read(&self.file);
        let found = usable(listed.clone());
        if count(&found) != count(&listed) {
            let _ = write(&self.file, &found);
        }
        found
    }

    /// Writes what is open now. The list is a convenience: a folder that cannot be written costs the restore and nothing else.
    pub fn save(&self, groups: &[Group]) {
        let _ = write(&self.file, groups);
    }

    pub fn quitting(&self) -> bool {
        self.quitting.get()
    }

    /// Closes every window and keeps the file as it is, so that the next start brings them all back. The app ends even when something
    /// holds it, such as the setting to keep running.
    pub fn quit(&self, app: &adw::Application) {
        self.quitting.set(true);
        for window in app.windows() {
            window.close();
        }
        app.quit();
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

    fn group(names: &[&str], selected: Option<&str>) -> Group {
        Group { paths: paths(names), selected: selected.map(PathBuf::from) }
    }

    #[test]
    fn closing_takes_a_window_out_only_while_another_is_open_and_never_when_quitting() {
        assert!(should_forget(false, 1));
        assert!(should_forget(false, 3));
        assert!(!should_forget(false, 0), "the last one stays");
        assert!(!should_forget(true, 3), "quitting keeps them all");
        assert!(!should_forget(true, 0));
    }

    #[test]
    fn windows_with_their_repositories_and_the_one_shown_survive_a_write() {
        let folder = folder("round");
        let file = folder.join("state").join("session");
        let groups = vec![
            group(
                &["/home/s/My Projects/a b", "/home/s/anørak/dépôt", "/tmp/#1;two\\three"],
                Some("/home/s/anørak/dépôt"),
            ),
            group(&["/srv/other"], None),
        ];
        write(&file, &groups).unwrap();
        assert_eq!(read(&file), groups);
        assert!(!file.with_extension("partial").exists(), "the partial file is renamed away");
        write(&file, &[]).unwrap();
        assert!(read(&file).is_empty());
    }

    #[test]
    fn the_file_is_blocks_separated_by_a_blank_line_with_a_star_on_the_one_shown() {
        let folder = folder("shape");
        let file = folder.join("session");
        write(&file, &[group(&["/a", "/b"], Some("/b")), group(&["/c"], None)]).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "/a\n*/b\n\n/c\n");
    }

    #[test]
    fn a_file_from_before_windows_held_several_repositories_is_one_window() {
        let folder = folder("old");
        let file = folder.join("session");
        fs::write(&file, "/one\n/two\n/three\n").unwrap();
        assert_eq!(read(&file), vec![group(&["/one", "/two", "/three"], None)]);
    }

    #[test]
    fn a_path_with_a_line_break_is_not_kept_and_does_not_split_into_two() {
        let folder = folder("lines");
        let file = folder.join("session");
        write(&file, &[group(&["/ok", "/two\nlines", "/also ok"], Some("/two\nlines"))]).unwrap();
        assert_eq!(read(&file), vec![group(&["/ok", "/also ok"], None)]);
    }

    #[test]
    fn a_missing_or_damaged_file_gives_nothing_or_only_the_absolute_lines() {
        let folder = folder("damaged");
        assert!(read(&folder.join("none")).is_empty());
        let file = folder.join("session");
        fs::write(&file, b"relative/path\n\n  \n/real/one\n\xff\xfe\n# note\n*relative\n/other\r\n").unwrap();
        assert_eq!(read(&file), vec![group(&["/real/one", "/other"], None)]);
        fs::write(&file, b"").unwrap();
        assert!(read(&file).is_empty());
        fs::write(&file, b"\n\n\n").unwrap();
        assert!(read(&file).is_empty(), "blank lines alone make no window");
    }

    #[test]
    fn a_repository_named_twice_stays_in_the_first_window_and_an_emptied_window_is_dropped() {
        let folder = folder("twice");
        let file = folder.join("session");
        fs::write(&file, "/a\n\n/a\n\n*/b\n/a\n").unwrap();
        assert_eq!(read(&file), vec![group(&["/a"], None), group(&["/b"], Some("/b"))]);
    }

    #[test]
    fn only_a_folder_that_is_still_a_repository_is_worth_opening_and_the_shown_one_must_be_among_them() {
        let folder = folder("usable");
        let (plain, repo, linked, gone) =
            (folder.join("plain"), folder.join("repo"), folder.join("linked"), folder.join("gone"));
        fs::create_dir_all(&plain).unwrap();
        fs::create_dir_all(repo.join(".git")).unwrap();
        fs::create_dir_all(&linked).unwrap();
        fs::write(linked.join(".git"), "gitdir: /elsewhere\n").unwrap();
        let groups = vec![
            Group {
                paths: vec![plain.clone(), repo.clone(), gone.clone(), linked.clone()],
                selected: Some(gone.clone()),
            },
            Group { paths: vec![plain, gone], selected: None },
        ];
        assert_eq!(usable(groups), vec![Group { paths: vec![repo, linked], selected: None }]);
    }

    #[test]
    fn a_repository_that_is_gone_is_left_out_of_the_restore_and_out_of_the_file() {
        let folder = folder("gone");
        let (here, gone) = (folder.join("here"), folder.join("gone"));
        fs::create_dir_all(here.join(".git")).unwrap();
        let file = folder.join("state").join("session");
        write(&file, &[Group { paths: vec![gone, here.clone()], selected: Some(here.clone()) }]).unwrap();
        let session = Session::at(file.clone());
        let expected = vec![Group { paths: vec![here.clone()], selected: Some(here.clone()) }];
        assert_eq!(session.saved(), expected);
        assert_eq!(read(&file), expected, "the stale line is gone from the file");
    }

    #[test]
    fn a_save_replaces_the_file_with_what_is_open() {
        let folder = folder("save");
        let file = folder.join("session");
        fs::write(&file, "/earlier\n").unwrap();
        let session = Session::at(file.clone());
        session.save(&[group(&["/one", "/two"], Some("/two")), group(&["/three"], None)]);
        assert_eq!(read(&file), vec![group(&["/one", "/two"], Some("/two")), group(&["/three"], None)]);
        session.save(&[]);
        assert!(read(&file).is_empty());
    }

    #[test]
    fn a_folder_that_cannot_be_written_costs_nothing_but_the_restore() {
        let folder = folder("readonly");
        // A file where the state folder should be: the folder cannot be made.
        let blocker = folder.join("blocker");
        fs::write(&blocker, "x").unwrap();
        let session = Session::at(blocker.join("inside").join("session"));
        session.save(&[group(&["/one"], None)]);
        assert!(session.saved().is_empty());
    }
}
