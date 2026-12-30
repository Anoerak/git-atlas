//! The todo list `git rebase -i` is given, and the message files it reads back. Port of rebase-todo.swift.

use crate::rebase_model::{PlanStep, RebaseAction};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoFile {
    pub name: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Todo {
    pub text: String,
    /// The messages the todo reads back, written next to it before the rebase starts.
    pub files: Vec<TodoFile>,
}

/// A path inside single quotes for the shell git runs `exec` lines with.
pub fn shell_quote(path: &str) -> String {
    format!("'{}'", path.replace('\\', "/").replace('\'', "'\\''"))
}

fn close(open: Option<&PlanStep>, lines: &mut Vec<String>, files: &mut Vec<TodoFile>, dir: &str, git: &str) {
    let Some(message) = open.and_then(|step| step.message.as_ref()) else { return };
    let name = format!("message-{}.txt", files.len() + 1);
    files.push(TodoFile { name: name.clone(), text: format!("{}\n", message.trim_end()) });
    lines.push(format!(
        "exec {} commit --amend --allow-empty -F {}",
        shell_quote(git),
        shell_quote(&format!("{dir}/{name}"))
    ));
}

/// Messages the user wrote are set with an amend after the commit they belong to, so no editor ever opens; a group with such a
/// message melts its members with `fixup` and lets the amend decide the text.
pub fn build_todo(steps: &[PlanStep], dir: &str, git: &str) -> Todo {
    let mut lines: Vec<String> = Vec::new();
    let mut files: Vec<TodoFile> = Vec::new();
    let mut open: Option<&PlanStep> = None;
    for step in steps {
        if step.action == RebaseAction::Drop {
            lines.push(format!("drop {}", step.hash));
            continue;
        }
        match open {
            Some(current) if step.action.melts() => {
                let word = if current.message.is_some() { "fixup" } else { step.action.name() };
                lines.push(format!("{word} {}", step.hash));
            }
            _ => {
                close(open, &mut lines, &mut files, dir, git);
                open = Some(step);
                lines.push(format!(
                    "{} {}",
                    if step.action == RebaseAction::Edit { "edit" } else { "pick" },
                    step.hash
                ));
            }
        }
    }
    close(open, &mut lines, &mut files, dir, git);
    Todo { text: lines.join("\n") + "\n", files }
}
