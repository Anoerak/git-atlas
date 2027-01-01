//! Port of remote-url.swift: the web page of a commit, from the address of a remote, for GitHub-style hosts.

use crate::action_error::ActionError;
use crate::git::Git;
use crate::text::tl;
use crate::tlf;

// `scheme://[user@]host[:port]/path`, for the schemes git speaks to a web host or over ssh.
fn from_scheme(url: &str) -> Option<(String, String)> {
    let (scheme, rest) = url.split_once("://")?;
    if !["https", "http", "ssh", "git"].contains(&scheme.to_ascii_lowercase().as_str()) {
        return None;
    }
    let (authority, path) = rest.split_once('/')?;
    let authority = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let host = match authority.split_once(':') {
        Some((host, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => host,
        Some(_) => return None,
        None => authority,
    };
    Some((host.to_string(), path.to_string()))
}

// `[user@]host:path`, the form that has no scheme; a `host:` followed by `//` is a scheme and not this.
fn from_scp(url: &str) -> Option<(String, String)> {
    if url.contains("://") {
        return None;
    }
    let (left, path) = url.split_once(':')?;
    let host = left.rsplit_once('@').map_or(left, |(_, host)| host);
    (!host.is_empty() && !host.contains('/') && !path.is_empty()).then(|| (host.to_string(), path.to_string()))
}

fn tidy(path: &str) -> Option<String> {
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path).trim_matches('/');
    (!path.is_empty()).then(|| path.to_string())
}

/// The web address of one commit for a remote address, or None when the address is not one of a host (a folder on disk, say).
pub fn commit_url(remote_url: &str, hash: &str) -> Option<String> {
    let url = remote_url.trim();
    let (host, path) = from_scheme(url).or_else(|| from_scp(url))?;
    let path = tidy(&path)?;
    if host.is_empty() || !host.contains('.') {
        return None;
    }
    let lower = host.to_ascii_lowercase();
    let segment = if lower.contains("gitlab") {
        "-/commit"
    } else if lower.contains("bitbucket") {
        "commits"
    } else {
        "commit"
    };
    Some(format!("https://{host}/{path}/{segment}/{hash}"))
}

/// The web page of a commit on origin, or on the first remote when there is no origin.
pub fn remote_commit_page(git: &Git, hash: &str) -> Result<String, ActionError> {
    let remotes = crate::remote_actions::list_remotes(git);
    let name = if remotes.iter().any(|remote| remote == "origin") {
        Some("origin".to_string())
    } else {
        remotes.first().cloned()
    }
    .ok_or_else(|| ActionError::refused(tl("This repository has no remote.")))?;
    let url = git.probe(&["remote", "get-url", &name]).unwrap_or_default();
    commit_url(&url, hash).ok_or_else(|| {
        ActionError::refused(tlf!("Cannot build a web address from the URL of remote {name}.", name = name))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "abc123";

    #[test]
    fn every_way_of_writing_a_github_remote_gives_the_same_page() {
        let page = "https://github.com/acme/harbor/commit/abc123";
        for url in [
            "https://github.com/acme/harbor.git",
            "https://github.com/acme/harbor",
            "https://github.com/acme/harbor/",
            "https://user@github.com/acme/harbor.git",
            "git@github.com:acme/harbor.git",
            "ssh://git@github.com/acme/harbor.git",
            "ssh://git@github.com:22/acme/harbor.git",
            "git://github.com/acme/harbor.git",
            "  git@github.com:acme/harbor.git\n",
        ] {
            assert_eq!(commit_url(url, HASH).as_deref(), Some(page), "{url}");
        }
    }

    #[test]
    fn gitlab_and_bitbucket_have_their_own_segment_and_subgroups_stay() {
        assert_eq!(
            commit_url("git@gitlab.com:group/sub/proj.git", HASH).as_deref(),
            Some("https://gitlab.com/group/sub/proj/-/commit/abc123")
        );
        assert_eq!(
            commit_url("https://bitbucket.org/team/repo.git", HASH).as_deref(),
            Some("https://bitbucket.org/team/repo/commits/abc123")
        );
        assert_eq!(
            commit_url("https://codeberg.org/o/r.git", HASH).as_deref(),
            Some("https://codeberg.org/o/r/commit/abc123")
        );
        assert_eq!(commit_url("git@git.sr.ht:~o/r", HASH).as_deref(), Some("https://git.sr.ht/~o/r/commit/abc123"));
    }

    #[test]
    fn a_folder_on_disk_or_nonsense_is_no_address() {
        for url in [
            "/srv/git/harbor.git",
            "../harbor",
            "C:/repo",
            "harbor",
            "",
            "file:///srv/harbor.git",
            "https://github.com",
            "https://github.com/",
            "ftp://github.com/a/b",
            "https://host:x/a/b",
        ] {
            assert_eq!(commit_url(url, HASH), None, "{url}");
        }
    }
}
