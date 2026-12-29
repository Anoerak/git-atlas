//! What a GitHub `bodyHTML` becomes before any widget is made: blocks of inline runs, in the order the page shows them.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Code(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Strike(Vec<Inline>),
    /// `href` is as GitHub wrote it; [`super::safe_href`] says whether and where it may be opened.
    Link {
        href: String,
        children: Vec<Inline>,
    },
    /// Never loaded here: the window shows `alt` and offers `src` as a link.
    Image {
        src: String,
        alt: String,
    },
    LineBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub inlines: Vec<Inline>,
    pub align: Align,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// Empty when the table has no header row.
    pub header: Vec<Cell>,
    pub rows: Vec<Vec<Cell>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// `Some(checked)` for a task list item.
    pub task: Option<bool>,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Code {
        lang: String,
        text: String,
    },
    Quote(Vec<Block>),
    /// `start` is the first number of a numbered list, `None` for bullets.
    List {
        start: Option<u32>,
        items: Vec<Item>,
    },
    Rule,
    Table(Table),
    Details {
        summary: Vec<Inline>,
        open: bool,
        blocks: Vec<Block>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {
    pub blocks: Vec<Block>,
    /// The text was longer than [`super::MAX_INPUT`] and its end was left out.
    pub cut: bool,
}
