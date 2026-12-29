//! The conversation of the selected pull request, as GitHub shows it on the pull request page, in a panel under the table: the description,
//! the comments, the reviews and their threads in the order they came, and the box that says what stands between it and a merge.
//! GitHub sends each text as cleaned HTML; it is read into blocks on the worker and drawn as widgets here, so nothing is loaded from
//! the web and no page engine is involved. Pictures are not fetched: an image shows as a link.

mod actions_model;
mod assignees_dialog;
mod body_view;
mod comment_controls;
mod compose;
mod controls;
mod ctx;
mod dock;
mod edit_dialog;
mod file_view;
pub(crate) mod form;
mod header;
mod items;
mod labels_dialog;
mod markup;
mod merge_box;
mod merge_dialog;
mod milestone_dialog;
mod model;
mod page;
mod patches;
mod projects_dialog;
mod review_dialog;
mod reviewers_dialog;
mod writes;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use atlas_github::conversation_view::Rendered;
use atlas_github::pull_actions::PullActions;
use atlas_github::pull_detail::PullRequestDetail;
use gtk::prelude::*;
use gtk::{gdk, glib};

pub use dock::Dock;

use crate::github;
use crate::i18n::{n_, tr};
use crate::pull_detail::model as detail_model;

/// How long a selection rests before the conversation is read, so that holding an arrow key down a list asks for the rows it stops on.
const SETTLE: Duration = Duration::from_millis(150);

const IDLE: &str = n_("Select a pull request to read its conversation.");
const READING: &str = n_("Reading the conversation…");

/// What the page on screen was built from, so that an answer that changes nothing does not rebuild it and lose the place in it.
struct Built {
    key: String,
    rendered: Rc<Rendered>,
    detail: Option<Rc<PullRequestDetail>>,
    actions: Option<Rc<PullActions>>,
    error: Option<String>,
}

struct Inner {
    root: gtk::Box,
    stack: gtk::Stack,
    note: gtk::Label,
    column: gtk::Box,
    scroll: gtk::ScrolledWindow,
    // The conversation and, in its place, a file of the pull request.
    files: file_view::FileView,
    model: model::Model,
    details: detail_model::Model,
    actions: actions_model::Model,
    // The line under the bar that says what a write is doing or why GitHub refused it, and whether one is on its way.
    status: gtk::Label,
    busy: Rc<Cell<bool>>,
    links: Cell<(u64, u64, u64)>,
    subject: RefCell<Option<(String, i64)>>,
    built: RefCell<Option<Built>>,
    pending: RefCell<Option<glib::SourceId>>,
    on_close: RefCell<Option<Rc<dyn Fn()>>>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        let (conversation, detail, actions) = self.links.get();
        self.model.disconnect(conversation);
        self.details.disconnect(detail);
        self.actions.disconnect(actions);
    }
}

#[derive(Clone)]
pub struct Conversation(Rc<Inner>);

fn same<T: PartialEq>(a: &Option<Rc<T>>, b: &Option<Rc<T>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => Rc::ptr_eq(a, b) || **a == **b,
        _ => false,
    }
}

impl Conversation {
    pub fn new() -> Self {
        let bar = gtk::Box::builder().spacing(4).css_classes(["convo-bar"]).build();
        bar.append(
            &gtk::Label::builder()
                .label(tr("Conversation"))
                .xalign(0.0)
                .hexpand(true)
                .margin_start(12)
                .css_classes(["convo-bar-title"])
                .build(),
        );
        let refresh = gtk::Button::builder()
            .icon_name("view-refresh-symbolic")
            .tooltip_text(tr("Read the conversation again"))
            .css_classes(["flat"])
            .build();
        let close = gtk::Button::builder()
            .icon_name("window-close-symbolic")
            .tooltip_text(tr("Close the panel"))
            .css_classes(["flat"])
            .margin_end(4)
            .build();
        bar.append(&refresh);
        bar.append(&close);
        let note = gtk::Label::builder()
            .label(tr(IDLE))
            .wrap(true)
            .justify(gtk::Justification::Center)
            .margin_start(24)
            .margin_end(24)
            .css_classes(["dim-label"])
            .build();
        let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        let clamp = adw::Clamp::builder().maximum_size(940).tightening_threshold(700).child(&column).build();
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .child(&clamp)
            .css_classes(["convo-scroll"])
            .build();
        let stack = gtk::Stack::new();
        stack.add_named(&note, Some("note"));
        stack.add_named(&scroll, Some("page"));
        let convo = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        let status = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .selectable(true)
            .visible(false)
            .margin_start(16)
            .margin_end(16)
            .margin_top(6)
            .margin_bottom(6)
            .css_classes(["convo-status"])
            .build();
        convo.append(&bar);
        convo.append(&status);
        convo.append(&stack);
        let mode = gtk::Stack::new();
        mode.add_named(&convo, Some("convo"));
        let files = file_view::FileView::new(&mode);
        let root = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        root.append(&mode);
        let (model, details, actions) = (model::shared(), detail_model::shared(), actions_model::shared());
        let view = Conversation(Rc::new(Inner {
            root,
            stack,
            note,
            column,
            scroll,
            files,
            model: model.clone(),
            details: details.clone(),
            actions: actions.clone(),
            status,
            busy: Rc::default(),
            links: Cell::new((0, 0, 0)),
            subject: RefCell::default(),
            built: RefCell::default(),
            pending: RefCell::default(),
            on_close: RefCell::default(),
        }));
        let weak = Rc::downgrade(&view.0);
        let listener = move || {
            if let Some(inner) = weak.upgrade() {
                Conversation(inner).rebuild();
            }
        };
        view.0.links.set((
            model.connect(listener.clone()),
            details.connect(listener.clone()),
            actions.connect(listener),
        ));
        refresh.connect_clicked({
            let weak = Rc::downgrade(&view.0);
            move |_| {
                if let Some(inner) = weak.upgrade() {
                    Conversation(inner).reread();
                }
            }
        });
        close.connect_clicked({
            let weak = Rc::downgrade(&view.0);
            move |_| {
                if let Some(inner) = weak.upgrade() {
                    Conversation(inner).close();
                }
            }
        });
        view.0.files.connect_close({
            let weak = Rc::downgrade(&view.0);
            move || {
                if let Some(inner) = weak.upgrade() {
                    Conversation(inner).close();
                }
            }
        });
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed({
            let weak = Rc::downgrade(&view.0);
            move |_, key, _, _| match (key == gdk::Key::Escape, weak.upgrade()) {
                (true, Some(inner)) => {
                    Conversation(inner).close();
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        view.0.root.add_controller(keys);
        view
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.root.upcast_ref()
    }

    /// Called when the user closes the panel with its button or Escape.
    pub fn connect_close(&self, f: impl Fn() + 'static) {
        self.0.on_close.replace(Some(Rc::new(f)));
    }

    /// Called with the path of the file that is open in the panel, or None when none is.
    pub fn connect_file(&self, f: impl Fn(Option<String>) + 'static) {
        self.0.files.connect_change(f);
    }

    /// A file of the pull request was chosen in the inspector: the panel shows its patch in place of the conversation.
    pub fn open_file(&self, repo: &str, number: i64, file: &atlas_core::status::FileChange) {
        if self.0.subject.borrow().as_ref() != Some(&(repo.to_string(), number)) {
            self.show(repo, number);
        }
        self.0.files.open(file);
    }

    fn close(&self) {
        let callback = self.0.on_close.borrow().clone();
        if let Some(callback) = callback {
            callback();
        }
    }

    fn cancel_wait(&self) {
        if let Some(id) = self.0.pending.take() {
            id.remove();
        }
    }

    fn load(&self, force: bool) {
        if let Some((repo, number)) = self.0.subject.borrow().clone() {
            self.0.model.load(&repo, number, force);
            self.0.details.load(&repo, number, force);
            self.0.actions.load(&repo, number, force);
        }
    }

    fn reread(&self) {
        self.load(true);
    }

    /// A pull request was selected. What was read of it shows at once; GitHub is asked when the selection has rested.
    pub fn show(&self, repo: &str, number: i64) {
        let same = self.0.subject.borrow().as_ref().is_some_and(|(known, at)| known == repo && *at == number);
        self.0.subject.replace(Some((repo.to_string(), number)));
        self.0.files.set_subject(Some((repo, number)));
        self.cancel_wait();
        self.rebuild();
        if same {
            return self.load(false);
        }
        let weak = Rc::downgrade(&self.0);
        let id = glib::timeout_add_local_once(SETTLE, move || {
            if let Some(inner) = weak.upgrade() {
                inner.pending.take();
                Conversation(inner).load(false);
            }
        });
        self.0.pending.replace(Some(id));
    }

    pub fn clear(&self) {
        self.cancel_wait();
        self.0.subject.replace(None);
        self.0.files.set_subject(None);
        self.0.built.replace(None);
        self.say(&tr(IDLE));
    }

    fn say(&self, text: &str) {
        self.0.note.set_text(text);
        self.0.stack.set_visible_child_name("note");
    }

    fn rebuild(&self) {
        let inner = &self.0;
        let Some((repo, number)) = inner.subject.borrow().clone() else { return };
        let (known, detail, actions) =
            (inner.model.known(&repo, number), inner.details.known(&repo, number), inner.actions.known(&repo, number));
        let Some(rendered) = known.value else {
            inner.built.replace(None);
            return self.say(&known.error.clone().unwrap_or_else(|| tr(READING)));
        };
        let key = format!("{repo}#{number}");
        let place = {
            let built = inner.built.borrow();
            match built.as_ref().filter(|built| built.key == key) {
                Some(built)
                    if (Rc::ptr_eq(&built.rendered, &rendered) || *built.rendered == *rendered)
                        && same(&built.detail, &detail.value)
                        && same(&built.actions, &actions.value)
                        && built.error == known.error =>
                {
                    inner.stack.set_visible_child_name("page");
                    return;
                }
                Some(_) => inner.scroll.vadjustment().value(),
                None => 0.0,
            }
        };
        let host = github::session().link().map_or_else(|| "github.com".to_string(), |link| link.host().to_string());
        let reload: Rc<dyn Fn()> = {
            let weak = Rc::downgrade(inner);
            Rc::new(move || {
                if let Some(inner) = weak.upgrade() {
                    Conversation(inner).reread();
                }
                crate::pulls::shared().refresh();
            })
        };
        let writes = writes::Writes::new(
            &repo,
            number,
            inner.root.clone().upcast(),
            inner.status.clone(),
            inner.busy.clone(),
            reload,
        );
        let page =
            page::build(&ctx::Ctx::new(&host), &rendered, detail.value.as_deref(), actions.value.as_deref(), &writes);
        if let Some(error) = &known.error {
            page.prepend(
                &gtk::Label::builder().label(error).xalign(0.0).wrap(true).css_classes(["tone-failing"]).build(),
            );
        }
        while let Some(child) = inner.column.first_child() {
            inner.column.remove(&child);
        }
        inner.column.append(&page);
        inner.stack.set_visible_child_name("page");
        let scroll = inner.scroll.clone();
        glib::idle_add_local_once(move || scroll.vadjustment().set_value(place));
        inner.built.replace(Some(Built {
            key,
            rendered,
            detail: detail.value,
            actions: actions.value,
            error: known.error,
        }));
    }
}
