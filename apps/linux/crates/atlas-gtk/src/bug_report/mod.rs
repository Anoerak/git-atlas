//! "Report a Bug…" in the main menu: a dialog with the text of the report, which holds the facts of the system and nothing of the
//! person's repositories or token, and two ways to send it: open the same report on GitHub in the browser, or make the issue with the
//! account that is signed in. What is in the text box is exactly what is sent.

pub(crate) mod system;

use adw::prelude::*;
use atlas_github::bug_report::{
    CreatedIssue, WRITE_AT, blank_issue_page, create_issue, is_written, new_issue_page, skeleton,
};
use atlas_github::{GitHubError, bug_report::System};
use gtk::{gio, glib};

use crate::conversation::form::{Form, caption, text_area, text_of};
use crate::github;
use crate::i18n::{n_, tr, tr_f};

/// The repository of Git Atlas is on github.com, whatever host the account in the window is on.
const WEB: &str = "https://github.com";

pub fn register(app: &adw::Application) {
    let report = gio::ActionEntry::builder("report-bug").activate(|app: &adw::Application, _, _| present(app)).build();
    app.add_action_entries([report]);
}

/// The issue can be made here only with an account on github.com.
fn can_create() -> bool {
    github::session().link().is_some_and(|link| matches!(link.host().to_ascii_lowercase().as_str(), "" | "github.com"))
}

fn create(title: String, body: String, done: impl FnOnce(Result<CreatedIssue, String>) + 'static) {
    let Some(link) = github::session().link() else {
        return done(Err(tr_f!("Sign in to {service} first.", service = atlas_github::hosts::service())));
    };
    glib::spawn_future_local(async move {
        let result = gio::spawn_blocking(move || link.client().and_then(|client| create_issue(&client, &title, &body)))
            .await
            .unwrap_or_else(|_| Err(GitHubError::Api(tr("The report stopped unexpectedly."))));
        match result {
            Ok(made) => done(Ok(made)),
            Err(GitHubError::Rejected) => {
                github::session().reject();
                done(Err(GitHubError::Rejected.message()));
            }
            Err(error) => done(Err(error.message())),
        }
    });
}

/// What is wrong with a report before it is sent, in words.
fn problem(title: &str, body: &str, system: &System) -> Option<&'static str> {
    if title.is_empty() {
        Some(n_("The title is empty."))
    } else if !is_written(body, system) {
        Some(n_("Write what happens first: the report holds only the system so far."))
    } else {
        None
    }
}

fn made(window: &gtk::Window, made: &CreatedIssue) {
    let number = made.number;
    let alert = adw::AlertDialog::new(
        Some(&tr_f!("Issue #{number} created", number = number)),
        Some(&tr("Thank you for the report. It is on GitHub now.")),
    );
    alert.add_responses(&[("close", &tr("Close")), ("open", &tr("Open"))]);
    alert.set_default_response(Some("open"));
    alert.set_close_response("close");
    let url = made.url.clone();
    alert.connect_response(None, move |_, response| {
        if response == "open" {
            github::open_uri(&url);
        }
    });
    alert.present(Some(window));
}

fn present(app: &adw::Application) {
    let Some(window) = app.active_window() else { return };
    let system = system::read();
    let can = can_create();
    let form = Form::new(n_("Report a bug"), n_("Create Issue"), false, 640);
    form.allow(can);
    let title = gtk::Entry::builder().max_length(256).build();
    let (area, buffer) = text_area(&skeleton(&system), 260, true);
    buffer.place_cursor(&buffer.iter_at_offset(WRITE_AT));
    form.add(&caption(n_("Title")));
    form.add(&title);
    form.add(&caption(n_("The report, as it will be sent. Read it and take out anything private.")));
    form.add(&area);
    let note = gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .hexpand(true)
        .css_classes(["convo-dim"])
        .label(if can {
            tr("Create Issue makes it with your account on github.com, in the Git Atlas repository.")
        } else {
            tr("To create the issue here, sign in with a github.com account. Otherwise open it on GitHub.")
        })
        .build();
    let open = gtk::Button::with_label(&tr("Open on GitHub"));
    let row = gtk::Box::builder().spacing(12).build();
    row.append(&note);
    row.append(&open);
    form.add(&row);

    open.connect_clicked({
        let (form, title, buffer, system, note) =
            (form.clone(), title.clone(), buffer.clone(), system.clone(), note.clone());
        move |_| {
            let (text, body) = (title.text().trim().to_string(), text_of(&buffer));
            if let Some(words) = problem(&text, &body, &system) {
                form.fail(words);
                return form.allow(can);
            }
            match new_issue_page(WEB, &text, &body) {
                Some(page) => github::open_uri(&page),
                None => {
                    // Too long for an address: the text is copied and the page opens empty, to paste it in.
                    if let Some(display) = gtk::gdk::Display::default() {
                        display.clipboard().set_text(&body);
                    }
                    if let Some(page) = blank_issue_page(WEB) {
                        github::open_uri(&page);
                    }
                    note.set_text(&tr(
                        "The report is too long for an address, so it is copied: paste it into the page.",
                    ));
                }
            }
        }
    });
    form.on_accept({
        let (title, buffer, system, window) = (title.clone(), buffer.clone(), system.clone(), window.clone());
        move |form| {
            let (text, body) = (title.text().trim().to_string(), text_of(&buffer));
            if let Some(words) = problem(&text, &body, &system) {
                form.fail(words);
                return form.allow(can);
            }
            form.busy();
            let (form, window) = (form.clone(), window.clone());
            create(text, body, move |result| match result {
                Ok(issue) => {
                    form.finish(Ok(()));
                    made(&window, &issue);
                }
                Err(words) => {
                    form.finish(Err(words));
                    form.allow(can);
                }
            });
        }
    });
    form.present(&window);
}
