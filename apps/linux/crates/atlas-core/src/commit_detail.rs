// Port of commit-detail.swift, the detail part of parse-log.swift and read-commit.swift: one commit as the details column shows it.

use crate::avatar_key::avatar_key;
use crate::diff_files::{empty_tree, read_diff_files};
use crate::git::Git;
use crate::git_error::GitError;
use crate::parse_log::to_record;
use crate::refs::FIELD;
use crate::revision::{is_revision, refused};
use crate::status::FileChange;

pub const DETAIL_FORMAT: &str = "%H%x1f%P%x1f%an%x1f%ae%x1f%at%x1f%s%x1f%cn%x1f%ct%x1f%b";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitDetail {
    pub hash: String,
    pub parents: Vec<String>,
    pub author_name: String,
    pub author_email: String,
    pub author_time: i64,
    pub subject: String,
    pub committer_name: String,
    pub committer_time: i64,
    pub body: String,
}

/// A commit as the details column shows it: the message, and its files against the first parent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitView {
    pub detail: CommitDetail,
    pub files: Vec<FileChange>,
    pub author_avatar: String,
}

/// Output of `git log -1 -z --format=DETAIL_FORMAT`. The body may hold the separator, so it takes the rest.
pub fn parse_detail(output: &str) -> Option<CommitDetail> {
    let text = output.strip_suffix('\0').unwrap_or(output);
    let fields: Vec<&str> = text.split(FIELD).collect();
    let base = to_record(&fields)?;
    let field = |index: usize| fields.get(index).copied().unwrap_or("");
    let body = if fields.len() > 8 { fields[8..].join(&FIELD.to_string()).trim().to_string() } else { String::new() };
    Some(CommitDetail {
        hash: base.hash,
        parents: base.parents,
        author_name: base.author_name,
        author_email: base.author_email,
        author_time: base.author_time,
        subject: base.subject,
        committer_name: field(6).to_string(),
        committer_time: field(7).parse().unwrap_or(0),
        body,
    })
}

/// The message of a commit and its files against its first parent, or against the empty tree for a root commit.
pub fn read_commit(git: &Git, hash: &str) -> Result<CommitView, GitError> {
    if !is_revision(hash) {
        return Err(refused("log", hash));
    }
    let format = format!("--format={DETAIL_FORMAT}");
    let text = git.run(&["log", "-1", "-z", "--no-color", &format, hash, "--"])?;
    let detail = parse_detail(&text).ok_or_else(|| refused("log", hash))?;
    let base = match detail.parents.first() {
        Some(parent) => parent.clone(),
        None => empty_tree(git)?,
    };
    let files = read_diff_files(git, &[&base, hash])?;
    let author_avatar = avatar_key(&detail.author_email);
    Ok(CommitView { detail, files, author_avatar })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(parts: &[&str]) -> String {
        parts.join(&FIELD.to_string())
    }

    #[test]
    fn a_commit_is_read_with_its_committer_and_a_trimmed_body() {
        let record = text(&[
            "aaa",
            "bbb ccc",
            "Ada",
            "ada@example.com",
            "1700000000",
            "Subject",
            "Grace",
            "1700000500",
            "\n\nFirst paragraph.\n\nSecond.\n\n",
        ]) + "\0";
        let detail = parse_detail(&record).unwrap();
        assert_eq!((detail.hash.as_str(), detail.parents.len(), detail.subject.as_str()), ("aaa", 2, "Subject"));
        assert_eq!(
            (detail.committer_name.as_str(), detail.committer_time, detail.author_time),
            ("Grace", 1_700_000_500, 1_700_000_000)
        );
        assert_eq!(detail.body, "First paragraph.\n\nSecond.");
    }

    #[test]
    fn a_body_that_holds_the_separator_is_kept_whole() {
        let record = text(&["aaa", "", "Ada", "a@x", "5", "s", "Ada", "6", "left", "right"]);
        assert_eq!(parse_detail(&record).unwrap().body, format!("left{FIELD}right"));
    }

    #[test]
    fn missing_fields_are_empty_and_a_record_without_a_hash_is_refused() {
        let short = parse_detail(&text(&["aaa", "", "Ada", "a@x", "5", "s"])).unwrap();
        assert_eq!((short.committer_name.as_str(), short.committer_time, short.body.as_str()), ("", 0, ""));
        assert!(parse_detail("").is_none());
        assert!(parse_detail(&text(&["", "", "x"])).is_none());
    }

    #[test]
    fn a_name_that_could_be_an_option_is_refused_before_git_runs() {
        let git = Git::new(std::env::temp_dir());
        for name in ["--output=/tmp/x", "HEAD", "", "abc;rm"] {
            assert_eq!(read_commit(&git, name).unwrap_err().message(), format!("fatal: Commit {name} was not found."));
        }
    }
}
