//! Port of git-message.swift: what a person would have seen in a terminal, and the one line that says what went wrong.

const TAIL_LINES: usize = 6;
const LONG_OUTPUT: usize = 10;
use crate::git_prefixes::{REASONS, WARNINGS};

const NOISE: [&str; 4] = ["hint: ", "remote: ", "From ", "To "];

fn is_noise(line: &str) -> bool {
    NOISE.iter().chain(WARNINGS).any(|prefix| line.starts_with(prefix))
}

fn is_reason(line: &str) -> bool {
    REASONS.iter().any(|prefix| line.starts_with(prefix))
}

// A line with a letter or a digit says something; a box border or a rule does not.
fn says_something(line: &str) -> bool {
    line.chars().any(char::is_alphanumeric)
}

fn blank(line: &str) -> bool {
    line.trim().is_empty()
}

// ESC [ params intermediates final, ESC ] text (BEL or ESC \), or ESC and one character from @ to _. Anything else keeps its ESC.
fn escape_len(rest: &[char]) -> Option<usize> {
    let next = *rest.get(1)?;
    let body = &rest[2..];
    let found = match next {
        '[' => {
            let params = body.iter().take_while(|c| ('0'..='?').contains(c)).count();
            let inter = body[params..].iter().take_while(|c| (' '..='/').contains(c)).count();
            body.get(params + inter).filter(|c| ('@'..='~').contains(c)).map(|_| params + inter + 1)
        }
        ']' => {
            let text = body.iter().take_while(|&&c| c != '\u{7}' && c != '\u{1b}').count();
            match (body.get(text), body.get(text + 1)) {
                (Some('\u{7}'), _) => Some(text + 1),
                (Some('\u{1b}'), Some('\\')) => Some(text + 2),
                _ => None,
            }
        }
        _ => None,
    };
    found.map(|len| len + 2).or_else(|| ('@'..='_').contains(&next).then_some(2))
}

fn strip_escapes(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        match (chars[i] == '\u{1b}').then(|| escape_len(&chars[i..])).flatten() {
            Some(len) => i += len,
            None => {
                out.push(chars[i]);
                i += 1;
            }
        }
    }
    out
}

/// No escape codes, and only the last version of a line that was redrawn.
pub fn clean_output(text: &str) -> String {
    let stripped = strip_escapes(text).replace("\r\n", "\n");
    let lines: Vec<&str> = stripped
        .split('\n')
        .map(|line| line.split('\r').rev().find(|part| !part.is_empty()).unwrap_or("").trim_end())
        .collect();
    lines.join("\n").trim().to_string()
}

/// Git prints fetch output and hints around the reason and puts it last. A hook that fails prints its own report with no
/// "error:" line, often framed in a box and long: the end of the output says why.
pub fn git_message(raw: &str) -> String {
    let cleaned = clean_output(raw);
    let lines: Vec<&str> = cleaned.split('\n').collect();
    let reason = lines.iter().position(|line| is_reason(line));
    let said: Vec<&str> = lines.iter().copied().filter(|line| says_something(line)).collect();
    let first = lines.iter().copied().find(|line| !blank(line) && !is_noise(line)).unwrap_or("");
    let framed = !first.is_empty() && !says_something(first);
    if reason.is_none() && !said.is_empty() && (framed || said.len() > LONG_OUTPUT) {
        let tail = &said[said.len().saturating_sub(TAIL_LINES)..];
        return tail.iter().map(|line| line.trim()).collect::<Vec<_>>().join("\n");
    }
    let start = reason.unwrap_or_else(|| lines.iter().position(|line| !blank(line) && !is_noise(line)).unwrap_or(0));
    let head = lines[start];
    if !head.ends_with(':') {
        return head.to_string();
    }
    let items: Vec<&str> = lines[start + 1..]
        .iter()
        .copied()
        .take_while(|line| line.starts_with(char::is_whitespace) && !blank(line))
        .map(str::trim)
        .collect();
    if items.is_empty() { head.to_string() } else { format!("{head} {}", items.join(" ")) }
}
