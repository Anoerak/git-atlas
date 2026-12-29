//! One write to a pull request, run off the main thread, with what came of it said in the panel. One at a time: a second one while
//! the first is on its way is refused, so a double click cannot post twice.

use std::cell::Cell;
use std::rc::Rc;

use atlas_github::{Client, GitHubError};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::github;
use crate::i18n::{tr, tr_f};

#[derive(Clone)]
pub struct Writes {
    repo: Rc<str>,
    number: i64,
    anchor: gtk::Widget,
    status: gtk::Label,
    busy: Rc<Cell<bool>>,
    reload: Rc<dyn Fn()>,
}

impl Writes {
    pub fn new(
        repo: &str,
        number: i64,
        anchor: gtk::Widget,
        status: gtk::Label,
        busy: Rc<Cell<bool>>,
        reload: Rc<dyn Fn()>,
    ) -> Self {
        Self { repo: repo.into(), number, anchor, status, busy, reload }
    }

    pub fn repo(&self) -> &str {
        &self.repo
    }

    pub fn number(&self) -> i64 {
        self.number
    }

    /// The widget the dialogs open over.
    pub fn anchor(&self) -> &gtk::Widget {
        &self.anchor
    }

    /// The line under the panel's bar. Empty text hides it.
    pub fn say(&self, text: &str, failed: bool) {
        self.status.set_text(text);
        self.status.set_visible(!text.is_empty());
        self.status.remove_css_class("tone-failing");
        self.status.remove_css_class("convo-dim");
        self.status.add_css_class(if failed { "tone-failing" } else { "convo-dim" });
    }

    /// Reads something for a dialog on a worker with the signed-in client. Nothing is said in the panel and the page is not read again;
    /// a failure comes back as the sentence to show.
    pub fn read<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Client, &str, i64) -> Result<T, GitHubError> + Send + 'static,
        done: impl FnOnce(Result<T, String>) + 'static,
    ) {
        let Some(link) = github::session().link() else {
            return done(Err(tr_f!("Sign in to {service} first.", service = atlas_github::hosts::service())));
        };
        let (repo, number) = (self.repo.to_string(), self.number);
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(move || link.client().and_then(|client| job(&client, &repo, number)))
                .await
                .unwrap_or_else(|_| Err(GitHubError::Api(tr("The read stopped unexpectedly."))));
            match result {
                Ok(value) => done(Ok(value)),
                Err(GitHubError::Rejected) => {
                    github::session().reject();
                    done(Err(GitHubError::Rejected.message()));
                }
                Err(error) => done(Err(error.message())),
            }
        });
    }

    /// Runs `job` on a worker with the signed-in client, then reads the pull request again. `done` gets Ok, or the sentence to show.
    pub fn run(
        &self,
        doing: &str,
        job: impl FnOnce(&Client, &str, i64) -> Result<(), GitHubError> + Send + 'static,
        done: impl FnOnce(Result<(), String>) + 'static,
    ) {
        let doing = &tr(doing);
        if self.busy.get() {
            return done(Err("Wait for the last change to finish.".into()));
        }
        let Some(link) = github::session().link() else {
            let text = tr_f!("Sign in to {service} first.", service = atlas_github::hosts::service());
            self.say(&text, true);
            return done(Err(text));
        };
        self.busy.set(true);
        self.say(&format!("{doing}…"), false);
        let (this, repo, number) = (self.clone(), self.repo.to_string(), self.number);
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(move || link.client().and_then(|client| job(&client, &repo, number)))
                .await
                .unwrap_or_else(|_| Err(GitHubError::Api("The change stopped unexpectedly.".into())));
            this.busy.set(false);
            match result {
                Ok(()) => {
                    this.say("", false);
                    (this.reload)();
                    done(Ok(()));
                }
                Err(GitHubError::Rejected) => {
                    this.say("", false);
                    github::session().reject();
                    done(Err(GitHubError::Rejected.message()));
                }
                Err(error) => {
                    this.say(&error.message(), true);
                    done(Err(error.message()));
                }
            }
        });
    }
}
