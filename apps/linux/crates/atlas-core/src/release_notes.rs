//! Release notes for a range of commits: the commits `to` has and `from` does not, grouped by pull request, by author or not at all,
//! as Markdown. Read-only. Port of the Notes folder of the macOS Kit; the titles of pull requests come from the merge commits, so no
//! request goes to a host.

use std::collections::{HashMap, HashSet};

use crate::commit::short_hash;
use crate::git::Git;
use crate::git_error::GitError;
use crate::parse_log_body::{BODY_FORMAT, parse_log_with_body};
use crate::person::short_name;
use crate::search_model::CommitWithBody;
use crate::{tlf, tlnf};

pub const NOTES_LIMIT: usize = 2000;
const OTHER_TITLE: &str = "Other changes";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotesGroup {
    PullRequest,
    Author,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotesOptions {
    pub group: NotesGroup,
    pub hash: bool,
    pub author: bool,
    pub body: bool,
}

impl Default for NotesOptions {
    fn default() -> Self {
        Self { group: NotesGroup::PullRequest, hash: true, author: true, body: false }
    }
}

/// The commits between two refs, newest first, as `git log from..to` lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotesData {
    pub from: String,
    pub to: String,
    pub commits: Vec<CommitWithBody>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NotesSummary {
    pub commits: usize,
    pub changes: usize,
    pub pull_requests: usize,
    pub authors: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotesResult {
    pub markdown: String,
    pub lines: usize,
    pub summary: NotesSummary,
}

fn bad_name(name: &str) -> bool {
    name.is_empty() || name.starts_with('-') || name.chars().any(char::is_control)
}

/// The commits that `to` has and `from` does not, newest first, with their bodies for the titles of pull requests.
pub fn read_notes(git: &Git, from: &str, to: &str) -> Result<NotesData, GitError> {
    if bad_name(from) || bad_name(to) {
        return Err(GitError {
            args: vec!["log".into()],
            stdout: String::new(),
            stderr: "That is not a range of commits.".into(),
            code: Some(1),
            failure: crate::git_error::Failure::Exited,
        });
    }
    let max = format!("--max-count={}", NOTES_LIMIT + 1);
    let format = format!("--format={BODY_FORMAT}");
    let output =
        git.run(&["log", "-z", "--no-color", "--date-order", &max, &format, &format!("{from}..{to}"), "--"])?;
    let mut all = parse_log_with_body(&output);
    let truncated = all.len() > NOTES_LIMIT;
    all.truncate(NOTES_LIMIT);
    Ok(NotesData { from: from.to_string(), to: to.to_string(), commits: all, truncated })
}

fn is_merge(commit: &CommitWithBody) -> bool {
    commit.record.parents.len() > 1
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestGroup {
    pub title: String,
    pub number: Option<u64>,
    pub merge: CommitWithBody,
    pub commits: Vec<CommitWithBody>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestSplit {
    pub groups: Vec<PullRequestGroup>,
    /// Commits that came in outside any merge, such as direct pushes or squash merges.
    pub other: Vec<CommitWithBody>,
}

/// A GitHub merge commit carries the pull request title in its body; the branch name is the fallback.
pub fn merge_title(commit: &CommitWithBody) -> (String, Option<u64>) {
    let subject = &commit.record.subject;
    if let Some(rest) = subject.strip_prefix("Merge pull request #") {
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        let number = rest[..end].parse::<u64>().ok();
        let branch =
            rest[end..].strip_prefix(" from ").and_then(|from| from.split_once('/')).map(|(_, branch)| branch.trim());
        if let (Some(number), Some(branch)) = (number, branch.filter(|branch| !branch.is_empty())) {
            let first = commit.body.lines().next().unwrap_or("").trim();
            let first = first.strip_suffix('.').unwrap_or(first);
            return (if first.is_empty() { branch.to_string() } else { first.to_string() }, Some(number));
        }
    }
    let branch = subject
        .strip_prefix("Merge remote-tracking branch '")
        .or_else(|| subject.strip_prefix("Merge branch '"))
        .and_then(|rest| rest.split_once('\''));
    match branch {
        Some((name, _)) => (name.to_string(), None),
        None => (subject.clone(), None),
    }
}

/// The commits of the range that can be reached from `start`, following parents.
fn reach(start: &str, by_hash: &HashMap<&str, &CommitWithBody>) -> HashSet<String> {
    let mut seen = HashSet::new();
    let mut stack = vec![start.to_string()];
    while let Some(hash) = stack.pop() {
        let Some(commit) = by_hash.get(hash.as_str()) else { continue };
        if seen.insert(hash) {
            stack.extend(commit.record.parents.iter().cloned());
        }
    }
    seen
}

/// A merge owns what its later parents bring in on top of its first parent. The newest merge claims a commit first, and merges that
/// happen inside a pull request (such as main merged into the branch) are not headings of their own.
pub fn split_by_pull_request(commits: &[CommitWithBody]) -> PullRequestSplit {
    let by_hash: HashMap<&str, &CommitWithBody> =
        commits.iter().map(|commit| (commit.record.hash.as_str(), commit)).collect();
    let mut claimed: HashSet<String> = HashSet::new();
    let mut groups = Vec::new();
    for merge in commits.iter().filter(|commit| is_merge(commit)) {
        if claimed.contains(&merge.record.hash) {
            continue;
        }
        let parents = &merge.record.parents;
        let on_main_line = reach(&parents[0], &by_hash);
        let owned: HashSet<String> = parents[1..]
            .iter()
            .flat_map(|parent| reach(parent, &by_hash))
            .filter(|hash| !on_main_line.contains(hash) && !claimed.contains(hash))
            .collect();
        claimed.extend(owned.iter().cloned());
        claimed.insert(merge.record.hash.clone());
        let members: Vec<CommitWithBody> =
            commits.iter().filter(|commit| owned.contains(&commit.record.hash) && !is_merge(commit)).cloned().collect();
        if !members.is_empty() {
            let (title, number) = merge_title(merge);
            groups.push(PullRequestGroup { title, number, merge: merge.clone(), commits: members });
        }
    }
    let other =
        commits.iter().filter(|commit| !claimed.contains(&commit.record.hash) && !is_merge(commit)).cloned().collect();
    PullRequestSplit { groups, other }
}

fn line(commit: &CommitWithBody, options: &NotesOptions, with_author: bool) -> Vec<String> {
    let mut details = Vec::new();
    if options.hash {
        details.push(format!("`{}`", short_hash(&commit.record.hash)));
    }
    if with_author {
        details.push(short_name(&commit.record.author_name));
    }
    let suffix = if details.is_empty() { String::new() } else { format!(" ({})", details.join(", ")) };
    let mut rows = vec![format!("- {}{suffix}", commit.record.subject)];
    if options.body {
        rows.extend(commit.body.lines().map(str::trim).filter(|row| !row.is_empty()).map(|row| format!("  {row}")));
    }
    rows
}

fn section(title: &str, commits: &[CommitWithBody], options: &NotesOptions, with_author: bool) -> Vec<String> {
    let mut rows = vec![String::new(), format!("### {title}"), String::new()];
    rows.extend(commits.iter().flat_map(|commit| line(commit, options, with_author)));
    rows
}

/// Markdown for a range of commits. Merge commits only ever act as headings, never as lines.
pub fn build_release_notes(data: &NotesData, options: &NotesOptions) -> NotesResult {
    let changes: Vec<&CommitWithBody> = data.commits.iter().filter(|commit| !is_merge(commit)).collect();
    let mut out = vec![format!("## {}...{}", data.from, data.to)];
    let mut pull_requests = 0;
    match options.group {
        NotesGroup::PullRequest => {
            let split = split_by_pull_request(&data.commits);
            pull_requests = split.groups.len();
            for group in &split.groups {
                let title =
                    group.number.map_or_else(|| group.title.clone(), |number| format!("{} (#{number})", group.title));
                out.extend(section(&title, &group.commits, options, options.author));
            }
            if !split.other.is_empty() {
                out.extend(section(
                    if split.groups.is_empty() { "Changes" } else { OTHER_TITLE },
                    &split.other,
                    options,
                    options.author,
                ));
            }
        }
        NotesGroup::Author => {
            let mut names: Vec<&str> = Vec::new();
            let mut by_name: HashMap<&str, Vec<CommitWithBody>> = HashMap::new();
            for commit in &changes {
                let name = commit.record.author_name.as_str();
                if !by_name.contains_key(name) {
                    names.push(name);
                }
                by_name.entry(name).or_default().push((*commit).clone());
            }
            for name in names {
                out.extend(section(name, &by_name[name], options, false));
            }
        }
        NotesGroup::None => {
            if !changes.is_empty() {
                out.push(String::new());
                out.extend(changes.iter().flat_map(|commit| line(commit, options, options.author)));
            }
        }
    }
    let authors: HashSet<&str> = changes.iter().map(|commit| commit.record.author_name.as_str()).collect();
    NotesResult {
        markdown: format!("{}\n", out.join("\n")),
        lines: out.len(),
        summary: NotesSummary {
            commits: data.commits.len(),
            changes: changes.len(),
            pull_requests,
            authors: authors.len(),
        },
    }
}

/// The sentences under the options of the release notes dialog.
pub fn describe_notes(summary: &NotesSummary, group: NotesGroup, truncated: bool) -> Vec<String> {
    let lead = tlnf!("{count} commit in the range.", "{count} commits in the range.", summary.commits);
    // Each count has its own plural forms, so a sentence with three of them is put together from three translated parts.
    let changes = tlnf!("{count} change", "{count} changes", summary.changes);
    let authors = tlnf!("{count} author", "{count} authors", summary.authors);
    let mut lines = if group == NotesGroup::PullRequest {
        let pulls = tlnf!("{count} pull request", "{count} pull requests", summary.pull_requests);
        let second = tlf!("{changes} in {pulls} by {authors}.", changes = changes, pulls = pulls, authors = authors);
        let heads = summary.pull_requests;
        let note = if heads == 0 {
            String::new()
        } else {
            let heading = tlnf!(
                "The {count} merge commit becomes a heading.",
                "The {count} merge commits become headings.",
                heads
            );
            format!(" {heading}")
        };
        vec![lead, format!("{second}{note}")]
    } else {
        vec![lead, tlf!("{changes} by {authors}.", changes = changes, authors = authors)]
    };
    if truncated {
        lines.push(tlnf!(
            "Only the newest {count} commit is included.",
            "Only the newest {count} commits are included.",
            NOTES_LIMIT
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commit::CommitRecord;

    fn commit(hash: &str, parents: &[&str], author: &str, subject: &str, body: &str) -> CommitWithBody {
        CommitWithBody {
            record: CommitRecord {
                hash: hash.into(),
                parents: parents.iter().map(|parent| parent.to_string()).collect(),
                author_name: author.into(),
                author_email: String::new(),
                author_time: 0,
                subject: subject.into(),
            },
            body: body.into(),
        }
    }

    /// m is a pull request merge of b1 and b2 into the line a; d is a direct commit on top.
    fn range() -> NotesData {
        let commits = vec![
            commit("dddddddd", &["mmmmmmmm"], "Mira Kovac", "Direct fix", ""),
            commit(
                "mmmmmmmm",
                &["aaaaaaaa", "b2b2b2b2"],
                "Sam Lee",
                "Merge pull request #12 from lumen/feature-x",
                "Add the exporter.\n\nMore text.",
            ),
            commit("b2b2b2b2", &["b1b1b1b1"], "Mira Kovac", "Second step", "details here"),
            commit("b1b1b1b1", &["0000000"], "Mira Kovac", "First step", ""),
            commit("aaaaaaaa", &["0000000"], "Sam Lee", "Main line change", ""),
        ];
        NotesData { from: "v1".into(), to: "main".into(), commits, truncated: false }
    }

    #[test]
    fn a_merge_becomes_a_heading_with_the_pull_request_title_from_its_body() {
        let result = build_release_notes(&range(), &NotesOptions::default());
        let expected = "## v1...main\n\n### Add the exporter (#12)\n\n- Second step (`b2b2b2b`, Mira K.)\n- First step (`b1b1b1b`, Mira K.)\n\n### Other changes\n\n- Direct fix (`ddddddd`, Mira K.)\n- Main line change (`aaaaaaa`, Sam L.)\n";
        assert_eq!(result.markdown, expected);
    }

    #[test]
    fn a_range_without_merges_is_one_section_and_a_git_merge_uses_the_branch_name() {
        let data = NotesData { commits: vec![commit("aaaaaaaa", &["0"], "Sam Lee", "Only change", "")], ..range() };
        assert!(build_release_notes(&data, &NotesOptions::default()).markdown.contains("### Changes\n\n- Only change"));
        let merge = commit("m", &["a", "b"], "x", "Merge branch 'fix/y' into main", "");
        assert_eq!(merge_title(&merge), ("fix/y".to_string(), None));
        let plain = commit("m", &["a", "b"], "x", "Something else", "");
        assert_eq!(merge_title(&plain), ("Something else".to_string(), None));
        let empty_body = commit("m", &["a", "b"], "x", "Merge pull request #5 from lumen/the-branch", "");
        assert_eq!(merge_title(&empty_body), ("the-branch".to_string(), Some(5)));
    }

    #[test]
    fn the_grouping_by_author_and_the_flat_list_leave_merges_out_and_options_trim_the_details() {
        let by_author = build_release_notes(
            &range(),
            &NotesOptions { group: NotesGroup::Author, hash: false, author: true, body: false },
        );
        assert!(
            by_author.markdown.contains(
                "### Mira Kovac\n\n- Direct fix\n- Second step\n- First step\n\n### Sam Lee\n\n- Main line change\n"
            ),
            "{}",
            by_author.markdown
        );
        assert!(!by_author.markdown.contains("Merge pull request"));
        let flat = build_release_notes(
            &range(),
            &NotesOptions { group: NotesGroup::None, hash: false, author: false, body: true },
        );
        assert_eq!(
            flat.markdown,
            "## v1...main\n\n- Direct fix\n- Second step\n  details here\n- First step\n- Main line change\n"
        );
        assert_eq!(flat.summary, NotesSummary { commits: 5, changes: 4, pull_requests: 0, authors: 2 });
    }

    #[test]
    fn the_sentences_under_the_options_count_what_is_in_the_range() {
        let result = build_release_notes(&range(), &NotesOptions::default());
        assert_eq!(
            describe_notes(&result.summary, NotesGroup::PullRequest, true),
            [
                "5 commits in the range.",
                "4 changes in 1 pull request by 2 authors. The 1 merge commit becomes a heading.",
                "Only the newest 2000 commits are included."
            ]
        );
        assert_eq!(
            describe_notes(
                &NotesSummary { commits: 1, changes: 1, pull_requests: 0, authors: 1 },
                NotesGroup::Author,
                false
            ),
            ["1 commit in the range.", "1 change by 1 author."]
        );
    }
}
