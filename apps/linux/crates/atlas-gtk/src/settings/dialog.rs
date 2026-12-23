//! The Settings dialog: every setting the Linux build can act on, grouped as the other apps group them.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gdk, glib};

use super::{DiffLayout, FileView, INBOX_REFRESH, PAGE_MAX, PAGE_MIN, PULLS_REFRESH, Settings};
use crate::theme::diff_colors;

thread_local! {
    static OPEN: RefCell<Option<glib::WeakRef<adw::PreferencesDialog>>> = const { RefCell::new(None) };
}

type Persist = Rc<dyn Fn()>;

fn switch(title: &str, subtitle: &str, on: bool, set: impl Fn(bool) + 'static, persist: &Persist) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder().title(title).subtitle(subtitle).active(on).build();
    let persist = persist.clone();
    row.connect_active_notify(move |row| {
        set(row.is_active());
        persist();
    });
    row
}

fn choice(title: &str, subtitle: &str, words: &[&str], selected: u32, set: impl Fn(u32) + 'static, persist: &Persist) -> adw::ComboRow {
    let row = adw::ComboRow::builder().title(title).subtitle(subtitle).model(&gtk::StringList::new(words)).selected(selected).build();
    let persist = persist.clone();
    row.connect_selected_notify(move |row| {
        set(row.selected());
        persist();
    });
    row
}

fn graph_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Graph").build();
    group.add(&switch("Remote branches", "", settings.remotes(), { let s = settings.clone(); move |on| s.set_remotes(on) }, persist));
    group.add(&switch("Tags", "", settings.tags(), { let s = settings.clone(); move |on| s.set_tags(on) }, persist));
    group.add(&switch("Stashes", "", settings.stashes(), { let s = settings.clone(); move |on| s.set_stashes(on) }, persist));
    group.add(&switch(
        "First-parent only",
        "Hides commits that were merged in from other branches",
        settings.first_parent(),
        { let s = settings.clone(); move |on| s.set_first_parent(on) },
        persist,
    ));
    let page = adw::SpinRow::with_range(f64::from(PAGE_MIN), f64::from(PAGE_MAX), 50.0);
    page.set_title("Commits per page");
    page.set_subtitle(&format!("{PAGE_MIN} to {PAGE_MAX}. The first read, and each press of Show more commits."));
    page.set_value(f64::from(settings.page_size()));
    page.connect_value_notify({
        let (settings, persist) = (settings.clone(), persist.clone());
        move |row| {
            settings.set_page_size(row.value() as u32);
            persist();
        }
    });
    group.add(&page);
    group
}

fn changes_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Changes").build();
    group.add(&choice(
        "Changed files",
        "In Changes. A tree folds its folders.",
        &["List", "Tree"],
        settings.file_view() as u32,
        { let s = settings.clone(); move |index| s.set_file_view(if index == 0 { FileView::List } else { FileView::Tree }) },
        persist,
    ));
    group
}

// The colour a diff shows for an appearance: the one picked, else the theme's (or the macOS app's when there is no theme).
fn shown(settings: &Settings, dark: bool, added: bool) -> String {
    let (picked_added, picked_removed) = settings.diff_override(dark);
    let picked = if added { picked_added } else { picked_removed };
    if !picked.is_empty() {
        return picked;
    }
    let (base_added, base_removed) = diff_colors::base(dark);
    if added { base_added } else { base_removed }
}

// A colour as the picker hands it back.
fn hex_of(color: &gdk::RGBA) -> String {
    let byte = |value: f32| (value * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(color.red()), byte(color.green()), byte(color.blue()))
}

fn pick(settings: &Settings, dark: bool, added: bool, hex: &str) {
    match (dark, added) {
        (false, true) => settings.set_diff_added_light(hex),
        (false, false) => settings.set_diff_removed_light(hex),
        (true, true) => settings.set_diff_added_dark(hex),
        (true, false) => settings.set_diff_removed_dark(hex),
    }
}

// The four buttons. Putting a colour on a button back to what the settings say must not count as a pick.
struct Pickers {
    buttons: RefCell<Vec<(gtk::ColorDialogButton, bool, bool)>>,
    quiet: Cell<bool>,
}

impl Pickers {
    fn sync(&self, settings: &Settings) {
        self.quiet.set(true);
        for (button, dark, added) in self.buttons.borrow().iter() {
            if let Ok(color) = gdk::RGBA::parse(shown(settings, *dark, *added)) {
                button.set_rgba(&color);
            }
        }
        self.quiet.set(false);
    }
}

fn color_row(title: &str, added: bool, settings: &Settings, persist: &Persist, pickers: &Rc<Pickers>) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title(title).build();
    let suffix = gtk::Box::builder().spacing(14).valign(gtk::Align::Center).build();
    for (name, dark) in [("Light", false), ("Dark", true)] {
        let dialog = gtk::ColorDialog::builder().title(format!("{title}, {}", name.to_lowercase())).with_alpha(false).modal(true).build();
        let button = gtk::ColorDialogButton::builder().dialog(&dialog).valign(gtk::Align::Center).tooltip_text(format!("{title} in a {} window", name.to_lowercase())).build();
        if let Ok(color) = gdk::RGBA::parse(shown(settings, dark, added)) {
            button.set_rgba(&color);
        }
        button.connect_rgba_notify({
            let (settings, persist, pickers) = (settings.clone(), persist.clone(), pickers.clone());
            move |button| {
                if pickers.quiet.get() {
                    return;
                }
                pick(&settings, dark, added, &hex_of(&button.rgba()));
                persist();
            }
        });
        pickers.buttons.borrow_mut().push((button.clone(), dark, added));
        let pair = gtk::Box::builder().spacing(6).valign(gtk::Align::Center).build();
        pair.append(&gtk::Label::builder().label(name).css_classes(["dim-label"]).build());
        pair.append(&button);
        suffix.append(&pair);
    }
    row.add_suffix(&suffix);
    row
}

// Three lines as a diff draws them, in the colours of one appearance, so that a pick can be judged before looking at a real diff.
fn sample(dark: bool) -> gtk::Box {
    let sample = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .hexpand(true)
        .overflow(gtk::Overflow::Hidden)
        .css_classes(["diff-sample", if dark { "sample-dark" } else { "sample-light" }])
        .build();
    let label = |text: &str, class: &str, chars: i32, xalign: f32| {
        gtk::Label::builder().label(text).css_classes([class, "monospace"]).width_chars(chars).xalign(xalign).build()
    };
    for (old, new, sign, text, kind) in [("12", "13", " ", "let limit = 20", ""), ("13", "", "-", "let limit = 10", "diff-removed"), ("", "14", "+", "let limit = 25", "diff-added")] {
        let row = gtk::Box::builder().css_classes(["diff-sample-row"]).build();
        if !kind.is_empty() {
            row.add_css_class(kind);
        }
        row.append(&label(old, "diff-number", 3, 1.0));
        row.append(&label(new, "diff-number", 3, 1.0));
        row.append(&label(sign, "diff-sign", 2, 0.5));
        let text = label(text, "diff-text", 0, 0.0);
        text.set_hexpand(true);
        row.append(&text);
        sample.append(&row);
    }
    sample
}

fn diff_group(dialog: &adw::PreferencesDialog, settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Diff").build();
    group.add(&choice(
        "Diff layout",
        "What a diff opens in. Its own button is per diff.",
        &["Inline", "Side by side"],
        settings.diff_layout() as u32,
        { let s = settings.clone(); move |index| s.set_diff_layout(if index == 0 { DiffLayout::Inline } else { DiffLayout::Split }) },
        persist,
    ));
    let pickers = Rc::new(Pickers { buttons: RefCell::default(), quiet: Cell::new(false) });
    group.add(&color_row("Added lines", true, settings, persist, &pickers));
    group.add(&color_row("Removed lines", false, settings, persist, &pickers));

    let samples = gtk::Box::builder().spacing(10).homogeneous(true).margin_top(6).build();
    samples.append(&sample(false));
    samples.append(&sample(true));
    group.add(&samples);

    let reset = gtk::Button::builder().label("Reset the colours").valign(gtk::Align::Center).css_classes(["flat"]).build();
    reset.connect_clicked({
        let (settings, persist) = (settings.clone(), persist.clone());
        move |_| {
            settings.reset_diff_colors();
            persist();
        }
    });
    group.set_header_suffix(Some(&reset));

    // The samples have their own rules, written again whenever a colour changes. They only exist while the dialog does.
    let provider = gtk::CssProvider::new();
    let display = gdk::Display::default();
    if let Some(display) = &display {
        gtk::style_context_add_provider_for_display(display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);
    }
    let refresh = {
        let (settings, pickers, provider) = (settings.clone(), pickers.clone(), provider.clone());
        move || {
            let pair = |dark| (shown(&settings, dark, true), shown(&settings, dark, false));
            let (light, dark) = (pair(false), pair(true));
            provider.load_from_string(&diff_colors::sample_stylesheet((&light.0, &light.1), (&dark.0, &dark.1)));
            reset.set_sensitive(settings.has_diff_overrides());
            pickers.sync(&settings);
        }
    };
    refresh();
    let handlers = RefCell::new(settings.connect_diff_colors_changed(move |_| refresh()));
    dialog.connect_closed({
        let settings = settings.clone();
        move |_| {
            for handler in handlers.take() {
                settings.disconnect(handler);
            }
            if let Some(display) = gdk::Display::default() {
                gtk::style_context_remove_provider_for_display(&display, &provider);
            }
        }
    });
    group
}

fn github_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("GitHub").build();
    let minutes = |choices: &[u32]| -> Vec<String> { choices.iter().map(|seconds| if *seconds == 60 { "1 minute".to_string() } else { format!("{} minutes", seconds / 60) }).collect() };
    let words = minutes(&PULLS_REFRESH);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let selected = PULLS_REFRESH.iter().position(|seconds| *seconds == settings.pulls_refresh()).unwrap_or(2) as u32;
    group.add(&choice(
        "Refresh pull requests",
        "How often the pull request page asks GitHub again.",
        &words,
        selected,
        { let s = settings.clone(); move |index| s.set_pulls_refresh(PULLS_REFRESH.get(index as usize).copied().unwrap_or(300)) },
        persist,
    ));
    let words = minutes(&INBOX_REFRESH);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let selected = INBOX_REFRESH.iter().position(|seconds| *seconds == settings.inbox_refresh()).unwrap_or(0) as u32;
    group.add(&choice(
        "Refresh notifications",
        "How often the inbox asks GitHub again. GitHub may ask for a longer wait, and the app never goes faster.",
        &words,
        selected,
        { let s = settings.clone(); move |index| s.set_inbox_refresh(INBOX_REFRESH.get(index as usize).copied().unwrap_or(60)) },
        persist,
    ));
    group
}

fn browser_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Sign in with the browser")
        .description("Optional. Register an OAuth app on your GitHub host (Settings, Developer settings, OAuth Apps), tick Enable Device Flow and paste its client ID here. The GitHub account dialog then offers to sign in with the browser. The token goes to the Secret Service, as a pasted one does.")
        .build();
    let id = adw::EntryRow::builder().title("OAuth app client ID").text(settings.github_client_id()).show_apply_button(true).build();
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

fn pictures_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Pictures").build();
    group.add(&switch(
        "Gravatar pictures",
        "Looks up each commit author's picture on Gravatar, using a hash of their email. Initials when off.",
        settings.gravatar(),
        { let s = settings.clone(); move |on| s.set_gravatar(on) },
        persist,
    ));
    group
}

fn keyboard_group(dialog: &adw::PreferencesDialog) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Keyboard").build();
    let row = adw::ActionRow::builder().title("Keyboard shortcuts").subtitle("Every key the app has, also on Ctrl+? and in the main menu").activatable(true).build();
    row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    row.connect_activated({
        let dialog = dialog.downgrade();
        move |_| {
            if let Some(dialog) = dialog.upgrade() {
                crate::shortcuts::present(&dialog);
            }
        }
    });
    group.add(&row);
    group
}

/// Opens the dialog over `parent`; a dialog that is already open stays the only one.
pub fn present(parent: &impl IsA<gtk::Widget>) {
    if OPEN.with(|open| open.borrow().as_ref().and_then(glib::WeakRef::upgrade)).is_some() {
        return;
    }
    let dialog = adw::PreferencesDialog::builder().title("Settings").search_enabled(false).build();
    let persist: Persist = {
        let dialog = dialog.downgrade();
        Rc::new(move || {
            if let Err(message) = super::shared().save()
                && let Some(dialog) = dialog.upgrade()
            {
                dialog.add_toast(adw::Toast::new(&format!("Not saved ({message}). It holds until you quit.")));
            }
        })
    };
    let settings = super::shared();
    let page = adw::PreferencesPage::new();
    page.add(&graph_group(&settings, &persist));
    page.add(&changes_group(&settings, &persist));
    page.add(&diff_group(&dialog, &settings, &persist));
    page.add(&github_group(&settings, &persist));
    page.add(&browser_group(&settings, &persist));
    page.add(&pictures_group(&settings, &persist));
    page.add(&keyboard_group(&dialog));
    dialog.add(&page);

    dialog.connect_closed(|_| OPEN.with(|open| *open.borrow_mut() = None));
    OPEN.with(|open| *open.borrow_mut() = Some(dialog.downgrade()));
    dialog.present(Some(parent));
}
