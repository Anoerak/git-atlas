use std::rc::{Rc, Weak};

use adw::prelude::*;
use atlas_github::account::Account;
use gtk::glib;

use crate::github::open_uri;
use crate::github::session::Session;
use crate::i18n::{tr, tr_f};

struct Parts {
    root: gtk::Box,
    who: adw::ActionRow,
    host: adw::ActionRow,
    expires: adw::ActionRow,
    scope: gtk::Label,
    sso: gtk::Box,
    sso_button: gtk::Button,
    // Where the SSO button goes: the link GitHub gave, else the page of the host's tokens.
    sso_url: std::cell::RefCell<String>,
}

#[derive(Clone)]
pub struct AccountPage(Rc<Parts>);

fn row(title: &str) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title(title).build();
    row.add_css_class("property");
    row
}

fn date(seconds: i64) -> String {
    glib::DateTime::from_unix_utc(seconds)
        .and_then(|moment| moment.format("%-d %b %Y"))
        .map_or_else(|_| String::new(), |text| text.to_string())
}

impl AccountPage {
    pub fn new(session: &Session) -> Self {
        let (who, host, expires) = (row(&tr("Signed in as")), row(&tr("Host")), row(&tr("Token ends")));
        let group = adw::PreferencesGroup::new();
        for part in [&who, &host, &expires] {
            group.add(part);
        }
        let scope = gtk::Label::builder()
            .label(tr("The token has no repo scope, so private repositories are missing."))
            .wrap(true)
            .xalign(0.0)
            .css_classes(["warning"])
            .build();
        let sso_button = gtk::Button::builder()
            .label(tr("Authorize token for SSO…"))
            .halign(gtk::Align::Start)
            .css_classes(["flat"])
            .build();
        let sso = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).build();
        sso.append(
            &gtk::Label::builder()
                .label(tr_f!(
                    "The token needs SAML single sign-on authorisation on {service}.",
                    service = atlas_github::hosts::service()
                ))
                .wrap(true)
                .xalign(0.0)
                .css_classes(["warning"])
                .build(),
        );
        sso.append(&sso_button);
        let out = gtk::Button::builder()
            .label(tr("Sign out"))
            .halign(gtk::Align::End)
            .css_classes(["destructive-action", "pill"])
            .build();
        let foot = gtk::Label::builder()
            .label(tr("The token is kept in the Secret Service of your session. Git Atlas writes none to a file."))
            .wrap(true)
            .xalign(0.0)
            .css_classes(["caption", "dim-label"])
            .build();
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .focusable(true)
            .margin_top(12)
            .margin_bottom(24)
            .margin_start(24)
            .margin_end(24)
            .build();
        for part in [
            group.upcast_ref::<gtk::Widget>(),
            scope.upcast_ref(),
            sso.upcast_ref(),
            out.upcast_ref(),
            foot.upcast_ref(),
        ] {
            root.append(part);
        }
        let page =
            Self(Rc::new(Parts { root, who, host, expires, scope, sso, sso_button, sso_url: Default::default() }));
        // The buttons hold the page weakly: the page holds them.
        let weak: Weak<Parts> = Rc::downgrade(&page.0);
        page.0.sso_button.connect_clicked(move |_| {
            if let Some(parts) = weak.upgrade() {
                open_uri(&parts.sso_url.borrow());
            }
        });
        let session = session.clone();
        out.connect_clicked(move |_| session.sign_out());
        page
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.0.root
    }

    /// Takes the focus to the page. The sign-in form had it, and it is gone with the form: without a focus the dialog does not get
    /// the Escape key, and the keyboard cannot close it.
    pub fn focus(&self) {
        self.0.root.grab_focus();
    }

    pub fn show(&self, account: &Account) {
        let (parts, info) = (&self.0, &account.info);
        let name = info.name.as_deref().filter(|name| !name.is_empty());
        parts.who.set_subtitle(&name.map_or_else(|| info.login.clone(), |name| format!("{name} ({})", info.login)));
        parts.host.set_subtitle(&account.host);
        let ends = info.expires.map(date).filter(|text| !text.is_empty());
        parts.expires.set_visible(ends.is_some());
        parts.expires.set_subtitle(ends.as_deref().unwrap_or(""));
        parts.scope.set_visible(info.missing_repo_scope());
        parts.sso.set_visible(info.sso_required);
        let fallback = atlas_github::endpoints::Endpoints::new(&account.host, None).tokens_page();
        parts.sso_url.replace(info.sso_url.clone().unwrap_or(fallback));
    }
}
