//! The parsed tree as blocks. Block content is gathered into paragraphs; anything inside an inline run is flattened to inline runs.

use atlas_core::text::tl;

use super::dom::{Id, Kind, Tree};
use super::model::{Align, Block, Cell, Inline, Item, Table};
use super::text::tidy;

/// Nesting deeper than this is shown as its plain text, so that a hostile body cannot overflow the stack.
const MAX_DEPTH: usize = 48;

pub fn blocks(tree: &Tree) -> Vec<Block> {
    blocks_in(tree, Tree::ROOT, 0)
}

/// Elements whose content is never shown. Task boxes are read from the list item, so an `input` shows nothing.
fn skipped(tag: &str) -> bool {
    matches!(
        tag,
        "script"
            | "style"
            | "svg"
            | "math"
            | "iframe"
            | "object"
            | "embed"
            | "form"
            | "button"
            | "select"
            | "textarea"
            | "canvas"
            | "template"
            | "head"
            | "title"
            | "link"
            | "meta"
            | "noscript"
            | "input"
            | "source"
            | "track"
            | "wbr"
    )
}

fn is_block(tag: &str) -> bool {
    matches!(
        tag,
        "p" | "div"
            | "section"
            | "article"
            | "aside"
            | "nav"
            | "header"
            | "footer"
            | "main"
            | "figure"
            | "figcaption"
            | "center"
            | "address"
            | "fieldset"
            | "dl"
            | "dt"
            | "dd"
            | "ul"
            | "ol"
            | "li"
            | "blockquote"
            | "pre"
            | "hr"
            | "table"
            | "thead"
            | "tbody"
            | "tfoot"
            | "tr"
            | "td"
            | "th"
            | "caption"
            | "details"
            | "summary"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "body"
            | "html"
    )
}

#[derive(Default)]
struct Flow {
    blocks: Vec<Block>,
    inlines: Vec<Inline>,
}

impl Flow {
    fn flush(&mut self) {
        let inlines = tidy(std::mem::take(&mut self.inlines));
        if !inlines.is_empty() {
            self.blocks.push(Block::Paragraph(inlines));
        }
    }

    fn finish(mut self) -> Vec<Block> {
        self.flush();
        self.blocks
    }
}

fn blocks_in(tree: &Tree, id: Id, depth: usize) -> Vec<Block> {
    let mut flow = Flow::default();
    for &child in tree.children(id) {
        node(tree, child, depth, &mut flow, None);
    }
    flow.finish()
}

fn blocks_of(tree: &Tree, id: Id, depth: usize) -> Vec<Block> {
    let mut flow = Flow::default();
    node(tree, id, depth, &mut flow, None);
    flow.finish()
}

fn classes(tree: &Tree, id: Id) -> impl Iterator<Item = &str> {
    tree.attr(id, "class").unwrap_or_default().split_ascii_whitespace()
}

fn language(name: &str) -> Option<String> {
    let clean: String =
        name.chars().filter(|ch| ch.is_alphanumeric() || matches!(ch, '-' | '+' | '#' | '.' | '_')).collect();
    (!clean.is_empty()).then_some(clean)
}

/// GitHub marks a highlighted block on its `div`: `highlight-source-rust`.
fn highlight(tree: &Tree, id: Id) -> Option<String> {
    classes(tree, id).find_map(|class| {
        class.strip_prefix("highlight-source-").or_else(|| class.strip_prefix("highlight-text-")).and_then(language)
    })
}

fn code_language(tree: &Tree, pre: Id) -> Option<String> {
    tree.attr(pre, "lang").and_then(language).or_else(|| {
        let code = tree.children(pre).iter().copied().find(|&child| tree.tag(child) == Some("code"))?;
        classes(tree, code).find_map(|class| {
            class.strip_prefix("language-").or_else(|| class.strip_prefix("lang-")).and_then(language)
        })
    })
}

fn text_of(tree: &Tree, id: Id, line_break: &str) -> String {
    let mut out = String::new();
    let mut stack = vec![id];
    while let Some(current) = stack.pop() {
        match tree.kind(current) {
            Kind::Text(text) => out.push_str(text),
            Kind::Element { .. } => match tree.tag(current) {
                Some(tag) if skipped(tag) => {}
                Some("br") => out.push_str(line_break),
                _ => stack.extend(tree.children(current).iter().rev()),
            },
            _ => {}
        }
    }
    out
}

fn pre_text(tree: &Tree, id: Id) -> String {
    let mut text = text_of(tree, id, "\n");
    if text.ends_with('\n') {
        text.pop();
    }
    text
}

fn node(tree: &Tree, id: Id, depth: usize, flow: &mut Flow, hint: Option<&str>) {
    match tree.kind(id) {
        Kind::Text(text) => flow.inlines.push(Inline::Text(text.clone())),
        Kind::Element { .. } => element(tree, id, depth, flow, hint),
        _ => {}
    }
}

fn element(tree: &Tree, id: Id, depth: usize, flow: &mut Flow, hint: Option<&str>) {
    let Some(tag) = tree.tag(id) else { return };
    if skipped(tag) {
        return;
    }
    if depth > MAX_DEPTH {
        flow.flush();
        flow.inlines.push(Inline::Text(text_of(tree, id, " ")));
        flow.flush();
        return;
    }
    match tag {
        "p" => {
            flow.flush();
            let inlines = tidy(inlines_of(tree, id, depth + 1));
            if !inlines.is_empty() {
                flow.blocks.push(Block::Paragraph(inlines));
            }
        }
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            flow.flush();
            let inlines = tidy(inlines_of(tree, id, depth + 1));
            if !inlines.is_empty() {
                flow.blocks.push(Block::Heading { level: tag.as_bytes()[1] - b'0', inlines });
            }
        }
        "pre" => {
            flow.flush();
            flow.blocks.push(Block::Code {
                lang: code_language(tree, id).or_else(|| hint.map(str::to_string)).unwrap_or_default(),
                text: pre_text(tree, id),
            });
        }
        "blockquote" => {
            flow.flush();
            let inner = blocks_in(tree, id, depth + 1);
            if !inner.is_empty() {
                flow.blocks.push(Block::Quote(inner));
            }
        }
        "ul" | "ol" => {
            flow.flush();
            flow.blocks.push(list(tree, id, depth + 1));
        }
        "hr" => {
            flow.flush();
            flow.blocks.push(Block::Rule);
        }
        "table" => {
            flow.flush();
            if let Some(table) = table(tree, id, depth + 1) {
                flow.blocks.push(Block::Table(table));
            }
        }
        "details" => {
            flow.flush();
            flow.blocks.push(details(tree, id, depth + 1));
        }
        "br" => flow.inlines.push(Inline::LineBreak),
        _ if is_block(tag) => {
            flow.flush();
            let found = highlight(tree, id);
            let hint = found.as_deref().or(hint);
            for &child in tree.children(id) {
                node(tree, child, depth + 1, flow, hint);
            }
            flow.flush();
        }
        _ => inline_element(tree, id, depth, &mut flow.inlines),
    }
}

fn find_checkbox(tree: &Tree, item: Id) -> Option<bool> {
    let mut stack: Vec<Id> = tree.children(item).iter().rev().copied().collect();
    while let Some(id) = stack.pop() {
        match tree.tag(id) {
            Some("input") if tree.attr(id, "type").is_some_and(|kind| kind.eq_ignore_ascii_case("checkbox")) => {
                return Some(tree.attr(id, "checked").is_some());
            }
            Some("ul" | "ol" | "li" | "table" | "pre") | None => {}
            Some(_) => stack.extend(tree.children(id).iter().rev()),
        }
    }
    None
}

fn list(tree: &Tree, id: Id, depth: usize) -> Block {
    let start = (tree.tag(id) == Some("ol"))
        .then(|| tree.attr(id, "start").and_then(|value| value.trim().parse().ok()).unwrap_or(1));
    let mut items = Vec::new();
    for &child in tree.children(id) {
        match (tree.tag(child), tree.kind(child)) {
            (Some("li"), _) => {
                items.push(Item { task: find_checkbox(tree, child), blocks: blocks_in(tree, child, depth + 1) })
            }
            (Some(_), _) => {
                let blocks = blocks_of(tree, child, depth + 1);
                if !blocks.is_empty() {
                    items.push(Item { task: None, blocks });
                }
            }
            (None, Kind::Text(text)) if !text.trim().is_empty() => {
                items.push(Item { task: None, blocks: vec![Block::Paragraph(tidy(vec![Inline::Text(text.clone())]))] })
            }
            _ => {}
        }
    }
    Block::List { start, items }
}

fn details(tree: &Tree, id: Id, depth: usize) -> Block {
    let mut summary = None;
    let mut flow = Flow::default();
    for &child in tree.children(id) {
        if summary.is_none() && tree.tag(child) == Some("summary") {
            summary = Some(tidy(inlines_of(tree, child, depth + 1)));
        } else {
            node(tree, child, depth + 1, &mut flow, None);
        }
    }
    let summary = summary.filter(|inlines| !inlines.is_empty()).unwrap_or_else(|| vec![Inline::Text(tl("Details"))]);
    Block::Details { summary, open: tree.attr(id, "open").is_some(), blocks: flow.finish() }
}

fn table(tree: &Tree, id: Id, depth: usize) -> Option<Table> {
    let mut found: Vec<(Id, bool)> = Vec::new();
    let mut stack: Vec<(Id, bool)> = tree.children(id).iter().rev().map(|&child| (child, false)).collect();
    while let Some((current, in_head)) = stack.pop() {
        match tree.tag(current) {
            Some("tr") => found.push((current, in_head)),
            Some("table") | None => {}
            Some(tag) => {
                let head = in_head || tag == "thead";
                stack.extend(tree.children(current).iter().rev().map(|&child| (child, head)));
            }
        }
    }
    let cells = |row: Id| -> Vec<(bool, Cell)> {
        tree.children(row)
            .iter()
            .filter_map(|&cell| {
                let tag = tree.tag(cell).filter(|tag| matches!(*tag, "td" | "th"))?;
                let align = match tree.attr(cell, "align").map(str::to_ascii_lowercase).as_deref() {
                    Some("center") => Align::Center,
                    Some("right" | "end") => Align::End,
                    _ => Align::Start,
                };
                Some((tag == "th", Cell { inlines: tidy(inlines_of(tree, cell, depth + 1)), align }))
            })
            .collect()
    };
    let mut header = Vec::new();
    let mut rows = Vec::new();
    for (index, (row, in_head)) in found.into_iter().enumerate() {
        let row_cells = cells(row);
        if row_cells.is_empty() {
            continue;
        }
        if index == 0 && header.is_empty() && (in_head || row_cells.iter().all(|(heading, _)| *heading)) {
            header = row_cells.into_iter().map(|(_, cell)| cell).collect();
        } else {
            rows.push(row_cells.into_iter().map(|(_, cell)| cell).collect());
        }
    }
    (!header.is_empty() || !rows.is_empty()).then_some(Table { header, rows })
}

fn inlines_of(tree: &Tree, id: Id, depth: usize) -> Vec<Inline> {
    let mut out = Vec::new();
    for &child in tree.children(id) {
        match tree.kind(child) {
            Kind::Text(text) => out.push(Inline::Text(text.clone())),
            Kind::Element { .. } => inline_element(tree, child, depth, &mut out),
            _ => {}
        }
    }
    out
}

fn break_line(out: &mut Vec<Inline>) {
    if !out.is_empty() && out.last() != Some(&Inline::LineBreak) {
        out.push(Inline::LineBreak);
    }
}

fn media_source(tree: &Tree, id: Id) -> Option<String> {
    let direct = tree.attr(id, "src").filter(|src| !src.is_empty());
    let nested = || {
        tree.children(id).iter().find_map(|&child| {
            (tree.tag(child) == Some("source")).then(|| tree.attr(child, "src")).flatten().filter(|src| !src.is_empty())
        })
    };
    direct.or_else(nested).map(str::to_string)
}

fn inline_element(tree: &Tree, id: Id, depth: usize, out: &mut Vec<Inline>) {
    let Some(tag) = tree.tag(id) else { return };
    if skipped(tag) {
        return;
    }
    if depth > MAX_DEPTH {
        out.push(Inline::Text(text_of(tree, id, " ")));
        return;
    }
    match tag {
        "br" => out.push(Inline::LineBreak),
        "img" => {
            let src = tree.attr(id, "src").unwrap_or_default();
            let alt = tree.attr(id, "alt").unwrap_or_default();
            if !src.is_empty() {
                out.push(Inline::Image { src: src.to_string(), alt: alt.to_string() });
            } else if !alt.is_empty() {
                out.push(Inline::Text(alt.to_string()));
            }
        }
        "a" => {
            if classes(tree, id).any(|class| class == "anchor") {
                return;
            }
            let children = inlines_of(tree, id, depth + 1);
            match tree.attr(id, "href").filter(|href| !href.is_empty()) {
                Some(href) => out.push(Inline::Link { href: href.to_string(), children }),
                None => out.extend(children),
            }
        }
        "strong" | "b" => out.push(Inline::Strong(inlines_of(tree, id, depth + 1))),
        "em" | "i" | "cite" | "var" | "dfn" => out.push(Inline::Emphasis(inlines_of(tree, id, depth + 1))),
        "del" | "s" | "strike" => out.push(Inline::Strike(inlines_of(tree, id, depth + 1))),
        "code" | "tt" | "samp" | "kbd" => out.push(Inline::Code(text_of(tree, id, " "))),
        "pre" => out.push(Inline::Code(pre_text(tree, id))),
        "video" | "audio" => {
            if let Some(href) = media_source(tree, id) {
                out.push(Inline::Link { href, children: vec![Inline::Text(tag.to_string())] });
            }
        }
        _ if is_block(tag) => {
            break_line(out);
            for &child in tree.children(id) {
                match tree.kind(child) {
                    Kind::Text(text) => out.push(Inline::Text(text.clone())),
                    Kind::Element { .. } => inline_element(tree, child, depth + 1, out),
                    _ => {}
                }
            }
            break_line(out);
        }
        _ => out.extend(inlines_of(tree, id, depth + 1)),
    }
}
