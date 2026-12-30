// Port of lane-layout.swift: which column each commit sits in and which lanes run past it.

use crate::graph_model::{LaneSegment, RowLane, SegmentKind};

pub const WIP_COLOR: i32 = -1;
pub const PALETTE_SIZE: usize = 6;
const LANE_KEY_LENGTH: usize = 10;

// What a lane segment remembers of the commit it heads for; short, so the graph payload stays small.
pub fn lane_key(hash: &str) -> String {
    hash.chars().take(LANE_KEY_LENGTH).collect()
}

#[derive(Debug, Clone)]
pub struct LayoutEntry {
    pub hash: String,
    pub parents: Vec<String>,
    pub wip: bool,
}

#[derive(Debug, Clone)]
pub struct Layout {
    pub rows: Vec<RowLane>,
    pub lane_count: usize,
}

#[derive(Clone)]
struct Lane {
    hash: String,
    color: i32,
    dashed: bool,
}

struct Lanes {
    slots: Vec<Option<Lane>>,
    next_color: usize,
    palette: usize,
}

impl Lanes {
    fn take_color(&mut self) -> i32 {
        let color = self.next_color % self.palette;
        self.next_color += 1;
        color as i32
    }

    fn free_slot(&self) -> usize {
        self.slots.iter().position(Option::is_none).unwrap_or(self.slots.len())
    }

    fn put(&mut self, lane: Option<Lane>, at: usize) {
        if at == self.slots.len() {
            self.slots.push(lane);
        } else {
            self.slots[at] = lane;
        }
    }

    fn heading_for(&self, hash: &str) -> Option<usize> {
        self.slots.iter().position(|slot| slot.as_ref().is_some_and(|lane| lane.hash == hash))
    }
}

/// Entries arrive newest first and every parent comes after its children, which git log guarantees.
pub fn layout_graph(entries: &[LayoutEntry], palette_size: usize) -> Layout {
    let mut lanes = Lanes { slots: Vec::new(), next_color: 0, palette: palette_size.max(1) };
    let mut lane_count = 0;
    let rows = entries
        .iter()
        .map(|entry| {
            let before = lanes.slots.clone();
            let incoming: Vec<usize> =
                (0..before.len()).filter(|&i| before[i].as_ref().is_some_and(|lane| lane.hash == entry.hash)).collect();
            let column = incoming.first().copied().unwrap_or_else(|| lanes.free_slot());
            if incoming.is_empty() {
                let color = if entry.wip { WIP_COLOR } else { lanes.take_color() };
                lanes.put(Some(Lane { hash: entry.hash.clone(), color, dashed: entry.wip }), column);
            }
            let node = lanes.slots[column].clone().expect("the node's lane was just put");
            let mut segments = Vec::new();

            for (index, lane) in before.iter().enumerate() {
                let Some(lane) = lane else { continue };
                let kind = if incoming.contains(&index) { SegmentKind::Into } else { SegmentKind::Through };
                let to = if kind == SegmentKind::Into { column } else { index };
                segments.push(LaneSegment {
                    kind,
                    from: index,
                    to,
                    color: lane.color,
                    dashed: lane.dashed,
                    via: lane_key(&lane.hash),
                });
            }

            for &index in incoming.iter().filter(|&&index| index != column) {
                lanes.slots[index] = None;
            }
            if let Some(first) = entry.parents.first() {
                let color = if node.dashed { lanes.take_color() } else { node.color };
                lanes.slots[column] = Some(Lane { hash: first.clone(), color, dashed: false });
                segments.push(LaneSegment {
                    kind: SegmentKind::Out,
                    from: column,
                    to: column,
                    color: if node.dashed { WIP_COLOR } else { color },
                    dashed: node.dashed,
                    via: lane_key(first),
                });
                for parent in &entry.parents[1..] {
                    let target = match lanes.heading_for(parent) {
                        Some(target) => target,
                        None => {
                            let target = lanes.free_slot();
                            let color = lanes.take_color();
                            lanes.put(Some(Lane { hash: parent.clone(), color, dashed: false }), target);
                            target
                        }
                    };
                    let color = lanes.slots[target].as_ref().map_or(0, |lane| lane.color);
                    segments.push(LaneSegment {
                        kind: SegmentKind::Out,
                        from: column,
                        to: target,
                        color,
                        dashed: false,
                        via: lane_key(parent),
                    });
                }
            } else {
                lanes.slots[column] = None;
            }
            lane_count = lane_count.max(lanes.slots.len()).max(column + 1);
            RowLane { column, color: node.color, merge: entry.parents.len() > 1, segments }
        })
        .collect();
    Layout { rows, lane_count }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(hash: &str, parents: &[&str]) -> LayoutEntry {
        LayoutEntry { hash: hash.into(), parents: parents.iter().map(|p| p.to_string()).collect(), wip: false }
    }

    fn kinds(row: &RowLane) -> Vec<SegmentKind> {
        row.segments.iter().map(|segment| segment.kind).collect()
    }

    #[test]
    fn a_straight_history_stays_in_one_lane() {
        let layout = layout_graph(&[entry("c", &["b"]), entry("b", &["a"]), entry("a", &[])], PALETTE_SIZE);
        assert_eq!(layout.rows.iter().map(|row| row.column).collect::<Vec<_>>(), [0, 0, 0]);
        assert_eq!(layout.lane_count, 1);
        assert_eq!(kinds(&layout.rows[0]), [SegmentKind::Out]);
        assert_eq!(kinds(&layout.rows[1]), [SegmentKind::Into, SegmentKind::Out]);
        assert_eq!(kinds(&layout.rows[2]), [SegmentKind::Into]);
    }

    #[test]
    fn a_merge_opens_a_second_lane_that_converges_on_the_common_ancestor() {
        let entries = [entry("m", &["a", "b"]), entry("a", &["base"]), entry("b", &["base"]), entry("base", &[])];
        let layout = layout_graph(&entries, PALETTE_SIZE);
        assert_eq!(layout.rows.iter().map(|row| row.column).collect::<Vec<_>>(), [0, 0, 1, 0]);
        assert!(layout.rows[0].merge);
        assert_eq!(layout.lane_count, 2);
        let into: Vec<(usize, usize)> =
            layout.rows[3].segments.iter().filter(|s| s.kind == SegmentKind::Into).map(|s| (s.from, s.to)).collect();
        assert_eq!(into, [(0, 0), (1, 0)]);
        assert_ne!(layout.rows[0].color, layout.rows[2].color);
    }

    #[test]
    fn a_free_lane_is_reused_once_every_branch_has_ended() {
        let entries = [
            entry("m", &["a", "b"]),
            entry("b", &["base"]),
            entry("a", &["base"]),
            entry("base", &[]),
            entry("x", &["y"]),
            entry("y", &[]),
        ];
        let layout = layout_graph(&entries, PALETTE_SIZE);
        assert_eq!(layout.rows[4].column, 0);
        assert_eq!(layout.lane_count, 2);
    }

    #[test]
    fn the_uncommitted_row_is_dashed_and_hands_a_real_colour_to_the_commit_below() {
        let wip = LayoutEntry { hash: "wip".into(), parents: vec!["head".into()], wip: true };
        let layout = layout_graph(&[wip, entry("head", &["root"]), entry("root", &[])], PALETTE_SIZE);
        let out = layout.rows[0].segments.iter().find(|s| s.kind == SegmentKind::Out).unwrap();
        assert!(out.dashed);
        assert_eq!(out.color, WIP_COLOR);
        assert_eq!(layout.rows[0].color, WIP_COLOR);
        assert!(layout.rows[1].color >= 0);
        assert_eq!(layout.rows[1].column, 0);
    }

    #[test]
    fn lane_colours_cycle_through_the_palette() {
        let mut entries: Vec<LayoutEntry> = (0..8).map(|n| entry(&format!("t{n}"), &["root"])).collect();
        entries.push(entry("root", &[]));
        let layout = layout_graph(&entries, 6);
        assert!(layout.rows.iter().all(|row| row.color < 6));
        assert_eq!(layout.rows[6].color, 0);
    }

    #[test]
    fn a_lane_stays_open_for_a_parent_that_is_not_in_the_loaded_page() {
        let layout = layout_graph(&[entry("a", &["cut-off"]), entry("b", &[])], PALETTE_SIZE);
        assert_eq!(layout.rows[1].column, 1);
        assert_eq!(kinds(&layout.rows[1]), [SegmentKind::Through]);
    }
}
