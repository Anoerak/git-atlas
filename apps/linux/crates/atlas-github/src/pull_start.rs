//! What is settled before a pull request is opened from a branch, without asking anyone: the repository it goes to, the branch as the
//! remote knows it, the bases to offer and what the title and the description start as.

use crate::repo_names::{RemoteRef, parse_remote_url};
use atlas_core::tlf;

/// The places a template of the description may be, in the order GitHub looks.
pub const TEMPLATE_PATHS: [&str; 4] = [
    ".github/pull_request_template.md",
    ".github/PULL_REQUEST_TEMPLATE.md",
    "docs/pull_request_template.md",
    "pull_request_template.md",
];

/// A template is read up to this many bytes; a longer one is not a template.
pub const MAX_TEMPLATE: u64 = 65_536;

/// The remote the pull request goes to: the one the branch tracks when it is on `host`, else `origin`, else the first that is.
/// `remotes` are (name, address) pairs; a remote on another host or with an address that is a path is left out.
pub fn target_remote(remotes: &[(String, String)], tracked: Option<&str>, host: &str) -> Option<(String, RemoteRef)> {
    let host = host.trim().to_lowercase();
    let on_host: Vec<(&str, RemoteRef)> = remotes
        .iter()
        .filter_map(|(name, url)| {
            parse_remote_url(url).filter(|remote| remote.host == host).map(|remote| (name.as_str(), remote))
        })
        .collect();
    let named = |wanted: &str| on_host.iter().find(|(name, _)| *name == wanted);
    tracked
        .and_then(named)
        .or_else(|| named("origin"))
        .or_else(|| on_host.first())
        .map(|(name, remote)| (name.to_string(), remote.clone()))
}

/// The branch as `remote` knows it: a branch that tracks `origin/other` goes up as `other`; one that tracks nothing, or a branch of
/// another remote, goes up under its own name.
pub fn head_on_remote(branch: &str, tracked: Option<&str>, remote: &str) -> String {
    tracked
        .and_then(|upstream| upstream.strip_prefix(remote))
        .and_then(|rest| rest.strip_prefix('/'))
        .filter(|name| !name.is_empty())
        .unwrap_or(branch)
        .to_string()
}

/// The bases to offer, the default branch first and the others by name. The branch itself and `HEAD` are not among them.
pub fn base_choices(default: &str, remote_branches: &[String], head: &str) -> Vec<String> {
    let mut others: Vec<String> = remote_branches
        .iter()
        .filter(|name| name.as_str() != head && name.as_str() != "HEAD" && name.as_str() != default && !name.is_empty())
        .cloned()
        .collect();
    others.sort();
    others.dedup();
    let mut out = Vec::with_capacity(others.len() + 1);
    if !default.is_empty() && default != head {
        out.push(default.to_string());
    }
    out.extend(others);
    out
}

/// The title to start from: the subject of the commit when the branch holds just one, else the last part of the branch's name as words
/// ("feature/rate-limiter" is "Rate limiter").
pub fn default_title(branch: &str, subject: &str, commits: usize) -> String {
    let subject = subject.trim();
    if commits == 1 && !subject.is_empty() {
        return subject.to_string();
    }
    let last = branch.rsplit('/').next().unwrap_or(branch);
    let words = last.replace(['-', '_'], " ");
    let mut chars = words.trim().chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// The description to start from: the template of the repository when it has one, else the body of the commit when there is just one.
pub fn default_body(template: Option<&str>, commit_body: &str, commits: usize) -> String {
    if let Some(template) = template.map(str::trim_end).filter(|text| !text.trim().is_empty()) {
        return format!("{template}\n");
    }
    if commits == 1 { commit_body.trim().to_string() } else { String::new() }
}

/// Splits `labels` typed as one text (commas, lines) into names, once each.
pub fn typed_names(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in text.split([',', '\n']).map(|part| part.trim().trim_start_matches('@')).filter(|part| !part.is_empty())
    {
        if !out.iter().any(|known| known == name) {
            out.push(name.to_string());
        }
    }
    out
}

/// What is asked of a pull request after it is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extra {
    Labels,
    Assignees,
    Milestone,
}

// A whole sentence for each set of them: their names do not slot into every language.
fn not_set(extras: &[Extra], reason: &str) -> String {
    let has = |extra| extras.contains(&extra);
    match (has(Extra::Labels), has(Extra::Assignees), has(Extra::Milestone)) {
        (true, false, false) => tlf!("the labels could not be set: {reason}", reason = reason),
        (false, true, false) => tlf!("the assignees could not be set: {reason}", reason = reason),
        (false, false, true) => tlf!("the milestone could not be set: {reason}", reason = reason),
        (true, true, false) => tlf!("the labels and assignees could not be set: {reason}", reason = reason),
        (true, false, true) => tlf!("the labels and milestone could not be set: {reason}", reason = reason),
        (false, true, true) => tlf!("the assignees and milestone could not be set: {reason}", reason = reason),
        (true, true, true) => tlf!("the labels, assignees and milestone could not be set: {reason}", reason = reason),
        (false, false, false) => String::new(),
    }
}

/// What is said when the pull request was made but some of what was asked after it was refused. `refused` holds each with the
/// sentence it was refused with. One sentence that fits all is said once.
pub fn partial_note(refused: &[(Extra, String)]) -> Option<String> {
    let (first, rest) = refused.split_first()?;
    if rest.iter().all(|(_, message)| *message == first.1) {
        let all: Vec<Extra> = refused.iter().map(|(extra, _)| *extra).collect();
        return Some(not_set(&all, &first.1));
    }
    Some(refused.iter().map(|(extra, message)| not_set(&[*extra], message)).collect::<Vec<_>>().join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_refused_after_the_pull_request_is_said_in_one_breath() {
        assert_eq!(partial_note(&[]), None);
        assert_eq!(
            partial_note(&[(Extra::Labels, "Not Found (404)".into())]).as_deref(),
            Some("the labels could not be set: Not Found (404)")
        );
        let same = [Extra::Labels, Extra::Assignees, Extra::Milestone].map(|extra| (extra, "No.".to_string()));
        assert_eq!(partial_note(&same).as_deref(), Some("the labels, assignees and milestone could not be set: No."));
        let two = [(Extra::Labels, "A".to_string()), (Extra::Milestone, "B".to_string())];
        assert_eq!(
            partial_note(&two).as_deref(),
            Some("the labels could not be set: A; the milestone could not be set: B")
        );
    }

    fn remotes(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items.iter().map(|(name, url)| (name.to_string(), url.to_string())).collect()
    }

    #[test]
    fn the_remote_is_the_one_the_branch_tracks_then_origin_then_the_first_on_the_host() {
        let all = remotes(&[
            ("fork", "git@github.com:me/app.git"),
            ("origin", "https://github.com/acme/app"),
            ("backup", "https://gitlab.com/acme/app"),
            ("path", "/srv/git/app.git"),
        ]);
        assert_eq!(
            target_remote(&all, Some("fork"), "github.com").map(|found| (found.0, found.1.slug())),
            Some(("fork".into(), "me/app".into()))
        );
        assert_eq!(
            target_remote(&all, None, "github.com").map(|found| (found.0, found.1.slug())),
            Some(("origin".into(), "acme/app".into()))
        );
        // A tracked remote on another host is not taken.
        assert_eq!(target_remote(&all, Some("backup"), "github.com").map(|found| found.0), Some("origin".into()));
        let no_origin =
            remotes(&[("up", "https://github.com/acme/app.git"), ("fork", "https://github.com/me/app.git")]);
        assert_eq!(target_remote(&no_origin, None, "GitHub.com").map(|found| found.0), Some("up".into()));
        assert_eq!(target_remote(&all, None, "example.org"), None);
        assert_eq!(target_remote(&[], None, "github.com"), None);
        assert_eq!(target_remote(&remotes(&[("path", "/srv/git/app.git")]), None, "github.com"), None);
    }

    #[test]
    fn the_head_is_named_as_the_remote_knows_it() {
        assert_eq!(head_on_remote("feature/x", Some("origin/feature/x"), "origin"), "feature/x");
        assert_eq!(head_on_remote("local", Some("origin/other"), "origin"), "other");
        assert_eq!(head_on_remote("local", None, "origin"), "local");
        assert_eq!(head_on_remote("local", Some("fork/other"), "origin"), "local");
        assert_eq!(head_on_remote("local", Some("originx/other"), "origin"), "local");
        assert_eq!(head_on_remote("local", Some("origin/"), "origin"), "local");
    }

    #[test]
    fn the_default_base_comes_first_and_the_branch_itself_never() {
        let found: Vec<String> =
            ["release/1", "main", "feature/x", "HEAD", "dev", "dev", ""].iter().map(|name| name.to_string()).collect();
        assert_eq!(base_choices("main", &found, "feature/x"), ["main", "dev", "release/1"]);
        assert_eq!(base_choices("", &found, "feature/x"), ["dev", "main", "release/1"]);
        assert_eq!(base_choices("feature/x", &found, "feature/x"), ["dev", "main", "release/1"]);
        assert!(base_choices("", &[], "x").is_empty());
    }

    #[test]
    fn the_title_is_the_commit_subject_for_one_commit_and_else_the_branch_as_words() {
        assert_eq!(default_title("feature/rate-limiter", "  Add the limiter ", 1), "Add the limiter");
        assert_eq!(default_title("feature/rate-limiter", "Add the limiter", 3), "Rate limiter");
        assert_eq!(default_title("fix_login_loop", "", 1), "Fix login loop");
        assert_eq!(default_title("anørak/feature/linux/graph-changes", "x", 0), "Graph changes");
        assert_eq!(default_title("émile", "", 2), "Émile");
        assert_eq!(default_title("", "", 2), "");
    }

    #[test]
    fn the_description_is_the_template_or_the_body_of_the_one_commit() {
        assert_eq!(default_body(Some("## What\n\n## Why\n\n\n"), "body", 1), "## What\n\n## Why\n");
        assert_eq!(default_body(Some("  \n"), " body ", 1), "body");
        assert_eq!(default_body(None, "body", 2), "");
        assert_eq!(default_body(None, "body\n", 1), "body");
    }

    #[test]
    fn names_typed_in_one_line_are_split_once_each() {
        assert_eq!(typed_names("bug, @mira-k,bug\n docs ,"), ["bug", "mira-k", "docs"]);
        assert!(typed_names(" , \n").is_empty());
    }
}
