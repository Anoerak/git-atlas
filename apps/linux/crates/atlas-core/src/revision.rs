//! What may be handed to git as a commit: only hexadecimal digits, so that nothing from a list or a file can pass for an option.

use crate::git_error::{Failure, GitError};
use crate::tlf;

pub fn is_revision(text: &str) -> bool {
    !text.is_empty() && text.len() <= 64 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// The error for a commit name that is not one, in the shape git's own failures have.
pub fn refused(verb: &str, text: &str) -> GitError {
    GitError {
        args: vec![verb.to_string()],
        stdout: String::new(),
        stderr: format!("fatal: {}", tlf!("Commit {commit} was not found.", commit = text)),
        code: Some(1),
        failure: Failure::Exited,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_hexadecimal_names_of_a_sensible_length_pass() {
        assert!(is_revision("0123abcdEF"));
        assert!(is_revision(&"a".repeat(64)));
        assert!(!is_revision(""));
        assert!(!is_revision(&"a".repeat(65)));
        assert!(!is_revision("--output=/tmp/x"));
        assert!(!is_revision("HEAD"));
        assert!(!is_revision("abc def"));
    }

    #[test]
    fn the_refusal_reads_like_gits_own_message() {
        assert_eq!(refused("log", "-x").message(), "fatal: Commit -x was not found.");
    }
}
