//! One line of the pull request table: a group heading, or a pull request with its columns.

use std::cell::{OnceCell, RefCell};

use atlas_core::person::avatar_color;
use atlas_github::pull_request_state::pr_state;
use atlas_github::time::format_age;
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::look::{
    AVATAR_SIDE, CHECKS_WIDTH, ICON_SIZE, NUMBER_WIDTH, REPO_WIDTH, REVIEW_WIDTH, UPDATED_WIDTH, checks_look,
    counts_text, state_look,
};
use super::rows::Entry;
use crate::avatars::Avatar;
use crate::i18n::tr;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct PullRow {
        pub heading: OnceCell<gtk::Box>,
        pub chevron: OnceCell<gtk::Image>,
        pub group: OnceCell<gtk::Label>,
        pub count: OnceCell<gtk::Label>,
        pub pull: OnceCell<gtk::Box>,
        pub number: OnceCell<gtk::Label>,
        pub avatar: OnceCell<Avatar>,
        pub title: OnceCell<gtk::Label>,
        pub repo: OnceCell<gtk::Label>,
        pub state_icon: OnceCell<gtk::Image>,
        pub state_text: OnceCell<gtk::Label>,
        pub checks_icon: OnceCell<gtk::Image>,
        pub checks_text: OnceCell<gtk::Label>,
        pub updated: OnceCell<gtk::Label>,
        pub entry: RefCell<Option<Entry>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PullRow {
        const NAME: &'static str = "AtlasPullRow";
        type Type = super::PullRow;
        type ParentType = gtk::Box;
    }

    impl ObjectImpl for PullRow {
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

            let number = text(NUMBER_WIDTH, &["dim-label", "pull-number"]);
            number.set_xalign(1.0);
            let avatar = Avatar::new(AVATAR_SIDE);
            let title = text(0, &["pull-title"]);
            title.set_hexpand(true);
            let repo = text(REPO_WIDTH, &["dim-label", "pull-repo"]);
            let (state_icon, state_text) =
                (gtk::Image::builder().pixel_size(ICON_SIZE).build(), text(0, &["pull-state-text"]));
            let state = gtk::Box::builder().spacing(6).width_request(REVIEW_WIDTH).valign(gtk::Align::Center).build();
            state.append(&state_icon);
            state.append(&state_text);
            let (checks_icon, checks_text) =
                (gtk::Image::builder().pixel_size(ICON_SIZE).build(), text(0, &["pull-checks-text"]));
            let checks = gtk::Box::builder().spacing(6).width_request(CHECKS_WIDTH).valign(gtk::Align::Center).build();
            checks.append(&checks_icon);
            checks.append(&checks_text);
            let updated = text(UPDATED_WIDTH, &["dim-label", "pull-updated"]);
            updated.set_xalign(1.0);
            let pull = gtk::Box::builder().spacing(8).margin_end(12).vexpand(true).css_classes(["pull-row"]).build();
            for child in [
                number.clone().upcast::<gtk::Widget>(),
                avatar.widget().clone().upcast(),
                title.clone().upcast(),
                repo.clone().upcast(),
                state.upcast(),
                checks.upcast(),
                updated.clone().upcast(),
            ] {
                pull.append(&child);
            }
            row.append(&heading);
            row.append(&pull);
            let _ = (
                self.heading.set(heading),
                self.chevron.set(chevron),
                self.group.set(group),
                self.count.set(count),
                self.pull.set(pull),
            );
            let _ = (
                self.number.set(number),
                self.avatar.set(avatar),
                self.title.set(title),
                self.repo.set(repo),
                self.state_icon.set(state_icon),
            );
            let _ = (
                self.state_text.set(state_text),
                self.checks_icon.set(checks_icon),
                self.checks_text.set(checks_text),
                self.updated.set(updated),
            );
        }
    }

    impl WidgetImpl for PullRow {}
    impl BoxImpl for PullRow {}
}

glib::wrapper! {
    pub struct PullRow(ObjectSubclass<imp::PullRow>) @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

/// A one line label that is cut with an ellipsis; `width` is fixed unless it is 0.
pub fn text(width: i32, classes: &[&str]) -> gtk::Label {
    let label =
        gtk::Label::builder().xalign(0.0).ellipsize(gtk::pango::EllipsizeMode::End).valign(gtk::Align::Center).build();
    if width > 0 {
        label.set_width_request(width);
        label.set_max_width_chars(1);
    }
    for class in classes {
        label.add_css_class(class);
    }
    label
}

fn recolor(widget: &impl IsA<gtk::Widget>, prefix: &str, classes: &[&str], wanted: &str) {
    for class in classes {
        widget.remove_css_class(&format!("{prefix}-{class}"));
    }
    widget.add_css_class(&format!("{prefix}-{wanted}"));
}

const STATE_CLASSES: [&str; 5] = ["draft", "waiting", "changes", "approved", "open"];
const CHECKS_CLASSES: [&str; 4] = ["success", "failure", "pending", "none"];

impl PullRow {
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
        let (heading, pull) = (imp.heading.get().expect("built"), imp.pull.get().expect("built"));
        match entry {
            Entry::Heading { title, count, collapsed } => {
                heading.set_visible(true);
                pull.set_visible(false);
                imp.group.get().expect("built").set_label(&super::look::heading_text(title));
                imp.count.get().expect("built").set_label(&count.to_string());
                imp.chevron.get().expect("built").set_icon_name(Some(if *collapsed {
                    "pan-end-symbolic"
                } else {
                    "pan-down-symbolic"
                }));
            }
            Entry::Pull { pr, label, .. } => {
                heading.set_visible(false);
                pull.set_visible(true);
                imp.number.get().expect("built").set_label(&format!("#{}", pr.number));
                imp.avatar.get().expect("built").set(&pr.author, "", avatar_color("", &pr.author));
                let title = imp.title.get().expect("built");
                title.set_label(&pr.title);
                title.set_tooltip_text(Some(&pr.title));
                imp.repo.get().expect("built").set_label(label);
                let (icon, class, word) = state_look(pr_state(pr));
                let state_icon = imp.state_icon.get().expect("built");
                state_icon.set_icon_name(Some(icon));
                recolor(state_icon, "pull-state", &STATE_CLASSES, class);
                imp.state_text.get().expect("built").set_label(&tr(word));
                let (checks_icon, checks_class) = checks_look(pr.checks);
                let icon_widget = imp.checks_icon.get().expect("built");
                icon_widget.set_icon_name(checks_icon);
                icon_widget.set_visible(checks_icon.is_some());
                recolor(icon_widget, "pull-checks", &CHECKS_CLASSES, checks_class);
                let counts = imp.checks_text.get().expect("built");
                counts.set_label(&counts_text(pr));
                recolor(counts, "pull-checks", &CHECKS_CLASSES, checks_class);
                imp.updated.get().expect("built").set_label(&format_age(&pr.updated_at, now_ms));
            }
        }
    }
}
