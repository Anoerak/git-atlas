// Port of GitAtlasKit's parse-refs.swift: the same format string and the same rules, so both apps read a repository alike.

pub const FIELD: char = '\u{1f}';
pub const REFS_FORMAT: &str = "%(refname)%1f%(objectname)%1f%(*objectname)%1f%(upstream)%1f%(HEAD)%1f%(upstream:track)";

const HEADS: &str = "refs/heads/";
const REMOTES: &str = "refs/remotes/";
const TAGS: &str = "refs/tags/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefKind {
    Branch,
    Remote,
    Tag,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefRecord {
    pub full_name: String,
    pub name: String,
    pub kind: RefKind,
    pub hash: String,
    pub current: bool,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    // Local branch whose commits are all in the main branch (`RefsData::merged_base`), other than the main branch itself.
    pub merged: bool,
    pub remote: Option<String>,
}

fn number_after(text: &str, key: &str) -> u32 {
    text.find(key)
        .map(|at| &text[at + key.len()..])
        .map(|rest| rest.chars().take_while(char::is_ascii_digit).collect::<String>())
        .and_then(|digits| digits.parse().ok())
        .unwrap_or(0)
}

// `%(upstream:track)`: "[ahead 2, behind 1]", "[gone]", or empty when in step.
pub fn parse_track(track: &str) -> (u32, u32) {
    (number_after(track, "ahead "), number_after(track, "behind "))
}

// The longest remote name wins, so "up/stream" beats "up".
pub fn split_remote(rest: &str, remote_names: &[String]) -> Option<(String, String)> {
    remote_names
        .iter()
        .filter(|name| rest.strip_prefix(name.as_str()).is_some_and(|tail| tail.starts_with('/')))
        .max_by_key(|name| name.len())
        .map(|name| (name.clone(), rest[name.len() + 1..].to_string()))
}

fn strip_remote_prefix(upstream: &str) -> Option<String> {
    upstream.strip_prefix(REMOTES).map(str::to_string)
}

pub fn parse_refs(output: &str, remote_names: &[String]) -> Vec<RefRecord> {
    let mut refs = Vec::new();
    for line in output.split('\n') {
        let fields: Vec<&str> = line.split(FIELD).collect();
        let field = |index: usize| fields.get(index).copied().unwrap_or("");
        let full_name = field(0);
        if full_name.is_empty() || field(1).is_empty() {
            continue;
        }
        // An annotated tag has a peeled object name in field 2: the commit, not the tag object.
        let hash = if field(2).is_empty() { field(1) } else { field(2) }.to_string();
        let blank = |kind, name: &str| RefRecord {
            full_name: full_name.to_string(),
            name: name.to_string(),
            kind,
            hash: hash.clone(),
            current: false,
            upstream: None,
            ahead: 0,
            behind: 0,
            merged: false,
            remote: None,
        };
        if let Some(name) = full_name.strip_prefix(HEADS) {
            let (ahead, behind) = parse_track(field(5));
            refs.push(RefRecord {
                current: field(4) == "*",
                upstream: strip_remote_prefix(field(3)),
                ahead,
                behind,
                ..blank(RefKind::Branch, name)
            });
        } else if let Some(name) = full_name.strip_prefix(REMOTES) {
            let Some((remote, branch)) = split_remote(name, remote_names) else { continue };
            if branch == "HEAD" {
                continue;
            }
            refs.push(RefRecord { remote: Some(remote), ..blank(RefKind::Remote, name) });
        } else if let Some(name) = full_name.strip_prefix(TAGS) {
            refs.push(blank(RefKind::Tag, name));
        }
    }
    refs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(parts: [&str; 6]) -> String {
        parts.join(&FIELD.to_string())
    }

    #[test]
    fn track_reads_ahead_and_behind() {
        assert_eq!(parse_track("[ahead 2, behind 1]"), (2, 1));
        assert_eq!(parse_track("[behind 3]"), (0, 3));
        assert_eq!(parse_track("[gone]"), (0, 0));
        assert_eq!(parse_track(""), (0, 0));
    }

    #[test]
    fn the_longest_remote_name_wins() {
        let names = vec!["up".to_string(), "up/stream".to_string()];
        assert_eq!(split_remote("up/stream/main", &names), Some(("up/stream".into(), "main".into())));
        assert_eq!(split_remote("up/main", &names), Some(("up".into(), "main".into())));
        assert_eq!(split_remote("other/x", &names), None);
    }

    #[test]
    fn a_branch_line_carries_tracking() {
        let text = line(["refs/heads/main", "aaa", "", "refs/remotes/origin/main", "*", "[ahead 2, behind 1]"]);
        let refs = parse_refs(&text, &["origin".to_string()]);
        assert_eq!(refs.len(), 1);
        let main = &refs[0];
        assert_eq!((main.name.as_str(), main.kind, main.current), ("main", RefKind::Branch, true));
        assert_eq!(main.upstream.as_deref(), Some("origin/main"));
        assert_eq!((main.ahead, main.behind), (2, 1));
    }

    #[test]
    fn a_tag_takes_the_peeled_hash_and_a_remote_head_is_skipped() {
        let tag = line(["refs/tags/v2", "tagobject", "commit", "", "", ""]);
        let head = line(["refs/remotes/origin/HEAD", "bbb", "", "", "", ""]);
        let refs = parse_refs(&format!("{tag}\n{head}\n"), &["origin".to_string()]);
        assert_eq!(refs.len(), 1);
        assert_eq!((refs[0].name.as_str(), refs[0].hash.as_str()), ("v2", "commit"));
    }
}
