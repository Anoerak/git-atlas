mod support;

use atlas_core::ActionError;
use atlas_core::assist_run::AssistConfig;
use atlas_core::assist_staged::prepare_commit_message;
use support::Repo;

fn refused<T: std::fmt::Debug>(result: Result<T, ActionError>) -> String {
    match result {
        Err(ActionError::Refused(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn staged_changes_become_a_prompt_with_lock_and_secret_files_named_but_not_shown() {
    let repo = Repo::new();
    repo.commit_file("Start the project", "a.txt", "one\n");
    repo.write("a.txt", "one\ntwo\n");
    repo.write("Cargo.lock", "# lock\n");
    repo.write(".env", "TOKEN=abc123\n");
    repo.write("new.rs", "fn main() {}\n");
    repo.sh(&["add", "-A"]);
    let sending = AssistConfig::default().staged_sending();
    let job = prepare_commit_message(&repo.git(), false, &sending).unwrap();
    assert!(job.prompt.contains("Branch: main") && job.prompt.contains("- Start the project"), "{}", job.prompt);
    assert!(job.prompt.contains("M a.txt") && job.prompt.contains("A new.rs"), "{}", job.prompt);
    assert!(
        job.prompt.contains("A Cargo.lock (changes not shown)") && job.prompt.contains("A .env (changes not shown)"),
        "{}",
        job.prompt
    );
    assert!(job.prompt.contains("+two") && job.prompt.contains("+fn main() {}"));
    assert!(
        !job.prompt.contains("TOKEN=abc123") && !job.prompt.contains("# lock"),
        "a secret and a lock file never reach the prompt"
    );
    assert!(
        job.consent.starts_with(
            "Git Atlas sends these to a GitHub Copilot model (through the copilot command line tool, with your own sign-in) to write the message:\n"
        ),
        "{}",
        job.consent
    );
    assert!(
        job.consent.contains("the changes of 2 staged files")
            && job.consent.contains("2 files left out: lock files, minified files and files that may hold secrets."),
        "{}",
        job.consent
    );
}

#[test]
fn nothing_staged_or_only_files_that_are_kept_out_is_a_refusal_that_says_why() {
    let repo = Repo::new();
    repo.commit_file("Start the project", "a.txt", "one\n");
    assert_eq!(
        refused(prepare_commit_message(&repo.git(), false, "x")),
        "Nothing is staged. Stage some changes first."
    );
    repo.write("Cargo.lock", "# lock\n");
    repo.sh(&["add", "-A"]);
    let said = refused(prepare_commit_message(&repo.git(), false, "x"));
    assert_eq!(
        said,
        "Git Atlas does not send lock files and minified files, and that is all that is staged. Write this message yourself."
    );
}

#[test]
fn amending_describes_the_last_commit_with_what_is_staged_and_carries_its_message() {
    let repo = Repo::new();
    repo.commit_file("Start the project", "a.txt", "one\n");
    repo.commit_file("Add the second file", "b.txt", "two\n");
    let job = prepare_commit_message(&repo.git(), true, "x").unwrap();
    assert!(
        job.prompt.contains("being amended")
            && job.prompt.contains("Add the second file")
            && job.prompt.contains("A b.txt"),
        "{}",
        job.prompt
    );
    let first = Repo::new();
    first.commit_file("Only commit", "a.txt", "one\n");
    let root = prepare_commit_message(&first.git(), true, "x").unwrap();
    assert!(root.prompt.contains("A a.txt"), "a commit with no parent is read against the empty tree: {}", root.prompt);
}
