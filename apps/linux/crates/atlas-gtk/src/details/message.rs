//! The top of the details column: the subject, who wrote it and when, the body, and the hashes.

use atlas_core::commit::short_hash;
use atlas_core::commit_detail::CommitDetail;
use atlas_core::person::avatar_color;
use gtk::glib;
use gtk::prelude::*;

use crate::age::absolute_text;
use crate::avatars::Avatar;
use crate::i18n::tr;

const AVATAR_SIDE: i32 = 20;

#[derive(Clone, PartialEq, Eq)]
pub struct Message {
    pub detail: CommitDetail,
    // The hash of the author's address the picture is looked up by.
    pub avatar: String,
}

fn text(label: &str, classes: &[&str]) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(label)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .selectable(true)
        .build();
    for class in classes {
        label.add_css_class(class);
    }
    label
}

fn pair(key: &str, value: &str) -> gtk::Box {
    let row = gtk::Box::builder().spacing(8).build();
    let key = gtk::Label::builder()
        .label(key)
        .xalign(0.0)
        .width_request(76)
        .valign(gtk::Align::Start)
        .css_classes(["kv-key"])
        .build();
    row.append(&key);
    row.append(&text(value, &["kv-value"]));
    row
}

pub fn build(message: &Message) -> gtk::Box {
    let detail = &message.detail;
    let column = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(10)
        .margin_start(14)
        .margin_end(14)
        .margin_top(14)
        .margin_bottom(8)
        .build();
    column.append(&text(&detail.subject, &["commit-subject"]));

    let author = gtk::Box::builder().spacing(8).build();
    let avatar = Avatar::new(AVATAR_SIDE);
    avatar.set(&detail.author_name, &message.avatar, avatar_color(&message.avatar, &detail.author_name));
    author.append(avatar.widget());
    author.append(
        &gtk::Label::builder()
            .label(&detail.author_name)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["commit-meta"])
            .build(),
    );
    let when = absolute_text(detail.author_time, &glib::TimeZone::local());
    author.append(
        &gtk::Label::builder()
            .label(when)
            .hexpand(true)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["commit-meta", "dim-label"])
            .build(),
    );
    column.append(&author);

    if !detail.body.is_empty() {
        column.append(&text(&detail.body, &["commit-body"]));
    }
    column.append(&pair(&tr("Commit"), short_hash(&detail.hash)));
    if !detail.parents.is_empty() {
        let parents: Vec<&str> = detail.parents.iter().map(|parent| short_hash(parent)).collect();
        column.append(&pair(&if parents.len() > 1 { tr("Parents") } else { tr("Parent") }, &parents.join("  ")));
    }
    column
}
