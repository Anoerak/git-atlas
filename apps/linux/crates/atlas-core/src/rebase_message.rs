//! A commit message as the subject and the description the editor shows apart. Port of rebase-message.swift.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MessageParts {
    pub subject: String,
    pub description: String,
}

pub fn split_message(text: &str) -> MessageParts {
    let mut lines = text.trim().split('\n');
    let subject = lines.next().unwrap_or("").to_string();
    MessageParts { subject, description: lines.collect::<Vec<_>>().join("\n").trim().to_string() }
}

/// An empty subject takes the fallback, so a description alone does not leave a commit without a title.
pub fn compose_message(parts: &MessageParts, fallback_subject: &str) -> String {
    let trimmed = parts.subject.trim();
    let subject = if trimmed.is_empty() { fallback_subject } else { trimmed };
    let description = parts.description.trim();
    if description.is_empty() { subject.to_string() } else { format!("{subject}\n\n{description}") }
}
