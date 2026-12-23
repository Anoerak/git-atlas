//! The line in the middle of the header, as status-line.swift draws it: the repository, the branch and how far it is from the remote,
//! what git is in the middle of, the changes and when it last fetched. Narrow, it drops the name and the fetch age.

mod plan;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use atlas_core::fetch_time::fetched_text;
use gtk::glib;
use gtk::prelude::*;

pub use plan::{Plan, changes_label, plain, repository};
use plan::{Item, Role};

// How often the age of the last fetch is worded again. It moves in minutes, so a half minute is never more than that late.
const TICK: Duration = Duration::from_secs(30);

fn now_ms() -> i64 {
    glib::real_time() / 1000
}

struct Inner {
    root: gtk::Box,
    lead: gtk::Box,
    core: gtk::Box,
    tail: gtk::Box,
    notes: gtk::Box,
    // The label of the fetch age and the moment behind it.
    fetched: RefCell<Option<(gtk::Label, Option<i64>)>>,
}

#[derive(Clone)]
pub struct StatusLine(Rc<Inner>);

fn dot() -> gtk::Box {
    gtk::Box::builder().css_classes(["status-dot"]).valign(gtk::Align::Center).build()
}

fn label(item: &Item) -> gtk::Label {
    let class = match item.role {
        Role::Name => Some("status-name"),
        Role::Branch => Some("status-branch"),
        Role::Ahead => Some("status-ahead"),
        Role::Behind => Some("status-behind"),
        Role::Operation => Some("status-operation"),
        Role::Caution => Some("status-caution"),
        Role::Plain | Role::Fetched => None,
    };
    let label = gtk::Label::builder().label(&item.text).build();
    if let Some(class) = class {
        label.add_css_class(class);
    }
    // The branch gives way first when the line does not fit.
    if item.role == Role::Branch {
        label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        label.set_max_width_chars(32);
    }
    label
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

fn group(items: &[Item]) -> gtk::Box {
    let row = gtk::Box::builder().spacing(8).build();
    for item in items {
        row.append(&label(item));
    }
    row
}

impl StatusLine {
    pub fn new() -> Self {
        let part = || gtk::Box::builder().spacing(8).build();
        let root = gtk::Box::builder().spacing(8).halign(gtk::Align::Center).css_classes(["status-line"]).build();
        let inner = Inner { root, lead: part(), core: part(), tail: part(), notes: part(), fetched: RefCell::new(None) };
        for piece in [&inner.lead, &inner.core, &inner.tail, &inner.notes] {
            inner.root.append(piece);
        }
        let line = StatusLine(Rc::new(inner));
        // The timer holds the line weakly: it ends with the window.
        let weak = Rc::downgrade(&line.0);
        glib::timeout_add_local(TICK, move || match weak.upgrade() {
            Some(inner) => {
                StatusLine(inner).reword();
                glib::ControlFlow::Continue
            }
            None => glib::ControlFlow::Break,
        });
        line
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.0.root
    }

    /// The parts a narrow window drops, for a breakpoint to hide.
    pub fn narrow_parts(&self) -> [&gtk::Box; 2] {
        [&self.0.lead, &self.0.tail]
    }

    pub fn set(&self, plan: &Plan) {
        let inner = &self.0;
        inner.fetched.take();
        for piece in [&inner.lead, &inner.core, &inner.tail, &inner.notes] {
            clear(piece);
        }
        if !plan.lead.is_empty() && !plan.core.is_empty() {
            inner.lead.append(&group(&plan.lead));
            inner.lead.append(&dot());
        }
        for (index, items) in plan.core.iter().enumerate() {
            if index > 0 {
                inner.core.append(&dot());
            }
            inner.core.append(&group(items));
        }
        for item in &plan.tail {
            inner.tail.append(&dot());
            let text = label(item);
            if item.role == Role::Fetched {
                inner.fetched.replace(Some((text.clone(), plan.fetched_at)));
            }
            inner.tail.append(&text);
        }
        for item in &plan.notes {
            inner.notes.append(&dot());
            inner.notes.append(&label(item));
        }
    }

    // The fetch age again, from the clock.
    fn reword(&self) {
        if let Some((label, at)) = self.0.fetched.borrow().as_ref() {
            label.set_label(&fetched_text(*at, now_ms()));
        }
    }
}
