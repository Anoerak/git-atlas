use atlas_core::git_message::{clean_output, git_message};

const ESC: &str = "\u{1b}";

fn colour(code: &str, text: &str) -> String {
    format!("{ESC}[{code}m{text}{ESC}[0m")
}

const DIVERGED: &str = "From /tmp/remote
   1697c60..6739c8d  main       -> origin/main
hint: You have divergent branches and need to specify how to reconcile them.
hint: You can do so by running one of the following commands sometime before
hint: your next pull:
hint:
hint:   git config pull.rebase false  # merge
fatal: Need to specify how to reconcile divergent branches.
";

// A pre-commit hook that frames its report in a box and colours it: git adds nothing of its own.
fn hook_report() -> String {
    [
        colour("0;36", "\u{2554}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2557}"),
        colour("0;36", "\u{2551} PRE-COMMIT CHECKS \u{2551}"),
        colour("0;36", "\u{255a}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{255d}"),
        "Checking 3 staged files...".to_string(),
        format!("{}: 2 problems", colour("1;31", "src/a.ts")),
        "  line 4: unused variable 'x'".to_string(),
        "Commit blocked: fix the problems above".to_string(),
    ]
    .join("\n")
}

#[test]
fn picks_the_fatal_line_not_the_fetch_output_or_the_hints_before_it() {
    assert_eq!(git_message(DIVERGED), "fatal: Need to specify how to reconcile divergent branches.");
}

#[test]
fn with_no_fatal_or_error_line_it_takes_the_first_line_that_is_not_noise() {
    let text = "There is no tracking information for the current branch.\nPlease specify which branch you want to merge with.\n";
    assert_eq!(git_message(text), "There is no tracking information for the current branch.");
    assert_eq!(git_message("hint: something\nFrom /tmp/x\nthe actual problem\n"), "the actual problem");
}

#[test]
fn keeps_the_files_that_follow_a_line_ending_in_a_colon() {
    let text = "error: Your local changes to the following files would be overwritten by merge:\n\ta.ts\n\tb.ts\nPlease commit your changes or stash them before you merge.\nAborting\n";
    assert_eq!(
        git_message(text),
        "error: Your local changes to the following files would be overwritten by merge: a.ts b.ts"
    );
}

#[test]
fn nothing_in_nothing_out() {
    assert_eq!(git_message(""), "");
    assert_eq!(git_message("\n\n"), "");
}

#[test]
fn clean_output_removes_colours_and_keeps_only_the_last_redraw_of_a_line() {
    assert_eq!(clean_output(&(colour("1;32", "ok") + " done")), "ok done");
    assert_eq!(clean_output(&format!("{ESC}]0;title\u{7}text{ESC}[2K{ESC}[1Gmore")), "textmore");
    assert_eq!(
        clean_output("Receiving 10%\rReceiving 60%\rReceiving 100%\ndone\r\nnext"),
        "Receiving 100%\ndone\nnext"
    );
}

#[test]
fn a_lone_escape_that_starts_no_sequence_is_kept() {
    assert_eq!(clean_output(&format!("a{ESC}b")), format!("a{ESC}b"));
    // An unfinished ESC [ falls to the two-character form, as the regular expression of the Swift version does.
    assert_eq!(clean_output(&format!("x{ESC}[31")), "x31");
}

#[test]
fn a_hook_report_that_starts_with_a_box_gives_the_lines_that_say_why_not_the_border() {
    let message = git_message(&hook_report());
    assert!(!message.contains(ESC) && !message.contains('\u{2554}'));
    assert_eq!(message.split('\n').next_back(), Some("Commit blocked: fix the problems above"));
    assert!(message.contains("src/a.ts: 2 problems"));
}

#[test]
fn a_long_report_without_an_error_line_shows_its_last_lines_and_a_short_one_keeps_its_first() {
    let long = (1..=30).map(|n| format!("step {n} ok")).collect::<Vec<_>>().join("\n") + "\nstep 31 failed";
    let message = git_message(&long);
    let lines: Vec<&str> = message.split('\n').collect();
    assert_eq!(lines.len(), 6);
    assert_eq!(lines.last(), Some(&"step 31 failed"));
    assert_eq!(git_message("one line\nsecond line\n"), "one line");
}
