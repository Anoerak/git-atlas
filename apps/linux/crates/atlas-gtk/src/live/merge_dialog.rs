//! Merging into the branch that is checked out: the dialog tries the merge on a copy first and says what it would bring, whether it would
//! conflict and what the uncommitted work has to do with it. Nothing changes until the button is pressed.

use std::cell::RefCell;
use std::rc::Rc;

use atlas_core::compare_model::MergePreview;
use atlas_core::merge_rows::{MergeState, merge_blocked, merge_rows, merge_subtitle};
use atlas_core::merge_text::{fast_forward_hint, merge_confirm_label, staged_block};
use atlas_core::read_compare::read_merge_preview;
use atlas_core::ref_actions::{MergeMode, RefAction};
use atlas_core::{ActionError, Git};
use gtk::prelude::*;
use gtk::{gio, glib};

use super::Live;
use super::actions::{Job, enqueue};
use super::merge_view::{SubtitleView, fill};
use crate::conversation::form::Form;
use crate::i18n::{n_, tr, tr_f};

enum Loaded {
    Reading,
    Failed(String),
    Ready(Box<MergePreview>),
}

impl Loaded {
    fn state(&self) -> MergeState<'_> {
        match self {
            Self::Reading => MergeState::Reading,
            Self::Failed(text) => MergeState::Failed(text),
            Self::Ready(preview) => MergeState::Ready(preview),
        }
    }

    fn preview(&self) -> Option<&MergePreview> {
        match self {
            Self::Ready(preview) => Some(preview),
            _ => None,
        }
    }
}

/// The parts that change when the answer arrives or the way of merging is chosen.
#[derive(Clone)]
struct Parts {
    form: Form,
    subtitle: Rc<SubtitleView>,
    rows: gtk::Box,
    forward: gtk::CheckButton,
    forward_hint: gtk::Label,
    merge_commit: gtk::CheckButton,
}

impl Parts {
    fn mode(&self) -> MergeMode {
        if self.merge_commit.is_active() { MergeMode::NoFastForward } else { MergeMode::FastForward }
    }

    fn show(&self, loaded: &Loaded) {
        let (state, mode) = (loaded.state(), self.mode());
        fill(&self.rows, &merge_rows(state, mode));
        let reading = matches!(loaded, Loaded::Reading);
        let mut subtitle = merge_subtitle(state);
        if reading {
            subtitle.text.clear();
        }
        self.subtitle.show(&subtitle);
        self.forward_hint.set_label(&fast_forward_hint(loaded.preview()));
        self.form.set_verb(&merge_confirm_label(loaded.preview()));
        self.form.allow(!merge_blocked(state, mode));
        self.form.set_hint(loaded.preview().and_then(|preview| staged_block(preview, mode)).as_deref());
    }
}

pub(super) fn start(live: &Rc<Live>, target: String, name: String, into: String) {
    // The bar holds the two buttons, and the button says "Merge, then resolve 3 conflicts": the sentence goes in the body.
    let form = Form::new(n_("Merge"), n_("Merge"), false, 520);
    form.tall(400);
    form.add(
        &gtk::Label::builder()
            .label(tr_f!("Merge {name} into {into}", name = name, into = into))
            .xalign(0.0)
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .selectable(true)
            .css_classes(["title-4"])
            .build(),
    );
    form.add(&super::plan_view::note(&tr("Nothing in your repository changes until you press Merge.")));
    let subtitle = Rc::new(SubtitleView::new());
    form.add(&subtitle.widget);
    let rows =
        gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).margin_top(4).margin_bottom(4).build();
    let scroll = gtk::ScrolledWindow::builder()
        .child(&rows)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_height(90)
        .build();
    form.add(&scroll);

    let forward = gtk::CheckButton::builder().label(tr("Fast-forward when possible")).active(true).build();
    let forward_hint = super::plan_view::note("");
    let merge_commit = gtk::CheckButton::builder().label(tr("Always create a merge commit")).group(&forward).build();
    let commit_hint = super::plan_view::note("git merge --no-ff");
    // A hint under a radio button is not for selecting: Tab would stop on it and paint it as selected text.
    forward_hint.set_selectable(false);
    commit_hint.set_selectable(false);
    for (button, hint) in [(&forward, &forward_hint), (&merge_commit, &commit_hint)] {
        let option = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        hint.set_margin_start(26);
        option.append(button);
        option.append(hint);
        form.add(&option);
    }

    let parts = Parts { form: form.clone(), subtitle, rows, forward, forward_hint, merge_commit };
    let loaded = Rc::new(RefCell::new(Loaded::Reading));
    parts.show(&loaded.borrow());
    for button in [&parts.forward, &parts.merge_commit] {
        let (parts, loaded) = (parts.clone(), loaded.clone());
        button.connect_toggled(move |_| parts.show(&loaded.borrow()));
    }
    let (queue, picked, parts_run) = (live.clone(), target.clone(), parts.clone());
    form.on_accept(move |form| {
        form.finish(Ok(()));
        enqueue(&queue, Job::Ref(RefAction::Merge { target: picked.clone(), mode: parts_run.mode() }));
    });
    form.present(&live.ui.window);

    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let read = gio::spawn_blocking(move || {
            read_merge_preview(&Git::new(root).with_cancel(cancel), "HEAD", &target).map_err(ActionError::from)
        })
        .await;
        if live.cancel.is_cancelled() {
            return;
        }
        let answer = match read.unwrap_or_else(|_| Err(ActionError::refused(tr("The action stopped unexpectedly.")))) {
            Ok(preview) => Loaded::Ready(Box::new(preview)),
            Err(error) if error.is_cancelled() => return,
            Err(error) => Loaded::Failed(error.message()),
        };
        *loaded.borrow_mut() = answer;
        parts.show(&loaded.borrow());
    });
}
