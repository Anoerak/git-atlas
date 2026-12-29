// Runs the extension's own reflog code (apps/macos/tools/dump-reflog.mts, read only) on a reflog text, once for every point of the
// history, and compares what it makes of it with what the Rust port makes of the same lines.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::reflog::{ReflogEntry, UndoPlan, entry_text, plan_undo, read_entries};

use super::parity::{list, option, quote};

const COMPARE: &str = r#"
const fs = require('fs'), assert = require('assert')
const strip = v => Array.isArray(v) ? v.map(strip)
  : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).filter(([, x]) => x !== null && x !== undefined).map(([k, x]) => [k, strip(x)]))
  : v
const [theirs, ours] = process.argv.slice(1)
// The only wording that differs on purpose: Linux has pages where macOS has tabs.
const a = JSON.parse(fs.readFileSync(ours, 'utf8')), b = JSON.parse(fs.readFileSync(theirs, 'utf8').replaceAll('Changes tab', 'Changes page'))
assert.strictEqual(a.length, b.length, 'number of points')
a.forEach((x, i) => assert.deepStrictEqual(strip(x), strip(b[i]), 'at point ' + i))
"#;

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize().unwrap()
}

pub fn available() -> bool {
    let node = Command::new("node").arg("--version").output().map(|out| out.status.success()).unwrap_or(false);
    let found = project().join("apps/macos/tools/dump-reflog.mts").is_file()
        && project().join("apps/vscode/src/core/reflog/undo-plan.ts").is_file();
    if !(node && found) {
        eprintln!("skipped: needs node, apps/vscode and apps/macos/tools/dump-reflog.mts");
    }
    node && found
}

fn node(args: &[&str]) -> std::process::Output {
    let mut command = Command::new("node");
    atlas_core::git::without_repo_env(&mut command);
    command
        .args(["--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"])
        .args(args)
        .env("GIT_ATLAS_EXTENSION", project().join("apps/vscode"))
        .output()
        .unwrap()
}

fn entry_json(entry: &ReflogEntry) -> String {
    format!(
        "{{\"hash\":{},\"time\":{},\"subject\":{},\"kind\":{},\"branch\":{},\"restorable\":{}}}",
        quote(&entry.hash),
        entry.time,
        quote(&entry.subject),
        quote(entry.kind.name()),
        option(&entry.branch),
        entry.restorable
    )
}

fn plan_json(plan: &UndoPlan) -> String {
    format!(
        "{{\"mode\":{},\"title\":{},\"detail\":{},\"hash\":{},\"ref\":{}}}",
        quote(plan.mode.name()),
        quote(&plan.title),
        quote(&plan.detail),
        quote(&plan.hash),
        option(&plan.branch)
    )
}

/// One answer per line of the text: the first lines are dropped one at a time, as the dump does.
fn ours(text: &str, current: Option<&str>) -> String {
    let lines: Vec<&str> = text.split('\n').filter(|line| !line.is_empty()).collect();
    let answers: Vec<String> = (0..lines.len())
        .map(|skip| {
            let entries = read_entries(&lines[skip..].join("\n"), current);
            let (plan, reason) = match plan_undo(&entries) {
                Ok(plan) => (plan_json(&plan), "null".to_string()),
                Err(reason) => ("null".to_string(), quote(&reason)),
            };
            let texts = list(entries.iter().map(|entry| quote(&entry_text(entry.kind, &entry.subject))).collect());
            format!(
                "{{\"entries\":{},\"plan\":{plan},\"reason\":{reason},\"text\":{texts}}}",
                list(entries.iter().map(entry_json).collect())
            )
        })
        .collect();
    list(answers)
}

/// Panics with the difference when the extension reads or plans any point of this reflog differently.
pub fn same_reflog(text: &str, current: Option<&str>, label: &str) {
    let work = std::env::temp_dir().join(format!("atlas-reflog-parity-{}-{}", std::process::id(), label));
    std::fs::create_dir_all(&work).unwrap();
    let input = work.join("reflog.txt");
    std::fs::write(&input, text).unwrap();
    let dump = node(&[
        project().join("apps/macos/tools/dump-reflog.mts").to_str().unwrap(),
        input.to_str().unwrap(),
        current.unwrap_or(""),
    ]);
    assert!(dump.status.success(), "{label}: the extension failed: {}", String::from_utf8_lossy(&dump.stderr));
    let (theirs_file, ours_file) = (work.join("dump.json"), work.join("ours.json"));
    std::fs::write(&theirs_file, &dump.stdout).unwrap();
    std::fs::write(&ours_file, ours(text, current)).unwrap();
    let compare = node(&["-e", COMPARE, theirs_file.to_str().unwrap(), ours_file.to_str().unwrap()]);
    let ok = compare.status.success();
    let said = String::from_utf8_lossy(&compare.stderr).into_owned();
    if ok {
        let _ = std::fs::remove_dir_all(&work);
    }
    assert!(ok, "{label}: differs from the extension (files in {}):\n{said}", work.display());
}
