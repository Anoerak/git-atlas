//! The four views of the pull request window, as the macOS sidebar lists them, and the rows each one shows.

use atlas_core::text::n_;

use crate::pr_view::PrView;
use crate::pull_request::PullRequest;
use crate::pull_request_state::needs_attention;
use crate::sections::{SectionId, SectionMap};

pub const STALE_DAYS: u32 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PullsScope {
    NeedsYou,
    Mine,
    Drafts,
    AllOpen,
}

impl PullsScope {
    pub const ALL: [Self; 4] = [Self::NeedsYou, Self::Mine, Self::Drafts, Self::AllOpen];

    pub fn title(self) -> &'static str {
        match self {
            Self::NeedsYou => n_("Needs you"),
            Self::Mine => n_("Mine"),
            Self::Drafts => n_("Drafts"),
            Self::AllOpen => n_("All open"),
        }
    }
}

/// A heading of the table and the pull requests under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableGroup {
    pub title: String,
    pub prs: Vec<PullRequest>,
}

fn group(sections: &SectionMap, id: SectionId) -> TableGroup {
    TableGroup { title: id.title(STALE_DAYS).to_uppercase(), prs: sections.prs(id).to_vec() }
}

/// The groups of a scope before the table's own filters.
pub fn base_groups(sections: &SectionMap, scope: PullsScope) -> Vec<TableGroup> {
    match scope {
        PullsScope::NeedsYou => vec![
            group(sections, SectionId::Review),
            TableGroup {
                title: "MY PULL REQUESTS NEEDING ATTENTION".into(),
                prs: sections.prs(SectionId::Mine).iter().filter(|pr| needs_attention(pr)).cloned().collect(),
            },
        ],
        PullsScope::Mine => vec![group(sections, SectionId::Mine)],
        PullsScope::Drafts => vec![group(sections, SectionId::Drafts)],
        PullsScope::AllOpen => [SectionId::Review, SectionId::Mine, SectionId::Old, SectionId::Drafts]
            .iter()
            .map(|id| group(sections, *id))
            .collect(),
    }
}

/// The first scope whose list holds the pull request at `url`, trying what needs him first: where a click on a notice should land.
pub fn scope_of(sections: &SectionMap, url: &str) -> Option<PullsScope> {
    PullsScope::ALL
        .into_iter()
        .find(|scope| base_groups(sections, *scope).iter().any(|group| group.prs.iter().any(|pr| pr.url == url)))
}

pub fn count(sections: &SectionMap, scope: PullsScope) -> usize {
    base_groups(sections, scope).iter().map(|group| group.prs.len()).sum()
}

/// What a search text matches: the title, the number, the repository or the author. A `#` in the text is ignored.
pub fn matches_text(pr: &PullRequest, text: &str) -> bool {
    let text = text.trim().to_lowercase().replace('#', "");
    text.is_empty()
        || pr.title.to_lowercase().contains(&text)
        || pr.number.to_string().contains(&text)
        || pr.repo.to_lowercase().contains(&text)
        || pr.author.to_lowercase().contains(&text)
}

/// The rows the table shows: the filters and the search applied. Empty groups are left out.
pub fn groups(sections: &SectionMap, scope: PullsScope, view: &PrView, text: &str) -> Vec<TableGroup> {
    base_groups(sections, scope)
        .into_iter()
        .map(|group| TableGroup {
            prs: group.prs.into_iter().filter(|pr| view.matches(pr) && matches_text(pr, text)).collect(),
            ..group
        })
        .filter(|group| !group.prs.is_empty())
        .collect()
}

/// Every pull request in the table's scopes, each once: what the filter menus offer values from.
pub fn all_pulls(sections: &SectionMap) -> Vec<PullRequest> {
    SectionId::ALL
        .iter()
        .filter(|id| **id != SectionId::Waiting)
        .flat_map(|id| sections.prs(*id).iter().cloned())
        .collect()
}
