//! The settings file: an ini file in the user's config folder, read and written with GKeyFile.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use atlas_core::assist_tools::Provider;
use atlas_core::read_graph::PAGE_SIZE;
use atlas_github::inbox_scope::{InboxMode, list_text, places_of, reasons_of};
use gtk::glib;

use super::choices::{
    DiffLayout, FileView, HOVER_DELAY_DEFAULT, INBOX_REFRESH_DEFAULT, PULLS_REFRESH_DEFAULT, RUN_MIN,
    clamp_hover_delay, clamp_inbox_refresh, clamp_page, clamp_pulls_refresh, clamp_run_length,
};
use super::kinds;
use crate::theme::diff_colors::normalize;

const GENERAL: &str = "general";
const GRAPH: &str = "graph";
const CHANGES: &str = "changes";
const DIFF: &str = "diff";
const WINDOW: &str = "window";
const GIT: &str = "git";
const ASSIST: &str = "assistant";
const GITHUB: &str = "github";
const APPEARANCE: &str = "appearance";
const NOTIFICATIONS: &str = "notifications";
const ACTIVITIES: &str = "activities";
const SURFACES: &str = "surfaces";
const UPDATES: &str = "updates";
const INBOX: &str = "inbox";

// The four colours of the diff, as `#rrggbb`; an empty text is no pick, and the theme's own green or red stays.
const DIFF_KEYS: [&str; 4] = ["added_light", "removed_light", "added_dark", "removed_dark"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prefs {
    // The language of the window as a catalog code (`de`, `pt_BR`, see `i18n::LANGUAGES`); empty for the language of the system.
    pub language: String,
    // When the app looks for a newer package of itself: `never`, `tell` or `download` (see `updates::CHECKS`), and whether the builds of
    // main count.
    pub updates_check: String,
    pub updates_edge: bool,
    pub gravatar: bool,
    // Whether the app stays running when its last window closes.
    pub keep_running: bool,
    // Whether the notices of step 4.3 are sent.
    pub notifications: bool,
    // Whether the shell widget (the notch) is shown at all, and whether the tray icon is.
    pub widget: bool,
    pub tray: bool,
    // Whether the shell widget shows the live activities, and which kinds (comma separated, see `kinds`).
    pub activities: bool,
    pub activity_kinds: String,
    pub remotes: bool,
    pub tags: bool,
    pub stashes: bool,
    pub first_parent: bool,
    // The list: plain commits folded into one line (runs of `run_length` or more), and a heading for each day, week and month.
    pub collapse_runs: bool,
    pub run_length: u32,
    pub date_headings: bool,
    pub page_size: u32,
    pub file_view: FileView,
    pub diff_layout: DiffLayout,
    // In the order of DIFF_KEYS.
    pub diff_colors: [String; 4],
    // The column on the right of the graph that shows the selected commit.
    pub commit_details: bool,
    // The column on the right of the pull request and inbox tables that shows the selected one.
    pub pull_details: bool,
    // The sidebar leaves out the branches that are merged into the main branch.
    pub hide_merged: bool,
    // No banner and no toast until this moment, in seconds since 1970; zero when it is not asked for.
    pub quiet_until: i64,
    // The sidebar lists branches, remote branches and tags in one list with their whole names, not in folders at each slash.
    pub flat_branches: bool,
    // Whether a branch rewritten here may be pushed over its remote copy, with a lease. Off until the user turns it on.
    pub allow_force_push: bool,
    // Sign in with the project scope too, so the projects of a pull request can be read and changed. Off: the token is as small as it was.
    pub github_projects: bool,
    pub hover_cards: bool,
    pub hover_delay: u32,
    pub assist_enabled: bool,
    pub assist_confirm: bool,
    /// The id of the provider: copilot, claude, openai, gemini or custom.
    pub assist_provider: String,
    /// The model and the path of the tool, by provider id. A provider without an entry uses the tool's own model and finds the tool.
    pub assist_models: BTreeMap<String, String>,
    pub assist_paths: BTreeMap<String, String>,
    pub assist_command: String,
    // The Welcome guide was shown (and closed) once.
    pub guide_seen: bool,
    // The host the token belongs to, as typed; empty means github.com.
    pub github_host: String,
    // The client ID of an OAuth app with the device flow on, for signing in with the browser; empty means that is not offered.
    pub github_client_id: String,
    // Seconds between two asks for the pull requests.
    pub pulls_refresh: u32,
    // Seconds between two asks for the notifications; GitHub may ask for longer.
    pub inbox_refresh: u32,
    // What the inbox gathers and shows, see `atlas_github::inbox_scope`: the key of the mode of the request, the reasons and the places left
    // out of the list (comma separated), and whether the count keeps only what asks something of the person.
    pub inbox_mode: String,
    pub inbox_hidden_reasons: String,
    pub inbox_hidden_places: String,
    pub inbox_count_own: bool,
    // The id of the app icon variant and of the look; empty is the first of each.
    pub app_icon: String,
    pub look: String,
}

// The values the macOS app and the extension start from.
impl Default for Prefs {
    fn default() -> Self {
        Self {
            language: String::new(),
            updates_check: "never".into(),
            updates_edge: false,
            gravatar: true,
            keep_running: false,
            notifications: true,
            widget: true,
            tray: true,
            activities: true,
            activity_kinds: kinds::all(),
            remotes: true,
            tags: true,
            stashes: true,
            first_parent: false,
            collapse_runs: false,
            run_length: RUN_MIN,
            date_headings: false,
            page_size: PAGE_SIZE as u32,
            file_view: FileView::default(),
            diff_layout: DiffLayout::default(),
            diff_colors: Default::default(),
            commit_details: true,
            pull_details: true,
            hide_merged: false,
            quiet_until: 0,
            flat_branches: false,
            allow_force_push: false,
            github_projects: false,
            hover_cards: true,
            hover_delay: HOVER_DELAY_DEFAULT,
            assist_enabled: true,
            assist_confirm: true,
            assist_provider: Provider::default().id().to_string(),
            assist_models: BTreeMap::new(),
            assist_paths: BTreeMap::new(),
            assist_command: String::new(),
            guide_seen: false,
            github_host: String::new(),
            github_client_id: String::new(),
            app_icon: String::new(),
            look: String::new(),
            pulls_refresh: PULLS_REFRESH_DEFAULT,
            inbox_refresh: INBOX_REFRESH_DEFAULT,
            inbox_mode: InboxMode::default().key().into(),
            inbox_hidden_reasons: String::new(),
            inbox_hidden_places: String::new(),
            inbox_count_own: false,
        }
    }
}

pub fn path() -> PathBuf {
    glib::user_config_dir().join("git-atlas").join("settings.ini")
}

/// The `<prefix>_<provider>` keys of the assistant. The single `model` and `path` that older versions saved were the Copilot ones.
fn per_provider(keys: &glib::KeyFile, prefix: &str) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for provider in Provider::ALL.into_iter().filter(|provider| provider.tool().is_some()) {
        let value = match keys.string(ASSIST, &format!("{prefix}_{}", provider.id())) {
            Ok(text) => Some(text),
            Err(_) if provider == Provider::Copilot => keys.string(ASSIST, prefix).ok(),
            Err(_) => None,
        };
        if let Some(text) = value.map(|text| text.trim().to_string()).filter(|text| !text.is_empty()) {
            found.insert(provider.id().to_string(), text);
        }
    }
    found
}

/// What the file says. A missing or unreadable file, or a key that is not what it should be, leaves that setting at its default.
pub fn read(path: &Path) -> Prefs {
    let (defaults, keys) = (Prefs::default(), glib::KeyFile::new());
    if keys.load_from_file(path, glib::KeyFileFlags::NONE).is_err() {
        return defaults;
    }
    let flag = |group, key, default| keys.boolean(group, key).unwrap_or(default);
    Prefs {
        gravatar: flag(GENERAL, "gravatar", defaults.gravatar),
        keep_running: flag(GENERAL, "keep_running", defaults.keep_running),
        language: keys
            .string(GENERAL, "language")
            .ok()
            .map(|text| text.trim().to_string())
            .filter(|code| crate::i18n::language_known(code))
            .unwrap_or_default(),
        updates_check: keys
            .string(UPDATES, "check")
            .ok()
            .map(|text| text.trim().to_string())
            .filter(|text| crate::updates::check_known(text))
            .unwrap_or(defaults.updates_check),
        updates_edge: flag(UPDATES, "edge", defaults.updates_edge),
        notifications: flag(NOTIFICATIONS, "send", defaults.notifications),
        widget: flag(SURFACES, "widget", defaults.widget),
        tray: flag(SURFACES, "tray", defaults.tray),
        activities: flag(ACTIVITIES, "show", defaults.activities),
        activity_kinds: keys
            .string(ACTIVITIES, "kinds")
            .map(|text| kinds::upgrade(&text))
            .unwrap_or(defaults.activity_kinds),
        remotes: flag(GRAPH, "remotes", defaults.remotes),
        tags: flag(GRAPH, "tags", defaults.tags),
        stashes: flag(GRAPH, "stashes", defaults.stashes),
        first_parent: flag(GRAPH, "first_parent", defaults.first_parent),
        collapse_runs: flag(GRAPH, "collapse_runs", defaults.collapse_runs),
        run_length: keys
            .integer(GRAPH, "run_length")
            .map_or(defaults.run_length, |count| clamp_run_length(i64::from(count))),
        date_headings: flag(GRAPH, "date_headings", defaults.date_headings),
        page_size: keys.integer(GRAPH, "page_size").map_or(defaults.page_size, |count| clamp_page(i64::from(count))),
        file_view: keys
            .string(CHANGES, "file_view")
            .ok()
            .and_then(|word| FileView::from_key(&word))
            .unwrap_or(defaults.file_view),
        diff_layout: keys
            .string(CHANGES, "diff_layout")
            .ok()
            .and_then(|word| DiffLayout::from_key(&word))
            .unwrap_or(defaults.diff_layout),
        diff_colors: DIFF_KEYS.map(|key| keys.string(DIFF, key).map(|text| normalize(&text)).unwrap_or_default()),
        commit_details: flag(WINDOW, "commit_details", defaults.commit_details),
        pull_details: flag(WINDOW, "pull_details", defaults.pull_details),
        hide_merged: flag(WINDOW, "hide_merged", defaults.hide_merged),
        flat_branches: flag(WINDOW, "flat_branches", defaults.flat_branches),
        quiet_until: keys.int64(NOTIFICATIONS, "quiet_until").unwrap_or(defaults.quiet_until).max(0),
        allow_force_push: flag(GIT, "allow_force_push", defaults.allow_force_push),
        github_projects: flag(GITHUB, "projects", defaults.github_projects),
        hover_cards: flag(GRAPH, "hover_cards", defaults.hover_cards),
        hover_delay: keys
            .integer(GRAPH, "hover_delay")
            .map_or(defaults.hover_delay, |ms| clamp_hover_delay(i64::from(ms))),
        assist_enabled: flag(ASSIST, "enabled", defaults.assist_enabled),
        assist_confirm: flag(ASSIST, "confirm", defaults.assist_confirm),
        assist_provider: keys
            .string(ASSIST, "provider")
            .map(|text| Provider::from_id(&text).id().to_string())
            .unwrap_or(defaults.assist_provider),
        assist_models: per_provider(&keys, "model"),
        assist_paths: per_provider(&keys, "path"),
        assist_command: keys.string(ASSIST, "command").map(|text| text.trim().to_string()).unwrap_or_default(),
        guide_seen: flag(GENERAL, "guide_seen", defaults.guide_seen),
        github_host: keys.string(GITHUB, "host").map(|text| text.trim().to_string()).unwrap_or_default(),
        github_client_id: keys.string(GITHUB, "client_id").map(|text| text.trim().to_string()).unwrap_or_default(),
        app_icon: keys.string(APPEARANCE, "app_icon").map(|text| text.trim().to_string()).unwrap_or_default(),
        look: keys.string(APPEARANCE, "look").map(|text| text.trim().to_string()).unwrap_or_default(),
        pulls_refresh: keys
            .integer(GITHUB, "pulls_refresh")
            .map_or(defaults.pulls_refresh, |seconds| clamp_pulls_refresh(i64::from(seconds))),
        inbox_refresh: keys
            .integer(GITHUB, "inbox_refresh")
            .map_or(defaults.inbox_refresh, |seconds| clamp_inbox_refresh(i64::from(seconds))),
        inbox_mode: keys
            .string(INBOX, "mode")
            .map(|text| InboxMode::from_key(&text).key().to_string())
            .unwrap_or(defaults.inbox_mode),
        inbox_hidden_reasons: keys
            .string(INBOX, "hidden_reasons")
            .map(|text| list_text(reasons_of(&text)))
            .unwrap_or_default(),
        inbox_hidden_places: keys
            .string(INBOX, "hidden_places")
            .map(|text| list_text(places_of(&text)))
            .unwrap_or_default(),
        inbox_count_own: flag(INBOX, "count_own", defaults.inbox_count_own),
    }
}

/// Writes `prefs` and keeps the keys this version does not know. A file that cannot be parsed is replaced.
pub fn write(path: &Path, prefs: &Prefs) -> Result<(), String> {
    let keys = glib::KeyFile::new();
    let _ = keys.load_from_file(path, glib::KeyFileFlags::NONE);
    keys.set_boolean(GENERAL, "gravatar", prefs.gravatar);
    keys.set_boolean(GENERAL, "keep_running", prefs.keep_running);
    if prefs.language.is_empty() {
        let _ = keys.remove_key(GENERAL, "language");
    } else {
        keys.set_string(GENERAL, "language", &prefs.language);
    }
    keys.set_string(UPDATES, "check", &prefs.updates_check);
    keys.set_boolean(UPDATES, "edge", prefs.updates_edge);
    keys.set_boolean(NOTIFICATIONS, "send", prefs.notifications);
    keys.set_boolean(SURFACES, "widget", prefs.widget);
    keys.set_boolean(SURFACES, "tray", prefs.tray);
    keys.set_boolean(ACTIVITIES, "show", prefs.activities);
    keys.set_string(ACTIVITIES, "kinds", &prefs.activity_kinds);
    keys.set_boolean(GRAPH, "remotes", prefs.remotes);
    keys.set_boolean(GRAPH, "tags", prefs.tags);
    keys.set_boolean(GRAPH, "stashes", prefs.stashes);
    keys.set_boolean(GRAPH, "first_parent", prefs.first_parent);
    keys.set_boolean(GRAPH, "collapse_runs", prefs.collapse_runs);
    keys.set_integer(GRAPH, "run_length", prefs.run_length as i32);
    keys.set_boolean(GRAPH, "date_headings", prefs.date_headings);
    keys.set_integer(GRAPH, "page_size", prefs.page_size as i32);
    keys.set_string(CHANGES, "file_view", prefs.file_view.key());
    keys.set_string(CHANGES, "diff_layout", prefs.diff_layout.key());
    keys.set_boolean(WINDOW, "commit_details", prefs.commit_details);
    keys.set_boolean(WINDOW, "pull_details", prefs.pull_details);
    keys.set_boolean(WINDOW, "hide_merged", prefs.hide_merged);
    keys.set_boolean(WINDOW, "flat_branches", prefs.flat_branches);
    keys.set_int64(NOTIFICATIONS, "quiet_until", prefs.quiet_until);
    keys.set_boolean(GIT, "allow_force_push", prefs.allow_force_push);
    if prefs.github_projects {
        keys.set_boolean(GITHUB, "projects", true);
    } else {
        let _ = keys.remove_key(GITHUB, "projects");
    }
    keys.set_boolean(GRAPH, "hover_cards", prefs.hover_cards);
    keys.set_integer(GRAPH, "hover_delay", prefs.hover_delay as i32);
    keys.set_boolean(ASSIST, "enabled", prefs.assist_enabled);
    keys.set_boolean(ASSIST, "confirm", prefs.assist_confirm);
    keys.set_string(ASSIST, "provider", &prefs.assist_provider);
    for key in ["model", "path"] {
        let _ = keys.remove_key(ASSIST, key);
    }
    for provider in Provider::ALL.into_iter().filter(|provider| provider.tool().is_some()) {
        for (prefix, values) in [("model", &prefs.assist_models), ("path", &prefs.assist_paths)] {
            let key = format!("{prefix}_{}", provider.id());
            match values.get(provider.id()).filter(|text| !text.is_empty()) {
                Some(text) => keys.set_string(ASSIST, &key, text),
                None => {
                    let _ = keys.remove_key(ASSIST, &key);
                }
            }
        }
    }
    if prefs.assist_command.is_empty() {
        let _ = keys.remove_key(ASSIST, "command");
    } else {
        keys.set_string(ASSIST, "command", &prefs.assist_command);
    }
    keys.set_boolean(GENERAL, "guide_seen", prefs.guide_seen);
    if prefs.github_host.is_empty() {
        let _ = keys.remove_key(GITHUB, "host");
    } else {
        keys.set_string(GITHUB, "host", &prefs.github_host);
    }
    for (key, value) in [("app_icon", &prefs.app_icon), ("look", &prefs.look)] {
        if value.is_empty() {
            let _ = keys.remove_key(APPEARANCE, key);
        } else {
            keys.set_string(APPEARANCE, key, value);
        }
    }
    if prefs.github_client_id.is_empty() {
        let _ = keys.remove_key(GITHUB, "client_id");
    } else {
        keys.set_string(GITHUB, "client_id", &prefs.github_client_id);
    }
    if prefs.pulls_refresh == PULLS_REFRESH_DEFAULT {
        let _ = keys.remove_key(GITHUB, "pulls_refresh");
    } else {
        keys.set_integer(GITHUB, "pulls_refresh", prefs.pulls_refresh as i32);
    }
    if prefs.inbox_refresh == INBOX_REFRESH_DEFAULT {
        let _ = keys.remove_key(GITHUB, "inbox_refresh");
    } else {
        keys.set_integer(GITHUB, "inbox_refresh", prefs.inbox_refresh as i32);
    }
    // Each key is written only when it is not the default, so that a person who never opened the pane has no group.
    for (key, value) in [
        ("mode", prefs.inbox_mode.as_str()),
        ("hidden_reasons", prefs.inbox_hidden_reasons.as_str()),
        ("hidden_places", prefs.inbox_hidden_places.as_str()),
    ] {
        if value.is_empty() || value == InboxMode::default().key() {
            let _ = keys.remove_key(INBOX, key);
        } else {
            keys.set_string(INBOX, key, value);
        }
    }
    if prefs.inbox_count_own {
        keys.set_boolean(INBOX, "count_own", true);
    } else {
        let _ = keys.remove_key(INBOX, "count_own");
    }
    for (key, color) in DIFF_KEYS.into_iter().zip(&prefs.diff_colors) {
        if color.is_empty() {
            let _ = keys.remove_key(DIFF, key);
        } else {
            keys.set_string(DIFF, key, color);
        }
    }
    // A group with no key left is not worth keeping.
    for group in [DIFF, GITHUB, INBOX] {
        if keys.has_group(group) && keys.keys(group).map_or(true, |left| left.is_empty()) {
            let _ = keys.remove_group(group);
        }
    }
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    }
    keys.save_to_file(path).map_err(|error| error.message().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("atlas-settings-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder to test in");
        folder
    }

    fn changed() -> Prefs {
        Prefs {
            gravatar: false,
            keep_running: true,
            language: "pt_BR".into(),
            updates_check: "download".into(),
            updates_edge: true,
            notifications: false,
            widget: false,
            tray: false,
            activities: false,
            activity_kinds: "operation,checks".into(),
            remotes: false,
            tags: false,
            stashes: false,
            first_parent: true,
            collapse_runs: true,
            run_length: 4,
            date_headings: true,
            page_size: 250,
            file_view: FileView::List,
            diff_layout: DiffLayout::Split,
            diff_colors: ["#112233".into(), "#445566".into(), "#778899".into(), "#aabbcc".into()],
            commit_details: false,
            pull_details: false,
            hide_merged: true,
            quiet_until: 1_800_000_000,
            flat_branches: true,
            allow_force_push: true,
            github_projects: true,
            hover_cards: false,
            hover_delay: 900,
            assist_enabled: false,
            assist_confirm: false,
            assist_provider: "claude".into(),
            assist_models: BTreeMap::from([
                ("claude".to_string(), "a-model".to_string()),
                ("gemini".to_string(), "flash".to_string()),
            ]),
            assist_paths: BTreeMap::from([("openai".to_string(), "/opt/tool/codex".to_string())]),
            assist_command: "ask --brief".into(),
            guide_seen: true,
            github_host: "ghe.example.com".into(),
            github_client_id: "Iv1.abc".into(),
            app_icon: "gnome".into(),
            look: "nord".into(),
            pulls_refresh: 600,
            inbox_refresh: 300,
            inbox_mode: "unread".into(),
            inbox_hidden_reasons: "ci_activity".into(),
            inbox_hidden_places: "acme".into(),
            inbox_count_own: true,
        }
    }

    #[test]
    fn the_inbox_interval_is_kept_only_when_it_is_not_a_minute_and_a_wrong_one_is_a_minute() {
        let folder = folder("inbox-refresh");
        let file = folder.join("settings.ini");
        write(&file, &Prefs { inbox_refresh: 300, ..Prefs::default() }).expect("saved");
        assert_eq!(read(&file).inbox_refresh, 300);
        assert!(std::fs::read_to_string(&file).unwrap().contains("inbox_refresh=300"));
        write(&file, &Prefs::default()).expect("saved");
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(
            !text.contains("inbox_refresh") && !text.contains("[github]"),
            "the default leaves no key and no group: {text}"
        );
        for odd in ["0", "45", "1800", "many"] {
            std::fs::write(&file, format!("[github]\ninbox_refresh={odd}\n")).expect("seeded");
            assert_eq!(read(&file).inbox_refresh, 60, "{odd}");
        }
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn what_the_inbox_gathers_and_shows_is_kept_only_when_it_is_not_the_default_and_a_wrong_value_is_cleaned() {
        let folder = folder("inbox-scope");
        let file = folder.join("settings.ini");
        let chosen = Prefs {
            inbox_mode: "participating".into(),
            inbox_hidden_reasons: "ci_activity,subscribed".into(),
            inbox_hidden_places: "acme,lumen/harbor".into(),
            inbox_count_own: true,
            ..Prefs::default()
        };
        write(&file, &chosen).expect("saved");
        let back = read(&file);
        assert_eq!(
            (
                back.inbox_mode.as_str(),
                back.inbox_hidden_reasons.as_str(),
                back.inbox_hidden_places.as_str(),
                back.inbox_count_own
            ),
            ("participating", "ci_activity,subscribed", "acme,lumen/harbor", true)
        );
        write(&file, &Prefs::default()).expect("saved");
        let text = std::fs::read_to_string(&file).unwrap();
        for part in ["[inbox]", "\nmode=", "hidden_reasons", "hidden_places", "count_own"] {
            assert!(!text.contains(part), "the default leaves no {part} key and no group: {text}");
        }
        std::fs::write(
            &file,
            "[inbox]\nmode=everything\nhidden_reasons=Mention, bogus! _x\nhidden_places=a/b/c,Acme,../x\ncount_own=maybe\n",
        )
        .expect("seeded");
        let odd = read(&file);
        assert_eq!(
            (
                odd.inbox_mode.as_str(),
                odd.inbox_hidden_reasons.as_str(),
                odd.inbox_hidden_places.as_str(),
                odd.inbox_count_own
            ),
            ("all", "mention", "acme", false),
            "an unknown mode is the default, a bad entry is dropped, a bad flag is the default"
        );
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn the_refresh_interval_is_kept_only_when_it_is_not_the_default_and_a_wrong_one_is_the_default() {
        let folder = folder("refresh");
        let file = folder.join("settings.ini");
        write(&file, &Prefs { pulls_refresh: 60, ..Prefs::default() }).expect("saved");
        assert_eq!(read(&file).pulls_refresh, 60);
        assert!(std::fs::read_to_string(&file).unwrap().contains("pulls_refresh=60"));
        write(&file, &Prefs::default()).expect("saved");
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(
            !text.contains("pulls_refresh") && !text.contains("[github]"),
            "the default leaves no key and no group: {text}"
        );
        for odd in ["0", "45", "-300", "many"] {
            std::fs::write(&file, format!("[github]\npulls_refresh={odd}\n")).expect("seeded");
            assert_eq!(read(&file).pulls_refresh, 300, "{odd}");
        }
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn the_run_length_stays_between_two_and_nine() {
        let folder = folder("runs");
        let file = folder.join("settings.ini");
        for (written, read_back) in [("1", 2), ("2", 2), ("9", 9), ("10", 9), ("-4", 2), ("many", 2)] {
            std::fs::write(&file, format!("[graph]\nrun_length={written}\n")).expect("seeded");
            assert_eq!(read(&file).run_length, read_back, "{written}");
        }
        assert!(
            !read(&file).collapse_runs && !read(&file).date_headings,
            "folding and headings are off until they are turned on"
        );
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_missing_file_leaves_the_defaults_the_other_apps_start_from() {
        let folder = folder("missing");
        let prefs = read(&folder.join("settings.ini"));
        assert_eq!(prefs, Prefs::default());
        assert!(
            prefs.gravatar
                && prefs.remotes
                && prefs.tags
                && prefs.stashes
                && !prefs.first_parent
                && prefs.commit_details
                && prefs.pull_details
        );
        assert!(!prefs.keep_running, "the app quits with its last window until it is asked not to");
        assert!(prefs.notifications, "the notices are sent until they are turned off, as on macOS");
        assert_eq!((prefs.page_size, prefs.file_view, prefs.diff_layout), (500, FileView::Tree, DiffLayout::Inline));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn every_setting_is_read_back_and_the_folder_is_made() {
        let folder = folder("round");
        let file = folder.join("git-atlas").join("settings.ini");
        write(&file, &changed()).expect("written");
        assert_eq!(read(&file), changed());
        write(&file, &Prefs::default()).expect("written");
        assert_eq!(read(&file), Prefs::default());
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_diff_colour_is_read_as_six_digits_and_a_text_that_is_not_a_colour_is_no_pick() {
        let folder = folder("colors");
        let file = folder.join("settings.ini");
        std::fs::write(
            &file,
            "[diff]\nadded_light=#2DA44E\nremoved_light=red\nadded_dark=#3fb95\nremoved_dark=  #F85149 \n",
        )
        .expect("seeded");
        let [added_light, removed_light, added_dark, removed_dark] = read(&file).diff_colors;
        assert_eq!(
            (added_light.as_str(), removed_light.as_str(), added_dark.as_str(), removed_dark.as_str()),
            ("#2da44e", "", "", "#f85149")
        );
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_colour_that_is_reset_leaves_no_key_and_no_empty_group_but_other_keys_stay() {
        let folder = folder("reset");
        let file = folder.join("settings.ini");
        let picked =
            Prefs { diff_colors: ["#112233".into(), String::new(), String::new(), String::new()], ..Prefs::default() };
        write(&file, &picked).expect("written");
        assert!(std::fs::read_to_string(&file).expect("read").contains("added_light=#112233"));
        write(&file, &Prefs::default()).expect("written");
        let text = std::fs::read_to_string(&file).expect("read");
        assert!(!text.contains("[diff]") && !text.contains("added_light"), "{text}");
        assert!(text.contains("gravatar=true"));
        std::fs::write(&file, "[diff]\nfuture_key=1\nadded_light=#112233\n").expect("seeded");
        write(&file, &Prefs::default()).expect("written");
        let text = std::fs::read_to_string(&file).expect("read");
        assert!(text.contains("[diff]") && text.contains("future_key=1") && !text.contains("added_light"), "{text}");
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_key_this_version_does_not_know_survives_a_write() {
        let folder = folder("keep");
        let file = folder.join("settings.ini");
        std::fs::write(&file, "[general]\ngravatar=true\nlayout=wide\n\n[other]\nx=1\n").expect("seeded");
        write(&file, &Prefs { gravatar: false, ..Prefs::default() }).expect("written");
        let text = std::fs::read_to_string(&file).expect("read");
        assert!(text.contains("layout=wide") && text.contains("x=1") && text.contains("gravatar=false"), "{text}");
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn the_single_model_and_path_of_an_older_file_are_the_copilot_ones_and_are_rewritten_per_provider() {
        let folder = folder("assist-old");
        let file = folder.join("settings.ini");
        std::fs::write(&file, "[assistant]\nprovider=custom\nmodel=gpt-x\npath=/opt/copilot\ncommand=ask\n")
            .expect("seeded");
        let prefs = read(&file);
        assert_eq!(prefs.assist_provider, "custom");
        assert_eq!(prefs.assist_models, BTreeMap::from([("copilot".to_string(), "gpt-x".to_string())]));
        assert_eq!(prefs.assist_paths, BTreeMap::from([("copilot".to_string(), "/opt/copilot".to_string())]));
        write(&file, &prefs).expect("written");
        let text = std::fs::read_to_string(&file).expect("read");
        assert!(text.contains("model_copilot=gpt-x") && text.contains("path_copilot=/opt/copilot"), "{text}");
        assert!(
            !text.lines().any(|line| line.starts_with("model=") || line.starts_with("path=")),
            "the old keys are gone: {text}"
        );
        assert_eq!(read(&file), prefs, "and it reads back the same");
        std::fs::write(&file, "[assistant]\nprovider=gemini\nmodel=old\nmodel_copilot=new\nmodel_claude=sonnet\n")
            .expect("seeded");
        let prefs = read(&file);
        assert_eq!(
            (
                prefs.assist_provider.as_str(),
                prefs.assist_models["copilot"].as_str(),
                prefs.assist_models["claude"].as_str()
            ),
            ("gemini", "new", "sonnet"),
            "the key of its own wins"
        );
        std::fs::write(&file, "[assistant]\nprovider=nonsense\n").expect("seeded");
        assert_eq!(read(&file).assist_provider, "copilot", "an unknown provider is the default one");
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_value_that_is_not_what_it_should_be_leaves_only_that_setting_at_its_default() {
        let folder = folder("bad");
        let file = folder.join("settings.ini");
        std::fs::write(&file, "this is not an ini file\n").expect("seeded");
        assert_eq!(read(&file), Prefs::default());
        std::fs::write(
            &file,
            "[general]\ngravatar=maybe\n[graph]\nremotes=false\npage_size=lots\ntags=1\n[changes]\nfile_view=Tree\ndiff_layout=split\n",
        )
        .expect("seeded");
        let prefs = read(&file);
        assert!(prefs.gravatar, "not a boolean");
        assert!(!prefs.remotes, "this one was fine");
        assert_eq!(prefs.page_size, 500, "not a number");
        assert_eq!(prefs.file_view, FileView::Tree, "an unknown word");
        assert_eq!(prefs.diff_layout, DiffLayout::Split, "this one was fine");
        std::fs::write(&file, "garbage [[[\n").expect("seeded");
        write(&file, &changed()).expect("written");
        assert_eq!(read(&file), changed());
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_page_outside_the_range_is_pulled_into_it() {
        let folder = folder("range");
        let file = folder.join("settings.ini");
        for (text, expected) in
            [("0", 50), ("-5", 50), ("49", 50), ("50", 50), ("5000", 5000), ("5001", 5000), ("2000000000", 5000)]
        {
            std::fs::write(&file, format!("[graph]\npage_size={text}\n")).expect("seeded");
            assert_eq!(read(&file).page_size, expected, "{text}");
        }
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_folder_that_cannot_be_made_is_an_error_not_a_panic() {
        let folder = folder("blocked");
        let blocker = folder.join("a-file");
        std::fs::write(&blocker, "x").expect("seeded");
        assert!(write(&blocker.join("git-atlas").join("settings.ini"), &Prefs::default()).is_err());
        let _ = std::fs::remove_dir_all(folder);
    }
}
