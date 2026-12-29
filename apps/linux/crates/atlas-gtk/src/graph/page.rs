//! The graph page: the table with the column of the selected commit beside it, and under both the diff of one of its files.

use std::cell::RefCell;
use std::rc::Rc;

use atlas_core::commit_detail::CommitView;
use atlas_core::diff_model::{DiffTarget, FileDiff};
use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::changes::placement::{LIST_MIN, PANEL_MIN, Placement};
use crate::details::CommitDetails;
use crate::diff::DiffPanel;
use crate::panels::Panel;

type Open = Rc<RefCell<Option<Box<dyn Fn(&DiffTarget)>>>>;

#[derive(Clone)]
pub struct GraphPage(Rc<Inner>);

struct Inner {
    widget: gtk::Paned,
    split: adw::OverlaySplitView,
    details: CommitDetails,
    panel: DiffPanel,
    placement: Placement,
    // The file of a commit whose diff is open.
    current: RefCell<Option<DiffTarget>>,
    open: Open,
}

impl GraphPage {
    pub fn new(table: &gtk::Widget) -> Self {
        let details = CommitDetails::new();
        let split = adw::OverlaySplitView::builder()
            .content(table)
            .sidebar(details.widget())
            .sidebar_position(gtk::PackType::End)
            .min_sidebar_width(280.0)
            .max_sidebar_width(460.0)
            .sidebar_width_fraction(0.3)
            .build();
        split.set_size_request(-1, LIST_MIN);
        let panel = DiffPanel::new();
        panel.widget().set_size_request(-1, PANEL_MIN);
        panel.widget().set_visible(false);
        let widget = gtk::Paned::builder()
            .orientation(gtk::Orientation::Vertical)
            .start_child(&split)
            .end_child(panel.widget())
            .resize_start_child(true)
            .resize_end_child(false)
            .shrink_start_child(false)
            .shrink_end_child(false)
            .wide_handle(true)
            .build();
        let placement = Placement::new(&widget, split.upcast_ref(), panel.widget());
        let page = GraphPage(Rc::new(Inner {
            widget,
            split,
            details,
            panel,
            placement,
            current: RefCell::default(),
            open: Rc::default(),
        }));
        page.wire();
        page
    }

    fn wire(&self) {
        let inner = &self.0;
        inner.details.connect_open({
            let page = self.clone();
            move |target| page.open_file(target)
        });
        inner.panel.connect_close({
            let page = self.clone();
            move || page.close()
        });
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed({
            let page = self.clone();
            move |_, key, _, _| {
                if key == gdk::Key::Escape && page.0.current.borrow().is_some() {
                    page.close();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        });
        inner.widget.add_controller(keys);
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.widget.upcast_ref()
    }

    /// The split that holds the table and the details column, for the button that shows and hides the column.
    pub fn split(&self) -> &adw::OverlaySplitView {
        &self.0.split
    }

    /// Called with the file of a commit the user opened. The page shows the panel at once; the diff is handed in by `diff_ready`.
    pub fn connect_open(&self, f: impl Fn(&DiffTarget) + 'static) {
        *self.0.open.borrow_mut() = Some(Box::new(f));
    }

    /// The column of the selected commit, and the keyboard on its files.
    pub fn details_panel(&self, button: &gtk::ToggleButton) -> Panel {
        let (split, toggle, details) = (self.0.split.clone(), button.clone(), self.0.details.clone());
        let shown = split.clone();
        Panel::new(
            self.0.details.widget(),
            move || shown.shows_sidebar(),
            move |on| {
                if split.shows_sidebar() != on {
                    toggle.emit_clicked();
                }
            },
            move || details.focus(),
        )
    }

    /// The panel under the table, which is there while the diff of a file of a commit is open: a key enters it and closes it.
    pub fn bottom_panel(&self) -> Panel {
        let (shown, page) = (self.clone(), self.clone());
        Panel::with_body(
            self.0.panel.widget(),
            move || shown.0.panel.widget().is_visible(),
            move |on| {
                if !on {
                    page.close();
                }
            },
        )
    }

    pub fn show_commit(&self, view: CommitView) {
        self.0.details.show(view);
    }

    pub fn clear_commit(&self) {
        self.0.details.clear();
    }

    pub fn fail_commit(&self, reason: &str) {
        self.0.details.fail(reason);
    }

    pub fn diff_ready(&self, target: &DiffTarget, result: Result<FileDiff, String>) {
        if self.0.current.borrow().as_ref() == Some(target) {
            self.0.panel.show(target, result);
        }
    }

    fn open_file(&self, target: DiffTarget) {
        let inner = &self.0;
        if let DiffTarget::Commit { hash, file, .. } = &target {
            inner.details.mark_open(Some((hash, &file.path)));
        }
        if inner.current.borrow().as_ref() == Some(&target) && inner.panel.widget().is_visible() {
            return;
        }
        inner.current.replace(Some(target.clone()));
        inner.placement.show();
        inner.panel.reading(&target);
        if let Some(f) = inner.open.borrow().as_ref() {
            f(&target);
        }
    }

    fn close(&self) {
        let inner = &self.0;
        inner.current.take();
        inner.placement.hide();
        inner.panel.forget();
        inner.details.mark_open(None);
    }
}
