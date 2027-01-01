//! One file of a pull request with the patch GitHub gives for it. GitHub leaves `patch` out for a binary file and for one that is too large.

use atlas_core::diff_model::FileDiff;
use atlas_core::parse_diff::{MAX_DIFF_LINES, parse_diff};
use atlas_core::status::{ChangeStatus, FileChange};
use atlas_core::text::tl;
use atlas_core::tlf;
use serde_json::Value;

use crate::hosts::service;
use crate::json::Lenient;

/// A hundred files a page, up to this many pages. GitHub returns at most 3000 files for a pull request.
pub const MAX_PATCH_PAGES: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullFilePatch {
    pub path: String,
    pub old_path: Option<String>,
    pub status: ChangeStatus,
    pub additions: u32,
    pub deletions: u32,
    pub patch: Option<String>,
}

fn status_of(word: Option<&str>) -> ChangeStatus {
    match word {
        Some("added") => ChangeStatus::A,
        Some("removed") => ChangeStatus::D,
        Some("renamed") => ChangeStatus::R,
        Some("copied") => ChangeStatus::C,
        Some("changed") => ChangeStatus::T,
        _ => ChangeStatus::M,
    }
}

fn count(node: &Value) -> u32 {
    node.int().map_or(0, |number| number.clamp(0, i64::from(u32::MAX)) as u32)
}

fn patch_file(node: &Value) -> Option<PullFilePatch> {
    Some(PullFilePatch {
        path: node["filename"].text()?.to_string(),
        old_path: node["previous_filename"].text().map(String::from),
        status: status_of(node["status"].text()),
        additions: count(&node["additions"]),
        deletions: count(&node["deletions"]),
        patch: node["patch"].text().map(String::from),
    })
}

/// The files of one page of the answer. Anything that is not a file with a name is left out.
pub fn map_pull_file_patches(body: &Value) -> Vec<PullFilePatch> {
    body.items().iter().filter_map(patch_file).collect()
}

impl PullFilePatch {
    pub fn change(&self) -> FileChange {
        FileChange {
            path: self.path.clone(),
            old_path: self.old_path.clone(),
            status: self.status,
            additions: Some(self.additions),
            deletions: Some(self.deletions),
        }
    }

    /// The patch as the diff panel shows a file. Without a patch it says why there is nothing to show.
    pub fn diff(&self) -> FileDiff {
        let Some(patch) = self.patch.as_deref().filter(|patch| !patch.is_empty()) else {
            let mut empty = FileDiff::new(&self.path, self.old_path.clone());
            empty.additions = self.additions;
            empty.deletions = self.deletions;
            empty.note = Some(if self.additions + self.deletions == 0 {
                tl("This file has no line changes, or it is binary.")
            } else {
                tlf!(
                    "{service} does not send the diff of this file, because it is too large. Open the pull request on {service} to see it.",
                    service = service()
                )
            });
            return empty;
        };
        let mut parsed = parse_diff(patch, &self.path, self.old_path.as_deref(), MAX_DIFF_LINES);
        parsed.additions = self.additions;
        parsed.deletions = self.deletions;
        parsed
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn one(node: Value) -> PullFilePatch {
        map_pull_file_patches(&json!([node])).remove(0)
    }

    #[test]
    fn a_file_keeps_its_name_status_counts_and_patch() {
        let file = one(
            json!({"filename": "src/a.rs", "status": "renamed", "previous_filename": "src/b.rs", "additions": 3, "deletions": 1, "patch": "@@ -1 +1 @@\n-a\n+b"}),
        );
        assert_eq!(
            (file.path.as_str(), file.old_path.as_deref(), file.status, file.additions, file.deletions),
            ("src/a.rs", Some("src/b.rs"), ChangeStatus::R, 3, 1)
        );
        assert_eq!(file.patch.as_deref(), Some("@@ -1 +1 @@\n-a\n+b"));
        assert_eq!(
            file.change(),
            FileChange {
                path: "src/a.rs".into(),
                old_path: Some("src/b.rs".into()),
                status: ChangeStatus::R,
                additions: Some(3),
                deletions: Some(1)
            }
        );
    }

    #[test]
    fn the_words_of_the_status_are_the_ones_the_detail_uses() {
        let status = |word: &str| one(json!({"filename": "f", "status": word})).status;
        assert_eq!(
            (
                status("added"),
                status("removed"),
                status("renamed"),
                status("copied"),
                status("changed"),
                status("modified"),
                status("")
            ),
            (
                ChangeStatus::A,
                ChangeStatus::D,
                ChangeStatus::R,
                ChangeStatus::C,
                ChangeStatus::T,
                ChangeStatus::M,
                ChangeStatus::M
            )
        );
    }

    #[test]
    fn what_is_not_a_file_with_a_name_is_left_out_and_odd_counts_read_as_zero() {
        let files = map_pull_file_patches(
            &json!([{"status": "added"}, null, 4, {"filename": "ok", "additions": -5, "deletions": "x"}]),
        );
        assert_eq!(files.len(), 1);
        assert_eq!((files[0].additions, files[0].deletions, files[0].patch.clone()), (0, 0, None));
        assert!(map_pull_file_patches(&json!({"message": "Not Found"})).is_empty());
    }

    #[test]
    fn a_patch_is_read_as_hunks_with_the_counts_github_gave() {
        let file = one(
            json!({"filename": "c.ts", "status": "modified", "additions": 2, "deletions": 1, "patch": "@@ -3,3 +3,4 @@ export const config = {\n   port: 8080,\n-  a: 1,\n+  window: 60_000,\n+  b: 2,\n }"}),
        );
        let diff = file.diff();
        assert_eq!((diff.additions, diff.deletions, diff.hunks.len(), diff.note), (2, 1, 1, None));
        assert_eq!(diff.hunks[0].header, "@@ -3,3 +3,4 @@");
        assert_eq!(diff.hunks[0].section, "export const config = {");
        assert_eq!(diff.hunks[0].lines.len(), 5);
    }

    #[test]
    fn a_file_without_a_patch_says_why() {
        let binary = one(json!({"filename": "logo.png", "status": "modified", "additions": 0, "deletions": 0})).diff();
        assert!(binary.hunks.is_empty());
        assert_eq!(binary.note.as_deref(), Some("This file has no line changes, or it is binary."));
        let large =
            one(json!({"filename": "big.json", "status": "modified", "additions": 9000, "deletions": 4, "patch": ""}))
                .diff();
        assert_eq!((large.additions, large.deletions), (9000, 4));
        assert!(
            large
                .note
                .as_deref()
                .unwrap()
                .starts_with("GitHub does not send the diff of this file, because it is too large.")
        );
    }
}
