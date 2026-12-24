//! A `git push` found in the process list, ported from the macOS Kit (`push-processes.swift`). The list has no working directory, so the
//! caller looks that up (on Linux, `/proc/<pid>/cwd`).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushProcess {
    pub pid: u32,
    pub seconds: u64,
    pub remote: Option<String>,
    pub branch: Option<String>,
    /// From `git -C <path> push`; none when the command did not say.
    pub directory: Option<String>,
}

/// "1:02", "01:02:03" or "2-03:04:05", as `ps` prints the elapsed time.
pub fn parse_elapsed(text: &str) -> Option<u64> {
    let (days, rest) = match text.split_once('-') {
        Some((days, rest)) => (days.parse::<u64>().ok()?, rest),
        None => (0, text),
    };
    let mut seconds = 0u64;
    let mut parts = 0;
    for part in rest.split(':') {
        seconds = seconds * 60 + part.parse::<u64>().ok()?;
        parts += 1;
    }
    (parts > 0).then_some(seconds + days * 86400)
}

/// Reads `ps -axo pid=,etime=,command=`. Only the git program itself counts: its helpers (git-remote-https, ssh) have other names.
pub fn parse_push_processes(output: &str) -> Vec<PushProcess> {
    output.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<PushProcess> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() < 4 {
        return None;
    }
    parse_command(words[0].parse().ok()?, parse_elapsed(words[1])?, &words[2..])
}

/// A command line as words, for the caller that reads it from the process itself.
pub fn parse_command(pid: u32, seconds: u64, command: &[&str]) -> Option<PushProcess> {
    if command.first()?.rsplit('/').next() != Some("git") {
        return None;
    }
    let mut directory = None;
    let mut index = 1;
    // Options before the subcommand: -C <path>, -c <key=value>, and flags.
    while index < command.len() && command[index].starts_with('-') {
        if command[index] == "-C" && index + 1 < command.len() {
            directory = Some(command[index + 1].to_string());
            index += 1;
        } else if command[index] == "-c" {
            index += 1;
        }
        index += 1;
    }
    if command.get(index) != Some(&"push") {
        return None;
    }
    let arguments: Vec<&str> = command[index + 1..].iter().copied().filter(|word| !word.starts_with('-')).collect();
    let branch = arguments.get(1).map(|word| word.rsplit(':').next().unwrap_or(word).to_string());
    Some(PushProcess { pid, seconds, remote: arguments.first().map(|word| word.to_string()), branch, directory })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_time_reads_every_format_ps_prints() {
        assert_eq!(parse_elapsed("00:05"), Some(5));
        assert_eq!(parse_elapsed("1:02"), Some(62));
        assert_eq!(parse_elapsed("01:02:03"), Some(3723));
        assert_eq!(parse_elapsed("2-03:04:05"), Some(2 * 86400 + 3 * 3600 + 4 * 60 + 5));
        assert_eq!(parse_elapsed("x"), None);
    }

    #[test]
    fn only_git_push_counts_as_a_push() {
        let output = "\
  101 00:07 git push origin feature/rate-limiter
  102 00:09 /usr/lib/git-core/git-remote-https origin https://example.test/r.git
  103 01:02 /usr/bin/git -C /work/harbor-api -c http.x=1 push --force origin HEAD:refs/heads/topic
  104 00:03 git status
  105 00:01 ssh git@example.test
  106 00:02 git push
  107 not a line
";
        let found = parse_push_processes(output);
        assert_eq!(found.iter().map(|p| p.pid).collect::<Vec<_>>(), [101, 103, 106]);
        assert_eq!(found[0], PushProcess { pid: 101, seconds: 7, remote: Some("origin".into()), branch: Some("feature/rate-limiter".into()), directory: None });
        assert_eq!(found[1].directory.as_deref(), Some("/work/harbor-api"));
        assert_eq!(found[1].remote.as_deref(), Some("origin"));
        assert_eq!(found[1].branch.as_deref(), Some("refs/heads/topic"));
        assert!(found[2].remote.is_none() && found[2].branch.is_none());
    }
}
