//! The lanes and the node of one graph row, drawn with a snapshot. The geometry is `atlas_core::lane_paths`; this turns it into strokes.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use atlas_core::RowLane;
use atlas_core::focus::BranchFocus;
use atlas_core::lane_paths::{LaneGeometry, LanePath, PathCmd, row_paths};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, gsk};

use crate::theme::graph_colors::{self, GraphColors, LANES, rgba};

const LINE_WIDTH: f32 = 2.0;
const NODE_RADIUS: f32 = 4.2;
const MERGE_RADIUS: f32 = 4.6;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct LaneCell {
        pub lane: RefCell<Option<RowLane>>,
        pub lane_count: Cell<usize>,
        pub wip: Cell<bool>,
        // A run or a heading draws its lanes and no node.
        pub bare: Cell<bool>,
        // The lane keys of the branch kept in focus (the lanes leading elsewhere fade), and whether this row's own node fades.
        pub focus: RefCell<Option<Rc<BranchFocus>>>,
        pub faded: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LaneCell {
        const NAME: &'static str = "AtlasLaneCell";
        type Type = super::LaneCell;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for LaneCell {}

    impl WidgetImpl for LaneCell {
        fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            let geometry = LaneGeometry::default();
            let size = if orientation == gtk::Orientation::Horizontal {
                geometry.width(self.lane_count.get())
            } else {
                geometry.row_height
            };
            let size = size.ceil() as i32;
            (size, size, -1, -1)
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let lane = self.lane.borrow();
            let Some(lane) = lane.as_ref() else { return };
            let focus = self.focus.borrow();
            draw(
                snapshot,
                lane,
                self.wip.get(),
                self.bare.get(),
                focus.as_deref().map(|focus| &focus.lanes),
                self.faded.get(),
                &graph_colors::current(),
            );
        }
    }
}

glib::wrapper! {
    pub struct LaneCell(ObjectSubclass<imp::LaneCell>) @extends gtk::Widget, @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl LaneCell {
    pub fn new() -> Self {
        let cell: Self = glib::Object::new();
        graph_colors::track(&cell);
        cell
    }

    /// None for no focus. `faded` is for a row whose commit is not in the branch.
    pub fn set_focus(&self, focus: Option<Rc<BranchFocus>>, faded: bool) {
        let imp = self.imp();
        let same = match (&*imp.focus.borrow(), &focus) {
            (None, None) => true,
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        };
        if !same || imp.faded.get() != faded {
            imp.focus.replace(focus);
            imp.faded.set(faded);
            self.queue_draw();
        }
    }

    pub fn set(&self, lane: &RowLane, lane_count: usize, wip: bool) {
        self.show(lane, lane_count, wip, false);
    }

    /// The lanes of a folded run or a heading: no node.
    pub fn set_bare(&self, lane: &RowLane, lane_count: usize) {
        self.show(lane, lane_count, false, true);
    }

    fn show(&self, lane: &RowLane, lane_count: usize, wip: bool, bare: bool) {
        let imp = self.imp();
        let resize = imp.lane_count.replace(lane_count) != lane_count;
        imp.wip.set(wip);
        imp.bare.set(bare);
        imp.lane.replace(Some(lane.clone()));
        if resize {
            self.queue_resize();
        }
        self.queue_draw();
    }
}

fn build(cmds: &[PathCmd]) -> gsk::Path {
    let builder = gsk::PathBuilder::new();
    for cmd in cmds {
        match *cmd {
            PathCmd::Move(x, y) => builder.move_to(x, y),
            PathCmd::Line(x, y) => builder.line_to(x, y),
            PathCmd::Cubic(a, b, c, d, e, f) => builder.cubic_to(a, b, c, d, e, f),
        }
    }
    builder.to_path()
}

fn circle(x: f32, y: f32, radius: f32) -> gsk::Path {
    let builder = gsk::PathBuilder::new();
    builder.add_circle(&graphene::Point::new(x, y), radius);
    builder.to_path()
}

fn stroke(width: f32, dash: &[f32]) -> gsk::Stroke {
    let stroke = gsk::Stroke::new(width);
    stroke.set_line_cap(gsk::LineCap::Round);
    if !dash.is_empty() {
        stroke.set_dash(dash);
    }
    stroke
}

// A lane colour by index; the uncommitted row's lane (a negative index) is the foreground, faded.
fn lane_color(colors: &GraphColors, index: i32, alpha: f32) -> gtk::gdk::RGBA {
    match usize::try_from(index) {
        Ok(index) => rgba(colors.lanes[index % LANES], alpha),
        Err(_) => rgba(colors.foreground, 0.35 * alpha),
    }
}

fn draw(
    snapshot: &gtk::Snapshot,
    lane: &RowLane,
    wip: bool,
    bare: bool,
    focus: Option<&HashSet<String>>,
    faded: bool,
    colors: &GraphColors,
) {
    let geometry = LaneGeometry::default();
    for LanePath { cmds, color, dashed, lit } in row_paths(&geometry, lane, focus) {
        let dash: &[f32] = if dashed { &[3.0, 3.0] } else { &[] };
        let alpha = if focus.is_some() && !lit { 0.22 } else { 1.0 };
        snapshot.append_stroke(&build(&cmds), &stroke(LINE_WIDTH, dash), &lane_color(colors, color, alpha));
    }
    if bare {
        return;
    }
    let node_alpha = if faded { 0.32 } else { 1.0 };
    let (x, y) = (geometry.lane_x(lane.column), geometry.mid());
    let background = rgba(colors.background, 1.0);
    if wip {
        snapshot.append_fill(&circle(x, y, NODE_RADIUS), gsk::FillRule::Winding, &background);
        snapshot.append_stroke(
            &circle(x, y, NODE_RADIUS),
            &stroke(LINE_WIDTH, &[2.4, 2.0]),
            &rgba(colors.foreground, 0.5 * node_alpha),
        );
    } else if lane.merge {
        snapshot.append_fill(&circle(x, y, MERGE_RADIUS), gsk::FillRule::Winding, &background);
        snapshot.append_stroke(
            &circle(x, y, MERGE_RADIUS),
            &stroke(2.2, &[]),
            &lane_color(colors, lane.color, node_alpha),
        );
    } else {
        snapshot.append_fill(
            &circle(x, y, NODE_RADIUS),
            gsk::FillRule::Winding,
            &lane_color(colors, lane.color, node_alpha),
        );
    }
}
