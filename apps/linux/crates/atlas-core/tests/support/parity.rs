// Runs the VS Code extension's own code (apps/macos/tools/dump-core.mts, read only) on a repository and compares what it computes
// with what this crate computes: graph rows, lanes, badges and the parts of the status that the rows depend on.
#![allow(dead_code)]

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::badges::BadgeKind;
use atlas_core::rebase_progress::{RebaseProgress, RebaseReason};
use atlas_core::status::{ChangeStatus, FileChange, ParsedStatus};
use std::collections::HashSet;

use atlas_core::focus::{base_tip, focus_keys as lane_keys_of, focus_set};
use atlas_core::lane_paths::{LaneGeometry, LanePath, PathCmd, row_paths};
use atlas_core::{BranchFilter, GraphData, GraphFilter, RefsData, SegmentKind};

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize().unwrap()
}

fn script() -> PathBuf {
    project().join("apps/macos/tools/dump-core.mts")
}

fn extension() -> PathBuf {
    project().join("apps/vscode")
}

/// False where node or the extension is missing, so the tests say so and stop.
pub fn available() -> bool {
    let node = Command::new("node").arg("--version").output().map(|out| out.status.success()).unwrap_or(false);
    let found = script().is_file() && extension().join("src/host/git/read-graph.ts").is_file();
    if !(node && found) {
        eprintln!("skipped: needs node and apps/vscode with apps/macos/tools/dump-core.mts");
    }
    node && found
}

pub fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn option(text: &Option<String>) -> String {
    text.as_deref().map_or("null".into(), quote)
}

pub fn list(items: Vec<String>) -> String {
    format!("[{}]", items.join(","))
}

fn kind(kind: SegmentKind) -> &'static str {
    match kind {
        SegmentKind::Through => "through",
        SegmentKind::Into => "in",
        SegmentKind::Out => "out",
    }
}

fn badge_kind(kind: BadgeKind) -> &'static str {
    match kind {
        BadgeKind::Head => "head",
        BadgeKind::Local => "local",
        BadgeKind::Remote => "remote",
        BadgeKind::Tag => "tag",
        BadgeKind::Stash => "stash",
    }
}

pub fn graph_json(graph: &GraphData) -> String {
    let rows = graph.rows.iter().map(|row| {
        let segments = row.lane.segments.iter().map(|s| {
            format!(
                "{{\"kind\":{},\"from\":{},\"to\":{},\"color\":{},\"dashed\":{},\"via\":{}}}",
                quote(kind(s.kind)), s.from, s.to, s.color, s.dashed, quote(&s.via)
            )
        });
        let badges = row.badges.iter().map(|b| {
            format!(
                "{{\"label\":{},\"kind\":{},\"both\":{},\"remote\":{}}}",
                quote(&b.label), quote(badge_kind(b.kind)), b.both, option(&b.remote)
            )
        });
        let wip = row.wip.map_or("null".into(), |w| format!("{{\"staged\":{},\"changed\":{},\"untracked\":{}}}", w.staged, w.changed, w.untracked));
        format!(
            "{{\"hash\":{},\"parents\":{},\"subject\":{},\"authorName\":{},\"avatar\":{},\"authorTime\":{},\"badges\":{},\"lane\":{{\"column\":{},\"color\":{},\"merge\":{},\"segments\":{}}},\"wip\":{}}}",
            quote(&row.hash), list(row.parents.iter().map(|p| quote(p)).collect()), quote(&row.subject), quote(&row.author_name),
            quote(&row.avatar), row.author_time, list(badges.collect()), row.lane.column, row.lane.color, row.lane.merge,
            list(segments.collect()), wip
        )
    });
    format!(
        "{{\"rows\":{},\"laneCount\":{},\"hasMore\":{},\"headHash\":{},\"headName\":{}}}",
        list(rows.collect()),
        graph.lane_count,
        graph.has_more,
        option(&graph.head_hash),
        option(&graph.head_name)
    )
}

fn number(value: f32) -> String {
    value.to_string()
}

// The path text the extension writes: `M13 0V28`, `M41 0C41 14 27 0 27 14`.
fn path_text(cmds: &[PathCmd]) -> String {
    let mut text = String::new();
    let mut x = 0.0;
    for cmd in cmds {
        match *cmd {
            PathCmd::Move(a, b) => {
                x = a;
                write!(text, "M{} {}", number(a), number(b)).unwrap();
            }
            PathCmd::Line(a, b) => {
                assert_eq!(a, x, "the extension only draws straight lines up and down");
                write!(text, "V{}", number(b)).unwrap();
            }
            PathCmd::Cubic(a, b, c, d, e, f) => {
                x = e;
                write!(text, "C{} {} {} {} {} {}", number(a), number(b), number(c), number(d), number(e), number(f))
                    .unwrap();
            }
        }
    }
    text
}

fn paths(items: &[LanePath]) -> String {
    list(
        items
            .iter()
            .map(|p| {
                format!(
                    "{{\"d\":{},\"color\":{},\"dashed\":{},\"focus\":{}}}",
                    quote(&path_text(&p.cmds)),
                    p.color,
                    p.dashed,
                    p.lit
                )
            })
            .collect(),
    )
}

// The lanes of the first row and of the middle one stand for a branch in focus.
pub fn focus_keys(graph: &GraphData) -> HashSet<String> {
    let rows = &graph.rows;
    [0, rows.len() / 2]
        .iter()
        .filter_map(|&i| rows.get(i))
        .flat_map(|row| row.lane.segments.iter().map(|s| s.via.clone()))
        .collect()
}

pub fn paths_json(graph: &GraphData) -> String {
    let geometry = LaneGeometry::default();
    let focus = focus_keys(graph);
    let mut keys: Vec<&String> = focus.iter().collect();
    keys.sort();
    let rows = graph
        .rows
        .iter()
        .map(|row| {
            format!(
                "{{\"plain\":{},\"focused\":{}}}",
                paths(&row_paths(&geometry, &row.lane, None)),
                paths(&row_paths(&geometry, &row.lane, Some(&focus)))
            )
        })
        .collect();
    format!("{{\"focus\":{},\"rows\":{}}}", list(keys.into_iter().map(|k| quote(k)).collect()), list(rows))
}

fn sorted(items: impl IntoIterator<Item = String>) -> String {
    let mut items: Vec<String> = items.into_iter().collect();
    items.sort();
    list(items.iter().map(|item| quote(item)).collect())
}

// The commits each branch and remote branch would light up, and the base they are measured against.
pub fn focus_json(graph: &GraphData, refs: &RefsData) -> String {
    let base = base_tip(refs).map(|(_, hash)| hash);
    let branches = list(
        refs.branches.iter().map(|b| format!("{{\"name\":{},\"hash\":{}}}", quote(&b.name), quote(&b.hash))).collect(),
    );
    let cases = refs
        .branches
        .iter()
        .chain(&refs.remotes)
        .map(|record| {
            let set = focus_set(&graph.rows, &record.hash, base, record.current);
            let keys = lane_keys_of(&set);
            format!(
                "{{\"tip\":{},\"current\":{},\"set\":{},\"keys\":{}}}",
                quote(&record.hash),
                record.current,
                sorted(set),
                sorted(keys)
            )
        })
        .collect();
    format!("{{\"base\":{},\"branches\":{branches},\"cases\":{}}}", base.map_or("null".into(), quote), list(cases))
}

fn changes(items: &[FileChange]) -> String {
    list(
        items
            .iter()
            .map(|c| {
                let status = match c.status {
                    ChangeStatus::M => "M",
                    ChangeStatus::A => "A",
                    ChangeStatus::D => "D",
                    ChangeStatus::R => "R",
                    ChangeStatus::C => "C",
                    ChangeStatus::T => "T",
                    ChangeStatus::U => "U",
                    ChangeStatus::X => "X",
                };
                let count = |value: Option<u32>| value.map_or("null".to_string(), |n| n.to_string());
                format!(
                    "{{\"path\":{},\"oldPath\":{},\"status\":{},\"additions\":{},\"deletions\":{}}}",
                    quote(&c.path),
                    option(&c.old_path),
                    quote(status),
                    count(c.additions),
                    count(c.deletions)
                )
            })
            .collect(),
    )
}

fn rebase_json(rebase: &Option<RebaseProgress>) -> String {
    let Some(p) = rebase else { return "null".to_string() };
    let reason = match p.reason {
        RebaseReason::Conflict => "conflict",
        RebaseReason::Edit => "edit",
        RebaseReason::Failed => "failed",
    };
    format!(
        "{{\"step\":{},\"total\":{},\"branch\":{},\"onto\":{},\"stoppedHash\":{},\"stoppedSubject\":{},\"reason\":\"{reason}\",\"autostash\":{}}}",
        p.step,
        p.total,
        option(&p.branch),
        quote(&p.onto),
        option(&p.stopped_hash),
        quote(&p.stopped_subject),
        p.autostash
    )
}

pub fn status_json(status: &ParsedStatus) -> String {
    let operation = status.operation.map_or("null".to_string(), |kind| quote(kind.name()));
    format!(
        "{{\"branch\":{},\"upstream\":{},\"ahead\":{},\"behind\":{},\"headHash\":{},\"operation\":{operation},\"rebase\":{},\"staged\":{},\"changed\":{},\"untracked\":{},\"conflicted\":{}}}",
        option(&status.branch),
        option(&status.upstream),
        status.ahead,
        status.behind,
        option(&status.head_hash),
        rebase_json(&status.rebase),
        changes(&status.staged),
        changes(&status.changed),
        changes(&status.untracked),
        changes(&status.conflicted)
    )
}

pub fn filter_json(filter: &GraphFilter) -> String {
    let branches = match &filter.branches {
        BranchFilter::All => "\"all\"".to_string(),
        BranchFilter::Only(names) => list(names.iter().map(|n| quote(n)).collect()),
    };
    format!(
        "{{\"branches\":{branches},\"remotes\":{},\"tags\":{},\"stashes\":{},\"firstParent\":{}}}",
        filter.remotes, filter.tags, filter.stashes, filter.first_parent
    )
}

const COMPARE: &str = r#"
const fs = require('fs'), assert = require('assert')
const strip = v => Array.isArray(v) ? v.map(strip)
  : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).filter(([, x]) => x !== null && x !== undefined).map(([k, x]) => [k, strip(x)]))
  : v
const [dump, graph, status, pathsFile, focusFile] = process.argv.slice(1)
const theirs = JSON.parse(fs.readFileSync(dump, 'utf8'))
const change = c => ({ path: c.path, oldPath: c.oldPath, status: c.status, additions: c.additions, deletions: c.deletions })
const theirStatus = Object.fromEntries(['branch', 'upstream', 'ahead', 'behind', 'headHash', 'operation', 'rebase'].map(k => [k, theirs.status[k]]))
for (const k of ['staged', 'changed', 'untracked', 'conflicted']) theirStatus[k] = theirs.status[k].map(change)
const run = async () => {
  assert.deepStrictEqual(strip(JSON.parse(fs.readFileSync(graph, 'utf8'))), strip(theirs.graph))
  assert.deepStrictEqual(strip(JSON.parse(fs.readFileSync(status, 'utf8'))), strip(theirStatus))
  const { rowPaths } = await import(require('url').pathToFileURL(require('path').join(process.env.GIT_ATLAS_EXTENSION, 'src/core/graph/geometry.ts')).href)
  const ours = JSON.parse(fs.readFileSync(pathsFile, 'utf8'))
  const geometry = { rowHeight: 28, laneWidth: 14, padding: 6 }
  const focus = new Set(ours.focus)
  const rows = theirs.graph.rows.map(row => ({ plain: rowPaths(geometry, row.lane), focused: rowPaths(geometry, row.lane, focus) }))
  assert.deepStrictEqual(ours.rows, rows)
  const { focusSet, focusKeys, baseTip } = await import(require('url').pathToFileURL(require('path').join(process.env.GIT_ATLAS_EXTENSION, 'src/core/graph/focus.ts')).href)
  const f = JSON.parse(fs.readFileSync(focusFile, 'utf8'))
  const base = baseTip({ branches: f.branches })?.hash ?? null
  assert.strictEqual(f.base, base)
  for (const c of f.cases) {
    const set = focusSet(theirs.graph.rows, c.tip, base, c.current)
    assert.deepStrictEqual([...set].sort(), c.set, 'focus set of ' + c.tip)
    assert.deepStrictEqual([...focusKeys(set)].sort(), c.keys, 'focus keys of ' + c.tip)
  }
}
run().catch(e => { console.error(e.message.slice(0, 3000)); process.exit(1) })
"#;

/// Panics with the difference when the extension's graph rows or status differ from `ours`.
pub fn same_as_extension(
    repo: &Path,
    filter: &GraphFilter,
    limit: usize,
    graph: &GraphData,
    status: &ParsedStatus,
    refs: &RefsData,
    label: &str,
) {
    let work =
        std::env::temp_dir().join(format!("atlas-parity-{}-{}", std::process::id(), label.replace([' ', '/'], "-")));
    std::fs::create_dir_all(&work).unwrap();
    let env: Vec<(&str, &str)> = super::ENV.to_vec();
    let node = |args: &[&str]| {
        // The extension starts git itself, so it must not inherit a hook's index either.
        let mut command = Command::new("node");
        atlas_core::git::without_repo_env(&mut command);
        command
            .args(["--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"])
            .args(args)
            .envs(env.iter().copied())
            .env("GIT_ATLAS_EXTENSION", extension())
            .env("GIT_BINARY", "/usr/bin/git")
            .output()
            .unwrap()
    };
    let dump = node(&[script().to_str().unwrap(), repo.to_str().unwrap(), &filter_json(filter), &limit.to_string()]);
    assert!(dump.status.success(), "{label}: the extension failed: {}", String::from_utf8_lossy(&dump.stderr));
    let files = [
        ("dump.json", String::from_utf8(dump.stdout).unwrap()),
        ("graph.json", graph_json(graph)),
        ("status.json", status_json(status)),
        ("paths.json", paths_json(graph)),
        ("focus.json", focus_json(graph, refs)),
    ];
    for (name, text) in &files {
        std::fs::write(work.join(name), text).unwrap();
    }
    let compare = node(&[
        "-e",
        COMPARE,
        work.join("dump.json").to_str().unwrap(),
        work.join("graph.json").to_str().unwrap(),
        work.join("status.json").to_str().unwrap(),
        work.join("paths.json").to_str().unwrap(),
        work.join("focus.json").to_str().unwrap(),
    ]);
    let ok = compare.status.success();
    let said = String::from_utf8_lossy(&compare.stderr).into_owned();
    if ok {
        let _ = std::fs::remove_dir_all(&work);
    }
    assert!(ok, "{label}: differs from the extension (files in {}):\n{said}", work.display());
}
