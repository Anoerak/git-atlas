//! The app's settings: one object, so that the dialog, the graph, the Changes page and every picture on screen follow the same values.

mod choices;
mod dialog;
mod file;

pub use choices::{DiffLayout, FileView, PAGE_MAX, PAGE_MIN};
pub use dialog::present;

use std::path::Path;

use atlas_core::graph_filter::{BranchFilter, GraphFilter};
use gtk::glib;
use gtk::glib::prelude::*;
use gtk::subclass::prelude::*;

mod imp {
    use std::cell::{Cell, RefCell};
    use std::path::PathBuf;

    use gtk::glib;
    use gtk::glib::prelude::*;
    use gtk::subclass::prelude::*;

    use super::choices::{DiffLayout, FileView, clamp_page};
    use super::file::Prefs;
    use crate::theme::diff_colors::normalize;

    // Every property announces a change and only a change, so that a listener is not woken for a value that stayed.
    #[derive(glib::Properties)]
    #[properties(wrapper_type = super::Settings)]
    pub struct Settings {
        // Pictures from Gravatar for the authors of commits.
        #[property(get, set = Self::set_gravatar, explicit_notify)]
        pub gravatar: Cell<bool>,
        // What the graph includes. First-parent only hides what was merged in.
        #[property(get, set = Self::set_remotes, explicit_notify)]
        pub remotes: Cell<bool>,
        #[property(get, set = Self::set_tags, explicit_notify)]
        pub tags: Cell<bool>,
        #[property(get, set = Self::set_stashes, explicit_notify)]
        pub stashes: Cell<bool>,
        #[property(name = "first-parent", get, set = Self::set_first_parent, explicit_notify)]
        pub first_parent: Cell<bool>,
        // The commits the graph reads at first, and the commits "Show more commits" adds.
        #[property(name = "page-size", get, set = Self::set_page_size, explicit_notify)]
        pub page_size: Cell<u32>,
        #[property(name = "file-view", get, set = Self::set_file_view, explicit_notify, builder(FileView::Tree))]
        pub file_view: Cell<FileView>,
        #[property(name = "diff-layout", get, set = Self::set_diff_layout, explicit_notify, builder(DiffLayout::Inline))]
        pub diff_layout: Cell<DiffLayout>,
        // The diff colours picked for each appearance, as `#rrggbb`, or empty text when none is: the theme's own then stay.
        #[property(name = "diff-added-light", get, set = Self::set_diff_added_light, explicit_notify)]
        pub diff_added_light: RefCell<String>,
        #[property(name = "diff-removed-light", get, set = Self::set_diff_removed_light, explicit_notify)]
        pub diff_removed_light: RefCell<String>,
        #[property(name = "diff-added-dark", get, set = Self::set_diff_added_dark, explicit_notify)]
        pub diff_added_dark: RefCell<String>,
        #[property(name = "diff-removed-dark", get, set = Self::set_diff_removed_dark, explicit_notify)]
        pub diff_removed_dark: RefCell<String>,
        pub path: RefCell<PathBuf>,
    }

    impl Default for Settings {
        fn default() -> Self {
            let defaults = Prefs::default();
            Self {
                gravatar: Cell::new(defaults.gravatar),
                remotes: Cell::new(defaults.remotes),
                tags: Cell::new(defaults.tags),
                stashes: Cell::new(defaults.stashes),
                first_parent: Cell::new(defaults.first_parent),
                page_size: Cell::new(defaults.page_size),
                file_view: Cell::new(defaults.file_view),
                diff_layout: Cell::new(defaults.diff_layout),
                diff_added_light: RefCell::default(),
                diff_removed_light: RefCell::default(),
                diff_added_dark: RefCell::default(),
                diff_removed_dark: RefCell::default(),
                path: RefCell::default(),
            }
        }
    }

    impl Settings {
        fn assign<T: Copy + PartialEq>(&self, cell: &Cell<T>, value: T, name: &str) {
            if cell.replace(value) != value {
                self.obj().notify(name);
            }
        }

        fn assign_color(&self, cell: &RefCell<String>, value: &str, name: &str) {
            let value = normalize(value);
            if *cell.borrow() != value {
                cell.replace(value);
                self.obj().notify(name);
            }
        }

        fn set_diff_added_light(&self, value: String) {
            self.assign_color(&self.diff_added_light, &value, "diff-added-light");
        }

        fn set_diff_removed_light(&self, value: String) {
            self.assign_color(&self.diff_removed_light, &value, "diff-removed-light");
        }

        fn set_diff_added_dark(&self, value: String) {
            self.assign_color(&self.diff_added_dark, &value, "diff-added-dark");
        }

        fn set_diff_removed_dark(&self, value: String) {
            self.assign_color(&self.diff_removed_dark, &value, "diff-removed-dark");
        }

        fn set_gravatar(&self, value: bool) {
            self.assign(&self.gravatar, value, "gravatar");
        }

        fn set_remotes(&self, value: bool) {
            self.assign(&self.remotes, value, "remotes");
        }

        fn set_tags(&self, value: bool) {
            self.assign(&self.tags, value, "tags");
        }

        fn set_stashes(&self, value: bool) {
            self.assign(&self.stashes, value, "stashes");
        }

        fn set_first_parent(&self, value: bool) {
            self.assign(&self.first_parent, value, "first-parent");
        }

        fn set_page_size(&self, value: u32) {
            self.assign(&self.page_size, clamp_page(i64::from(value)), "page-size");
        }

        fn set_file_view(&self, value: FileView) {
            self.assign(&self.file_view, value, "file-view");
        }

        fn set_diff_layout(&self, value: DiffLayout) {
            self.assign(&self.diff_layout, value, "diff-layout");
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Settings {
        const NAME: &'static str = "AtlasSettings";
        type Type = super::Settings;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Settings {}
}

glib::wrapper! {
    pub struct Settings(ObjectSubclass<imp::Settings>);
}

thread_local! {
    static SHARED: Settings = Settings::open(&file::path());
}

/// The settings of this process, read from the user's config folder the first time they are asked for.
pub fn shared() -> Settings {
    SHARED.with(Settings::clone)
}

impl Settings {
    fn open(path: &Path) -> Self {
        let (settings, prefs): (Self, _) = (glib::Object::new(), file::read(path));
        settings.set_gravatar(prefs.gravatar);
        settings.set_remotes(prefs.remotes);
        settings.set_tags(prefs.tags);
        settings.set_stashes(prefs.stashes);
        settings.set_first_parent(prefs.first_parent);
        settings.set_page_size(prefs.page_size);
        settings.set_file_view(prefs.file_view);
        settings.set_diff_layout(prefs.diff_layout);
        let [added_light, removed_light, added_dark, removed_dark] = prefs.diff_colors;
        settings.set_diff_added_light(added_light);
        settings.set_diff_removed_light(removed_light);
        settings.set_diff_added_dark(added_dark);
        settings.set_diff_removed_dark(removed_dark);
        settings.imp().path.replace(path.to_path_buf());
        settings
    }

    /// Writes what is set now. The values stay in force for the session when this fails.
    pub fn save(&self) -> Result<(), String> {
        let prefs = file::Prefs {
            gravatar: self.gravatar(),
            remotes: self.remotes(),
            tags: self.tags(),
            stashes: self.stashes(),
            first_parent: self.first_parent(),
            page_size: self.page_size(),
            file_view: self.file_view(),
            diff_layout: self.diff_layout(),
            diff_colors: [self.diff_added_light(), self.diff_removed_light(), self.diff_added_dark(), self.diff_removed_dark()],
        };
        file::write(&self.imp().path.borrow(), &prefs)
    }

    /// The added and removed colours picked for an appearance, each empty when none is.
    pub fn diff_override(&self, dark: bool) -> (String, String) {
        if dark { (self.diff_added_dark(), self.diff_removed_dark()) } else { (self.diff_added_light(), self.diff_removed_light()) }
    }

    pub fn has_diff_overrides(&self) -> bool {
        [self.diff_added_light(), self.diff_removed_light(), self.diff_added_dark(), self.diff_removed_dark()].iter().any(|color| !color.is_empty())
    }

    /// Lets the theme's own green and red show again, in both appearances.
    pub fn reset_diff_colors(&self) {
        self.set_diff_added_light(String::new());
        self.set_diff_removed_light(String::new());
        self.set_diff_added_dark(String::new());
        self.set_diff_removed_dark(String::new());
    }

    /// Calls `f` when any of the four diff colours is picked or reset.
    pub fn connect_diff_colors_changed(&self, f: impl Fn(&Self) + Clone + 'static) -> Vec<glib::SignalHandlerId> {
        ["diff-added-light", "diff-removed-light", "diff-added-dark", "diff-removed-dark"]
            .into_iter()
            .map(|name| {
                let f = f.clone();
                self.connect_notify_local(Some(name), move |settings, _| f(settings))
            })
            .collect()
    }

    /// What the graph reads: every branch, and the rest as set here.
    pub fn graph_filter(&self) -> GraphFilter {
        GraphFilter { branches: BranchFilter::All, remotes: self.remotes(), tags: self.tags(), stashes: self.stashes(), first_parent: self.first_parent() }
    }

    /// Calls `f`, with the name of the setting, when a setting that changes what the graph reads is changed.
    pub fn connect_graph_changed(&self, f: impl Fn(&Self, &str) + Clone + 'static) -> Vec<glib::SignalHandlerId> {
        ["remotes", "tags", "stashes", "first-parent", "page-size"]
            .into_iter()
            .map(|name| {
                let f = f.clone();
                self.connect_notify_local(Some(name), move |settings, _| f(settings, name))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("atlas-settings-object-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder.join("settings.ini")
    }

    #[test]
    fn settings_start_from_the_file_tell_who_listens_and_save_what_is_set() {
        let path = scratch("notify");
        let settings = Settings::open(&path);
        assert!(settings.gravatar(), "on when there is no file");

        let heard = Rc::new(Cell::new(0));
        settings.connect_gravatar_notify({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 1)
        });
        settings.set_gravatar(false);
        settings.set_gravatar(false);
        assert_eq!(heard.get(), 1, "one change, one notice");
        settings.save().expect("saved");
        assert!(!Settings::open(&path).gravatar(), "a later start reads it back");
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn the_graph_filter_follows_the_four_switches_and_any_branch_stays_in() {
        let settings = Settings::open(&scratch("filter"));
        assert_eq!(settings.graph_filter(), GraphFilter::default());
        settings.set_remotes(false);
        settings.set_tags(false);
        settings.set_stashes(false);
        settings.set_first_parent(true);
        assert_eq!(settings.graph_filter(), GraphFilter { branches: BranchFilter::All, remotes: false, tags: false, stashes: false, first_parent: true });
    }

    #[test]
    fn a_graph_setting_wakes_the_graph_listener_and_a_view_setting_does_not() {
        let settings = Settings::open(&scratch("graph"));
        let heard = Rc::new(Cell::new(0));
        let _ids = settings.connect_graph_changed({
            let heard = heard.clone();
            move |_, _| heard.set(heard.get() + 1)
        });
        settings.set_file_view(FileView::List);
        settings.set_diff_layout(DiffLayout::Split);
        settings.set_gravatar(false);
        assert_eq!(heard.get(), 0);
        settings.set_remotes(false);
        settings.set_tags(false);
        settings.set_stashes(false);
        settings.set_first_parent(true);
        settings.set_page_size(250);
        settings.set_page_size(250);
        assert_eq!(heard.get(), 5);
    }

    #[test]
    fn a_picked_colour_is_kept_as_six_digits_tells_who_listens_once_and_is_saved_and_reset() {
        let path = scratch("colors");
        let settings = Settings::open(&path);
        assert!(!settings.has_diff_overrides());
        assert_eq!(settings.diff_override(true), (String::new(), String::new()));

        let heard = Rc::new(Cell::new(0));
        let _ids = settings.connect_diff_colors_changed({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 1)
        });
        settings.set_diff_added_dark("#00FF00");
        settings.set_diff_added_dark("#00ff00");
        settings.set_diff_removed_light("not a colour");
        assert_eq!(heard.get(), 1, "the same colour twice, and a text that is no colour, wake nobody");
        assert_eq!(settings.diff_override(true), ("#00ff00".to_string(), String::new()));
        assert_eq!(settings.diff_override(false), (String::new(), String::new()), "the other appearance is untouched");
        assert!(settings.has_diff_overrides());

        settings.save().expect("saved");
        assert_eq!(Settings::open(&path).diff_added_dark(), "#00ff00");
        settings.reset_diff_colors();
        assert!(!settings.has_diff_overrides());
        assert_eq!(heard.get(), 2, "one colour was picked, so one is reset");
        settings.save().expect("saved");
        assert!(!Settings::open(&path).has_diff_overrides());
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn the_page_size_is_pulled_into_its_range_by_the_setter_too() {
        let settings = Settings::open(&scratch("page"));
        settings.set_page_size(1);
        assert_eq!(settings.page_size(), PAGE_MIN);
        settings.set_page_size(1_000_000);
        assert_eq!(settings.page_size(), PAGE_MAX);
    }
}
