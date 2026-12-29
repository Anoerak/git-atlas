//! The feed from what the app holds: the same rules and caps as the macOS `makeSnapshot`.

use atlas_core::graph_model::{GraphData, SegmentKind, WIP_HASH};
use atlas_core::status::ParsedStatus;

use atlas_core::status::{ChangeStatus, FileChange};

use crate::activity::{Activity, Kind};
use crate::activity_build::{checks_activity, operation_activity};
use crate::attention::{summarize_attention, unread_threads};
use crate::feed::{Feed, Inbox, Needs, Pull, Repo, RepoCommit, RepoFile, RepoLane, Thread};
use crate::notification::{Notification, newest_first};
use crate::pull_request::{ChecksState, PullRequest, ReviewState};
use crate::sections::{SectionId, SectionMap};
use crate::time::format_timestamp;

const MAX_PULLS: usize = 8;
const MAX_THREADS: usize = 6;
const MAX_FILES: usize = 40;
const MAX_COMMITS: usize = 30;
const MAX_REFS: usize = 4;
const MAX_LANES: usize = 12;
const MAX_ACTIVITIES: usize = 8;

/// What the builder needs of one open repository.
pub struct RepoInput<'a> {
    pub name: &'a str,
    pub path: &'a str,
    pub graph: Option<&'a GraphData>,
    pub status: Option<&'a ParsedStatus>,
    /// What the last stage, unstage or commit asked from outside the window said when it failed.
    pub failure: Option<&'a str>,
}

pub struct FeedInput<'a> {
    pub running: bool,
    pub signed_in: bool,
    pub login: Option<&'a str>,
    pub sections: Option<&'a SectionMap>,
    pub inbox: &'a [Notification],
    pub repos: &'a [RepoInput<'a>],
    /// The pushes and toasts the app holds; the operations and the running checks are made here from the repositories and the pulls.
    pub held: &'a [Activity],
    /// The kinds of activity the user wants shown; the others are left out.
    pub kinds: &'a [Kind],
    pub now_ms: i64,
}

fn pull(pr: &PullRequest, section: &'static str) -> Pull {
    Pull {
        number: pr.number,
        title: pr.title.clone(),
        repo: pr.repo.clone(),
        url: pr.url.clone(),
        author: pr.author.clone(),
        section,
        checks: pr.checks,
        review: pr.review,
        updated_at: pr.updated_at.clone(),
    }
}

/// Pure: the same inputs give the same feed, so what the shell shows can be tested without a shell.
pub fn make_feed(input: &FeedInput) -> Feed {
    let generated_at = format_timestamp(input.now_ms);
    if !input.signed_in {
        let repos = input.repos.iter().map(|repo| repo_entry(repo, &[])).collect();
        let activities = activities(input, &[]);
        return Feed {
            running: input.running,
            widget: true,
            generated_at,
            signed_in: false,
            login: None,
            needs: Needs::default(),
            pulls: Vec::new(),
            inbox: Inbox::default(),
            threads: Vec::new(),
            activities,
            repos,
        };
    }
    let none: &[PullRequest] = &[];
    let review = input.sections.map_or(none, |sections| sections.prs(SectionId::Review));
    let mine: Vec<&PullRequest> = input
        .sections
        .map_or(none, |sections| sections.prs(SectionId::Mine))
        .iter()
        .chain(input.sections.map_or(none, |sections| sections.prs(SectionId::Drafts)))
        .collect();
    let attention = summarize_attention(input.sections, &unread_threads(input.inbox));
    let needs = Needs {
        total: attention.total,
        reviews: attention.review_requests,
        failing: mine.iter().filter(|pr| pr.checks == ChecksState::Failure).count(),
        changes_requested: mine.iter().filter(|pr| pr.review == ReviewState::ChangesRequested).count(),
    };
    let pulls = review
        .iter()
        .map(|pr| pull(pr, "review"))
        .chain(mine.iter().map(|pr| pull(pr, "mine")))
        .take(MAX_PULLS)
        .collect();

    let mut unread: Vec<&Notification> = input.inbox.iter().filter(|item| item.unread).collect();
    let inbox = Inbox {
        unread: unread.len(),
        review_requested: unread.iter().filter(|item| item.reason == "review_requested").count(),
        ci_failures: unread.iter().filter(|item| item.reason == "ci_activity").count(),
    };
    unread.sort_by(|left, right| newest_first(left, right));
    let threads = unread
        .iter()
        .take(MAX_THREADS)
        .map(|item| Thread {
            id: item.id.clone(),
            repo: item.repo.clone(),
            title: item.title.clone(),
            reason: item.reason.clone(),
            subject_type: item.subject_type.clone(),
            unread: item.unread,
            updated_at: item.updated_at.clone(),
            url: item.web_url.clone(),
        })
        .collect();

    let repos = input.repos.iter().map(|repo| repo_entry(repo, &mine)).collect();
    let activities = activities(input, &mine);
    Feed {
        running: input.running,
        widget: true,
        generated_at,
        signed_in: true,
        login: input.login.map(str::to_string),
        needs,
        pulls,
        inbox,
        threads,
        activities,
        repos,
    }
}

/// The operations git is stopped in, the checks still running on my pull requests, and what the app holds that has not ended,
/// most urgent first.
fn activities(input: &FeedInput, mine: &[&PullRequest]) -> Vec<Activity> {
    let mut all: Vec<Activity> = input
        .repos
        .iter()
        .filter_map(|repo| operation_activity(repo.name, repo.path, repo.status?))
        .chain(mine.iter().filter_map(|pr| checks_activity(pr)))
        .chain(input.held.iter().filter(|held| held.until_ms.is_none_or(|until| until > input.now_ms)).cloned())
        .filter(|activity| input.kinds.contains(&activity.kind))
        .collect();
    all.sort_by(|left, right| right.urgency.cmp(&left.urgency).then_with(|| left.id.cmp(&right.id)));
    all.dedup_by(|later, earlier| later.id == earlier.id);
    all.truncate(MAX_ACTIVITIES);
    all
}

fn letter(status: ChangeStatus) -> char {
    match status {
        ChangeStatus::M => 'M',
        ChangeStatus::A => 'A',
        ChangeStatus::D => 'D',
        ChangeStatus::R => 'R',
        ChangeStatus::C => 'C',
        ChangeStatus::T => 'T',
        ChangeStatus::U => 'U',
        ChangeStatus::X => 'X',
    }
}

/// Conflicted first, then staged, changed and untracked, as the Changes list shows them, up to the cap.
fn files(status: &ParsedStatus) -> Vec<RepoFile> {
    let groups: [(&'static str, &[FileChange]); 4] = [
        ("conflicted", &status.conflicted),
        ("staged", &status.staged),
        ("changed", &status.changed),
        ("untracked", &status.untracked),
    ];
    groups
        .into_iter()
        .flat_map(|(group, list)| {
            list.iter().map(move |file| RepoFile {
                path: file.path.clone(),
                group,
                status: if group == "untracked" { '?' } else { letter(file.status) },
                additions: file.additions,
                deletions: file.deletions,
            })
        })
        .take(MAX_FILES)
        .collect()
}

// "owner/name" as the name of the folder it is cloned to.
fn repo_name(slug: &str) -> &str {
    slug.rsplit('/').next().unwrap_or(slug)
}

fn repo_entry(input: &RepoInput, mine: &[&PullRequest]) -> Repo {
    let status = input.status;
    let branch = status.and_then(|status| {
        status.branch.clone().or_else(|| status.rebase.as_ref().and_then(|rebase| rebase.branch.clone()))
    });
    // The pull request of this branch in this repository, if one of mine is open.
    let linked = branch
        .as_deref()
        .and_then(|branch| mine.iter().find(|pr| pr.branch == branch && repo_name(&pr.repo) == input.name));
    let rows: Vec<_> =
        input.graph.map_or_else(Vec::new, |graph| graph.rows.iter().filter(|row| row.hash != WIP_HASH).collect());
    let head_hash = input.graph.and_then(|graph| graph.head_hash.as_deref());
    let head = rows.iter().find(|row| Some(row.hash.as_str()) == head_hash).or(rows.first());
    let count = |files: fn(&ParsedStatus) -> usize| status.map_or(0, files);
    Repo {
        name: input.name.to_string(),
        path: input.path.to_string(),
        branch,
        ahead: status.map_or(0, |status| status.ahead),
        behind: status.map_or(0, |status| status.behind),
        changes: count(|s| s.staged.len() + s.changed.len() + s.untracked.len() + s.conflicted.len()),
        staged: count(|s| s.staged.len()),
        head_hash: head.map(|row| row.hash.clone()),
        head_subject: head.map(|row| row.subject.clone()),
        fetched_at: status.and_then(|status| status.fetched_at),
        operation: status.and_then(|status| status.operation).map(|kind| kind.name()),
        step: status.and_then(|status| status.rebase.as_ref()).map(|rebase| rebase.step),
        total: status.and_then(|status| status.rebase.as_ref()).map(|rebase| rebase.total),
        conflicts: status
            .map_or_else(Vec::new, |status| status.conflicted.iter().map(|file| file.path.clone()).collect()),
        files: status.map_or_else(Vec::new, files),
        commits: rows
            .iter()
            .take(MAX_COMMITS)
            .map(|row| RepoCommit {
                hash: row.hash.clone(),
                subject: row.subject.clone(),
                author: row.author_name.clone(),
                time: row.author_time,
                refs: row.badges.iter().take(MAX_REFS).map(|badge| badge.label.clone()).collect(),
                column: row.lane.column,
                color: row.lane.color,
                merge: row.lane.merge,
                lanes: row
                    .lane
                    .segments
                    .iter()
                    .take(MAX_LANES)
                    .map(|segment| RepoLane {
                        kind: match segment.kind {
                            SegmentKind::Through => 0,
                            SegmentKind::Into => 1,
                            SegmentKind::Out => 2,
                        },
                        from: segment.from,
                        to: segment.to,
                        color: segment.color,
                        dashed: segment.dashed,
                    })
                    .collect(),
            })
            .collect(),
        failure: input.failure.map(str::to_string),
        pr_number: linked.map(|pr| pr.number),
        pr_checks: linked.and_then(|pr| pr.check_counts),
        pr_review: linked.map(|pr| pr.review),
    }
}
