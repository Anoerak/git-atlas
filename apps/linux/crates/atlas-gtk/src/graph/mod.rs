//! The graph table: a header and a list of rows, each with its lanes drawn.

mod commit_menu;
mod lane_cell;
mod page;
mod row_view;
mod table;
mod view_menu;

pub use page::GraphPage;
pub use table::GraphTable;

use std::cell::RefCell;
use std::rc::Rc;

use atlas_core::{GraphRow, RowLane};

// The widest a table grows: past this it stays centred, so a wide window does not pull the columns apart.
pub const MAX_WIDTH: i32 = 1100;

// Column widths shared by the header and the rows, from the macOS window.
const AUTHOR_WIDTH: i32 = 74;
const HASH_WIDTH: i32 = 56;
const DATE_WIDTH: i32 = 76;
const AVATAR_SIZE: i32 = 18;
const ROW_HEIGHT: i32 = 28;

/// A row as the list holds it. The lane count is part of it because it sets the width of every lane cell.
#[derive(Clone, PartialEq, Eq)]
struct Item {
    row: GraphRow,
    lane_count: usize,
    // Set aside with a note: a small pin shows before the badges.
    pinned: bool,
}

/// A run of plain commits folded into one line: the lane goes straight through it, and a press opens it.
#[derive(Clone, PartialEq, Eq)]
struct RunItem {
    /// The hash of its newest commit, which names the run.
    id: String,
    hashes: Vec<String>,
    newest_time: i64,
    lane: RowLane,
    lane_count: usize,
}

/// A heading between rows, with the number of commits under it. The lanes go on through it.
#[derive(Clone, PartialEq, Eq)]
struct SepItem {
    label: String,
    count: usize,
    lane: RowLane,
    lane_count: usize,
}

/// What the list holds: the commits, the runs folded and the headings between them, and last the button that reads more of them.
#[derive(Clone, PartialEq, Eq)]
enum Entry {
    Row(Box<Item>),
    Run(Box<RunItem>),
    Sep(Box<SepItem>),
    More,
}

/// A handler that the window's controller sets after the table is built.
#[derive(Clone, Default)]
pub struct Handler(Rc<RefCell<Option<Callback>>>);

type Callback = Box<dyn Fn()>;

impl Handler {
    pub fn set(&self, f: impl Fn() + 'static) {
        *self.0.borrow_mut() = Some(Box::new(f));
    }

    pub fn call(&self) {
        if let Some(f) = self.0.borrow().as_ref() {
            f();
        }
    }
}
