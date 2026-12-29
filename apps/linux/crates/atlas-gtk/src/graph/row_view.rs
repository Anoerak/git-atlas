//! One row of the graph table: lanes, subject with its badges, avatar, author, hash and age.

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;

use atlas_core::badges::{BadgeKind, RefBadge};
use atlas_core::commit::short_hash;
use atlas_core::focus::BranchFocus;
use atlas_core::person::{avatar_color, short_name};
use atlas_core::{GraphRow, WipSummary};
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::lane_cell::LaneCell;
use super::{AUTHOR_WIDTH, AVATAR_SIZE, DATE_WIDTH, Entry, HASH_WIDTH, Handler, ROW_HEIGHT, RunItem, SepItem};
use crate::age::age_text;
use crate::avatars::Avatar;
use crate::i18n::{tr, tr_nf};
use crate::icons;
use crate::status_line::changes_label;
use crate::theme::graph_colors::LANES;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct RowView {
        pub lane: OnceCell<LaneCell>,
        pub badges: OnceCell<gtk::Box>,
        pub subject: OnceCell<gtk::Label>,
        pub avatar: OnceCell<Avatar>,
        pub author: OnceCell<gtk::Label>,
        pub hash: OnceCell<gtk::Label>,
        pub date: OnceCell<gtk::Label>,
        pub zone: OnceCell<glib::TimeZone>,
        pub more: OnceCell<gtk::Button>,
        // A folded run: a chip that says how many commits it holds. A heading: the day or month, and how many commits are under it.
        pub run: OnceCell<gtk::Box>,
        pub run_label: OnceCell<gtk::Label>,
        pub sep: OnceCell<gtk::Box>,
        pub sep_label: OnceCell<gtk::Label>,
        pub sep_count: OnceCell<gtk::Label>,
        pub run_hashes: RefCell<Vec<String>>,
        // What a row shows when it is not the "more" button, and what fades when the commit is outside the focused branch.
        pub columns: OnceCell<Vec<gtk::Widget>>,
        pub hash_of_row: RefCell<String>,
        pub is_wip: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RowView {
        const NAME: &'static str = "AtlasGraphRow";
        type Type = super::RowView;
        type ParentType = gtk::Box;
    }

    impl ObjectImpl for RowView {
        fn constructed(&self) {
            self.parent_constructed();
            let row = self.obj();
            row.set_orientation(gtk::Orientation::Horizontal);
            row.set_spacing(8);
            row.set_height_request(ROW_HEIGHT);
            row.add_css_class("graph-row");

            let lane = LaneCell::new();
            lane.set_valign(gtk::Align::Fill);
            // Badges first, then the subject; long badges are clipped, not allowed to push the columns after them out of line.
            let badges = gtk::Box::builder().spacing(6).valign(gtk::Align::Center).build();
            let subject = text(0, "", &[]);
            subject.set_hexpand(true);
            let middle = gtk::Box::builder().spacing(6).hexpand(true).overflow(gtk::Overflow::Hidden).build();
            middle.append(&badges);
            middle.append(&subject);
            let avatar = Avatar::new(AVATAR_SIZE);
            let author = text(AUTHOR_WIDTH, "", &["dim-label", "graph-author"]);
            let hash = text(HASH_WIDTH, "", &["dim-label", "monospace", "graph-hash"]);
            let date = text(DATE_WIDTH, "", &["dim-label", "graph-date"]);
            date.set_xalign(1.0);
            let columns = vec![
                lane.clone().upcast::<gtk::Widget>(),
                middle.clone().upcast(),
                avatar.widget().clone().upcast(),
                author.clone().upcast(),
                hash.clone().upcast(),
                date.clone().upcast(),
            ];
            for child in &columns {
                row.append(child);
            }
            let more = gtk::Button::builder()
                .label(tr("Show more commits"))
                .halign(gtk::Align::Center)
                .hexpand(true)
                .visible(false)
                .build();
            more.add_css_class("flat");
            row.append(&more);
            let run = gtk::Box::builder()
                .spacing(6)
                .valign(gtk::Align::Center)
                .halign(gtk::Align::Start)
                .hexpand(true)
                .visible(false)
                .build();
            run.add_css_class("graph-run");
            run.append(&gtk::Image::builder().icon_name("pan-end-symbolic").pixel_size(10).build());
            let run_label = gtk::Label::new(None);
            run.append(&run_label);
            let sep = gtk::Box::builder().spacing(8).valign(gtk::Align::Center).hexpand(true).visible(false).build();
            let sep_label = gtk::Label::builder().xalign(0.0).css_classes(["graph-sep"]).build();
            let sep_count = gtk::Label::builder().css_classes(["graph-sep-count"]).build();
            sep.append(&sep_label);
            sep.append(&sep_count);
            row.insert_child_after(&run, Some(&lane));
            row.insert_child_after(&sep, Some(&lane));
            let _ = (self.more.set(more), self.columns.set(columns));
            let _ = (
                self.run.set(run),
                self.run_label.set(run_label),
                self.sep.set(sep),
                self.sep_label.set(sep_label),
                self.sep_count.set(sep_count),
            );
            let _ = (
                self.lane.set(lane),
                self.badges.set(badges),
                self.subject.set(subject),
                self.avatar.set(avatar),
                self.author.set(author),
                self.hash.set(hash),
                self.date.set(date),
                self.zone.set(glib::TimeZone::local()),
            );
        }
    }

    impl WidgetImpl for RowView {}
    impl BoxImpl for RowView {}
}

glib::wrapper! {
    pub struct RowView(ObjectSubclass<imp::RowView>) @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

// A one line label of a fixed width (0 for none) that is cut with an ellipsis instead of widening its column.
pub(super) fn text(width: i32, label: &str, classes: &[&str]) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(label)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .valign(gtk::Align::Center)
        .build();
    if width > 0 {
        label.set_width_request(width);
        label.set_max_width_chars(1);
    }
    for class in classes {
        label.add_css_class(class);
    }
    label
}

fn wip_line(wip: &WipSummary) -> String {
    let parts = [
        (wip.staged, tr_nf!("{count} staged", "{count} staged", wip.staged)),
        (wip.changed, tr_nf!("{count} changed", "{count} changed", wip.changed)),
        (wip.untracked, tr_nf!("{count} untracked", "{count} untracked", wip.untracked)),
    ];
    parts.iter().filter(|(count, _)| *count > 0).map(|(_, text)| text.as_str()).collect::<Vec<_>>().join(" \u{b7} ")
}

const BADGE_ICON: i32 = 10;

// An icon for what the badge is, then the name, then a cloud when the branch is also on its remote.
fn badge(badge: &RefBadge, lane: i32) -> gtk::Box {
    let (class, icon) = match badge.kind {
        BadgeKind::Head => ("head", icons::BRANCH),
        BadgeKind::Local => ("local", icons::BRANCH),
        BadgeKind::Remote => ("remote", icons::CLOUD),
        BadgeKind::Tag => ("tag", icons::TAG),
        BadgeKind::Stash => ("stash", icons::ARCHIVE),
    };
    let pill = gtk::Box::builder().spacing(4).valign(gtk::Align::Center).css_classes(["badge", class]).build();
    pill.append(&icons::image(icon, BADGE_ICON));
    pill.append(
        &gtk::Label::builder()
            .label(&badge.label)
            .ellipsize(gtk::pango::EllipsizeMode::Middle)
            .max_width_chars(24)
            .css_classes(["monospace"])
            .build(),
    );
    if badge.both {
        pill.append(&icons::image(icons::CLOUD, BADGE_ICON));
    }
    if badge.kind == BadgeKind::Local {
        pill.add_css_class(&format!("lane-{}", usize::try_from(lane).map_or(0, |i| i % LANES)));
    }
    pill
}

impl RowView {
    /// `more` is called when the "show more commits" button of the last row is pressed.
    pub fn new(more: Handler) -> Self {
        let view: Self = glib::Object::new();
        view.imp().more.get().expect("built").connect_clicked(move |_| more.call());
        view
    }

    pub(super) fn bind(&self, entry: &Entry, now: i64, focus: Option<&Rc<BranchFocus>>) {
        let imp = self.imp();
        let columns = imp.columns.get().expect("built");
        let more = imp.more.get().expect("built");
        let (run, sep) = (imp.run.get().expect("built"), imp.sep.get().expect("built"));
        imp.hash_of_row.borrow_mut().clear();
        imp.run_hashes.borrow_mut().clear();
        run.set_visible(matches!(entry, Entry::Run(_)));
        sep.set_visible(matches!(entry, Entry::Sep(_)));
        match entry {
            Entry::Run(item) => return self.bind_run(item, now, focus),
            Entry::Sep(item) => return self.bind_sep(item, focus),
            Entry::More => {
                columns.iter().for_each(|column| column.set_visible(false));
                more.set_visible(true);
                self.set_opacity(1.0);
                return;
            }
            Entry::Row(_) => {}
        }
        let Entry::Row(item) = entry else { return };
        columns.iter().for_each(|column| column.set_visible(true));
        more.set_visible(false);
        let (row, lane_count): (&GraphRow, usize) = (&item.row, item.lane_count);
        let wip = row.wip.as_ref();
        imp.lane.get().expect("built").set(&row.lane, lane_count, wip.is_some());

        let badges = imp.badges.get().expect("built");
        while let Some(child) = badges.first_child() {
            badges.remove(&child);
        }
        if let Some(wip) = wip {
            let count = wip.staged + wip.changed + wip.untracked;
            let changes = gtk::Label::builder().label(changes_label(count)).tooltip_text(wip_line(wip)).build();
            changes.add_css_class("wip-badge");
            badges.append(&changes);
        }
        if item.pinned {
            badges.append(
                &gtk::Image::builder()
                    .icon_name("view-pin-symbolic")
                    .pixel_size(12)
                    .tooltip_text(tr("Pinned"))
                    .css_classes(["dim-label"])
                    .build(),
            );
        }
        for item in &row.badges {
            badges.append(&badge(item, row.lane.color));
        }

        let subject = imp.subject.get().expect("built");
        let uncommitted = tr("Uncommitted changes");
        subject.set_label(if wip.is_some() { &uncommitted } else { &row.subject });
        if wip.is_some() {
            subject.add_css_class("dim-label");
        } else {
            subject.remove_css_class("dim-label");
        }

        let avatar = imp.avatar.get().expect("built");
        // The uncommitted row has no author, so no picture is asked for.
        let key = if wip.is_some() { "" } else { row.avatar.as_str() };
        avatar.set(&row.author_name, key, avatar_color(&row.avatar, &row.author_name));
        imp.is_wip.set(wip.is_some());

        imp.author.get().expect("built").set_label(&if wip.is_some() {
            String::new()
        } else {
            short_name(&row.author_name)
        });
        imp.hash.get().expect("built").set_label(if wip.is_some() { "" } else { short_hash(&row.hash) });
        let date = if wip.is_some() {
            "now".to_string()
        } else {
            age_text(row.author_time, now, imp.zone.get().expect("built"), false)
        };
        imp.date.get().expect("built").set_label(&date);
        imp.hash_of_row.replace(row.hash.clone());
        self.apply_focus(focus);
    }

    // The lane runs straight through; a chip says how many commits are folded, and the date column gives the age of the newest.
    fn bind_run(&self, item: &RunItem, now: i64, focus: Option<&Rc<BranchFocus>>) {
        let imp = self.imp();
        let columns = imp.columns.get().expect("built");
        for (index, column) in columns.iter().enumerate() {
            // The lane and the date stay; the subject, avatar, author and hash go.
            column.set_visible(index == 0 || index == columns.len() - 1);
        }
        imp.more.get().expect("built").set_visible(false);
        imp.lane.get().expect("built").set_bare(&item.lane, item.lane_count);
        imp.run_label.get().expect("built").set_label(&tr_nf!("{count} commit", "{count} commits", item.hashes.len()));
        imp.date.get().expect("built").set_label(&age_text(
            item.newest_time,
            now,
            imp.zone.get().expect("built"),
            false,
        ));
        self.set_tooltip_text(Some(&tr_nf!(
            "Show this {count} commit",
            "Show these {count} commits",
            item.hashes.len()
        )));
        imp.run_hashes.replace(item.hashes.clone());
        self.apply_focus(focus);
    }

    // A heading carries the lanes on through it.
    fn bind_sep(&self, item: &SepItem, focus: Option<&Rc<BranchFocus>>) {
        let imp = self.imp();
        imp.columns.get().expect("built").iter().enumerate().for_each(|(index, column)| column.set_visible(index == 0));
        imp.more.get().expect("built").set_visible(false);
        imp.lane.get().expect("built").set_bare(&item.lane, item.lane_count);
        imp.sep_label.get().expect("built").set_label(&item.label.to_uppercase());
        imp.sep_count.get().expect("built").set_label(&item.count.to_string());
        self.set_tooltip_text(None);
        self.apply_focus(focus);
    }

    /// The hash of the commit the row shows; empty for the uncommitted row, a run, a heading and the button that reads more.
    pub(super) fn hash(&self) -> String {
        self.imp().hash_of_row.borrow().clone()
    }

    /// The row of the locked commit keeps a border.
    pub(super) fn mark_locked(&self, locked: Option<&str>) {
        let hash = self.imp().hash_of_row.borrow();
        crate::lock::mark(self, !hash.is_empty() && locked == Some(hash.as_str()));
    }

    /// The commit of a row outside the branch kept in focus fades, and so do the lanes that lead elsewhere.
    pub(super) fn apply_focus(&self, focus: Option<&Rc<BranchFocus>>) {
        let imp = self.imp();
        let hash = imp.hash_of_row.borrow();
        let run = imp.run_hashes.borrow();
        // A run fades while none of its commits belongs to the branch in focus.
        let faded = if run.is_empty() {
            !hash.is_empty() && focus.is_some_and(|focus| !focus.lights(&hash))
        } else {
            focus.is_some_and(|focus| !run.iter().any(|each| focus.lights(each)))
        };
        imp.lane.get().expect("built").set_focus(focus.cloned(), faded);
        let fade = if faded { 0.32 } else { 1.0 };
        for column in imp.columns.get().expect("built").iter().skip(1) {
            column.set_opacity(fade);
        }
        imp.run.get().expect("built").set_opacity(fade);
        // The uncommitted row has no author: its avatar stays invisible.
        if imp.is_wip.get() {
            imp.avatar.get().expect("built").widget().set_opacity(0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_uncommitted_line_leaves_out_what_is_zero() {
        assert_eq!(wip_line(&WipSummary { staged: 2, changed: 0, untracked: 1 }), "2 staged \u{b7} 1 untracked");
        assert_eq!(wip_line(&WipSummary { staged: 0, changed: 3, untracked: 0 }), "3 changed");
    }
}
