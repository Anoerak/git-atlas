//! Where a commit went: the steps from the commit being written to the first tag that has it. Read-only.

use std::rc::Rc;

use atlas_core::commit::short_hash;
use atlas_core::person::short_name;
use atlas_core::where_story::{WhereData, read_where, relative_time};
use atlas_core::{ActionError, Git};
use gtk::prelude::*;
use gtk::{gio, glib};

use super::Live;
use super::plan_view::note;
use crate::conversation::form::Form;
use crate::i18n::{n_, tr, tr_f};

pub(super) fn start(live: &Rc<Live>, hash: String) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let now = glib::real_time() / 1_000_000;
        let read = gio::spawn_blocking(move || {
            read_where(&Git::new(root).with_cancel(cancel), &hash, now).map_err(ActionError::from)
        })
        .await;
        if live.cancel.is_cancelled() {
            return;
        }
        match read.unwrap_or_else(|_| Err(ActionError::refused(tr("The action stopped unexpectedly.")))) {
            Ok(data) => show(&live, data, now),
            Err(error) if error.is_cancelled() => {}
            Err(error) => {
                crate::prompts::failed(&live.ui, &tr("Could not read where the commit went"), &error.message(), None)
            }
        }
    });
}

fn count(number: usize, one: &str) -> String {
    format!("{number} {one}{}", if number == 1 { "" } else { "s" })
}

fn step_row(step: &atlas_core::where_story::WhereStep) -> gtk::Box {
    let row = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(1).build();
    let line = gtk::Box::builder().spacing(6).build();
    let text = format!("{}{}", step.strong, step.rest);
    line.append(&gtk::Label::builder().label(text).xalign(0.0).wrap(true).css_classes(["heading"]).build());
    if let Some(chip) = &step.chip {
        line.append(
            &gtk::Label::builder()
                .label(chip)
                .css_classes(["convo-chip"])
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .max_width_chars(28)
                .build(),
        );
    }
    row.append(&line);
    row.append(&note(&step.detail));
    if step.pending {
        row.set_opacity(0.7);
    }
    row
}

fn show(live: &Rc<Live>, data: WhereData, now: i64) {
    let form = Form::new(&tr_f!("Where did {hash} go?", hash = short_hash(&data.hash)), n_("Copy"), false, 520);
    form.set_cancel_label(n_("Close"));
    form.add(
        &gtk::Label::builder()
            .label(&data.subject)
            .xalign(0.0)
            .wrap(true)
            .selectable(true)
            .css_classes(["title-4"])
            .build(),
    );
    let mut facts = vec![
        format!("{}, {}", short_name(&data.author), relative_time(data.time, now)),
        count(data.branches, "branch"),
    ];
    facts.push(count(data.tags, "tag"));
    if let Some(number) = data.pull_request {
        facts.push(tr_f!("pull request #{number}", number = number));
    }
    form.add(&note(&facts.join(" · ")));
    for step in &data.steps {
        form.add(&step_row(step));
    }
    let have = if data.have.is_empty() {
        tr("Branches that have it: none")
    } else {
        tr_f!("Branches that have it: {names}", names = data.have.join(", "))
    };
    let missing = if data.missing.is_empty() {
        tr("Branches that do not: none")
    } else {
        tr_f!("Branches that do not: {names}", names = data.missing.join(", "))
    };
    form.add(&note(&have));
    form.add(&note(&missing));
    let window = live.ui.window.clone();
    let text = data.text.clone();
    form.on_accept(move |form| {
        crate::menu::copy(&window, &text);
        form.finish(Ok(()));
    });
    form.present(&live.ui.window);
}
