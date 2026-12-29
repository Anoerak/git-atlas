// Port of lane-geometry.swift (from the extension's core/graph/geometry.ts): where the lanes of one graph row go, as path commands
// that any drawing code can turn into strokes.

use std::collections::{HashMap, HashSet};

use crate::graph_model::{LaneSegment, RowLane, SegmentKind};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaneGeometry {
    pub row_height: f32,
    pub lane_width: f32,
    pub padding: f32,
}

impl Default for LaneGeometry {
    // The macOS window's numbers. The extension's own padding is 8.
    fn default() -> Self {
        LaneGeometry { row_height: 28.0, lane_width: 14.0, padding: 6.0 }
    }
}

impl LaneGeometry {
    pub fn lane_x(&self, lane: usize) -> f32 {
        self.padding + lane as f32 * self.lane_width + self.lane_width / 2.0
    }

    pub fn width(&self, lane_count: usize) -> f32 {
        self.padding * 2.0 + lane_count.max(1) as f32 * self.lane_width
    }

    pub fn mid(&self) -> f32 {
        self.row_height / 2.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathCmd {
    Move(f32, f32),
    Line(f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32),
}

/// Segments of one colour and style, joined so that a row is drawn in a few strokes.
#[derive(Debug, Clone, PartialEq)]
pub struct LanePath {
    pub cmds: Vec<PathCmd>,
    pub color: i32,
    pub dashed: bool,
    // The lane leads to a commit of the branch kept in focus.
    pub lit: bool,
}

fn segment_cmds(g: &LaneGeometry, segment: &LaneSegment, column: usize) -> Vec<PathCmd> {
    let (height, mid) = (g.row_height, g.mid());
    let (from, to) = (g.lane_x(segment.from), g.lane_x(segment.to));
    match segment.kind {
        SegmentKind::Through => vec![PathCmd::Move(from, 0.0), PathCmd::Line(from, height)],
        SegmentKind::Into if from == to => vec![PathCmd::Move(from, 0.0), PathCmd::Line(from, mid)],
        SegmentKind::Into => {
            let node = g.lane_x(column);
            vec![PathCmd::Move(from, 0.0), PathCmd::Cubic(from, mid, node, 0.0, node, mid)]
        }
        SegmentKind::Out if from == to => vec![PathCmd::Move(from, mid), PathCmd::Line(from, height)],
        SegmentKind::Out => vec![PathCmd::Move(from, mid), PathCmd::Cubic(from, height, to, mid, to, height)],
    }
}

/// `focus` holds the lane keys of the branch kept in focus: their lanes come back with `lit` set.
pub fn row_paths(g: &LaneGeometry, lane: &RowLane, focus: Option<&HashSet<String>>) -> Vec<LanePath> {
    let mut order: Vec<(i32, bool, bool)> = Vec::new();
    let mut groups: HashMap<(i32, bool, bool), LanePath> = HashMap::new();
    for segment in &lane.segments {
        let lit = focus.is_some_and(|keys| keys.contains(&segment.via));
        let key = (segment.color, segment.dashed, lit);
        let cmds = segment_cmds(g, segment, lane.column);
        groups
            .entry(key)
            .or_insert_with(|| {
                order.push(key);
                LanePath { cmds: Vec::new(), color: segment.color, dashed: segment.dashed, lit }
            })
            .cmds
            .extend(cmds);
    }
    order.into_iter().filter_map(|key| groups.remove(&key)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(kind: SegmentKind, from: usize, to: usize, color: i32, via: &str) -> LaneSegment {
        LaneSegment { kind, from, to, color, dashed: false, via: via.into() }
    }

    #[test]
    fn lanes_sit_in_the_middle_of_their_column() {
        let g = LaneGeometry::default();
        assert_eq!(g.lane_x(0), 13.0);
        assert_eq!(g.lane_x(2), 41.0);
        assert_eq!(g.width(0), 26.0);
        assert_eq!(g.width(3), 54.0);
    }

    #[test]
    fn a_straight_lane_and_a_bent_one_make_the_commands_the_extension_makes() {
        let g = LaneGeometry::default();
        let lane = RowLane {
            column: 1,
            color: 1,
            merge: false,
            segments: vec![
                segment(SegmentKind::Through, 0, 0, 0, "a"),
                segment(SegmentKind::Into, 2, 1, 2, "b"),
                segment(SegmentKind::Out, 1, 2, 1, "c"),
            ],
        };
        let paths = row_paths(&g, &lane, None);
        assert_eq!(paths.len(), 3);
        assert_eq!(paths[0].cmds, vec![PathCmd::Move(13.0, 0.0), PathCmd::Line(13.0, 28.0)]);
        assert_eq!(paths[1].cmds, vec![PathCmd::Move(41.0, 0.0), PathCmd::Cubic(41.0, 14.0, 27.0, 0.0, 27.0, 14.0)]);
        assert_eq!(paths[2].cmds, vec![PathCmd::Move(27.0, 14.0), PathCmd::Cubic(27.0, 28.0, 41.0, 14.0, 41.0, 28.0)]);
    }

    #[test]
    fn segments_of_one_colour_and_style_share_a_path_and_focus_splits_them() {
        let g = LaneGeometry::default();
        let lane = RowLane {
            column: 0,
            color: 0,
            merge: false,
            segments: vec![
                segment(SegmentKind::Through, 1, 1, 3, "x"),
                segment(SegmentKind::Through, 2, 2, 3, "y"),
                LaneSegment { dashed: true, ..segment(SegmentKind::Through, 3, 3, 3, "x") },
            ],
        };
        let all = row_paths(&g, &lane, None);
        assert_eq!(all.iter().map(|p| (p.dashed, p.cmds.len())).collect::<Vec<_>>(), vec![(false, 4), (true, 2)]);
        let focus: HashSet<String> = ["x".to_string()].into();
        let lit = row_paths(&g, &lane, Some(&focus));
        assert_eq!(
            lit.iter().map(|p| (p.dashed, p.lit, p.cmds.len())).collect::<Vec<_>>(),
            vec![(false, true, 2), (false, false, 2), (true, true, 2)]
        );
    }
}
