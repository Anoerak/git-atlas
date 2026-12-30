//! Opening a pull request from a branch: what is read from the repository, what the host says the repository offers, then the form.
//! The branch has to be on the remote already; Push is the button of the header, and this says so when it is not.

use std::rc::Rc;

use atlas_core::Git;
use atlas_github::GitHubError;
use atlas_github::pull_start::base_choices;
use atlas_github::pull_start_read::{commits_ahead, read_start_facts};
use atlas_github::repo_choices::fetch_repo_choices;
use gtk::{gio, glib};

use super::Live;
use super::open_pull_form::{Setup, open};
use crate::github;
use crate::i18n::{tr, tr_f};

/// `branch` is the one to open it from, or the branch that is checked out.
pub(super) fn start(live: &Rc<Live>, branch: Option<String>) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let Some(branch) = branch.or_else(|| live.shown.borrow().0.graph.head_name.clone()) else {
            return live.ui.toast(&tr("Check out a branch first: a pull request is opened from one."));
        };
        let service = atlas_github::hosts::service();
        let Some(link) = github::session().link() else {
            return live.ui.toast(&tr_f!("Sign in to {service} first.", service = service));
        };
        let (root, cancel, name, host) =
            (live.root.clone(), live.cancel.clone(), branch.clone(), link.host().to_string());
        let facts = match gio::spawn_blocking(move || {
            read_start_facts(&Git::new(&root).with_cancel(cancel), &root, &name, &host)
        })
        .await
        {
            Ok(Ok(facts)) => facts,
            Ok(Err(text)) => return live.ui.toast(&text),
            Err(_) => return live.ui.toast(&tr("Reading the branch stopped unexpectedly.")),
        };
        if !facts.pushed {
            return live.ui.toast(&tr_f!(
                "{branch} is not on {remote} yet. Push it first, then open the pull request.",
                branch = branch,
                remote = facts.remote
            ));
        }
        let repo = facts.repo.clone();
        let offered = match gio::spawn_blocking(move || {
            link.client().and_then(|client| fetch_repo_choices(&client, &repo))
        })
        .await
        {
            Ok(Ok(Some(choices))) => choices,
            Ok(Ok(None)) => {
                return live.ui.toast(&tr_f!(
                    "{service} did not answer for {repo}.",
                    service = service,
                    repo = facts.repo
                ));
            }
            Ok(Err(GitHubError::Rejected)) => {
                github::session().reject();
                return live.ui.toast(&GitHubError::Rejected.message());
            }
            Ok(Err(error)) => return live.ui.toast(&error.message()),
            Err(_) => return live.ui.toast(&tr("Asking for the repository stopped unexpectedly.")),
        };
        let bases = base_choices(&offered.default_branch, &facts.remote_branches, &facts.head);
        let Some(first) = bases.first().cloned() else {
            return live
                .ui
                .toast(&tr_f!("{remote} has no other branch to open a pull request into.", remote = facts.remote));
        };
        let (root, cancel, remote, name) =
            (live.root.clone(), live.cancel.clone(), facts.remote.clone(), branch.clone());
        let ahead =
            gio::spawn_blocking(move || commits_ahead(&Git::new(root).with_cancel(cancel), &remote, &first, &name))
                .await
                .unwrap_or(2);
        if !live.cancel.is_cancelled() {
            open(&live, Setup { branch, facts, choices: offered, bases, ahead });
        }
    });
}
