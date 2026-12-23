use std::cell::Cell;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use atlas_github::endpoints::Endpoints;

use crate::github::open_uri;
use crate::github::session::{Session, State};
use crate::settings;

struct Parts {
    root: gtk::Box,
    host: adw::EntryRow,
    token: adw::PasswordEntryRow,
    create: gtk::Button,
    message: gtk::Label,
    checking: gtk::Box,
    submit: gtk::Button,
    // Whether the last state was a check, to give the focus back to the token when it ends.
    was_busy: Cell<bool>,
}

#[derive(Clone)]
pub struct SignInPage(Rc<Parts>);

// A host as it is written in an address: letters, digits, dots, dashes and a port.
fn plausible(host: &str) -> bool {
    !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:".contains(c))
}

fn typed(host: &adw::EntryRow) -> String {
    atlas_github::account::host_or_default(&host.text())
}

impl SignInPage {
    pub fn new(session: &Session) -> Self {
        let intro = gtk::Label::builder()
            .label("Git Atlas reads your pull requests and notifications with a personal access token. It is kept in the Secret Service of your session and sent only to the host below.")
            .wrap(true)
            .xalign(0.0)
            .css_classes(["dim-label"])
            .build();
        let host = adw::EntryRow::builder().title("Host").build();
        let known = settings::shared().github_host();
        host.set_text(if known.is_empty() { "github.com" } else { &known });
        let token = adw::PasswordEntryRow::builder().title("Token").build();
        let group = adw::PreferencesGroup::new();
        group.add(&host);
        group.add(&token);
        let hint = gtk::Label::builder().label("A classic token with the repo scope. Paste it here; it is never shown again.").wrap(true).xalign(0.0).css_classes(["caption", "dim-label"]).build();
        let create = gtk::Button::builder().halign(gtk::Align::Start).css_classes(["flat"]).build();
        let message = gtk::Label::builder().wrap(true).xalign(0.0).css_classes(["error"]).visible(false).build();
        let spinner = gtk::Spinner::builder().spinning(true).build();
        let checking = gtk::Box::builder().spacing(8).visible(false).build();
        checking.append(&spinner);
        checking.append(&gtk::Label::builder().label("Asking GitHub whose token this is…").css_classes(["dim-label"]).build());
        let submit = gtk::Button::builder().label("Sign in").halign(gtk::Align::End).css_classes(["suggested-action", "pill"]).sensitive(false).build();
        let root = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).margin_top(12).margin_bottom(24).margin_start(24).margin_end(24).build();
        for part in [intro.upcast_ref::<gtk::Widget>(), group.upcast_ref(), hint.upcast_ref(), create.upcast_ref(), checking.upcast_ref(), message.upcast_ref(), submit.upcast_ref()] {
            root.append(part);
        }
        let page = Self(Rc::new(Parts { root, host, token, create, message, checking, submit, was_busy: Cell::new(false) }));
        page.refresh_create();

        // The widgets hold the page weakly, so that the page, which holds the widgets, is not kept alive by them.
        let weak = Rc::downgrade(&page.0);
        let upgraded = move |weak: &Weak<Parts>| weak.upgrade().map(SignInPage);
        let submit_now = {
            let (weak, session) = (weak.clone(), session.clone());
            move || {
                if let Some(page) = upgraded(&weak).filter(|page| page.0.submit.is_sensitive()) {
                    session.sign_in(page.0.host.text().to_string(), page.0.token.text().to_string());
                }
            }
        };
        page.0.submit.connect_clicked({
            let submit_now = submit_now.clone();
            move |_| submit_now()
        });
        page.0.token.connect_entry_activated(move |_| submit_now());
        page.0.token.connect_changed({
            let weak = weak.clone();
            move |_| {
                if let Some(page) = upgraded(&weak) {
                    page.refresh_submit();
                }
            }
        });
        page.0.host.connect_changed({
            let weak = weak.clone();
            move |_| {
                if let Some(page) = upgraded(&weak) {
                    page.refresh_create();
                }
            }
        });
        page.0.create.connect_clicked(move |_| {
            if let Some(page) = upgraded(&weak) {
                open_uri(&Endpoints::new(&typed(&page.0.host), None).new_token_page());
            }
        });
        page
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.0.root
    }

    fn refresh_create(&self) {
        let host = typed(&self.0.host);
        self.0.create.set_label(&format!("Create a token on {host}"));
        self.0.create.set_sensitive(plausible(&host));
    }

    fn refresh_submit(&self) {
        self.0.submit.set_sensitive(!self.0.token.text().trim().is_empty() && !self.0.checking.is_visible());
    }

    /// Leaves nothing of the token in the entry once it is kept.
    pub fn forget_token(&self) {
        self.0.token.set_text("");
    }

    pub fn show(&self, state: &State) {
        let busy = *state == State::Checking;
        self.0.checking.set_visible(busy);
        self.0.host.set_sensitive(!busy);
        self.0.token.set_sensitive(!busy);
        let reason = match state {
            State::SignedOut(Some(reason)) => Some(reason.as_str()),
            _ => None,
        };
        self.0.message.set_visible(reason.is_some());
        self.0.message.set_label(reason.unwrap_or(""));
        self.refresh_submit();
        // The entries were off while GitHub was asked, which drops their focus; a failed attempt goes on from the token.
        if self.0.was_busy.replace(busy) && !busy && reason.is_some() {
            self.0.token.grab_focus();
        }
    }
}
