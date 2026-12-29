//! The Diff group of the Git pane: the layout a diff opens in, the colours of its added and removed lines for a light and a dark window,
//! a sample of each and a reset.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::gdk;

use crate::i18n::{n_, tr, tr_f, trc};
use crate::settings::rows::{Persist, choice};
use crate::settings::{DiffLayout, Settings};
use crate::theme::diff_colors;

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

fn color_row(
    title: &str,
    added: bool,
    settings: &Settings,
    persist: &Persist,
    pickers: &Rc<Pickers>,
) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title(title).build();
    let suffix = gtk::Box::builder().spacing(14).valign(gtk::Align::Center).build();
    for dark in [false, true] {
        let (name, heading, tooltip) = if dark {
            (
                trc("appearance", "Dark"),
                tr_f!("{title}, dark", title = title),
                tr_f!("{title} in a dark window", title = title),
            )
        } else {
            (
                trc("appearance", "Light"),
                tr_f!("{title}, light", title = title),
                tr_f!("{title} in a light window", title = title),
            )
        };
        let dialog = gtk::ColorDialog::builder().title(heading).with_alpha(false).modal(true).build();
        let button =
            gtk::ColorDialogButton::builder().dialog(&dialog).valign(gtk::Align::Center).tooltip_text(tooltip).build();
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
        pair.append(&gtk::Label::builder().label(&name).css_classes(["dim-label"]).build());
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
    for (old, new, sign, text, kind) in [
        ("12", "13", " ", "let limit = 20", ""),
        ("13", "", "-", "let limit = 10", "diff-removed"),
        ("", "14", "+", "let limit = 25", "diff-added"),
    ] {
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

pub fn group(dialog: &adw::Dialog, settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Diff")).build();
    group.add(&choice(
        n_("Diff layout"),
        n_("What a diff opens in. Its own button is per diff."),
        &[n_("Inline"), n_("Side by side")],
        settings.diff_layout() as u32,
        {
            let s = settings.clone();
            move |index| s.set_diff_layout(if index == 0 { DiffLayout::Inline } else { DiffLayout::Split })
        },
        persist,
    ));
    let pickers = Rc::new(Pickers { buttons: RefCell::default(), quiet: Cell::new(false) });
    group.add(&color_row(&tr("Added lines"), true, settings, persist, &pickers));
    group.add(&color_row(&tr("Removed lines"), false, settings, persist, &pickers));

    let samples = gtk::Box::builder().spacing(10).homogeneous(true).margin_top(6).build();
    samples.append(&sample(false));
    samples.append(&sample(true));
    group.add(&samples);

    let reset =
        gtk::Button::builder().label(tr("Reset the colours")).valign(gtk::Align::Center).css_classes(["flat"]).build();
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
