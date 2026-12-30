//! The Lost and found dialog: lines of history that no branch reaches, newest first. A row opens to the message and the files, and a
//! button keeps the line on a new branch. What the dialog reads and does comes from a `Backend`, so that this file only draws.

use std::cell::Cell;
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::cancel::CancelToken;
use atlas_core::commit::short_hash;
use atlas_core::lost_found::{Detail, LostTip};
use gtk::glib;

use crate::age::{absolute_text, age_text};
use crate::i18n::{n_, tr, tr_f, tr_nf};
use crate::window::Ui;

pub(super) trait Backend {
    /// Reads every object of the repository; stopped by cancelling the token.
    fn deep(&self, cancel: CancelToken, done: Box<dyn FnOnce(Result<Vec<LostTip>, String>)>);
    fn detail(&self, hash: String, done: Box<dyn FnOnce(Result<Detail, String>)>);
    /// Gives the commit a new branch; answers with its name.
    fn keep(&self, hash: String, subject: String, done: Box<dyn FnOnce(Result<String, String>)>);
}

const INTRO: &str = n_(
    "Commits that no branch, tag, remote branch or stash reaches any more, found in the reflogs. Keep one on a new branch: the branch you are on and your files stay as they are.",
);
const DEEP_INTRO: &str = n_(
    "Every object of the repository was read, so this also has the commits of a deleted branch and a dropped stash.",
);
const NOTE: &str = n_(
    "Git forgets reflog entries after 30 to 90 days and removes unreachable commits when it cleans up. Changes that were never committed cannot be recovered.",
);

struct View {
    backend: Rc<dyn Backend>,
    list: gtk::ListBox,
    empty: gtk::Label,
    intro: gtk::Label,
    status: gtk::Label,
    deep: gtk::Button,
    spinner: gtk::Spinner,
    cancel: CancelToken,
    searched: Cell<bool>,
}

fn label(text: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).wrap(true).css_classes(classes.to_vec()).build()
}

fn clear(holder: &gtk::Box) {
    while let Some(child) = holder.first_child() {
        holder.remove(&child);
    }
}

fn show_detail(holder: &gtk::Box, result: Result<Detail, String>) {
    clear(holder);
    match result {
        Err(text) => holder.append(&label(&text, &["error"])),
        Ok(detail) => {
            let message = label(&detail.message, &[]);
            message.set_selectable(true);
            holder.append(&message);
            if detail.merge {
                holder.append(&label(&tr("A merge commit: it lists no files."), &["dim-label", "caption"]));
            }
            for (status, path) in &detail.files {
                holder.append(&label(&format!("{status}  {path}"), &["monospace", "caption"]));
            }
            if detail.more > 0 {
                holder.append(&label(&tr_f!("and {count} more files", count = detail.more), &["dim-label", "caption"]));
            }
        }
    }
}

impl View {
    fn row(self: &Rc<Self>, tip: &LostTip, now: i64, zone: &glib::TimeZone) -> adw::ExpanderRow {
        let commit = &tip.commit;
        let count = tr_nf!("{count} commit", "{count} commits", tip.commits);
        let subtitle = format!(
            "{} \u{b7} {} \u{b7} {} \u{b7} {}",
            commit.author,
            age_text(commit.time, now, zone, false),
            count,
            short_hash(&commit.hash)
        );
        let subject = if commit.subject.is_empty() { tr("No message") } else { commit.subject.clone() };
        let row = adw::ExpanderRow::builder().title(&subject).subtitle(&subtitle).use_markup(false).build();
        row.set_tooltip_text(Some(&absolute_text(commit.time, zone)));

        let copy = gtk::Button::builder()
            .icon_name("edit-copy-symbolic")
            .tooltip_text(tr("Copy the hash"))
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .build();
        let hash = commit.hash.clone();
        copy.connect_clicked(move |button| button.clipboard().set_text(&hash));
        let keep = gtk::Button::builder()
            .label(tr("Keep as branch"))
            .tooltip_text(tr("Give this commit a new branch"))
            .valign(gtk::Align::Center)
            .build();
        {
            let (view, hash, subject) = (self.clone(), commit.hash.clone(), commit.subject.clone());
            keep.connect_clicked(move |button| {
                button.set_sensitive(false);
                button.set_label(&tr("Keeping\u{2026}"));
                let (view, button) = (view.clone(), button.clone());
                let done = {
                    let (view, button) = (view.clone(), button.clone());
                    Box::new(move |result: Result<String, String>| match result {
                        Ok(name) => {
                            button.set_label(&tr("Kept"));
                            button.set_tooltip_text(Some(&name));
                            view.status
                                .set_label(&tr_f!("Kept as {name}. It is under Branches in the sidebar.", name = name));
                            view.status.remove_css_class("error");
                        }
                        Err(text) => {
                            button.set_label(&tr("Keep as branch"));
                            button.set_sensitive(true);
                            view.status.set_label(&text);
                            view.status.add_css_class("error");
                        }
                    })
                };
                view.backend.keep(hash.clone(), subject.clone(), done);
            });
        }
        row.add_suffix(&copy);
        row.add_suffix(&keep);

        // The message and the files are read when the row is first opened.
        let holder = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .margin_top(6)
            .margin_bottom(8)
            .margin_start(12)
            .margin_end(12)
            .build();
        holder.append(&label(&tr("Reading\u{2026}"), &["dim-label"]));
        row.add_row(&gtk::ListBoxRow::builder().activatable(false).selectable(false).child(&holder).build());
        let (view, hash, loaded) = (self.clone(), commit.hash.clone(), Cell::new(false));
        row.connect_expanded_notify(move |row| {
            if row.is_expanded() && !loaded.replace(true) {
                let holder = holder.clone();
                view.backend.detail(hash.clone(), Box::new(move |result| show_detail(&holder, result)));
            }
        });
        row
    }

    fn fill(self: &Rc<Self>, tips: &[LostTip]) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        let (now, zone) = (glib::real_time() / 1_000_000, glib::TimeZone::local());
        for tip in tips {
            self.list.append(&self.row(tip, now, &zone));
        }
        self.list.set_visible(!tips.is_empty());
        self.empty.set_visible(tips.is_empty());
    }

    fn search_deeper(self: &Rc<Self>) {
        self.deep.set_sensitive(false);
        self.deep.set_label(&tr("Searching\u{2026}"));
        self.spinner.start();
        self.status.set_label("");
        let view = self.clone();
        self.backend.deep(
            self.cancel.clone(),
            Box::new(move |result| {
                view.spinner.stop();
                match result {
                    Ok(tips) => {
                        view.searched.set(true);
                        view.deep.set_label(&tr("Searched"));
                        view.intro.set_label(&tr(DEEP_INTRO));
                        view.status.set_label(&if tips.is_empty() { tr("Nothing is lost.") } else { String::new() });
                        view.fill(&tips);
                    }
                    Err(text) => {
                        view.deep.set_label(&tr("Search deeper"));
                        view.deep.set_sensitive(true);
                        view.status.set_label(&text);
                        view.status.add_css_class("error");
                    }
                }
            }),
        );
    }
}

pub(super) fn show(ui: &Ui, tips: &[LostTip], backend: Rc<dyn Backend>) {
    let dialog = adw::Dialog::builder().title(tr("Lost and found")).content_width(660).content_height(520).build();
    let close = gtk::Button::with_label(&tr("Close"));
    let deep = gtk::Button::builder()
        .label(tr("Search deeper"))
        .tooltip_text(tr("Read every object of the repository. It takes longer, and finds what the reflogs forgot"))
        .build();
    let spinner = gtk::Spinner::new();
    let header = adw::HeaderBar::builder().show_start_title_buttons(false).show_end_title_buttons(false).build();
    header.pack_start(&close);
    header.pack_end(&deep);
    header.pack_end(&spinner);

    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .margin_start(14)
        .margin_end(14)
        .margin_bottom(8)
        .build();
    let intro = label(&tr(INTRO), &["dim-label"]);
    let status = label("", &[]);
    let empty = label(
        &tr("Nothing is lost that the reflogs still remember. Search deeper reads every object and can find more."),
        &["dim-label"],
    );
    empty.set_margin_start(14);
    empty.set_margin_end(14);
    let view = Rc::new(View {
        backend,
        list: list.clone(),
        empty: empty.clone(),
        intro: intro.clone(),
        status: status.clone(),
        deep: deep.clone(),
        spinner,
        cancel: CancelToken::new(),
        searched: Cell::new(false),
    });
    view.fill(tips);

    let body = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    body.append(&list);
    body.append(&empty);
    // Tab goes from one button to the next: the scroll area does not take the focus itself.
    let scroll = gtk::ScrolledWindow::builder()
        .child(&body)
        .vexpand(true)
        .focusable(false)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).build();
    for (widget, top) in [(&intro, 8), (&status, 0)] {
        widget.set_margin_start(14);
        widget.set_margin_end(14);
        widget.set_margin_top(top);
    }
    let note = label(&tr(NOTE), &["dim-label", "caption"]);
    note.set_margin_start(14);
    note.set_margin_end(14);
    note.set_margin_bottom(8);
    column.append(&intro);
    column.append(&status);
    column.append(&scroll);
    column.append(&note);
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&column));
    dialog.set_child(Some(&toolbar));

    let closing = dialog.clone();
    close.connect_clicked(move |_| {
        closing.close();
    });
    deep.connect_clicked({
        let view = view.clone();
        move |_| view.search_deeper()
    });
    // A search that is still reading stops when the dialog goes.
    dialog.connect_closed({
        let view = view.clone();
        move |_| view.cancel.cancel()
    });
    dialog.present(Some(&ui.window));
}
