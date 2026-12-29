//! Release notes: the commits one ref has and another does not, as Markdown for a changelog or a release. Read-only; the titles of
//! pull requests come from the merge commits, so nothing is asked of a host.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use atlas_core::release_notes::{NotesData, NotesGroup, NotesOptions, build_release_notes, describe_notes, read_notes};
use atlas_core::{ActionError, Git};
use gtk::prelude::*;
use gtk::{gio, glib};

use super::Live;
use super::plan_view::note;
use crate::conversation::form::{Form, text_area, text_of};
use crate::i18n::{n_, tr, tr_f};

const GROUPS: [(&str, NotesGroup); 3] =
    [(n_("Pull request"), NotesGroup::PullRequest), (n_("Author"), NotesGroup::Author), (n_("None"), NotesGroup::None)];

struct State {
    live: Rc<Live>,
    from: RefCell<String>,
    to: RefCell<String>,
    data: RefCell<Option<NotesData>>,
    options: Cell<NotesOptions>,
    // Counts the reads asked for, so that only the answer to the last one is shown.
    sequence: Cell<u32>,
    summary: gtk::Label,
    buffer: gtk::TextBuffer,
    save: gtk::Button,
}

/// From the main menu: the notes since the newest tag the branch has, or since the first other branch when there is no tag.
pub(super) fn start_latest(live: &Rc<Live>) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let tag = gio::spawn_blocking(move || {
            Git::new(root)
                .with_cancel(cancel)
                .probe(&["describe", "--tags", "--abbrev=0"])
                .map(|name| name.trim().to_string())
        })
        .await
        .ok()
        .flatten();
        if live.cancel.is_cancelled() {
            return;
        }
        let from = tag.filter(|name| !name.is_empty()).or_else(|| {
            let shown = live.shown.borrow();
            let head = shown.0.graph.head_name.clone();
            shown.0.refs.branches.iter().map(|record| record.name.clone()).find(|name| Some(name) != head.as_ref())
        });
        let from = from.or_else(|| live.shown.borrow().0.graph.head_name.clone()).unwrap_or_else(|| "HEAD".to_string());
        start(&live, from);
    });
}

pub(super) fn start(live: &Rc<Live>, from: String) {
    let to = live.shown.borrow().0.graph.head_name.clone().unwrap_or_else(|| "HEAD".to_string());
    let mut names: Vec<String> = {
        let refs = &live.shown.borrow().0.refs;
        refs.branches.iter().chain(&refs.remotes).chain(&refs.tags).map(|record| record.name.clone()).collect()
    };
    for wanted in [&from, &to] {
        if !names.contains(wanted) {
            names.insert(0, wanted.clone());
        }
    }
    let form = Form::new(n_("Release notes"), n_("Copy Markdown"), false, 760);
    form.add(&note(&tr("The commits the newer ref has and the older one does not. Titles come from the pull request merge commits, so a branch name is used when the merge has none.")));
    let model = gtk::StringList::new(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let picker = |name: &str| {
        let drop = gtk::DropDown::builder().model(&model).enable_search(true).hexpand(true).build();
        drop.set_selected(names.iter().position(|known| known == name).unwrap_or(0) as u32);
        drop
    };
    let (older, newer) = (picker(&from), picker(&to));
    let refs_row = gtk::Box::builder().spacing(8).build();
    for (label, drop) in [(tr("From (older)"), &older), (tr("To"), &newer)] {
        refs_row.append(&gtk::Label::new(Some(&label)));
        refs_row.append(drop);
    }
    form.add(&refs_row);

    let group =
        gtk::DropDown::from_strings(&GROUPS.map(|(label, _)| tr(label)).iter().map(String::as_str).collect::<Vec<_>>());
    let hash = gtk::CheckButton::builder().label(tr("Hash")).active(true).build();
    let author = gtk::CheckButton::builder().label(tr("Author")).active(true).build();
    let body = gtk::CheckButton::builder().label(tr("Message body")).build();
    let options_row = gtk::Box::builder().spacing(12).build();
    options_row.append(&gtk::Label::new(Some(&tr("Group by"))));
    for widget in [group.upcast_ref::<gtk::Widget>(), hash.upcast_ref(), author.upcast_ref(), body.upcast_ref()] {
        options_row.append(widget);
    }
    form.add(&options_row);

    let summary = note(&tr("Reading the commits."));
    form.add(&summary);
    let (scroll, buffer) = text_area("", 280, true);
    form.add(&scroll);
    let save = gtk::Button::builder().label(tr("Save…")).sensitive(false).halign(gtk::Align::Start).build();
    form.add(&save);
    form.allow(false);

    let state = Rc::new(State {
        live: live.clone(),
        from: RefCell::new(from),
        to: RefCell::new(to),
        data: RefCell::default(),
        options: Cell::new(NotesOptions::default()),
        sequence: Cell::new(0),
        summary,
        buffer: buffer.clone(),
        save: save.clone(),
    });
    let on_name = |state: &Rc<State>, drop: &gtk::DropDown, newer: bool| {
        let (state, names, form) = (state.clone(), names.clone(), form.clone());
        drop.connect_selected_notify(move |drop| {
            let Some(name) = names.get(drop.selected() as usize) else { return };
            *(if newer { state.to.borrow_mut() } else { state.from.borrow_mut() }) = name.clone();
            read(&state, &form);
        });
    };
    on_name(&state, &older, false);
    on_name(&state, &newer, true);
    let on_option = {
        let (state, group, hash, author, body) =
            (state.clone(), group.clone(), hash.clone(), author.clone(), body.clone());
        Rc::new(move || {
            let grouping =
                GROUPS.get(group.selected() as usize).map_or(NotesGroup::PullRequest, |(_, grouping)| *grouping);
            // Grouped by author, the name is already the heading of each list.
            author.set_sensitive(grouping != NotesGroup::Author);
            state.options.set(NotesOptions {
                group: grouping,
                hash: hash.is_active(),
                author: author.is_active(),
                body: body.is_active(),
            });
            render(&state);
        })
    };
    {
        let on_option = on_option.clone();
        group.connect_selected_notify(move |_| on_option());
    }
    for check in [&hash, &author, &body] {
        let on_option = on_option.clone();
        check.connect_toggled(move |_| on_option());
    }
    {
        let state = state.clone();
        let parent = live.ui.window.clone();
        save.connect_clicked(move |_| save_to_file(&state, &parent));
    }
    let (window, text_buffer) = (live.ui.window.clone(), buffer);
    form.on_accept(move |form| {
        crate::menu::copy(&window, &text_of(&text_buffer));
        form.finish(Ok(()));
    });
    form.present(&live.ui.window);
    read(&state, &form);
}

// Shows the notes for the data and options as they are now.
fn render(state: &Rc<State>) {
    let data = state.data.borrow();
    let Some(data) = data.as_ref() else { return };
    let options = state.options.get();
    let result = build_release_notes(data, &options);
    state.summary.set_label(&describe_notes(&result.summary, options.group, data.truncated).join(" "));
    state.buffer.set_text(&result.markdown);
    state.save.set_sensitive(true);
}

fn read(state: &Rc<State>, form: &Form) {
    let sequence = state.sequence.get() + 1;
    state.sequence.set(sequence);
    state.data.replace(None);
    state.summary.set_label(&tr("Reading the commits."));
    state.buffer.set_text("");
    state.save.set_sensitive(false);
    form.allow(false);
    let (state, form) = (state.clone(), form.clone());
    let (root, cancel) = (state.live.root.clone(), state.live.cancel.clone());
    let (from, to) = (state.from.borrow().clone(), state.to.borrow().clone());
    glib::spawn_future_local(async move {
        let result = gio::spawn_blocking(move || {
            read_notes(&Git::new(root).with_cancel(cancel), &from, &to).map_err(ActionError::from)
        })
        .await;
        if state.sequence.get() != sequence || state.live.cancel.is_cancelled() {
            return;
        }
        match result.unwrap_or_else(|_| Err(ActionError::refused(tr("The action stopped unexpectedly.")))) {
            Ok(data) => {
                state.data.replace(Some(data));
                render(&state);
                form.allow(true);
            }
            Err(error) => state.summary.set_label(&error.message()),
        }
    });
}

fn save_to_file(state: &Rc<State>, parent: &adw::ApplicationWindow) {
    let name = format!("release-notes-{}.md", state.to.borrow().replace('/', "-"));
    let dialog = gtk::FileDialog::builder().title(tr("Save the release notes")).initial_name(name).build();
    let (text, state) = (text_of(&state.buffer), state.clone());
    dialog.save(Some(parent), gio::Cancellable::NONE, move |chosen| {
        let Ok(file) = chosen else { return };
        let Some(path) = file.path() else { return };
        match std::fs::write(&path, text) {
            Ok(()) => state.live.ui.toast(&tr_f!("Saved {path}.", path = path.display())),
            Err(error) => state.live.ui.toast(&tr_f!("The notes could not be saved: {error}.", error = error)),
        }
    });
}
