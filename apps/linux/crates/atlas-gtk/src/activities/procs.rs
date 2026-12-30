//! The `git push` processes of this user, read from /proc: the process list of the macOS app (`ps`) without starting a program.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use atlas_github::remote_process::{RemoteProcess, Verb, parse_command};

/// The clock tick count of the start of a process, from its `stat` text. The name in it may hold spaces and brackets, so the fields
/// are counted from the last closing bracket.
fn start_ticks(stat: &str) -> Option<u64> {
    stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()
}

fn elapsed(start_ticks: u64, uptime_seconds: f64, ticks_per_second: u64) -> u64 {
    let started = start_ticks as f64 / ticks_per_second.max(1) as f64;
    (uptime_seconds - started).max(0.0) as u64
}

fn uptime() -> Option<f64> {
    fs::read_to_string("/proc/uptime").ok()?.split_whitespace().next()?.parse().ok()
}

fn one(pid: u32, uptime: f64, hz: u64) -> Option<RemoteProcess> {
    let folder = Path::new("/proc").join(pid.to_string());
    // Only the programs of this user: another user's push is none of this window's business.
    if fs::metadata(&folder).ok()?.uid() != unsafe { libc::getuid() } {
        return None;
    }
    let raw = fs::read(folder.join("cmdline")).ok()?;
    let text = String::from_utf8_lossy(&raw);
    let words: Vec<&str> = text.split('\0').filter(|word| !word.is_empty()).collect();
    // Most processes are not git: the command line says so before anything else is read.
    if words.first()?.rsplit('/').next() != Some("git") {
        return None;
    }
    let ticks = start_ticks(&fs::read_to_string(folder.join("stat")).ok()?)?;
    let mut found = parse_command(pid, elapsed(ticks, uptime, hz), &words)?;
    if found.directory.is_none() {
        found.directory = fs::read_link(folder.join("cwd")).ok().map(|path| path.to_string_lossy().into_owned());
    }
    Some(found)
}

/// The pushes, fetches and pulls of this user. Runs on a worker: a few hundred small reads.
pub fn read() -> Vec<RemoteProcess> {
    let (Some(uptime), Ok(entries)) = (uptime(), fs::read_dir("/proc")) else { return Vec::new() };
    let hz = u64::try_from(unsafe { libc::sysconf(libc::_SC_CLK_TCK) }).unwrap_or(100);
    let mut found: Vec<RemoteProcess> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse::<u32>().ok())
        .filter_map(|pid| one(pid, uptime, hz))
        .collect();
    // The pull first: it starts a fetch of its own, and of the two the pull is the one to show.
    found.sort_by_key(|process| (process.verb != Verb::Pull, process.pid));
    found
}

#[cfg(test)]
mod tests {
    use std::os::unix::process::CommandExt;

    use super::*;

    #[test]
    fn the_start_is_counted_from_the_last_bracket_whatever_the_name_holds() {
        let stat = "4242 (git (push) x) S 1 4242 4242 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 1 0 987654 1000 100 18446744073709551615";
        assert_eq!(start_ticks(stat), Some(987_654));
        assert_eq!(start_ticks("4242 (git) S 1"), None);
        assert_eq!(start_ticks("garbage"), None);
    }

    #[test]
    fn the_time_a_process_has_run_is_the_uptime_less_its_start() {
        assert_eq!(elapsed(5_000, 62.5, 100), 12);
        assert_eq!(elapsed(7_000, 62.5, 100), 0, "a start after the uptime read is not a negative time");
        assert_eq!(elapsed(100, 10.0, 0), 0, "a clock of no ticks does not divide by zero");
    }

    #[test]
    fn a_push_started_by_this_test_is_found_with_its_remote_branch_and_folder() {
        let folder = std::env::temp_dir().join(format!("atlas-procs-{}", std::process::id()));
        assert!(!folder.exists(), "the test folder is new");
        fs::create_dir_all(&folder).expect("a folder to run in");
        let git = |args: &[&str]| {
            let mut command = std::process::Command::new("git");
            atlas_core::git::without_repo_env(&mut command);
            let done = command.args(args).current_dir(&folder).output().expect("git to run");
            assert!(done.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&done.stderr));
        };
        git(&["init", "-q", "-b", "main"]);
        git(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.test",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "first",
        ]);
        git(&["remote", "add", "origin", "ssh://nowhere.invalid/x.git"]);
        // The refspec needs a commit to resolve before git connects. The ssh program is a sleep, so the push waits on its connection.
        // In a group of its own, so that the sleep the ssh program starts goes with it when the test is done.
        let mut push = std::process::Command::new("git");
        atlas_core::git::without_repo_env(&mut push);
        let mut child = push
            .args(["push", "origin", "main"])
            .process_group(0)
            .current_dir(&folder)
            .env("GIT_SSH_COMMAND", "sh -c 'sleep 30' --")
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("git to start");
        let pid = child.id();
        let found = (0..60).find_map(|_| {
            std::thread::sleep(std::time::Duration::from_millis(50));
            read().into_iter().find(|process| process.pid == pid)
        });
        unsafe { libc::kill(-(pid as i32), libc::SIGKILL) };
        let _ = child.wait();
        let process = found.expect("the push is in the list while it waits");
        assert_eq!((process.remote.as_deref(), process.branch.as_deref()), (Some("origin"), Some("main")));
        let directory = process.directory.expect("the folder it runs in");
        assert!(directory.ends_with(&format!("atlas-procs-{}", std::process::id())), "{directory}");
        let _ = fs::remove_dir_all(&folder);
    }
}
