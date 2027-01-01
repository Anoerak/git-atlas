//! A bug report from the app: the facts about the system that go with it, the issue it makes on the repository, and the address of the
//! page that opens the same report in the browser. Nothing of the person's repositories, paths, names or token is in it.

use atlas_core::text::tl;
use atlas_core::tlf;
use serde_json::json;

use crate::client::Client;
use crate::error::GitHubError;
use crate::fetch_notifications::escaped;
use crate::hosts::service;
use crate::pull_write::{Written, refused, repo_root, text_of, title_of};
use crate::updates::REPO;

/// The longest address the issue page is opened with. GitHub refuses a long one, and a browser should not be handed a whole log.
const MAX_ADDRESS: usize = 7_000;

/// What is told of the machine. A fact that is not known is left out of the report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct System {
    pub version: String,
    pub build: Option<u64>,
    /// The commit the package was built from, when the packaging said which.
    pub commit: String,
    pub rustc: String,
    pub target: String,
    pub profile: String,
    pub arch: String,
    pub distribution: String,
    pub desktop: String,
    pub session: String,
    pub gtk: String,
    pub adwaita: String,
    /// The language the system asks the window to be in, as a locale name without its encoding.
    pub language: String,
}

fn joined(parts: &[&str], between: &str) -> String {
    parts.iter().filter(|part| !part.trim().is_empty()).copied().collect::<Vec<_>>().join(between)
}

/// One line for control characters and the like: a value read from the environment goes into the report as plain text.
fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(120).collect()
}

impl System {
    /// A Markdown list, one fact a line.
    pub fn lines(&self) -> String {
        let version = match self.build {
            Some(build) => format!("{} (build {build})", clean(&self.version)),
            None => clean(&self.version),
        };
        let system = joined(&[&clean(&self.distribution), &clean(&self.arch)], ", ");
        let desktop = joined(&[&clean(&self.desktop), &clean(&self.session)], ", ");
        let toolkit = joined(
            &[
                &if self.gtk.is_empty() { String::new() } else { format!("GTK {}", clean(&self.gtk)) },
                &if self.adwaita.is_empty() { String::new() } else { format!("libadwaita {}", clean(&self.adwaita)) },
            ],
            ", ",
        );
        let built = joined(
            &[
                &if self.commit.is_empty() { String::new() } else { format!("commit {}", clean(&self.commit)) },
                &if self.rustc.is_empty() { String::new() } else { format!("rustc {}", clean(&self.rustc)) },
                &clean(&self.profile),
                &clean(&self.target),
            ],
            ", ",
        );
        [
            ("Git Atlas", version),
            ("Build", built),
            ("System", system),
            ("Desktop", desktop),
            ("Toolkit", toolkit),
            ("Language", clean(&self.language)),
        ]
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| format!("- {name}: {value}"))
        .collect::<Vec<_>>()
        .join("\n")
    }
}

const FIRST: &str = "## What happens\n\n";

/// Where the caret starts: in the blank line under the first heading.
pub const WRITE_AT: i32 = FIRST.len() as i32;

/// The text the person starts from: a place for what happens, then the system.
pub fn skeleton(system: &System) -> String {
    format!("{FIRST}\n\n## System\n\n{}\n", system.lines())
}

/// A report is worth sending when the person wrote something of their own.
pub fn is_written(body: &str, system: &System) -> bool {
    let strip = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    strip(body) != strip(&skeleton(system)) && !body.trim().is_empty()
}

/// The address of the new issue page with the title and the text filled in, or none when it would be too long for one.
pub fn new_issue_page(web_base: &str, title: &str, body: &str) -> Option<String> {
    let base = web_base.trim_end_matches('/');
    if !base.starts_with("https://") {
        return None;
    }
    let address =
        format!("{base}/{REPO}/issues/new?labels=bug&title={}&body={}", escaped(title.trim()), escaped(body.trim()));
    (address.len() <= MAX_ADDRESS).then_some(address)
}

/// The same page with nothing filled in, for a report that is too long for the address and goes in by hand.
pub fn blank_issue_page(web_base: &str) -> Option<String> {
    let base = web_base.trim_end_matches('/');
    base.starts_with("https://").then(|| format!("{base}/{REPO}/issues/new?labels=bug"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedIssue {
    pub number: i64,
    pub url: String,
}

/// Makes the issue on the repository of Git Atlas with the signed in account. Made once: a repeat after a lost answer would make two.
pub fn create_issue(client: &Client, title: &str, body: &str) -> Result<CreatedIssue, GitHubError> {
    let root = repo_root(REPO).ok_or_else(|| refused(&tl("That is not a repository.")))?;
    let payload = json!({"title": title_of(title)?, "body": text_of(body, Written::Report)?, "labels": ["bug"]});
    let answer = client.rest_write("POST", &client.resolve(&format!("{root}/issues")), Some(&payload))?;
    let number = answer["number"].as_i64().filter(|number| *number > 0);
    let url = answer["html_url"].as_str().filter(|url| url.starts_with("https://") || url.starts_with("http://"));
    match (number, url) {
        (Some(number), Some(url)) => Ok(CreatedIssue { number, url: url.to_string() }),
        _ => Err(GitHubError::Api(tlf!("{service} did not say which issue it made.", service = service()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn system() -> System {
        System {
            version: "0.1.0".into(),
            build: Some(102),
            arch: "aarch64".into(),
            distribution: "Arch Linux ARM".into(),
            desktop: "Hyprland".into(),
            session: "wayland".into(),
            gtk: "4.24.2".into(),
            adwaita: "1.10.0".into(),
            ..System::default()
        }
    }

    #[test]
    fn the_system_lines_name_each_fact_once_and_leave_out_what_is_not_known() {
        assert_eq!(
            system().lines(),
            "- Git Atlas: 0.1.0 (build 102)\n- System: Arch Linux ARM, aarch64\n- Desktop: Hyprland, wayland\n- Toolkit: GTK 4.24.2, libadwaita 1.10.0"
        );
        let bare = System { version: "0.1.0".into(), arch: "x86_64".into(), ..System::default() };
        assert_eq!(bare.lines(), "- Git Atlas: 0.1.0\n- System: x86_64");
        assert_eq!(System::default().lines(), "");
    }

    #[test]
    fn the_build_and_the_language_have_a_line_each_and_only_the_known_parts_of_the_build_are_named() {
        let built = System {
            commit: "3af339b12345".into(),
            rustc: "1.100.1".into(),
            profile: "release".into(),
            target: "aarch64-unknown-linux-gnu".into(),
            language: "de_DE".into(),
            ..system()
        };
        assert_eq!(
            built.lines(),
            "- Git Atlas: 0.1.0 (build 102)\n- Build: commit 3af339b12345, rustc 1.100.1, release, aarch64-unknown-linux-gnu\n- System: Arch Linux ARM, aarch64\n- Desktop: Hyprland, wayland\n- Toolkit: GTK 4.24.2, libadwaita 1.10.0\n- Language: de_DE"
        );
        let by_hand = System { rustc: "1.100.1".into(), profile: "debug".into(), ..System::default() };
        assert_eq!(by_hand.lines(), "- Build: rustc 1.100.1, debug");
    }

    #[test]
    fn a_value_from_the_environment_cannot_break_the_list_or_run_long() {
        let odd = System { version: "0.1.0".into(), desktop: "KDE\n- Token: abc".into(), ..System::default() };
        assert_eq!(odd.lines(), "- Git Atlas: 0.1.0\n- Desktop: KDE- Token: abc");
        let long = System { version: "x".repeat(500), ..System::default() };
        assert_eq!(long.lines().len(), "- Git Atlas: ".len() + 120);
    }

    #[test]
    fn a_report_is_written_when_the_person_added_something() {
        let sys = system();
        let blank = skeleton(&sys);
        assert!(blank.starts_with("## What happens\n\n\n\n## System\n\n- Git Atlas: 0.1.0 (build 102)"));
        assert!(blank[WRITE_AT as usize..].starts_with("\n\n## System"), "the caret starts under the first heading");
        assert!(!is_written(&blank, &sys));
        assert!(!is_written("", &sys));
        assert!(!is_written(&format!("  {blank}  "), &sys));
        assert!(is_written(&blank.replace("What happens\n\n", "What happens\n\nIt crashes.\n"), &sys));
    }

    #[test]
    fn the_issue_page_has_the_text_escaped_and_is_refused_when_too_long_or_not_https() {
        let page = new_issue_page("https://github.com/", " It crashes ", "a b\n& c=d#e").unwrap();
        assert_eq!(
            page,
            "https://github.com/Anoerak/git-atlas/issues/new?labels=bug&title=It%20crashes&body=a%20b%0A%26%20c%3Dd%23e"
        );
        assert!(new_issue_page("http://github.com", "t", "b").is_none());
        assert!(new_issue_page("https://github.com", "t", &"x".repeat(7000)).is_none());
        assert!(new_issue_page("https://github.com", "t", &"x".repeat(100)).is_some());
        assert_eq!(
            blank_issue_page("https://github.com/").as_deref(),
            Some("https://github.com/Anoerak/git-atlas/issues/new?labels=bug")
        );
        assert_eq!(blank_issue_page("file:///x"), None);
    }
}
