//! The blocks of one GitHub text as widgets: labels for the runs, a box for each quote and list item, a grid for a table, a scroller for code.
//! A text of many blocks is cut after [`MAX_BLOCKS`], so that one huge comment cannot make the panel slow to open.

use std::cell::Cell;

use atlas_github::html_body::{Align, Block, Body, Inline, Item, Table};
use gtk::prelude::*;
use gtk::{glib, pango};

use super::markup;
use crate::i18n::tr_f;

const MAX_BLOCKS: usize = 400;
const MAX_CODE_LINES: usize = 300;
const MAX_CODE_CHARS: usize = 20_000;
const MAX_TABLE_CELLS: usize = 600;
fn cut() -> String {
    tr_f!("The rest of this text is on {service}.", service = atlas_github::hosts::service())
}

struct Env<'a> {
    web_base: &'a str,
    left: Cell<usize>,
}

impl Env<'_> {
    fn take(&self) -> bool {
        let left = self.left.get();
        self.left.set(left.saturating_sub(1));
        left > 0
    }
}

fn dim(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).wrap(true).css_classes(["convo-dim"]).build()
}

/// A label for runs of text. Pango is asked first whether it takes the markup, and the plain text is shown if it does not.
pub fn text_label(inlines: &[Inline], web_base: &str, selectable: bool, classes: &[&str]) -> gtk::Label {
    let markup = markup::markup(inlines, web_base);
    let label = gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(pango::WrapMode::WordChar)
        .selectable(selectable)
        .hexpand(true)
        .css_classes(classes)
        .build();
    if markup::takes(&markup) {
        label.set_markup(&markup);
    } else {
        label.set_text(&markup::plain(inlines));
    }
    // A selectable label that can take the focus keeps it against Shift+Tab, which cuts the buttons above it off from the keyboard.
    label.set_can_focus(false);
    label.connect_activate_link(|_, uri| {
        crate::github::open_uri(uri);
        glib::Propagation::Stop
    });
    label
}

/// A text of GitHub as widgets, or `empty` in the dim style when it has none.
pub fn build(body: &Body, web_base: &str, empty: &str) -> gtk::Widget {
    if body.blocks.is_empty() && !body.cut {
        let note = dim(empty);
        note.add_css_class("convo-body");
        return note.upcast();
    }
    let env = Env { web_base, left: Cell::new(MAX_BLOCKS) };
    let column = blocks(&body.blocks, &env);
    column.add_css_class("convo-body");
    if body.cut {
        column.append(&dim(&cut()));
    }
    column.upcast()
}

fn blocks(list: &[Block], env: &Env) -> gtk::Box {
    let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).build();
    for block in list {
        if !env.take() {
            column.append(&dim(&cut()));
            break;
        }
        column.append(&one(block, env));
    }
    column
}

fn one(block: &Block, env: &Env) -> gtk::Widget {
    match block {
        Block::Paragraph(inlines) => text_label(inlines, env.web_base, true, &["convo-text"]).upcast(),
        Block::Heading { level, inlines } => heading(*level, inlines, env),
        Block::Code { lang, text } => code(lang, text),
        Block::Quote(inner) => {
            let quote = blocks(inner, env);
            quote.add_css_class("convo-quote");
            quote.upcast()
        }
        Block::List { start, items } => list(*start, items, env),
        Block::Rule => gtk::Separator::new(gtk::Orientation::Horizontal).upcast(),
        Block::Table(table) => grid(table, env),
        Block::Details { summary, open, blocks: inner } => {
            let expander = gtk::Expander::builder()
                .expanded(*open)
                .label_widget(&text_label(summary, env.web_base, false, &["convo-text", "convo-summary"]))
                .build();
            expander.set_child(Some(&blocks(inner, env)));
            expander.upcast()
        }
    }
}

fn heading(level: u8, inlines: &[Inline], env: &Env) -> gtk::Widget {
    let size = match level {
        1 => "xx-large",
        2 => "x-large",
        3 => "large",
        _ => "medium",
    };
    let markup = format!("<span size=\"{size}\" weight=\"bold\">{}</span>", markup::markup(inlines, env.web_base));
    let label = text_label(inlines, env.web_base, true, &["convo-heading"]);
    if markup::takes(&markup) {
        label.set_markup(&markup);
    }
    label.upcast()
}

/// A child that scrolls sideways when it is wider than the room, and takes the height it needs.
pub fn sideways(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .child(child)
        .build()
}

fn code(lang: &str, text: &str) -> gtk::Widget {
    let mut shown: String = text.lines().take(MAX_CODE_LINES).collect::<Vec<_>>().join("\n");
    let mut more = text.lines().count().saturating_sub(MAX_CODE_LINES);
    if let Some((end, _)) = shown.char_indices().nth(MAX_CODE_CHARS) {
        shown.truncate(end);
        more = more.max(1);
    }
    if more > 0 {
        shown.push_str(&tr_f!("\n… the rest of this code is on {service}", service = atlas_github::hosts::service()));
    }
    let label = gtk::Label::builder()
        .label(&shown)
        .selectable(true)
        .can_focus(false)
        .xalign(0.0)
        .css_classes(["convo-code-text"])
        .build();
    let scroller = sideways(&label);
    scroller.add_css_class("convo-code");
    if !lang.is_empty() {
        scroller.set_tooltip_text(Some(lang));
    }
    scroller.upcast()
}

fn list(start: Option<u32>, items: &[Item], env: &Env) -> gtk::Widget {
    let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).build();
    for (index, item) in items.iter().enumerate() {
        if !env.take() {
            column.append(&dim(&cut()));
            break;
        }
        let marker: gtk::Widget = match (item.task, start) {
            (Some(done), _) => gtk::CheckButton::builder()
                .active(done)
                .sensitive(false)
                .valign(gtk::Align::Start)
                .css_classes(["convo-task"])
                .build()
                .upcast(),
            (None, Some(first)) => gtk::Label::builder()
                .label(format!("{}.", first as usize + index))
                .xalign(1.0)
                .width_chars(3)
                .valign(gtk::Align::Start)
                .css_classes(["convo-marker"])
                .build()
                .upcast(),
            (None, None) => gtk::Label::builder()
                .label("•")
                .xalign(1.0)
                .width_chars(2)
                .valign(gtk::Align::Start)
                .css_classes(["convo-marker"])
                .build()
                .upcast(),
        };
        let content = blocks(&item.blocks, env);
        content.set_spacing(4);
        content.set_hexpand(true);
        let row = gtk::Box::builder().spacing(6).build();
        row.append(&marker);
        row.append(&content);
        column.append(&row);
    }
    column.upcast()
}

fn grid(table: &Table, env: &Env) -> gtk::Widget {
    let grid = gtk::Grid::builder().hexpand(true).css_classes(["convo-table"]).build();
    let mut cells = 0;
    let mut place = |row: i32, line: &[atlas_github::html_body::Cell], head: bool| {
        for (column, cell) in line.iter().enumerate() {
            cells += 1;
            if cells > MAX_TABLE_CELLS {
                return false;
            }
            let label = text_label(&cell.inlines, env.web_base, true, &["convo-cell-text"]);
            label.set_xalign(match cell.align {
                Align::Start => 0.0,
                Align::Center => 0.5,
                Align::End => 1.0,
            });
            let frame = gtk::Box::builder().hexpand(true).css_classes(["convo-cell"]).build();
            if head {
                frame.add_css_class("convo-cell-head");
            }
            frame.append(&label);
            grid.attach(&frame, column as i32, row, 1, 1);
        }
        true
    };
    let mut row = 0;
    let mut complete = true;
    if !table.header.is_empty() {
        complete = place(row, &table.header, true);
        row += 1;
    }
    for line in &table.rows {
        if !complete || !place(row, line, false) {
            complete = false;
            break;
        }
        row += 1;
    }
    let outer = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).build();
    outer.append(&sideways(&grid));
    if !complete {
        outer.append(&dim(&cut()));
    }
    outer.upcast()
}
