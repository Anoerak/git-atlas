//! The pull requests as the pull request page lists them: one list each for mine, to review, waiting on others, drafts and stale ones,
//! newest first and grouped by repository. As model/grouping.ts and pr-sections.swift do.

use std::cmp::Ordering;
use std::collections::HashSet;

use crate::pull_request::{ChecksState, PullRequest};
use crate::repo_names::repo_labels;
use crate::time::parse_timestamp_ms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SectionId {
    Mine,
    Review,
    Waiting,
    Drafts,
    Old,
}

impl SectionId {
    pub const ALL: [Self; 5] = [Self::Mine, Self::Review, Self::Waiting, Self::Drafts, Self::Old];

    pub fn key(self) -> &'static str {
        match self {
            Self::Mine => "mine",
            Self::Review => "review",
            Self::Waiting => "waiting",
            Self::Drafts => "drafts",
            Self::Old => "old",
        }
    }

    pub fn title(self, stale_days: u32) -> String {
        match self {
            Self::Mine => "My pull requests".into(),
            Self::Review => "Waiting for my review".into(),
            Self::Waiting => "Waiting on others".into(),
            Self::Drafts => "Drafts".into(),
            Self::Old => format!("No updates for {stale_days}+ days"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoGroup {
    pub repo: String,
    pub label: String,
    pub prs: Vec<PullRequest>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrSection {
    pub id: SectionId,
    pub prs: Vec<PullRequest>,
    pub repos: Vec<RepoGroup>,
}

/// Every section is there, empty or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionMap(Vec<PrSection>);

impl SectionMap {
    pub fn get(&self, id: SectionId) -> &PrSection {
        &self.0[SectionId::ALL.iter().position(|known| *known == id).expect("every id is listed")]
    }

    pub fn prs(&self, id: SectionId) -> &[PullRequest] {
        &self.get(id).prs
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub mine: usize,
    pub failing: usize,
    pub review: usize,
}

// Newest first, then the higher number. A timestamp that cannot be read counts as the oldest, so that the order stays a total one.
fn newest_first(left: &PullRequest, right: &PullRequest) -> Ordering {
    let key = |pr: &PullRequest| parse_timestamp_ms(&pr.updated_at).unwrap_or(i64::MIN);
    key(right).cmp(&key(left)).then(right.number.cmp(&left.number))
}

fn unique_by_url(prs: &[PullRequest]) -> Vec<PullRequest> {
    let mut seen = HashSet::new();
    prs.iter().filter(|pr| seen.insert(pr.url.clone())).cloned().collect()
}

fn group_by_repo(sorted: &[PullRequest]) -> Vec<RepoGroup> {
    let mut order: Vec<&str> = Vec::new();
    for pr in sorted {
        if !order.contains(&pr.repo.as_str()) {
            order.push(&pr.repo);
        }
    }
    let names: Vec<String> = order.iter().map(|repo| repo.to_string()).collect();
    let labels = repo_labels(&names);
    let mut groups: Vec<RepoGroup> = names
        .iter()
        .map(|repo| RepoGroup {
            repo: repo.clone(),
            label: labels.get(repo).cloned().unwrap_or_else(|| repo.clone()),
            prs: sorted.iter().filter(|pr| &pr.repo == repo).cloned().collect(),
        })
        .collect();
    groups.sort_by_key(|group| group.label.to_lowercase());
    groups
}

fn make_section(id: SectionId, prs: Vec<PullRequest>) -> PrSection {
    let mut sorted = prs;
    sorted.sort_by(newest_first);
    let repos = group_by_repo(&sorted);
    PrSection { id, prs: sorted, repos }
}

pub fn group_pull_requests(
    mine: &[PullRequest],
    review: &[PullRequest],
    stale_days: u32,
    ignore_bots: bool,
    now_ms: i64,
) -> SectionMap {
    let mine = unique_by_url(mine);
    let mine_urls: HashSet<&str> = mine.iter().map(|pr| pr.url.as_str()).collect();
    let cutoff = now_ms - i64::from(stale_days) * 86_400_000;
    let fresh = |pr: &PullRequest| parse_timestamp_ms(&pr.updated_at).unwrap_or(i64::MIN) >= cutoff;
    let open: Vec<&PullRequest> = mine.iter().filter(|pr| !pr.is_draft).collect();
    let active: Vec<PullRequest> = open.iter().filter(|pr| fresh(pr)).map(|pr| (*pr).clone()).collect();
    let waiting = active
        .iter()
        .filter(|pr| pr.has_pending_review_requests || pr.review == crate::pull_request::ReviewState::Required)
        .cloned()
        .collect();
    let to_review = unique_by_url(review)
        .into_iter()
        .filter(|pr| !pr.is_draft && !mine_urls.contains(pr.url.as_str()) && !(ignore_bots && pr.author_is_bot))
        .collect();
    let drafts = mine.iter().filter(|pr| pr.is_draft).cloned().collect();
    let old = open.iter().filter(|pr| !fresh(pr)).map(|pr| (*pr).clone()).collect();
    let mut lists = [Some(active), Some(to_review), Some(waiting), Some(drafts), Some(old)];
    SectionMap(
        SectionId::ALL
            .iter()
            .zip(lists.iter_mut())
            .map(|(id, list)| make_section(*id, list.take().unwrap_or_default()))
            .collect(),
    )
}

/// Keeps the pull requests that pass `keep`, in every section. The sections stay, possibly empty.
pub fn filter_sections(sections: &SectionMap, keep: impl Fn(&PullRequest) -> bool) -> SectionMap {
    SectionMap(
        SectionId::ALL
            .iter()
            .map(|id| make_section(*id, sections.prs(*id).iter().filter(|pr| keep(pr)).cloned().collect()))
            .collect(),
    )
}

pub fn summarize_counts(sections: &SectionMap) -> Counts {
    let mine = sections.prs(SectionId::Mine);
    Counts {
        mine: mine.len(),
        failing: mine.iter().filter(|pr| pr.checks == ChecksState::Failure).count(),
        review: sections.prs(SectionId::Review).len(),
    }
}
