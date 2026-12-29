use std::cell::Cell;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use atlas_github::endpoints::Endpoints;

use crate::github::open_uri;
use crate::github::session::{Device, Session, State};
use crate::i18n::{tr, tr_f};
use crate::settings;

struct Parts {
    root: gtk::Box,
    host: adw::EntryRow,
    token: adw::PasswordEntryRow,
    create: gtk::Button,
    message: gtk::Label,
    checking: gtk::Box,
    submit: gtk::Button,
    session: Session,
    // The sign-in with the browser, offered only once an OAuth app's client ID is set in Settings: the button, the wait for a code
    // from GitHub, and the code to type on the host.
    browser: gtk::Box,
    browser_button: gtk::Button,
    asking: gtk::Box,
    waiting: gtk::Box,
    code_title: gtk::Label,
    code_text: gtk::Label,
    // Where "Open GitHub" goes, while a code is shown.
    code_url: std::cell::RefCell<String>,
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
            .label(tr("Git Atlas reads your pull requests and notifications with a personal access token. It is kept in the Secret Service of your session and sent only to the host below."))
            .wrap(true)
            .max_width_chars(52)
            .xalign(0.0)
            .css_classes(["dim-label"])
            .build();
        let host = adw::EntryRow::builder().title(tr("Host")).build();
        let known = settings::shared().github_host();
        host.set_text(if known.is_empty() { "github.com" } else { &known });
        let token = adw::PasswordEntryRow::builder().title(tr("Token")).build();
        let group = adw::PreferencesGroup::new();
        group.add(&host);
        group.add(&token);
        let hint = gtk::Label::builder()
            .label(tr("A classic token with the repo scope. Paste it here; it is never shown again."))
            .wrap(true)
            .max_width_chars(52)
            .xalign(0.0)
            .css_classes(["caption", "dim-label"])
            .build();
        let create = gtk::Button::builder().halign(gtk::Align::Start).css_classes(["flat"]).build();
        let message = gtk::Label::builder()
            .wrap(true)
            .max_width_chars(52)
            .xalign(0.0)
            .css_classes(["error"])
            .visible(false)
            .build();
        let spinner = gtk::Spinner::builder().spinning(true).build();
        let checking = gtk::Box::builder().spacing(8).visible(false).build();
        checking.append(&spinner);
        checking.append(
            &gtk::Label::builder()
                .label(tr_f!("Asking {service} whose token this is…", service = atlas_github::hosts::service()))
                .css_classes(["dim-label"])
                .build(),
        );
        let submit = gtk::Button::builder()
            .label(tr("Sign in"))
            .halign(gtk::Align::End)
            .css_classes(["suggested-action", "pill"])
            .sensitive(false)
            .build();
        let browser_button = gtk::Button::builder().halign(gtk::Align::Center).css_classes(["pill"]).build();
        let asking = gtk::Box::builder().spacing(8).halign(gtk::Align::Center).visible(false).build();
        asking.append(&gtk::Spinner::builder().spinning(true).build());
        asking.append(
            &gtk::Label::builder()
                .label(tr_f!("Asking {service} for a code…", service = atlas_github::hosts::service()))
                .css_classes(["dim-label"])
                .build(),
        );
        let code_title = gtk::Label::builder().xalign(0.0).css_classes(["dim-label"]).build();
        let code_text = gtk::Label::builder().xalign(0.0).selectable(true).css_classes(["device-code"]).build();
        let wait = gtk::Box::builder().spacing(8).build();
        wait.append(&gtk::Spinner::builder().spinning(true).build());
        wait.append(
            &gtk::Label::builder().label(tr("Waiting for you to approve it…")).css_classes(["dim-label"]).build(),
        );
        let copy_code = gtk::Button::builder().label(tr("Copy code")).build();
        let open_code =
            gtk::Button::builder().label(tr_f!("Open {service}", service = atlas_github::hosts::service())).build();
        let cancel_code = gtk::Button::builder().label(tr("Cancel")).halign(gtk::Align::End).hexpand(true).build();
        let code_buttons = gtk::Box::builder().spacing(8).build();
        for button in [&copy_code, &open_code, &cancel_code] {
            code_buttons.append(button);
        }
        let waiting = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).visible(false).build();
        for part in [
            code_title.upcast_ref::<gtk::Widget>(),
            code_text.upcast_ref(),
            wait.upcast_ref(),
            code_buttons.upcast_ref(),
        ] {
            waiting.append(part);
        }
        let browser = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).visible(false).build();
        for part in [
            gtk::Separator::new(gtk::Orientation::Horizontal).upcast_ref::<gtk::Widget>(),
            browser_button.upcast_ref(),
            asking.upcast_ref(),
            waiting.upcast_ref(),
        ] {
            browser.append(part);
        }
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .margin_top(12)
            .margin_bottom(24)
            .margin_start(24)
            .margin_end(24)
            .build();
        for part in [
            intro.upcast_ref::<gtk::Widget>(),
            group.upcast_ref(),
            hint.upcast_ref(),
            create.upcast_ref(),
            checking.upcast_ref(),
            message.upcast_ref(),
            submit.upcast_ref(),
            browser.upcast_ref(),
        ] {
            root.append(part);
        }
        let page = Self(Rc::new(Parts {
            root,
            host,
            token,
            create,
            message,
            checking,
            submit,
            session: session.clone(),
            browser,
            browser_button,
            asking,
            waiting,
            code_title,
            code_text,
            code_url: Default::default(),
            was_busy: Cell::new(false),
        }));
        page.refresh_create();
        page.refresh_browser();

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
        page.0.create.connect_clicked({
            let weak = weak.clone();
            move |_| {
                if let Some(page) = upgraded(&weak) {
                    open_uri(
                        &Endpoints::new(&typed(&page.0.host), None)
                            .new_token_page_for(crate::settings::shared().github_projects()),
                    );
                }
            }
        });
        page.0.browser_button.connect_clicked({
            let (weak, session) = (weak.clone(), session.clone());
            move |_| {
                if let Some(page) = upgraded(&weak) {
                    session.start_device(page.0.host.text().to_string());
                }
            }
        });
        copy_code.connect_clicked({
            let weak = weak.clone();
            move |button| {
                if let Some(page) = upgraded(&weak) {
                    button.clipboard().set_text(&page.0.code_text.label());
                }
            }
        });
        open_code.connect_clicked({
            let weak = weak.clone();
            move |_| {
                if let Some(page) = upgraded(&weak) {
                    open_uri(&page.0.code_url.borrow());
                }
            }
        });
        cancel_code.connect_clicked({
            let session = session.clone();
            move |_| session.cancel_device()
        });
        page.0.host.connect_changed({
            let weak = weak.clone();
            move |_| {
                if let Some(page) = upgraded(&weak) {
                    page.refresh_browser();
                }
            }
        });
        page
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.0.root
    }

    fn refresh_create(&self) {
        let host = typed(&self.0.host);
        self.0.create.set_label(&tr_f!("Create a token on {host}", host = host));
        self.0.create.set_sensitive(plausible(&host));
    }

    // The button says which host it signs in to; the code and the wait replace it while a sign-in with the browser runs.
    fn refresh_browser(&self) {
        let parts = &self.0;
        let configured = !settings::shared().github_client_id().is_empty();
        let device = parts.session.device();
        parts.browser.set_visible(configured || device != Device::None);
        parts.browser_button.set_label(&tr_f!("Sign in with {host} in the browser", host = typed(&parts.host)));
        parts.browser_button.set_visible(device == Device::None);
        parts.browser_button.set_sensitive(plausible(&typed(&parts.host)));
        parts.asking.set_visible(device == Device::Asking);
        parts.waiting.set_visible(matches!(device, Device::Waiting(_)));
        if let Device::Waiting(code) = device {
            parts.code_title.set_label(&tr_f!("Enter this code on {host}", host = code.host));
            parts.code_text.set_label(&code.user_code);
            parts.code_url.replace(code.url);
        }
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
        self.0.host.set_sensitive(!busy && self.0.session.device() == Device::None);
        self.0.token.set_sensitive(!busy);
        self.refresh_browser();
        self.0.browser.set_sensitive(!busy);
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
