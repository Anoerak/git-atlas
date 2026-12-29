//! The notices (L4 step 4.3): a banner for what happens while nobody is looking at the app. The trackers and the texts are in
//! `atlas-github`; this feeds them from the pull request model and from the status of each open repository, hands the notice to GLib
//! (the shell's daemon shows it, with its buttons) and routes a click back into the running app.

pub(crate) mod quiet;
pub(crate) mod route;
mod send;

use std::cell::RefCell;
use std::path::Path;

use adw::prelude::*;
use atlas_core::status::ParsedStatus;
use atlas_github::GitHubError;
use atlas_github::fetch_pull_detail::fetch_pull_request_detail;
use atlas_github::notice_events::{NoticeEvent, OperationTracker, PullTracker, watched};
use atlas_github::notice_plan::{Target, plan_for, should_present};
use atlas_github::pull_detail::{Lifecycle, PullRequestDetail};
use atlas_github::pull_request::PullRequest;
use gtk::{gio, glib};

use crate::github::{self, State};
use crate::open::Ctx;
use crate::{activities, pulls, settings};

#[derive(Default)]
struct Notices {
    ctx: RefCell<Option<Ctx>>,
    pulls: RefCell<PullTracker>,
    operations: RefCell<OperationTracker>,
}

thread_local! {
    static NOTICES: Notices = Notices::default();
}

/// Starts following the pull requests and registers the action a click on a notice runs.
pub fn start(ctx: &Ctx) {
    NOTICES.with(|notices| notices.ctx.replace(Some(ctx.clone())));
    let action = gio::SimpleAction::new("notice", Some(glib::VariantTy::STRING));
    action.connect_activate({
        let ctx = ctx.clone();
        move |_, target| {
            if let Some(target) = target.and_then(|text| text.str().and_then(Target::decode)) {
                route::go(&ctx, &target);
            }
        }
    });
    ctx.app.add_action(&action);
    pulls::shared().connect(pulls_loaded);
    // Another account's lists are not news: the next load only remembers.
    github::session().connect(|state| {
        if matches!(state, State::SignedOut(_)) {
            NOTICES.with(|notices| notices.pulls.borrow_mut().reset());
        }
    });
}

/// A repository was read: a merge, rebase, cherry-pick or revert that has stopped on a conflict is a notice.
pub fn status_read(name: &str, root: &Path, status: &ParsedStatus) {
    let event = NOTICES.with(|notices| notices.operations.borrow_mut().update(name, &root.to_string_lossy(), status));
    if let Some(event) = event {
        announce(&event);
    }
}

fn pulls_loaded() {
    let Some(sections) = pulls::shared().sections() else { return };
    let (mine, review) = watched(&sections);
    let changes = NOTICES.with(|notices| notices.pulls.borrow_mut().update(&mine, &review));
    for event in &changes.events {
        announce(event);
    }
    for pr in changes.gone {
        look_up(pr);
    }
}

// A pull request of his that left the open list was merged or closed; one read says which. It does not go through the detail cache,
// whose last answer could be an old one.
fn look_up(pr: PullRequest) {
    let Some(link) = github::session().link() else { return };
    glib::spawn_future_local(async move {
        let job = gio::spawn_blocking(move || -> Result<Option<PullRequestDetail>, GitHubError> {
            fetch_pull_request_detail(&link.client()?, &pr.repo, pr.number)
        });
        match job.await {
            Ok(Ok(Some(detail)))
                if detail.lifecycle == Lifecycle::Merged && matches!(github::session().state(), State::SignedIn(_)) =>
            {
                announce(&NoticeEvent::Merged(detail))
            }
            Ok(Err(GitHubError::Rejected)) => github::session().reject(),
            _ => {}
        }
    });
}

/// Whether an event becomes a notification: only when they are on, and never for checks that passed, whose tick in the notch is all they
/// get.
fn delivers(event: &NoticeEvent, enabled: bool) -> bool {
    enabled && !matches!(event, NoticeEvent::ChecksPassed(_))
}

fn announce(event: &NoticeEvent) {
    // A quiet hour holds back the banner and the toast alike; the activities that are running stay in the widget.
    if quiet::is_quiet() {
        return;
    }
    // The toast of the widget does not depend on the banner: each has its own setting.
    activities::from_event(event);
    if !delivers(event, settings::shared().notifications()) {
        return;
    }
    let Some(ctx) = NOTICES.with(|notices| notices.ctx.borrow().clone()) else { return };
    let front = ctx.app.windows().iter().any(|window| window.is_active());
    if should_present(front) {
        send::deliver(&ctx.app, &plan_for(event));
    }
}

#[cfg(test)]
mod tests {
    use atlas_github::pull_request::{ChecksState, MergeableState, PullRequest, ReviewState};

    use super::*;

    fn pull() -> PullRequest {
        PullRequest {
            number: 7,
            title: "Title".into(),
            url: "https://github.com/o/r/pull/7".into(),
            repo: "o/r".into(),
            is_draft: false,
            created_at: "2026-12-15T10:00:00Z".into(),
            updated_at: "2026-12-15T10:00:00Z".into(),
            author: "mira".into(),
            author_is_bot: false,
            branch: "b".into(),
            is_cross_repository: false,
            labels: vec![],
            mergeable: MergeableState::Unknown,
            checks: ChecksState::Success,
            check_counts: None,
            review: ReviewState::None,
            has_pending_review_requests: false,
            author_avatar: None,
        }
    }

    #[test]
    fn checks_that_passed_are_never_a_notification_and_the_rest_follow_the_setting() {
        assert!(!delivers(&NoticeEvent::ChecksPassed(pull()), true), "the tick in the notch is all they get");
        assert!(delivers(&NoticeEvent::ChecksFailed(pull()), true));
        assert!(delivers(&NoticeEvent::ReviewRequested(pull()), true));
        assert!(!delivers(&NoticeEvent::ChecksFailed(pull()), false), "off is off");
    }
}
