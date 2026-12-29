//! The words of an update: the banner of a window and the status row of Settings, both from the same state.

use atlas_github::updates::Update;

use super::state::State;
use crate::i18n::{tr, tr_f};

pub struct View {
    pub title: String,
    /// The label of the button and the action it runs.
    pub button: Option<(String, &'static str)>,
}

pub fn version_text(update: &Update) -> String {
    let package = &update.package;
    match package.build {
        Some(build) if update.prerelease => {
            tr_f!("{version}, build {build} from main", version = package.version, build = build)
        }
        Some(build) => tr_f!("{version}, build {build}", version = package.version, build = build),
        None => package.version.clone(),
    }
}

fn plain(title: String) -> Option<View> {
    Some(View { title, button: None })
}

fn with_button(title: String, label: String, action: &'static str) -> Option<View> {
    Some(View { title, button: Some((label, action)) })
}

/// What the banner says. An update that was found or fetched is always said; the rest only while `announce` is set, which a check that
/// the person asked for sets, so that a check that runs by itself says nothing unless there is something to do.
pub fn banner_view(state: &State, announce: bool) -> Option<View> {
    match state {
        State::Available(update) => with_button(
            tr_f!("Git Atlas {version} is available.", version = version_text(update)),
            tr("Download"),
            "app.download-update",
        ),
        State::Downloading(update) => plain(tr_f!("Downloading {file}…", file = update.package.file)),
        State::Ready { command, .. } => with_button(
            tr_f!("Downloaded and checked. To install it, run: {command}", command = command),
            tr("Copy command"),
            "app.copy-update-command",
        ),
        State::DownloadFailed { text, .. } => with_button(
            tr_f!("The update could not be downloaded: {reason}", reason = text),
            tr("Open the release page"),
            "app.show-update-page",
        ),
        State::Checking if announce => plain(tr("Checking for updates…")),
        State::Current if announce => plain(tr("Git Atlas is up to date.")),
        State::CheckFailed(text) if announce => plain(tr_f!("Could not check for updates: {reason}", reason = text)),
        State::SignedOut if announce => {
            plain(tr("Sign in to check for updates: the releases are in a repository that needs an account."))
        }
        State::NoPackage if announce => plain(tr("There is no package for this system. The releases are on GitHub.")),
        _ => None,
    }
}

/// The line under "Check now" in Settings.
pub fn status_text(state: &State) -> String {
    match state {
        State::Idle => tr("Not checked yet."),
        State::Checking => tr("Checking…"),
        State::Current => tr("Git Atlas is up to date."),
        State::Available(update) => tr_f!("Git Atlas {version} is available.", version = version_text(update)),
        State::Downloading(update) => tr_f!("Downloading {file}…", file = update.package.file),
        State::Ready { path, .. } => tr_f!("Downloaded and checked: {path}", path = path.display()),
        State::SignedOut => tr("Sign in with an account that can read the repository."),
        State::NoPackage => tr("There is no package for this system."),
        State::CheckFailed(text) => tr_f!("Could not check: {reason}", reason = text),
        State::DownloadFailed { text, .. } => tr_f!("The download failed: {reason}", reason = text),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use atlas_github::updates::Package;

    use super::*;

    fn update(build: Option<u64>, prerelease: bool) -> Update {
        Update {
            tag: "linux-edge".into(),
            page: "https://github.com/x/y/releases/tag/linux-edge".into(),
            prerelease,
            package: Package {
                file: "git-atlas-0.2.0-1.9-aarch64.pkg.tar.zst".into(),
                version: "0.2.0".into(),
                build,
                size: 10,
                api_url: "https://api.github.com/a/7".into(),
                sha256: None,
            },
        }
    }

    #[test]
    fn a_version_says_its_build_and_where_it_comes_from() {
        assert_eq!(version_text(&update(None, false)), "0.2.0");
        assert_eq!(version_text(&update(Some(9), false)), "0.2.0, build 9");
        assert_eq!(version_text(&update(Some(9), true)), "0.2.0, build 9 from main");
    }

    #[test]
    fn an_update_is_always_said_and_the_rest_only_when_a_check_was_asked_for() {
        let found = State::Available(update(Some(9), false));
        let ready = State::Ready {
            update: update(None, false),
            path: PathBuf::from("/c/p"),
            command: "sudo pacman -U /c/p".into(),
        };
        for state in [&found, &ready, &State::Downloading(update(None, false))] {
            assert!(banner_view(state, false).is_some());
        }
        for state in
            [State::Checking, State::Current, State::SignedOut, State::NoPackage, State::CheckFailed("x".into())]
        {
            assert!(banner_view(&state, false).is_none(), "{state:?}");
            assert!(banner_view(&state, true).is_some(), "{state:?}");
        }
        assert!(banner_view(&State::Idle, true).is_none());
    }

    #[test]
    fn the_buttons_run_the_actions_that_exist() {
        let found = banner_view(&State::Available(update(None, false)), false).expect("a view");
        assert_eq!(found.button.map(|(_, action)| action), Some("app.download-update"));
        let ready = State::Ready { update: update(None, false), path: PathBuf::from("/c/p"), command: "c".into() };
        assert_eq!(
            banner_view(&ready, false).and_then(|v| v.button).map(|(_, action)| action),
            Some("app.copy-update-command")
        );
        let failed = State::DownloadFailed { update: update(None, false), text: "no".into() };
        assert_eq!(
            banner_view(&failed, false).and_then(|v| v.button).map(|(_, action)| action),
            Some("app.show-update-page")
        );
        assert!(banner_view(&State::Downloading(update(None, false)), false).is_some_and(|v| v.button.is_none()));
    }

    #[test]
    fn every_state_has_a_status_line() {
        for state in [
            State::Idle,
            State::Checking,
            State::Current,
            State::SignedOut,
            State::NoPackage,
            State::CheckFailed("x".into()),
        ] {
            assert!(!status_text(&state).is_empty());
        }
    }
}
