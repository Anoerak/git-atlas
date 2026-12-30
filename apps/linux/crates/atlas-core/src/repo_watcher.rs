// Port of repo-watcher.swift on inotify: calls `on_change` once after a repository has been quiet for the debounce period
// following a change to its work tree or to the files in .git that hold its state. One `git commit` makes dozens of events and a
// branch switch thousands, and git reading its own state must not count (reads run with GIT_OPTIONAL_LOCKS=0, and opening or
// reading a file is not a change).
//
// inotify has no recursion, so every folder that matters has a watch of its own (see `watch_dirs`): the work tree without the
// folders git ignores, .git itself without its objects, and the refs below it. The watches stay inside a limit.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use notify::event::ModifyKind;
use notify::{Config, EventKind, RecommendedWatcher, Watcher};

use crate::git::Git;
use crate::watch_dirs::{Dirs, subfolders};
use crate::watch_error::WatchError;
use crate::watch_filter::is_relevant_change;
use crate::watch_ignore::{ignored_dirs, is_ignored};
use crate::watch_layout::Layout;

pub const DEFAULT_DEBOUNCE: Duration = Duration::from_millis(200);
/// Folders watched at most. The system has a limit of its own, shared with every program, and this keeps one repository from using it up.
pub const DEFAULT_LIMIT: usize = 20_000;

enum Msg {
    Event(notify::Result<notify::Event>),
    Stop,
}

#[derive(Default)]
struct Info {
    directories: AtomicUsize,
    incomplete: AtomicBool,
}

/// Stops when dropped. Do not drop it from inside the callback: dropping waits for the callback to return.
pub struct RepoWatcher {
    stop: Sender<Msg>,
    worker: Option<JoinHandle<()>>,
    info: Arc<Info>,
}

impl RepoWatcher {
    /// Starts watching the repository that holds the folder of `git`. The watches are in place when this returns.
    pub fn start(git: &Git, on_change: impl Fn() + Send + 'static) -> Result<RepoWatcher, WatchError> {
        Self::start_with(git, DEFAULT_DEBOUNCE, DEFAULT_LIMIT, on_change)
    }

    pub fn start_with(
        git: &Git,
        debounce: Duration,
        limit: usize,
        on_change: impl Fn() + Send + 'static,
    ) -> Result<RepoWatcher, WatchError> {
        let layout = Layout::read(git)?;
        let git = git.at(&layout.work);
        let (tx, rx) = mpsc::channel();
        let sender = tx.clone();
        let watcher = RecommendedWatcher::new(move |event| drop(sender.send(Msg::Event(event))), Config::default())?;
        let info = Arc::new(Info::default());
        let mut worker = Worker {
            git,
            layout,
            watcher,
            dirs: Dirs::new(limit),
            debounce,
            info: info.clone(),
            on_change: Box::new(on_change),
        };
        worker.register_all();
        let handle = thread::Builder::new()
            .name("repo-watcher".into())
            .spawn(move || worker.run(rx))
            .map_err(|error| WatchError(error.to_string()))?;
        Ok(RepoWatcher { stop: tx, worker: Some(handle), info })
    }

    /// How many folders have a watch.
    pub fn directories(&self) -> usize {
        self.info.directories.load(Ordering::Relaxed)
    }

    /// Some folder could not be watched, so changes in it will not be seen: the limit was reached.
    pub fn incomplete(&self) -> bool {
        self.info.incomplete.load(Ordering::Relaxed)
    }
}

impl Drop for RepoWatcher {
    fn drop(&mut self) {
        let _ = self.stop.send(Msg::Stop);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

// A queue that overflowed or a watch that failed: something may have changed that was not reported.
fn reports_loss(event: &notify::Result<notify::Event>) -> bool {
    event.as_ref().map_or(true, notify::Event::need_rescan)
}

struct Worker {
    git: Git,
    layout: Layout,
    watcher: RecommendedWatcher,
    dirs: Dirs,
    debounce: Duration,
    info: Arc<Info>,
    on_change: Box<dyn Fn() + Send>,
}

impl Worker {
    fn publish(&self) {
        self.info.directories.store(self.dirs.len(), Ordering::Relaxed);
        self.info.incomplete.store(self.dirs.incomplete(), Ordering::Relaxed);
    }

    fn register_all(&mut self) {
        let git_dirs: Vec<PathBuf> = self.layout.git_dirs().into_iter().map(Path::to_path_buf).collect();
        for dir in &git_dirs {
            self.dirs.add(&mut self.watcher, dir);
            self.dirs.add_all(&mut self.watcher, &dir.join("refs"));
            for name in ["rebase-merge", "rebase-apply"] {
                if dir.join(name).is_dir() {
                    self.dirs.add(&mut self.watcher, &dir.join(name));
                }
            }
        }
        self.register_work_tree();
        self.publish();
    }

    // Safe to repeat: folders that have a watch are left alone.
    fn register_work_tree(&mut self) {
        let skip = ignored_dirs(&self.git, &self.layout.work, None).unwrap_or_default();
        self.dirs.add_tree(&mut self.watcher, &self.layout.work.clone(), &skip);
    }

    fn within_git_dir(&self, path: &Path) -> bool {
        self.layout.git_dirs().iter().any(|dir| path.starts_with(dir))
    }

    // A folder appeared (created, or moved in): watch it unless it is a git folder nobody reads or an ignored one.
    // True when the folder is ignored, which is no change of the repository.
    fn folder_appeared(&mut self, path: &Path) -> bool {
        if self.within_git_dir(path) {
            let state = self.layout.git_dirs().iter().filter_map(|dir| path.strip_prefix(dir).ok()).any(|inside| {
                let mut parts = inside.components().map(|part| part.as_os_str());
                match (parts.next(), parts.next()) {
                    (Some(first), _) if first == "refs" => true,
                    (Some(first), None) => first == "rebase-merge" || first == "rebase-apply",
                    _ => false,
                }
            });
            if state {
                self.dirs.add_all(&mut self.watcher, path);
            }
            return false;
        }
        if path.components().any(|part| part.as_os_str() == ".git") || !path.starts_with(&self.layout.work) {
            return false;
        }
        if is_ignored(&self.git, path) {
            return true;
        }
        let inner = if subfolders(path).next().is_some() {
            ignored_dirs(&self.git, &self.layout.work, Some(path))
        } else {
            None
        };
        self.dirs.add_tree(&mut self.watcher, path, &inner.unwrap_or_default());
        false
    }

    // True when the event says the repository changed.
    fn handle(&mut self, event: notify::Result<notify::Event>) -> bool {
        if reports_loss(&event) {
            return true;
        }
        let Ok(event) = event else { return false };
        let kind = event.kind;
        if matches!(kind, EventKind::Access(_)) {
            return false;
        }
        let appears = matches!(kind, EventKind::Create(_) | EventKind::Modify(ModifyKind::Name(_)));
        let leaves = matches!(kind, EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_)));
        let mut changed = false;
        let mut rescan = false;
        for path in &event.paths {
            let mut ignored = false;
            if appears && path.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
                ignored = self.folder_appeared(path);
            }
            if leaves && path.symlink_metadata().is_err() {
                self.dirs.forget(path);
            }
            let name = path.file_name().and_then(|name| name.to_str());
            rescan |= name == Some(".gitignore") || path.ends_with("info/exclude");
            changed |= !ignored && is_relevant_change(path, &self.layout.git_dirs());
        }
        // The rules for what is ignored changed: folders may now matter that did not.
        if rescan {
            self.dirs.forget_incomplete();
            self.register_work_tree();
            changed = true;
        }
        self.publish();
        changed
    }

    fn run(mut self, rx: mpsc::Receiver<Msg>) {
        let mut due: Option<Instant> = None;
        loop {
            let received = match due {
                Some(at) => rx.recv_timeout(at.saturating_duration_since(Instant::now())),
                None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match received {
                Ok(Msg::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(Msg::Event(event)) => {
                    if self.handle(event) {
                        due = Some(Instant::now() + self.debounce);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    due = None;
                    (self.on_change)();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::Flag;

    #[test]
    fn an_overflow_or_an_error_counts_as_a_change_and_an_ordinary_event_does_not() {
        let overflow = notify::Event::new(EventKind::Other).set_flag(Flag::Rescan);
        assert!(reports_loss(&Ok(overflow)));
        assert!(reports_loss(&Err(notify::Error::generic("the queue overflowed"))));
        assert!(!reports_loss(&Ok(notify::Event::new(EventKind::Other))));
    }
}
