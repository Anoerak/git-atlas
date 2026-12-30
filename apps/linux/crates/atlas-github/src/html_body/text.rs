//! White space as a browser treats it outside `pre`: a run is one space, and none is left at the start or the end of a block.

use super::model::Inline;

pub fn tidy(items: Vec<Inline>) -> Vec<Inline> {
    let mut after_space = true;
    let mut out = collapse(items, &mut after_space);
    while out.first() == Some(&Inline::LineBreak) {
        out.remove(0);
    }
    trim_end(&mut out);
    while out.last() == Some(&Inline::LineBreak) {
        out.pop();
        trim_end(&mut out);
    }
    out
}

fn squeeze(text: &str, after_space: &mut bool) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if ch.is_ascii_whitespace() {
            if !*after_space {
                out.push(' ');
            }
            *after_space = true;
        } else {
            out.push(ch);
            *after_space = false;
        }
    }
    out
}

fn collapse(items: Vec<Inline>, after_space: &mut bool) -> Vec<Inline> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Inline::Text(text) => {
                let text = squeeze(&text, after_space);
                match out.last_mut() {
                    Some(Inline::Text(before)) => before.push_str(&text),
                    _ if text.is_empty() => {}
                    _ => out.push(Inline::Text(text)),
                }
            }
            Inline::Code(text) => {
                let text = squeeze(&text, after_space);
                if !text.is_empty() {
                    out.push(Inline::Code(text));
                }
            }
            Inline::Strong(children) => keep(&mut out, collapse(children, after_space), Inline::Strong),
            Inline::Emphasis(children) => keep(&mut out, collapse(children, after_space), Inline::Emphasis),
            Inline::Strike(children) => keep(&mut out, collapse(children, after_space), Inline::Strike),
            Inline::Link { href, children } => {
                keep(&mut out, collapse(children, after_space), |children| Inline::Link { href, children })
            }
            Inline::Image { .. } => {
                out.push(item);
                *after_space = false;
            }
            Inline::LineBreak => {
                trim_end(&mut out);
                out.push(Inline::LineBreak);
                *after_space = true;
            }
        }
    }
    out
}

fn keep(out: &mut Vec<Inline>, children: Vec<Inline>, wrap: impl FnOnce(Vec<Inline>) -> Inline) {
    if !children.is_empty() {
        out.push(wrap(children));
    }
}

fn trim_end(items: &mut Vec<Inline>) {
    while let Some(last) = items.last_mut() {
        let empty = match last {
            Inline::Text(text) | Inline::Code(text) => {
                text.truncate(text.trim_end_matches(' ').len());
                text.is_empty()
            }
            Inline::Strong(children)
            | Inline::Emphasis(children)
            | Inline::Strike(children)
            | Inline::Link { children, .. } => {
                trim_end(children);
                children.is_empty()
            }
            _ => false,
        };
        if !empty {
            break;
        }
        items.pop();
    }
}
