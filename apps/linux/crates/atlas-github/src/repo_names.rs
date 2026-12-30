use std::collections::{HashMap, HashSet};

/// A repository name, `owner/name`, against a pattern where `*` matches within one path segment, so `acme/*` never crosses the slash.
pub fn matches_repo_pattern(slug: &str, pattern: &str) -> bool {
    let (slug, pattern): (Vec<char>, Vec<char>) =
        (slug.to_lowercase().chars().collect(), pattern.trim().to_lowercase().chars().collect());
    wildcard(&pattern, &slug)
}

fn wildcard(pattern: &[char], text: &[char]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some(('*', rest)) => {
            let reach = text.iter().position(|c| *c == '/').unwrap_or(text.len());
            (0..=reach).any(|skip| wildcard(rest, &text[skip..]))
        }
        Some((expected, rest)) => {
            text.split_first().is_some_and(|(found, tail)| found == expected && wildcard(rest, tail))
        }
    }
}

pub fn is_excluded(slug: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|pattern| matches_repo_pattern(slug, pattern))
}

/// The short repository name, or `owner/name` for the repositories whose short names collide.
pub fn repo_labels(repos: &[String]) -> HashMap<String, String> {
    fn short(repo: &str) -> &str {
        repo.rsplit('/').next().unwrap_or(repo)
    }
    let unique: Vec<&String> = repos.iter().collect::<HashSet<_>>().into_iter().collect();
    let mut count: HashMap<String, usize> = HashMap::new();
    for repo in &unique {
        *count.entry(short(repo).to_lowercase()).or_default() += 1;
    }
    unique
        .into_iter()
        .map(|repo| {
            (repo.clone(), if count[&short(repo).to_lowercase()] > 1 { repo.clone() } else { short(repo).to_string() })
        })
        .collect()
}

/// A repository on a host, as a remote address names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteRef {
    pub host: String,
    pub owner: String,
    pub name: String,
}

impl RemoteRef {
    pub fn slug(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }
}

fn name_chars(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
}

// A dot is required, so that a drive path such as C:/repo never reads as a host.
fn host_chars(text: &str) -> bool {
    let labels: Vec<&str> = text.split('.').collect();
    labels.len() > 1
        && labels.iter().all(|label| !label.is_empty() && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
}

fn without_user(text: &str) -> &str {
    match text.split_once('@') {
        Some((user, rest)) if !user.is_empty() && !user.contains(char::is_whitespace) && !user.contains(['/', ':']) => {
            rest
        }
        _ => text,
    }
}

// `owner/name`, `.git` and a closing slash allowed after it.
fn owner_and_name(text: &str) -> Option<(String, String)> {
    let text = text.strip_suffix('/').unwrap_or(text);
    let (owner, name) = text.split_once('/')?;
    let name = match name.strip_suffix(".git") {
        Some(shorter) if !shorter.is_empty() => shorter,
        _ => name,
    };
    (name_chars(owner) && name_chars(name)).then(|| (owner.to_string(), name.to_string()))
}

fn aliased(host: &str) -> String {
    match host.to_lowercase().as_str() {
        "ssh.github.com" | "www.github.com" => "github.com".to_string(),
        other => other.to_string(),
    }
}

/// `git@host:owner/name.git`, `https://host/owner/name`, `ssh://git@host:22/owner/name`, `git://host/owner/name`; nothing for a path.
pub fn parse_remote_url(url: &str) -> Option<RemoteRef> {
    let text = url.trim();
    for scheme in ["https://", "http://", "ssh://", "git://", "git+ssh://", "ssh+git://"] {
        let Some(rest) = text.strip_prefix(scheme) else { continue };
        let (authority, path) = without_user(rest).split_once('/')?;
        let host = match authority.split_once(':') {
            Some((host, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => host,
            Some(_) => return None,
            None => authority,
        };
        let (owner, name) = owner_and_name(path)?;
        return host_chars(host).then(|| RemoteRef { host: aliased(host), owner, name });
    }
    let (host, path) = without_user(text).split_once(':')?;
    if path.starts_with("//") || !host_chars(host) {
        return None;
    }
    let (owner, name) = owner_and_name(path.strip_prefix('/').unwrap_or(path))?;
    Some(RemoteRef { host: aliased(host), owner, name })
}

/// Every remote of a repository on the given host, as `owner/name`, once each however it is spelled.
pub fn read_remote_slugs(git: &atlas_core::Git, host: &str) -> Vec<String> {
    let Some(text) = git.probe(&["config", "--get-regexp", "^remote\\..*\\.url$"]) else { return Vec::new() };
    let mut seen = HashSet::new();
    text.lines()
        .filter_map(|line| line.split_once(' ').map(|(_, url)| url))
        .filter_map(parse_remote_url)
        .filter(|remote| remote.host == host)
        .map(|remote| remote.slug())
        .filter(|slug| seen.insert(slug.to_lowercase()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_star_stays_within_one_segment() {
        assert!(matches_repo_pattern("acme/app", "acme/*"));
        assert!(matches_repo_pattern("acme/app", "*/app"));
        assert!(matches_repo_pattern("acme/app", "ACME/App"));
        assert!(matches_repo_pattern("acme/app-web", "acme/app-*"));
        assert!(matches_repo_pattern("acme/app", " acme/app "));
        assert!(!matches_repo_pattern("acme/app", "*"), "the slash is not crossed");
        assert!(!matches_repo_pattern("acme/app", "other/*"));
        assert!(!matches_repo_pattern("acme/app/extra", "acme/*"));
        assert!(!matches_repo_pattern("acme/app", ""));
        assert!(matches_repo_pattern("", ""));
    }

    #[test]
    fn a_list_excludes_what_any_pattern_matches() {
        let patterns = vec!["skip/*".to_string(), "acme/old".to_string()];
        assert!(is_excluded("skip/me", &patterns) && is_excluded("acme/old", &patterns));
        assert!(!is_excluded("acme/keep", &patterns) && !is_excluded("acme/keep", &[]));
    }
}
