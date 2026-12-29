// Runs the extension's own GitHub code (through apps/macos/tools/dump-github.mts, read only) on the invented board data and hands over
// what it computed: the raw search nodes, the pull requests it maps them to, the search queries, endpoints and repository patterns.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use serde_json::Value;

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize().unwrap()
}

fn script() -> PathBuf {
    project().join("apps/macos/tools/dump-github.mts")
}

fn has_node() -> bool {
    Command::new("node").arg("--version").output().is_ok_and(|out| out.status.success())
}

fn run(script: &Path) -> Option<Value> {
    if !has_node()
        || !script.exists()
        || !project().join("apps/vscode/src/core/pr/github/pull-request-mapper.ts").exists()
    {
        return None;
    }
    let out = Command::new("node")
        .args(["--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"])
        .arg(script)
        .env("GIT_ATLAS_EXTENSION", project().join("apps/vscode"))
        .output()
        .unwrap();
    assert!(out.status.success(), "the dump failed: {}", String::from_utf8_lossy(&out.stderr));
    Some(serde_json::from_slice(&out.stdout).expect("the dump is not JSON"))
}

/// The dump, or `None` when node or the extension's sources are not there.
pub fn dump() -> Option<&'static Value> {
    static DUMP: OnceLock<Option<Value>> = OnceLock::new();
    DUMP.get_or_init(|| run(&script())).as_ref()
}

/// The extension's words for notification reasons and types, from `apps/linux/tools/dump-notification-text.mts`.
pub fn notification_texts() -> Option<&'static Value> {
    static TEXTS: OnceLock<Option<Value>> = OnceLock::new();
    TEXTS.get_or_init(|| run(&project().join("apps/linux/tools/dump-notification-text.mts"))).as_ref()
}

/// The extension's mapping of pull request detail nodes (the board's and some odd ones), from `apps/linux/tools/dump-pull-detail.mts`.
pub fn pull_details() -> Option<&'static Value> {
    static DETAILS: OnceLock<Option<Value>> = OnceLock::new();
    DETAILS.get_or_init(|| run(&project().join("apps/linux/tools/dump-pull-detail.mts"))).as_ref()
}

/// The extension's mapping of pull request conversation nodes (the board's and some odd ones), from `apps/linux/tools/dump-pull-conversation.mts`.
pub fn pull_conversations() -> Option<&'static Value> {
    static CONVERSATIONS: OnceLock<Option<Value>> = OnceLock::new();
    CONVERSATIONS.get_or_init(|| run(&project().join("apps/linux/tools/dump-pull-conversation.mts"))).as_ref()
}

/// Drops the keys whose value is null, since the extension leaves out what it does not have.
pub fn strip(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.iter().map(strip).collect()),
        Value::Object(map) => {
            Value::Object(map.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.clone(), strip(v))).collect())
        }
        other => other.clone(),
    }
}
