//! What the graph list draws: the commits, runs of plain commits folded into one line, and date headings.
//! Port of list-rows.swift and, for the dates, buckets.swift; the extension's list-rows.ts is the reference.

use std::collections::HashSet;

use crate::buckets::bucket_of;
use crate::graph_model::{GraphRow, LaneSegment, RowLane, SegmentKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewOptions {
    pub collapse_runs: bool,
    pub run_length: usize,
    pub separators: bool,
}

impl Default for ViewOptions {
    fn default() -> Self {
        Self { collapse_runs: false, run_length: 2, separators: false }
    }
}

/// The heading a date falls under. A smaller rank is newer, so a heading is only drawn when the rank grows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bucket {
    pub rank: u32,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct ListContext {
    /// Seconds since 1970: the uncommitted row is dated now.
    pub now: i64,
    pub selected: Option<String>,
    pub head_hash: Option<String>,
    pub pinned: HashSet<String>,
    /// Runs the user opened, by the hash of their first commit.
    pub expanded: HashSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListRow {
    Commit(GraphRow),
    Run { id: String, rows: Vec<GraphRow> },
    Sep { label: String, count: usize, segments: Vec<LaneSegment> },
}

#[derive(Clone)]
enum Item {
    Commit(GraphRow),
    Run { id: String, rows: Vec<GraphRow> },
}

impl Item {
    fn rows(&self) -> &[GraphRow] {
        match self {
            Item::Commit(row) => std::slice::from_ref(row),
            Item::Run { rows, .. } => rows,
        }
    }

    fn list_row(self) -> ListRow {
        match self {
            Item::Commit(row) => ListRow::Commit(row),
            Item::Run { id, rows } => ListRow::Run { id, rows },
        }
    }
}

/// A commit with one parent, no label and a lane that only goes straight through it, which nobody picked out.
fn is_plain(row: &GraphRow, context: &ListContext) -> bool {
    if row.wip.is_some() || row.parents.len() != 1 || row.lane.merge || !row.badges.is_empty() {
        return false;
    }
    if context.selected.as_deref() == Some(&row.hash)
        || context.head_hash.as_deref() == Some(&row.hash)
        || context.pinned.contains(&row.hash)
    {
        return false;
    }
    let column = row.lane.column;
    let own: Vec<&LaneSegment> =
        row.lane.segments.iter().filter(|segment| segment.kind != SegmentKind::Through).collect();
    own.len() == 2 && own.iter().all(|segment| segment.from == column && segment.to == column)
}

fn fold_runs(rows: &[GraphRow], view: &ViewOptions, context: &ListContext, zone: &dyn Fn(i64) -> i64) -> Vec<Item> {
    let rank = |row: &GraphRow| if view.separators { bucket_of(row.author_time, context.now, zone).rank } else { 0 };
    let mut items = Vec::new();
    let mut index = 0;
    while index < rows.len() {
        let first = &rows[index];
        let mut end = index;
        if is_plain(first, context) {
            while end + 1 < rows.len() {
                let next = &rows[end + 1];
                let same = is_plain(next, context)
                    && rows[end].parents[0] == next.hash
                    && next.lane.column == first.lane.column;
                if !same || rank(next) != rank(first) {
                    break;
                }
                end += 1;
            }
        }
        if end - index + 1 >= view.run_length {
            let run = &rows[index..=end];
            // A run the user opened stays open as separate commits.
            if context.expanded.contains(&first.hash) {
                items.extend(run.iter().cloned().map(Item::Commit));
            } else {
                items.push(Item::Run { id: first.hash.clone(), rows: run.to_vec() });
            }
            index = end + 1;
        } else {
            items.push(Item::Commit(first.clone()));
            index += 1;
        }
    }
    items
}

/// The lanes that go on below a row: what a heading drawn under it has to carry.
fn lanes_below(lane: &RowLane) -> Vec<LaneSegment> {
    lane.segments
        .iter()
        .filter(|segment| segment.kind != SegmentKind::Into)
        .map(|segment| LaneSegment {
            kind: SegmentKind::Through,
            from: segment.to,
            to: segment.to,
            color: segment.color,
            dashed: segment.dashed,
            via: segment.via.clone(),
        })
        .collect()
}

fn with_headings(items: Vec<Item>, context: &ListContext, zone: &dyn Fn(i64) -> i64) -> Vec<ListRow> {
    let mut list: Vec<ListRow> = Vec::new();
    let mut rank: i64 = -1;
    let mut current: Option<usize> = None;
    let mut previous: Option<GraphRow> = None;
    for item in items {
        let first = &item.rows()[0];
        let bucket = bucket_of(if first.wip.is_some() { context.now } else { first.author_time }, context.now, zone);
        if i64::from(bucket.rank) > rank {
            rank = i64::from(bucket.rank);
            current = Some(list.len());
            list.push(ListRow::Sep {
                label: bucket.label,
                count: 0,
                segments: previous.as_ref().map(|row| lanes_below(&row.lane)).unwrap_or_default(),
            });
        }
        if let Some(ListRow::Sep { count, .. }) = current.and_then(|at| list.get_mut(at)) {
            *count += item.rows().iter().filter(|row| row.wip.is_none()).count();
        }
        previous = item.rows().last().cloned();
        list.push(item.list_row());
    }
    list
}

/// The rows of the list, from the commits in the order the graph has them. `zone` gives the offset from UTC at an instant (see
/// `buckets::local_offset`); it only matters when headings are on.
pub fn build_list_rows(
    rows: &[GraphRow],
    view: &ViewOptions,
    context: &ListContext,
    zone: &dyn Fn(i64) -> i64,
) -> Vec<ListRow> {
    let items: Vec<Item> = if view.collapse_runs {
        fold_runs(rows, view, context, zone)
    } else {
        rows.iter().cloned().map(Item::Commit).collect()
    };
    if view.separators { with_headings(items, context, zone) } else { items.into_iter().map(Item::list_row).collect() }
}

/// The lane of a plain commit as one line straight down its column, plus whatever passes by: what a folded run draws.
pub fn straight_through(lane: &RowLane) -> RowLane {
    let own = lane
        .segments
        .iter()
        .rev()
        .find(|segment| segment.kind == SegmentKind::Out)
        .or_else(|| lane.segments.iter().find(|segment| segment.kind != SegmentKind::Through));
    let mut segments: Vec<LaneSegment> =
        lane.segments.iter().filter(|segment| segment.kind == SegmentKind::Through).cloned().collect();
    if let Some(own) = own {
        segments.push(LaneSegment { kind: SegmentKind::Through, from: lane.column, to: lane.column, ..own.clone() });
    }
    RowLane { column: lane.column, color: lane.color, merge: false, segments }
}
