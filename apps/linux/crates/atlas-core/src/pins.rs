//! Commits set aside to come back to, and the eye on a branch. Port of pins.swift and pin-models.swift. Pins are kept on this machine
//! for each repository and never written to git.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use crate::graph_filter::BranchFilter;

#[derive(Debug, Clone, PartialEq)]
pub struct Pin {
    pub hash: String,
    /// The subject when it was pinned, so that the entry still reads well if the commit is gone.
    pub subject: String,
    pub note: String,
    /// Milliseconds since 1970; the newest pin comes first.
    pub time: f64,
}

/// Pins a commit with a note, or removes the pin when the note is None; the newest pin comes first. Editing a note keeps the pin where
/// it was, and a new pin is strictly later than the newest, so two made in one millisecond keep their order.
pub fn setting_pin(pins: &[Pin], hash: &str, subject: &str, note: Option<&str>, now: f64) -> Vec<Pin> {
    let others: Vec<Pin> = pins.iter().filter(|pin| pin.hash != hash).cloned().collect();
    let Some(note) = note else { return others };
    let time = pins
        .iter()
        .find(|pin| pin.hash == hash)
        .map(|pin| pin.time)
        .unwrap_or_else(|| now.max(others.first().map_or(0.0, |pin| pin.time) + 1.0));
    let mut all = vec![Pin { hash: hash.to_string(), subject: subject.to_string(), note: note.to_string(), time }];
    all.extend(others);
    all.sort_by(|a, b| b.time.total_cmp(&a.time));
    all
}

/// The eye on a branch in the side panel: is it drawn in the graph?
pub fn is_branch_visible(filter: &BranchFilter, name: &str) -> bool {
    match filter {
        BranchFilter::All => true,
        BranchFilter::Only(names) => names.iter().any(|each| each == name),
    }
}

/// Hides a branch or shows it again. Every branch visible again is the same as no filter, so it goes back to `All`.
pub fn toggling_branch(filter: &BranchFilter, name: &str, all: &[String]) -> BranchFilter {
    let mut visible: Vec<&String> = all.iter().filter(|each| is_branch_visible(filter, each)).collect();
    match visible.iter().position(|each| *each == name) {
        Some(at) => {
            visible.remove(at);
        }
        None => {
            if let Some(each) = all.iter().find(|each| *each == name) {
                visible.push(each);
            }
        }
    }
    if visible.len() == all.len() {
        BranchFilter::All
    } else {
        BranchFilter::Only(all.iter().filter(|each| visible.contains(each)).cloned().collect())
    }
}

/// The picked branches that still exist. When every one that was picked is gone the graph shows them all again, rather than nothing;
/// a list that was empty on purpose (every branch hidden) stays empty.
pub fn pruning_branches(filter: &BranchFilter, all: &[String]) -> BranchFilter {
    let BranchFilter::Only(names) = filter else { return BranchFilter::All };
    let kept: Vec<String> = names.iter().filter(|name| all.contains(name)).cloned().collect();
    if kept.is_empty() && !names.is_empty() { BranchFilter::All } else { BranchFilter::Only(kept) }
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// The pins of every repository as the file keeps them: a `repo` line with the folder, then a `pin` line for each pin with its time, hash,
/// subject and note, tabs between and tab, newline and backslash escaped in the text. Repositories with no pin are left out.
pub fn encode_pins(all: &BTreeMap<String, Vec<Pin>>) -> String {
    let mut out = String::new();
    for (repo, pins) in all.iter().filter(|(_, pins)| !pins.is_empty()) {
        out.push_str(&format!("repo\t{}\n", escape(repo)));
        for pin in pins {
            out.push_str(&format!(
                "pin\t{}\t{}\t{}\t{}\n",
                pin.time,
                pin.hash,
                escape(&pin.subject),
                escape(&pin.note)
            ));
        }
    }
    out
}

/// What `encode_pins` wrote. A line that is not understood is skipped, and so is a pin before the first repository, one with no hash and
/// one with a time that is not a number; each repository lists its pins newest first.
pub fn decode_pins(text: &str) -> BTreeMap<String, Vec<Pin>> {
    let mut all: BTreeMap<String, Vec<Pin>> = BTreeMap::new();
    let mut repo: Option<String> = None;
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.as_slice() {
            ["repo", path] if !path.is_empty() => repo = Some(unescape(path)),
            ["pin", time, hash, subject, note] if !hash.is_empty() => {
                let (Some(repo), Ok(time)) = (&repo, time.parse::<f64>()) else { continue };
                if !time.is_finite() {
                    continue;
                }
                let pins = all.entry(repo.clone()).or_default();
                if !pins.iter().any(|pin| pin.hash == *hash) {
                    pins.push(Pin { hash: hash.to_string(), subject: unescape(subject), note: unescape(note), time });
                }
            }
            _ => {}
        }
    }
    for pins in all.values_mut() {
        pins.sort_by(|a, b| b.time.total_cmp(&a.time));
    }
    all
}

/// The pins of one repository, from the file; none when the file is missing or unreadable.
pub fn read_pins(file: &Path, repo: &str) -> Vec<Pin> {
    let Ok(bytes) = fs::read(file) else { return Vec::new() };
    decode_pins(&String::from_utf8_lossy(&bytes)).remove(repo).unwrap_or_default()
}

/// Writes the pins of one repository into the file and leaves those of the others as they are. The file is written whole under another
/// name and moved into place, so that a failure half way leaves the old one.
pub fn write_pins(file: &Path, repo: &str, pins: &[Pin]) -> io::Result<()> {
    let mut all = fs::read(file).map(|bytes| decode_pins(&String::from_utf8_lossy(&bytes))).unwrap_or_default();
    if pins.is_empty() {
        all.remove(repo);
    } else {
        all.insert(repo.to_string(), pins.to_vec());
    }
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut temporary = file.as_os_str().to_owned();
    temporary.push(".new");
    fs::write(&temporary, encode_pins(&all))?;
    fs::rename(&temporary, file)
}
