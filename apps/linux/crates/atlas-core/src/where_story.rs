//! Where a commit went: who has it, how it got into the main branch and the others, and the first tag that carries it. Read-only.
//! Port of the Where folder of the macOS Kit.

use crate::commit::short_hash;
use crate::git::Git;
use crate::git_error::GitError;
use crate::health_parse::base_name_of;
use crate::health_read::detect_base;
use crate::person::short_name;
use crate::remote_actions::list_remotes;
use crate::text::tl;
use crate::{tlf, tlnf};

const INFO_FORMAT: &str = "%H%x1f%an%x1f%at%x1f%s";
const FIRST_PARENT_LIMIT: usize = 20_000;
const REACHED_LIMIT: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhereCommit {
    pub hash: String,
    pub subject: String,
    pub author: String,
    pub time: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhereTag {
    pub name: String,
    pub time: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhereReach {
    pub branch: String,
    pub via: WhereCommit,
}

/// What git said about where a commit went; `read_where` collects it and `build_where` turns it into the story.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhereFacts {
    pub commit: WhereCommit,
    pub base: Option<String>,
    pub in_base: bool,
    /// The commit is on the first-parent line of the base itself.
    pub direct: bool,
    pub written_on: Option<String>,
    /// The merge that brought the commit into the base.
    pub merge: Option<WhereCommit>,
    pub reached: Vec<WhereReach>,
    pub have: Vec<String>,
    pub missing: Vec<String>,
    /// Tags that contain the commit, oldest first.
    pub tags: Vec<WhereTag>,
    pub latest_tag: Option<WhereTag>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhereStep {
    pub strong: String,
    pub rest: String,
    /// A branch drawn as a chip after the text.
    pub chip: Option<String>,
    pub detail: String,
    /// A step that did not happen yet is drawn dashed.
    pub pending: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhereData {
    pub hash: String,
    pub subject: String,
    pub author: String,
    pub time: i64,
    pub branches: usize,
    pub tags: usize,
    pub pull_request: Option<u64>,
    pub steps: Vec<WhereStep>,
    pub have: Vec<String>,
    pub missing: Vec<String>,
    /// The same story as plain text, for the Copy button.
    pub text: String,
}

#[derive(Clone, Copy)]
enum Unit {
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Year,
}

const UNITS: [(i64, i64, Unit); 6] = [
    (3600, 60, Unit::Minute),
    (86_400, 3600, Unit::Hour),
    (604_800, 86_400, Unit::Day),
    (2_592_000, 604_800, Unit::Week),
    (31_536_000, 2_592_000, Unit::Month),
    (i64::MAX, 31_536_000, Unit::Year),
];

/// "3 days ago"; `now` is in epoch seconds.
pub fn relative_time(epoch: i64, now: i64) -> String {
    let elapsed = (now - epoch).max(0);
    if elapsed < 60 {
        return tl("just now");
    }
    let (_, size, unit) = UNITS.iter().find(|(limit, _, _)| elapsed < *limit).copied().unwrap_or(UNITS[5]);
    let amount = (elapsed as f64 / size as f64).round() as i64;
    match unit {
        Unit::Minute => tlnf!("{count} minute ago", "{count} minutes ago", amount),
        Unit::Hour => tlnf!("{count} hour ago", "{count} hours ago", amount),
        Unit::Day => tlnf!("{count} day ago", "{count} days ago", amount),
        Unit::Week => tlnf!("{count} week ago", "{count} weeks ago", amount),
        Unit::Month => tlnf!("{count} month ago", "{count} months ago", amount),
        Unit::Year => tlnf!("{count} year ago", "{count} years ago", amount),
    }
}

fn lines(text: Option<String>) -> Vec<String> {
    text.unwrap_or_default().lines().filter(|line| !line.is_empty()).map(str::to_string).collect()
}

fn parse_info(line: &str) -> Option<WhereCommit> {
    let mut parts = line.splitn(4, '\u{1f}');
    let hash = parts.next().filter(|hash| !hash.is_empty())?.to_string();
    let author = parts.next().unwrap_or("").to_string();
    let time = parts.next().and_then(|text| text.parse().ok()).unwrap_or(0);
    Some(WhereCommit { hash, author, time, subject: parts.next().unwrap_or("").to_string() })
}

fn info_of(git: &Git, hash: &str) -> Result<WhereCommit, GitError> {
    let text = git.probe(&["show", "-s", &format!("--format={INFO_FORMAT}"), hash, "--"]).unwrap_or_default();
    parse_info(text.trim()).ok_or_else(|| GitError {
        args: vec!["show".into(), hash.into()],
        stdout: String::new(),
        stderr: tlf!("Commit {commit} was not found.", commit = hash),
        code: Some(1),
        failure: crate::git_error::Failure::Exited,
    })
}

fn is_ancestor(git: &Git, hash: &str, rev: &str) -> bool {
    git.probe(&["merge-base", "--is-ancestor", hash, rev]).is_some()
}

/// The commit on the first-parent line of `tip` where `hash` came in: the oldest one that can reach it. None when the tip does not
/// contain it, or when the line is longer than the scan and the entry point is further back.
fn entry_on(git: &Git, hash: &str, tip: &str) -> Option<String> {
    let line =
        lines(git.probe(&["rev-list", "--first-parent", &format!("--max-count={FIRST_PARENT_LIMIT}"), tip, "--"]));
    if !is_ancestor(git, hash, line.first()?) {
        return None;
    }
    let (mut low, mut high) = (0, line.len() - 1);
    while low < high {
        let middle = (low + high).div_ceil(2);
        if is_ancestor(git, hash, &line[middle]) {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    if low == line.len() - 1 && line.len() == FIRST_PARENT_LIMIT { None } else { Some(line[low].clone()) }
}

/// `git name-rev` answers "main~3" or "fix/x^2": the branch is what comes before the first step back, and a second-parent hop means no
/// branch of its own.
pub fn branch_of_rev(name: &str) -> Option<String> {
    let text = name.trim();
    if text.is_empty() || text == "undefined" || text.contains('^') {
        return None;
    }
    let branch = text.split('~').next().unwrap_or("");
    if branch.is_empty() {
        return None;
    }
    let branch = ["heads/", "remotes/"].iter().find_map(|prefix| branch.strip_prefix(prefix)).unwrap_or(branch);
    Some(branch.to_string())
}

fn written_on(git: &Git, hash: &str) -> Option<String> {
    ["refs/heads/*", "refs/remotes/*"].iter().find_map(|pattern| {
        branch_of_rev(
            &git.probe(&["name-rev", "--name-only", "--no-undefined", &format!("--refs={pattern}"), hash])
                .unwrap_or_default(),
        )
    })
}

fn tags_of(git: &Git, args: &[&str]) -> Vec<WhereTag> {
    let mut all = vec!["for-each-ref"];
    all.extend(args);
    all.extend(["--format=%(refname:short)%1f%(creatordate:unix)", "refs/tags"]);
    lines(git.probe(&all))
        .iter()
        .map(|line| {
            let (name, time) = line.split_once('\u{1f}').unwrap_or((line, ""));
            WhereTag { name: name.to_string(), time: time.parse().unwrap_or(0) }
        })
        .collect()
}

/// Every branch and remote branch as the graph names it. A remote's HEAD is dropped.
fn branch_names(git: &Git) -> Vec<String> {
    lines(git.probe(&["for-each-ref", "--format=%(refname)", "refs/heads", "refs/remotes"]))
        .into_iter()
        .filter_map(|name| {
            if let Some(branch) = name.strip_prefix("refs/heads/") {
                return Some(branch.to_string());
            }
            name.strip_prefix("refs/remotes/").filter(|_| !name.ends_with("/HEAD")).map(str::to_string)
        })
        .collect()
}

/// The branches, remote branches and tags that contain a commit, as the full names `for-each-ref --contains` prints.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Containing {
    pub branches: Vec<String>,
    pub remotes: Vec<String>,
    pub tags: Vec<String>,
}

pub fn parse_containing(output: &str) -> Containing {
    let mut found = Containing::default();
    for line in output.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix("refs/heads/") {
            found.branches.push(name.to_string());
        } else if let Some(name) = line.strip_prefix("refs/remotes/").filter(|_| !line.ends_with("/HEAD")) {
            found.remotes.push(name.to_string());
        } else if let Some(name) = line.strip_prefix("refs/tags/") {
            found.tags.push(name.to_string());
        }
    }
    found
}

fn after_slash(name: &str) -> &str {
    name.split_once('/').map_or(name, |(_, rest)| rest)
}

/// Where a commit went: who has it, how it got into the main branch and the others, and the first tag that carries it.
pub fn read_where(git: &Git, hash: &str, now: i64) -> Result<WhereData, GitError> {
    let commit = info_of(git, hash)?;
    let remotes = list_remotes(git);
    let detected = detect_base(git, None, &remotes);
    let local = base_name_of(detected.as_deref(), &remotes);
    let base = match local {
        Some(name) if git.probe(&["rev-parse", "--verify", "-q", &format!("refs/heads/{name}")]).is_some() => {
            Some(name)
        }
        _ => detected,
    };
    let contains = parse_containing(
        &git.probe(&[
            "for-each-ref",
            "--contains",
            &commit.hash,
            "--format=%(refname)",
            "refs/heads",
            "refs/remotes",
            "refs/tags",
        ])
        .unwrap_or_default(),
    );
    let have: Vec<String> = contains.branches.iter().chain(&contains.remotes).cloned().collect();
    let missing: Vec<String> = branch_names(git).into_iter().filter(|name| !have.contains(name)).collect();
    let in_base = base.as_ref().is_some_and(|base| have.contains(base));
    let entry = if in_base { base.as_deref().and_then(|base| entry_on(git, &commit.hash, base)) } else { None };
    let merge = match &entry {
        Some(entry) if *entry != commit.hash => Some(info_of(git, entry)?),
        _ => None,
    };
    let written = written_on(git, &commit.hash);
    let base_local = base_name_of(base.as_deref(), &remotes);
    let skip: Vec<&String> = [base.as_ref(), base_local.as_ref(), written.as_ref()].into_iter().flatten().collect();
    let others: Vec<String> = contains
        .branches
        .iter()
        .filter(|branch| !skip.contains(branch))
        .chain(contains.remotes.iter().filter(|remote| {
            !skip.contains(remote) && !contains.branches.iter().any(|branch| branch == after_slash(remote))
        }))
        .cloned()
        .collect();
    let mut reached = Vec::new();
    for branch in others.iter().take(REACHED_LIMIT) {
        if let Some(via) = entry_on(git, &commit.hash, branch).filter(|via| *via != commit.hash) {
            reached.push(WhereReach { branch: branch.clone(), via: info_of(git, &via)? });
        }
    }
    let tags = tags_of(git, &["--contains", &commit.hash, "--sort=creatordate"]);
    let latest_tag = tags_of(git, &["--sort=-creatordate", "--count=1"]).into_iter().next();
    let direct = entry.as_deref() == Some(commit.hash.as_str());
    let facts = WhereFacts {
        commit,
        base,
        in_base,
        direct,
        written_on: written,
        merge,
        reached,
        have,
        missing,
        tags,
        latest_tag,
    };
    Ok(build_where(&facts, now))
}

/// The pull request a subject names: "Merge pull request #12 from ..." or a squash title ending in "(#12)".
pub fn pull_request_number(subject: &str) -> Option<u64> {
    let digits = |text: &str| -> Option<u64> {
        let end = text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len());
        text[..end].parse().ok().filter(|_| end > 0)
    };
    if let Some(rest) = subject.strip_prefix("Merge pull request #") {
        return digits(rest);
    }
    let start = subject.find("(#")?;
    digits(&subject[start + 2..])
}

/// The branch a git-made merge subject names: "Merge branch 'x'" or "Merge remote-tracking branch 'origin/x'".
pub fn merged_branch(subject: &str) -> Option<String> {
    let rest =
        subject.strip_prefix("Merge remote-tracking branch '").or_else(|| subject.strip_prefix("Merge branch '"))?;
    rest.split_once('\'').map(|(name, _)| name.to_string()).filter(|name| !name.is_empty())
}

fn info(item: &WhereCommit, now: i64) -> String {
    format!("{} · {} · {}", short_hash(&item.hash), short_name(&item.author), relative_time(item.time, now))
}

fn with_subject(item: &WhereCommit, now: i64) -> String {
    format!(
        "{} {} · {} · {}",
        short_hash(&item.hash),
        item.subject,
        short_name(&item.author),
        relative_time(item.time, now)
    )
}

fn step(
    strong: impl Into<String>,
    rest: impl Into<String>,
    chip: Option<String>,
    detail: String,
    pending: bool,
) -> WhereStep {
    WhereStep { strong: strong.into(), rest: rest.into(), chip, detail, pending }
}

fn release_step(facts: &WhereFacts, now: i64) -> WhereStep {
    if let Some(first) = facts.tags.first() {
        return step(
            tlf!("First released in {tag}", tag = first.name),
            "",
            None,
            tlf!("Tagged {when}", when = relative_time(first.time, now)),
            false,
        );
    }
    let Some(latest) = &facts.latest_tag else {
        return step(tl("Not in a release yet"), "", None, tl("This repository has no tags."), true);
    };
    let when = relative_time(latest.time, now);
    let detail = match (&facts.base, facts.in_base) {
        (Some(base), true) => tlf!(
            "The latest tag, {tag}, was cut {when}, before this was merged. The next release from {base} will include it.",
            tag = latest.name,
            when = when,
            base = base
        ),
        (Some(base), false) => tlf!(
            "The latest tag, {tag}, was cut {when}. This commit is not in {base} yet, so no release from there has it.",
            tag = latest.name,
            when = when,
            base = base
        ),
        (None, _) => tlf!(
            "The latest tag, {tag}, was cut {when}. This commit is not in the main branch yet, so no release from there has it.",
            tag = latest.name,
            when = when
        ),
    };
    step(tl("Not in a release yet"), "", None, detail, true)
}

fn steps(facts: &WhereFacts, now: i64) -> Vec<WhereStep> {
    let mut list = Vec::new();
    // Translators: "Committed on" and "Written on" are followed by the name of a branch.
    let on = format!(" {}", tl("on"));
    match (&facts.base, facts.direct) {
        (Some(base), true) => list.push(step(tl("Committed"), on, Some(base.clone()), info(&facts.commit, now), false)),
        _ => list.push(step(
            tl("Written"),
            if facts.written_on.is_some() { on } else { String::new() },
            facts.written_on.clone(),
            info(&facts.commit, now),
            false,
        )),
    }
    if let (Some(merge), Some(base)) = (&facts.merge, &facts.base) {
        let number = pull_request_number(&merge.subject)
            .map(|number| format!(" {}", tlf!("by pull request #{number}", number = number)))
            .unwrap_or_default();
        list.push(step(tlf!("Merged into {base}", base = base), number, None, with_subject(merge, now), false));
    }
    for reach in &facts.reached {
        let merged = merged_branch(&reach.via.subject)
            .map(|name| format!(" {}", tlf!("when {name} was merged in", name = name)))
            .unwrap_or_default();
        list.push(step(
            tlf!("Reached {branch}", branch = reach.branch),
            merged,
            None,
            with_subject(&reach.via, now),
            false,
        ));
    }
    list.push(release_step(facts, now));
    list
}

fn plain(item: &WhereStep) -> String {
    let chip = item.chip.as_ref().map(|chip| format!(" {chip}")).unwrap_or_default();
    format!("{}{}{chip}: {}", item.strong, item.rest, item.detail)
}

/// The story of a commit, step by step, and the same story as plain text.
pub fn build_where(facts: &WhereFacts, now: i64) -> WhereData {
    let commit = &facts.commit;
    let list = steps(facts, now);
    let number = facts
        .merge
        .as_ref()
        .and_then(|merge| pull_request_number(&merge.subject))
        .or_else(|| pull_request_number(&commit.subject));
    let names = |names: &[String]| if names.is_empty() { tl("none") } else { names.join(", ") };
    let mut text = vec![
        tlf!("Where did {hash} go?", hash = short_hash(&commit.hash)),
        format!("{} ({}, {})", commit.subject, short_name(&commit.author), relative_time(commit.time, now)),
        String::new(),
    ];
    text.extend(list.iter().map(plain));
    text.extend([
        String::new(),
        tlf!("Branches that have it: {names}", names = names(&facts.have)),
        tlf!("Branches that do not: {names}", names = names(&facts.missing)),
    ]);
    WhereData {
        hash: commit.hash.clone(),
        subject: commit.subject.clone(),
        author: commit.author.clone(),
        time: commit.time,
        branches: facts.have.len(),
        tags: facts.tags.len(),
        pull_request: number,
        steps: list,
        have: facts.have.clone(),
        missing: facts.missing.clone(),
        text: text.join("\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_time_is_worded_like_the_extension() {
        assert_eq!(relative_time(1000, 1030), "just now");
        assert_eq!(relative_time(1000, 1000 + 61), "1 minute ago");
        assert_eq!(relative_time(0, 3 * 86_400), "3 days ago");
        assert_eq!(relative_time(0, 14 * 86_400), "2 weeks ago");
        assert_eq!(relative_time(0, 400 * 86_400), "1 year ago");
        assert_eq!(relative_time(500, 100), "just now");
    }

    #[test]
    fn a_name_rev_answer_gives_the_branch_unless_it_hopped_to_a_second_parent() {
        assert_eq!(branch_of_rev("main~3\n").as_deref(), Some("main"));
        assert_eq!(branch_of_rev("heads/fix/x~1").as_deref(), Some("fix/x"));
        assert_eq!(branch_of_rev("remotes/origin/main").as_deref(), Some("origin/main"));
        assert_eq!(branch_of_rev("main^2~1"), None);
        assert_eq!(branch_of_rev("undefined"), None);
        assert_eq!(branch_of_rev(""), None);
    }

    #[test]
    fn pull_requests_and_merged_branches_are_read_from_subjects() {
        assert_eq!(pull_request_number("Merge pull request #12 from a/b"), Some(12));
        assert_eq!(pull_request_number("Fix the thing (#340)"), Some(340));
        assert_eq!(pull_request_number("Fix the (# thing"), None);
        assert_eq!(pull_request_number("Merge pull request # from"), None);
        assert_eq!(merged_branch("Merge branch 'feature/x' into main").as_deref(), Some("feature/x"));
        assert_eq!(merged_branch("Merge remote-tracking branch 'origin/x'").as_deref(), Some("origin/x"));
        assert_eq!(merged_branch("Merge pull request #1 from a/b"), None);
    }

    #[test]
    fn containing_refs_are_split_by_kind_and_a_remote_head_is_dropped() {
        let found =
            parse_containing("refs/heads/main\nrefs/remotes/origin/main\nrefs/remotes/origin/HEAD\nrefs/tags/v1\n\n");
        assert_eq!(
            (found.branches, found.remotes, found.tags),
            (vec!["main".to_string()], vec!["origin/main".to_string()], vec!["v1".to_string()])
        );
    }
}
