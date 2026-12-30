// The words of the merge dialog against the extension's own (apps/vscode/src/core/merge/text.ts, read only), called through
// apps/macos/tools/call-core.mts on the same previews: the summary, the overlap note, the button, the hint and the staged warning.

use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::compare_model::MergePreview;
use atlas_core::merge_text::{
    fast_forward_hint, incoming_summary, merge_confirm_label, merge_conflict_title, overlap_text, staged_block,
};
use atlas_core::ref_actions::MergeMode;

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize().unwrap()
}

fn available() -> bool {
    let node = Command::new("node").arg("--version").output().map(|out| out.status.success()).unwrap_or(false);
    let found = project().join("apps/macos/tools/call-core.mts").is_file()
        && project().join("apps/vscode/src/core/merge/text.ts").is_file();
    if !(node && found) {
        eprintln!("skipped: needs node, apps/vscode and apps/macos/tools/call-core.mts");
    }
    node && found
}

/// The extension's answer as the JSON it printed.
fn theirs(function: &str, args: &str) -> String {
    let script = project().join("apps/macos/tools/call-core.mts");
    let mut command = Command::new("node");
    atlas_core::git::without_repo_env(&mut command);
    let out = command
        .args(["--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"])
        .args([script.to_str().unwrap(), "core/merge/text.ts", function, args])
        .env("GIT_ATLAS_EXTENSION", project().join("apps/vscode"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{function}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn json_string(text: &str) -> String {
    format!("{text:?}")
}

fn list(items: &[String]) -> String {
    format!("[{}]", items.iter().map(|item| json_string(item)).collect::<Vec<_>>().join(","))
}

fn preview_json(p: &MergePreview) -> String {
    format!(
        "{{\"supported\":{},\"base\":{},\"target\":{},\"conflicts\":{},\"error\":{},\"incoming\":{},\"incomingCount\":{},\"files\":{},\"additions\":{},\"deletions\":{},\"fastForward\":{},\"overlap\":{},\"staged\":{},\"uncommitted\":{}}}",
        p.supported,
        json_string(&p.base),
        json_string(&p.target),
        list(&p.conflicts),
        p.error.as_deref().map_or("null".to_string(), json_string),
        list(&p.incoming),
        p.incoming_count,
        p.files,
        p.additions,
        p.deletions,
        p.fast_forward,
        list(&p.overlap),
        list(&p.staged),
        p.uncommitted
    )
}

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[derive(Default)]
struct Case {
    unsupported: bool,
    conflicts: &'static [&'static str],
    error: Option<&'static str>,
    incoming: usize,
    files: usize,
    fast_forward: bool,
    overlap: &'static [&'static str],
    staged: &'static [&'static str],
    uncommitted: usize,
}

impl Case {
    fn preview(&self) -> MergePreview {
        MergePreview {
            supported: !self.unsupported,
            base: "main".into(),
            target: "feature/x".into(),
            conflicts: words(self.conflicts),
            error: self.error.map(String::from),
            incoming: (0..self.incoming.min(3)).map(|n| format!("abcdef{n}")).collect(),
            incoming_count: self.incoming,
            files: self.files,
            additions: 10,
            deletions: 2,
            fast_forward: self.fast_forward,
            overlap: words(self.overlap),
            staged: words(self.staged),
            uncommitted: self.uncommitted,
        }
    }
}

fn cases() -> Vec<Case> {
    vec![
        Case::default(),
        Case { incoming: 1, files: 1, fast_forward: true, ..Case::default() },
        Case { incoming: 4, files: 5, ..Case::default() },
        Case { conflicts: &["a.txt", "b.txt"], incoming: 2, files: 3, ..Case::default() },
        Case { conflicts: &["a.txt"], incoming: 1, files: 2, ..Case::default() },
        Case { incoming: 3, files: 1, overlap: &["a.txt"], staged: &["a.txt"], uncommitted: 3, ..Case::default() },
        Case { incoming: 3, files: 1, fast_forward: true, staged: &["x", "y"], uncommitted: 1, ..Case::default() },
        Case { incoming: 2, files: 2, overlap: &["a", "b"], uncommitted: 5, ..Case::default() },
        Case { incoming: 2, files: 2, uncommitted: 1, ..Case::default() },
        Case { incoming: 2, files: 2, overlap: &["a"], uncommitted: 1, ..Case::default() },
        Case { incoming: 2, files: 2, uncommitted: 0, ..Case::default() },
        Case { error: Some("refusing to merge unrelated histories"), incoming: 2, staged: &["x"], ..Case::default() },
        Case { unsupported: true, incoming: 2, ..Case::default() },
    ]
}

#[test]
fn the_dialog_words_match_the_extension() {
    if !available() {
        return;
    }
    let all = cases();
    std::thread::scope(|scope| {
        for (index, case) in all.iter().enumerate() {
            scope.spawn(move || {
                let (preview, json) = (case.preview(), preview_json(&case.preview()));
                assert_eq!(
                    json_string(&incoming_summary(&preview)),
                    theirs("incomingSummary", &format!("[{json}]")),
                    "summary {index}"
                );
                assert_eq!(
                    json_string(&overlap_text(&preview)),
                    theirs("overlapText", &format!("[{json}]")),
                    "overlap {index}"
                );
                assert_eq!(
                    json_string(&merge_confirm_label(Some(&preview))),
                    theirs("confirmLabel", &format!("[{json}]")),
                    "label {index}"
                );
                assert_eq!(
                    json_string(&fast_forward_hint(Some(&preview))),
                    theirs("fastForwardHint", &format!("[{json}]")),
                    "hint {index}"
                );
                for (word, mode) in [("ff", MergeMode::FastForward), ("no-ff", MergeMode::NoFastForward)] {
                    let ours = staged_block(&preview, mode).map_or("null".to_string(), |text| json_string(&text));
                    assert_eq!(ours, theirs("stagedBlock", &format!("[{json},\"{word}\"]")), "staged {word} {index}");
                }
            });
        }
    });
    assert_eq!(json_string(&merge_confirm_label(None)), theirs("confirmLabel", "[null]"));
    assert_eq!(json_string(&fast_forward_hint(None)), theirs("fastForwardHint", "[null]"));
    for count in [1usize, 2, 7] {
        assert_eq!(json_string(&merge_conflict_title(count)), theirs("conflictTitle", &format!("[{count}]")));
    }
}
