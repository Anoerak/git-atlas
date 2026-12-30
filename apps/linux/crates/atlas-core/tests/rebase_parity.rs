// Runs the VS Code extension's own rebase code (apps/vscode/src/core/rebase, read only) through apps/macos/tools/dump-rebase.mts on
// fixed commits and edits, applies the same edits to this crate's plan and compares the order, the actions, the messages, the steps,
// the groups, the reason a plan cannot start, the summary, the todo text, and what the page draws: the rows, the headline and the tags.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use atlas_core::rebase_model::{CommitIndex, PlanStep, RebaseAction, RebaseCommit, RebaseKind, index_commits};
use atlas_core::rebase_plan::RebasePlan;
use atlas_core::rebase_rows::{RowKind, RowModel, RowStatus};
use atlas_core::rebase_text::{SummaryInput, SummaryTag, headline, summary_tags};
use atlas_core::rebase_todo::build_todo;

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize().unwrap()
}

fn extension() -> PathBuf {
    project().join("apps/vscode")
}

fn dump_tool() -> PathBuf {
    project().join("apps/macos/tools/dump-rebase.mts")
}

/// False where node or the extension is missing, so the test says so and stops.
fn available() -> bool {
    let node = Command::new("node").arg("--version").output().map(|out| out.status.success()).unwrap_or(false);
    let found = extension().join("src/core/rebase/plan.ts").is_file() && dump_tool().is_file();
    if !(node && found) {
        eprintln!("skipped: needs node, apps/vscode and apps/macos/tools/dump-rebase.mts");
    }
    node && found
}

fn node(args: &[&str], input: Option<&[u8]>) -> String {
    use std::io::Write;
    let mut command = Command::new("node");
    atlas_core::git::without_repo_env(&mut command);
    let mut child = command
        .args(["--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"])
        .args(args)
        .env("GIT_ATLAS_EXTENSION", extension())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let input = input.map(<[u8]>::to_vec);
    let writer = std::thread::spawn(move || {
        if let Some(bytes) = input {
            stdin.write_all(&bytes).unwrap();
        }
    });
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(out.status.success(), "node failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

// The dump as lines of tab separated fields, free text in hex, and each result in the one canonical JSON form both sides write:
// keys sorted, no spaces.
const LINES: &str = r#"
const d = JSON.parse(require('fs').readFileSync(0, 'utf8'))
const hex = (s) => Buffer.from(String(s ?? ''), 'utf8').toString('hex')
const canon = (v) => Array.isArray(v) ? '[' + v.map(canon).join(',') + ']'
  : v && typeof v === 'object' ? '{' + Object.keys(v).sort().map((k) => JSON.stringify(k) + ':' + canon(v[k])).join(',') + '}'
  : JSON.stringify(v ?? null)
const out = []
for (const c of d.commits) out.push(['C', c.hash, c.kind, hex(c.subject), hex(c.body)].join('\t'))
d.scenarios.forEach((s, i) => {
  out.push(['S', i, hex(s.name), s.autoSquash ? 1 : 0, hex(s.dir)].join('\t'))
  for (const [kind, hash, value] of s.ops) out.push(['O', i, kind, hash, value === null ? '-' : 'v' + hex(value)].join('\t'))
  for (const key of ['order', 'actions', 'messages', 'steps', 'groups', 'problem', 'summary', 'todo', 'rows', 'headline', 'tags']) {
    out.push(['R', i, key, hex(canon(s.result[key]))].join('\t'))
  }
})
console.log(out.join('\n'))
"#;

fn unhex(text: &str) -> String {
    let bytes: Vec<u8> =
        (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect();
    String::from_utf8(bytes).unwrap()
}

fn js(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn js_option(text: &Option<String>) -> String {
    text.as_deref().map_or("null".to_string(), js)
}

fn js_list(items: impl Iterator<Item = String>) -> String {
    format!("[{}]", items.collect::<Vec<_>>().join(","))
}

fn js_map(entries: impl Iterator<Item = (String, String)>) -> String {
    let mut sorted: Vec<(String, String)> = entries.collect();
    sorted.sort();
    format!("{{{}}}", sorted.iter().map(|(key, value)| format!("{}:{value}", js(key))).collect::<Vec<_>>().join(","))
}

fn js_bool(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

fn row_json(row: &RowModel) -> String {
    let kind = match row.kind {
        RowKind::Step => "step",
        RowKind::Locked => "locked",
    };
    let status = match row.status {
        RowStatus::Ok => "ok",
        RowStatus::Warn => "warn",
        RowStatus::None => "none",
    };
    format!(
        "{{\"action\":{},\"edited\":{},\"hash\":{},\"joinDown\":{},\"joinUp\":{},\"kind\":{},\"note\":{},\"status\":{},\"subject\":{},\"warn\":{}}}",
        row.action.map_or("null".to_string(), |action| js(action.name())),
        js_bool(row.edited),
        js(&row.hash),
        js_bool(row.join_down),
        js_bool(row.join_up),
        js(kind),
        js_option(&row.note),
        js(status),
        js(&row.subject),
        js_bool(row.warn),
    )
}

fn tag_json(tag: &SummaryTag) -> String {
    format!("{{\"icon\":{},\"text\":{},\"tone\":{}}}", js(tag.icon), js(&tag.text), js(tag.tone.name()))
}

fn steps_json(steps: &[PlanStep]) -> String {
    js_list(steps.iter().map(|step| {
        format!(
            "{{\"action\":{},\"hash\":{},\"message\":{}}}",
            js(step.action.name()),
            js(&step.hash),
            js_option(&step.message)
        )
    }))
}

struct Scenario {
    name: String,
    autosquash: bool,
    dir: String,
    ops: Vec<(String, String, Option<String>)>,
    results: HashMap<String, String>,
}

fn commit(hash: &str, kind: &str, subject: String, body: String) -> RebaseCommit {
    RebaseCommit {
        hash: hash.to_string(),
        subject,
        body,
        author_name: "Ada".to_string(),
        author_email: "ada@example.com".to_string(),
        author_time: 1,
        avatar: String::new(),
        kind: RebaseKind::from_name(kind).unwrap(),
        pushed: false,
        files: 1,
        additions: 1,
        deletions: 0,
    }
}

fn read_dump() -> (Vec<RebaseCommit>, Vec<Scenario>) {
    let dump = node(&[dump_tool().to_str().unwrap()], None);
    let lines = node(&["-e", LINES], Some(dump.as_bytes()));
    let mut commits = Vec::new();
    let mut scenarios: Vec<Scenario> = Vec::new();
    for line in lines.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "C" => commits.push(commit(f[1], f[2], unhex(f[3]), unhex(f[4]))),
            "S" => scenarios.push(Scenario {
                name: unhex(f[2]),
                autosquash: f[3] == "1",
                dir: unhex(f[4]),
                ops: Vec::new(),
                results: HashMap::new(),
            }),
            "O" => {
                let value = f[4].strip_prefix('v').map(unhex);
                scenarios.last_mut().unwrap().ops.push((f[2].to_string(), f[3].to_string(), value));
            }
            "R" => {
                scenarios.last_mut().unwrap().results.insert(f[2].to_string(), unhex(f[3]));
            }
            _ => {}
        }
    }
    (commits, scenarios)
}

fn apply(ops: &[(String, String, Option<String>)], start: &RebasePlan) -> RebasePlan {
    let mut plan = start.clone();
    for (kind, hash, value) in ops {
        plan = match kind.as_str() {
            "action" => plan
                .setting_action(value.as_deref().and_then(RebaseAction::from_name).unwrap_or(RebaseAction::Pick), hash),
            "message" => plan.setting_message(value.as_deref(), hash),
            _ => plan.moving(hash, value.as_deref()),
        };
    }
    plan
}

fn ours(plan: &RebasePlan, index: &CommitIndex, dir: &str, edited: bool) -> Vec<(&'static str, String)> {
    let steps = plan.steps(index);
    let todo = build_todo(&steps, dir, "/usr/bin/git");
    let summary = plan.summary(index);
    let input =
        SummaryInput { summary, check: None, checking: false, steps: &steps, index, pushed: 0, upstream: None, edited };
    vec![
        ("order", js_list(plan.order.iter().map(|hash| js(hash)))),
        ("actions", js_map(plan.actions.iter().map(|(hash, action)| (hash.clone(), js(action.name()))))),
        ("messages", js_map(plan.messages.iter().map(|(hash, text)| (hash.clone(), js(text))))),
        ("steps", steps_json(&steps)),
        (
            "groups",
            js_list(plan.groups(index).iter().map(|group| {
                format!(
                    "{{\"action\":{},\"head\":{},\"members\":{},\"message\":{}}}",
                    js(group.action.name()),
                    js(&group.head),
                    js_list(group.members.iter().map(|hash| js(hash))),
                    js_option(&group.message)
                )
            })),
        ),
        ("problem", js_option(&plan.problem(index))),
        (
            "summary",
            format!(
                "{{\"dropped\":{},\"edits\":{},\"result\":{},\"reworded\":{},\"squashed\":{},\"total\":{}}}",
                summary.dropped, summary.edits, summary.result, summary.reworded, summary.squashed, summary.total
            ),
        ),
        ("rows", js_list(plan.rows(index, None, "main").iter().map(row_json))),
        ("headline", js(&headline(&summary))),
        ("tags", js_list(summary_tags(&input).iter().map(tag_json))),
        (
            "todo",
            format!(
                "{{\"files\":{},\"text\":{}}}",
                js_list(todo.files.iter().map(|file| format!(
                    "{{\"name\":{},\"text\":{}}}",
                    js(&file.name),
                    js(&file.text)
                ))),
                js(&todo.text)
            ),
        ),
    ]
}

#[test]
fn every_scenario_plans_and_writes_its_todo_like_the_extension() {
    if !available() {
        return;
    }
    let (commits, scenarios) = read_dump();
    let index = index_commits(&commits);
    assert!(scenarios.len() >= 10, "the dump holds {} scenarios", scenarios.len());
    for scenario in &scenarios {
        let start = RebasePlan::new(&commits, scenario.autosquash);
        let plan = apply(&scenario.ops, &start);
        for (key, mine) in ours(&plan, &index, &scenario.dir, plan != start) {
            assert_eq!(mine, scenario.results[key], "{}: {key} differs", scenario.name);
        }
    }
}
