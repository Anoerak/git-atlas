//! The settings file: an ini file in the user's config folder, read and written with GKeyFile.

use std::path::{Path, PathBuf};

use atlas_core::read_graph::PAGE_SIZE;
use gtk::glib;

use super::kinds;
use super::choices::{DiffLayout, FileView, INBOX_REFRESH_DEFAULT, PULLS_REFRESH_DEFAULT, RUN_MIN, clamp_inbox_refresh, clamp_page, clamp_pulls_refresh, clamp_run_length};
use crate::theme::diff_colors::normalize;

const GENERAL: &str = "general";
const GRAPH: &str = "graph";
const CHANGES: &str = "changes";
const DIFF: &str = "diff";
const WINDOW: &str = "window";
const GIT: &str = "git";
const GITHUB: &str = "github";
const APPEARANCE: &str = "appearance";
const NOTIFICATIONS: &str = "notifications";
const ACTIVITIES: &str = "activities";
const SURFACES: &str = "surfaces";

// The four colours of the diff, as `#rrggbb`; an empty text is no pick, and the theme's own green or red stays.
const DIFF_KEYS: [&str; 4] = ["added_light", "removed_light", "added_dark", "removed_dark"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prefs {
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
    // The sidebar leaves out the branches that are merged into the one checked out.
    pub hide_merged: bool,
    // Whether a branch rewritten here may be pushed over its remote copy, with a lease. Off until the user turns it on.
    pub allow_force_push: bool,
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
    // The id of the app icon variant and of the look; empty is the first of each.
    pub app_icon: String,
    pub look: String,
}

// The values the macOS app and the extension start from.
impl Default for Prefs {
    fn default() -> Self {
        Self {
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
            allow_force_push: false,
            guide_seen: false,
            github_host: String::new(),
            github_client_id: String::new(),
            app_icon: String::new(),
            look: String::new(),
            pulls_refresh: PULLS_REFRESH_DEFAULT,
            inbox_refresh: INBOX_REFRESH_DEFAULT,
        }
    }
}

pub fn path() -> PathBuf {
    glib::user_config_dir().join("git-atlas").join("settings.ini")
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
        notifications: flag(NOTIFICATIONS, "send", defaults.notifications),
        widget: flag(SURFACES, "widget", defaults.widget),
        tray: flag(SURFACES, "tray", defaults.tray),
        activities: flag(ACTIVITIES, "show", defaults.activities),
        activity_kinds: keys.string(ACTIVITIES, "kinds").map(|text| kinds::upgrade(&text)).unwrap_or(defaults.activity_kinds),
        remotes: flag(GRAPH, "remotes", defaults.remotes),
        tags: flag(GRAPH, "tags", defaults.tags),
        stashes: flag(GRAPH, "stashes", defaults.stashes),
        first_parent: flag(GRAPH, "first_parent", defaults.first_parent),
        collapse_runs: flag(GRAPH, "collapse_runs", defaults.collapse_runs),
        run_length: keys.integer(GRAPH, "run_length").map_or(defaults.run_length, |count| clamp_run_length(i64::from(count))),
        date_headings: flag(GRAPH, "date_headings", defaults.date_headings),
        page_size: keys.integer(GRAPH, "page_size").map_or(defaults.page_size, |count| clamp_page(i64::from(count))),
        file_view: keys.string(CHANGES, "file_view").ok().and_then(|word| FileView::from_key(&word)).unwrap_or(defaults.file_view),
        diff_layout: keys.string(CHANGES, "diff_layout").ok().and_then(|word| DiffLayout::from_key(&word)).unwrap_or(defaults.diff_layout),
        diff_colors: DIFF_KEYS.map(|key| keys.string(DIFF, key).map(|text| normalize(&text)).unwrap_or_default()),
        commit_details: flag(WINDOW, "commit_details", defaults.commit_details),
        pull_details: flag(WINDOW, "pull_details", defaults.pull_details),
        hide_merged: flag(WINDOW, "hide_merged", defaults.hide_merged),
        allow_force_push: flag(GIT, "allow_force_push", defaults.allow_force_push),
        guide_seen: flag(GENERAL, "guide_seen", defaults.guide_seen),
        github_host: keys.string(GITHUB, "host").map(|text| text.trim().to_string()).unwrap_or_default(),
        github_client_id: keys.string(GITHUB, "client_id").map(|text| text.trim().to_string()).unwrap_or_default(),
        app_icon: keys.string(APPEARANCE, "app_icon").map(|text| text.trim().to_string()).unwrap_or_default(),
        look: keys.string(APPEARANCE, "look").map(|text| text.trim().to_string()).unwrap_or_default(),
        pulls_refresh: keys.integer(GITHUB, "pulls_refresh").map_or(defaults.pulls_refresh, |seconds| clamp_pulls_refresh(i64::from(seconds))),
        inbox_refresh: keys.integer(GITHUB, "inbox_refresh").map_or(defaults.inbox_refresh, |seconds| clamp_inbox_refresh(i64::from(seconds))),
    }
}

/// Writes `prefs` and keeps the keys this version does not know. A file that cannot be parsed is replaced.
pub fn write(path: &Path, prefs: &Prefs) -> Result<(), String> {
    let keys = glib::KeyFile::new();
    let _ = keys.load_from_file(path, glib::KeyFileFlags::NONE);
    keys.set_boolean(GENERAL, "gravatar", prefs.gravatar);
    keys.set_boolean(GENERAL, "keep_running", prefs.keep_running);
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
    keys.set_boolean(GIT, "allow_force_push", prefs.allow_force_push);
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
    for (key, color) in DIFF_KEYS.into_iter().zip(&prefs.diff_colors) {
        if color.is_empty() {
            let _ = keys.remove_key(DIFF, key);
        } else {
            keys.set_string(DIFF, key, color);
        }
    }
    // A group with no key left is not worth keeping.
    for group in [DIFF, GITHUB] {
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
            allow_force_push: true,
            guide_seen: true,
            github_host: "ghe.example.com".into(),
            github_client_id: "Iv1.abc".into(),
            app_icon: "gnome".into(),
            look: "nord".into(),
            pulls_refresh: 600,
            inbox_refresh: 300,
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
        assert!(!text.contains("inbox_refresh") && !text.contains("[github]"), "the default leaves no key and no group: {text}");
        for odd in ["0", "45", "1800", "many"] {
            std::fs::write(&file, format!("[github]\ninbox_refresh={odd}\n")).expect("seeded");
            assert_eq!(read(&file).inbox_refresh, 60, "{odd}");
        }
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
        assert!(!text.contains("pulls_refresh") && !text.contains("[github]"), "the default leaves no key and no group: {text}");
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
        assert!(!read(&file).collapse_runs && !read(&file).date_headings, "folding and headings are off until they are turned on");
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_missing_file_leaves_the_defaults_the_other_apps_start_from() {
        let folder = folder("missing");
        let prefs = read(&folder.join("settings.ini"));
        assert_eq!(prefs, Prefs::default());
        assert!(prefs.gravatar && prefs.remotes && prefs.tags && prefs.stashes && !prefs.first_parent && prefs.commit_details && prefs.pull_details);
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
        std::fs::write(&file, "[diff]\nadded_light=#2DA44E\nremoved_light=red\nadded_dark=#3fb95\nremoved_dark=  #F85149 \n").expect("seeded");
        let [added_light, removed_light, added_dark, removed_dark] = read(&file).diff_colors;
        assert_eq!((added_light.as_str(), removed_light.as_str(), added_dark.as_str(), removed_dark.as_str()), ("#2da44e", "", "", "#f85149"));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_colour_that_is_reset_leaves_no_key_and_no_empty_group_but_other_keys_stay() {
        let folder = folder("reset");
        let file = folder.join("settings.ini");
        let picked = Prefs { diff_colors: ["#112233".into(), String::new(), String::new(), String::new()], ..Prefs::default() };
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
        for (text, expected) in [("0", 50), ("-5", 50), ("49", 50), ("50", 50), ("5000", 5000), ("5001", 5000), ("2000000000", 5000)] {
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
