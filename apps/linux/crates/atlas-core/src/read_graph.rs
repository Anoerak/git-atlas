// Port of read-graph.swift: the log, the refs and the status are read at the same time, each by its own git process.

use std::thread;

use crate::avatar_key::avatar_key;
use crate::fetch_time::read_fetched_at;
use crate::git::Git;
use crate::git_error::GitError;
use crate::graph_filter::GraphFilter;
use crate::graph_model::{GraphData, WipSummary};
use crate::graph_rows::{RowsInput, build_graph_rows};
use crate::log_args::build_log_args;
use crate::numstat::{parse_numstat, with_stats};
use crate::operation::{OperationKind, read_operation};
use crate::parse_log::parse_log;
use crate::read_refs::{RefsData, read_refs};
use crate::rebase_progress::read_rebase_progress;
use crate::status::{ParsedStatus, read_parsed_status};

/// How many commits a page holds, and how many more "show more" reads: the macOS window's number.
pub const PAGE_SIZE: usize = 500;

const STAGED_STATS: [&str; 5] = ["diff", "--cached", "--numstat", "-z", "--no-ext-diff"];
const UNSTAGED_STATS: [&str; 4] = ["diff", "--numstat", "-z", "--no-ext-diff"];

fn wip_of(status: &ParsedStatus) -> Option<WipSummary> {
    let changed = status.changed.len() + status.conflicted.len();
    let (staged, untracked) = (status.staged.len(), status.untracked.len());
    (staged + changed + untracked > 0).then_some(WipSummary { staged, changed, untracked })
}

/// What a window shows of a repository, read in one pass: the graph, the refs it was built from and the working tree changes with
/// their line counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub graph: GraphData,
    pub refs: RefsData,
    pub status: ParsedStatus,
}

// A worker that panicked panics here too, instead of being mistaken for an empty answer.
fn finish<T>(result: thread::Result<T>) -> T {
    result.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

pub fn read_graph(git: &Git, filter: &GraphFilter, limit: usize) -> Result<GraphData, GitError> {
    read_graph_with_refs(git, filter, limit).map(|(graph, _)| graph)
}

/// The graph and the refs it was built from, for a caller that shows both and need not read the refs twice.
pub fn read_graph_with_refs(git: &Git, filter: &GraphFilter, limit: usize) -> Result<(GraphData, RefsData), GitError> {
    read_parts(git, filter, limit, false).map(|snapshot| (snapshot.graph, snapshot.refs))
}

/// The graph, the refs and the changes of the working tree with their line counts, read at the same time.
pub fn read_snapshot(git: &Git, filter: &GraphFilter, limit: usize) -> Result<Snapshot, GitError> {
    read_parts(git, filter, limit, true)
}

fn read_parts(git: &Git, filter: &GraphFilter, limit: usize, stats: bool) -> Result<Snapshot, GitError> {
    let args = build_log_args(filter, limit);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (log, refs, status, staged, unstaged, operation, fetched_at) = thread::scope(|scope| {
        let log = scope.spawn(|| git.probe(&args));
        let refs = scope.spawn(|| read_refs(git));
        let status = scope.spawn(|| read_parsed_status(git));
        let staged = scope.spawn(|| if stats { Some(git.run(&STAGED_STATS)) } else { None });
        let unstaged = scope.spawn(|| if stats { Some(git.run(&UNSTAGED_STATS)) } else { None });
        let operation = scope.spawn(|| read_operation(git));
        let fetched_at = scope.spawn(|| read_fetched_at(git));
        (
            finish(log.join()),
            finish(refs.join()),
            finish(status.join()),
            finish(staged.join()),
            finish(unstaged.join()),
            finish(operation.join()),
            finish(fetched_at.join()),
        )
    });
    // An unborn branch has no commits, which git reports as an error.
    let all = parse_log(&log.unwrap_or_default());
    let refs = refs?;
    let mut status = status?;
    // The counts are an extra: when git cannot give them the files are listed without.
    if let Some(Ok(text)) = staged {
        status.staged = with_stats(status.staged, &parse_numstat(&text));
    }
    if let Some(Ok(text)) = unstaged {
        status.changed = with_stats(status.changed, &parse_numstat(&text));
    }
    status.operation = operation;
    status.fetched_at = fetched_at;
    if operation == Some(OperationKind::Rebase) {
        status.rebase = read_rebase_progress(git, status.conflicted.len());
    }
    let wip = wip_of(&status);
    let shown = &all[..all.len().min(limit)];
    let graph = build_graph_rows(&RowsInput {
        commits: shown,
        refs: &refs,
        wip,
        has_more: all.len() > limit,
        show_tags: filter.tags,
        show_stashes: filter.stashes,
        first_parent: filter.first_parent,
        avatar_key: &avatar_key,
    });
    Ok(Snapshot { graph, refs, status })
}
