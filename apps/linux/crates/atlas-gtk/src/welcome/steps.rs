//! What the Welcome guide says, one step at a time: what each part is for, and one button that goes there. The macOS guide's six
//! steps, with the Linux keys and the widget and tray in place of the notch and the menu bar.

use crate::i18n::{tr, tr_f};

pub struct Step {
    pub icon: &'static str,
    pub title: String,
    pub text: String,
    // The label of the button and the action it runs, as `win.` or `app.` plus the name.
    pub action: Option<(String, &'static str)>,
}

pub fn steps() -> Vec<Step> {
    let service = atlas_github::hosts::service();
    vec![
        Step {
            icon: crate::icons::BRANCH,
            title: tr("Welcome to Git Atlas"),
            text: tr_f!(
                "Your repositories as a graph, your pull requests and your {service} inbox, in this window, in the widget on the bar and in the tray. This takes a minute, and it is in the main menu if you want it again.",
                service = service
            ),
            action: None,
        },
        Step {
            icon: "folder-open-symbolic",
            title: tr("Open a repository"),
            text: tr(
                "Pick any folder inside a git repository. Open as many as you like in the same window: each is a row under Repositories, and Ctrl+Page Down goes to the next. Git Atlas follows the changes as they happen, so there is nothing to refresh.",
            ),
            action: Some((tr("Open Repository…"), "win.open-repository")),
        },
        Step {
            icon: crate::icons::COMPARE,
            title: tr("Graph, Changes, Compare"),
            text: tr(
                "Click a commit to see its files, and a file to read its diff in the panel below. Right-click anything, or press Menu, for its menu. Ctrl+3, Ctrl+4 and Ctrl+5 switch between the pages.",
            ),
            action: Some((tr("Show the Graph"), "win.go-graph")),
        },
        Step {
            icon: crate::icons::PULL,
            title: tr("Pull requests and Inbox"),
            text: tr_f!(
                "Sign in with a token (classic, scopes repo and read:org). You get the pull requests that need you, their checks and conversation as {service} shows them, and your notifications. Comment, review and merge from the panel.",
                service = service
            ),
            action: Some((tr("Open Pull Requests"), "win.go-needs-you")),
        },
        Step {
            icon: "video-display-symbolic",
            title: tr("The widget, the tray and the look"),
            text: tr(
                "On Omarchy the widget on the bar shows a rebase or merge that stopped, a push, the checks on your pull requests and a review asked of you, and opens a card with your pull requests and inbox. The tray icon says how many things need you. Settings turns each of them off, chooses where the notifications go, and picks the look and the icon of the app.",
            ),
            action: Some((tr("Open Settings"), "app.settings")),
        },
        Step {
            icon: "input-keyboard-symbolic",
            title: tr("Keyboard"),
            text: tr(
                "Ctrl+? lists every shortcut, and so does Settings. A few: Ctrl+1 to Ctrl+6 go to a page, Ctrl+B the sidebar, Ctrl+I the details, Ctrl+M the commit box, Ctrl+Shift+F, L and P fetch, pull and push. Arrow keys move through lists, Return opens, Escape leaves a box.",
            ),
            action: Some((tr("Show the Shortcuts"), "app.shortcuts")),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_six_steps_each_with_words_and_the_actions_name_a_group() {
        let all = steps();
        assert_eq!(all.len(), 6);
        let mut titles: Vec<&str> = all.iter().map(|step| step.title.as_str()).collect();
        titles.sort_unstable();
        titles.dedup();
        assert_eq!(titles.len(), 6, "each title once");
        for step in &all {
            assert!(!step.text.is_empty() && !step.icon.is_empty(), "{}", step.title);
            if let Some((label, name)) = &step.action {
                assert!(!label.is_empty() && (name.starts_with("win.") || name.starts_with("app.")), "{name}");
            }
        }
        assert!(all[0].action.is_none(), "the first step only says hello");
    }

    #[test]
    fn the_keys_it_names_are_the_ones_of_the_cheat_sheet() {
        let table = crate::shortcuts::table();
        let keys = |title: &str| {
            table.iter().flat_map(|(_, items)| items.iter()).find(|(name, _)| *name == title).map(|(_, keys)| *keys)
        };
        assert_eq!(keys("Keyboard shortcuts"), Some("<Primary>question"));
        assert_eq!(keys("Pull requests: Needs you"), Some("<Primary>1"));
        assert_eq!(keys("Search the history"), Some("<Primary>6"));
        assert_eq!(keys("Sidebar: show it and go in, again to hide it"), Some("<Primary>b|F9"));
        assert_eq!(keys("Details of the commit, pull request or thread"), Some("<Primary>i"));
        assert_eq!(keys("Commit message box"), Some("<Primary>m"));
        assert_eq!(keys("Fetch"), Some("<Primary><Shift>f"));
        assert_eq!(keys("Pull"), Some("<Primary><Shift>l"));
        assert_eq!(keys("Push"), Some("<Primary><Shift>p"));
        assert_eq!(keys("Next repository of the window"), Some("<Primary>Page_Down"));
    }

    #[test]
    fn no_text_has_a_dash_and_the_keyboard_step_points_at_the_cheat_sheet() {
        for step in steps() {
            assert!(
                !step.text.contains(['\u{2013}', '\u{2014}']) && !step.title.contains(['\u{2013}', '\u{2014}']),
                "{}",
                step.title
            );
        }
        assert!(steps().last().is_some_and(|step| step.text.starts_with("Ctrl+? lists every shortcut")
            && step.action == Some(("Show the Shortcuts".to_string(), "app.shortcuts"))));
    }
}
