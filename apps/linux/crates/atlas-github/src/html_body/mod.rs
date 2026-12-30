//! A GitHub `bodyHTML` as blocks, ready for widgets. GitHub cleans the HTML before it sends it; this reads what is left (headings, lists, tables,
//! code, quotes, task lists, details, links, images) and drops the rest. Nothing here loads anything or opens anything.

mod build;
mod dom;
mod model;
#[cfg(test)]
mod tests;
mod text;

pub use model::{Align, Block, Body, Cell, Inline, Item, Table};

/// A body longer than this is read up to here, so that one huge comment cannot hold the window.
pub const MAX_INPUT: usize = 512 * 1024;

/// More tags than this open at once and the rest is left out: the parser's time grows with the square of the depth, and no real comment is that deep.
pub const MAX_NEST: usize = 256;

const VOID: [&str; 14] =
    ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"];

/// Where the open tags first pass [`MAX_NEST`], found by a scan that keeps a stack of names and, as the parser does, closes down to the last tag of the
/// same name. An end tag with no match closes nothing, so stray ones cannot hide how deep the rest goes.
fn nesting_cut(html: &str) -> Option<usize> {
    let bytes = html.as_bytes();
    let mut open: Vec<&str> = Vec::new();
    let mut from = 0;
    while let Some(offset) = bytes[from..].iter().position(|byte| *byte == b'<') {
        let at = from + offset;
        from = at + 1;
        let closing = bytes.get(from) == Some(&b'/');
        let start = from + usize::from(closing);
        let length = bytes[start..].iter().take_while(|byte| byte.is_ascii_alphanumeric() || **byte == b'-').count();
        if length == 0 || !bytes[start].is_ascii_alphabetic() {
            continue;
        }
        let name = &html[start..start + length];
        if closing {
            if let Some(index) = open.iter().rposition(|open| open.eq_ignore_ascii_case(name)) {
                open.truncate(index);
            }
        } else if !VOID.iter().any(|void| void.eq_ignore_ascii_case(name)) {
            open.push(name);
            if open.len() > MAX_NEST {
                return Some(at);
            }
        }
    }
    None
}

pub fn parse_body(html: &str) -> Body {
    let mut end = html.len().min(MAX_INPUT);
    while !html.is_char_boundary(end) {
        end -= 1;
    }
    let mut cut = end < html.len();
    if let Some(deep) = nesting_cut(&html[..end]) {
        end = deep;
        cut = true;
    }
    Body { blocks: build::blocks(&dom::parse(&html[..end])), cut }
}

/// Where a link may be opened, as the window opens links: an https address as it is, a path on GitHub with `web_base` put in front, nothing else.
pub fn safe_href(href: &str, web_base: &str) -> Option<String> {
    let href = href.trim();
    if href.is_empty() || href.chars().any(char::is_control) {
        return None;
    }
    if href.get(..8).is_some_and(|start| start.eq_ignore_ascii_case("https://")) {
        return Some(href.to_string());
    }
    (href.starts_with('/') && !href.starts_with("//")).then(|| format!("{}{href}", web_base.trim_end_matches('/')))
}
