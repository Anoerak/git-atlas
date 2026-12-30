//! Port of parse-log-body.swift: a log that carries each commit's message body, which the searches read.

use crate::parse_log::to_record;
use crate::refs::FIELD;
use crate::search_model::CommitWithBody;

pub const BODY_FORMAT: &str = "%H%x1f%P%x1f%an%x1f%ae%x1f%at%x1f%s%x1f%b";

/// Output of `git log -z --format=BODY_FORMAT`. The body may hold the separator, so it takes the rest.
pub fn parse_log_with_body(output: &str) -> Vec<CommitWithBody> {
    output
        .split('\0')
        .filter(|record| !record.trim().is_empty())
        .filter_map(|record| {
            let record = record.strip_prefix('\n').unwrap_or(record);
            let fields: Vec<&str> = record.split(FIELD).collect();
            let base = to_record(&fields[..fields.len().min(6)])?;
            let body =
                if fields.len() > 6 { fields[6..].join(&FIELD.to_string()).trim().to_string() } else { String::new() };
            Some(CommitWithBody { record: base, body })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_carries_its_body_whole_even_when_the_body_holds_the_separator() {
        let line = |parts: &[&str]| parts.join(&FIELD.to_string());
        let output = [
            line(&["aaa", "", "Ada", "a@x", "5", "Subject", "First.\n\nSecond.\n"]),
            line(&["bbb", "aaa", "Bob", "b@x", "6", "Next", "left", "right"]),
        ]
        .join("\0");
        let commits = parse_log_with_body(&output);
        assert_eq!(
            (commits.len(), commits[0].record.subject.as_str(), commits[0].body.as_str()),
            (2, "Subject", "First.\n\nSecond.")
        );
        assert_eq!(commits[1].body, format!("left{FIELD}right"));
        assert_eq!(commits[1].record.parents, ["aaa"]);
        assert!(parse_log_with_body("").is_empty() && parse_log_with_body("\0\n\0").is_empty());
    }

    #[test]
    fn a_record_without_a_hash_is_dropped_and_a_missing_body_is_empty() {
        let short = ["aaa", "", "Ada", "a@x", "5", "s"].join(&FIELD.to_string());
        assert_eq!(parse_log_with_body(&short)[0].body, "");
        assert!(parse_log_with_body(&["", "", "x"].join(&FIELD.to_string())).is_empty());
    }
}
