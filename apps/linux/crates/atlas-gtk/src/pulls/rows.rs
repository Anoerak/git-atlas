//! The lines of the pull request table: a heading for each group and the pull requests under it, in the order the columns sort by.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use atlas_github::pull_request::{ChecksState, PullRequest};
use atlas_github::pull_request_state::{PrState, pr_state};
use atlas_github::scopes::TableGroup;
use atlas_github::time::parse_timestamp_ms;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Updated,
    Number,
    Title,
    Repository,
    Review,
    Checks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub sort: Sort,
    pub ascending: bool,
}

impl Default for Order {
    fn default() -> Self {
        Self { sort: Sort::Updated, ascending: false }
    }
}

impl Order {
    /// A second click on the column that sorts turns the order around; a click on another column sorts by it, newest and highest first
    /// for the number and the age, A to Z for the words.
    pub fn after_click(self, sort: Sort) -> Self {
        if self.sort == sort {
            Self { ascending: !self.ascending, ..self }
        } else {
            Self { sort, ascending: !matches!(sort, Sort::Updated | Sort::Number) }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Heading { title: String, count: usize, collapsed: bool },
    // The group is part of the line: one pull request can be listed in two groups.
    Pull { pr: Box<PullRequest>, label: String, group: String },
}

fn review_rank(pr: &PullRequest) -> usize {
    PrState::ALL.iter().position(|state| *state == pr_state(pr)).unwrap_or(0)
}

fn checks_rank(pr: &PullRequest) -> usize {
    [ChecksState::Success, ChecksState::Failure, ChecksState::Pending, ChecksState::None]
        .iter()
        .position(|state| *state == pr.checks)
        .unwrap_or(0)
}

fn compare(left: &PullRequest, right: &PullRequest, labels: &HashMap<String, String>, sort: Sort) -> Ordering {
    let label = |pr: &PullRequest| labels.get(&pr.repo).unwrap_or(&pr.repo).to_lowercase();
    let moment = |pr: &PullRequest| parse_timestamp_ms(&pr.updated_at).unwrap_or(i64::MIN);
    match sort {
        Sort::Updated => moment(left).cmp(&moment(right)),
        Sort::Number => left.number.cmp(&right.number),
        Sort::Title => left.title.to_lowercase().cmp(&right.title.to_lowercase()),
        Sort::Repository => label(left).cmp(&label(right)),
        Sort::Review => review_rank(left).cmp(&review_rank(right)),
        Sort::Checks => checks_rank(left).cmp(&checks_rank(right)),
    }
}

/// A collapsed group keeps its heading and loses its pull requests. The sort is stable and ties keep the order the groups came in, which
/// is newest first.
pub fn flatten(
    groups: &[TableGroup],
    collapsed: &HashSet<String>,
    labels: &HashMap<String, String>,
    order: Order,
) -> Vec<Entry> {
    let mut entries = Vec::new();
    for group in groups {
        let folded = collapsed.contains(&group.title);
        entries.push(Entry::Heading { title: group.title.clone(), count: group.prs.len(), collapsed: folded });
        if folded {
            continue;
        }
        let mut prs: Vec<&PullRequest> = group.prs.iter().collect();
        prs.sort_by(|left, right| {
            let found = compare(left, right, labels, order.sort);
            if order.ascending { found } else { found.reverse() }
        });
        for pr in prs {
            let label = labels.get(&pr.repo).cloned().unwrap_or_else(|| pr.repo.clone());
            entries.push(Entry::Pull { pr: Box::new(pr.clone()), label, group: group.title.clone() });
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use atlas_github::pull_request::{MergeableState, ReviewState};

    use super::*;

    fn pr(number: i64, repo: &str, updated: &str) -> PullRequest {
        PullRequest {
            number,
            title: format!("Title {number}"),
            url: format!("https://github.com/{repo}/pull/{number}"),
            repo: repo.into(),
            is_draft: false,
            created_at: updated.into(),
            updated_at: updated.into(),
            author: "mira-k".into(),
            author_is_bot: false,
            branch: "work".into(),
            is_cross_repository: false,
            labels: vec![],
            mergeable: MergeableState::Mergeable,
            checks: ChecksState::None,
            check_counts: None,
            review: ReviewState::None,
            has_pending_review_requests: false,
            author_avatar: None,
        }
    }

    fn group(title: &str, prs: Vec<PullRequest>) -> TableGroup {
        TableGroup { title: title.into(), prs }
    }

    fn numbers(entries: &[Entry]) -> Vec<i64> {
        entries
            .iter()
            .filter_map(|entry| if let Entry::Pull { pr, .. } = entry { Some(pr.number) } else { None })
            .collect()
    }

    #[test]
    fn a_heading_comes_first_and_a_collapsed_group_keeps_only_it() {
        let groups = [
            group("A", vec![pr(1, "x/y", "2026-12-01T00:00:00Z")]),
            group("B", vec![pr(2, "x/y", "2026-12-01T00:00:00Z")]),
        ];
        let labels = HashMap::from([("x/y".to_string(), "y".to_string())]);
        let open = flatten(&groups, &HashSet::new(), &labels, Order::default());
        assert_eq!(open.len(), 4);
        assert!(matches!(&open[0], Entry::Heading { title, count: 1, collapsed: false } if title == "A"));
        assert!(matches!(&open[1], Entry::Pull { label, group, .. } if label == "y" && group == "A"));
        let folded = flatten(&groups, &HashSet::from(["A".to_string()]), &labels, Order::default());
        assert_eq!(folded.len(), 3);
        assert!(matches!(&folded[0], Entry::Heading { collapsed: true, count: 1, .. }));
        assert_eq!(numbers(&folded), [2]);
    }

    #[test]
    fn the_same_pull_request_in_two_groups_is_two_different_lines() {
        let one = pr(1, "x/y", "2026-12-01T00:00:00Z");
        let lines = flatten(
            &[group("A", vec![one.clone()]), group("B", vec![one])],
            &HashSet::new(),
            &HashMap::new(),
            Order::default(),
        );
        assert_ne!(lines[1], lines[3]);
    }

    #[test]
    fn each_column_sorts_and_the_second_click_turns_it_around() {
        let mut red = pr(3, "b/api", "2026-12-03T00:00:00Z");
        red.checks = ChecksState::Failure;
        let mut approved = pr(1, "a/ui", "2026-12-01T00:00:00Z");
        approved.review = ReviewState::Approved;
        let plain = pr(2, "c/web", "2026-12-02T00:00:00Z");
        let groups = [group("G", vec![red, approved, plain])];
        let labels = HashMap::from([
            ("b/api".to_string(), "api".to_string()),
            ("a/ui".to_string(), "ui".to_string()),
            ("c/web".to_string(), "web".to_string()),
        ]);
        let by = |sort, ascending| numbers(&flatten(&groups, &HashSet::new(), &labels, Order { sort, ascending }));
        assert_eq!(by(Sort::Updated, false), [3, 2, 1]);
        assert_eq!(by(Sort::Updated, true), [1, 2, 3]);
        assert_eq!(by(Sort::Number, true), [1, 2, 3]);
        assert_eq!(by(Sort::Title, false), [3, 2, 1]);
        assert_eq!(by(Sort::Repository, true), [3, 1, 2], "api, ui, web");
        assert_eq!(by(Sort::Review, true), [1, 3, 2], "approved, then the two that are open");
        assert_eq!(by(Sort::Checks, true), [3, 1, 2], "failing, then the two with no checks as they came");
    }

    #[test]
    fn a_click_turns_the_order_around_or_picks_a_column_with_its_own_first_direction() {
        let start = Order::default();
        assert_eq!(start.after_click(Sort::Updated), Order { sort: Sort::Updated, ascending: true });
        assert_eq!(start.after_click(Sort::Title), Order { sort: Sort::Title, ascending: true });
        assert_eq!(start.after_click(Sort::Number), Order { sort: Sort::Number, ascending: false });
    }
}
