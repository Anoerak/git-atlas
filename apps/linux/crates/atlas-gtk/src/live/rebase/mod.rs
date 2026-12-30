//! The interactive rebase editor: choose what happens to each commit of the branch, move the rows, and see where git would stop before it
//! starts. The plan lives here while the dialog is open; git is only touched when Start is pressed.

mod drop;
mod look;
mod message;
mod rows;
mod state;

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use adw::prelude::*;
use atlas_core::rebase_actions::action_for_key;
use atlas_core::rebase_check::check_rebase;
use atlas_core::rebase_model::{RebaseOptions, message_of};
use atlas_core::rebase_source::{RebaseSource, read_rebase_source};
use atlas_core::{ActionError, CancelToken, Git};
use gtk::{gdk, gio, glib};

use super::Live;
use super::actions::{Job, enqueue};
use super::plan_view::note;
use crate::conversation::form::Form;
use crate::i18n::{n_, tr, tr_f, tr_nf};
use rows::RowList;
use state::{Edit, State};

/// How long the plan rests before it is checked again, so that dragging a row does not run git for every step of the drag.
const CHECK_AFTER: Duration = Duration::from_millis(250);

pub(super) fn start(live: &Rc<Live>, onto: String) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let read = gio::spawn_blocking(move || {
            read_rebase_source(&Git::new(root).with_cancel(cancel), &onto, RebaseOptions::default())
        })
        .await;
        if live.cancel.is_cancelled() {
            return;
        }
        match read.unwrap_or_else(|_| Err(ActionError::refused(tr("The action stopped unexpectedly.")))) {
            Ok(source) => open(&live, source),
            Err(ActionError::Refused(text)) => live.ui.toast(&text),
            Err(error) if error.is_cancelled() => {}
            Err(error) => crate::prompts::failed(
                &live.ui,
                &tr("Could not open the rebase editor"),
                &error.message(),
                error.output().as_deref(),
            ),
        }
    });
}

struct Editor {
    live: Rc<Live>,
    form: Form,
    state: RefCell<State>,
    rows: RefCell<RowList>,
    list: gtk::ListBox,
    headline: gtk::Label,
    tags: adw::WrapBox,
    /// Counts the edits that asked for a check, so that only the answer to the last one is shown.
    asked: Cell<u64>,
    checking: RefCell<Option<CancelToken>>,
}

fn open(live: &Rc<Live>, mut source: RebaseSource) {
    source.label = state::display_label(&source.label);
    let form = Form::new(n_("Interactive rebase"), n_("Start Rebase"), false, 780);
    form.tall(600);
    form.add(&note(&tr_f!(
        "{branch} onto {onto}. Pick an action for each commit and drag a row to move it. The newest commit is on top.",
        branch = source.branch,
        onto = source.label
    )));
    let headline = gtk::Label::builder().xalign(0.0).wrap(true).css_classes(["heading"]).build();
    let tags = adw::WrapBox::builder().child_spacing(6).line_spacing(4).build();
    let list = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::Single).css_classes(["rebase-list"]).build();
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .min_content_height(300)
        .vexpand(true)
        .hexpand(true)
        .has_frame(true)
        .build();
    let autostash = gtk::CheckButton::builder().active(source.options.autostash).build();
    autostash.set_label(Some(&match source.stashable {
        0 => tr("Stash local changes if there are any"),
        n => {
            tr_nf!("Stash {count} changed file and bring it back", "Stash {count} changed files and bring them back", n)
        }
    }));
    let backup = gtk::CheckButton::builder().active(source.options.backup).build();
    backup.set_label(Some(&tr_f!("Keep the old branch as {name}", name = source.backup_name)));
    let options = adw::WrapBox::builder().child_spacing(18).line_spacing(4).build();
    options.append(&autostash);
    options.append(&backup);
    form.add(&headline);
    form.add(&tags);
    form.add(&scroll);
    form.add(&options);

    let editor = Rc::new_cyclic(|weak: &Weak<Editor>| {
        let state = State::new(source);
        let send: Rc<dyn Fn(Edit)> = {
            let weak = weak.clone();
            // The widget that asked may be one the change replaces, so the change waits until its handler has returned.
            Rc::new(move |edit| {
                let weak = weak.clone();
                glib::idle_add_local_once(move || {
                    if let Some(editor) = weak.upgrade() {
                        editor.edit(&edit);
                    }
                });
            })
        };
        let current: Rc<dyn Fn(&str) -> String> = {
            let weak = weak.clone();
            Rc::new(move |hash| weak.upgrade().map(|editor| editor.message_of(hash)).unwrap_or_default())
        };
        let rows = RowList::new(&list, &state, send, current);
        Editor {
            live: live.clone(),
            form: form.clone(),
            rows: RefCell::new(rows),
            state: RefCell::new(state),
            list: list.clone(),
            headline,
            tags,
            asked: Cell::new(0),
            checking: RefCell::new(None),
        }
    });

    let weak = Rc::downgrade(&editor);
    for (button, stash) in [(&autostash, true), (&backup, false)] {
        let weak = weak.clone();
        button.connect_toggled(move |button| {
            if let Some(editor) = weak.upgrade() {
                let mut state = editor.state.borrow_mut();
                if stash {
                    state.options.autostash = button.is_active()
                } else {
                    state.options.backup = button.is_active()
                }
            }
        });
    }
    let keys = gtk::EventControllerKey::new();
    {
        let weak = weak.clone();
        keys.connect_key_pressed(move |_, key, _, modifiers| match weak.upgrade() {
            Some(editor) => editor.key(key, modifiers),
            None => glib::Propagation::Proceed,
        });
    }
    list.add_controller(keys);
    {
        let (listed, moved) = (weak.clone(), weak.clone());
        drop::drop_target(
            &list,
            Rc::new(move || listed.upgrade().map(|editor| editor.rows.borrow().rows()).unwrap_or_default()),
            Rc::new(move |hash, before| {
                if let Some(editor) = moved.upgrade() {
                    editor.edit(&Edit::Move(hash, before));
                }
            }),
        );
    }
    {
        let weak = weak.clone();
        editor.form.on_accept(move |form| {
            let Some(editor) = weak.upgrade() else { return };
            let run = {
                let state = editor.state.borrow();
                if let Some(problem) = state.problem() {
                    return form.fail(&problem);
                }
                state.run()
            };
            editor.stop_check();
            form.finish(Ok(()));
            enqueue(&editor.live, Job::Rebase(run));
        });
    }
    // Every handler holds the editor weakly, so this slot keeps it alive while the dialog is open and lets it go when it closes.
    let keep = Rc::new(RefCell::new(Some(editor.clone())));
    editor.form.on_closed(move || {
        if let Some(editor) = keep.borrow_mut().take() {
            editor.stop_check();
        }
    });
    editor.check_later();
    editor.refresh();
    let first = editor.rows.borrow().first_editable(&editor.state.borrow());
    if let Some(row) = &first {
        list.select_row(Some(row));
    }
    editor.form.present_focused(&live.ui.window, first.as_ref().map(|row| row.upcast_ref::<gtk::Widget>()));
}

impl Editor {
    /// The message the plan holds for a commit now, or the one it has.
    fn message_of(&self, hash: &str) -> String {
        let state = self.state.borrow();
        match (state.plan.messages.get(hash), state.index.get(hash)) {
            (Some(text), _) => text.clone(),
            (None, Some(commit)) => message_of(commit),
            (None, None) => String::new(),
        }
    }

    fn edit(self: &Rc<Self>, edit: &Edit) {
        if self.state.borrow_mut().apply(edit) {
            self.check_later();
            self.refresh();
        }
    }

    /// Shows the plan: the rows, the headline and the tags, and whether Start can be pressed.
    fn refresh(&self) {
        let state = self.state.borrow();
        self.rows.borrow_mut().sync(&state);
        let problem = state.problem();
        self.headline.set_label(problem.as_deref().unwrap_or(&state.headline()));
        if problem.is_some() {
            self.headline.add_css_class("tone-failing");
        } else {
            self.headline.remove_css_class("tone-failing");
        }
        self.form.allow(problem.is_none());
        self.tags.remove_all();
        for tag in state.tags() {
            self.tags.append(&look::chip(&tag));
        }
    }

    fn stop_check(&self) {
        self.asked.set(self.asked.get() + 1);
        if let Some(token) = self.checking.take() {
            token.cancel();
        }
    }

    /// Checks the plan on a copy after a short rest.
    fn check_later(self: &Rc<Self>) {
        self.stop_check();
        let asked = self.asked.get();
        self.state.borrow_mut().checking = true;
        let editor = self.clone();
        glib::timeout_add_local_once(CHECK_AFTER, move || editor.check_now(asked));
    }

    fn check_now(self: &Rc<Self>, asked: u64) {
        if self.asked.get() != asked || self.live.cancel.is_cancelled() {
            return;
        }
        let token = CancelToken::new();
        self.checking.replace(Some(token.clone()));
        let (onto, steps) = {
            let state = self.state.borrow();
            (state.source.base.hash.clone(), state.plan.steps(&state.index))
        };
        let root = self.live.root.clone();
        let editor = self.clone();
        glib::spawn_future_local(async move {
            let done =
                gio::spawn_blocking(move || check_rebase(&Git::new(root).with_cancel(token), &onto, &steps)).await;
            if editor.asked.get() != asked || editor.live.cancel.is_cancelled() {
                return;
            }
            {
                let mut state = editor.state.borrow_mut();
                // A check that failed shows nothing: the rebase itself says what is wrong when it runs.
                state.check = done.ok().and_then(Result::ok);
                state.checking = false;
            }
            editor.refresh();
        });
    }

    /// The letters of the actions set the action of the row that is selected; Alt with an arrow moves it.
    fn key(self: &Rc<Self>, key: gdk::Key, modifiers: gdk::ModifierType) -> glib::Propagation {
        let typing = self
            .list
            .root()
            .and_then(|root| root.focus())
            .is_some_and(|focus| focus.is::<gtk::Text>() || focus.is::<gtk::TextView>());
        let Some(hash) = self.rows.borrow().selected().filter(|_| !typing) else { return glib::Propagation::Proceed };
        let others = gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK;
        if modifiers.contains(gdk::ModifierType::ALT_MASK) {
            let up = match key {
                gdk::Key::Up => true,
                gdk::Key::Down => false,
                _ => return glib::Propagation::Proceed,
            };
            self.edit(&Edit::Step(hash, up));
            return glib::Propagation::Stop;
        }
        if modifiers.intersects(others) {
            return glib::Propagation::Proceed;
        }
        let action = key.to_unicode().and_then(action_for_key);
        match action {
            Some(action) if self.state.borrow().plan.actions.contains_key(&hash) => {
                self.edit(&Edit::Action(hash, action));
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    }
}
