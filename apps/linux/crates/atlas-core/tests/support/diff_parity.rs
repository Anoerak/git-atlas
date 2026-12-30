// Runs the VS Code extension's own code (apps/vscode/src/core/diff/parse-patch.ts and core/format/file-tree.ts, read only) on what this
// crate parsed or built and compares the two: a diff's hunks and its side by side rows, the folder tree of a change list, and the order
// file names sort in.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::diff_model::{DiffHunk, DiffLine, DiffLineKind, FileDiff};
use atlas_core::file_tree::{TreeNode, TreeRow, build_file_tree, dir_paths, natural_cmp, visible_rows};
use atlas_core::split_diff::split_rows;
use atlas_core::status::{ChangeStatus, FileChange};

use super::parity::{list, quote};

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize().unwrap()
}

fn extension() -> PathBuf {
    project().join("apps/vscode")
}

/// False where node or the extension is missing, so the tests say so and stop.
pub fn available() -> bool {
    let node = Command::new("node").arg("--version").output().map(|out| out.status.success()).unwrap_or(false);
    let found = extension().join("src/core/diff/parse-patch.ts").is_file()
        && extension().join("src/core/format/file-tree.ts").is_file()
        && project().join("apps/macos/tools/dump-tree.mts").is_file();
    if !(node && found) {
        eprintln!("skipped: needs node, apps/vscode and apps/macos/tools/dump-tree.mts");
    }
    node && found
}

fn node(args: &[&str]) -> std::process::Output {
    // The extension starts git itself, so it must not inherit a hook's index either.
    let mut command = Command::new("node");
    atlas_core::git::without_repo_env(&mut command);
    command
        .args(["--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"])
        .args(args)
        .env("GIT_ATLAS_EXTENSION", extension())
        .output()
        .unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("atlas-diff-parity-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_script(script: &str, files: &[(&str, String)], label: &str) -> String {
    let dir = scratch(label);
    let mut args = vec!["-e".to_string(), script.to_string()];
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
        args.push(dir.join(name).to_string_lossy().into_owned());
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = node(&args);
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{label}: differs from the extension (files in {}):\n{said}", dir.display());
    let _ = std::fs::remove_dir_all(&dir);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn line_json(line: &DiffLine) -> String {
    let kind = match line.kind {
        DiffLineKind::Added => "add",
        DiffLineKind::Removed => "del",
        _ => "context",
    };
    let number = |n: Option<u32>| n.map_or("null".to_string(), |n| n.to_string());
    format!(
        "{{\"kind\":\"{kind}\",\"oldNo\":{},\"newNo\":{},\"text\":{}}}",
        number(line.old_number),
        number(line.new_number),
        quote(&line.text)
    )
}

// The extension's parser leaves the "no newline" marker out of the lines, so the lines are compared without it.
fn hunk_json(hunk: &DiffHunk) -> String {
    let kept = DiffHunk {
        lines: hunk.lines.iter().filter(|l| l.kind != DiffLineKind::Note).cloned().collect(),
        ..hunk.clone()
    };
    let header =
        if hunk.section.is_empty() { hunk.header.clone() } else { format!("{} {}", hunk.header, hunk.section) };
    let side = |line: &Option<DiffLine>| line.as_ref().map_or("null".to_string(), line_json);
    let split = split_rows(&kept)
        .iter()
        .map(|row| format!("{{\"left\":{},\"right\":{}}}", side(&row.left), side(&row.right)))
        .collect();
    format!(
        "{{\"header\":{},\"lines\":{},\"split\":{}}}",
        quote(&header),
        list(kept.lines.iter().map(line_json).collect()),
        list(split)
    )
}

const DIFFS: &str = r#"
const fs = require('fs'), assert = require('assert')
const cases = JSON.parse(fs.readFileSync(process.argv[1], 'utf8'))
const run = async () => {
  const { parsePatch, splitRows } = await import(require('url').pathToFileURL(require('path').join(process.env.GIT_ATLAS_EXTENSION, 'src/core/diff/parse-patch.ts')).href)
  const line = l => ({ kind: l.kind, oldNo: l.oldNo ?? null, newNo: l.newNo ?? null, text: l.text })
  for (const c of cases) {
    const patch = parsePatch(c.text, 1000000)
    const theirs = patch.hunks.map(h => ({ header: h.header, lines: h.lines.map(line), split: splitRows(h.lines).map(r => ({ left: r.left ? line(r.left) : null, right: r.right ? line(r.right) : null })) }))
    assert.deepStrictEqual(c.hunks, theirs, c.label)
    assert.strictEqual(patch.truncated, false, c.label)
  }
  console.log(cases.length)
}
run().catch(e => { console.error(e.message.slice(0, 3000)); process.exit(1) })
"#;

/// Each case is the text of one file's `git diff` and what this crate parsed from it. Returns how many cases the extension agreed on.
pub fn same_diffs(cases: &[(String, String, FileDiff)], label: &str) -> usize {
    let items = cases
        .iter()
        .map(|(name, text, diff)| {
            format!(
                "{{\"label\":{},\"text\":{},\"hunks\":{}}}",
                quote(name),
                quote(text),
                list(diff.hunks.iter().map(hunk_json).collect())
            )
        })
        .collect();
    run_script(DIFFS, &[("cases.json", list(items))], label).trim().parse().unwrap()
}

fn tree_line(row: &TreeRow) -> String {
    let count = |n: Option<u32>| n.map_or("-".to_string(), |n| n.to_string());
    match &row.node {
        TreeNode::Dir(dir) => {
            let indexes: Vec<String> = dir.file_indexes.iter().map(usize::to_string).collect();
            format!(
                "{} d {} {} {} {} {}",
                row.depth,
                dir.name,
                dir.path,
                indexes.join(","),
                count(dir.additions),
                count(dir.deletions)
            )
        }
        TreeNode::File(file) => format!("{} f {}", row.depth, file.index),
    }
}

/// Runs apps/macos/tools/dump-tree.mts, which has the extension build a tree from a fixed list of files, and checks that this
/// crate builds the same whole tree, the same tree with two folders folded, and the same folder paths. Returns the number of files.
pub fn same_tree() -> usize {
    let dump = node(&[project().join("apps/macos/tools/dump-tree.mts").to_str().unwrap()]);
    assert!(dump.status.success(), "the extension failed: {}", String::from_utf8_lossy(&dump.stderr));
    let text = String::from_utf8(dump.stdout).unwrap();
    // The script prints one JSON object; its lists are read with node itself to avoid a JSON parser here.
    let dir = scratch("tree");
    std::fs::write(dir.join("dump.json"), &text).unwrap();
    let read = |key: &str| {
        let out = node(&[
            "-e",
            &format!(
                "const d=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));console.log(JSON.stringify(d.{key}))"
            ),
            dir.join("dump.json").to_str().unwrap(),
        ]);
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let entries = read("entries");
    let files: Vec<FileChange> = serde_like_entries(&entries)
        .into_iter()
        .map(|(path, additions, deletions)| FileChange {
            path,
            old_path: None,
            status: ChangeStatus::M,
            additions,
            deletions,
        })
        .collect();
    let tree = build_file_tree(&files);
    let lines = |rows: Vec<TreeRow>| list(rows.iter().map(|row| quote(&tree_line(row))).collect());
    assert_eq!(lines(visible_rows(&tree, &|_| false, 0)), read("open"), "the whole tree");
    let folded = ["src/rate-limit/", "docs/guide/"];
    assert_eq!(
        lines(visible_rows(&tree, &|dir| folded.contains(&dir.path.as_str()), 0)),
        read("folded"),
        "with two folders folded"
    );
    assert_eq!(list(dir_paths(&tree).iter().map(|p| quote(p)).collect()), read("folders"), "the folder paths");
    let _ = std::fs::remove_dir_all(&dir);
    files.len()
}

// `[["path",4,1],["other",null,null]]` as tuples. The paths in the fixed list have no quotes or commas.
fn serde_like_entries(text: &str) -> Vec<(String, Option<u32>, Option<u32>)> {
    let inner = text.trim().trim_start_matches('[').trim_end_matches(']');
    inner
        .split("],[")
        .map(|entry| {
            let parts: Vec<&str> = entry.trim_matches(|c| c == '[' || c == ']').splitn(3, ',').collect();
            let count = |s: &str| s.parse().ok();
            (parts[0].trim_matches('"').to_string(), count(parts[1]), count(parts[2]))
        })
        .collect()
}

const COLLATION: &str = r#"
const fs = require('fs')
const names = JSON.parse(fs.readFileSync(process.argv[1], 'utf8'))
const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })
console.log(JSON.stringify([...names].sort((a, b) => collator.compare(a, b))))
"#;

/// Sorts `names` with the collator the extension sorts file names with and with `natural_cmp`, and returns the first place where the
/// two orders differ, if they do.
pub fn collation_difference(names: &[String]) -> Option<String> {
    let json = list(names.iter().map(|n| quote(n)).collect());
    let theirs = run_script(COLLATION, &[("names.json", json)], "collation");
    let mut ours = names.to_vec();
    ours.sort_by(|a, b| natural_cmp(a, b));
    let ours = list(ours.iter().map(|n| quote(n)).collect());
    (ours != theirs.trim()).then(|| {
        let (o, t): (Vec<&str>, Vec<&str>) = (ours.split("\",\"").collect(), theirs.trim().split("\",\"").collect());
        let at = o.iter().zip(&t).position(|(a, b)| a != b).unwrap_or(0);
        format!("position {at}: ours {:?}, theirs {:?}", &o[at..(at + 3).min(o.len())], &t[at..(at + 3).min(t.len())])
    })
}
