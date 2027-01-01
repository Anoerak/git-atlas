//! Running an assistant: the command line tool of a service the person has signed in to (Claude, OpenAI, Gemini or Copilot), or a command
//! of their own that reads the prompt on its standard input and prints the answer. One run per prompt, in an empty folder of its own that
//! is deleted afterwards, so that no file of a repository is in reach. Nothing here talks to a service: the tool does.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub use crate::assist_tools::Provider;
use crate::assist_tools::{ARGUMENT_LIMIT, COPILOT_TELEMETRY_FLAG, call};
use crate::cancel::CancelToken;
use crate::git_error::Failure;
use crate::process::execute;
use crate::text::{n_, tl};
use crate::tlf;

pub const TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssistConfig {
    pub provider: Provider,
    /// The path of the provider's tool; empty looks for it.
    pub tool_path: String,
    pub model: String,
    /// The command of "Other": a program and its arguments, as words.
    pub command: String,
}

impl AssistConfig {
    /// The heading of the question before the staged changes are sent. A whole sentence for each: who gets them does not slot into
    /// every language.
    pub fn staged_question(&self) -> &'static str {
        match self.provider {
            Provider::Copilot => n_("Send the staged changes to a GitHub Copilot model?"),
            Provider::Claude => n_("Send the staged changes to a Claude model?"),
            Provider::OpenAi => n_("Send the staged changes to an OpenAI model?"),
            Provider::Gemini => n_("Send the staged changes to a Gemini model?"),
            Provider::Custom => n_("Send the staged changes to the command you set?"),
        }
    }

    /// The same before the changes of a branch are sent.
    pub fn branch_question(&self) -> &'static str {
        match self.provider {
            Provider::Copilot => n_("Send the changes of this branch to a GitHub Copilot model?"),
            Provider::Claude => n_("Send the changes of this branch to a Claude model?"),
            Provider::OpenAi => n_("Send the changes of this branch to an OpenAI model?"),
            Provider::Gemini => n_("Send the changes of this branch to a Gemini model?"),
            Provider::Custom => n_("Send the changes of this branch to the command you set?"),
        }
    }

    /// The first line of that question's body: who gets the text, in full. Whole sentences too.
    pub fn staged_sending(&self) -> String {
        let tool = self.provider.tool().unwrap_or_default();
        match self.provider {
            Provider::Copilot => tlf!(
                "Git Atlas sends these to a GitHub Copilot model (through the {tool} command line tool, with your own sign-in) to write the message:",
                tool = tool
            ),
            Provider::Claude => tlf!(
                "Git Atlas sends these to a Claude model (through the {tool} command line tool, with your own sign-in) to write the message:",
                tool = tool
            ),
            Provider::OpenAi => tlf!(
                "Git Atlas sends these to an OpenAI model (through the {tool} command line tool, with your own sign-in) to write the message:",
                tool = tool
            ),
            Provider::Gemini => tlf!(
                "Git Atlas sends these to a Gemini model (through the {tool} command line tool, with your own sign-in) to write the message:",
                tool = tool
            ),
            Provider::Custom => tlf!(
                "Git Atlas sends these to the command you set ({command}) to write the message:",
                command = self.command.trim()
            ),
        }
    }

    /// The same for the changes of a branch.
    pub fn branch_sending(&self) -> String {
        let tool = self.provider.tool().unwrap_or_default();
        match self.provider {
            Provider::Copilot => tlf!(
                "Git Atlas sends these to a GitHub Copilot model (through the {tool} command line tool, with your own sign-in) to write the pull request:",
                tool = tool
            ),
            Provider::Claude => tlf!(
                "Git Atlas sends these to a Claude model (through the {tool} command line tool, with your own sign-in) to write the pull request:",
                tool = tool
            ),
            Provider::OpenAi => tlf!(
                "Git Atlas sends these to an OpenAI model (through the {tool} command line tool, with your own sign-in) to write the pull request:",
                tool = tool
            ),
            Provider::Gemini => tlf!(
                "Git Atlas sends these to a Gemini model (through the {tool} command line tool, with your own sign-in) to write the pull request:",
                tool = tool
            ),
            Provider::Custom => tlf!(
                "Git Atlas sends these to the command you set ({command}) to write the pull request:",
                command = self.command.trim()
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssistError {
    NotInstalled(String),
    Failed(String),
    TimedOut(Provider),
    Empty(Provider),
    Cancelled,
}

/// The name of a service, which no language translates. A command of the person's own has none: its sentences are apart.
fn service(provider: Provider) -> Option<&'static str> {
    match provider {
        Provider::Copilot => Some("Copilot"),
        Provider::Claude => Some("Claude"),
        Provider::OpenAi => Some("OpenAI"),
        Provider::Gemini => Some("Gemini"),
        Provider::Custom => None,
    }
}

impl AssistError {
    pub fn message(&self) -> String {
        match self {
            Self::NotInstalled(text) | Self::Failed(text) => text.clone(),
            Self::TimedOut(provider) => match service(*provider) {
                Some(who) => tlf!("{who} took too long to answer. Try again.", who = who),
                None => tl("The command took too long to answer. Try again."),
            },
            Self::Empty(provider) => match service(*provider) {
                Some(who) => tlf!("{who} sent no answer. Try again.", who = who),
                None => tl("The command sent no answer. Try again."),
            },
            Self::Cancelled => tl("The window was closed while it ran."),
        }
    }
}

fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

/// The tool: the path the person set, else the usual places and then the folders of PATH (an app started from a launcher can have a
/// short PATH).
pub fn find_tool(name: &str, custom: &str) -> Option<PathBuf> {
    let custom = custom.trim();
    if !custom.is_empty() {
        let path = PathBuf::from(custom);
        return executable(&path).then_some(path);
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut folders: Vec<PathBuf> = ["/usr/local/bin", "/usr/bin"].iter().map(PathBuf::from).collect();
    if let Some(home) = home {
        folders.extend([home.join(".local/bin"), home.join("bin")]);
    }
    if let Some(path) = std::env::var_os("PATH") {
        folders.extend(std::env::split_paths(&path));
    }
    folders.into_iter().map(|folder| folder.join(name)).find(|path| executable(path))
}

/// A command line as words, the way a shell reads quotes and backslashes, with nothing expanded and no shell started.
pub fn split_command(text: &str) -> Result<Vec<String>, String> {
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut quote: Option<char> = None;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(open), c) if c == open => quote = None,
            (Some('"'), '\\') => match chars.next() {
                Some(next @ ('"' | '\\' | '$' | '`')) => word.push(next),
                Some(next) => {
                    word.push('\\');
                    word.push(next);
                }
                None => return Err(tl("The command ends with a backslash.")),
            },
            (Some(_), c) => word.push(c),
            (None, '\'' | '"') => {
                quote = Some(c);
                started = true;
            }
            (None, '\\') => match chars.next() {
                Some(next) => {
                    word.push(next);
                    started = true;
                }
                None => return Err(tl("The command ends with a backslash.")),
            },
            (None, c) if c.is_whitespace() => {
                if started || !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            (None, c) => {
                word.push(c);
                started = true;
            }
        }
    }
    if quote.is_some() {
        return Err(tl("The command has a quote that is never closed."));
    }
    if started || !word.is_empty() {
        words.push(word);
    }
    Ok(words)
}

/// A folder only this run can use: empty, private, and gone when the run is over.
struct Scratch(PathBuf);

static RUNS: AtomicU64 = AtomicU64::new(0);

impl Scratch {
    fn new() -> std::io::Result<Self> {
        let nanos =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_nanos());
        Self::in_folder(&std::env::temp_dir(), nanos)
    }

    /// The count keeps two runs of this process apart when they read the same tick of the clock, which a coarse clock does.
    fn in_folder(parent: &Path, nanos: u128) -> std::io::Result<Self> {
        let count = RUNS.fetch_add(1, Ordering::Relaxed);
        let root = parent.join(format!("gitatlas-assist-{}-{nanos}-{count}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&root)?;
        fs::DirBuilder::new().mode(0o700).create(root.join("work"))?;
        Ok(Self(root))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn said(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr).lines().map(str::trim).filter(|line| !line.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Runs one prompt and returns what the tool printed, trimmed. The caller turns it into a message or reads it as data.
pub fn run_assistant(config: &AssistConfig, prompt: &str, cancel: Option<&CancelToken>) -> Result<String, AssistError> {
    run_assistant_for(config, prompt, TIMEOUT, cancel)
}

pub(crate) fn run_assistant_for(
    config: &AssistConfig,
    prompt: &str,
    timeout: Duration,
    cancel: Option<&CancelToken>,
) -> Result<String, AssistError> {
    let provider = config.provider;
    let (program, mut arguments, input) = match (call(provider, prompt, &config.model), provider.tool()) {
        (Some(call), Some(name)) => {
            let tool = find_tool(name, &config.tool_path).ok_or_else(|| {
                AssistError::NotInstalled(tlf!(
                    "{product} was not found: there is no `{name}` in the usual folders or in PATH. Install it and sign in, or set its path in Settings.",
                    product = provider.product(),
                    name = name
                ))
            })?;
            if call.input.is_none() && prompt.len() > ARGUMENT_LIMIT {
                return Err(AssistError::Failed(tlf!(
                    "The text is too long to hand to {product} as an argument. Stage fewer files, or pick Claude or Other, which read it on their input.",
                    product = provider.product()
                )));
            }
            (tool, call.arguments, call.input)
        }
        _ => {
            let words = split_command(&config.command).map_err(AssistError::Failed)?;
            let Some((program, rest)) = words.split_first() else {
                return Err(AssistError::NotInstalled(tl("Set the command in Settings first.")));
            };
            let found = if program.contains('/') {
                Some(PathBuf::from(program)).filter(|path| executable(path))
            } else {
                find_tool(program, "")
            };
            let found = found.ok_or_else(|| {
                AssistError::NotInstalled(tlf!(
                    "The command {program} was not found. Check it in Settings.",
                    program = program
                ))
            })?;
            (found, rest.to_vec(), Some(prompt.as_bytes().to_vec()))
        }
    };
    let scratch = Scratch::new()
        .map_err(|error| AssistError::Failed(tlf!("Could not make a folder for the run: {error}.", error = error)))?;
    let run = |arguments: &[String], input: Option<Vec<u8>>| {
        let mut command = Command::new(&program);
        command.args(arguments).current_dir(scratch.0.join("work")).env("NO_COLOR", "1");
        execute(command, input, Some(timeout), cancel)
            .map_err(|error| AssistError::Failed(tlf!("Could not start the command: {error}.", error = error)))
    };
    let mut finished = run(&arguments, input.clone())?;
    // The refusal comes while the arguments are read, before anything is sent, so the run can be repeated.
    if provider == Provider::Copilot
        && finished.code != Some(0)
        && said(&finished.stderr).contains(&format!("unknown option '{COPILOT_TELEMETRY_FLAG}'"))
    {
        arguments.retain(|argument| argument != COPILOT_TELEMETRY_FLAG);
        finished = run(&arguments, input)?;
    }
    match finished.stop {
        Some(Failure::TimedOut) => return Err(AssistError::TimedOut(provider)),
        Some(Failure::Cancelled) => return Err(AssistError::Cancelled),
        Some(Failure::TooMuchOutput) => {
            return Err(AssistError::Failed(match service(provider) {
                Some(who) => tlf!("{who} printed more than can be read.", who = who),
                None => tl("The command printed more than can be read."),
            }));
        }
        _ => {}
    }
    if finished.code != Some(0) {
        let text = said(&finished.stderr);
        return Err(AssistError::Failed(if text.is_empty() { stopped(provider, finished.code) } else { text }));
    }
    let reply = String::from_utf8_lossy(&finished.stdout).trim().to_string();
    if reply.is_empty() { Err(AssistError::Empty(provider)) } else { Ok(reply) }
}

/// What is said of a run that failed and printed no reason. No exit status means a signal stopped it.
fn stopped(provider: Provider, code: Option<i32>) -> String {
    let (product, step) = (provider.product(), tl(provider.sign_in()));
    match (provider.tool(), code) {
        (Some(_), Some(code)) => tlf!(
            "{product} stopped with status {code}. If you are not signed in, {step}.",
            product = product,
            code = code,
            step = step
        ),
        (Some(_), None) => {
            tlf!("{product} stopped with a signal. If you are not signed in, {step}.", product = product, step = step)
        }
        (None, Some(code)) => tlf!("The command stopped with status {code}.", code = code),
        (None, None) => tl("The command stopped with a signal."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    // A thread that forks while this one still has the file open for writing leaves its child holding a copy of the handle until the
    // child execs, and until then the script cannot be run (ETXTBSY). Run it once in probe mode, which exits at once, until it starts.
    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\n[ -z \"$ASSIST_TEST_PROBE\" ] || exit 0\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        for _ in 0..400 {
            match Command::new(&path).env("ASSIST_TEST_PROBE", "1").output() {
                Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                _ => break,
            }
        }
        path
    }

    fn folder(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("assist-test-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn two_runs_that_read_the_same_instant_get_a_folder_each() {
        let parent = folder("same-instant");
        let first = Scratch::in_folder(&parent, 7).unwrap();
        let second = Scratch::in_folder(&parent, 7).unwrap();
        assert_ne!(first.0, second.0);
        assert!(first.0.join("work").is_dir() && second.0.join("work").is_dir());
        drop((first, second));
        let _ = fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_command_line_is_split_like_a_shell_reads_it_without_starting_one() {
        assert_eq!(split_command("tool -p  'a b' \"c d\" e\\ f").unwrap(), ["tool", "-p", "a b", "c d", "e f"]);
        assert_eq!(split_command("x \"a \\\" b\" '$HOME' $HOME").unwrap(), ["x", "a \" b", "$HOME", "$HOME"]);
        assert_eq!(split_command("x '' y").unwrap(), ["x", "", "y"]);
        assert!(split_command("").unwrap().is_empty() && split_command("   ").unwrap().is_empty());
        assert!(split_command("x 'open").is_err() && split_command("x \\").is_err());
    }

    #[test]
    fn a_custom_command_gets_the_prompt_on_stdin_and_runs_in_an_empty_folder_that_is_removed() {
        let dir = folder("custom");
        let tool = script(&dir, "ask", "echo \"cwd=$(pwd)\"; ls -A | wc -l; cat");
        let config = AssistConfig {
            provider: Provider::Custom,
            command: format!("{} --flag", tool.display()),
            ..AssistConfig::default()
        };
        let reply = run_assistant(&config, "hello prompt", None).unwrap();
        let lines: Vec<&str> = reply.lines().collect();
        assert!(lines[0].contains("gitatlas-assist-") && lines[0].ends_with("/work"), "{reply}");
        assert_eq!(lines[1].trim(), "0", "the folder is empty");
        assert_eq!(lines[2], "hello prompt");
        let folder_run = lines[0].trim_start_matches("cwd=").trim_end_matches("/work").to_string();
        assert!(!Path::new(&folder_run).exists(), "the folder is gone afterwards");
        let _ = fs::remove_dir_all(&dir);
    }

    // A tool that prints how it was called: its arguments one to a line, then a marker, then its standard input, and whether the
    // folder it runs in is empty and COPILOT_HOME is left alone.
    fn echo_tool(dir: &Path, name: &str) -> PathBuf {
        script(
            dir,
            name,
            "for a in \"$@\"; do echo \"arg=$a\"; done; echo \"empty=$(ls -A | wc -l)\"; echo \"copilot_home=${COPILOT_HOME-unset}\"; echo ---; cat",
        )
    }

    #[test]
    fn each_tool_gets_its_prompt_where_it_takes_it_in_an_empty_folder_and_with_the_home_it_has() {
        let dir = folder("tools");
        for (provider, name, in_arguments) in [
            (Provider::Copilot, "copilot", true),
            (Provider::Claude, "claude", false),
            (Provider::OpenAi, "codex", true),
            (Provider::Gemini, "gemini", true),
        ] {
            let tool = echo_tool(&dir, name);
            let config = AssistConfig { provider, tool_path: tool.display().to_string(), ..AssistConfig::default() };
            let reply = run_assistant(&config, "write it", None).unwrap();
            let (shown, input) = reply.split_once("---").unwrap();
            assert_eq!(shown.contains("arg=write it"), in_arguments, "{name}: {reply}");
            assert_eq!(input.trim() == "write it", !in_arguments, "{name}: {reply}");
            assert!(shown.contains("empty=0"), "{name}: the folder is empty");
            assert!(shown.contains("copilot_home=unset"), "{name}: the tool keeps its own home");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_prompt_too_long_for_an_argument_is_refused_for_the_tools_that_take_it_there_and_not_for_the_one_that_reads_it()
    {
        let dir = folder("long");
        let long = "x".repeat(ARGUMENT_LIMIT + 1);
        let tool = script(&dir, "t", "echo fine");
        let on = |provider| AssistConfig { provider, tool_path: tool.display().to_string(), ..AssistConfig::default() };
        for provider in [Provider::Copilot, Provider::OpenAi, Provider::Gemini] {
            assert!(
                matches!(run_assistant(&on(provider), &long, None), Err(AssistError::Failed(text)) if text.contains("too long")),
                "{provider:?}"
            );
        }
        assert_eq!(run_assistant(&on(Provider::Claude), &long, None), Ok("fine".to_string()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_tool_a_failing_one_a_silent_one_and_a_slow_one_each_say_so() {
        let dir = folder("errors");
        let missing = AssistConfig { tool_path: dir.join("nothing").display().to_string(), ..AssistConfig::default() };
        assert!(
            matches!(run_assistant(&missing, "x", None), Err(AssistError::NotInstalled(text)) if text.contains("GitHub Copilot was not found") && text.contains("`copilot`"))
        );
        let claude = AssistConfig {
            provider: Provider::Claude,
            tool_path: dir.join("nothing").display().to_string(),
            ..AssistConfig::default()
        };
        assert!(
            matches!(run_assistant(&claude, "x", None), Err(AssistError::NotInstalled(text)) if text.contains("Claude Code was not found") && text.contains("`claude`"))
        );
        assert!(matches!(
            run_assistant(&AssistConfig { provider: Provider::Custom, ..AssistConfig::default() }, "x", None),
            Err(AssistError::NotInstalled(_))
        ));
        let bad_quote =
            AssistConfig { provider: Provider::Custom, command: "ask 'open".into(), ..AssistConfig::default() };
        assert!(
            matches!(run_assistant(&bad_quote, "x", None), Err(AssistError::Failed(text)) if text.contains("never closed"))
        );

        let failing = script(&dir, "fail", "echo 'not signed in' >&2; echo more >&2; exit 3");
        let config = AssistConfig {
            provider: Provider::Custom,
            command: failing.display().to_string(),
            ..AssistConfig::default()
        };
        assert_eq!(run_assistant(&config, "x", None), Err(AssistError::Failed("not signed in more".into())));
        let quiet = script(&dir, "quiet", "exit 4");
        let config = AssistConfig {
            provider: Provider::Custom,
            command: quiet.display().to_string(),
            ..AssistConfig::default()
        };
        assert_eq!(
            run_assistant(&config, "x", None),
            Err(AssistError::Failed("The command stopped with status 4.".into()))
        );
        let silent = script(&dir, "silent", "exit 0");
        let config = AssistConfig {
            provider: Provider::Custom,
            command: silent.display().to_string(),
            ..AssistConfig::default()
        };
        assert_eq!(run_assistant(&config, "x", None), Err(AssistError::Empty(Provider::Custom)));
        let slow = script(&dir, "slow", "sleep 30");
        let config =
            AssistConfig { provider: Provider::Custom, command: slow.display().to_string(), ..AssistConfig::default() };
        assert_eq!(
            run_assistant_for(&config, "x", Duration::from_millis(300), None),
            Err(AssistError::TimedOut(Provider::Custom))
        );
        assert_eq!(AssistError::TimedOut(Provider::Copilot).message(), "Copilot took too long to answer. Try again.");
        assert_eq!(AssistError::Empty(Provider::Custom).message(), "The command sent no answer. Try again.");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_copilot_that_refuses_the_telemetry_flag_by_name_is_run_once_more_without_it_and_only_then() {
        let dir = folder("old-copilot");
        let log = dir.join("runs");
        // Each run adds its arguments to the log, one run to a line.
        let copilot = |name: &str, then: &str| {
            let tool = script(&dir, name, &format!("echo \"$*\" >>'{}'\n{then}", log.display()));
            let _ = fs::remove_file(&log);
            let config = AssistConfig { tool_path: tool.display().to_string(), ..AssistConfig::default() };
            let result = run_assistant(&config, "p", None);
            (result, fs::read_to_string(&log).unwrap())
        };
        let with = crate::assist_tools::copilot_arguments("p", "");
        let without: Vec<String> = with.iter().filter(|arg| *arg != COPILOT_TELEMETRY_FLAG).cloned().collect();
        assert_eq!(without.len() + 1, with.len());
        let both = format!("{}\n{}\n", with.join(" "), without.join(" "));
        let refusal = format!("error: unknown option '{COPILOT_TELEMETRY_FLAG}'");

        let old = format!(
            "for a in \"$@\"; do [ \"$a\" != {COPILOT_TELEMETRY_FLAG} ] || {{ echo \"{refusal}\" >&2; exit 1; }}; done; echo answer"
        );
        assert_eq!(copilot("old", &old), (Ok("answer".to_string()), both.clone()));

        let stubborn = format!("echo \"{refusal}\" >&2; exit 1");
        assert_eq!(copilot("stubborn", &stubborn), (Err(AssistError::Failed(refusal)), both));

        let other = "echo \"error: unknown option '--no-color'\" >&2; exit 1";
        assert_eq!(
            copilot("other", other),
            (Err(AssistError::Failed("error: unknown option '--no-color'".into())), format!("{}\n", with.join(" ")))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_first_line_of_the_question_names_who_gets_the_text() {
        let config = |provider| AssistConfig { provider, command: " ask --x ".into(), ..AssistConfig::default() };
        for (provider, who) in [
            (
                Provider::Copilot,
                "a GitHub Copilot model (through the copilot command line tool, with your own sign-in)",
            ),
            (Provider::Claude, "a Claude model (through the claude command line tool, with your own sign-in)"),
            (Provider::OpenAi, "an OpenAI model (through the codex command line tool, with your own sign-in)"),
            (Provider::Gemini, "a Gemini model (through the gemini command line tool, with your own sign-in)"),
            (Provider::Custom, "the command you set (ask --x)"),
        ] {
            assert_eq!(
                config(provider).staged_sending(),
                format!("Git Atlas sends these to {who} to write the message:")
            );
            assert_eq!(
                config(provider).branch_sending(),
                format!("Git Atlas sends these to {who} to write the pull request:")
            );
        }
    }

    #[test]
    fn a_tool_that_stops_without_a_word_says_how_to_sign_in() {
        let dir = folder("quiet-exit");
        let tool = script(&dir, "claude", "exit 1");
        let config = AssistConfig {
            provider: Provider::Claude,
            tool_path: tool.display().to_string(),
            ..AssistConfig::default()
        };
        assert_eq!(
            run_assistant(&config, "x", None),
            Err(AssistError::Failed(
                "Claude Code stopped with status 1. If you are not signed in, run `claude auth login` in a terminal."
                    .into()
            ))
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
