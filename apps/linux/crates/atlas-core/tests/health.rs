mod support;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::health_actions::{delete_branches, delete_question, deletion_blocked};
use atlas_core::health_model::{
    DeleteItem, HealthBranch, HealthData, HealthFilter, HealthKind, HealthView, count_filters, ticked_branches,
    visible_branches,
};
use atlas_core::health_parse::protected_reason;
use atlas_core::health_read::read_health;
use support::Repo;

const NOW: i64 = 1_700_100_000;

fn branch_on_main(repo: &Repo, name: &str, file: &str, date: Option<&str>) {
    repo.sh(&["checkout", "-q", "-b", name, "main"]);
    repo.write(file, &format!("{name}\n"));
    repo.sh(&["add", "-A"]);
    match date {
        Some(date) => {
            repo.attempt_with(&["commit", "-q", "-m", name], &[("GIT_AUTHOR_DATE", date), ("GIT_COMMITTER_DATE", date)])
        }
        None => drop(repo.sh(&["commit", "-q", "-m", name])),
    }
    repo.sh(&["checkout", "-q", "main"]);
}

/// main with an origin; a merged branch, an open and a local-only one, one whose remote branch is gone, a stale one and a release branch.
fn health() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "base\n");
    let origin = repo.root.join("origin.git");
    repo.sh(&["clone", "-q", "--bare", repo.path.to_str().unwrap(), origin.to_str().unwrap()]);
    repo.sh(&["remote", "add", "origin", origin.to_str().unwrap()]);
    repo.sh(&["fetch", "-q", "origin"]);
    repo.sh(&["branch", "-q", "-u", "origin/main", "main"]);
    branch_on_main(&repo, "feature/done", "done.txt", None);
    repo.sh(&["merge", "-q", "--ff-only", "feature/done"]);
    repo.sh(&["push", "-q", "origin", "main"]);
    branch_on_main(&repo, "feature/open", "open.txt", None);
    repo.sh(&["push", "-q", "-u", "origin", "feature/open"]);
    branch_on_main(&repo, "feature/local", "local.txt", None);
    branch_on_main(&repo, "feature/gone", "gone.txt", None);
    repo.sh(&["push", "-q", "-u", "origin", "feature/gone"]);
    repo.sh(&["push", "-q", "origin", ":feature/gone"]);
    repo.sh(&["fetch", "-q", "--prune", "origin"]);
    branch_on_main(&repo, "old/stale", "stale.txt", Some("1690000000 +0000"));
    repo.sh(&["branch", "release/1.0", "main"]);
    repo
}

fn read(repo: &Repo) -> HealthData {
    read_health(&repo.git(), None, NOW).unwrap()
}

fn named<'a>(data: &'a HealthData, name: &str) -> &'a HealthBranch {
    data.branches.iter().find(|branch| branch.name == name).unwrap_or_else(|| panic!("no branch {name}"))
}

fn item(data: &HealthData, name: &str) -> DeleteItem {
    DeleteItem::of(named(data, name))
}

#[test]
fn each_branch_is_classified() {
    let repo = health();
    let data = read(&repo);
    assert_eq!(data.base.as_deref(), Some("origin/main"));
    let done = named(&data, "feature/done");
    assert!(done.merged && !done.local_only && done.protected_reason.is_none());
    let open = named(&data, "feature/open");
    assert!(!open.merged && !open.local_only && !open.gone);
    assert_eq!(open.upstream.as_deref(), Some("origin/feature/open"));
    assert_eq!((open.ahead, open.behind), (Some(1), Some(0)));
    let local = named(&data, "feature/local");
    assert!(local.local_only && local.upstream.is_none());
    assert_eq!(local.ahead, Some(1));
    let gone = named(&data, "feature/gone");
    assert!(gone.gone && gone.local_only && !gone.merged);
    let stale = named(&data, "old/stale");
    assert!(stale.stale && stale.local_only);
    assert!(!open.stale && !local.stale);
    assert_eq!(named(&data, "main").protected_reason, Some("Checked out here"));
    assert_eq!(named(&data, "release/1.0").protected_reason, Some("Release branch"));
    assert!(!data.branches.iter().any(|branch| branch.name.ends_with("/HEAD")));
}

#[test]
fn remote_branches_carry_their_remote() {
    let data = read(&health());
    let remote = named(&data, "origin/feature/open");
    assert_eq!((remote.kind, remote.remote.as_deref()), (HealthKind::Remote, Some("origin")));
    assert_eq!(named(&data, "feature/open").kind, HealthKind::Branch);
}

#[test]
fn the_chosen_base_wins_and_an_unknown_one_is_ignored() {
    let repo = health();
    let git = repo.git();
    assert_eq!(read_health(&git, Some("feature/open"), NOW).unwrap().base.as_deref(), Some("feature/open"));
    assert_eq!(read_health(&git, Some("no/such"), NOW).unwrap().base.as_deref(), Some("origin/main"));
    let lone = Repo::new();
    lone.commit_file("one", "a.txt", "x\n");
    assert_eq!(read_health(&lone.git(), None, NOW).unwrap().base.as_deref(), Some("main"));
    lone.sh(&["branch", "-m", "work"]);
    let data = read_health(&lone.git(), None, NOW).unwrap();
    assert_eq!(data.base, None, "no branch has a common name");
    assert!(data.branches.iter().all(|branch| !branch.merged), "nothing is merged without a base");
}

#[test]
fn filters_count_and_order_the_rows() {
    let data = read(&health());
    let counts = count_filters(&data.branches);
    let count = |filter| counts.iter().find(|(each, _)| *each == filter).unwrap().1;
    assert_eq!(count(HealthFilter::All), data.branches.len());
    assert_eq!(count(HealthFilter::Gone), 1);
    assert_eq!(count(HealthFilter::Stale), 1);
    let view = HealthView::default();
    let shown = visible_branches(&data.branches, &view);
    assert!(shown.iter().all(|branch| branch.kind == HealthKind::Branch));
    assert_eq!(shown[0].name, "old/stale", "the oldest activity leads");
    let protected: Vec<&str> = shown.iter().rev().take(2).map(|branch| branch.name.as_str()).collect();
    assert!(
        protected.contains(&"main") && protected.contains(&"release/1.0"),
        "the branches that cannot go are last: {protected:?}"
    );
    let merged = visible_branches(&data.branches, &HealthView { filter: HealthFilter::Merged, ..view.clone() });
    assert!(merged.iter().all(|branch| branch.merged));
    let found = visible_branches(&data.branches, &HealthView { query: "  OPEN ".into(), ..view.clone() });
    assert_eq!(found.iter().map(|branch| branch.name.as_str()).collect::<Vec<_>>(), ["feature/open"]);
    // A tick on a row the filter hides, or on a branch that is protected, does not delete it.
    let ticked: HashSet<String> =
        ["refs/heads/old/stale", "refs/heads/main", "refs/heads/feature/open"].map(String::from).into();
    let only_stale = HealthView { filter: HealthFilter::Stale, ..view };
    assert_eq!(
        ticked_branches(&data.branches, &only_stale, &ticked)
            .iter()
            .map(|branch| branch.name.as_str())
            .collect::<Vec<_>>(),
        ["old/stale"]
    );
}

#[test]
fn protected_branches_block_the_whole_run() {
    let repo = health();
    let data = read(&repo);
    let items: Vec<DeleteItem> = ["main", "release/1.0", "feature/done"].iter().map(|name| item(&data, name)).collect();
    let blocked = deletion_blocked(&repo.git(), &items, data.base.as_deref()).unwrap();
    assert_eq!(blocked, "Nothing was deleted. main: checked out here; release/1.0: release branch.");
    assert_eq!(deletion_blocked(&repo.git(), &[], None).as_deref(), Some("No branches are selected."));
    assert_eq!(deletion_blocked(&repo.git(), &items[2..], data.base.as_deref()), None);
}

#[test]
fn local_branches_go_and_the_message_says_how_to_bring_back_an_unmerged_one() {
    let repo = health();
    let data = read(&repo);
    let items = [item(&data, "feature/done"), item(&data, "feature/local")];
    let result = delete_branches(&repo.git(), &items);
    assert!(result.ok() && result.deleted.len() == 2);
    assert!(
        result.message.starts_with("Deleted 2 branches. To bring one back: feature/local was at "),
        "{}",
        result.message
    );
    assert!(repo.sh(&["branch", "--list", "feature/done", "feature/local"]).is_empty());
}

#[test]
fn a_branch_that_moved_since_the_list_was_read_is_kept() {
    let repo = health();
    let data = read(&repo);
    let open = item(&data, "feature/open");
    repo.sh(&["checkout", "-q", "feature/open"]);
    repo.commit_file("later work", "later.txt", "later\n");
    repo.sh(&["checkout", "-q", "main"]);
    let result = delete_branches(&repo.git(), &[open, item(&data, "feature/done")]);
    assert!(!result.ok());
    assert_eq!(result.deleted.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(), ["feature/done"]);
    assert_eq!(result.skipped, ["feature/open: it has new commits since the list was read"]);
    assert!(
        result.message.starts_with("Deleted 1 of 2. feature/open: it has new commits since the list was read."),
        "{}",
        result.message
    );
    assert_eq!(repo.sh(&["branch", "--list", "feature/open"]).lines().count(), 1);
}

#[test]
fn a_branch_that_is_gone_is_skipped_and_not_an_error() {
    let repo = health();
    let data = read(&repo);
    let gone = item(&data, "feature/local");
    repo.sh(&["branch", "-q", "-D", "feature/local"]);
    let result = delete_branches(&repo.git(), &[gone]);
    assert_eq!(result.skipped, ["feature/local: it does not exist any more"]);
}

#[test]
fn a_remote_branch_is_deleted_on_the_remote() {
    let repo = health();
    let data = read(&repo);
    let remote = item(&data, "origin/feature/open");
    assert_eq!(remote.remote.as_deref(), Some("origin"));
    let result = delete_branches(&repo.git(), &[remote]);
    assert!(result.ok());
    assert_eq!(result.message, "Deleted 1 branch.");
    assert!(repo.sh(&["ls-remote", "--heads", "origin", "feature/open"]).is_empty());
}

#[test]
fn the_first_failed_remote_ends_the_run_but_local_branches_still_go() {
    let repo = health();
    branch_on_main(&repo, "feature/other", "other.txt", None);
    repo.sh(&["push", "-q", "-u", "origin", "feature/other"]);
    let data = read(&repo);
    repo.sh(&["remote", "set-url", "origin", "/nonexistent/path.git"]);
    let result = delete_branches(
        &repo.git(),
        &[item(&data, "origin/feature/open"), item(&data, "origin/feature/other"), item(&data, "feature/done")],
    );
    assert_eq!(result.deleted.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(), ["feature/done"]);
    assert!(
        result.skipped.len() == 1 && result.skipped[0].starts_with("origin/feature/open: "),
        "the run ended at the first remote: {:?}",
        result.skipped
    );
}

#[test]
fn a_remote_that_is_not_there_blocks_the_run() {
    let repo = health();
    let data = read(&repo);
    let mut stray = item(&data, "origin/feature/open");
    stray.name = "upstream/feature/open".into();
    stray.remote = Some("upstream".into());
    assert_eq!(
        deletion_blocked(&repo.git(), &[stray], data.base.as_deref()).as_deref(),
        Some("Nothing was deleted. upstream/feature/open: that remote no longer exists.")
    );
}

// The same questions and protection rules as the extension's own code (apps/macos/tools/call-core.mts, read only).

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize().unwrap()
}

fn call_core(module: &str, function: &str, args: &str) -> Option<String> {
    let script = project().join("apps/macos/tools/call-core.mts");
    if !script.is_file() || !project().join("apps/vscode/src/core/health/confirm.ts").is_file() {
        return None;
    }
    let mut command = Command::new("node");
    atlas_core::git::without_repo_env(&mut command);
    let out = command
        .args(["--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"])
        .args([script.to_str().unwrap(), module, function, args])
        .env("GIT_ATLAS_EXTENSION", project().join("apps/vscode"))
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[test]
fn protection_matches_the_extension() {
    let cases: [(&str, bool, bool, Option<&str>); 9] = [
        ("feature/x", true, false, None),
        ("feature/x", false, true, None),
        ("main", false, false, Some("main")),
        ("master", false, false, None),
        ("release/2.0", false, false, None),
        ("staging", false, false, None),
        ("develop", false, false, Some("main")),
        ("feature/y", false, false, Some("feature/y")),
        ("prod-fix", false, false, None),
    ];
    for (name, current, worktree, base) in cases {
        let base_json = base.map_or("null".to_string(), |base| format!("\"{base}\""));
        let args = format!(
            "[{{\"name\":\"{name}\",\"current\":{current},\"otherWorktree\":{worktree},\"baseName\":{base_json}}}]"
        );
        let Some(theirs) = call_core("core/health/protect.ts", "protectedReason", &args) else {
            return eprintln!("skipped: needs node and apps/vscode");
        };
        let ours = protected_reason(name, current, worktree, base)
            .map_or("null".to_string(), |reason| format!("\"{reason}\""));
        assert_eq!(ours, theirs, "{name}");
    }
}

fn json_string(text: &str) -> String {
    format!("{text:?}")
}

#[test]
fn the_delete_question_matches_the_extension() {
    let item = |name: &str, hash: &str, remote: Option<&str>, unmerged| DeleteItem {
        name: name.into(),
        hash: hash.into(),
        remote: remote.map(String::from),
        unmerged,
    };
    let sets: Vec<(Vec<DeleteItem>, Option<&str>)> = vec![
        (vec![item("a", "1", None, false)], Some("origin/main")),
        (vec![item("a", "1", None, true), item("b", "2", None, false)], None),
        (vec![item("origin/a", "1", Some("origin"), true)], Some("origin/main")),
        (
            (1..=10)
                .map(|n| {
                    item(
                        &format!("origin/b{n}"),
                        &n.to_string(),
                        Some(if n < 4 { "origin" } else { "upstream" }),
                        n % 2 == 0,
                    )
                })
                .collect(),
            Some("main"),
        ),
        ((1..=12).map(|n| item(&format!("local{n}"), &n.to_string(), None, true)).collect(), Some("main")),
    ];
    for (items, base) in sets {
        let json: Vec<String> = items
            .iter()
            .map(|item| {
                format!(
                    "{{\"name\":{},\"hash\":{},\"remote\":{},\"unmerged\":{}}}",
                    json_string(&item.name),
                    json_string(&item.hash),
                    item.remote.as_deref().map_or("null".to_string(), json_string),
                    item.unmerged
                )
            })
            .collect();
        let args = format!("[[{}],{}]", json.join(","), base.map_or("null".to_string(), json_string));
        let Some(theirs) = call_core("core/health/confirm.ts", "deletePrompt", &args) else {
            return eprintln!("skipped: needs node and apps/vscode");
        };
        let ours = delete_question(&items, base);
        let expected = format!(
            "{{\"message\":{},\"detail\":{},\"label\":{}}}",
            json_string(&ours.heading),
            json_string(&ours.detail),
            json_string(ours.verb)
        );
        let (a, b): (flat_json::Json, flat_json::Json) = (flat_json::parse(&expected), flat_json::parse(&theirs));
        assert_eq!(a, b, "ours: {expected}\ntheirs: {theirs}");
    }
}

/// A reader for the one flat object of strings the extension prints; the crate has no JSON dependency.
mod flat_json {
    pub type Json = Vec<(String, String)>;

    pub fn parse(text: &str) -> Json {
        let mut pairs = Vec::new();
        let mut chars = text.trim().trim_start_matches('{').trim_end_matches('}').chars().peekable();
        let string = |chars: &mut std::iter::Peekable<std::str::Chars>| {
            let mut out = String::new();
            assert_eq!(chars.next(), Some('"'));
            while let Some(c) = chars.next() {
                match c {
                    '"' => break,
                    '\\' => match chars.next() {
                        Some('n') => out.push('\n'),
                        Some('t') => out.push('\t'),
                        Some('u') => {
                            let hex: String = (0..4).filter_map(|_| chars.next()).collect();
                            out.push(char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap());
                        }
                        Some(other) => out.push(other),
                        None => break,
                    },
                    c => out.push(c),
                }
            }
            out
        };
        while chars.peek().is_some() {
            let key = string(&mut chars);
            assert_eq!(chars.next(), Some(':'));
            let value = string(&mut chars);
            pairs.push((key, value));
            if chars.peek() == Some(&',') {
                chars.next();
            }
        }
        pairs.sort();
        pairs
    }
}
