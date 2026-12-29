//! The card of a commit: who and when, the message, its parents, the biggest files, and the branches and tags that reach it.

use std::path::PathBuf;

use atlas_core::commit::short_hash;
use atlas_core::hover_card_text::{branch_names, directory_of, file_name_of, file_summary, first_tag_text};
use atlas_core::hover_cards::{CommitCard, read_commit_card};
use atlas_core::person::avatar_color;
use atlas_core::status::{ChangeStatus, FileChange};
use atlas_core::{CancelToken, Git};
use gtk::prelude::*;
use gtk::{gio, glib};

use super::parts::{column, line, note, section, separator, short};
use crate::age::{absolute_text, age_text};
use crate::avatars::Avatar;
use crate::i18n::{tr, tr_f};
use crate::icons;

const WIDTH: i32 = 360;

fn status_tone(status: ChangeStatus) -> &'static str {
    match status {
        ChangeStatus::A => "tone-passing",
        ChangeStatus::D => "tone-failing",
        ChangeStatus::M | ChangeStatus::T => "tone-running",
        _ => "tone-waiting",
    }
}

fn who(card: &CommitCard, now: i64, zone: &glib::TimeZone) -> gtk::Box {
    let detail = &card.view.detail;
    let avatar = Avatar::new(24);
    avatar.set(
        &detail.author_name,
        &card.view.author_avatar,
        avatar_color(&card.view.author_avatar, &detail.author_name),
    );
    let row = gtk::Box::builder().spacing(8).build();
    row.append(avatar.widget());
    row.append(&short(&detail.author_name, &["heading"]));
    row.append(
        &gtk::Label::builder().label(age_text(detail.author_time, now, zone, true)).css_classes(["dim-label"]).build(),
    );
    row
}

fn message(card: &CommitCard) -> gtk::Box {
    let detail = &card.view.detail;
    let message = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(3).build();
    message.append(&line(&detail.subject, &["heading"]));
    if let Some(first) = detail.body.trim().lines().next().filter(|first| !first.trim().is_empty()) {
        let body = line(first, &["dim-label"]);
        body.set_lines(2);
        body.set_ellipsize(gtk::pango::EllipsizeMode::End);
        message.append(&body);
    }
    message
}

fn hashes(card: &CommitCard) -> gtk::Box {
    let detail = &card.view.detail;
    let parents = if detail.parents.is_empty() {
        "none".to_string()
    } else {
        detail.parents.iter().map(|parent| short_hash(parent)).collect::<Vec<_>>().join(" \u{b7} ")
    };
    let row = gtk::Box::builder().spacing(6).build();
    row.append(&line(short_hash(&detail.hash), &["monospace"]));
    row.append(&line("\u{b7}", &["dim-label"]));
    row.append(&short(
        &format!("{} {parents}", if detail.parents.len() > 1 { "parents" } else { "parent" }),
        &["monospace", "dim-label"],
    ));
    row
}

fn file_row(file: &FileChange) -> gtk::Box {
    let row = gtk::Box::builder().spacing(6).build();
    row.append(
        &gtk::Label::builder()
            .label(format!("{:?}", file.status))
            .width_request(12)
            .css_classes(["monospace", status_tone(file.status)])
            .build(),
    );
    row.append(&line(file_name_of(&file.path), &[]));
    row.append(&short(directory_of(&file.path), &["dim-label"]));
    if let Some(added) = file.additions.filter(|count| *count > 0) {
        row.append(&line(&format!("+{added}"), &["monospace", "tone-passing"]));
    }
    if let Some(removed) = file.deletions.filter(|count| *count > 0) {
        row.append(&line(&format!("\u{2212}{removed}"), &["monospace", "tone-failing"]));
    }
    row
}

fn files(card: &CommitCard) -> Option<gtk::Box> {
    let files = &card.view.files;
    if files.is_empty() {
        return None;
    }
    let summary = file_summary(files);
    let block = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).build();
    block.append(&separator());
    let head = gtk::Box::builder().spacing(6).build();
    head.append(
        &gtk::Label::builder()
            .label("FILES")
            .xalign(0.0)
            .hexpand(true)
            .css_classes(["caption-heading", "dim-label"])
            .build(),
    );
    head.append(&line(
        &format!("{} \u{b7} +{} \u{2212}{}", summary.total, summary.added, summary.removed),
        &["monospace", "dim-label"],
    ));
    block.append(&head);
    for file in &summary.shown {
        block.append(&file_row(file));
    }
    if summary.more > 0 {
        block.append(&line(&tr_f!("and {count} more", count = summary.more), &["dim-label"]));
    }
    Some(block)
}

fn refs(card: &CommitCard) -> gtk::Box {
    let (heading, names, more) = branch_names(&card.refs);
    let block = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).build();
    block.append(&separator());
    let part = section(&heading);
    let chips = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(4)
        .row_spacing(4)
        .max_children_per_line(8)
        .homogeneous(false)
        .focusable(false)
        .build();
    for (name, remote) in &names {
        let chip = gtk::Box::builder().spacing(4).css_classes(["convo-chip"]).build();
        chip.append(&icons::image(if *remote { icons::CLOUD } else { icons::BRANCH }, 10));
        chip.append(
            &gtk::Label::builder().label(name).ellipsize(gtk::pango::EllipsizeMode::Middle).max_width_chars(24).build(),
        );
        chips.append(&chip);
    }
    if more > 0 {
        chips.append(&gtk::Label::builder().label(format!("+{more}")).css_classes(["dim-label"]).build());
    }
    part.append(&chips);
    block.append(&part);
    block.append(&line(
        &first_tag_text(&card.refs),
        &[if card.refs.tags.is_empty() { "dim-label" } else { "tone-running" }],
    ));
    block
}

fn content(card: &CommitCard) -> gtk::Box {
    let zone = glib::TimeZone::local();
    let now = glib::real_time() / 1_000_000;
    let body = column(WIDTH);
    body.append(&who(card, now, &zone));
    body.append(&message(card));
    body.append(&hashes(card));
    body.append(&line(&absolute_text(card.view.detail.author_time, &zone), &["dim-label", "caption"]));
    if let Some(files) = files(card) {
        body.append(&files);
    }
    body.append(&refs(card));
    body
}

/// The card of the commit `hash`. It says it is reading, and shows the commit when the read is done.
pub fn commit_card(root: PathBuf, cancel: CancelToken, hash: String) -> gtk::Widget {
    let holder = gtk::Box::builder().orientation(gtk::Orientation::Vertical).width_request(WIDTH).build();
    holder.append(&note(&tr("Reading the commit\u{2026}")));
    glib::spawn_future_local({
        let holder = holder.clone();
        async move {
            let result =
                gio::spawn_blocking(move || read_commit_card(&Git::new(root).with_cancel(cancel), &hash)).await;
            while let Some(child) = holder.first_child() {
                holder.remove(&child);
            }
            match result {
                Ok(Ok(card)) => holder.append(&content(&card)),
                Ok(Err(error)) => {
                    holder.append(&note(&tr_f!("Could not read this commit. {error}", error = error.message())))
                }
                Err(_) => holder.append(&note(&tr("Could not read this commit."))),
            }
        }
    });
    holder.upcast()
}
