//! The feed from what the app holds: the same rules and caps as the macOS `makeSnapshot`.

use atlas_core::graph_model::{GraphData, WIP_HASH};
use atlas_core::status::ParsedStatus;

use crate::attention::{summarize_attention, unread_threads};
use crate::feed::{Feed, Inbox, Needs, Pull, Repo, Thread};
use crate::notification::{Notification, newest_first};
use crate::pull_request::{ChecksState, PullRequest, ReviewState};
use crate::sections::{SectionId, SectionMap};
use crate::time::format_timestamp;

const MAX_PULLS: usize = 8;
const MAX_THREADS: usize = 6;

/// What the builder needs of one open repository.
pub struct RepoInput<'a> {
    pub name: &'a str,
    pub path: &'a str,
    pub graph: Option<&'a GraphData>,
    pub status: Option<&'a ParsedStatus>,
}

pub struct FeedInput<'a> {
    pub running: bool,
    pub signed_in: bool,
    pub login: Option<&'a str>,
    pub sections: Option<&'a SectionMap>,
    pub inbox: &'a [Notification],
    pub repos: &'a [RepoInput<'a>],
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
        return Feed {
            running: input.running,
            generated_at,
            signed_in: false,
            login: None,
            needs: Needs::default(),
            pulls: Vec::new(),
            inbox: Inbox::default(),
            threads: Vec::new(),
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
    let pulls = review.iter().map(|pr| pull(pr, "review")).chain(mine.iter().map(|pr| pull(pr, "mine"))).take(MAX_PULLS).collect();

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
    Feed {
        running: input.running,
        generated_at,
        signed_in: true,
        login: input.login.map(str::to_string),
        needs,
        pulls,
        inbox,
        threads,
        repos,
    }
}

// "owner/name" as the name of the folder it is cloned to.
fn repo_name(slug: &str) -> &str {
    slug.rsplit('/').next().unwrap_or(slug)
}

fn repo_entry(input: &RepoInput, mine: &[&PullRequest]) -> Repo {
    let status = input.status;
    let branch = status.and_then(|status| status.branch.clone().or_else(|| status.rebase.as_ref().and_then(|rebase| rebase.branch.clone())));
    // The pull request of this branch in this repository, if one of mine is open.
    let linked = branch.as_deref().and_then(|branch| mine.iter().find(|pr| pr.branch == branch && repo_name(&pr.repo) == input.name));
    let rows: Vec<_> = input.graph.map_or_else(Vec::new, |graph| graph.rows.iter().filter(|row| row.hash != WIP_HASH).collect());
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
        conflicts: status.map_or_else(Vec::new, |status| status.conflicted.iter().map(|file| file.path.clone()).collect()),
        pr_number: linked.map(|pr| pr.number),
        pr_checks: linked.and_then(|pr| pr.check_counts),
        pr_review: linked.map(|pr| pr.review),
    }
}
