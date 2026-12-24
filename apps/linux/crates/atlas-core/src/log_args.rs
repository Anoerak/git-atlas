// Port of log-args.swift.

use crate::graph_filter::{BranchFilter, GraphFilter};
use crate::parse_log::LOG_FORMAT;

pub(crate) fn revision_args(filter: &GraphFilter) -> Vec<String> {
    if let BranchFilter::Only(names) = &filter.branches {
        return if names.is_empty() { vec!["HEAD".into()] } else { names.clone() };
    }
    // Not --all: it would add notes, bisect and pull-request refs to the graph.
    let mut args = vec!["--branches".to_string()];
    if filter.remotes {
        args.push("--remotes".into());
    }
    if filter.tags {
        args.push("--tags".into());
    }
    args.push("HEAD".into());
    args
}

/// Asks for one commit more than `limit` so the caller can tell whether more history exists.
pub fn build_log_args(filter: &GraphFilter, limit: usize) -> Vec<String> {
    let mut args: Vec<String> =
        ["log", "-z", "--no-color", "--date-order"].iter().map(|arg| arg.to_string()).collect();
    args.push(format!("--max-count={}", limit + 1));
    args.push(format!("--format={LOG_FORMAT}"));
    if filter.first_parent {
        args.push("--first-parent".into());
    }
    args.extend(revision_args(filter));
    args.push("--".into());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_filter_asks_for_branches_remotes_tags_and_head_and_one_commit_more() {
        let args = build_log_args(&GraphFilter::default(), 100);
        assert!(args.contains(&"--max-count=101".to_string()));
        assert_eq!(&args[args.len() - 5..], ["--branches", "--remotes", "--tags", "HEAD", "--"]);
        assert!(!args.contains(&"--all".to_string()));
    }

    #[test]
    fn the_filter_switches_and_a_branch_list_change_what_is_asked() {
        let bare = GraphFilter { remotes: false, tags: false, first_parent: true, ..GraphFilter::default() };
        let args = build_log_args(&bare, 4);
        assert!(args.contains(&"--first-parent".to_string()));
        assert_eq!(&args[args.len() - 3..], ["--branches", "HEAD", "--"]);
        let tail = |filter: &GraphFilter| {
            let args = build_log_args(filter, 1);
            args[args.len() - 2..].to_vec()
        };
        let only = GraphFilter { branches: BranchFilter::Only(vec!["feature".into()]), ..GraphFilter::default() };
        assert_eq!(tail(&only), ["feature", "--"]);
        let none = GraphFilter { branches: BranchFilter::Only(vec![]), ..GraphFilter::default() };
        assert_eq!(tail(&none), ["HEAD", "--"]);
    }
}
