//! The parts of a commit that Compare and Search list the same way: the picture of the author, then the name, the short hash and the age.

use atlas_core::commit::short_hash;
use atlas_core::person::avatar_color;
use gtk::glib;
use gtk::prelude::*;

use crate::age::age_text;
use crate::avatars::Avatar;

const AVATAR_SIDE: i32 = 18;
const AGE_WIDTH: i32 = 78;

pub struct Who<'a> {
    pub name: &'a str,
    /// The hash of the author's address, which the picture is looked up by.
    pub avatar: &'a str,
    pub hash: &'a str,
    pub time: i64,
}

pub fn avatar(who: &Who) -> gtk::Widget {
    let avatar = Avatar::new(AVATAR_SIDE);
    avatar.set(who.name, who.avatar, avatar_color(who.avatar, who.name));
    avatar.widget().clone().upcast()
}

/// Appends the author, the short hash and the age to a row.
pub fn tail(row: &gtk::Box, who: &Who) {
    row.append(
        &gtk::Label::builder()
            .label(who.name)
            .xalign(1.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(18)
            .css_classes(["dim-label"])
            .build(),
    );
    row.append(
        &gtk::Label::builder()
            .label(short_hash(who.hash))
            .css_classes(["graph-hash", "monospace", "dim-label"])
            .build(),
    );
    let age = age_text(who.time, glib::real_time() / 1_000_000, &glib::TimeZone::local(), false);
    row.append(
        &gtk::Label::builder().label(age).xalign(1.0).width_request(AGE_WIDTH).css_classes(["dim-label"]).build(),
    );
}
