//! Port of health-models.swift and health-filter.swift: what the Branch Health list knows about a branch, and how it is filtered.

use crate::text::n_;
use crate::tlf;

/// A branch with no commit for this many days counts as stale.
pub const STALE_DAYS: i64 = 90;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthKind {
    Branch,
    Remote,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthBranch {
    pub full_name: String,
    /// As the graph names it: "feature/x", or "origin/feature/x" for a remote branch.
    pub name: String,
    pub kind: HealthKind,
    pub remote: Option<String>,
    pub hash: String,
    pub time: i64,
    pub author: String,
    /// Commits the branch has that the base does not, and the other way round; none when git cannot count them.
    pub ahead: Option<u32>,
    pub behind: Option<u32>,
    pub upstream: Option<String>,
    /// Every commit of the branch is in the base.
    pub merged: bool,
    /// The remote branch this one tracked has been deleted.
    pub gone: bool,
    pub stale: bool,
    /// A local branch with commits the base does not have, and no remote branch to hold them.
    pub local_only: bool,
    /// Why the branch cannot be deleted from here; none when it can.
    pub protected_reason: Option<&'static str>,
}

impl HealthBranch {
    pub fn is_deletable(&self) -> bool {
        self.protected_reason.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthData {
    /// The ref the branches are compared with, such as origin/main; none when the repository has no main branch.
    pub base: Option<String>,
    pub branches: Vec<HealthBranch>,
}

/// What the delete action needs to know about each branch the dialog ticked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteItem {
    pub name: String,
    pub hash: String,
    pub remote: Option<String>,
    /// The branch has commits the base does not.
    pub unmerged: bool,
}

impl DeleteItem {
    pub fn of(branch: &HealthBranch) -> Self {
        Self {
            name: branch.name.clone(),
            hash: branch.hash.clone(),
            remote: branch.remote.clone(),
            unmerged: !branch.merged,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HealthFilter {
    All,
    Merged,
    Gone,
    Stale,
    Unmerged,
}

impl HealthFilter {
    pub const ALL: [HealthFilter; 5] = [Self::All, Self::Merged, Self::Gone, Self::Stale, Self::Unmerged];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => n_("All"),
            Self::Merged => n_("Merged"),
            Self::Gone => n_("Gone"),
            Self::Stale => n_("Stale"),
            Self::Unmerged => n_("Unmerged"),
        }
    }

    pub fn tip(self) -> String {
        match self {
            Self::All => n_("Every branch").into(),
            Self::Merged => n_("Every commit is already in the main branch").into(),
            Self::Gone => {
                n_("The remote branch it tracked was deleted, usually after a pull request was merged").into()
            }
            Self::Stale => tlf!("No commit for {days} days", days = STALE_DAYS),
            Self::Unmerged => n_("Has commits the main branch does not have").into(),
        }
    }
}

pub fn matches_filter(branch: &HealthBranch, filter: HealthFilter) -> bool {
    match filter {
        HealthFilter::Merged => branch.merged,
        HealthFilter::Gone => branch.gone,
        HealthFilter::Stale => branch.stale,
        HealthFilter::Unmerged => !branch.merged,
        HealthFilter::All => true,
    }
}

pub fn count_filters(branches: &[HealthBranch]) -> Vec<(HealthFilter, usize)> {
    HealthFilter::ALL
        .iter()
        .map(|filter| (*filter, branches.iter().filter(|branch| matches_filter(branch, *filter)).count()))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthView {
    pub kind: HealthKind,
    pub filter: HealthFilter,
    pub query: String,
}

impl Default for HealthView {
    fn default() -> Self {
        Self { kind: HealthKind::Branch, filter: HealthFilter::All, query: String::new() }
    }
}

/// The rows to show: oldest activity first, so the likely cleanups lead, and the branches that cannot be deleted last.
pub fn visible_branches<'a>(branches: &'a [HealthBranch], view: &HealthView) -> Vec<&'a HealthBranch> {
    let query = view.query.trim().to_lowercase();
    let mut shown: Vec<&HealthBranch> = branches
        .iter()
        .filter(|branch| {
            branch.kind == view.kind
                && matches_filter(branch, view.filter)
                && (query.is_empty() || branch.name.to_lowercase().contains(&query))
        })
        .collect();
    shown.sort_by(|a, b| {
        a.protected_reason
            .is_some()
            .cmp(&b.protected_reason.is_some())
            .then(a.time.cmp(&b.time))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
    shown
}

/// The ticked branches that are in view: a tick on a row the filter hides does not delete it.
pub fn ticked_branches<'a>(
    branches: &'a [HealthBranch],
    view: &HealthView,
    selected: &std::collections::HashSet<String>,
) -> Vec<&'a HealthBranch> {
    visible_branches(branches, view)
        .into_iter()
        .filter(|branch| branch.is_deletable() && selected.contains(&branch.full_name))
        .collect()
}
