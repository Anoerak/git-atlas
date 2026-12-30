// Port of parseNameStatus in parse-numstat.swift: the files `git diff --name-status -z` lists.

use crate::status::{ChangeStatus, FileChange};

fn known(code: char) -> Option<ChangeStatus> {
    Some(match code {
        'M' => ChangeStatus::M,
        'A' => ChangeStatus::A,
        'D' => ChangeStatus::D,
        'R' => ChangeStatus::R,
        'C' => ChangeStatus::C,
        'T' => ChangeStatus::T,
        _ => return None,
    })
}

/// A rename or a copy lists the old path, then the new one. Counts are filled in by `numstat::with_stats`.
pub fn parse_name_status(output: &str) -> Vec<FileChange> {
    let tokens: Vec<&str> = output.split('\0').collect();
    let mut files = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let Some(status) = tokens[i].chars().next().and_then(known) else {
            i += 1;
            continue;
        };
        let is_move = matches!(status, ChangeStatus::R | ChangeStatus::C);
        i += 1;
        let first = tokens.get(i).copied().unwrap_or("");
        let mut path = first;
        if is_move {
            i += 1;
            path = tokens.get(i).copied().unwrap_or("");
        }
        files.push(FileChange {
            path: path.to_string(),
            old_path: is_move.then(|| first.to_string()),
            status,
            additions: None,
            deletions: None,
        });
        i += 1;
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_renamed_and_copied_files_are_read_with_their_old_paths() {
        let text = [
            "M",
            "src/a.ts",
            "A",
            "new file.txt",
            "D",
            "gone.txt",
            "R100",
            "old.ts",
            "moved.ts",
            "C75",
            "base.ts",
            "copy.ts",
            "T",
            "link",
            "",
        ]
        .join("\0");
        let files = parse_name_status(&text);
        let seen: Vec<(char, &str, Option<&str>)> = files
            .iter()
            .map(|file| {
                (format!("{:?}", file.status).chars().next().unwrap(), file.path.as_str(), file.old_path.as_deref())
            })
            .collect();
        assert_eq!(
            seen,
            [
                ('M', "src/a.ts", None),
                ('A', "new file.txt", None),
                ('D', "gone.txt", None),
                ('R', "moved.ts", Some("old.ts")),
                ('C', "copy.ts", Some("base.ts")),
                ('T', "link", None)
            ]
        );
        assert!(files.iter().all(|file| file.additions.is_none() && file.deletions.is_none()));
    }

    #[test]
    fn unknown_codes_and_a_cut_off_record_are_skipped_or_left_empty() {
        assert!(parse_name_status("").is_empty());
        assert!(parse_name_status(&["U", "conflicted.txt", ""].join("\0")).is_empty());
        let cut = parse_name_status(&["M", "a", "R90", "only-old"].join("\0"));
        assert_eq!(cut.len(), 2);
        assert_eq!((cut[1].path.as_str(), cut[1].old_path.as_deref()), ("", Some("only-old")));
    }
}
