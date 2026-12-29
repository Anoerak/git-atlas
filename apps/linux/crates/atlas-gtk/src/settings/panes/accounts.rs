//! The Accounts pane: the GitHub account, how often GitHub is asked again, and the client ID for signing in with the browser.

use adw::prelude::*;

use crate::github::{self, AccountPage, State};
use crate::i18n::{n_, tr, tr_f, tr_nf};
use crate::settings::rows::{Persist, choice, switch};
use crate::settings::{INBOX_REFRESH, PULLS_REFRESH, Settings};

// The account page of the sign-in dialog, so that one place knows how to sign out and where the single sign-on link goes. Signed out,
// a row offers the dialog itself, which has the form.
fn account_group(dialog: &adw::Dialog) -> adw::PreferencesGroup {
    let session = github::session();
    let group = adw::PreferencesGroup::builder().title(tr("Account")).build();
    let account = AccountPage::new(&session);
    // The page is made for a dialog of its own, with its margins and a focus of its own. Here it sits in a group.
    let page = account.widget().clone();
    page.set_margin_top(0);
    page.set_margin_bottom(0);
    page.set_margin_start(0);
    page.set_margin_end(0);
    page.set_focusable(false);
    let signed_out = adw::ActionRow::builder().title(tr("Not signed in")).focusable(false).build();
    let sign_in = gtk::Button::builder().label(tr("Sign in…")).valign(gtk::Align::Center).build();
    signed_out.add_suffix(&sign_in);
    sign_in.connect_clicked({
        let dialog = dialog.downgrade();
        move |_| {
            if let Some(dialog) = dialog.upgrade() {
                github::present_account(&dialog);
            }
        }
    });
    group.add(&page);
    group.add(&signed_out);

    let show = {
        let sign_in = sign_in.clone();
        move |state: &State| {
            page.set_visible(matches!(state, State::SignedIn(_)));
            signed_out.set_visible(!matches!(state, State::SignedIn(_)));
            match state {
                State::SignedIn(signed_in) => account.show(signed_in),
                State::SignedOut(reason) => {
                    signed_out.set_title(&tr("Not signed in"));
                    signed_out.set_subtitle(reason.as_deref().unwrap_or(""));
                    sign_in.set_visible(true);
                }
                State::Checking => {
                    signed_out.set_title(&tr("Checking the saved token"));
                    signed_out.set_subtitle("");
                    sign_in.set_visible(false);
                }
            }
        }
    };
    show(&session.state());
    // The listener holds the page until the dialog closes.
    let id = session.connect(show);
    dialog.connect_closed(move |_| session.disconnect(id));
    group
}

fn refresh_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Refresh")).build();
    let minutes = |choices: &[u32]| -> Vec<String> {
        choices.iter().map(|seconds| tr_nf!("{count} minute", "{count} minutes", seconds / 60)).collect()
    };
    let words = minutes(&PULLS_REFRESH);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let selected = PULLS_REFRESH.iter().position(|seconds| *seconds == settings.pulls_refresh()).unwrap_or(2) as u32;
    group.add(&choice(
        n_("Refresh pull requests"),
        &tr_f!("How often the pull request page asks {service} again.", service = atlas_github::hosts::service()),
        &words,
        selected,
        {
            let s = settings.clone();
            move |index| s.set_pulls_refresh(PULLS_REFRESH.get(index as usize).copied().unwrap_or(300))
        },
        persist,
    ));
    let words = minutes(&INBOX_REFRESH);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let selected = INBOX_REFRESH.iter().position(|seconds| *seconds == settings.inbox_refresh()).unwrap_or(0) as u32;
    group.add(&choice(
        n_("Refresh notifications"),
        &tr_f!("How often the inbox asks {service} again. {service} may ask for a longer wait, and the app never goes faster.", service = atlas_github::hosts::service()),
        &words,
        selected,
        { let s = settings.clone(); move |index| s.set_inbox_refresh(INBOX_REFRESH.get(index as usize).copied().unwrap_or(60)) },
        persist,
    ));
    let local = adw::ActionRow::builder()
        .title(tr("Local repositories"))
        .subtitle(tr("File changes under .git and the work tree, not a timer."))
        .focusable(false)
        .build();
    local.add_suffix(&gtk::Label::builder().label(tr("automatic")).css_classes(["dim-label"]).build());
    group.add(&local);
    group
}

fn browser_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Sign in with the browser"))
        .description(tr("Optional. Register an OAuth app on your GitHub host (Settings, Developer settings, OAuth Apps), tick Enable Device Flow and paste its client ID here. The account dialog then offers to sign in with the browser. The token goes to the Secret Service, as a pasted one does."))
        .build();
    let id = adw::EntryRow::builder()
        .title(tr("OAuth app client ID"))
        .text(settings.github_client_id())
        .show_apply_button(true)
        .build();
    id.connect_apply({
        let (settings, persist) = (settings.clone(), persist.clone());
        move |row| {
            settings.set_github_client_id(row.text().to_string());
            persist();
        }
    });
    group.add(&id);
    group
}

fn projects_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Projects")).build();
    group.add(&switch(
        n_("Ask for access to Projects"),
        n_("Adds the project scope when you sign in or make a token, so the Projects button of a pull request can read and change its projects. It lets the token change your projects, so it is off until you want it. Sign in again after turning it on."),
        settings.github_projects(),
        { let s = settings.clone(); move |on| s.set_github_projects(on) },
        persist,
    ));
    group
}

pub fn page(dialog: &adw::Dialog, settings: &Settings, persist: &Persist) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    page.add(&account_group(dialog));
    page.add(&refresh_group(settings, persist));
    page.add(&projects_group(settings, persist));
    page.add(&browser_group(settings, persist));
    page
}
