//! The live activities the app holds for the shell widget (L4 step 4.4): the pushes, fetches and pulls found in the process list and the
//! toasts of a review asked, a pull request merged or checks passed. The operations and the checks still running are made by the feed from the repositories and
//! the pulls, so nothing of them is kept here.

mod procs;

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use atlas_github::activity::{Activity, Kind};
use atlas_github::activity_build::{
    checks_passed_activity, merged_activity, remote_activity, review_requested_activity,
};
use atlas_github::notice_events::NoticeEvent;
use atlas_github::remote_process::{RemoteProcess, Verb};
use gtk::{gio, glib};

use crate::{feed, live, pulls, settings};

const POLL_SECONDS: u32 = 2;

#[derive(Default)]
struct Held {
    /// The runs of the app's own, held from the moment git starts and not from the next look at the process list.
    runs: RefCell<Vec<Activity>>,
    pushes: RefCell<Vec<Activity>>,
    toasts: RefCell<Vec<Activity>>,
    reading: Cell<bool>,
}

thread_local! {
    static HELD: Held = Held::default();
}

fn now_ms() -> i64 {
    glib::real_time() / 1000
}

/// What is held and has not ended: the runs of the app, the pushes, fetches and pulls seen in the process list (a run of the app is
/// seen there too, under the same id: it is listed once), then the toasts.
pub fn held() -> Vec<Activity> {
    HELD.with(|held| {
        let now = now_ms();
        held.toasts.borrow_mut().retain(|toast| toast.until_ms.is_none_or(|until| until > now));
        let runs = held.runs.borrow();
        let seen = held
            .pushes
            .borrow()
            .iter()
            .filter(|seen| !runs.iter().any(|run| run.id == seen.id))
            .cloned()
            .collect::<Vec<_>>();
        runs.iter().cloned().chain(seen).chain(held.toasts.borrow().iter().cloned()).collect()
    })
}

/// A fetch, pull or push of the app's own begins in the repository at `root`: it shows at once.
pub fn run_started(root: &Path, name: &str, verb: Verb, branch: Option<&str>) {
    let directory = root.to_string_lossy().into_owned();
    let process =
        RemoteProcess { pid: 0, verb, seconds: 0, remote: None, branch: None, directory: Some(directory.clone()) };
    let run = remote_activity(&process, name, Some(&directory), branch, now_ms());
    HELD.with(|held| {
        let mut runs = held.runs.borrow_mut();
        runs.retain(|old| old.repo_path != run.repo_path);
        runs.push(run);
    });
    feed::poke();
}

/// The run in the repository at `root` has ended, or waits for an answer: git is not running.
pub fn run_ended(root: &Path) {
    let directory = root.to_string_lossy();
    let removed = HELD.with(|held| {
        let mut runs = held.runs.borrow_mut();
        let before = runs.len();
        runs.retain(|old| old.repo_path.as_deref() != Some(directory.as_ref()));
        runs.len() != before
    });
    if removed {
        feed::poke();
    }
}

/// A toast for what happened: shown for a few seconds, and only for the kinds the user wants.
pub fn from_event(event: &NoticeEvent) {
    let now = now_ms();
    let toast = match event {
        NoticeEvent::Merged(detail) => merged_activity(detail),
        NoticeEvent::ReviewRequested(pr) => review_requested_activity(pr),
        NoticeEvent::ChecksPassed(pr) => checks_passed_activity(pr),
        _ => return,
    };
    if !settings::shared().shown_kinds().contains(&toast.kind) {
        return;
    }
    let seconds = toast.lasts.unwrap_or(6);
    let toast = toast.expiring(now);
    HELD.with(|held| {
        let mut toasts = held.toasts.borrow_mut();
        toasts.retain(|old| old.id != toast.id);
        toasts.push(toast);
    });
    feed::poke();
    // The feed drops it when it has ended, but only a write says so: one is asked for just after.
    glib::timeout_add_local_once(Duration::from_millis(u64::from(seconds) * 1000 + 150), feed::poke);
}

pub fn start() {
    glib::timeout_add_seconds_local(POLL_SECONDS, || {
        poll();
        glib::ControlFlow::Continue
    });
    // A change of what is shown is a change of the feed.
    let settings = settings::shared();
    settings.connect_activities_notify(|_| feed::poke());
    settings.connect_activity_kinds_notify(|_| feed::poke());
}

// The folder a push runs in belongs to a repository with a window when it is that folder or one inside it.
fn repository_of(directory: &str) -> Option<(String, String, Option<String>)> {
    live::with_repos(|repos| {
        repos
            .iter()
            .find(|repo| {
                directory == repo.path || directory.strip_prefix(repo.path).is_some_and(|rest| rest.starts_with('/'))
            })
            .map(|repo| {
                (repo.name.to_string(), repo.path.to_string(), repo.status.and_then(|status| status.branch.clone()))
            })
    })
}

fn activity_of(process: &RemoteProcess, now: i64) -> Activity {
    let found = process.directory.as_deref().and_then(repository_of);
    let fallback = process
        .directory
        .as_deref()
        .and_then(|directory| Path::new(directory).file_name())
        .map(|name| name.to_string_lossy().into_owned());
    match found {
        Some((name, path, branch)) => remote_activity(process, &name, Some(&path), branch.as_deref(), now),
        None => remote_activity(process, fallback.as_deref().unwrap_or("git"), None, None, now),
    }
}

fn poll() {
    let shown = settings::shared().shown_kinds();
    let wanted = shown.contains(&Kind::Push) || shown.contains(&Kind::Sync);
    HELD.with(|held| {
        if !wanted {
            // Switched off: what was held goes, once.
            if !held.pushes.take().is_empty() {
                feed::poke();
            }
            return;
        }
        if held.reading.replace(true) {
            return;
        }
        glib::spawn_future_local(async {
            let found = gio::spawn_blocking(procs::read).await.unwrap_or_default();
            let now = now_ms();
            let shown = settings::shared().shown_kinds();
            let mut seen = HashSet::new();
            // A pull and the fetch it started share an id; the list has the pull first.
            let items: Vec<Activity> = found
                .iter()
                .map(|process| activity_of(process, now))
                .filter(|activity| shown.contains(&activity.kind) && seen.insert(activity.id.clone()))
                .collect();
            let finished = HELD.with(|held| {
                held.reading.set(false);
                let finished = held.pushes.borrow().iter().any(|old| !items.iter().any(|new| new.id == old.id));
                let changed = *held.pushes.borrow() != items;
                if changed {
                    held.pushes.replace(items);
                }
                (changed, finished)
            });
            if finished.0 {
                feed::poke();
            }
            // A push that has ended is usually followed by checks: the pull requests are asked for now rather than at the next beat.
            if finished.1 {
                pulls::shared().pushed();
            }
        });
    });
}
