// Port of parse-numstat.swift: the line counts `git diff --numstat -z` gives, and their merge into a list of changed files.

use std::collections::HashMap;

use crate::status::FileChange;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineStat {
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
}

fn count(text: &str) -> Option<u32> {
    if text == "-" { None } else { text.parse().ok() }
}

/// Output of `git diff --numstat -z`, keyed by the new path. A rename has an empty path and the two names as the next tokens.
pub fn parse_numstat(output: &str) -> HashMap<String, LineStat> {
    let tokens: Vec<&str> = output.split('\0').collect();
    let mut stats = HashMap::new();
    let mut i = 0;
    while i < tokens.len() {
        let parts: Vec<&str> = tokens[i].split('\t').collect();
        if parts.len() >= 3 {
            let inline = parts[2..].join("\t");
            let path = if inline.is_empty() {
                i += 2;
                tokens.get(i).copied().unwrap_or("").to_string()
            } else {
                inline
            };
            stats.insert(path, LineStat { additions: count(parts[0]), deletions: count(parts[1]) });
        }
        i += 1;
    }
    stats
}

pub fn with_stats(files: Vec<FileChange>, stats: &HashMap<String, LineStat>) -> Vec<FileChange> {
    files
        .into_iter()
        .map(|mut file| {
            if let Some(stat) = stats.get(&file.path) {
                file.additions = stat.additions;
                file.deletions = stat.deletions;
            }
            file
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numstat_handles_plain_binary_and_renamed_files() {
        let stats = parse_numstat(&["3\t1\tsrc/a.ts", "-\t-\timg.png", "4\t0\t", "old.ts", "new.ts", ""].join("\0"));
        assert_eq!(stats["src/a.ts"], LineStat { additions: Some(3), deletions: Some(1) });
        assert_eq!(stats["img.png"], LineStat { additions: None, deletions: None });
        assert_eq!(stats["new.ts"], LineStat { additions: Some(4), deletions: Some(0) });
        assert_eq!(stats.len(), 3);
    }

    #[test]
    fn a_tab_in_a_path_stays_in_it_and_a_cut_off_rename_does_not_panic() {
        let stats = parse_numstat("1\t2\ta\tb.txt\0");
        assert!(stats.contains_key("a\tb.txt"));
        assert_eq!(parse_numstat("4\t0\t\0old.ts")[""], LineStat { additions: Some(4), deletions: Some(0) });
    }

    #[test]
    fn stats_go_to_the_files_with_that_path_and_others_stay_without() {
        let file = |path: &str| FileChange {
            path: path.into(),
            old_path: None,
            status: crate::status::ChangeStatus::M,
            additions: None,
            deletions: None,
        };
        let stats = parse_numstat("5\t6\tx.rs\0");
        let merged = with_stats(vec![file("x.rs"), file("y.rs")], &stats);
        assert_eq!((merged[0].additions, merged[0].deletions), (Some(5), Some(6)));
        assert_eq!((merged[1].additions, merged[1].deletions), (None, None));
    }
}
