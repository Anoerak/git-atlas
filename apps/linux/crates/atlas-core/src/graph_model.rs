// Port of graph-models.swift.

use crate::badges::RefBadge;

pub const WIP_HASH: &str = "wip";

// through: a lane passing the row; into: top edge of lane `from` into the node at `to`; out: node at `from` down to lane `to`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentKind {
    Through,
    Into,
    Out,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneSegment {
    pub kind: SegmentKind,
    pub from: usize,
    pub to: usize,
    // An index into the lane palette; WIP_COLOR for the uncommitted row.
    pub color: i32,
    pub dashed: bool,
    // The lane key of the commit this lane is heading for, so a focused branch can light up the lane it travels in.
    pub via: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowLane {
    pub column: usize,
    pub color: i32,
    pub merge: bool,
    pub segments: Vec<LaneSegment>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WipSummary {
    pub staged: usize,
    pub changed: usize,
    pub untracked: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphRow {
    pub hash: String,
    pub parents: Vec<String>,
    pub subject: String,
    pub author_name: String,
    // Hash of the author's email for the avatar lookup; empty when there is nothing to look up.
    pub avatar: String,
    pub author_time: i64,
    pub badges: Vec<RefBadge>,
    pub lane: RowLane,
    pub wip: Option<WipSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphData {
    pub rows: Vec<GraphRow>,
    pub lane_count: usize,
    pub has_more: bool,
    pub head_hash: Option<String>,
    pub head_name: Option<String>,
}
