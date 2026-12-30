// Port of parse-log.swift (the list part): the same format string, so both apps read a log alike.

use crate::commit::CommitRecord;
use crate::refs::FIELD;

pub const LOG_FORMAT: &str = "%H%x1f%P%x1f%an%x1f%ae%x1f%at%x1f%s";

pub(crate) fn to_record(fields: &[&str]) -> Option<CommitRecord> {
    if fields.len() < 2 || fields[0].is_empty() {
        return None;
    }
    let field = |index: usize| fields.get(index).copied().unwrap_or("");
    Some(CommitRecord {
        hash: fields[0].to_string(),
        parents: if fields[1].is_empty() { Vec::new() } else { fields[1].split(' ').map(String::from).collect() },
        author_name: field(2).to_string(),
        author_email: field(3).to_string(),
        author_time: field(4).parse().unwrap_or(0),
        subject: field(5).to_string(),
    })
}

/// Output of `git log -z --format=LOG_FORMAT`: records split on NUL, fields on the unit separator.
pub fn parse_log(output: &str) -> Vec<CommitRecord> {
    output
        .split('\0')
        .filter(|record| !record.trim().is_empty())
        .filter_map(|record| {
            let record = record.strip_prefix('\n').unwrap_or(record);
            to_record(&record.split(FIELD).collect::<Vec<_>>())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(parts: &[&str]) -> String {
        parts.join(&FIELD.to_string())
    }

    #[test]
    fn records_split_on_nul_and_fields_on_the_unit_separator() {
        let text = format!(
            "{}\0{}\0",
            record(&["aaa", "bbb ccc", "Ada", "ada@example.com", "1700000000", "Merge it"]),
            record(&["bbb", "", "Grace", "g@example.com", "1699999000", "Root"])
        );
        let commits = parse_log(&text);
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0].parents, ["bbb", "ccc"]);
        assert_eq!((commits[0].author_name.as_str(), commits[0].author_time), ("Ada", 1_700_000_000));
        assert!(commits[1].parents.is_empty());
    }

    #[test]
    fn a_leading_newline_blank_records_and_short_records_are_tolerated() {
        let text = format!(
            "\n{}\0\0 \n\0{}\0justonefield\0",
            record(&["aaa", "", "A", "a@x", "5", "s"]),
            record(&["bbb", "aaa"])
        );
        let commits = parse_log(&text);
        assert_eq!(commits.iter().map(|c| c.hash.as_str()).collect::<Vec<_>>(), ["aaa", "bbb"]);
        assert_eq!((commits[1].author_name.as_str(), commits[1].subject.as_str(), commits[1].author_time), ("", "", 0));
    }

    #[test]
    fn a_time_that_is_not_a_number_is_zero_and_a_record_without_a_hash_is_dropped() {
        let text = format!("{}\0{}\0", record(&["aaa", "", "A", "a@x", "soon", "s"]), record(&["", "bbb", "A"]));
        let commits = parse_log(&text);
        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].author_time, 0);
    }
}
