//! The live activities the app holds for the shell widget (L4 step 4.4): the pushes found in the process list and the toasts of a
//! review asked or a pull request merged. The operations and the checks still running are made by the feed from the repositories and
//! the pulls, so nothing of them is kept here.

mod procs;

use std::cell::{Cell, RefCell};
use std::path::Path;

use atlas_github::activity::{Activity, Kind};
use atlas_github::activity_build::{merged_activity, push_activity, review_requested_activity};
use atlas_github::notice_events::NoticeEvent;
use atlas_github::push_process::PushProcess;
use gtk::{gio, glib};

use crate::{feed, live, pulls, settings};

const POLL_SECONDS: u32 = 2;

#[derive(Default)]
struct Held {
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

/// What is held and has not ended: the pushes, then the toasts.
pub fn held() -> Vec<Activity> {
    HELD.with(|held| {
        let now = now_ms();
        held.toasts.borrow_mut().retain(|toast| toast.until_ms.is_none_or(|until| until > now));
        held.pushes.borrow().iter().chain(held.toasts.borrow().iter()).cloned().collect()
    })
}

/// A toast for what happened: shown for a few seconds, and only for the kinds the user wants.
pub fn from_event(event: &NoticeEvent) {
    let now = now_ms();
    let toast = match event {
        NoticeEvent::Merged(detail) => merged_activity(detail),
        NoticeEvent::ReviewRequested(pr) => review_requested_activity(pr),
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
    glib::timeout_add_seconds_local_once(seconds + 1, feed::poke);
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
            .find(|repo| directory == repo.path || directory.strip_prefix(repo.path).is_some_and(|rest| rest.starts_with('/')))
            .map(|repo| (repo.name.to_string(), repo.path.to_string(), repo.status.and_then(|status| status.branch.clone())))
    })
}

fn activity_of(process: &PushProcess, now: i64) -> Activity {
    let found = process.directory.as_deref().and_then(repository_of);
    let fallback = process.directory.as_deref().and_then(|directory| Path::new(directory).file_name()).map(|name| name.to_string_lossy().into_owned());
    match found {
        Some((name, path, branch)) => push_activity(process, &name, Some(&path), branch.as_deref(), now),
        None => push_activity(process, fallback.as_deref().unwrap_or("git"), None, None, now),
    }
}

fn poll() {
    let wanted = settings::shared().shown_kinds().contains(&Kind::Push);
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
            let items: Vec<Activity> = found.iter().map(|process| activity_of(process, now)).collect();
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
                pulls::shared().refresh();
            }
        });
    });
}
