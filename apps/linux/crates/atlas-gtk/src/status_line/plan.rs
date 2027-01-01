//! What the status line says, as in status-line.swift, without any widget: the parts and their order.

use crate::i18n::{n_, tr, tr_f, tr_nf};
use atlas_core::commit::short_hash;
use atlas_core::diff_model::change_count;
use atlas_core::fetch_time::{FetchAge, fetch_age};
use atlas_core::operation::OperationKind;
use atlas_core::status::ParsedStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Name,
    Branch,
    Ahead,
    Behind,
    Operation,
    Plain,
    Fetched,
    Caution,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub role: Role,
    pub text: String,
}

/// `lead` and `tail` are what the line drops when the window is narrow. Between the groups of `core` sits a dot, and so after `lead`
/// and before `tail` and each of `notes`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub lead: Vec<Item>,
    pub core: Vec<Vec<Item>>,
    pub tail: Vec<Item>,
    pub notes: Vec<Item>,
    /// The age behind the `Fetched` item, kept so that it can be worded again later.
    pub fetched_at: Option<i64>,
}

fn item(role: Role, text: impl Into<String>) -> Item {
    Item { role, text: text.into() }
}

fn operation_label(kind: OperationKind) -> &'static str {
    match kind {
        OperationKind::Merge => n_("merge in progress"),
        OperationKind::Rebase => n_("rebase in progress"),
        OperationKind::CherryPick => n_("cherry-pick in progress"),
        OperationKind::Revert => n_("revert in progress"),
    }
}

fn branch_label(status: &ParsedStatus) -> String {
    match (&status.branch, &status.head_hash) {
        (Some(name), _) => name.clone(),
        (None, Some(hash)) => tr_f!("detached at {hash}", hash = short_hash(hash)),
        (None, None) => tr("no commits yet"),
    }
}

pub fn changes_label(count: usize) -> String {
    match count {
        0 => tr("no changes"),
        n => tr_nf!("{count} change", "{count} changes", n),
    }
}

/// "never fetched", "fetched just now", "fetched 2 min ago", "fetched 3 h ago", "fetched 4 d ago".
pub fn fetched_text(fetched_at: Option<i64>, now_ms: i64) -> String {
    match fetch_age(fetched_at, now_ms) {
        FetchAge::Never => tr("never fetched"),
        FetchAge::JustNow => tr("fetched just now"),
        FetchAge::Minutes(count) => tr_f!("fetched {count} min ago", count = count),
        FetchAge::Hours(count) => tr_f!("fetched {count} h ago", count = count),
        FetchAge::Days(count) => tr_f!("fetched {count} d ago", count = count),
    }
}

/// The line of a repository. `commits` is how many commits the graph shows when there are more, `note` a caution about the window.
pub fn repository(name: &str, status: &ParsedStatus, commits: Option<usize>, note: Option<&str>, now_ms: i64) -> Plan {
    let mut branch = vec![item(Role::Branch, branch_label(status))];
    if status.ahead > 0 {
        branch.push(item(Role::Ahead, format!("\u{2191}{}", status.ahead)));
    }
    if status.behind > 0 {
        branch.push(item(Role::Behind, format!("\u{2193}{}", status.behind)));
    }
    let mut core = vec![branch];
    if let Some(kind) = status.operation {
        core.push(vec![item(Role::Operation, tr(operation_label(kind)))]);
    }
    core.push(vec![item(Role::Plain, changes_label(change_count(status)))]);
    let mut notes = Vec::new();
    if let Some(count) = commits {
        notes.push(item(Role::Plain, tr_nf!("latest {count} commit", "latest {count} commits", count)));
    }
    if let Some(note) = note {
        notes.push(item(Role::Caution, tr(note)));
    }
    Plan {
        lead: if name.is_empty() { Vec::new() } else { vec![item(Role::Name, name)] },
        core,
        tail: vec![item(Role::Fetched, fetched_text(status.fetched_at, now_ms))],
        notes,
        fetched_at: status.fetched_at,
    }
}

/// A line that only says where it is: "Reading", or the name alone.
pub fn plain(name: &str, text: &str) -> Plan {
    if text.is_empty() {
        return Plan { core: vec![vec![item(Role::Name, name)]], ..Plan::default() };
    }
    Plan { lead: vec![item(Role::Name, name)], core: vec![vec![item(Role::Plain, text)]], ..Plan::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000_000;

    fn status() -> ParsedStatus {
        ParsedStatus {
            branch: Some("main".into()),
            head_hash: Some("0123456789abcdef".into()),
            ..ParsedStatus::default()
        }
    }

    fn words(plan: &Plan) -> String {
        let join = |items: &[Item]| items.iter().map(|i| i.text.as_str()).collect::<Vec<_>>().join(" ");
        let mut parts = vec![join(&plan.lead)];
        parts.extend(plan.core.iter().map(|group| join(group)));
        parts.push(join(&plan.tail));
        parts.extend(plan.notes.iter().map(|i| i.text.clone()));
        parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" | ")
    }

    #[test]
    fn a_clean_branch_that_never_fetched() {
        assert_eq!(
            words(&repository("atlas", &status(), None, None, NOW)),
            "atlas | main | no changes | never fetched"
        );
    }

    #[test]
    fn ahead_and_behind_stay_with_the_branch() {
        let mut s = status();
        s.ahead = 2;
        s.behind = 1;
        let plan = repository("atlas", &s, None, None, NOW);
        assert_eq!(
            plan.core[0].iter().map(|i| (i.role, i.text.as_str())).collect::<Vec<_>>(),
            [(Role::Branch, "main"), (Role::Ahead, "\u{2191}2"), (Role::Behind, "\u{2193}1")]
        );
    }

    #[test]
    fn an_operation_comes_between_the_branch_and_the_changes() {
        let mut s = status();
        s.operation = Some(OperationKind::CherryPick);
        let plan = repository("atlas", &s, None, None, NOW);
        assert_eq!(words(&plan), "atlas | main | cherry-pick in progress | no changes | never fetched");
        assert_eq!(plan.core[1][0].role, Role::Operation);
    }

    #[test]
    fn a_detached_head_and_an_unborn_branch() {
        let mut s = status();
        s.branch = None;
        assert_eq!(branch_label(&s), "detached at 0123456");
        s.head_hash = None;
        assert_eq!(branch_label(&s), "no commits yet");
    }

    #[test]
    fn counts_and_the_fetch_age_use_the_swift_words() {
        assert_eq!(changes_label(1), "1 change");
        assert_eq!(changes_label(12), "12 changes");
        let mut s = status();
        s.fetched_at = Some(NOW - 3 * 60_000);
        let plan = repository("atlas", &s, None, None, NOW);
        assert_eq!(plan.tail[0].text, "fetched 3 min ago");
        assert_eq!(plan.fetched_at, s.fetched_at);
    }

    #[test]
    fn the_extras_of_this_window_come_last() {
        let plan = repository("atlas", &status(), Some(100), Some("some folders are not watched"), NOW);
        assert_eq!(
            plan.notes.iter().map(|i| (i.role, i.text.as_str())).collect::<Vec<_>>(),
            [(Role::Plain, "latest 100 commits"), (Role::Caution, "some folders are not watched")]
        );
    }

    #[test]
    fn a_plain_line_is_the_name_alone_or_the_name_and_a_word() {
        assert_eq!(words(&plain("atlas", "")), "atlas");
        assert_eq!(words(&plain("atlas", "Reading")), "atlas | Reading");
        assert!(plain("atlas", "").lead.is_empty());
    }
}
