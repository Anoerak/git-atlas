//! A file of the pull request opened in the panel in place of the conversation: its patch, as the diff panel shows a file. The patches of
//! all the files come in one read when the first file is opened and are kept for a while, so that the next file shows at once.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use atlas_core::diff_model::DiffTarget;
use atlas_core::status::FileChange;

use super::patches;
use crate::diff::DiffPanel;
use crate::i18n::tr_f;

type Change = Rc<dyn Fn(Option<String>)>;

struct Inner {
    panel: DiffPanel,
    mode: gtk::Stack,
    model: patches::Model,
    link: Cell<u64>,
    subject: RefCell<Option<(String, i64)>>,
    file: RefCell<Option<FileChange>>,
    on_change: RefCell<Option<Change>>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        self.model.disconnect(self.link.get());
    }
}

#[derive(Clone)]
pub struct FileView(Rc<Inner>);

impl FileView {
    /// The diff panel is added to `mode` as its page "file", beside the conversation.
    pub fn new(mode: &gtk::Stack) -> Self {
        let panel = DiffPanel::new();
        mode.add_named(panel.widget(), Some("file"));
        let model = patches::shared();
        let view = FileView(Rc::new(Inner {
            panel,
            mode: mode.clone(),
            model: model.clone(),
            link: Cell::new(0),
            subject: RefCell::default(),
            file: RefCell::default(),
            on_change: RefCell::default(),
        }));
        view.0.panel.connect_back({
            let weak = Rc::downgrade(&view.0);
            move || {
                if let Some(inner) = weak.upgrade() {
                    FileView(inner).close();
                }
            }
        });
        let weak = Rc::downgrade(&view.0);
        view.0.link.set(model.connect(move || {
            if let Some(inner) = weak.upgrade() {
                FileView(inner).refresh();
            }
        }));
        view
    }

    /// Called when the close button of the diff panel is pressed: that closes the whole panel, as on macOS.
    pub fn connect_close(&self, f: impl Fn() + 'static) {
        self.0.panel.connect_close(f);
    }

    /// Called with the path of the file that is open, or None when none is: the list of files marks the open one.
    pub fn connect_change(&self, f: impl Fn(Option<String>) + 'static) {
        self.0.on_change.replace(Some(Rc::new(f)));
    }

    fn announce(&self) {
        let path = self.0.file.borrow().as_ref().map(|file| file.path.clone());
        let callback = self.0.on_change.borrow().clone();
        if let Some(callback) = callback {
            callback(path);
        }
    }

    /// The pull request the panel is about. Another one closes the file, as a new selection does on macOS.
    pub fn set_subject(&self, subject: Option<(&str, i64)>) {
        let subject = subject.map(|(repo, number)| (repo.to_string(), number));
        if *self.0.subject.borrow() != subject {
            self.close();
            self.0.subject.replace(subject);
        }
    }

    pub fn open(&self, file: &FileChange) {
        let Some((repo, number)) = self.0.subject.borrow().clone() else { return };
        self.0.file.replace(Some(file.clone()));
        self.0.mode.set_visible_child_name("file");
        self.0.model.load(&repo, number, false);
        self.refresh();
        self.announce();
    }

    pub fn close(&self) {
        if self.0.file.take().is_some() {
            self.0.panel.forget();
            self.0.mode.set_visible_child_name("convo");
            self.announce();
        }
    }

    fn refresh(&self) {
        let (Some((repo, number)), Some(file)) = (self.0.subject.borrow().clone(), self.0.file.borrow().clone()) else {
            return;
        };
        let origin = tr_f!("Pull request #{number}", number = number);
        let target = |file: FileChange| DiffTarget::Remote { origin: origin.clone(), file };
        let known = self.0.model.known(&repo, number);
        match (known.value, known.error) {
            (Some(files), _) => match files.iter().find(|patch| patch.path == file.path) {
                Some(patch) => self.0.panel.show(&target(patch.change()), Ok(patch.diff())),
                None => self.0.panel.show(
                    &target(file),
                    Err(tr_f!(
                        "{service} does not list this file in the pull request.",
                        service = atlas_github::hosts::service()
                    )),
                ),
            },
            (None, Some(error)) => self.0.panel.show(&target(file), Err(error)),
            (None, None) => self.0.panel.reading(&target(file)),
        }
    }
}
