//! One line of the inbox table: a day heading, or a thread with its columns.

use std::cell::{OnceCell, RefCell};

use atlas_github::time::format_age;
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::rows::Entry;
use crate::i18n::tr;
use crate::icons;
use crate::pulls::look::{ICON_SIZE, REPO_WIDTH, UPDATED_WIDTH};
use crate::pulls::row_view::text;

pub const DOT_WIDTH: i32 = 22;
pub const TYPE_WIDTH: i32 = 26;
pub const REASON_WIDTH: i32 = 190;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct InboxRow {
        pub heading: OnceCell<gtk::Box>,
        pub chevron: OnceCell<gtk::Image>,
        pub group: OnceCell<gtk::Label>,
        pub count: OnceCell<gtk::Label>,
        pub thread: OnceCell<gtk::Box>,
        pub dot: OnceCell<gtk::Box>,
        pub kind: OnceCell<gtk::Image>,
        pub repo: OnceCell<gtk::Label>,
        pub subject: OnceCell<gtk::Label>,
        pub reason: OnceCell<gtk::Label>,
        pub updated: OnceCell<gtk::Label>,
        pub entry: RefCell<Option<Entry>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for InboxRow {
        const NAME: &'static str = "AtlasInboxRow";
        type Type = super::InboxRow;
        type ParentType = gtk::Box;
    }

    impl ObjectImpl for InboxRow {
        fn constructed(&self) {
            self.parent_constructed();
            let row = self.obj();
            row.set_orientation(gtk::Orientation::Vertical);

            let chevron = gtk::Image::from_icon_name("pan-down-symbolic");
            let group = text(0, &["group-title"]);
            group.set_hexpand(true);
            let count = text(0, &["dim-label", "group-count"]);
            // The line is a vertical box, so what is in it takes the height of its row (vexpand) and its parts centre inside.
            let heading = gtk::Box::builder()
                .spacing(6)
                .margin_start(12)
                .margin_end(12)
                .vexpand(true)
                .css_classes(["pull-heading"])
                .build();
            for child in [chevron.clone().upcast::<gtk::Widget>(), group.clone().upcast(), count.clone().upcast()] {
                heading.append(&child);
            }

            let dot = gtk::Box::builder()
                .width_request(8)
                .height_request(8)
                .margin_start((DOT_WIDTH - 8) / 2)
                .valign(gtk::Align::Center)
                .css_classes(["inbox-dot"])
                .build();
            let dot_cell =
                gtk::Box::builder().width_request(DOT_WIDTH).hexpand(false).halign(gtk::Align::Start).build();
            dot_cell.append(&dot);
            let kind = gtk::Image::builder()
                .pixel_size(ICON_SIZE)
                .width_request(TYPE_WIDTH)
                .css_classes(["dim-label"])
                .build();
            let repo = text(REPO_WIDTH, &["dim-label", "pull-repo"]);
            let subject = text(0, &["pull-title", "inbox-subject"]);
            subject.set_hexpand(true);
            let reason = text(REASON_WIDTH, &["pull-state-text", "inbox-reason"]);
            let updated = text(UPDATED_WIDTH, &["dim-label", "pull-updated"]);
            updated.set_xalign(1.0);
            let thread = gtk::Box::builder().spacing(8).margin_end(12).vexpand(true).css_classes(["pull-row"]).build();
            for child in [
                dot_cell.upcast::<gtk::Widget>(),
                kind.clone().upcast(),
                repo.clone().upcast(),
                subject.clone().upcast(),
                reason.clone().upcast(),
                updated.clone().upcast(),
            ] {
                thread.append(&child);
            }
            row.append(&heading);
            row.append(&thread);
            let _ = (
                self.heading.set(heading),
                self.chevron.set(chevron),
                self.group.set(group),
                self.count.set(count),
                self.thread.set(thread),
            );
            let _ = (
                self.dot.set(dot),
                self.kind.set(kind),
                self.repo.set(repo),
                self.subject.set(subject),
                self.reason.set(reason),
                self.updated.set(updated),
            );
        }
    }

    impl WidgetImpl for InboxRow {}
    impl BoxImpl for InboxRow {}
}

glib::wrapper! {
    pub struct InboxRow(ObjectSubclass<imp::InboxRow>) @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

/// The icon of a kind of thread.
pub fn type_icon(kind: &str) -> &'static str {
    match kind {
        "PullRequest" => icons::BRANCH,
        "Issue" => "dialog-warning-symbolic",
        "CheckSuite" => "media-playback-start-symbolic",
        "Commit" => "media-record-symbolic",
        "Release" => icons::TAG,
        "Discussion" => "chat-message-new-symbolic",
        _ => "preferences-system-notifications-symbolic",
    }
}

impl InboxRow {
    pub fn new() -> Self {
        glib::Object::new()
    }

    pub fn entry(&self) -> Option<Entry> {
        self.imp().entry.borrow().clone()
    }

    /// Shows `entry`. A row is made once and shown again for other entries as the list scrolls.
    pub fn bind(&self, entry: &Entry, now_ms: i64) {
        let imp = self.imp();
        imp.entry.replace(Some(entry.clone()));
        let (heading, thread) = (imp.heading.get().expect("built"), imp.thread.get().expect("built"));
        match entry {
            Entry::Heading { title, count, collapsed } => {
                heading.set_visible(true);
                thread.set_visible(false);
                imp.group.get().expect("built").set_label(&tr(title));
                imp.count.get().expect("built").set_label(&count.to_string());
                imp.chevron.get().expect("built").set_icon_name(Some(if *collapsed {
                    "pan-end-symbolic"
                } else {
                    "pan-down-symbolic"
                }));
            }
            Entry::Thread { item, label, reason } => {
                heading.set_visible(false);
                thread.set_visible(true);
                // The dot keeps its place when it is hidden, so that the columns line up.
                imp.dot.get().expect("built").set_opacity(if item.unread { 1.0 } else { 0.0 });
                imp.kind.get().expect("built").set_icon_name(Some(type_icon(&item.subject_type)));
                imp.repo.get().expect("built").set_label(label);
                let subject = imp.subject.get().expect("built");
                subject.set_label(&item.title);
                subject.set_tooltip_text(Some(&item.title));
                if item.unread {
                    subject.add_css_class("inbox-unread");
                } else {
                    subject.remove_css_class("inbox-unread");
                }
                imp.reason.get().expect("built").set_label(reason);
                imp.updated.get().expect("built").set_label(&format_age(&item.updated_at, now_ms));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_thread_has_an_icon_and_the_known_ones_differ() {
        let kinds = ["PullRequest", "Issue", "CheckSuite", "Commit", "Release", "Discussion"];
        let icons: Vec<_> = kinds.iter().map(|kind| type_icon(kind)).collect();
        for (index, icon) in icons.iter().enumerate() {
            assert!(icons.iter().skip(index + 1).all(|other| other != icon), "{icon}");
        }
        assert_eq!(type_icon("Gist"), "preferences-system-notifications-symbolic");
    }
}
