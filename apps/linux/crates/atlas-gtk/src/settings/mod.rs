//! The app's settings: one object, so that the dialog, the graph, the Changes page and every picture on screen follow the same values.

mod choices;
mod dialog;
mod file;
mod kinds;
mod panes;
mod rows;

pub use choices::{
    DiffLayout, FileView, HOVER_DELAY_MAX, HOVER_DELAY_MIN, INBOX_REFRESH, PAGE_MAX, PAGE_MIN, PULLS_REFRESH, RUN_MAX,
    RUN_MIN,
};
pub use dialog::present;

use std::path::Path;

use atlas_core::graph_filter::{BranchFilter, GraphFilter};
use gtk::glib;
use gtk::glib::prelude::*;
use gtk::subclass::prelude::*;

mod imp {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use atlas_core::assist_tools::Provider;

    use gtk::glib;
    use gtk::glib::prelude::*;
    use gtk::subclass::prelude::*;

    use super::choices::{
        DiffLayout, FileView, clamp_hover_delay, clamp_inbox_refresh, clamp_page, clamp_pulls_refresh, clamp_run_length,
    };
    use super::file::Prefs;
    use crate::theme::diff_colors::normalize;

    // Every property announces a change and only a change, so that a listener is not woken for a value that stayed.
    #[derive(glib::Properties)]
    #[properties(wrapper_type = super::Settings)]
    pub struct Settings {
        // Pictures from Gravatar for the authors of commits.
        #[property(get, set = Self::set_gravatar, explicit_notify)]
        pub gravatar: Cell<bool>,
        // Whether the app stays running when its last window closes.
        #[property(get, set = Self::set_keep_running, explicit_notify)]
        pub keep_running: Cell<bool>,
        // Whether the notices are sent.
        #[property(get, set = Self::set_notifications, explicit_notify)]
        pub notifications: Cell<bool>,
        // Whether the shell widget (the notch) is shown, and the tray icon.
        #[property(get, set = Self::set_widget, explicit_notify)]
        pub widget: Cell<bool>,
        #[property(get, set = Self::set_tray, explicit_notify)]
        pub tray: Cell<bool>,
        // Whether the shell widget shows the live activities, and which kinds of them (see `kinds`).
        #[property(get, set = Self::set_activities, explicit_notify)]
        pub activities: Cell<bool>,
        #[property(name = "activity-kinds", get, set = Self::set_activity_kinds, explicit_notify)]
        pub activity_kinds: RefCell<String>,
        // What the graph includes. First-parent only hides what was merged in.
        #[property(get, set = Self::set_remotes, explicit_notify)]
        pub remotes: Cell<bool>,
        #[property(get, set = Self::set_tags, explicit_notify)]
        pub tags: Cell<bool>,
        #[property(get, set = Self::set_stashes, explicit_notify)]
        pub stashes: Cell<bool>,
        #[property(name = "first-parent", get, set = Self::set_first_parent, explicit_notify)]
        pub first_parent: Cell<bool>,
        // How the list draws what the graph read: plain commits folded into one line, and a heading for each day, week and month.
        #[property(name = "collapse-runs", get, set = Self::set_collapse_runs, explicit_notify)]
        pub collapse_runs: Cell<bool>,
        #[property(name = "run-length", get, set = Self::set_run_length, explicit_notify)]
        pub run_length: Cell<u32>,
        #[property(name = "date-headings", get, set = Self::set_date_headings, explicit_notify)]
        pub date_headings: Cell<bool>,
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
        // Whether the graph page shows the column with the selected commit.
        #[property(name = "commit-details", get, set = Self::set_commit_details, explicit_notify)]
        pub commit_details: Cell<bool>,
        // Whether the pull request and inbox pages show the column with the selected pull request.
        #[property(name = "pull-details", get, set = Self::set_pull_details, explicit_notify)]
        pub pull_details: Cell<bool>,
        // Whether the sidebar leaves out the branches that are merged into the one checked out.
        #[property(name = "hide-merged", get, set = Self::set_hide_merged, explicit_notify)]
        pub hide_merged: Cell<bool>,
        #[property(name = "flat-branches", get, set = Self::set_flat_branches, explicit_notify)]
        pub flat_branches: Cell<bool>,
        #[property(name = "quiet-until", get, set = Self::set_quiet_until, explicit_notify)]
        pub quiet_until: Cell<i64>,
        // Whether a branch rewritten here may be force pushed, with a lease.
        #[property(name = "allow-force-push", get, set = Self::set_allow_force_push, explicit_notify)]
        pub allow_force_push: Cell<bool>,
        // Whether signing in asks for the project scope as well.
        #[property(name = "github-projects", get, set = Self::set_github_projects, explicit_notify)]
        pub github_projects: Cell<bool>,
        // The assistant that writes commit messages and the text of pull requests: shown or not, asked about before it sends, and which
        // tool runs it. The provider is the id of one of the four tools, or "custom" for a command of the person's own. The model and the
        // path are the person's own for each tool, so switching the provider never hands one tool another's model name.
        #[property(name = "hover-cards", get, set = Self::set_hover_cards, explicit_notify)]
        pub hover_cards: Cell<bool>,
        #[property(name = "hover-delay", get, set = Self::set_hover_delay, explicit_notify)]
        pub hover_delay: Cell<u32>,
        #[property(name = "assist-enabled", get, set = Self::set_assist_enabled, explicit_notify)]
        pub assist_enabled: Cell<bool>,
        #[property(name = "assist-confirm", get, set = Self::set_assist_confirm, explicit_notify)]
        pub assist_confirm: Cell<bool>,
        #[property(name = "assist-provider", get, set = Self::set_assist_provider, explicit_notify)]
        pub assist_provider: RefCell<String>,
        pub assist_models: RefCell<BTreeMap<String, String>>,
        pub assist_paths: RefCell<BTreeMap<String, String>>,
        #[property(name = "assist-command", get, set = Self::set_assist_command, explicit_notify)]
        pub assist_command: RefCell<String>,
        #[property(name = "guide-seen", get, set = Self::set_guide_seen, explicit_notify)]
        pub guide_seen: Cell<bool>,
        // The host the saved token belongs to; empty text is github.com. The token itself is in the Secret Service, never here.
        #[property(name = "github-host", get, set = Self::set_github_host, explicit_notify)]
        pub github_host: RefCell<String>,
        // The client ID of an OAuth app with the device flow on; empty hides the sign-in with the browser.
        #[property(name = "github-client-id", get, set = Self::set_github_client_id, explicit_notify)]
        pub github_client_id: RefCell<String>,
        // The app icon variant and the look, by id; empty is the first of each (see `icon_variants` and `looks`).
        #[property(name = "app-icon", get, set = Self::set_app_icon, explicit_notify)]
        pub app_icon: RefCell<String>,
        // The language of the window, read once at the start (`i18n::init`): a change needs a restart.
        #[property(get, set = Self::set_language, explicit_notify)]
        pub language: RefCell<String>,
        // When the app looks for a newer package (`never`, `tell`, `download`) and whether the builds of main count.
        #[property(name = "updates-check", get, set = Self::set_updates_check, explicit_notify)]
        pub updates_check: RefCell<String>,
        #[property(name = "updates-edge", get, set, explicit_notify)]
        pub updates_edge: Cell<bool>,
        #[property(get, set = Self::set_look, explicit_notify)]
        pub look: RefCell<String>,
        // Seconds between two asks for the pull requests; one of PULLS_REFRESH.
        #[property(name = "pulls-refresh", get, set = Self::set_pulls_refresh, explicit_notify)]
        pub pulls_refresh: Cell<u32>,
        // Seconds between two asks for the notifications; one of INBOX_REFRESH. GitHub's own wait is the floor.
        #[property(name = "inbox-refresh", get, set = Self::set_inbox_refresh, explicit_notify)]
        pub inbox_refresh: Cell<u32>,
        // What the inbox gathers and shows (see `atlas_github::inbox_scope`).
        #[property(name = "inbox-mode", get, set = Self::set_inbox_mode, explicit_notify)]
        pub inbox_mode: RefCell<String>,
        #[property(name = "inbox-hidden-reasons", get, set = Self::set_inbox_hidden_reasons, explicit_notify)]
        pub inbox_hidden_reasons: RefCell<String>,
        #[property(name = "inbox-hidden-places", get, set = Self::set_inbox_hidden_places, explicit_notify)]
        pub inbox_hidden_places: RefCell<String>,
        #[property(name = "inbox-count-own", get, set = Self::set_inbox_count_own, explicit_notify)]
        pub inbox_count_own: Cell<bool>,
        pub path: RefCell<PathBuf>,
    }

    impl Default for Settings {
        fn default() -> Self {
            let defaults = Prefs::default();
            Self {
                gravatar: Cell::new(defaults.gravatar),
                keep_running: Cell::new(defaults.keep_running),
                notifications: Cell::new(defaults.notifications),
                widget: Cell::new(defaults.widget),
                tray: Cell::new(defaults.tray),
                activities: Cell::new(defaults.activities),
                activity_kinds: RefCell::new(defaults.activity_kinds),
                remotes: Cell::new(defaults.remotes),
                tags: Cell::new(defaults.tags),
                stashes: Cell::new(defaults.stashes),
                first_parent: Cell::new(defaults.first_parent),
                collapse_runs: Cell::new(defaults.collapse_runs),
                run_length: Cell::new(defaults.run_length),
                date_headings: Cell::new(defaults.date_headings),
                page_size: Cell::new(defaults.page_size),
                file_view: Cell::new(defaults.file_view),
                diff_layout: Cell::new(defaults.diff_layout),
                diff_added_light: RefCell::default(),
                diff_removed_light: RefCell::default(),
                diff_added_dark: RefCell::default(),
                diff_removed_dark: RefCell::default(),
                commit_details: Cell::new(defaults.commit_details),
                hide_merged: Cell::new(defaults.hide_merged),
                flat_branches: Cell::new(defaults.flat_branches),
                quiet_until: Cell::new(defaults.quiet_until),
                allow_force_push: Cell::new(defaults.allow_force_push),
                github_projects: Cell::new(defaults.github_projects),
                hover_cards: Cell::new(defaults.hover_cards),
                hover_delay: Cell::new(defaults.hover_delay),
                assist_enabled: Cell::new(defaults.assist_enabled),
                assist_confirm: Cell::new(defaults.assist_confirm),
                assist_provider: RefCell::default(),
                assist_models: RefCell::default(),
                assist_paths: RefCell::default(),
                assist_command: RefCell::default(),
                guide_seen: Cell::new(defaults.guide_seen),
                pull_details: Cell::new(defaults.pull_details),
                github_host: RefCell::default(),
                github_client_id: RefCell::default(),
                app_icon: RefCell::default(),
                language: RefCell::default(),
                updates_check: RefCell::new(defaults.updates_check.clone()),
                updates_edge: Cell::new(defaults.updates_edge),
                look: RefCell::default(),
                pulls_refresh: Cell::new(defaults.pulls_refresh),
                inbox_refresh: Cell::new(defaults.inbox_refresh),
                inbox_mode: RefCell::new(defaults.inbox_mode),
                inbox_hidden_reasons: RefCell::new(defaults.inbox_hidden_reasons),
                inbox_hidden_places: RefCell::new(defaults.inbox_hidden_places),
                inbox_count_own: Cell::new(defaults.inbox_count_own),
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

        fn set_github_host(&self, value: String) {
            let value = value.trim().to_string();
            if *self.github_host.borrow() != value {
                self.github_host.replace(value);
                self.obj().notify("github-host");
            }
        }

        fn set_updates_check(&self, value: String) {
            let value = value.trim().to_string();
            let value = if crate::updates::check_known(&value) { value } else { "never".to_string() };
            if *self.updates_check.borrow() != value {
                self.updates_check.replace(value);
                self.obj().notify("updates-check");
            }
        }

        fn set_language(&self, value: String) {
            let value = value.trim().to_string();
            let value = if value.is_empty() || crate::i18n::language_known(&value) { value } else { String::new() };
            if *self.language.borrow() != value {
                self.language.replace(value);
                self.obj().notify("language");
            }
        }

        fn set_app_icon(&self, value: String) {
            let value = value.trim().to_string();
            if *self.app_icon.borrow() != value {
                self.app_icon.replace(value);
                self.obj().notify("app-icon");
            }
        }

        fn set_look(&self, value: String) {
            let value = value.trim().to_string();
            if *self.look.borrow() != value {
                self.look.replace(value);
                self.obj().notify("look");
            }
        }

        fn set_github_client_id(&self, value: String) {
            let value = value.trim().to_string();
            if *self.github_client_id.borrow() != value {
                self.github_client_id.replace(value);
                self.obj().notify("github-client-id");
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

        fn set_keep_running(&self, value: bool) {
            self.assign(&self.keep_running, value, "keep-running");
        }

        fn set_notifications(&self, value: bool) {
            self.assign(&self.notifications, value, "notifications");
        }

        fn set_widget(&self, value: bool) {
            self.assign(&self.widget, value, "widget");
        }

        fn set_tray(&self, value: bool) {
            self.assign(&self.tray, value, "tray");
        }

        fn set_activities(&self, value: bool) {
            self.assign(&self.activities, value, "activities");
        }

        fn set_activity_kinds(&self, value: String) {
            let value = super::kinds::normalize(&value);
            if *self.activity_kinds.borrow() != value {
                self.activity_kinds.replace(value);
                self.obj().notify("activity-kinds");
            }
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

        fn set_collapse_runs(&self, value: bool) {
            self.assign(&self.collapse_runs, value, "collapse-runs");
        }

        fn set_run_length(&self, value: u32) {
            self.assign(&self.run_length, clamp_run_length(i64::from(value)), "run-length");
        }

        fn set_date_headings(&self, value: bool) {
            self.assign(&self.date_headings, value, "date-headings");
        }

        fn set_pulls_refresh(&self, value: u32) {
            self.assign(&self.pulls_refresh, clamp_pulls_refresh(i64::from(value)), "pulls-refresh");
        }

        fn set_inbox_mode(&self, value: String) {
            let value = atlas_github::inbox_scope::InboxMode::from_key(&value).key().to_string();
            if *self.inbox_mode.borrow() != value {
                self.inbox_mode.replace(value);
                self.obj().notify("inbox-mode");
            }
        }

        fn set_inbox_hidden_reasons(&self, value: String) {
            let value = atlas_github::inbox_scope::list_text(atlas_github::inbox_scope::reasons_of(&value));
            if *self.inbox_hidden_reasons.borrow() != value {
                self.inbox_hidden_reasons.replace(value);
                self.obj().notify("inbox-hidden-reasons");
            }
        }

        fn set_inbox_hidden_places(&self, value: String) {
            let value = atlas_github::inbox_scope::list_text(atlas_github::inbox_scope::places_of(&value));
            if *self.inbox_hidden_places.borrow() != value {
                self.inbox_hidden_places.replace(value);
                self.obj().notify("inbox-hidden-places");
            }
        }

        fn set_inbox_count_own(&self, value: bool) {
            self.assign(&self.inbox_count_own, value, "inbox-count-own");
        }

        fn set_inbox_refresh(&self, value: u32) {
            self.assign(&self.inbox_refresh, clamp_inbox_refresh(i64::from(value)), "inbox-refresh");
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

        fn set_commit_details(&self, value: bool) {
            self.assign(&self.commit_details, value, "commit-details");
        }

        fn set_hide_merged(&self, value: bool) {
            self.assign(&self.hide_merged, value, "hide-merged");
        }

        fn set_quiet_until(&self, value: i64) {
            self.assign(&self.quiet_until, value.max(0), "quiet-until");
        }

        fn set_flat_branches(&self, value: bool) {
            self.assign(&self.flat_branches, value, "flat-branches");
        }

        fn set_allow_force_push(&self, value: bool) {
            self.assign(&self.allow_force_push, value, "allow-force-push");
        }

        fn set_github_projects(&self, value: bool) {
            self.assign(&self.github_projects, value, "github-projects");
        }

        fn set_hover_cards(&self, value: bool) {
            self.assign(&self.hover_cards, value, "hover-cards");
        }

        fn set_hover_delay(&self, value: u32) {
            self.assign(&self.hover_delay, clamp_hover_delay(i64::from(value)), "hover-delay");
        }

        fn set_assist_enabled(&self, value: bool) {
            self.assign(&self.assist_enabled, value, "assist-enabled");
        }

        fn set_assist_confirm(&self, value: bool) {
            self.assign(&self.assist_confirm, value, "assist-confirm");
        }

        fn assign_trimmed(&self, cell: &RefCell<String>, value: &str, name: &str) {
            let value = value.trim().to_string();
            if *cell.borrow() != value {
                cell.replace(value);
                self.obj().notify(name);
            }
        }

        fn set_assist_provider(&self, value: String) {
            self.assign_trimmed(&self.assist_provider, Provider::from_id(&value).id(), "assist-provider");
        }

        fn set_assist_command(&self, value: String) {
            self.assign_trimmed(&self.assist_command, &value, "assist-command");
        }

        fn set_guide_seen(&self, value: bool) {
            self.assign(&self.guide_seen, value, "guide-seen");
        }

        fn set_pull_details(&self, value: bool) {
            self.assign(&self.pull_details, value, "pull-details");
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

/// The language chosen in Settings, read from the file before the application starts; empty for the system's.
pub fn saved_language() -> String {
    file::read(&file::path()).language
}

/// The settings of this process, read from the user's config folder the first time they are asked for.
pub fn shared() -> Settings {
    SHARED.with(Settings::clone)
}

/// A value of a provider's own, trimmed; an empty one is removed, so the tool's own default is used again.
fn put(values: &std::cell::RefCell<std::collections::BTreeMap<String, String>>, provider: &str, value: &str) {
    let value = value.trim();
    if value.is_empty() {
        values.borrow_mut().remove(provider);
    } else {
        values.borrow_mut().insert(provider.to_string(), value.to_string());
    }
}

impl Settings {
    /// The model set for a provider, by its id; empty means the tool's own.
    pub fn assist_model(&self, provider: &str) -> String {
        self.imp().assist_models.borrow().get(provider).cloned().unwrap_or_default()
    }

    pub fn set_assist_model(&self, provider: &str, value: &str) {
        put(&self.imp().assist_models, provider, value);
    }

    /// The path set for a provider's tool, by its id; empty means it is looked for.
    pub fn assist_path(&self, provider: &str) -> String {
        self.imp().assist_paths.borrow().get(provider).cloned().unwrap_or_default()
    }

    pub fn set_assist_path(&self, provider: &str, value: &str) {
        put(&self.imp().assist_paths, provider, value);
    }

    fn open(path: &Path) -> Self {
        let (settings, prefs): (Self, _) = (glib::Object::new(), file::read(path));
        settings.set_gravatar(prefs.gravatar);
        settings.set_keep_running(prefs.keep_running);
        settings.set_notifications(prefs.notifications);
        settings.set_widget(prefs.widget);
        settings.set_tray(prefs.tray);
        settings.set_activities(prefs.activities);
        settings.set_activity_kinds(prefs.activity_kinds);
        settings.set_remotes(prefs.remotes);
        settings.set_tags(prefs.tags);
        settings.set_stashes(prefs.stashes);
        settings.set_first_parent(prefs.first_parent);
        settings.set_collapse_runs(prefs.collapse_runs);
        settings.set_run_length(prefs.run_length);
        settings.set_date_headings(prefs.date_headings);
        settings.set_page_size(prefs.page_size);
        settings.set_file_view(prefs.file_view);
        settings.set_diff_layout(prefs.diff_layout);
        settings.set_commit_details(prefs.commit_details);
        settings.set_pull_details(prefs.pull_details);
        settings.set_hide_merged(prefs.hide_merged);
        settings.set_flat_branches(prefs.flat_branches);
        settings.set_quiet_until(prefs.quiet_until);
        settings.set_allow_force_push(prefs.allow_force_push);
        settings.set_github_projects(prefs.github_projects);
        settings.set_hover_cards(prefs.hover_cards);
        settings.set_hover_delay(prefs.hover_delay);
        settings.set_assist_enabled(prefs.assist_enabled);
        settings.set_assist_confirm(prefs.assist_confirm);
        settings.set_assist_provider(prefs.assist_provider);
        settings.imp().assist_models.replace(prefs.assist_models);
        settings.imp().assist_paths.replace(prefs.assist_paths);
        settings.set_assist_command(prefs.assist_command);
        settings.set_guide_seen(prefs.guide_seen);
        settings.set_github_host(prefs.github_host);
        settings.set_github_client_id(prefs.github_client_id);
        settings.set_app_icon(prefs.app_icon);
        settings.set_language(prefs.language);
        settings.set_updates_check(prefs.updates_check);
        settings.set_updates_edge(prefs.updates_edge);
        settings.set_look(prefs.look);
        settings.set_pulls_refresh(prefs.pulls_refresh);
        settings.set_inbox_refresh(prefs.inbox_refresh);
        settings.set_inbox_mode(prefs.inbox_mode);
        settings.set_inbox_hidden_reasons(prefs.inbox_hidden_reasons);
        settings.set_inbox_hidden_places(prefs.inbox_hidden_places);
        settings.set_inbox_count_own(prefs.inbox_count_own);
        let [added_light, removed_light, added_dark, removed_dark] = prefs.diff_colors;
        settings.set_diff_added_light(added_light);
        settings.set_diff_removed_light(removed_light);
        settings.set_diff_added_dark(added_dark);
        settings.set_diff_removed_dark(removed_dark);
        settings.imp().path.replace(path.to_path_buf());
        settings
    }

    /// What the inbox gathers and shows, from the four settings.
    pub fn inbox_scope(&self) -> atlas_github::inbox_scope::InboxScope {
        atlas_github::inbox_scope::InboxScope::new(
            &self.inbox_mode(),
            &self.inbox_hidden_reasons(),
            &self.inbox_hidden_places(),
            self.inbox_count_own(),
        )
    }

    /// The kinds of activity the widget shows: none while the master switch is off.
    pub fn shown_kinds(&self) -> Vec<atlas_github::activity::Kind> {
        if self.activities() { kinds::parse(&self.activity_kinds()) } else { Vec::new() }
    }

    /// Writes what is set now. The values stay in force for the session when this fails.
    pub fn save(&self) -> Result<(), String> {
        let prefs = file::Prefs {
            gravatar: self.gravatar(),
            keep_running: self.keep_running(),
            notifications: self.notifications(),
            widget: self.widget(),
            tray: self.tray(),
            activities: self.activities(),
            activity_kinds: self.activity_kinds(),
            remotes: self.remotes(),
            tags: self.tags(),
            stashes: self.stashes(),
            first_parent: self.first_parent(),
            collapse_runs: self.collapse_runs(),
            run_length: self.run_length(),
            date_headings: self.date_headings(),
            page_size: self.page_size(),
            file_view: self.file_view(),
            diff_layout: self.diff_layout(),
            diff_colors: [
                self.diff_added_light(),
                self.diff_removed_light(),
                self.diff_added_dark(),
                self.diff_removed_dark(),
            ],
            commit_details: self.commit_details(),
            pull_details: self.pull_details(),
            hide_merged: self.hide_merged(),
            flat_branches: self.flat_branches(),
            quiet_until: self.quiet_until(),
            allow_force_push: self.allow_force_push(),
            github_projects: self.github_projects(),
            hover_cards: self.hover_cards(),
            hover_delay: self.hover_delay(),
            assist_enabled: self.assist_enabled(),
            assist_confirm: self.assist_confirm(),
            assist_provider: self.assist_provider(),
            assist_models: self.imp().assist_models.borrow().clone(),
            assist_paths: self.imp().assist_paths.borrow().clone(),
            assist_command: self.assist_command(),
            guide_seen: self.guide_seen(),
            github_host: self.github_host(),
            github_client_id: self.github_client_id(),
            app_icon: self.app_icon(),
            language: self.language(),
            updates_check: self.updates_check(),
            updates_edge: self.updates_edge(),
            look: self.look(),
            pulls_refresh: self.pulls_refresh(),
            inbox_refresh: self.inbox_refresh(),
            inbox_mode: self.inbox_mode(),
            inbox_hidden_reasons: self.inbox_hidden_reasons(),
            inbox_hidden_places: self.inbox_hidden_places(),
            inbox_count_own: self.inbox_count_own(),
        };
        file::write(&self.imp().path.borrow(), &prefs)
    }

    /// The added and removed colours picked for an appearance, each empty when none is.
    pub fn diff_override(&self, dark: bool) -> (String, String) {
        if dark {
            (self.diff_added_dark(), self.diff_removed_dark())
        } else {
            (self.diff_added_light(), self.diff_removed_light())
        }
    }

    pub fn has_diff_overrides(&self) -> bool {
        [self.diff_added_light(), self.diff_removed_light(), self.diff_added_dark(), self.diff_removed_dark()]
            .iter()
            .any(|color| !color.is_empty())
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
        GraphFilter {
            branches: BranchFilter::All,
            remotes: self.remotes(),
            tags: self.tags(),
            stashes: self.stashes(),
            first_parent: self.first_parent(),
        }
    }

    /// How the list draws the commits that were read.
    pub fn list_options(&self) -> atlas_core::list_rows::ViewOptions {
        atlas_core::list_rows::ViewOptions {
            collapse_runs: self.collapse_runs(),
            run_length: self.run_length() as usize,
            separators: self.date_headings(),
        }
    }

    /// Calls `f` when a setting that changes how the list draws the commits is changed. Nothing is read again.
    pub fn connect_list_changed(&self, f: impl Fn(&Self) + Clone + 'static) -> Vec<glib::SignalHandlerId> {
        ["collapse-runs", "run-length", "date-headings"]
            .into_iter()
            .map(|name| {
                let f = f.clone();
                self.connect_notify_local(Some(name), move |settings, _| f(settings))
            })
            .collect()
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
    fn the_bar_widget_and_the_tray_icon_are_on_at_first_and_turning_each_off_is_remembered_and_heard_once() {
        let path = scratch("surfaces");
        let settings = Settings::open(&path);
        assert!(settings.widget() && settings.tray(), "both on when there is no file");
        let heard = Rc::new(Cell::new(0));
        settings.connect_widget_notify({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 1)
        });
        settings.connect_tray_notify({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 10)
        });
        settings.set_widget(false);
        settings.set_widget(false);
        settings.set_tray(false);
        settings.set_tray(false);
        assert_eq!(heard.get(), 11, "one change each, one notice each");
        settings.save().expect("saved");
        let again = Settings::open(&path);
        assert!(!again.widget() && !again.tray(), "a later start reads both back");
        assert!(again.notifications(), "the third surface is its own setting");
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn notifications_are_on_at_first_and_turning_them_off_is_remembered_and_heard_once() {
        let path = scratch("notifications");
        let settings = Settings::open(&path);
        assert!(settings.notifications());
        let heard = Rc::new(Cell::new(0));
        settings.connect_notifications_notify({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 1)
        });
        settings.set_notifications(false);
        settings.set_notifications(false);
        assert_eq!(heard.get(), 1, "one change, one notice");
        settings.save().expect("saved");
        assert!(!Settings::open(&path).notifications(), "a later start reads it back");
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn every_kind_of_activity_is_shown_at_first_and_the_choice_is_remembered_and_heard_once() {
        use atlas_github::activity::{ALL_KINDS, Kind};

        let path = scratch("activities");
        let settings = Settings::open(&path);
        assert_eq!(settings.shown_kinds(), ALL_KINDS);
        let heard = Rc::new(Cell::new(0));
        settings.connect_activity_kinds_notify({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 1)
        });
        settings.set_activity_kinds(kinds::with(&settings.activity_kinds(), Kind::Push, false).as_str());
        settings.set_activity_kinds("operation,sync,checks,merged,reviewRequested,bogus");
        assert_eq!(heard.get(), 1, "one change, one notice; a name that is not a kind changes nothing");
        settings.save().expect("saved");
        let later = Settings::open(&path);
        assert!(!later.shown_kinds().contains(&Kind::Push) && later.shown_kinds().contains(&Kind::Checks));
        later.set_activities(false);
        assert!(later.shown_kinds().is_empty(), "the master switch hides them all and keeps the choice");
        later.set_activities(true);
        assert_eq!(later.shown_kinds().len(), 5);
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn keeping_the_app_running_is_off_at_first_and_its_state_is_remembered_and_heard_once() {
        let path = scratch("keep-running");
        let settings = Settings::open(&path);
        assert!(!settings.keep_running());
        let heard = Rc::new(Cell::new(0));
        settings.connect_keep_running_notify({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 1)
        });
        settings.set_keep_running(true);
        settings.set_keep_running(true);
        assert_eq!(heard.get(), 1, "one change, one notice");
        settings.save().expect("saved");
        assert!(Settings::open(&path).keep_running(), "a later start reads it back");
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn the_details_column_is_on_at_first_and_its_state_is_remembered_and_heard_once() {
        let path = scratch("details");
        let settings = Settings::open(&path);
        assert!(settings.commit_details());
        let heard = Rc::new(Cell::new(0));
        settings.connect_commit_details_notify({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 1)
        });
        settings.set_commit_details(false);
        settings.set_commit_details(false);
        assert_eq!(heard.get(), 1);
        assert!(settings.pull_details(), "the pull request details are on at first too");
        settings.set_pull_details(false);
        settings.save().expect("saved");
        assert!(!Settings::open(&path).commit_details());
        assert!(!Settings::open(&path).pull_details());
        assert!(!settings.hide_merged(), "merged branches are listed at first");
        settings.set_hide_merged(true);
        settings.save().expect("saved");
        assert!(Settings::open(&path).hide_merged(), "and the choice is remembered");
        assert_eq!(settings.quiet_until(), 0, "nothing is quiet at first");
        settings.set_quiet_until(1_800_000_000);
        settings.save().expect("saved");
        assert_eq!(Settings::open(&path).quiet_until(), 1_800_000_000, "a quiet outlives a restart");
        assert!(!settings.flat_branches(), "branches are in folders at first");
        settings.set_flat_branches(true);
        settings.save().expect("saved");
        assert!(Settings::open(&path).flat_branches(), "and the flat list is remembered");
        assert!(!settings.allow_force_push(), "a force push is off at first");
        settings.set_allow_force_push(true);
        settings.save().expect("saved");
        assert!(Settings::open(&path).allow_force_push(), "and the choice is remembered");
        assert!(!settings.github_projects(), "the token is not asked for the project scope at first");
        settings.set_github_projects(true);
        settings.save().expect("saved");
        assert!(Settings::open(&path).github_projects(), "and the choice is remembered");
        assert!(
            settings.assist_enabled() && settings.assist_confirm(),
            "the assistant is shown and asks first, at first"
        );
        assert_eq!((settings.assist_provider().as_str(), settings.assist_command().as_str()), ("copilot", ""));
        settings.set_assist_provider("anything else");
        assert_eq!(settings.assist_provider(), "copilot", "what is not a provider is the default one");
        settings.set_assist_provider(" claude ");
        assert_eq!(settings.assist_provider(), "claude");
        settings.set_assist_command("  ask --brief  ");
        settings.set_assist_model("claude", " a-model ");
        settings.set_assist_model("gemini", "flash");
        settings.set_assist_path("openai", "/opt/tool/codex");
        assert_eq!(
            (settings.assist_model("claude").as_str(), settings.assist_model("copilot").as_str()),
            ("a-model", ""),
            "a model belongs to its provider"
        );
        settings.set_assist_confirm(false);
        settings.set_assist_enabled(false);
        settings.save().expect("saved");
        let again = Settings::open(&path);
        assert_eq!((again.assist_provider().as_str(), again.assist_command().as_str()), ("claude", "ask --brief"));
        assert_eq!(
            (
                again.assist_model("claude").as_str(),
                again.assist_model("gemini").as_str(),
                again.assist_model("openai").as_str()
            ),
            ("a-model", "flash", "")
        );
        assert_eq!(
            (again.assist_path("openai").as_str(), again.assist_path("claude").as_str()),
            ("/opt/tool/codex", "")
        );
        assert!(!again.assist_enabled() && !again.assist_confirm());
        settings.set_assist_model("claude", "  ");
        settings.set_assist_path("openai", "");
        settings.set_assist_command("");
        settings.save().expect("saved");
        let text = std::fs::read_to_string(&path).expect("read");
        assert!(
            !text.contains("model_claude") && !text.contains("path_openai") && !text.contains("command="),
            "an empty text leaves no key: {text}"
        );
        assert!(text.contains("model_gemini=flash"), "the others stay: {text}");
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn the_guide_is_not_seen_at_first_and_is_remembered_once_it_was() {
        let path = scratch("guide-seen");
        let settings = Settings::open(&path);
        assert!(!settings.guide_seen());
        settings.set_guide_seen(true);
        settings.save().expect("saved");
        assert!(Settings::open(&path).guide_seen());
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn the_language_starts_as_the_systems_is_remembered_refuses_a_stranger_and_leaves_no_key_when_empty_again() {
        let path = scratch("language");
        let settings = Settings::open(&path);
        assert_eq!(settings.language(), "", "the language of the system until one is chosen");
        settings.set_language("xx");
        assert_eq!(settings.language(), "", "a language without a catalog is no choice");
        settings.set_language(" de ");
        settings.save().expect("saved");
        assert!(std::fs::read_to_string(&path).expect("the file").contains("language=de"));
        assert_eq!(Settings::open(&path).language(), "de");
        std::fs::write(&path, "[general]\nlanguage=klingon\n").expect("seeded");
        assert_eq!(Settings::open(&path).language(), "", "a stranger in the file is the system's language");
        settings.set_language("");
        settings.save().expect("saved");
        assert!(!std::fs::read_to_string(&path).expect("the file").contains("language"));
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn the_icon_and_the_look_start_empty_are_remembered_and_leave_no_key_when_empty_again() {
        let path = scratch("appearance");
        let settings = Settings::open(&path);
        assert_eq!((settings.app_icon().as_str(), settings.look().as_str()), ("", ""));
        let heard = Rc::new(Cell::new(0));
        settings.connect_look_notify({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 1)
        });
        settings.set_look(" nord ");
        settings.set_look("nord");
        settings.set_app_icon("omarchy");
        assert_eq!(heard.get(), 1, "the look was heard once, and the icon is another property");
        settings.save().expect("saved");
        let again = Settings::open(&path);
        assert_eq!((again.app_icon().as_str(), again.look().as_str()), ("omarchy", "nord"));
        settings.set_look("");
        settings.set_app_icon("");
        settings.save().expect("saved");
        let text = std::fs::read_to_string(&path).expect("the file");
        assert!(!text.contains("look") && !text.contains("app_icon"), "{text}");
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn the_client_id_is_empty_at_first_trimmed_remembered_and_heard_once() {
        let path = scratch("github-client-id");
        let settings = Settings::open(&path);
        assert_eq!(settings.github_client_id(), "");
        let heard = Rc::new(Cell::new(0));
        settings.connect_github_client_id_notify({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 1)
        });
        settings.set_github_client_id("  Iv1.abc ");
        settings.set_github_client_id("Iv1.abc");
        assert_eq!(heard.get(), 1);
        settings.save().expect("saved");
        assert_eq!(Settings::open(&path).github_client_id(), "Iv1.abc");
        settings.set_github_client_id("");
        settings.save().expect("saved");
        assert!(!std::fs::read_to_string(&path).expect("the file").contains("client_id"), "an empty ID leaves no key");
        let _ = std::fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[test]
    fn the_github_host_is_empty_at_first_trimmed_remembered_and_heard_once() {
        let path = scratch("github-host");
        let settings = Settings::open(&path);
        assert_eq!(settings.github_host(), "");
        let heard = Rc::new(Cell::new(0));
        settings.connect_github_host_notify({
            let heard = heard.clone();
            move |_| heard.set(heard.get() + 1)
        });
        settings.set_github_host("  ghe.example.com ");
        settings.set_github_host("ghe.example.com");
        assert_eq!(heard.get(), 1);
        settings.save().expect("saved");
        assert_eq!(Settings::open(&path).github_host(), "ghe.example.com");
        settings.set_github_host("");
        settings.save().expect("saved");
        assert!(
            !std::fs::read_to_string(&path).expect("the file").contains("[github]"),
            "an empty host leaves no group"
        );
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
        assert_eq!(
            settings.graph_filter(),
            GraphFilter {
                branches: BranchFilter::All,
                remotes: false,
                tags: false,
                stashes: false,
                first_parent: true
            }
        );
    }

    #[test]
    fn the_list_settings_wake_the_list_listener_only_and_the_run_length_stays_in_range() {
        let settings = Settings::open(&scratch("list"));
        let (list, graph) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let _ids = settings.connect_list_changed({
            let list = list.clone();
            move |_| list.set(list.get() + 1)
        });
        let _more = settings.connect_graph_changed({
            let graph = graph.clone();
            move |_, _| graph.set(graph.get() + 1)
        });
        assert_eq!(
            settings.list_options(),
            atlas_core::list_rows::ViewOptions { collapse_runs: false, run_length: 2, separators: false }
        );
        settings.set_collapse_runs(true);
        settings.set_collapse_runs(true);
        settings.set_date_headings(true);
        settings.set_run_length(5);
        assert_eq!((list.get(), graph.get()), (3, 0), "a repeated value wakes nobody, and nothing is read again");
        assert_eq!(
            settings.list_options(),
            atlas_core::list_rows::ViewOptions { collapse_runs: true, run_length: 5, separators: true }
        );
        settings.set_run_length(40);
        assert_eq!(settings.run_length(), 9);
        settings.set_run_length(0);
        assert_eq!(settings.run_length(), 2);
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
    fn the_hover_cards_are_on_at_half_a_second_and_the_delay_stays_in_its_range() {
        let path = scratch("hover");
        let settings = Settings::open(&path);
        assert!(settings.hover_cards());
        assert_eq!(settings.hover_delay(), 500);
        settings.set_hover_delay(5);
        assert_eq!(settings.hover_delay(), HOVER_DELAY_MIN);
        settings.set_hover_delay(90_000);
        assert_eq!(settings.hover_delay(), HOVER_DELAY_MAX);
        settings.set_hover_delay(900);
        settings.set_hover_cards(false);
        settings.save().expect("saved");
        let again = Settings::open(&path);
        assert_eq!((again.hover_cards(), again.hover_delay()), (false, 900));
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
