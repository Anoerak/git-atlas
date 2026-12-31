use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use atlas_core::{CancelToken, Failure, Git, RunOptions};

mod support;

fn tmp() -> PathBuf {
    std::env::temp_dir()
}

fn limit(ms: u64) -> RunOptions {
    RunOptions { timeout: Some(Duration::from_millis(ms)), ..RunOptions::default() }
}

fn program(name: &str) -> Git {
    Git::new(tmp()).with_binary(name)
}

// ps says nothing for a process that is gone, and Z for one that is dead and not yet collected.
fn gone(pid: &str) -> bool {
    for _ in 0..40 {
        let out = Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
        let state = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if state.is_empty() || state.starts_with('Z') {
            return true;
        }
        thread::sleep(Duration::from_millis(50));
    }
    false
}

fn slow_alias(body: &str) -> Vec<String> {
    vec!["-c".into(), format!("alias.slow=!{body}"), "slow".into()]
}

fn run_alias(body: &str, options: RunOptions) -> (Result<String, atlas_core::GitError>, Duration) {
    let args = slow_alias(body);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let started = Instant::now();
    let result = Git::new(tmp()).run_with(&refs, options);
    (result, started.elapsed())
}

#[test]
fn many_calls_at_once_all_finish() {
    let handles: Vec<_> = (0..150).map(|_| thread::spawn(|| Git::new(tmp()).probe(&["--version"]))).collect();
    for handle in handles {
        assert!(handle.join().unwrap().is_some_and(|text| text.starts_with("git version")));
    }
}

#[test]
fn stdin_is_delivered_and_output_returned() {
    let cat = program("cat");
    let small = RunOptions { stdin: Some(b"hello\nworld\n".to_vec()), ..RunOptions::default() };
    assert_eq!(cat.run_with(&[], small).unwrap(), "hello\nworld\n");
    // More than a pipe buffer holds, written while the child reads and echoes it back.
    let big = "0123456789abcdef".repeat(200_000);
    let options = RunOptions { stdin: Some(big.clone().into_bytes()), ..RunOptions::default() };
    assert_eq!(cat.run_with(&[], options).unwrap().len(), big.len());
}

// `true` exits at once without reading its input, so the write meets a closed pipe. That must come back as an error to ignore, not as
// SIGPIPE, which would end the whole process (the app, in real use).
#[test]
fn a_command_that_exits_before_reading_its_input_does_not_end_the_process() {
    let quit = program("true");
    let big = "0123456789abcdef".repeat(200_000).into_bytes();
    for _ in 0..20 {
        let options = RunOptions { stdin: Some(big.clone()), ..RunOptions::default() };
        quit.run_with(&[], options).unwrap();
    }
}

#[test]
fn a_failure_keeps_what_was_said() {
    let error = Git::new(tmp()).run(&["not-a-command"]).unwrap_err();
    assert_eq!(error.failure, Failure::Exited);
    assert!(matches!(error.code, Some(1) | Some(128)), "{:?}", error.code);
    assert!(error.stderr.contains("not a git command"), "{}", error.stderr);
    assert!(error.message().contains("not a git command"));
}

#[test]
fn the_environment_of_a_run_is_set_as_asked() {
    let options = RunOptions { env: vec![("ATLAS_TEST".into(), "yes".into())], ..RunOptions::default() };
    let sh = program("sh");
    assert_eq!(
        sh.run_with(&["-c", "echo $ATLAS_TEST $GIT_OPTIONAL_LOCKS $GIT_TERMINAL_PROMPT"], options).unwrap(),
        "yes 0 0\n"
    );
}

#[test]
fn a_missing_program_is_a_spawn_failure_not_a_wait() {
    let error = program("/nonexistent/program").run(&[]).unwrap_err();
    assert_eq!(error.failure, Failure::Spawn);
    assert!(!error.message().is_empty());
}

#[test]
fn the_timeout_stops_the_process() {
    let started = Instant::now();
    let error = program("sleep").run_with(&["30"], limit(400)).unwrap_err();
    assert_eq!(error.failure, Failure::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(3), "{:?}", started.elapsed());
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "reads /proc")]
fn a_run_is_a_session_of_its_own_so_a_prompt_on_the_terminal_cannot_stop_it() {
    // The shell's pid, and the session of a child of the shell: the same number only if the shell leads its session.
    let out = program("sh").run(&["-c", "echo $$; awk '{print $6}' /proc/self/stat"]).unwrap();
    let numbers: Vec<&str> = out.lines().collect();
    assert_eq!(numbers.len(), 2, "{out:?}");
    assert_eq!(numbers[0], numbers[1], "the shell is not the leader of its session");
}

#[test]
fn cancelling_stops_the_process() {
    let token = CancelToken::new();
    let git = program("sleep").with_cancel(token.clone());
    let trigger = thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
        token.cancel();
    });
    let started = Instant::now();
    let options = RunOptions { timeout: None, ..RunOptions::default() };
    let error = git.run_with(&["30"], options).unwrap_err();
    trigger.join().unwrap();
    assert_eq!(error.failure, Failure::Cancelled);
    assert!(started.elapsed() < Duration::from_secs(3), "{:?}", started.elapsed());
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs setsid")]
fn a_run_that_dies_of_the_cancel_before_its_output_is_read_to_the_end_is_still_cancelled() {
    // The leader dies at once, as a cancel makes it; a grandchild in a session of its own keeps the pipes open for a second more, so the
    // end of the leader is seen while the output is still open.
    let token = CancelToken::new();
    let git = program("sh").with_cancel(token.clone());
    let trigger = thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
        token.cancel();
    });
    let options = RunOptions { timeout: None, ..RunOptions::default() };
    let error = git.run_with(&["-c", "setsid sleep 1 & exec sleep 30"], options).unwrap_err();
    trigger.join().unwrap();
    assert_eq!(error.failure, Failure::Cancelled);
}

#[test]
fn a_run_cancelled_before_it_starts_never_starts() {
    let token = CancelToken::new();
    token.cancel();
    let git = Git::new("/nonexistent/folder").with_cancel(token);
    assert_eq!(git.run(&["--version"]).unwrap_err().failure, Failure::Cancelled);
}

#[test]
fn output_past_the_cap_stops_the_process() {
    let started = Instant::now();
    let error = program("yes").run(&[]).unwrap_err();
    assert_eq!(error.failure, Failure::TooMuchOutput);
    assert!(error.stdout.is_empty());
    assert!(started.elapsed() < Duration::from_secs(20), "{:?}", started.elapsed());
}

// The case a plain kill of git gets wrong: the alias spawns sleep, which keeps the pipes open after git is gone.
#[test]
fn a_timeout_ends_the_children_of_an_alias_too() {
    let pidfile = tmp().join(format!("atlas-runner-{}-child", std::process::id()));
    let body = format!("sleep 30 & echo $! > {}; wait", pidfile.display());
    let (result, took) = run_alias(&body, limit(1000));
    assert_eq!(result.unwrap_err().failure, Failure::TimedOut);
    assert!(took >= Duration::from_millis(900) && took < Duration::from_secs(3), "{took:?}");
    let pid = fs::read_to_string(&pidfile).unwrap().trim().to_string();
    let _ = fs::remove_file(&pidfile);
    assert!(gone(&pid), "sleep {pid} is still running");
}

#[test]
fn the_alias_from_the_brief_returns_in_about_a_second() {
    let (result, took) = run_alias("sleep 30", limit(1000));
    assert_eq!(result.unwrap_err().failure, Failure::TimedOut);
    assert!(took >= Duration::from_millis(900) && took < Duration::from_secs(3), "{took:?}");
}

// Asked to stop, a process that ignores SIGTERM (and passes that on to its children) is killed after the grace period.
#[test]
fn a_process_that_ignores_sigterm_is_killed() {
    let started = Instant::now();
    let error = program("sh").run_with(&["-c", "trap '' TERM; sleep 30"], limit(300)).unwrap_err();
    assert_eq!(error.failure, Failure::TimedOut);
    let took = started.elapsed();
    assert!(took >= Duration::from_secs(2) && took < Duration::from_secs(6), "{took:?}");
}

// git exits at once but a background child keeps the pipes open: the wait for the readers is bounded and the output so far is kept.
#[test]
fn the_wait_for_the_readers_is_bounded() {
    let (result, took) = run_alias("sleep 4 & echo done", RunOptions::default());
    assert_eq!(result.unwrap(), "done\n");
    assert!(took >= Duration::from_millis(900) && took < Duration::from_secs(3), "{took:?}");
}

// What a hook leaves in the environment: the test starts itself again with an index path set, because setting it here would be
// unsafe with other threads running. The copy asks git where its index is, through a handle, and writes the answer to a file.
#[test]
fn an_index_variable_left_in_the_environment_is_not_passed_on_to_git() {
    let answer = std::env::var_os("ATLAS_INDEX_ANSWER");
    if let Some(file) = answer {
        let repo = support::Repo::new();
        let path = Git::new(&repo.path).run(&["rev-parse", "--git-path", "index"]).unwrap();
        fs::write(file, path.trim()).unwrap();
        return;
    }
    let file = tmp().join(format!("atlas-index-answer-{}", std::process::id()));
    let _ = fs::remove_file(&file);
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "an_index_variable_left_in_the_environment_is_not_passed_on_to_git", "--test-threads=1"])
        .env("ATLAS_INDEX_ANSWER", &file)
        .env("GIT_INDEX_FILE", "/nonexistent/index")
        .status()
        .unwrap();
    assert!(status.success());
    let seen = fs::read_to_string(&file).unwrap();
    let _ = fs::remove_file(&file);
    assert_eq!(seen, ".git/index", "git was pointed at {seen}");
}
