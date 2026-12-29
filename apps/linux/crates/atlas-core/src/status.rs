// Port of parse-status.swift and the reading part of read-status.swift.

use crate::git::Git;
use crate::git_error::GitError;
use crate::operation::OperationKind;
use crate::rebase_progress::RebaseProgress;

// M modified, A added, D deleted, R renamed, C copied, T type change, U untracked, X conflicted
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeStatus {
    M,
    A,
    D,
    R,
    C,
    T,
    U,
    X,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub old_path: Option<String>,
    pub status: ChangeStatus,
    // None for a binary file, an untracked one, and until `numstat::with_stats` has run.
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedStatus {
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub head_hash: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub staged: Vec<FileChange>,
    pub changed: Vec<FileChange>,
    pub untracked: Vec<FileChange>,
    pub conflicted: Vec<FileChange>,
    /// The merge, rebase, cherry-pick or revert git stopped in. Not read by `read_parsed_status`: `read_snapshot` adds it.
    pub operation: Option<OperationKind>,
    pub rebase: Option<RebaseProgress>,
    /// Epoch milliseconds of the last fetch. Not read by `read_parsed_status`: `read_snapshot` adds it.
    pub fetched_at: Option<i64>,
}

const STATUS_ARGS: [&str; 5] = ["status", "--porcelain=v2", "-z", "--branch", "--untracked-files=all"];

fn change(status: ChangeStatus, path: &str, old_path: Option<&str>) -> FileChange {
    FileChange {
        path: path.to_string(),
        old_path: old_path.map(String::from),
        status,
        additions: None,
        deletions: None,
    }
}

fn letter(code: Option<char>) -> Option<ChangeStatus> {
    Some(match code? {
        'M' => ChangeStatus::M,
        'A' => ChangeStatus::A,
        'D' => ChangeStatus::D,
        'R' => ChangeStatus::R,
        'C' => ChangeStatus::C,
        'T' => ChangeStatus::T,
        _ => return None,
    })
}

// "+3 -1" after the key.
fn ahead_behind(value: &str) -> (u32, u32) {
    let number = |text: &str| text.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0);
    match value.strip_prefix('+').and_then(|rest| rest.split_once(" -")) {
        Some((ahead, behind)) => (number(ahead), number(behind)),
        None => (0, 0),
    }
}

fn apply_header(result: &mut ParsedStatus, line: &str) {
    let parts: Vec<&str> = line.split(' ').collect();
    if parts.len() < 2 {
        return;
    }
    let value = parts[2..].join(" ");
    match parts[1] {
        "branch.oid" => result.head_hash = if value == "(initial)" { None } else { Some(value) },
        "branch.head" => result.branch = if value == "(detached)" { None } else { Some(value) },
        "branch.upstream" => result.upstream = Some(value),
        "branch.ab" => (result.ahead, result.behind) = ahead_behind(&value),
        _ => {}
    }
}

fn add_entry(result: &mut ParsedStatus, xy: &str, path: &str, old_path: Option<&str>) {
    let mut codes = xy.chars();
    if let Some(status) = letter(codes.next()) {
        result.staged.push(change(status, path, old_path));
    }
    if let Some(status) = letter(codes.next()) {
        result.changed.push(change(status, path, old_path));
    }
}

fn from_field(fields: &[&str], first: usize) -> String {
    fields.get(first..).map(|rest| rest.join(" ")).unwrap_or_default()
}

/// Output of `git status --porcelain=v2 -z --branch --untracked-files=all`.
pub fn parse_status(output: &str) -> ParsedStatus {
    let mut result = ParsedStatus::default();
    let records: Vec<&str> = output.split('\0').collect();
    let mut i = 0;
    while i < records.len() {
        let record = records[i];
        let fields: Vec<&str> = record.split(' ').collect();
        if record.starts_with("# ") {
            apply_header(&mut result, record);
        } else if record.starts_with("1 ") {
            add_entry(&mut result, fields.get(1).copied().unwrap_or(""), &from_field(&fields, 8), None);
        } else if record.starts_with("2 ") {
            i += 1;
            add_entry(
                &mut result,
                fields.get(1).copied().unwrap_or(""),
                &from_field(&fields, 9),
                records.get(i).copied(),
            );
        } else if record.starts_with("u ") {
            result.conflicted.push(change(ChangeStatus::X, &from_field(&fields, 10), None));
        } else if let Some(path) = record.strip_prefix("? ") {
            result.untracked.push(change(ChangeStatus::U, path, None));
        }
        i += 1;
    }
    result
}

pub fn read_parsed_status(git: &Git) -> Result<ParsedStatus, GitError> {
    git.run(&STATUS_ARGS).map(|text| parse_status(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str =
        "# branch.oid 1234abcd\0# branch.head main\0# branch.upstream origin/main\0# branch.ab +2 -1\0";

    #[test]
    fn the_header_gives_branch_upstream_head_and_the_distance() {
        let status = parse_status(HEADER);
        assert_eq!(status.branch.as_deref(), Some("main"));
        assert_eq!(status.upstream.as_deref(), Some("origin/main"));
        assert_eq!(status.head_hash.as_deref(), Some("1234abcd"));
        assert_eq!((status.ahead, status.behind), (2, 1));
    }

    #[test]
    fn an_unborn_or_detached_head_has_no_name_or_no_hash() {
        let status = parse_status("# branch.oid (initial)\0# branch.head (detached)\0");
        assert_eq!((status.head_hash, status.branch), (None, None));
    }

    #[test]
    fn entries_land_in_staged_and_changed_by_their_two_letters_and_paths_keep_their_spaces() {
        let text = format!(
            "{HEADER}1 M. N... 100644 100644 100644 aaa bbb staged only.txt\01 .M N... 100644 100644 100644 aaa bbb worktree.txt\01 MM N... 100644 100644 100644 aaa bbb both.txt\0"
        );
        let status = parse_status(&text);
        assert_eq!(status.staged.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), ["staged only.txt", "both.txt"]);
        assert_eq!(status.changed.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), ["worktree.txt", "both.txt"]);
    }

    #[test]
    fn a_rename_takes_its_old_path_from_the_next_record_and_conflicts_and_untracked_files_are_listed() {
        let text = "2 R. N... 100644 100644 100644 aaa bbb R100 new name.txt\0old name.txt\0u UU N... 100644 100644 100644 100644 a b c conflict.txt\0? loose file.txt\0";
        let status = parse_status(text);
        assert_eq!(status.staged, [change(ChangeStatus::R, "new name.txt", Some("old name.txt"))]);
        assert_eq!(status.conflicted, [change(ChangeStatus::X, "conflict.txt", None)]);
        assert_eq!(status.untracked, [change(ChangeStatus::U, "loose file.txt", None)]);
    }
}
