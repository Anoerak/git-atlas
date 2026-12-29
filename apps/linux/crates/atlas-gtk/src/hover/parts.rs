//! The small pieces both cards are built from.

use crate::i18n::tr;
use gtk::prelude::*;

pub const MARGIN: i32 = 14;

/// The frame of a card: a column with its width and margins.
pub fn column(width: i32) -> gtk::Box {
    gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(10)
        .width_request(width)
        .margin_top(MARGIN)
        .margin_bottom(MARGIN)
        .margin_start(MARGIN)
        .margin_end(MARGIN)
        .build()
}

/// What stands where a card is read: "Reading the commit..." and, when it fails, what went wrong.
pub fn note(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(tr(text))
        .xalign(0.0)
        .wrap(true)
        .margin_top(MARGIN)
        .margin_bottom(MARGIN)
        .margin_start(MARGIN)
        .margin_end(MARGIN)
        .css_classes(["dim-label"])
        .build()
}

pub fn separator() -> gtk::Separator {
    gtk::Separator::new(gtk::Orientation::Horizontal)
}

/// A small heading in capitals, as the sections of the details column have.
pub fn heading(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text.to_uppercase()).xalign(0.0).css_classes(["caption-heading", "dim-label"]).build()
}

pub fn line(text: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .css_classes(classes.iter().map(|class| class.to_string()).collect::<Vec<_>>())
        .build()
}

/// A line that is cut with an ellipsis instead of widening the card.
pub fn short(text: &str, classes: &[&str]) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(classes.iter().map(|class| class.to_string()).collect::<Vec<_>>())
        .build();
    label.set_max_width_chars(1);
    label.set_hexpand(true);
    label
}

/// A section of a card: a small heading over its lines.
pub fn section(title: &str) -> gtk::Box {
    let section = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(2).build();
    section.append(&heading(title));
    section
}
