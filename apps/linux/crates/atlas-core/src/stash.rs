// Port of parse-stash.swift.

use crate::refs::FIELD;

pub const STASH_FORMAT: &str = "%H%x1f%P%x1f%gd%x1f%gs%x1f%ct";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StashRecord {
    pub reference: String,
    pub hash: String,
    // The commit the stash was made on.
    pub base: String,
    pub message: String,
    pub time: i64,
}

pub fn parse_stashes(output: &str) -> Vec<StashRecord> {
    output
        .split('\n')
        .filter_map(|line| {
            let fields: Vec<&str> = line.split(FIELD).collect();
            let field = |index: usize| fields.get(index).copied().unwrap_or("");
            let base = field(1).split(' ').next().unwrap_or("");
            if field(0).is_empty() || field(2).is_empty() || base.is_empty() {
                return None;
            }
            Some(StashRecord {
                reference: field(2).to_string(),
                hash: field(0).to_string(),
                base: base.to_string(),
                message: field(3).to_string(),
                time: field(4).parse().unwrap_or(0),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stash_line_gives_its_base_and_a_line_without_a_ref_is_dropped() {
        let sep = FIELD.to_string();
        let good = ["s1", "base1 idx", "stash@{0}", "On main: parked", "1700000000"].join(&sep);
        let bad = ["s2", "base2", "", "x", "1"].join(&sep);
        let stashes = parse_stashes(&format!("{good}\n{bad}\n"));
        assert_eq!(stashes.len(), 1);
        assert_eq!(
            (stashes[0].reference.as_str(), stashes[0].base.as_str(), stashes[0].time),
            ("stash@{0}", "base1", 1_700_000_000)
        );
    }
}
