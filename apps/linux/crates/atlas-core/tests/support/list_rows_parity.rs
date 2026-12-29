// Runs the extension's own list rows and date headings (apps/linux/tools/dump-list-rows.mts, which reads apps/vscode) on graph rows and
// compares what it makes of them with what this crate makes of the same rows. Both sides use the same zone: the tool is started with
// the TZ it is given and the Rust side is given the matching offset.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use atlas_core::GraphData;
use atlas_core::buckets::bucket_of;
use atlas_core::list_rows::{ListContext, ListRow, ViewOptions, build_list_rows};

use super::parity::{graph_json, list, quote};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize().unwrap()
}

fn script() -> PathBuf {
    project().join("apps/linux/tools/dump-list-rows.mts")
}

pub fn available() -> bool {
    let node = Command::new("node").arg("--version").output().map(|out| out.status.success()).unwrap_or(false);
    let found = script().is_file() && project().join("apps/vscode/src/core/graph/list-rows.ts").is_file();
    if !(node && found) {
        eprintln!("skipped: needs node, apps/vscode and apps/linux/tools/dump-list-rows.mts");
    }
    node && found
}

pub struct Case {
    pub name: String,
    pub view: ViewOptions,
    pub context: ListContext,
}

fn words(rows: &[ListRow]) -> Vec<String> {
    rows.iter()
        .map(|row| match row {
            ListRow::Commit(row) => format!("c:{}", row.hash),
            ListRow::Run { id, rows } => format!("run:{id}:{}", rows.len()),
            ListRow::Sep { label, count, segments } => format!("sep:{label}:{count}:{}", segments.len()),
        })
        .collect()
}

fn set(items: &std::collections::HashSet<String>) -> String {
    let mut sorted: Vec<&String> = items.iter().collect();
    sorted.sort();
    list(sorted.into_iter().map(|item| quote(item)).collect())
}

fn text(value: &Option<String>) -> String {
    value.as_deref().map_or("null".into(), quote)
}

/// What the extension makes of the same rows. `tz` is the zone the tool runs in; None leaves the zone of this machine.
pub fn same_as_extension(
    graph: &GraphData,
    cases: &[Case],
    dates: &[(i64, i64)],
    zone: &dyn Fn(i64) -> i64,
    tz: Option<&str>,
    label: &str,
) {
    let case_json = cases.iter().map(|case| {
        let (view, context) = (&case.view, &case.context);
        format!(
            "{{\"name\":{},\"view\":{{\"collapseRuns\":{},\"runLength\":{},\"separators\":{}}},\"context\":{{\"now\":{},\"selected\":{},\"headHash\":{},\"pinned\":{},\"expanded\":{}}}}}",
            quote(&case.name), view.collapse_runs, view.run_length, view.separators, context.now * 1000, text(&context.selected), text(&context.head_hash),
            set(&context.pinned), set(&context.expanded)
        )
    });
    let date_json = dates.iter().map(|(epoch, now)| format!("{{\"epoch\":{epoch},\"nowMs\":{}}}", now * 1000));
    let input = format!(
        "{{\"graph\":{},\"cases\":{},\"buckets\":{}}}",
        graph_json(graph),
        list(case_json.collect()),
        list(date_json.collect())
    );
    let file = std::env::temp_dir().join(format!(
        "atlas-list-rows-{}-{}.json",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&file, input).unwrap();
    let mut command = Command::new("node");
    atlas_core::git::without_repo_env(&mut command);
    command
        .args(["--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"])
        .arg(script())
        .arg(&file)
        .env("GIT_ATLAS_EXTENSION", project().join("apps/vscode"))
        .env("LC_ALL", "en_US.UTF-8");
    if let Some(tz) = tz {
        command.env("TZ", tz);
    }
    let out = command.output().unwrap();
    let _ = fs::remove_file(&file);
    assert!(out.status.success(), "{label}: {}", String::from_utf8_lossy(&out.stderr));
    let printed = String::from_utf8(out.stdout).unwrap();
    let mut lines = printed.lines();
    for case in cases {
        let theirs = lines.next().unwrap_or_default();
        let ours = format!(
            "case\t{}\t{}",
            case.name,
            words(&build_list_rows(&graph.rows, &case.view, &case.context, zone)).join("\t")
        );
        assert_eq!(ours.trim_end(), theirs.trim_end(), "{label}: {}", case.name);
    }
    for (epoch, now) in dates {
        let theirs = lines.next().unwrap_or_default();
        let bucket = bucket_of(*epoch, *now, zone);
        assert_eq!(
            format!("bucket\t{}\t{}", bucket.rank, bucket.label),
            theirs,
            "{label}: the heading of {epoch} seen at {now}"
        );
    }
}
