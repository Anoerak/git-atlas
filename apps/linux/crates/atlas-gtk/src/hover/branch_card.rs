//! The card of a branch in the side panel: the last commit, where it stands against its upstream and against the main branch, a trial
//! merge, the working tree for the current branch, and the commits of the last two weeks.

use std::path::PathBuf;

use atlas_core::commit::short_hash;
use atlas_core::hover_card_text::{
    activity_text, branch_kind_text, counts_text, local_text, merge_row, started_tail, upstream_text,
};
use atlas_core::hover_cards::{BranchCard, read_branch_card};
use atlas_core::{CancelToken, Git};
use gtk::prelude::*;
use gtk::{gio, glib};

use super::parts::{column, line, note, section, separator};
use crate::age::age_text;
use crate::i18n::{n_, tr, tr_f};
use crate::icons;

const WIDTH: i32 = 340;
const BAR_WIDTH: i32 = 10;
const BAR_GAP: i32 = 3;
const BAR_HEIGHT: i32 = 26;

// One bar per two days, oldest first; a step without commits is a stub.
fn bars(counts: &[usize]) -> gtk::DrawingArea {
    let width = counts.len() as i32 * (BAR_WIDTH + BAR_GAP) - BAR_GAP;
    let area =
        gtk::DrawingArea::builder().content_width(width).content_height(BAR_HEIGHT).halign(gtk::Align::Start).build();
    let counts = counts.to_vec();
    area.set_draw_func(move |area, cr, _, height| {
        let color = area.color();
        for (index, count) in counts.iter().enumerate() {
            let bar = if *count > 0 { ((4 + count * 3) as i32).min(BAR_HEIGHT) } else { 2 };
            let alpha = if *count > 0 { 0.75 } else { 0.22 };
            cr.set_source_rgba(f64::from(color.red()), f64::from(color.green()), f64::from(color.blue()), alpha);
            cr.rectangle(
                f64::from(index as i32 * (BAR_WIDTH + BAR_GAP)),
                f64::from(height - bar),
                f64::from(BAR_WIDTH),
                f64::from(bar),
            );
            let _ = cr.fill();
        }
    });
    area
}

fn row(title: &str) -> gtk::Box {
    section(&tr(title))
}

fn head(card: &BranchCard) -> gtk::Box {
    let head = gtk::Box::builder().spacing(6).build();
    head.append(&icons::image(if card.is_remote { icons::CLOUD } else { icons::BRANCH }, 14));
    head.append(
        &gtk::Label::builder()
            .label(&card.name)
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::Middle)
            .css_classes(["heading"])
            .build(),
    );
    if card.current {
        head.append(&gtk::Label::builder().label("current").css_classes(["convo-chip"]).build());
    }
    head
}

fn content(card: &BranchCard) -> gtk::Box {
    let zone = glib::TimeZone::local();
    let now = glib::real_time() / 1_000_000;
    let body = column(WIDTH);
    body.append(&head(card));
    body.append(&line(&branch_kind_text(card), &["dim-label"]));
    body.append(&separator());

    let last = row(n_("Last commit"));
    last.append(&line(&card.subject, &[]));
    last.append(&line(
        &format!("{} \u{b7} {} \u{b7} {}", card.author, age_text(card.time, now, &zone, true), short_hash(&card.hash)),
        &["dim-label", "caption"],
    ));
    body.append(&last);

    if let (Some(base), Some(started), Some(ahead)) =
        (&card.base, card.started_time, card.base_ahead.filter(|ahead| *ahead > 0))
    {
        let started_row = row(n_("Started"));
        started_row
            .append(&line(&format!("{}, {}", age_text(started, now, &zone, true), started_tail(base, ahead)), &[]));
        body.append(&started_row);
    }
    if let Some(upstream) = &card.upstream {
        let part = row(n_("Upstream"));
        part.append(&line(&upstream_text(upstream), &[]));
        body.append(&part);
    }
    if let (Some(base), Some(ahead), Some(behind)) = (&card.base, card.base_ahead, card.base_behind) {
        let part = row(&tr_f!("Against {base}", base = base));
        part.append(&line(&counts_text(ahead, behind, base), &[]));
        body.append(&part);
    }
    if let Some(merge) = merge_row(card) {
        let part = row(n_("Merge check"));
        part.append(&line(
            &merge.text,
            &[if merge.warn { "tone-running" } else { "" }]
                .into_iter()
                .filter(|class| !class.is_empty())
                .collect::<Vec<_>>(),
        ));
        if let Some(note) = merge.note {
            part.append(&line(&tr(note), &["dim-label", "caption"]));
        }
        body.append(&part);
    }
    if let Some(local) = &card.local {
        let part = row(n_("Working tree"));
        part.append(&line(&local_text(local), &[]));
        body.append(&part);
    }
    let fortnight = row(n_("Last 14 days"));
    fortnight.append(&bars(&card.activity));
    fortnight.append(&line(&activity_text(card.activity_total), &["dim-label", "caption"]));
    body.append(&fortnight);
    body
}

/// The card of the branch `name`, as the graph names it. It says it is reading, and shows the branch when the read is done.
pub fn branch_card(root: PathBuf, cancel: CancelToken, name: String) -> gtk::Widget {
    let holder = gtk::Box::builder().orientation(gtk::Orientation::Vertical).width_request(WIDTH).build();
    holder.append(&note(&tr("Reading the branch\u{2026}")));
    glib::spawn_future_local({
        let holder = holder.clone();
        async move {
            let now = glib::real_time() / 1_000_000;
            let result =
                gio::spawn_blocking(move || read_branch_card(&Git::new(root).with_cancel(cancel), &name, now)).await;
            while let Some(child) = holder.first_child() {
                holder.remove(&child);
            }
            match result {
                Ok(Ok(card)) => holder.append(&content(&card)),
                Ok(Err(error)) => {
                    holder.append(&note(&tr_f!("Could not read this branch. {error}", error = error.message())))
                }
                Err(_) => holder.append(&note(&tr("Could not read this branch."))),
            }
        }
    });
    holder.upcast()
}
