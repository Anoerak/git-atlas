//! The Inbox pane: what the inbox asks of the host, which threads the list leaves out, and which threads the count of what needs you counts.
//! The rules themselves are in `atlas_github::inbox_scope`; the model reads them from the settings at each change.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use atlas_github::inbox_scope::{InboxMode, MODES, list_text, places_of, reasons_of};
use atlas_github::notification::{known_reasons, reason_text};

use crate::i18n::{n_, tr, tr_f};
use crate::settings::Settings;
use crate::settings::rows::{Persist, switch};

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

fn gather(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let service = atlas_github::hosts::service();
    let group = adw::PreferencesGroup::builder()
        .title(tr("What to gather"))
        .description(tr_f!("What the inbox asks {service} for. A change asks again at once.", service = service))
        .build();
    let words = [
        (
            InboxMode::NotDone,
            tr("Everything not done"),
            tr_f!(
                "Read and unread threads, without the ones you marked done: the inbox as {service} shows it.",
                service = service
            ),
        ),
        (InboxMode::Unread, tr("Only unread"), tr("The threads you have not read.")),
        (
            InboxMode::Participating,
            tr("Only where you take part"),
            tr_f!(
                "{service}'s own filter: the threads you are in or are mentioned in, read or not.",
                service = service
            ),
        ),
    ];
    debug_assert_eq!(words.len(), MODES.len());
    let current = InboxMode::from_key(&settings.inbox_mode());
    let mut first: Option<gtk::CheckButton> = None;
    for (mode, title, subtitle) in words {
        let radio = gtk::CheckButton::builder().valign(gtk::Align::Center).active(mode == current).build();
        match &first {
            Some(leader) => radio.set_group(Some(leader)),
            None => first = Some(radio.clone()),
        }
        let row = adw::ActionRow::builder()
            .title(title)
            .subtitle(subtitle)
            .use_markup(false)
            .activatable_widget(&radio)
            .build();
        row.add_prefix(&radio);
        radio.connect_toggled({
            let (s, persist) = (settings.clone(), persist.clone());
            move |radio| {
                if radio.is_active() {
                    s.set_inbox_mode(mode.key().to_string());
                    persist();
                }
            }
        });
        group.add(&row);
    }
    group
}

fn reasons(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Show threads about"))
        .description(tr(
            "Turn one off to leave its threads out of the list and the count. They stay one click away under Show hidden in the inbox.",
        ))
        .build();
    let left_out = reasons_of(&settings.inbox_hidden_reasons());
    for key in known_reasons() {
        let row = adw::SwitchRow::builder()
            .title(capital(&tr(&reason_text(key))))
            .use_markup(false)
            .active(!left_out.contains(key))
            .build();
        row.connect_active_notify({
            let (s, persist) = (settings.clone(), persist.clone());
            move |row| {
                let mut set = reasons_of(&s.inbox_hidden_reasons());
                if row.is_active() {
                    set.remove(key);
                } else {
                    set.insert(key.to_string());
                }
                s.set_inbox_hidden_reasons(list_text(set));
                persist();
            }
        });
        group.add(&row);
    }
    group
}

fn rebuild(group: &adw::PreferencesGroup, rows: &RefCell<Vec<adw::ActionRow>>, settings: &Settings, persist: &Persist) {
    for row in rows.borrow_mut().drain(..) {
        group.remove(&row);
    }
    for place in places_of(&settings.inbox_hidden_places()) {
        let row = adw::ActionRow::builder().title(place.clone()).use_markup(false).build();
        let remove = gtk::Button::builder()
            .icon_name("list-remove-symbolic")
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .tooltip_text(tr("Show it again"))
            .build();
        remove.connect_clicked({
            let (s, persist, place) = (settings.clone(), persist.clone(), place.clone());
            move |_| {
                let rest: Vec<String> =
                    places_of(&s.inbox_hidden_places()).into_iter().filter(|kept| *kept != place).collect();
                s.set_inbox_hidden_places(list_text(rest));
                persist();
            }
        });
        row.add_suffix(&remove);
        group.add(&row);
        rows.borrow_mut().push(row);
    }
}

fn places(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Leave out repositories and organizations"))
        .description(tr("Type owner/name for one repository, or owner for all the repositories of an organization. Press Enter to add."))
        .build();
    let entry = adw::EntryRow::builder().title(tr("Repository or organization")).build();
    let add = gtk::Button::builder()
        .icon_name("list-add-symbolic")
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .tooltip_text(tr("Leave it out"))
        .build();
    entry.add_suffix(&add);
    entry.connect_changed(|entry| entry.remove_css_class("error"));
    let take = {
        let (s, persist, entry) = (settings.clone(), persist.clone(), entry.clone());
        Rc::new(move || {
            let typed = entry.text().to_string();
            let added = places_of(&typed);
            if added.is_empty() {
                if !typed.trim().is_empty() {
                    entry.add_css_class("error");
                }
                return;
            }
            let mut all = places_of(&s.inbox_hidden_places());
            for place in added {
                if !all.contains(&place) {
                    all.push(place);
                }
            }
            s.set_inbox_hidden_places(list_text(all));
            persist();
            entry.set_text("");
        })
    };
    add.connect_clicked({
        let take = take.clone();
        move |_| take()
    });
    entry.connect_entry_activated(move |_| take());
    group.add(&entry);
    let rows = Rc::new(RefCell::new(Vec::new()));
    rebuild(&group, &rows, settings, persist);
    settings.connect_inbox_hidden_places_notify({
        let (group, rows, s, persist) = (group.clone(), rows.clone(), settings.clone(), persist.clone());
        move |_| rebuild(&group, &rows, &s, &persist)
    });
    group
}

pub fn page(settings: &Settings, persist: &Persist) -> adw::PreferencesPage {
    let count = adw::PreferencesGroup::builder().title(tr("What the count counts")).build();
    count.add(&switch(
        n_("Count only what needs you"),
        n_("The number in the notch, the tray and the window counts the unread threads where you were asked to review, mentioned or assigned, and no others. Pull requests that need you are counted either way, and threads you left out never are."),
        settings.inbox_count_own(),
        {
            let s = settings.clone();
            move |on| s.set_inbox_count_own(on)
        },
        persist,
    ));
    let page = adw::PreferencesPage::new();
    page.add(&gather(settings, persist));
    page.add(&reasons(settings, persist));
    page.add(&places(settings, persist));
    page.add(&count);
    page
}
