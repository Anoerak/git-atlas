//! What the app calls the service that is signed in, for its words ("Open on GitHub", "Could not reach Codeberg"). The API the app
//! speaks is GitHub's, on github.com or on an Enterprise host; the name follows the host, so the wording is already right when a second
//! kind of host comes (PLAN item 17). Wording only: nothing here decides what a host can do.

use std::sync::RwLock;

use crate::endpoints::{DOT_COM, normalize_host};

static SERVICE: RwLock<String> = RwLock::new(String::new());

/// The brand of a well-known host, else the host itself as typed (`ghe.example.com`); GitHub when nothing was typed.
pub fn display_name(host_text: &str) -> String {
    let host = normalize_host(host_text);
    match host.as_str() {
        "" | DOT_COM => "GitHub".into(),
        "gitlab.com" => "GitLab".into(),
        "codeberg.org" => "Codeberg".into(),
        "bitbucket.org" => "Bitbucket".into(),
        "gitea.com" => "Gitea".into(),
        "sr.ht" => "Sourcehut".into(),
        _ if host.ends_with(".sr.ht") => "Sourcehut".into(),
        _ => host,
    }
}

/// "Open on GitHub": the entry that opens a pull request or a thread on the site.
pub fn open_on() -> String {
    atlas_core::tlf!("Open on {service}", service = service())
}

/// The host in use: from now on `service()` answers with its name. Called by the app when it starts and when the host changes.
pub fn set_service(host_text: &str) {
    let name = display_name(host_text);
    if let Ok(mut service) = SERVICE.write() {
        *service = name;
    }
}

/// The name to put in a sentence; GitHub until `set_service` is called.
pub fn service() -> String {
    match SERVICE.read() {
        Ok(service) if !service.is_empty() => service.clone(),
        _ => "GitHub".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_typed_and_github_com_are_github_and_the_known_hosts_have_their_brand() {
        for text in ["", "  ", "github.com", "https://GitHub.com/", "GITHUB.COM"] {
            assert_eq!(display_name(text), "GitHub", "{text:?}");
        }
        assert_eq!(display_name("gitlab.com"), "GitLab");
        assert_eq!(display_name("https://codeberg.org/"), "Codeberg");
        assert_eq!(display_name("bitbucket.org"), "Bitbucket");
        assert_eq!(display_name("gitea.com"), "Gitea");
        assert_eq!(display_name("sr.ht"), "Sourcehut");
        assert_eq!(display_name("git.sr.ht"), "Sourcehut");
    }

    #[test]
    fn another_host_is_named_by_itself_and_a_lookalike_is_not_a_brand() {
        assert_eq!(display_name("ghe.example.com"), "ghe.example.com");
        assert_eq!(display_name("https://Acme.GHE.com/path"), "acme.ghe.com");
        assert_eq!(display_name("notsr.ht"), "notsr.ht");
        assert_eq!(display_name("gitlab.com.evil.example"), "gitlab.com.evil.example");
    }
}
